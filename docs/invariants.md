# Formal Invariants, Proofs, and Counterexamples

This document catalogs the implicit invariants of `hioh` across `hioh-core`, `hioh-web`, the native CLI, and the web frontend. Each invariant is either **formally proven** or refuted with a **concrete counterexample** found in baseline `1da5b9b` (along with the fix and post-fix proof).

All invariants and equivalence laws below are also machine-checked by exhaustive finite-domain verifiers and seeded property tests in:
- `crates/core/tests/invariants_and_props.rs`
- `tests/bug_regressions_props.rs`
- `web/tests/invariants.spec.ts`

---

## 1. Domain Patterns (`crates/core/src/patterns.rs`)

### P1. Non-Empty Cycle Invariant
- **Invariant**: Every `Cycle` satisfies `cycle.len() >= 1` and `!cycle.is_empty()`.
- **Proof**: `Cycle::phases` is private; the sole constructor `Cycle::new(phases)` returns `None` whenever `phases.is_empty()`. No mutating method exists. ∎

### P2. Built-In Pattern Fidelity
- **Invariant**:
  - `Pattern::equal(s)` has phases `[(Inhale, s), (Exhale, s)]`, `name == "equal"`, `display_name == "Equal"`.
  - `Pattern::four_seven_eight()` has phases `[(Inhale, 4), (HoldFull, 7), (Exhale, 8)]`, `name == "478"`, `display_name == "4-7-8"`.
  - `Pattern::box_breath(s)` has phases `[(Inhale, s), (HoldFull, s), (Exhale, s), (HoldEmpty, s)]`, `name == "box"`, `display_name == "Box"`.
- **Proof**: Direct inspection of constructors; verified exhaustively in property tests for arbitrary `s: u64`. ∎

---

## 2. Session State Machine (`crates/core/src/session.rs`)

Let a session state be $\sigma = (\text{pat}, C, \text{inf}, \text{st}, c, i, e_p, e_a, t_{\text{last}})$, with phase durations $d_k = 1000 \cdot \text{pat}[k].\text{seconds} \in \mathbb{N}^+$ (exact in `u128`) and cycle duration $D = \sum_{k=0}^{n-1} d_k \in \mathbb{N}^+$.

### S1. Phase Index Validity & Positive Duration
- **Invariant**: $0 \le i < n$ and $\forall k, d_k \ge 1000$.
- **Proof (Induction)**:
  - *Base*: `BreathingSession::new` rejects $C = 0$ and any $k$ with $\text{seconds} = 0$, and sets $i = 0 < n$ (by P1).
  - *Step*: `advance_phase` sets $i' = i + 1$ only when $i + 1 < n$, otherwise $i' = 0$. The O(1) cycle-skip only adjusts $c$ and never mutates $i$ out of $[0, n)$. ∎

### S2. Monotonic Host & Active Time
- **Invariant**: Across any transition $\sigma \xrightarrow{(t, a)} \sigma'$, $t_{\text{last}}' \ge t_{\text{last}}$ and $e_a' \ge e_a$, even for non-monotonic inputs $t < t_{\text{last}}$.
- **Proof**: $t_{\text{mono}} = \max(t, t_{\text{last}}) \ge t_{\text{last}}$, so $\Delta t = t_{\text{mono}} - t_{\text{last}} \ge 0$. Every update to $e_a$ adds a non-negative consumed duration via `saturating_add`. ∎

### S3. Terminal Absorption
- **Invariant**: If $\text{st} \in \{\text{Completed}, \text{Quit}\}$, then for all $(t, a)$, $\text{snapshot}(\sigma') = \text{snapshot}(\sigma)$.
- **Proof**: When $\text{st} \ne \text{Running}$, `advance_to` skips `advance_running`, skips `apply_action`, and sets `reached_boundary = false`. Only $t_{\text{last}}$ may advance, which is not part of `SessionSnapshot`. ∎

### S4. Phase Elapsed Bounds & Conservation
- **Invariant**:
  - While $\text{st} = \text{Running}$: $0 \le e_p < d_i$, $e_p + \text{remaining} = d_i$ (up to `u64` saturation when $d_i > \text{u64::MAX}$), and $0.0 \le \text{progress} < 1.0$.
  - When $\text{st} = \text{Completed}$: $i = n - 1$, $e_p = d_{n-1}$, $\text{remaining} = 0$, $\text{progress} = 1.0$.
- **Counterexample CE2 (baseline `1da5b9b`)**:
  - `BreathingSession::new(Pattern::equal(u64::MAX), 1, false)` computed `phase_duration_ms = u64::MAX.saturating_mul(1_000) == u64::MAX` instead of $1000 \cdot (2^{64}-1)$. Advancing by `u64::MAX` ms prematurely ended phase 0 at 0.1% elapsed instead of 100%, reporting `progress == 1.0` instead of `0.001`.
- **Fix & Proof**: Store `phase_elapsed_ms` and compute `phase_duration_ms` and `cycle_duration_ms` in `u128`. Since $\text{u64::MAX} \cdot 1000 \approx 1.84 \times 10^{22} \ll 2^{128} - 1 \approx 3.4 \times 10^{38}$, no single phase duration can overflow `u128`. Thus $e_p < d_i$ and $e_p / d_i$ are exact. ∎

### S5. Termination / O(1) Liveness
- **Invariant**: `advance_to(host_time_ms, action)` terminates in $O(n)$ steps independent of `host_time_ms` (where $n = \text{cycle.len()}$).
- **Counterexample CE1 (baseline `1da5b9b`)**:
  - `BreathingSession::new(Pattern::equal(1), 1, true).unwrap().advance_to(u64::MAX, SessionAction::None)` executed $\lfloor 2^{64} / 1000 \rfloor \approx 1.84 \times 10^{16}$ loop iterations (effectively non-terminating).
- **Fix & Proof**: Let $r$ be remaining elapsed ms.
  1. Complete at most $n - i$ phases to reach $i = 0, e_p = 0$ (or terminate early if $r$ runs out / completes).
  2. When at cycle start ($i = 0, e_p = 0$) and $r \ge D$: compute $q = \lfloor r / D \rfloor$.
     - If `defer_boundary` and $r \bmod D = 0$ (an exact boundary), reserve 1 cycle so the final phase boundary is traversed explicitly: $q_{\text{skip}} = q - 1$.
     - If `!inf`, cap $q_{\text{skip}} \le C.\text{saturating\_sub}(c)$.
     - Advance $c \leftarrow c.\text{saturating\_add}(q_{\text{skip}})$, $e_a \leftarrow e_a.\text{saturating\_add}(q_{\text{skip}} \cdot D)$, $r \leftarrow r - q_{\text{skip}} \cdot D$.
  3. Finish remaining $r < 2D$ in at most $2n$ phase steps.
  Total loop iterations $\le 3n = O(n)$. Exact bit-for-bit equivalence to the step-by-step reference model is proven by induction on $q_{\text{skip}}$ and verified exhaustively in `crates/core/tests/invariants_and_props.rs`. ∎

### S6. Time Additivity (Semigroup Law)
- **Invariant**: For all $0 \le t_1 \le t_2$, calling `advance_to(t1, None)` then `advance_to(t2, None)` yields the exact same state as calling `advance_to(t2, None)` directly.
- **Proof**: With `action = None`, `defer_boundary = false` and `apply_action` is a no-op. `advance_running` consumes $\Delta t_1 = t_1$ then $\Delta t_2 = t_2 - t_1$; since every phase transition is deterministic and depends solely on total consumed ms $\Delta t_1 + \Delta t_2 = t_2$ (and stops identically upon `Completed`), the composition equals a single advance by $t_2$. ∎

### S7. Finite Conservation & Cycle Bounds
- **Invariant**:
  - Always $c \ge 1$.
  - If `infinite` is never enabled, $1 \le c \le C$ and upon `Completed`, $e_a = \min(\text{u64::MAX}, C \cdot D)$ even when $t \gg C \cdot D$.
  - **Refuted Naive Invariant CE7**: "`!infinite` implies $c \le C$" is **FALSE**. Counterexample: start with `cycles = 1, infinite = true`, advance to $c = 3$, then `ToggleInfinite` -> `infinite == false` with $c = 3 > C = 1$. The true invariant is: once `!infinite && c >= C`, completing the current cycle transitions immediately to `Completed` without incrementing $c$. ∎

---

## 3. Rendering (`crates/core/src/rendering.rs`)

### R1. Exact Width & Valid Alphabet
- **Invariant**: For all `(kind, progress, width, direction)`:
  - `phase_progress_bar(kind, progress, width, direction).chars().count() == width`, and every char is `' '` or in `'\u{2800}'..='\u{28FF}'`.
  - `phase_plain_progress_bar(kind, progress, width, direction).chars().count() == width`, and every char is `'#'` or `'-'`.
- **Proof**: Both functions emit exactly `width` cells; Braille masks are masked to `0..=255` (`0x2800..=0x28FF`, with `0` mapped to `' '`). ∎

### R2. Direction Reversal & Hold Symmetry
- **Invariant**:
  - For $k \in \{\text{Inhale}, \text{Exhale}\}$: $\text{bar}(k, p, w, \text{Backward}) = \text{rev}(\text{bar}(k, p, w, \text{Forward}))$.
  - For $k \in \{\text{HoldFull}, \text{HoldEmpty}\}$: $\text{bar}(k, p, w, \text{Backward}) = \text{bar}(k, p, w, \text{Forward})$.
- **Proof**: Each cell is computed as a pure function $f(k, p, w, i)$ of logical index $i \in [0, w)$; `Backward` on Inhale/Exhale iterates $i$ from $w - 1$ down to $0$, producing the exact character reversal. Hold phases ignore `direction`. ∎

### R3. Progress Totality & Boundary Robustness
- **Invariant**: Out-of-range or non-finite `progress` (`< 0`, `> 1`, `NaN`, `±Inf`) never produces inverted or blank-hold artifacts.
- **Counterexample CE4 (baseline `1da5b9b`)**:
  - `phase_progress_bar(Inhale, -1.0, 8, Forward)` returned `"⣿⣿⣿⣿⣿⣿⣿⣿"` (100% full because `ease_in(-1.0) = (-1.0)^2 = 1.0`).
  - `phase_progress_bar(Exhale, -1.0, 8, Forward)` returned sparse empty cells (`ease_out(2.0) = 0.0`).
  - `phase_progress_bar(HoldFull, f64::NAN, 8, Forward)` returned `"        "` (all spaces).
- **Fix & Proof**: Clamp `progress` at entry via `sanitize_progress(p) = if p.is_nan() { 0.0 } else { p.clamp(0.0, 1.0) }`, guaranteeing $p \in [0.0, 1.0]$ for every downstream equation. ∎

### R4. Empty-Area Stillness (Regression `bd83c90`) & Sparseness (Regression `f58c7f5`)
- **Invariant**:
  - For all $w, p$, every cell of `HoldEmpty(p, w)`, `Inhale(0.0, w)`, and `Exhale(1.0, w)` has $\le 2$ lit Braille dots (in fact $\le 1$ dot).
  - During `Inhale` and `Exhale`, any cell $i$ strictly beyond the fill+wobble+jitter horizon at two frames $p_1, p_2$ renders the **exact same character** at $p_1$ and $p_2$.
  - During `HoldEmpty`, frames are piecewise constant across 6 discrete buckets $\lfloor 6p \rfloor$.
- **Proof**: In `organic_inhale` and `organic_exhale`, cells short of the fill edge render `braille_char(density, i, 0.0)` with `density = fill.max(background_twinkle(pos, 0.0))`, so the empty region depends only on `i` and never on `progress`. In `HoldEmpty`, `background_twinkle` returns density $\le 0.15$ ($\operatorname{round}(0.15 \cdot 8) = 1 \le 2$ dots) and depends on `progress` only through `slow_progress(progress, 6)`. ∎

---

## 4. WASM Adapter (`crates/web/src/lib.rs`)

### W1. Non-Zero Phase Seconds
- **Invariant**: Every constructed `WebSession` reports `phase_seconds() >= 1`.
- **Counterexample CE3 (baseline `1da5b9b`)**:
  - `WebSession::new("box", 1, "4294967296")` succeeded (`u64 = 2^32 != 0`), then `phase_seconds()` cast `as u32` and returned **`0`**.
- **Fix & Proof**: Convert via `u32::try_from(seconds).unwrap_or(u32::MAX)`. Since S1 guarantees `seconds >= 1`, the returned `u32` is strictly in `[1, u32::MAX]`. ∎

---

## 5. Native CLI, Menu, Persistence & Session Helpers (`src/`)

### N1. Read-Your-Own-Writes Persistence & Mode Isolation (Regression `153173f`)
- **Invariant**: For any existing config file content (even with junk lines or duplicate keys) and any `MenuSelection s`:
  - After `save_at(path, &s)`, `load_at(path)` returns `Some(MenuSelection { mode: s.mode, cycles: s.cycles.clamp(1, 99), seconds: s.seconds.max(1) })`.
  - Saving mode $B \ne A$ preserves mode $A$'s previously saved `(seconds, cycles)`.
- **Counterexample CE5 (baseline `1da5b9b`)**:
  - If the file contained duplicate keys (`box_seconds=4\nbox_seconds=9\n`), `update_or_append` updated only the first occurrence while `parse` read the last occurrence, silently discarding the saved value! Worse, `parse_last_mode` returned the *first* `last_mode=` while `parse` took the *last* value.
- **Fix & Proof**: `update_or_append` replaces the first line matching `key` and drops every later duplicate, guaranteeing at most one line per key after save. `parse_last_mode` now lets the last occurrence win, matching `parse`. ∎

### N2. Native Menu Bounds & Purity
- **Invariant**: `MenuState` always maintains `1 <= cycles <= 99`, `seconds >= 1`, and `focus != MenuField::Seconds` whenever `mode == Mode::FourSevenEight`.
- **Proof**: `MenuState::new` clamps cycles to `1..=99` and seconds to `>= 1`; `increase`/`decrease` saturate within the same bounds; switching mode reloads clamped per-mode values. `next_field`/`prev_field` skip `Seconds` whenever `mode_uses_seconds()` is false. ∎
- **Observation CE8 (not a behavior bug)**: the `matches!(self.focus, MenuField::Seconds)` check inside the `MenuField::Mode` arm is unreachable, and mode changes read `$HOME/.config/hioh/last` inside the state transition. Left unchanged here because neither affects behavior.

### N3. Native Layout & Key Disjointness
- **Invariant**:
  - `bottom_anchor_row(h, b) <= h` and `bottom_anchor_row(h, b) + b == h` whenever `h >= b`.
  - `progress_bar_width_to_cycle(...) >= 1` and `2 + width == column_of_cycle_slash` whenever `column >= 3`.
  - `is_quit_key_event(k)` and `is_infinite_toggle_key_event(k)` are mutually exclusive for all `KeyEvent`.
- **Proof**: `h.saturating_sub(b)`; the width is the char count of the formatted header prefix minus the two-space indent, floored at 1; `{'q','Q','c','C'} ∩ {'i','I'} = ∅`. ∎

### N4. Native Tick Deadline Overflow Safety
- **Counterexample CE9 (baseline `1da5b9b`)**: `((elapsed_ms / tick_ms) + 1) * tick_ms` could overflow `u64` near `u64::MAX`.
- **Fix**: Use `(elapsed_ms / tick_ms).saturating_add(1).saturating_mul(tick_ms)`. ∎

---

## 6. Web Frontend (`web/src/`)

### F1. Phase Flash Bounds
- **Invariant**: `phaseLabelStyleCode(ms)` returns `"97;1"` only when `0 < ms < 600` and `Math.sin((ms / 600) * Math.PI) > 0.3`; for all other numbers (including `<= 0`, `>= 600`, `NaN`, `±Infinity`), it returns `"90"`.
- **Counterexample CE6 (baseline `1da5b9b`)**: `phaseLabelStyleCode(-900)` returned `"97;1"` because negative numbers passed `ms < 600` and `sin(-1.5π) = +1 > 0.3`.
- **Fix & Proof**: Guard with `if (!(phaseElapsedMs > 0 && phaseElapsedMs < PHASE_FLASH_MS)) return "90";`. ∎

### F2. Preferences Normalization Idempotency & Bounds
- **Invariant**: For any arbitrary JS value `v`:
  - `p = normalizePreferences(v)` has valid `pattern`, boolean `sound`, and for every pattern `1n <= seconds <= 2n**64n - 1n` and integer `1 <= cycles <= 99`.
  - `normalizePreferences(p)` deep-equals `p` (idempotent).
  - `loadPreferences` after `savePreferences(p)` deep-equals `p` (round-trip).
- **Proof**: Total type guards with fallback defaults and clamping to `[1n, MAX_SECONDS]` and `[1, MAX_CYCLES]`; verified over randomized adversarial inputs in `web/tests/invariants.spec.ts`. ∎

### F3. Web Menu Focus & Setting Isolation
- **Invariant**: Across arbitrary sequences of `moveMenuFocus`, `selectPattern`, `adjustMenu`:
  - `pattern === "four-seven-eight"` implies `focus !== "seconds"`.
  - All per-pattern bounds hold and adjusting one pattern never mutates another pattern's settings. ∎

### F4. Audio Cue Transition & Envelope Safety (Regression `70a4803` / `03ffdd8`)
- **Scope**: the cue tables and helpers live in `hioh-core` (`crates/core/src/audio_cue.rs`) and are shared by the web and the CLI; the invariant is enforced on the core table by its unit tests and on the web through the wasm bindings in `web/tests/invariants.spec.ts`.
- **Invariant**:
  - `audioCueForTransition(prev, curr)` returns non-null iff `prev !== curr && curr ∈ {"Inhale", "Hold", "Exhale"}`.
  - Every layer in every cue (at any phase length) and `END_CHIME` satisfies `attackMs > 0`, `releaseMs > 0`, `attackMs + releaseMs <= durationMs`, `0 < gain <= 0.4`.
  - Zero Web Audio nodes are scheduled whenever `AudioContext.state !== "running"`.
  - In the CLI, a missing or failing audio device leaves sound off without stopping or stalling the session. ∎
