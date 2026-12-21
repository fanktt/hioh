//! The mixer that runs on the audio thread.
//!
//! The session loop never touches samples: it builds a [`Voice`] and sends it
//! over a channel. The engine pulls commands between blocks of frames, mixes
//! every voice still ringing, and fades out on request, so playback never
//! waits on rendering or input and rendering never waits on playback.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};

use super::synth::{CHANNELS, Voice, smooth_step};

/// How many frames pass between checks for new commands.
const COMMAND_POLL_FRAMES: u32 = 256;
/// Voices ringing at once; anything past this is dropped rather than
/// allocating on the audio thread.
pub const MAX_VOICES: usize = 16;
/// How long a quit takes to fade everything out.
pub const FADE_OUT_SECONDS: f64 = 0.06;

#[derive(Debug)]
pub enum AudioCommand {
    Play(Box<Voice>),
    FadeOut,
}

#[derive(Debug)]
pub struct Engine {
    commands: Receiver<AudioCommand>,
    voices: Vec<Voice>,
    pending: Arc<AtomicUsize>,
    sample_rate: f64,
    until_poll: u32,
    fade: Option<(u64, u64)>,
    disconnected: bool,
    frame: [f32; CHANNELS],
    channel: usize,
}

impl Engine {
    /// `pending` counts voices sent but not yet finished; the engine
    /// decrements it as each voice rings out or is dropped.
    pub fn new(
        commands: Receiver<AudioCommand>,
        pending: Arc<AtomicUsize>,
        sample_rate: u32,
    ) -> Self {
        Self {
            commands,
            voices: Vec::with_capacity(MAX_VOICES),
            pending,
            sample_rate: f64::from(sample_rate.max(1)),
            until_poll: 0,
            fade: None,
            disconnected: false,
            frame: [0.0; CHANNELS],
            channel: CHANNELS,
        }
    }

    fn release(&self, count: usize) {
        if count > 0 {
            self.pending.fetch_sub(count, Ordering::AcqRel);
        }
    }

    fn poll_commands(&mut self) {
        loop {
            match self.commands.try_recv() {
                Ok(AudioCommand::Play(voice)) => {
                    if self.fade.is_none() && self.voices.len() < MAX_VOICES {
                        self.voices.push(*voice);
                    } else {
                        self.release(1);
                    }
                }
                Ok(AudioCommand::FadeOut) => {
                    if self.fade.is_none() {
                        let frames = (FADE_OUT_SECONDS * self.sample_rate).ceil() as u64;
                        self.fade = Some((frames, frames.max(1)));
                    }
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.disconnected = true;
                    return;
                }
            }
        }
    }

    /// The next mixed stereo frame, or `None` once the engine is done: after
    /// a fade-out, or once the sender is gone and nothing is left ringing.
    pub fn next_frame(&mut self) -> Option<[f32; CHANNELS]> {
        if self.until_poll == 0 {
            self.poll_commands();
            self.until_poll = COMMAND_POLL_FRAMES;
        }
        self.until_poll -= 1;

        let fade_gain = match self.fade {
            Some((0, _)) => {
                let left = self.voices.len();
                self.voices.clear();
                self.release(left);
                return None;
            }
            Some((remaining, total)) => {
                self.fade = Some((remaining - 1, total));
                smooth_step(remaining as f64 / total as f64) as f32
            }
            None => 1.0,
        };

        if self.disconnected && self.voices.is_empty() {
            return None;
        }

        let mut mixed = [0.0_f32; CHANNELS];
        let mut finished = 0;
        self.voices.retain_mut(|voice| match voice.next_frame() {
            Some(frame) => {
                for (out, sample) in mixed.iter_mut().zip(frame) {
                    *out += sample;
                }
                true
            }
            None => {
                finished += 1;
                false
            }
        });
        self.release(finished);
        Some(mixed.map(|sample| (sample * fade_gain).clamp(-1.0, 1.0)))
    }
}

/// Interleaved samples, as an audio device consumes them.
impl Iterator for Engine {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.channel == CHANNELS {
            self.frame = self.next_frame()?;
            self.channel = 0;
        }
        let sample = self.frame[self.channel];
        self.channel += 1;
        Some(sample)
    }
}
