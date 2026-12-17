import { expect, test } from "@playwright/test";
import {
  END_CHIME,
  audioCueForTransition,
  soundForCue,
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

test("cue sounds are filtered-noise wave layers, not pitched tones", () => {
  const inhale = soundForCue("inhale");
  const exhale = soundForCue("exhale");
  const hold = soundForCue("hold");

  for (const sound of [inhale, exhale, hold]) {
    for (const layer of sound) {
      expect(layer.type).toBe("noise");
      if (layer.type === "noise") {
        expect(layer.gain).toBeLessThanOrEqual(0.4);
        expect(layer.durationMs).toBeLessThanOrEqual(4000);
        expect(layer.space).toBeGreaterThanOrEqual(0);
        expect(layer.space).toBeLessThanOrEqual(1);
        expect(layer.attackMs).toBeGreaterThan(0);
        expect(layer.releaseMs).toBeGreaterThan(0);
      }
    }
  }

  // Inhale: a slow swell that rises as the wave gathers, under a faint hiss.
  expect(inhale).toHaveLength(2);
  const inhaleLayer = inhale[0];
  expect(inhaleLayer).toMatchObject({ filterType: "lowpass" });
  for (const layer of inhale) {
    if (layer.type === "noise") {
      expect(layer.toHz).toBeGreaterThan(layer.fromHz);
      expect(layer.attackMs).toBeGreaterThanOrEqual(1000);
      expect(layer.space).toBeGreaterThan(0);
    }
  }

  // Hold: one soft lap, quieter than the inhale.
  expect(hold).toHaveLength(1);
  const holdLayer = hold[0];
  expect(holdLayer).toMatchObject({ filterType: "bandpass" });
  if (holdLayer.type === "noise") {
    expect(holdLayer.gain).toBeLessThan((inhale[0] as { gain: number }).gain);
  }

  // Exhale: the wave spilling over and running out — every layer falls in
  // pitch, none strikes, and the foam outlasts the body.
  expect(exhale.length).toBeGreaterThanOrEqual(3);
  for (const layer of exhale) {
    if (layer.type === "noise") {
      expect(layer.toHz).toBeLessThan(layer.fromHz);
      expect(layer.attackMs).toBeGreaterThanOrEqual(300);
      expect(layer.releaseMs).toBeGreaterThan(layer.attackMs);
    }
  }
  const body = exhale[0];
  const foam = exhale[exhale.length - 1];
  expect(foam.offsetMs + foam.durationMs).toBeGreaterThan(body.offsetMs + body.durationMs);
  expect(foam.gain).toBeLessThan(body.gain);
  expect(soundForCue("hold")).toEqual(hold);
});

test("end chime is a soft C-major pad without a rhythmic strike", () => {
  expect(END_CHIME.map((layer) => layer.fromHz)).toEqual([261.63, 329.63, 392.0]);
  for (const layer of END_CHIME) {
    expect(layer.type).toBe("tone");
    if (layer.type === "tone") {
      expect(layer.wave).toBe("sine");
      expect(layer.gain).toBeLessThanOrEqual(0.1);
      expect(layer.attackMs).toBeGreaterThanOrEqual(150);
      expect(layer.releaseMs).toBeGreaterThanOrEqual(500);
      expect(layer.toHz).toBe(layer.fromHz);
    }
  }
});
