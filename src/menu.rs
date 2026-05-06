use std::io::{self, Write};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, Clear, ClearType},
};

use crate::cli::Mode;

const MODES: &[(Mode, &str, &str)] = &[
    (Mode::Box, "Box", "custom inhale · hold · exhale · hold"),
    (
        Mode::FourSevenEight,
        "4-7-8",
        "4s inhale · 7s hold · 8s exhale",
    ),
    (Mode::Equal, "Equal", "custom inhale and exhale"),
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
    Cycles,
    Seconds,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MenuState {
    selected_mode: usize,
    field: MenuField,
    cycles: u32,
    seconds: u64,
}

impl MenuState {
    pub fn new(cycles: u32, seconds: u64) -> Self {
        Self {
            selected_mode: 0,
            field: MenuField::Mode,
            cycles: cycles.max(1),
            seconds: seconds.max(1),
        }
    }

    pub fn mode(&self) -> Mode {
        MODES[self.selected_mode].0
    }

    pub fn field(&self) -> MenuField {
        self.field
    }

    pub fn cycles(&self) -> u32 {
        self.cycles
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
        self.field = match self.field {
            MenuField::Mode => MenuField::Cycles,
            MenuField::Cycles => MenuField::Seconds,
            MenuField::Seconds => MenuField::Mode,
        };
    }

    pub fn previous_field(&mut self) {
        self.field = match self.field {
            MenuField::Mode => MenuField::Seconds,
            MenuField::Cycles => MenuField::Mode,
            MenuField::Seconds => MenuField::Cycles,
        };
    }

    pub fn select_next_mode(&mut self) {
        self.selected_mode = (self.selected_mode + 1) % MODES.len();
    }

    pub fn select_previous_mode(&mut self) {
        if self.selected_mode == 0 {
            self.selected_mode = MODES.len() - 1;
        } else {
            self.selected_mode -= 1;
        }
    }

    pub fn increment(&mut self) {
        match self.field {
            MenuField::Mode => self.select_next_mode(),
            MenuField::Cycles => self.cycles = self.cycles.saturating_add(1),
            MenuField::Seconds if self.mode_uses_seconds() => {
                self.seconds = self.seconds.saturating_add(1);
            }
            MenuField::Seconds => {}
        }
    }

    pub fn decrement(&mut self) {
        match self.field {
            MenuField::Mode => self.select_previous_mode(),
            MenuField::Cycles => self.cycles = self.cycles.saturating_sub(1).max(1),
            MenuField::Seconds if self.mode_uses_seconds() => {
                self.seconds = self.seconds.saturating_sub(1).max(1);
            }
            MenuField::Seconds => {}
        }
    }
}

pub fn select_session(cycles: u32, seconds: u64) -> io::Result<MenuSelection> {
    let mut stdout = io::stdout();
    let mut state = MenuState::new(cycles, seconds);

    terminal::enable_raw_mode()?;
    execute!(stdout, cursor::Hide)?;

    let result = run_menu(&mut stdout, &mut state);

    execute!(stdout, cursor::Show)?;
    terminal::disable_raw_mode()?;

    result
}

fn run_menu(stdout: &mut impl Write, state: &mut MenuState) -> io::Result<MenuSelection> {
    loop {
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        writeln!(stdout, "Configure breathing session:\r")?;
        writeln!(stdout, "\r")?;

        for (i, (_, name, desc)) in MODES.iter().enumerate() {
            if state.field == MenuField::Mode && i == state.selected_mode {
                writeln!(stdout, "  > {name}  —  {desc}\r")?;
            } else {
                writeln!(stdout, "    {name}  —  {desc}\r")?;
            }
        }

        writeln!(stdout, "\r")?;
        write_field(
            stdout,
            state.field == MenuField::Cycles,
            "Cycles",
            state.cycles,
        )?;
        if state.mode_uses_seconds() {
            write_field(
                stdout,
                state.field == MenuField::Seconds,
                "Seconds",
                state.seconds,
            )?;
        } else {
            let marker = if state.field == MenuField::Seconds {
                ">"
            } else {
                " "
            };
            writeln!(stdout, "  {marker} Seconds: fixed for 4-7-8\r")?;
        }
        writeln!(stdout, "\r")?;
        writeln!(stdout, "  ↑↓ field · ←→ adjust · Enter to start\r")?;
        stdout.flush()?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up => state.previous_field(),
                KeyCode::Down => state.next_field(),
                KeyCode::Left => state.decrement(),
                KeyCode::Right => state.increment(),
                KeyCode::Enter => return Ok(state.selection()),
                KeyCode::Char('q') | KeyCode::Esc => {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
                }
                _ => {}
            }
        }
    }
}

fn write_field(
    stdout: &mut impl Write,
    selected: bool,
    label: &str,
    value: impl std::fmt::Display,
) -> io::Result<()> {
    let marker = if selected { ">" } else { " " };
    writeln!(stdout, "  {marker} {label}: {value}\r")
}
