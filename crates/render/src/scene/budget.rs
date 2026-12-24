//! Retained scene storage, charged between bounded shape constructions.
use super::{Op, Paint};

/// A shared export budget includes pixels, paths and text allocations. Fonts are
/// shared immutable resources owned by the global font database.
pub struct SceneBudget {
    remaining: usize,
    operations: usize,
}
impl Default for SceneBudget {
    fn default() -> Self {
        Self::new(256 * 1024 * 1024)
    }
}
impl SceneBudget {
    pub fn new(bytes: usize) -> Self {
        Self { remaining: bytes, operations: 0 }
    }
    pub fn charge_bytes(&mut self, bytes: usize) -> Result<(), String> {
        self.charge(bytes)
    }
    pub(crate) fn charge(&mut self, bytes: usize) -> Result<(), String> {
        self.remaining = self.remaining.checked_sub(bytes).ok_or("export scene memory limit")?;
        Ok(())
    }
    pub fn charge_ops(&mut self, ops: &[Op]) -> Result<(), String> {
        self.operations = self.operations.saturating_add(ops.len());
        if self.operations > 200_000 {
            return Err("export operation limit".into());
        }
        // Vec growth can retain twice the occupied operation/path storage.
        self.charge(std::mem::size_of_val(ops).saturating_mul(2))?;
        for op in ops {
            match op {
                Op::MetaText(record) => record.charge(self)?,
                Op::Image { pixels, .. } | Op::RasterImage { pixels, .. } => self.charge(pixels.as_raw().capacity())?,
                Op::Path { path, paint, .. } => {
                    self.charge(std::mem::size_of_val(path.elements()).saturating_mul(2))?;
                    if let Paint::Pattern { gradient: Some(g), .. } = paint {
                        self.charge(vector_bytes(&g.stops))?;
                    }
                }
                Op::Clip { path, .. } | Op::Stroke { path, .. } => {
                    self.charge(std::mem::size_of_val(path.elements()).saturating_mul(2))?;
                    if let Op::Stroke { stroke, .. } = op {
                        self.charge(stroke.dash_pattern.capacity().saturating_mul(std::mem::size_of::<f64>()))?;
                    }
                }
                Op::HairlineMarker { path, svg_path, .. } | Op::HairlineStroke { path, svg_path, .. } => {
                    self.charge(std::mem::size_of_val(path.elements()).saturating_mul(2))?;
                    self.charge(std::mem::size_of_val(svg_path.elements()).saturating_mul(2))?;
                    if let Op::HairlineStroke { stroke, .. } = op {
                        self.charge(stroke.dash_pattern.capacity().saturating_mul(std::mem::size_of::<f64>()))?;
                    }
                }
                Op::Text { layout, .. } => {
                    self.charge(vector_bytes(&layout.runs))?;
                    self.charge(vector_bytes(&layout.decos))?;
                    self.charge(vector_bytes(&layout.lines))?;
                    self.charge(vector_bytes(&layout.para_lines))?;
                    self.charge(vector_bytes(&layout.boundaries))?;
                    for boundary in &layout.boundaries {
                        self.charge(vector_bytes(boundary))?;
                    }
                    for run in &layout.runs {
                        self.charge(vector_bytes(&run.glyphs))?;
                        self.charge(vector_bytes(&run.cells))?;
                        self.charge(run.text.capacity())?;
                        self.charge(run.svg.text.capacity())?;
                        self.charge(run.svg.family.len())?;
                    }
                    for line in &layout.lines {
                        self.charge(vector_bytes(&line.caret_x))?;
                        self.charge(vector_bytes(&line.levels))?;
                        self.charge(vector_bytes(&line.edges))?;
                        self.charge(vector_bytes(&line.boundary))?;
                    }
                }
                Op::Bounds(_) | Op::TextBackground { .. } | Op::Pop => {}
            }
        }
        Ok(())
    }
}
fn vector_bytes<T>(value: &Vec<T>) -> usize {
    value.capacity().saturating_mul(std::mem::size_of::<T>())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Options, page_budgeted};
    use misterdiagram_geom::Affine;
    use std::sync::Arc;

    #[test]
    fn image_storage_is_charged_across_pages_and_within_one_page() {
        let image = Op::Image { pixels: Arc::new(image::RgbaImage::new(16, 16)), transform: Affine::IDENTITY };
        let charge = 1024 + std::mem::size_of::<Op>() * 2;
        let mut budget = SceneBudget::new(charge * 2 - 1);
        assert!(budget.charge_ops(std::slice::from_ref(&image)).is_ok());
        assert!(budget.charge_ops(std::slice::from_ref(&image)).is_err());
        let mut budget = SceneBudget::new(charge * 2 - 1);
        assert!(budget.charge_ops(&[image.clone(), image]).is_err());
    }

    #[test]
    fn page_construction_charges_paths_and_text_before_retaining_more_shapes() {
        let mut doc = misterdiagram_model::skeleton::document(false);
        doc.pages[0].shapes.push(misterdiagram_model::skeleton::rectangle(1, 1., 1., 2., 1., "Budget witness").unwrap());
        let mut budget = SceneBudget::new(usize::MAX);
        page_budgeted(&doc, 0, Options::default(), &mut budget).unwrap();
        let used = usize::MAX - budget.remaining;
        assert!(used > 1000);
        let mut budget = SceneBudget::new(used * 2 - 1);
        page_budgeted(&doc, 0, Options::default(), &mut budget).unwrap();
        assert!(page_budgeted(&doc, 0, Options::default(), &mut budget).unwrap_err().contains("memory limit"));
        doc.pages[0].shapes.push(misterdiagram_model::skeleton::rectangle(2, 4., 1., 2., 1., "Budget witness").unwrap());
        assert!(page_budgeted(&doc, 0, Options::default(), &mut SceneBudget::new(used)).unwrap_err().contains("memory limit"));
    }
    #[test]
    fn pdf_override_storage_is_charged_before_retaining_it() {
        use super::super::{PdfStroke, Scene};
        let mut path = kurbo::BezPath::new();
        path.move_to((0., 0.));
        path.line_to((2., 0.));
        let pen = PdfStroke { path, stroke: kurbo::Stroke::new(0.14 / 72.).with_dashes(0., [0.01, 0.01]), compound: false };
        let bytes = std::mem::size_of::<(usize, PdfStroke)>() * 4
            + std::mem::size_of_val(pen.path.elements()) * 2
            + pen.stroke.dash_pattern.capacity() * std::mem::size_of::<f64>();
        let mut scene = Scene {
            fit_empty: false,
            warnings: vec![],
            ops: vec![],
            pdf_strokes: Default::default(),
            links: Default::default(),
            bounds: kurbo::Rect::ZERO,
            page_size: (1., 1.),
        };
        assert!(scene.pdf_stroke(pen.clone(), &mut SceneBudget::new(bytes - 1)).unwrap_err().contains("memory limit"));
        assert!(scene.pdf_strokes.is_empty());
        scene.pdf_stroke(pen, &mut SceneBudget::new(bytes)).unwrap();
        assert_eq!(scene.pdf_strokes.len(), 1);
    }
}
