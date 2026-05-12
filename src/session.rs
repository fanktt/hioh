use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::time::Duration;

pub const START_DELAY_SECONDS: u64 = 3;
const PHASE_LABEL_WIDTH: usize = 6;
const PROGRESS_BAR_INDENT: &str = "  ";

pub fn countdown_values(seconds: u64) -> Vec<u64> {
    (1..=seconds).rev().collect()
}

pub fn countdown_start_line(remaining_seconds: u64) -> String {
    format!("Exhale, starting in {remaining_seconds}...")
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

pub fn progress_bar_line(bar: impl std::fmt::Display) -> String {
    raw_line(format_args!("{PROGRESS_BAR_INDENT}{bar}"))
}

pub fn aligned_phase_label(label: &str) -> String {
    format!("{label:<PHASE_LABEL_WIDTH$}")
}

pub fn progress_bar_width_to_cycle(
    mode_name: &str,
    aligned_phase_label: &str,
    remaining_seconds: u64,
    current_cycle: u32,
) -> usize {
    let before_cycle = format!(
        "[Mode: {mode_name}] [Phase: {aligned_phase_label} for {remaining_seconds}s] [Cycle: {current_cycle}/"
    );
    before_cycle
        .chars()
        .count()
        .saturating_sub(PROGRESS_BAR_INDENT.chars().count())
        .max(1)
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

pub fn next_cycle_after_iteration(current_cycle: u32, restart_from_inhale: bool) -> u32 {
    if restart_from_inhale {
        current_cycle
    } else {
        current_cycle.saturating_add(1)
    }
}

pub fn active_elapsed(total_elapsed: Duration, paused_duration: Duration) -> Duration {
    total_elapsed.saturating_sub(paused_duration)
}
