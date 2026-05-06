# Differentiated Hold Phases Design

**Date:** 2026-05-06
**Scope:** Split `PhaseKind::Hold` into `HoldFull` and `HoldEmpty` with distinct visual animations

## Problem

Box breathing has two distinct hold phases — post-inhale (lungs full) and post-exhale (lungs empty) — but both render identically. The animation gives no feedback about which hold you're in or what your lung state is.

## Goals

- Distinguish `HoldFull` (post-inhale) from `HoldEmpty` (post-exhale) at the type level
- Give each a visual that reflects the lung state: full/pressured vs empty/void
- Keep phase label as `"Hold"` for both — visual difference is enough

## Out of Scope

- Changes to timing, easing, or non-hold phase rendering
- New breathing patterns

## Architecture

Changes touch three files: `patterns.rs` (enum + constructors), `rendering.rs` (two render functions), `tests/` (updated assertions).

### PhaseKind

```rust
pub enum PhaseKind {
    Inhale,
    HoldFull,   // post-inhale, lungs full
    Exhale,
    HoldEmpty,  // post-exhale, lungs empty
}
```

`Hold` is removed entirely. Rust's exhaustive match ensures every callsite is updated at compile time.

### Pattern Constructors

| Pattern | Phase sequence |
|---|---|
| `equal(s)` | Inhale, Exhale (unchanged — no hold phases) |
| `four_seven_eight()` | Inhale, **HoldFull**, Exhale |
| `box_breath(s)` | Inhale, **HoldFull**, Exhale, **HoldEmpty** |

### phase_label

```rust
PhaseKind::HoldFull  => "Hold",
PhaseKind::HoldEmpty => "Hold",
```

Both return `"Hold"` — no visible label change for the user.

## Visual Rendering

Both hold variants use the same triangle wave (`wave = 1.0 - abs((progress * 4.0 % 2.0) - 1.0)`, period = 25% of phase duration). They differ in base density and ripple direction.

### Constants

```rust
const FULL_DENSITY: f64  = 1.0;        // ⣿ — base for HoldFull
const EMPTY_DENSITY: f64 = 1.0 / 7.0; // ⣀ — base for HoldEmpty
```

### HoldFull — converging ripple (edge → center)

Base is `⣿` (full). At peak, a low-density dip appears at the center:

```
density = FULL_DENSITY - (FULL_DENSITY - BASE_DENSITY) * ripple
ripple  = max(0, wave - dist)   // dist = abs(i - center) / half_width
```

At rest (`wave=0`): all `⣿`  
At peak (`wave=1`): center → `⣶`, edges → `⣿`

| State | Bar |
|---|---|
| Rest | `⣿⣿⣿⣿⣿⣿⣿⣿` |
| Peak | `⣿⣷⣷⣶⣶⣷⣷⣿` |

### HoldEmpty — diverging ripple (center → edge)

Base is `⣀` (nearly empty). At peak, a high-density rise appears at the center:

```
density = EMPTY_DENSITY + (BASE_DENSITY - EMPTY_DENSITY) * ripple
ripple  = max(0, wave - dist)
```

At rest (`wave=0`): all `⣀`  
At peak (`wave=1`): center → `⣶`, edges → `⣀`

| State | Bar |
|---|---|
| Rest | `⣀⣀⣀⣀⣀⣀⣀⣀` |
| Peak | `⣄⣤⣦⣶⣶⣦⣤⣄` |

## Testing

### rendering tests

| Test | What it checks |
|---|---|
| `hold_full_is_dense_at_rest` | `HoldFull` at `progress=0.0` → all `⣿` |
| `hold_empty_is_sparse_at_rest` | `HoldEmpty` at `progress=0.0` → all `⣀` |
| `hold_full_ripple_dips_at_center_on_peak` | `HoldFull` at `progress=0.25`: center < edges |
| `hold_empty_ripple_rises_at_center_on_peak` | `HoldEmpty` at `progress=0.25`: center > edges |
| `bar_length_always_equals_total_width` | Updated: `HoldFull` and `HoldEmpty` replace `Hold` |
| `phase_labels_are_human_readable` | `HoldFull` and `HoldEmpty` both return `"Hold"` |

### breathing_patterns tests

| Test | Updated expectation |
|---|---|
| `four_seven_eight_pattern_uses_expected_sequence` | `[Inhale, HoldFull, Exhale]` |
| `box_pattern_uses_four_equal_phases` | `[Inhale, HoldFull, Exhale, HoldEmpty]` |

## Files Changed

| File | Change |
|---|---|
| `src/patterns.rs` | Replace `Hold` with `HoldFull` / `HoldEmpty`; update constructors |
| `src/rendering.rs` | Add `FULL_DENSITY`, `EMPTY_DENSITY` constants; replace `hold_braille_ripple` with two functions; update `phase_progress_bar` match |
| `tests/rendering.rs` | Replace hold tests; update `bar_length` and `phase_label` tests |
| `tests/breathing_patterns.rs` | Update phase sequence assertions |
