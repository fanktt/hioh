# Differentiated Hold Phases Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Split `PhaseKind::Hold` into `HoldFull` (post-inhale) and `HoldEmpty` (post-exhale), each with a distinct Braille density animation.

**Architecture:** `patterns.rs` owns the enum change and constructor updates. `rendering.rs` replaces the single `hold_braille_ripple` with two functions sharing a `hold_wave` helper, and adds `FULL_DENSITY`/`EMPTY_DENSITY` constants. Both test files are updated to reference the new variants. No new modules, no new dependencies.

**Tech Stack:** Rust standard library only.

---

## File Map

| File | Change |
|---|---|
| `src/patterns.rs` | Replace `Hold` with `HoldFull`/`HoldEmpty`; update constructors |
| `src/rendering.rs` | Add constants, extract `hold_wave`, add `hold_full_ripple`/`hold_empty_ripple`, update matches |
| `tests/rendering.rs` | Full replacement — new hold tests, updated bar_length and phase_label |
| `tests/breathing_patterns.rs` | Update expected `phase_kinds()` for 478 and box patterns |

---

### Task 1: Write Failing Tests

**Files:**
- Modify: `tests/rendering.rs`
- Modify: `tests/breathing_patterns.rs`

- [ ] **Step 1: Replace tests/rendering.rs**

```rust
use ayataka::patterns::PhaseKind;
use ayataka::rendering::{phase_label, phase_progress_bar};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::HoldFull), "Hold");
    assert_eq!(phase_label(PhaseKind::HoldEmpty), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn inhale_is_empty_at_start_and_full_at_end() {
    let empty = phase_progress_bar(PhaseKind::Inhale, 0.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "inhale at 0.0 should be empty, got: {empty}"
    );

    let full = phase_progress_bar(PhaseKind::Inhale, 1.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());
}

#[test]
fn exhale_is_full_at_start_and_empty_at_end() {
    let full = phase_progress_bar(PhaseKind::Exhale, 0.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());

    let empty = phase_progress_bar(PhaseKind::Exhale, 1.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(
        empty.chars().all(|c| c == ' '),
        "exhale at 1.0 should be empty, got: {empty}"
    );
}

#[test]
fn inhale_easing_is_slow_at_start() {
    let bar = phase_progress_bar(PhaseKind::Inhale, 0.5, 10);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space < 5,
        "ease_in at 0.5 should be less than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn exhale_easing_is_fast_at_start() {
    let bar = phase_progress_bar(PhaseKind::Exhale, 0.5, 10);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space > 5,
        "ease_out at 0.5 should be more than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn bar_length_always_equals_total_width() {
    for width in [1, 8, 16, 32] {
        for (kind, progress) in [
            (PhaseKind::Inhale, 0.0),
            (PhaseKind::Inhale, 0.5),
            (PhaseKind::Inhale, 1.0),
            (PhaseKind::Exhale, 0.0),
            (PhaseKind::Exhale, 0.5),
            (PhaseKind::Exhale, 1.0),
            (PhaseKind::HoldFull, 0.0),
            (PhaseKind::HoldFull, 0.25),
            (PhaseKind::HoldFull, 0.5),
            (PhaseKind::HoldEmpty, 0.0),
            (PhaseKind::HoldEmpty, 0.25),
            (PhaseKind::HoldEmpty, 0.5),
        ] {
            let bar = phase_progress_bar(kind, progress, width);
            assert_eq!(
                bar.chars().count(),
                width,
                "bar should have {width} chars for {kind:?} at {progress}, got: {bar}"
            );
        }
    }
}

#[test]
fn hold_full_is_dense_at_rest() {
    // progress=0.0 → wave=0.0 → all cells at FULL_DENSITY → ⣿
    let bar = phase_progress_bar(PhaseKind::HoldFull, 0.0, 8);
    assert!(
        bar.chars().all(|c| c == '⣿'),
        "HoldFull at rest should be all ⣿, got: {bar}"
    );
}

#[test]
fn hold_empty_is_sparse_at_rest() {
    // progress=0.0 → wave=0.0 → all cells at EMPTY_DENSITY → ⣀
    let bar = phase_progress_bar(PhaseKind::HoldEmpty, 0.0, 8);
    assert!(
        bar.chars().all(|c| c == '⣀'),
        "HoldEmpty at rest should be all ⣀, got: {bar}"
    );
}

#[test]
fn hold_full_ripple_dips_at_center_on_peak() {
    // progress=0.25 → wave=1.0: edges stay ⣿, center dips lower
    let bar = phase_progress_bar(PhaseKind::HoldFull, 0.25, 8);
    let chars: Vec<char> = bar.chars().collect();
    assert_eq!(chars[0], '⣿', "HoldFull peak: left edge should be ⣿, got: {bar}");
    assert_eq!(chars[7], '⣿', "HoldFull peak: right edge should be ⣿, got: {bar}");
    assert_ne!(chars[3], '⣿', "HoldFull peak: center-left should dip below ⣿, got: {bar}");
    assert_ne!(chars[4], '⣿', "HoldFull peak: center-right should dip below ⣿, got: {bar}");
}

#[test]
fn hold_empty_ripple_rises_at_center_on_peak() {
    // progress=0.25 → wave=1.0: center rises above ⣀
    let bar = phase_progress_bar(PhaseKind::HoldEmpty, 0.25, 8);
    let chars: Vec<char> = bar.chars().collect();
    assert_ne!(chars[3], '⣀', "HoldEmpty peak: center-left should rise above ⣀, got: {bar}");
    assert_ne!(chars[4], '⣀', "HoldEmpty peak: center-right should rise above ⣀, got: {bar}");
}
```

- [ ] **Step 2: Replace tests/breathing_patterns.rs**

```rust
use ayataka::patterns::{Pattern, PhaseKind};

#[test]
fn equal_pattern_uses_same_duration_for_inhale_and_exhale() {
    let pattern = Pattern::equal(4);

    assert_eq!(pattern.name(), "equal");
    assert_eq!(
        pattern.phase_kinds(),
        vec![PhaseKind::Inhale, PhaseKind::Exhale]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 4]);
}

#[test]
fn four_seven_eight_pattern_uses_expected_sequence() {
    let pattern = Pattern::four_seven_eight();

    assert_eq!(pattern.name(), "478");
    assert_eq!(
        pattern.phase_kinds(),
        vec![PhaseKind::Inhale, PhaseKind::HoldFull, PhaseKind::Exhale]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 7, 8]);
}

#[test]
fn box_pattern_uses_four_equal_phases() {
    let pattern = Pattern::box_breath(4);

    assert_eq!(pattern.name(), "box");
    assert_eq!(
        pattern.phase_kinds(),
        vec![
            PhaseKind::Inhale,
            PhaseKind::HoldFull,
            PhaseKind::Exhale,
            PhaseKind::HoldEmpty,
        ]
    );
    assert_eq!(pattern.phase_seconds(), vec![4, 4, 4, 4]);
}
```

- [ ] **Step 3: Run tests to confirm compile error (red state)**

```bash
cargo test 2>&1 | head -20
```

Expected: compile error — `no variant or associated item named 'HoldFull' found for enum 'PhaseKind'`.

---

### Task 2: Implement Enum and Rendering Changes

**Files:**
- Modify: `src/patterns.rs`
- Modify: `src/rendering.rs`

- [ ] **Step 4: Replace src/patterns.rs**

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseKind {
    Inhale,
    HoldFull,
    Exhale,
    HoldEmpty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Phase {
    kind: PhaseKind,
    seconds: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pattern {
    name: &'static str,
    phases: Vec<Phase>,
}

impl Pattern {
    pub fn equal(seconds: u64) -> Self {
        Self {
            name: "equal",
            phases: vec![
                Phase { kind: PhaseKind::Inhale, seconds },
                Phase { kind: PhaseKind::Exhale, seconds },
            ],
        }
    }

    pub fn four_seven_eight() -> Self {
        Self {
            name: "478",
            phases: vec![
                Phase { kind: PhaseKind::Inhale, seconds: 4 },
                Phase { kind: PhaseKind::HoldFull, seconds: 7 },
                Phase { kind: PhaseKind::Exhale, seconds: 8 },
            ],
        }
    }

    pub fn box_breath(seconds: u64) -> Self {
        Self {
            name: "box",
            phases: vec![
                Phase { kind: PhaseKind::Inhale, seconds },
                Phase { kind: PhaseKind::HoldFull, seconds },
                Phase { kind: PhaseKind::Exhale, seconds },
                Phase { kind: PhaseKind::HoldEmpty, seconds },
            ],
        }
    }

    pub fn name(&self) -> &'static str {
        self.name
    }

    pub fn phase_kinds(&self) -> Vec<PhaseKind> {
        self.phases.iter().map(|phase| phase.kind).collect()
    }

    pub fn phase_seconds(&self) -> Vec<u64> {
        self.phases.iter().map(|phase| phase.seconds).collect()
    }

    pub fn phases(&self) -> &[Phase] {
        &self.phases
    }
}

impl Phase {
    pub fn kind(&self) -> PhaseKind {
        self.kind
    }

    pub fn seconds(&self) -> u64 {
        self.seconds
    }
}
```

- [ ] **Step 5: Replace src/rendering.rs**

```rust
use crate::patterns::PhaseKind;

const BRAILLE: [char; 8] = [' ', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿'];
const BASE_DENSITY: f64 = 5.0 / 7.0; // ⣶ — ripple peak for both hold types
const FULL_DENSITY: f64 = 1.0; // ⣿ — resting base for HoldFull
const EMPTY_DENSITY: f64 = 1.0 / 7.0; // ⣀ — resting base for HoldEmpty

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::HoldFull => "Hold",
        PhaseKind::Exhale => "Exhale",
        PhaseKind::HoldEmpty => "Hold",
    }
}

fn ease_in(t: f64) -> f64 {
    t * t
}

fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t) * (1.0 - t)
}

fn braille_char(density: f64) -> char {
    let idx = ((density.clamp(0.0, 1.0) * 7.0).round() as usize).min(7);
    BRAILLE[idx]
}

fn braille_bar(progress: f64, total_width: usize) -> String {
    let fill = progress.clamp(0.0, 1.0) * total_width as f64;
    (0..total_width)
        .map(|i| braille_char((fill - i as f64).clamp(0.0, 1.0)))
        .collect()
}

fn hold_wave(progress: f64) -> f64 {
    // Triangle wave: 0→1→0→1, period = 25% of phase duration, starts at rest
    1.0 - ((progress * 4.0 % 2.0) - 1.0).abs()
}

fn hold_full_ripple(progress: f64, total_width: usize) -> String {
    // Base: ⣿ (full). At peak: center dips toward ⣶, edges stay ⣿.
    let wave = hold_wave(progress);
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(FULL_DENSITY - (FULL_DENSITY - BASE_DENSITY) * ripple)
        })
        .collect()
}

fn hold_empty_ripple(progress: f64, total_width: usize) -> String {
    // Base: ⣀ (empty). At peak: center rises toward ⣶, edges stay ⣀.
    let wave = hold_wave(progress);
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(EMPTY_DENSITY + (BASE_DENSITY - EMPTY_DENSITY) * ripple)
        })
        .collect()
}

pub fn phase_progress_bar(kind: PhaseKind, progress: f64, total_width: usize) -> String {
    match kind {
        PhaseKind::Inhale => braille_bar(ease_in(progress), total_width),
        PhaseKind::Exhale => braille_bar(ease_out(1.0 - progress), total_width),
        PhaseKind::HoldFull => hold_full_ripple(progress, total_width),
        PhaseKind::HoldEmpty => hold_empty_ripple(progress, total_width),
    }
}
```

- [ ] **Step 6: Run tests to verify they pass**

```bash
cargo test
```

Expected: all tests pass (14 tests total across rendering, breathing_patterns, cli).

- [ ] **Step 7: Commit**

```bash
git add src/patterns.rs src/rendering.rs tests/rendering.rs tests/breathing_patterns.rs
git commit -m "feat: differentiate HoldFull and HoldEmpty phases with distinct animations"
```

---

### Task 3: Final Verification

- [ ] **Step 8: Run the full quality suite**

```bash
cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings
```

Expected: all three pass with no warnings or formatting diffs. Fix any formatting issues with `cargo fmt` before proceeding.

- [ ] **Step 9: Smoke-test box breathing to see both holds**

```bash
cargo run -- box --cycles 1
```

Watch for:
- **HoldFull** (after inhale): solid `⣿` bar with a center dip that pulses inward
- **HoldEmpty** (after exhale): sparse `⣀` bar with a center rise that pulses outward
