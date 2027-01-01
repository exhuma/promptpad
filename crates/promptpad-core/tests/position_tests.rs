//! Pure-function tests for the fractional-index math in `position.rs`.
//! No filesystem, no fixtures beyond plain `Prompt` values.

use chrono::Utc;
use promptpad_core::model::Prompt;
use promptpad_core::position::{
    needs_renormalize, position_after, position_between, renormalize_positions,
};

fn prompt_at(id: &str, position: f64) -> Prompt {
    let now = Utc::now();
    Prompt {
        id: id.to_string(),
        bucket_id: "bucket-1".to_string(),
        text: "text".to_string(),
        created_at: now,
        updated_at: now,
        position,
        archived: false,
        collapsed: false,
    }
}

#[test]
fn position_after_empty_list_is_the_default_gap() {
    assert_eq!(position_after(&[]), 1000.0);
}

#[test]
fn position_after_appends_past_the_current_max() {
    assert_eq!(position_after(&[1000.0, 2000.0, 1500.0]), 3000.0);
}

#[test]
fn position_between_two_neighbors_is_the_midpoint() {
    assert_eq!(position_between(Some(1000.0), Some(2000.0)), 1500.0);
}

#[test]
fn position_between_strictly_between_its_inputs() {
    let mid = position_between(Some(1000.0), Some(1001.0));
    assert!(mid > 1000.0 && mid < 1001.0);
}

#[test]
fn position_between_at_the_top_of_the_list() {
    // Dropped above everything: no "prev", only a "next".
    assert_eq!(position_between(None, Some(1000.0)), 0.0);
}

#[test]
fn position_between_at_the_bottom_of_the_list() {
    // Dropped below everything: no "next", only a "prev".
    assert_eq!(position_between(Some(1000.0), None), 2000.0);
}

#[test]
fn position_between_empty_bucket() {
    assert_eq!(position_between(None, None), 1000.0);
}

#[test]
fn needs_renormalize_true_once_the_gap_has_collapsed() {
    assert!(needs_renormalize(0.0000001));
    assert!(!needs_renormalize(1.0));
}

#[test]
fn renormalize_respaces_positions_evenly_preserving_order() {
    let mut prompts = vec![
        prompt_at("c", 3.0),
        prompt_at("a", 1.0),
        prompt_at("b", 2.0),
    ];

    renormalize_positions(&mut prompts);

    let ids: Vec<&str> = prompts.iter().map(|p| p.id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b", "c"]);

    let positions: Vec<f64> = prompts.iter().map(|p| p.position).collect();
    assert_eq!(positions, vec![1000.0, 2000.0, 3000.0]);
}

#[test]
fn renormalize_produces_gaps_no_longer_needing_renormalization() {
    let mut prompts = vec![
        prompt_at("a", 1000.0),
        prompt_at("b", 1000.0 + 1e-9),
        prompt_at("c", 1000.0 + 2e-9),
    ];

    renormalize_positions(&mut prompts);

    for window in prompts.windows(2) {
        let gap = (window[1].position - window[0].position).abs();
        assert!(!needs_renormalize(gap));
    }
}
