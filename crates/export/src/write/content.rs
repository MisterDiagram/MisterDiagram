//! Path serialization retargeted from storytold/deckcraft
//! crates/pptx/src/custgeom.rs, 90058395b78be26bb7ea7b4914a9f113c28d979d.
//! Copyright (c) 2026 ArtCraft Team and the DeckCraft contributors.
//! SPDX-License-Identifier: MIT OR Apache-2.0
use super::emu;
use kurbo::{Affine, BezPath, PathEl, Shape};
use misterdiagram_color::Rgba;
use misterdiagram_geom::GeometryPath;
use misterdiagram_opc::xml::{A, W};

pub(super) fn warn(warnings: &mut Vec<String>, message: &str) {
    if warnings.len() < 1000 && !warnings.iter().any(|s| s == message) {
        warnings.push(message.into());
    }
}
pub(super) fn path_shape(
    w: &mut W,
    id: &mut u32,
    path: &BezPath,
    color: Rgba,
    line: Option<f64>,
    limit: usize,
    click: Option<&super::shapes::Click>,
) -> Result<(), String> {
    if path.elements().is_empty() {
        return Ok(());
    }
    if *id > 200_000 || path.elements().len() > 1_000_000 {
        return Err("PPTX path limit".into());
    }
    // ECMA-376 Part 1, 20.1.10.35: ST_LineWidth is 0..20,116,800 EMU.
    let line = line.map(emu).transpose()?;
    if line.is_some_and(|width| !(0..=20_116_800).contains(&width)) {
        return Err("PPTX line width limit".into());
    }
    let estimate = path.elements().len().checked_mul(256).and_then(|n| n.checked_add(2048)).ok_or("PPTX XML limit")?;
    if w.s.len().checked_add(estimate).is_none_or(|n| n > limit) {
        return Err("PPTX slide XML limit".into());
    }
    let bounds = path.bounding_box();
    let (x, y) = (emu(bounds.x0)?, emu(bounds.y0)?);
    let (width, height) = (emu(bounds.width())?.max(1), emu(bounds.height())?.max(1));
    w.open0("p:sp");
    w.open0("p:nvSpPr");
    super::shapes::object(w, A::new().a("id", *id).a("name", format!("Evaluated path {id}")), click);
    *id = id.checked_add(1).ok_or("PPTX shape id limit")?;
    w.empty0("p:cNvSpPr");
    w.empty0("p:nvPr");
    w.close("p:nvSpPr");
    w.open0("p:spPr");
    w.open0("a:xfrm");
    w.empty("a:off", A::new().a("x", x).a("y", y));
    w.empty("a:ext", A::new().a("cx", width).a("cy", height));
    w.close("a:xfrm");
    w.open0("a:custGeom");
    for tag in ["a:avLst", "a:gdLst", "a:ahLst", "a:cxnLst"] {
        w.empty0(tag);
    }
    w.empty("a:rect", A::new().a("l", "l").a("t", "t").a("r", "r").a("b", "b"));
    w.open0("a:pathLst");
    w.open(
        "a:path",
        A::new().a("w", width).a("h", height).a("fill", if line.is_some() { "none" } else { "norm" }).a("stroke", u8::from(line.is_some())),
    );
    for element in path.elements() {
        let (tag, points): (&str, &[kurbo::Point]) = match element {
            PathEl::MoveTo(p) => ("a:moveTo", std::slice::from_ref(p)),
            PathEl::LineTo(p) => ("a:lnTo", std::slice::from_ref(p)),
            PathEl::QuadTo(a, b) => ("a:quadBezTo", &[*a, *b]),
            PathEl::CurveTo(a, b, c) => ("a:cubicBezTo", &[*a, *b, *c]),
            PathEl::ClosePath => {
                w.empty0("a:close");
                continue;
            }
        };
        w.open0(tag);
        for point in points {
            w.empty("a:pt", A::new().a("x", emu(point.x - bounds.x0)?).a("y", emu(point.y - bounds.y0)?));
        }
        w.close(tag);
    }
    w.close("a:path");
    w.close("a:pathLst");
    w.close("a:custGeom");
    if let Some(width) = line {
        w.empty0("a:noFill");
        w.open("a:ln", A::new().a("w", width));
        solid(w, color);
        w.close("a:ln");
    } else {
        solid(w, color);
        w.open0("a:ln");
        w.empty0("a:noFill");
        w.close("a:ln");
    }
    w.close("p:spPr");
    w.close("p:sp");
    Ok(())
}
fn solid(w: &mut W, color: Rgba) {
    w.open0("a:solidFill");
    w.open("a:srgbClr", A::new().a("val", color.hex()));
    w.val("a:alpha", u32::from(color.a) * 100_000 / 255);
    w.close("a:srgbClr");
    w.close("a:solidFill");
}

/// One DrawingML path per evaluated Geometry section, with independent flags.
/// https://learn.microsoft.com/en-us/office/client-developer/visio/geometry-section
pub(super) fn geometry(w: &mut W, sections: &[GeometryPath], view: Affine, bounds: kurbo::Rect) -> Result<(), String> {
    geometry_sites(w, sections, view, bounds, &[])
}
pub(super) fn geometry_sites(
    w: &mut W,
    sections: &[GeometryPath],
    view: Affine,
    bounds: kurbo::Rect,
    sites: &[misterdiagram_render::scene::ConnectionSite],
) -> Result<(), String> {
    let width = emu(bounds.width())?.max(1);
    let height = emu(bounds.height())?.max(1);
    w.open0("a:custGeom");
    w.empty0("a:avLst");
    super::connectors::sites(w, sites, view, bounds)?;
    w.empty("a:rect", A::new().a("l", "l").a("t", "t").a("r", "r").a("b", "b"));
    w.open0("a:pathLst");
    for section in sections.iter().filter(|s| !s.flags.no_show) {
        w.open(
            "a:path",
            A::new().a("w", width).a("h", height).a("fill", if section.filled() { "norm" } else { "none" }).a("stroke", u8::from(section.stroked())),
        );
        let mut previous = kurbo::Point::ORIGIN;
        for element in (view * &section.path).elements() {
            let (tag, points): (&str, Vec<kurbo::Point>) = match *element {
                PathEl::MoveTo(p) => ("a:moveTo", vec![p]),
                PathEl::LineTo(p) => ("a:lnTo", vec![p]),
                PathEl::QuadTo(a, b) => ("a:cubicBezTo", vec![previous + (a - previous) * (2. / 3.), b + (a - b) * (2. / 3.), b]),
                PathEl::CurveTo(a, b, c) => ("a:cubicBezTo", vec![a, b, c]),
                PathEl::ClosePath => {
                    w.empty0("a:close");
                    continue;
                }
            };
            w.open0(tag);
            for p in &points {
                w.empty("a:pt", A::new().a("x", emu(p.x - bounds.x0)?).a("y", emu(p.y - bounds.y0)?));
            }
            previous = points.last().copied().unwrap_or(previous);
            w.close(tag);
        }
        w.close("a:path");
    }
    w.close("a:pathLst");
    w.close("a:custGeom");
    Ok(())
}
