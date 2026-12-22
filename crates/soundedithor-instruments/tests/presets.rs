use soundedithor_instruments::{PresetValue, SynthEvent, SynthKind, SynthRack, factory_presets};

#[test]
fn all_factory_patches_produce_distinct_finite_audio() {
    for (kind, expected) in [
        (SynthKind::Bass, 6),
        (SynthKind::Astra, 8),
        (SynthKind::Graphite, 10),
    ] {
        let presets = factory_presets(Some(kind));
        assert_eq!(presets.len(), expected);
        let outputs: Vec<Vec<f32>> = presets
            .iter()
            .map(|preset| {
                let PresetValue::Synth { patch, .. } = preset.value else {
                    panic!("expected synth patch")
                };
                let mut rack = SynthRack::new(48_000);
                rack.event(SynthEvent::On {
                    kind,
                    patch,
                    note: if kind == SynthKind::Bass { 36 } else { 60 },
                });
                let mut stereo_difference = 0.0;
                let samples: Vec<_> = (0..19_200)
                    .map(|_| {
                        let [left, right] = rack.tick();
                        assert!(left.is_finite() && right.is_finite());
                        assert!(left.abs() < 0.5 && right.abs() < 0.5);
                        stereo_difference += (left - right).abs();
                        left
                    })
                    .collect();
                let peak = samples
                    .iter()
                    .fold(0.0_f32, |peak, value| peak.max(value.abs()));
                assert!(peak > 0.004, "{}: peak {peak}", preset.name);
                if kind == SynthKind::Graphite {
                    assert!(stereo_difference > 3.0, "{}", preset.name);
                }
                samples
            })
            .collect();
        for (index, samples) in outputs.iter().enumerate() {
            for (other_index, other) in outputs[..index].iter().enumerate() {
                let [xy, xx, yy] =
                    samples
                        .iter()
                        .zip(other)
                        .fold([0.0_f64; 3], |[xy, xx, yy], (&x, &y)| {
                            let (x, y) = (f64::from(x), f64::from(y));
                            [xy + x * y, xx + x * x, yy + y * y]
                        });
                assert!(
                    xy.abs() / (xx * yy).sqrt() < 0.995,
                    "{} / {}",
                    presets[index].name,
                    presets[other_index].name
                );
            }
        }
    }
}

#[test]
fn kits_change_tuning_and_decay_within_the_shared_parameter_ranges() {
    let kits = factory_presets(None);
    assert_eq!(kits.len(), 6);
    for (index, preset) in kits.iter().enumerate() {
        let PresetValue::Kit(kit) = &preset.value else {
            panic!("expected kit")
        };
        for pad in kit.iter() {
            assert!((-12.0..=12.0).contains(&pad.pitch));
            assert!((25.0..=2000.0).contains(&pad.decay));
        }
        assert!(kits[..index].iter().all(|previous| {
            let PresetValue::Kit(other) = &previous.value else {
                return false;
            };
            kit[0].pitch != other[0].pitch || kit[0].decay != other[0].decay
        }));
    }
}
