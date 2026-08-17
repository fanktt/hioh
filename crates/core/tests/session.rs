use hioh_core::{BreathingSession, Pattern, PhaseKind, SessionAction, SessionStatus};

fn equal_session(cycles: u32, infinite: bool) -> BreathingSession {
    BreathingSession::new(Pattern::equal(1), cycles, infinite).unwrap()
}

#[test]
fn session_starts_at_the_first_phase_with_full_time_remaining() {
    let session = equal_session(1, false);
    let snapshot = session.snapshot();

    assert_eq!(snapshot.status(), SessionStatus::Running);
    assert_eq!(snapshot.cycle(), 1);
    assert_eq!(snapshot.phase_index(), 0);
    assert_eq!(snapshot.phase_kind(), PhaseKind::Inhale);
    assert_eq!(snapshot.phase_elapsed_ms(), 0);
    assert_eq!(snapshot.remaining_ms(), 1_000);
    assert_eq!(snapshot.progress(), 0.0);
    assert_eq!(snapshot.active_elapsed_ms(), 0);
}

#[test]
fn host_time_advances_progress_and_transitions_phases() {
    let mut session = equal_session(1, false);

    let halfway = session.advance_to(250, SessionAction::None);
    assert_eq!(halfway.phase_kind(), PhaseKind::Inhale);
    assert_eq!(halfway.phase_elapsed_ms(), 250);
    assert_eq!(halfway.remaining_ms(), 750);
    assert_eq!(halfway.active_elapsed_ms(), 250);
    assert_eq!(halfway.progress(), 0.25);

    let next_phase = session.advance_to(1_000, SessionAction::None);
    assert_eq!(next_phase.status(), SessionStatus::Running);
    assert_eq!(next_phase.cycle(), 1);
    assert_eq!(next_phase.phase_index(), 1);
    assert_eq!(next_phase.phase_kind(), PhaseKind::Exhale);
    assert_eq!(next_phase.phase_elapsed_ms(), 0);
    assert_eq!(next_phase.remaining_ms(), 1_000);
    assert_eq!(next_phase.active_elapsed_ms(), 1_000);
}

#[test]
fn finite_cycles_complete_without_wall_clock_waiting() {
    let mut session = equal_session(2, false);

    let second_cycle = session.advance_to(2_000, SessionAction::None);
    assert_eq!(second_cycle.status(), SessionStatus::Running);
    assert_eq!(second_cycle.cycle(), 2);
    assert_eq!(second_cycle.phase_kind(), PhaseKind::Inhale);

    let complete = session.advance_to(4_000, SessionAction::None);
    assert_eq!(complete.status(), SessionStatus::Completed);
    assert_eq!(complete.cycle(), 2);
    assert_eq!(complete.phase_index(), 1);
    assert_eq!(complete.phase_kind(), PhaseKind::Exhale);
    assert_eq!(complete.phase_elapsed_ms(), 1_000);
    assert_eq!(complete.remaining_ms(), 0);
    assert_eq!(complete.progress(), 1.0);
    assert_eq!(complete.active_elapsed_ms(), 4_000);
}

#[test]
fn actions_at_a_phase_boundary_are_applied_before_completion() {
    let mut session = equal_session(1, false);

    let quit = session.advance_to(2_000, SessionAction::Quit);
    assert_eq!(quit.status(), SessionStatus::Quit);
    assert_eq!(quit.active_elapsed_ms(), 2_000);

    let mut session = equal_session(1, false);
    let infinite = session.advance_to(2_000, SessionAction::ToggleInfinite);
    assert_eq!(infinite.status(), SessionStatus::Running);
    assert!(infinite.infinite());
    assert_eq!(infinite.cycle(), 2);
    assert_eq!(infinite.phase_kind(), PhaseKind::Inhale);
}

#[test]
fn pause_ignores_host_time_and_resume_restarts_the_current_cycle_from_inhale() {
    let mut session = equal_session(2, false);
    session.advance_to(400, SessionAction::None);

    let paused = session.advance_to(500, SessionAction::TogglePause);
    assert_eq!(paused.status(), SessionStatus::Paused);
    assert_eq!(paused.phase_kind(), PhaseKind::Inhale);
    assert_eq!(paused.phase_elapsed_ms(), 500);
    assert_eq!(paused.active_elapsed_ms(), 500);

    let still_paused = session.advance_to(2_000, SessionAction::None);
    assert_eq!(still_paused.status(), SessionStatus::Paused);
    assert_eq!(still_paused.phase_elapsed_ms(), 500);
    assert_eq!(still_paused.active_elapsed_ms(), 500);

    let resumed = session.advance_to(2_000, SessionAction::TogglePause);
    assert_eq!(resumed.status(), SessionStatus::Running);
    assert_eq!(resumed.cycle(), 1);
    assert_eq!(resumed.phase_index(), 0);
    assert_eq!(resumed.phase_kind(), PhaseKind::Inhale);
    assert_eq!(resumed.phase_elapsed_ms(), 0);
    assert_eq!(resumed.active_elapsed_ms(), 500);
}

#[test]
fn resume_preserves_the_current_cycle_number() {
    let mut session = equal_session(3, false);
    session.advance_to(3_500, SessionAction::None);

    let paused = session.advance_to(3_600, SessionAction::TogglePause);
    assert_eq!(paused.cycle(), 2);
    assert_eq!(paused.phase_kind(), PhaseKind::Exhale);
    assert_eq!(paused.status(), SessionStatus::Paused);

    let resumed = session.advance_to(8_000, SessionAction::TogglePause);
    assert_eq!(resumed.status(), SessionStatus::Running);
    assert_eq!(resumed.cycle(), 2);
    assert_eq!(resumed.phase_kind(), PhaseKind::Inhale);
    assert_eq!(resumed.phase_elapsed_ms(), 0);
}

#[test]
fn infinite_mode_can_be_toggled_on_and_off() {
    let mut session = equal_session(1, false);

    let infinite = session.advance_to(0, SessionAction::ToggleInfinite);
    assert!(infinite.infinite());
    assert_eq!(infinite.status(), SessionStatus::Running);

    let still_running = session.advance_to(5_000, SessionAction::None);
    assert!(still_running.infinite());
    assert_eq!(still_running.status(), SessionStatus::Running);
    assert_eq!(still_running.cycle(), 3);
    assert_eq!(still_running.phase_kind(), PhaseKind::Exhale);

    let finite_again = session.advance_to(5_000, SessionAction::ToggleInfinite);
    assert!(!finite_again.infinite());
    assert_eq!(finite_again.status(), SessionStatus::Running);

    let complete = session.advance_to(6_000, SessionAction::None);
    assert_eq!(complete.status(), SessionStatus::Completed);
}

#[test]
fn quit_stops_progress_safely() {
    let mut session = equal_session(1, false);

    let quit = session.advance_to(400, SessionAction::Quit);
    assert_eq!(quit.status(), SessionStatus::Quit);
    assert_eq!(quit.active_elapsed_ms(), 400);

    let unchanged = session.advance_to(2_000, SessionAction::None);
    assert_eq!(unchanged.status(), SessionStatus::Quit);
    assert_eq!(unchanged.active_elapsed_ms(), 400);
}

#[test]
fn sessions_reject_invalid_cycle_or_phase_durations() {
    assert_eq!(
        BreathingSession::new(Pattern::equal(1), 0, false),
        Err(hioh_core::SessionError::ZeroCycles)
    );
    assert_eq!(
        BreathingSession::new(Pattern::equal(0), 1, false),
        Err(hioh_core::SessionError::ZeroDurationPhase { phase_index: 0 })
    );
}
