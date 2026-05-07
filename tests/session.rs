use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hioh::session::{
    START_DELAY_SECONDS, bottom_anchor_row, countdown_anchor_row, countdown_values,
    cycle_status_label, is_infinite_toggle_key_event, is_pause_toggle_key_event, is_quit_key,
    is_quit_key_event, raw_line,
};

#[test]
fn start_countdown_waits_three_seconds() {
    assert_eq!(START_DELAY_SECONDS, 3);
    assert_eq!(countdown_values(START_DELAY_SECONDS), vec![3, 2, 1]);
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
fn raw_mode_lines_return_to_column_zero() {
    assert_eq!(raw_line("Phase: Hold"), "Phase: Hold\r\n");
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
