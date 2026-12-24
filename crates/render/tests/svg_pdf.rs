#[path = "support/svg_fonts.rs"]
mod svg_fonts;
use kurbo::Shape as _;
use misterdiagram_render::{pdf, raster, scene, svg};

/// Compare SVG with its witnessed vector pens, not the deliberately different raster floor.
/// field/nominal-strokes-2026-10-30 records nominal positive pens and zero = 0.75 pt.
/// Production PNG stability is tested separately in nominal_strokes.rs.
/// PDF-specific pens are covered by pdf_strokes.rs.
/// https://learn.microsoft.com/en-us/office/client-developer/visio/lineweight-cell-line-format-section
fn svg_reference_scene(source: &scene::Scene, options: scene::Options) -> scene::Scene {
    use scene::{Op, Paint};
    let mut reference = source.clone();
    let crop_scale = source.canvas(options).unwrap().2.determinant().abs().sqrt() / (96. * options.scale);
    for op in &mut reference.ops {
        *op = match op.clone() {
            Op::HairlineMarker { svg_path, color, .. } => {
                if options.crop {
                    reference.bounds = reference.bounds.union(svg_path.bounding_box());
                }
                Op::Path { even_odd: false, path: svg_path, paint: Paint::Solid(color) }
            }
            Op::HairlineStroke { svg_path, mut stroke, svg_width, color, .. } => {
                if options.crop {
                    reference.bounds = reference.bounds.union(svg_path.bounding_box().inflate(svg_width / 2., svg_width / 2.));
                }
                if stroke.width > 0. {
                    let ratio = svg_width / stroke.width;
                    stroke.dash_offset *= ratio;
                    for dash in &mut stroke.dash_pattern {
                        *dash *= ratio;
                    }
                }
                stroke.width = svg_width * crop_scale;
                Op::Stroke { path: svg_path, stroke, color }
            }
            other => other,
        };
    }
    reference
}
#[test]
fn generated_svg_resvg_and_pdf_text() {
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let root = repo.join("corpus");
    if !root.exists() {
        eprintln!("skip: private corpus/ is absent");
        return;
    }
    let output = root.join("_state/svg-pdf");
    std::fs::create_dir_all(&output).unwrap();
    let mut failures = vec![];
    let mut count = 0usize;
    let mut worst = 0f64;
    for group in std::fs::read_dir(root.join("generated")).unwrap() {
        let group = group.unwrap().path();
        if !group.is_dir() {
            continue;
        }
        let dest = output.join(group.file_name().unwrap());
        std::fs::create_dir_all(&dest).unwrap();
        for file in std::fs::read_dir(&group).unwrap() {
            let file = file.unwrap().path();
            if !file.extension().is_some_and(|e| e == "vsdx") {
                continue;
            }
            let doc = misterdiagram_vsdx::read(&file).unwrap();
            let options = scene::Options::default();
            let scene = scene::page(&doc, scene::default_page_index(&doc).unwrap(), options).unwrap();
            let png = raster::render(&svg_reference_scene(&scene, options), options).unwrap();
            let page_options = scene::Options { page_canvas: true, ..options };
            let xml = svg::render(&scene, page_options).unwrap();
            let tree = resvg::usvg::Tree::from_str(&xml, &svg_fonts::options()).unwrap();
            let mut pixels = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
            // The SVG page is transparent like Visio's export; the raster paints a white page.
            pixels.fill(resvg::tiny_skia::Color::WHITE);
            // Compare the same drawing region as before, without adding blank page
            // pixels to the denominator. Undo only the page-to-crop transform.
            let mapping = scene.canvas(options).unwrap().2 * scene.page_canvas(page_options).unwrap().2.inverse();
            let [a, b, c, d, e, f] = mapping.as_coeffs();
            resvg::render(
                &tree,
                resvg::tiny_skia::Transform::from_row(a as f32, b as f32, c as f32, d as f32, e as f32, f as f32),
                &mut pixels.as_mut(),
            );
            let sum: u64 = png
                .pixels()
                .zip(pixels.pixels())
                .map(|(a, b)| {
                    let [r, g, blue, _] = a.0;
                    u64::from(r.abs_diff(b.red())) + u64::from(g.abs_diff(b.green())) + u64::from(blue.abs_diff(b.blue()))
                })
                .sum();
            let mad = sum as f64 / (f64::from(png.width()) * f64::from(png.height()) * 3.);
            worst = worst.max(mad);
            if mad > 2. {
                failures.push(format!("{} resvg MAD {mad}", file.display()));
            }
            let name = file.file_stem().unwrap().to_string_lossy();
            std::fs::write(dest.join(format!("{name}.svg")), xml).unwrap();
            std::fs::write(dest.join(format!("{name}.pdf")), pdf::render(&[scene], options).unwrap()).unwrap();
            count += 1;
        }
    }
    let script = r#"
import sys
from pathlib import Path
from pypdf import PdfReader
count = 0
text_count = 0
for file in Path(sys.argv[1]).glob('*/*.pdf'):
    reader = PdfReader(file)
    assert len(reader.pages) == 1, str(file)
    if file.parent.name == 'text':
        assert (reader.pages[0].extract_text() or '').strip(), str(file)
        text_count += 1
    count += 1
assert count == int(sys.argv[2]) and text_count == 16, (count, text_count)
print(f'pypdf: {count} one-page PDFs, {text_count} extractable text drawings')
"#;
    let result = std::process::Command::new(repo.join(".venv/bin/python"))
        .args(["-c", script])
        .arg(&output)
        .arg(count.to_string())
        .output()
        .expect("project .venv with pypdf is required when private corpus exists");
    println!("{}", String::from_utf8_lossy(&result.stdout));
    assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
    println!("resvg: {count} files, worst MAD={worst:.6}");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn svg_thin_closed_stroke_matches_the_raster_pen() {
    use kurbo::Shape as _;
    use misterdiagram_render::scene::{Op, Scene};
    let scene = Scene {
        fit_empty: false,
        pdf_strokes: Default::default(),
        links: Default::default(),
        warnings: vec![],
        ops: vec![Op::Stroke {
            path: kurbo::Rect::new(0.01, 0.16, 0.78, 0.17).to_path(1e-5),
            stroke: kurbo::Stroke::new(1. / 96.),
            color: misterdiagram_color::Rgba::BLACK,
        }],
        bounds: kurbo::Rect::new(0., 0., 0.8, 0.33),
        page_size: (8.5, 11.),
    };
    let options = scene::Options::default();
    let png = raster::render(&scene, options).unwrap();
    let xml = svg::render(&scene, options).unwrap();
    let tree = resvg::usvg::Tree::from_str(&xml, &svg_fonts::options()).unwrap();
    let mut pixels = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
    pixels.fill(resvg::tiny_skia::Color::WHITE);
    resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixels.as_mut());
    let error: u64 = png.pixels().zip(pixels.pixels()).map(|(a, b)| u64::from(a.0[0].abs_diff(b.red()))).sum();
    let mad = error as f64 / (f64::from(png.width()) * f64::from(png.height()));
    // 0.974 with full-precision path data; 1.090 since it is rounded to 0.001 px
    // (MisterDiagram#87): the edges sat on the 1/32 px grid and now sit 0.00025 px off it,
    // which flips tiny-skia's fixed sample rows along the 72 px edges. The traced outline,
    // which this test was written against, measures 0.960 here.
    assert!(mad < 1.2, "thin closed stroke backend MAD={mad}");
}

/// A pen with a butt end and a round end (an arrowhead on one end only) on a many-vertex
/// line, as a sampled NURBS connector is: the SVG writes one native stroke with round caps,
/// clipped square at the butt end, when that is shorter than the traced outline, which ran to
/// 160 KB for one curved connector (MisterDiagram#87, 2026-12-05). One element: nothing is
/// painted twice, so no seam and no darker edges. Native whenever kurbo's outline paints
/// nothing in the cut box: straight ends (either way round), the same translucent, a
/// sub-pixel tail at the round end, short segments at the butt end, a line that comes back
/// near its butt end, a miter spike clear of it. Outline: a curve at the butt end, a miter
/// spike through the box, an earlier stretch covering, grazing or just behind the box, a
/// square start cap reaching into it (either way up), two subpaths, a closed loop,
/// control arms near zero length at the round end, and dashes. The picture stays the raster
/// pen's; the clipped stroke differs from the same stroke with two round caps only by the
/// one cap the clip removes, and is nowhere darker than kurbo's outline.
/// https://learn.microsoft.com/en-us/office/client-developer/visio/linecap-cell-line-format-section
#[test]
fn svg_mixed_caps_use_a_native_stroke_when_shorter_and_match_the_raster_pen() {
    use misterdiagram_color::Rgba;
    use misterdiagram_render::scene::{Op, Scene};
    let wave = |path: &mut kurbo::BezPath, x0: f64, y: f64| {
        for i in 1..=200 {
            let t = f64::from(i) / 200.;
            path.line_to((x0 + 1.4 * t, y + 0.2 * (t * 9.).sin()));
        }
    };
    let y_end = 0.6 + 0.2 * 9f64.sin();
    // Straight half-inch lead and tail (48 px, three 12 pt pen widths) round a wave.
    let mut straight_ends = kurbo::BezPath::new();
    straight_ends.move_to((0.1, 0.6));
    straight_ends.line_to((0.6, 0.6));
    wave(&mut straight_ends, 0.6, 0.6);
    straight_ends.line_to((2.5, y_end));
    let mut bare = kurbo::BezPath::new();
    bare.move_to((0.3, 0.6));
    wave(&mut bare, 0.3, 0.6);
    let mut tail = straight_ends.clone();
    tail.line_to((2.5 + 0.4375 / 96., y_end));
    tail.line_to((2.5 + 0.5 / 96., y_end));
    // The first leg is a shallow wave (0.03 in, clear of the butt-end box), so the native form
    // stays the shorter one now that path data is rounded.
    let mut hook = kurbo::BezPath::new();
    hook.move_to((0.3, 0.6));
    for i in 1..100 {
        let t = f64::from(i) / 100.;
        hook.line_to((0.3 + 1.6 * t, 0.6 + 0.03 * (t * 6. * std::f64::consts::PI).sin()));
    }
    hook.line_to((1.9, 0.6));
    hook.line_to((1.9, 0.9));
    hook.line_to((0.6, 0.9));
    // Comes back to 2.4 pen widths (0.4 in) from its butt end on two sides: clear of the box,
    // so still native.
    // A zigzag lead-in at the round end, far from the butt end, keeps the native form the
    // shorter one now that path data is rounded (the bare four-segment outline is shorter).
    let mut return_past = kurbo::BezPath::new();
    return_past.move_to((1.0, 1.9));
    for i in 1..40 {
        return_past.line_to((1.0 + 0.05 * f64::from(i % 2), 1.9 - 0.9 * f64::from(i) / 40.));
    }
    return_past.line_to((1.0, 1.0));
    return_past.line_to((1.0, 0.2));
    return_past.line_to((0.1, 0.2));
    return_past.line_to((0.1, 0.6));
    return_past.line_to((0.6, 0.6));
    // Ends in a curve whose end tangent runs across its chord.
    let mut curved_end = kurbo::BezPath::new();
    curved_end.move_to((0.1, 0.6));
    curved_end.line_to((1.2, 0.6));
    curved_end.curve_to((1.8, 0.6), (2.5, 1.4), (2.5, 0.6));
    // A miter spike 3 pen widths off that points through the butt end (miter limit 20).
    let mut spike = kurbo::BezPath::new();
    spike.move_to((1.9, 2.1));
    spike.line_to((2.0, 1.1));
    spike.line_to((2.1, 2.1));
    spike.line_to((2.6, 2.1));
    spike.line_to((2.6, 0.0));
    spike.line_to((2.0, 0.0));
    spike.line_to((2.0, 0.6));
    // An earlier stretch runs across just past the butt end and covers the whole box.
    let mut covered = kurbo::BezPath::new();
    covered.move_to((2.0625, 1.2));
    covered.line_to((2.0625, 0.2));
    covered.line_to((1.0, 0.2));
    covered.line_to((1.0, 0.6));
    covered.line_to((2.0, 0.6));
    // An earlier stretch grazes one side of the box (centre 0.95 pen widths off the line).
    let mut grazing = kurbo::BezPath::new();
    grazing.move_to((1.5, 0.6 + 0.95 / 6.));
    grazing.line_to((2.5, 0.6 + 0.95 / 6.));
    grazing.line_to((2.5, 0.2));
    grazing.line_to((1.0, 0.2));
    grazing.line_to((1.0, 0.6));
    grazing.line_to((2.0, 0.6));
    // An earlier stretch crosses 0.3 pen widths behind the end, so its edge lies just past it.
    let mut crossing = kurbo::BezPath::new();
    crossing.move_to((1.95, 1.2));
    crossing.line_to((1.95, 0.1));
    crossing.line_to((1.0, 0.1));
    crossing.line_to((1.0, 0.6));
    crossing.line_to((2.0, 0.6));
    // A square start cap whose last side, drawn by kurbo's ClosePath, is the only edge in the
    // box (bevel joins; Codex pass 10's witness scaled to the 16 px pen).
    let mut square_near = kurbo::BezPath::new();
    for (i, (x, y)) in [(119., 76.), (95., 44.), (64., 45.), (30., 70.), (30., 100.), (100., 100.)].into_iter().enumerate() {
        let q = (x * 0.8 / 96. + 0.5, y * 0.8 / 96. + 0.5);
        if i == 0 {
            square_near.move_to(q);
        } else {
            square_near.line_to(q);
        }
    }
    let mut abutting = straight_ends.clone();
    abutting.move_to((2.5 + (8. + 0.0625) / 96., y_end));
    abutting.line_to((2.7, y_end));
    let mut closed = straight_ends.clone();
    closed.line_to((2.5, 1.4));
    closed.line_to((0.1, 1.4));
    closed.close_path();
    let mut tiny_end = straight_ends.clone();
    tiny_end.quad_to((2.5 + 10. / 72., y_end + 1e-9), (2.5 + 10. / 72., y_end));
    let scene_with = |line: &kurbo::BezPath, color: Rgba, dashes: &[f64], round_start: bool| {
        let mut stroke =
            kurbo::Stroke::new(12. / 72.).with_caps(kurbo::Cap::Round).with_join(kurbo::Join::Round).with_dashes(0., dashes.iter().copied());
        if round_start {
            stroke.end_cap = kurbo::Cap::Butt;
        } else {
            stroke.start_cap = kurbo::Cap::Butt;
        }
        Scene {
            fit_empty: false,
            pdf_strokes: Default::default(),
            links: Default::default(),
            warnings: vec![],
            ops: vec![Op::Stroke { path: line.clone(), stroke, color }],
            bounds: kurbo::Rect::new(0., 0., 2.9, 2.3),
            page_size: (8.5, 11.),
        }
    };
    let options = scene::Options::default();
    let black = Rgba::BLACK;
    let translucent = Rgba { a: 128, ..Rgba::BLACK };
    let both = [false, true];
    for (name, path, color, native, starts) in [
        ("straight ends", &straight_ends, black, true, &both[..]),
        ("translucent", &straight_ends, translucent, true, &both[..]),
        ("tail", &tail, black, true, &both[..1]),
        ("return past", &return_past, black, true, &both[1..]),
        ("bare", &bare, black, true, &both[..]),
        ("hook", &hook, black, true, &both[1..]),
        ("spike round", &spike, black, true, &both[1..]),
        ("covered", &covered, black, false, &both[1..]),
        ("grazing", &grazing, black, false, &both[1..]),
        ("square near", &square_near, black, false, &both[1..]),
        ("square near flipped", &square_near, black, false, &both[1..]),
        ("crossing", &crossing, black, false, &both[1..]),
        ("spike miter", &spike, black, false, &both[1..]),
        ("curved end", &curved_end, black, false, &both[1..]),
        ("abutting", &abutting, black, false, &both[..]),
        ("closed", &closed, black, false, &both[..]),
        ("tiny end", &tiny_end, black, false, &both[..1]),
    ] {
        for &round_start in starts {
            let mut scene = scene_with(path, color, &[], round_start);
            if let (true, Some(Op::Stroke { path, stroke, .. })) = (name.starts_with("square"), scene.ops.first_mut()) {
                stroke.start_cap = kurbo::Cap::Square;
                stroke.join = kurbo::Join::Bevel;
                if name.ends_with("flipped") {
                    *path = kurbo::Affine::new([1., 0., 0., -1., 0., 3.]) * &*path;
                }
            }
            if let (true, Some(Op::Stroke { stroke, .. })) = (name.starts_with("spike"), scene.ops.first_mut()) {
                stroke.miter_limit = 20.;
                if name == "spike miter" {
                    stroke.join = kurbo::Join::Miter;
                }
            }
            let xml = svg::render(&scene, options).unwrap();
            if native {
                assert_eq!(xml.matches("clip-path=\"url(#m").count(), 1, "{name}: one clipped native stroke: {xml}");
                assert_eq!(xml.matches("stroke-linecap=\"round\"").count(), 1, "{name}: round caps on the stroke: {xml}");
                assert_eq!(xml.matches("<path").count(), 2, "{name}: the clip and the stroke only: {xml}");
            } else {
                assert!(!xml.contains("stroke-linecap"), "{name}: keeps the outline (round start {round_start})");
            }
            let png = raster::render(&scene, options).unwrap();
            let tree = resvg::usvg::Tree::from_str(&xml, &svg_fonts::options()).unwrap();
            let mut pixels = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
            pixels.fill(resvg::tiny_skia::Color::WHITE);
            resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixels.as_mut());
            let diffs: Vec<u8> = png.pixels().zip(pixels.pixels()).map(|(a, b)| a.0[0].abs_diff(b.red())).collect();
            let mad = diffs.iter().map(|d| u64::from(*d)).sum::<u64>() as f64 / diffs.len() as f64;
            let strong = diffs.iter().filter(|d| **d > 64).count();
            assert!(mad < 1., "{name}: backend MAD={mad} (round start {round_start})");
            assert!(strong < 20, "{name}: {strong} pixels differ by more than a quarter (round start {round_start})");
            if native {
                // Against the same stroke with round caps at both ends (the writer's
                // established native form): the clip may only take paint away, about one cap's
                // worth (a 6 pt half disc is 101 px at 96 dpi), and must take some.
                let mut control = scene.clone();
                if let Some(Op::Stroke { stroke, .. }) = control.ops.first_mut() {
                    *stroke = stroke.clone().with_caps(kurbo::Cap::Round);
                }
                let control_xml = svg::render(&control, options).unwrap();
                let control_tree = resvg::usvg::Tree::from_str(&control_xml, &svg_fonts::options()).unwrap();
                let mut control_px = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
                control_px.fill(resvg::tiny_skia::Color::WHITE);
                resvg::render(&control_tree, resvg::tiny_skia::Transform::identity(), &mut control_px.as_mut());
                let darker = pixels.pixels().iter().zip(control_px.pixels()).filter(|(a, b)| u16::from(a.red()) + 8 < u16::from(b.red())).count();
                let lighter = pixels.pixels().iter().zip(control_px.pixels()).filter(|(a, b)| u16::from(a.red()) > u16::from(b.red()) + 8).count();
                assert_eq!(darker, 0, "{name}: the clipped stroke paints where the round-capped one does not (round start {round_start})");
                assert!((1..=160).contains(&lighter), "{name}: the clip took {lighter} px, not one cap (round start {round_start})");
                // Against kurbo's outline filled by the same renderer: no pixel more than a
                // quarter darker (a cap remnant) or lighter (the clip biting into paint).
                let mut fill = scene.clone();
                if let Some(Op::Stroke { path, stroke, color }) = scene.ops.first() {
                    let outline = kurbo::stroke(path.elements().iter().copied(), stroke, &kurbo::StrokeOpts::default(), 1e-6);
                    fill.ops = vec![Op::Path { even_odd: false, path: outline, paint: misterdiagram_render::scene::Paint::Solid(*color) }];
                }
                let fill_xml = svg::render(&fill, options).unwrap();
                let fill_tree = resvg::usvg::Tree::from_str(&fill_xml, &svg_fonts::options()).unwrap();
                let mut fill_px = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
                fill_px.fill(resvg::tiny_skia::Color::WHITE);
                resvg::render(&fill_tree, resvg::tiny_skia::Transform::identity(), &mut fill_px.as_mut());
                let remnant = pixels.pixels().iter().zip(fill_px.pixels()).filter(|(a, b)| u16::from(a.red()) + 64 < u16::from(b.red())).count();
                assert_eq!(remnant, 0, "{name}: {remnant} px darker than kurbo's outline (round start {round_start})");
                let bitten = pixels.pixels().iter().zip(fill_px.pixels()).filter(|(a, b)| u16::from(a.red()) > u16::from(b.red()) + 64).count();
                assert_eq!(bitten, 0, "{name}: {bitten} px lighter than kurbo's outline (round start {round_start})");
            }
        }
    }
    let dashed = svg::render(&scene_with(&straight_ends, black, &[6. / 72., 3. / 72.], false), options).unwrap();
    assert!(!dashed.contains("stroke-linecap"), "a dashed pen keeps the outline");
}

/// SVG path data carries each coordinate rounded to 0.001 canvas unit, a thousandth of a point
/// on the page canvas: full f64 digits were about half the bytes of a typical file
/// (MisterDiagram#87, 2026-12-09). Fills, clips and both stroke forms are rounded, `-0` prints
/// as `0`, and the picture still matches the raster pen. A mixed-cap stroke takes the clipped
/// native form only when the exact and the rounded path both qualify: an end arm of 1e-9 in
/// rounds to nothing but still keeps the outline.
#[test]
fn svg_path_data_rounds_coordinates_to_a_thousandth() {
    use misterdiagram_color::Rgba;
    use misterdiagram_render::scene::{Op, Paint, Scene};
    let s = 1. / 7.;
    let mut wave = kurbo::BezPath::new();
    wave.move_to((0.5 + s, 1.0));
    wave.line_to((1.0 + s, 1.0));
    for i in 1..=60 {
        let t = f64::from(i) / 60.;
        wave.line_to((1.0 + s + 1.4 * t, 1.0 + 0.2 * (t * 9.).sin()));
    }
    let y_end = 1.0 + 0.2 * 9f64.sin();
    wave.line_to((3.0, y_end));
    let mut tiny_end = wave.clone();
    tiny_end.quad_to((3.0 + 10. / 72., y_end + 1e-9), (3.0 + 10. / 72., y_end));
    let mixed = kurbo::Stroke::new(12. / 72.).with_caps(kurbo::Cap::Round).with_join(kurbo::Join::Round).with_start_cap(kurbo::Cap::Butt);
    let scene_of = |line: &kurbo::BezPath| Scene {
        fit_empty: false,
        pdf_strokes: Default::default(),
        links: Default::default(),
        warnings: vec![],
        ops: vec![
            Op::Clip { path: kurbo::Shape::to_path(&kurbo::Rect::new(-1e-6, 0.2, 3.6, 2.0), 1e-5), even_odd: false },
            Op::Path {
                even_odd: false,
                path: kurbo::Shape::to_path(&kurbo::Rect::new(s, s, 2. * s, 2. * s), 1e-5),
                paint: Paint::Solid(Rgba::BLACK),
            },
            Op::Stroke {
                path: kurbo::Shape::to_path(&kurbo::Rect::new(0.2 + s, 1.5, 3.2, 1.9), 1e-5),
                stroke: kurbo::Stroke::new(3. / 72.),
                color: Rgba::BLACK,
            },
            Op::Stroke { path: line.clone(), stroke: mixed.clone(), color: Rgba::BLACK },
            Op::Pop,
        ],
        bounds: kurbo::Rect::new(0., 0., 3.6, 2.1),
        page_size: (8.5, 11.),
    };
    let numbers = |xml: &str| -> Vec<String> {
        xml.split(" d=\"")
            .skip(1)
            .flat_map(|rest| {
                rest.split('"')
                    .next()
                    .unwrap_or_default()
                    .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
                    .filter(|t| !t.is_empty())
                    .map(str::to_string)
                    .collect::<Vec<_>>()
            })
            .collect()
    };
    let page = scene::Options { page_canvas: true, ..scene::Options::default() };
    for options in [scene::Options::default(), page, scene::Options { fit: true, ..page }] {
        let xml = svg::render(&scene_of(&wave), options).unwrap();
        let all = numbers(&xml);
        assert!(all.len() > 100, "path data found: {}", all.len());
        for n in &all {
            let decimals = n.split_once('.').map_or(0, |(_, f)| f.len());
            assert!(decimals <= 3 && n != "-0" && n.parse::<f64>().is_ok(), "path number {n} in {xml}");
        }
        assert_eq!(xml.matches("clip-path=\"url(#m").count(), 1, "the mixed-cap stroke stays native: {xml}");
        let tiny = svg::render(&scene_of(&tiny_end), options).unwrap();
        assert_eq!(tiny.matches("clip-path=\"url(#m").count(), 0, "a 1e-9 in end arm keeps the outline");
        if !options.page_canvas {
            let png = raster::render(&scene_of(&wave), options).unwrap();
            let tree = resvg::usvg::Tree::from_str(&xml, &svg_fonts::options()).unwrap();
            let mut pixels = resvg::tiny_skia::Pixmap::new(png.width(), png.height()).unwrap();
            pixels.fill(resvg::tiny_skia::Color::WHITE);
            resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixels.as_mut());
            let diffs: Vec<u8> = png.pixels().zip(pixels.pixels()).map(|(a, b)| a.0[0].abs_diff(b.red())).collect();
            let mad = diffs.iter().map(|d| u64::from(*d)).sum::<u64>() as f64 / diffs.len() as f64;
            assert!(mad < 1., "backend MAD={mad}");
        }
    }
    // The page canvas is in points: a 1/7 in square at 72 pt/in, y up from the 11 in page.
    let xml = svg::render(&scene_of(&wave), page).unwrap();
    assert!(xml.contains("d=\"M10.286,781.714 L20.571,781.714 L20.571,771.429 L10.286,771.429 Z\""), "{xml}");
    assert!(xml.contains("d=\"M0,777.6 "), "-0 prints as 0: {xml}");
}
