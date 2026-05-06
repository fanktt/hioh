# Animation Improvements Design

**Date:** 2026-05-06
**Scope:** Smoother animations with easing + Braille dot visual style

## Problem

The current animation updates once per second (despite 250ms tick) because bar width is computed from integer seconds. The ASCII `#/-/*` characters feel low-resolution and mechanical.

## Goals

- Sub-second smooth updates (every 250ms tick is visually distinct)
- Ease-in on Inhale, ease-out on Exhale — matches real breathing rhythm
- Braille dot characters for finer visual density
- Hold phase: center-outward ripple with Braille density gradient

## Out of Scope

- Color / terminal color codes
- New breathing patterns
- Sound or haptics

## Architecture

All changes are confined to `rendering.rs` and the single call site in `main.rs`. No new modules.

### Interface Change

`phase_progress_bar` accepts a `f64` progress ratio instead of integer seconds:

```rust
// Before
pub fn phase_progress_bar(kind: PhaseKind, elapsed_seconds: u64, total_seconds: u64, total_width: usize) -> String

// After
pub fn phase_progress_bar(kind: PhaseKind, progress: f64, total_width: usize) -> String
```

`main.rs` computes `progress = elapsed_ms as f64 / total_ms as f64` and passes it in. All visual logic stays in `rendering.rs`.

## Components

### Easing Functions

Standard quadratic easing, both mapping 0.0–1.0 → 0.0–1.0:

```rust
fn ease_in(t: f64) -> f64  { t * t }
fn ease_out(t: f64) -> f64 { 1.0 - (1.0 - t) * (1.0 - t) }
```

Applied per phase kind:
- **Inhale** → `ease_in`: slow start, accelerates — mirrors the effort of drawing breath
- **Exhale** → `ease_out`: fast start, decelerates — mirrors breath naturally dissipating
- **Hold** → raw `progress`, drives ripple cycle timing

### Braille Density Sequence

8-level sequence from empty to full:

```
[' ', '⣀', '⣄', '⣤', '⣦', '⣶', '⣷', '⣿']
```

Rendering logic:
1. Apply easing to `progress` to get `visual_progress`
2. Compute `fill = visual_progress * total_width` (float)
3. Full cells (`index < floor(fill)`) → `⣿`
4. Partial cell (`index == floor(fill)`) → density character selected by fractional part × 7
5. Empty cells → `' '`
6. Wrap in `[…]`

### Hold Ripple (H2)

- Drives a triangle wave: `wave = 1.0 - abs((progress * 4.0 % 2.0) - 1.0)` (0.0–1.0, period = 25% of phase duration, starts at rest)
- At rest (`wave ≈ 0`): uniform `⣶` across entire bar
- At peak (`wave ≈ 1`): center cells → `⣿`, cells toward edges step down through the density sequence
- Density at position `i`: `max(0, wave - abs(i - center) / half_width)` mapped to density index

## Testing

Update existing tests to use the new `f64` progress signature. Add:

- `ease_in(0.0) == 0.0`, `ease_in(1.0) == 1.0`, `ease_in(0.5) < 0.5`
- `ease_out(0.5) > 0.5`
- Inhale: `progress=0.0` → bar all empty; `progress=1.0` → bar all `⣿`
- Exhale: `progress=0.0` → bar all `⣿`; `progress=1.0` → bar all empty
- Hold ripple: at `progress=0.5` center cell density > edge cell density
- Bar length always equals `total_width` characters for any input

## Files Changed

| File | Change |
|---|---|
| `src/rendering.rs` | Replace ASCII logic with easing + Braille rendering |
| `src/main.rs` | Compute `progress: f64`, update call site |
| `tests/` | Update signatures, add easing + Braille tests |
