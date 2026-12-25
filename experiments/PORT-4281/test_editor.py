import unittest

from editor import Engine, MODES, TEXT, SCALE


class EditorTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.engine = Engine()
        cls.addClassCleanup(cls.engine.__exit__, None, None, None)

    def test_latin_and_empty(self):
        for mode in MODES:
            with self.subTest(mode=mode):
                with self.engine.layout(mode, 'abc') as v:
                    x, = v.caret(1)
                    self.assertLess(v.caret(0)[0], x)
                    self.assertEqual(v.hit(x + SCALE), 1)
                    self.assertEqual(len(v.selection(0, 2)), 1)
                    self.assertEqual(v.doc.backspace(2), 'ac')
                with self.engine.layout(mode, '') as v:
                    self.assertEqual((v.hit(0), v.caret(0), v.selection(0, 0)), (0, (0,), ()))

    def test_bidi_geometry_and_ltr_negative_control(self):
        for mode in MODES:
            with self.subTest(mode=mode), self.engine.layout(mode, TEXT) as v:
                left, right = [v.selection(a, b)[0][0] for a, b in [(3, 5), (5, 7)]]
                self.assertEqual(v.doc.replace(1, 5, 'X'), 'AXב CD')
                self.assertEqual(v.selection(1, 5), v.selection(5, 1))
                if mode == MODES[0]:
                    self.assertLess(left, right)  # wrong: logical order leaked into the display
                    self.assertEqual(len(v.selection(1, 5)), 1)
                    self.assertEqual(len(v.caret(3)), 1)
                else:
                    self.assertLess(right, left)
                    first, second = v.selection(1, 5)
                    self.assertLess(first[1], second[0])
                    self.assertEqual((first[1], second[1]), v.caret(3))
                    # Left quarter of visual bet maps to its logical end (byte 7).
                    a, b = v.selection(5, 7)[0]
                    hit = v.hit(a + (b - a) // 4)
                    self.assertEqual(hit, 7)
                    edited = v.doc.backspace(hit)
                    self.assertEqual(edited, 'AB א CD')
                    with self.engine.layout(mode, edited) as new:
                        self.assertEqual(len(new.selection(1, 3)), 1)

    def test_numbers_stay_ltr_inside_rtl(self):
        for mode in MODES[1:]:
            with self.subTest(mode=mode), self.engine.layout(mode, 'a אב12 Z') as v:
                starts = [v.selection(a, b)[0][0] for a, b in [(6, 7), (7, 8), (4, 6), (2, 4)]]
                self.assertEqual(starts, sorted(set(starts)))

    def test_combining_grapheme_and_rejected_interior_bytes(self):
        for mode in MODES:
            with self.subTest(mode=mode), self.engine.layout(mode, 'Ae\u0301ב') as v:
                self.assertEqual(v.doc.stops, (0, 1, 4, 6))
                self.assertEqual(v.doc.backspace(4), 'Aב')
                for invalid in (2, 3):
                    with self.assertRaises(ValueError):
                        v.caret(invalid)
                    with self.assertRaises(ValueError):
                        v.doc.replace(invalid, 4, 'X')

    def test_joining_and_nominal_negative_controls(self):
        for mode in MODES:
            with self.subTest(mode=mode), self.engine.layout(mode, 'ب') as isolated:
                lone, = isolated.glyphs()
                self.assertLess(lone, 0x10000000, 'Arabic font unavailable')
                with self.engine.layout(mode, 'بب') as pair:
                    ids = pair.glyphs()
                    self.assertEqual(len(ids), 2)
                    self.assertTrue(all(0 < x < 0x10000000 for x in ids))
                    if mode == MODES[2]:
                        self.assertNotIn(lone, ids)
                        self.assertNotEqual(*ids)
                    else:
                        self.assertEqual(ids, (lone, lone))

    def test_reject_out_of_scope_text(self):
        for text in ['a\nb', 'a\u202eb', 'a\u2067b']:
            with self.subTest(text=text), self.assertRaises(ValueError):
                with self.engine.layout(MODES[2], text):
                    self.fail('unexpected layout')


if __name__ == '__main__':
    unittest.main()
