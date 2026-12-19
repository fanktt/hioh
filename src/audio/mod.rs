//! Native playback of the Audio Cue.
//!
//! [`CuePlayer`] is what the session loop talks to. With the `sound` feature
//! it opens the default output device; with no device, or without the
//! feature, it quietly does nothing, so a session never stops or stalls over
//! sound.

pub mod engine;
#[cfg(feature = "sound")]
mod output;
pub mod synth;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::time::{Duration, Instant};

use hioh_core::{AudioCue, end_chime, sound_for_cue};

use engine::{AudioCommand, Engine};
use synth::{NoiseBed, Rng, Voice};

/// Rate the engine renders at; the output resamples if the device differs.
pub const SAMPLE_RATE: u32 = 48_000;
/// Longest a natural completion waits for the end chime to ring out.
pub const MAX_DRAIN: Duration = Duration::from_secs(4);

/// Whether this build can play sound at all.
pub const fn sound_supported() -> bool {
    cfg!(feature = "sound")
}

/// The session loop's handle on sound.
pub struct CuePlayer {
    live: Option<Live>,
}

struct Live {
    commands: Sender<AudioCommand>,
    pending: Arc<AtomicUsize>,
    bed: Arc<NoiseBed>,
    rng: Rng,
    sample_rate: u32,
    // Keeps the device open; dropping it stops playback.
    _device: Box<dyn std::any::Any>,
}

impl CuePlayer {
    /// A player that never makes a sound.
    pub fn disabled() -> Self {
        Self { live: None }
    }

    /// Opens the default output device. Any failure leaves the player
    /// disabled without a word: sound is a nicety, never a reason to stop.
    pub fn open() -> Self {
        Self::open_with(open_device)
    }

    /// Builds the engine and hands it to `start`, which returns whatever
    /// keeps the device alive, or `None` when no device could be opened.
    pub fn open_with(start: impl FnOnce(Engine) -> Option<Box<dyn std::any::Any>>) -> Self {
        let mut rng = Rng::from_time();
        let (commands, receiver) = mpsc::channel();
        let pending = Arc::new(AtomicUsize::new(0));
        let engine = Engine::new(receiver, Arc::clone(&pending), SAMPLE_RATE);
        let Some(device) = start(engine) else {
            return Self::disabled();
        };
        let bed = NoiseBed::new(SAMPLE_RATE, &mut rng);
        Self {
            live: Some(Live {
                commands,
                pending,
                bed,
                rng,
                sample_rate: SAMPLE_RATE,
                _device: device,
            }),
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.live.is_some()
    }

    /// Plays the cue for a phase, stretched to its length.
    pub fn play_cue(&mut self, cue: AudioCue, phase_seconds: u64) {
        let sound = sound_for_cue(cue, Some(phase_seconds as f64));
        self.play(&sound);
    }

    pub fn play_end_chime(&mut self) {
        self.play(end_chime());
    }

    fn play(&mut self, sound: &[hioh_core::CueLayer]) {
        let Some(live) = &mut self.live else {
            return;
        };
        let voice = Voice::new(sound, live.sample_rate, &live.bed, &mut live.rng);
        live.pending.fetch_add(1, Ordering::AcqRel);
        if live
            .commands
            .send(AudioCommand::Play(Box::new(voice)))
            .is_err()
        {
            // The device went away mid-session: carry on in silence.
            self.live = None;
        }
    }

    /// Lets every sound already playing ring out, waiting at most `limit`.
    pub fn drain(self, limit: Duration) {
        let Some(live) = self.live else {
            return;
        };
        let deadline = Instant::now() + limit;
        while live.pending.load(Ordering::Acquire) > 0 && Instant::now() < deadline {
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    /// Fades out whatever is playing quickly and closes the device.
    pub fn stop(self) {
        let Some(live) = self.live else {
            return;
        };
        if live.commands.send(AudioCommand::FadeOut).is_ok() {
            let fade = Duration::from_secs_f64(engine::FADE_OUT_SECONDS);
            std::thread::sleep(fade + Duration::from_millis(40));
        }
    }
}

#[cfg(feature = "sound")]
fn open_device(engine: Engine) -> Option<Box<dyn std::any::Any>> {
    output::open(engine)
}

#[cfg(not(feature = "sound"))]
fn open_device(_engine: Engine) -> Option<Box<dyn std::any::Any>> {
    None
}
