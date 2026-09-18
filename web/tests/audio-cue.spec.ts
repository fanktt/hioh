import { expect, test } from "@playwright/test";
import {
  audioCueForTransition,
  toneForCue,
} from "../src/audio-cue";

test("each phase label maps to its own cue with both holds sharing one", () => {
  expect(audioCueForTransition(null, "Inhale")).toBe("inhale");
  expect(audioCueForTransition("Exhale", "Inhale")).toBe("inhale");
  expect(audioCueForTransition("Inhale", "Hold")).toBe("hold");
  expect(audioCueForTransition("Exhale", "Hold")).toBe("hold");
  expect(audioCueForTransition("Hold", "Exhale")).toBe("exhale");
  expect(audioCueForTransition("Inhale", "Exhale")).toBe("exhale");
});

test("no cue fires without a phase change or on an unknown label", () => {
  expect(audioCueForTransition("Inhale", "Inhale")).toBeNull();
  expect(audioCueForTransition("Hold", "Hold")).toBeNull();
  expect(audioCueForTransition("Exhale", "Exhale")).toBeNull();
  expect(audioCueForTransition("Inhale", "Nonsense")).toBeNull();
});

test("cue tones are soft sine sweeps with gentle envelopes and a fixed low gain", () => {
  const inhale = toneForCue("inhale");
  const exhale = toneForCue("exhale");
  const hold = toneForCue("hold");

  for (const tone of [inhale, exhale, hold]) {
    expect(tone.wave).toBe("sine");
    expect(tone.attackMs).toBeGreaterThanOrEqual(20);
    expect(tone.releaseMs).toBeGreaterThanOrEqual(80);
    expect(tone.gain).toBeLessThanOrEqual(0.15);
    expect(tone.durationMs).toBeLessThanOrEqual(600);
    expect(Math.max(tone.fromHz, tone.toHz)).toBeLessThanOrEqual(440);
  }

  expect(inhale.toHz).toBeGreaterThan(inhale.fromHz);
  expect(exhale.toHz).toBeLessThan(exhale.fromHz);
  expect(hold.toHz).toBe(hold.fromHz);
  expect(hold).toEqual(toneForCue("hold"));
});
