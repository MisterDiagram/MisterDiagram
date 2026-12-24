//! Shape hyperlinks for the SVG, PDF and PowerPoint exports.
//! https://learn.microsoft.com/en-us/office/client-developer/visio/address-cell-hyperlinks-section
//! Which row is used and the area it covers follow Visio 2021's own SVG and PDF exports.
use crate::scene::{EvaluatedShape, Scene, SceneBudget};
use misterdiagram_geom::Rect;
use misterdiagram_model::Document;
use misterdiagram_vsdx::evaluate::{Evaluator, Scope, cell_name};
use std::{collections::HashMap, ops::Range};

/// Longest exported address. PowerPoint and browsers accept about 2,000 characters.
const MAX_ADDRESS: usize = 8192;

#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// An ASCII address, percent-encoded, with a scheme this module allows or none.
    Address(String),
    /// A page of the same drawing, by stored page ID.
    Page(u32),
    /// Why the address cannot be exported.
    Refused(&'static str),
}
#[derive(Clone, Debug, PartialEq)]
pub struct Hyperlink {
    pub target: Target,
    pub description: String,
    pub new_window: bool,
}
impl Hyperlink {
    pub(crate) fn charge(&self, budget: &mut SceneBudget) -> Result<(), String> {
        let address = if let Target::Address(a) = &self.target { a.capacity() } else { 0 };
        budget.charge(std::mem::size_of::<Link>() * 2 + std::mem::size_of::<Self>() + address + self.description.capacity())
    }
}
/// A hyperlink placed on a page, in paint order with a group before its members.
#[derive(Clone, Debug)]
pub struct Link {
    pub hyperlink: Hyperlink,
    pub scope: Scope,
    pub shape: u32,
    /// Index of the nearest linked group around the shape.
    pub within: Option<usize>,
    /// Operations the shape and its members paint.
    pub ops: Range<usize>,
    /// Shape box and text box, in y-up page inches.
    pub area: Rect,
    pub one_d: bool,
    /// Nothing is painted inside the shape, so its area needs its own click target.
    pub hollow: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Links {
    /// Stored ID of the page, the destination of links to it.
    pub page: Option<u32>,
    pub items: Vec<Link>,
    /// The linked group being placed.
    pub(crate) open: Option<usize>,
}
impl Links {
    /// Bottom to top. A line's box covers other shapes, so lines go below their neighbours, but
    /// always above the linked group they are in.
    pub(crate) fn stacked(&self) -> Vec<&Link> {
        let mut inside: HashMap<Option<usize>, (Vec<usize>, Vec<usize>)> = Default::default();
        for (i, link) in self.items.iter().enumerate() {
            let (lines, shapes) = inside.entry(link.within).or_default();
            if link.one_d { lines.push(i) } else { shapes.push(i) }
        }
        let mut out = Vec::with_capacity(self.items.len());
        let mut stack = vec![None];
        while let Some(at) = stack.pop() {
            out.extend(at.and_then(|i: usize| self.items.get(i)));
            if let Some((lines, shapes)) = inside.remove(&at) {
                stack.extend(shapes.into_iter().rev().chain(lines.into_iter().rev()).map(Some));
            }
        }
        out
    }
}
impl Link {
    /// None for a group that paints nothing at all.
    pub(crate) fn place(node: &EvaluatedShape, mut hyperlink: Hyperlink, within: Option<usize>, start: usize) -> Option<Self> {
        let mut area = extent(node)?;
        let mut hollow = !node.one_d && !node.group && node.paint.is_none();
        // The limit the scene puts on everything it paints.
        if ![area.x0, area.y0, area.x1, area.y1].iter().all(|v| v.abs() <= 1e6) {
            hyperlink.target = Target::Refused("its shape is too far off the page");
            (area, hollow) = (Rect::ZERO, false);
        }
        Some(Self { hyperlink, scope: node.scope, shape: node.id, within, ops: start..start, area, one_d: node.one_d, hollow })
    }
}
/// Shape box and text box, or those of the members when DisplayMode hides the group itself.
fn extent(node: &EvaluatedShape) -> Option<Rect> {
    if node.hidden_own {
        return node.children.iter().filter_map(extent).reduce(|a, b| a.union(b));
    }
    let text = node.text_block.filter(|_| !node.one_d || node.text_body.is_some()).map(|b| b.to_page.transform_rect_bbox(b.rect));
    Some(text.map_or(node.bounds, |t| node.bounds.union(t)))
}
/// Where rows come in Visio's order: the master's as stored, then the shape's own.
fn row_order(e: &Evaluator<'_>, scope: Scope) -> HashMap<String, usize> {
    let mut chain = vec![scope];
    while let Some(next) = chain.last().and_then(|s| e.master_source(*s)).filter(|s| chain.len() < 64 && !chain.contains(s)) {
        chain.push(next);
    }
    let sheets = chain.into_iter().rev().filter_map(|s| e.sheet(s));
    let rows = sheets.flat_map(|s| &s.sections).filter(|s| s.name == "Hyperlink").flat_map(|s| &s.rows);
    let mut order = HashMap::new();
    for row in rows {
        let next = order.len();
        order.entry(row_key(row)).or_insert(next);
    }
    order
}
/// Row names differ by ASCII case only when they are the same row, as in cell references.
fn row_key(row: &misterdiagram_model::Row) -> String {
    row.name.as_ref().map_or_else(|| row.index.unwrap_or(0).to_string(), |n| n.to_ascii_lowercase())
}
fn strip<'a>(text: &'a str, prefix: &str) -> Option<&'a str> {
    let text = text.trim();
    text.get(..prefix.len()).filter(|p| p.eq_ignore_ascii_case(prefix)).and_then(|_| text.get(prefix.len()..))
}
/// The page in Visio's own form of a page link: `ThePage!PAGENAME()` for the shape's page and
/// `Pages[Name]!ThePage!PAGENAME()` for another, by universal name, with `&"/Shape"` for a shape
/// on it, alone or in parentheses or GUARD. The cell's stored value is the name at the last
/// recalculation and can be out of date. It is used for any other formula with PAGENAME.
fn formula_page(e: &Evaluator<'_>, scope: Scope, formula: &str) -> Option<Target> {
    let mut formula = formula;
    while let Some(inner) = strip(formula, "GUARD(").or_else(|| strip(formula, "(")).and_then(|f| f.trim_end().strip_suffix(')')) {
        formula = inner;
    }
    let (name, rest) = match strip(formula, "Pages[").and_then(|f| f.split_once("]!")) {
        Some((name, rest)) => (Some(name.trim_matches('\'')), rest),
        None => (None, formula),
    };
    let rest = strip(rest, "ThePage!PAGENAME()")?.trim();
    if !rest.is_empty() && rest.strip_prefix('&')?.trim_start().strip_prefix("\"/")?.strip_suffix('"')?.contains('"') {
        return None;
    }
    let page = match (name, scope) {
        (Some(name), _) => find_page(e.document, name),
        (None, Scope::PageShape { page, .. }) => Some(page),
        _ => None,
    };
    Some(page.map_or(Target::Refused(NO_PAGE), Target::Page))
}
const NO_PAGE: &str = "the page it names is not in this drawing";
/// By universal name first, then by the name shown. Case only matters between pages that differ in it.
fn find_page(document: &Document, name: &str) -> Option<u32> {
    let pages = &document.pages;
    let exact = pages.iter().find(|p| p.name_u == name).or_else(|| pages.iter().find(|p| p.name == name));
    let page = exact.or_else(|| {
        let name = name.to_lowercase();
        pages.iter().find(|p| p.name_u.to_lowercase() == name).or_else(|| pages.iter().find(|p| p.name.to_lowercase() == name))
    });
    page.map(|p| p.id)
}
fn is_true(text: &str) -> bool {
    let text = text.trim();
    !text.is_empty() && !text.eq_ignore_ascii_case("false") && text.parse::<f64>().ok() != Some(0.)
}
/// The hyperlink a click on the shape follows: the default row, or else the first.
pub(crate) fn of_shape(e: &mut Evaluator<'_>, scope: Scope, budget: &mut SceneBudget) -> Result<Option<Box<Hyperlink>>, String> {
    let document = e.document;
    // Built-in cells have no section, so the cells with their defaults (slow to list) are not needed.
    let mut rows: Vec<_> = e
        .named_cells(scope)
        .iter()
        .filter(|n| matches!(n.cell.name.as_str(), "Address" | "SubAddress") && n.section.is_some_and(|s| s.name == "Hyperlink"))
        .filter_map(|n| Some((n.section?, n.row?)))
        .collect();
    let mut seen = std::collections::HashSet::new();
    rows.retain(|(_, row)| seen.insert(std::ptr::from_ref(*row)));
    if rows.len() > 1 {
        let order = row_order(e, scope);
        rows.sort_by_cached_key(|(_, row)| order.get(&row_key(row)).copied().unwrap_or(usize::MAX));
    }
    let mut chosen = None;
    for (section, row) in rows {
        // Only a row without a name is addressed by its position.
        let position = if row.name.is_some() { 0 } else { section.rows.iter().position(|r| std::ptr::eq(r, row)).unwrap_or(0) };
        let named = |column: &str| {
            let cell = misterdiagram_model::Cell { name: column.into(), ..Default::default() };
            cell_name(section, row, position, &cell).map_err(|e| e.to_string())
        };
        let mut value = |column: &str| -> Result<String, String> {
            let address = named(column)?;
            let Some(cell) = e.cell(scope, &address) else { return Ok(String::new()) };
            // Visio stores a link to a page as Pages[Name]!ThePage!PAGENAME(), with the name as its value.
            let names_page = e.effective_formula(scope, &address).is_some_and(|f| f.to_ascii_uppercase().contains("!PAGENAME("));
            if let Some(name) = cell.value.as_ref().filter(|_| names_page) {
                return Ok(name.clone());
            }
            Ok(e.evaluate_snapshot(scope, &address).text())
        };
        let default = is_true(&value("Default")?);
        if chosen.is_some() && !default {
            continue;
        }
        let (address, sub) = (value("Address")?, value("SubAddress")?);
        let (extra, description) = (value("ExtraInfo")?, value("Description")?);
        let new_window = is_true(&value("NewWindow")?);
        let page = e.effective_formula(scope, &named("SubAddress")?).filter(|_| address.trim().is_empty()).and_then(|f| formula_page(e, scope, &f));
        if page.is_none() && address.trim().is_empty() && sub.trim().is_empty() {
            continue;
        }
        let target = page.unwrap_or_else(|| target(document, &address, &sub, &extra));
        let hyperlink = Hyperlink { target, description, new_window };
        chosen = Some(Box::new(hyperlink));
        if default {
            break;
        }
    }
    if let Some(link) = &chosen {
        link.charge(budget)?;
    }
    Ok(chosen)
}
fn target(document: &Document, address: &str, sub: &str, extra: &str) -> Target {
    if address.trim().is_empty() {
        // "Page" or "Page/Shape". A page name may itself contain a slash.
        let page = find_page(document, sub).or_else(|| sub.rsplit_once('/').and_then(|(page, _)| find_page(document, page)));
        return page.map_or(Target::Refused(NO_PAGE), Target::Page);
    }
    match url(address.trim(), sub.trim(), extra.trim()) {
        Ok(url) => Target::Address(url),
        Err(reason) => Target::Refused(reason),
    }
}
/// Percent-encode what a URI may not contain, keeping escapes that are already there.
/// Square brackets are only allowed around an IPv6 host.
fn encode(text: &str, brackets: bool, out: &mut String) {
    let bytes = text.as_bytes();
    for (i, &b) in bytes.iter().enumerate() {
        let escape = b == b'%' && bytes.get(i + 1..i + 3).is_some_and(|h| h.iter().all(u8::is_ascii_hexdigit));
        if escape || b.is_ascii_alphanumeric() || b"-._~:/?#@!$&'()*+,;=".contains(&b) || (brackets && b"[]".contains(&b)) {
            out.push(char::from(b));
        } else {
            out.push('%');
            for digit in [b >> 4, b & 15] {
                out.push(char::from_digit(u32::from(digit), 16).unwrap_or('0').to_ascii_uppercase());
            }
        }
    }
}
fn host_is_valid(rest: &str) -> bool {
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let host = authority.split_once('@').map_or(authority, |(_, h)| h);
    let (valid, port) = if let Some(rest) = host.strip_prefix('[') {
        let Some((ip, port)) = rest.split_once(']') else { return false };
        (ip.parse::<std::net::Ipv6Addr>().is_ok(), port)
    } else {
        let end = host.find(':').unwrap_or(host.len());
        let (name, port) = host.split_at(end);
        (!name.is_empty() && name.bytes().all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b)), port)
    };
    valid
        && !authority.contains('\\')
        && (port.is_empty()
            || port == ":"
            || port.strip_prefix(':').is_some_and(|p| p.bytes().all(|b| b.is_ascii_digit()) && p.parse::<u16>().is_ok()))
}
fn url(address: &str, sub: &str, extra: &str) -> Result<String, &'static str> {
    if [address, sub, extra].iter().any(|s| s.chars().any(char::is_control)) {
        return Err("its address contains control characters");
    }
    let bytes = address.as_bytes();
    let drive = bytes.first().is_some_and(u8::is_ascii_alphabetic) && bytes.get(1) == Some(&b':') && matches!(bytes.get(2), Some(b'\\' | b'/'));
    // Visio's PDF export writes www.example.com and C:\path in these forms.
    let mut full = if drive {
        format!("file:///{}", address.replace('\\', "/"))
    } else if let Some(share) = address.strip_prefix("\\\\") {
        format!("file://{}", share.replace('\\', "/"))
    } else if address.get(..4).is_some_and(|p| p.eq_ignore_ascii_case("www.")) {
        format!("http://{address}")
    } else {
        address.to_owned()
    };
    let scheme = full.split(['/', '\\', '?', '#']).next().and_then(|head| head.split_once(':')).map(|(scheme, _)| scheme.to_ascii_lowercase());
    match scheme.as_deref() {
        Some("http" | "https" | "mailto" | "ftp" | "ftps" | "tel" | "file") => {}
        // Scripts and data addresses would run when the exported file is clicked.
        Some(_) => return Err("this kind of address is not exported"),
        None => full = full.replace('\\', "/"),
    }
    // Everything up to the end of the server name, where there is one.
    let start = scheme.as_ref().map_or(0, |s| s.len() + 1);
    let mut head = 0;
    if let Some(rest) = full.get(start..).and_then(|r| r.strip_prefix("//")) {
        let host = rest.find(['/', '?', '#']).unwrap_or(rest.len());
        let local = scheme.as_deref() == Some("file") && host == 0;
        if !local && !host_is_valid(rest) {
            return Err("its server name is not valid");
        }
        head = start + 2 + host;
    } else if matches!(scheme.as_deref(), Some("http" | "https" | "ftp" | "ftps")) {
        return Err("its server name is missing");
    }
    let (base, fragment) = match full.split_once('#') {
        Some((base, fragment)) if sub.is_empty() => (base.to_owned(), fragment.to_owned()),
        Some((base, _)) => (base.to_owned(), sub.to_owned()),
        None => (full, sub.to_owned()),
    };
    let mut out = String::new();
    let (server, path) = base.split_at_checked(head).unwrap_or(("", &base));
    encode(server, true, &mut out);
    encode(path, false, &mut out);
    if !extra.is_empty() {
        out.push(if base.contains('?') { '&' } else { '?' });
        encode(&extra.trim_start_matches(['?', '&']).replace('#', "%23"), false, &mut out);
    }
    if !fragment.is_empty() {
        out.push('#');
        encode(&fragment.trim_start_matches('#').replace('#', "%23"), false, &mut out);
    }
    if out.len() > MAX_ADDRESS { Err("its address is too long") } else { Ok(out) }
}
/// Links a format leaves out. `pages` are the page IDs links can jump to in the export.
pub fn warnings<'a>(links: impl IntoIterator<Item = &'a Links>, format: &str, pages: &[u32]) -> Vec<String> {
    let mut out = Vec::new();
    let (mut seen, mut more) = (std::collections::HashSet::new(), 0usize);
    for link in links.into_iter().flat_map(|l| &l.items) {
        let reason = match &link.hyperlink.target {
            Target::Address(_) if format == "SVG" && link.ops.is_empty() && !link.hollow => "the shape draws nothing to click",
            Target::Address(_) => continue,
            Target::Page(id) if pages.contains(id) => continue,
            Target::Page(_) if format == "SVG" => "an SVG holds one page, so it cannot link to another",
            Target::Page(_) => "the page it names is not in this export",
            Target::Refused(reason) => reason,
        };
        // A background shape is on every page that shows the background.
        if !seen.insert(link.scope) {
            continue;
        }
        // Few enough that the count below survives the limits further on.
        if out.len() >= 100 {
            more += 1;
        } else {
            out.push(format!("shape {}: hyperlink left out of the {format}: {reason}", link.shape));
        }
    }
    if more > 0 {
        out.push(format!("{more} more hyperlinks left out of the {format}"));
    }
    out
}
/// Page IDs of an export's scenes, in order. No link names the ID given to a scene without one.
pub fn page_ids<'a>(scenes: impl IntoIterator<Item = &'a Scene>) -> Vec<u32> {
    scenes.into_iter().map(|s| s.links.page.unwrap_or(u32::MAX)).collect()
}
#[cfg(test)]
mod tests {
    use super::url;
    #[test]
    fn addresses_follow_visio_and_stay_valid() {
        for (address, sub, extra, expected) in [
            ("https://example.com/a?x=1&y=2", "frag", "", "https://example.com/a?x=1&y=2#frag"),
            ("https://example.com/e", "", "q=1&r=2", "https://example.com/e?q=1&r=2"),
            ("https://example.com/e?z=0", "frag", "q=1", "https://example.com/e?z=0&q=1#frag"),
            ("https://example.com/a b.html", "part two", "", "https://example.com/a%20b.html#part%20two"),
            ("https://example.com/caf\u{e9}%20x%zz", "", "", "https://example.com/caf%C3%A9%20x%25zz"),
            ("HTTPS://Example.com", "", "", "HTTPS://Example.com"),
            ("http://[2001:db8::1]:8080/x", "", "", "http://[2001:db8::1]:8080/x"),
            ("www.example.com/x", "", "", "http://www.example.com/x"),
            ("C:\\Temp\\My File.docx", "", "", "file:///C:/Temp/My%20File.docx"),
            ("\\\\server\\share\\a.vsdx", "Page-1", "", "file://server/share/a.vsdx#Page-1"),
            ("docs\\other.vsdx", "Page-1", "", "docs/other.vsdx#Page-1"),
            ("mailto:someone@example.com", "", "", "mailto:someone@example.com"),
            ("ftp://user@example.com/a[1].txt", "b[2]", "", "ftp://user@example.com/a%5B1%5D.txt#b%5B2%5D"),
            ("file:///C:/a.docx", "", "", "file:///C:/a.docx"),
            ("//example.com/x", "", "", "//example.com/x"),
            ("tel:+15550100", "", "", "tel:+15550100"),
        ] {
            assert_eq!(url(address, sub, extra).as_deref(), Ok(expected), "{address}");
        }
        for refused in [
            "javascript:alert(1)",
            "JavaScript:alert(1)",
            "java\tscript:alert(1)",
            "data:text/html,x",
            "vbscript:x",
            "http:example.com",
            "https://",
            "https://exa mple.com",
            "https://[bad]/",
            "https://example.com:99999/",
            "https://example.com:x/",
            "https://a@b@example.com/",
            "https://example.com\\@example.org/",
            "ftp://[bad]/",
            "file://[bad]/a",
            "//[bad]/",
            "//example.com:100000/",
            "\\\\bad server\\share",
        ] {
            assert!(url(refused, "", "").is_err(), "{refused}");
        }
        assert!(url(&"a".repeat(9000), "", "").is_err());
    }
}
