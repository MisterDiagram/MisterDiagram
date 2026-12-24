//! File commands reuse the bounded model reader, writer and renderers.
use crate::{Result, Selection, Session, operation};
use misterdiagram_vsdx::SaveKind;
use serde_json::{Value, json};
use std::{
    io::Write,
    path::{Path, PathBuf},
    sync::Arc,
};

fn require_discard(s: &Session, p: &Value) -> Result<()> {
    if s.has_unsaved_changes() && p.get("discard").and_then(Value::as_bool) != Some(true) {
        return Err(operation("document has unsaved changes; pass discard: true to replace it"));
    }
    Ok(())
}
pub(crate) fn path<'a>(p: &'a Value, key: &str) -> Result<&'a Path> {
    let value = p
        .get(key)
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty() && s.len() <= 32768 && !s.contains('\0'))
        .ok_or_else(|| operation(format!("missing or invalid {key}")))?;
    Ok(Path::new(value))
}
fn extension(path: &Path) -> Result<String> {
    path.extension().and_then(|s| s.to_str()).map(str::to_ascii_lowercase).ok_or_else(|| operation("output needs a supported extension"))
}
/// Documents.Add's initial custom palette, before first-save RGB entries are appended.
/// Witness: generated/basic/0001-probe.vsdx. The low-level skeleton retains its
/// M3 post-save palette contract for existing programmatic callers.
/// https://learn.microsoft.com/en-us/office/client-developer/visio/colors-element-visiodocument_type-complextypevisio-xml
pub(crate) fn blank_document(metric: bool) -> misterdiagram_model::Document {
    let mut document = misterdiagram_model::skeleton::document(metric);
    document.colors = [(24, "#7F7F7F".into()), (25, "#FFFFFF".into())].into_iter().collect();
    // New engine documents target the observed current format-compatibility build.
    // B25 network/drop witness: Visio 16.0.20430.20182 preserves Created and writes
    // Edited=1074679758. Imported metadata and the original M3 skeleton stay intact.
    // https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx
    if let Some(root) = document.parts.get_mut("docProps/custom.xml").and_then(|p| p.xml.as_mut()) {
        for node in &mut root.children {
            if let misterdiagram_model::XmlNode::Element(property) = node
                && property.attr("name") == Some("BuildNumberEdited")
            {
                for child in &mut property.children {
                    if let misterdiagram_model::XmlNode::Element(value) = child {
                        value.children = vec![misterdiagram_model::XmlNode::Text("1074679758".into())];
                    }
                }
            }
        }
    }
    document
}
/// Newly authored RGB literals receive the custom palette entries Visio writes.
/// This runs only after an edit, never merely while opening an existing file.
/// https://learn.microsoft.com/en-us/office/client-developer/visio/colors-element-visiodocument_type-complextypevisio-xml
pub(crate) fn update_palette(doc: &mut misterdiagram_model::Document) -> Result<()> {
    let mut colors = std::collections::BTreeSet::new();
    let mut cells = 0usize;
    let mut collect = |sheet: &misterdiagram_model::Sheet| -> Result<()> {
        for cell in sheet.cells.iter().chain(sheet.sections.iter().flat_map(|s| s.cells.iter().chain(s.rows.iter().flat_map(|r| &r.cells)))) {
            cells += 1;
            if cells > 2_000_000 {
                return Err(operation("palette cell traversal limit"));
            }
            if let Some(value) =
                cell.value.as_deref().filter(|v| v.len() == 7 && v.starts_with('#') && v.bytes().skip(1).all(|b| b.is_ascii_hexdigit()))
            {
                colors.insert(value.to_ascii_uppercase());
                if colors.len() > 65536 {
                    return Err(operation("palette count limit"));
                }
            }
        }
        Ok(())
    };
    collect(&doc.document_sheet)?;
    for page in &doc.pages {
        collect(&page.sheet)?;
    }
    let mut pending = doc.pages.iter().flat_map(|p| &p.shapes).map(|s| (s, 0)).collect::<Vec<_>>();
    let mut count = 0usize;
    while let Some((shape, depth)) = pending.pop() {
        count += 1;
        if count > 100000 || depth > 128 {
            return Err(operation("palette shape traversal limit"));
        }
        collect(&shape.sheet)?;
        pending.extend(shape.shapes.iter().map(|s| (s, depth + 1)));
    }
    for color in colors {
        if !doc.colors.values().any(|v| v.eq_ignore_ascii_case(&color)) {
            let index = doc
                .colors
                .keys()
                .copied()
                .max()
                .unwrap_or(23)
                .checked_add(1)
                .filter(|v| *v < 65536)
                .ok_or_else(|| operation("palette count limit"))?;
            doc.colors.insert(index, color);
        }
    }
    Ok(())
}
/// Create an empty drawing, corresponding to Documents.Add("").
/// https://learn.microsoft.com/en-us/office/vba/api/visio.documents.add
pub(crate) fn new(s: &mut Session, p: &Value) -> Result<Value> {
    require_discard(s, p)?;
    let metric = match p.get("metric") {
        None => false,
        Some(Value::Bool(b)) => *b,
        _ => return Err(operation("metric must be boolean")),
    };
    s.advance_revision()?;
    s.saved_revision = Some(s.revision);
    s.document = Arc::new(blank_document(metric));
    s.selection = Selection::default();
    s.path = None;
    s.route_warnings.clear();
    s.undo.clear();
    s.redo.clear();
    Ok(json!({"pages":1,"metric":metric}))
}
/// Open an existing package without changing its imported local caches.
/// https://learn.microsoft.com/en-us/office/vba/api/visio.documents.open
pub(crate) fn open(s: &mut Session, p: &Value) -> Result<Value> {
    require_discard(s, p)?;
    let path = path(p, "path")?.canonicalize().map_err(operation)?;
    let document = s.read_document(&path, false)?;
    s.reserve(Some((&document, false)))?;
    let pages = document.pages.len();
    s.advance_revision()?;
    s.saved_revision = Some(s.revision);
    s.document = Arc::new(document);
    s.selection = Selection { page: s.document.page_index(1).unwrap_or(0), shapes: Vec::new() };
    s.path = Some(path.to_owned());
    s.route_warnings.clear();
    s.undo.clear();
    s.redo.clear();
    Ok(json!({"pages":pages,"macros_removed":s.document.macros_removed}))
}
/// Whether a stencil save would leave drawing content behind. A stencil keeps the masters and
/// one empty page entry, so any page shape or further page exists only in the open document.
fn has_drawing_pages(doc: &misterdiagram_model::Document) -> bool {
    doc.pages.len() > 1 || doc.pages.iter().any(|p| !p.shapes.is_empty())
}
/// Save as a drawing, stencil or template according to the output extension. A stencil made
/// from a drawing is a copy: the session keeps the drawing's path and unsaved changes.
/// https://learn.microsoft.com/en-us/office/vba/api/visio.document.saveas
pub(crate) fn save(s: &mut Session, p: &Value) -> Result<Value> {
    let path = path(p, "path")?;
    let absolute = std::path::absolute(path).map_err(operation)?;
    let kind = match extension(path)?.as_str() {
        "vsdx" => SaveKind::Drawing,
        "vssx" => SaveKind::Stencil,
        "vstx" => SaveKind::Template,
        _ => return Err(operation("save extension must be vsdx, vssx or vstx")),
    };
    let theme = misterdiagram_theme::Themes::from_document(&s.document).map_err(operation)?;
    let mut written = misterdiagram_vsdx::write_as_with_hosts(&s.document, kind, Some(&theme), Some(&misterdiagram_text::Host)).map_err(operation)?;
    for ((page, id), limit) in &s.route_warnings {
        written.warnings.push(format!("page {page} connector {id}: {limit}; obstacle-free fallback route"));
        written.warning_count = written.warning_count.saturating_add(1);
    }
    let prior_count = written.warnings.len();
    let (saved_warnings, saved_count) = crate::recovery::saved_warnings(&s.document)?;
    written.warning_count = written.warning_count.saturating_add(saved_count.saturating_sub(saved_warnings.len()));
    written.warnings.extend(saved_warnings);
    crate::recovery::unique(&mut written.warnings);
    written.warning_count = written.warning_count.saturating_sub(prior_count).saturating_add(written.warnings.len());
    let drops_pages = kind == SaveKind::Stencil && has_drawing_pages(&s.document);
    if drops_pages {
        written.warnings.insert(0, "a stencil holds masters only: this file does not contain the drawing's pages; save as .vsdx to keep them".into());
        written.warning_count = written.warning_count.saturating_add(1);
    }
    let saved_generation = s.save_generation.checked_add(1).ok_or_else(|| operation("save generation limit"))?;
    atomic_write(&absolute, &written.bytes)?;
    s.save_generation = saved_generation;
    let saved = absolute.canonicalize().unwrap_or(absolute);
    if !drops_pages {
        s.saved_revision = Some(s.revision);
        s.path = Some(saved);
    } else if s.path.as_ref() == Some(&saved) {
        // The file that held the drawing now holds only its masters.
        s.saved_revision = None;
    }
    Ok(json!({"bytes":written.bytes.len(),"warnings":written.warnings,"warning_count":written.warning_count}))
}
/// Export a page through the established renderer. PDF without a page includes
/// every foreground page, matching the existing CLI's PDF export surface.
/// https://learn.microsoft.com/en-us/office/vba/api/visio.page.export
/// https://learn.microsoft.com/en-us/office/vba/api/visio.document.exportasfixedformat
pub(crate) fn export(s: &mut Session, p: &Value) -> Result<Value> {
    use misterdiagram_render::{pdf, raster, scene, svg};
    let path = path(p, "path")?;
    let ext = extension(path)?;
    if !matches!(ext.as_str(), "png" | "svg" | "pdf" | "pptx") {
        return Err(operation("export extension must be png, svg, pdf or pptx"));
    }
    let scale = match p.get("scale") {
        None => 1.,
        Some(v) => v.as_f64().filter(|v| v.is_finite() && *v > 0. && *v <= 100.).ok_or_else(|| operation("scale must be in (0,100]"))?,
    };
    let page = p.get("page").map(|_| crate::edit::page_index(s, p)).transpose()?;
    let text_outlines =
        p.get("text_outlines").map(|v| v.as_bool().ok_or_else(|| operation("text_outlines must be boolean"))).transpose()?.unwrap_or(false);
    let font_names = p
        .get("font_names")
        .map(|v| v.as_str().ok_or_else(|| operation("font_names must be fallback or exact"))?.parse::<scene::FontNames>().map_err(operation))
        .transpose()?
        .unwrap_or_default();
    let fit = p.get("fit").map(|v| v.as_bool().ok_or_else(|| operation("fit must be boolean"))).transpose()?.unwrap_or(false);
    let margin = p.get("margin").map(|v| v.as_str().ok_or_else(|| operation("margin must be a measurement string"))).transpose()?;
    let options = scene::Options {
        scale,
        text_outlines,
        font_names,
        page_canvas: ext != "png",
        visio_export: true,
        cached_fallback: true,
        ..Default::default()
    }
    .with_fit(fit, margin)
    .map_err(operation)?;
    if ext == "pptx" {
        let mut output = misterdiagram_export::document(&s.document, page, options).map_err(operation)?;
        atomic_write(path, &output.bytes)?;
        crate::recovery::unique(&mut output.warnings);
        return Ok(json!({"bytes":output.bytes.len(),"pages":output.pages,"warning_count":output.warnings.len(),"warnings":output.warnings}));
    }
    let mut budget = scene::SceneBudget::default();
    let scenes = if ext == "pdf" && page.is_none() {
        scene::foreground_pages_budgeted(&s.document, options, &mut budget).map_err(operation)?
    } else {
        vec![
            scene::page_budgeted(
                &s.document,
                page.map(Ok).unwrap_or_else(|| scene::default_page_index(&s.document)).map_err(operation)?,
                options,
                &mut budget,
            )
            .map_err(operation)?,
        ]
    };
    let first = scenes.first().ok_or_else(|| operation("no foreground page"))?;
    let bytes = match ext.as_str() {
        "png" => {
            let image = raster::render(first, options).map_err(operation)?;
            let mut buffer = std::io::Cursor::new(Vec::new());
            image.write_to(&mut buffer, image::ImageFormat::Png).map_err(operation)?;
            buffer.into_inner()
        }
        "svg" => svg::render(first, options).map_err(operation)?.into_bytes(),
        "pdf" => pdf::render(&scenes, options).map_err(operation)?,
        _ => return Err(operation("unsupported export extension")),
    };
    atomic_write(path, &bytes)?;
    let mut warnings: Vec<_> = scenes.iter().flat_map(|s| s.warnings.iter().cloned()).take(1000).collect();
    crate::recovery::unique(&mut warnings);
    let format = match ext.as_str() {
        "svg" => svg::warnings(first, options),
        "pdf" => pdf::warnings(&scenes),
        _ => Vec::new(),
    };
    // These come last, so make room for them.
    warnings.truncate(1000usize.saturating_sub(format.len()));
    warnings.extend(format.into_iter().take(1000));
    crate::recovery::unique(&mut warnings);
    Ok(json!({"bytes":bytes.len(),"pages":scenes.len(),"warning_count":warnings.len(),"warnings":warnings}))
}
struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}
/// Publish fully encoded bytes through a sibling temporary file, sync and rename.
/// Existing destination permissions are preserved; new files use the process's normal
/// creation permissions. A destination symlink is replaced, leaving its target untouched.
/// A failure before rename leaves the destination intact and removes the temporary file.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let parent = path.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or_else(|| Path::new("."));
    if path.file_name().is_none() {
        return Err(operation("missing output file name"));
    }
    let permissions = match std::fs::metadata(path) {
        Ok(metadata) => Some(metadata.permissions()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(operation(e)),
    };
    for _ in 0..16 {
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let temp = parent.join(format!(".misterdiagram-{}-{n}.tmp", std::process::id()));
        let mut open = std::fs::OpenOptions::new();
        open.write(true).create_new(true);
        let mut file = match open.open(&temp) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(operation(e)),
        };
        let temporary = Temporary(temp);
        file.write_all(bytes).map_err(operation)?;
        if let Some(permissions) = &permissions {
            file.set_permissions(permissions.clone()).map_err(operation)?;
        }
        file.sync_all().map_err(operation)?;
        drop(file);
        std::fs::rename(&temporary.0, path).map_err(operation)?;
        return Ok(());
    }
    Err(operation("could not reserve an output temporary file"))
}
