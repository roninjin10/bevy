# Mixed-direction editing in the Blood port

A standalone feasibility slice; no changes to the engine, fixtures, or workspace.
The Blood verifier currently compares Latin editor traces with Parley. This demo
tests hand-written UTF-8 and visual-order expectations, not Parley output.

Requires Python 3.10+, existing Pango/PangoCairo, GLib/GObject, FriBidi shared
libraries and DejaVu Sans. Optional PNG uses Cairo. No downloads or build steps.

    cd experiments/PORT-4281
    python3 -B -m unittest -v
    python3 -B editor.py demo --png comparison.png
    python3 -B editor.py bench

The demo typesets the same LTR/Hebrew line three ways. Blue highlights the
logical selection "B א" and red shows its bidi seam. The separate Arabic pair
to the right demonstrates joining. Stdout gives UTF-8 byte offsets/hit results
and the actual replacement. Coordinates are in 1/1024 pixels.

* nominal-ltr: independent grapheme tiles in logical order, a behavioral model
  of today's Blood geometry, not the Blood engine or its exact shaper.
* nominal-bidi: reorder those same tiles using FriBidi and store both boundary
  positions. This models a staged in-engine algorithm upgrade, not its speed in
  Blood. Tile advances and segmentation are shared with the first model.
* shaped-bidi: retain logical UTF-8 and delegate glyph positioning, bidi caret
  positions, hit testing, and disjoint selection to one shaped Pango line.
  Shared grapheme boundaries protect the local buffer edit.

The timed replay constructs a line, computes caret/selection/hit, deletes at
the hit and queries a newly built line. It uses identical input/query policy
across backends, not identical resulting bytes when hit behavior differs.
90 warm samples per cell, rotating mode order; includes Python and FFI costs.
No paint/compositor, cold fonts, native Blood, or production frame timings.
The reference tests deliberately require the nominal models to miss Arabic
joining and the LTR model to miss RTL geometry.

Decision: EXPERIMENT, not a production switch. Scope is unwrapped single-line
editing with an LTR base direction. No claim for RTL paragraphs, wrapping,
full Unicode conformance, IME, visual arrow navigation, fallback policy,
viewport behavior, or cross-platform distribution. Keep the Parley fixtures
and add independent Unicode cases. Advance only after a real Blood adapter
passes a declared bidi/grapheme conformance suite plus IME/navigation tests,
ships offline on each supported target, and meets p95 <= 2 ms for the same
1 KiB layout/edit task on target hardware without >10% Latin regression.
