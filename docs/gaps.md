# Gaps

## Vector page size (#120, M5.150)

SVG and PDF use the physical page size without the raster canvas area cap. Each
side remains limited to 65,535 pixels, about 682 inches at 96 dpi and scale 1.
Fitted output, PNG and embedded raster content retain their existing limits;
presentation export keeps its existing page scaling. Original `vector_page_limits`
tests cover page dimensions, retained limits, shadows and embedded pictures.
Reference: [PageWidth](https://learn.microsoft.com/en-us/office/client-developer/visio/pagewidth-cell-page-properties-section).

## Stored error cells (#119, M5.149)

Edits retry once after strict publication fails, using saved values only for cells
that already evaluated to errors before the edit and whose formula text is unchanged.
Recovered cells retain their formula, saved value and error attribute. New errors,
rewritten failing formulas and errors without usable saved values remain refused.
Inspection uses saved values in every section; save and export replies report recovery
warnings. Cycle iteration and formula repair remain outside this change. Synthetic
`stored_errors` tests cover strictness, preservation, connector movement and history.
Reference: [Cell](https://learn.microsoft.com/en-us/office/client-developer/visio/cell-elementvisio-xml).

## Package reader dependencies (M5.147)

The ZIP reader uses zip 9.5, including the fix for GHSA-m665-v7pm-7grj.
The XML reader uses quick-xml 0.41; production does not use NsReader, and its
attribute loops disable duplicate checks, so the two reported issues were not reachable.
Quick-xml 0.42 changes the reader API and is not taken here.
Package limits remain at their existing checks after opening the directory.
Malformed-package tests and corpus checks cover the upgrade; four refusal
messages change wording. Dependency advisories are checked in the audit workflow
and before release. The synthetic
`malformed_zip_headers_keep_context_and_bounded_messages` test checks directory
and entry error context and the 512-byte diagnostic bound.

## Atomic render publication (M5.146)

CLI PNG, SVG, PDF, presentation and master contact-sheet outputs now use the
engine's shared atomic publisher after encoding completes. Destination symlinks
are replaced; their targets retain their bytes. Existing permissions are kept,
and new renders, saves and exports use the normal process creation mode.
Synthetic `atomic_render` tests cover each route, permission preservation,
publication errors and blank contact sheets. Directory synchronization after
rename and platform-specific replacement semantics remain outside this change.

## Compact inspection (M5.141)

Command summaries, page outlines, label search, ordered IDs and resolved style
queries are implemented with synthetic tests in `inspect_compact` and MCP
`compact`. Explicit text inspection omits absent text-transform cells. What the
native application reports for such absent cells remains an open question; the
evaluator is unchanged. Reference:
[Text Transform](https://learn.microsoft.com/en-us/office/client-developer/visio/text-transform-section).

M5.143 extends compact defaults to MCP command calls and batches, with an explicit
`listing` section for the legacy document reply. Engine, CLI and resource defaults
remain unchanged. Synthetic `inspection_listing` and `compact_routes` tests cover
alias equality, nesting, malformed containers and explicit overrides. Reference:
[inspection and command contracts](mcp.md).

## Legacy fill formulas (M5.136)

Legacy `THEME()` fill properties use the measured User selectors independently
of modern quick styles. Missing or zero legacy selectors use the measured
default scalar colours; colour selector 36 and effect selector 16 resolve the
light gradient. `THEMEVAL()` and its modern variant tables retain their existing
selection rules. Unknown legacy properties preserve the completed saved
expression without a warning and without applying a surrounding colour transform
to the saved value twice. Unresolved palette identities preserve saved RGB
values with a warning. Other legacy themes and the colour-argument overload
remain partial. Tests: `legacy_theme_fill`. Reference:
[THEME](https://learn.microsoft.com/en-us/office/client-developer/visio/theme-function).


## Page aspect and offset limitation (Brief 67 session 4)

A foreground page can differ slightly in aspect ratio from the native export,
leaving content offset by roughly (-1, 15) pixels after size resampling. The
Brief 67 session 4 ruling permits one private field row to use the baseline's
best integer alignment within 30 pixels on each axis, reusing that shift for
the candidate with the existing 0.05 distance allowance. The ordinary field
comparison still reports the unshifted failure. A general page-offset fix or
alignment-aware field gate remains for a later brief; no witness is changed.

## Field page pairing (M5.135)

Field comparisons pair foreground-first page ordinals with witness images while
rendering the corresponding package index. Background pages remain in the
comparison after foreground pages. The interleaved-page regression verifies
row numbers, image names and pixels through the complete field gate. Rendering
and distance limits are unchanged. Reference:
[Page.Index](https://learn.microsoft.com/en-us/office/vba/api/visio.page.index).

## Gradient presets (M5.132)

Directions 0 through 9 have measured two-stop square and 2:1 controls across
fill patterns 25 through 41. Circle and rectangle fills carry one shared anchor
into bitmap, SVG, PDF and presentation output. The centered vignette and both
edge presets now follow the native images. Two effective section rows select
the measured smooth blend; trimming unused theme slots does not select it.

Directions 10 through 13 and other unmeasured values retain the previous corner
fallback. Multirow and theme linear fills now run clockwise on screen, as the
three and ten row controls at 0, 45, 90, 180 and 270 degrees show (stop 0 at the
top at 90 degrees). Fills at 0 degrees sample exactly as before. At 180 degrees the
direction is unchanged, but the floating-point residue of the sine changes sign, so a
sample lying exactly on a stop boundary can take the colour of the other side. The multirow ramp is
still normalized on the unit square, not on physical distance. Presentation
output writes circle or rectangle paths and transformed focus insets. Its
flattened bounding box can still approximate rotated rectangular contours or
nonuniformly transformed circular contours. Focus agreement alone does not
establish contour fidelity for those cases. No line-gradient claim is made.

Tests: `gradient_presets`, `preset_focus_and_type_survive_serialization_and_shape_transforms`,
`two_row_smooth_blend_is_carried_into_serialized_stops`. Reference:
[Gradient direction](https://learn.microsoft.com/en-us/office/client-developer/visio/fillgradientdir-cell-gradient-properties-section).

## Deleted inherited rows (M5.131)

Deleted rows are excluded from effective cells, sheet output and gradient stops,
including deletions in a master or selected style. A selected style can remove an
older style-provided row without removing an explicit master or shape override.
Gradient stops retain their row indices and the existing theme stop-count rule.
The shared row identity check covers indexed, named and sparse rows. Tests:
`deleted_rows` and `gradient_slots`.

This row-deletion correction only removes stops that were already deleted.
Direction and focus coverage is recorded under M5.132 above. Reference:
[Row](https://learn.microsoft.com/en-us/office/client-developer/visio/row-element-geometry-sectionvisio-xml).

## Alternate fill across geometry sections (M5.109)

Eligible Geometry sections form a single alternate (even-odd) fill. Nesting and
overlap toggle coverage regardless of winding, including patterns and gradients.
NoFill and NoShow exclude a section from fill; NoLine affects only its stroke.
Open contours close implicitly for fill without adding a stroked closing edge.
The shadow mask combines alternate fill with nonzero stroke coverage before blur.
Stroke paths, line widths, caps, joins and dash patterns are unchanged.

Private contributor-original evidence: `field/flip-fill-2026-11-01/`,
`make-fill-v2.ps1`, sixteen native PNG/SVG/PDF cases. Microsoft documents the
section flags; the cross-section alternate rule comes from these observations.
See [Geometry](https://learn.microsoft.com/en-us/office/client-developer/visio/geometry-section)
and [NoFill](https://learn.microsoft.com/en-us/office/client-developer/visio/nofill-cell-geometry-section).
Broader paint and shadow fidelity remains partial.

## Export page canvas (M5.104)

SVG and PDF exports from render, convert and MCP use the physical page size,
including PageScale/DrawingScale. SVG remains transparent with visible overflow;
PDF clips at its page and emits foreground pages with their individual sizes.
Private `field/export-canvas-2026-10-31/` records the native canvas, background,
fractional-size and text matrices. Existing witness accounting finds 469
page-sized SVGs and 338 page-sized PDFs; five Shape.Export SVGs use drawing
extents. Seven of the page-sized SVGs also match their raster drawing extent.

Native PDF page sizes truncate to the exporting machine's device grid: the
same fractional input gives 1/192 inch on one installation and 1/600 inch on
another (Microsoft Print to PDF default printer, 96 dpi screen), and the older
`field/oss-2026-10-22` exports all fit 1/600 inch. No single grid is Visio's,
so the backend writes the exact physical page; the difference is under 1/192
inch. This is a native serialization difference, not a change to the drawing
scale.
Correcting the old fitted raster transform also restores physical geometry
scale in vector output. This exceeds a literal size-and-offset-only change;
it is explicitly recorded in the private acceptance report.


## Native package repair (M5.100)

Dangling Connects and ordinary duplicate shape IDs are repaired on import and
save according to synthetic Visio witnesses, with bounded scoped warnings.
Engine authoring still refuses missing endpoints, resource caps remain errors,
and inherited UINT_MAX tombstones remain intact. The rule, source references,
witness paths and remaining localized-name normalization difference are in
[file-format-parity.md](file-format-parity.md#m5100-native-repair-of-dangling-connects-and-repeated-shape-ids).
Broader format and rendering parity remains partial.

## Legacy theme line defaults and nominal SVG pens (M5.98)

The original synthetic witness `field/legacy-theme-2026-10-30/` covers ordinary
shapes and connectors with no theme, Ion and Organic themes, plus changed
ConnectorSchemeIndex and QuickStyle selectors. The themed connector extensions
contain nonzero arrows. Nevertheless, one-argument legacy THEME queries return
the same values in every captured case: ConnectorBegin and ConnectorEnd are 0;
ConnectorBeginSize and ConnectorEndSize are 2; ConnectorWeight and LineWeight
are 0.25 pt; ConnectorPattern and LinePattern are 1. These defaults apply before
modern theme selection. THEMEVAL keeps its modern style/lineEx lookup. Queries
outside these eight witnessed legacy properties and explicit default arguments
retain their existing behavior. Synthetic inherited and direct formulas are
regression tests; the saved cell value is deliberately different from the result.

`field/nominal-strokes-2026-10-30/` captures boxes, open lines, dashes and double
lines at six weights including zero. Positive SVG pens use their nominal point
weight regardless of export scale, including paths expanded to preserve unequal
caps or compound outlines. Zero-weight SVG pens remain 0.75 pt. Dash lengths and
offsets follow the SVG pen, including the zero-weight exception. PNG keeps
the existing raster pen and geometry. PDF now uses the separately witnessed
physical pens described below. Separate SVG paths and widths use the
existing finite-coordinate, path-element and dash-expansion budgets; raster crop
bounds are retained. Editable SVG crop bounds also include its visible pen.
The 230-file SVG backend consistency check therefore rasterizes a reference scene
using these vector pens and bounds. Its MAD limit remains 2 and no file is
excluded. Comparing the nominal SVG directly to the deliberately floored PNG
would reject the synthetic master/basic-rect case (0.24 pt versus 0.75 pt,
MAD 2.566552). Actual PNG and SVG byte stability is checked independently; this does not
change a native witness, production output, threshold or comparison population.

References: [THEME](https://learn.microsoft.com/en-us/office/client-developer/visio/theme-function),
[THEMEVAL](https://learn.microsoft.com/en-us/office/client-developer/visio/themeval-function),
[LineWeight](https://learn.microsoft.com/en-us/office/client-developer/visio/lineweight-cell-line-format-section),
[LinePattern](https://learn.microsoft.com/en-us/office/client-developer/visio/linepattern-cell-line-format-section).

## Physical PDF pens (M5.102, partial)

Private synthetic witness `field/pdf-strokes-2026-10-31/` records Visio 2021
PDF, 192 dpi PNG, SVG, live cells and per-shape content-stream pen measurements.
Single shape and connector pens are 0.375 pt at zero weight; positive weights
below 0.14 pt use 0.14 pt, and larger weights remain nominal. Pattern 2 uses
seven/five pen units; pattern 4 adds a zero-length round dot and another
five-unit gap. Drawing scale and nonunit group resizing do not scale the pen.
Open marker outlines use the same minimum and zero pen, preserving nominal
marker geometry and setbacks. Filled markers keep their nominal geometry.
The existing 0.375 pt zero-marker outline rule is confirmed.

PDF-specific strokes preserve PNG/SVG operations and logical export bounds.
They have bounded coordinates, metadata, dash expansion and retained storage.
Content-stream tests measure physical widths at several export scales rather
than relying on pixels. The normal double-line envelope is nominal above
0.12 pt and 0.375 pt at zero, with a transparent middle third.

Remaining native discrepancy: subminimum double lines do not follow the
single-line minimum. Up to 0.06 pt, native PDF collapses them to a single
roughly 0.06 pt offset band. Above 0.06 through 0.12 pt, it emits two oversized
strips whose individual height is 508 times the requested point weight, plus
0.12 pt endpoint caps with round caps selected. The isolated round/butt controls
reproduce this; at 0.1201 pt regular bands return. Our PDF uses the small native
cap envelope with regular double geometry and does not reproduce those malformed
strips or collapsed offset bands. Full double-line PDF parity remains open.
Page size and cropping are outside this correction.

References: [LineWeight](https://learn.microsoft.com/en-us/office/client-developer/visio/lineweight-cell-line-format-section),
[CompoundType](https://learn.microsoft.com/en-us/office/client-developer/visio/compoundtype-cell-line-format-section).

## Text-only PNG export bounds (M5.104)

Private `field/export-canvas-2026-10-31/native-text/`, `native-text-bounds/`
and `native-font-box/` distinguish the occupied font cell from the entire
text block, paragraph line advance and actual glyph ink. Each occupied line
uses its logical horizontal extent with half-em padding. Vertical bounds use
the rendered face ascent/descent with quarter-em padding above and half-em
below the glyph origin. Line spacing moves occupied lines; an empty trailing
line does not add an occupied cell. Text-driven canvas edges round to the
nearest device pixel, with a downward half-pixel tie. Other geometry keeps
its established device-grid envelope. The text layout and glyph positions
are unchanged.

This removes the old symmetric full-line reservation. The private field
witness `field/vahegan-2026-10-30/in/pg2.vsdx` now uses a 361 by 165 PNG canvas
at scale 2. The native matrices also expose existing baseline differences
between requested fonts and their open substitutes, so this crop correction
does not claim exact glyph positioning or universal text raster parity.

## Empty SVG lines and script runs (M5.97)

Editable SVG now anchors each line to its absolute layout baseline. Empty text
chunks cannot discard a preceding vertical offset. Leading, consecutive,
interior and trailing blanks are tested under top, middle and bottom alignment.
The synthetic native witness is `field/empty-lines-2026-10-30/`.

`field/subsup-2026-10-30/` records 36 original and 36 narrower synthetic cases:
Calibri and Arial at 12 and 24 pt, normal/superscript/subscript, pure runs,
normal-script-normal runs and a normal letter followed by four script digits.
Both positions use the same reduced em: Calibri uses 0.667 of the nominal size,
Arial uses 1331/2048 (about 0.649902). The reduced em is truncated on the
18-fractional-bit inch composition grid before glyph advances are rounded on
that grid. TEXTWIDTH includes the terminal run's space, which may be normal
size even after a visible script run. Line height retains the nominal size.
All 36 live widths are tested at the existing corpus tolerance of 1e-6 inches;
the narrow controls distinguish two normal lines from one script line.

Relative to a normal run's baseline, the native SVG/PNG controls show Calibri
superscript raised by approximately 0.3 nominal em, Arial superscript by 0.477,
and subscript lowered by approximately 0.14 for both. These nominal-em offsets
remain independent of the reduced glyph em. Glyph advances, intra-cluster
positions, caret edges, wrapping and TEXTWIDTH now use the drawn size once.
Size/position changes split shaping items at grapheme boundaries, while a
combining cluster remains intact. Other font families retain the previous
script scale/shift fallback until independently witnessed; general text parity
remains partial, including existing substitute-font baseline differences.
The additional boundary capture exposes a pre-existing fallback gap: decomposed
Calibri `a` plus U+0301 selects Caladea because coverage tests each code point
before shaping can compose it. At 24 pt the baseline TEXTWIDTH is
0.232075146484375 in versus native 0.23507731423242187 in. The corresponding
script widths retain that different face. This is separate from the original
36 width cases; no tolerance or native value is changed. The supplementary
ligature boundaries and Arial combining controls match their native widths.

References: [Character.Pos](https://learn.microsoft.com/en-us/office/client-developer/visio/pos-cell-character-section),
[TEXTWIDTH](https://learn.microsoft.com/en-us/office/client-developer/visio/textwidth-function),
[TEXTHEIGHT](https://learn.microsoft.com/en-us/office/client-developer/visio/textheight-function),
[SVG tspan](https://www.w3.org/TR/SVG11/text.html#TSpanElement).

## Arrow units and editable SVG metric faces (M5.95, partial)

Synthetic private witnesses `field/arrow-weight-2026-10-30/` (154 end markers)
and `field/arrow-types-2026-10-30/` (540 begin/end matrix markers plus controls)
establish a physical marker unit in points of `LineWeight + C[size]`, with
`C = [1.44, 1.8, 2.52, 3.24, 3.96, 9, 18]`. All 45 requested types follow it.
Native SVG aliases type 8 to 5 and types 35 through 38 to 31 through 34;
the latter retain their distinct filled-circle rendering in PNG and PDF.
The law uses the nominal cell weight, independent of export scale, the
raster shaft's minimum width, group resize, drawing scale and dash pattern.
Group resize updates the child's geometry cells. The 1 in : 10 ft control
keeps the same physical marker size. Dynamic connectors and plain lines agree.

End setbacks are these multiples of the unit:

| Multiple | Arrow types |
|---:|---|
| 0 | 1, 3, 7, 9, 12, 23 through 28, 43 through 45 |
| 0.75 | 10, 11, 20, 21, 42 |
| 1 | 2, 15 |
| 1.5 | 31 through 33, 35 through 37, 41 |
| 1.65 | 19 |
| 1.75 | 5, 8, 17 |
| 2 | 4, 16 |
| 2.25 | 6, 18 |
| 3 | 13, 14, 29, 30 |
| 4 | 39, 40 |
| 4.5 | 22 |
| 6 | 34, 38 |

Begin setbacks subtract
the larger of one percent of that end setback and 0.36 drawing points converted
to physical page points, stopping at zero. Open marker outlines use the nominal
line weight with round caps and joins. Zero-weight markers are a native backend
exception: PNG and PDF use `C[size]` with a 0.375 pt outline, while SVG uses
`C[size] + 0.75 pt` with a 0.75 pt outline. These separate paths are retained
without borrowing the scale-dependent raster shaft floor. The same witnesses
correct the circular rear arcs of types 5/6/8/18 and the 0.825-unit filled-circle
radius of types 35 through 37. No input cells are rewritten.

The old 2 pt calibration at sizes 1, 2 and 4 has unchanged units. Some of those
outputs still change because the old setback table and marker outlines were
incomplete. This is not a claim that the whole generated arrow group is
byte-identical. Strict wide-matrix PNG parity remains partial: a 6 pt, size 0,
begin type 5 spans 41 pixels against native 39 at 192 dpi under the fixed
contrast test, despite identical vector length. A hollow-diamond composite's
shaft-overlap measurement also needs complete marker isolation. Neither gap is
waived by the matching size law. The single-line drawing-scale PNG also retains
a crop-fitting difference: native 20 by 13 pixels versus 23 by 15 and 22 by 15
pixels at the two ends. Its SVG and scene marker dimensions agree in points.
See the private witness README for receipts.

The additional synthetic `field/arrow-theme-2026-10-30/` control distinguishes
legacy `THEME("ConnectorWeight")` and `THEME("LineWeight")`, whose unthemed
value is 0.25 pt, from `THEMEVAL`, whose blank-document value is 0.75 pt.
The evaluator now preserves that distinction; it does not replace successful
formulas with saved caches.

Editable SVG now names the document face first and then the face used for
layout, only when it is an established metric twin: Calibri/Carlito,
Cambria/Caladea, Arial/Arimo or Liberation Sans, Times New Roman/Tinos or
Liberation Serif, Courier New/Cousine or Liberation Mono. CSS string quoting
precedes XML escaping. Width-incompatible fallbacks are not added. Outline
mode, PNG and PDF are unchanged by this font-family correction. A synthetic
Linux rsvg-convert 2.58.0 check without Microsoft fonts keeps six regular,
bold and italic labels inside their backgrounds within one pixel; all six
previously overflowed. General text and raster parity remain partial.

References: [EndArrowSize](https://learn.microsoft.com/en-us/office/client-developer/visio/endarrowsize-cell-line-format-section),
[BeginArrow](https://learn.microsoft.com/en-us/office/client-developer/visio/beginarrow-cell-line-format-section),
[LineWeight](https://learn.microsoft.com/en-us/office/client-developer/visio/lineweight-cell-line-format-section).
The public cell reference does not specify the additive constants or the
backend-specific hairline behavior; these come from the synthetic observations.

## Vertical glyph offsets in PDF and editable SVG (#54, M5.94)

PDF glyph offsets now convert layout's downward-positive displacement to the
upward-positive offset accepted by krilla. A synthetic beh with kasra and
shadda begins with a positioned mark, so the regression reads actual PDF text
matrices relative to that first glyph and detects reversing the sign.

Editable SVG also distinguishes a run's semantic superscript/subscript shift
from a combining mark's own glyph offset. It previously applied the first
mark's displacement to the entire run before the SVG renderer shaped the marks
again. Run metadata now carries only the semantic shift. PNG glyph placement
is unchanged by these two corrections; PDF output changes only for runs with
nonuniform vertical glyph origins. General text/script parity remains partial.


## Image cropping and local ClippingPath (#54, M5.93)

Rectangular image cropping was already implemented before this brief, including
ImgWidth, ImgHeight and both offsets for raster and EMF images. New original
2 by 1 inch controls in private `field/image-crop-2026-10-30/visio-grid/` exercise
the 4 inch image width and -1 inch offset, vertical cropping and both axes.
The two-axis panel pattern makes each direction observable for both formats.

ClippingPath now resolves a local Geometry section path for both formats. The
native witness uses `"Geometry2.Path"` and an ellipse; it clips even when that
section has NoShow=1. The selected geometry is evaluated in shape coordinates,
then transformed with the image's shape. Empty, malformed, nonexistent and
cross-sheet references retain the rectangular fallback. Resource-limit errors
remain errors. The path constrains PNG, SVG and PDF output.

Visio 2021 build 20527 exports this valid ellipse clip in PNG, but its own SVG
keeps a rectangular image. The hidden and visible geometry controls both show
this discrepancy. MisterDiagram follows the witnessed PNG and the documented
ClippingPath contract across all three backends. Broader image/EMF parity remains
partial. Initial malformed geometry-row attempts are preserved privately and
are not acceptance witnesses.

Reference: [ClippingPath](https://learn.microsoft.com/en-us/office/client-developer/visio/clippingpath-cell-foreign-image-info-section).

## Text backgrounds (#54, M5.92)

Synthetic native evidence in private corpus `field/textbkgnd-2026-10-30/`
(Visio 2021 build 20527) contains 34 cases and 32 background rectangles.
TextBkgnd 0 and 255 paint nothing. Values 1 through 24 select palette entries
0 through 23; custom colors and RGB()+1 use the evaluator's palette, including
entries created by formulas. The theme-default formula selects the theme
background. TextBkgndTrans controls opacity; the renderer represents alpha in
8 bits, so the native 50% example becomes 128/255.

One rectangle spans the logical line extents: the widest laid-out text and the
union of line heights. Margins position the text but add no background padding.
The same rule covers one and three lines, a narrow TxtWidth, asymmetric margins,
and reversed 1-D labels with upright text. The rectangle uses the text transform,
paints above shape geometry and below text, and remains a rectangle in SVG.
Authored connectors already carried the theme-default TextBkgnd formula; their
labels now paint it. General text layout and theme parity remain partial.

References: [TextBkgnd](https://learn.microsoft.com/en-us/office/client-developer/visio/textbkgnd-cell-text-block-format-section),
[TextBkgndTrans](https://learn.microsoft.com/en-us/office/client-developer/visio/textbkgndtrans-cell-text-block-format-section).

## Themed Character values and indexed contrast (#87, M5.89)

A stored `V="Themed"` on a supported Character cell selects that property's theme
result, independently of the reported formula. This includes a local `F="Inh"`
whose provider names a concrete font. Without a theme, the result comes from the
root style's corresponding Character property. In the synthetic witness, changing
only the root font from Calibri to Times New Roman changes the themed result;
a named Arial control remains Arial. An intermediate style's inherited marker
alone does not change the formula provider used by a descendant without a local
marker. Explicit evaluator edits replace the stored marker's result.

Native evidence: private corpus `field/themed-character-2026-10-29/`, variants a/b
(root defaults), c/d (intermediate style), e/f (active theme and formula controls).
The font matrix covers absent formula, Inh, constants, FONT, GUARD and No Formula,
including indexed rows. Active-theme color controls keep the property's theme
color even with RGB, THEMEVAL("Dark") or THEMEVAL("AccentColor2") in FormulaU.
Source markers and formulas remain intact when saving and reopening. The rule is
implemented for Font, Color, Style, AsianFont and ComplexScriptFont; unrelated
cells and explicit non-Themed formulas keep their existing evaluation.

QuickStyleVariation's text-contrast bit applies to every Character row using the
shape's selectors. Indexed rows now take the same contrast path as row zero.
The tester witness `field/vahegan-2026-10-29/visio-themed/themed.tsv` records all
rows of two labels as color 25, RGB(70,114,196); their later rows previously used
near-white. Its no-theme font witnesses record inherited Arial formulas with
Calibri results. General theme parity remains partial; these are two scoped
corrections, not a claim that all themed cells match Visio. A broader synthetic
probe has 258/270 matching results: twelve remaining mismatches are absent Color
and Style cells on a sparse second Character row (shape 7 in each of six inputs).
Strict inspection returns REF where Visio returns zero. These cells have no stored
Themed marker; sparse-row completion remains a separate gap. The comparable
inputs with declared font names and native outputs are in `registered/` under the
same private witness folder; the original undeclared-font controls are retained.

References: [Cell](https://learn.microsoft.com/en-us/office/client-developer/visio/cell-elementvisio-xml),
[THEMEVAL](https://learn.microsoft.com/en-us/office/client-developer/visio/themeval-function),
[QuickStyleVariation](https://learn.microsoft.com/en-us/office/client-developer/visio/quickstylevariation-cell-quick-style-section).

## Visio build and the terminal space (#87, 2026-10-29)

The reference is Visio 2021's final build, 16.0 build 20527 (support ended 2026-10-13); the
generated corpus was first exported with build 20430 on 2026-10-11. The two differ on seven of
the sixteen generated text drawings (centred and right-aligned text, bullets, tabs, the field
date, multiline-wrap), so generated/text's PNG and SVG exports were re-taken with 20527; the
20430 ones are kept in the private corpus as generated-b20430. Microsoft 365 Visio, which keeps
changing, is not a reference.

The composed terminal no-break space now always hangs past the margin and never wraps the last
word. Build 20527 keeps a tester's 8 pt Arial label on one line in a 0.906 in block
(the words take 56.45 pt of 57.25, the space would overflow by 1.4 pt), at 96, 192 and 384 dpi,
and multiline-wrap at eight lines; build 20430 wrapped multiline-wrap's last word onto a ninth
line, which the previous rule (hang only with no earlier opportunity or after whitespace)
followed. Witness: private corpus field/vahegan-2026-10-29 (visio, visio-dpi).
Residual: Visio's page is one pixel wider than ours on multiline-wrap (207 against 206 at
96 dpi), its bounds taking in the hanging space; ours stop at the ink. The corpus check
tolerates it. With the new rule and references the text group's mean MAD falls from 3.397 to
3.132, and one field page (poi 60489 page 1) moves from 7.020 to 6.585.

## Missing fonts (#87, 2026-10-29)

A font Visio 2021 on stock Windows 11 with Office 2021 does not have is drawn in Calibri,
whatever the document's styles say: Helvetica, Futura, Roboto, Fira Mono and a made-up name
all measure exactly Calibri's TEXTWIDTH, with the root style's font set to Calibri or to Times
New Roman, and Visio's SVG names them Calibri (private witness field/fonts-2026-10-29). The
importer now does the same, using Visio's own 273-font table from that machine
(`crates/vsdx/src/evaluate/visio_fonts.rs`). A tester's label in Helvetica wrapped because
we drew it in Arimo, our Helvetica look-alike, which is wider than the Calibri Visio drew.

Not done, on purpose: a mode that draws the named font's look-alike instead (Helvetica as
Arimo), for someone who cares more about the name than about matching Visio's layout. It is
a small change in font resolution; it will be considered if anyone asks for it. Fonts a
reader has installed beyond Visio's stock set are not detected either: a drawing made on a
machine that had Helvetica will lay out as Visio on stock Windows lays it out.

## Bullets (#110)

Measured on synthetic Visio 2021 pages (private witness `field/bullets-2026-10-29`, 36
cases). The text after a bullet starts at a tab stop, not right after the bullet glyph:
TextPosAfterBullet when it lies past the bullet's start; otherwise the hanging indent (IndLeft,
when IndFirst is negative) or the next DefaultTabStop multiple, whichever comes first; a bullet
reaching past that stop pushes the text to its end. Centred and right-aligned first lines
align bullet, gap and text as one unit, and wrapped lines start at IndLeft. Microsoft's page
says TextPosAfterBullet is added to IndFirst; Visio 2021 does not do that (IndFirst 0.25 in
with 0.1 in starts the text at 0.5 in). Every case's text but the 200% BulletFontSize one (below) now starts
within 0.01 in of Visio's; alpha.15 was off by up to 0.92 in. Bullets 1 to 7 are Word's: Symbol U+00B7, Courier
New "o", then Wingdings U+00A7, "q", "v", U+00D8 and U+00FC, drawn as •, "o" in Cousine, ▪,
❑, ❖, ➢ and ✓; the Wingdings ones come from the bundled symbol face (alpha.15 drew 4 to 7 as
missing-glyph boxes), so their shapes differ a little from Visio's. Not modelled: a positive
BulletFontSize (200% draws a bullet far larger than twice the text and pushes the text out of
the box), Tabs-section stops after a bullet, and right-to-left bullets (unwitnessed; the
previous rule's placement with the new stop).

## SVG editable text (#102)

The SVG-only `--font-names exact` flag (`font_names: "exact"` on exports and previews)
names the document face alone for consumers with registered fonts (#114). The default
`fallback` also names the measured metric twin. Default round bullets use their laid-out
glyph paths, preserving size, colour, opacity and the paragraph gap while the paragraph
stays editable (#117). Custom bullet strings and automatic numbers remain text. PNG, PDF,
presentation exports and `--text-outlines` retain their previous output.

SVG exports and previews emit one `<text>` per text block and one `<tspan>` per line, with
style `<tspan>`s inside; requested font names survive substitute and symbol fallback (a font
Visio does not have is named Calibri, as Visio's own SVG names it; see Missing fonts); the
`--text-outlines` CLI flag and `text_outlines` parameter keep the previous paths byte for
byte. The writer serialises the existing layout, so PNG, PDF and SVG text agree (raster
parity 139/139 pages within the existing ceilings). Measured against Visio 2021's own SVG
exports (20 witness files, brief 49), 15 match line for line within 0.5 pt; the other five
are layout differences, not writer errors:

- generated/text/multiline-wrap: 8 lines in Visio's SVG, 9 in the October corpus PNG (build
  20430). Build 20527 draws 8 in its PNG too, and so do we since the terminal-space rule
  changed (see Visio build below).
- Bullets: fixed by #110 (below). Visio's SVG export writes a space where its bitmap export
  leaves the gap after a bullet, so after the bullet our SVG follows Visio's PNG, not its SVG.
- The #106 symbol-width residual (up to 5.8 pt on imported symbol labels) and sub-point
  baseline differences on imported labels (up to 0.86 pt).

Right-to-left lines: usvg 0.47 runs bidi with an LTR base whatever `direction` says, and
anchors `text-anchor="end"` at the right edge even under `direction="rtl"`. Every line is
therefore `direction="ltr" text-anchor="start"` at the visual left edge the layout computed,
and each right-to-left fragment is wrapped in U+2067 RLI and U+2069 PDI inside a
`unicode-bidi="isolate" direction="rtl"` tspan; the mixed Latin and Hebrew raster test
passes with resvg.

Existing text limits remain enforced: a literal 65,536-character block and a 4,096-paragraph
file are refused with "text length limit" and "text metadata limit". Visio `v:` extension
data and a Visio re-import witness are separate open work; no extension markup is emitted.

## Evaluator construction limits (#97)

M5.63 raises the effective-cell and indexed-cell bounds to 2,000,000. An
original 1,949,602-cell inheritance workload renders and can be inspected,
with a worst measured process peak of 1,525.19 MiB. The retention discussion
in architecture records the measurements and their limits. Larger inheritance
products still refuse construction. M5.64 names the structural limit, attempted
count, cap and construction stage in evaluator failures, including inheritance,
indexing, colours, faces, scopes and names. Render, convert, drawing export,
strict sheet inspection and MCP retain this detail. Individual evaluated cell
limits still print the ShapeSheet value `#LIMIT!`. Earlier independent theme
and package-writer admission errors retain their own diagnostics.

## Dependency graph saturation (#92)

M5.66 keeps evaluation running when the dependency graph fills. New edges stop
at the unchanged edge and name-byte caps; edits invalidate all cached values,
and saves conservatively recompute queried caches. Small-cap original tests
cover literals, inheritance, formulas, edit invalidation, snapshot rollback and
save/re-read. M5.67 measures the full dumps and process memory. Formula-local
work and depth refusals remain real cell errors; no evaluation guard was raised.

## Stencil discovery (#71)

M5.31 adds filename discovery through `MISTERDIAGRAM_STENCIL_PATH` and
`--stencil-path`, plus metadata-only `stencil.available` and its MCP tool.
The folders are top-level searches in configured order; package admission
bounds are unchanged. The master-content index from stencil strategy part 3
remains later work.

## Dotted-line raster observations (M5.30)

The missing-dot problem in #70 is corrected in PNG, SVG and PDF, including the
three-line repro. All 276 physical mark counts are within one mark per end.
Two native 96 dpi thin-line exports omit faint interior dots that are present
in their PDF and 300 dpi output; our output keeps those marks. The exact pixel
exceptions and the 22 changed corpus pages are recorded under the M5.30
observation in docs/file-format-parity.md. No frozen render ceiling changed.

## Multiple top-level shapes in a master (Brief 31b)

`master.drop` requires one top-level shape. The read-only Lenovo SAN master
`Read-Me 25-Sep-25` has several and is refused. Native Visio drops it at
2.84 x 3.66666666667 in on NoScale 1:1 and 42.6 x 55 in on Custom 1:10
(master scale 1:15). Charles explicitly deferred this case from M5.29; the
three single-root faceplates remain its vendor acceptance cases. See the
M5.29 observation in docs/file-format-parity.md.

## THEMEVAL resolution (#79, #80, #82)

M5.44 adds the strict `themeval_sweep` corpus example. It compares all 264,405
rows of the five private sweeps without cached fallback. Char.Font compares
requested face names, retaining every row. Public tests use contributor-written
numerical themes and controls, with no private theme XML or sample documents.

M5.45 through M5.47 correct gradient base selection and real-stop rendering,
percentage-precision colour transforms, colour and style variant indexes,
missing theme font registration, and connector text/line selection. The sweep
improves from 147,346 to 261,855 equal rows. All gradient, text-colour and line
rows match; there are no evaluator errors in the sweep. All three field render
distances decrease and connector labels are dark on white backgrounds.

Full THEMEVAL parity remains open: 2,198 secondary-background rows and 352
dormant gradient-angle rows differ. Synthetic native controls show different
results for identical numerical style XML under different theme identities.
The two checked Process shapes have no style-cell errors, but one still has
a different secondary background. These failures are reported, never masked.

## Issue 78: a tester's flowchart rendered nothing (2026-10-22)

M5.49 adds `field_render`, a private-corpus gate using the CLI render options
on every page, with named refusals and a per-page RGB distance ratchet of
0.05. The pre-fix baseline is versioned in the private corpus: 72 of 85
Visio-opened files render, 13 fail; all ten native refusals are refused.
M5.50 raises this to 79 of 85: the seven #84 packages render every source
page, with contextual evaluation errors and named ZIP causes. All previously
rendering distances remain unchanged. M5.51 renders the three geometry packages,
raising the count to 82 of 85. M5.52 renders the remaining three foreign-object
packages using their attached cached pictures/icons, reaching 85 of 85. All ten
native refusals still have named ZIP causes. Missing pictures use a sized,
warned placeholder. Stored ActiveX previews can differ from live control size,
caption and bevel state; this remains an appearance gap.
REF() returns the native #REF!, LocalName User rows resolve page scales, and
geometry recovers saved values or skips invalid rows with warnings. The full
master-cell comparison still differs in reserved row aliases, theme and retained
geometry/action results. Supported currency amounts, sparse columns, numeric-text
inspection, custom colour identities and additional style selectors are repaired.
TINT/SHADE luminosity adjustments near black and white follow fresh original
native controls; remaining theme inputs and retained results are not masked.
Named Connections, image metadata, omitted style selector inheritance and the specified master font
identity/text-width differences are repaired. Repeated-master strict evaluation,
date labels, retained milestone positions and two near-white captions remain open; successful rendering is not a claim
of complete appearance parity. No specimen is shipped.

The first tester report after 0.1.0-alpha.1: a public BPMN sample (an E-Commerce shopping
flow built from the cross-functional flowchart and BPMN masters) failed with
`shape 7 transform: #VALUE!`. Two causes, both reproduced with the release binary.

- The CFF Container heading measures its text with `TEXTHEIGHT(TheText,65535)`, Visio's
  "never wrap" idiom. The text host rejected a wrap width past its 1,000,000 pt layout
  ceiling, so Scratch.Y1, Height and PinY of the heading all evaluated to `#VALUE!`. The width
  is now clamped to the ceiling. The corpus had the witness all along
  (BPMN_ADDRESS_CHANGE_PROCESS_M master 20 shape 7, Visio 0.4724 against our `Error(Value)`)
  but filed under the text-metric tolerance bucket, where an error where Visio has a number
  counted the same as a small metric difference (#81). M5.53 now counts numerical
  errors separately and gates both witnesses at the pinned ceilings below.
- The pool, lane and phase shapes use `CONTAINERSHEETREF`, `LISTORDER` and `LISTMEMBERCOUNT`
  (#33), none implemented: 115, 3 and 3 cells on the page, with 87 `DEPENDSON` Relationships
  cells failing through them. Rather than stop the page on the first such shape, user-facing
  renders (`render`, `convert`, MCP `export`) now run the evaluator with the cached fallback:
  a cell that evaluates to an error and carries a saved value with no E attribute takes that
  value, and the scene warns once per cell ("page 0 shape 12 User.FirstHeadingExtend: #NAME?
  SHEET.5!LISTORDER; used the value saved in the file"). Oracle comparisons, `sheet`, the
  inspection tools and the writer never enable it. Two classes take the saved value even
  beside an E attribute, because Visio draws the retained value there: geometry and
  Connections rows (#85), and from M5.62 the shape and text-block transform cells (#96: the
  HR Management System template's Primary Key Attribute has `Height=GUARD(REF())` saved with
  `#REF!` and 0.3889 in, and Visio lays the row out at 0.3889 in). A text field that cannot be
  evaluated or formatted draws the field text saved in the `fld` run under the same fallback
  when the picture is unsupported. M5.112 closes #95's numeric compound-picture
  gap with synthetic Visio witnesses: feet-and-inches fields now evaluate after
  edits without taking saved text or issuing fallback warnings. On the earlier
  sample, 10 cells fell back and the
  page matches Visio's export on layout: title bar, both pools, every lane, task, gateway
  and connector route. The later native sweeps correct the initial fill diagnosis: these task fills have
  subtle gradients. M5.45 through M5.47 correct the washed-out gradient rendering
  (#79) and white connector label colour (#80). Remaining THEMEVAL differences
  are listed above.

## Issue 81: errors where the witness has a number (2026-10-24)

M5.53 pins full-corpus ceilings at **31,386 cached** and **1,095,070 COM**
errors. The measured numeric populations are 4,718,107 and 76,153,083 respectively.
These ceilings may only fall. Each count has its own witness-prefixed cell
histogram and fails the checker when it exceeds its ceiling. Error values no
longer enter the text-metric tolerance diagnostics; the existing match floors,
exclusions and pinned COM population are unchanged.

Before M5.50 to M5.52 and on the landing tree, both error counts are unchanged.
The separate open-licence field gate is not added to the existing pinned corpus
population to manufacture a reduction. Numeric text-metric matches improve
from 62,145 to 62,147 cached and 54,497 to 54,499 COM, with unchanged denominators.
The new count exposes a substantial remaining evaluation gap rather than
claiming that drawing recovery corrected strict numerical evaluation.

M5.60 (2026-10-24, #89 CHAR and #90 FORMAT language IDs) lowers the ceilings to
**29,115 cached** and **1,094,960 COM**: the cells that reported `#NAME? CHAR` or the
unsupported locale now evaluate, and the populations are unchanged (4,718,107 and
76,153,083). Cached text-metric matches move from 62,147 to 62,348 and COM from 54,499 to
54,510, same denominators.

## Brief 26b: image groups and connector ends (2026-10-21)

The M5.14 through M5.14d implementation addresses #60, #69, #67 and #66.
The unchanged native checkers match all 26 main cases/440 cells and 12
supplemental cases/96 cells within 1e-6. The private real-master MCP repro
matches all eight endpoints. PNG groups use their alignment perimeter in the
observed cases; EMFs use the clipped recording-device/frame ink envelope.
Interior connection points no longer stop the dynamic perimeter walk. Existing
inward connection rows retain their formulas and Prompt when reused, including
occupied rows and rows sharing a position with an outward row. Right-angle
routes enter perpendicular with the observed 0.1875-inch stub and native jump.
The new test-only Unlicense fixture is pinned by size/hash and covers all 15
masters plus Router/Servers glue. All eight local CI gates pass with 715 test
passes. Route sweep remains 28/29 with the named jump-three-crossings gap; SAN
closure remains 40 connectors, 1,344 cells and zero differences. The full
original vendor inventory remains 6,678/6,742, zero blank and zero guard kills.
All eight benchmark workloads and 18 saved packages remain byte-equal to the
Brief28 baseline under the original masks, with zero exception cells.
The full CLI corpus check exits 0: strict 15,105,590/15,105,590 cells, cached
text 62,075/67,866, COM text 54,449/58,180, and nine generated outliers.
See file-format-parity.md for observations.

Closure is partial, with these blockers retained explicitly:

- The unchanged M5.8 checker reports 0 office and 0 SAN violations, but 20 fabric
  violations: each of ten connectors crosses its switch's containing background
  box and label bounds. Brief27's reported exception does not satisfy Brief26b's
  zero requirement. The recipe and checker remain unchanged.
- The consolidated VM run opens/saves 66 drawings and retains all 3,450 route/frame
  cells across 141 connectors within 1e-6, but the unchanged repair checker exits 1:
  505 differences across 57 drawings, including 131 in the private vendor repro.
  These include imported master metadata/media, styles, row identifiers and
  connector text-control rounding. All three recipe saves have zero repair and
  route differences. Per-cell evidence remains in the private acceptance report.
- Two clean frozen review passes cannot be claimed while either acceptance
  blocker remains. Six source-only seeds are detected and restored; the discovery
  reroute-neighbor and coincident-row findings are corrected and tested.

## Review fixes, Brief 30 (2026-10-20)

M5.27 addresses #72: composition/batch/delegation panics are caught without a
second rollback mechanism. MCP retains its session after escaped dispatch
panics, over-cap frames and invalid UTF-8. Full session state and saved-package
identity have regressions. Panic injection is absent from default builds.
M5.28 closes the review items with targeted gates:

- #73: README's 117 registry entries (including 3 internal functions) are checked
  by a Rust test. Current status, CLI/MCP behavior and all eight CI gates are documented.
- #74: missing Python prints a comparison skip locally and fails with
  `MISTERDIAGRAM_REQUIRE_PYTHON=1`, which full CI sets. The unused proptest workspace
  declaration is removed. Locked krilla/hayro dependencies require Rust 1.92;
  the Ubuntu MSRV job checks all targets at that minimum.
- #77: EMF bottom-up detection uses checked record slices. A StretchDIBits record
  with offset 0xFFFFFFF8 returns false without a panic. The remaining metafile
  arithmetic is covered by existing record, count and decoded-pixel bounds;
  the audit found no second instance of this raw-offset pattern.

Existing router, vendor and render gaps and all their numerical gates remain unchanged.

## Brief 26c: vendor stencil completion (2026-10-18)

M5.13b lands the reviewed alias index, bounded media accounting, stencil
list/close, all-open search and batch snapshot changes for #58, #59 and #63.
The source inventory includes the implementations and fixtures. Independent
review also closed media admission bypasses through file.open and edit history: the
unchanged 256 MiB aggregate now covers transaction and prospective reimport owners.
The prior 61,709/67,866 cached-text result is established as pre-existing at
1a55256 (#41), not a Brief 26 regression. M5.13c restores 62,075/67,866 cached text metrics (91.467009%) and
54,449/58,180 COM text metrics (93.587143%), above both unchanged floors.
Empty Format selects the formerly unsupported `esc(0)` general picture in
FORMATEX. The original field-text fixture fails before and passes after; all
five #41 tests remain green. Full corpus exits 0 with strict 15,105,590/15,105,590,
all render ceilings passing and nine outliers. The same 21,407 master render
cases now have 474 equal errors instead of 568; 94 text-dependent renders recover.

M5.13d implements Charles's M5.10 ruling: root SETF Action cells read and save
zero without executing their side effects. Text NOT and plain-number Action
cells retain their stored values. Three original synthetic tests cover page and
master scopes, unchanged saves, inheritance and hostile detection; all pass.

The Brief 26 baseline is 5,748/6,742 rendered, 994 failed, zero blank and zero
guard kills. First causes: 872 Action-zero elliptical arcs, 15 Action-zero
internal ellipse calls, 52 NURBS knot descents, 35 non-finite foreign-media
paths, 18 REF and 2 WMF. The latter three classes remain out of scope.
Supplemental Cisco is 136/143, with four non-finite foreign-media paths and
three EMF operation-budget refusals. No limit or population changes are allowed.
M5.13e now implements the accepted collapsed-stroke ruling. A scan classifies
all 887 masters as 805 zero-angle, 62 tiny nonzero-angle and 20 THETA/ECC cases;
the last group includes five latent internal-function failures. Every observed
vendor arc has zero width, positive height and an internal control on the axis.
Synthetic horizontal and equal-endpoint controls also match explicit line paths
exactly. D=0 arcs visit control then end; THETA=0 and ECC=1 at angle 0 cover the
witnessed axis collapse. Unwitnessed invalid configurations remain rejected.
Nested GUARD(SETF(...)) and 1+SETF(...) Actions read/save 0 without side effects,
per new drawing/stencil witnesses. Other containing expressions remain cached.

M5.13f reconciles adjacent NURBSTo knots with equal fourteen-digit constructor
keys, using an original member of each run. Numeric cells retain sixteen digits.
The existing spline allowance and SplineStart are unchanged; genuine descents
remain rejected, including accumulated neighboring-run cases found in review.
The final release inventory recovers 930 masters from Brief 26's after baseline:
6,678/6,742 (99.050727%), 64 failures, zero blanks and zero guard kills. Full local CI passes all eight gates (607 tests passed, three ignored).
The full corpus check passes with strict 15,105,590/15,105,590, cached text
62,075/67,866 and COM text 54,449/58,180. All 1,181 shipped packages and every
floor, ceiling and denominator remain unchanged. The direct saved-render oracle
report is unchanged; matching master-render errors improve 474 to 447 within
the fixed 21,407 cases, all paired MAD 0. Frozen closure records are retained in
plan/brief26c-a1 and the private corpus state.
The guarded residual scan finds 41 non-finite media paths, 21 REF and 2 WMF,
with no remaining knot-order first cause. Relative to the named baseline 35 media,
18 REF and 2 WMF, nine latent failures are now exposed: six media and three REF.
The last two REF cases are Cisco-SAN master 11 shape 102 geometry and NetApp-SAN
master 58 shape 102 text block, previously hidden behind knots. These remain out
of scope. The 3 supplemental Cisco EMF operation-budget refusals also remain named
and unchanged; no budget, floor, ceiling or denominator was altered.

| Vendor | Masters | Brief 26 after | M5.13f after | Failed |
|---|---:|---:|---:|---:|
| HPE | 3,572 | 2,725 | 3,540 | 32 |
| Lenovo | 1,198 | 1,186 | 1,195 | 3 |
| NetApp | 737 | 696 | 724 | 13 |
| Palo Alto | 194 | 182 | 182 | 12 |
| Dell | 1,041 | 959 | 1,037 | 4 |
| Total | 6,742 | 5,748 | 6,678 | 64 |

The supplemental Cisco files retain their baseline 143 masters, 136 rendered
and 7 failed: Secure Firewall 1200 is 13/13; Nexus 9000 is 123/130. The brief's
136 is the inventory's rendered count. The 6,742-master denominator is unchanged.

## M5.0 / #39: strict authoring cost and capacity (2026-10-17)

The shipped CLI executes commands strictly, publishing after each edit. The
five contributor-original `tools/bench` workloads were measured sequentially on
this M4 Pro, release baseline `13897b0` with timing-only instrumentation, without
competing builds or tests. These are measurements, not CI gates. Seconds below
include final save; the write column includes theme setup. Other includes command
execution, validation, palette work and measurement/output overhead.

| Drawing | Commands | Shapes | Total | Session clone | COW clone | Glue prepare | Reroute | Write | Import | Other |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rectangles-25 | 26 | 25 | 1.180624 | 0.000100 | 0.001495 | 0.440626 | 0.406785 | 0.268543 | 0.036387 | 0.026688 |
| rectangles-50 | 51 | 50 | 3.578707 | 0.000109 | 0.003621 | 1.414235 | 1.293961 | 0.740745 | 0.089088 | 0.036947 |
| rectangles-100 | 101 | 100 | 12.305644 | 0.000302 | 0.010366 | 5.047670 | 4.558970 | 2.368630 | 0.250205 | 0.069502 |
| data-40 | 121 | 40 | 9.405500 | 0.000310 | 0.013661 | 3.151358 | 2.898110 | 1.761081 | 0.228385 | 1.352595 |
| ports-1900 | 1900 | 163 | 666.761622 | 0.026569 | 0.993101 | 220.861962 | 172.414331 | 147.699954 | 13.249663 | 111.516041 |

Schematic slices (250 commands each, final slice 150): through 250: 15.369329s, through 500: 33.611981s, through 750: 52.162464s, through 1000: 71.302547s, through 1250: 90.172890s, through 1500: 110.265436s, through 1750: 170.824770s, through 1900: 122.967758s.

### M5.20 baseline for Brief 28 (2026-10-20)

The new baseline is `27f6a35`, measured in release mode with timing-only probes
and no competing builds or tests. The original M5.0 table above is unchanged.
Three new original workloads add grouped directors, bitmap host groups, mixed
glue, repeated CLI reopen/save invocations and editing an existing large drawing.
Every timing run exited 0. Packages, including all ten rectangle chunk saves,
are retained privately outside the code repository for the unchanged
`tools/bench/compare.py` equality gate.

Harness totals include final save. The rectangle chunks and large-edit include
process startup, open, final save and shutdown. Write includes theme setup;
Other includes command execution, validation, palette work and timing overhead.
Per-slice growth uses least-squares slope against 250-command positions, with
the final 150-command ports slice normalized to 250. Raw slice times are below.
Profile runs are separate and are not used for speed targets.

**Before, seconds.**

| Workload | Commands | Shapes | Total | Clone | COW | Glue | Reroute | Write | Import | Other | Peak MiB |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rectangles-25 | 26 | 25 | 1.067423 | 0.000041 | 0.001754 | 0.391320 | 0.354478 | 0.256348 | 0.038772 | 0.024710 | 40.640625 |
| rectangles-50 | 51 | 50 | 3.275094 | 0.000107 | 0.004394 | 1.273717 | 1.134025 | 0.725559 | 0.097411 | 0.039880 | 61.703125 |
| rectangles-100 | 101 | 100 | 11.010352 | 0.000302 | 0.012076 | 4.477974 | 3.939170 | 2.247818 | 0.264497 | 0.068516 | 97.875000 |
| data-40 | 121 | 40 | 7.796497 | 0.000278 | 0.011390 | 2.567406 | 2.332153 | 1.550430 | 0.225943 | 1.108896 | 69.703125 |
| ports-1900 | 1900 | 163 | 591.161486 | 0.034131 | 1.051108 | 195.461188 | 144.312287 | 143.598297 | 13.391234 | 93.313240 | 289.984375 |
| san-large | 2500 | 380 (312 roots) | 2081.825038 | 0.051456 | 2.491165 | 796.393289 | 277.548870 | 829.130499 | 30.649425 | 145.560335 | 335.953125 |
| shapes-377 | 2500 | 377 | 1509.977642 | 0.011532 | 2.144032 | 524.920634 | 461.364968 | 258.081846 | 32.718339 | 230.736291 | 371.500000 |
| large-edit | 20 | 377 final | 19.947635 | 0.000044 | 0.024984 | 6.557552 | 5.754557 | 3.148671 | 0.387779 | 4.074048 | 333.718750 |

| Workload | Slice ends | Slice seconds | Normalized slope (s per 250-command position) |
|---|---|---|---:|
| ports-1900 | 250, 500, 750, 1000, 1250, 1500, 1750, 1900 | 13.408013, 28.773202, 46.387173, 63.143763, 78.171742, 95.780084, 155.386693, 110.033543 | 23.944986 |
| san-large | 250, 500, 750, 1000, 1250, 1500, 1750, 2000, 2250, 2500 | 25.567662, 50.004520, 59.885243, 119.373225, 192.049607, 261.290014, 318.003051, 361.286276, 352.243243, 342.041014 | 43.248886 |
| shapes-377 | 250, 500, 750, 1000, 1250, 1500, 1750, 2000, 2250, 2500 | 20.463946, 47.434416, 74.948677, 103.684533, 129.571988, 157.006841, 190.050019, 229.053598, 262.166886, 295.596738 | 30.523505 |

### M5.23 final Brief 28 measurements (2026-10-20)

The profile-selected final change reuses immutable ShapeSheet resolution within
one evaluator. Inherited effective maps share allocations; bounded caches retain
bare-cell default availability and baseline source lookups. Construction errors,
cycle ordering, live formula overrides and all admission bounds remain unchanged.
Storage saturation falls back to the original resolver.

**After, seconds.**

| Workload | Commands | Shapes | Total | Clone | COW | Glue | Reroute | Write | Import | Other | Peak MiB |
|---|---:|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| rectangles-25 | 26 | 25 | 0.375954 | 0.000064 | 0.000715 | 0.175256 | 0.000047 | 0.162329 | 0.015120 | 0.022422 | 33.921875 |
| rectangles-50 | 51 | 50 | 1.066086 | 0.000066 | 0.001369 | 0.556253 | 0.000007 | 0.434079 | 0.046739 | 0.027573 | 51.859375 |
| rectangles-100 | 101 | 100 | 3.586051 | 0.000245 | 0.002787 | 1.982650 | 0.000023 | 1.380933 | 0.165235 | 0.054177 | 89.343750 |
| data-40 | 121 | 40 | 2.236225 | 0.000229 | 0.003294 | 0.411723 | 0.000013 | 0.984463 | 0.110656 | 0.725848 | 59.406250 |
| ports-1900 | 1900 | 163 | 239.031349 | 0.033780 | 0.068158 | 61.698092 | 24.322569 | 79.458668 | 11.606851 | 61.843232 | 302.046875 |
| san-large | 2500 | 380 (312 roots) | 787.703887 | 0.046675 | 0.162746 | 170.522382 | 107.299024 | 378.728294 | 19.872002 | 111.072764 | 320.312500 |

| Workload | Slice ends | Slice seconds | Normalized slope (s per 250-command position) |
|---|---|---|---:|
| ports-1900 | 250, 500, 750, 1000, 1250, 1500, 1750, 1900 | 4.474240, 9.625335, 14.723583, 20.008277, 28.075883, 47.918714, 82.001765, 32.152861 | 9.904242 |
| san-large | 250, 500, 750, 1000, 1250, 1500, 1750, 2000, 2250, 2500 | 12.345080, 13.861232, 21.345849, 59.607391, 91.657466, 122.212328, 151.397381, 124.467197, 95.546951, 95.202260 | 12.963917 |

Ports normalized last/first slice ratio: 11.977028.

| Target | Measured | Met |
|---|---:|---|
| ports-1900 speedup >=5 | 2.473155 | NO |
| san-large <180 seconds | 787.703887 | NO |
| shapes-377 <60 seconds | Quiet measurement pending | NO |
| shapes-377 last/first <=2 | Quiet measurement pending | NO |
| large-edit <10 seconds | Quiet measurement pending | NO |
| ports-1900 slice slope <=11.972493 | 9.904242 | YES |
| each completed quiet workload peak <=2048 MiB | 320.312500 | YES |

The final shapes-377 and large-edit quiet measurements remain pending. Their separate contended runs pass package equality but supply no accepted timing.

Acceptance remains partial for every target marked NO. The heavy real-session
witness still stops at its unchanged 64 KiB inspection limit after all 39 edit
events, with zero memory refusals. Its failing-last batch and 32-undo acceptance
are not reached. A separate filtered diagnostic is not acceptance and found only
16 undo entries. No witness or ceiling was changed to claim success.

All 18 benchmark/chunk saves, all 1,413 corpus resaves, all 26 CLI/MCP recipe
packages, five focused witnesses and ten optional panic-recovery packages equal
27f6a35 under the original masks. Four existing oversized MCP padding parts are
compared exhaustively in bounded partitions through the unchanged comparator;
no byte is omitted. All five source-only defect seeds fail intended equality
assertions and pass after exact restoration.

Final CI passes all eight gates: 690 tests passed, zero failed, three ignored.
Route sweep remains 28/29 with the named jump-three-crossings gap, closure 40
connectors/zero differences, SAN 80 Connects, strict 15,105,590/15,105,590 cells,
cached text 62,075 and COM text 54,449, generated outliers 9/max 10. Inventory remains
6,678/6,742 original masters, zero blanks or guard kills. All 27 frozen hostile
rows retain their original exits and bounds. The unmet performance/heavy rows
prevent two clean acceptance passes; they remain explicit open items for #39.

### Brief 28 acceptance measurements (2026-10-20)

Measured by the acceptance run on a quiet machine, instrumented release builds of
27f6a35 and c97bfe0 through `tools/bench/measure.py --cli --harness` under the guard.
These supply the quiet timings marked pending above.

| Workload | 27f6a35 seconds | c97bfe0 seconds | Speedup | Target met |
|---|---:|---:|---:|---|
| ports-1900 | 589.90 | 253.53 | 2.33 | NO (>=5) |
| san-large | 2039.77 | 790.00 | 2.58 | NO (<180) |
| shapes-377, ten invocations | 1523.06 | 426.13 | 3.57 | NO (<60) |
| shapes-377 last/first invocation | 294.78/20.87 (14.1) | 84.51/5.78 (14.6) | | NO (<=2) |
| large-edit, 20 edits | 19.79 | 9.83 | 2.01 | YES (<10) |

All 14 saved packages, and the office, SAN and fabric MCP examples rebuilt on both
builds, are byte-equal under the original masks. The heavy real session, with its
inspection filtered, completes all 39 edit events and the failing-last batch at
the 2 GiB default with no refusal; peak RSS about 609 MiB, rollback byte-equal.
That starting build retains 16 snapshots, not 32. M5.34 measured the intended
32 versions: 30,619,324 logical nonmedia bytes share 1,030,816 bytes of
unique source payload (1,664,317 bytes of actual buffer capacity). Charging
every snapshot separately estimates
523,463,616 bytes; charging each allocation once plus 1 MiB per snapshot
estimates 50,047,488 bytes. The history census now uses the latter accounting,
with the same 256 MiB default cap, 2 GiB ceiling and independent file bounds.
The aggregate node/resident census also charges reader-proven shared page and
master contents once; metadata and detached allocations remain separate.
The supplied heavy session now completes 39 events with zero refusals, equal
rollback and 32 undo snapshots. Final measured peak RSS is 611,844,096 bytes
(100.14 seconds, concurrent validation), below the unchanged 2 GiB guard.
shapes-377 keeps its per-invocation growth because every invocation reopens,
evaluates and writes the whole growing file. #39 stays open.

### M5.21 conservative routing scope

Strict publication records a weak identity for its validated predecessor. Proven
independent presentation, text and Shape Data edits can exclude all connectors;
geometry, connection-point, topology, page/document or uncertain formula changes
retain evaluated dependency validation. M5.71 narrows subsequent route writes to
named reasons: changed glue/endpoints, moved-placeable crossover for code 0, or
explicit/page routing policy requests. Empty connector sets avoid rerouting
evaluators after geometry validation. Shared glue targets reuse bounds
only within the same evaluator epoch, with a bounded cache and recomputation on
assignment or contextual effects. See [the engine rule](engine.md).

The route sweep remains 28/29 within 1e-6, with jump-three-crossings the existing
gap. The P4b closure remains 40 connectors, 1,344 compared cells and zero
differences. CI passes all eight gates (679 tests, zero failures, three ignored).
The benchmark captures compare 18/18 saved packages, and corpus/CLI/MCP captures
compare 1,439/1,439 packages, with zero byte differences under the existing masks.
Final performance and final-source equality measurements follow M5.22/M5.23.

### M5.22 immutable parts and picture ownership

Strict publication still constructs and evaluates the complete candidate. Whole
XML or serialized-byte equality allows unchanged parts to retain their original
allocation. A private reader proof then reuses admitted XML and typed page/master
contents. Changed document cells, relationships and media cannot use that proof.
Every logical XML node is still charged against the original 4,000,000-node
budget, and every file and session bound remains unchanged.

Pictures use copy-on-write ownership across document versions, undo and rollback.
The session census pins each picture identity and charges that allocation once.
The unchanged real-session witness now completes all 39 edit events without a
memory refusal, but its unfiltered inspection exceeds the existing 64 KiB result
budget. A separate filtered diagnostic confirms failed-batch rollback and finds
16 retained undo entries, below the requested 32. The full heavy-session target
is therefore still unmet. Neither witness nor ceiling was relaxed.

All 18 workload/chunk packages and all 1,439 corpus/recipe packages compare
byte-equal to the starting build under the unchanged masks. Five focused
geometry, dependency, page, document and picture witnesses also compare equal.
Full CI passes all eight gates: 686 tests passed, zero failed and three ignored.

The strict writer/import boundary refreshes dependent stored values, normalizes
RGB formulas and palette entries (including removed F), publishes inherited
instance cells and caches, allocates relationships and validates the package.
It also retains source state used by subsequent writes.

Saving currently preserves edit history: a fixed connector with ConFixedCode=2
and LocPinX=Width*0.5+Sheet.1!PinX-1.75 gains local Geometry1.X1 when its target
moves away, then retains literal X=0 when it moves back. One late route leaves
that inherited zero without a local cell. Batch mode is shelved until saving
becomes independent of edit history; that refactor is future work.

Connector lanes (M5.39/M5.40, Brief 34b): Charles adopted the restricted
recurrence as the lane rule: exact on the restricted family, approximation
elsewhere. Generated CI tests cover 20 restricted cases and three hold-outs,
with in-gap trunk coordinates within 1e-6. Horizontal final connectors keep
our in-gap trunk where Visio chooses the target-row crossing; vertical terminal
legs can also retain the existing tie/glue difference. No new general-rule
explanation or native lane witness is claimed. Existing sweep remains 28/29;
`jump-three-crossings` remains a separate endpoint-packing gap.

Measured approximation differences (ours minus Visio, inches, connector ID
order):

- `counter-h-5-g3`: central-cut deltas -0.0625, 0, -0.0625, +0.1875,
  -3.09375. The final value includes the known outside-gap route choice.
- `counter-h-5-g0p75`: -0.0625, 0, -0.0625, +0.1875, -0.84375.
- `sprig-2`: connector 3 endpoints agree; connector 5 begin differs by
  (-0.125, 0), end by (0, +0.125). Fan-out port selection remains a named gap.
- `sprig-6`: begin deltas for IDs 3/5/7/9/11/13 are (+0.25,+0.25),
  (+0.25,+0.125), (0,0), (-0.125,0), (-0.25,+0.25), (-0.25,+0.125).
  End deltas are (+0.25,+0.25), (+0.25,+0.25), (0,0), (0,+0.125),
  (-0.25,+0.25), (-0.25,+0.25). These endpoint differences are not lane parity.
- `native-large-300`: Visio's longest horizontal trunks are at y = 27.8125,
  27.6875, 27.875, 27.75, 27.9375, 27.625, 27.5625, 27.84375, 27.78125,
  27.90625. Our source-facing band gives 1.6875, 1.625, 1.5625, 1.65625,
  1.59375, 1.53125, 1.671875, 1.640625, 1.609375, 1.578125. Absolute
  displacement ranges from 25.890625 to 26.34375 inches. Full geometry still
  matches 0/10 connectors, with 392 route/frame-cell differences (333 before).
  The rule intentionally does not reproduce native-large-300's target-side band.

The existing equal-length-route choices in `lattice-3`, `lattice-5`,
`lattice-7` and `sprig-2` remain unresolved. Visio's state-dependent ordering
and fan-out ports remain observation limits, not new reverse-engineering work.

Router capacity (M5.32 to M5.33, #76): connectors with at most 256
placeable, non-permeable candidates retain the original obstacle set and order.
Above that count, routing gathers candidates intersecting the union of the two
end boxes grown by twice max(abs(LineToNode), 1.5 abs(LineToLine), 0.01)
per axis. The margin doubles when a route reaches the corridor edge or fails
geometrically, until the route is clear or every candidate is included. Each
connector retains at most 4,096 candidate boxes and makes at most 32 corridor
attempts. This combined bound includes local blocking obstacles and outside
boxes whose projected edge coordinates affect grid tie choices inside the
corridor. Those outside boxes supply grid coordinates, not local collisions.
The existing bounds remain 16,384 grid vertices, two direction states per
vertex and 16 times the vertex count in the queue. Finite coordinates remain bounded to 1,000,000 internal
inches. Capacity exhaustion in endpoint planning or rerouting publishes the
edit with `route_warnings`, preserving glue. Degraded orthogonal connectors use
a straight segment when aligned, otherwise one vertical-first elbow; tree
style 17 keeps its vertical-first midpoint jog. Straight styles 2 and 16 keep
a straight segment and do not gather obstacles. Geometry errors still abort,
including invalid boxes found after the selected-obstacle cap is reached; the
router validates remaining candidates without retaining more than 4,096 boxes.
On these newly routable pages, exact inherited Height and second-row Y duplicates
are omitted as Visio does on save; pages below the old cap keep their representation.
Save includes outstanding degraded connectors in its warnings; `route.reroute`
retries them. Undo restores both the drawing and degraded-route status in one
ordinary step. The generated exactness tests compare 50 connectors on each
of twelve pages (300, 600 and 1,000 placeable shapes in four layouts) against
the full obstacle set within 1e-9. All 600 routes agree; each far-barrier page
requires 600 corridor growths across endpoint planning and routing. Recursive
nested clusters require 50, 55 and 59 growths at the three sizes; their connector
pairs span five hierarchy levels. The earlier separated-grid fixture is retained
privately as supplemental flat-cluster coverage.
Final Visio open/resave checks retain the degraded connector and all 130-pair
routes with zero repair or route differences. The informational native Visio
300-shape/10-connector witness matches 0/10 routes within 1e-6; large-page
Visio route parity is not established, and this brief does not tune to it.
The final 1,000-placeable-shape/500-connector glued move and save takes 6.05
seconds with no warnings and 492,716,032-byte peak RSS. All 1,000 Connects
remain, and the changed route ends stay on their targets. The hostile
20,000-placeable-shape/10-connector move passes guard60/2048 in 11.81 seconds
with ten obstacle-capacity warnings and 1,313,423,360-byte peak RSS, without
an abort or kill. These measurements overlapped validation and background backup.
All eight Brief 28 benchmark workloads remain within the unchanged 10%
allowance (largest regression 5.85%); all 18 benchmark packages and 1,439
corpus/recipe packages retain equality under the existing masks. Full CI passes
701 tests and all eight gates. The full corpus check retains 15,105,590/15,105,590
strict cells, 62,075/67,866 cached text metrics, 54,449/58,180 COM text metrics
and nine generated outliers against the unchanged maximum of ten.

History admission: the 4,000,000-node retained limit remains unchanged. After
successful publication (or opening a stencil), oldest undo then redo snapshots
yield before the next transaction, reserving two current-document-sized copies
for editing and re-import. The existing 32-snapshot and 256 MiB estimated-source
limits also remain. Active documents and stencils are never evicted. The strict
release CLI completed 40 edits with the 608,318-node WFDEP_M.VSSX stencil and a
303,473-node synthetic document under guard.sh 20 2048: 5.31 seconds and
645,709,824 bytes peak RSS after review fixes. Node headroom predicts the next
same-sized edit; a substantially larger edit can still reach the unchanged
admission limit. Reads, failed commands and undo/redo do not trigger capacity
eviction.

Brief 22 (2026-10-16): the MisterDiagram rename changes no parity score or feature gap. Dated measurements below retain their original names and paths.

Status: pre-alpha, M0 through M3 met under the recorded gates. P4a met on 2026-10-15 under the straight-route ruling. M4 plan gates are met on 2026-10-15 under the closure-2 rulings and two clean frozen passes. The carried rendering and routing gaps remain measured below.

## P5a acceptance under the route-geometry ruling (2026-10-17)

Fresh MCP SAN and CLI office drawings open and save with **zero repair
differences** under Charles's narrow router-owned Geometry ruling. SAN retains
80 Connects and all 40 routes; office retains 18 Connects and all nine routes.
The named rule numerically judges 296 SAN and 28 office Geometry cells within
absolute 1e-6. Eight SAN values change within that bound; zero office values
change. All formulas, other cells and structural presence remain exact.
Equal-size renders pass unchanged ceilings: SAN 1575x759, MAD 0.868280 and
1.564631% over16; office 795x723, MAD 0.598729 and 1.246372% over16.

Binary-grid layout and narrowly omitting inherited TextPosition literals resolve
the remaining authored-input differences. The original 170/9 and intermediate
8/0 failures remain preserved privately, along with the fresh inputs and saves.
The ruling and eight witnesses are in docs/file-format-parity.md. Arithmetic
cancellation stays deferred. Both human visual verdicts are pending; no human acceptance is claimed.
Local CI passes all eight gates with 586 tests. The four regression numbers
remain 28/29, 80 Connects, 40/0 and 15,105,590/15,105,590 cells. All five
benchmark packages remain byte-equal under the original GUID/time masks.
Eight source seeds fail their intended assertions and pass after restoration.

## P5a / M5.1: headless inspection

Control aliases and evaluated document/shape inspection are implemented with
schemas, hostile-parameter tests, inherited text/data and group-bounds coverage.
M5.2 supplies fourteen stdio tools; the Automation control-channel row is D.
Strict transactional batches preserve every per-command publication, restore
all session state on failure, and retain one undo step on success. Exact saved
packages and the Python stdio two-boxes recipe match strict CLI execution.
Layout and MCP topology pass fresh P5a VM acceptance under the named route-geometry rule.
Inspection has a bounded response and reports alignment bounds in page inches.
Reference: [Shape](https://learn.microsoft.com/en-us/office/client-developer/visio/shape-element-shapes_type-complextypevisio-xml).

## P5a / M5.3: facing-side static glue

connect.sides creates or reuses inbound side-center connection points and glues
both ends statically. The fresh route/side-glue original has 5,351 cells;
its rebuilt dump has 5,349 eligible cells, two hook exclusions, zero differences,
and route coordinates within 1e-6. Existing regression populations are unchanged.
Reference: [GlueTo](https://learn.microsoft.com/en-us/office/vba/api/visio.cell.glueto).

## P5a / M5.4: rows and fan layout

layout.rows centers explicit row counts in a page region, using the larger of
BlockSize and twice LineToNode clearance as the default gutter on each axis.
This is an original deterministic layout policy, not a claim of Visio's general
Re-Layout Page algorithm. layout.fan assigns distinct hub points in spoke order,
reroutes and reports centerlines crossing selected alignment-box interiors.

The rewritten SAN retains 24 switches, 40 ISLs and 80 Connects; its ink and
bounds regression passes with no ISL entering a switch. Fresh Visio route
preservation is checked with M5.5. General flowchart/hierarchy layout remains
partial, and the existing endpoint-packing gap is unchanged.
References: [BlockSizeX](https://learn.microsoft.com/en-us/office/client-developer/visio/blocksizex-cell-page-layout-section)
and [LineToNodeX](https://learn.microsoft.com/en-us/office/client-developer/visio/linetonodex-cell-page-layout-section).

## G0: Contributed fixes

- PR #4 (Matheus Breguêz): a self-closing element no longer bypasses the OPC XML depth cap; `depth_boundary_is_independent_of_empty_element_syntax` and `public_xml_parser_enforces_depth_for_both_empty_element_forms` hold MAX_DEPTH for both element forms. Closes #1.
- PR #5 (Matheus Breguêz): VBA project parts are classified by OPC content type as well as filename, so a renamed payload is dropped and flagged; `typed_vba_parts_are_removed_with_default_and_override_content_types`. Closes #2.
- PR #6 (Matheus Breguêz): macro-enabled stencils and templates (.vssm, .vstm) are admitted by the package validator and the CLI; `imports_macro_enabled_stencils_and_templates_without_vba_payloads`. Closes #3.
- PR #35 (Matheus Breguêz): TRIM evaluates with the MS-VSDX whitespace set; the reference example and all 23 scalars are tested in `crates/sheet/tests/trim.rs`, imported-cell recalculation in `crates/vsdx/tests/trim.rs`. Closes #7.

## G1: Remaining ShapeSheet fidelity

The Phase 1 reader loads all 1387 corpus files; 5548 deterministic mutations produce no panics.
Formula syntax and local/cross-scope evaluation are implemented with bounded errors.
104 function names, master/style/default inheritance and dirty recalc are implemented.
CLI dumps and both numeric corpus oracles are implemented. Full shipped cached accuracy is
97.978884%; resolved accuracy is 98.763183%, with shipped dump coverage 104/1181. Unknown functions,
complete host font IDs and implicit master-child materialization remain open.
Dormant CAD geometry algorithms resume in Phase 2.

M2.8.2 extends main-part validation and CLI info to macro-enabled stencils and
templates. Six package families are admitted, using package metadata for type
validation. Synthetic imports strip conventional VBA parts and preserve opaque
content; no runtime or rendered fidelity measurement is claimed.

Phase 1 acceptance and two independent frozen verification passes are complete. Further
numerical fidelity, complete theme/text hosts and geometry remain later work. Keep the
Phase 2 planning estimate at 70 to 110 hours: renderer, text and theme work has not yet
been measured. Phase 1 took approximately 2.3 wall-clock hours with parallel agents.

## Phase 0 open work

- Visio acceptance resolved in M0.9: normal-process launch and attachment accepted both test files with 9257 cells and zero errors.
- Shipped dump: 104/1181 files complete after four hours; all 1181 files copied (725 stencils, 456 templates). Resume in later background sessions. Charles explicitly excludes this remaining dump coverage from M0 blockers.

## G2: Whole-file info input buffering

Phase 1: info reads the whole compressed file before package checks, within the inherited
deckcraft caps. Review finding N-3 is recorded; no Phase 0 change.

## G3: Closed stderr handling

Resolved in Phase 1 CLI: stderr writes are fallible and their errors are ignored while preserving the failure exit status. Review finding N-4 originally measured exit 1 without panic.

## G4: M1 discovery follow-up (M2.0)

S-1 separates literal, empty and non-literal formulas in both oracle reports. S-2 excludes
No Formula and filters effective inherited formulas, with Charles authorizing a new floor
on that corrected denominator (at least 97%). S-3/S-4 fix explicit inches, master drawing
units and complete COM Connection/Actions rows. S-5 records the document evaluator in L2
vsdx with L1 host interfaces for the upcoming theme/text implementations.
Regression: `basic_rectangle_corpus_has_every_com_identity_and_unit`; all 5748 source rows
have a computed identity and matching units. N-1 compares an empty V with empty Text only.

All five M2.0 closure checks pass. Final strict cached rate 97.595111%; resolved
99.152024%, with non-literal resolved 99.836044%. Read-only shipped coverage 104/1181.

## G5: Rendering (Phase 2)

M2.1 implements all geometry row types in y-up inches, section flags and local/page
transforms. Fifteen kinds have private corpus witnesses; relative Beziers, spline/NURBS
equivalence, clipping and hostile inputs have numerical regressions. The original CAD
editing algorithms remain dormant after their two earlier retarget failures; the active
row converter is new. Fills, lines, themes, text, images and all output formats remain next.

M2.2 paint primitives now cover procedural fill patterns 0..40, gradient stops with alpha,
line patterns 0..23, cap/join/compound bands, straight-corner rounding and arrow kinds 0..45.
Mixed curve/line corner rounding and precise curved-arrow profiles still need render-oracle work;
no visual score is claimed before Step 6. Marker size extrapolation outside corpus sizes
1,2,4 remains unmeasured.

M2.3 removes all eight theme functions from hooks and adds package theme/variant lookup,
no-theme defaults, gradient stops and basic effect values. Full oracle1 is98.128577%,
oracle2 is99.192198%, and theme-only COM is99.875218%. Theme cached accuracy is91.793858%:
remaining font IDs, style/color details and effect completeness must be judged alongside
rendered output. No raster fidelity claim. Theme and text host counts are reported separately.

## Punctuation line breaks (#118, M5.145)

Recorded synthetic layout observations refine the UAX #14 opportunities only
when the next character is U+0021 through U+024F and the break is not mandatory:

- Clear the opportunity after U+007D (closing brace), U+007C (vertical bar),
  U+0021 (exclamation mark), U+003F (question mark), U+2026 (ellipsis), or
  U+2010 (hyphen).
- Set the opportunity after U+005C (backslash).
- Set the opportunity after U+002F (slash) or U+002D (hyphen-minus) before an
  ASCII digit, only when the preceding character is an ASCII letter or digit.

The mid-word fallback already matches: a word that does not fit breaks at the
last character that fits. The fit threshold also matches across 65 synthetic
shapes around TEXTWIDTH. Mandatory breaks, trailing no-break spaces and other
opportunities retain their previous behavior. Public tests:
`witnessed_punctuation_break_opportunities` and
`witnessed_punctuation_wraps_at_seventy_percent_width`.

Five observed rows remain open: U+2011 and U+00A0 have the same layout but are
written with another character in Visio's SVG export; a soft hyphen (U+00AD)
is drawn as a hyphen at the break; U+200B has a remaining break difference;
and CJK fallback width differs between a local build and the release build.
The CJK result remains an open question and was not investigated here.

## G6: M2.4 text fidelity work

The P2-followup embedded Latin pack resolves the missing Calibri-substitute resource.
The preceding blocked measurements follow as history: the substitute was absent from the read-only craft-fonts checkout.
All seven tested default families resolve to BIZ UDPGothic. Full oracle 1 is 95.161026%
against 97.5951%; text-only COM is 20.248276%. Do not commit this Rust work until CI
passes. The copied text layout, resolved run adapter and function dispatch are partial.
Empty-text minimum lines, precise metrics, dynamic field formatting, inherited tab
sets and aligned tab placement remain open. Rendering, export, contact sheets, renderer
fuzzing, performance gates and independent M2 review have not been reached.

M2.4.0 adds all 18 requested pinned font files, attribution and notices, and the authorized 90% text promotion gate. Arimo variables shape directly. Main floors stay fixed and theme stays included; a deferred text bucket is not milestone acceptance.

M2.4 now supplies font-size percentage spacing, a minimum empty line, trailing paragraph
spacing, aligned tab placement and formatted nonvolatile fields. The original empty-label
height matches its corpus witness. Full text metrics and all rendered text remain measured
gaps until the later render and promotion gates; date/document fields still use their
saved display while their separate hooks remain deferred.

M2.5 provides PNG/JPEG and EMF foreign objects, page/background/layer rendering and PNG, SVG and vector PDF backends. The generated 204-file output sweep passes. This does not measure pixel agreement. EMF+ and unknown metafile records are skipped with diagnostics; unsupported raster operations and clip subtraction remain visible warnings. Compound line offsets, explicit gradient-stop painting, shadow/effect rendering and inherited child materialization still require renderer work.

## G7: Phase 3 text fidelity after the accepted M2 human gate

Charles accepted the human gate on 2026-10-12 at 16:45. Four one-pixel boundaries
are accepted under the common-area rule; they remain visible measurements.
Text promotion and the 97.4911% oracle1 floor stand. Render CI is mandatory again.
Independent closure passes 2 and 3 are clean. The aggregate caller-built
sheet-budget issue from pass 1 is fixed and regression-tested. Phase 3 is in progress; writer acceptance remains pending.

The last full text snapshot has 6087 cached and 1311 COM failures. Counts below are
measured buckets or confirmed witnesses, not a disjoint root-cause census. A
bucket can contain additional causes; do not treat a representative witness as
proof that every row has that cause. Phase 3 must complete that attribution.

| Phase 3 item | Count and witness | Remaining work |
|---|---|---|
| Segoe font identity and compatible metrics | Dominant User.Width delta bucket: 360 cached, 180 COM; User.MenuItemTextSize: 262 cached, 90 COM. MWFNAVCTRL_M master 17 shape 464 and MWFCONCTRL_M master 125 shape 221 | Resolve portable font identity and compatible metrics; no system font scan |
| Date formatting | #VALUE! buckets: 309 cached TxtHeight, 108 User.TextHeight, 80 Height (497 cells); CALNDR_M master 9 shape 7 is a confirmed DATE/FORMATEX witness | Convert ISO-date hook values for formatting and implement missing date-picture tokens; classify the rest of the error bucket |
| Locale2057 | FORMAT and FORMATEX accept every language ID and format with the en-US picture rules (#90, 2026-10-24); the 96 cached TxtHeight cells that reported the unsupported locale now evaluate. Locale-specific number and date pictures (en-GB dates, decimal separators) are an approximation until witnessed | Witness en-GB date and number pictures on the VM, then locale rules |
| Fine rounding | 87 cached TxtWidth failures in the -0.000916-inch bucket; AZURECLOUD_M master 422 shape 5 | Resolve remaining metric quantization; broader TxtWidth bucket 1124 is not all rounding |
| Master-scale context | 1 confirmed failing witness: APPL_M master 7 shape 5, within 1054 cached TxtHeight failures; master 2 shape 5 is a matching counterexample | Attribute remaining scale failures and model the master-specific context without breaking correct scaled text |

Other cached buckets include 1742 User.Width, 746 Width, 198 Height and 26 DirArrowOffset;
these overlap the categories above. Complete failure and witness lists remain in
the private corpus report. PDF reading order still needs
stronger fidelity coverage beyond nonempty text. Performance budgets are not yet
frozen; the gate decision froze pixel ceilings only.

## G8: Phase 3 EMF+ and compound-line fidelity

Charles explicitly defers these from the M2 gate. Compound-line fidelity has
4 non-default generated witnesses (line/compound-1 through compound-4),
plus the compound-0 control; the line group passes
its frozen ceiling. EMF+ payload interpretation has 17 comment records in 1 generated
foreign-object drawing and is deferred to Phase 3. The legacy fallback remains rendered, with unknown records skipped.
The seventeen EMR_COMMENT records in generated/image/emf.vsdx, media/image1.emf,
contain the following EMF+ record IDs. Offsets and sizes identify the private
witness without copying its artwork or payloads.

| Comment | EMF byte offset | Payload bytes | Inner record IDs (record bytes) |
|---|---:|---:|---|
| 1 | 108 | 32 | 0x4001(28B) |
| 2 | 152 | 144 | 0x4030(16B), 0x4022(12B), 0x402a(36B), 0x4032(28B), 0x402a(36B), 0x4004(12B) |
| 3 | 392 | 128 | 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x400a(36B) |
| 4 | 744 | 328 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(60B), 0x4008(72B), 0x4015(16B) |
| 5 | 1332 | 192 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4004(12B) |
| 6 | 2260 | 288 | 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x400a(36B) |
| 7 | 2784 | 328 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(60B), 0x4008(72B), 0x4015(16B) |
| 8 | 3372 | 192 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4004(12B) |
| 9 | 4300 | 412 | 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(144B), 0x4014(16B) |
| 10 | 5020 | 256 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(60B), 0x4015(16B) |
| 11 | 5568 | 192 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4004(12B) |
| 12 | 6492 | 372 | 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(60B), 0x4008(44B), 0x4015(16B) |
| 13 | 7120 | 308 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4008(60B), 0x4008(52B), 0x4015(16B) |
| 14 | 7668 | 216 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x400a(36B) |
| 15 | 8076 | 192 | 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4025(16B), 0x401f(12B), 0x401e(12B), 0x4021(12B), 0x402a(36B), 0x4004(12B) |
| 16 | 8976 | 200 | 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x402a(36B), 0x4026(16B), 0x4008(24B), 0x4034(12B) |
| 17 | 9320 | 16 | 0x4002(12B) |

M2.4.5 text regressions fix final-run advances, indented empty fields, numbered decimal pictures, local inherited display units and integral fractions. Segoe-related font IDs and matching metrics remain unresolved. `text_metric_terminal_fields_and_unit_override_witnesses` covers the concrete fixes.


M2.9.1 closes the shipped blank-cell blocker:1108/1108 contact drawing areas now
have ink, compared with465before. This is a coverage claim, not pixel parity
for every shipped master. Scene warnings remain visible, including unsupported
foreign records and foreign objects without painting operations.

## Phase 3: extreme stroke inputs (M2 review N-4)

Two synthetic review cases remain explicit stress-test work: a50-inch line
weight, and a custom dash array whose entries sum to zero. Audit the first for
bounded stroke expansion and raster memory across PNG/SVG/PDF. Scene validation
already rejects non-positive dash cycles; retain end-to-end malformed-metafile
coverage as follow-on work so no earlier expansion bypasses that check. These
are2review cases, not2measured corpus failures; no generated oracle input or
ceiling was changed. They do not establish compound-line fidelity, which remains
the separately deferred Phase3 formatting gap.

## G8: Phase 3 per-file render outliers

P3/M3.0 retains the frozen group pixel ceilings and aggregation. The additional
count ratchet fails `corpus check` above ten individual pixel outliers. Regression:
`per_file_outlier_ratchet_rejects_eleven_even_when_groups_pass`.

The ten current files, relative to `corpus/generated/`, are:

- `connector/dynamic-glue.vsdx`
- `connector/move-before.vsdx`
- `connector/static-glue.vsdx`
- `line/compound-1.vsdx`
- `line/compound-2.vsdx`
- `line/compound-3.vsdx`
- `line/compound-4.vsdx`
- `image/emf.vsdx`
- `page/metric-scale.vsdx`
- `text/multiline-wrap.vsdx`

The 6,087 cached and 1,311 COM text failures, 17 EMF+ payloads, compound-line
fidelity and two extreme-stroke cases above carry into Phase 3 as counted gaps.

## G9: Phase 3 writing and from-scratch acceptance

Authored Font values (M5.142, #56): formatting commands now write literal face
names without formulas and keep the faces registered in `FaceNames`. The Visio
witness of 2026-11-09 has four cases: numeric Font values resolved to the default
face; adding FaceName ID attributes did not change that result; face-name values
resolved the requested fonts; and a natively authored drawing also stored names.
A FaceName ID attribute is not read for this resolution, and its existing removal
by the writer is unchanged. Untouched numeric and named Font cells retain their
source spelling. Files authored by 0.1.0-beta.5 and earlier keep numeric cells
until the font is reapplied through text formatting. Public `font_names` tests
cover authored literals, preservation of other shapes, composition, paragraph
runs and imported masters. Reference:
[Font cell](https://learn.microsoft.com/en-us/office/client-developer/visio/font-cell-character-section).

M3.1 provides the typed skeleton, observed style/cell sets and an authored
connector master with fresh UUIDs. Tests: `skeleton_parts_styles_and_fresh_connector_identity`,
`skeleton_cell_set_matches_blank_and_probe_observations`,
`rectangle_rejects_hostile_coordinates_and_text`. M3.2 adds model-driven writing,
opaque payload preservation, scalar cache recalculation and bounded hostile-model
validation. Tests include `unknown_parts_and_extensions_survive_modelled_edits`
and `serialization_does_not_apply_setf_actions_to_later_caches`. All 1,387
packages read-write-read and 5,548 mutations produce zero panics. Stencil/template
output, full dump/render measurement and the 230-file Visio acceptance remain
pending; structural re-reading does not establish save fidelity.
M3.3 adds explicit drawing/stencil/template output. The stencil retains masters
and a PageSheet-only metadata entry while removing drawing page parts. Tests:
`authored_stencil_and_template_retain_their_distinct_contracts` and
`existing_shipped_stencil_and_template_write_and_reopen`. Visio acceptance is
still pending.

M3.4 adds complete local-cell and fixed-viewport render comparisons to the
round-trip gate. Final CI passes all eight gates, including the 1,387-package
cell test at its 99% floor and the 256-package quick render set. An earlier quick diagnostic measured zero MAD and differing fraction for
every original/rewrite pair, with no render errors (769 master images plus
223 page images). The final full render sweep
and exact full cell rates must be recorded from a current-tree corpus check;
an older diagnostic run was stopped at the requested session handoff. No
230-file Visio acceptance or thumbnail acceptance is claimed.

M3.5 pre-VM acceptance preparation covers230packages and540page/master images.
Nineteen selected shipped images cannot yet render: ENTITY_U(2, CHAR), USTRME_U(1,
cycle), EEPATH_U(2, REF), UMLSEQUENCE_INTERACTIONFRAME_M(2, LISTORDER), PTSKST_M(6,
transform/value errors and a text cycle), SOCIAL_DISTANCING_M(6, unsupported foreign
image, cycles and text/transform value errors). These are explicit failed images,
not omitted comparisons. The full corpus sweep will provide broader counts.
The five scratch model constructions build and re-read, but Visio open/repair and
thumbnail acceptance remain unmeasured until the VM report completes.

### M3.5 acceptance remains blocked (2026-10-13)

The run has 225 completed status files: 224 opened and saved, one rejected on
open. SOCIAL_DISTANCING_M also logged OPEN OK but timed out during its dump and
has no completed status. Four subsequent templates were not reached. The reporter's
repaired=0 counters are unmeasured because it exits each failed-file comparison;
they are not evidence of zero repairs.

The harness calls ZipFile.OpenRead(saved) while Visio still holds the SaveAs file
open. That sharing violation affected all 224 completed saves, before part listing
and PNG export. A follow-up must export while open, close the document, then inspect
and hash the saved ZIP. The failure is in our harness, not evidence that the writer
passed or failed repair checks. Preserve this attempt and its hashes before rerun.
The timeout recovery also exposed an existing PowerShell quoting error in the
runner's `Write-Output ...; forcing stop` diagnostic. Its log is retained.

scratch__dynamic-glue.vsdx was rejected as corrupt. It is also the authored PNG
thumbnail case, so the cause is not isolated between thumbnail and connector/package
construction. scratch__rectangle-text.vsdx (no thumbnail) opened and saved, but its
repair and render checks remain unmeasured. No thumbnail acceptance conclusion is
claimed beyond this observed open/save behavior.

Full host round-trip cells: 15,080,738/15,080,738 (100.000000%). All successfully
compared original/rewrite images have MAD=0, fraction=0 and no size mismatch.
There are 568 master and 74 shipped-page render errors, 642 total. The full render
gate fails. Generated Visio comparisons pass all ten groups, with ten disclosed
outliers, four tolerated one-pixel differences and zero hard size failures.

Fresh coverage: 1,387 packages, 1,181 shipped, 413 completed shipped dumps,
626 dump files. Shipped cached oracle: 4,675,663/4,783,865 (97.738189%), above
97.491100%. COM: 27,416,668/27,803,388 (98.609090%), below 98.624100%.
Text remains promoted: cached 61,748/67,797 (91.077776%); COM 16,631/18,113
(91.818031%). Coverage grew; no floor, ceiling, denominator or corpus observation
was changed. Parity remains partial at 25%.

M3.7 thumbnail item CLOSED by Charles's P3-closure decision and diagnostic variants:
all five scratch documents now omit thumbnail parts and relationships. The existing
EMF round-trip remains byte-preserving. PNG rejection is isolated by v1-nothumb;
the separate dynamic-glue issue and post-save repair comparisons remain open.

### M3.9 carried renderer gaps

The previous full original-side sweep had568master and74page failures (642total).
These remain renderer work for a later pass. Identical failures on both sides of a
read-write-read pair are equal for the writer gate under Charles's P3-closure rule;
one-sided or different errors still fail. Equal errors are reported separately and
are not assigned pixel scores. Generated Visio comparisons retain their frozen gates.

| Original error class | Count | Witness |
|---|---:|---|
| transform #VALUE! | 272 | ms-shipped/1033/BPMN_ADDRESS_CHANGE_PROCESS_M.vstx#master5 |
| #VALUE! | 74 | ms-shipped/1033/BCKGRN_M.vssx#master7 |
| #CYCLE! | 70 | ms-shipped/1033/BASFLO_M.vssx#master9 |
| REF | 64 | ms-shipped/1033/BLDCOR_M.vssx#master8 |
| CONTAINERSHEETREF | 62 | ms-shipped/1033/BPMN_ADDRESS_CHANGE_PROCESS_M.vstx#master4 |
| LISTORDER | 33 | ms-shipped/1033/CROWHRMANAGEMENTSYSTEM_U.vstx#master2 |
| image format undetermined | 21 | ms-shipped/1033/BPRES_M.vssx#master7 |
| #NUM! | 16 | ms-shipped/1033/BLDCOR_M.vssx#master1 |
| CHAR | 16 | ms-shipped/1033/ENTITY_M.vssx#master1 |
| #NAME? _UCON_GEOTYP | 6 | ms-shipped/1033/COMOLE_M.vssx#master10 |
| #NAME? LISTMEMBERCOUNT | 4 | ms-shipped/1033/WFCTRL_M.vssx#master11 |
| #DIV/0! | 2 | ms-shipped/1033/PROCESS_M.vssx#master20 |
| #NAME? _UCON_ENDTYP | 2 | ms-shipped/1033/IDEF0_M.vssx#master8 |

### P3-closure acceptance blockers (M3.11, 2026-10-13)

- 230/230 opened, 230/230 repaired by the frozen comparison:4,107 literal/part differences
 and295,787 source COM differences. Basic probe witnesses BulletStr 0 versus empty,
 LangID 1033 versus en-US, and TextBkgnd 26 versus#ffffff.
- All 5 scratch saves add thumbnail.emf despite the explicitly required thumbnail-free
 input. Preserve both the construction rule and the strict repair result; do not exclude it.
- Scratch three-masters loses all 3 master parts and masters.xml.rels on Visio SaveAs.
 Scratch metric/background/layers has99 literal/part and323 source COM differences.
- Acceptance render failures remain in 7 groups: blank-pages, from-scratch-pages,
 from-scratch-masters, generated-masters, shipped-stencil-masters,
 shipped-template-masters and shipped-template-pages. The10named generated page groups pass.
- Promoted COM text27,360/30,261 =90.413403%, below the unchanged 90.713900% floor.
 Remaining text failures: 6,049 cached,2,901COM. Main COM coverage rebase does not waive
 the independent sticky text ratchet. Coverage is 702 completed shipped dumps.
- Frozen milestone verification cannot close while the measured acceptance and text gates fail.

Per-file JSON and full worst-file lists are retained privately in
corpus/_state/m3/accept-report.json and corpus/_state/P3-closure-report.md.

### M3.12 source-cache correction

The M3.11 source COM count above is historical and unreliable: its expected dump
resolved inherited providers rather than the local values actually written. The
claim that Visio normalized the original BulletStr, LangID and TextBkgnd values
was also wrong. Our writer replaced those values. M3.12 preserves unchanged local
caches, with raw arrow/probe/SITACC regressions and typed dirty-cache tests. The
historical acceptance results still need the M3.18 restatement; this fix alone does
not close Visio acceptance.

P3-closure-2 M3.13 supplies missing inherited instance caches and preserves existing
local `Inh` records. The basic-rectangle exact-cell-set regression passes, including
reconstruction of its Geometry and Connection caches. Visio export validation of the
resized scratch master remains pending the new acceptance run. This does not yet
close the dropped-master render gap.

M3.14: authored master content IDs now start at 5 and invalid lower IDs are rejected.
Original Visio ID 4 is retained with a source-byte witness (PHONE_CONN_U.vstx).
Host regressions pass; the three live master counts and PNG sizes await the fresh
M3.23 acceptance run. No live acceptance claim is made from host tests.

M3.15 host fixes cover the missing background relationship, stale page links, dangling
Connects and metric default-unit metadata. Millimetre and metre contexts have separate
regressions. The scratch metric COM/part count above remains historical until rerun.
The renderer's background-chain depth bound is128; the writer permits bounded acyclic
chains beyond it. No corpus failure is attributed to that synthetic limit.
M3.16 closes the host-side missing routed-state defect for the authored connector.
Straight horizontal, reverse, vertical and diagonal route regressions pass. Live gap
ink and two-Connect acceptance remains pending; the earlier COM result alone did not
prove visible routed geometry.

M3.18 restates the historical run on unchanged inputs and Visio output: 230 opened,
230 repaired, 30,237 literal/part differences and 180,294 source COM differences.
The 17,223 unobserved style-local XML cells are listed separately, with unchanged
numeric eligibility and mandatory literal XML comparison. The reporter also
separately discloses 1,296 phantom PageSheet unit slots and 14 MasterType rewrites.
These replace the unreliable M3.11 counts above. Fresh writer acceptance is pending.

### M3.21: pinned COM text cohort ruling

Charles's P3-closure-2 M3.21 authorizes the same coverage rule for sticky text COM.
Old text: 12807/14118 = 90.713982150%, meeting the 90.7139% contract.
New text: 14553/16143 = 90.150529641%. Combined: 27360/30261 = 90.413403391%.
The combined sticky text floor is 90.413403300%, rounded down at nine decimal places.
The cached text floor is unchanged. Pinned historical 702-dump main COM remains 44,046,421/44,727,163 =
98.478012120%, with floor98.478012100%. Its old cohort was20,805,945/21,055,732 =
98.813686458%, above98.6241%; new was23,240,476/23,671,431 =98.179429879%.

The preceding brief's413-dump observation was27,416,668/27,803,388 =98.609090%,
framed as302old+111new. Proven completed membership was301old+112new, because
one old artifact was partial. The702-dump measured main floor stands. The later872-dump audit measured
53,865,489/54,718,413 =98.441248652%, below that standing floor; it is not rebased. Both main
and text cohorts are now committed under apps/diagramcraft-corpus/tests/cohorts/,
with exact dump paths, counts and SHA256 pins in floors.toml. Generated/blank213
dumps stay in the old population; old total514, combined915. These fixed lists
cannot silently move to a later snapshot. The shared source directory is read-only.

### M3.22: Phase 4 shipped acceptance rendering gaps

Charles's P3-closure-2 keeps the selected ten stencils and ten templates mandatory
for open, part, attribute and COM checks. Their render rows are informational;
generated, blank and authored scratch render rows remain mandatory. This is the
explicit M3.22 scope ruling, not a change to the frozen pixel ceilings.

Historical run, corrected M3.18 reporter (before the fixed writer's rerun):

| Render error class | Views | Witness |
|---|---:|---|
| #CYCLE! | 4 | shipped-stencil__USTRME_U#master-10 |
| #VALUE! | 8 | shipped-template__PTSKST_M#page-0 |
| CHAR | 2 | shipped-stencil__ENTITY_U#master-2 |
| LISTORDER | 2 | shipped-template__UMLSEQUENCE_INTERACTIONFRAME_M#page-0 |
| our renderer: The image format could not be determined | 1 | shipped-template__SOCIAL_DISTANCING_M#page-0 |
| our renderer: shape 5 geometry: #NAME? REF | 1 | shipped-stencil__EEPATH_U#master-27 |
| our renderer: shape 5 transform: #NAME? REF | 1 | shipped-stencil__EEPATH_U#master-23 |
| size | 38 | shipped-stencil__ENTITY_U#master-10 |

Fresh PLANT and SOCIAL_DISTANCING COM counts and ENTITY_U/UCMNME_U size witnesses will be recorded after M3.23. Their historical values are not evidence for the fixed writer.

## M3.23 fresh acceptance, 2026-10-14 UTC: partial

Required results are not met. All 230 files opened, but 226 are repaired under the
M3.20 definition and 229 fail at least one mandatory check. There are 5,856 repair
differences and 179,958 source COM differences. COM is a separate column and does
not by itself mark a file repaired. No new repair exception was added.
From-scratch results:

| File | Repairs | Source COM differences | Measured result |
|---|---:|---:|---|
| rectangle-text | 5 | 0 | Both page images 193 x 97; pixel ceiling fails |
| dynamic-glue | 8 | 0 | Both 481 x 97; dark route in Visio, two COM connects; pixel ceiling fails |
| dropped-master | 5 | 0 | Both 193 x 97; resized geometry present; pixel ceiling fails |
| three-masters | 5 | 0 | Three masters retain one shape each; both sides 97 x 97, 145 x 97, 193 x 97; pixel ceiling fails |
| metric-background-layers | 19 | 65 | Background relationship retained, no unexpected part difference; pixel and COM checks fail |

Our scratch fills are opaque black where Visio paints white. This is not an alpha
comparison artifact: rectangle-text pixel (3,3) is (0,0,0,255), while Visio is white.
The serialized default FillForegnd is #ffffff and the palette only declares index24.
Evaluator::cached_cell recognizes a literal RGB cache only through a declared
palette match, otherwise its numeric cached-value path returns #VALUE!; the scene
color fallback paints black. The page sheet and shape FillForegnd diagnostics both
show #VALUE! in log/m3-23-scratch-sheet.tsv. This is an implementation gap, not
Visio changing the intended fill or grounds for changing the pixel comparison.

The remaining scratch repairs include empty Copyright/HelpTopic cells, inherited
Comment/ShapeKeywords, master Icon additions, removed connector caches and missing
layer defaults. The metric page height also differs in final decimal digits.
Metric COM still has 65 differences, including Para.IndFirst/IndLeft/IndRight and
TextPosAfterBullet units 73 versus 70 when U is absent. The zero-COM requirement
is not met. No vendor Icon is copied into the authored skeleton.

The most frequent generated repair witness is pages.xml Page ViewCenterX/Y:
begin-00 and 0001-probe change 4.2538462786703 to 4.2461539707522 and
5.5076924693091 to 5.500000161391. These are still repairs under M3.20.
Seven generated page images fail strict size comparison: connector/obstacle,
one line image and five text images (the exact names and sizes follow in the report).
Generated master pixels also fail (2.648070% over 16). The M2 generated-corpus gate
still passes all ten frozen groups, with ten individual outliers; it is a different
comparison and retains its approved one-pixel rule. M3 acceptance is strict.

Shipped render checks are informational only. The selected shipped files still
must pass open, part, attribute, literal and COM checks. PLANT_M has 25 repairs
and 125,161 COM differences; SOCIAL_DISTANCING_M has 4,876 repairs and 27,436 COM
differences. These are fresh fixed-writer measurements. ENTITY_U master4 is
98 x 98 versus 99 x 99; UCMNME_U master5 is 97 x 49 versus 865 x 433.
These render gaps carry into Phase 4, while structural/COM failures still block M3.

- generated__connector__obstacle#page-0: ours [529, 289], Visio [529, 307]
- generated__line__pattern-00#page-0: ours [480, 384], Visio [384, 288]
- generated__text__align-0-0#page-0: ours [388, 289], Visio [387, 289]
- generated__text__align-0-1#page-0: ours [388, 289], Visio [387, 289]
- generated__text__align-0-2#page-0: ours [388, 291], Visio [387, 291]
- generated__text__multiline-wrap#page-0: ours [206, 385], Visio [207, 385]
- generated__text__sizes#page-0: ours [481, 531], Visio [481, 532]

| Shipped render error | Views | Witness |
|---|---:|---|
| #CYCLE! | 4 | shipped-stencil__USTRME_U#master-10 |
| #NAME? REF | 2 | shipped-stencil__EEPATH_U#master-23 |
| #VALUE! | 8 | shipped-template__PTSKST_M#page-0 |
| CHAR | 2 | shipped-stencil__ENTITY_U#master-2 |
| LISTORDER | 2 | shipped-template__UMLSEQUENCE_INTERACTIONFRAME_M#page-0 |
| our renderer: The image format could not be determined | 1 | shipped-template__SOCIAL_DISTANCING_M#page-0 |
| size | 150 | shipped-stencil__AZUREVMWARESOLUTION_M#master-2 |

Later full COM coverage adds 170 completed dumps beyond the pinned 702. Its rate
98.441248652% is below the standing main floor 98.478012100%; this is an open
Phase 3 gate, not another authorized rebase. New-set failing function occurrences
are non-disjoint: no-function 166,151, THEMEVAL 3,661, IF 1,449, GUARD 559,
THEMEGUARD 442. Witness DVCALL_M master50 Textcallout: LocPinY Height*.5 yields
#VALUE!, and User.ThemeColor differs (81 versus color index32). Full evidence is
log/m3-21-coverage.log. The sticky text floor is resolved under the pinned M3.21 rule.

### Phase 5: authored master icons

The seven master entries across the five scratch documents have no authored Icon.
Visio generates previews on save. MisterDiagram will author its own master icons
in Phase 5; no vendor icon is copied into the skeleton. Baseline subtraction remains
per file and path: an unmatched scratch Icon addition is disclosed as a residual
repair rather than silently borrowing another master's baseline event.

### Small master export coverage (M3.29, Phase 4)

The generated BASIC rectangle masters retain an edge-sampling gap. For
`generated/master/basic-rect.vsdx` master 2 (145 x 97), the top-centre vertical RGB
profile is ours `[191,64,255,255]`, Visio `[127,127,255,255]`; the left-centre
profile is `[191,64,255,255]` on both. All 574 pixels over 16 are within four pixels
of the image border. Master 4 has 592 such pixels: 559 in that border band and
33 on its rounded corners. Probe master 2 (97 x 97) has 189, all in the border band.
Both top profiles have approximately the same integrated darkness; their coverage
centroids differ by about a quarter pixel. This is an observed sampling/placement
gap, not evidence of a missing shape. No rendering rule or ceiling is changed on
the strength of this small-image case. Private evidence: paired VM master PNGs and
`log/m3-29-before-profiles.json`. Generated master group remains a required gate;
recording the implementation work for Phase 4 does not mark that gate passed.

## M3.30 remaining closure gaps, measured 2026-10-14

Required M3 repairs remain open, not deferred or excused:

| File or set | Residual repair differences | Witness and cause |
|---|---:|---|
| Five scratch files | 693 | rectangle 139, dynamic glue 140, dropped master 148, metric 148, three masters 118. OPC/content-type ordering and byte serialization, docProps/windows metadata, FaceNames metadata and generated Icon differences lack matching blank-baseline identities. Empty master defaults may be removed by SaveAs. |
| AZURECOMPUTE_M | 14 | Root relationship bytes/attributes change when the missing thumbnail relationship is restored: 10 value differences and 4 additions beyond that file's baseline. |
| PTSKST_M | 24 | Six newly emitted named User.ValueFormat rows carry IX; Visio removes IX. Each becomes a removed/added row and cell identity. Example page1.xml shape27/shape34. |
| SOCIAL_DISTANCING_M | 3974 | 3 relationship changes, 28 XCon removals, 705 Geometry A additions, named-row/attribute changes, Value/Menu/Prompt changes and 6 ComplexScriptFont changes. Example page1.xml shape1006 Control.Row_1.XCon; shape1050/1074/1076 Geometry row2 A. Original XCon count151, ours181, Visio save of ours153, original baseline151. |

The full SOCIAL counts by comparison category are in private
`corpus/_state/m3/residual-repair-causes.json`. These are writer defects under
the exact baseline rule. No denominator or repair exception is changed.
Its 309 residual COM differences remain required too; page0 shape337
Prop.VisWallHeight and User.3D_extrude_length are witnesses (`2.6 m` versus `2.6`).
PLANT_M's125169raw differences are also present in its baseline: residual0.

Phase 4 renderer work (these three required pixel groups still prevent M3 closure):
generated masters MAD1.202102,2.648070% over16; scratch masters MAD2.823616,
4.452799%; scratch pages MAD4.609743,3.019190%. All required dimensions pass the
one-pixel rule. Master edge profiles are documented above; scratch text faces
and antialiasing remain visibly different. No ceiling moves.

Shipped rendering remains informational under M3.22. Latest error inventory:

| Class | Images | Witness |
|---|---:|---|
| Hard size mismatch | 39 | ENTITY_U master10; UCMNME_U master11 |
| CHAR | 2 | ENTITY_U master2 |
| LISTORDER | 2 | UMLSEQUENCE_INTERACTIONFRAME_M page0/master27 |
| REF | 2 | EEPATH_U master23 transform and master27 geometry |
| CYCLE | 4 | USTRME_U master10; PTSKST_M master4 text block; SOCIAL_DISTANCING_M page4 |
| VALUE transform | 7 | PTSKST_M page0 and master2 |
| VALUE text | 1 | SOCIAL_DISTANCING_M master42 |
| Undetermined image format | 1 | SOCIAL_DISTANCING_M page0 |

These58image failures are retained in the report. Shipped open, repair and COM
checks remain mandatory. All input and output observations are preserved.

## M3.33 vertical export investigation: mapping unresolved

M3.31 prevents inherited-cache expansion on unchanged read shapes. The new
regression checks exact local shape/section/row/cell keys and literal attributes
for all 20 shipped acceptance originals. M3.32 completes the observed authored
package metadata. Neither change has a new Visio acceptance measurement yet;
the M3.30 repair and COM counts above remain historical, not updated results.

Six global Y-only mappings were compared with the existing VM images. None
passes every required group. The best observed fraction for scratch masters is
2.055466% (MAD 1.077698), and for scratch pages 2.490908% (MAD 3.735655), from
different candidates. Both still exceed 2%. These are diagnostic minima, not a
combined render rule or a replacement gate. The horizontal-plus-grid candidate
improves generated masters to 0.101071% but fails image at 2.022449%.

The 66-view measured edge table and candidate group table are recorded in
file-format-parity.md. A further witness, scratch dynamic-glue page-0 at row10,
has dark-core edge positions x=1,192..193,288,479 in ours and x=5,193,287,475 in
Visio, with identical 481x97 dimensions. The requested vertical-only change
cannot move those X coordinates. No production mapping was changed and no
ceiling was moved. This does not prove that every untested mapping must fail.

The P3-closure-4 stop was a faithful reading of that brief. Charles clarified in
P3-closure-5 that it stops mapping work, not the whole brief. The three small-image
groups remain measured, ruling pending. Comparison, rerun and verification work
have resumed. M3 is not accepted; no Phase 4 implementation has begun.

### M3.37 connector extent diagnostic (2026-10-14)

Bounded diagnostic completed in under one hour, with no renderer change. The
comparison covers 67 extent-related cells: scratch page 0 shape 3 against the
original probe page 0 shape 4 (the first, straight Dynamic connector). Sources:
`corpus/_vm/out/accept/scratch__dynamic-glue/observed.sheet.tsv` and
`corpus/_vm/out/baseline/generated__basic__0001-probe/observed.sheet.tsv`.
The pre-rerun scratch dump is preserved at
`corpus/_vm/out/accept/history-scratch__dynamic-glue-1c7ac390b42e41ac8ca5b55c874f7b44/observed.sheet.tsv`.
The source hashes, formulas, units and all equal rows are retained privately in
`corpus/_state/m3/closure5/extent-cell-diagnostic.json`.

| Differing cell | Scratch ResultIU | Probe ResultIU | Interpretation |
|---|---:|---:|---|
| BeginY | 1.5 | 8.75 | Different connector position or length |
| EndX | 4 | 5 | Different connector position or length |
| EndY | 1.5 | 8.75 | Different connector position or length |
| Geometry1.X2 | 1 | 2 | Different connector position or length |
| LocPinX | 0.5 | 1 | Different connector position or length |
| PinX | 3.5 | 4 | Different connector position or length |
| PinY | 1.5 | 8.75 | Different connector position or length |
| ShdwForegnd | 25 | 0 | Palette index; shadow pattern is zero |
| TxtPinX | 0.5 | 1 | Different connector position or length |
| Width | 1 | 2 | Different connector position or length |
| ThePage!ShdwForegnd | 25 | 0 | Palette index; shadow pattern is zero |

All other 56 selected rows agree, including units and formulas. Height is 0.25 in,
LocPinY/TxtPinY 0.125 in, TxtWidth 0.55555555555555558 in and
TxtHeight 0.24444444444444441 in. Both arrows are 0, both arrow sizes 2,
LineWeight 0.01041666666666667 in, shape shadow offsets 0 and page shadow
offsets +0.125/-0.125 in. Geometry has MoveTo (0, 0.125) and a horizontal LineTo
whose X equals the different connector Width (1 versus 2 in).

No differing length or delta equals the measured approximately 0.04 in padding.
The four-pixel edge displacement is approximately 0.041667 in at 96 dpi, numerically
four times the common LineWeight, but that weight is identical in both drawings.
That coincidence does not identify a differing authored cell or establish a cause.
No skeleton term is selected for a fix from this table. The extent cause remains
open for the next brief; M3.33 sampling and the three small-image groups remain
measured, ruling pending at the M3 human gate. No ceiling has moved.

## M3.35 changed-input rerun: partial (2026-10-14)

M3.34 now compares OPC entries by their keys, with byte-only differences kept
informational. M3.31/M3.32 changed seven acceptance inputs: scratch rectangle-text,
dynamic-glue, dropped-master, metric-background-layers, three-masters, and shipped
PTSKST_M and SOCIAL_DISTANCING_M. The other 223 hashes are unchanged. The baseline
was not rerun. The 3,600-second changed-input run completed six files, then timed
out while dumping SOCIAL_DISTANCING_M. A single-file retry uses the same budget.
The original baseline took 62 minutes 1 second for SOCIAL_DISTANCING_M, so the
budget is a material limitation; no larger budget is inferred or substituted.

The first new comparison has 229 complete verified observations, five repaired
files and 15 residual records. Every completed file has zero residual COM rows.
PTSKST_M has zero residual repairs and COM. SOCIAL remains unverified, rather
than inheriting its historical 309-row result or being counted as zero.

| Witness | Residual records | Values or cause |
|---|---:|---|
| scratch rectangle-text, dynamic-glue, dropped-master | 3 each | Page 0 ViewCenterX 0 to 4.2461539707522; ViewCenterY 0 to 5.500000161391; ViewScale 1 to -1 |
| scratch metric-background-layers | 3 | Page 0 ViewCenterX 0 to 4.1338583298009; ViewCenterY 0 to 5.8480972006905; ViewScale 1 to -1 |
| shipped-stencil AZURECOMPUTE_M | 3 | Writer removes the original thumbnail relationship; Visio restores its Present, Type and Target records. Original and baseline save both retain the relationship, so baseline subtraction cannot remove our addition. |

The scratch page attributes are outside the authorized document-level blank
baseline and the three first-save classes. They remain repairs. AZURECOMPUTE_M's
original root relationship targets docProps/thumbnail.emf; its removal is visible
under keyed comparison and is not a byte-only difference. No comparison exception
is introduced for either result. The three small-image groups remain measured,
ruling pending under P3-closure-5. Final retry results are recorded in M3.38.

### M3.38 closure-5 repairs (historical; closed by M3.41)

230/230 opened; all residual COM counts are zero, including SOCIAL_DISTANCING_M
and PTSKST_M after M3.31. SOCIAL's 15712 raw COM differences also occur in the
baseline. The zero-repair gate still fails on 15 metadata records in five files:

| Witness | Records | Cause |
|---|---:|---|
| scratch__rectangle-text | 3 | Page 0 ViewCenterX, ViewCenterY, ViewScale differ |
| scratch__dynamic-glue | 3 | Same three Page attributes |
| scratch__dropped-master | 3 | Same three Page attributes |
| scratch__metric-background-layers | 3 | Same three Page attributes |
| shipped-stencil__AZURECOMPUTE_M | 3 | Writer removes original root-thumbnail relationship; Visio restores it |

The page attributes are outside the scratch document-level baseline. The missing
thumbnail relationship is not a baseline addition. Neither class is waived.
The three small-image groups remain measured, ruling pending under closure-5;
M3.33 and M3.37 diagnostic findings stand with no renderer change. The first
SOCIAL attempt timed out, but the single-file retry completed within 3600s, so
no acceptance observation remains incomplete.

## Phase 4: export mapping for small images

Charles's M3 gate ruling, 2026-10-14: generated-masters, from-scratch-masters
and from-scratch-pages are informational until the mapping is derived, when
this item reopens as a required gate. Ceilings stay unchanged. Keep the M3.33
66-view table and all six candidate results in file-format-parity.md, and the
M3.37 67-cell connector diagnostic above: no differing cell explains the
approximately 0.04 in padding. No renderer change is part of M3.39/M3.40.
Saved measurements remain visible in corpus check and measured in reports.

Brief25 addendum1 (Charles,2026-10-18) applies this ruling to the native network
one-of-each drop page: 653x495, MAD0.974306619, 7,630/323,235 pixels over16
(2.3605%). Icon centroids drift in x from -0.21px to +0.31px across575px,
approximately0.09% x scale; y stays within0.1px. This is informational evidence,
not a changed ceiling. The stencil and drawing have0repair differences, contact
renders11/11 without blanks and the generated-render gate is9/max10. No export
mapping work is part of Brief25. The rejected min-axis trial stays documented.
M5.9 retains P5a's equal-size render gate; a pixel-only failure with this same drift
signature is recorded for Claude Code acceptance while other work continues.

### M3.40 relationship preservation

The writer no longer drops AZURECOMPUTE_M's original dangling thumbnail link.
The twenty shipped acceptance originals pass the keyed relationship regression;
synthetic source-byte cases cover unreferenced page-type links and explicit
background retargeting. Fresh VM residual counts are recorded in M3.41.

### M3.41 metadata closure

The historical fifteen residual records above are closed: all 230 files have
zero residual repairs and zero residual COM under the explicit M3.39 Page-view
class and preserved M3.40 source relationships. SOCIAL_DISTANCING_M and PTSKST_M
remain zero. The Phase 4 export-mapping item and its measured small-image
failures remain open, as do the informational shipped renderer errors above.

M3.42 closure status (2026-10-14): no open closure-6 blocker. Two consecutive
independent frozen passes are clean, 12 YES each. Small-image export mapping
remains a Phase 4 item with its existing 66-view table, six candidates and
connector diagnostic. The ten per-file outliers, text/evaluator limitations,
17 EMF+ payloads, compound lines and extreme-stroke cases remain documented
work; M3 does not claim those rendering gaps are solved.

## M4.0: Phase 4a carry-forward (2026-10-14)

The three small-image groups remain informational and are not worked in 4a.
The retained M3.41 measurements are: generated-masters 9 images, MAD 1.202102,
over16 2.648070%; from-scratch-masters 8 images, MAD 2.823616, over16 4.452799%;
from-scratch-pages 5 images, MAD 4.609743, over16 3.019190%. Ceilings and the
mapping gap are unchanged; these are saved measurements, not a new VM run.

Compared vectorcraft 63402451cce0d76926119cc9c0e961e7a4076b18
("Check embedded PNG/JPEG bitmap size from the header before decoding (#1716)")
with our retargeted crates/render/src/metafile/dib.rs. Both BI_JPEG and BI_PNG
already call raster::decode, which reads header dimensions with into_dimensions
before decoding, caps each axis at 16384 and pixels at 33554432, then configures
decoder allocation limits. This is at least as strict as the DIB checks
(32768 per axis, 33554432 pixels). No upstream code is ported. The compressed
DIB regression now proves both dispatch tags reject the oversized header
before attempting to decode its deliberately inconsistent pixel payload.

Other deckcraft and cadcraft drift on copied paths is not ported in M4.0:
render, text and fonts were retargeted and have diverged; the nurbs.rs
arc-length changes concern algorithms we do not call. The separately completed
PDF-1 ToUnicode port remains intact.

The shipped-dump worker remains retired at 1181/1181. No new dump or VM run.
Strict literal roundtrip is now an exact integer equality gate at 100%,
ratcheted from the M3 result 15080738/15080738. A one-cell loss fails even
when floating-point percentage rounding could print 100%. Other floors,
populations, denominators, hook lists and volatile lists are unchanged.

### P4a M4.1: document session and file commands

The engine now owns a Document, current page and selection, bounded snapshot
undo/redo history and journal. Failed edits restore the complete session. Dirty
model edits use the existing dependency-aware writer and reader before publication,
so unchanged imported V/F/U stay intact and dependent edited caches are refreshed.
The six registered commands are file.new, file.open, file.save, file.export,
edit.undo and edit.redo. Save covers vsdx/vssx/vstx; export covers PNG/SVG/PDF.

Focused tests preserve all 998 strict literal cells of the private probe after
open/save/reopen and preserve identical saved bytes after a failed edit. Parameter
bounds, history eviction, dependent-cache undo/redo, hostile command inputs and
output permissions have regressions. Independent draft review found aggregate
export-memory retention: scene construction and EMF record emission now charge
image, geometry and text storage, with small-budget regression fixtures.

CLI authoring, master drop, glue and generator acceptance remain open in the later
P4a steps. Breadth parity remains 27%; existing file and export rows retain their
current D/P scores. M4.1 does not establish P4a or M4 acceptance.

### P4a M4.2: authoring command surface

The registry now has 43 commands. Page/background relationships, layer membership,
rectangle/ellipse/line geometry, transforms, grouping, ordering, text runs, shape
data, hyperlinks, arbitrary parsed cell formulas and formatting/arrangement edits
have transactional tests. Group child scale formulas match the private rotated
group witness. DrawLine endpoint transforms stay consistent after move/resize/rotate.
The full probe diff remains open until the later glue, route and CLI steps.
Authoring rows retain their existing score until that acceptance evidence is available.

### P4a M4.3: stencil and master authoring

Stencil open/search/list, document-master creation and inherited master drops are
implemented. The BASIC_U Rectangle regression matches every local cell, formula,
unit and Inh marker of the private basic-rect witness within1e-6. Ten drops from
BASFLO_U and NETSME_U are generated for the later four-file VM acceptance.
Nested MasterShape IDs, deduplication, styles, fonts and related resources are
mapped with bounded traversal. VM repair acceptance remains pending.

### P4a M4.4

Connection rows and static glue use the observed PAR/PNT formulas and Connects parts. Target movement and undo are tested; the exact static rebuild is exercised in M4.8.

### P4a M4.5

Dynamic glue and transform triggers are route-owned evaluator hooks. The move-before session command matches all ten required move-after cells within1e-6. The full CLI diff is retained in M4.8.

### P4a M4.6

Straight route Geometry and XForm match four private witnesses. The explicit authoring_routes acceptance command remains nonzero for individual connector pixel comparisons; the frozen aggregate CI render gate is unchanged. This unmet requirement keeps P4a partial.

### P4a M4.7

commands, describe, run and convert share the engine Session. JSON schemas are listed, argv and command counts are bounded, hostile arguments have regressions, and failed sequences do not publish the final save. Corpus check is unchanged.

### P4a M4.8

Probe, static and move diffs are empty:6381,5349 and10 eligible cells respectively, using existing exclusions. Both generator scripts run in CI, including connector ink detection. Seven independent discovery findings have regression fixes. VM serialization refinements follow in M4.9; P4a pixel acceptance remains partial.

## P4a initial partial acceptance and 4b inputs (historical)

P4a is partial. Engine authoring, stencil drop, live static/dynamic glue and straight
routing are implemented. Probe/static/move cell diffs are empty. The individual
connector image checks remain failures: dynamic-glue and move-before over16
3.190144%, static-glue 3.175803%, against the unchanged 2% ceiling. Move-after is
0.736069%. The newly authored two-boxes pair also fails at 2.976338%, although
both exports contain ink between the boxes. The existing aggregate connector
gate still passes. No threshold, oracle output, exclusion or denominator is changed.
The export-mapping gap remains outside this brief under Charles's dated ruling.

The four-file acceptance profile pins each filename, source and baseline identity.
It does not replace the default M3 230-file profile or its 225-file baseline.
Generated vendor masters and all VM artifacts remain in private, ignored corpus
storage. The three exact diffs also remain private under the standing no-corpus-
commit rule, despite the brief's use of the word committed.

4b estimate: seven work items, roughly 24 to 40 engineering hours before review:
orthogonal obstacle paths; reroute after edits; walking preferences beyond the
four straight witnesses; line jumps and page routing preferences; theme.apply;
the SAN topology generator; and Visio acceptance plus closure verification.
This is an estimate, not a measured completion promise. Small-image export mapping
remains a separately scoped prerequisite for the outstanding pixel checks.

Public CI continues to run without the private corpus. The new private witness
tests skip only when the whole corpus root is absent; an incomplete present
corpus still fails. The two-boxes smoke test and corrupt-ZIP parser regression
remain self-contained. Private acceptance on this Mac runs all witness checks.

Closure record: all eight host CI gates pass, both privately and without the private corpus/fonts. The full corpus floor check passes. Two independent frozen verification passes each retain 17 YES and 3 NO; the required pixel failures prevent two clean passes. No P4a or M4 milestone closure is claimed.

## Renderer: connector stroke rendering

Charles's 2026-10-15 ruling accepts straight-route authoring on cell/geometry
equality within1e-6 and the unchanged corpus connector group ceiling. These
per-pair pixel measurements remain printed as informational until this renderer
item closes, when they reopen as required checks. No numerical ceiling, floor
or denominator changes. G8's maximum remains ten outliers; two-boxes is not
added to that ratchet because it is not a corpus-check input.

| Pair | Over16 | Status |
|---|---:|---|
| dynamic-glue | 3.190144% | informational |
| move-before | 3.190144% | informational |
| static-glue | 3.175803% | informational |
| two-boxes | 2.976338% | informational |
| move-after | 0.736069% | informational, within ceiling |

Carry forward M3.23's dark-route observation: the scratch dynamic-glue witness
had a dark route in Visio and two COM connects while its pixel comparison failed.
The historical M3 table remains intact above. P4a now has matching route cells
and geometry; this item concerns rendering the same content.

4b estimate remains 24 to 40 engineering hours before review: obstacle paths,
rerouting and walking choices, line jumps/page preferences, theme.apply, SAN
generation and VM closure. This light closure brief adds no 4b implementation
and does not reduce that estimate. The separate small-image export-mapping gap
from M3 remains open.

P4a closure completed 2026-10-15: three-platform CI green, two consecutive frozen passes with 21 YES/0 NO, seven empty diffs and unchanged four-file VM evidence. The renderer items above remain open and their per-pair checks reopen as required when those items close. No parity row moves; the 4b estimate remains 24 to 40 hours.

### P4b M4.12: route sweep and renderer prerequisites

The first P4b VM run produced 23 route witnesses and one theme witness, with
143212 cells read and zero cell errors. The variant attempt failed with Visio's
"Requested operation is presently disabled". `theme.apply` is deferred: no
variant witness. The successful theme drawing remains in corpus measurement.

The new portrait routes exposed independent X/Y canvas fitting. Export fitting
now preserves aspect ratio, using the larger fitted scale about the canvas
centre. The existing double-line witness exposed a solid stroke where the
central third should be transparent. Legacy theme slot 100 now uses the base
style and accent when variation tables are absent; an outer shadow mask uses
only input document geometry and colors. No built-in theme asset is embedded.
These fixes also exposed and corrected premultiplied raster samples being
returned as straight-alpha PNG samples.

The preview over all 228 drawings retains ten per-file outliers with the frozen
ratchet unchanged. `line/compound-1` is resolved; `route/offset-left` is an
outlier. The other nine remain `page/metric-scale`, `image/emf`,
`line/compound-2`, `line/compound-3`, `line/compound-4`,
`connector/dynamic-glue`, `connector/move-before`, `connector/static-glue`, and
`text/multiline-wrap`. Connector stroke rendering remains open. The canvas
change is not a claim that all small-image export mapping is solved.

M4.12 full corpus check passes: route23 MAD0.495426, over16 0.613902%;
theme1 MAD0.422183, over16 0.949668%; strict15104014/15104014 cells.
Ordinary SVG strokes now use native stroke attributes, retaining the shared
outline fallback for asymmetric caps. This corrects raster/SVG disagreement on
the tiny metric-scale witness without changing its comparison ceiling. Shadow
mask allocation and filter work both have explicit bounds and hostile tests.

M4.13: bounded orthogonal routing now matches the17 non-jump route sweep cases,
the original obstacle witness and all four P4a straight witnesses within1e-6.
Grid, plow, page-break and dense-connector behavior remain partial beyond the
observed cases. Line jumps follow in M4.14.

M4.14 named gap: `jump-three-crossings endpoint packing`. Visio places vertical
connectors10/12 atx2.015625/5.984375; ours at2/6. BeginX,EndX,PinX and horizontal
connector9 Geometry1.X2/X3/X6/X7 have ten differences of0.015625in. The nonempty
diff is retained. The other28 route drawings match within1e-6, including the
original line-jumps and five new jump witnesses. No tolerance was widened.

M4.15: obstacle, target and page-layout edits invalidate routes transactionally.
Obstacle-out/back and style/permeability regressions pass. WalkPreference0 is
the sweep's observed value. Values1/2 have existing P4a synthetic tests, not new
Visio route witnesses; combined3 and all other nonzero values remain unwitnessed
by this sweep. No new walking preference choices are claimed.

M4.16: `theme.apply deferred, no witness` for variants. The first sweep's
Page.SetTheme(1) succeeds; Page.SetThemeVariant(1,1,2) returns "Requested operation
is presently disabled". Part A explicitly permits deferral on either refusal.
No command is implemented from the single successful theme drawing. Witness:
private `_state/p4b/witness-probe-log.txt`, theme/builtin-1-variant failure.

### P4b routing and SAN acceptance, 2026-10-15

The route sweep matches 28 of 29 drawings within 1e-6. Named gap
`jump-three-crossings endpoint packing`: Visio places vertical connectors10/12
at x2.015625/5.984375, ours at2/6. Their BeginX, EndX and PinX differ by0.015625in;
horizontal connector9 Geometry1.X2/X3/X6/X7 have the same displacement at the
first and third crossings. Ten differences are retained privately. The named-gap
check admits only those coordinates and values, so other defects still fail.

The observed route uses 1.5 times LineToLine spacing around alignment-box
obstacles and a bounded visibility grid. BlockSize, LineToNode, PlowCode and
AvoidPageBreaks values are preserved and observed, but these witnesses did not
isolate an additional grid-snapping, plowing or page-break avoidance rule. Those
semantics remain partial, as do curved styles, one-axis permeability and dense
connector packing. Limits are60 obstacles,16384 grid nodes and2000 crossing
segments; requests beyond those bounds fail transactionally.

WalkPreference0 is the route sweep's observed value. Values1 and2 have the
existing P4a synthetic direction regressions, not new Visio route witnesses;
combined3 and all other nonzero values remain unwitnessed by this sweep. No new
walking choices are claimed. `theme.apply` remains deferred because SetThemeVariant
was refused; one successful SetTheme drawing does not establish variant authoring.

The SAN script meets the structural and ink checks:24 Switch instances,40 ISLs,
80 Connects, two layers/labels and four data properties per switch. Visio opens it
and preserves every route across1344 Geometry/XForm cells. Required closure fails:
1336 residual serialization differences,3 font COM differences, and PNG dimensions
1612x747 versus Visio1612x757. Witness rebuilds have zero residual repairs/COM.

Named SAN gaps: `san-property-row-serialization` (Visio adds Calendar, DataLinked,
LangID, Prompt and Verify, and removes literal string formulas/units),
`san-master-text-serialization` (master type541 becomes2, paragraph and text-run
normalization), `san-font-identity` (Liberation Sans face1 is coalesced into face0,
three local Char.Font values change), and `san-export-height` (10pixels).
These are failures, not newly allowed rewrite classes. The exact input and output
are retained in the private P4b acceptance record. The two VM runs specified by this brief are complete. A changed input would
require a fresh observation; this record preserves the accepted route evidence
and the failed SAN evidence unchanged.

Phase5 remains blocked on the M4 SAN gate. Planning estimate:12 to24 engineering
hours for the observed SAN serialization/render gaps and closure, then32 to48
hours for Phase5 export/MCP work and its acceptance. The connector-stroke and
small-image renderer items remain open under the standing rulings.

The full SAN residual inventory is retained privately as
`_state/m4b/san-residual-diffs.json`:1128 Property changes,6 Character,9 Paragraph,
3 Text,2 FaceName,1 MasterType and187 other records. The latter include authored
floating-point decimal spellings, inherited-zero Geometry cells, label ObjType
elision and the page LineJumpCode rewrite. Named follow-up
`san-authored-cell-canonicalization` covers those187 records. Numerical route
equality does not waive these serialization differences in the repair gate.

### P4b-closure candidate, 2026-10-15

The two original-based rebuilds have empty sheet diffs: Property3970 cells and
master4948 cells. Fresh Visio acceptance removes the Property and font COM
gaps: Property repair residual0 and all three files COM residual0. Authored text
leaves the document FaceNames unchanged unless a face is explicitly requested.
The SAN generator no longer writes its renderer substitute as a document face.
These changes remain uncommitted candidates until full CI passes.

`san-export-height` has a witnessed candidate fix: text-only label bounds reserve
a full line advance around the baseline. The retained discrepancy is at the top,
not ten rows of arbitrary padding. Fresh SAN1612x757 equals Visio1612x757;
MAD0.897574663 and over16 1.282242% pass the frozen ceilings. All40 routes and
1344 Geometry/XForm cells survive the fresh save unchanged, with80 Connects.

`san-master-text-serialization` remains open: Visio removes three redundant pp
markers from SAN and one from the master rebuild. The original Masters.Drop
witness retains pp with inherited Paragraph formatting, so its original form is
preserved under Charles's original-first ruling. A separate master-rebuild
opaque app.xml residual expands empty tags. No repair allowance is added.
Property full-row and font identity candidate fixes are not milestone closure.

G8 small-image mapping now blocks the new `data` corpus group: Property Pair
529x145, MAD5.592104/over16 3.929340%, and an additional individual outlier. The new master original adds a second
outlier at2.060690%; its group still passes. The count is12 against maximum10.
Height fit improves that Pair to0.404033/0.928229% but fails SAN at3.900% and
master at3.047%. Existing maximum fit passes SAN and the rebuilt master page.
No general mapping was derived by implementation or independent review, and no
size/aspect/per-file conditional or changed ratchet is introduced. The new
originals remain measured. The three standing informational groups retain their
status; this new data group is not added to them.

Phase5 remains blocked on M4. Estimate:8 to20 hours for the remaining marker/
metadata canonicalization and a general small-image mapping with corpus evidence,
then32 to48 hours for Phase5 and acceptance. `jump-three-crossings endpoint
packing`, unwitnessed WalkPreference behavior and `theme.apply` remain carried
as previously named. Connector stroke rendering also remains open.

Landing status: M4.19's public commit contains the recipe and observation record;
the Rust pin and M4.20..23 implementation remain uncommitted under the full-CI
rule. The private corpus preserves the candidate patch and source hashes. A
passing GitHub run of the record commit cannot validate the dirty candidate.

Candidate full CI exits1 at quick corpus: strict609674/609674 remains100%,
pinned COM98.431411% remains above98.426041%, and text gate passes. The failure
is the new data render group and12outliers against maximum10. Separate asset,
layer, source-inventory and wasm checks pass. No numerical contract is relaxed.


### P4b-closure-2, 2026-10-15

Charles's two rulings supersede the preceding closure blockers without changing
any numerical ceiling, floor, denominator or rewrite class. The204-file M3.0
pixel population is pinned by path and hash beside the COM cohorts. Every
Phase4 witness is still measured at the frozen ceilings and separately counted;
data pixels are informational until small-image mapping closes, route required.
Retained measurements classify9 historical outliers and3 Phase4 outliers:
data/property-rows3.929340%, master/from-shape2.060691%, route/offset-left3.822345%.
This differs from the brief's anticipated10/2 because line/compound-1 now passes
at1.186120%. The population is not altered to reproduce a predicted count.

Authored inherited-only pp markers are omitted, as Visio removes them from
SAN and the from-shape rebuild. Authored app.xml uses explicit closing tags
for empty elements. Imported trees and bytes keep M3.12. Full Property rows,
MasterType2/stroke-inclusive master bounds, implicit font identity and the
full-line-advance label extent remain the preserved candidate changes.
Fresh acceptance, full local CI and all three implementation GitHub jobs pass.
Two independent frozen verification passes each record 23 YES and 0 NO.

Carried gaps remain jump-three-crossings endpoint packing, unwitnessed
WalkPreference values, theme.apply, connector stroke rendering and small-image
export mapping. Phase5 estimate remains32 to48 hours after successful closure.


Closure-2 measured acceptance: the new two-file VM run and unchanged Property
observation all have residual repairs0 and COM0. SAN retains40 routes across1344
cells and80Connects;1612x757 on both sides passes0.897574663MAD/1.282242%over16.
The full corpus command exits0 with15105590/15105590 strict cells, all12 required
render groups passing, pinned outliers9/max10 and3 informational Phase4 witnesses.
`san-property-row-serialization`, `san-master-text-serialization`,
`san-font-identity`, `san-export-height` and `san-authored-cell-canonicalization`
are resolved by the canonical row/text/metadata, font and extent changes. Final
implementation GitHub checks pass, and all seven implementation commits are
pushed. Passes 5 and 6 are independently clean (23 YES, 0 NO each). M4 plan
gates are met; M4.28 records closure and receives its own final GitHub check.


## ISS-36: parallel row connector creation

Resolved: reroute preserves local endpoint literals instead of replacing them
with `F="Inh"`. The replacement reset a newly dropped connector to the master's
free endpoint and placed it inside another row's box during first-end glue.
`parallel_row_connectors_keep_horizontal_routes_in_either_order` covers all
requested row pairs and reversed failures through the engine, with two-point
horizontal geometry checked within 1e-9 in. Routing remains P for the existing
packing and unwitnessed-layout gaps; no score or numerical contract changes.
Reference: [Cell element](https://learn.microsoft.com/en-us/office/client-developer/visio/cell-elementvisio-xml).


## ISS-37: inherited Foreign master images

Resolved: the renderer finds ForeignData on the instance or its corresponding
master shape, resolves the relationship against that provider's part, and sends
the image through the existing decoder using the instance's transform and image
cells. Local ForeignData wins. Tests build original 8x4 BMP and PNG stencils,
drop native and resized instances through the engine, verify PNG bounds/colors,
SVG image elements and drawn PDF image XObjects, then save and reopen identically.
The master-drop row remains D; vendor-master rendering remains P for existing
fidelity gaps. Implicit inherited master children (#21) are unchanged.
References: [ForeignData](https://learn.microsoft.com/en-us/office/client-developer/visio/foreigndata-element-shapesheet_type-complextypevisio-xml)
and [Rel](https://learn.microsoft.com/en-us/office/client-developer/visio/rel-element-foreigndata_type-complextypevisio-xml).

`copy_parts` intentionally prefixes the original resource name with
`visio/imported/master<ID>/` to isolate imported resources and rewrites their
relationship targets. This explains `visio/imported/master3/visio/media/image8.bmp`.
OPC locates parts through source-local relationships rather than fixed directory
names; the VSDX Master XML part permits Image relationships, and neither cited
rule requires `visio/media/`. Existing Visio-generated PNG/JPEG/EMF witnesses
use `visio/media/image1.*`. The imported path remains unchanged.
Sources: [OPC Parts Overview](https://learn.microsoft.com/en-us/previous-versions/windows/desktop/opc/parts-overview),
[Master XML Part](https://learn.microsoft.com/en-us/openspecs/sharepoint_protocols/ms-vsdx/10b28d2f-d32d-4b8c-96f5-dad13d32dd11).

## ISS-38: retained stencil source capacity

Resolved: the session retains up to 128 MiB of uncompressed stencil source-part
bytes and reports the requested and already-open sizes on refusal. Generated,
highly compressed zero-media fixtures verify admission above 32 MiB, refusal
above 128 MiB, aggregate accounting across separate sources, canonical-path
reuse and session preservation after refusal. Loading remains eager and bounded.
The existing stencil-open parity classification is unchanged.
Reference: [Documents.OpenEx](https://learn.microsoft.com/en-us/office/vba/api/visio.documents.openex).

## Brief A1: authored string spelling (#41)

Resolved: the writer preserves authored and edited literal spelling unless the
cell needs color or language identity encoding. This covers string cells without
U=STR and avoids a partial list of Shape Data and layer names. The reviewer
regression, broader edited-string cases, and CLI save/readback cover the fix;
existing font, palette and language cache tests remain green. String-related
parity classifications are unchanged.
Reference: [Cell](https://learn.microsoft.com/en-us/office/client-developer/visio/cell-elementvisio-xml)
and [Label](https://learn.microsoft.com/en-us/office/client-developer/visio/label-cell-shape-data-section).

## Brief A2: route ownership (#42)

Resolved: the jump pass only rewrites connectors actually routed, and plain
ObjType0 lines are neither jump recipients nor crossing candidates (W3).
Route and jump updates retain Geometry section cells. Glue preserves explicit
ObjType flags and routing policy; an explicit default policy remains a local
override. ConFixedCode2 routes retain their path while glued terminal coordinates
follow targets, including relative row coordinates (W4 and reference examples).
References: [ConFixedCode](https://learn.microsoft.com/en-us/office/client-developer/visio/confixedcode-cell-shape-layout-section),
[ObjType](https://learn.microsoft.com/en-us/office/client-developer/visio/objtype-cell-miscellaneous-section),
[ConLineJumpCode](https://learn.microsoft.com/en-us/office/client-developer/visio/conlinejumpcode-cell-shape-layout-section).

## Brief A3: glue bookkeeping (#43)

Copied members and connectors materialize references outside their subtree in
its original evaluation context (W2). Internal named references become numeric
references before IDs are remapped. Captured Boolean, font, color and language
values retain their serialized types. Deleted rows keep their deletion markers
and cached values when an external reference is removed. Ungroup captures values
before removing the group. Moving or arranging an end detaches its Connect rows
and resets its trigger (W1); unchanged ends retain their glue.
The orthogonal alignment case also needs the endpoint obstacle correction in A4.
References: [Cell references](https://learn.microsoft.com/en-us/office/client-developer/visio/about-cell-references),
[Masters.Drop](https://learn.microsoft.com/en-us/office/vba/api/visio.masters.drop),
[Ungroup](https://learn.microsoft.com/en-us/office/vba/api/visio.shape.ungroup).

## Brief A4: endpoints inside obstacles (#44)

Resolved: routing exempts an obstacle containing an endpoint so the route can
leave it. At an obstacle boundary, only clearance normal to the attachment edge
is removed; the interior remains forbidden. Dynamic endpoint selection uses the
same clearance calculation. Other obstacles retain their clearance, verified by
a mixed-obstacle route test. Master drop, duplicate, move over a glued end,
background glue and A3's orthogonal alignment case succeed without swallowing a
routing error.
Reference: [LineToLineX](https://learn.microsoft.com/en-us/office/client-developer/visio/linetolinex-cell-page-layout-section).

## Brief A5: readable text in flipped shapes (#45, #98)

Resolved for the witnessed transforms: text counter-flips about its transformed
block center using the XOR of FlipX and FlipY along the complete shape ancestry.
This includes a group's own text, text in a flipped group, nested rotated groups,
and off-centre TxtPin/TxtLocPin with a noncentral shape LocPin. Shape and text
rotations remain composed; this correction does not replace TxtAngle or GRAVITY.
PNG, editable/outline SVG and PDF use the same corrected transform.

The original W5 centred controls remain unchanged. The contributor-original
`field/flip-fill-2026-11-01/` witnesses extend them with the 108-case transform
matrix and nested reflection controls. `grouped_text` tests check native page
bases and block centres, including both-axis cancellation and fixed text angles.
The original `flipped_text` tests remain intact. General text layout stays partial.
References: [FlipX](https://learn.microsoft.com/en-us/office/client-developer/visio/flipx-cell-shape-transform-section),
[FlipY](https://learn.microsoft.com/en-us/office/client-developer/visio/flipy-cell-shape-transform-section)
and [TxtAngle](https://learn.microsoft.com/en-us/office/client-developer/visio/txtangle-cell-text-transform-section).
The cross-ancestor counter-flip rule comes from the native witnesses.

## Brief A X-1: missing-shape sheet errors

Resolved: sheet lookup checks shape existence before looking up a cell. A
sheet.set request for a missing shape now reports `shape not found`, consistent
with shape.resize. A regression asserts the exact operation error.

## Brief B0: evaluated string spelling (#41)

Resolved: section-aware cached-value interpretation preserves text in declared
string columns even without U=STR. Shape Data Label, Prompt, Format and SortKey,
layer names, and the other text columns retain numeric-looking spelling through
`sheet.get`. Numeric columns and Property.Value keep their existing interpretation.
The five-value CLI repro asserts both value and cached. String column, error,
length, inheritance, alias and EVALCELL regressions cover evaluation. No cap or
parity score changes.
References: [Label](https://learn.microsoft.com/en-us/office/client-developer/visio/label-cell-shape-data-section),
[Layer cells](https://learn.microsoft.com/en-us/office/client-developer/visio/cell-element-layer-sectionvisio-xml),
[Type](https://learn.microsoft.com/en-us/office/client-developer/visio/type-cell-shape-data-section).

## Brief B1: reader memory (#46)

Reader XML now streams into the retained tree, uses compact attribute storage,
and transfers completed trees and part buffers without full copies. The node
budget includes attributes and text. Dense XML, media-copy and six-stencil
regressions cover the memory contracts; the stencil source budget is unchanged.
Reference: [Visio file format](https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx).

Brief B2 (#47): quadratic attribute duplicate checking removed; distinct names use one hash lookup each. Duplicate attributes still fail, with a portable growth-ratio regression. No per-element cap.

Brief B3 (#48): imports index each relationship part once and read repeated page/master targets once. Portable tests assert three relationship parses for 64 distinct parts, and unchanged model counts under duplicate collection/content links. No count cap added; no duplicates found in the strict corpus or local stencils.

Brief B4 (#49): EMF text decoding/shaping and dash outline expansion are checked against the existing operation budget first. Scaled portable regressions assert refusal before retained outlines; ordinary text/dashes still draw. No numerical cap or render population changes.

Brief B5 (#50): shared cell caching remains enabled in EVALCELL for argument-independent results. Runtime ARG reads prevent dependent cells from becoming cross-frame cache entries. Cold and warm15-step chains return32768; frame-specific arguments and outside defaults are retained. Context-dependent entries preserve their existing outside-frame cache, and cache-hit metadata propagates to cold callers. No cap changes.

Brief B6 (#51): master contact sheets prepare one theme host and evaluator for the complete stencil. A portable structural regression counts one evaluator for eight masters, preserving the existing blank/error report semantics. No limit changes.

## P5a follow-up: arithmetic cancellation parity (deferred)

Visio's arithmetic and serialized caches can remove binary cancellation noise.
The original P5a SAN shape 49 Width is `GUARD(EndX-BeginX)`: EndX 11.7 minus
BeginX 11.15 evaluates here to 0.5499999999999989; Visio saves 0.55. Its LocPinX
cache changes 0.2749999999999995 to 0.275. Office shape 11 Controls.TextPosition.Y
changes -0.37499999999999956 to -0.375. The two private saves contain 127 changed
V fields, plus 32 formula spellings and 20 redundant literal controls. A universal
precision formatter did not fit these observations and is not implemented.
Witnesses: `corpus/_state/p5a/accept-inputs/p5a-san-topology.vsdx` and
`p5a-office-network.vsdx`, with their original accept.ps1 saved.vsdx observations.
Arithmetic cleanup is explicitly deferred by Charles's follow-up 2 ruling.
The binary-grid candidate first reduced fresh exact repairs to 8 SAN and 0 office.
The remaining eight are Geometry 0, rows 3 and 4, X literals on SAN shapes 48,
55, 58 and 65, at line-jump boundaries. Full values and unchanged-gate results:
`corpus/_state/p5a-followup2/accept-report.json`. That run stopped at its required gate. Charles subsequently ruled these router-owned numeric Geometry values subject to the existing route bound; the fresh follow-up 3 run passes with 0 repairs for both drawings.
No evaluator arithmetic, imported cells, masks, repair classifier or threshold changed.
Reference: https://learn.microsoft.com/en-us/office/client-developer/visio/width-cell-shape-transform-section

## Brief 26 M5.12: named smaller vendor gaps

- HPE-ProLiant-Misc: 13 masters fail text-block evaluation at `IF(REF(),...)`.
  `REF()` is currently unknown; Microsoft's REF function returns `#REF!`, so
  merely recognizing it would still propagate an error. No cached-angle fallback
  is justified by the available witness. Synthetic text-angle fixture reproduces
  `#NAME? REF`; deferred pending an observation of error-bearing text blocks.
- Palo Alto panw-vssx: 12 masters fail `scene coordinate limit`. Guarded scene
  inspection finds 15 or 18 non-finite path points in each failing master,
  with every finite coordinate below two inches. This is not a large-coordinate
  case. The 1,000,000 coordinate bound stays; the path-generation cause remains
  unresolved. A synthetic non-finite path reproduces the refusal and tests NaN,
  both infinities and a finite out-of-bound coordinate.
- Two vendor-stencil masters reference standard WMF data under an `.emf` name
  and EMF content type. M5.114 recognizes the bytes and plays WMF records instead
  of refusing the image format. Placeable headers or the first window origin and
  extent establish the logical frame; the ordinary foreign-image transform and
  clip then apply. Original synthetic evidence is private
  `field/brief65-2026-11-02/`. Native pixel parity remains partial: a physical-extent
  rectangle passes at 192 and 384 DPI, but its 96 DPI comparison and additional
  small-extent, placeable, viewport and image-offset controls do not pass.
  Those differences remain open; no oracle or pixel threshold was changed.

These fixtures originally described M5.12 gaps. The WMF format refusal is now
covered by a positioned-rectangle regression; the other two classes remain open. References: [REF](https://learn.microsoft.com/en-us/office/client-developer/visio/ref-function)
and [WMF META_HEADER](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-wmf/ba5458c6-e885-41e6-b5d7-d54ef9e1065f).

## Brief 25: native network library and topology layout

M5.6: eleven semantic masters generated from readable native geometry,
with affinity square-style redraw provenance pinned in ATTRIBUTION.md. The FC
switch is contributor-original. Optional Text Transform cells are now writable
on plain shapes and master instances (#61), with rollback and readback tests.
Stencil and one-of-each drawing pass Visio open/save with 0 repair differences.
The contact sheet renders 11/11 without blanks; generated-render outliers remain
9/max10. M5.6 meets the addendum acceptance. Tree layout, the topology checker
and rebuilt examples remain pending, as do all three human visual gates.
References: [Geometry](https://learn.microsoft.com/en-us/office/client-developer/visio/geometry-section),
[Text Transform](https://learn.microsoft.com/en-us/office/client-developer/visio/text-transform-section).

### Brief 25 addendum 1: carry-ins and remaining layout work

The prior stop was a misreading. Charles applies the informational from-scratch
pixel ruling above; reverted trials do not trigger the regression stop rule.
M5.6 CI passes all eight gates: 615 tests passed, 0 failed, 3 ignored.
The four carry-ins have separate validated commits. M5.7 passes full CI; M5.8-M5.9 remain in progress.

The #54 implementation honours picture size/offset and clips EMF/PNG to the shape.
The pre-observation22case checker passes. A new offset-picture test checks both
cropped export bounds and all painted pixels on the uncropped page. Hidden
Z9264F overlay is suppressed. The bounded addendum diagnostic compared all
requested cells for the three Dell instances; its findings are recorded below. The release inventory passes at 6,678/6,742, zero blanks or guard kills.
The full corpus check passed with the unchanged strict and text populations.

The bounded Dell addendum run completed once, with 40,031 cells and zero COM
errors; vendor hashes are unchanged. The centre marks were an invalid LineWeight
fallback, now covered by an original failing-before/passing-after regression.
VEP4600 and Z9100 mount margins remain an export-framing gap: relevant geometry,
visibility and picture cell values agree. Exact cell values and readable export
measurements are recorded in file-format-parity.md. No export mapping change.

M5.7 supports rooted tree placement and witnessed style-17 midpoint
routes. Independent discovery regressions cover rounded-region overflow, flipped
and position-dependent transforms, off-grid obstacle detours and unrelated-content
page cropping. Six focused tree tests and the nine-route COM comparison pass.
Full M5.7 CI passes all eight gates. The M5.8 checker and M5.9 rebuilt examples remain pending.
The M5.6 full corpus check passes: 15,105,590 strict cells, cached text 62,075,
COM text 54,449 and generated outliers 9/max10.

M5.8: the shared tools/engine checker covers all seven layout rules and
is run by both CLI example tests, including the three-platform README check.
The P5a office and SAN now have zero violations after physical tier routing and
both-end fan assignment changes. No layout.rows change was needed for those
recipes. Five discovery findings have regression tests: nested content, connector
labels, disconnected trunks, inclusive 1/16-inch clearance and flipped side glue.
Reference: [ShapeRouteStyle](https://learn.microsoft.com/en-us/office/client-developer/visio/shaperoutestyle-cell-shape-layout-section).
Independent correction verification and full CI pass: eight gates, 634 tests, zero failures and three ignored.

### Brief 25 M5.9: semantic examples and acceptance

The 15-line office recipe has no placement coordinates and uses tree layout with
page fitting. The MCP SAN uses 24 storage.switch masters and 40 straight ISLs,
with distinct points at both ends. Both original and Visio-saved drawings pass
all applicable checker rules, with 18/80 Connects. The single VM run opens and
saves both unrepaired: zero repair differences and zero route changes across
227 office and 920 SAN route cells. Pixel ceilings are unchanged and pass at equal
sizes: office 1083x951, MAD0.607978,15102/1029933 over16 (1.466309%);
SAN1503x830,MAD0.825804,22538/1247490 over16 (1.806668%).

The office image attribution now credits its native affinity-derived forms at
the pinned public-domain source. Six source seeds cover tree centres, border
clearance, shared ISLs, point glue, label offsets and picture width; every intended
assertion fails under its seed and passes after exact restoration. No oracle,
threshold, floor, denominator or volatile list changed.

Open visual gates: contact sheet, office and SAN, all pending Charles. The Dell
mount-margin export-framing gap above remains should-fix; no export-mapping work
was done in this brief. Other #54 items (ClippingPath, PDF glyph offsets and
TextBkgnd) remain outside this brief. The unchanged named route-sweep exception
is jump-three-crossings. Final release inventory is 6,678/6,742, zero blanks/kills.

Final release corpus check exits 0: 1,413 packages, strict round trip 15,105,590/15,105,590 cells, cached text 62,075/67,866 and COM text 54,449/58,180. Generated-render outliers remain 9/max10; route sweep remains 28/29 and closure re-save 40 connectors, 1,344 cells, zero differences.


Brief 27 M5.15 through M5.19 (#64, #65) implements bounded inspection (64 KiB),
a 1 MiB MCP result budget, ordered batch references, create-and-style,
connector.add with distinct parallel ports, described object schemas and
explicit discard for unsaved documents. Five existing dirty-session callers
now request discard explicitly. No private saved cells, sections or parts were
introduced. Compound edits remain package-equal to their fine-grained sequence.

Measured examples: office 12 build commands in one batch, four total MCP calls,
10 devices and 9 links; SAN 338 commands in one batch, five total calls,
24 devices and 40 links; fabric 28 build commands in two batches, five total
calls, versus the recount's 64 commands. Office's 23 parts match the original
CLI recipe under unchanged masks. Office and SAN have zero layout violations;
fabric has only the permitted 10 rule b and 10 rule g hits on its ordinary boxes.

Final joint Visio acceptance opens and saves all three unrepaired: office
18 Connects/227 route cells, SAN 80/920, fabric 20/230, with zero repair differences
and zero route changes. The first joint candidate exposed literal-zero connection
formulas and point-weight decimal spelling; source corrections and two regression
tests precede the successful final joint run. Both attempts are retained locally.
The same layout results hold after re-save. Containers remain a later brief.

Regression results remain 28/29 route sweeps, closure 40 connectors/1,344 cells
with zero differences, strict round trip 15,105,590/15,105,590, full corpus exit 0,
cached text 62,075/67,866 and COM text 54,449/58,180, generated-render outliers 9/max10,
and inventory 6,678/6,742 with zero blanks or guard kills. All seven source seeds
fail their intended assertions and pass after exact restoration. Final CI and
frozen verification receipts are retained in local plan/brief27. Existing human
visual gates for the contact sheet, office and SAN remain pending Charles.

## M5.19b: shared session accounting

One document-identity census covers stencil source, pictures and history with
rollback reservations. Runtime original real-stdio tests cover inventory batch
undo/redo and close/failure restoration, and consistent picture admission/drop.
The 280 MiB original stencil already refused at open on c7d5553; its refusal
diagnostic lacked the configuration setting. Failure1 reproduced exactly.
M5.19c supplies the configurable ceiling and measured release acceptance.

## M5.19c: configurable session ceiling

The default ceiling is 2 GiB, deriving 128 MiB stencil source, 512 MiB pictures,
256 MiB history estimate and 1,536 MiB resident estimate with 512 MiB transient
headroom. `--memory-limit` wins over `MISTERDIAGRAM_MEMORY_LIMIT`. File, XML,
node, decoder and render bounds remain fixed. Discovery corrected enclosing
compound rollback reservations, cumulative master-resource node reservations,
publication checks, wrapped-command hint classification and fractional errors.
The measured release session opens all three requested real stencils and drops
all three requested masters (846,556 source nodes). Page 1 then refuses picture
retention at 512 MiB: 29.5 MiB needed with 492.0 MiB held. Peak RSS is 858.58 MiB
in 8.17 seconds, without a guard kill. The real-session 32-history fill and
failing-last batch are not reached after this clean capacity refusal; original
stdio tests cover inventory undo/redo and full rollback separately.

All 27 frozen hostile rows retain their recorded exits under 20 seconds and
2 GiB. Media sheet/info RSS is 1.002999671 (limit 1.2). Office, SAN and fabric
remain package-equal to c7d5553 under existing masks (23, 16 and 18 parts).
Route sweep remains 28/29 with the named jump-three-crossings gap; closure has
40 connectors, 1,344 cells and zero differences. SAN retains 80 Connects.
Inventory remains 6,678/6,742, zero blank or guard kills; supplemental Cisco is
136/143. All 89 contact images and per-file counts match c7d5553, so there are
zero newly rendered masters. Full corpus exits 0: strict round trip 15,105,590/15,105,590, cached text
62,075/67,866, COM text 54,449/58,180 and generated outliers 9/max10.
Full CI passes all eight gates: 667 tests passed, zero failed and three ignored.
All three prescribed source seeds fail their intended assertions and pass after
exact restoration. No oracle, threshold, witness, floor or denominator changed.

M5.40 lane clearance versus layout rule c: the unchanged checker flags Visio's
own `weave-v-3-g3` and `weave-v-3-g0p75`, connector15, at x=1.5625
(two border hits each). It flags `weave-v-5-g3` and `weave-v-5-g0p75`,
connector23, at x=1.5625 (six border hits each). The physical source-facing
edge is x=1.5, leaving exactly1/16 inch. Rule c includes equality at1/16;
these sixteen flags remain visible and are not lane-placement failures.
Thirteen larger restricted/holdout Visio drawings hit the existing checker
comparison bound after jump-curve subdivision. Those refusals are retained,
not reported as clean full-layout checks. Neither the1/16 threshold nor the
comparison ceiling has changed.

The older native stub witnesses also contain shared style1 trunks and therefore
change under Brief34b's explicit approximation policy. In
`glue-witness-v2/stub-left`, connectors4/5 both use x=1.1875, overlapping
on y=[2.75,3.5] for0.75in. We retain connector4 and move connector5 to
x=1.125. The mirrored `stub-right` retains connector4 at x=4.8125 and moves
connector5 to4.875. Both now acquire an ordinary1/24in-radius jump where their
separated routes cross. `stub-tiny` overlaps horizontally for0.025in: connector5
moves from y=5.8125 to5.875 while connector4 remains unchanged. These are
intentional0.0625in deviations from Visio. The native literals and private
witnesses remain unchanged; the behavior regression now asserts the exact named
departures, unchanged endpoints and remaining centerline coordinates, ordinary
jump geometry, and no shared segment. The other native stub variants remain exact.

M5.42 standing overlap check: routed lane witnesses and the 100-box page have
no unexempted shared straight segment. The office's five style 17 bus intervals
are preserved by the accepted Visio nudge/re-save witness. Existing a-g limits
remain fixed; when jump-curve subdivision reaches the full-check comparison
limit, rule-h counts are reported separately and the wrapper keeps exit 2.

The unchanged `ports-1900` benchmark has seven collinear diagonal overlaps
between style 2 connectors: 106/135, 107/136, 108/137, 118/147, 119/148,
120/149 and 121/150. Rule h reports all seven before and after. Brief 34b explicitly leaves
straight connectors untouched, so these are standing findings, not a new style
exemption. The named same-glue terminal exception and bus exception
for two qualifying connectors are the only overlap exemptions. Fabric retains its twenty existing
container hits under b/g and acquires no rule-h hit.

The generated 100-box page has zero rule-h overlaps and zero rule-b box-interior
hits after lanes. Its full topology check still exits 1: twenty pre-existing
rule-a dynamic-glue findings remain, and the tighter band produces six rule-c
clearance flags. The previous forty-five rule-d shared-route findings disappear.
These are reported separately from the shared-segment acceptance; the existing
glue expectations and clearance thresholds remain unchanged.

Final M5.42 coverage is 125 paired drawings (250 checks): 29 route-sweep,
27 discovery, three hold-outs, one native-large-300, nine native stubs, eleven
successful supplementary observations, three examples, eighteen benchmark
packages and twenty-four generated lane/100-box drawings. Raw segment overlaps
change from 957 to 80; unexempted overlaps from 884 to 7. The remaining 80
partition into five style exemptions, sixty-eight same-glue exemptions and the
seven unchanged style2 pairs. Every drawing has rule-h statistics. Full a-g
comparison refusals change from three to twenty-five and remain explicit exit2
results; none is counted as a clean full-layout check. Three failed M5.39
NoStyle-write trials produced no drawing and are not counted as witnesses.

## Synthetic drop re-save representation (Brief 31, resolved by Brief 31c)

The M5.29 scale values agree with the native matrix, but the first strict re-save
trial did not meet the zero-difference gate. Eight synthetic drawings open and save;
the unchanged checker reports 321 differences: 80 imported 1-D master flags,
80 redundant PinX removals, 138 redundant endpoint removals, 16 window-size
metadata changes against the historical blank baseline, and seven rounding
changes smaller than 1e-6 in the supplemental boundary cases. The redundant
cells also occur in unchanged-scale drops. The 1:1 package preservation contract
remains in force; no checker, mask, threshold or volatile-list exception was
added. Private evidence: `plan/brief31/vm-accept-report.json` and
`corpus/_vm/out/brief31-accept/`.

The original Brief 31b consolidated run included all 13 synthetic outputs, including the
five reverse-direction controls. All 13 open and save, with 375 strict differences:
95 MasterType flags, 95 PinX removals, 152 endpoint removals, 26 window-height changes
and the same seven boundary rounding changes. The original eight-file subset
still has exactly 321 differences. The 54 additional observations have the same
known causes; no existing comparison changed. Evidence:
`plan/brief31c/before-vm-final-accept-report.json` and
`corpus/_vm/out/brief31-final-accept/`.

Brief 31c M5.29e implements the witnessed authored root-literal elision rule,
including LayerMember, unit-override and style-provider exceptions. A fresh
13-drawing native run removes all 247 inherited-literal differences. The remaining
128 differences are 95 MasterType changes, 26 window attributes and seven numeric
strings. At this intermediate step native zero-difference closure remained pending
M5.29f/g; the historical 375-difference receipt is retained.

M5.29f also removes all 95 ordinary 1-D MasterType differences. The next native
13-drawing diagnostic has exactly 33 remaining: 26 window attributes and seven
numeric strings. MasterType=1 is stable after native reopen/save; 2-D and special
master types retain their observed classifications. Numeric scale cases and the
three frozen example packages remain unchanged. Evidence:
`plan/brief31c/mastertype-native-diagnostic.json`.

## Field batch 2026-10-26: guides, closed-path line ends, SVG background (#107, #105, #101)

Three findings from a tester's company files (MisterDiagram#87), each witnessed in Visio 2021
build 16.0.20430 before the fix (private corpus `field/vahegan-2026-10-26/`):

- Visio's page export omits `Type="Guide"` shapes (the witness SVG lists every other shape
  on the page and neither guide). The scene now skips guides. Their `InfiniteLine` row,
  dotted (`LinePattern` 23) and hairline, had been expanded over the renderer's 20,000 in
  extent and exceeded the four-million dash budget, failing the whole file. Infinite lines on
  ordinary shapes are clipped to the page (seen through the inverse shape transform, widened
  by one inch) before dash counting; masters and non-invertible transforms keep the old
  extent. Guide alignment cells (`AlignCenter`, `AlignTop`, `AlignBottom`) use `INTERSECTX`
  and `INTERSECTY`; they were not implemented (saved value with a warning under the cached
  fallback, `#NAME?` under strict evaluation) and are since M5.76: the tester's four cells
  evaluate to their saved values and the file renders without a warning.
- Visio draws no line ends on a closed geometry path: the tester's rectangle with
  `EndArrow=5` has a clean corner in Visio, and a synthetic box with both arrows set shows
  none while a 1-D line beside it shows its arrow. The scene drops the arrow cells for any
  geometry whose path closes.
- Visio's SVG export has no background element. The SVG writer no longer emits the
  page-sized white rectangle; the raster page stays white.

Regression tests: `crates/render/tests/guides_line_ends.rs`.

M5.29g replaces only the historical blank window control with a hashed blank
captured in the same scheduled run. Comparing identical post-f inputs removes
all 26 window differences: 33 become seven, with no drawing changes. Numeric
canonicalization was the remaining step. The old capture and both comparisons are retained
in `plan/brief31c/control-before-report.json` and `control-after-report.json`.

The final M5.29g scoped writer run opens and saves all 13 drawings with zero
strict differences: 247 inherited-literal elisions, 95 MasterType flags, 26
window-control differences and seven numeric strings are all resolved. The
existing strict comparison and non-window control rules remain unchanged. The
new numeric representation is limited to generated/recomputed converted-instance
caches; untouched imports and accepted unconverted authoring retain source bytes.
Evidence: `plan/brief31/vm-final-accept-report.json`, the hashed same-run control
receipt in `plan/brief31c/window-control-receipt.json`, and the native rules in
`docs/file-format-parity.md`. The multi-root master and other named gaps above
remain open.


### M5.71 / M5.72: routing scope by reason (#104)

Private observations: `../diagramcraft-corpus/field/route-scope-2026-10-26/`.
Visio 2021 build 16.0.20527, observed 2026-10-26. The five edits select:

| Event | Edit | Changed connectors |
|---|---|---|
| A | Move nonplaceable labels, ObjType 4 and contextual 0 | None |
| B | Move a placeable label away from routes | None |
| C | Placeable bounds cross an unglued free connector | 6 |
| D | Move a glued target | 4 |
| E | Cross unglued connectors with codes 0, 2 and 3 | 1 (code 0) |

Unchanged connectors retain complete Shape XML bytes, including authored bends,
MoveTo components and ArcTo jumps. Ordinary edits cannot expand through lane
assignment. Jumps update only when a routed connector or a changed crossing
requires them. Explicit route/layout/page policy operations retain their existing
extent. Other shape-local policy edits and moving an obstacle away require explicit
rerouting when no glue or endpoint reason exists. See [engine.md](engine.md).

The scope witness gates do not gate the geometry of the three selected routes;
the established router sweep remains the geometry contract. The known three-jump
packing gap and unwitnessed code 1/3 glue behavior are unchanged.

The explicit `sheet.set ShapeRouteStyle` command requests a targeted reroute,
retaining the established capacity retry and one-step undo behavior.

M5.72 closed 2026-10-27 under two rulings. The private comparison helper had
omitted the Dynamic connector's inherited MoveTo row (the native before snapshot
failed against its own Visio dump); it now overlays local Geometry rows on the
master's by IX, and every witness prints Visio's changed set with the untouched
connectors matching. The fabric example baseline was re-pinned: its only change is
the order of three cells inside one connector, written by an incidental neighbour
reroute that the reason rule no longer performs. M5.73 removed a rule the review
had added beyond the brief: a group flagged ObjType 8 counted as an obstacle with
its whole box; per Microsoft the members are the placeable ones, and they already
carry their own scopes.

### #106: symbol characters set in Segoe UI Symbol (2026-10-27)

A tester's drawing sets U+2714 and U+2718 in Segoe UI Symbol; Visio draws a green check
and a red cross (private witness `field/vahegan-2026-10-26/visio/pins.png`). Segoe UI Symbol
is Microsoft's and the engine never scans system fonts, so the missing-glyph box was drawn.
Noto Sans Symbols 2 (OFL 1.1, hinted build, 2,641 symbol code points, no letters) is now a
pinned asset found by the loaded-face fallback. Two layout rules came with it: a cluster
drawn by the symbol face keeps the text face's line metrics (Visio sizes the line by the
requested font; the symbol face's own 1.7 em line would move the whole block), and a
no-break space that ends a paragraph, on a line with no earlier break opportunity, hangs
past the margin instead of forcing a break before itself (the file's "check, no-break
space" pair is wider than its block; Visio keeps it on one line, the old breaker forced a
break before the space and the extra empty line recentred the block by 54 pt). Where the
line does have an earlier opportunity the no-break space still wraps the word before it, as
the composed terminal space of generated/text/multiline-wrap must (nine lines in Visio's PNG). The marks now land within 0.07 in of Visio's; the residual is Segoe UI Symbol's own
glyph metrics (its check mark is 0.80 em wide, Noto's 0.93 em).

Coverage is partial by design. Against Segoe UI Symbol 6.24's 7,536 code points the pinned
faces cover 2,741; the rest is mathematics (operators, supplemental arrows, the mathematical
alphanumerics), the Windows UI icons in the private use area, Deseret and musical symbols.
Noto Sans Symbols (the first family) would add 665 and Noto Sans Math more of the
mathematics if a file ever asks. Wingdings and Webdings are symbol-charset fonts (letters
drawn as pictures) and need a code-point mapping as well as glyphs; no file in the 7,627
packages surveyed on this machine sets text in them, so they stay a named gap.

## Field batch 2026-10-27: soft line breaks (tester's text batch)

Five drawings from the same tester (MisterDiagram#87, 2026-10-27), each put through Visio
2021's page export in the VM before the verdict (private corpus `field/vahegan-2026-10-27/`).
Three (a bus block, a register field diagram, a clock list) were the trailing no-break-space
bug fixed in M5.75: alpha.11 placed their labels 0.08 to 0.09 in too high or opened an empty
line; alpha.12 matches Visio's export within 0.011 in on every measured row. The other two
(a loopback diagram, a rotated-label test) were new: Visio writes Shift+Enter as U+2028 LINE
SEPARATOR and `text_body` split paragraphs on the newline only, so the character reached the
shaper as text, the label stayed on one line and the missing-glyph box appeared. M5.78 turns
each U+2028 into a Break run; both files now break line for line as Visio's export does.
339 of the 7,778 packages on the corpus machine contain the character (Microsoft's
SharePoint, Azure, phone and BPMN templates among them), which is why the cached and COM
text-metric counts rose by 67 and 38 with no other summary line moving. The tester compares
printed PDFs side by side, so #102 (text as text) must keep the PDF's text real as well.

## Field batch 2026-10-28: a dash or trailing spaces before the terminal space

The same tester (MisterDiagram#87, 2026-10-28) sent an analog drawing whose op-amp "-" sat
above the input wire (private corpus `field/vahegan-2026-10-28/`, with Visio 2021's page
export and two synthetic witness pages Visio drew in the VM). The composed terminal no-break
space (`layout_for_export`) follows UAX #14: LB12a allows a break before a no-break space
after a hyphen, a BA-class dash (en dash, U+2010) or a space. When that space did not fit, the
breaker took the opportunity directly before it and opened a line holding only the space: a
middle-aligned label rose half a line, a bottom-aligned one a full line. "+", letters and
U+2212 were never affected (no opportunity before the no-break space after them). M5.75's
hanging rule did not apply because it only hung the space when the line had no earlier
opportunity, and here the opportunity was the one directly before it.

M5.80: an opportunity directly before a trailing no-break space is not recorded; the space
hangs when it follows whitespace, as trailing spaces do; so a word before the terminal space
still wraps when the line has an earlier opportunity (multiline-wrap's ninth line is
unchanged). Fixing the break exposed an older difference: the last line of an exported
paragraph was aligned with its trailing spaces counted, so "50 ohm" plus four spaces sat
5.4 pt left of Visio's placement when centred, in wide blocks too. Visio places it exactly
where it places "50 ohm" in all nine width and alignment combinations of the synthetic page,
so the last line now drops trailing spaces from its alignment width, as wrapped lines
already did; measurement (`layout`, TEXTWIDTH) keeps them. The tester's block diagram from
2026-10-26 had right-aligned signal labels with one trailing space: they were 5 to 6 px left of
Visio's export at 192 dpi and are now within 1 px. Corpus check and the theme sweep are
unchanged. Field render moved on seven rows, six of them closer to Visio's export (the
release gate first reported it unchanged because its script ran a field_render built before
the fix; corrected 2026-10-29).

## Numeric FORMAT pictures and unit labels (#83, M5.111)

The witnessed area-label gap is closed: FORMAT/FORMATEX now use Visio's short,
long and universal unit labels, including periods in squared and multiword
units. Numeric pictures consume bare letter and percent codes and retain
quoted/escaped literals; nonzero ResultIU coercion is checked too. The
2,863-case synthetic table covers length, area, angle and duration units,
FORMATEX conversion targets and punctuation. Native evidence is private
`field/format-pictures-2026-11-02/`; rules and rejected spellings are recorded in
[file-format-parity.md](file-format-parity.md). Broader date, locale and currency
pictures remain partial. Compound numeric prefixes are covered by M5.112 below.
Reference: [About format pictures](https://learn.microsoft.com/en-us/office/client-developer/visio/about-format-pictures).


## Compound numeric field pictures (#95, M5.112)

Feet-and-inches, pica/point and cicero/didot pictures round the smallest unit
before splitting and carrying. Decimal places belong to that subunit, optional
placeholders omit zero components, and fractions use the witnessed fixed or
bounded variable denominator. Unit labels, signed zero and literal spacing
follow native observations. The numeric-picture portion of #95 is closed:
strict and cached-fallback fields recalculate after Width edits without saved
text or warnings, and SVG export carries the evaluated text.

Private `field/format-pictures-2026-11-02/native-b/` and
`native-b-controls/` retain 4,828 native results. The shared table checks 4,816
of these plus Part A's ninth brief example, with all nonzero ResultIU values.
Twelve extra malformed or unknown prefix cases remain explicitly unsupported:
missing `>`, `<,BOGUS>` and `<,,>`. They are preserved, not counted as matching.
Date, calendar and locale picture limitations remain open. See
[file-format-parity.md](file-format-parity.md) for the grammar and classification.
References: [About format pictures](https://learn.microsoft.com/en-us/office/client-developer/visio/about-format-pictures),
[units of measure](https://learn.microsoft.com/en-us/office/client-developer/visio/about-units-of-measure-visio-shapesheet-reference).

## Drawing crop export (#87, M5.116)

CLI render/convert and MCP render/export accept fit with optional physical margin.
The shared renderer uses foreground drawing bounds for all three output formats;
background content does not enlarge the crop. Empty foreground pages retain the
original page with a warning. Explicit padding does not scale the drawing.
The canonical crop uses the native 96 dpi pixel grid; export scale multiplies
that crop and its transform together. SVG and PDF physical dimensions remain
unchanged across export scales.

The native ResizeToFitContents witness adds PageLeftMargin, PageRightMargin,
PageTopMargin and PageBottomMargin (normally 0.25 drawing inches each). Native
PNG exports the drawing crop again; native SVG keeps the resized physical page.
Per the clarified export contract, no page margin is copied automatically, and
native SVG is not the fit oracle. Witness: private
`field/brief66-2026-11-03/fit-native` and `fit-details-v2`.

Native pixel fidelity remains partial: the nine initial comparisons fail the
unchanged oracle. Plain, thick, rotated and off-page controls have matching
dimensions but exceed the differing-pixel ceiling; text and arrows have existing
layout/extent differences. The tiny scaled control differs by one raster row.
Fit follows page shadow offsets when ShapeShdwType is zero, correcting that
control's dimensions, but its pixels still exceed the ceiling. The native
background PNG includes the background extent; the clarified foreground-only
fit contract deliberately excludes it. No threshold or witness was changed.

References: [Page.Export](https://learn.microsoft.com/en-us/office/vba/api/visio.page.export),
[ResizeToFitContents](https://learn.microsoft.com/en-us/office/vba/api/visio.page.resizetofitcontents).

## Implicit FORMAT cell units (#83, M5.117)

The remaining #83 unit-label gap is closed. When no explicit U is saved, the
witnessed shape length cells (Width, Height, PinX, PinY, LocPinX, LocPinY and
TxtWidth) and absolute Geometry X coordinates format in inches; Angle formats
in degrees, Char.Size and LineWeight in points, and Para.IndLeft in inches.
Character and paragraph row suffixes retain their section meaning. Relative
geometry coordinates, User values and all eight tested property Types remain
unitless. Explicit saved or inherited U wins. This affects display-unit
inference, not cached internal values or numeric literal evaluation.

Private `field/brief66-2026-11-03/implicit-native` records all 240 u/U strings
on inch, millimetre and 1 in = 10 ft pages, before and after setting Width to
an unqualified formula. `implicit-saved-units.json` records saved U or its
absence. `implicit-extra` confirms that FORMATEX ignores source units for
already typed expressions but still uses them for untyped constants.
The MCP-authored 1.4 square inch rectangle formats as `1.40 in.^2` without a
saved Width or Height unit. Broader date, currency and locale gaps remain open.

References: [FORMAT](https://learn.microsoft.com/en-us/office/client-developer/visio/format-function),
[FORMATEX](https://learn.microsoft.com/en-us/office/client-developer/visio/formatex-function),
[Width](https://learn.microsoft.com/en-us/office/client-developer/visio/width-cell-shape-transform-section).

## Sheet inspection of undecodable pictures (#100, M5.118)

Closed: sheet dumps finish successfully when an embedded picture cannot be
decoded. Diagnostics follow the dump as warnings, using the same cached-picture
or placeholder wording as render. Shape selection reports only selected
objects. Package errors, evaluator limits and decoder resource refusals remain
errors. The original synthetic opaque-object and valid-WMF regressions cover
this distinction; no tester document is required.

Reference: [ForeignData](https://learn.microsoft.com/en-us/office/client-developer/visio/foreigndata-element-shapesheet_type-complextypevisio-xml).

Brief 66 review correction: render usage errors are rejected before input I/O; CLI and engine PDF exports share the foreground-page limit and retained-scene budget. Sheet inspection still rejects broken primary foreign relationships or missing parts, and decodes zero-size objects for diagnostics. Original unknown-format recovery warnings remain successful.

## THEME colour investigation (#88, Brief 66)

Still open. The bounded native sweep records 1,938 colour results and 34
controls in private `field/brief66-2026-11-03/theme-native`; the candidate and
per-row comparisons are in `theme-attempt.json` and `theme-comparisons.json`.
Colour results agree in the fill cell and the User cell. Two built-in themes
apply successfully in all four variants. The requested Office selector was
rejected, and this installed Visio Standard cannot apply a data graphic.
Those configurations are missing evidence, not successful tests.

The earlier luminance-preserving hypothesis is false: RGB(80,48,48),
RGB(159,96,96) and RGB(207,175,175) all produce RGB(253,0,0). Black, white
and both tested greys all produce RGB(128,128,128). One candidate matches all
1,938 captured colours: for chromatic inputs, round hue to the 240-step grid,
set saturation to 240 and luminance to 119, then use integer HLS conversion;
map achromatic inputs to 128 in each channel. No dependence on the observed
theme properties appeared in this subset. This is a hypothesis, not a rule
validated over the full requested sweep. The named FillColor control returns
RGB(150,175,207); the numeric control records a native #VALUE! error.

The investigation stops at the brief's bound with no production colour-form
implementation or saturation seed. The missing Office/data-graphic coverage
prevents accepting the candidate; #88 is not closed.
Reference: [THEME](https://learn.microsoft.com/en-us/office/client-developer/visio/theme-function).

## PowerPoint export: partial

Native custom-geometry shapes and groups, resolved solid/gradient paints, physical
line dashes, mapped arrowheads and native editable text are implemented. Preset connector glue and embedded foreign pictures are implemented; PowerPoint 2021
acceptance passed on 2026-11-04 (fifteen exports open without repair, connectors attached
through a move; ceilings in the craft-apps acceptance record). PowerPoint lays text out independently; differences in wrapping
are recorded during acceptance without changing saved text boxes or type sizes.
Separate 2-D text carriers now share a group with their shape, preserving glue
IDs and placement so shapes and their labels move together. The native
movement check passed on 2026-11-04; the checklist row stays P because Word export is missing.

DrawingML has no alternate fill rule. Section sets requiring it use separate
paths with hole contours unfilled, so overlapping and nested regions can differ.
The private witness is `field/flip-fill-2026-11-01/native-fill2/fill.vsdx`.
Visio fill patterns 2 through 40 use their foreground solid (explicit gradients
retain their stops); warnings name the pattern index. Measured radial and rectangular presets use DrawingML `path="circle"` or
`path="rect"` with `fillToRect` from the shared transformed anchor. Unmeasured
path presets keep the previous circular fallback; rotated rectangular contours
and nonuniform circular transforms remain approximations. Shadows are omitted and
compound lines use the single outer weight. Arrowheads map all 45 indexes to
DrawingML types; unsupported ends use an approximate triangle, never disappear.
The source table marks approximations and maps seven native sizes to three bands.
These are picture limitations, not changes to the renderer or its oracle.

DrawingML requires slide sides of 1..56 inches (ECMA-376 Part 1, 19.7.17).
`page/metric-scale.vsdx` is natively 0.085 by 0.11 inches and exports at 1 by
approximately 1.294 inches with a uniform-scale warning. Legal first-page sizes
stay exact. Later pages fit centered; extreme ratios use padding on the shorter
side. Amendment 1 authorizes these canvas adjustments.


Connectors use PowerPoint presets because custom geometry on a connector is not
accepted by PowerPoint. Exact routing is not promised: line jumps are dropped
(`connector/line-jumps.vsdx`), and routes with more than four bends or several
non-orthogonal segments are fitted to bentConnector5. Curved routes use the nearest
curved preset. These substitutions are named in export warnings and the model gate.
Whole-shape glue uses synthetic connection sites at the evaluated endpoints;
Connection rows follow the four rectangle-order sites. Glue to a 1-D target uses
a transparent site carrier grouped with it. PowerPoint may re-solve routes after
movement; its independent render and drag acceptance remain pending.

The combined PowerPoint/Word checklist row remains P. Word export is unimplemented. The general M5 gate uses the office, SAN and fabric witnesses and still requires native PowerPoint open/render/drag and Visio unrepaired-open acceptance; local package/model/readback success does not close that gate.


## Wrapped EMF pictures and non-placeable WMF pens (M5.134)

Complete, consecutive embedded EMF comments select the inner picture and frame.
Incomplete comment data selects the WMF fallback with a shape-numbered warning
from both rendering and sheet inspection. Counts, remaining bytes and aggregate
size are bounded and checked; inner decoder resource refusals remain errors.
Non-placeable width-0 and width-1 pens are expanded with the consuming shape's
physical mapping, with a one-pixel minimum at the canonical 96 dpi export.
The native 13 by 10 inch horizontal and vertical controls measure within one
pixel. Higher export scales scale the canonical stroke as with other drawn paths.
Placeable WMF and ordinary EMF playback keep their existing mapping.

The comment checksum and record placement follow the synthetic native witness
recorded under Observed, undocumented. Other WMF escapes and EMF+ remain outside
this change. See the [embedded comment record reference](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-wmf/cfc88064-d86d-4b52-9374-3ce27d456179).

## SVG metafile text (#113)

Text records in embedded drawings export as editable SVG text, using the document face
and the selected font-name policy. Record alignment, rotation, colour and clipping travel
with each text element. Symbol-font records, private-use characters and glyph indexes stay
as their previous glyph paths because their codes are not portable text; editable SVG
reports their count once per shape. `--text-outlines` retains all previous paths. Raster,
PDF and presentation exports keep their previous glyph rendering, and embedded-picture
strings remain unavailable to PDF text extraction. Extended metafile-plus text is outside
this feature. Zero-extent embedded drawings retain searchable records with collapsed
transforms and no visible ink.
