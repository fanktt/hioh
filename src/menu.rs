use std::io::{self, Write};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    style::{self, Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType},
};

use crate::cli::Mode;
use crate::persistence;

const MODES: &[(Mode, &str, &str, &str)] = &[
    (
        Mode::Box,
        "Box",
        "inhale - hold - exhale - hold",
        "All four phases, equal duration",
    ),
    (
        Mode::Equal,
        "Equal",
        "inhale - exhale",
        "Simple in-and-out rhythm",
    ),
    (
        Mode::FourSevenEight,
        "4-7-8",
        "inhale - hold - exhale",
        "Fixed timing; relax & sleep",
    ),
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuSelection {
    pub mode: Mode,
    pub cycles: u32,
    pub seconds: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuField {
    Mode,
    Seconds,
    Cycles,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    selected_mode: usize,
    focus: MenuField,
    cycles: u32,
    seconds: u64,
}

impl MenuState {
    pub fn new(defaults: &MenuSelection) -> Self {
        let selected_mode = MODES
            .iter()
            .position(|(m, _, _, _)| *m == defaults.mode)
            .unwrap_or(0);
        Self {
            selected_mode,
            focus: MenuField::Mode,
            cycles: defaults.cycles.max(1),
            seconds: defaults.seconds.max(1),
        }
    }

    pub fn mode(&self) -> Mode {
        MODES[self.selected_mode].0
    }

    pub fn cycles(&self) -> u32 {
        self.cycles
    }

    pub fn focus(&self) -> MenuField {
        self.focus
    }

    pub fn seconds(&self) -> u64 {
        self.seconds
    }

    pub fn selection(&self) -> MenuSelection {
        MenuSelection {
            mode: self.mode(),
            cycles: self.cycles,
            seconds: self.seconds,
        }
    }

    pub fn mode_uses_seconds(&self) -> bool {
        matches!(self.mode(), Mode::Box | Mode::Equal)
    }

    pub fn next_field(&mut self) {
        self.focus = match self.focus {
            MenuField::Mode if self.mode_uses_seconds() => MenuField::Seconds,
            MenuField::Mode => MenuField::Cycles,
            MenuField::Seconds => MenuField::Cycles,
            MenuField::Cycles => MenuField::Cycles,
        };
    }

    pub fn prev_field(&mut self) {
        self.focus = match self.focus {
            MenuField::Mode => MenuField::Mode,
            MenuField::Seconds => MenuField::Mode,
            MenuField::Cycles if self.mode_uses_seconds() => MenuField::Seconds,
            MenuField::Cycles => MenuField::Mode,
        };
    }

    pub fn decrease(&mut self) {
        match self.focus {
            MenuField::Mode => {
                self.selected_mode = self.selected_mode.checked_sub(1).unwrap_or(MODES.len() - 1);
                self.load_mode_defaults();
                if !self.mode_uses_seconds() && matches!(self.focus, MenuField::Seconds) {
                    self.focus = MenuField::Cycles;
                }
            }
            MenuField::Seconds => {
                self.seconds = self.seconds.saturating_sub(1).max(1);
            }
            MenuField::Cycles => {
                self.cycles = self.cycles.saturating_sub(1).max(1);
            }
        }
    }

    pub fn increase(&mut self) {
        match self.focus {
            MenuField::Mode => {
                self.selected_mode = (self.selected_mode + 1) % MODES.len();
                self.load_mode_defaults();
                if !self.mode_uses_seconds() && matches!(self.focus, MenuField::Seconds) {
                    self.focus = MenuField::Cycles;
                }
            }
            MenuField::Seconds => {
                self.seconds = self.seconds.saturating_add(1).max(1);
            }
            MenuField::Cycles => {
                self.cycles = self.cycles.saturating_add(1);
            }
        }
    }

    fn load_mode_defaults(&mut self) {
        let mode = self.mode();
        if let Some(saved) = persistence::load_for_mode(mode) {
            self.cycles = saved.cycles;
            self.seconds = saved.seconds;
        } else {
            // No persistence yet: use mode-specific defaults.
            self.cycles = 3;
            self.seconds = match mode {
                Mode::Box => 4,
                Mode::Equal => 5,
                Mode::FourSevenEight => 4, // fallback, not used
            };
        }
    }

    pub fn all_fields(&self) -> Vec<MenuField> {
        if self.mode_uses_seconds() {
            vec![MenuField::Mode, MenuField::Seconds, MenuField::Cycles]
        } else {
            vec![MenuField::Mode, MenuField::Cycles]
        }
    }
}

pub fn select_session(defaults: &MenuSelection) -> io::Result<MenuSelection> {
    let mut stdout = io::stdout();
    let mut state = MenuState::new(defaults);

    terminal::enable_raw_mode()?;
    if let Err(err) = execute!(stdout, cursor::Hide) {
        let _ = terminal::disable_raw_mode();
        return Err(err);
    }

    let result = run_menu(&mut stdout, &mut state);

    execute!(stdout, cursor::Show)?;
    terminal::disable_raw_mode()?;

    result
}

fn run_menu(stdout: &mut impl Write, state: &mut MenuState) -> io::Result<MenuSelection> {
    loop {
        draw(stdout, state)?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up => state.prev_field(),
                KeyCode::Down => state.next_field(),
                KeyCode::Left => state.decrease(),
                KeyCode::Right => state.increase(),
                KeyCode::Enter => return Ok(state.selection()),
                KeyCode::Char('q') | KeyCode::Esc => {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
                }
                _ => {}
            }
        }
    }
}

fn draw(stdout: &mut impl Write, state: &MenuState) -> io::Result<()> {
    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;

    let accent = Color::Cyan;
    let dim = Color::DarkGrey;

    // Header
    line(stdout, "", dim)?;
    line(stdout, "h i o h", accent)?;
    line(stdout, "breathing in terminal", dim)?;
    line(stdout, "", dim)?;

    // Mode
    field_label(stdout, "Mode", state.focus == MenuField::Mode, accent)?;
    mode_value(stdout, state, accent, dim)?;

    line(stdout, "", dim)?;

    // Seconds
    if state.mode_uses_seconds() {
        field_row(
            stdout,
            "Duration",
            &format!("{} s", state.seconds),
            state.focus == MenuField::Seconds,
            accent,
            dim,
        )?;
    }

    // Cycles
    field_row(
        stdout,
        "Cycles",
        &state.cycles.to_string(),
        state.focus == MenuField::Cycles,
        accent,
        dim,
    )?;

    line(stdout, "", dim)?;

    // Preview
    preview(stdout, state, dim)?;

    line(stdout, "", dim)?;
    line(stdout, "  up/down move focus   left/right adjust", dim)?;
    line(stdout, "  Enter start          q quit", dim)?;
    line(stdout, "", dim)?;

    stdout.flush()
}

fn line(stdout: &mut impl Write, text: &str, color: Color) -> io::Result<()> {
    execute!(
        stdout,
        SetForegroundColor(color),
        Print(text),
        ResetColor,
        Print("\r\n"),
    )
}

fn field_label(stdout: &mut impl Write, text: &str, active: bool, accent: Color) -> io::Result<()> {
    if active {
        execute!(
            stdout,
            SetForegroundColor(accent),
            style::SetAttribute(style::Attribute::Bold),
            Print(format!("> {text}")),
            style::SetAttribute(style::Attribute::Reset),
            ResetColor,
            Print("\r\n"),
        )
    } else {
        execute!(
            stdout,
            SetForegroundColor(Color::DarkGrey),
            Print(format!("  {text}")),
            ResetColor,
            Print("\r\n"),
        )
    }
}

fn mode_value(
    stdout: &mut impl Write,
    state: &MenuState,
    accent: Color,
    dim: Color,
) -> io::Result<()> {
    let (_, name, short_desc, long_desc) = MODES[state.selected_mode];
    let focused = state.focus == MenuField::Mode;

    let left = if focused { "< " } else { "  " };
    let right = if focused { " >" } else { "  " };
    let mode_line = format!("{left}{name}{right}  -  {short_desc}");

    if focused {
        execute!(
            stdout,
            SetForegroundColor(accent),
            style::SetAttribute(style::Attribute::Bold),
            Print(format!("  {mode_line}")),
            style::SetAttribute(style::Attribute::Reset),
            ResetColor,
            Print("\r\n"),
        )?;
    } else {
        execute!(
            stdout,
            SetForegroundColor(dim),
            Print(format!("  {mode_line}")),
            ResetColor,
            Print("\r\n"),
        )?;
    }

    execute!(
        stdout,
        SetForegroundColor(dim),
        Print(format!("  {long_desc}")),
        ResetColor,
        Print("\r\n"),
    )
}

fn field_row(
    stdout: &mut impl Write,
    label: &str,
    value: &str,
    active: bool,
    accent: Color,
    dim: Color,
) -> io::Result<()> {
    let prefix = if active { "> " } else { "  " };
    let label_text = format!("{prefix}{label}");
    let left_len = label_text.len() + 2; // +2 for "  " prefix we already printed
    let right_len = value.len();

    execute!(stdout, Print("  "))?;
    if active {
        execute!(
            stdout,
            SetForegroundColor(accent),
            style::SetAttribute(style::Attribute::Bold),
            Print(&label_text),
            style::SetAttribute(style::Attribute::Reset),
            ResetColor,
        )?;
    } else {
        execute!(
            stdout,
            SetForegroundColor(dim),
            Print(&label_text),
            ResetColor,
        )?;
    }

    // simple right-align with spaces
    let total_width = 30;
    let gap = (total_width as usize).saturating_sub(left_len + right_len);
    for _ in 0..gap {
        write!(stdout, " ")?;
    }

    if active {
        execute!(
            stdout,
            SetForegroundColor(accent),
            style::SetAttribute(style::Attribute::Bold),
            Print(value),
            style::SetAttribute(style::Attribute::Reset),
            ResetColor,
            Print("\r\n"),
        )
    } else {
        execute!(stdout, Print(value), Print("\r\n"))
    }
}

fn preview(stdout: &mut impl Write, state: &MenuState, dim: Color) -> io::Result<()> {
    let preview_text = match state.mode() {
        Mode::Box => format!(
            "Inhale({}) - Hold({}) - Exhale({}) - Hold({})",
            state.seconds, state.seconds, state.seconds, state.seconds
        ),
        Mode::Equal => format!("Inhale({}) - Exhale({})", state.seconds, state.seconds),
        Mode::FourSevenEight => "Inhale(4) - Hold(7) - Exhale(8)".to_string(),
    };

    execute!(
        stdout,
        SetForegroundColor(dim),
        Print("  Preview  "),
        ResetColor,
    )?;
    execute!(stdout, Print(preview_text), Print("\r\n"),)
}
