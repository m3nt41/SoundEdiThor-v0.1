use soundedithor_instruments::Drum;
use soundedithor_sequencer::{Pattern, PatternId, PatternLength, PatternPlayback, StepClock};

#[test]
fn swing_delays_odd_steps_and_keeps_the_following_beat_aligned() {
    let mut pattern = Pattern::empty(PatternId(1));
    pattern.swing = 50;
    for (rate, odd_frame, even_frame) in [(44_100, 8269, 11025), (48_000, 9000, 12000)] {
        let mut clock = StepClock::default();
        let fired: Vec<_> = (0..=even_frame)
            .filter_map(|frame| {
                clock
                    .advance(frame * 120, rate * 60, &pattern)
                    .map(|step| (frame, step))
            })
            .collect();
        assert_eq!(fired, [(0, 0), (odd_frame, 1), (even_frame, 2)]);
    }
}

#[test]
fn length_and_live_swing_keep_the_clock_monotonic() {
    let mut pattern = Pattern::empty(PatternId(1));
    let recalculate = 48_000 * 60;
    let step = recalculate / 4;
    for length in PatternLength::ALL {
        pattern.length = length;
        let mut clock = StepClock::default();
        for global in 0..=length.steps() as u64 {
            assert_eq!(
                clock.advance(global * step, recalculate, &pattern),
                Some(global as usize % length.steps())
            );
        }
    }
    let mut clock = StepClock::default();
    assert_eq!(clock.advance(0, recalculate, &pattern), Some(0));
    assert_eq!(clock.advance(step, recalculate, &pattern), Some(1));
    pattern.swing = 75;
    assert_eq!(clock.advance(step + 120, recalculate, &pattern), None);
    assert_eq!(clock.advance(step * 2 - 120, recalculate, &pattern), None);
    assert_eq!(clock.advance(step * 2, recalculate, &pattern), Some(2));
    clock.seek(step * 7 + step / 8, recalculate, pattern.swing);
    assert_eq!(
        clock.advance(step * 7 + step / 8, recalculate, &pattern),
        None
    );
    assert_eq!(clock.advance(step * 8, recalculate, &pattern), Some(8));
}

#[test]
fn editable_velocities_mutes_and_solos_compile_to_hits() {
    let mut pattern = Pattern::empty(PatternId(5));
    let kick = pattern.lane_mut(Drum::Classic808);
    kick.set_velocity(0, 42);
    kick.toggle(0);
    kick.toggle(0);
    assert!(!kick.enabled(0));
    assert_eq!(kick.velocity(0), 42);
    kick.toggle(0);
    kick.toggle(63);
    let snare = pattern.lane_mut(Drum::Snare);
    snare.toggle(0);
    let mut playback = PatternPlayback {
        pattern,
        kit: Drum::ALL.map(Drum::defaults),
    };
    assert_eq!(
        playback
            .hits(0)
            .map(|hit| (hit.drum, hit.velocity))
            .collect::<Vec<_>>(),
        [(Drum::Classic808, 42), (Drum::Snare, 100)]
    );
    assert_eq!(playback.hits(63).count(), 0);
    playback.pattern.length = PatternLength::Steps64;
    assert_eq!(playback.hits(63).count(), 1);
    playback.pattern.lane_mut(Drum::Snare).solo = true;
    assert_eq!(playback.hits(0).next().unwrap().drum, Drum::Snare);
    playback.pattern.lane_mut(Drum::Snare).muted = true;
    assert_eq!(playback.hits(0).count(), 0);
}
