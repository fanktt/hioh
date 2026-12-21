use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;

use hioh::audio::engine::{AudioCommand, Engine, FADE_OUT_SECONDS};
use hioh::audio::synth::{NoiseBed, Rng, Voice};
use hioh::audio::{CuePlayer, MAX_DRAIN};
use hioh::core::{AudioCue, CueLayer, cue_span_ms, end_chime, sound_for_cue};

// A low rate keeps the offline renders quick; nothing here depends on it.
const RATE: u32 = 16_000;

fn render(sound: &[CueLayer], seed: u64) -> Vec<[f32; 2]> {
    let mut rng = Rng::new(seed);
    let bed = NoiseBed::new(RATE, &mut rng);
    let mut voice = Voice::new(sound, RATE, &bed, &mut rng);
    std::iter::from_fn(|| voice.next_frame()).collect()
}

fn peak(frames: &[[f32; 2]]) -> f32 {
    frames
        .iter()
        .flatten()
        .fold(0.0_f32, |peak, sample| peak.max(sample.abs()))
}

fn largest_step(frames: &[[f32; 2]]) -> f32 {
    frames
        .windows(2)
        .flat_map(|pair| (0..2).map(move |channel| (pair[1][channel] - pair[0][channel]).abs()))
        .fold(0.0, f32::max)
}

fn every_sound() -> Vec<(String, Vec<CueLayer>)> {
    let mut sounds = vec![("end chime".to_owned(), end_chime().to_vec())];
    for cue in AudioCue::ALL {
        for seconds in [None, Some(1.0), Some(4.0), Some(8.0), Some(60.0)] {
            sounds.push((
                format!("{} at {seconds:?}", cue.name()),
                sound_for_cue(cue, seconds),
            ));
        }
    }
    sounds
}

#[test]
fn every_cue_renders_bounded_and_audible() {
    for (name, sound) in every_sound() {
        let frames = render(&sound, 1);
        let loudest = peak(&frames);
        assert!(loudest < 0.9, "{name} peaks at {loudest}");
        assert!(loudest > 0.01, "{name} is silent");
        assert!(frames.iter().flatten().all(|sample| sample.is_finite()));
    }
}

#[test]
fn cues_start_and_end_without_a_click() {
    // Ten milliseconds at each end must stay near silence, and no single
    // sample may jump far: a hard onset or cutoff shows up as both.
    let edge = (RATE / 100) as usize;
    for (name, sound) in every_sound() {
        let frames = render(&sound, 2);
        assert!(frames.len() > 2 * edge, "{name} is too short");
        assert!(peak(&frames[..edge]) < 0.01, "{name} starts with a click");
        assert!(
            peak(&frames[frames.len() - edge..]) < 0.01,
            "{name} ends with a click"
        );
        assert!(largest_step(&frames) < 0.2, "{name} jumps between samples");
    }
}

#[test]
fn a_cue_rings_for_its_span_plus_the_wash_tail() {
    let sound = sound_for_cue(AudioCue::Exhale, Some(8.0));
    let frames = render(&sound, 3);
    let span_frames = (cue_span_ms(&sound) / 1_000.0 * f64::from(RATE)) as usize;
    assert!(frames.len() >= span_frames);
    assert!(frames.len() <= span_frames + 2 * RATE as usize);

    let chime = render(end_chime(), 3);
    let chime_frames = (cue_span_ms(end_chime()) / 1_000.0 * f64::from(RATE)) as usize;
    assert!(chime.len().abs_diff(chime_frames) <= 1);
}

#[test]
fn drift_changes_the_tail_but_not_the_swell() {
    let sound = sound_for_cue(AudioCue::Exhale, Some(8.0));
    let first = render(&sound, 10);
    let second = render(&sound, 11);
    let again = render(&sound, 10);
    assert_eq!(first, again, "the same seed renders the same wave");
    assert_ne!(first, second, "another play runs out differently");
}

#[test]
fn the_engine_mixes_voices_and_stops_after_they_ring_out() {
    let (sender, receiver) = mpsc::channel();
    let pending = Arc::new(AtomicUsize::new(0));
    let mut engine = Engine::new(receiver, Arc::clone(&pending), RATE);
    let mut rng = Rng::new(4);
    let bed = NoiseBed::new(RATE, &mut rng);

    for cue in [AudioCue::Inhale, AudioCue::Hold] {
        let voice = Voice::new(&sound_for_cue(cue, Some(4.0)), RATE, &bed, &mut rng);
        pending.fetch_add(1, Ordering::AcqRel);
        sender.send(AudioCommand::Play(Box::new(voice))).unwrap();
    }
    drop(sender);

    let samples: Vec<f32> = engine.by_ref().collect();
    assert!(samples.len().is_multiple_of(2));
    assert!(samples.iter().all(|sample| sample.abs() <= 1.0));
    assert!(samples.iter().any(|sample| sample.abs() > 0.01));
    assert_eq!(pending.load(Ordering::Acquire), 0);
    assert_eq!(engine.next(), None);
}

#[test]
fn the_engine_plays_silence_while_idle() {
    let (sender, receiver) = mpsc::channel::<AudioCommand>();
    let pending = Arc::new(AtomicUsize::new(0));
    let mut engine = Engine::new(receiver, pending, RATE);

    let samples: Vec<f32> = engine.by_ref().take(RATE as usize).collect();
    assert_eq!(samples.len(), RATE as usize);
    assert!(samples.iter().all(|sample| *sample == 0.0));
    drop(sender);
}

#[test]
fn a_fade_out_ends_playback_quickly_and_smoothly() {
    let (sender, receiver) = mpsc::channel();
    let pending = Arc::new(AtomicUsize::new(0));
    let mut engine = Engine::new(receiver, Arc::clone(&pending), RATE);
    let mut rng = Rng::new(5);
    let bed = NoiseBed::new(RATE, &mut rng);
    let voice = Voice::new(
        &sound_for_cue(AudioCue::Exhale, Some(8.0)),
        RATE,
        &bed,
        &mut rng,
    );
    pending.fetch_add(1, Ordering::AcqRel);
    sender.send(AudioCommand::Play(Box::new(voice))).unwrap();

    // Let the wave get going, then quit in the middle of it.
    let before: Vec<f32> = engine.by_ref().take(2 * RATE as usize * 2).collect();
    assert!(before.iter().any(|sample| sample.abs() > 0.01));
    sender.send(AudioCommand::FadeOut).unwrap();

    let after: Vec<f32> = engine.by_ref().collect();
    let fade_samples = (FADE_OUT_SECONDS * f64::from(RATE)) as usize * 2;
    assert!(after.len() <= fade_samples + 2 * 512 + 4);
    let last = &after[after.len().saturating_sub(8)..];
    assert!(last.iter().all(|sample| sample.abs() < 0.01));
    assert_eq!(pending.load(Ordering::Acquire), 0);
}

#[test]
fn a_player_without_a_device_stays_silent_and_never_blocks() {
    let mut player = CuePlayer::open_with(|_engine| None);
    assert!(!player.is_enabled());
    player.play_cue(AudioCue::Inhale, 4);
    player.play_end_chime();
    let started = std::time::Instant::now();
    player.drain(MAX_DRAIN);
    assert!(started.elapsed() < std::time::Duration::from_millis(100));

    let mut disabled = CuePlayer::disabled();
    disabled.play_cue(AudioCue::Exhale, 8);
    disabled.stop();
}

#[test]
fn a_player_whose_audio_thread_died_carries_on_in_silence() {
    // The device opens, then its audio thread drops the engine at once.
    let mut player = CuePlayer::open_with(|engine| {
        drop(engine);
        Some(Box::new(()))
    });
    assert!(player.is_enabled());
    player.play_cue(AudioCue::Inhale, 4);
    assert!(!player.is_enabled());
    player.play_end_chime();
    player.stop();
}
