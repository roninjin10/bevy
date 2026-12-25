import json
import random
import tempfile
import unittest
from pathlib import Path

from replay import Frame, Issue, Replay, State, fixture_control, parse, shrink, step, trace, verify_outcome


class ReplayTests(unittest.TestCase):
    def test_late_retarget_can_leave_pan_disabled(self):
        frames = (Frame(1, 16, "O"), Frame(5, 33, "O"), Frame(8, 340, "", True))
        issue = Issue(8, "flags", 15, 1)
        self.assertEqual(Replay().check(frames), issue)
        self.assertIsNone(Replay(mutant=False).check(frames))
        self.assertIsNone(Replay().check(frames[:1] + frames[2:]))
        self.assertIsNone(Replay().check(frames[:2] + (frames[2]._replace(ms=299),)))
        self.assertEqual(Replay().check(frames[:2] + (frames[2]._replace(ms=300),)), issue)
        self.assertEqual(step(State("P", 0, 300, "O", 7), 300, "", True, False)[1],
                         (15, 1, 1))
        self.assertEqual(step(State("P", 0, 300, "O", 0), 300, "", True, True)[1],
                         (1, 1, 0))

    def test_cache_does_not_reuse_a_frame_id_or_skip_first_mismatch(self):
        oracle = Replay("memo")
        base = (Frame(1, 0, "O"), Frame(2, 0, "O"), Frame(9, 300))
        for earlier in (9, 5):
            frames = base[:2] + (Frame(earlier, 300), Frame(10, 400))
            self.assertEqual(oracle.check(frames), Issue(earlier, "flags", 15, 1))
        self.assertGreater(oracle.hits, 0)

    def test_budget_counts_calls_not_the_cap(self):
        frames = trace("capture")
        for cap in (1, 2, 5, 2048):
            oracle = Replay("memo")
            result = shrink(frames, oracle, cap)
            self.assertEqual(Replay().check(result.frames), result.issue)
            if cap < 6:
                self.assertEqual((result.status, oracle.trials), ("budget", cap))
            else:
                self.assertEqual(result.status, "one-minimal")
                self.assertLess(oracle.trials, cap)
        oracle = Replay("memo", mutant=False)
        self.assertEqual(shrink(frames, oracle).status, "clean")
        self.assertEqual(oracle.trials, 1)

    def test_incremental_matches_cold_across_edits_and_tiny_cache(self):
        rng = random.Random(4278)
        for mask in (0, 5, 7):
            initial = State(mask=mask)
            for mutant in (False, True):
                cold = Replay(initial=initial, mutant=mutant)
                prefix = Replay("prefix", initial, mutant)
                memo = Replay("memo", initial, mutant, cache_max=3)
                for _ in range(40):
                    frames = tuple(Frame(i, rng.choice((0, 1, 16, 299, 300, 700)),
                                         rng.choice(("", "", "P", "O")), bool(rng.getrandbits(1)))
                                   for i in range(rng.randrange(70)))
                    for edited in (frames, frames[:3] + frames[7:], frames[:-1], frames[::2]):
                        expected = cold.check(edited)
                        self.assertEqual(prefix.check(edited), expected)
                        self.assertEqual(memo.check(edited), expected)
                self.assertLessEqual(len(memo.cache), 3)

    def test_small_result_and_fixed_control(self):
        original = trace("capture")
        outcome = shrink(original, Replay("memo"))
        verify_outcome(original, outcome)
        self.assertEqual(len(outcome.frames), 3)
        self.assertEqual(fixture_control(), (1152, 0))

    def test_capture_file(self):
        with tempfile.TemporaryDirectory() as d:
            p = Path(d) / "capture.json"
            p.write_text(json.dumps(trace("dense")))
            self.assertEqual(parse(p), trace("dense"))
            p.write_text('[[2,0,"",false],[2,0,"O",false]]')
            with self.assertRaises(ValueError):
                parse(p)


if __name__ == "__main__":
    unittest.main()
