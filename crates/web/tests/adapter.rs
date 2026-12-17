use hioh_web::WebSession;

#[test]
fn wasm_adapter_exposes_a_complete_box_session() {
    let mut session = WebSession::new("box", 1, "1").expect("valid Box session");

    assert_eq!(session.status(), "running");
    assert_eq!(session.phase_label(), "Inhale");
    assert_eq!(session.cycle(), 1);

    session.advance_to(1_000.0, "");
    assert_eq!(session.phase_label(), "Hold");
    assert_eq!(session.remaining_ms(), 1_000.0);

    session.advance_to(4_000.0, "");
    assert_eq!(session.status(), "completed");
    assert_eq!(session.active_elapsed_ms(), 4_000.0);
}

#[test]
fn wasm_adapter_exposes_equal_and_fixed_four_seven_eight_patterns() {
    let equal = WebSession::new("equal", 1, "2").expect("valid Equal session");
    assert_eq!(equal.pattern_label(), "Equal");
    assert_eq!(equal.phase_seconds(), 2);

    let fixed = WebSession::new("four-seven-eight", 1, "99").expect("valid 4-7-8 session");
    assert_eq!(fixed.pattern_label(), "4-7-8");
    assert_eq!(fixed.phase_seconds(), 4);
}

#[test]
fn wasm_adapter_exposes_plain_labels_and_ascii_progress() {
    let mut session = WebSession::new("box", 1, "1").expect("valid Box session");

    assert_eq!(session.accessible_phase_label(), "Inhale");
    assert_eq!(session.plain_progress_bar(4), "----");

    session.advance_to(1_000.0, "");
    assert_eq!(session.accessible_phase_label(), "Hold after inhale");
    assert_eq!(session.plain_progress_bar(4), "####");

    session.advance_to(3_000.0, "");
    assert_eq!(session.accessible_phase_label(), "Hold after exhale");
    assert_eq!(session.plain_progress_bar(4), "----");
}

#[test]
fn wasm_adapter_exposes_infinite_toggle_state() {
    let mut session = WebSession::new("equal", 1, "1").expect("valid Equal session");

    assert!(!session.infinite());
    session.advance_to(0.0, "infinite");
    assert!(session.infinite());
    session.advance_to(0.0, "infinite");
    assert!(!session.infinite());
}

#[test]
fn counterexample_ce3_large_seconds_never_truncates_to_zero() {
    let session = WebSession::new("box", 1, "4294967296").expect("valid large Box session");
    assert_eq!(session.phase_seconds(), u32::MAX);
    assert!(session.phase_seconds() >= 1);
}
