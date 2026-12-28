import random
from dataclasses import replace

import hunt as h


def run():
    assert h.demo() == (2, 2, "ApplyInput", 7, 48, -9), "transient writer witness"
    frames = h.demo_frames()
    replay = h.record(frames, 8, True, 2)
    journal = h.journal(frames, 8, True)
    assert h.find(replay, 7, start=2, end=3) == h.demo()
    assert h.find(replay, 7, end=2) is None
    assert h.find(replay, 7, start=3) is None
    assert h.find(replay, 6) is None
    assert h.search_journal(journal, 8, 7) == h.demo()
    assert h.search_journal(journal, 8, 6) is None
    assert h.live(frames, 8, True, 7, frame_only=True) is None
    assert h.find(h.record([], 8, True, 2), 0) is None

    for broken in (replace(replay, inputs=replay.inputs[:-1]),
                   replace(replay, snapshots=replay.snapshots[:-1]),
                   replace(replay, snapshots=replay.snapshots[:-1] +
                           bytes([replay.snapshots[-1] ^ 1]))):
        try:
            h.find(broken, 7)  # Includes a hit; must validate before returning it.
        except ValueError:
            pass
        else:
            raise AssertionError("invalid capture must not produce a witness")

    # Limits of endpoint validation: changing a transient input can preserve
    # every checkpoint. Correctness requires faithful capture of all inputs.
    quiet = h.record(frames[:2] + [(3, 2, 7, 0)] + frames[3:], 8, True, 2)
    assert quiet.snapshots == replay.snapshots
    assert h.find(replace(replay, inputs=quiet.inputs), 7) is None

    rng = random.Random(4284)
    f = [(ticks, rng.randrange(ticks + 1), rng.randrange(18),
          rng.randrange(-24, 24)) for ticks in (rng.randrange(8) for _ in range(81))]
    comparisons = 0
    for dense in (True, False):
        j = h.journal(f, 18, dense)
        for interval in (1, 7, 32):
            r = h.record(f, 18, dense, interval)
            for entity in range(18):
                for limit in (-12, 0, 25):
                    truth = h.live(f, 18, dense, entity, limit)
                    assert h.find(r, entity, limit) == h.search_journal(j, 18, entity, limit) == truth
                    comparisons += 1
    print(f"PASS golden witness, bounded seek, empty/no-hit, frame-only miss, "
          f"corruption controls, transient endpoint limitation; {comparisons} full-hunt comparisons")


if __name__ == "__main__":
    run()
