"""Standalone scene-parity protocol pilot. No engine or external packages."""
import argparse
from dataclasses import dataclass, replace
from itertools import zip_longest
from statistics import median
from struct import Struct
from time import perf_counter_ns
import tracemalloc


@dataclass(frozen=True)
class Node:
    key: int
    name: str
    parent: int | None
    children: tuple[int, ...]


@dataclass(frozen=True)
class Trace:
    ready: tuple[int, ...]
    world: dict[int, Node]
    phases: tuple[tuple[str, int], ...]


@dataclass(frozen=True)
class Difference:
    rank: int | None
    key: int | None
    field: str
    expected: object
    actual: object


def capture(scene, queued=False, peer=False):
    """Synthetic postorder Ready drivers; different handles and traversal routes.

    Input items are (parent ordinal or None, display name). Ordinals are
    immutable input occurrence keys, not ranks derived from observed callbacks.
    """
    ids = [97 + i * 13 if peer else 1024 + i * 37 for i in range(len(scene))]
    links = {raw: [] for raw in ids}
    roots = []
    for key, (parent, _) in enumerate(scene):
        if parent is None:
            roots.append(ids[key])
        elif 0 <= parent < key:
            links[ids[parent]].append(ids[key])
        else:
            raise ValueError("parent must precede child")
    world = {
        raw: Node(i, name, None if p is None else ids[p], tuple(links[raw]))
        for i, (raw, (p, name)) in enumerate(zip(ids, scene))
    }
    ready = []
    if peer:
        def visit(raw):
            for child in world[raw].children:
                visit(child)
            ready.append(raw)
        for root in roots:
            visit(root)
    else:
        # Reverse a right-to-left preorder to obtain left-to-right postorder.
        stack = list(roots)
        while stack:
            raw = stack.pop()
            ready.append(raw)
            stack.extend(world[raw].children)
        ready.reverse()
    phases = (("enqueue", 0), ("flush/applied", len(ready))) if queued else (
        ("immediate", len(ready)),)
    return Trace(tuple(ready), world, phases)


def bsn_source(trace):
    """A name + Children subset, for the legacy frame and the tiny demo."""
    def node(raw):
        item = trace.world[raw]
        return "#" + item.name + (" Children[" + " -- ".join(
            node(c) for c in item.children) + "]" if item.children else "")
    return ("[" + " -- ".join(node(raw) for raw, n in trace.world.items()
                             if n.parent is None) + "]").encode()


def legacy(source, trace):
    """Original-shaped synthetic frame: u16 blocks and linear Ready lookup."""
    def rank(raw):
        n = trace.ready.index(raw)
        if n >= 255:
            raise OverflowError("legacy relationship rank collides with 255")
        return n
    if len(source) > 65535:
        raise OverflowError("legacy source block exceeds u16")
    out = bytearray()
    for raw in trace.ready:
        node = trace.world[raw]
        out.extend(node.name.encode() + b"\0")
        out.append(255 if node.parent is None else rank(node.parent))
        out.extend(rank(c) for c in node.children)
        out.append(255)
    if len(out) > 65535:
        raise OverflowError("legacy trace block exceeds u16")
    return len(source).to_bytes(2, "little") + source + len(out).to_bytes(2, "little") + out


def packed(trace):
    """Tuned current-stack proxy: cache a wide, keyed, exact binary fixture."""
    out = bytearray(repr(trace.phases).encode() + b"\0")
    header = Struct("<IIII").pack
    u32 = Struct("<I").pack
    world = trace.world
    for raw in trace.ready:
        n = world[raw]
        name = n.name.encode()
        p = 0xffffffff if n.parent is None else world[n.parent].key
        out.extend(header(n.key, p, len(name), len(n.children)))
        out.extend(name)
        for c in n.children:
            out.extend(u32(world[c].key))
    return out


def compare(expected, actual):
    """Compare semantic Ready rows lazily; resolve forward edges from snapshots."""
    if expected.phases != actual.phases:
        return Difference(None, None, "phase", expected.phases, actual.phases)
    left, right = expected.world, actual.world
    for i, (x, y) in enumerate(zip_longest(expected.ready, actual.ready)):
        if x is None or y is None:
            return Difference(i, None, "length", len(expected.ready), len(actual.ready))
        a, b = left[x], right[y]
        if a.key != b.key:
            return Difference(i, a.key, "key", a.key, b.key)
        if a.name != b.name:
            return Difference(i, a.key, "name", a.name, b.name)
        ap = None if a.parent is None else left[a.parent].key
        bp = None if b.parent is None else right[b.parent].key
        if ap != bp:
            return Difference(i, a.key, "parent", ap, bp)
        if len(a.children) != len(b.children):
            return Difference(i, a.key, "child_count", len(a.children), len(b.children))
        for j, (c, d) in enumerate(zip(a.children, b.children)):
            cp, dp = left[c].key, right[d].key
            if cp != dp:
                return Difference(i, a.key, f"children[{j}]", cp, dp)
    return None


def modify(trace, raw, **fields):
    world = trace.world.copy()
    world[raw] = replace(world[raw], **fields)
    return replace(trace, world=world)


def fixture(case):
    if case == "small":
        data = []
        for _ in range(3):
            root = len(data)
            data.append((None, "Room"))
            for _ in range(4):
                branch = len(data)
                data.extend(((root, "Group"), (branch, "Lamp"), (branch, "Lamp")))
        return tuple(data)
    if case in ("rank", "wide"):
        count = 255 if case == "rank" else 100_000
        return ((None, "Room"),) + ((0, "Lamp"),) * count
    if case == "deep":
        data = []
        for root in range(256):
            first = len(data)
            data.append((None, "Room"))
            data.extend((i, "Group") for i in range(first, first + 191))
        return tuple(data)
    raise ValueError(case)


def demo():
    scene = ((None, "Room"), (0, "Lamp"), (None, "Room"), (2, "Lamp"))
    ref, good = capture(scene, True), capture(scene, True, True)
    bad = replace(good, ready=good.ready[2:] + good.ready[:2])
    source = bsn_source(ref)
    print("BSN", source.decode())
    print("Stages", good.phases)
    print("Positive, two handle spaces:", compare(ref, good))
    print("Swap indistinguishable Ready subtrees; legacy equality:",
          legacy(source, ref) == legacy(source, bad))
    print("Packed equality:", packed(ref) == packed(bad))
    print("Stream:", compare(ref, bad))


def sample(name, run, repeat):
    run()  # Warm up, then measure time without allocation instrumentation.
    times = []
    for _ in range(repeat):
        start = perf_counter_ns()
        run()
        times.append((perf_counter_ns() - start) / 1_000_000)
    tracemalloc.start()
    try:
        run()
        peak = tracemalloc.get_traced_memory()[1]
    finally:
        tracemalloc.stop()
    print(f"  {name}: median={median(times):.3f} ms max={max(times):.3f} ms "
          f"peak_extra={peak} B n={repeat}")


def bench(repeat):
    for case in ("small", "rank", "wide", "deep"):
        scene = fixture(case)
        ref = capture(scene, queued=case != "small")
        actual = capture(scene, queued=case != "small", peer=True)
        first_bad = modify(actual, actual.ready[0], name="Different")
        last_bad = modify(actual, actual.ready[-1], name="Different")
        source = bsn_source(ref)
        wide = packed(ref)
        assert packed(actual) == wide and compare(ref, actual) is None
        print(f"{case} ready={len(scene)} bsn_bytes={len(source)} packed_bytes={len(wide)}")
        try:
            narrow = legacy(source, ref)
        except OverflowError as e:
            print("  legacy-cached: unsupported:", e)
        else:
            assert legacy(source, actual) == narrow
            sample("legacy-cached +", lambda: legacy(source, actual) == narrow, repeat)
        for tag, other in (("+", actual), ("first-", first_bad), ("last-", last_bad)):
            if other is not actual:
                assert packed(other) != wide and compare(ref, other).field == "name"
            sample("packed-cached " + tag, lambda: packed(other) == wide, repeat)
            sample("stream " + tag, lambda: compare(ref, other), repeat)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("action", choices=["demo", "bench"])
    parser.add_argument("--repeat", type=int, default=9)
    args = parser.parse_args()
    if args.repeat < 1:
        parser.error("--repeat must be positive")
    if args.action == "demo":
        demo()
    else:
        bench(args.repeat)
