use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hioh::session::{
    START_DELAY_SECONDS, active_elapsed, aligned_phase_label, bottom_anchor_row,
    countdown_anchor_row, countdown_start_line, countdown_values, cycle_status_label,
    is_infinite_toggle_key_event, is_pause_toggle_key_event, is_quit_key, is_quit_key_event,
    next_cycle_after_iteration, progress_bar_line, progress_bar_width_to_cycle, raw_line,
};
use std::time::Duration;

#[test]
fn start_countdown_waits_three_seconds() {
    assert_eq!(START_DELAY_SECONDS, 3);
    assert_eq!(countdown_values(START_DELAY_SECONDS), vec![3, 2, 1]);
}

#[test]
fn countdown_start_line_begins_with_exhale() {
    assert_eq!(countdown_start_line(3), "Exhale, starting in 3...");
}

#[test]
fn q_key_requests_quit() {
    assert!(is_quit_key(KeyCode::Char('q')));
    assert!(is_quit_key(KeyCode::Char('Q')));
    assert!(!is_quit_key(KeyCode::Char('x')));
}

#[test]
fn ctrl_c_key_event_requests_quit() {
    assert!(is_quit_key_event(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::CONTROL,
    )));
    assert!(is_quit_key_event(KeyEvent::new(
        KeyCode::Char('C'),
        KeyModifiers::CONTROL,
    )));
    assert!(!is_quit_key_event(KeyEvent::new(
        KeyCode::Char('c'),
        KeyModifiers::NONE,
    )));
}

#[test]
fn i_key_toggles_infinite_mode() {
    assert!(is_infinite_toggle_key_event(KeyEvent::new(
        KeyCode::Char('i'),
        KeyModifiers::NONE,
    )));
    assert!(is_infinite_toggle_key_event(KeyEvent::new(
        KeyCode::Char('I'),
        KeyModifiers::SHIFT,
    )));
    assert!(!is_infinite_toggle_key_event(KeyEvent::new(
        KeyCode::Char('i'),
        KeyModifiers::CONTROL,
    )));
    assert!(!is_infinite_toggle_key_event(KeyEvent::new(
        KeyCode::Char('q'),
        KeyModifiers::NONE,
    )));
}

#[test]
fn p_key_toggles_pause_mode() {
    assert!(is_pause_toggle_key_event(KeyEvent::new(
        KeyCode::Char('p'),
        KeyModifiers::NONE,
    )));
    assert!(is_pause_toggle_key_event(KeyEvent::new(
        KeyCode::Char('P'),
        KeyModifiers::SHIFT,
    )));
    assert!(!is_pause_toggle_key_event(KeyEvent::new(
        KeyCode::Char('p'),
        KeyModifiers::CONTROL,
    )));
    assert!(!is_pause_toggle_key_event(KeyEvent::new(
        KeyCode::Char('i'),
        KeyModifiers::NONE,
    )));
}

#[test]
fn cycle_status_label_shows_finite_or_infinite_limit() {
    assert_eq!(cycle_status_label(2, 3, false, false), "2/3");
    assert_eq!(cycle_status_label(2, 3, true, false), "2/∞");
    assert_eq!(cycle_status_label(2, 3, true, true), "2/inf");
}

#[test]
fn resume_from_pause_restarts_same_cycle() {
    assert_eq!(next_cycle_after_iteration(2, true), 2);
}

#[test]
fn completed_cycle_advances_to_next_cycle() {
    assert_eq!(next_cycle_after_iteration(2, false), 3);
}

#[test]
fn active_elapsed_excludes_paused_duration() {
    assert_eq!(
        active_elapsed(Duration::from_secs(10), Duration::from_secs(4)),
        Duration::from_secs(6)
    );
}

#[test]
fn raw_mode_lines_return_to_column_zero() {
    assert_eq!(raw_line("Phase: Hold"), "Phase: Hold\r\n");
}

#[test]
fn progress_bar_line_does_not_add_brackets() {
    assert_eq!(progress_bar_line("####----"), "  ####----\r\n");
}

#[test]
fn phase_labels_pad_to_align_cycle_column() {
    let labels = ["Inhale", "Exhale", "Hold"];
    let cycle_columns: Vec<usize> = labels
        .iter()
        .map(|label| {
            let line = format!(
                "[Mode: Box] [Phase: {} for 1s] [Cycle: 1/1]",
                aligned_phase_label(label)
            );
            line.find("[Cycle:").unwrap()
        })
        .collect();

    assert!(cycle_columns.windows(2).all(|pair| pair[0] == pair[1]));
    assert_eq!(aligned_phase_label("Hold"), "Hold  ");
}

#[test]
fn progress_bar_width_extends_to_cycle_column() {
    let label = aligned_phase_label("Inhale");
    let width = progress_bar_width_to_cycle("Equal", &label, 5, 1);
    let header = format!("[Mode: Equal] [Phase: {label} for 5s] [Cycle: 1/6]");
    let cycle_progress_column = header.find("[Cycle: 1/").unwrap() + "[Cycle: 1/".len();

    assert_eq!(2 + width, cycle_progress_column);
}

#[test]
fn bottom_anchor_row_places_block_at_terminal_bottom() {
    assert_eq!(bottom_anchor_row(24, 3), 21);
    assert_eq!(bottom_anchor_row(10, 4), 6);
}

#[test]
fn bottom_anchor_row_falls_back_to_top_when_too_short() {
    assert_eq!(bottom_anchor_row(3, 3), 0);
    assert_eq!(bottom_anchor_row(2, 3), 0);
    assert_eq!(bottom_anchor_row(0, 3), 0);
}

#[test]
fn countdown_anchor_row_places_start_hint_at_bottom() {
    assert_eq!(countdown_anchor_row(24), 22);
    assert_eq!(countdown_anchor_row(2), 0);
    assert_eq!(countdown_anchor_row(1), 0);
}
