# Animation Improvements Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace ASCII progress bar with Braille dot rendering driven by smooth easing functions, and upgrade the Hold ripple to a Braille density gradient.

**Architecture:** All visual logic lives in `src/rendering.rs`. The public API changes from integer-second inputs to a single `f64` progress ratio (0.0–1.0). `main.rs` computes the ratio from `elapsed_ms / total_ms`. No new modules. Tests in `tests/rendering.rs` are fully replaced.

**Tech Stack:** Rust, no new dependencies.

---

## File Map

| File | Change |
|---|---|
| `src/rendering.rs` | Full replacement — easing fns, Braille char table, new `phase_progress_bar(kind, progress: f64, width)` |
| `src/main.rs` | One-line change: compute `progress: f64`, update call |
| `tests/rendering.rs` | Full replacement — new signature, easing + Braille boundary tests |

---

### Task 1: Write Failing Tests

**Files:**
- Modify: `tests/rendering.rs`

- [ ] **Step 1: Replace tests/rendering.rs with the new test suite**

```rust
use ayataka::patterns::PhaseKind;
use ayataka::rendering::{phase_label, phase_progress_bar};

#[test]
fn phase_labels_are_human_readable() {
    assert_eq!(phase_label(PhaseKind::Inhale), "Inhale");
    assert_eq!(phase_label(PhaseKind::Hold), "Hold");
    assert_eq!(phase_label(PhaseKind::Exhale), "Exhale");
}

#[test]
fn inhale_is_empty_at_start_and_full_at_end() {
    let empty = phase_progress_bar(PhaseKind::Inhale, 0.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(empty.chars().all(|c| c == ' '), "inhale at 0.0 should be empty, got: {empty}");

    let full = phase_progress_bar(PhaseKind::Inhale, 1.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());
}

#[test]
fn exhale_is_full_at_start_and_empty_at_end() {
    let full = phase_progress_bar(PhaseKind::Exhale, 0.0, 8);
    assert_eq!(full, "⣿⣿⣿⣿⣿⣿⣿⣿".to_string());

    let empty = phase_progress_bar(PhaseKind::Exhale, 1.0, 8);
    assert_eq!(empty.chars().count(), 8);
    assert!(empty.chars().all(|c| c == ' '), "exhale at 1.0 should be empty, got: {empty}");
}

#[test]
fn inhale_easing_is_slow_at_start() {
    // ease_in: at progress=0.5 visual fill = 0.25 * width, so fewer than half the chars are non-space
    let bar = phase_progress_bar(PhaseKind::Inhale, 0.5, 10);
    let non_space = bar.chars().filter(|&c| c != ' ').count();
    assert!(
        non_space < 5,
        "ease_in at 0.5 should be less than half filled, got {non_space}/10 in: {bar}"
    );
}

#[test]
fn exhale_easing_is_fast_at_start() {
    // ease_out: at progress=0.5 visual fill = 0.75 * width, so more than half the chars are non-space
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
            (PhaseKind::Hold, 0.0),
            (PhaseKind::Hold, 0.25),
            (PhaseKind::Hold, 0.5),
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
fn hold_ripple_is_uniform_at_rest() {
    // progress=0.0 → wave=0.0 → all cells at BASE_DENSITY → ⣶
    let bar = phase_progress_bar(PhaseKind::Hold, 0.0, 8);
    assert!(
        bar.chars().all(|c| c == '⣶'),
        "hold at rest (progress=0.0) should be uniform ⣶, got: {bar}"
    );
}

#[test]
fn hold_ripple_center_is_denser_than_edges_at_peak() {
    // progress=0.25 → wave=1.0 (peak)
    let bar = phase_progress_bar(PhaseKind::Hold, 0.25, 8);
    let chars: Vec<char> = bar.chars().collect();
    // Center cells (3 and 4) should be ⣿
    assert_eq!(chars[3], '⣿', "center-left should be ⣿ at peak, got: {bar}");
    assert_eq!(chars[4], '⣿', "center-right should be ⣿ at peak, got: {bar}");
    // Edge cells should not be ⣿
    assert_ne!(chars[0], '⣿', "left edge should not be ⣿ at peak, got: {bar}");
    assert_ne!(chars[7], '⣿', "right edge should not be ⣿ at peak, got: {bar}");
}
```

- [ ] **Step 2: Run tests to confirm compile error (red state)**

```bash
cargo test 2>&1 | head -30
```

Expected: compile error referencing mismatched types or missing items (`bar_width`, `phase_bar_width` no longer imported; `phase_progress_bar` called with `f64` vs `u64`).

---

### Task 2: Implement New rendering.rs

**Files:**
- Modify: `src/rendering.rs`

- [ ] **Step 3: Replace src/rendering.rs with the new implementation**

```rust
use crate::patterns::PhaseKind;

const BRAILLE: [char; 8] = [' ', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿'];
const BASE_DENSITY: f64 = 5.0 / 7.0; // ⣶ — the "resting" density for Hold

pub fn phase_label(kind: PhaseKind) -> &'static str {
    match kind {
        PhaseKind::Inhale => "Inhale",
        PhaseKind::Hold => "Hold",
        PhaseKind::Exhale => "Exhale",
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

fn hold_braille_ripple(progress: f64, total_width: usize) -> String {
    // Triangle wave: 0→1→0→1 with period = 25% of phase duration
    let wave = 1.0 - ((progress * 4.0 % 2.0) - 1.0).abs();
    let center = (total_width as f64 - 1.0) / 2.0;
    let half_width = total_width as f64 / 2.0;
    (0..total_width)
        .map(|i| {
            let dist = (i as f64 - center).abs() / half_width;
            let ripple = (wave - dist).max(0.0);
            braille_char(BASE_DENSITY + (1.0 - BASE_DENSITY) * ripple)
        })
        .collect()
}

pub fn phase_progress_bar(kind: PhaseKind, progress: f64, total_width: usize) -> String {
    match kind {
        PhaseKind::Inhale => braille_bar(ease_in(progress), total_width),
        PhaseKind::Exhale => braille_bar(ease_out(1.0 - progress), total_width),
        PhaseKind::Hold => hold_braille_ripple(progress, total_width),
    }
}
```

- [ ] **Step 4: Run tests to verify they pass**

```bash
cargo test
```

Expected: all tests pass. If any fail, fix the implementation before proceeding.

- [ ] **Step 5: Commit**

```bash
git add src/rendering.rs tests/rendering.rs
git commit -m "feat: replace ASCII bar with Braille rendering and easing"
```

---

### Task 3: Update main.rs Call Site

**Files:**
- Modify: `src/main.rs`

The current call site passes integer seconds; change to pass `f64` progress ratio.

- [ ] **Step 6: Update the bar computation in main.rs**

Current code (`src/main.rs:36`):
```rust
let bar = phase_progress_bar(phase.kind(), elapsed_ms / 1_000, phase.seconds(), 32);
```

Replace with:
```rust
let progress = elapsed_ms as f64 / total_ms as f64;
let bar = phase_progress_bar(phase.kind(), progress, 32);
```

The variable `total_ms` is already in scope on `main.rs:31`.

- [ ] **Step 7: Build to confirm it compiles**

```bash
cargo build
```

Expected: compiles cleanly, no errors.

- [ ] **Step 8: Smoke-test visually**

```bash
cargo run -- box --cycles 1
```

Expected: Braille dot bar appears, inhale fills from left, exhale drains from right, hold shows a ripple that pulses from the center outward.

- [ ] **Step 9: Commit**

```bash
git add src/main.rs
git commit -m "feat: pass progress ratio to phase_progress_bar"
```

---

### Task 4: Final Verification

- [ ] **Step 10: Run the full quality suite**

```bash
cargo fmt --check && cargo test && cargo clippy --all-targets -- -D warnings
```

Expected: all three pass with no warnings or formatting diffs. Fix any issues before proceeding.

- [ ] **Step 11: Run a longer session to feel the animation**

```bash
cargo run -- 478 --cycles 2
```

Watch for: smooth sub-second braille updates, perceptible ease-in on inhale (slow start), ease-out on exhale (fast start/slow end), hold ripple pulsing from center outward.
