use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

use clap::Parser;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use hioh::cli::{Args, MAX_CYCLES, Mode};
use hioh::menu::{MenuField, MenuSelection, MenuState};
use hioh::persistence;
use hioh::session::{
    bottom_anchor_row, countdown_start_line, countdown_values, cycle_status_label,
    is_infinite_toggle_key_event, is_quit_key_event, progress_bar_width_to_cycle,
};

struct Rng(u64);
impl Rng {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn usize(&mut self, bound: usize) -> usize {
        (self.next_u64() as usize) % bound
    }
}

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_config_path() -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let mut path = std::env::temp_dir();
    path.push(format!("hioh-prop-persist-{}-{n}", std::process::id()));
    path.push("last");
    path
}

// --- Regression 153173f: CLI validation property test ---

#[test]
fn prop_regression_153173f_cli_accepts_iff_cycles_in_1_to_99_and_seconds_ge_1() {
    let mut rng = Rng(0x1531_73F0);
    let modes = ["box", "equal", "478", "four-seven-eight"];

    for c in [0u64, 1, 2, 50, 99, 100, 101, u32::MAX as u64] {
        for s in [0u64, 1, 4, 60, u64::MAX] {
            let mode = modes[rng.usize(modes.len())];
            let res = Args::try_parse_from([
                "hioh",
                mode,
                "--cycles",
                &c.to_string(),
                "--seconds",
                &s.to_string(),
            ]);
            let should_ok = (1..=u64::from(MAX_CYCLES)).contains(&c) && s >= 1;
            assert_eq!(res.is_ok(), should_ok, "mode={mode} cycles={c} seconds={s}");
        }
    }
}

// --- Regression 153173f + Counterexample CE5: Persistence property tests ---

#[test]
fn prop_regression_153173f_and_ce5_persistence_roundtrip_isolation_and_dedup() {
    let mut rng = Rng(0xCE05_0001);
    let modes = [Mode::Box, Mode::Equal, Mode::FourSevenEight];

    // Explicit CE5 regression: duplicate keys in existing file must NEVER shadow saved values.
    let dup_path = temp_config_path();
    fs::create_dir_all(dup_path.parent().unwrap()).unwrap();
    fs::write(
        &dup_path,
        "junk\nlast_mode=equal\nlast_mode=box\nbox_seconds=4\nbox_seconds=9\nbox_cycles=12\nbox_cycles=77\n",
    )
    .unwrap();
    let saved = MenuSelection {
        mode: Mode::Box,
        seconds: 6,
        cycles: 5,
    };
    persistence::save_at(&dup_path, &saved).unwrap();
    assert_eq!(persistence::load_at(&dup_path), Some(saved));
    let _ = fs::remove_dir_all(dup_path.parent().unwrap());

    // Missing file returns None.
    assert!(persistence::load_at(&temp_config_path()).is_none());

    // Randomized round-trip, mode isolation, clamping, and junk resilience.
    let path = temp_config_path();
    let mut expected: [Option<MenuSelection>; 3] = [None, None, None];
    for _ in 0..80 {
        // Inject random malformed lines and duplicate keys before saving.
        if path.exists() && rng.next_u64().is_multiple_of(3) {
            let mut content = fs::read_to_string(&path).unwrap_or_default();
            content.push_str("malformed_line_without_equals\n  = \nunknown_key=123\n");
            fs::write(&path, content).unwrap();
        }
        let idx = rng.usize(3);
        let mode = modes[idx];
        let raw_cycles = match rng.usize(5) {
            0 => 0,
            1 => 100 + (rng.next_u64() % 500) as u32,
            _ => (rng.next_u64() % 120) as u32,
        };
        let raw_seconds = match rng.usize(5) {
            0 => 0,
            1 => u64::MAX,
            _ => rng.next_u64() % 10_000,
        };
        let sel = MenuSelection {
            mode,
            cycles: raw_cycles,
            seconds: raw_seconds,
        };
        persistence::save_at(&path, &sel).unwrap();

        let clamped = MenuSelection {
            mode,
            cycles: raw_cycles.clamp(1, MAX_CYCLES),
            seconds: raw_seconds.max(1),
        };
        expected[idx] = Some(clamped);

        // Read-your-own-writes.
        assert_eq!(persistence::load_at(&path), Some(clamped));
        // Mode isolation: all other previously saved modes remain intact.
        for (other_idx, exp) in expected.iter().enumerate() {
            if let Some(exp_sel) = exp {
                assert_eq!(
                    persistence::load_for_mode_at(&path, modes[other_idx]),
                    Some(*exp_sel)
                );
            }
        }
    }
    let _ = fs::remove_dir_all(path.parent().unwrap());
}

#[test]
fn persistence_parser_handles_malformed_lines_and_clamping() {
    let content = "not_a_pair\nlast_mode=equal\nequal_seconds=5\nequal_cycles=2\n";
    let loaded = persistence::parse(content, Mode::Equal).unwrap();
    assert_eq!(
        loaded,
        MenuSelection {
            mode: Mode::Equal,
            seconds: 5,
            cycles: 2
        }
    );

    let clamped =
        persistence::parse("last_mode=box\nbox_seconds=0\nbox_cycles=100\n", Mode::Box).unwrap();
    assert_eq!(
        clamped,
        MenuSelection {
            mode: Mode::Box,
            seconds: 1,
            cycles: 99
        }
    );

    assert_eq!(
        persistence::parse_last_mode("junk\nx=y\nlast_mode=box\n"),
        Some(Mode::Box)
    );
}

// --- Native Menu, Layout & Key Invariants (N2, N3, 211d9ad) ---

#[test]
fn prop_menu_state_invariants_across_arbitrary_key_sequences() {
    let mut rng = Rng(0xAE40_1234);
    let modes = [Mode::Box, Mode::Equal, Mode::FourSevenEight];
    for _ in 0..200 {
        let mut state = MenuState::new(&MenuSelection {
            mode: modes[rng.usize(3)],
            cycles: (rng.next_u64() % 200) as u32,
            seconds: rng.next_u64() % 10,
        });
        for _ in 0..30 {
            match rng.usize(4) {
                0 => state.next_field(),
                1 => state.prev_field(),
                2 => state.increase(),
                _ => state.decrease(),
            }
            assert!((1..=MAX_CYCLES).contains(&state.cycles()));
            assert!(state.seconds() >= 1);
            if state.mode() == Mode::FourSevenEight {
                assert_ne!(state.focus(), MenuField::Seconds);
                assert!(!state.mode_uses_seconds());
                assert_eq!(
                    state.all_fields(),
                    vec![MenuField::Mode, MenuField::Cycles, MenuField::Sound]
                );
            } else {
                assert!(state.mode_uses_seconds());
                assert_eq!(
                    state.all_fields(),
                    vec![
                        MenuField::Mode,
                        MenuField::Seconds,
                        MenuField::Cycles,
                        MenuField::Sound
                    ]
                );
            }
        }
    }
}

#[test]
fn prop_native_layout_countdown_and_key_disjointness() {
    let mut rng = Rng(0x7A70_0001);

    // progress_bar_width_to_cycle allocation-free equivalence to format-string oracle.
    let mode_names = ["Box", "Equal", "4-7-8", "αβγ"];
    let labels = ["Inhale", "Exhale", "Hold  ", "Hold after inhale"];
    for _ in 0..500 {
        let m = mode_names[rng.usize(mode_names.len())];
        let l = labels[rng.usize(labels.len())];
        let s = if rng.next_u64().is_multiple_of(5) {
            u64::MAX
        } else {
            rng.next_u64() % 1_000_000
        };
        let c = rng.next_u64() as u32;
        let oracle = format!("[Mode: {m}] [Phase: {l} for {s}s] [Cycle: {c}/")
            .chars()
            .count()
            .saturating_sub(2)
            .max(1);
        assert_eq!(progress_bar_width_to_cycle(m, l, s, c), oracle);
    }

    // bottom_anchor_row invariants
    for h in [0u16, 1, 2, 3, 10, 24, u16::MAX] {
        for b in [0u16, 1, 2, 3, 10, u16::MAX] {
            let row = bottom_anchor_row(h, b);
            assert!(row <= h);
            if h >= b {
                assert_eq!(row + b, h);
            } else {
                assert_eq!(row, 0);
            }
        }
    }

    // Countdown values & regression 211d9ad start line
    for n in 0u64..=10 {
        let vals = countdown_values(n);
        assert_eq!(vals.len(), n as usize);
        assert!(vals.windows(2).all(|w| w[0] == w[1] + 1));
        assert!(countdown_start_line(n).starts_with("Exhale, starting in "));
    }

    // Cycle status label format
    assert_eq!(cycle_status_label(1, 12, true, false), "1/∞");
    assert_eq!(cycle_status_label(1, 12, true, true), "1/inf");
    assert_eq!(cycle_status_label(1, 12, false, false), "1/12");

    // Key classification disjointness over ASCII chars × modifier combinations.
    let mods = [
        KeyModifiers::NONE,
        KeyModifiers::SHIFT,
        KeyModifiers::CONTROL,
        KeyModifiers::ALT,
        KeyModifiers::CONTROL | KeyModifiers::SHIFT,
    ];
    for ch in '\0'..='\x7f' {
        for &m in &mods {
            let ev = KeyEvent::new(KeyCode::Char(ch), m);
            assert!(
                !(is_quit_key_event(ev) && is_infinite_toggle_key_event(ev)),
                "key event {ev:?} classified as both quit and infinite toggle"
            );
        }
    }
}
