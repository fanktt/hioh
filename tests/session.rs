use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hioh::session::{
    START_DELAY_SECONDS, countdown_values, is_quit_key, is_quit_key_event, raw_line,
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
fn raw_mode_lines_return_to_column_zero() {
    assert_eq!(raw_line("Phase: Hold"), "Phase: Hold\r\n");
}
