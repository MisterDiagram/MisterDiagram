//! A small SVG writer for the shared render scene; no external resources.
use crate::scene::{Op, Options, Paint, Scene, text_paths};
use base64::Engine as _;
use misterdiagram_geom::Affine;
use std::fmt::Write as _;
mod metatext;
mod text;
use text::text;
/// Attribute text, with characters XML 1.0 forbids left out.
fn attribute(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\u{fffe}' | '\u{ffff}' => {}
            c if c.is_control() => out.push(' '),
            c => out.push(c),
        }
    }
    out
}
const LIMIT: usize = 256 * 1024 * 1024;
/// Wrap what each linked shape paints in an anchor. Visio nests a member's anchor in its group's,
/// but SVG 2 forbids that and Chrome leaves the inner shape out, so the group's anchor is closed
/// around the member's. A member whose own link is left out does not take the group's. A shape with nothing painted inside gets an unpainted click area.
/// https://www.w3.org/TR/SVG2/linking.html#Links
struct Anchors<'a> {
    links: &'a [crate::links::Link],
    next: usize,
    /// Links whose shapes contain the current operation, innermost last.
    open: Vec<usize>,
    written: Option<usize>,
}
impl Anchors<'_> {
    fn write(&mut self, out: &mut String, link: Option<usize>) -> Result<(), String> {
        if self.written == link {
            return Ok(());
        }
        if self.written.is_some() {
            out.push_str("</a>");
        }
        self.written = link;
        let Some(link) = link.and_then(|i| self.links.get(i)) else { return Ok(()) };
        let crate::links::Target::Address(address) = &link.hyperlink.target else { return Ok(()) };
        write!(out, "<a xlink:href=\"{}\"", attribute(address)).map_err(|e| e.to_string())?;
        if !link.hyperlink.description.is_empty() {
            write!(out, " xlink:title=\"{}\"", attribute(&link.hyperlink.description)).map_err(|e| e.to_string())?;
        }
        out.push_str(if link.hyperlink.new_window { " target=\"_blank\">" } else { ">" });
        if out.len() > LIMIT {
            return Err("SVG output limit".into());
        }
        Ok(())
    }
    /// Close and open anchors before operation `at` is written.
    fn advance(&mut self, out: &mut String, at: usize, view: Affine) -> Result<(), String> {
        self.open.retain(|i| self.links.get(*i).is_some_and(|l| l.ops.end > at));
        while let Some(link) = self.links.get(self.next).filter(|l| l.ops.start <= at) {
            let index = self.next;
            self.next += 1;
            if link.hollow && matches!(link.hyperlink.target, crate::links::Target::Address(_)) {
                self.write(out, Some(index))?;
                let area = kurbo::Shape::to_path(&view.transform_rect_bbox(link.area), 1e-5);
                write!(out, "<path fill=\"none\" pointer-events=\"all\" d=\"{}\"/>", d(&area)).map_err(|e| e.to_string())?;
            }
            if link.ops.end > at {
                self.open.push(index);
            }
        }
        let address = |i: &usize| self.links.get(*i).is_some_and(|l| matches!(l.hyperlink.target, crate::links::Target::Address(_)));
        self.write(out, self.open.last().copied().filter(address))
    }
}
fn matrix(m: Affine) -> String {
    let [a, b, c, d, e, f] = m.as_coeffs();
    format!("matrix({a} {b} {c} {d} {e} {f})")
}
/// A canvas-space path with every coordinate rounded to 0.001 canvas unit (a thousandth of a
/// point on a page or fitted canvas). Full f64 digits were about half the bytes of a typical
/// file and no viewer resolves them (MisterDiagram#87, 2026-12-09). Negative zero prints as 0.
/// Rounding is idempotent, so a path rounded before analysis prints unchanged.
fn rounded(p: &kurbo::BezPath) -> kurbo::BezPath {
    // At 1e12 and above a thousandth is near the f64 step and a second rounding can move the
    // value again, so such coordinates (far past any canvas) are written as they are.
    let q = |v: f64| if v.abs() < 1e12 { (v * 1000.).round() / 1000. + 0. } else { v };
    let r = |pt: kurbo::Point| kurbo::Point::new(q(pt.x), q(pt.y));
    p.elements()
        .iter()
        .map(|el| match *el {
            kurbo::PathEl::MoveTo(a) => kurbo::PathEl::MoveTo(r(a)),
            kurbo::PathEl::LineTo(a) => kurbo::PathEl::LineTo(r(a)),
            kurbo::PathEl::QuadTo(a, b) => kurbo::PathEl::QuadTo(r(a), r(b)),
            kurbo::PathEl::CurveTo(a, b, c) => kurbo::PathEl::CurveTo(r(a), r(b), r(c)),
            kurbo::PathEl::ClosePath => kurbo::PathEl::ClosePath,
        })
        .collect()
}
/// SVG path data for a canvas-space path, rounded as [`rounded`] does.
pub(crate) fn d(p: &kurbo::BezPath) -> String {
    rounded(p).to_svg()
}
fn path(out: &mut String, p: &kurbo::BezPath, c: misterdiagram_color::Rgba) {
    fill_path(out, p, c, false);
}
fn fill_path(out: &mut String, p: &kurbo::BezPath, c: misterdiagram_color::Rgba, even_odd: bool) {
    let rule = if even_odd { r#" fill-rule="evenodd""# } else { "" };
    let _ = write!(out, "<path{rule} d=\"{}\" fill=\"#{:02x}{:02x}{:02x}\" fill-opacity=\"{}\"/>", d(p), c.r, c.g, c.b, f64::from(c.a) / 255.);
}
fn image(out: &mut String, pixels: &image::RgbaImage, m: Affine, nearest: bool) -> Result<(), String> {
    let bordered;
    let source = if nearest {
        pixels
    } else {
        bordered = crate::raster::transparent_border(pixels)?;
        &bordered
    };
    let mut bytes = std::io::Cursor::new(Vec::new());
    source.write_to(&mut bytes, image::ImageFormat::Png).map_err(|e| e.to_string())?;
    if !nearest {
        write!(
            out,
            "<g transform=\"{}\"><svg width=\"{}\" height=\"{}\" viewBox=\"2 2 {} {}\" overflow=\"hidden\">",
            matrix(m),
            pixels.width(),
            pixels.height(),
            pixels.width(),
            pixels.height()
        )
        .map_err(|e| e.to_string())?;
    }
    let data = base64::engine::general_purpose::STANDARD.encode(bytes.get_ref());
    write!(
        out,
        "<image image-rendering=\"{}\" width=\"{}\" height=\"{}\" transform=\"{}\" href=\"data:image/png;base64,{data}\"/>",
        if nearest { "optimizeSpeed" } else { "optimizeQuality" },
        source.width(),
        source.height(),
        matrix(if nearest { m } else { Affine::IDENTITY })
    )
    .map_err(|e| e.to_string())?;
    if !nearest {
        out.push_str("</svg></g>");
    }
    Ok(())
}
/// Write a stroke as a native SVG `<path stroke=...>` with one cap for both ends.
fn native_stroke(
    out: &mut String,
    p: &kurbo::BezPath,
    stroke: &kurbo::Stroke,
    color: misterdiagram_color::Rgba,
    dpi: f64,
    dash_scale: f64,
    extra: &str,
) -> Result<(), String> {
    let cap = match stroke.start_cap {
        kurbo::Cap::Butt => "butt",
        kurbo::Cap::Round => "round",
        kurbo::Cap::Square => "square",
    };
    let join = match stroke.join {
        kurbo::Join::Miter => "miter",
        kurbo::Join::Round => "round",
        kurbo::Join::Bevel => "bevel",
    };
    let dashes = stroke.dash_pattern.iter().map(|v| (v * dash_scale).to_string()).collect::<Vec<_>>().join(" ");
    write!(out,"<path{extra} d=\"{}\" fill=\"none\" stroke=\"#{:02x}{:02x}{:02x}\" stroke-opacity=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{}\" stroke-dasharray=\"{}\" stroke-dashoffset=\"{}\"/>",d(p),color.r,color.g,color.b,f64::from(color.a)/255.,stroke.width*dpi,stroke.miter_limit,if dashes.is_empty(){"none"}else{&dashes},stroke.dash_offset*dash_scale).map_err(|e|e.to_string())
}
/// A clip that turns a native stroke with a round or square cap at both ends into one with a
/// butt end where the pen has one: it removes a box just past the butt end (0.75 pen widths
/// out and to each side, so the whole cap is inside), and the end line is anti-aliased once,
/// by the clip. One element, so nothing is painted twice and no seam can form. Returns the
/// native cap and the clip path (even-odd: a rectangle round the line, minus the box). `None`
/// keeps the outline. Taken only when kurbo's own outline (`outline`, the true picture)
/// paints nothing in the box beyond 1/16 px past the end line, so the clip removes only the
/// cap: no edge of the outline enters the box and the box is not inside it. That covers a
/// line that comes back over its end, a miter spike and a join on a short last segment
/// alike. Also needed: one open subpath; a straight segment at the butt end, whose direction
/// is the end line for kurbo and the SVG renderer alike; and at the capped end no control arm
/// shorter than 0.001 unit but not zero, where kurbo turns a cap by thresholds of its own.
/// Dashes keep the outline (SVG caps every dash).
fn butt_clip(p: &kurbo::BezPath, outline: &kurbo::BezPath, stroke: &kurbo::Stroke, dpi: f64) -> Option<(kurbo::Cap, kurbo::BezPath)> {
    use kurbo::{Cap, PathEl, PathSeg, Point, Vec2};
    if !stroke.dash_pattern.is_empty() {
        return None;
    }
    let (cap, butt_start) = match (stroke.start_cap, stroke.end_cap) {
        (Cap::Butt, Cap::Round | Cap::Square) => (stroke.end_cap, true),
        (Cap::Round | Cap::Square, Cap::Butt) => (stroke.start_cap, false),
        _ => return None,
    };
    let width = stroke.width * dpi;
    if !width.is_finite() || width <= 0. {
        return None;
    }
    let fine = |vs: &[Vec2]| vs.iter().all(|v| v.hypot2() == 0. || v.hypot2() >= 1e-6);
    // Drawn segments of the one open subpath, skipped as kurbo's stroker skips them.
    let mut segs: Vec<PathSeg> = Vec::new();
    let mut p0: Option<Point> = None;
    for el in p.elements() {
        let at = match (*el, p0) {
            (PathEl::MoveTo(q), None) => {
                p0 = Some(q);
                continue;
            }
            (PathEl::LineTo(_) | PathEl::QuadTo(..) | PathEl::CurveTo(..), Some(at)) => at,
            _ => return None,
        };
        let seg = match *el {
            PathEl::LineTo(q) => (q != at).then_some(PathSeg::Line(kurbo::Line::new(at, q))),
            PathEl::QuadTo(a, q) => (a != at || q != at).then_some(PathSeg::Quad(kurbo::QuadBez::new(at, a, q))),
            PathEl::CurveTo(a, b, q) => (a != at || b != at || q != at).then_some(PathSeg::Cubic(kurbo::CubicBez::new(at, a, b, q))),
            _ => None,
        };
        segs.extend(seg);
        p0 = el.end_point();
    }
    let (butt_seg, drawn_seg) = if butt_start { (segs.first()?, segs.last()?) } else { (segs.last()?, segs.first()?) };
    let arms: Vec<Vec2> = match *drawn_seg {
        PathSeg::Line(l) => vec![l.p1 - l.p0],
        PathSeg::Quad(q) => vec![q.p1 - q.p0, q.p2 - q.p1, q.p2 - q.p0],
        PathSeg::Cubic(c) => vec![c.p1 - c.p0, c.p2 - c.p0, c.p3 - c.p2, c.p3 - c.p1, c.p3 - c.p0],
    };
    if !fine(&arms) {
        return None;
    }
    let PathSeg::Line(line) = *butt_seg else {
        return None;
    };
    let (end, inner) = if butt_start { (line.p0, line.p1) } else { (line.p1, line.p0) };
    let out = (end - inner) / end.distance(inner);
    let across = Vec2::new(-out.y, out.x);
    let reach = 0.75 * width;
    // The box in its own frame: a along `out` from the end line, b across.
    let frame = |q: Point| ((q - end).dot(out), (q - end).dot(across));
    let (a0, a1, b0, b1) = (1. / 16., reach, -reach, reach);
    // Liang-Barsky: does the edge from `q0` to `q1` meet the box?
    let meets = |q0: Point, q1: Point| {
        let ((x0, y0), (x1, y1)) = (frame(q0), frame(q1));
        let (dx, dy) = (x1 - x0, y1 - y0);
        let (mut t0, mut t1) = (0f64, 1f64);
        [(-dx, x0 - a0), (dx, a1 - x0), (-dy, y0 - b0), (dy, b1 - y0)].iter().all(|&(pp, qq)| {
            if pp == 0. {
                return qq >= 0.;
            }
            let r = qq / pp;
            if pp < 0. {
                t0 = t0.max(r);
            } else {
                t1 = t1.min(r);
            }
            t0 <= t1
        })
    };
    // Every edge, the closing ones included: kurbo draws a square cap's last side with one.
    let mut enters = false;
    let (mut start, mut last) = (Point::ZERO, Point::ZERO);
    kurbo::flatten(outline.elements().iter().copied(), 1e-2, |el| match el {
        PathEl::MoveTo(q) => (start, last) = (q, q),
        PathEl::LineTo(q) => {
            enters |= meets(last, q);
            last = q;
        }
        PathEl::ClosePath => {
            enters |= meets(last, start);
            last = start;
        }
        _ => {}
    });
    let centre = end + out * (0.5 * (a0 + a1));
    if enters || kurbo::Shape::winding(outline, centre) != 0 {
        return None;
    }
    // Round everything the stroke can paint: miter joins reach miter_limit half widths out.
    let pad = width * stroke.miter_limit.max(1.) + 2.;
    if !pad.is_finite() {
        return None;
    }
    let mut clip = kurbo::Shape::to_path(&kurbo::Shape::bounding_box(p).inflate(pad, pad), 1e-3);
    clip.move_to(end + across * reach);
    clip.line_to(end + across * reach + out * reach);
    clip.line_to(end - across * reach + out * reach);
    clip.line_to(end - across * reach);
    clip.close_path();
    Some((cap, clip))
}
pub fn render(scene: &Scene, options: Options) -> Result<String, String> {
    let (w, h, view) = if options.fit {
        let (w, h, view) = scene.fit_canvas(options)?;
        let factor = 72. / (96. * options.scale);
        (w * factor, h * factor, Affine::scale(factor) * view)
    } else if options.page_canvas && !options.fit {
        let (w, h, view) = scene.page_canvas(options)?;
        let factor = 72. / (96. * options.scale);
        (w * factor, h * factor, Affine::scale(factor) * view)
    } else {
        let (w, h, view) = scene.svg_canvas(options)?;
        (f64::from(w), f64::from(h), view)
    };
    let dpi = if options.page_canvas || options.fit { 72. } else { 96. * options.scale };
    let pattern_view = if options.fit {
        scene.fit_canvas(options)?.2
    } else if options.page_canvas {
        scene.svg_canvas(options)?.2
    } else {
        view
    };
    // No background element: Visio's SVG export leaves the page transparent
    // (private corpus field/vahegan-2026-10-26 x2.svg, MisterDiagram#101).
    let mut out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\">");
    if options.fit {
        out = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}in\" height=\"{}in\" viewBox=\"0 0 {w} {h}\">", w / 72., h / 72.);
    } else if options.page_canvas {
        // Native SVG retains off-page operations and exposes them when embedded.
        out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}in\" height=\"{}in\" viewBox=\"0 0 {w} {h}\" overflow=\"visible\">",
            scene.page_size.0, scene.page_size.1
        );
    }
    if scene.links.items.iter().any(|l| matches!(l.hyperlink.target, crate::links::Target::Address(_))) {
        out = out.replacen("<svg ", "<svg xmlns:xlink=\"http://www.w3.org/1999/xlink\" ", 1);
    }
    let mut anchors = Anchors { links: &scene.links.items, next: 0, open: Vec::new(), written: None };
    let mut legacy_index = 0usize;
    let mut skip = 0usize;
    let mut record_index = 0usize;
    for (at, op) in scene.ops.iter().enumerate() {
        anchors.advance(&mut out, at, view)?;
        if let Op::MetaText(record) = op {
            if !options.text_outlines && !record.outlines_only {
                metatext::write(&mut out, record, view, record_index, options.font_names)?;
                skip = record.outline_ops;
            }
            record_index = record_index.saturating_add(1);
            continue;
        }
        let i = legacy_index;
        legacy_index = legacy_index.saturating_add(1);
        if skip > 0 {
            skip -= 1;
            continue;
        }
        match op {
            Op::Bounds(_) | Op::MetaText(_) => {}
            Op::TextBackground { rect, transform, color } => {
                write!(out, "<rect data-text-background=\"true\" x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" transform=\"{}\" fill=\"#{:02x}{:02x}{:02x}\" fill-opacity=\"{}\"/>",
                    rect.x0, rect.y0, rect.width(), rect.height(), matrix(view * *transform),
                    color.r, color.g, color.b, f64::from(color.a) / 255.).map_err(|e| e.to_string())?;
            }
            Op::Clip { path: p, even_odd } => {
                write!(
                    out,
                    "<defs><clipPath id=\"c{i}\"><path clip-rule=\"{}\" d=\"{}\"/></clipPath></defs><g clip-path=\"url(#c{i})\">",
                    if *even_odd { "evenodd" } else { "nonzero" },
                    d(&(view * p))
                )
                .map_err(|e| e.to_string())?;
            }
            Op::Pop => out.push_str("</g>"),
            Op::Path { even_odd, path: p, paint } => match paint {
                Paint::Solid(c) => fill_path(&mut out, &(view * p), *c, *even_odd),
                _ => {
                    let (pixels, m) = crate::raster::pattern(paint, pattern_view, p)?;
                    write!(
                        out,
                        "<defs><clipPath id=\"p{i}\"><path clip-rule=\"{}\" d=\"{}\"/></clipPath></defs><g clip-path=\"url(#p{i})\">",
                        if *even_odd { "evenodd" } else { "nonzero" },
                        d(&(view * p))
                    )
                    .map_err(|e| e.to_string())?;
                    let m = if options.page_canvas || options.fit { view * pattern_view.inverse() * m } else { m };
                    image(&mut out, &pixels, m, true)?;
                    out.push_str("</g>");
                }
            },
            Op::HairlineMarker { svg_path, color, .. } => path(&mut out, &(view * svg_path), *color),
            Op::Stroke { path: p, stroke, color } | Op::HairlineStroke { svg_path: p, stroke, color, .. } => {
                let mut stroke = stroke.clone();
                if let Op::HairlineStroke { svg_width, .. } = op {
                    stroke = crate::scene::vector_stroke(&stroke, *svg_width)?;
                }
                // Native SVG strokes avoid overlapping offset contours on narrow closed paths.
                // Keep distinct marker-side caps through the shared outline fallback.
                // https://learn.microsoft.com/en-us/office/client-developer/visio/lineweight-cell-line-format-section
                let dash_scale = view.determinant().abs().sqrt();
                if stroke.start_cap != stroke.end_cap {
                    let traced = crate::scene::stroke_path(p, &stroke, view, dpi);
                    let mut outline = String::new();
                    path(&mut outline, &traced, *color);
                    // Caps that differ: one native stroke with the other cap at both ends, clipped
                    // square at the butt end, covers what the outline covers. Keep whichever is
                    // shorter: the outline of a curved or many-vertex line can run to hundreds
                    // of KB (MisterDiagram#87, 2026-12-05).
                    // Native only when the exact path and the rounded one both qualify: the
                    // exact path keeps every refusal (a near-zero arm rounds to none), and the
                    // clip comes from the rounded path, the geometry the viewer strokes.
                    let exact = view * p;
                    let vp = rounded(&exact);
                    let mut native = String::new();
                    if let Some((cap, clip)) = butt_clip(&exact, &traced, &stroke, dpi).and_then(|_| butt_clip(&vp, &traced, &stroke, dpi)) {
                        write!(native, "<defs><clipPath id=\"m{i}\"><path clip-rule=\"evenodd\" d=\"{}\"/></clipPath></defs>", d(&clip))
                            .map_err(|e| e.to_string())?;
                        let capped = stroke.clone().with_caps(cap);
                        native_stroke(&mut native, &vp, &capped, *color, dpi, dash_scale, &format!(" clip-path=\"url(#m{i})\""))?;
                    }
                    out.push_str(if !native.is_empty() && native.len() < outline.len() { &native } else { &outline });
                } else {
                    native_stroke(&mut out, &(view * p), &stroke, *color, dpi, dash_scale, "")?;
                }
            }
            Op::Image { pixels, transform } | Op::RasterImage { pixels, transform } => image(&mut out, pixels, view * *transform, false)?,
            Op::Text { layout, transform, .. } => {
                if options.text_outlines {
                    for (p, c) in text_paths(layout, view * *transform) {
                        path(&mut out, &p, c)
                    }
                } else {
                    for deco in layout.decos.iter().filter(|d| d.behind) {
                        path(&mut out, &(view * *transform * kurbo::Shape::to_path(&deco.rect, 1e-5)), deco.color);
                    }
                    text(&mut out, layout, view * *transform, options.font_names)?;
                }
            }
        }
        if out.len() > LIMIT {
            return Err("SVG output limit".into());
        }
    }
    anchors.advance(&mut out, scene.ops.len(), view)?;
    anchors.write(&mut out, None)?;
    out.push_str("</svg>");
    if out.len() > LIMIT { Err("SVG output limit".into()) } else { Ok(out) }
}

/// Format-specific diagnostics do not enter the shared scene warning census.
pub fn warnings(scene: &Scene, options: Options) -> Vec<String> {
    let mut out = crate::links::warnings([&scene.links], "SVG", &[]);
    if options.text_outlines {
        return out;
    }
    let mut counts = std::collections::BTreeMap::<(u32, u32), usize>::new();
    for op in &scene.ops {
        if let Op::MetaText(record) = op
            && record.outlines_only
            && let Some(shape) = record.shape
        {
            if let Some(count) = counts.get_mut(&shape) {
                *count = count.saturating_add(1);
            } else if counts.len() < 1000 {
                counts.insert(shape, 1);
            }
        }
    }
    out.extend(
        counts
            .into_iter()
            .map(|((_, shape), count)| format!("shape {shape}: {count} metafile text records kept as outlines (symbol font or glyph indexes)")),
    );
    out
}

#[cfg(test)]
mod tests {
    /// Rounding is idempotent up to and past the 1e12 cut-off, including the value a reviewer
    /// found moving on a second pass, and keeps NaN and infinities as they are.
    #[test]
    fn rounding_is_idempotent() {
        for v in [0.1 + 0.2, -0.0004, 191.22384110440083, 999_999_999_999.999_4, 1e12, -4_475_245_562_052.979_5, 1e300, f64::INFINITY] {
            let mut p = kurbo::BezPath::new();
            p.move_to((v, -v));
            let once = super::rounded(&p);
            assert_eq!(super::rounded(&once).to_svg(), once.to_svg(), "{v}");
        }
        let mut p = kurbo::BezPath::new();
        p.move_to((f64::NAN, -0.0004));
        assert_eq!(super::d(&p), "MNaN,0");
    }
}
