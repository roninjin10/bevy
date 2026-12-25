"""Offline, post-parse temporal query slice. No engine code or dependencies."""
import argparse
import heapq
import math
import random
from dataclasses import dataclass
from time import perf_counter_ns

# Rows are (generation, component bit mask, visibility/kind flags) or None.
HIDDEN, RESOURCE, OBSERVER, DISABLED = 1, 2, 4, 8
KINDS = RESOURCE | OBSERVER
NAMES = ("Lamp", "Pose", "Sensor", "Player") + tuple(f"C{i}" for i in range(20))
COMPONENTS = {name: 1 << i for i, name in enumerate(NAMES)}
MARKERS = {"IsResource": RESOURCE, "Observer": OBSERVER}
WIDTH = 1024


@dataclass(frozen=True)
class Plan:
    yes: int = 0
    no: int = 0
    kinds: int = 0


def fixture_plan(text):
    """Adapter for the demo's fixed names only. Blood owns parsing in production."""
    seen, excluded = set(), set()
    for word in text.split():
        name = word.removeprefix("!")
        if name not in COMPONENTS and name not in MARKERS:
            raise ValueError(f"unknown fixture component {name!r}")
        (excluded if word.startswith("!") else seen).add(name)
    if not (seen or excluded) or seen & excluded:
        raise ValueError("expected a nonempty, noncontradictory query")
    yes = sum(COMPONENTS.get(name, 0) for name in seen)
    no = sum(COMPONENTS.get(name, 0) for name in excluded)
    return Plan(yes, no, sum(MARKERS.get(name, 0) for name in seen))


def matches(row, q):
    if row is None:
        return False
    _, bits, flags = row
    return (flags & (KINDS | HIDDEN)) == q.kinds and bits & q.yes == q.yes and not bits & q.no


@dataclass(frozen=True)
class Changes:
    total: int
    rows: tuple  # (slot, generation), in slot order


def row_diff(pairs, q, cap, ordered):
    added, removed = [], []
    na = nr = 0
    for slot, before, after in pairs:
        if before == after:
            continue
        a, b = matches(before, q), matches(after, q)
        if a and b and before[0] == after[0]:
            continue
        if a:
            nr += 1
            keep(removed, slot, before[0], cap, ordered)
        if b:
            na += 1
            keep(added, slot, after[0], cap, ordered)
    if not ordered:
        added = sorted((-i, g) for i, g in added)
        removed = sorted((-i, g) for i, g in removed)
    return Changes(na, tuple(added)), Changes(nr, tuple(removed))


def keep(rows, slot, gen, cap, ordered):
    if ordered:
        if len(rows) < cap:
            rows.append((slot, gen))
    elif len(rows) < cap:
        heapq.heappush(rows, (-slot, gen))
    elif cap and slot < -rows[0][0]:
        heapq.heapreplace(rows, (-slot, gen))


class SnapshotScan:
    """Counterfactual history feature: copy once, then compare row scans."""

    def __init__(self, rows):
        self.rows = list(rows)
        self.mark()

    def mark(self):
        self.before = self.rows.copy()

    def apply(self, events):
        for slot, after in events:
            self.rows[slot] = after

    def query(self, q, cap):
        return row_diff(((i, a, b) for i, (a, b) in enumerate(zip(self.before, self.rows))),
                        q, cap, ordered=True)


class Journal:
    """Keep Blood's row representation; remember one net before-image per slot."""

    def __init__(self, rows):
        self.rows = list(rows)
        self.mark()

    def mark(self):
        self.old = {}

    def apply(self, events):
        for slot, after in events:
            first = self.old.get(slot, self.rows[slot])
            if first == after:
                self.old.pop(slot, None)
            else:
                self.old[slot] = first
            self.rows[slot] = after

    def query(self, q, cap):
        return row_diff(((i, a, self.rows[i]) for i, a in self.old.items()),
                        q, cap, ordered=False)


def bit_indices(mask):
    while mask:
        bit = mask & -mask
        yield bit.bit_length() - 1
        mask ^= bit


class Page:
    __slots__ = ("cols", "gens", "live", "hidden", "resource", "observer")

    def __init__(self, source=None):
        self.cols = source.cols.copy() if source else [0] * len(NAMES)
        self.gens = source.gens.copy() if source else []
        self.live = source.live if source else 0
        self.hidden = source.hidden if source else 0
        self.resource = source.resource if source else 0
        self.observer = source.observer if source else 0

    def put(self, bit, before, after):
        ga, ca, fa = before or (0, 0, 0)
        gb, cb, fb = after or (0, 0, 0)
        if (before is None) != (after is None):
            self.live ^= bit
        for index in bit_indices(ca ^ cb):
            self.cols[index] ^= bit
        for plane in bit_indices(ga ^ gb):
            if plane >= len(self.gens):
                self.gens.extend([0] * (plane + 1 - len(self.gens)))
            self.gens[plane] ^= bit
        toggled = fa ^ fb
        if toggled & HIDDEN:
            self.hidden ^= bit
        if toggled & RESOURCE:
            self.resource ^= bit
        if toggled & OBSERVER:
            self.observer ^= bit

    def project(self, yes, no, kind):
        accepted = self.live & ~self.hidden
        accepted &= self.resource if kind & RESOURCE else ~self.resource
        accepted &= self.observer if kind & OBSERVER else ~self.observer
        for col in yes:
            accepted &= self.cols[col]
        for col in no:
            accepted &= ~self.cols[col]
        return accepted

    def handle(self, slot, offset):
        bit = 1 << offset
        gen = sum(1 << i for i, plane in enumerate(self.gens) if plane & bit)
        return slot + offset, gen


def changed_generations(a, b):
    different = 0
    for i in range(max(len(a), len(b))):
        different |= (a[i] if i < len(a) else 0) ^ (b[i] if i < len(b) else 0)
    return different


class PostingIndex:
    """Version component postings in immutable-by-convention slot pages."""

    def __init__(self, rows):
        self.rows = list(rows)
        self.pages = [Page() for _ in range(0, len(rows), WIDTH)]
        for slot, row in enumerate(rows):
            if row is not None:
                page, offset = divmod(slot, WIDTH)
                self.pages[page].put(1 << offset, None, row)
        self.mark()

    def mark(self):
        self.before = tuple(self.pages)

    def apply(self, events):
        for slot, after in events:
            before = self.rows[slot]
            if before == after:
                continue
            page, offset = divmod(slot, WIDTH)
            if self.pages[page] is self.before[page]:
                self.pages[page] = Page(self.pages[page])
            self.pages[page].put(1 << offset, before, after)
            self.rows[slot] = after

    def query(self, q, cap):
        yes, no = tuple(bit_indices(q.yes)), tuple(bit_indices(q.no))
        added, removed = [], []
        na = nr = 0
        for page, (before, after) in enumerate(zip(self.before, self.pages)):
            if before is after:
                continue
            a = before.project(yes, no, q.kinds)
            b = after.project(yes, no, q.kinds)
            shared = a & b
            recycled = shared & changed_generations(before.gens, after.gens) if shared else 0
            entered, exited = (b & ~a) | recycled, (a & ~b) | recycled
            na += entered.bit_count()
            nr += exited.bit_count()
            for mask, version, rows in ((entered, after, added), (exited, before, removed)):
                while mask and len(rows) < cap:
                    first = mask & -mask
                    rows.append(version.handle(page * WIDTH, first.bit_length() - 1))
                    mask ^= first
        return Changes(na, tuple(added)), Changes(nr, tuple(removed))


ENGINES = (SnapshotScan, Journal, PostingIndex)
PROBES = ("Lamp !Pose", "!Pose", "C19 Sensor", "IsResource Lamp",
          "Observer !Pose", "Player C3 !C8")


def world(size, seed):
    rng = random.Random(seed)
    rows = []
    for i in range(size):
        bits = rng.getrandbits(len(NAMES) - 1)
        if i % 127 == 0:
            bits |= COMPONENTS["C19"]
        f = (RESOURCE if i % 71 == 0 else OBSERVER if i % 53 == 0 else 0)
        f |= HIDDEN if i % 19 == 0 else 0
        f |= DISABLED if i % 13 == 0 else 0
        rows.append((1 + i % 3, bits, f))
    return rows


def batches(rows, rate, seed, rounds):
    rng = random.Random(seed)
    live = rows.copy()
    for _ in range(rounds):
        batch = []
        for i in rng.sample(range(len(rows)), rate):
            row = live[i]
            if row is None:
                after = (1024 + rng.randrange(100), COMPONENTS["Lamp"], 0)
            else:
                g, c, f = row
                choice = rng.randrange(8)
                if choice == 0:
                    after = (g + 1, c, f)
                elif choice == 1:
                    after = None
                elif choice == 2:
                    after = (g, c, f ^ HIDDEN)
                else:
                    after = (g, c ^ (1 << rng.randrange(8)), f)
            batch.append((i, after))
            live[i] = after
        yield batch


def print_changes(text, result):
    print(text)
    for name, change in zip(("entered", "left"), result):
        handles = ", ".join(f"{i}v{g}" for i, g in change.rows) or "(none)"
        suffix = " (truncated)" if change.total > len(change.rows) else ""
        print(f"  {name}: {change.total} — {handles}{suffix}")


def demo(texts):
    lamp, pose = COMPONENTS["Lamp"], COMPONENTS["Pose"]
    rows = [(1, lamp, 0), (1, lamp, 0), (1, lamp | pose, 0), None]
    engines = [cls(rows) for cls in ENGINES]
    print("Marked before single-step; compared after step.")
    events = [(0, (2, lamp, 0)), (1, (1, lamp, HIDDEN)),
              (2, (1, lamp, 0)), (3, (1, lamp, DISABLED))]
    for engine in engines:
        engine.apply(events)
    for text in texts or ["Lamp !Pose"]:
        query = fixture_plan(text)
        results = [engine.query(query, 500) for engine in engines]
        assert results[0] == results[1] == results[2]
        print_changes(text, results[2])


def timed(fn, *args):
    t = perf_counter_ns()
    result = fn(*args)
    return result, (perf_counter_ns() - t) / 1_000_000


def percentile(values, p):
    return sorted(values)[math.ceil(len(values) * p) - 1]


def bench():
    plans = [fixture_plan(text) for text in PROBES]
    trials, ticks, cap = 3, 8, 500
    for label, size, rate in (("static", 131072, 0), ("sparse", 131072, 64),
                              ("burst", 131072, 8192)):
        rows = world(size, 4282)
        data = [list(batches(rows, rate, 100 + trial, ticks)) for trial in range(trials)]
        init, marks, writes, queries = ([[] for _ in ENGINES] for _ in range(4))
        per_probe = [[[] for _ in plans] for _ in ENGINES]
        checks = 0
        for trial, trace in enumerate(data):
            engines = []
            for i, cls in enumerate(ENGINES):
                engine, dt = timed(cls, rows)
                engines.append(engine)
                init[i].append(dt)
                _, dt = timed(engine.mark)
                marks[i].append(dt)
            for tick, events in enumerate(trace):
                order = [(i + tick + trial) % len(engines) for i in range(len(engines))]
                for i in order:
                    _, dt = timed(engines[i].apply, events)
                    writes[i].append(dt)
                for j, plan in enumerate(plans):
                    results = []
                    for i in order:
                        answer, dt = timed(engines[i].query, plan, cap)
                        queries[i].append(dt)
                        per_probe[i][j].append(dt)
                        results.append(answer)
                    assert results[0] == results[1] == results[2], (label, trial, tick, j)
                    checks += 1
        print(f"{label}: slots={size} changes/tick={rate} queries={checks} "
              f"batches={trials * ticks} cap={cap}")
        print("  engine             initial  mark    ingest95 query50  query95  Lamp95   !Pose95 (ms)")
        for i, cls in enumerate(ENGINES):
            ms = (percentile(init[i], .5), percentile(marks[i], .5),
                  percentile(writes[i], .95), percentile(queries[i], .5),
                  percentile(queries[i], .95), percentile(per_probe[i][0], .95),
                  percentile(per_probe[i][1], .95))
            print(f"  {cls.__name__:17}" + "".join(f"{n:9.3f}" for n in ms))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("demo", "bench"))
    parser.add_argument("queries", nargs="*")
    args = parser.parse_args()
    if args.mode == "demo":
        try:
            demo(args.queries)
        except ValueError as error:
            parser.error(str(error))
    else:
        if args.queries:
            parser.error("bench uses fixed probes")
        bench()
