//! Native renderer for the Audio Cue design in `hioh-core`.
//!
//! Everything here is plain sample math with no device or thread, so cues can
//! be rendered offline in tests. The output side in `output.rs` only moves
//! these samples to the speakers.

use std::f64::consts::PI;
use std::sync::Arc;

use hioh_core::{CueLayer, FilterType, NoiseLayer, ToneLayer};

pub const CHANNELS: usize = 2;

const NOISE_SECONDS: f64 = 6.0;
const NOISE_SEAM_SECONDS: f64 = 0.25;
const NOISE_PEAK: f32 = 0.9;

// At full drift: how far a ripple can pull the tail down, how far the gain can
// drop, and how many octaves the closing pitch can wander either way.
const DRIFT_RIPPLE_DEPTH: f64 = 0.45;
const DRIFT_GAIN_DROP: f64 = 0.2;
const DRIFT_PITCH_OCTAVES: f64 = 0.3;
// Ripple partials as (lowest Hz, highest Hz, weight). The rates are real time,
// not scaled with the cue, so a longer wave simply carries more ripples.
const RIPPLE_PARTIALS: [(f64, f64, f64); 3] = [(0.3, 0.7, 0.5), (0.8, 1.5, 0.3), (1.7, 2.6, 0.2)];

// Filter sweeps are recomputed every few frames; the cutoff moves far too
// slowly for the steps to be heard.
const FILTER_UPDATE_FRAMES: u64 = 32;

// The wash: a dark, diffuse stereo tail. Its level is tuned so that a layer
// fully sent to it gains about as much room as the web's convolver gives.
const WASH_DECAY_SECONDS: f64 = 1.66;
const WASH_CUTOFF_HZ: f64 = 2_200.0;
const WASH_INPUT_GAIN: f64 = 0.03;
const WASH_LEVEL: f64 = 0.8;
const WASH_TAIL_SECONDS: f64 = 1.8;
const WASH_COMB_DELAYS: [usize; 4] = [1_116, 1_188, 1_277, 1_356];
const WASH_ALLPASS_DELAYS: [usize; 2] = [556, 441];
const WASH_STEREO_SPREAD: usize = 23;
const WASH_REFERENCE_RATE: f64 = 44_100.0;

/// A small deterministic generator (SplitMix64) for noise and per-play drift.
#[derive(Debug, Clone)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }

    pub fn from_time() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        Self(nanos as u64 ^ (u64::from(std::process::id()) << 32))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// Uniform in [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// A looping bed of stereo pink noise that every noise layer reads from.
///
/// Pink noise (equal energy per octave) is what surf actually sounds like;
/// white noise carries far more treble and reads as static. The two channels
/// are independent so the water has width, and the tail is cross-faded into
/// the head so the loop point never clicks.
#[derive(Debug)]
pub struct NoiseBed {
    channels: [Vec<f32>; CHANNELS],
}

impl NoiseBed {
    pub fn new(sample_rate: u32, rng: &mut Rng) -> Arc<Self> {
        let rate = f64::from(sample_rate.max(1));
        let length = (rate * NOISE_SECONDS).ceil() as usize;
        let seam = (rate * NOISE_SEAM_SECONDS).ceil() as usize;
        let channels = [(); CHANNELS].map(|_| {
            let mut pink = Vec::with_capacity(length + seam);
            let (mut b0, mut b1, mut b2) = (0.0, 0.0, 0.0);
            for _ in 0..length + seam {
                let white = rng.next_f64() * 2.0 - 1.0;
                b0 = 0.99765 * b0 + white * 0.099046;
                b1 = 0.963 * b1 + white * 0.296_516_4;
                b2 = 0.57 * b2 + white * 1.052_691_3;
                pink.push(b0 + b1 + b2 + white * 0.1848);
            }
            for i in 0..seam {
                let t = i as f64 / seam as f64;
                pink[i] = pink[i] * t.sqrt() + pink[length + i] * (1.0 - t).sqrt();
            }
            pink.truncate(length);
            let peak = pink
                .iter()
                .fold(0.0_f64, |peak, sample| peak.max(sample.abs()));
            let scale = if peak > 0.0 {
                f64::from(NOISE_PEAK) / peak
            } else {
                0.0
            };
            pink.into_iter()
                .map(|sample| (sample * scale) as f32)
                .collect()
        });
        Arc::new(Self { channels })
    }

    fn len(&self) -> usize {
        self.channels[0].len()
    }

    fn sample(&self, channel: usize, index: usize) -> f64 {
        let data = &self.channels[channel];
        f64::from(data[index % data.len()])
    }
}

/// Raised-cosine step: zero slope at both ends, so fades have no audible
/// onset or cutoff.
pub fn smooth_step(t: f64) -> f64 {
    let x = t.clamp(0.0, 1.0);
    0.5 - 0.5 * (PI * x).cos()
}

/// A biquad following the Web Audio `BiquadFilterNode` formulas, so the native
/// cue is voiced like the web one. As there, Q is in dB for lowpass and
/// highpass and a plain quality factor for bandpass.
#[derive(Debug, Clone, Copy, Default)]
struct Biquad {
    b0: f64,
    b1: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

impl Biquad {
    fn set(&mut self, filter: FilterType, frequency: f64, q: f64, sample_rate: f64) {
        let frequency = frequency.clamp(10.0, sample_rate * 0.49);
        let w0 = 2.0 * PI * frequency / sample_rate;
        let (sin, cos) = w0.sin_cos();
        let (b0, b1, b2, a0, a1, a2) = match filter {
            FilterType::Lowpass => {
                let alpha = sin / (2.0 * 10f64.powf(q / 20.0));
                let b = (1.0 - cos) / 2.0;
                (b, 1.0 - cos, b, 1.0 + alpha, -2.0 * cos, 1.0 - alpha)
            }
            FilterType::Highpass => {
                let alpha = sin / (2.0 * 10f64.powf(q / 20.0));
                let b = (1.0 + cos) / 2.0;
                (b, -(1.0 + cos), b, 1.0 + alpha, -2.0 * cos, 1.0 - alpha)
            }
            FilterType::Bandpass => {
                let alpha = sin / (2.0 * q.max(1e-4));
                (alpha, 0.0, -alpha, 1.0 + alpha, -2.0 * cos, 1.0 - alpha)
            }
        };
        self.b0 = b0 / a0;
        self.b1 = b1 / a0;
        self.b2 = b2 / a0;
        self.a1 = a1 / a0;
        self.a2 = a2 / a0;
    }

    fn process(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.z1;
        self.z1 = self.b1 * x - self.a1 * y + self.z2;
        self.z2 = self.b2 * x - self.a2 * y;
        y
    }
}

#[derive(Debug, Clone, Copy)]
struct Ripple {
    hz: f64,
    phase: f64,
    weight: f64,
}

#[derive(Debug)]
struct NoiseVoice {
    layer: NoiseLayer,
    bed: Arc<NoiseBed>,
    read_from: usize,
    filters: [Biquad; CHANNELS],
    closing_hz: f64,
    peak: f64,
    ripples: [Ripple; 3],
}

impl NoiseVoice {
    fn new(layer: NoiseLayer, bed: Arc<NoiseBed>, rng: &mut Rng) -> Self {
        // Where the sweep lands wanders a little from wave to wave.
        let wander = 2f64.powf((rng.next_f64() * 2.0 - 1.0) * DRIFT_PITCH_OCTAVES * layer.drift);
        let closing_hz = if layer.to_hz == layer.from_hz {
            layer.to_hz
        } else {
            layer.to_hz * wander
        };
        let peak = layer.gain * (1.0 - DRIFT_GAIN_DROP * layer.drift * rng.next_f64());
        let ripples = RIPPLE_PARTIALS.map(|(low, high, weight)| Ripple {
            hz: low + (high - low) * rng.next_f64(),
            phase: 2.0 * PI * rng.next_f64(),
            weight,
        });
        // Each layer reads the bed from its own spot so stacked layers stay
        // decorrelated instead of summing into one louder copy.
        let read_from = (rng.next_f64() * bed.len() as f64) as usize;
        Self {
            layer,
            bed,
            read_from,
            filters: [Biquad::default(); CHANNELS],
            closing_hz,
            peak,
            ripples,
        }
    }

    fn cutoff_at(&self, t: f64) -> f64 {
        let duration = self.layer.duration_ms / 1_000.0;
        let from = self.layer.from_hz;
        if self.closing_hz == from || duration <= 0.0 {
            return from;
        }
        // Exponential sweeps move evenly in pitch, the way a wave's tone drifts.
        from * (self.closing_hz / from).powf((t / duration).clamp(0.0, 1.0))
    }

    /// Gain envelope at `t` seconds into the layer. The fades are raised
    /// cosines, and after the attack slow random ripples pull the level down
    /// by a growing amount, so the swell arrives the same way every time but
    /// no two waves run out alike. Ripples only ever attenuate: the envelope
    /// never exceeds the layer's peak.
    fn envelope_at(&self, t: f64) -> f64 {
        let duration = self.layer.duration_ms / 1_000.0;
        let attack = self.layer.attack_ms / 1_000.0;
        let release = self.layer.release_ms / 1_000.0;
        if t <= 0.0 || t >= duration || t.is_nan() {
            return 0.0;
        }
        let fade_in = smooth_step(t / attack);
        let fade_out = smooth_step((duration - t) / release);
        let mut ripple = 0.5;
        for partial in &self.ripples {
            ripple += 0.5 * partial.weight * (2.0 * PI * partial.hz * t + partial.phase).sin();
        }
        let tail = if duration > attack {
            smooth_step((t - attack) / (duration - attack))
        } else {
            0.0
        };
        let depth = DRIFT_RIPPLE_DEPTH * self.layer.drift;
        self.peak * fade_in * fade_out * (1.0 - depth * tail * ripple)
    }

    fn render(&mut self, frame: u64, sample_rate: f64) -> [f64; CHANNELS] {
        let t = frame as f64 / sample_rate;
        if frame.is_multiple_of(FILTER_UPDATE_FRAMES) {
            let cutoff = self.cutoff_at(t);
            for filter in &mut self.filters {
                filter.set(self.layer.filter_type, cutoff, self.layer.q, sample_rate);
            }
        }
        let gain = self.envelope_at(t);
        let index = self.read_from + frame as usize;
        let mut out = [0.0; CHANNELS];
        for (channel, sample) in out.iter_mut().enumerate() {
            let filtered = self.filters[channel].process(self.bed.sample(channel, index));
            *sample = filtered * gain;
        }
        out
    }
}

#[derive(Debug)]
struct ToneVoice {
    layer: ToneLayer,
    phase: f64,
}

impl ToneVoice {
    fn envelope_at(&self, t: f64) -> f64 {
        let duration = self.layer.duration_ms / 1_000.0;
        let attack = self.layer.attack_ms / 1_000.0;
        let release_start = attack.max(duration - self.layer.release_ms / 1_000.0);
        if t <= 0.0 || t >= duration || t.is_nan() {
            0.0
        } else if t < attack {
            self.layer.gain * t / attack
        } else if t < release_start {
            self.layer.gain
        } else {
            self.layer.gain * (duration - t) / (duration - release_start).max(1e-9)
        }
    }

    fn render(&mut self, frame: u64, sample_rate: f64) -> [f64; CHANNELS] {
        let t = frame as f64 / sample_rate;
        let duration = self.layer.duration_ms / 1_000.0;
        let progress = if duration > 0.0 {
            (t / duration).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let frequency = self.layer.from_hz + (self.layer.to_hz - self.layer.from_hz) * progress;
        let value = self.phase.sin() * self.envelope_at(t);
        self.phase = (self.phase + 2.0 * PI * frequency / sample_rate) % (2.0 * PI);
        [value; CHANNELS]
    }
}

#[derive(Debug)]
enum LayerKind {
    Noise(Box<NoiseVoice>),
    Tone(ToneVoice),
}

#[derive(Debug)]
struct LayerVoice {
    kind: LayerKind,
    start_frame: u64,
    end_frame: u64,
    space: f64,
}

#[derive(Debug, Clone)]
struct Comb {
    buffer: Vec<f64>,
    index: usize,
    feedback: f64,
    damping: f64,
    stored: f64,
}

impl Comb {
    fn new(length: usize, sample_rate: f64) -> Self {
        let length = length.max(1);
        Self {
            buffer: vec![0.0; length],
            index: 0,
            feedback: 10f64.powf(-3.0 * length as f64 / (WASH_DECAY_SECONDS * sample_rate)),
            damping: (-2.0 * PI * WASH_CUTOFF_HZ / sample_rate).exp(),
            stored: 0.0,
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        let output = self.buffer[self.index];
        self.stored = output * (1.0 - self.damping) + self.stored * self.damping;
        self.buffer[self.index] = input + self.stored * self.feedback;
        self.index = (self.index + 1) % self.buffer.len();
        output
    }
}

#[derive(Debug, Clone)]
struct Allpass {
    buffer: Vec<f64>,
    index: usize,
}

impl Allpass {
    fn new(length: usize) -> Self {
        Self {
            buffer: vec![0.0; length.max(1)],
            index: 0,
        }
    }

    fn process(&mut self, input: f64) -> f64 {
        let delayed = self.buffer[self.index];
        let output = delayed - input;
        self.buffer[self.index] = input + delayed * 0.5;
        self.index = (self.index + 1) % self.buffer.len();
        output
    }
}

/// A light Schroeder-style reverb standing in for the web's convolution wash:
/// it smears each layer into a diffuse, dark bed rather than repeating it the
/// way a delay line would. Left and right use different delay lengths, so the
/// bed has width.
#[derive(Debug, Clone)]
struct Wash {
    combs: [Vec<Comb>; CHANNELS],
    allpasses: [Vec<Allpass>; CHANNELS],
}

impl Wash {
    fn new(sample_rate: f64) -> Self {
        let scale = sample_rate / WASH_REFERENCE_RATE;
        let scaled = |samples: usize, channel: usize| {
            ((samples + channel * WASH_STEREO_SPREAD) as f64 * scale).round() as usize
        };
        let combs = [0, 1].map(|channel| {
            WASH_COMB_DELAYS
                .iter()
                .map(|&delay| Comb::new(scaled(delay, channel), sample_rate))
                .collect()
        });
        let allpasses = [0, 1].map(|channel| {
            WASH_ALLPASS_DELAYS
                .iter()
                .map(|&delay| Allpass::new(scaled(delay, channel)))
                .collect()
        });
        Self { combs, allpasses }
    }

    fn process(&mut self, input: [f64; CHANNELS]) -> [f64; CHANNELS] {
        let mut out = [0.0; CHANNELS];
        for channel in 0..CHANNELS {
            let drive = input[channel] * WASH_INPUT_GAIN;
            let mut sum: f64 = self.combs[channel]
                .iter_mut()
                .map(|comb| comb.process(drive))
                .sum();
            for allpass in &mut self.allpasses[channel] {
                sum = allpass.process(sum);
            }
            out[channel] = sum * WASH_LEVEL;
        }
        out
    }
}

/// One play of a cue or chime: every layer, its drift drawn once, and the
/// wash tail that rings on after the last layer ends.
#[derive(Debug)]
pub struct Voice {
    layers: Vec<LayerVoice>,
    wash: Option<Wash>,
    sample_rate: f64,
    frame: u64,
    layers_end: u64,
    end_frame: u64,
}

impl Voice {
    pub fn new(sound: &[CueLayer], sample_rate: u32, bed: &Arc<NoiseBed>, rng: &mut Rng) -> Self {
        let rate = f64::from(sample_rate.max(1));
        let to_frames = |ms: f64| (ms.max(0.0) / 1_000.0 * rate).round() as u64;
        let layers: Vec<LayerVoice> = sound
            .iter()
            .map(|layer| {
                let start_frame = to_frames(layer.offset_ms());
                let end_frame = start_frame + to_frames(layer.duration_ms());
                match *layer {
                    CueLayer::Noise(noise) => LayerVoice {
                        kind: LayerKind::Noise(Box::new(NoiseVoice::new(
                            noise,
                            Arc::clone(bed),
                            rng,
                        ))),
                        start_frame,
                        end_frame,
                        space: noise.space,
                    },
                    CueLayer::Tone(tone) => LayerVoice {
                        kind: LayerKind::Tone(ToneVoice {
                            layer: tone,
                            phase: 0.0,
                        }),
                        start_frame,
                        end_frame,
                        space: 0.0,
                    },
                }
            })
            .collect();
        let layers_end = layers
            .iter()
            .map(|layer| layer.end_frame)
            .max()
            .unwrap_or(0);
        let wash = layers
            .iter()
            .any(|layer| layer.space > 0.0)
            .then(|| Wash::new(rate));
        let end_frame = if wash.is_some() {
            layers_end + to_frames(WASH_TAIL_SECONDS * 1_000.0)
        } else {
            layers_end
        };
        Self {
            layers,
            wash,
            sample_rate: rate,
            frame: 0,
            layers_end,
            end_frame,
        }
    }

    pub fn frames_total(&self) -> u64 {
        self.end_frame
    }

    pub fn is_finished(&self) -> bool {
        self.frame >= self.end_frame
    }

    /// The next stereo frame, or `None` once the voice has fully rung out.
    pub fn next_frame(&mut self) -> Option<[f32; CHANNELS]> {
        if self.is_finished() {
            return None;
        }
        let frame = self.frame;
        self.frame += 1;
        let mut dry = [0.0; CHANNELS];
        let mut send = [0.0; CHANNELS];
        for layer in &mut self.layers {
            if frame < layer.start_frame || frame >= layer.end_frame {
                continue;
            }
            let local = frame - layer.start_frame;
            let out = match &mut layer.kind {
                LayerKind::Noise(noise) => noise.render(local, self.sample_rate),
                LayerKind::Tone(tone) => tone.render(local, self.sample_rate),
            };
            for channel in 0..CHANNELS {
                dry[channel] += out[channel];
                send[channel] += out[channel] * layer.space;
            }
        }
        if let Some(wash) = &mut self.wash {
            let wet = wash.process(send);
            // The last moments of the tail fade to silence so cutting the
            // voice off never clicks, however much is still ringing.
            let fade = if frame >= self.layers_end {
                let left = (self.end_frame - frame) as f64;
                smooth_step(left / (self.sample_rate * 0.25))
            } else {
                1.0
            };
            for channel in 0..CHANNELS {
                dry[channel] += wet[channel] * fade;
            }
        }
        Some(dry.map(|sample| sample as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rng_stays_in_the_unit_interval() {
        let mut rng = Rng::new(7);
        for _ in 0..10_000 {
            let value = rng.next_f64();
            assert!((0.0..1.0).contains(&value));
        }
    }

    #[test]
    fn biquad_lowpass_passes_dc_and_bandpass_blocks_it() {
        let mut low = Biquad::default();
        low.set(FilterType::Lowpass, 500.0, 0.5, 48_000.0);
        let mut band = Biquad::default();
        band.set(FilterType::Bandpass, 500.0, 0.5, 48_000.0);
        let (mut low_out, mut band_out) = (0.0, 0.0);
        for _ in 0..48_000 {
            low_out = low.process(1.0);
            band_out = band.process(1.0);
        }
        assert!((low_out - 1.0).abs() < 1e-6);
        assert!(band_out.abs() < 1e-6);
    }
}
