use hioh_web::WebSession;

#[test]
fn wasm_adapter_exposes_a_complete_box_session() {
    let mut session = WebSession::new_box(1, 1).expect("valid Box session");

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
