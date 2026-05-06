use std::io::{self, Write};

use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute,
    terminal::{self, Clear, ClearType},
};

use crate::cli::Mode;

const MODES: &[(Mode, &str, &str)] = &[
    (Mode::Box, "Box", "4s inhale · 4s hold · 4s exhale · 4s hold"),
    (Mode::FourSevenEight, "4-7-8", "4s inhale · 7s hold · 8s exhale"),
    (Mode::Equal, "Equal", "equal inhale and exhale"),
];

pub fn select_mode() -> io::Result<Mode> {
    let mut stdout = io::stdout();
    let mut selected: usize = 0;

    terminal::enable_raw_mode()?;
    execute!(stdout, cursor::Hide)?;

    let result = run_menu(&mut stdout, &mut selected);

    execute!(stdout, cursor::Show)?;
    terminal::disable_raw_mode()?;

    result
}

fn run_menu(stdout: &mut impl Write, selected: &mut usize) -> io::Result<Mode> {
    loop {
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        writeln!(stdout, "Select breathing pattern:\r")?;
        writeln!(stdout, "\r")?;

        for (i, (_, name, desc)) in MODES.iter().enumerate() {
            if i == *selected {
                writeln!(stdout, "  > {name}  —  {desc}\r")?;
            } else {
                writeln!(stdout, "    {name}  —  {desc}\r")?;
            }
        }

        writeln!(stdout, "\r")?;
        writeln!(stdout, "  ↑↓ to move · Enter to start\r")?;
        stdout.flush()?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up => {
                    if *selected > 0 {
                        *selected -= 1;
                    }
                }
                KeyCode::Down => {
                    if *selected < MODES.len() - 1 {
                        *selected += 1;
                    }
                }
                KeyCode::Enter => return Ok(MODES[*selected].0),
                KeyCode::Char('q') | KeyCode::Esc => {
                    return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"))
                }
                _ => {}
            }
        }
    }
}
