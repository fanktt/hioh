//! Moves engine samples to the default output device through `rodio`.

use std::num::NonZero;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Duration;

use rodio::Source;

use super::SAMPLE_RATE;
use super::engine::Engine;
use super::synth::CHANNELS;

struct EngineSource(Engine);

impl Iterator for EngineSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        self.0.next()
    }
}

impl Source for EngineSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> rodio::ChannelCount {
        NonZero::new(CHANNELS as u16).expect("stereo has channels")
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        NonZero::new(SAMPLE_RATE).expect("sample rate is not zero")
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

/// Opens the default device and starts the engine on its audio thread.
/// Returns `None`, and never panics, when there is no usable device.
pub(super) fn open(engine: Engine) -> Option<Box<dyn std::any::Any>> {
    with_stderr_silenced(|| {
        catch_unwind(AssertUnwindSafe(|| {
            let mut sink = rodio::DeviceSinkBuilder::open_default_sink().ok()?;
            sink.log_on_drop(false);
            sink.mixer().add(EngineSource(engine));
            Some(Box::new(sink) as Box<dyn std::any::Any>)
        }))
        .ok()
        .flatten()
    })
}

/// Runs `open` with standard error pointed at /dev/null. With no sound card
/// (over SSH, in a container), ALSA prints a page of configuration errors
/// while it looks for one; sound is meant to switch off without a word.
#[cfg(unix)]
fn with_stderr_silenced<T>(open: impl FnOnce() -> T) -> T {
    use std::os::fd::AsRawFd;

    let Ok(null) = std::fs::OpenOptions::new().write(true).open("/dev/null") else {
        return open();
    };
    // SAFETY: plain descriptor calls on standard error and a file we own.
    // The original descriptor is restored before returning, and `open`
    // catches panics itself, so it always is.
    let saved = unsafe { libc::dup(libc::STDERR_FILENO) };
    if saved < 0 {
        return open();
    }
    if unsafe { libc::dup2(null.as_raw_fd(), libc::STDERR_FILENO) } < 0 {
        unsafe { libc::close(saved) };
        return open();
    }
    let result = open();
    unsafe {
        libc::dup2(saved, libc::STDERR_FILENO);
        libc::close(saved);
    }
    result
}

#[cfg(not(unix))]
fn with_stderr_silenced<T>(open: impl FnOnce() -> T) -> T {
    open()
}
