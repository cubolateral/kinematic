use std::{collections::BTreeSet, rc::Rc};

/// Weighted sets preserve the union of marked parts during a selection tween.
#[derive(Clone, Debug, PartialEq)]
pub struct LatexSelection(Vec<(Vec<String>, f32)>);

impl Default for LatexSelection {
    fn default() -> Self {
        Self::new(Vec::new())
    }
}

impl LatexSelection {
    pub(crate) fn new(mut marks: Vec<String>) -> Self {
        marks.sort_unstable();
        marks.dedup();

        Self(vec![(marks, 1.0)])
    }

    pub(crate) fn marks(&self) -> BTreeSet<&str> {
        self.0
            .iter()
            .flat_map(|(marks, _)| marks.iter().map(String::as_str))
            .collect()
    }

    pub(crate) fn opacity(&self, marks: &[Rc<str>], dim_opacity: f32) -> f32 {
        let coverage = self
            .0
            .iter()
            .filter(|(set, _)| {
                set.is_empty()
                    || marks
                        .iter()
                        .any(|mark| set.binary_search_by(|id| id.as_str().cmp(mark)).is_ok())
            })
            .map(|(_, weight)| weight)
            .sum::<f32>()
            .clamp(0.0, 1.0);

        dim_opacity + (1.0 - dim_opacity) * coverage
    }

    pub(crate) fn lerp(&self, to: &Self, progress: f32) -> Self {
        Self(super::lerp_weighted_sets(&self.0, &to.0, progress))
    }
}

impl std::fmt::Display for LatexSelection {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (index, (marks, weight)) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str("; ")?;
            }

            write!(f, "{marks:?} ({weight:.2})")?;
        }

        Ok(())
    }
}

pub(crate) fn valid_latex_mark(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'))
}
