"""An offline, schedule-level camera transition replay experiment."""
from __future__ import annotations

import argparse
import json
import statistics
from pathlib import Path
from time import perf_counter_ns
from typing import NamedTuple


class Frame(NamedTuple):
    id: int
    ms: int
    target: str = ""
    drag: bool = False


class State(NamedTuple):
    projection: str = "P"
    mask: int = 7
    left: int = 0
    target: str = ""
    saved: int = 0


class Issue(NamedTuple):
    frame: int
    field: str
    expected: int
    actual: int


class Outcome(NamedTuple):
    frames: tuple[Frame, ...]
    issue: Issue | None
    status: str


FIELDS = ("flags", "redraws", "drag_accepted")


def step(state, ms, target, drag, mutant):
    """PreUpdate progresses the timer; input follows; Last receives the trigger."""
    kind, mask, left, goal, saved = state
    redraw = int(left > 0)
    if left:
        left = max(0, left - ms)
        if not left:
            kind, mask, goal, saved = goal, saved, "", 0
    moved = int(drag and bool(mask & 1))
    if target:
        redraw += 1
        if target != "O" or kind != "O":
            saved = saved if left and not mutant else mask
            kind, mask, left, goal = "P", 0, 300, target
    return State(kind, mask, left, goal, saved), (
        (mask << 1) | int(kind == "O"), redraw, moved
    )


class Replay:
    """Reuse nothing, the previous equal prefix, or identical transitions globally."""

    def __init__(self, strategy="cold", initial=State(), mutant=True, cache_max=32768):
        if strategy not in ("cold", "prefix", "memo") or cache_max < 0:
            raise ValueError("invalid replay configuration")
        self.strategy = strategy
        self.initial = (initial, initial)
        self.mutant = mutant
        self.cache_max = cache_max
        self.cache = {}
        self.prior = ()
        self.prefix_states = [self.initial]
        self.trials = self.steps = self.hits = 0

    def check(self, frames):
        self.trials += 1
        start, state = 0, self.initial
        if self.strategy == "prefix":
            for old, new in zip(self.prior, frames):
                if old != new:
                    break
                start += 1
            state = self.prefix_states[start]
            states = self.prefix_states[:start + 1]
        for i in range(start, len(frames)):
            f = frames[i]
            inputs = (f.ms, f.target, f.drag)
            key = (state, inputs)
            hit = self.cache.get(key) if self.strategy == "memo" else None
            if hit is None:
                self.steps += 2
                ref, expected = step(state[0], *inputs, False)
                alt, actual = step(state[1], *inputs, self.mutant)
                mismatch = next(((field, a, b) for field, a, b in zip(FIELDS, expected, actual)
                                 if a != b), None) if expected != actual else None
                hit = ((ref, alt), mismatch)
                if self.strategy == "memo" and len(self.cache) < self.cache_max:
                    self.cache[key] = hit
            else:
                self.hits += 1
            state, mismatch = hit
            if mismatch:
                if self.strategy == "prefix":
                    self.prior, self.prefix_states = frames[:i], states
                return Issue(f.id, *mismatch)
            if self.strategy == "prefix":
                states.append(state)
        if self.strategy == "prefix":
            self.prior, self.prefix_states = frames, states
        return None


def shrink(frames, oracle, cap=2048):
    """Frame deletion only. The first differing frame, field and values must stay."""
    if cap < 1:
        raise ValueError("cap must include the initial check")
    start = oracle.trials
    issue = oracle.check(frames)
    if issue is None:
        return Outcome(frames, None, "clean")
    # The suffix after the first mismatch cannot affect deterministic replay.
    frames = frames[:next(i for i, f in enumerate(frames) if f.id == issue.frame) + 1]
    n = 2
    while frames:
        size = (len(frames) + n - 1) // n
        for at in range(0, len(frames), size):
            if oracle.trials - start == cap:
                return Outcome(frames, issue, "budget")
            candidate = frames[:at] + frames[at + size:]
            if oracle.check(candidate) == issue:
                frames = candidate
                n = max(2, n - 1)
                break
        else:
            if size == 1:
                break
            n = min(len(frames), n * 2)
    return Outcome(frames, issue, "one-minimal")


def trace(case):
    if case == "capture":
        cycle = ((16, "O", False), (50, "", False), (250, "", False),
                 (16, "P", False), (300, "", False), (16, "", True))
        actions = cycle * 1365 + ((16, "O", False), (33, "O", False),
                                  (340, "", True), (16, "", True))
    elif case == "dense":
        actions = ((0, "O", False),) * 2 + ((1, "", False),) * 299 + ((1, "", True),)
    elif case == "clean-unique":
        actions = tuple((i, "", bool(i % 2)) for i in range(8194))
    else:
        raise ValueError("unknown case")
    return tuple(Frame(i, *f) for i, f in enumerate(actions))


def fixture_control():
    """Only the dolly half of the fixed transition schedule; no engine code."""
    frames, mismatches = 0, 0
    for i in range(192):
        k = i % 6
        if k >= 3:
            continue
        oracle = Replay(initial=State("O" if k == 1 else "P", 6 | (i % 2 == 0)))
        sample = tuple(Frame(f, 40, ("O" if k == 0 else "P") if f == 0 else "")
                       for f in range(12))
        mismatches += int(oracle.check(sample) is not None)
        frames += len(sample)
    return frames, mismatches


def parse(path):
    rows = json.loads(Path(path).read_text())
    if not isinstance(rows, list):
        raise ValueError("expected a list of [id, milliseconds, target, drag] rows")
    frames = tuple(Frame(*r) for r in rows)
    previous = -1
    for f in frames:
        if (type(f.id) is not int or f.id <= previous or type(f.ms) is not int
                or f.ms < 0 or f.target not in ("", "P", "O") or type(f.drag) is not bool):
            raise ValueError(f"invalid frame: {f}")
        previous = f.id
    return frames


def verify_outcome(original, result):
    assert Replay().check(original) == result.issue
    assert Replay().check(result.frames) == result.issue
    if result.status == "one-minimal":
        assert all(Replay().check(result.frames[:i] + result.frames[i + 1:]) != result.issue
                   for i in range(len(result.frames)))


def benchmark(repeat):
    print("FIXED_DOLLY_CONTROL rows=%d divergence=%d" % fixture_control())
    for case in ("capture", "dense", "clean-unique"):
        frames = trace(case)
        timings = {kind: [] for kind in ("one-shot", "prefix", "memo")}
        snapshots = {}
        for iteration in range(repeat):
            order = list(timings)
            for kind in order[iteration % 3:] + order[:iteration % 3]:
                t0 = perf_counter_ns()
                oracle = Replay("cold" if kind == "one-shot" else kind)
                if kind == "one-shot":
                    issue = oracle.check(frames)
                    result = Outcome(frames, issue, "unreduced" if issue else "clean")
                else:
                    result = shrink(frames, oracle)
                elapsed = perf_counter_ns() - t0
                timings[kind].append(elapsed)
                snapshot = (result, oracle.trials, oracle.steps, oracle.hits, len(oracle.cache))
                assert snapshots.setdefault(kind, snapshot) == snapshot
        baseline = snapshots["one-shot"][0]
        assert baseline.issue == snapshots["prefix"][0].issue
        assert snapshots["prefix"][0] == snapshots["memo"][0]
        assert snapshots["prefix"][1] == snapshots["memo"][1]
        verify_outcome(frames, snapshots["memo"][0])
        print(f"CASE {case} input={len(frames)} first={baseline.issue}")
        for kind, (result, trials, steps, hits, entries) in snapshots.items():
            median_ms = statistics.median(timings[kind]) / 1e6
            print(f"  {kind:8} median_ms={median_ms:.3f} runs={repeat} frames={len(result.frames)}"
                  f" trials={trials} lane_steps={steps} hits={hits} cache={entries} {result.status}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    bench = sub.add_parser("bench")
    bench.add_argument("--repeat", type=int, default=9)
    sub.add_parser("demo")
    export = sub.add_parser("capture")
    export.add_argument("case", choices=("capture", "dense", "clean-unique"))
    replay = sub.add_parser("replay")
    replay.add_argument("file")
    replay.add_argument("--cap", type=int, default=2048)
    args = parser.parse_args()
    if args.command == "bench":
        if args.repeat < 1:
            parser.error("--repeat must be positive")
        benchmark(args.repeat)
    elif args.command == "capture":
        print(json.dumps(trace(args.case)))
    else:
        frames = trace("capture") if args.command == "demo" else parse(args.file)
        oracle = Replay("memo")
        result = shrink(frames, oracle, getattr(args, "cap", 2048))
        print(json.dumps({"first": result.issue._asdict() if result.issue else None,
                          "status": result.status, "trials": oracle.trials,
                          "frames": result.frames}, separators=(",", ":")))


if __name__ == "__main__":
    main()
