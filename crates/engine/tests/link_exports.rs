//! Shape hyperlinks in SVG, PDF and PowerPoint exports, on contributor-original drawings.
//! The chosen row, address forms and click areas were observed in Visio 2021's own exports.
use misterdiagram_engine::Session;
use misterdiagram_render::{links::Target, pdf, scene, svg};
use serde_json::{Value, json};
use std::{io::Read, path::PathBuf};

const BEFORE_LINKS: usize = 11_776;

fn run(s: &mut Session, command: &str, params: Value) -> Value {
    s.execute(command, &params).unwrap_or_else(|e| panic!("{command} {params}: {e}"))
}
fn rect(s: &mut Session, page: u32, x: f64, y: f64) -> u64 {
    run(s, "shape.draw.rect", json!({"page":page,"x":x,"y":y,"width":2,"height":1}))["id"].as_u64().unwrap()
}
fn link(s: &mut Session, page: u32, id: u64, params: Value) {
    let mut p = json!({"page":page,"id":id,"name":"Link"});
    p.as_object_mut().unwrap().extend(params.as_object().unwrap().clone());
    run(s, "shape.hyperlink", p);
}
fn export(s: &mut Session, name: &str, page: Option<u32>) -> (Vec<u8>, Vec<String>) {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/link-exports").join(std::process::id().to_string());
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(name);
    let mut p = json!({"path":path});
    if let Some(page) = page {
        p["page"] = json!(page);
    }
    let result = run(s, "file.export", p);
    let warnings = result["warnings"].as_array().unwrap().iter().map(|w| w.as_str().unwrap().to_owned()).collect();
    (std::fs::read(path).unwrap(), warnings)
}
fn part(package: &[u8], name: &str) -> String {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(package)).unwrap();
    let mut text = String::new();
    zip.by_name(name).unwrap().read_to_string(&mut text).unwrap();
    text
}
fn anchors(svg: &str) -> Vec<&str> {
    svg.split("<a xlink:href=\"").skip(1).map(|s| s.split('"').next().unwrap()).collect()
}
fn annotations(pdf: &[u8]) -> Vec<String> {
    String::from_utf8_lossy(pdf).split("/Subtype/Link").skip(1).map(|s| s.split("/F 4").next().unwrap().to_owned()).collect()
}
/// Page index each internal PDF link jumps to, in annotation order.
fn destinations(pdf: &[u8]) -> Vec<usize> {
    let text = String::from_utf8_lossy(pdf);
    let after = |from: &str, start: &str| from.split(start).nth(1).unwrap().trim_start_matches('[').split_whitespace().next().unwrap().to_owned();
    let kids: Vec<String> = text.split("/Kids[").nth(1).unwrap().split(']').next().unwrap().split(" 0 R").map(|k| k.trim().to_owned()).collect();
    let dests = annotations(pdf).into_iter().filter(|a| a.contains("/Dest")).map(|a| after(&a, "/Dest "));
    dests.map(|d| kids.iter().position(|k| *k == after(&text, &format!("\n{d} 0 obj\n"))).unwrap()).collect()
}
/// Target of the click action on each named slide object that has one.
fn clicks(pptx: &[u8]) -> Vec<(String, String)> {
    let (slide, rels) = (part(pptx, "ppt/slides/slide1.xml"), part(pptx, "ppt/slides/_rels/slide1.xml.rels"));
    let value = |text: &str, name: &str| text.split(&format!("{name}=\"")).nth(1).unwrap().split('"').next().unwrap().to_owned();
    let objects = slide.split("<p:cNvPr ").skip(1).filter_map(|o| Some((value(o, "name"), o.split_once("</p:cNvPr>")?.0)));
    objects
        .filter(|(_, o)| o.contains("<a:hlinkClick ") && !o.contains("<p:nvPr"))
        .map(|(name, o)| (name, value(rels.split(&format!("Id=\"{}\"", value(o, "r:id"))).nth(1).unwrap(), "Target")))
        .collect()
}
fn click(pptx: &[u8], name: &str) -> Option<String> {
    clicks(pptx).into_iter().find(|(n, _)| n == name).map(|(_, t)| t)
}
#[test]
fn web_mail_file_and_page_links_reach_each_format() {
    let mut s = Session::new();
    run(&mut s, "page.add", json!({"name":"Second page"}));
    for (i, params) in [
        json!({"address":"https://example.com/a?x=1&y=2","sub_address":"frag","description":"A \"quoted\" <tip>"}),
        json!({"address":"mailto:someone@example.com"}),
        json!({"address":"docs\\my other.vsdx","sub_address":"Page-1"}),
        json!({"sub_address":"second page"}),
        json!({"sub_address":"Second page/Sheet.1"}),
    ]
    .into_iter()
    .enumerate()
    {
        let id = rect(&mut s, 1, 1., 1. + 1.5 * i as f64);
        link(&mut s, 1, id, params);
    }
    let (svg, warnings) = export(&mut s, "all.svg", Some(1));
    let svg = String::from_utf8(svg).unwrap();
    let addresses = ["https://example.com/a?x=1&amp;y=2#frag", "mailto:someone@example.com", "docs/my%20other.vsdx#Page-1"];
    assert_eq!(anchors(&svg), addresses);
    assert_eq!(svg.matches("</a>").count(), 3);
    assert!(svg.contains("xlink:title=\"A &quot;quoted&quot; &lt;tip&gt;\""));
    assert_eq!(warnings.iter().filter(|w| w.contains("cannot link to another")).count(), 2, "{warnings:?}");

    let (pdf, warnings) = export(&mut s, "all.pdf", None);
    let found = annotations(&pdf);
    assert_eq!(found.len(), 5, "{found:?}");
    assert!(found[0].contains("/URI(https://example.com/a?x=1&y=2#frag)") && found[0].contains("/Rect[72 72 216 144]"), "{}", found[0]);
    assert_eq!(destinations(&pdf), [1, 1]);
    assert!(found[1].contains("/URI(mailto:someone@example.com)") && found[2].contains("/URI(docs/my%20other.vsdx#Page-1)"));
    assert!(warnings.is_empty(), "{warnings:?}");

    let (pptx, warnings) = export(&mut s, "all.pptx", None);
    let rels = part(&pptx, "ppt/slides/_rels/slide1.xml.rels");
    assert_eq!(click(&pptx, "Shape 4").as_deref(), Some("slide2.xml"));
    for address in addresses {
        assert!(rels.contains(&format!("Target=\"{address}\" TargetMode=\"External\"")), "{address}: {rels}");
    }
    let slide = part(&pptx, "ppt/slides/slide1.xml");
    assert_eq!(slide.matches("action=\"ppaction://hlinksldjump\"").count(), 2);
    assert!(rels.contains("relationships/slide\" Target=\"slide2.xml\""));
    assert!(!warnings.iter().any(|w| w.contains("hyperlink")), "{warnings:?}");

    // A page exported alone has nowhere to jump to.
    for name in ["one.pdf", "one.pptx"] {
        let (_, warnings) = export(&mut s, name, Some(1));
        assert_eq!(warnings.iter().filter(|w| w.contains("not in this export")).count(), 2, "{name}: {warnings:?}");
    }
}
#[test]
fn scripts_and_broken_addresses_are_left_out_with_a_warning() {
    let mut s = Session::new();
    for address in ["javascript:alert(1)", " JavaScript:alert(1)", "data:text/html,x", "https://exa mple.com/", "http://[bad]/"] {
        let id = rect(&mut s, 1, 1., 1.);
        link(&mut s, 1, id, json!({"address":address}));
    }
    let id = rect(&mut s, 1, 1., 1.);
    link(&mut s, 1, id, json!({"sub_address":"No such page"}));
    for name in ["bad.svg", "bad.pdf", "bad.pptx"] {
        let (bytes, warnings) = export(&mut s, name, None);
        for id in 1..=6 {
            assert_eq!(warnings.iter().filter(|w| w.starts_with(&format!("shape {id}: hyperlink left out"))).count(), 1, "{name}: {warnings:?}");
        }
        let text =
            if name.ends_with("pptx") { part(&bytes, "ppt/slides/_rels/slide1.xml.rels") } else { String::from_utf8_lossy(&bytes).into_owned() };
        assert!(!text.to_lowercase().contains("alert") && !text.contains("xlink:href"), "{name}");
        assert!(annotations(&bytes).is_empty());
    }
}
#[test]
fn default_row_wins_and_a_member_link_is_not_nested_in_its_group() {
    let mut s = Session::new();
    let (a, b) = (rect(&mut s, 1, 1., 1.), rect(&mut s, 1, 4., 1.));
    link(&mut s, 1, a, json!({"name":"One","address":"https://example.com/first"}));
    link(&mut s, 1, a, json!({"name":"Two","address":"https://example.com/second"}));
    let group = run(&mut s, "shape.group", json!({"ids":[a,b]}))["id"].as_u64().unwrap();
    link(&mut s, 1, group, json!({"address":"https://example.com/group","new_window":true}));
    let svg = String::from_utf8(export(&mut s, "group.svg", None).0).unwrap();
    assert_eq!(anchors(&svg), ["https://example.com/first", "https://example.com/group"]);
    run(&mut s, "sheet.set", json!({"id":a,"name":"Hyperlink.Two.Default","value":1}));
    let svg = String::from_utf8(export(&mut s, "group.svg", None).0).unwrap();
    assert_eq!(anchors(&svg), ["https://example.com/second", "https://example.com/group"]);
    assert!(svg.contains("https://example.com/group\" target=\"_blank\">"));
    // SVG 2 forbids an anchor in an anchor, and Chrome does not draw the inner one.
    let mut depth = 0;
    for tag in svg.split('<') {
        depth += i32::from(tag.starts_with("a ")) - i32::from(tag.starts_with("/a>"));
        assert!((0..=1).contains(&depth));
    }
    let pptx = export(&mut s, "group.pptx", None).0;
    let target = |id: u64| click(&pptx, &format!("Shape {id}")).unwrap();
    assert_eq!((target(a).as_str(), target(b).as_str()), ("https://example.com/second", "https://example.com/group"));
}
#[test]
fn hollow_shapes_get_a_click_area_and_drawings_without_links_do_not_change() {
    let mut s = Session::new();
    let id = rect(&mut s, 1, 1., 1.);
    let plain = export(&mut s, "plain.svg", None).0;
    assert!(!String::from_utf8_lossy(&plain).contains("xlink"));
    link(&mut s, 1, id, json!({"address":"https://example.com/"}));
    let linked = String::from_utf8(export(&mut s, "linked.svg", None).0).unwrap();
    let bare = linked
        .replace(" xmlns:xlink=\"http://www.w3.org/1999/xlink\"", "")
        .replace("<a xlink:href=\"https://example.com/\">", "")
        .replace("</a>", "");
    assert_eq!(bare.as_bytes(), plain, "a link adds an anchor and nothing else");
    for cell in ["FillPattern", "LinePattern"] {
        run(&mut s, "sheet.set", json!({"id":id,"name":cell,"value":0}));
    }
    let hollow = String::from_utf8(export(&mut s, "hollow.svg", None).0).unwrap();
    assert_eq!(hollow.matches("pointer-events=\"all\"").count(), 1);
    assert_eq!(anchors(&hollow), ["https://example.com/"]);
    assert_eq!(hollow.matches("</a>").count(), 1);
    assert!(hollow.contains("d=\"M72,648 L216,648 L216,720 L72,720 Z\""), "{hollow}");
}
#[test]
fn first_link_is_the_first_in_the_drawing_and_a_masters_come_before_the_shapes_own() {
    // Visio 2021 follows Zulu here, and Yankee on an instance with a link of its own.
    let mut s = Session::new();
    let id = rect(&mut s, 1, 1., 1.);
    for name in ["Zulu", "Alpha"] {
        link(&mut s, 1, id, json!({"name":name,"address":format!("https://example.com/{name}")}));
    }
    let svg = String::from_utf8(export(&mut s, "order.svg", None).0).unwrap();
    assert_eq!(anchors(&svg), ["https://example.com/Zulu"]);

    let row = |name: &str| {
        let cell = |n: &str, v: String| misterdiagram_model::Cell { name: n.into(), value: Some(v), ..Default::default() };
        misterdiagram_model::Row {
            name: Some(name.into()),
            cells: vec![cell("Address", format!("https://example.com/{name}")), cell("SubAddress", String::new())],
            ..Default::default()
        }
    };
    let section = |rows| misterdiagram_model::Section { name: "Hyperlink".into(), rows, ..Default::default() };
    let mut s = Session::new();
    run(&mut s, "stencil.open", json!({"builtin":"network"}));
    run(&mut s, "master.drop", json!({"master":"compute.server","x":3,"y":4}));
    let mut doc = s.document().clone();
    let master = doc.pages[0].shapes[0].master.unwrap();
    let master = doc.masters.iter_mut().find(|m| m.id == master).unwrap();
    master.shapes[0].sheet.sections.push(section(vec![row("Yankee"), row("Bravo")]));
    let instance = &mut doc.pages[0].shapes[0];
    instance.sheet.sections.push(section(vec![row("Able")]));
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/link-exports").join(std::process::id().to_string());
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("master.vsdx"), misterdiagram_vsdx::write(&doc).unwrap().bytes).unwrap();
    run(&mut s, "file.open", json!({"path":dir.join("master.vsdx"),"discard":true}));
    let svg = String::from_utf8(export(&mut s, "master.svg", None).0).unwrap();
    assert_eq!(anchors(&svg), ["https://example.com/Yankee"]);
}
#[test]
fn page_links_follow_the_formula_when_the_stored_name_is_out_of_date() {
    let mut s = Session::new();
    for name in ["Other", "Third"] {
        run(&mut s, "page.add", json!({"name":name}));
    }
    for (i, formula) in ["ThePage!PAGENAME()", "Pages[Third]!ThePage!PAGENAME()&\"/Sheet.1\""].into_iter().enumerate() {
        let id = rect(&mut s, 1, 1., 1. + 2. * i as f64);
        link(&mut s, 1, id, json!({"sub_address":"Other"}));
        let mut doc = s.document().clone();
        let cell = doc.pages[0].shapes[i].sheet.sections.iter_mut().find(|x| x.name == "Hyperlink").unwrap().rows[0].cells.iter_mut();
        cell.into_iter().find(|c| c.name == "SubAddress").unwrap().formula = Some(formula.into());
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/link-exports/stale-{}-{i}.vsdx", std::process::id()));
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, misterdiagram_vsdx::write(&doc).unwrap().bytes).unwrap();
        run(&mut s, "file.open", json!({"path":path,"discard":true}));
    }
    let rels = part(&export(&mut s, "stale.pptx", None).0, "ppt/slides/_rels/slide1.xml.rels");
    let slides: Vec<_> = rels.split("relationships/slide\" Target=\"").skip(1).map(|r| r.split('"').next().unwrap()).collect();
    assert_eq!(slides, ["slide1.xml", "slide3.xml"], "{rels}");
}
#[test]
fn a_group_that_hides_itself_still_links_its_members_and_a_line_links_its_label() {
    let mut s = Session::new();
    let (a, b) = (rect(&mut s, 1, 1., 1.), rect(&mut s, 1, 4., 1.));
    let group = run(&mut s, "shape.group", json!({"ids":[a,b]}))["id"].as_u64().unwrap();
    link(&mut s, 1, group, json!({"address":"https://example.com/group"}));
    run(&mut s, "sheet.set", json!({"id":group,"name":"DisplayMode","value":0}));
    let line = run(&mut s, "shape.draw.line", json!({"x1":1,"y1":4,"x2":5,"y2":4,"text":"Label"}))["id"].as_u64().unwrap();
    link(&mut s, 1, line, json!({"address":"https://example.com/line"}));
    run(&mut s, "sheet.set", json!({"id":line,"name":"TxtPinY","value":1}));
    run(&mut s, "sheet.set", json!({"id":line,"name":"TxtHeight","value":0.5}));
    let svg = String::from_utf8(export(&mut s, "hidden.svg", None).0).unwrap();
    assert_eq!(anchors(&svg), ["https://example.com/group", "https://example.com/line"]);
    let inside = svg.split("<a xlink:href=\"https://example.com/group\">").nth(1).unwrap().split("</a>").next().unwrap();
    assert_eq!(inside.matches("stroke=\"#").count(), 2, "both members are inside the anchor");
    let ends = |s: &str| s.matches("<a ").count() == s.matches("</a>").count();
    assert!(ends(&svg));
    let pdf = export(&mut s, "hidden.pdf", None).0;
    let found = annotations(&pdf);
    let area = |name: &str| found.iter().find(|a| a.contains(name)).unwrap().split("/Rect[").nth(1).unwrap().split(']').next().unwrap().to_owned();
    // The members' joint box, and the line with its label an inch above it.
    assert_eq!((area("/group").as_str(), area("/line").as_str()), ("72 72 432 144", "72 288 360 378"));
    let pptx = export(&mut s, "hidden.pptx", None).0;
    assert_eq!(
        part(&pptx, "ppt/slides/slide1.xml").matches("<a:hlinkClick ").count(),
        5,
        "two members, the line, its label and the label's background"
    );
}
#[test]
fn a_member_whose_own_link_is_left_out_does_not_take_the_groups() {
    let mut s = Session::new();
    run(&mut s, "page.add", json!({"name":"Second page"}));
    let (a, b) = (rect(&mut s, 1, 1., 1.), rect(&mut s, 1, 4., 1.));
    link(&mut s, 1, a, json!({"sub_address":"Second page"}));
    let group = run(&mut s, "shape.group", json!({"page":1,"ids":[a,b]}))["id"].as_u64().unwrap();
    link(&mut s, 1, group, json!({"address":"https://example.com/group"}));
    let (svg, warnings) = export(&mut s, "member.svg", Some(1));
    let svg = String::from_utf8(svg).unwrap();
    let inside = svg.split("<a ").nth(1).unwrap().split("</a>").next().unwrap();
    assert_eq!((inside.matches("stroke=\"#").count(), warnings.len()), (1, 1), "{svg}");
    let pptx = export(&mut s, "member.pptx", Some(1)).0;
    // The other member and the group's own object.
    assert_eq!(clicks(&pptx), [b, group].map(|id| (format!("Shape {id}"), "https://example.com/group".to_owned())));
}
#[test]
fn a_linked_line_lies_below_its_neighbours_but_above_its_group() {
    let mut s = Session::new();
    let a = rect(&mut s, 1, 1., 1.);
    link(&mut s, 1, a, json!({"address":"https://example.com/shape"}));
    let mut lines = Vec::new();
    for (name, y) in [("grouped", 4.), ("free", 7.)] {
        let id = run(&mut s, "shape.draw.line", json!({"page":1,"x1":1,"y1":y,"x2":5,"y2":y}))["id"].as_u64().unwrap();
        link(&mut s, 1, id, json!({"address":format!("https://example.com/{name}")}));
        lines.push(id);
    }
    let b = rect(&mut s, 1, 4., 4.);
    let group = run(&mut s, "shape.group", json!({"ids":[lines[0],b]}))["id"].as_u64().unwrap();
    link(&mut s, 1, group, json!({"address":"https://example.com/group"}));
    let tiny = run(&mut s, "shape.draw.rect", json!({"page":1,"x":7,"y":7,"width":0.02,"height":0.02}))["id"].as_u64().unwrap();
    link(&mut s, 1, tiny, json!({"address":"https://example.com/tiny"}));
    let found = annotations(&export(&mut s, "stack.pdf", None).0);
    let order: Vec<_> = found.iter().map(|a| a.split("example.com/").nth(1).unwrap().split(')').next().unwrap()).collect();
    assert_eq!(order, ["free", "shape", "group", "grouped", "tiny"]);
    assert!(found[0].contains("/Rect[72 501 360 507]"), "a line gets an area to click: {}", found[0]);
    assert!(found[4].contains("/Rect[504 504 505.44"), "a shape keeps its own size: {}", found[4]);
}
#[test]
fn links_with_nowhere_to_click_and_repeats_of_a_background_warn_once() {
    let mut s = Session::new();
    let line = run(&mut s, "shape.draw.line", json!({"x1":1,"y1":4,"x2":5,"y2":4}))["id"].as_u64().unwrap();
    link(&mut s, 1, line, json!({"address":"https://example.com/line"}));
    run(&mut s, "sheet.set", json!({"id":line,"name":"LinePattern","value":0}));
    let (svg, warnings) = export(&mut s, "nothing.svg", None);
    let svg = String::from_utf8(svg).unwrap();
    assert!(anchors(&svg).is_empty(), "{svg}");
    assert!(warnings.iter().any(|w| w.starts_with(&format!("shape {line}: ")) && w.contains("draws nothing")), "{warnings:?}");

    // Commands refuse a shape this far out, but a file can hold one.
    let options = scene::Options { page_canvas: true, ..Default::default() };
    let mut s = Session::new();
    let far = rect(&mut s, 1, 1., 1.);
    link(&mut s, 1, far, json!({"address":"https://example.com/far"}));
    for cell in ["FillPattern", "LinePattern"] {
        run(&mut s, "sheet.set", json!({"id":far,"name":cell,"value":0}));
    }
    let mut doc = s.document().clone();
    let pin = doc.pages[0].shapes[0].sheet.cells.iter_mut().find(|c| c.name == "PinX").unwrap();
    (pin.value, pin.formula) = (Some("1E308".into()), None);
    let scene = scene::page(&doc, 0, options).unwrap();
    assert!(!svg::render(&scene, options).unwrap().contains("inf"));
    assert_eq!(svg::warnings(&scene, options).len(), 1);
    assert!(svg::warnings(&scene, options)[0].contains("too far off the page"));

    let mut s = Session::new();
    let id = rect(&mut s, 1, 1., 1.);
    link(&mut s, 1, id, json!({"sub_address":"No such page"}));
    let mut doc = s.document().clone();
    doc.pages[0].attributes.insert("Background".into(), "1".into());
    for i in 1..=2 {
        let mut page = misterdiagram_engine::Session::new().document().pages[0].clone();
        (page.id, page.name, page.name_u) = (doc.pages[0].id + i, format!("Front {i}"), format!("Front {i}"));
        page.attributes.insert("BackPage".into(), doc.pages[0].id.to_string());
        doc.pages.push(page);
    }
    let scenes = scene::foreground_pages_budgeted(&doc, options, &mut scene::SceneBudget::default()).unwrap();
    assert_eq!((scenes.len(), scenes[1].links.items.len(), pdf::warnings(&scenes).len()), (2, 1, 1));
}
#[test]
fn the_default_and_the_page_are_read_as_visio_reads_them() {
    // Each row: name, Default, SubAddress value and formula, against the page the link goes to.
    let cases: [(&[(&str, &str, &str, &str)], &str); 10] = [
        // A page link counts even with no stored name, so the default row wins.
        (&[("A", "1", "", "Pages[Third]!ThePage!PAGENAME()"), ("B", "0", "Other", "")], "slide3.xml"),
        (&[("A", "0", "Third", ""), ("B", "false", "Other", "")], "slide3.xml"),
        (&[("\u{e4}", "0", "Third", ""), ("\u{c4}", "0", "Other", "")], "slide3.xml"),
        // Another cell on a page is a value, not a link to that page.
        (&[("A", "0", "Other", "Pages[Third]!Sheet.1!User.Go")], "slide2.xml"),
        (&[("A", "0", "Other", "GUARD(Pages['Third']!ThePage!PAGENAME())")], "slide3.xml"),
        (&[("A", "1", "", "(Pages[Third]!ThePage!PAGENAME())"), ("B", "0", "Other", "")], "slide3.xml"),
        (&[("A", "0", "Other", "")], "slide2.xml"),
        // Only a literal shape name may follow the page; anything else is read from the value.
        (&[("A", "0", "Other", "Pages[Third]!ThePage!PAGENAME()&\"/\"&\"Annex\"")], "slide2.xml"),
        (&[("A", "0", "Other", "Pages[Third]!ThePage!PAGENAME()&\"/Sheet.1\"")], "slide3.xml"),
        // A page that is gone leaves the default link out, rather than following another row.
        (&[("A", "1", "", "Pages[Gone]!ThePage!PAGENAME()"), ("B", "0", "Other", "")], "left out"),
    ];
    for (i, (rows, expected)) in cases.into_iter().enumerate() {
        let mut s = Session::new();
        for name in ["Other", "Third"] {
            run(&mut s, "page.add", json!({"name":name}));
        }
        rect(&mut s, 3, 1., 1.);
        rect(&mut s, 1, 1., 1.);
        let mut doc = s.document().clone();
        let cell = |n: &str, v: &str, f: &str| misterdiagram_model::Cell {
            name: n.into(),
            value: Some(v.into()),
            formula: Some(f.to_owned()).filter(|f| !f.is_empty()),
            ..Default::default()
        };
        let section = |name: &str, rows| misterdiagram_model::Section { name: name.into(), rows, ..Default::default() };
        let row = |name: &str, cells| misterdiagram_model::Row { name: Some(name.into()), cells, ..Default::default() };
        doc.pages[2].shapes[0].sheet.sections.push(section("User", vec![row("Go", vec![cell("Value", "Other", "")])]));
        let rows = rows.iter().map(|(name, default, sub, formula)| row(name, vec![cell("Default", default, ""), cell("SubAddress", sub, formula)]));
        doc.pages[0].shapes[0].sheet.sections.push(section("Hyperlink", rows.collect()));
        let options = scene::Options { page_canvas: true, ..Default::default() };
        let scenes = scene::foreground_pages_budgeted(&doc, options, &mut scene::SceneBudget::default()).unwrap();
        let found = match scenes[0].links.items[0].hyperlink.target {
            Target::Page(id) => format!("slide{}.xml", scenes.iter().position(|s| s.links.page == Some(id)).unwrap() + 1),
            Target::Refused(_) => "left out".into(),
            Target::Address(_) => "address".into(),
        };
        assert_eq!(found, expected, "case {i}");
        assert_eq!(pdf::warnings(&scenes).len(), usize::from(expected == "left out"), "case {i}");
    }
}
#[test]
fn hidden_groups_of_lines_or_hollow_shapes_link_no_more_than_their_own() {
    let mut s = Session::new();
    run(&mut s, "page.add", json!({"name":"Second page"}));
    let mut lines = Vec::new();
    for (x, y) in [(1., 4.), (5., 4.0000001)] {
        lines.push(run(&mut s, "shape.draw.line", json!({"page":1,"x1":x,"y1":y,"x2":x+1.,"y2":y}))["id"].clone());
    }
    let group = |s: &mut Session, ids: Value| {
        let id = run(s, "shape.group", json!({"page":1,"ids":ids}))["id"].as_u64().unwrap();
        link(s, 1, id, json!({"address":"https://example.com/group"}));
        run(s, "sheet.set", json!({"page":1,"id":id,"name":"DisplayMode","value":0}));
        id
    };
    group(&mut s, json!(lines));
    let pdf = export(&mut s, "flat.pdf", None).0;
    let area = annotations(&pdf)[0].split(['[', ']']).nth(1).unwrap().split(' ').map(|n| n.parse::<f64>().unwrap()).collect::<Vec<_>>();
    assert!(area[0] == 72. && area[2] == 432. && (area[3] - area[1] - 6.).abs() < 0.001, "{area:?}");

    let (a, b) = (rect(&mut s, 1, 1., 1.), rect(&mut s, 1, 3., 1.));
    link(&mut s, 1, a, json!({"sub_address":"Second page"}));
    for id in [a, b] {
        for cell in ["FillPattern", "LinePattern"] {
            run(&mut s, "sheet.set", json!({"page":1,"id":id,"name":cell,"value":0}));
        }
    }
    let id = group(&mut s, json!([a, b]));
    let (svg, warnings) = export(&mut s, "hollow-group.svg", Some(1));
    assert!(!String::from_utf8(svg).unwrap().contains("pointer-events"), "the member's own link is a page link");
    for id in [a, id] {
        assert_eq!(warnings.iter().filter(|w| w.starts_with(&format!("shape {id}: "))).count(), 1, "{warnings:?}");
    }
}
#[test]
fn many_links_left_out_are_counted_and_links_take_no_room_from_drawings_without_them() {
    let mut s = Session::new();
    let id = rect(&mut s, 1, 1., 1.);
    // What one plain rectangle took before links were added (0.1.0-beta.10).
    let options = scene::Options { page_canvas: true, ..Default::default() };
    let fits = |bytes| scene::evaluated::page(s.document(), 0, options, &mut scene::SceneBudget::new(bytes)).is_ok();
    let least = (0..64 * 1024).collect::<Vec<_>>().partition_point(|b| !fits(*b));
    assert_eq!(least, BEFORE_LINKS);
    link(&mut s, 1, id, json!({"sub_address":"No such page"}));
    let mut doc = s.document().clone();
    let shape = doc.pages[0].shapes[0].clone();
    doc.pages[0].shapes.extend((2..=1200).map(|id| misterdiagram_model::Shape { id, ..shape.clone() }));
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/link-exports/many-{}.vsdx", std::process::id()));
    std::fs::write(&path, misterdiagram_vsdx::write(&doc).unwrap().bytes).unwrap();
    run(&mut s, "file.open", json!({"path":path,"discard":true}));
    for name in ["many.svg", "many.pdf", "many.pptx"] {
        let warnings = export(&mut s, name, None).1;
        assert!(warnings.iter().any(|w| w.starts_with("1100 more hyperlinks left out")), "{name}: {}", warnings.len());
    }
}
#[test]
fn a_thousand_other_warnings_do_not_crowd_out_the_links() {
    let mut s = Session::new();
    let id = rect(&mut s, 1, 1., 1.);
    link(&mut s, 1, id, json!({"sub_address":"No such page"}));
    let mut doc = s.document().clone();
    let pin = doc.pages[0].shapes[0].sheet.cells.iter_mut().find(|c| c.name == "PinX").unwrap();
    pin.formula = Some("UNKNOWNFN()".into());
    // A page lists 100 of its own, so it takes several pages.
    let shape = doc.pages[0].shapes[0].clone();
    let names: Vec<_> = (2..=11).map(|n| format!("Page {n}")).collect();
    for name in &names {
        run(&mut s, "page.add", json!({"name":name}));
    }
    let blank = s.document().pages[1..].iter().cloned();
    doc.pages.extend(blank);
    for (i, page) in doc.pages.iter_mut().enumerate() {
        let first = i as u32 * 101 + 1;
        page.shapes = (first..first + 101).map(|id| misterdiagram_model::Shape { id, ..shape.clone() }).collect();
    }
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../target/link-exports/crowd-{}.vsdx", std::process::id()));
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(&path, misterdiagram_vsdx::write(&doc).unwrap().bytes).unwrap();
    run(&mut s, "file.open", json!({"path":path,"discard":true}));
    let warnings = export(&mut s, "crowd.pdf", None).1;
    let links = warnings.iter().filter(|w| w.contains("left out of the PDF")).count();
    assert_eq!((warnings.len(), links), (1000, 101));
}
