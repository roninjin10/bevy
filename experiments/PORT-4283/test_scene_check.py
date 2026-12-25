import random
import unittest
from dataclasses import replace

from scene_check import bsn_source, capture, compare, fixture, legacy, modify, packed


class SceneProtocolTests(unittest.TestCase):
    def test_exact_known_order_both_paths(self):
        scene = ((None, "Root"), (0, "Left"), (1, "Tip"), (0, "Right"))
        for queue in (False, True):
            ref, peer = capture(scene, queue), capture(scene, queue, True)
            self.assertEqual([ref.world[i].key for i in ref.ready], [2, 1, 3, 0])
            self.assertTrue(set(ref.world).isdisjoint(peer.world))
            self.assertEqual(ref.world[ref.ready[0]].parent, ref.ready[1])
            self.assertIsNone(compare(ref, peer))
            self.assertEqual(packed(ref), packed(peer))
            self.assertEqual(legacy(bsn_source(ref), ref), legacy(bsn_source(ref), peer))

    def test_empty(self):
        ref = capture((), True)
        self.assertIsNone(compare(ref, capture((), True, True)))
        self.assertEqual(legacy(bsn_source(ref), ref), b"\2\0[]\0\0")

    def test_random_forests(self):
        rng = random.Random(4283)
        for trial in range(128):
            count = rng.randrange(1, 45)
            scene = tuple((None if not i or not rng.randrange(4) else rng.randrange(i),
                           rng.choice(("Room", "Lamp", "Lamp"))) for i in range(count))
            ref, peer = capture(scene, bool(trial % 2)), capture(scene, bool(trial % 2), True)
            self.assertIsNone(compare(ref, peer))
            self.assertEqual(packed(ref), packed(peer))
            source = bsn_source(ref)
            self.assertEqual(legacy(source, ref), legacy(source, peer))
            i = rng.randrange(count)
            bad = modify(peer, peer.ready[i], name="Other")
            self.assertEqual((compare(ref, bad).rank, compare(ref, bad).field), (i, "name"))
            self.assertNotEqual(packed(ref), packed(bad))
            self.assertNotEqual(legacy(source, ref), legacy(source, bad))

    def test_rank_boundary(self):
        scene = fixture("rank")
        ok, overflow = capture(scene[:-1]), capture(scene)
        self.assertTrue(legacy(bsn_source(ok), ok))
        with self.assertRaisesRegex(OverflowError, "relationship rank"):
            legacy(bsn_source(overflow), overflow)
        self.assertIsNone(compare(overflow, capture(scene, peer=True)))

    def test_legacy_source_boundary(self):
        ref = capture(())
        self.assertEqual(len(legacy(b"x" * 65535, ref)), 65539)
        with self.assertRaisesRegex(OverflowError, "source block"):
            legacy(b"x" * 65536, ref)

    def test_duplicate_display_name_false_pass(self):
        scene = ((None, "Room"), (0, "Lamp"), (None, "Room"), (2, "Lamp"))
        ref, peer = capture(scene, True), capture(scene, True, True)
        swap = replace(peer, ready=peer.ready[2:] + peer.ready[:2])
        self.assertEqual(legacy(bsn_source(ref), ref), legacy(bsn_source(ref), swap))
        self.assertNotEqual(packed(ref), packed(swap))
        d = compare(ref, swap)
        self.assertEqual((d.rank, d.field, d.expected, d.actual), (0, "key", 1, 3))

    def test_negative_controls(self):
        scene = ((None, "Room"), (0, "Lamp"), (0, "Lamp"))
        ref, peer = capture(scene, True), capture(scene, True, True)
        a, b, root = peer.ready
        faults = [
            ("phase", replace(peer, phases=(("enqueue", 1), ("flush/applied", 2)))),
            ("key", replace(peer, ready=(a, a, root))),
            ("length", replace(peer, ready=(a, b))),
            ("parent", modify(peer, a, parent=None)),
            ("child_count", modify(peer, root, children=(a,))),
            ("children[0]", modify(peer, root, children=(b, a))),
        ]
        for field, bad in faults:
            with self.subTest(field=field):
                self.assertEqual(compare(ref, bad).field, field)
                self.assertNotEqual(packed(ref), packed(bad))


if __name__ == "__main__":
    unittest.main()
