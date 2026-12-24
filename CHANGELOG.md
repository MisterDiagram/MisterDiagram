# Changelog

## 0.1.0-beta.11

Links in exports, and a fix for a way to lose unsaved work.

- **Links survive export:** shape hyperlinks now work in SVG, PDF and PowerPoint exports. Links to
  another page of the drawing work in PDF and PowerPoint. A link that can't be kept, such as a page
  link in an SVG, gives a warning. Script addresses are never exported.
- **Saving a stencil copy no longer counts as saving the drawing:** a `.vssx` file holds masters
  only, but saving one marked the open drawing as saved, so `file.new` or `file.open` could then
  replace it and lose its page shapes without asking. The drawing now keeps its path and its
  unsaved changes, and the reply warns that the pages are not in the file.
- **Batch names stay with their shape:** in a batch, `$name` could edit a different shape with the
  same ID after `page.add`, or after its own shape was deleted. That is now an error that says what
  to do. A batch that relied on a name from another page has to pass that `page`.
- **Deleting a layer keeps layer formulas:** `layer.delete` replaced every `LayerMember` formula on
  the page with its value. Formulas the deletion does not affect now stay, as in Visio. If a formula
  puts a shape on the deleted layer or a later one, the command stops and names the shape. Layers
  stored without row numbers are also renumbered correctly.
- **All Caps text keeps letters with no single capital:** "straße" was drawn "STRASE" and is now
  "STRAßE", as Visio draws it. Ligatures such as "ﬁ", some Greek letters and Georgian text follow
  Visio too.

The fixes came from reading Brian Murdock's fork (bmurdock/bjm-MisterDiagram), which found the first
three and pointed at the fourth. Its hyperlink export prompted ours.

Known gaps are unchanged from beta.10.

## 0.1.0-beta.10

Smaller SVG files, and a security update for the JSON parser.

- **Security update:** serde_json goes from 1.0.154 to 1.0.157, which fixes three published
  advisories (RUSTSEC-2026-0649, -0650 and -0659). The one that matters most here is -0650:
  crafted JSON could overflow the stack. The MCP server and the batch command both read JSON
  from outside, so update if either one takes input you don't control.
- **Shorter SVG paths (#87):** path coordinates were written with about 13 decimals. They are
  now rounded to 0.001 of a canvas unit (a thousandth of a point on a page). At most 0.025% of
  a drawing's pixels change, all on antialiased edges.
- **Smaller connectors with one arrowhead (#87):** a line with different caps at its two ends
  was written as a traced outline, which is large on a curve (160 KB for one connector in a
  tester's drawing). It is now written as an ordinary clipped stroke where that is shorter and
  paints the same.

Together, over 1,405 test drawings, SVG files are 24% smaller in total than beta.9's, 27% with
`--fit` and 40% with `--text-outlines`, and none got larger. The tester's drawing goes from
271 KB to 43 KB with `--fit`. PNG output is byte-identical to beta.9 on all of them.

Known gaps are unchanged from beta.9, plus one reported in #87: the hollow in arrowhead 19 is
slightly smaller than Visio's.

## 0.1.0-beta.9

Faster saves, three colour and gradient fixes found against Visio, and formatted text that
Visio reads correctly.

- **Text with several runs or paragraphs opens correctly in Visio:** `shape.text` wrote each
  later run and paragraph with only the cells that run set. Visio reads a missing cell in such
  a row as zero, so later runs had size 0 and later paragraphs had line spacing 0, and the text
  collapsed into a smear. Rows after the first now carry every cell, starting from the shape's
  inherited format. MisterDiagram's own render was not affected.
- **Faster save (#87):** `save` took 4 to 10 times longer in beta.8 because it evaluated every
  cell, inherited ones included, to list stored-error warnings. It now checks the cells stored
  in the file. On a 3,500 shape drawing a save went from 6.4 s to 2.0 s (beta.7: 0.9 s). An
  error inherited from a master is listed once, on the master, so `warning_count` can be lower
  than in beta.8. Written files are unchanged.
- **Older theme colours (#87):** fills written as `THEME("AccentColor3")` and the like, on
  shapes that carry the older per-shape colour setting (`User.msvThemeColors`), drew with
  the wrong accents (teal and purple where Visio draws blues). They now use that colour set.
  All 56 older colour sets are covered, for accent, background, shadow, fill, line and text
  colours.
- **Gradient direction (#87):** linear gradients with three or more stops, and theme gradients,
  ran upside down when the angle had a vertical part. A 90 degree fill now starts at the top,
  as in Visio. Horizontal gradients look the same.
- **Page grid spacing stored as inherited (#87):** a page cell saved with a value and
  `F="Inh"` was read as its default (0 for the grid spacing), which moved connection points
  snapped to the grid and their connector ends, and raised `#DIV/0!`. The saved value is used.
- **Docs:** `warnings` in a save reply lists at most 100 recovery warnings; `warning_count` is
  the full count.

Each fix was measured against Visio 2021 on synthetic drawings. Known gaps are unchanged from
beta.8: 15 of 307 real drawings still refuse edits, and a stored error is kept, not
recalculated.

## 0.1.0-beta.8

Drawings that already hold formula errors can be edited, and large pages export to SVG and PDF.

- **Stored formula errors no longer block edits (#119):** a drawing that already holds a
  formula evaluating to an error (`#DIV/0!`, `#REF!`) or a formula cycle can be inspected and
  edited. Such a cell keeps its formula and its saved value, as in Visio, and `save` and
  `export` list each one as a warning. An edit that creates a new failing formula, or rewrites
  one, is still refused.
- **Connection points in either row form:** connection points saved without direction or type
  cells, and those saved in the `A` to `D` row form, no longer block every edit on the page.
- **SVG and PDF take the page size (#120):** `render` to SVG or PDF keeps the size of a large
  page (a 60 x 62 in page was refused at the 32 megapixel limit). The limit is now 65,535 px
  per side at 96 dpi, about 682 in. PNG output and pictures inside vector output keep their
  limits.

Measured against Visio 2021 (16.0.20527) on synthetic drawings: saved values, moved connector
ends and glue positions match. On 307 real drawings that open, one added rectangle is accepted
on 292 (290 on beta.7). For drawings without stored errors, written packages and rendered
output are byte-identical to beta.7 (all 698 corpus lines, all 123 field images), and edits
take the same time.
Known gaps: 15 of those 307 drawings still refuse edits (10 with repeated master inheritance,
4 with a missing reference, 1 on a master shape ID); a stored error is kept, not recalculated.

## 0.1.0-beta.7

Line breaks that follow Visio, safer output files and current dependencies.

- **Line breaks follow Visio at punctuation (#118):** labels keep text together after `}`, `|`,
  `!`, `?`, an ellipsis and the hyphen U+2010, and can wrap after `\`, and after `/` or `-`
  when a digit follows a letter or digit (dates such as 1/1/2026). A word that does not fit
  still breaks at the last character that fits, as in Visio.
- **Safer output files:** `render` writes each output to a temporary file and renames it, so a
  failed write leaves an existing file intact. A destination symlink is replaced and the file
  it pointed at is left untouched. New renders, saves and exports get the usual permissions
  from your umask (0644 under umask 022) where saves and exports used 0600; existing files
  keep their permissions.
- **Dependency update:** zip 9.5 addresses GHSA-m665-v7pm-7grj, and quick-xml 0.41 addresses
  RUSTSEC-2026-0194 and RUSTSEC-2026-0195. The two quick-xml issues were not reachable through
  MisterDiagram's own parsing. Four refusal messages for malformed packages are reworded;
  written packages keep their bytes. A daily advisory check now runs on the repository.

Measured against Visio 2021 (16.0.20527) on 186 synthetic shapes: 181 break where Visio breaks
(148 on beta.6), and the five blocks of the drawing in #118 all match (three on beta.6). Against
beta.6, five timeline pages with dates move by under 0.05 in distance to Visio's image (three
closer, two further) and every other field page is unchanged; the corpus check improves on 14
text-metric totals and no render line changes. Written packages are byte-identical.
Known gaps: at a soft hyphen (U+00AD) the break is taken without the hyphen Visio draws, and a
zero-width space (U+200B) is not yet matched; a drawing that already holds an error formula
(`#DIV/0!`, `#CYCLE!`) can refuse edits, and SVG export of a very large page can stop at the
render pixel limit (both reported on #87).

## 0.1.0-beta.6

Cheaper agent sessions and a font fix. An MCP client that looks things up before each edit used
to receive every command schema (about 70 KB) and a detailed page listing each time; lookups
are now compact by default, and fonts set by a command open in Visio as the font you chose
(#56, the font item; witnessed in Visio 2021).

- **Smaller MCP lookups:** `list_commands` returns each command id with its parameter names
  (about 9 KB); pass `ids` for the full schemas of the commands you will use.
  `inspect_document` returns a page outline (ids, bounds, text, connector links); `find`
  returns the shapes with a given label, `ids` the shapes you name, and the `style` section
  the fill, line and text values in the form the format commands accept, for copying a look.
  `run_command` and `batch` items that call `document.inspect` or `engine.commands` get the
  same compact defaults. The full forms stay available: `detail:"full"` and
  `sections:["listing"]`. The CLI, the engine and the MCP resources keep their full defaults.
- **Fonts set by commands now open correctly in Visio:** a font chosen through `format.text`
  or a drawing command is saved by name, as Visio saves it. Files authored by beta.5 and
  earlier keep their old value until the font is applied again; untouched content is not
  rewritten.

Measured on nine scripted agent edits against three real drawings, MCP replies total 82% fewer
bytes than beta.5 (2.94 MB to 0.53 MB); a page of 248 shapes that was over the inspection
budget now outlines in 18 KB. How much of that reaches the bill depends on the client: one that
puts every tool reply in the model's context gains the most. Rendered output (PNG, SVG, PDF,
PowerPoint) is byte-identical to beta.5 on every witness.
Known gaps: an MCP client written against beta.5 that relied on the detailed default of
`list_commands`, `inspect_document`, or `run_command` with the two inspection commands must
ask for the full form by name; inspection is not paginated; text can still wrap inside a long
word where Visio keeps it whole (#118).

## 0.1.0-beta.5

The rest of the 2026-11-03 tester batch (#113, #114, #117), all in SVG export: text inside
embedded EMF and WMF pictures is now real, searchable SVG text, as Visio's own SVG export
writes it; `--font-names exact` names only the document's face for pipelines that register
their own fonts; and round bullets go out as paths at their laid-out size, so a viewer without
the paragraph face no longer draws its own bullet. PNG, PDF and PowerPoint output is
byte-identical to beta.4.

- **SVG embedded text:** Text in embedded drawings is searchable and editable; symbol-font and glyph-index records keep their outlines with a shape-specific warning (#113).

- **SVG font names:** `--font-names exact` writes only the document face for pipelines with registered fonts; the default keeps metric fallbacks (#114).

- **SVG bullets:** Round bullets keep their laid-out shape and size as paths while paragraph text stays editable (#117).

Known gaps: embedded-picture text in a symbol font or by glyph index stays as outlines (with a
warning that names the shape); a viewer without the picture's face substitutes its own, as any
SVG viewer does; PDF text extraction does not see embedded-picture text; one field page sits
about 15 px off Visio's image because of a small aspect difference (docs/gaps.md).

## 0.1.0-beta.4

The three wrong-picture fixes from the 2026-11-03 tester batch (#112, #115, #116): a WMF that
wraps an EMF now plays the embedded drawing at its real line widths, and two legacy `THEME()`
fill resolutions no longer lose or recolour a fill. Measured against Visio 2021 on witnessed
documents.

- **Themed fills:** Legacy fill formulas retain their light gradients and default colours. Unknown legacy properties preserve the complete saved value, and unresolved palette colours retain a usable saved colour with a warning.

- **Embedded pictures:** Pictures wrapped in older metafiles now use their complete embedded drawing. Incomplete embedded data keeps the fallback picture with a shape-specific warning. Thin lines in non-placeable pictures keep their device width when enlarged.

Known gaps: the other three reports from that batch stay open (metafile text goes to SVG as
outlines, #113; SVG names a fallback face beside the document's, #114; SVG bullets are text
runs, #117), and one field page sits about 15 px off Visio's image because of a small aspect
difference (docs/gaps.md).

## 0.1.0-beta.3

The rest of the fix for #87: gradients now follow Visio's direction presets, measured against
Visio 2021, and deleted inherited gradient stops no longer raise `#REF!` warnings. The Center
Gradient background from that report now renders within a fraction of a level of Visio's image.

- **Gradient direction:** Centered, corner and edge gradients now keep their focus, and rectangular gradients keep their shape across exports. Two-stop fills retain their smooth color blend.

- **Gradient stops:** Deleted inherited stops no longer add extra colors or missing-cell warnings during export. Deleted rows also stay absent when reading inherited shape and style cells.

Known gaps: gradient directions 10 to 13 keep the previous corner fallback, gradients with more
than two stops keep a small angle difference, and PowerPoint approximates the gradient contour on
rotated or unevenly stretched shapes (docs/gaps.md).

## 0.1.0-beta.2

A fix release for one tester report (#87): a drawing whose file lists a background page first now
converts and exports its foreground page, as Visio shows it, instead of the background alone.

- **Foreground page exports:** Fixed a case where convert and MCP export picked a background page when it was listed first in the file. Page numbers now follow Visio's order: foreground pages first, then background pages.

Known gap: centre and radial gradient fills, such as the background stencil's Center Gradient, are
drawn from a corner instead of as Visio's centred glow, and some report `#REF!` gradient-stop
warnings on export. The fix is next.

## 0.1.0-beta.1

The first beta: M5, the last planned milestone, is met. A drawing built entirely through MCP with
glued connectors exports to a PowerPoint file that PowerPoint 2021 opens without repair, with every
connector attached and labels that move with their shapes, and to a .vsdx that Visio 2021 opens
unrepaired. Fifteen exports were checked in PowerPoint on 2026-11-04; the approximations PowerPoint
forces (pattern fills, shadows, compound lines, routes fitted to its connector presets, line jumps
dropped) are named in docs/gaps.md. From here the work is fidelity: the open tester findings
(#112 to #117) and the carried gaps.

- **Connected drawing export checks:** Repeatable office, SAN and fabric drawings check editable PowerPoint exports. Checks include package, text, attachment and shared label-group readback.

- **PowerPoint connectors and pictures:** Export attached preset connectors and embedded pictures. Warnings identify dropped line jumps and routes fitted to PowerPoint presets.

- **PowerPoint text:** Edit exported labels, paragraphs and formatted runs. Text keeps its saved position and size, including evaluated fields and cached text. Shapes and their labels move together.

- **PowerPoint shapes:** Keep native groups, geometry sections, resolved fills and line styles. Small or oversized pages scale to fit PowerPoint, with warnings for picture approximations.

- **PowerPoint pages:** Export one slide per foreground page through the CLI or MCP, including referenced backgrounds and page-size scaling warnings.

## 0.1.0-alpha.25

Brief 66 ([#83](https://github.com/MisterDiagram/MisterDiagram/issues/83), [#87](https://github.com/MisterDiagram/MisterDiagram/issues/87), [#88](https://github.com/MisterDiagram/MisterDiagram/issues/88), [#100](https://github.com/MisterDiagram/MisterDiagram/issues/100)): exports crop to the drawing and measurement text on plainly drawn shapes
carries its unit label; the `sheet` command finishes a dump with warnings instead of failing.
Each is checked against Visio 2021. The crop follows Visio's PNG export (the drawing's extent, no
page margin); `--margin` adds one in physical units. `THEME()` with a colour argument (#88) stays
open: the native colour sweep is recorded and documented, with no colour-form code yet.

- **Crop exports to the drawing** (#87). Use `--fit` for PNG, SVG and PDF, with an optional physical `--margin`; MCP render and export accept the same options.
- **Unit labels:** FORMAT now supplies implicit cell units when a drawing omits saved unit attributes, including square-inch area labels. (#83)
- **Sheet inspection:** Undecodable pictures now produce warnings after the cell dump and a successful exit status; broken relationships and resource failures remain errors. (#100)
- **Theme colours:** Colour-valued THEME remains unsupported; native observations and the remaining compatibility limits are documented. (#88)

## 0.1.0-alpha.24

One picture fix from a tester's file
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)), checked against Visio 2021 on
a vendor stencil and on synthetic drawings. Known gap: a WMF whose declared extents disagree with
its shape size draws a little larger than Visio does; Visio writes consistent extents itself, so
files saved by Visio are not affected. #87 stays open for its remaining items.

- **Embedded WMF pictures render** (#87). Classic Windows Metafile pictures are recognized even when the file labels them as EMF. Some native scaling and export-bound differences remain.

## 0.1.0-alpha.23

Two formula fixes for measurement text
([#83](https://github.com/MisterDiagram/MisterDiagram/issues/83),
[#95](https://github.com/MisterDiagram/MisterDiagram/issues/95)), each checked against Visio 2021
on thousands of synthetic formulas. Known gap: a unit code on a cell that saves no unit attribute
(the width of a plainly drawn shape) still prints no label; #83 stays open for it.

- **Measurements display the right unit labels** (#83). Numeric fields now match Visio's unit punctuation, area labels and literal picture text.
- **Feet-and-inches fields update after edits** (#95). Compound measurement pictures now recalculate with the right rounding, fractions and unit labels.

## 0.1.0-alpha.22

Two drawing fixes found on a Visio floor plan
([#98](https://github.com/MisterDiagram/MisterDiagram/issues/98),
[#99](https://github.com/MisterDiagram/MisterDiagram/issues/99)). Each fix is checked against
Visio 2021 on synthetic drawings.

- **Text stays readable inside flipped groups** (#98). Off-centre labels keep their position and follow the intended rotation without mirrored letters.
- **Holes stay open in filled shapes** (#99). Overlapping geometry sections now fill together, preserving holes in solid, patterned and gradient fills and their shadows.

## 0.1.0-alpha.21

Exports come out the size Visio's do
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)). Each fix is checked against
Visio 2021 on synthetic drawings.

- **SVG and PDF keep the drawing page size** (#87). Exports preserve physical page coordinates and page backgrounds, with one PDF page per foreground page. SVG remains transparent and retains off-page content.
- **Text-only PNG exports have tighter bounds** (#87). Occupied text controls the crop without an extra full line of space below labels or empty trailing lines.

## 0.1.0-alpha.20

Messy files that Visio saves now save too, and thin lines stay thin in PDF
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)). Each fix is checked against
Visio 2021 on synthetic drawings.

- **Drawings with stale connections can be saved**. Connections to missing or deleted shapes are removed with a warning, matching Visio. Valid connections, including those to the page sheet, are retained.
- **Drawings with duplicate shape IDs can be saved**. The first shape is kept and later duplicates are removed with a warning, matching what Visio opens and displays. Deleted inherited members remain preserved.
- **Thin outlines stay thin in PDF** (#87). Shape and connector pens follow Visio's PDF minimum and zero-weight rules independently of export scale. PNG and SVG output stay unchanged.

## 0.1.0-alpha.19

Four fixes from a tester's batch of 181 drawings
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)), each checked against Visio
2021 on synthetic drawings.

- **Empty lines keep their space in editable SVG** (#87). Labels retain their line positions after leading, consecutive or trailing blank paragraphs, including vertically aligned text.
- **Subscripts and superscripts use their drawn width** (#87). Smaller runs no longer look letter-spaced or wrap a label that fits on one line. Calibri and Arial sizes and offsets follow synthetic Visio measurements.
- **Legacy connector arrows follow Visio** (#87). Older theme formulas for arrows, arrow size, line weight and pattern keep their native defaults when a modern page theme is applied, so connectors no longer pick up the theme's arrowhead.
- **Thin outlines stay thin in editable SVG** (#87). SVG keeps the specified line weight for shapes, connectors, dashes and double lines instead of the raster minimum. Zero-weight lines keep their native SVG pen. PNG and PDF are unchanged.

## 0.1.0-alpha.18

Arrowheads at Visio's size, and the three rendering gaps of
[#54](https://github.com/MisterDiagram/MisterDiagram/issues/54), each checked against Visio 2021
on synthetic drawings.

- **Arrowheads keep their intended size on thin and thick lines** (#87). Marker sizes and line setbacks now follow synthetic Visio measurements across all seven sizes, including hairlines. Editable SVG also names the metric-compatible font used for layout, helping labels fit their backgrounds when the original font is absent.
- **Label backgrounds cover the line behind the text** (#54). Text background colors and transparency now appear in PNG, SVG and PDF, including labelled connectors.
- **Pictures can follow a custom crop outline** (#54). A local Geometry path now clips raster and EMF images in PNG, SVG and PDF, including paths hidden from the drawing.
- **Combining marks sit where they belong in PDF and SVG** (#54). Accents and vowel marks that Unicode stacks on a letter were shifted the wrong way in PDF and moved the whole run in editable SVG; both now match the PNG.

## 0.1.0-alpha.17

Three text fixes from a tester's drawings in the
[#87](https://github.com/MisterDiagram/MisterDiagram/issues/87) thread, each checked against
Visio 2021: labels that wrapped one word early, fonts Visio does not have, and themed text.

- **A label that just fits keeps one line** (from the #87 thread). The invisible space export
  adds at the end of each paragraph no longer pushes the last word onto a new line: Visio 2021's
  final build lets it hang past the margin, so a tester's short label stayed on one line in
  Visio and wrapped in ours. The generated text witnesses were re-taken with that build (16.0
  build 20527), which is now the reference; the first ones came from an earlier build that did
  wrap.
- **A font Visio does not have is drawn in Calibri, as Visio draws it** (from the #87
  thread). A drawing that names a font missing from Visio 2021 on stock Windows (Helvetica,
  Futura, Roboto and so on) now lays out and exports in Calibri, which is what Visio shows
  and what labels in such drawings were sized for; before, we drew a look-alike, often wider,
  so tight labels wrapped. Installed fonts keep their names. SVG exports name Calibri for
  these runs, as Visio's own SVG export does.
- **Themed text color and font follow the theme on every text run** (from the #87 thread).
  A label whose second line used its own `THEMEVAL()` color drew near-white instead of the
  theme's blue; every Character row now takes the theme color and the theme's text contrast,
  as row zero already did. A font cell stored as Themed now takes the theme's font (or, in a
  drawing with no theme, the font of the base style, Calibri in Visio's own templates) even when its formula
  names another font, which is what Visio draws; before, such labels drew in Arial and could
  wrap.

## 0.1.0-alpha.16

One layout fix, found while checking #102 against Visio's own export
([#110](https://github.com/MisterDiagram/MisterDiagram/issues/110)): bulleted text.

- **Bulleted text sits where Visio puts it**
  ([#110](https://github.com/MisterDiagram/MisterDiagram/issues/110)). The text after a bullet
  now starts at a tab stop, as in Visio: the bullet's TextPosAfterBullet when set, otherwise
  the hanging indent or the next default tab stop (0.5 in unless DefaultTabStop says
  otherwise). Before, it was drawn right against the bullet. Centred and right-aligned
  bulleted lines move as one unit, as Visio aligns them. Bullet style 2 is Word's "o", not a
  diamond, and styles 4 to 7 (❑, ❖, ➢, ✓) are drawn instead of missing-glyph boxes. Measured
  on 36 synthetic Visio 2021 cases: every text start within 0.01 in of Visio's, except
  an oversized BulletFontSize (200%), which is not modelled.

## 0.1.0-alpha.15

SVG text is text, from the tester's first batch of real company files
([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)). Still open from that
batch: SVG import ([#103](https://github.com/MisterDiagram/MisterDiagram/issues/103)).

- **SVG text is text** ([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)).
  SVG exports and previews write each text block as a `<text>` element with one `<tspan>`
  per line, the requested font family and size, colour and styles, so the file can be
  searched, selected and edited; before, every glyph was a `<path>`. Lines are placed where
  the PNG and PDF place them (rasterising the SVG matches the PNG within the existing
  ceilings on every test page). Right-to-left lines are anchored at their left edge with the
  paragraph direction carried by Unicode isolates, so renderers that ignore `direction`
  still order them correctly. CLI `convert` and `render` accept `--text-outlines`, and
  `file.export` and MCP `export` and `render` accept `text_outlines: true`, to keep the
  previous glyph paths byte for byte. PNG and PDF output is unchanged, and PDF text stays
  extractable. Not covered: Visio's `v:` extension data (for re-import into Visio), and
  three places where our layout and Visio's SVG export differ (listed in docs/gaps.md).

## 0.1.0-alpha.14

One layout fix from the tester's third report
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)): labels ending in a dash or
in trailing spaces. Still open from his lists: SVG text is exported as outlines
([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)) and SVG import
([#103](https://github.com/MisterDiagram/MisterDiagram/issues/103)).

- **A label ending in a dash or in trailing spaces stays on its line**
  ([#109](https://github.com/MisterDiagram/MisterDiagram/issues/109), from the #87 thread: an
  op-amp's "-" sat above its input wire). Export composes a no-break space at the end of each paragraph, as Visio's
  bitmap export does; Unicode line breaking allows a break before it after a dash or a space,
  so in a narrow block the space went to a second, empty line and a middle-aligned label rose
  half a line (a bottom-aligned one a full line). The break before that space no longer
  counts, and after trailing spaces it hangs past the margin with them. Centred and
  right-aligned lines are also placed without their trailing spaces, as Visio places them, in
  wide blocks too: a tester's signal labels with one trailing space moved 5 to 6 px (at 192 dpi)
  to within 1 px of Visio's export. Text measurement (TEXTWIDTH) is unchanged; no corpus
  summary line moved.

## 0.1.0-alpha.13

One layout fix from the tester's second batch of real company files
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)): soft line breaks. Still
open from his lists: SVG text is exported as outlines
([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)) and SVG import
([#103](https://github.com/MisterDiagram/MisterDiagram/issues/103)).

- **Soft line breaks (Shift+Enter) are honoured**
  ([#108](https://github.com/MisterDiagram/MisterDiagram/issues/108)). Visio stores them as the U+2028 line
  separator; the converter treated it as text, so a two-row label came out as one row and a
  missing-glyph box was drawn where the break was. It is now a line break inside the
  paragraph. Found by a tester on two drawings; the character is in 339 of the 7,778 Visio
  files on the corpus machine, Microsoft templates included, so the text-metric parity
  counts rose (cached 62,348 to 62,415 of 67,866; COM 54,510 to 54,548 of 58,180).

## 0.1.0-alpha.12

Two fixes from the first batch of real company files
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)): the symbol characters a
tester's drawing set in Segoe UI Symbol, and the two ShapeSheet functions behind the guide
warnings on another of his files. Still open from that batch: SVG text is exported as
outlines ([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)) and SVG import
([#103](https://github.com/MisterDiagram/MisterDiagram/issues/103)).

- **`INTERSECTX` and `INTERSECTY` evaluate.** The guide-alignment cells Visio writes for a
  shape snapped to a guide (`AlignCenter`, `AlignTop`, `AlignBottom`) use them; they reported
  `#NAME?` and took the saved value with a warning. They now return the point where the two
  lines meet, and parallel lines give `#DIV/0!`, which keeps the last value as in Visio.
- **Symbol characters draw.** Check marks, crosses, dingbats, geometric shapes and the other
  symbols that Windows documents set in Segoe UI Symbol rendered as the missing-glyph box,
  because that font is Microsoft's and system fonts are never scanned
  ([#106](https://github.com/MisterDiagram/MisterDiagram/issues/106)). Noto Sans Symbols 2
  (OFL 1.1, symbols only) is now bundled and draws such a character when the text face
  cannot; the line keeps the text face's metrics, so nothing else moves. Each binary grows
  by about 655 KiB.
- **A lone symbol with a trailing no-break space stays on one line.** When the pair was
  wider than its block and the line had no earlier break opportunity, the layout forced a
  break before the space, opened an empty extra line and recentred the text; Visio lets the
  space hang past the margin, and so does the layout now. Wrapping at an earlier opportunity
  is unchanged.

## 0.1.0-alpha.11

One authoring fix from the first batch of real company files
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)), with the rule taken from
Visio 2021 on five witnessed edits. Still open from that batch: symbol characters set in Segoe
UI Symbol draw as the missing-glyph box
([#106](https://github.com/MisterDiagram/MisterDiagram/issues/106)), SVG text is exported as
outlines ([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)), SVG import
([#103](https://github.com/MisterDiagram/MisterDiagram/issues/103)), and
`INTERSECTX`/`INTERSECTY` on guide-aligned shapes take the saved value with a warning.

- **An edit reroutes only the connectors with a reason to move**
  ([#104](https://github.com/MisterDiagram/MisterDiagram/issues/104)). Moving a label or
  any unrelated shape used to reroute every dynamic connector on the page, unglued ones
  included, and drop their line jumps. A connector now reroutes when its glue or endpoints
  change, when a placeable shape moves onto its route (ConFixedCode 0 only, as Visio does),
  or on an explicit request: `route.reroute`, a layout command, a page routing setting, or
  setting that connector's `ShapeRouteStyle`. On the five witnessed edits the changed sets
  equal Visio's exactly. Every other connector keeps its Shape XML byte for byte, bends and
  jumps included; line jumps are refreshed only where a rerouted connector changed a crossing.
- **Shape-local routing cells no longer reroute by themselves.** Changing `ShapePermeableX`,
  `ShapePermeableY` or `ShapePlowCode` on a shape takes effect on the next explicit reroute,
  consistent with the rule above. A group flagged ObjType 8 is not an obstacle; its placeable
  members are.
- Where a connector does reroute, its path is still this router's (28 of 29 geometry witnesses):
  all three connectors that rerouted on the witness drawings differ from Visio's path, two on
  the other side of the obstacle and one with its bend elsewhere.

## 0.1.0-alpha.10

Three render fixes from the first batch of real company files
([#87](https://github.com/MisterDiagram/MisterDiagram/issues/87)), each checked against Visio.
Still open from that batch: an edit reroutes every connector on its page
([#104](https://github.com/MisterDiagram/MisterDiagram/issues/104)), symbol characters set in
Segoe UI Symbol draw as the missing-glyph box
([#106](https://github.com/MisterDiagram/MisterDiagram/issues/106)), SVG text is exported as
outlines ([#102](https://github.com/MisterDiagram/MisterDiagram/issues/102)), and
`INTERSECTX`/`INTERSECTY` on guide-aligned shapes take the saved value with a warning.

- **Guides are no longer drawn.** A page with a guide (a view-only `Guide` shape with an
  infinite dotted line) failed `render` and `convert` outright with `scene path limit (dash
  expansion)`, because the line was expanded over a 20,000 in extent. Visio never prints or
  exports guides, so the scene skips them; an infinite line on an ordinary shape is now
  clipped to the page before its dashes are counted
  ([#107](https://github.com/MisterDiagram/MisterDiagram/issues/107)).
- **No line ends on closed paths.** A rectangle whose sheet carries `EndArrow` or
  `BeginArrow` drew an arrowhead at its corner. Visio draws line ends on open paths only
  ([#105](https://github.com/MisterDiagram/MisterDiagram/issues/105)).
- **Transparent SVG page.** `convert` and the MCP `export` tool wrote a page-sized white
  rectangle behind the drawing; Visio's own SVG export has none, so it is gone. PNG output
  keeps its white page ([#101](https://github.com/MisterDiagram/MisterDiagram/issues/101)).

## 0.1.0-alpha.9

Very large templates no longer report `#LIMIT!` just because dependency tracking is full
([#92](https://github.com/MisterDiagram/MisterDiagram/issues/92)).

- **Formula evaluation continues when the dependency graph fills.** The evaluator records at
  most 2 million dependency edges (and 256 MiB of cell names). Before, reaching that cap made
  every later cell report `#LIMIT!`: on Microsoft's social-distancing template `sheet` printed
  it for 336,253 cells, on the Floor plans template for 1,068,519, every cell from one shape
  onward. Now the graph is marked incomplete and evaluation goes on; both dumps come out with
  no `#LIMIT!` at all and every earlier row unchanged. After an edit under an incomplete graph
  the whole value cache is discarded rather than trusting a partial dependency record, and
  saving recomputes the caches it queries. Per-formula work and depth limits are unchanged, so
  a cell whose own formula hits a limit still reports `#LIMIT!`.
- **Measured, not asserted.** On Apple Silicon `sheet` on the two templates takes 20 and 25
  seconds and peaks at 1,358 and 1,381 MiB; `render --page 1` takes about 2 seconds; a
  1,949,602-cell synthetic dump peaks at 1,685 MiB. These are measured workloads, not a
  guarantee. Every corpus number, the 85 of 85 field renders and the hostile set's 27 exits are
  unchanged from alpha.8.

Known gaps: `sheet` still exits 1 after writing a complete dump when an embedded picture's
format cannot be determined, where render recovers with a warning
([#100](https://github.com/MisterDiagram/MisterDiagram/issues/100)). The feet-and-inches
picture family is still unimplemented (#95 stays open for it); `THEME()` with a colour argument
(#88), the Text Callout cycle (#91) and thin-line arrowheads (#93) remain open. The alpha.5
gaps still stand; locale-specific number and date pictures remain an en-US approximation.

## 0.1.0-alpha.8

Larger inherited drawings render, and evaluator construction failures explain the limit
([#97](https://github.com/MisterDiagram/MisterDiagram/issues/97)).

- **The evaluator admits up to 2 million effective cells and 2 million indexed cells.**
  A contributor-original drawing with 1,949,602 effective cells rendered successfully;
  its largest measured process peak was 1,525.19 MiB during `sheet`, below the 2,048 MiB
  default session ceiling. This is a measured workload, not a universal process-memory
  guarantee; evaluator work is separate from the session's retention budget.
- **A larger inheritance product still fails with a useful message.** Render, convert,
  export, sheet and MCP name the construction limit, attempted count, cap and stage,
  so the count shows how far the request exceeded the cap. Individual evaluated cells
  still report the ShapeSheet value `#LIMIT!` when their own evaluation hits a limit.

Known gaps: the feet-and-inches picture family is still unimplemented (#95 stays open for it);
`THEME()` with a colour argument (#88), the Text Callout cycle (#91), the `sheet` budget on very
large templates (#92) and thin-line arrowheads (#93) remain open. The alpha.5 gaps still stand;
locale-specific number and date pictures remain an en-US approximation.

## 0.1.0-alpha.7

Two more recoveries from the template catalogue, so a page draws what Visio drew instead of
stopping on a cell it cannot compute.

- **A shape whose position or size cannot be evaluated keeps the one saved in the file.**
  The transform cells (Width, Height, pins, angle, flips, 1-D endpoints and the text block's)
  now take the saved value when their formula errors, even where Visio itself recorded the
  error, because Visio draws the retained value in that case: the database-modelling masters'
  attribute rows (`Height=GUARD(REF())`) render instead of stopping the page
  ([#96](https://github.com/MisterDiagram/MisterDiagram/issues/96)).
- **A text field that cannot be formatted draws the text saved in the file.** Render, convert
  and export show what Visio last displayed, with a warning naming the field, instead of
  stopping the page; strict evaluation still reports the error. The feet-and-inches picture
  itself is still unimplemented
  ([#95](https://github.com/MisterDiagram/MisterDiagram/issues/95)).

Known gaps: the feet-and-inches picture family is still unimplemented (#95 stays open for it);
the construction budget on a 2,780-shape template ([#97](https://github.com/MisterDiagram/MisterDiagram/issues/97)),
`THEME()` with a colour argument (#88), the Text Callout cycle (#91), the `sheet` budget on very
large templates (#92) and thin-line arrowheads (#93) are as listed under alpha.6; the alpha.5
gaps still stand.

## 0.1.0-alpha.6

Four small fixes from the first week of tester files, each verified against the corpus and
the field gate.

- **CHAR() is implemented.** A Unicode code point becomes its character, so shape labels
  built with `CHAR(10)` line breaks evaluate instead of reporting `#NAME?`
  ([#89](https://github.com/MisterDiagram/MisterDiagram/issues/89)).
- **FORMAT and FORMATEX accept every language ID.** Files saved by a non-US Visio carry
  their LangID (2057 for en-GB) in every formatted field; those cells now format with the
  en-US picture rules instead of failing. Locale-specific number and date pictures remain an
  approximation listed in the gaps ([#90](https://github.com/MisterDiagram/MisterDiagram/issues/90)).
- **Corpus ceilings fall.** The errors-where-the-witness-has-a-number count drops from
  31,386 to 29,115 cached and from 1,095,070 to 1,094,960 COM; the pinned ceilings follow it down.
- **A file that is not a ZIP is named for what it is.** An HTML page saved as .vsdx, a legacy
  binary .vsd, an empty file or a PDF now says so, quoting the first bytes, instead of the ZIP
  reader's "Could not find EOCD"; render, convert, info and the MCP server print the same line
  ([#94](https://github.com/MisterDiagram/MisterDiagram/issues/94)).

Known gaps, new since alpha.5 and filed from Microsoft's template catalogue: a text field
whose picture is feet-and-inches (`<,FEET/INCH>0 u`) fails and a text-field error still stops
the render ([#95](https://github.com/MisterDiagram/MisterDiagram/issues/95)); a master
shape's Height saved as `GUARD(REF())` stops the page shape that inherits it
([#96](https://github.com/MisterDiagram/MisterDiagram/issues/96)); a 2,780-shape template
trips the evaluator's construction budget before any page draws
([#97](https://github.com/MisterDiagram/MisterDiagram/issues/97)); `THEME()` with a colour
argument ([#88](https://github.com/MisterDiagram/MisterDiagram/issues/88)), the Text Callout
cycle ([#91](https://github.com/MisterDiagram/MisterDiagram/issues/91)), the `sheet` command's
budget on very large templates ([#92](https://github.com/MisterDiagram/MisterDiagram/issues/92))
and arrowheads on thin lines drawn about half Visio's size
([#93](https://github.com/MisterDiagram/MisterDiagram/issues/93)). The alpha.5 gaps below
still stand; locale-specific number and date pictures are an en-US approximation.

## 0.1.0-alpha.5

More real-world drawings render, with useful errors when evaluation fails.

- **Imported diagrams survive duplicate shape identities and detached cells.**
  Seven formerly rejected packages now render every source page. A stopping
  evaluation error identifies its page, shape and cell, including dependencies
  in document, master, style and layer sheets
  ([#84](https://github.com/MisterDiagram/MisterDiagram/issues/84)).
- **One bad geometry row no longer stops the drawing.** Render, convert and
  export use saved geometry and connection values when available, or skip the
  affected row with a named warning. REF() reports the native reference error;
  named User cells resolve page-scale references. Currency amounts, imported
  numeric cell text, palette identities and sparse inspection columns are handled
  more accurately. Colour shading near black and white follows Visio more closely.
  Strict inspection keeps errors visible ([#85](https://github.com/MisterDiagram/MisterDiagram/issues/85)).
- **Unsupported embedded objects keep a visible representation.** Their cached
  picture or icon is drawn when available; otherwise a sized rectangle marks
  the object. A warning identifies the shape and object type. Primary media
  byte, pixel, allocation and operation limits still return errors
  ([#86](https://github.com/MisterDiagram/MisterDiagram/issues/86)).
- **Numerical evaluation failures have their own regression count.** Cached and
  Visio numeric witnesses that evaluate to errors are counted separately from
  text-metric differences, with ceilings that may only fall
  ([#81](https://github.com/MisterDiagram/MisterDiagram/issues/81)).

Known gaps: rendering succeeds on all 85 native-opened field files, but complete
appearance and cell parity remain open. Imported timeline date labels and two
caption colours differ; imported successful transform results can retain positions
that differ from formula recalculation. Stored ActiveX pictures differ from live controls;
3D rotation, fine equipment detail, repeated-master strict evaluation and some
master cells still differ. The theme sweep retains
2,550 unequal secondary backgrounds and dormant gradient angles. Container/list
formulas, text wrapping, larger-page routing, legacy formats, EMF+, compound line
patterns, shadows, PowerPoint export, large-drawing authoring speed and masters
with several top-level shapes remain limited. No third-party specimen is shipped.

## 0.1.0-alpha.4

Clearer themed fills, readable connector labels and working colour variants.

- **Themed gradients keep their actual colours.** Unused stop slots no longer
  wash the fill toward white. Colour transforms retain the precision Visio
  uses, including saturation above 100%
  ([#79](https://github.com/MisterDiagram/MisterDiagram/issues/79)).
- **Connector labels use connector text styles.** Labels that were white on
  white backgrounds are readable, and connector line colours and weights
  follow their own style entries
  ([#80](https://github.com/MisterDiagram/MisterDiagram/issues/80)).
- **Colour and style variants resolve without reference errors in the theme
  sweeps.** The 200-range colours retain their distinct behaviour in monotone
  variants, and theme font names survive installation-specific font IDs
  ([#82](https://github.com/MisterDiagram/MisterDiagram/issues/82)).

Known gaps: some themes still produce different secondary fill backgrounds
and dormant gradient angles. The strict theme sweep has 261,855 of 264,405
rows equal; the remaining 2,550 are visible failures. This is not complete
THEMEVAL parity. Existing limitations remain in container/list formulas,
text wrapping, larger-page routing, legacy formats, EMF+, compound line patterns,
shadows, PowerPoint export, large-drawing authoring speed and masters with several
top-level shapes.


## 0.1.0-alpha.3

Scaled stencil drops, complete dotted lines and reusable stencil folders.

- **Rack and other scaled masters land at the size Visio uses.** Dropping a 19-inch
  1:10 faceplate onto a normal 1:1 page produces a 1.9-inch shape. Drawing-scale
  types and the observed eightfold threshold control conversion; explicit width
  and height still win. Master discovery reports scale and the size on the current
  page before a drop ([#68](https://github.com/MisterDiagram/MisterDiagram/issues/68)).
- **Newly dropped shapes save without redundant inherited values.** Matching
  literals use the native inherited representation, while explicit units and
  destination-page layer membership remain intact. Scaled drops use the native
  numeric cache representation and ordinary line-master classification
  ([#68](https://github.com/MisterDiagram/MisterDiagram/issues/68)).
- **Dotted lines keep their marks in PNG, SVG and PDF.** Dots no longer disappear,
  and thin patterned strokes keep the correct spacing across export scales
  ([#70](https://github.com/MisterDiagram/MisterDiagram/issues/70)).
- **Open stencils by name from your own folders.** Set `MISTERDIAGRAM_STENCIL_PATH`
  or `--stencil-path`, then use `stencil.open` with a filename, optionally without
  `.vssx`. `stencil.available` and the MCP `stencil_available` tool list filenames,
  folders and sizes without opening files. `stencil.list` reports resolved paths
  ([#71](https://github.com/MisterDiagram/MisterDiagram/issues/71)).

These remove the scale-drop, missing-dot and missing-search-path limitations
listed for alpha.1. Masters containing several top-level shapes remain unsupported.
All 13 synthetic scale and dotted-line drawings now open and save in Visio
with zero strict representation differences. Two faint-dot differences in
Visio's own 96 dpi export are documented in
[docs/file-format-parity.md](docs/file-format-parity.md). Other previously listed
gaps remain, including container/list formulas, text wrapping, legacy formats,
EMF+, shadows and PowerPoint export.

## 0.1.0-alpha.2

The first fix from a tester report.

- **A file that uses Visio's container and list functions renders.** A BPMN diagram or
  cross-functional flowchart stopped the whole render with `shape 7 transform: #VALUE!`
  ([#78](https://github.com/MisterDiagram/MisterDiagram/issues/78)). Two changes. The
  "never wrap" text measure a container heading uses, `TEXTHEIGHT(TheText,65535)`, is now
  accepted. And when a cell cannot be computed (the container and list functions
  `CONTAINERSHEETREF`, `LISTORDER` and `LISTMEMBERCOUNT` are still missing), `render`,
  `convert` and the MCP `export` take the value Visio saved in the file and print a warning
  naming the cell, so an unedited file draws the way Visio last drew it. Cells you changed
  have no saved value and still report their error; `sheet` and the MCP inspection tools keep
  showing the error.

## 0.1.0-alpha.1

The first binaries. This is an alpha for testers: it is checked against Visio 2021 on drawings
our own scripts made, and real drawings are the next test. Install notes are in
[docs/install.md](docs/install.md). There is no GUI; MisterDiagram is a command-line tool and an
MCP server for AI agents.

Builds: macOS (one universal binary for Apple silicon and Intel), Windows x64 and arm64, Linux
x64 and arm64 (static, any distribution). The binaries are not signed; docs/install.md explains
the macOS and Windows warnings and how to check the download against SHA256SUMS. Each archive
carries THIRD-PARTY-LICENSES.txt, the licences of the Rust crates linked into the binary.

### What works

- **Open** .vsdx, .vssx and .vstx files and their macro-enabled variants (the VBA is dropped).
  All 1,181 stencils and templates that ship with Visio 2021 open with zero errors.
- **Read** every cell the way Visio evaluates it: `sheet` prints the evaluated ShapeSheet in the
  same columns as a Visio COM dump.
- **Render** pages and stencils to PNG, SVG and PDF.
- **Write** drawings that Visio 2021 opens without repair, and keep every cell of a file you open
  and save again (15.1 million cells across 1,413 test packages).
- **Author** drawings from commands: pages, layers, shapes, text, shape data, hyperlinks,
  formatting, stencils and master drops, connection points, glued connectors with orthogonal
  routing and line jumps, and tree, row and fan layouts. `run --batch FILE` rebuilds a drawing
  from a script. As in Visio, connectors route around placeable shapes: a shape a connector is
  glued to, or one whose ObjType cell is 1 (docs/install.md, "Connectors and obstacles").
- **Automate** through the MCP stdio server (`misterdiagram mcp`): sixteen tools for opening,
  building, inspecting, rendering and saving drawings.
- A built-in network stencil with eleven device masters, drawn as cards so connectors meet
  the outline on every side, and vendor stencils you already have.

### Known gaps in alpha.1

The scale-drop, missing-dot and stencil-search-path gaps below were addressed
in alpha.3; this list records the limitations of alpha.1.

- **Large drawings are slow to build.** Every command republishes the whole drawing, so a
  2,500-command drawing of about 380 shapes takes about 13 minutes
  ([#39](https://github.com/MisterDiagram/MisterDiagram/issues/39)).
- **Routing differs from Visio on larger pages.** Routes are valid and Visio keeps them when it
  saves the file again, and they match Visio's on 28 of 29 witness drawings. On larger pages
  Visio would often choose a different path between the same shapes. Parallel connectors get
  separate lanes, spaced by a rule that matches Visio exactly on rows and columns of boxes and
  approximates it elsewhere. docs/gaps.md has the measurements (the paragraph that begins
  "Connector lanes").
- **Vendor masters drawn at another scale land too big.** A 1:10 rack master dropped on a 1:1
  page comes out ten times its size
  ([#68](https://github.com/MisterDiagram/MisterDiagram/issues/68)).
- **Dotted lines** render with dots missing
  ([#70](https://github.com/MisterDiagram/MisterDiagram/issues/70)).
- **No stencil search path yet:** `stencil.open` needs the full path to a stencil file
  ([#71](https://github.com/MisterDiagram/MisterDiagram/issues/71)).
- **Text wrapping** is the weakest part of rendering; **EMF+ images** are not drawn; compound
  line patterns are approximate; 32-bit BMP transparency is ignored
  ([#40](https://github.com/MisterDiagram/MisterDiagram/issues/40)); some image crops, PDF
  glyph positions and text backgrounds differ
  ([#54](https://github.com/MisterDiagram/MisterDiagram/issues/54)).
- **No legacy formats.** Only the XML formats Visio 2013 and later write are read: .vsd, .vss,
  .vst and .vdx files are refused. Open old files in Visio and save them as .vsdx or .vssx
  first ([#19](https://github.com/MisterDiagram/MisterDiagram/issues/19),
  [#20](https://github.com/MisterDiagram/MisterDiagram/issues/20)).
- **Non-Latin text uses your system's fonts.** The binary embeds five Latin font families
  (metric-compatible with Calibri, Cambria, Arial, Times New Roman and Courier New). Japanese,
  Chinese, Korean, Arabic, Thai and other scripts render with whatever fonts the system has; a
  minimal Linux install may have none, and those characters then render as boxes.
- **Shadows** are not drawn ([#23](https://github.com/MisterDiagram/MisterDiagram/issues/23)).
- **No PowerPoint export yet.** It comes in a later release.

The full list is in [docs/gaps.md](docs/gaps.md).

### How to report

Open an [issue](https://github.com/MisterDiagram/MisterDiagram/issues) with the output of
`misterdiagram --version`, the command you ran and what you expected. Please do not attach
drawings that hold customer names, addresses or other private data: a small file that shows the
same problem, or a screenshot and a description, is enough.

### Privacy

MisterDiagram collects nothing and sends nothing: no telemetry, no update check, no network
connections. What was checked for this release: Cargo.lock holds no HTTP, TLS, socket or async
runtime crate (no hyper, reqwest, ureq, curl, tokio, mio, rustls, native-tls or openssl), and the
only socket code in the source is an unused loopback client in crates/mcp/src/backend.rs that
the command-line tool never constructs. The binary writes only the files you ask it to write;
besides your own files it reads the system's font folders, to find fonts a drawing names.
