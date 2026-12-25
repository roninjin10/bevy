"""CPU-only fixed-row viewport for the Blood TreeView parity surface."""
from bisect import bisect_left
from math import ceil
from random import Random
from statistics import median
from sys import argv
from time import perf_counter_ns


class Topology:
    """Ordered forest of stable row IDs, after folding transparent containers."""

    def __init__(self, parents):
        self.parents = tuple(parents)
        n = len(parents)
        children = [[] for _ in range(n + 1)]
        for row, parent in enumerate(parents):
            if not -1 <= parent < n:
                raise ValueError("invalid parent")
            children[parent].append(row)  # -1 indexes the synthetic root
        self.order, self.pos, self.stop, self.depth = [], [0]*n, [0]*n, [0]*n
        pending = [(r, 0) for r in reversed(children[-1])]
        while pending:
            row, depth = pending.pop()
            if row < 0:
                self.stop[~row] = len(self.order)
                continue
            self.pos[row], self.depth[row] = len(self.order), depth
            self.order.append(row)
            pending.append((~row, 0))
            pending.extend((r, depth + 1) for r in reversed(children[row]))
        if len(self.order) != n:
            raise ValueError("parent cycle")
        self.branch = tuple(bool(c) for c in children[:-1])


class Rows:
    def __init__(self, topology, opened=None, disabled=()):
        self.t = topology
        self.opened = list(self.t.branch if opened is None else opened)
        self.disabled = [False] * len(self.opened)
        for row in disabled:
            self.disabled[row] = True

    def blocks(self, row):
        return not self.t.branch[row] or not self.opened[row] or self.disabled[row]

    def change(self, kind, row, value):
        field = self.opened if kind == "open" else self.disabled
        changed = field[row] != value
        field[row] = value
        return changed

    def frame(self, offset, width=24, focus=None, selected=None, key="", edit=None):
        """One local input/frame; window starts at a visible-row ordinal.

        Focus=None is outside the widget. Output is (total, window start,
        roving tab stop, actual focus, ((row ID, indentation), ...)).
        """
        if edit:
            self.change(*edit)
        self.prepare()
        count = self.total()
        at = None if focus is None else self.rank(focus)
        roving = focus if at is not None else None
        if roving is None and selected is not None and self.rank(selected) is not None:
            roving = selected
        if roving is None and count:
            roving = self.select(0)
        if focus is not None and roving is not None:
            focus = roving
        if key and focus is not None and count:
            at = self.rank(focus)
            if key == "Home":
                at = 0
            elif key == "End":
                at = count - 1
            elif key == "Down":
                at = min(at+1, count-1)
            elif key == "Up":
                at = max(at-1, 0)
            else:
                raise ValueError(key)
            focus = roving = self.select(at)
            # Keep an offscreen keyboard destination in the requested window.
            offset = min(max(offset, at-width+1), at)
        offset = max(0, min(offset, count-width))
        return (count, offset, roving, focus,
                tuple((r, self.t.depth[r]) for r in self.window(offset, width)))


class Flat(Rows):
    """Lean model of today: walk all normalized rows and rebuild visibility."""

    def prepare(self):
        walkable, visible = [False]*len(self.opened), []
        for row in self.t.order:
            parent = self.t.parents[row]
            shown = (parent == -1 or walkable[parent]) and not self.disabled[row]
            if shown:
                visible.append(row)
                walkable[row] = not self.blocks(row)
        self.visible = visible

    def total(self):
        return len(self.visible)

    def rank(self, row):
        try:
            return self.visible.index(row)
        except ValueError:
            return None

    def select(self, ordinal):
        return self.visible[ordinal]

    def window(self, offset, width):
        return self.visible[offset:offset+width]


class Cached(Rows):
    """Keep a flat list; use preorder bisection and splice only edited subtrees."""

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        self.visible = self.scan(0, len(self.t.order))

    def scan(self, i, stop):
        result = []
        while i < stop:
            row = self.t.order[i]
            if not self.disabled[row]:
                result.append(i)
            i = self.t.stop[row] if self.blocks(row) else i+1
        return result

    def prepare(self):
        pass

    def change(self, kind, row, value):
        before, disabled = self.blocks(row), self.disabled[row]
        if not super().change(kind, row, value):
            return
        if before == self.blocks(row) and disabled == self.disabled[row]:
            return
        parent = self.t.parents[row]
        if parent != -1 and (self.blocks(parent) or self.rank(parent) is None):
            return
        start, stop = self.t.pos[row], self.t.stop[row]
        lo, hi = bisect_left(self.visible, start), bisect_left(self.visible, stop)
        self.visible[lo:hi] = self.scan(start, stop)

    def total(self):
        return len(self.visible)

    def rank(self, row):
        pos = self.t.pos[row]
        i = bisect_left(self.visible, pos)
        return i if i < len(self.visible) and self.visible[i] == pos else None

    def select(self, ordinal):
        return self.t.order[self.visible[ordinal]]

    def window(self, offset, width):
        return (self.t.order[p] for p in self.visible[offset:offset+width])


class Indexed(Rows):
    """Preorder interval cover; zero blockers means visible.

    Each segment stores its minimum cover and the multiplicity of that
    minimum. A node's lazy delta applies to the whole segment; child minima
    exclude it. Queries carry inherited deltas without mutating the index.
    """

    def __init__(self, *args, **kwargs):
        super().__init__(*args, **kwargs)
        n = len(self.opened)
        self.size = size = 1 << (max(1, n)-1).bit_length()
        self.low, self.num, self.lazy = [n+1]*(2*size), [0]*(2*size), [0]*(2*size)
        diff = [0]*(n+1)
        for i, r in enumerate(self.t.order):
            if self.blocks(r):
                diff[i+1] += 1
                diff[self.t.stop[r]] -= 1
        cover = 0
        for i, r in enumerate(self.t.order):
            cover += diff[i]
            self.low[size+i] = cover + self.disabled[r]
            self.num[size+i] = 1
        for k in range(size-1, 0, -1):
            self.pull(k)

    def pull(self, k):
        l, r = 2*k, 2*k+1
        m = min(self.low[l], self.low[r])
        self.low[k] = self.lazy[k] + m
        self.num[k] = (self.num[l] if self.low[l] == m else 0) + (
                       self.num[r] if self.low[r] == m else 0)

    def add(self, start, stop, delta, k, lo, hi):
        if not delta or start >= stop:
            return
        if start <= lo and hi <= stop:
            self.lazy[k] += delta
            self.low[k] += delta
            return
        mid = (lo+hi)//2
        if start < mid:
            self.add(start, stop, delta, 2*k, lo, mid)
        if stop > mid:
            self.add(start, stop, delta, 2*k+1, mid, hi)
        self.pull(k)

    def change(self, kind, row, value):
        before, disabled = self.blocks(row), self.disabled[row]
        if super().change(kind, row, value):
            p = self.t.pos[row]
            self.add(p, p+1, self.disabled[row]-disabled, 1, 0, self.size)
            self.add(p+1, self.t.stop[row], self.blocks(row)-before, 1, 0, self.size)

    def prepare(self):
        pass

    def zeros(self, k, inherited):
        return self.num[k] if self.low[k]+inherited == 0 else 0

    def total(self):
        return self.zeros(1, 0)

    def rank(self, row):
        leaf = self.size + self.t.pos[row]
        path = leaf ^ self.size
        k, inherited, preceding = 1, 0, 0
        for shift in reversed(range(self.size.bit_length()-1)):
            inherited += self.lazy[k]
            k *= 2
            if path & (1 << shift):
                preceding += self.zeros(k, inherited)
                k += 1
        return preceding if self.zeros(k, inherited) else None

    def select(self, ordinal):
        return next(self.window(ordinal, 1))

    def window(self, offset, width):
        def emit(k, inherited, skip, take):
            if not take:
                return
            if k >= self.size:
                yield self.t.order[k-self.size]
                return
            inherited += self.lazy[k]
            left = self.zeros(2*k, inherited)
            use = min(take, max(0, left-skip))
            yield from emit(2*k, inherited, skip, use)
            yield from emit(2*k+1, inherited, max(0, skip-left), take-use)
        return emit(1, 0, offset, max(0, min(width, self.total()-offset)))


ENGINES = (Flat, Cached, Indexed)


def reference_shape(moved):
    # Row-only projection (0-based IDs) of the six rows used by tree_rows.
    # Each tuple is (row, strict ancestor mask), in expected DFS order.
    return ([(0, 0), (1, 1), (3, 3), (4, 11), (2, 1), (5, 0)] if moved
            else [(0, 0), (1, 1), (3, 3), (2, 1), (4, 5), (5, 0)])


def selftest():
    # Compare all 8192 pinned-shape states against an independent mask oracle.
    # The reference fixture marks even leaves expandable; leaf flags cannot
    # affect visibility or depth in the normalized projection.
    for moved in (False, True):
        topology = Topology((-1, 0, 0, 1, 3 if moved else 2, -1))
        engines = [f(topology, [False]*6) for f in ENGINES]
        for mask in range(4096):
            for engine in engines:
                for row in range(6):
                    engine.change("open", row, bool(mask & (1 << row)))
                    engine.change("disable", row, bool(mask & (64 << row)))
            expected = tuple((row, ancestors.bit_count())
                             for row, ancestors in reference_shape(moved)
                             if mask & ancestors == ancestors
                             and not (mask >> 6) & (ancestors | (1 << row)))
            for engine in engines:
                assert tuple(engine.t.depth) == (0, 1, 1, 2, 3 if moved else 2, 0)
                got = engine.frame(0, width=6)
                assert got == (len(expected), 0, expected[0][0] if expected else None,
                               None, expected), (moved, mask, got, expected)

    # Compare editing, focus recovery, clamping and navigation across windows.
    rng = Random(4285)
    for n in (0, 1, 2, 31, 33, 257):
        parents = [-1 if not i or rng.randrange(7) == 0 else rng.randrange(i)
                   for i in range(n)]
        engines = [f(Topology(parents)) for f in ENGINES]
        for _ in range(350):
            row = lambda: rng.randrange(n) if n else None
            edit = (rng.choice(("open", "disable")), row(), bool(rng.getrandbits(1))) if n else None
            args = (rng.randrange(-5, n+5), rng.randrange(1, 27), row(), row(),
                    rng.choice(("", "Home", "Down", "End", "Up")), edit)
            results = [engine.frame(*args) for engine in engines]
            assert results[0] == results[1] == results[2], (args, results)
            for candidate in engines[1:]:
                ranks = {r:i for i,r in enumerate(engines[0].visible)}
                assert [candidate.rank(r) for r in range(n)] == [ranks.get(r) for r in range(n)]
    topology = Topology([-1]+list(range(4095)))
    for factory in ENGINES:
        tree = factory(topology)
        assert tree.frame(0, 3, 0, None, "End") == (
            4096, 4093, 4095, 4095, ((4093,4093), (4094,4094), (4095,4095)))
        assert tree.frame(0, focus=4095, selected=1, edit=("open", 0, False)) == (
            1, 0, 0, 0, ((0, 0),))
    try:
        Topology((1, 0))
    except ValueError:
        pass
    else:
        raise AssertionError("cyclic topology accepted")

    class IgnoreEdits(Indexed):
        def change(self, *edit):
            pass

    class IgnoreDescendantCover(Indexed):
        def add(self, start, stop, delta, *rest):
            if stop-start == 1:
                super().add(start, stop, delta, *rest)

    def guard(factory):
        tree = factory(Topology((-1, 0, 1, 1, -1)))
        assert tree.frame(0, focus=2, selected=4, edit=("disable", 1, True)) == (
            2, 0, 4, 4, ((0, 0), (4, 0)))
        tree.frame(0, edit=("open", 0, False))
        tree.frame(0, edit=("disable", 1, False))
        assert tree.frame(0)[4] == ((0, 0), (4, 0))
        assert tree.frame(0, edit=("open", 0, True))[4] == (
            (0, 0), (1, 1), (2, 2), (3, 2), (4, 0))
    guard(Indexed)
    for mutant in (IgnoreEdits, IgnoreDescendantCover):
        try:
            guard(mutant)
        except AssertionError:
            pass
        else:
            raise AssertionError(f"negative control escaped: {mutant.__name__}")
    print("PASS: 8192 mask-oracle cases; 2100 seeded frames with all-row rank checks; "
          "4096-deep chain; cycle rejection; 2/2 mutants caught")


def demo():
    topology = Topology((-1, 0, 1, 1, 0, -1, 5, 5))
    labels = ("Scene", "Props", "Crate", "Lamp", "Camera", "Lighting", "Key", "Fill")
    ops = [
        ("End from Scene", dict(focus=0, key="End")),
        ("Collapse Lighting while Fill has focus; Camera selected",
         dict(focus=7, selected=4, edit=("open", 5, False))),
        ("Disable Props; Home from Camera",
         dict(focus=4, key="Home", edit=("disable", 1, True))),
    ]
    trees = [Flat(topology), Indexed(topology)]
    for title, kwargs in ops:
        output = [tree.frame(0, width=3, **kwargs) for tree in trees]
        assert output[0] == output[1]
        count, start, tab, focus, rows = output[1]
        print(f"{title}: {count} visible, offset={start}, keys={labels[focus]}")
        for row, depth in rows:
            print(">" if row == tab else " ", "  "*depth + labels[row])


def workloads(kind, n, steps):
    rng = Random(4285)
    for i in range(steps):
        focus = rng.randrange(n)
        edit = None
        if kind == "mixed" and i % 3 == 0:
            # Flip nearby lower-level branches, not the first/root branch.
            row = rng.randrange(n//8, (n-2)//4+1)
            edit = ("open", row, bool(rng.getrandbits(1)))
        if kind == "root-toggle":
            edit = ("open", 0, bool(i % 2))
        yield (rng.randrange(n), 24, focus, n-1,
               ("", "End", "Down", "Home")[i % 4], edit)


def bench():
    print("CPU only; frame milliseconds (p50/p95), 3 x 96 frames per engine")
    for kind, n in (("mixed", 50000), ("root-toggle", 100000), ("scroll", 100000)):
        parents = [-1] + [(i-1)//4 for i in range(1, n)]
        topology = Topology(parents)
        inputs = list(workloads(kind, n, 96))
        expected = None
        samples = [[] for _ in ENGINES]
        for trial in range(3):
            for j in range(3):
                i = (j+trial) % 3
                tree = ENGINES[i](topology)
                tree.frame(0)  # time the warm frame path separately from cold
                outputs = []
                for args in inputs:
                    start = perf_counter_ns()
                    result = tree.frame(*args)
                    samples[i].append((perf_counter_ns()-start)/1e6)
                    outputs.append(result)
                if expected is None:
                    expected = outputs
                assert outputs == expected, (kind, ENGINES[i].__name__)
        numbers = [f"{cls.__name__}={median(s):.3f}/{sorted(s)[ceil(.95*len(s))-1]:.3f}"
                   for cls, s in zip(ENGINES, samples)]
        print(kind, n, *numbers)

    print("cold 100000 rows: topology + engine + first frame; median of 5 (ms)")
    n = 100000
    parents = [-1] + [(i-1)//4 for i in range(1, n)]
    for engine in ENGINES:
        times = []
        for _ in range(5):
            start = perf_counter_ns()
            tree = engine(Topology(parents))
            first = tree.frame(0)
            times.append((perf_counter_ns()-start)/1e6)
            assert first[0] == n
            del tree
        print(f"{engine.__name__}={median(times):.3f}")


if __name__ == "__main__":
    if len(argv) != 2 or argv[1] not in ("selftest", "demo", "bench"):
        raise SystemExit("usage: python3 tree_window.py {selftest|demo|bench}")
    {"selftest": selftest, "demo": demo, "bench": bench}[argv[1]]()
