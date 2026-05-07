use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use clap::Parser;
use crossterm::{
    cursor,
    event::{self, Event},
    execute,
    style::{Color, ResetColor, SetForegroundColor},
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
                cycles: 3,
                seconds: 4,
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
    let phases = pattern.phases();
    let start = Instant::now();

    for cycle in 1..=cycles {
        for (phase_idx, phase) in phases.iter().enumerate() {
            let total_ms = phase.seconds() * 1_000;
            let phase_start = Instant::now();
            let mut elapsed_ms = 0;

            let next_label = if phase_idx + 1 < phases.len() {
                phase_label(phases[phase_idx + 1].kind())
            } else if cycle < cycles {
                phase_label(phases[0].kind())
            } else {
                "Done"
            };

            while elapsed_ms <= total_ms {
                elapsed_ms = phase_start.elapsed().as_millis() as u64;
                let remaining_ms = total_ms.saturating_sub(elapsed_ms);
                let remaining_seconds = (remaining_ms + 999) / 1_000;
                let progress = (elapsed_ms as f64 / total_ms as f64).clamp(0.0, 1.0);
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

                // Gentle cyan pulse during the final half-second.
                let next_color = if remaining_ms > 500 {
                    Color::DarkGrey
                } else {
                    let fade_in = (500.0 - remaining_ms as f64) / 500.0;
                    let glow = (fade_in * std::f64::consts::PI).sin();
                    if glow > 0.3 {
                        Color::Cyan
                    } else {
                        Color::DarkGrey
                    }
                };
                execute!(stdout, SetForegroundColor(next_color),)?;
                write!(stdout, "{}", raw_line(format_args!("Next:  {next_label}")),)?;
                execute!(stdout, ResetColor)?;
                write!(stdout, "{}", raw_line(""))?;
                write!(stdout, "{}", raw_line(format_args!("[{bar}]")))?;
                stdout.flush()?;

                if quit_requested()? {
                    return Ok(());
                }

                if elapsed_ms >= total_ms {
                    break;
                }

                // Sleep only until the next tick boundary, compensating for
                // render overhead so total phase time stays accurate.
                let post_render = phase_start.elapsed().as_millis() as u64;
                let next_tick = ((post_render / tick_ms) + 1) * tick_ms;
                let sleep_target = next_tick.min(total_ms);
                let sleep_ms = sleep_target.saturating_sub(post_render);
                if sleep_ms > 0 && sleep_or_quit(Duration::from_millis(sleep_ms))? {
                    return Ok(());
                }
            }
        }
    }

    let elapsed = start.elapsed();
    let mins = elapsed.as_secs() / 60;
    let secs = elapsed.as_secs() % 60;

    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, 0))?;
    write!(stdout, "{}", raw_line("Session complete."))?;
    if mins > 0 {
        write!(
            stdout,
            "{}",
            raw_line(format_args!("Total time: {mins}m {secs}s"))
        )?;
    } else {
        write!(stdout, "{}", raw_line(format_args!("Total time: {secs}s")))?;
    }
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
