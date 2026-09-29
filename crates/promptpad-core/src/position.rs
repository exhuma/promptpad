//! Fractional-index ordering math, used for drag-and-drop prompt reorder.
//!
//! A reorder only ever rewrites the moved prompt's `position` field, never
//! its siblings' — the frontend never computes these midpoints itself, so
//! the float math has exactly one implementation.

use crate::model::Prompt;

/// The default spacing between adjacent positions. Large enough that many
/// successive inserts before a renormalization is needed.
const DEFAULT_GAP: f64 = 1000.0;

/// Below this gap between two neighboring positions, further midpoint
/// splits lose meaningful float precision — renormalize instead.
const MIN_GAP: f64 = 1e-6;

/// Position for a brand-new prompt appended to the end of a bucket.
pub fn position_after(existing: &[f64]) -> f64 {
    match existing.iter().cloned().reduce(f64::max) {
        Some(max) => max + DEFAULT_GAP,
        None => DEFAULT_GAP,
    }
}

/// Position for a prompt dropped between two neighbors. Either side may be
/// absent (dropped at the very top or very bottom of the list).
pub fn position_between(prev: Option<f64>, next: Option<f64>) -> f64 {
    match (prev, next) {
        (Some(p), Some(n)) => (p + n) / 2.0,
        (Some(p), None) => p + DEFAULT_GAP,
        (None, Some(n)) => n - DEFAULT_GAP,
        (None, None) => DEFAULT_GAP,
    }
}

/// True once a gap between neighbors has collapsed too far to keep
/// splitting — the caller should renormalize before computing a midpoint.
pub fn needs_renormalize(gap: f64) -> bool {
    gap.abs() < MIN_GAP
}

/// Re-spaces every prompt's position evenly, in original relative order,
/// leaving a full `DEFAULT_GAP` between neighbors again. Called defensively
/// inside a move operation when a gap has collapsed — never on a schedule.
pub fn renormalize_positions(prompts: &mut [Prompt]) {
    prompts.sort_by(|a, b| {
        a.position
            .partial_cmp(&b.position)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    for (i, prompt) in prompts.iter_mut().enumerate() {
        prompt.position = (i as f64 + 1.0) * DEFAULT_GAP;
    }
}
