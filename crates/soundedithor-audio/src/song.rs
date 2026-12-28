use std::sync::Arc;

use soundedithor_instruments::{DrumRack, SynthEvent, SynthRack};
use soundedithor_sequencer::{
    LoopRegion, NoteGate, PPQ, PianoClock, PianoPlayback, SUPPORTED_TRACKS, SongPattern,
    SongPlayback, SongTrack, StepClock,
};

pub(super) fn native_ticks(tick: u32, beat: u64) -> u64 {
    (u64::from(tick) * beat).div_ceil(u64::from(PPQ))
}

pub(super) fn play_piano(
    rack: &mut SynthRack,
    clock: &mut PianoClock,
    playback: &PianoPlayback,
    tick: u64,
    beat: u64,
) {
    let kind = playback.kind;
    clock.advance(tick, beat, playback, |gate| {
        rack.event(match gate {
            NoteGate::On { pitch, velocity } => SynthEvent::OnVelocity {
                kind,
                patch: playback.patch,
                note: pitch,
                velocity,
            },
            NoteGate::Off(note) => SynthEvent::Off { kind, note },
            NoteGate::ReleaseAll => SynthEvent::ReleaseAll,
        });
    });
}

pub(super) struct SongEngine {
    song: Option<Arc<SongPlayback>>,
    voices: Box<[TrackVoices]>,
    audible: usize,
}

impl SongEngine {
    pub fn new(rate: u32) -> Self {
        let voices = (0..SUPPORTED_TRACKS)
            .map(|_| TrackVoices::new(rate))
            .collect();
        Self {
            song: None,
            voices,
            audible: 0,
        }
    }

    pub fn replace(&mut self, song: Arc<SongPlayback>) -> Option<Arc<SongPlayback>> {
        self.reset();
        self.song.replace(song)
    }

    pub fn region(&self) -> LoopRegion {
        self.song
            .as_ref()
            .map_or_else(LoopRegion::default, |song| song.region)
    }

    pub fn end(&self) -> u32 {
        self.song.as_ref().map_or(0, |song| song.end)
    }

    pub fn reset(&mut self) {
        for track in &mut self.voices {
            track.active_clip = None;
            track.next_boundary = 0;
            if track.drums.is_active() {
                track.drums.stop();
            }
            if track.synth.is_active() {
                track.synth.event(SynthEvent::ReleaseAll);
            }
        }
    }

    pub fn advance(&mut self, tick: u64, beat: u64, step: u64) {
        if let Some(song) = &self.song {
            for (index, (track, rack)) in song.tracks.iter().zip(&mut self.voices).enumerate() {
                if !track.clips.is_empty() {
                    rack.advance(tick, beat, step, track, &song.patterns);
                    if rack.is_active() {
                        self.audible |= 1 << index;
                    }
                }
            }
        }
    }

    pub fn tick(&mut self) -> [f32; 2] {
        let mut stereo = [0.0; 2];
        let mut active = self.audible;
        while active != 0 {
            let index = active.trailing_zeros() as usize;
            active &= active - 1;
            let rack = &mut self.voices[index];
            let drums = rack.drums.tick();
            let synth = rack.synth.tick();
            for channel in 0..2 {
                stereo[channel] += drums[channel] + synth[channel];
            }
            if !rack.is_active() {
                self.audible &= !(1 << index);
            }
        }
        stereo
    }
}

struct TrackVoices {
    drums: DrumRack,
    synth: SynthRack,
    steps: StepClock,
    piano: PianoClock,
    active_clip: Option<usize>,
    next_boundary: u64,
    clip_start: u64,
}

impl TrackVoices {
    fn new(rate: u32) -> Self {
        Self {
            drums: DrumRack::new(rate),
            synth: SynthRack::new(rate),
            steps: StepClock::default(),
            piano: PianoClock::default(),
            active_clip: None,
            next_boundary: 0,
            clip_start: 0,
        }
    }

    fn is_active(&self) -> bool {
        self.drums.is_active() || self.synth.is_active()
    }

    fn advance(
        &mut self,
        tick: u64,
        beat: u64,
        step: u64,
        track: &SongTrack,
        patterns: &[SongPattern],
    ) {
        if tick >= self.next_boundary {
            let index = track
                .clips
                .partition_point(|clip| native_ticks(clip.end, beat) <= tick);
            let candidate = track.clips.get(index);
            self.clip_start = candidate.map_or(u64::MAX, |clip| native_ticks(clip.start, beat));
            let active = (tick >= self.clip_start).then_some(index);
            if self.active_clip != active {
                self.synth.event(SynthEvent::ReleaseAll);
                self.piano.reset();
                self.steps.reset();
                if let Some(clip) = candidate.filter(|_| active.is_some())
                    && let SongPattern::Drums(playback) = &patterns[clip.pattern]
                    && tick - self.clip_start >= step
                {
                    let local = tick - self.clip_start;
                    self.steps
                        .seek(local.saturating_sub(step - 1), beat, playback.pattern.swing);
                }
                self.active_clip = active;
            }
            self.next_boundary = if let Some(clip) = candidate.filter(|_| active.is_some()) {
                native_ticks(clip.end, beat)
            } else {
                self.clip_start
            };
        }
        if let Some(index) = self.active_clip {
            let local = tick - self.clip_start;
            match &patterns[track.clips[index].pattern] {
                SongPattern::Drums(playback) => {
                    if let Some(step) = self.steps.advance(local, beat, &playback.pattern) {
                        for hit in playback.hits(step) {
                            self.drums.trigger(hit);
                        }
                    }
                }
                SongPattern::Piano(playback) => {
                    play_piano(&mut self.synth, &mut self.piano, playback, local, beat);
                }
            }
        }
    }
}
