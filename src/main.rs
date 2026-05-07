use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use clap::Parser;
use crossterm::{
    cursor,
    event::{self, Event},
    execute,
    terminal::{self, Clear, ClearType},
};
use hioh::cli::{Args, Mode};
use hioh::menu::{MenuSelection, select_session};
use hioh::patterns::Pattern;
use hioh::persistence;
use hioh::rendering::{Direction, phase_label, phase_progress_bar};
use hioh::session::{START_DELAY_SECONDS, countdown_values, is_quit_key_event, raw_line};

fn main() -> io::Result<()> {
    let args = Args::parse();
    let selection = match args.mode {
        Some(mode) => MenuSelection {
            mode,
            cycles: args.cycles,
            seconds: args.seconds,
        },
        None => {
            let defaults = persistence::load().unwrap_or(MenuSelection {
                mode: Mode::Box,
                cycles: args.cycles,
                seconds: args.seconds,
            });
            match select_session(&defaults) {
                Ok(s) => {
                    let _ = persistence::save(&s);
                    s
                }
                Err(e) if e.kind() == io::ErrorKind::Interrupted => return Ok(()),
                Err(e) => return Err(e),
            }
        }
    };
    let pattern = match selection.mode {
        Mode::Equal => Pattern::equal(selection.seconds),
        Mode::FourSevenEight => Pattern::four_seven_eight(),
        Mode::Box => Pattern::box_breath(selection.seconds),
    };

    let direction = random_direction();
    let _raw_mode = RawMode::enable()?;
    if wait_before_start(START_DELAY_SECONDS)? {
        return Ok(());
    }
    run_session(&pattern, selection.cycles, args.tick_ms, direction)
}

struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        execute!(io::stdout(), cursor::Hide)?;
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

fn wait_before_start(seconds: u64) -> io::Result<bool> {
    let mut stdout = io::stdout();

    for remaining in countdown_values(seconds) {
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
        write!(
            stdout,
            "{}",
            raw_line(format_args!("Starting in {remaining}..."))
        )?;
        stdout.flush()?;
        if sleep_or_quit(Duration::from_secs(1))? {
            return Ok(true);
        }
    }

    Ok(false)
}

fn random_direction() -> Direction {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    if nanos % 2 == 0 {
        Direction::Forward
    } else {
        Direction::Backward
    }
}

fn run_session(
    pattern: &Pattern,
    cycles: u32,
    tick_ms: u64,
    direction: Direction,
) -> io::Result<()> {
    let tick_ms = tick_ms.max(50);
    let mut stdout = io::stdout();

    for cycle in 1..=cycles {
        for phase in pattern.phases() {
            let total_ms = phase.seconds() * 1_000;
            let mut elapsed_ms = 0;

            while elapsed_ms <= total_ms {
                let remaining_seconds = (total_ms.saturating_sub(elapsed_ms) + 999) / 1_000;
                let progress = elapsed_ms as f64 / total_ms as f64;
                let bar = phase_progress_bar(phase.kind(), progress, 32, direction);

                execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
                write!(
                    stdout,
                    "{}",
                    raw_line(format_args!(
                        "Mode: {}    Cycle: {}/{}",
                        pattern.name(),
                        cycle,
                        cycles
                    ))
                )?;
                write!(
                    stdout,
                    "{}",
                    raw_line(format_args!("Phase: {}", phase_label(phase.kind())))
                )?;
                write!(
                    stdout,
                    "{}",
                    raw_line(format_args!("Time left: {remaining_seconds}s"))
                )?;
                write!(stdout, "{}", raw_line(""))?;
                write!(stdout, "{}", raw_line(format_args!("[{bar}]")))?;
                stdout.flush()?;

                if quit_requested()? {
                    return Ok(());
                }

                if elapsed_ms == total_ms {
                    break;
                }

                if sleep_or_quit(Duration::from_millis(tick_ms))? {
                    return Ok(());
                }
                elapsed_ms = (elapsed_ms + tick_ms).min(total_ms);
            }
        }
    }

    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
    write!(stdout, "{}", raw_line("Session complete."))?;
    Ok(())
}

fn sleep_or_quit(duration: Duration) -> io::Result<bool> {
    let poll_interval = Duration::from_millis(50);
    let mut slept = Duration::ZERO;

    while slept < duration {
        if quit_requested()? {
            return Ok(true);
        }

        let remaining = duration.saturating_sub(slept);
        let step = remaining.min(poll_interval);
        thread::sleep(step);
        slept += step;
    }

    Ok(false)
}

fn quit_requested() -> io::Result<bool> {
    if event::poll(Duration::ZERO)? {
        if let Event::Key(key) = event::read()? {
            return Ok(is_quit_key_event(key));
        }
    }

    Ok(false)
}
