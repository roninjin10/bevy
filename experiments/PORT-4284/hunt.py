"""Offline CPU slice of a reverse watchpoint for a deterministic ECS schedule."""
from array import array
from dataclasses import dataclass
from statistics import median
from struct import Struct
from time import perf_counter_ns
import platform
import sys

INPUT = Struct("<BBHh")  # fixed count, command pass, entity, energy
EVENT = Struct("<IBBH")  # frame, pass, writer, lane (ALL for dense)
I16 = Struct("=h")       # native endian, same-machine prototype
ALL = 65535
NAMES = ("Integrate", "ApplyInput", "Clamp")
assert array("h").itemsize == I16.size


def initial(width):
    return array("h", (32 + i % 32 for i in range(width)))


def advance(world, frame, data, dense, observe=None):
    """Stable FixedUpdate chain, then an Update that normalizes energy."""
    ticks, command, entity, value = data
    for fixed in range(ticks):
        delta = 1 + (frame + fixed) % 4
        if dense:
            for i, old in enumerate(world):
                world[i] = (old + delta) & 127
            lane = ALL
        else:
            lane = (frame + fixed) % len(world)
            world[lane] = (world[lane] + delta) & 127
        if observe is not None:
            observe(frame, fixed, 0, lane, world)
        if fixed == command:
            world[entity] = value
            if observe is not None:
                observe(frame, fixed, 1, entity, world)
    world[entity] = max(0, world[entity])
    if observe is not None:
        observe(frame, ticks, 2, entity, world)


class Watch:
    def __init__(self, entity, limit, before):
        self.entity, self.limit, self.before = entity, limit, before
        self.hit = None

    def sample(self, frame, fixed, writer, value):
        if self.hit is None and self.before >= self.limit > value:
            self.hit = (frame, fixed, NAMES[writer], self.entity, self.before, value)
        self.before = value

    def observe(self, frame, fixed, writer, lane, world):
        if lane == ALL or lane == self.entity:
            self.sample(frame, fixed, writer, world[self.entity])


def plain(frames, width, dense):
    world = initial(width)
    for frame, data in enumerate(frames):
        advance(world, frame, data, dense)


def live(frames, width, dense, entity, limit=0, frame_only=False):
    """Optimistic stepping model: preselected watch; no pause/UI latency."""
    world = initial(width)
    watch = Watch(entity, limit, world[entity])
    for frame, data in enumerate(frames):
        advance(world, frame, data, dense, None if frame_only else watch.observe)
        if frame_only:
            watch.sample(frame, data[0], 2, world[entity])
    return watch.hit


def journal(frames, width, dense):
    """Exact all-lane write journal; dense rows are copied in bulk."""
    world = initial(width)
    out = bytearray()

    def emit(frame, fixed, writer, lane, state):
        out.extend(EVENT.pack(frame, fixed, writer, lane))
        out.extend(state.tobytes() if lane == ALL else I16.pack(state[lane]))

    for frame, data in enumerate(frames):
        advance(world, frame, data, dense, emit)
    return bytes(out)


def search_journal(data, width, entity, limit=0):
    watch = Watch(entity, limit, initial(width)[entity])
    pos = 0
    while pos < len(data):
        frame, fixed, writer, lane = EVENT.unpack_from(data, pos)
        pos += EVENT.size
        if lane == ALL or lane == entity:
            offset = pos + (entity * I16.size if lane == ALL else 0)
            watch.sample(frame, fixed, writer, I16.unpack_from(data, offset)[0])
            if watch.hit is not None:
                return watch.hit
        pos += I16.size * (width if lane == ALL else 1)
    return None


@dataclass(frozen=True)
class Replay:
    inputs: bytes
    snapshots: bytes
    width: int
    dense: bool
    interval: int


def record(frames, width, dense, interval):
    if not 0 < width <= ALL or interval < 1:
        raise ValueError("invalid replay layout")
    world = initial(width)
    inputs = bytearray()
    snapshots = bytearray(world.tobytes())
    for frame, data in enumerate(frames, 1):
        ticks, command, entity, _ = data
        if not (0 <= command <= ticks <= 255 and 0 <= entity < width):
            raise ValueError("invalid stimulus")
        inputs.extend(INPUT.pack(*data))
        advance(world, frame - 1, data, dense)
        if frame % interval == 0 or frame == len(frames):
            snapshots.extend(world.tobytes())
    return Replay(bytes(inputs), bytes(snapshots), width, dense, interval)


def find(trace, entity, limit=0, start=0, end=None):
    """Earliest transition in [start,end); validate touched checkpoint blocks."""
    count, tail = divmod(len(trace.inputs), INPUT.size)
    width, interval = trace.width, trace.interval
    if interval < 1 or not 0 <= entity < width <= ALL:
        raise ValueError("invalid replay layout")
    size = width * I16.size
    if tail or len(trace.snapshots) != (1 + (count + interval - 1) // interval) * size:
        raise ValueError("incomplete trace")
    end = count if end is None else end
    if not 0 <= start <= end <= count:
        raise ValueError("invalid hunt interval")
    if start == end:
        return None

    block = start // interval
    world = array("h")
    world.frombytes(trace.snapshots[block * size:(block + 1) * size])
    while block * interval < end:
        last = min(count, (block + 1) * interval)
        watch = Watch(entity, limit, world[entity])
        for frame in range(block * interval, last):
            data = INPUT.unpack_from(trace.inputs, frame * INPUT.size)
            ticks, command, lane, _ = data
            if command > ticks or lane >= width:
                raise ValueError(f"invalid stimulus at frame {frame}")
            looking = start <= frame < end and watch.hit is None
            if looking:
                watch.before = world[entity]
            advance(world, frame, data, trace.dense, watch.observe if looking else None)
        expected = trace.snapshots[(block + 1) * size:(block + 2) * size]
        if world.tobytes() != expected:
            raise ValueError(f"replay diverged by frame {last}")
        if watch.hit is not None:
            return watch.hit
        block += 1
    return None


def demo_frames():
    return [(1, 1, 7, 0), (0, 0, 7, 0), (3, 2, 7, -9), (1, 1, 7, 0)]


def demo():
    return find(record(demo_frames(), 8, True, 2), 7)


def fixture(n, width, fault_frame=None, hitch=False):
    watch = width - 1
    frames = []
    for frame in range(n):
        ticks = 24 if hitch and frame % 11 == 0 else 1 + (frame % 3)
        if frame == fault_frame:
            frames.append((ticks, ticks - 1, watch, -9))
        else:
            frames.append((ticks, frame % ticks, frame % width, frame % 127))
    return frames


def ms(fn, samples=5):
    fn()
    elapsed = []
    for _ in range(samples):
        start = perf_counter_ns()
        fn()
        elapsed.append((perf_counter_ns() - start) / 1e6)
    return round(median(elapsed), 3)


def bench():
    print("python", platform.python_version(), platform.machine(), "warmup=1 samples=5 median_ms")
    for name, n, width, fault, hitch, dense in (
        ("steady", 240, 256, 197, False, True),
        ("fixed-hitch", 240, 1024, 220, True, True),
        ("sparse-no-hit", 240, 1024, None, True, False),
    ):
        f = fixture(n, width, fault, hitch)
        entity = width - 1
        r, j = record(f, width, dense, 32), journal(f, width, dense)
        witness = live(f, width, dense, entity)
        assert witness == search_journal(j, width, entity) == find(r, entity)
        assert (witness[:4] if witness else None) == (
            (fault, f[fault][0] - 1, "ApplyInput", entity) if fault is not None else None)
        assert live(f, width, dense, entity, frame_only=True) is None
        print(name, "frames", n, "fixed_passes", sum(x[0] for x in f), "lanes", width,
              "hit", witness)
        print("  capture_ms plain/live_step/journal/replay:",
              ms(lambda: plain(f, width, dense)), ms(lambda: live(f, width, dense, entity)),
              ms(lambda: journal(f, width, dense)), ms(lambda: record(f, width, dense, 32)))
        print("  retained_payload_bytes journal/replay:", len(j), len(r.inputs) + len(r.snapshots))
        print("  full_hunt_ms journal/replay:",
              ms(lambda: search_journal(j, width, entity)), ms(lambda: find(r, entity)))
        if fault is not None:
            assert find(r, entity, start=fault, end=fault + 1) == witness
            print("  replay_one_frame_hunt_ms:", ms(lambda: find(r, entity, start=fault, end=fault + 1)))


if __name__ == "__main__":
    if sys.argv[1:] == ["bench"]:
        bench()
    elif sys.argv[1:] == ["demo"]:
        print("post-capture first invalid energy write:", demo())
        print("frame-end-only observation:", live(demo_frames(), 8, True, 7, frame_only=True))
    else:
        raise SystemExit("usage: python3 hunt.py {demo|bench}")
