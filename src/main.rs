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
use hioh::core::patterns::Pattern;
use hioh::core::rendering::{
    Direction, phase_accessible_label, phase_label, phase_plain_progress_bar, phase_progress_bar,
};
use hioh::menu::{MenuSelection, select_session};
use hioh::persistence;
use hioh::session::{
    START_DELAY_SECONDS, active_elapsed, aligned_phase_label, bottom_anchor_row,
    countdown_anchor_row, countdown_start_line, cycle_status_label, is_infinite_toggle_key_event,
    is_pause_toggle_key_event, is_quit_key_event, next_cycle_after_iteration, progress_bar_line,
    progress_bar_width_to_cycle, raw_line,
};

fn main() -> io::Result<()> {
    let args = Args::parse();
    let colors_enabled = !args.no_color && std::env::var_os("NO_COLOR").is_none() && !args.plain;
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
            match select_session(&defaults, colors_enabled) {
                Ok(s) => {
                    if let Err(err) = persistence::save(&s) {
                        eprintln!("warning: failed to save defaults: {err}");
                    }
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
    let render_options = RenderOptions {
        plain: args.plain,
        colors_enabled,
        bell: args.bell,
        infinite: args.infinite,
    };
    if wait_before_start(START_DELAY_SECONDS, &pattern, render_options)? {
        return Ok(());
    }
    run_session(
        &pattern,
        selection.cycles,
        args.tick_ms,
        direction,
        render_options,
    )
}

#[derive(Debug, Clone, Copy)]
struct RenderOptions {
    plain: bool,
    colors_enabled: bool,
    bell: bool,
    infinite: bool,
}

struct RawMode;

impl RawMode {
    fn enable() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        if let Err(err) = execute!(io::stdout(), cursor::Hide) {
            let _ = terminal::disable_raw_mode();
            return Err(err);
        }
        Ok(Self)
    }
}

impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), cursor::Show);
        let _ = terminal::disable_raw_mode();
    }
}

fn wait_before_start(seconds: u64, pattern: &Pattern, options: RenderOptions) -> io::Result<bool> {
    let mut stdout = io::stdout();

    let preview: String = pattern
        .phases()
        .iter()
        .map(|p| {
            let label = if options.plain {
                phase_accessible_label(p.kind())
            } else {
                phase_label(p.kind())
            };
            format!("{}({})", label, p.seconds())
        })
        .collect::<Vec<_>>()
        .join(" - ");

    for remaining in (1..=seconds).rev() {
        let (_, terminal_height) = terminal::size().unwrap_or((0, 0));
        let top_row = countdown_anchor_row(terminal_height);
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, top_row))?;
        if options.colors_enabled {
            execute!(stdout, SetForegroundColor(Color::DarkGrey))?;
        }
        write!(stdout, "{}", raw_line(format_args!("{preview}")))?;
        write!(stdout, "{}", raw_line(countdown_start_line(remaining)))?;
        if options.colors_enabled {
            execute!(stdout, ResetColor)?;
        }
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
    if nanos.is_multiple_of(2) {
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
    options: RenderOptions,
) -> io::Result<()> {
    let tick_ms = if options.plain {
        tick_ms.max(1_000)
    } else {
        tick_ms.max(50)
    };
    let mut stdout = io::stdout();
    let phases = pattern.phases();
    let start = Instant::now();
    let mut paused_duration = Duration::ZERO;
    let mut infinite = options.infinite;
    let mut cycle = 1;

    while infinite || cycle <= cycles {
        let mut restart_from_inhale = false;
        for phase in phases.iter() {
            if options.bell {
                write!(stdout, "\x07")?;
            }
            let total_ms = phase.seconds() * 1_000;
            let phase_start = Instant::now();
            let mut elapsed_ms = 0;

            while elapsed_ms <= total_ms {
                elapsed_ms = phase_start.elapsed().as_millis() as u64;
                let remaining_ms = total_ms.saturating_sub(elapsed_ms);
                let remaining_seconds = remaining_ms.div_ceil(1_000);
                let progress = (elapsed_ms as f64 / total_ms as f64).clamp(0.0, 1.0);
                let label = if options.plain {
                    phase_accessible_label(phase.kind())
                } else {
                    phase_label(phase.kind())
                };
                let aligned_label = aligned_phase_label(label);
                let cycle_label = cycle_status_label(cycle, cycles, infinite, options.plain);
                let bar_width = progress_bar_width_to_cycle(
                    pattern.display_name(),
                    &aligned_label,
                    remaining_seconds,
                    cycle,
                );
                let bar = if options.plain {
                    phase_plain_progress_bar(phase.kind(), progress, bar_width, direction)
                } else {
                    phase_progress_bar(phase.kind(), progress, bar_width, direction)
                };

                // Flash the phase label for the first 600ms of a new phase.
                let phase_color = if elapsed_ms < 600 {
                    let t = elapsed_ms as f64 / 600.0;
                    let glow = (t * std::f64::consts::PI).sin();
                    if glow > 0.3 {
                        Color::White
                    } else {
                        Color::DarkGrey
                    }
                } else {
                    Color::DarkGrey
                };

                let (_, terminal_height) = terminal::size().unwrap_or((0, 0));
                let top_row = bottom_anchor_row(terminal_height, 3);
                execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, top_row))?;
                if options.colors_enabled {
                    execute!(stdout, SetForegroundColor(Color::DarkGrey))?;
                }
                write!(stdout, "[Mode: {}] [Phase: ", pattern.display_name())?;
                if options.colors_enabled {
                    execute!(stdout, SetForegroundColor(phase_color))?;
                }
                write!(stdout, "{aligned_label}")?;
                if options.colors_enabled {
                    execute!(stdout, SetForegroundColor(Color::DarkGrey))?;
                }
                write!(
                    stdout,
                    "{}",
                    raw_line(format_args!(
                        " for {remaining_seconds}s] [Cycle: {cycle_label}]"
                    ))
                )?;
                if options.colors_enabled {
                    execute!(stdout, ResetColor)?;
                }
                write!(stdout, "{}", raw_line(""))?;
                write!(stdout, "{}", progress_bar_line(format_args!("{bar}")))?;
                stdout.flush()?;

                match session_action_requested()? {
                    SessionAction::Quit => {
                        show_elapsed(&mut stdout, start, paused_duration, false)?;
                        return Ok(());
                    }
                    SessionAction::ToggleInfinite => infinite = !infinite,
                    SessionAction::TogglePause => {
                        let pause_start = Instant::now();
                        let pause_outcome = pause_session(
                            &mut stdout,
                            pattern,
                            cycle,
                            cycles,
                            &mut infinite,
                            options,
                        )?;
                        paused_duration += pause_start.elapsed();
                        match pause_outcome {
                            PauseOutcome::Quit => {
                                show_elapsed(&mut stdout, start, paused_duration, false)?;
                                return Ok(());
                            }
                            PauseOutcome::Resume => {
                                restart_from_inhale = true;
                                break;
                            }
                        }
                    }
                    SessionAction::None => {}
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
                if sleep_ms > 0 {
                    match sleep_or_session_action(Duration::from_millis(sleep_ms))? {
                        SessionAction::Quit => {
                            show_elapsed(&mut stdout, start, paused_duration, false)?;
                            return Ok(());
                        }
                        SessionAction::ToggleInfinite => infinite = !infinite,
                        SessionAction::TogglePause => {
                            let pause_start = Instant::now();
                            let pause_outcome = pause_session(
                                &mut stdout,
                                pattern,
                                cycle,
                                cycles,
                                &mut infinite,
                                options,
                            )?;
                            paused_duration += pause_start.elapsed();
                            match pause_outcome {
                                PauseOutcome::Quit => {
                                    show_elapsed(&mut stdout, start, paused_duration, false)?;
                                    return Ok(());
                                }
                                PauseOutcome::Resume => {
                                    restart_from_inhale = true;
                                    break;
                                }
                            }
                        }
                        SessionAction::None => {}
                    }
                }
            }

            if restart_from_inhale {
                break;
            }
        }
        cycle = next_cycle_after_iteration(cycle, restart_from_inhale);
    }

    show_elapsed(&mut stdout, start, paused_duration, true)
}

fn show_elapsed(
    stdout: &mut impl Write,
    start: Instant,
    paused_duration: Duration,
    complete: bool,
) -> io::Result<()> {
    let elapsed = active_elapsed(start.elapsed(), paused_duration);
    let mins = elapsed.as_secs() / 60;
    let secs = elapsed.as_secs() % 60;

    let (_, terminal_height) = terminal::size().unwrap_or((0, 0));
    let top_row = bottom_anchor_row(terminal_height, 2);
    execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, top_row))?;
    let label = if complete {
        "Session complete."
    } else {
        "Session ended."
    };
    write!(stdout, "{}", raw_line(label))?;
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
    Ok(matches!(
        sleep_or_session_action(duration)?,
        SessionAction::Quit
    ))
}

fn sleep_or_session_action(duration: Duration) -> io::Result<SessionAction> {
    let poll_interval = Duration::from_millis(50);
    let mut slept = Duration::ZERO;

    while slept < duration {
        let action = session_action_requested()?;
        if action != SessionAction::None {
            return Ok(action);
        }

        let remaining = duration.saturating_sub(slept);
        let step = remaining.min(poll_interval);
        thread::sleep(step);
        slept += step;
    }

    Ok(SessionAction::None)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SessionAction {
    None,
    Quit,
    ToggleInfinite,
    TogglePause,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PauseOutcome {
    Quit,
    Resume,
}

fn pause_session(
    stdout: &mut impl Write,
    pattern: &Pattern,
    cycle: u32,
    cycles: u32,
    infinite: &mut bool,
    options: RenderOptions,
) -> io::Result<PauseOutcome> {
    loop {
        let cycle_label = cycle_status_label(cycle, cycles, *infinite, options.plain);
        let (_, terminal_height) = terminal::size().unwrap_or((0, 0));
        let top_row = bottom_anchor_row(terminal_height, 2);
        execute!(stdout, Clear(ClearType::All), cursor::MoveTo(0, top_row))?;
        if options.colors_enabled {
            execute!(stdout, SetForegroundColor(Color::DarkGrey))?;
        }
        write!(
            stdout,
            "{}",
            raw_line(format_args!(
                "[Mode: {}] [Paused] [Cycle: {cycle_label}]",
                pattern.display_name()
            ))
        )?;
        write!(
            stdout,
            "{}",
            raw_line("press p continue   i infinite   q quit")
        )?;
        if options.colors_enabled {
            execute!(stdout, ResetColor)?;
        }
        stdout.flush()?;

        match sleep_or_session_action(Duration::from_millis(100))? {
            SessionAction::Quit => return Ok(PauseOutcome::Quit),
            SessionAction::ToggleInfinite => *infinite = !*infinite,
            SessionAction::TogglePause => return Ok(PauseOutcome::Resume),
            SessionAction::None => {}
        }
    }
}

fn session_action_requested() -> io::Result<SessionAction> {
    if event::poll(Duration::ZERO)?
        && let Event::Key(key) = event::read()?
    {
        if is_quit_key_event(key) {
            return Ok(SessionAction::Quit);
        }
        if is_infinite_toggle_key_event(key) {
            return Ok(SessionAction::ToggleInfinite);
        }
        if is_pause_toggle_key_event(key) {
            return Ok(SessionAction::TogglePause);
        }
    }

    Ok(SessionAction::None)
}
