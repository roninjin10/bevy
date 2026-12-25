import unittest

from inspector import (Changes, COMPONENTS, DISABLED, ENGINES, HIDDEN,
                       OBSERVER, PROBES, RESOURCE, WIDTH, batches, fixture_plan, world)


class InspectorTests(unittest.TestCase):
    def test_step_and_generation_negative_control(self):
        lamp, pose = COMPONENTS["Lamp"], COMPONENTS["Pose"]
        for cls in ENGINES:
            with self.subTest(engine=cls.__name__):
                x = cls([(1, lamp, 0), (1, lamp, 0), (1, lamp | pose, 0), None])
                x.apply([(3, (1, lamp, DISABLED)), (2, (1, lamp, 0)),
                         (0, None), (0, (4097, lamp, 0)), (1, (1, lamp, HIDDEN))])
                q = fixture_plan("Lamp !Pose")
                entered, left = x.query(q, 2)
                self.assertEqual(entered, Changes(3, ((0, 4097), (2, 1))))
                self.assertEqual(left, Changes(2, ((0, 1), (1, 1))))
                self.assertEqual(x.query(q, 0), (Changes(3, ()), Changes(2, ())))
                # An index-only before/after diff would omit both handles at slot 0.
                self.assertNotEqual(x.query(q, 10), (Changes(2, ((2, 1), (3, 1))),
                                                     Changes(1, ((1, 1),))))
                x.mark()
                self.assertEqual(x.query(q, 1), (Changes(0, ()), Changes(0, ())))

    def test_net_zero_and_post_mark_query(self):
        lamp = COMPONENTS["Lamp"]
        for cls in ENGINES:
            x = cls([None] * (WIDTH + 1))
            x.apply([(WIDTH, (8, lamp, RESOURCE)), (0, (1, lamp, OBSERVER))])
            x.apply([(1, (1, lamp, 0)), (1, None)])
            self.assertEqual(x.query(fixture_plan("IsResource Lamp"), 500),
                             (Changes(1, ((WIDTH, 8),)), Changes(0, ())))
            self.assertEqual(x.query(fixture_plan("Observer Lamp"), 500),
                             (Changes(1, ((0, 1),)), Changes(0, ())))
            self.assertEqual(x.query(fixture_plan("Lamp"), 500),
                             (Changes(0, ()), Changes(0, ())))
            x.mark()
            x.apply([(WIDTH, (8, lamp, RESOURCE | HIDDEN))])
            self.assertEqual(x.query(fixture_plan("IsResource Lamp"), 500),
                             (Changes(0, ()), Changes(1, ((WIDTH, 8),))))

    def test_differential_trace(self):
        rows = world(WIDTH * 2 + 1, 12)
        engines = [cls(rows) for cls in ENGINES]
        for i, events in enumerate(batches(rows, 283, 72, 13)):
            for x in engines:
                x.apply(events)
            for text in PROBES:
                for cap in (0, 1, 500, len(rows)):
                    q = fixture_plan(text)
                    results = [x.query(q, cap) for x in engines]
                    self.assertEqual(results[0], results[1])
                    self.assertEqual(results[0], results[2])
            if i in (3, 8):
                for x in engines:
                    x.mark()

    def test_fixture_syntax_is_not_silently_accepted(self):
        for text in ("", "Lamp !Lamp", "Unknown", "!"):
            with self.assertRaises(ValueError):
                fixture_plan(text)


if __name__ == "__main__":
    unittest.main()
