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

pub fn is_infinite_toggle_key_event(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('i') | KeyCode::Char('I'))
        && !key.modifiers.contains(KeyModifiers::CONTROL)
}

pub fn is_pause_toggle_key_event(key: KeyEvent) -> bool {
    matches!(key.code, KeyCode::Char('p') | KeyCode::Char('P'))
        && !key.modifiers.contains(KeyModifiers::CONTROL)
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

pub fn cycle_status_label(
    current_cycle: u32,
    total_cycles: u32,
    infinite: bool,
    plain: bool,
) -> String {
    let total = if infinite {
        if plain { "inf" } else { "∞" }
    } else {
        return format!("{current_cycle}/{total_cycles}");
    };

    format!("{current_cycle}/{total}")
}
