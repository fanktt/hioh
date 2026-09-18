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

export type EchoSpec = Readonly<{
  timeSec: number;
  feedback: number;
  wet: number;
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
  echo: EchoSpec | null;
}>;

export type CueLayer = ToneLayer | NoiseLayer;

export type CueSound = readonly CueLayer[];

function tone(partial: Omit<ToneLayer, "type" | "offsetMs"> & { offsetMs?: number }): ToneLayer {
  return { type: "tone", offsetMs: 0, ...partial };
}

function noise(partial: Omit<NoiseLayer, "type" | "offsetMs" | "echo"> & {
  offsetMs?: number;
  echo?: EchoSpec | null;
}): NoiseLayer {
  return { type: "noise", offsetMs: 0, echo: null, ...partial };
}

// Rock-slap wave design picked from the audio-cue prototype: the inhale is a
// slow swell of low-passed noise, the hold is one soft lap, and the exhale is
// the impact itself — a low thump plus a broadband splash that slaps back off
// a rock (slap-back echo) and recedes as a hiss.
const CUE_SOUNDS: Readonly<Record<AudioCue, CueSound>> = {
  inhale: [
    noise({
      filterType: "lowpass",
      fromHz: 350,
      toHz: 900,
      durationMs: 1600,
      attackMs: 700,
      releaseMs: 600,
      gain: 0.3,
      q: 0.7,
      echo: { timeSec: 0.16, feedback: 0.3, wet: 0.35 },
    }),
  ],
  hold: [
    noise({
      filterType: "bandpass",
      fromHz: 700,
      toHz: 400,
      durationMs: 800,
      attackMs: 200,
      releaseMs: 400,
      gain: 0.16,
      q: 1.2,
      echo: { timeSec: 0.16, feedback: 0.3, wet: 0.35 },
    }),
  ],
  exhale: [
    noise({
      filterType: "lowpass",
      fromHz: 160,
      toHz: 160,
      durationMs: 600,
      attackMs: 40,
      releaseMs: 400,
      gain: 0.36,
      q: 0.7,
    }),
    noise({
      filterType: "bandpass",
      fromHz: 2400,
      toHz: 700,
      durationMs: 1100,
      attackMs: 30,
      releaseMs: 800,
      gain: 0.22,
      q: 1.1,
      echo: { timeSec: 0.16, feedback: 0.38, wet: 0.55 },
    }),
    noise({
      filterType: "lowpass",
      fromHz: 900,
      toHz: 220,
      durationMs: 1800,
      attackMs: 300,
      releaseMs: 1000,
      gain: 0.24,
      q: 0.7,
      offsetMs: 150,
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
let noiseBuffer: AudioBuffer | null = null;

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

function getNoiseBuffer(context: AudioContext): AudioBuffer {
  if (!noiseBuffer) {
    const length = Math.ceil(context.sampleRate * 2);
    noiseBuffer = context.createBuffer(1, length, context.sampleRate);
    const data = noiseBuffer.getChannelData(0);
    for (let i = 0; i < length; i++) {
      data[i] = Math.random() * 2 - 1;
    }
  }
  return noiseBuffer;
}

function playNoiseLayer(layer: NoiseLayer, when: number, context: AudioContext): void {
  const durationSeconds = layer.durationMs / 1_000;
  const source = context.createBufferSource();
  source.buffer = getNoiseBuffer(context);
  source.loop = true;
  const filter = context.createBiquadFilter();
  filter.type = layer.filterType;
  filter.Q.value = layer.q;
  filter.frequency.setValueAtTime(layer.fromHz, when);
  filter.frequency.linearRampToValueAtTime(layer.toHz, when + durationSeconds);
  const gain = context.createGain();
  gain.gain.setValueAtTime(0.0001, when);
  gain.gain.linearRampToValueAtTime(layer.gain, when + layer.attackMs / 1_000);
  gain.gain.setValueAtTime(
    layer.gain,
    when + Math.max(layer.attackMs / 1_000, durationSeconds - layer.releaseMs / 1_000),
  );
  gain.gain.linearRampToValueAtTime(0.0001, when + durationSeconds);
  source.connect(filter);
  filter.connect(gain);
  gain.connect(context.destination);
  // Slap-back echo gives the splash its "hitting a rock" bounce.
  if (layer.echo) {
    const delay = context.createDelay(1);
    delay.delayTime.value = layer.echo.timeSec;
    const feedback = context.createGain();
    feedback.gain.value = layer.echo.feedback;
    const wet = context.createGain();
    wet.gain.value = layer.echo.wet;
    delay.connect(feedback);
    feedback.connect(delay);
    gain.connect(delay);
    delay.connect(wet);
    wet.connect(context.destination);
  }
  source.start(when);
  source.stop(when + durationSeconds + 0.05);
}

function playToneLayer(layer: ToneLayer, when: number, context: AudioContext): void {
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

// Cues are only scheduled on a running context: a suspended context never
// advances its clock, so scheduling there would queue every cue and burst
// them all at once once playback becomes allowed.
function playSound(sound: CueSound): void {
  const context = audioContext;
  if (!context || audioUnavailable || context.state !== "running") {
    return;
  }
  try {
    const now = context.currentTime;
    for (const layer of sound) {
      const when = now + layer.offsetMs / 1_000;
      if (layer.type === "noise") {
        playNoiseLayer(layer, when, context);
      } else {
        playToneLayer(layer, when, context);
      }
    }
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
