//! Atomic session batches retain every strict write/re-import boundary.
use crate::{Result, Session, operation, params_size};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
/// The document a set of names was true of, and which of them named an existing shape in it.
struct Point<'a> {
    document: std::sync::Weak<misterdiagram_model::Document>,
    /// The point one command of this batch made this one from.
    parent: Option<usize>,
    live: BTreeSet<&'a str>,
}
/// Names given in one batch. A shape ID is unique only on its page and only while the shape
/// exists, so a name keeps the page's stable ID and works only in documents known to hold its
/// shape. Undo and redo go back to a document, and so to the names that worked in it.
struct References<'a> {
    /// Shape ID and page ID; no page for page.add, which returns a page ID.
    names: BTreeMap<&'a str, (u32, Option<u32>)>,
    points: Vec<Point<'a>>,
    current: usize,
}
impl<'a> References<'a> {
    fn new(session: &Session) -> Self {
        let document = std::sync::Arc::downgrade(&session.document);
        Self { names: BTreeMap::new(), points: vec![Point { document, parent: None, live: BTreeSet::new() }], current: 0 }
    }
    fn insert(&mut self, name: &'a str, id: u32, page: Option<u32>) {
        self.names.insert(name, (id, page));
        if page.is_some()
            && let Some(point) = self.points.get_mut(self.current)
        {
            point.live.insert(name);
        }
    }
    fn lookup(&self, name: &str, session: &Session, page: Option<u32>) -> Result<Value> {
        let (id, owner) = self.names.get(name).ok_or_else(|| operation(format!("unknown batch reference ${name}")))?;
        let owner = owner.filter(|_| self.points.get(self.current).is_some_and(|p| p.live.contains(name)));
        let Some(owner) = owner else {
            return Err(operation(format!("batch reference ${name} does not name a shape that still exists")));
        };
        // An invalid page parameter is reported by the command itself.
        if page.is_some_and(|page| page != owner) {
            let ordinal = session.document.pages.iter().position(|p| p.id == owner).and_then(|i| session.document.page_ordinal(i));
            let hint = ordinal.map(|n| format!("; it is on page {n}, so pass page: {n}")).unwrap_or_default();
            return Err(operation(format!("batch reference ${name} is not on this command's page{hint}")));
        }
        Ok(Value::from(*id))
    }
    /// Names that work now and whose shape is also in the session's document.
    fn surviving(&self, session: &Session) -> BTreeSet<&'a str> {
        let mut pages = BTreeMap::<u32, BTreeSet<u32>>::new();
        let live = self.points.get(self.current).map(|p| p.live.clone()).unwrap_or_default();
        live.into_iter()
            .filter(|name| {
                let Some((id, Some(page))) = self.names.get(name) else { return false };
                let ids = pages.entry(*page).or_insert_with(|| {
                    let mut ids = BTreeSet::new();
                    let mut pending: Vec<_> = session.document.pages.iter().filter(|p| p.id == *page).flat_map(|p| &p.shapes).collect();
                    while let Some(shape) = pending.pop() {
                        ids.insert(shape.id);
                        pending.extend(&shape.shapes);
                    }
                    ids
                });
                ids.contains(id)
            })
            .collect()
    }
    /// Follow the document one command produced or, for undo and redo, returned to.
    fn advance(&mut self, session: &Session, command: &str) {
        let same = |p: &Point<'_>| std::ptr::eq(p.document.as_ptr(), std::sync::Arc::as_ptr(&session.document));
        if self.points.get(self.current).is_some_and(same) {
            return;
        }
        let history = matches!(command, "edit.undo" | "edit.redo");
        if history && let Some(target) = self.points.iter().position(same) {
            let from = |a: usize, b: usize| self.points.get(a).is_some_and(|p| p.parent == Some(b));
            // One command apart, an ID in both documents is one shape. Farther apart it may not be.
            if from(target, self.current) || from(self.current, target) {
                let survivors = self.surviving(session);
                if let Some(point) = self.points.get_mut(target) {
                    point.live.extend(survivors);
                }
            }
            self.current = target;
            return;
        }
        // Undo or redo beyond this batch, or another file: nothing ties its shapes to the names.
        let (parent, live) = if history || matches!(command, "file.new" | "file.open") {
            (None, BTreeSet::new())
        } else {
            (Some(self.current), self.surviving(session))
        };
        self.points.push(Point { document: std::sync::Arc::downgrade(&session.document), parent, live });
        self.current = self.points.len() - 1;
    }
}
/// The command that runs and its parameters, looking through `engine.execute`.
fn effective<'a>(command: &'a str, params: &'a Value) -> (&'a str, &'a Value) {
    match params.get("command").and_then(Value::as_str) {
        Some(inner) if command == "engine.execute" => (inner, params.get("params").unwrap_or(&Value::Null)),
        _ => (command, params),
    }
}
// References are command-surface state only, never document cells or metadata.
fn reference_name(item: &Value) -> Result<Option<&str>> {
    item.get("as")
        .map(|v| {
            v.as_str()
                .filter(|name| {
                    !name.is_empty() && name.len() <= 64 && name.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-' | b'.'))
                })
                .ok_or_else(|| operation("as requires a name of 1 through 64 ASCII letters, digits, underscore, hyphen or dot"))
        })
        .transpose()
}
fn resolve(value: &mut Value, shape_id: bool, find: &dyn Fn(&str) -> Result<Value>, depth: usize) -> Result<()> {
    if depth > 64 {
        return Err(operation("batch reference nesting limit"));
    }
    match value {
        Value::String(text) => {
            if shape_id {
                if let Some(name) = text.strip_prefix('$') {
                    *value = find(name)?;
                }
            } else if let Some(literal) = text.strip_prefix("$$") {
                *text = format!("${literal}");
            }
        }
        Value::Array(items) => {
            for item in items {
                resolve(item, shape_id, find, depth + 1)?;
            }
        }
        Value::Object(items) => {
            for (key, item) in items {
                let is_id = matches!(key.as_str(), "id" | "source" | "target" | "root" | "hub" | "from" | "to" | "ids" | "spokes" | "edges");
                resolve(item, is_id, find, depth + 1)?;
            }
        }
        _ => {}
    }
    Ok(())
}
impl Session {
    fn stencil_inventory_changed(&self, other: &Self) -> bool {
        self.stencils.len() != other.stencils.len()
            || self.stencils.iter().zip(&other.stencils).any(|(a, b)| !std::sync::Arc::ptr_eq(&a.document, &b.document))
    }

    /// Execute in order, roll back the entire session on failure, or retain one
    /// undo snapshot on success. File outputs already published by commands are
    /// external side effects and are not reverted by session rollback.
    /// https://learn.microsoft.com/en-us/office/vba/api/visio.application.beginundoscope
    /// https://learn.microsoft.com/en-us/office/vba/api/visio.application.endundoscope
    pub fn execute_batch(&mut self, params: &Value) -> Result<Value> {
        params_size(params)?;
        if self.editing {
            return Err(operation("batch cannot run inside an edit"));
        }
        if params.as_object().is_none_or(|p| p.len() != 1) {
            return Err(operation("batch requires only commands"));
        }
        let commands = params
            .get("commands")
            .and_then(Value::as_array)
            .filter(|v| !v.is_empty() && v.len() <= 1024)
            .ok_or_else(|| operation("batch requires 1 through 1024 commands"))?;
        let mut candidate = self.clone();
        let reservations = self.retained_documents().into_iter().cloned().collect::<Vec<_>>();
        let mut results = Vec::new();
        let mut output_bytes = 0usize;
        let mut references = References::new(&candidate);
        for (index, item) in commands.iter().enumerate() {
            let result = (|| {
                params_size(item)?;
                if item.as_object().is_none_or(|p| p.keys().any(|k| k != "command" && k != "params" && k != "as")) {
                    return Err(operation("batch item requires command and optional params/as"));
                }
                let command = crate::edit::name(item, "command")?;
                if command == "engine.batch"
                    || (command == "engine.execute"
                        && item.get("params").and_then(|p| p.get("command")).and_then(Value::as_str) == Some("engine.batch"))
                {
                    return Err(operation("nested batches are not supported; combine commands in one batch"));
                }
                let alias = reference_name(item)?;
                if alias.is_some_and(|name| references.names.contains_key(name)) {
                    return Err(operation("duplicate batch reference name"));
                }
                let mut params = item.get("params").cloned().unwrap_or_else(|| json!({}));
                let (target, args) = effective(command, &params);
                let target = target.to_owned();
                let page = crate::edit::page_index(&candidate, args).ok().and_then(|i| candidate.document.pages.get(i)).map(|p| p.id);
                resolve(&mut params, false, &|name| references.lookup(name, &candidate, page), 0)?;
                candidate.read_reservations = reservations.clone();
                candidate.stencil_reservations = self.retained_stencils();
                let result = candidate.execute(command, &params)?;
                references.advance(&candidate, &target);
                #[cfg(any(test, feature = "test-panic-injection"))]
                if index == 1 {
                    crate::guard::inject("batch-orchestration");
                }
                if let Some(name) = alias {
                    let id = result
                        .get("id")
                        .and_then(Value::as_u64)
                        .and_then(|id| u32::try_from(id).ok())
                        .ok_or_else(|| operation("named batch command did not return an id"))?;
                    // page.add returns a page ID; every other returned id is a shape on the command's page.
                    references.insert(name, id, page.filter(|_| target != "page.add"));
                }
                output_bytes = output_bytes.saturating_add(serde_json::to_vec(&result).map_err(operation)?.len());
                if output_bytes > 1024 * 1024 {
                    return Err(operation("batch result byte limit; use fewer batch commands or cells/sections filters"));
                }
                Ok(result)
            })();
            match result {
                Ok(value) => results.push(value),
                Err(error) => {
                    if matches!(error, crate::EngineError::Internal(..)) {
                        return Err(error);
                    }
                    self.observe_external_save(&candidate);
                    let hint = if error.to_string().contains("retained") && self.stencil_inventory_changed(&candidate) {
                        "; opening stencils in their own call avoids inventory rollback retention"
                    } else {
                        ""
                    };
                    return Err(operation(format!("batch command index {index} (command {}): {error}{hint}", index + 1)));
                }
            }
        }
        let references: BTreeMap<_, _> = references.names.into_iter().map(|(name, (id, _))| (name, id)).collect();
        self.publish_batch(candidate, json!({"results":results,"references":references}))
    }
    pub(crate) fn publish_batch(&mut self, mut candidate: Self, mut result: Value) -> Result<Value> {
        let mut before = self.snapshot();
        // Immutable open stencils are already shared by Arc. A document-only
        // batch must not charge their sources again as undo state (#58).
        if self.stencil_inventory_changed(&candidate) {
            before.stencils = Some(self.stencils.clone());
        }
        candidate.undo = self.undo.clone();
        candidate.undo.push_back(before);
        candidate.redo.clear();
        candidate.read_reservations = self.read_reservations.clone();
        candidate.stencil_reservations = self.stencil_reservations.clone();
        let retained = candidate.retention();
        let history = retained.history;
        let inventory_changed = candidate.undo.back().is_some_and(|s| s.stencils.is_some());
        candidate.trim_history();
        if candidate.undo.is_empty() {
            self.observe_external_save(&candidate);
            let error = if history > self.memory.history() {
                crate::retention::retention_error(
                    "history",
                    self.memory.history(),
                    history.saturating_sub(self.retention().history),
                    self.retention().history,
                )
            } else {
                operation(format!(
                    "retained XML node limit: needs {} nodes for next-edit headroom, {} already retained, limit {}; --memory-limit and MISTERDIAGRAM_MEMORY_LIMIT do not change this fixed admission bound",
                    candidate.document.retained_xml_nodes.saturating_mul(2),
                    retained.nodes,
                    misterdiagram_vsdx::MAX_RETAINED_XML_NODES
                ))
            };
            let hint = if inventory_changed { "; opening stencils in their own call avoids inventory rollback retention" } else { "" };
            return Err(operation(format!("batch undo snapshot exceeds retained budget: {error}{hint}")));
        }
        if let Err(error) = candidate.check_retention(self.retention(), candidate.retention()) {
            self.observe_external_save(&candidate);
            let hint = if inventory_changed { "; opening stencils in their own call avoids inventory rollback retention" } else { "" };
            return Err(operation(format!("{error}{hint}")));
        }
        candidate.add_route_warnings(&mut result);
        if let Err(error) = crate::result_budget(&result) {
            self.observe_external_save(&candidate);
            return Err(error);
        }
        *self = candidate;
        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn third_failure_restores_document_selection_stencils_history_and_journal() {
        let mut s = Session::new();
        s.execute("shape.draw.rect", &json!({"x":1,"y":1,"width":2,"height":1})).unwrap();
        s.execute("shape.move", &json!({"id":1,"x":3,"y":3})).unwrap();
        s.execute("edit.undo", &json!({})).unwrap();
        let directory = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/batch-stencils").join(std::process::id().to_string());
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("original.vssx");
        s.execute("file.save", &json!({"path":path})).unwrap();
        let before = s.clone();
        let commands = json!({"commands":[
            {"command":"stencil.open","params":{"path":path}},
            {"command":"page.add","params":{"name":"Transient"}},
            {"command":"shape.move","params":{"id":999,"x":0,"y":0}},
            {"command":"file.new"},{"command":"page.add","params":{"name":"Not run"}}
        ]});
        let error = s.execute_batch(&commands).unwrap_err().to_string();
        assert!(error.contains("index 2 (command 3)"), "{error}");
        assert_eq!(s.document(), before.document(), "failed batch must restore the entire document");
        assert_eq!(s.selection, before.selection);
        assert_eq!(s.path, before.path);
        assert_eq!(s.stencils.len(), before.stencils.len());
        assert_eq!(s.undo.len(), before.undo.len());
        assert_eq!(s.redo.len(), before.redo.len());
        assert_eq!(s.journal.len(), before.journal.len());
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(s.execute("sheet.get", &json!({"id":1,"name":"PinX"})).unwrap()["value"], "3");
    }
    #[test]
    fn successful_stencil_batch_undo_redo_restores_stencil_inventory() {
        let mut s = Session::new();
        let directory =
            std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/batch-stencils-success").join(std::process::id().to_string());
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("original.vssx");
        s.execute("file.save", &json!({"path":path})).unwrap();
        s.execute_batch(&json!({"commands":[{"command":"stencil.open","params":{"path":path}}]})).unwrap();
        assert_eq!(s.stencils.len(), 1);
        s.execute("edit.undo", &json!({})).unwrap();
        assert!(s.stencils.is_empty());
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(s.stencils.len(), 1);
    }
    #[test]
    fn success_is_one_undo_and_redo_step_with_strict_cached_reads() {
        let mut s = Session::new();
        let result = s
            .execute_batch(&json!({"commands":[
                {"command":"shape.draw.rect","params":{"x":1,"y":1,"width":2,"height":1}},
                {"command":"shape.move","params":{"id":1,"x":4,"y":5}},
                {"command":"sheet.get","params":{"id":1,"name":"PinX"}}
            ]}))
            .unwrap();
        assert_eq!(result["results"][2]["cached"], "4");
        assert_eq!(s.undo.len(), 1);
        let after = s.document().clone();
        s.execute("edit.undo", &json!({})).unwrap();
        assert!(s.document().pages[0].shapes.is_empty());
        s.execute("edit.redo", &json!({})).unwrap();
        assert_eq!(s.document(), &after);
        for p in [
            Value::Null,
            json!([]),
            json!({}),
            json!({"commands":[]}),
            json!({"commands":[null]}),
            json!({"commands":[{"command":"file.new","params":[]}]}),
            json!({"commands":vec![json!({"command":"file.new"});1025]}),
        ] {
            assert!(s.execute_batch(&p).is_err());
            assert_eq!(s.document(), &after);
        }
    }
}
