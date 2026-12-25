"""Offline single-line editor experiment. Geometry is in Pango units (1/1024 px)."""
import argparse
from bisect import bisect_left
from contextlib import contextmanager
import ctypes as C
from ctypes.util import find_library
import json
from math import ceil
from statistics import median
from time import perf_counter_ns

I, U, V, S, D, B, P = C.c_int, C.c_uint32, C.c_void_p, C.c_char_p, C.c_double, C.byref, C.POINTER
SCALE = 1024
MODES = ('nominal-ltr', 'nominal-bidi', 'shaped-bidi')
TEXT = 'AB אב CD'
MIXED = 'Status: אב 12 | مرحبا | cafe\u0301 | ready'
DENSE = ('A אב12 بب e\u0301 | ' * 40).rstrip()


class Rect(C.Structure):
    _fields_ = [(name, I) for name in ('x', 'y', 'width', 'height')]


class Glyph(C.Structure):
    _fields_ = [('id', U), ('geometry', I * 3), ('attr', U)]


class GlyphString(C.Structure):
    _fields_ = [('count', I), ('glyphs', P(Glyph))]


class GlyphItem(C.Structure):
    _fields_ = [('item', V), ('string', P(GlyphString))]


def api(library, prefix, spec):
    soname = find_library(library)
    if not soname:
        raise RuntimeError(f'missing system library: {library}')
    lib = C.CDLL(soname)
    result = type('API', (), {})()
    for name, ret, *args in spec:
        fn = getattr(lib, prefix + name)
        fn.restype, fn.argtypes = ret, args
        setattr(result, name, fn)
    return result


class Engine:
    def __init__(self):
        self.p = api('pango-1.0', 'pango_', [
            ('version_string', S), ('font_map_create_context', V, V),
            ('context_set_base_dir', None, V, I), ('font_description_from_string', V, S),
            ('font_description_free', None, V), ('get_log_attrs', None, S, I, I, V, P(U), I),
            ('layout_new', V, V), ('layout_set_auto_dir', None, V, I),
            ('layout_set_single_paragraph_mode', None, V, I),
            ('layout_set_font_description', None, V, V), ('layout_set_text', None, V, S, I),
            ('layout_get_size', None, V, P(I), P(I)),
            ('layout_get_cursor_pos', None, V, I, P(Rect), P(Rect)),
            ('layout_get_line_readonly', V, V, I),
            ('layout_line_get_x_ranges', None, V, I, I, P(P(I)), P(I)),
            ('layout_xy_to_index', I, V, I, I, P(I), P(I)),
            ('layout_get_iter', V, V), ('layout_iter_get_run_readonly', P(GlyphItem), V),
            ('layout_iter_next_run', I, V), ('layout_iter_free', None, V),
        ])
        self.pc = api('pangocairo-1.0', 'pango_cairo_', [
            ('font_map_get_default', V), ('context_set_resolution', None, V, D),
            ('show_layout', None, V, V),
        ])
        self.g = api('glib-2.0', 'g_', [('free', None, V)])
        self.obj = api('gobject-2.0', 'g_object_', [('unref', None, V)])
        self.f = api('fribidi', 'fribidi_', [
            ('get_bidi_type', U, U),
            ('log2vis', C.c_uint8, P(U), I, P(U), P(U), P(I), P(I), P(C.c_uint8)),
        ])
        self.context = self.p.font_map_create_context(self.pc.font_map_get_default())
        self.p.context_set_base_dir(self.context, 0)  # PANGO_DIRECTION_LTR
        self.pc.context_set_resolution(self.context, 96)
        self.font = self.p.font_description_from_string(b'DejaVu Sans 16')
        self.tiles = {}

    def __enter__(self):
        return self

    def __exit__(self, *_):
        for ptr, _ in self.tiles.values():
            self.obj.unref(ptr)
        self.p.font_description_free(self.font)
        self.obj.unref(self.context)

    def native(self, data):
        ptr = self.p.layout_new(self.context)
        self.p.layout_set_auto_dir(ptr, 0)
        self.p.layout_set_single_paragraph_mode(ptr, 1)
        self.p.layout_set_font_description(ptr, self.font)
        self.p.layout_set_text(ptr, data, len(data))
        return ptr

    def tile(self, text):
        if text not in self.tiles:
            ptr = self.native(text.encode())
            width = I()
            self.p.layout_get_size(ptr, B(width), None)
            self.tiles[text] = ptr, width.value
        return self.tiles[text]

    def order(self, text):
        n = len(text)
        positions, levels = (I * n)(), (C.c_uint8 * n)()
        base = U(self.f.get_bidi_type(ord('A')))
        if n and not self.f.log2vis((U * n)(*map(ord, text)), n, B(base),
                                    None, positions, None, levels):
            raise RuntimeError('FriBidi did not resolve the line')
        return positions, levels

    @contextmanager
    def layout(self, mode, text):
        if mode not in MODES:
            raise ValueError('unknown backend')
        doc = Document(self, text)
        view = Shaped(self, doc) if mode == MODES[2] else Nominal(self, doc, mode == MODES[1])
        try:
            yield view
        finally:
            view.close()

    def glyph_ids(self, ptr):
        it = self.p.layout_get_iter(ptr)
        try:
            ids = []
            while True:
                run = self.p.layout_iter_get_run_readonly(it)
                if run:
                    s = run.contents.string.contents
                    ids.extend(s.glyphs[i].id for i in range(s.count))
                if not self.p.layout_iter_next_run(it):
                    return tuple(ids)
        finally:
            self.p.layout_iter_free(it)


class Document:
    def __init__(self, engine, text):
        if any(ord(c) < 32 or 0x7f <= ord(c) < 0xa0 or ord(c) in
               (*range(0x2028, 0x202f), *range(0x2066, 0x206a)) for c in text):
            raise ValueError('only unwrapped text without explicit bidi formatting')
        self.text, self.data, self.offsets = text, text.encode(), [0]
        for c in text:
            self.offsets.append(self.offsets[-1] + len(c.encode()))
        bits = (U * len(self.offsets))()
        engine.p.get_log_attrs(self.data, len(self.data), 0, None, bits, len(bits))
        self.breaks = [i for i, mask in enumerate(bits) if mask & 16]  # is_cursor_position
        self.stops = tuple(self.offsets[i] for i in self.breaks)

    def stop(self, byte):
        i = bisect_left(self.stops, byte)
        if i == len(self.stops) or self.stops[i] != byte:
            raise ValueError(f'not a grapheme boundary: {byte}')
        return i

    def span(self, a, b):
        self.stop(a)
        self.stop(b)
        return min(a, b), max(a, b)

    def replace(self, a, b, text):
        lo, hi = self.span(a, b)
        return (self.data[:lo] + text.encode() + self.data[hi:]).decode()

    def backspace(self, byte):
        i = self.stop(byte)
        return self.replace(self.stops[max(i - 1, 0)], byte, '')


def merge(intervals):
    result = []
    for a, b in sorted((min(x, y), max(x, y)) for x, y in intervals if x != y):
        if result and a <= result[-1][1]:
            result[-1] = (result[-1][0], max(b, result[-1][1]))
        else:
            result.append((a, b))
    return tuple(result)


class Nominal:
    def __init__(self, engine, doc, bidi):
        self.engine, self.doc, self.cells = engine, doc, []
        breaks = list(zip(doc.breaks, doc.breaks[1:]))
        if bidi:
            positions, levels = engine.order(doc.text)
            breaks.sort(key=lambda pair: min(positions[pair[0]:pair[1]]))
        x = 0
        self.edges = {0: {0}} if not breaks else {}
        for a, b in breaks:
            ptr, width = engine.tile(doc.text[a:b])
            lo, hi = doc.offsets[a], doc.offsets[b]
            rtl = bidi and levels[a] % 2
            left, right = (hi, lo) if rtl else (lo, hi)
            self.cells.append((lo, hi, left, right, x, x + width, ptr))
            self.edges.setdefault(left, set()).add(x)
            x += width
            self.edges.setdefault(right, set()).add(x)
        self.width = x

    def close(self):
        pass  # cluster layouts belong to Engine

    def caret(self, byte):
        self.doc.stop(byte)
        return tuple(sorted(self.edges[byte]))

    def hit(self, x):
        for _, _, left, right, a, b, _ in self.cells:
            if x <= b:
                return left if 2 * x < a + b else right
        return self.cells[-1][3] if self.cells else 0

    def selection(self, a, b):
        lo, hi = self.doc.span(a, b)
        return merge((x, y) for start, end, _, _, x, y, _ in self.cells
                     if lo <= start and end <= hi)

    def glyphs(self):
        return tuple(g for *_, ptr in self.cells for g in self.engine.glyph_ids(ptr))

    def paint(self, cairo, cr, x, y):
        for _, _, _, _, start, _, ptr in self.cells:
            cairo.move_to(cr, x + start / SCALE, y)
            self.engine.pc.show_layout(cr, ptr)


class Shaped:
    def __init__(self, engine, doc):
        self.engine, self.doc = engine, doc
        self.ptr = engine.native(doc.data)

    def close(self):
        self.engine.obj.unref(self.ptr)

    def caret(self, byte):
        self.doc.stop(byte)
        strong, weak = Rect(), Rect()
        self.engine.p.layout_get_cursor_pos(self.ptr, byte, B(strong), B(weak))
        return tuple(sorted({strong.x, weak.x}))

    def hit(self, x):
        i, trailing = I(), I()
        self.engine.p.layout_xy_to_index(self.ptr, x, 1, B(i), B(trailing))
        j = bisect_left(self.doc.offsets, i.value)
        byte = self.doc.offsets[j + trailing.value]
        self.doc.stop(byte)
        return byte

    def selection(self, a, b):
        lo, hi = self.doc.span(a, b)
        if lo == hi:
            return ()
        line = self.engine.p.layout_get_line_readonly(self.ptr, 0)
        ptr, count = P(I)(), I()
        self.engine.p.layout_line_get_x_ranges(line, lo, hi, B(ptr), B(count))
        try:
            return merge((ptr[2 * i], ptr[2 * i + 1]) for i in range(count.value))
        finally:
            self.engine.g.free(ptr)

    def glyphs(self):
        return self.engine.glyph_ids(self.ptr)

    def paint(self, cairo, cr, x, y):
        cairo.move_to(cr, x, y)
        self.engine.pc.show_layout(cr, self.ptr)


def replay(e, mode, text):
    with e.layout(mode, text) as view:
        stops = view.doc.stops
        anchor, focus = stops[len(stops) // 4], stops[len(stops) * 3 // 4]
        caret = view.caret(anchor)
        spans = view.selection(anchor, focus)
        hit = view.hit(caret[0] + SCALE)
        edited = view.doc.backspace(hit)
    with e.layout(mode, edited) as view:
        # An edit can merge surrounding graphemes. Don't carry stale byte positions.
        last = view.caret(view.doc.stops[-1])
    return len(caret), len(spans), hit, len(edited.encode()), len(last)


def bench(e):
    for label, text in [('latin', 'Inventory: 12 items | press enter'),
                        ('mixed', MIXED), ('alternating', DENSE)]:
        for mode in MODES:
            for _ in range(5):
                replay(e, mode, text)
        times = {mode: [] for mode in MODES}
        outputs = {}
        for i in range(90):
            for mode in MODES[i % 3:] + MODES[:i % 3]:
                start = perf_counter_ns()
                result = replay(e, mode, text)
                times[mode].append((perf_counter_ns() - start) / 1000)
                assert outputs.setdefault(mode, result) == result
        for mode in MODES:
            values = sorted(times[mode])
            print(label, len(text.encode()), mode, 'n=90',
                  f'p50_us={median(values):.1f} p95_us={values[ceil(.95 * len(values)) - 1]:.1f}',
                  'result=', outputs[mode])


def demo(e, png):
    for mode in MODES:
        with e.layout(mode, TEXT) as view:
            print(json.dumps(dict(mode=mode, logical=TEXT, selection=view.selection(1, 5),
                                  caret_at_3=view.caret(3), hit_at_40px=view.hit(40 * SCALE),
                                  after_replace=view.doc.replace(1, 5, 'X')), ensure_ascii=False))
    if not png:
        return
    c = api('cairo', 'cairo_', [
        ('image_surface_create', V, I, I, I), ('create', V, V), ('paint', None, V),
        ('set_source_rgb', None, V, D, D, D), ('rectangle', None, V, D, D, D, D),
        ('fill', None, V), ('move_to', None, V, D, D), ('show_text', None, V, S),
        ('surface_write_to_png', I, V, S), ('destroy', None, V), ('surface_destroy', None, V),
    ])
    surface = c.image_surface_create(0, 350, 250)
    cr = c.create(surface)
    try:
        c.set_source_rgb(cr, 1, 1, 1)
        c.paint(cr)
        for row, mode in enumerate(MODES):
            y = 20 + 75 * row
            with e.layout(mode, TEXT) as view, e.layout(mode, 'بب') as arabic:
                c.set_source_rgb(cr, .12, .12, .12)
                c.move_to(cr, 20, y)
                c.show_text(cr, mode.encode())
                c.set_source_rgb(cr, .66, .82, 1)
                for a, b in view.selection(1, 5):
                    c.rectangle(cr, 20 + a / SCALE, y + 8, (b - a) / SCALE, 27)
                c.fill(cr)
                c.set_source_rgb(cr, .12, .12, .12)
                view.paint(c, cr, 20, y + 8)
                arabic.paint(c, cr, 230, y + 8)
                c.set_source_rgb(cr, .75, .08, .19)
                for x in view.caret(3):
                    c.rectangle(cr, 20 + x / SCALE, y + 8, 1, 27)
                c.fill(cr)
        if c.surface_write_to_png(surface, png.encode()):
            raise OSError('Cairo could not write the requested PNG')
    finally:
        c.destroy(cr)
        c.surface_destroy(surface)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('command', choices=('demo', 'bench'))
    parser.add_argument('--png', help='optional local PNG path for demo')
    args = parser.parse_args()
    with Engine() as engine:
        print('Pango', engine.p.version_string().decode())
        if args.command == 'demo':
            demo(engine, args.png)
        else:
            bench(engine)
