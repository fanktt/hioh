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
use hioh::audio::{CuePlayer, MAX_DRAIN};
use hioh::cli::{Args, DEFAULT_CYCLES, Mode};
use hioh::core::patterns::Pattern;
use hioh::core::rendering::{
    Direction, phase_accessible_label, phase_label, phase_plain_progress_bar, phase_progress_bar,
};
use hioh::core::{
    BreathingSession, SessionAction, SessionSnapshot, SessionStatus, audio_cue_for_transition,
};
use hioh::menu::{MenuSelection, select_session};
use hioh::persistence;
use hioh::session::{
    START_DELAY_SECONDS, aligned_phase_label, bottom_anchor_row, countdown_anchor_row,
    countdown_start_line, cycle_status_label, is_infinite_toggle_key_event, is_quit_key_event,
    progress_bar_line, progress_bar_width_to_cycle, raw_line,
};

fn main() -> io::Result<()> {
    let args = Args::parse();
    let colors_enabled = !args.no_color && std::env::var_os("NO_COLOR").is_none() && !args.plain;
    let remembered_sound = persistence::load_sound().unwrap_or(false);
    let (selection, sound) = match args.mode {
        Some(mode) => (
            MenuSelection {
                mode,
                cycles: args.cycles,
                seconds: args.seconds,
            },
            args.sound_override().unwrap_or(remembered_sound),
        ),
        None => {
            let defaults = persistence::load().unwrap_or(MenuSelection {
                mode: Mode::Box,
                cycles: DEFAULT_CYCLES,
                seconds: 4,
            });
            let sound = args.sound_override().unwrap_or(remembered_sound);
            match select_session(&defaults, sound, colors_enabled) {
                Ok((s, sound)) => {
                    if let Err(err) = persistence::save(&s) {
                        eprintln!("warning: failed to save defaults: {err}");
                    }
                    if let Err(err) = persistence::save_sound(sound) {
                        eprintln!("warning: failed to save sound preference: {err}");
                    }
                    (s, sound)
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
    // Open the device before the screen is taken over, so the countdown
    // redraw covers anything the audio stack might print while it starts.
    let mut player = if sound {
        CuePlayer::open()
    } else {
        CuePlayer::disabled()
    };
    let _raw_mode = RawMode::enable()?;
    let render_options = RenderOptions {
        plain: args.plain,
        colors_enabled,
        bell: args.bell,
        infinite: args.infinite,
    };
    if wait_before_start(START_DELAY_SECONDS, &pattern, render_options)? {
        player.stop();
        return Ok(());
    }
    let outcome = run_session(
        &pattern,
        selection.cycles,
        args.tick_ms,
        direction,
        render_options,
        &mut player,
    );
    match outcome {
        // The End Chime plays out before the program exits; a quit or an
        // error fades everything out at once.
        Ok(SessionStatus::Completed) => player.drain(MAX_DRAIN),
        _ => player.stop(),
    }
    outcome.map(|_| ())
}

#[derive(Debug, Clone, Copy)]
struct RenderOptions {
    plain: bool,
    colors_enabled: bool,
    bell: bool,
    infinite: bool,
}

#[derive(Debug, Clone, Copy)]
struct SessionActionEvent {
    action: SessionAction,
    host_time_ms: u64,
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
    player: &mut CuePlayer,
) -> io::Result<SessionStatus> {
    let tick_ms = if options.plain {
        tick_ms.max(1_000)
    } else {
        tick_ms.max(50)
    };
    let mut stdout = io::stdout();
    let start = Instant::now();
    let mut session = BreathingSession::new(pattern.clone(), cycles, options.infinite)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidInput, format!("{error:?}")))?;
    let mut pending_action: Option<SessionActionEvent> = None;
    let mut last_phase: Option<(u32, usize)> = None;
    let mut last_cue_label: Option<&'static str> = None;

    loop {
        let (now_ms, action) = if let Some(pending) = pending_action.take() {
            (pending.host_time_ms, pending.action)
        } else {
            let action = session_action_requested()?;
            (start.elapsed().as_millis() as u64, action)
        };
        let snapshot = session.advance_to(now_ms, action);

        match snapshot.status() {
            SessionStatus::Running => {
                let phase_key = (snapshot.cycle(), snapshot.phase_index());
                if options.bell && last_phase != Some(phase_key) {
                    write!(stdout, "\x07")?;
                }
                last_phase = Some(phase_key);
                let label = phase_label(snapshot.phase_kind());
                if let Some(cue) = audio_cue_for_transition(last_cue_label, label) {
                    player.play_cue(cue, snapshot.phase_seconds());
                }
                last_cue_label = Some(label);
                draw_running_session(&mut stdout, pattern, snapshot, direction, options)?;
            }
            SessionStatus::Completed => {
                draw_running_session(&mut stdout, pattern, snapshot, direction, options)?;
                player.play_end_chime();
                show_elapsed(&mut stdout, snapshot.active_elapsed_ms(), true)?;
                return Ok(SessionStatus::Completed);
            }
            SessionStatus::Quit => {
                show_elapsed(&mut stdout, snapshot.active_elapsed_ms(), false)?;
                return Ok(SessionStatus::Quit);
            }
        }

        let elapsed_ms = start.elapsed().as_millis() as u64;
        let next_tick = (elapsed_ms / tick_ms)
            .saturating_add(1)
            .saturating_mul(tick_ms);
        let until_next_tick = Duration::from_millis(next_tick.saturating_sub(elapsed_ms));
        let sleep_duration = until_next_tick.min(Duration::from_millis(snapshot.remaining_ms()));
        pending_action = sleep_or_session_action(sleep_duration, Some(&start))?;
    }
}

fn draw_running_session(
    stdout: &mut impl Write,
    pattern: &Pattern,
    snapshot: SessionSnapshot,
    direction: Direction,
    options: RenderOptions,
) -> io::Result<()> {
    let remaining_seconds = snapshot.remaining_ms().div_ceil(1_000);
    let label = if options.plain {
        phase_accessible_label(snapshot.phase_kind())
    } else {
        phase_label(snapshot.phase_kind())
    };
    let aligned_label = aligned_phase_label(label);
    let cycle_label = cycle_status_label(
        snapshot.cycle(),
        snapshot.total_cycles(),
        snapshot.infinite(),
        options.plain,
    );
    let bar_width = progress_bar_width_to_cycle(
        pattern.display_name(),
        &aligned_label,
        remaining_seconds,
        snapshot.cycle(),
    );
    let bar = if options.plain {
        phase_plain_progress_bar(
            snapshot.phase_kind(),
            snapshot.progress(),
            bar_width,
            direction,
        )
    } else {
        phase_progress_bar(
            snapshot.phase_kind(),
            snapshot.progress(),
            bar_width,
            direction,
        )
    };

    // Flash the phase label for the first 600ms of a new phase.
    let elapsed_ms = snapshot.phase_elapsed_ms();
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
    stdout.flush()
}

fn show_elapsed(stdout: &mut impl Write, active_elapsed_ms: u64, complete: bool) -> io::Result<()> {
    let total_seconds = active_elapsed_ms / 1_000;
    let mins = total_seconds / 60;
    let secs = total_seconds % 60;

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
        sleep_or_session_action(duration, None)?,
        Some(SessionActionEvent {
            action: SessionAction::Quit,
            ..
        })
    ))
}

fn sleep_or_session_action(
    duration: Duration,
    host_clock: Option<&Instant>,
) -> io::Result<Option<SessionActionEvent>> {
    let poll_interval = Duration::from_millis(50);
    let mut slept = Duration::ZERO;

    while slept < duration {
        let action = session_action_requested()?;
        if action != SessionAction::None {
            return Ok(Some(SessionActionEvent {
                action,
                host_time_ms: host_clock
                    .map(|start| start.elapsed().as_millis() as u64)
                    .unwrap_or_default(),
            }));
        }

        let remaining = duration.saturating_sub(slept);
        let step = remaining.min(poll_interval);
        thread::sleep(step);
        slept += step;
    }

    Ok(None)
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
    }

    Ok(SessionAction::None)
}
