import { expect, test } from "@playwright/test";
import {
  audioCueForTransition,
  cueSpanMs,
  endChime,
  maxCueSpanMs,
  minCueSpanMs,
  scheduleSound,
  soundForCue,
} from "../src/audio-cue";
import { initWasmForTests } from "./wasm";

initWasmForTests();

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
        expect(layer.drift).toBeGreaterThanOrEqual(0);
        expect(layer.drift).toBeLessThanOrEqual(1);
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

test("inhale and exhale stretch to the phase length while the hold stays one lap", () => {
  // The exhale runs out to the end of its phase; the inhale settles just before.
  expect(cueSpanMs(soundForCue("exhale", 8))).toBeCloseTo(8_000, 6);
  expect(cueSpanMs(soundForCue("exhale", 4))).toBeCloseTo(4_000, 6);
  expect(cueSpanMs(soundForCue("inhale", 5))).toBeCloseTo(4_500, 6);
  expect(soundForCue("hold", 7)).toEqual(soundForCue("hold"));
  expect(soundForCue("hold", 1)).toEqual(soundForCue("hold"));

  // Stretching only rescales time: the shape and the voicing are untouched.
  const reference = soundForCue("exhale");
  const stretched = soundForCue("exhale", 8);
  const scale = 8_000 / cueSpanMs(reference);
  expect(stretched).toHaveLength(reference.length);
  stretched.forEach((layer, index) => {
    const base = reference[index];
    expect(layer.durationMs).toBeCloseTo(base.durationMs * scale, 6);
    expect(layer.attackMs).toBeCloseTo(base.attackMs * scale, 6);
    expect(layer.releaseMs).toBeCloseTo(base.releaseMs * scale, 6);
    expect(layer.offsetMs).toBeCloseTo(base.offsetMs * scale, 6);
    expect(layer).toMatchObject({ gain: base.gain, fromHz: base.fromHz, toHz: base.toHz });
  });
});

test("stretched cues stay within the span limits for any phase length", () => {
  for (const cue of ["inhale", "exhale"] as const) {
    expect(cueSpanMs(soundForCue(cue, 1))).toBeCloseTo(minCueSpanMs(), 6);
    expect(cueSpanMs(soundForCue(cue, 60))).toBeCloseTo(maxCueSpanMs(), 6);
    expect(cueSpanMs(soundForCue(cue, 2 ** 32 - 1))).toBeCloseTo(maxCueSpanMs(), 6);
    for (const invalid of [0, -3, Number.NaN]) {
      expect(soundForCue(cue, invalid)).toEqual(soundForCue(cue));
    }
    expect(cueSpanMs(soundForCue(cue, Number.POSITIVE_INFINITY))).toBeCloseTo(maxCueSpanMs(), 6);
  }
});

test("drifting layers vary only after the attack and never exceed their gain", () => {
  const sound = soundForCue("exhale", 8);
  const render = (random: () => number) => {
    const curves: Array<{ values: Float32Array; duration: number }> = [];
    const pitches: number[] = [];
    const node = { connect: () => {} };
    const context = {
      sampleRate: 8_000,
      destination: {},
      createBuffer: (_channels: number, length: number) => ({
        getChannelData: () => new Float32Array(length),
      }),
      createConvolver: () => ({ ...node, buffer: null }),
      createBufferSource: () => ({ ...node, buffer: null, loop: false, start: () => {}, stop: () => {} }),
      createBiquadFilter: () => ({
        ...node,
        type: "lowpass",
        Q: { value: 0 },
        frequency: {
          setValueAtTime: () => {},
          exponentialRampToValueAtTime: (hz: number) => pitches.push(hz),
        },
      }),
      createGain: () => ({
        ...node,
        gain: {
          value: 1,
          setValueCurveAtTime: (values: Float32Array, _when: number, duration: number) =>
            curves.push({ values, duration }),
        },
      }),
    };
    scheduleSound(sound, context as unknown as BaseAudioContext, 0, random);
    return { curves, pitches };
  };
  let seed = 1;
  const seeded = () => {
    seed = (seed * 16_807) % 2_147_483_647;
    return seed / 2_147_483_647;
  };
  const first = render(seeded);
  const second = render(seeded);

  expect(first.curves).toHaveLength(sound.length);
  first.curves.forEach(({ values, duration }, index) => {
    const layer = sound[index];
    expect(duration).toBeCloseTo(layer.durationMs / 1_000, 9);
    expect(values[0]).toBe(0);
    expect(values[values.length - 1]).toBe(0);
    expect(Math.max(...values)).toBeLessThanOrEqual(layer.gain + 1e-6);
    expect(Math.min(...values)).toBeGreaterThanOrEqual(0);
    // Up to the end of the attack the two plays differ only by overall level,
    // so the wave always arrives the same way; afterwards they part ways.
    const other = second.curves[index].values;
    const attackEnd = Math.floor((layer.attackMs / layer.durationMs) * (values.length - 1));
    const ratio = values[attackEnd] / other[attackEnd];
    for (let i = 1; i <= attackEnd; i++) {
      expect(values[i] / other[i]).toBeCloseTo(ratio, 3);
    }
    const tailRatios = Array.from(values.slice(attackEnd + 1, -1), (v, i) => v / other[attackEnd + 1 + i]);
    expect(Math.max(...tailRatios) - Math.min(...tailRatios)).toBeGreaterThan(0.02);
  });
  // The closing pitch wanders within a third of an octave of the design.
  first.pitches.forEach((hz, index) => {
    expect(hz).toBeGreaterThan(sound[index].toHz / 2 ** 0.31);
    expect(hz).toBeLessThan(sound[index].toHz * 2 ** 0.31);
  });
  expect(first.pitches).not.toEqual(second.pitches);
});

test("end chime is a soft C-major pad without a rhythmic strike", () => {
  expect(endChime().map((layer) => layer.fromHz)).toEqual([261.63, 329.63, 392.0]);
  for (const layer of endChime()) {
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
