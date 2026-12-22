use soundedithor_instruments::{SynthKind, SynthPatch};

pub const PPQ: u32 = 960;
pub const PIANO_TICKS: u32 = 16 * PPQ;
pub const MAX_NOTES: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct NoteId(pub u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PianoNote {
    pub id: NoteId,
    pub pitch: u8,
    pub start: u32,
    pub duration: u32,
    pub velocity: u8,
}

impl PianoNote {
    pub fn end(self) -> u32 {
        self.start + self.duration
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PianoPattern {
    notes: Vec<PianoNote>,
    next_id: u64,
}

impl PianoPattern {
    pub fn notes(&self) -> &[PianoNote] {
        &self.notes
    }

    pub fn insert(&mut self, pitch: u8, start: u32, duration: u32, velocity: u8) -> Option<NoteId> {
        if self.notes.len() >= MAX_NOTES {
            return None;
        }
        let id = NoteId(self.next_id);
        self.next_id += 1;
        self.notes.push(bounded(PianoNote {
            id,
            pitch,
            start,
            duration,
            velocity,
        }));
        Some(id)
    }

    pub fn replace(&mut self, note: PianoNote) {
        if let Some(current) = self.notes.iter_mut().find(|current| current.id == note.id) {
            *current = bounded(note);
        }
    }

    pub fn remove(&mut self, id: NoteId) {
        self.notes.retain(|note| note.id != id);
    }

    pub fn compile(&self, kind: SynthKind, patch: SynthPatch) -> PianoPlayback {
        let mut result = PianoPlayback {
            kind,
            patch,
            count: self.notes.len() * 2,
            events: [GateEvent::default(); MAX_NOTES * 2],
        };
        for (index, note) in self.notes.iter().enumerate() {
            result.events[index * 2] = GateEvent {
                tick: note.start,
                end: note.end(),
                pitch: note.pitch,
                velocity: note.velocity,
            };
            result.events[index * 2 + 1] = GateEvent {
                tick: note.end(),
                end: note.end(),
                pitch: note.pitch,
                velocity: 0,
            };
        }
        result.events[..result.count].sort_by_key(|event| (event.tick, event.velocity != 0));
        result
    }
}

fn bounded(mut note: PianoNote) -> PianoNote {
    note.pitch = note.pitch.min(127);
    note.start = note.start.min(PIANO_TICKS - 1);
    note.duration = note.duration.clamp(1, PIANO_TICKS - note.start);
    note.velocity = note.velocity.clamp(1, 127);
    note
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GateEvent {
    tick: u32,
    end: u32,
    pitch: u8,
    velocity: u8,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PianoPlayback {
    pub kind: SynthKind,
    pub patch: SynthPatch,
    count: usize,
    events: [GateEvent; MAX_NOTES * 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoteGate {
    On { pitch: u8, velocity: u8 },
    Off(u8),
    ReleaseAll,
}

pub struct PianoClock {
    phrase: Option<u64>,
    next: u64,
    position: usize,
    held: [u16; 128],
}

impl Default for PianoClock {
    fn default() -> Self {
        Self {
            phrase: None,
            next: 0,
            position: 0,
            held: [0; 128],
        }
    }
}

impl PianoClock {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// Deliver the gates whose musical positions have been reached by this sample.
    pub fn advance(
        &mut self,
        tick: u64,
        beat: u64,
        playback: &PianoPlayback,
        mut emit: impl FnMut(NoteGate),
    ) {
        if playback.count == 0 {
            return;
        }
        if self
            .phrase
            .is_some_and(|start| tick >= start && tick < self.next)
        {
            return;
        }
        let beat = beat.max(1);
        let period = beat * u64::from(PIANO_TICKS / PPQ);
        let start = tick / period * period;
        let local = tick - start;
        let cursor = local * u64::from(PPQ) / beat;
        let events = &playback.events[..playback.count];
        if self.phrase != Some(start) {
            if self.phrase.is_some() {
                emit(NoteGate::ReleaseAll);
            }
            self.held.fill(0);
            self.phrase = Some(start);
            self.position = events.partition_point(|event| u64::from(event.tick) <= cursor);
            for event in &events[..self.position] {
                if event.velocity != 0 && u64::from(event.end) > cursor {
                    self.gate(*event, &mut emit);
                }
            }
        }
        while let Some(&event) = events.get(self.position) {
            if u64::from(event.tick) > cursor {
                break;
            }
            self.gate(event, &mut emit);
            self.position += 1;
        }
        self.next = start
            + events.get(self.position).map_or(period, |event| {
                (u64::from(event.tick) * beat).div_ceil(u64::from(PPQ))
            });
    }

    fn gate(&mut self, event: GateEvent, emit: &mut impl FnMut(NoteGate)) {
        let held = &mut self.held[usize::from(event.pitch)];
        if event.velocity != 0 {
            *held += 1;
            emit(NoteGate::On {
                pitch: event.pitch,
                velocity: event.velocity,
            });
        } else if *held > 0 {
            *held -= 1;
            if *held == 0 {
                emit(NoteGate::Off(event.pitch));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn edits_bound_values_and_keep_ids_distinct() {
        let mut pattern = PianoPattern::default();
        let first = pattern.insert(255, PIANO_TICKS, 0, 0).unwrap();
        assert_eq!(
            pattern.notes()[0],
            PianoNote {
                id: first,
                pitch: 127,
                start: PIANO_TICKS - 1,
                duration: 1,
                velocity: 1,
            }
        );
        pattern.replace(PianoNote {
            id: first,
            pitch: 42,
            start: 23,
            duration: 46,
            velocity: 85,
        });
        assert_eq!(pattern.notes()[0].id, first);
        assert_eq!(pattern.notes()[0].end(), 69);
        pattern.remove(first);
        for _ in 0..MAX_NOTES {
            assert_ne!(pattern.insert(60, 0, 40, 85), Some(first));
        }
        assert_eq!(pattern.notes().len(), MAX_NOTES);
        assert!(pattern.insert(60, 0, 40, 85).is_none());
    }

    #[test]
    fn schedules_at_fractional_sample_boundaries_and_repeats() {
        let beat = 44_100 * 60;
        let bpm = 137;
        let mut pattern = PianoPattern::default();
        pattern.insert(60, 241, 199, 71);
        let song = pattern.compile(SynthKind::Astra, SynthPatch::default());
        let mut clock = PianoClock::default();
        let mut gates = |frame| {
            let mut result = Vec::new();
            clock.advance(frame * bpm, beat, &song, |gate| result.push(gate));
            result
        };
        let on_frame = (241 * beat).div_ceil(u64::from(PPQ) * bpm);
        let off_frame = (440 * beat).div_ceil(u64::from(PPQ) * bpm);
        assert!(gates(0).is_empty());
        assert!(gates(on_frame - 1).is_empty());
        assert_eq!(
            gates(on_frame),
            [NoteGate::On {
                pitch: 60,
                velocity: 71
            }]
        );
        assert!(gates(off_frame - 1).is_empty());
        assert_eq!(gates(off_frame), [NoteGate::Off(60)]);
        let second_on = ((16 * u64::from(PPQ) + 241) * beat).div_ceil(u64::from(PPQ) * bpm);
        assert_eq!(
            gates(second_on),
            [
                NoteGate::ReleaseAll,
                NoteGate::On {
                    pitch: 60,
                    velocity: 71
                }
            ]
        );
    }

    #[test]
    fn overlapping_pitches_and_seek_to_a_note_end_keep_the_remaining_gate() {
        let mut pattern = PianoPattern::default();
        pattern.insert(60, 0, 100, 80);
        pattern.insert(60, 50, 100, 100);
        let song = pattern.compile(SynthKind::Bass, SynthPatch::default());
        let mut clock = PianoClock::default();
        let mut result = Vec::new();
        for tick in [0, 50, 100, 149, 150] {
            clock.advance(tick, u64::from(PPQ), &song, |gate| {
                result.push((tick, gate))
            });
        }
        assert_eq!(
            result,
            [
                (
                    0,
                    NoteGate::On {
                        pitch: 60,
                        velocity: 80
                    }
                ),
                (
                    50,
                    NoteGate::On {
                        pitch: 60,
                        velocity: 100
                    }
                ),
                (150, NoteGate::Off(60)),
            ]
        );
        clock.reset();
        result.clear();
        for tick in [100, 149, 150] {
            clock.advance(tick, u64::from(PPQ), &song, |gate| {
                result.push((tick, gate))
            });
        }
        assert_eq!(
            result,
            [
                (
                    100,
                    NoteGate::On {
                        pitch: 60,
                        velocity: 100
                    }
                ),
                (150, NoteGate::Off(60)),
            ]
        );
    }
}
