use soundedithor_instruments::{Drum, DrumHit, DrumParam, DrumRack};

fn hit(drum: Drum) -> DrumHit {
    DrumHit {
        drum,
        params: drum.defaults(),
        velocity: 115,
    }
}

fn render(hit: DrumHit, rate: u32, frames: u32) -> Vec<[f32; 2]> {
    let mut rack = DrumRack::new(rate);
    rack.trigger(hit);
    (0..frames).map(|_| rack.tick()).collect()
}

#[test]
fn ten_pads_produce_distinct_bounded_one_shots_at_both_rates() {
    for rate in [44_100, 48_000] {
        let sounds = Drum::ALL.map(|drum| render(hit(drum), rate, rate));
        for (i, samples) in sounds.iter().enumerate() {
            let peak = samples
                .iter()
                .map(|frame| frame[0].abs())
                .fold(0.0_f32, f32::max);
            assert!(
                (0.035..0.45).contains(&peak),
                "{}: peak {peak}",
                Drum::ALL[i].name()
            );
            assert!(samples.iter().flatten().all(|value| value.is_finite()));
            assert!(
                samples[(rate - 1024) as usize..]
                    .iter()
                    .all(|frame| *frame == [0.0; 2])
            );
            for (j, other) in sounds[..i].iter().enumerate() {
                let [xy, xx, yy] =
                    samples
                        .iter()
                        .zip(other)
                        .fold([0.0; 3], |[xy, xx, yy], (a, b)| {
                            let (a, b) = (f64::from(a[0]), f64::from(b[0]));
                            [xy + a * b, xx + a * a, yy + b * b]
                        });
                let correlation = xy.abs() / (xx * yy).sqrt();
                assert!(
                    correlation < 0.96,
                    "{} / {}: {correlation}",
                    Drum::ALL[i].name(),
                    Drum::ALL[j].name()
                );
            }
        }
    }
}

#[test]
fn a_closed_hat_chokes_the_open_tail_and_zero_velocity_leaves_it_alone() {
    let mut rack = DrumRack::new(48_000);
    rack.trigger(hit(Drum::OpenHat));
    for _ in 0..4800 {
        rack.tick();
    }
    rack.trigger(DrumHit {
        velocity: 0,
        ..hit(Drum::ClosedHat)
    });
    assert!((0..240).any(|_| rack.tick()[0].abs() > 0.01));
    rack.trigger(hit(Drum::ClosedHat));
    for _ in 0..3800 {
        rack.tick();
    }
    assert!((0..240).all(|_| rack.tick() == [0.0; 2]));
}

#[test]
fn parameters_velocity_and_pan_change_the_render() {
    let base = hit(Drum::Snare);
    let baseline = render(base, 48_000, 12_000);
    for parameter in DrumParam::ALL {
        let mut changed = base;
        let (min, max, _) = parameter.limits();
        let value = parameter.value(&mut changed.params);
        *value = if *value == max { min } else { max };
        assert_ne!(
            render(changed, 48_000, 12_000),
            baseline,
            "{}",
            parameter.name()
        );
    }
    let quiet = render(
        DrumHit {
            velocity: 35,
            ..base
        },
        48_000,
        12_000,
    );
    assert!(
        quiet
            .iter()
            .zip(&baseline)
            .all(|(a, b)| (a[0] * 115.0 / 35.0 - b[0]).abs() < 1.0e-6)
    );
    let mut left = base;
    left.params.pan = -100.0;
    let panned = render(left, 48_000, 12_000);
    assert!(panned.iter().all(|frame| frame[1] == 0.0));
    assert!(panned.iter().any(|frame| frame[0].abs() > 0.035));
}

#[test]
fn voice_stealing_and_stop_remain_finite_under_repeated_hits() {
    let mut rack = DrumRack::new(48_000);
    for i in 0..128 {
        rack.trigger(hit(Drum::ALL[i % Drum::ALL.len()]));
        for _ in 0..43 {
            assert!(rack.tick().iter().all(|sample| sample.abs() < 8.0));
        }
    }
    rack.stop();
    for _ in 0..200 {
        rack.tick();
    }
    assert_eq!(rack.tick(), [0.0; 2]);
}
