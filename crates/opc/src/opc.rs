//! Open Packaging Conventions: the zip container, part names, relationships and content types.

use std::collections::HashMap;
use std::io::{Cursor, Read, Write};

use crate::OpcError;
use crate::xml::{self, A, W};

/// Largest single part we decompress (media included).
pub const MAX_PART: u64 = 512 * 1024 * 1024;
/// Largest XML part we parse.
pub const MAX_XML_PART: usize = 96 * 1024 * 1024;
/// Total decompressed bytes accepted for one package.
pub const MAX_TOTAL: u64 = 2 * 1024 * 1024 * 1024;
/// Maximum number of zip entries.
pub const MAX_ENTRIES: usize = 50_000;

pub const NS_A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
pub const NS_R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
pub const NS_P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
pub const NS_C: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
pub const NS_MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
pub const NS_P14: &str = "http://schemas.microsoft.com/office/powerpoint/2010/main";
pub const NS_P15: &str = "http://schemas.microsoft.com/office/powerpoint/2012/main";
pub const NS_P159: &str = "http://schemas.microsoft.com/office/powerpoint/2015/09/main";
pub const NS_A14: &str = "http://schemas.microsoft.com/office/drawing/2010/main";

pub const RT_BASE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";
pub const RT_MEDIA: &str = "http://schemas.microsoft.com/office/2007/relationships/media";
pub const RT_CORE: &str = "http://schemas.openxmlformats.org/package/2006/relationships/metadata/core-properties";

/// The files of a package, keyed by normalised part name (no leading slash, lowercase).
pub struct Package {
    parts: HashMap<String, (String, std::sync::Arc<Vec<u8>>)>,
    content_types: std::sync::OnceLock<Option<ContentTypes>>,
}

// ZipError's Display hides the underlying I/O cause. Preserve it for damaged archives.
fn zip_error(context: &str, error: zip::result::ZipError) -> OpcError {
    let cause = match error {
        zip::result::ZipError::Io(cause) => cause.to_string(),
        other => other.to_string(),
    };
    OpcError::InvalidPackage(format!("{context}: {cause}"))
}

/// The compound-file signature every legacy binary Visio file (.vsd, .vss, .vst) starts with.
/// https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/9d33df18-7aee-4a4e-b4f6-5a01e5aea5a1
const OLE_SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
/// Bytes of the file head examined when the container does not open: enough for an XML
/// declaration and its root element name.
pub const CONTAINER_HEAD: usize = 256;

/// Explain, from its first bytes, a file that the ZIP reader has already refused: an HTML page
/// saved as .vsdx, a legacy binary Visio file, an empty file. `None` when the head carries a ZIP
/// signature, so the archive error itself is the explanation. Consulted only after the ZIP open
/// has failed: a ZIP with a leading stub still opens as before, since the reader locates the
/// directory from the end of the file.
/// https://pkware.cachefly.net/webdocs/casestudies/APPNOTE.TXT
pub fn container_error(head: &[u8]) -> Option<String> {
    if head.is_empty() {
        return Some("not a Visio package: the file is empty".into());
    }
    if head.starts_with(b"PK") {
        return None;
    }
    if head.starts_with(&OLE_SIGNATURE) {
        return Some("legacy binary Visio file (.vsd, .vss or .vst) is not supported: open it in Visio and save it as .vsdx or .vssx".into());
    }
    let shown: String = head.iter().take(32).flat_map(|b| std::ascii::escape_default(*b)).map(char::from).collect();
    let more = if head.len() > 32 { "..." } else { "" };
    let lower = String::from_utf8_lossy(head).to_ascii_lowercase();
    let hint = if ["<!doctype", "<html", "<!--", "<head", "<script"].iter().any(|tag| lower.contains(tag)) {
        " (looks like HTML)"
    } else if lower.contains("<visiodocument") {
        " (a Visio 2003 XML drawing, .vdx, which is not supported)"
    } else if lower.contains("<?xml") {
        " (looks like XML)"
    } else if lower.starts_with("%pdf") {
        " (a PDF)"
    } else {
        ""
    };
    Some(format!("not a Visio package: file starts with \"{shown}{more}\"{hint}"))
}

impl Package {
    pub fn open(bytes: &[u8]) -> Result<Self, OpcError> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| match container_error(&bytes[..bytes.len().min(CONTAINER_HEAD)]) {
            Some(message) => OpcError::NotPackage(message),
            None => zip_error("ZIP directory", e),
        })?;
        if zip.len() > MAX_ENTRIES {
            return Err(OpcError::InvalidPackage(format!("too many entries ({})", zip.len())));
        }
        let mut parts = HashMap::new();
        let mut total: u64 = 0;
        for i in 0..zip.len() {
            let mut f = zip.by_index(i).map_err(|e| zip_error("ZIP entry", e))?;
            if f.is_dir() {
                continue;
            }
            let name = f.name().map_err(|e| zip_error("ZIP entry", e))?.trim_start_matches('/').to_string();
            let declared = f.size();
            if declared > MAX_PART {
                return Err(OpcError::InvalidPackage(format!("oversized part {name} ({declared} bytes)")));
            }
            if declared > MAX_TOTAL.saturating_sub(total) {
                return Err(OpcError::InvalidPackage("total size cap exceeded".into()));
            }
            let mut data = Vec::with_capacity(declared.min(16 * 1024 * 1024) as usize);
            let cap = MAX_PART.min(MAX_TOTAL.saturating_sub(total));
            match (&mut f).take(cap.saturating_add(1)).read_to_end(&mut data) {
                Ok(_) if data.len() as u64 > cap => {
                    return Err(OpcError::InvalidPackage(format!("part {name} exceeds size limits")));
                }
                Ok(_) => {}
                Err(e) => {
                    return Err(OpcError::InvalidPackage(format!("cannot read ZIP part {name}: {e}")));
                }
            }
            total = total.saturating_add(data.len() as u64);
            if parts.insert(name.to_ascii_lowercase(), (name, std::sync::Arc::new(data))).is_some() {
                return Err(OpcError::InvalidPackage("duplicate part name".into()));
            }
        }
        Ok(Package { parts, content_types: std::sync::OnceLock::new() })
    }
    /// Parts in deterministic original-name order.
    pub fn parts(&self) -> Vec<(&str, &[u8])> {
        let mut p: Vec<_> = self.parts.values().map(|(n, d)| (n.as_str(), d.as_slice())).collect();
        p.sort_unstable_by_key(|(n, _)| *n);
        p
    }
    /// Transfer decompressed buffers without duplicating their allocations.
    pub fn into_parts(self) -> impl Iterator<Item = (String, Vec<u8>)> {
        self.parts.into_values().map(|(name, data)| (name, std::sync::Arc::unwrap_or_clone(data)))
    }
    /// Transfer shared immutable package buffers to the admitted reader model.
    pub fn into_shared_parts(self) -> impl Iterator<Item = (String, std::sync::Arc<Vec<u8>>)> {
        self.parts.into_values()
    }
    pub fn shared(&self, name: &str) -> Option<std::sync::Arc<Vec<u8>>> {
        self.parts.get(&norm(name)).map(|(_, data)| data.clone())
    }
    /// Admit a serialized part map with the same entry and byte bounds as ZIP input.
    /// https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx
    pub fn from_shared_parts(files: impl IntoIterator<Item = (String, std::sync::Arc<Vec<u8>>)>) -> Result<Self, OpcError> {
        let mut parts = HashMap::new();
        let mut total = 0u64;
        for (name, data) in files {
            if parts.len() >= MAX_ENTRIES {
                return Err(OpcError::InvalidPackage("too many entries".into()));
            }
            let name = name.trim_start_matches('/').to_string();
            let size = data.len() as u64;
            if size > MAX_PART {
                return Err(OpcError::InvalidPackage(format!("oversized part {name} ({size} bytes)")));
            }
            total = total.checked_add(size).filter(|n| *n <= MAX_TOTAL).ok_or_else(|| OpcError::InvalidPackage("total size cap exceeded".into()))?;
            if parts.insert(name.to_ascii_lowercase(), (name, data)).is_some() {
                return Err(OpcError::InvalidPackage("duplicate part name".into()));
            }
        }
        Ok(Self { parts, content_types: std::sync::OnceLock::new() })
    }
    /// Validate the Visio document relationship and main part content type.
    /// Reference: <https://learn.microsoft.com/en-us/office/client-developer/visio/introduction-to-the-visio-file-formatvsdx>.
    pub fn validate_visio(&self) -> Result<(), OpcError> {
        let invalid = |m: &str| OpcError::InvalidPackage(m.into());
        let ct = self.xml("[Content_Types].xml").ok_or_else(|| invalid("missing or invalid content types"))?;
        if !root_is(&ct.root, "Types", "http://schemas.openxmlformats.org/package/2006/content-types") {
            return Err(invalid("invalid content types root"));
        }
        let rel_doc = self.xml("_rels/.rels").ok_or_else(|| invalid("missing or invalid root relationships"))?;
        if !root_is(&rel_doc.root, "Relationships", "http://schemas.openxmlformats.org/package/2006/relationships") {
            return Err(invalid("invalid relationships root"));
        }
        let rels = self.rels("");
        let rel = rels
            .items
            .iter()
            .find(|r| r.type_uri == "http://schemas.microsoft.com/visio/2010/relationships/document" && !r.external)
            .ok_or_else(|| invalid("missing Visio document relationship"))?;
        let kind = self.content_type(&rel.target).ok_or_else(|| invalid("missing main content type"))?;
        if !matches!(
            kind.as_str(),
            "application/vnd.ms-visio.drawing.main+xml"
                | "application/vnd.ms-visio.stencil.main+xml"
                | "application/vnd.ms-visio.template.main+xml"
                | "application/vnd.ms-visio.drawing.macroEnabled.main+xml"
                | "application/vnd.ms-visio.stencil.macroEnabled.main+xml"
                | "application/vnd.ms-visio.template.macroEnabled.main+xml"
        ) {
            return Err(invalid("not a supported Visio package"));
        }
        let doc = self.xml(&rel.target).ok_or_else(|| invalid("missing or invalid Visio document part"))?;
        // MS-VSDX Cell_Type documents the earlier core namespace, retained by shipped
        // ENTITY and OBJREL stencils. Accept these two exact namespaces only.
        // https://learn.microsoft.com/en-us/openspecs/sharepoint_protocols/ms-vsdx/6f23bcc4-af93-4023-a380-3e78a228e166
        if !root_is(&doc.root, "VisioDocument", "http://schemas.microsoft.com/office/visio/2012/main")
            && !root_is(&doc.root, "VisioDocument", "http://schemas.microsoft.com/office/visio/2011/1/core")
        {
            return Err(invalid("invalid Visio document root"));
        }
        Ok(())
    }
    pub fn get(&self, name: &str) -> Option<&[u8]> {
        self.parts.get(&norm(name)).map(|(_, d)| d.as_slice())
    }
    /// Parse an XML part.
    pub fn xml(&self, name: &str) -> Option<xml::Doc> {
        let b = self.get(name)?;
        if b.len() > MAX_XML_PART {
            log::warn!("opc: XML part {name} too large");
            return None;
        }
        match xml::parse(b) {
            Ok(d) => Some(d),
            Err(e) => {
                log::warn!("opc: {name}: {e}");
                None
            }
        }
    }
    /// Relationships of a part (`ppt/slides/slide1.xml` → `ppt/slides/_rels/slide1.xml.rels`).
    pub fn rels(&self, part: &str) -> Rels {
        let rp = rels_path(part);
        let Some(doc) = self.xml(&rp) else { return Rels::default() };
        let base = dir_of(part);
        let mut out = Rels::default();
        for r in doc.root.children_named("Relationship") {
            let (Some(id), Some(ty), Some(target)) = (r.attr("Id"), r.attr("Type"), r.attr("Target")) else { continue };
            let external = r.attr("TargetMode").is_some_and(|m| m.eq_ignore_ascii_case("external"));
            let target = if external { target.to_string() } else { resolve(&base, target) };
            out.items.push(Rel {
                type_uri: ty.to_string(),
                id: id.to_string(),
                kind: ty.rsplit('/').next().unwrap_or(ty).to_string(),
                target,
                external,
            });
        }
        out
    }
    /// Content types: (extension defaults, part overrides).
    pub fn content_type(&self, part: &str) -> Option<String> {
        let types = self
            .content_types
            .get_or_init(|| {
                let doc = self.xml("[Content_Types].xml")?;
                let mut types = ContentTypes::default();
                for o in doc.root.children_named("Override") {
                    if let (Some(name), Some(kind)) = (o.attr("PartName"), o.attr("ContentType")) {
                        types.overrides.insert(norm(name), kind.to_string());
                    }
                }
                for d in doc.root.children_named("Default") {
                    if let (Some(ext), Some(kind)) = (d.attr("Extension"), d.attr("ContentType")) {
                        types.defaults.insert(ext.to_ascii_lowercase(), kind.to_string());
                    }
                }
                Some(types)
            })
            .as_ref()?;
        types.overrides.get(&norm(part)).or_else(|| types.defaults.get(&part.rsplit('.').next().unwrap_or("").to_ascii_lowercase())).cloned()
    }
    pub fn original_name(&self, name: &str) -> Option<&str> {
        self.parts.get(&norm(name)).map(|(n, _)| n.as_str())
    }
}

#[derive(Default)]
struct ContentTypes {
    defaults: HashMap<String, String>,
    overrides: HashMap<String, String>,
}

fn root_is(el: &xml::El, local: &str, namespace: &str) -> bool {
    let declaration = match el.name.split_once(':') {
        Some((prefix, _)) => format!("xmlns:{prefix}"),
        None => "xmlns".to_string(),
    };
    el.is(local) && el.attrs.iter().any(|(key, value)| key == &declaration && value == namespace)
}

#[derive(Clone, Debug, Default)]
pub struct Rel {
    /// Complete relationship type URI, retained for identity checks.
    pub type_uri: String,
    pub id: String,
    /// Last segment of the relationship type (`slide`, `image`, `media`…).
    pub kind: String,
    /// Absolute part name for internal targets; the URL for external ones.
    pub target: String,
    pub external: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Rels {
    pub items: Vec<Rel>,
}

impl Rels {
    pub fn get(&self, id: &str) -> Option<&Rel> {
        self.items.iter().find(|r| r.id == id)
    }
    pub fn target(&self, id: &str) -> Option<&str> {
        self.get(id).map(|r| r.target.as_str())
    }
    pub fn first_of(&self, kind: &str) -> Option<&Rel> {
        self.items.iter().find(|r| r.kind == kind)
    }
    pub fn all_of<'a>(&'a self, kind: &'a str) -> impl Iterator<Item = &'a Rel> + 'a {
        self.items.iter().filter(move |r| r.kind == kind)
    }
}

pub fn norm(name: &str) -> String {
    name.trim_start_matches('/').replace('\\', "/").to_ascii_lowercase()
}

pub fn dir_of(part: &str) -> String {
    let p = part.trim_start_matches('/');
    match p.rfind('/') {
        Some(i) => p.get(..i).unwrap_or("").to_string(),
        None => String::new(),
    }
}

pub fn file_of(part: &str) -> &str {
    part.rsplit('/').next().unwrap_or(part)
}

pub fn rels_path(part: &str) -> String {
    let p = part.trim_start_matches('/');
    let dir = dir_of(p);
    let file = file_of(p);
    if dir.is_empty() { format!("_rels/{file}.rels") } else { format!("{dir}/_rels/{file}.rels") }
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        let c = b.get(i).copied().unwrap_or(0);
        if c == b'%'
            && let Some(h) = b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(h);
            i += 3;
            continue;
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Resolve a relative target against a base directory into a part name.
pub fn resolve(base: &str, target: &str) -> String {
    let target = percent_decode(target);
    let target = target.split('#').next().unwrap_or("");
    let mut segs: Vec<&str> = if target.starts_with('/') { vec![] } else { base.split('/').filter(|s| !s.is_empty()).collect() };
    for s in target.split('/') {
        match s {
            "" | "." => {}
            ".." => {
                segs.pop();
            }
            s => segs.push(s),
        }
    }
    segs.join("/")
}

/// Relative target from the directory of `from` to part `to` (both absolute part names).
pub fn relative(from: &str, to: &str) -> String {
    let fd_s = dir_of(from);
    let fd: Vec<&str> = fd_s.split('/').filter(|s| !s.is_empty()).collect();
    let td_s = dir_of(to);
    let td: Vec<&str> = td_s.split('/').filter(|s| !s.is_empty()).collect();
    let common = fd.iter().zip(td.iter()).take_while(|(a, b)| a == b).count();
    let mut out = String::new();
    for _ in common..fd.len() {
        out.push_str("../");
    }
    for s in td.iter().skip(common) {
        out.push_str(s);
        out.push('/');
    }
    out.push_str(file_of(to));
    out
}

// ---------------------------------------------------------------------------------------------
// Writing

/// Relationships being built for one part.
#[derive(Default)]
pub struct RelsOut {
    pub items: Vec<(String, String, String, bool)>,
    /// First item with each type, target and mode.
    seen: std::collections::HashMap<(String, String, bool), usize>,
}

impl RelsOut {
    /// Add (or reuse) a relationship; `kind` is a full type URI or a suffix of the standard base.
    pub fn add(&mut self, kind: &str, target: &str, external: bool) -> String {
        let ty = if kind.starts_with("http") { kind.to_string() } else { format!("{RT_BASE}{kind}") };
        let key = (ty, target.to_string(), external);
        if let Some((id, ..)) = self.seen.get(&key).and_then(|i| self.items.get(*i)) {
            return id.clone();
        }
        self.add_new(&key.0, target, external)
    }
    /// Always add a new relationship even if an identical one exists.
    pub fn add_new(&mut self, kind: &str, target: &str, external: bool) -> String {
        let ty = if kind.starts_with("http") { kind.to_string() } else { format!("{RT_BASE}{kind}") };
        let id = format!("rId{}", self.items.len() + 1);
        self.seen.entry((ty.clone(), target.to_string(), external)).or_insert(self.items.len());
        self.items.push((id.clone(), ty, target.to_string(), external));
        id
    }
    pub fn to_xml(&self) -> Vec<u8> {
        let mut w = W::new();
        w.open("Relationships", A::new().a("xmlns", "http://schemas.openxmlformats.org/package/2006/relationships"));
        for (id, ty, target, ext) in &self.items {
            let mut a = A::new().a("Id", id).a("Type", ty).a("Target", target);
            if *ext {
                a = a.a("TargetMode", "External");
            }
            w.empty("Relationship", a);
        }
        w.close("Relationships");
        w.finish()
    }
}

/// A package being written.
pub struct PackageOut {
    files: Vec<(String, Vec<u8>, bool)>,
    defaults: Vec<(String, String)>,
    overrides: Vec<(String, String)>,
}

impl Default for PackageOut {
    fn default() -> Self {
        PackageOut {
            files: vec![],
            defaults: vec![
                ("rels".into(), "application/vnd.openxmlformats-package.relationships+xml".into()),
                ("xml".into(), "application/xml".into()),
            ],
            overrides: vec![],
        }
    }
}

impl PackageOut {
    /// Add an XML part with its content type override.
    pub fn xml_part(&mut self, name: &str, content_type: &str, data: Vec<u8>) {
        self.overrides.push((format!("/{name}"), content_type.to_string()));
        self.files.push((name.to_string(), data, true));
    }
    pub fn rels(&mut self, part: &str, rels: &RelsOut) {
        if rels.items.is_empty() {
            return;
        }
        self.files.push((rels_path(part), rels.to_xml(), true));
    }
    /// Add a binary part; its extension gets a Default content type.
    pub fn binary(&mut self, name: &str, content_type: &str, data: Vec<u8>) {
        let ext = name.rsplit('.').next().unwrap_or("bin").to_ascii_lowercase();
        if !self.defaults.iter().any(|(e, _)| *e == ext) {
            self.defaults.push((ext, content_type.to_string()));
        } else if !self.defaults.iter().any(|(e, c)| *e == ext && c == content_type) {
            self.overrides.push((format!("/{name}"), content_type.to_string()));
        }
        self.files.push((name.to_string(), data, false));
    }
    pub fn finish(self) -> Result<Vec<u8>, OpcError> {
        let mut ct = W::new();
        ct.open("Types", A::new().a("xmlns", "http://schemas.openxmlformats.org/package/2006/content-types"));
        for (e, c) in &self.defaults {
            ct.empty("Default", A::new().a("Extension", e).a("ContentType", c));
        }
        for (p, c) in &self.overrides {
            ct.empty("Override", A::new().a("PartName", p).a("ContentType", c));
        }
        ct.close("Types");
        let mut zw = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let deflate = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        let stored = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
        let err = |e: &dyn std::fmt::Display| OpcError::Write(e.to_string());
        zw.start_file("[Content_Types].xml", deflate).map_err(|e| err(&e))?;
        zw.write_all(&ct.finish()).map_err(|e| err(&e))?;
        for (name, data, compress) in &self.files {
            let large = data.len() as u64 >= u32::MAX as u64 / 2;
            let opts = if *compress { deflate } else { stored }.large_file(large);
            zw.start_file(name.as_str(), opts).map_err(|e| err(&e))?;
            zw.write_all(data).map_err(|e| err(&e))?;
        }
        let cur = zw.finish().map_err(|e| err(&e))?;
        Ok(cur.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn damaged_zip_keeps_archive_context_and_underlying_io_cause() {
        let error =
            zip_error("ZIP directory", zip::result::ZipError::Io(std::io::Error::new(std::io::ErrorKind::UnexpectedEof, "truncated directory")));
        assert!(error.to_string().contains("ZIP directory: truncated directory"));
        for bytes in [b"PK".as_slice(), b"PK\x05\x06\x00\x00".as_slice()] {
            let Err(error) = Package::open(bytes) else { panic!("truncated ZIP accepted") };
            assert!(error.to_string().contains("ZIP directory:"));
        }
    }
    #[test]
    fn malformed_zip_headers_keep_context_and_bounded_messages() {
        let mut archive = zip::ZipWriter::new(Cursor::new(Vec::new()));
        archive.start_file("a".repeat(4096), zip::write::SimpleFileOptions::default()).unwrap();
        archive.write_all(b"original synthetic contents").unwrap();
        let mut bytes = archive.finish().unwrap().into_inner();
        // Keep the directory and long name intact, but invalidate the local header.
        bytes[0] = b'X';
        let Err(error) = Package::open(&bytes) else { panic!("invalid ZIP local header accepted") };
        let message = error.to_string();
        assert!(message.starts_with("invalid OPC package: ZIP entry:"), "{message}");
        assert!(message.len() <= 512, "{} bytes", message.len());
        for bytes in [b"PK".as_slice(), b"PK\x05\x06\x00\x00".as_slice()] {
            let Err(error) = Package::open(bytes) else { panic!("truncated ZIP accepted") };
            let message = error.to_string();
            assert!(message.starts_with("invalid OPC package: ZIP directory:"), "{message}");
            assert!(message.len() <= 512, "{} bytes", message.len());
        }
    }
    #[test]
    fn non_zip_input_is_described_from_its_head() {
        let html = b"\r\n\r\n<!-- Copyright (C) Microsoft Corporation. All rights reserved. -->";
        let Err(error) = Package::open(html) else { panic!("HTML accepted") };
        let text = error.to_string();
        assert_eq!(text, "not a Visio package: file starts with \"\\r\\n\\r\\n<!-- Copyright (C) Microsoft...\" (looks like HTML)");
        // The literal MS-CFB signature, not the constant under test, so a corrupted constant fails here.
        let mut ole = vec![0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
        ole.extend_from_slice(&[0; 504]);
        assert_eq!(&ole[..8], &OLE_SIGNATURE);
        let Err(error) = Package::open(&ole) else { panic!("compound file accepted") };
        assert!(error.to_string().starts_with("legacy binary Visio file (.vsd, .vss or .vst) is not supported"));
        let Err(error) = Package::open(b"") else { panic!("empty file accepted") };
        assert_eq!(error.to_string(), "not a Visio package: the file is empty");
        assert_eq!(container_error(b"\x00\x01\xff\"\\"), Some("not a Visio package: file starts with \"\\x00\\x01\\xff\\\"\\\\\"".into()));
        assert_eq!(container_error(b"%PDF-1.7"), Some("not a Visio package: file starts with \"%PDF-1.7\" (a PDF)".into()));
        assert!(container_error(&[b'x'; 40]).is_some_and(|m| m.ends_with("xxxx...\"")));
        let vdx =
            b"<?xml version=\"1.0\" encoding=\"utf-8\"?><VisioDocument metric='0' version='11' xmlns='http://schemas.microsoft.com/visio/2003/core'>";
        assert!(container_error(vdx).is_some_and(|m| m.ends_with("(a Visio 2003 XML drawing, .vdx, which is not supported)")));
        assert!(container_error(b"<?xml version=\"1.0\"?><svg/>").is_some_and(|m| m.ends_with("\" (looks like XML)")));
        assert_eq!(container_error(b"PK\x05\x06"), None);
        assert_eq!(container_error(b"PK"), None);
    }
    #[test]
    fn path_resolution() {
        assert_eq!(resolve("ppt/slides", "../media/image1.png"), "ppt/media/image1.png");
        assert_eq!(resolve("ppt", "slides/slide1.xml"), "ppt/slides/slide1.xml");
        assert_eq!(resolve("ppt/slides", "/ppt/media/a%20b.png"), "ppt/media/a b.png");
        assert_eq!(resolve("", "../../../x.xml"), "x.xml");
        assert_eq!(rels_path("ppt/presentation.xml"), "ppt/_rels/presentation.xml.rels");
        assert_eq!(rels_path("[Content_Types].xml"), "_rels/[Content_Types].xml.rels");
        assert_eq!(relative("ppt/slides/slide1.xml", "ppt/media/image1.png"), "../media/image1.png");
        assert_eq!(relative("ppt/presentation.xml", "ppt/slides/slide1.xml"), "slides/slide1.xml");
        assert_eq!(relative("ppt/slides/slide1.xml", "ppt/slides/slide2.xml"), "slide2.xml");
    }
}

#[cfg(test)]
mod shared_parts_tests {
    use super::*;
    use std::sync::Arc;
    #[test]
    fn shared_parts_reject_hostile_duplicate_names_and_entry_count() {
        let bytes = Arc::new(vec![1]);
        assert!(Package::from_shared_parts(vec![("A".into(), bytes.clone()), ("/a".into(), bytes.clone())]).is_err());
        assert!(Package::from_shared_parts((0..=MAX_ENTRIES).map(|i| (format!("part{i}"), bytes.clone()))).is_err());
        let package = Package::from_shared_parts(vec![("original.bin".into(), bytes.clone())]).unwrap();
        assert!(Arc::ptr_eq(&package.shared("original.bin").unwrap(), &bytes));
        assert_eq!(package.get("original.bin"), Some(&[1][..]));
    }
}
