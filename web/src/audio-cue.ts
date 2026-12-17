export type AudioCue = "inhale" | "exhale" | "hold";

export type ToneLayer = Readonly<{
  type: "tone";
  wave: OscillatorType;
  fromHz: number;
  toHz: number;
  durationMs: number;
  attackMs: number;
  releaseMs: number;
  gain: number;
  offsetMs: number;
}>;

export type NoiseLayer = Readonly<{
  type: "noise";
  filterType: BiquadFilterType;
  fromHz: number;
  toHz: number;
  durationMs: number;
  attackMs: number;
  releaseMs: number;
  gain: number;
  q: number;
  offsetMs: number;
  // Share of the layer sent to the diffuse stereo wash, 0 (dry) to 1.
  space: number;
}>;

export type CueLayer = ToneLayer | NoiseLayer;

export type CueSound = readonly CueLayer[];

function tone(partial: Omit<ToneLayer, "type" | "offsetMs"> & { offsetMs?: number }): ToneLayer {
  return { type: "tone", offsetMs: 0, ...partial };
}

function noise(partial: Omit<NoiseLayer, "type" | "offsetMs" | "space"> & {
  offsetMs?: number;
  space?: number;
}): NoiseLayer {
  return { type: "noise", offsetMs: 0, space: 0, ...partial };
}

// Sandy-shore wave design. Every layer is pink noise with S-curve fades, so
// nothing strikes: the inhale is the swell gathering while the backwash hisses
// off the sand, the hold is one small lap, and the exhale is the wave spilling
// over — a low body, a soft crest, then foam fizzing as the water runs out.
// Layers outlast short phases on purpose; overlapping tails read as surf.
const CUE_SOUNDS: Readonly<Record<AudioCue, CueSound>> = {
  inhale: [
    noise({
      filterType: "lowpass",
      fromHz: 240,
      toHz: 720,
      durationMs: 2600,
      attackMs: 1500,
      releaseMs: 1000,
      gain: 0.2,
      q: 0.5,
      space: 0.3,
    }),
    noise({
      filterType: "bandpass",
      fromHz: 1600,
      toHz: 2800,
      durationMs: 2200,
      attackMs: 1300,
      releaseMs: 800,
      gain: 0.06,
      q: 0.5,
      space: 0.4,
    }),
  ],
  hold: [
    noise({
      filterType: "bandpass",
      fromHz: 520,
      toHz: 340,
      durationMs: 1400,
      attackMs: 500,
      releaseMs: 800,
      gain: 0.14,
      q: 0.7,
      space: 0.35,
    }),
  ],
  exhale: [
    noise({
      filterType: "lowpass",
      fromHz: 260,
      toHz: 130,
      durationMs: 2200,
      attackMs: 380,
      releaseMs: 1500,
      gain: 0.24,
      q: 0.5,
      space: 0.15,
    }),
    noise({
      filterType: "bandpass",
      fromHz: 1300,
      toHz: 520,
      durationMs: 2400,
      attackMs: 450,
      releaseMs: 1600,
      gain: 0.13,
      q: 0.5,
      space: 0.45,
    }),
    noise({
      filterType: "lowpass",
      fromHz: 800,
      toHz: 240,
      durationMs: 3400,
      attackMs: 900,
      releaseMs: 2200,
      gain: 0.14,
      q: 0.5,
      offsetMs: 350,
      space: 0.3,
    }),
    noise({
      filterType: "bandpass",
      fromHz: 3200,
      toHz: 1900,
      durationMs: 3200,
      attackMs: 1000,
      releaseMs: 2000,
      gain: 0.07,
      q: 0.4,
      offsetMs: 600,
      space: 0.5,
    }),
  ],
};

// Session-end chime: a soft C-major pad (C4 + E4 + G4) that fades in and out
// without any rhythmic strike, so it never sounds like an alarm.
export const END_CHIME: CueSound = [261.63, 329.63, 392.0].map((hz) =>
  tone({
    wave: "sine",
    fromHz: hz,
    toHz: hz,
    durationMs: 1600,
    attackMs: 220,
    releaseMs: 900,
    gain: 0.09,
  }),
);

export function audioCueForTransition(
  previousPhaseLabel: string | null,
  phaseLabel: string,
): AudioCue | null {
  if (previousPhaseLabel === phaseLabel) {
    return null;
  }
  if (phaseLabel === "Inhale") {
    return "inhale";
  }
  if (phaseLabel === "Exhale") {
    return "exhale";
  }
  if (phaseLabel === "Hold") {
    return "hold";
  }
  return null;
}

export function soundForCue(cue: AudioCue): CueSound {
  return CUE_SOUNDS[cue];
}

let audioContext: AudioContext | null = null;
let audioPreparing = false;
let audioUnavailable = false;

// Called from a user gesture (starting the countdown) so the browser's
// autoplay policy has time to allow playback before the first cue.
export function prepareAudio(): void {
  if (audioUnavailable) {
    return;
  }
  if (audioContext) {
    resumeAudio();
    return;
  }
  try {
    audioContext = new AudioContext();
  } catch {
    audioUnavailable = true;
    return;
  }
  resumeAudio();
}

function resumeAudio(): void {
  const context = audioContext;
  if (!context || audioPreparing || context.state === "running") {
    return;
  }
  audioPreparing = true;
  context.resume().then(
    () => {
      audioPreparing = false;
    },
    () => {
      audioPreparing = false;
      audioUnavailable = true;
    },
  );
}

const NOISE_SECONDS = 6;
const NOISE_SEAM_SECONDS = 0.25;
const WASH_SECONDS = 1.6;
const WASH_DECAY_SECONDS = 0.24;
const WASH_CUTOFF_HZ = 2200;
const WASH_LEVEL = 0.8;
const ENVELOPE_POINTS = 64;

// Per-context shared nodes: the looping noise bed every layer reads from and
// the wash bus they send to.
type Rig = Readonly<{ noise: AudioBuffer; wash: AudioNode }>;

const rigs = new WeakMap<BaseAudioContext, Rig>();

function rigFor(context: BaseAudioContext): Rig {
  let rig = rigs.get(context);
  if (!rig) {
    const convolver = context.createConvolver();
    convolver.buffer = createWashImpulse(context);
    const level = context.createGain();
    level.gain.value = WASH_LEVEL;
    convolver.connect(level);
    level.connect(context.destination);
    rig = { noise: createNoiseBuffer(context), wash: convolver };
    rigs.set(context, rig);
  }
  return rig;
}

// Pink noise (equal energy per octave) is what surf actually sounds like;
// white noise carries far more treble and reads as static. The two channels
// are independent so the water has width, and the tail is cross-faded into
// the head so the loop point never clicks.
function createNoiseBuffer(context: BaseAudioContext): AudioBuffer {
  const length = Math.ceil(context.sampleRate * NOISE_SECONDS);
  const seam = Math.ceil(context.sampleRate * NOISE_SEAM_SECONDS);
  const buffer = context.createBuffer(2, length, context.sampleRate);
  for (let channel = 0; channel < 2; channel++) {
    const pink = new Float32Array(length + seam);
    let b0 = 0;
    let b1 = 0;
    let b2 = 0;
    for (let i = 0; i < pink.length; i++) {
      const white = Math.random() * 2 - 1;
      b0 = 0.99765 * b0 + white * 0.099046;
      b1 = 0.963 * b1 + white * 0.2965164;
      b2 = 0.57 * b2 + white * 1.0526913;
      pink[i] = b0 + b1 + b2 + white * 0.1848;
    }
    let peak = 0;
    for (let i = 0; i < seam; i++) {
      const t = i / seam;
      pink[i] = pink[i] * Math.sqrt(t) + pink[length + i] * Math.sqrt(1 - t);
    }
    for (let i = 0; i < length; i++) {
      peak = Math.max(peak, Math.abs(pink[i]));
    }
    const data = buffer.getChannelData(channel);
    const scale = peak > 0 ? 0.9 / peak : 0;
    for (let i = 0; i < length; i++) {
      data[i] = pink[i] * scale;
    }
  }
  return buffer;
}

// Impulse for the wash: dark, decorrelated stereo noise that fades in over a
// few milliseconds and decays smoothly. It smears each layer into a diffuse
// bed instead of repeating it the way a delay line would.
function createWashImpulse(context: BaseAudioContext): AudioBuffer {
  const rate = context.sampleRate;
  const length = Math.ceil(rate * WASH_SECONDS);
  const buffer = context.createBuffer(2, length, rate);
  const smoothing = 1 - Math.exp((-2 * Math.PI * WASH_CUTOFF_HZ) / rate);
  for (let channel = 0; channel < 2; channel++) {
    const data = buffer.getChannelData(channel);
    let low = 0;
    for (let i = 0; i < length; i++) {
      const seconds = i / rate;
      low += smoothing * (Math.random() * 2 - 1 - low);
      const fadeIn = Math.min(1, seconds / 0.012);
      const fadeOut = Math.min(1, (WASH_SECONDS - seconds) / 0.1);
      data[i] = low * fadeIn * fadeOut * Math.exp(-seconds / WASH_DECAY_SECONDS);
    }
  }
  return buffer;
}

// Raised-cosine fade: zero slope at both ends, so a layer has no audible
// onset or cutoff the way a straight ramp does.
function fadeCurve(from: number, to: number): Float32Array<ArrayBuffer> {
  const curve = new Float32Array(ENVELOPE_POINTS);
  for (let i = 0; i < ENVELOPE_POINTS; i++) {
    const t = i / (ENVELOPE_POINTS - 1);
    curve[i] = from + (to - from) * (0.5 - 0.5 * Math.cos(Math.PI * t));
  }
  return curve;
}

function playNoiseLayer(layer: NoiseLayer, when: number, context: BaseAudioContext): void {
  const rig = rigFor(context);
  const durationSeconds = layer.durationMs / 1_000;
  const end = when + durationSeconds;
  const attackEnd = when + layer.attackMs / 1_000;
  const releaseStart = Math.max(attackEnd, end - layer.releaseMs / 1_000);
  const source = context.createBufferSource();
  source.buffer = rig.noise;
  source.loop = true;
  const filter = context.createBiquadFilter();
  filter.type = layer.filterType;
  filter.Q.value = layer.q;
  filter.frequency.setValueAtTime(layer.fromHz, when);
  if (layer.toHz !== layer.fromHz) {
    // Exponential sweeps move evenly in pitch, the way a wave's tone drifts.
    filter.frequency.exponentialRampToValueAtTime(layer.toHz, end);
  }
  const gain = context.createGain();
  gain.gain.value = 0;
  gain.gain.setValueCurveAtTime(fadeCurve(0, layer.gain), when, attackEnd - when);
  if (end > releaseStart) {
    gain.gain.setValueCurveAtTime(fadeCurve(layer.gain, 0), releaseStart, end - releaseStart);
  }
  source.connect(filter);
  filter.connect(gain);
  gain.connect(context.destination);
  if (layer.space > 0) {
    const send = context.createGain();
    send.gain.value = layer.space;
    gain.connect(send);
    send.connect(rig.wash);
  }
  // Each layer reads the bed from its own spot so stacked layers stay
  // decorrelated instead of summing into one louder copy.
  source.start(when, Math.random() * NOISE_SECONDS);
  source.stop(end + 0.05);
}

function playToneLayer(layer: ToneLayer, when: number, context: BaseAudioContext): void {
  const durationSeconds = layer.durationMs / 1_000;
  const oscillator = context.createOscillator();
  const gain = context.createGain();
  oscillator.type = layer.wave;
  oscillator.frequency.setValueAtTime(layer.fromHz, when);
  if (layer.toHz !== layer.fromHz) {
    oscillator.frequency.linearRampToValueAtTime(layer.toHz, when + durationSeconds);
  }
  gain.gain.setValueAtTime(0.0001, when);
  gain.gain.linearRampToValueAtTime(layer.gain, when + layer.attackMs / 1_000);
  gain.gain.setValueAtTime(
    layer.gain,
    when + Math.max(layer.attackMs / 1_000, durationSeconds - layer.releaseMs / 1_000),
  );
  gain.gain.linearRampToValueAtTime(0.0001, when + durationSeconds);
  oscillator.connect(gain);
  gain.connect(context.destination);
  oscillator.start(when);
  oscillator.stop(when + durationSeconds + 0.05);
}

// Schedules every layer of a sound on any context, live or offline.
export function scheduleSound(sound: CueSound, context: BaseAudioContext, at: number): void {
  for (const layer of sound) {
    const when = at + layer.offsetMs / 1_000;
    if (layer.type === "noise") {
      playNoiseLayer(layer, when, context);
    } else {
      playToneLayer(layer, when, context);
    }
  }
}

// Cues are only scheduled on a running context: a suspended context never
// advances its clock, so scheduling there would queue every cue and burst
// them all at once once playback becomes allowed.
function playSound(sound: CueSound): void {
  const context = audioContext;
  if (!context || audioUnavailable || context.state !== "running") {
    return;
  }
  try {
    scheduleSound(sound, context, context.currentTime);
  } catch {
    audioUnavailable = true;
  }
}

export function playCue(cue: AudioCue): void {
  playSound(soundForCue(cue));
}

export function playEndChime(): void {
  playSound(END_CHIME);
}
