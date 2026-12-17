use hioh_core::{
    BreathingSession, Cycle, Direction, Pattern, Phase, PhaseKind, SessionAction, SessionError,
    SessionStatus, phase_accessible_label, phase_label, phase_plain_progress_bar,
    phase_progress_bar,
};

/// Deterministic SplitMix64 PRNG so property tests are fast, zero-dependency, and reproducible.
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
    fn f64_unit(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / ((1u64 << 53) as f64))
    }
}

/// Simple, unoptimized step-by-step reference model of BreathingSession (specification oracle).
struct RefSession {
    phases: Vec<(PhaseKind, u64)>,
    cycles: u32,
    infinite: bool,
    status: SessionStatus,
    cycle: u32,
    phase_index: usize,
    phase_elapsed_ms: u128,
    active_elapsed_ms: u64,
    last_host_time_ms: u64,
}

impl RefSession {
    fn new(pattern: &Pattern, cycles: u32, infinite: bool) -> Self {
        Self {
            phases: pattern
                .phases()
                .iter()
                .map(|p| (p.kind(), p.seconds()))
                .collect(),
            cycles,
            infinite,
            status: SessionStatus::Running,
            cycle: 1,
            phase_index: 0,
            phase_elapsed_ms: 0,
            active_elapsed_ms: 0,
            last_host_time_ms: 0,
        }
    }

    fn advance_to(&mut self, host_time_ms: u64, action: SessionAction) {
        let mono = host_time_ms.max(self.last_host_time_ms);
        let mut rem = u128::from(mono - self.last_host_time_ms);
        self.last_host_time_ms = mono;

        let defer = action != SessionAction::None;
        let mut reached_boundary = false;
        if self.status == SessionStatus::Running {
            while rem > 0 && self.status == SessionStatus::Running {
                let dur = u128::from(self.phases[self.phase_index].1) * 1_000;
                let left = dur - self.phase_elapsed_ms;
                let take = rem.min(left);
                self.phase_elapsed_ms += take;
                self.active_elapsed_ms = self.active_elapsed_ms.saturating_add(take as u64);
                rem -= take;
                if self.phase_elapsed_ms < dur {
                    break;
                }
                if defer && rem == 0 {
                    reached_boundary = true;
                    break;
                }
                self.advance_phase();
            }
        }
        if self.status == SessionStatus::Running {
            match action {
                SessionAction::None => {}
                SessionAction::ToggleInfinite => self.infinite = !self.infinite,
                SessionAction::Quit => self.status = SessionStatus::Quit,
            }
        }
        if reached_boundary && self.status == SessionStatus::Running {
            self.advance_phase();
        }
    }

    fn advance_phase(&mut self) {
        if self.phase_index + 1 < self.phases.len() {
            self.phase_index += 1;
            self.phase_elapsed_ms = 0;
        } else if self.infinite || self.cycle < self.cycles {
            self.cycle = self.cycle.saturating_add(1);
            self.phase_index = 0;
            self.phase_elapsed_ms = 0;
        } else {
            self.status = SessionStatus::Completed;
        }
    }
}

fn dot_count(c: char) -> u32 {
    if c == ' ' {
        0
    } else {
        let code = c as u32;
        assert!((0x2800..=0x28FF).contains(&code), "non-braille char: {c:?}");
        (code - 0x2800).count_ones()
    }
}

// --- Formal Equivalence & Session Invariants (S1..S7, CE1, CE2, CE7) ---

#[test]
fn prop_o1_session_matches_step_by_step_reference_model() {
    let mut rng = Rng(0xA11C_E500_0001);
    let kinds = [
        PhaseKind::Inhale,
        PhaseKind::HoldFull,
        PhaseKind::Exhale,
        PhaseKind::HoldEmpty,
    ];
    let actions = [
        SessionAction::None,
        SessionAction::None,
        SessionAction::None,
        SessionAction::ToggleInfinite,
        SessionAction::Quit,
    ];

    for trial in 0..2_000 {
        let n = 1 + rng.usize(4);
        let phases: Vec<Phase> = (0..n)
            .map(|_| Phase::new(kinds[rng.usize(4)], 1 + (rng.next_u64() % 5)))
            .collect();
        let pattern = Pattern::new("custom", Cycle::new(phases).unwrap());
        let cycles = 1 + (rng.next_u64() % 6) as u32;
        let infinite = rng.next_u64().is_multiple_of(2);

        let mut fast = BreathingSession::new(pattern.clone(), cycles, infinite).unwrap();
        let mut oracle = RefSession::new(&pattern, cycles, infinite);

        let mut host_t = 0u64;
        for step in 0..25 {
            // Mix backward timestamps, zero deltas, exact boundaries, and multi-cycle jumps.
            let delta_mode = rng.usize(5);
            let next_t = match delta_mode {
                0 => host_t.saturating_sub(rng.next_u64() % 5_000), // non-monotonic!
                1 => host_t,                                        // exact 0 delta
                2 => host_t + (rng.next_u64() % 5) * 1_000,         // exact second boundary
                3 => host_t + (rng.next_u64() % 25_000),            // multi-cycle jump
                _ => host_t + (rng.next_u64() % 1_500),             // sub-phase step
            };
            host_t = host_t.max(next_t);
            let action = actions[rng.usize(actions.len())];

            let prev_snap = fast.snapshot();
            let snap = fast.advance_to(next_t, action);
            oracle.advance_to(next_t, action);

            assert_eq!(snap.status(), oracle.status, "trial={trial} step={step}");
            assert_eq!(snap.cycle(), oracle.cycle, "trial={trial} step={step}");
            assert_eq!(
                snap.infinite(),
                oracle.infinite,
                "trial={trial} step={step}"
            );
            assert_eq!(
                snap.phase_index(),
                oracle.phase_index,
                "trial={trial} step={step}"
            );
            assert_eq!(
                snap.phase_elapsed_ms(),
                oracle.phase_elapsed_ms as u64,
                "trial={trial} step={step}"
            );
            assert_eq!(
                snap.active_elapsed_ms(),
                oracle.active_elapsed_ms,
                "trial={trial} step={step}"
            );

            // S1: phase index valid, cycle >= 1
            assert!(snap.phase_index() < pattern.phases().len());
            assert!(snap.cycle() >= 1);
            // S2: monotonic active_elapsed_ms and cycle
            assert!(snap.active_elapsed_ms() >= prev_snap.active_elapsed_ms());
            assert!(snap.cycle() >= prev_snap.cycle());
            // S3: terminal absorption
            if prev_snap.status() != SessionStatus::Running {
                assert_eq!(snap, prev_snap);
            }
            // S4: phase conservation & progress bounds
            let dur_ms = snap.phase_seconds() * 1_000;
            assert_eq!(snap.phase_elapsed_ms() + snap.remaining_ms(), dur_ms);
            if snap.status() == SessionStatus::Running {
                assert!(snap.phase_elapsed_ms() < dur_ms);
                assert!(snap.remaining_ms() > 0);
                assert!((0.0..1.0).contains(&snap.progress()));
            } else if snap.status() == SessionStatus::Completed {
                assert_eq!(snap.phase_index(), pattern.phases().len() - 1);
                assert_eq!(snap.remaining_ms(), 0);
                assert_eq!(snap.progress(), 1.0);
            }
        }
    }
}

#[test]
fn prop_session_semigroup_time_additivity_and_finite_conservation() {
    let mut rng = Rng(0x5E41_600B);
    for _ in 0..1_000 {
        let secs = 1 + (rng.next_u64() % 9);
        let pattern = match rng.usize(3) {
            0 => Pattern::box_breath(secs),
            1 => Pattern::equal(secs),
            _ => Pattern::four_seven_eight(),
        };
        let cycles = 1 + (rng.next_u64() % 10) as u32;
        let infinite = rng.next_u64().is_multiple_of(2);
        let t1 = rng.next_u64() % 200_000;
        let t2 = t1 + (rng.next_u64() % 200_000);

        let mut split = BreathingSession::new(pattern.clone(), cycles, infinite).unwrap();
        split.advance_to(t1, SessionAction::None);
        let snap_split = split.advance_to(t2, SessionAction::None);

        let mut direct = BreathingSession::new(pattern.clone(), cycles, infinite).unwrap();
        let snap_direct = direct.advance_to(t2, SessionAction::None);

        assert_eq!(snap_split, snap_direct);

        // S7: Finite conservation even on massive overshoot.
        if !infinite {
            let expected_total: u64 = pattern
                .phases()
                .iter()
                .map(|p| p.seconds() * 1_000)
                .sum::<u64>()
                * u64::from(cycles);
            let mut overshoot = BreathingSession::new(pattern, cycles, false).unwrap();
            let done =
                overshoot.advance_to(expected_total.saturating_add(999_999), SessionAction::None);
            assert_eq!(done.status(), SessionStatus::Completed);
            assert_eq!(done.active_elapsed_ms(), expected_total);
            assert_eq!(done.cycle(), cycles);
        }
    }
}

#[test]
fn counterexample_ce1_and_ce2_fixed_extreme_timestamps_and_u64_max_seconds() {
    // CE1: advancing to u64::MAX in infinite mode must terminate in O(1), never hang.
    let mut s = BreathingSession::new(Pattern::equal(1), 1, true).unwrap();
    let snap = s.advance_to(u64::MAX, SessionAction::None);
    assert_eq!(snap.status(), SessionStatus::Running);
    assert_eq!(snap.active_elapsed_ms(), u64::MAX);
    assert_eq!(snap.phase_index(), 1); // u64::MAX % 2000 == 1615 -> phase 1 (Exhale) at 615ms
    assert_eq!(snap.phase_elapsed_ms(), 615);

    // CE2: phase.seconds() == u64::MAX must NOT saturate phase_duration_ms to u64::MAX.
    let mut huge = BreathingSession::new(Pattern::equal(u64::MAX), 1, false).unwrap();
    let snap = huge.advance_to(u64::MAX, SessionAction::None);
    assert_eq!(snap.status(), SessionStatus::Running);
    assert_eq!(snap.phase_index(), 0);
    assert_eq!(snap.phase_elapsed_ms(), u64::MAX);
    assert!((snap.progress() - 0.001).abs() < 1e-6);

    // Validation errors.
    assert_eq!(
        BreathingSession::new(Pattern::box_breath(4), 0, false),
        Err(SessionError::ZeroCycles)
    );
    let bad = Pattern::new(
        "bad",
        Cycle::new(vec![
            Phase::new(PhaseKind::Inhale, 4),
            Phase::new(PhaseKind::Exhale, 0),
        ])
        .unwrap(),
    );
    assert_eq!(
        BreathingSession::new(bad, 1, false),
        Err(SessionError::ZeroDurationPhase { phase_index: 1 })
    );
}

// --- Rendering Invariants & Bug Regressions (R1..R4, CE4, f58c7f5, bd83c90) ---

#[test]
fn prop_rendering_width_alphabet_direction_and_out_of_bounds_progress() {
    let mut rng = Rng(0xBEEF_0042);
    let kinds = [
        PhaseKind::Inhale,
        PhaseKind::HoldFull,
        PhaseKind::Exhale,
        PhaseKind::HoldEmpty,
    ];
    let special_progress = [
        f64::NAN,
        f64::NEG_INFINITY,
        f64::INFINITY,
        -100.0,
        -1.0,
        -0.0,
        0.0,
        0.25,
        0.5,
        0.75,
        1.0,
        2.0,
        100.0,
    ];
    for &w in &[0usize, 1, 2, 3, 7, 8, 16, 32, 54, 64, 65, 100] {
        for &kind in &kinds {
            for &p in &special_progress {
                let fwd = phase_progress_bar(kind, p, w, Direction::Forward);
                let bwd = phase_progress_bar(kind, p, w, Direction::Backward);

                // R1: exact width & valid Braille/space alphabet
                assert_eq!(fwd.chars().count(), w);
                assert_eq!(bwd.chars().count(), w);
                for c in fwd.chars() {
                    let _ = dot_count(c);
                }

                // R2: direction reversal for inhale/exhale, symmetry for holds
                if matches!(kind, PhaseKind::Inhale | PhaseKind::Exhale) {
                    assert_eq!(bwd, fwd.chars().rev().collect::<String>());
                } else {
                    assert_eq!(bwd, fwd);
                }

                // Plain bar invariants
                let pf = phase_plain_progress_bar(kind, p, w, Direction::Forward);
                let pb = phase_plain_progress_bar(kind, p, w, Direction::Backward);
                assert_eq!(pf.chars().count(), w);
                assert!(pf.bytes().all(|b| b == b'#' || b == b'-'));
                if matches!(kind, PhaseKind::Inhale | PhaseKind::Exhale) {
                    assert_eq!(pb, pf.chars().rev().collect::<String>());
                } else {
                    assert_eq!(pb, pf);
                }
            }
        }
    }

    // CE4 explicit regressions: negative progress & NaN never invert or blank HoldFull.
    assert!(
        phase_progress_bar(PhaseKind::Inhale, -1.0, 8, Direction::Forward)
            .chars()
            .all(|c| dot_count(c) <= 2)
    );
    assert_eq!(
        phase_progress_bar(PhaseKind::Exhale, -1.0, 8, Direction::Forward),
        "⣿⣿⣿⣿⣿⣿⣿⣿"
    );
    assert_eq!(
        phase_progress_bar(PhaseKind::HoldFull, f64::NAN, 8, Direction::Forward),
        "⣿⣿⣿⣿⣿⣿⣿⣿"
    );

    // Randomized sweep over widths & progress values.
    for _ in 0..1_000 {
        let w = 1 + rng.usize(96);
        let p = rng.f64_unit();
        let kind = kinds[rng.usize(4)];
        let fwd = phase_progress_bar(kind, p, w, Direction::Forward);
        let bwd = phase_progress_bar(kind, p, w, Direction::Backward);
        assert_eq!(fwd.chars().count(), w);
        if matches!(kind, PhaseKind::Inhale | PhaseKind::Exhale) {
            assert_eq!(bwd, fwd.chars().rev().collect::<String>());
        } else {
            assert_eq!(bwd, fwd);
        }
        if kind == PhaseKind::HoldEmpty {
            assert!(fwd.chars().all(|c| dot_count(c) <= 2));
        }
        if kind == PhaseKind::HoldFull {
            // Density is symmetric around center: dot counts mirror across bar.
            let dots: Vec<u32> = fwd.chars().map(dot_count).collect();
            for i in 0..w / 2 {
                assert_eq!(dots[i], dots[w - 1 - i]);
            }
            assert!(dots.iter().all(|&d| d >= 5));
        }
    }
}

#[test]
fn prop_regression_bd83c90_empty_area_still_during_inhale_exhale_and_hold_empty_6_steps() {
    let mut rng = Rng(0xBD83_C900);
    for _ in 0..300 {
        let w = 16 + rng.usize(64);
        let p1 = rng.f64_unit() * 0.5;
        let p2 = rng.f64_unit() * 0.5;

        // During Inhale, cells strictly past max(edge) + 2 are in the empty region and MUST NOT flicker.
        let b1: Vec<char> = phase_progress_bar(PhaseKind::Inhale, p1, w, Direction::Forward)
            .chars()
            .collect();
        let b2: Vec<char> = phase_progress_bar(PhaseKind::Inhale, p2, w, Direction::Forward)
            .chars()
            .collect();
        let safe_start = ((0.25 * w as f64).ceil() as usize + 3).min(w);
        assert_eq!(&b1[safe_start..], &b2[safe_start..]);

        // During Exhale (for p1, p2 in [0.6, 1.0]), cells past (1 - 0.36)*w + 3 are empty and MUST NOT flicker.
        let e1: Vec<char> =
            phase_progress_bar(PhaseKind::Exhale, 0.6 + p1 * 0.8, w, Direction::Forward)
                .chars()
                .collect();
        let e2: Vec<char> =
            phase_progress_bar(PhaseKind::Exhale, 0.6 + p2 * 0.8, w, Direction::Forward)
                .chars()
                .collect();
        let safe_ex = ((0.64 * w as f64).ceil() as usize + 3).min(w);
        assert_eq!(&e1[safe_ex..], &e2[safe_ex..]);
    }

    // HoldEmpty: constant within each 1/6 bucket, gently animates across buckets, always sparse (f58c7f5).
    for bucket in 0..6 {
        let a = phase_progress_bar(
            PhaseKind::HoldEmpty,
            (bucket as f64 + 0.1) / 6.0,
            54,
            Direction::Forward,
        );
        let b = phase_progress_bar(
            PhaseKind::HoldEmpty,
            (bucket as f64 + 0.9) / 6.0,
            54,
            Direction::Forward,
        );
        assert_eq!(a, b);
        let lit = a.chars().filter(|&c| c != ' ').count();
        assert!(
            lit < 27,
            "regression f58c7f5: HoldEmpty stars must stay sparse, got {lit}/54"
        );
    }
    let f0 = phase_progress_bar(PhaseKind::HoldEmpty, 0.0, 54, Direction::Forward);
    let f3 = phase_progress_bar(PhaseKind::HoldEmpty, 0.5, 54, Direction::Forward);
    assert_ne!(f0, f3, "HoldEmpty should gently animate across steps");
}

#[test]
fn prop_labels_and_pattern_constructors() {
    let mut rng = Rng(0x1234_5678);
    for _ in 0..200 {
        let s = 1 + rng.next_u64();
        let eq = Pattern::equal(s);
        assert_eq!(eq.phase_kinds(), vec![PhaseKind::Inhale, PhaseKind::Exhale]);
        assert_eq!(eq.phase_seconds(), vec![s, s]);
        let bx = Pattern::box_breath(s);
        assert_eq!(
            bx.phase_kinds(),
            vec![
                PhaseKind::Inhale,
                PhaseKind::HoldFull,
                PhaseKind::Exhale,
                PhaseKind::HoldEmpty
            ]
        );
        assert_eq!(bx.phase_seconds(), vec![s, s, s, s]);
    }
    assert_eq!(phase_label(PhaseKind::HoldFull), "Hold");
    assert_eq!(phase_label(PhaseKind::HoldEmpty), "Hold");
    assert_ne!(
        phase_accessible_label(PhaseKind::HoldFull),
        phase_accessible_label(PhaseKind::HoldEmpty)
    );
}
