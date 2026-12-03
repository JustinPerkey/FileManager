//! Pieces of resolving a field's rule: canonical bound text.

/// Finite decimal text for a real bound, matching the real grammar.
pub(super) fn real_text(x: f64) -> String {
    format!("{x}")
}
