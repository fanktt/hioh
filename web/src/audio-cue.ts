export type AudioCue = "inhale" | "exhale" | "hold";

export type CueTone = Readonly<{
  wave: OscillatorType;
  fromHz: number;
  toHz: number;
  durationMs: number;
  attackMs: number;
  releaseMs: number;
  gain: number;
}>;

// Soft by design: sine sweeps in the low-to-mid register with a gentle
// attack and release so transitions never click or startle.
const CUE_TONES: Readonly<Record<AudioCue, CueTone>> = {
  inhale: {
    wave: "sine",
    fromHz: 220,
    toHz: 293.66,
    durationMs: 420,
    attackMs: 30,
    releaseMs: 140,
    gain: 0.12,
  },
  exhale: {
    wave: "sine",
    fromHz: 293.66,
    toHz: 220,
    durationMs: 420,
    attackMs: 30,
    releaseMs: 140,
    gain: 0.12,
  },
  hold: {
    wave: "sine",
    fromHz: 196,
    toHz: 196,
    durationMs: 380,
    attackMs: 30,
    releaseMs: 140,
    gain: 0.12,
  },
};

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

export function toneForCue(cue: AudioCue): CueTone {
  return CUE_TONES[cue];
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

// Cues are only scheduled on a running context: a suspended context never
// advances its clock, so scheduling there would queue every cue and burst
// them all at once once playback becomes allowed.
export function playCue(cue: AudioCue): void {
  const context = audioContext;
  if (!context || audioUnavailable || context.state !== "running") {
    return;
  }
  try {
    const tone = toneForCue(cue);
    const durationSeconds = tone.durationMs / 1_000;
    const now = context.currentTime;
    const oscillator = context.createOscillator();
    const gain = context.createGain();
    oscillator.type = tone.wave;
    oscillator.frequency.setValueAtTime(tone.fromHz, now);
    oscillator.frequency.linearRampToValueAtTime(tone.toHz, now + durationSeconds);
    gain.gain.setValueAtTime(0.0001, now);
    gain.gain.linearRampToValueAtTime(tone.gain, now + tone.attackMs / 1_000);
    gain.gain.setValueAtTime(
      tone.gain,
      now + (tone.durationMs - tone.releaseMs) / 1_000,
    );
    gain.gain.linearRampToValueAtTime(0.0001, now + durationSeconds);
    oscillator.connect(gain);
    gain.connect(context.destination);
    oscillator.start(now);
    oscillator.stop(now + durationSeconds + 0.05);
  } catch {
    audioUnavailable = true;
  }
}
