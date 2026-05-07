use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub const START_DELAY_SECONDS: u64 = 3;

pub fn countdown_values(seconds: u64) -> Vec<u64> {
    (1..=seconds).rev().collect()
}

pub fn is_quit_key(key_code: KeyCode) -> bool {
    matches!(key_code, KeyCode::Char('q') | KeyCode::Char('Q'))
}

pub fn is_quit_key_event(key: KeyEvent) -> bool {
    is_quit_key(key.code)
        || matches!(key.code, KeyCode::Char('c') | KeyCode::Char('C'))
            && key.modifiers.contains(KeyModifiers::CONTROL)
}

pub fn raw_line(text: impl std::fmt::Display) -> String {
    format!("{text}\r\n")
}

pub fn bottom_anchor_row(terminal_height: u16, block_height: u16) -> u16 {
    terminal_height.saturating_sub(block_height)
}

pub fn countdown_anchor_row(terminal_height: u16) -> u16 {
    bottom_anchor_row(terminal_height, 2)
}
