import { expect, test } from "@playwright/test";
import { audioCueForTransition, endChime, soundForCue, type AudioCue } from "../src/audio-cue";
import {
  MAX_CYCLES,
  MAX_SECONDS,
  adjustMenu,
  createMenuState,
  menuPreferences,
  moveMenuFocus,
  patternOptions,
  selectPattern,
  type MenuFocusDirection,
} from "../src/menu";
import { patternPreview } from "../src/patterns";
import {
  PREFERENCES_STORAGE_KEY,
  loadPreferences,
  normalizePreferences,
  savePreferences,
  type StorageLike,
} from "../src/preferences";
import { PHASE_FLASH_MS, phaseLabelStyleCode } from "../src/session-rendering";
import { initWasmForTests } from "./wasm";

initWasmForTests();

function makeRng(seed: number): () => number {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

test("CE6 & F1: phaseLabelStyleCode flashes iff 0 < ms < 600 and sin(ms/600*PI) > 0.3", () => {
  // Explicit CE6 regression: negative elapsed times must NEVER flash.
  for (const bad of [-10_000, -900, -300, -1, 0, PHASE_FLASH_MS, PHASE_FLASH_MS + 1, 1e9, NaN, Infinity, -Infinity]) {
    expect(phaseLabelStyleCode(bad)).toBe("90");
  }
  const rng = makeRng(0xce06);
  for (let i = 0; i < 1_000; i++) {
    const ms = rng() * 1200 - 300;
    const expected = ms > 0 && ms < PHASE_FLASH_MS && Math.sin((ms / PHASE_FLASH_MS) * Math.PI) > 0.3 ? "97;1" : "90";
    expect(phaseLabelStyleCode(ms)).toBe(expected);
  }
});

test("F2: normalizePreferences is total, bounded, idempotent, and round-trips through storage", () => {
  const rng = makeRng(0xf200);
  const hostile: unknown[] = [
    null, undefined, 0, 1, "box", [], true, { pattern: "toString" }, { pattern: "__proto__", sound: 1 },
    { pattern: "equal", sound: true, settings: { box: { seconds: "-99", cycles: 1.5 }, equal: { seconds: "99999999999999999999999999", cycles: 1000 } } },
    { pattern: "box", settings: null, plain: true, plainOverride: true },
  ];

  for (let i = 0; i < 300; i++) {
    const pick = <T>(arr: readonly T[]): T => arr[Math.floor(rng() * arr.length)];
    const input =
      i < hostile.length
        ? hostile[i]
        : {
            pattern: pick(["box", "equal", "four-seven-eight", "bad", 42, null]),
            sound: pick([true, false, "on", 1, null]),
            settings: {
              box: { seconds: pick([0, -5, 1, 4, 2.5, "18446744073709551615", "999999999999999999999", "NaN", Number.MAX_VALUE]), cycles: pick([-10, 0, 1, 12, 99, 100, 1.2, "5"]) },
              equal: { seconds: pick([1n, MAX_SECONDS, 5, "0", null]), cycles: pick([0, 1, 50, 99, 101, NaN, Infinity]) },
              "four-seven-eight": { seconds: pick([4, -1, "42"]), cycles: pick([1, 12, 999]) },
            },
          };

    const norm = normalizePreferences(input);
    expect(patternOptions.some((o) => o.id === norm.pattern)).toBe(true);
    expect(typeof norm.sound).toBe("boolean");
    for (const o of patternOptions) {
      const s = norm.settings[o.id];
      expect(s.seconds >= 1n && s.seconds <= MAX_SECONDS).toBe(true);
      expect(Number.isInteger(s.cycles) && s.cycles >= 1 && s.cycles <= MAX_CYCLES).toBe(true);
    }
    // Idempotence
    expect(normalizePreferences(norm)).toEqual(norm);

    // Storage round-trip
    let stored: string | null = null;
    const mem: StorageLike = {
      getItem: (k) => (k === PREFERENCES_STORAGE_KEY ? stored : null),
      setItem: (k, v) => { if (k === PREFERENCES_STORAGE_KEY) stored = v; },
    };
    savePreferences(norm, mem);
    expect(loadPreferences(mem)).toEqual(norm);
  }
});

test("F3: web menu preserves focus invariants, bounds, and per-pattern isolation", () => {
  const rng = makeRng(0xf300);
  let state = createMenuState();
  for (let step = 0; step < 500; step++) {
    const before = state;
    const op = Math.floor(rng() * 4);
    const dir: 1 | -1 = rng() < 0.5 ? -1 : 1;
    if (op === 0) {
      const fd: MenuFocusDirection = dir > 0 ? "next" : "previous";
      state = moveMenuFocus(state, fd);
    } else if (op === 1) {
      state = selectPattern(state, dir);
    } else {
      state = adjustMenu(state, dir);
      // Adjusting one pattern must NEVER mutate another pattern's settings.
      for (const o of patternOptions) {
        if (o.id !== before.pattern) {
          expect(state.settings[o.id]).toEqual(before.settings[o.id]);
        }
      }
    }
    // Fixed 4-7-8 pattern must never focus duration.
    if (state.pattern === "four-seven-eight") {
      expect(state.focus).not.toBe("seconds");
    }
    for (const o of patternOptions) {
      expect(state.settings[o.id].seconds >= 1n && state.settings[o.id].seconds <= MAX_SECONDS).toBe(true);
      expect(state.settings[o.id].cycles >= 1 && state.settings[o.id].cycles <= MAX_CYCLES).toBe(true);
    }
    expect(menuPreferences(state).pattern).toBe(state.pattern);
    expect(patternPreview(state.pattern, state.settings[state.pattern].seconds)).toContain("Inhale(");
  }
});

test("F4 & regressions 70a4803/03ffdd8: audio cue transitions and envelope bounds", () => {
  const labels = [null, "Inhale", "Hold", "Exhale", "", "Paused", "Unknown"] as const;
  for (const prev of labels) {
    for (const next of labels) {
      if (next === null) continue;
      const cue = audioCueForTransition(prev, next);
      const validNext = next === "Inhale" || next === "Hold" || next === "Exhale";
      if (prev === next || !validNext) {
        expect(cue).toBeNull();
      } else {
        expect(cue).toBe(next.toLowerCase());
      }
    }
  }
  const cues: readonly AudioCue[] = ["inhale", "hold", "exhale"];
  const phaseLengths = [undefined, 1, 2, 4, 5, 7, 8, 30, 3600, 2 ** 32 - 1];
  for (const cue of cues) {
    for (const layer of phaseLengths.flatMap((seconds) => soundForCue(cue, seconds))) {
      expect(layer.type).toBe("noise");
      expect(layer.attackMs).toBeGreaterThan(0);
      expect(layer.releaseMs).toBeGreaterThan(0);
      expect(layer.attackMs + layer.releaseMs).toBeLessThanOrEqual(layer.durationMs);
      expect(layer.gain).toBeGreaterThan(0);
      expect(layer.gain).toBeLessThanOrEqual(0.4);
    }
  }
  for (const layer of endChime()) {
    expect(layer.type).toBe("tone");
    expect(layer.attackMs + layer.releaseMs).toBeLessThanOrEqual(layer.durationMs);
    expect(layer.gain).toBeGreaterThan(0);
    expect(layer.gain).toBeLessThanOrEqual(0.1);
  }
});
