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
let audioUnavailable = false;

function ensureAudioContext(): AudioContext | null {
  if (audioUnavailable) {
    return null;
  }
  if (!audioContext) {
    try {
      const context = new AudioContext();
      audioContext = context;
    } catch {
      audioUnavailable = true;
      return null;
    }
  }
  return audioContext;
}

export function playCue(cue: AudioCue): void {
  try {
    const context = ensureAudioContext();
    if (!context) {
      return;
    }
    if (context.state === "suspended") {
      void context.resume().catch(() => {
        audioUnavailable = true;
      });
    }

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
