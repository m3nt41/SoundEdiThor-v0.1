use super::*;
use egui::{Context, Event, Id, PointerButton, RawInput, pos2};

fn frame(ctx: &Context, workspace: &mut Workspace, modifiers: Modifiers, mut events: Vec<Event>) {
    events.insert(0, Event::ModifiersChanged(modifiers));
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), vec2(1366.0, 768.0))),
        focused: true,
        events,
        ..Default::default()
    };
    ctx.run_ui(input, |ui| workspace.show(ui))
        .textures_delta
        .clear();
}

fn key(ctx: &Context, workspace: &mut Workspace, key: Key, modifiers: Modifiers) {
    for pressed in [true, false] {
        frame(
            ctx,
            workspace,
            modifiers,
            vec![Event::Key {
                key,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers,
            }],
        );
    }
}

fn workspace() -> Workspace {
    Workspace {
        layout: LayoutPreferences::default(),
        version: "0.1.0",
        transport: None,
        drums: drums::DrumPanel::default(),
        sequencer: sequencer::SequencerPanel::default(),
        arrangement: arrangement::ArrangementPanel::default(),
        mixer: mixer::MixerPanel::default(),
        lower_panel: LowerPanel::Editor,
        editor_tab: EditorTab::Sequencer,
        show_pads: false,
        instrument: None,
        inspector_track: None,
        editor_clips: [None; 2],
        presets: presets::Presets::default(),
        synth: synth::SynthPanel::new(&presets::Presets::default()),
        piano: piano::PianoRoll::default(),
        show_piano: true,
    }
}

#[test]
fn choosing_sounds_keeps_the_active_editor_and_opening_a_clip_changes_it() {
    use soundedithor_sequencer::{ClipSource, PatternId, TICKS_PER_BAR};

    let mut workspace = workspace();
    workspace.set_editor(EditorTab::PianoRoll);
    workspace.select_sound(None);
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    workspace.select_sound(Some(SynthKind::Bass));
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    assert_eq!(workspace.piano.instrument(), SynthKind::Bass);

    let drum = workspace
        .arrangement
        .model
        .add_track(Instrument::Drums, "Drums".into(), 0)
        .unwrap();
    let rhythm = workspace
        .arrangement
        .model
        .insert(drum, ClipSource::Drums(PatternId(1)), 0, TICKS_PER_BAR)
        .unwrap();
    workspace.open_clip(rhythm);
    assert_eq!(workspace.editor_tab, EditorTab::Sequencer);
    assert_eq!(workspace.inspector_track, Some(drum));
    workspace.select_sound(Some(SynthKind::Graphite));
    assert_eq!(workspace.editor_tab, EditorTab::Sequencer);
    let keys = workspace
        .arrangement
        .model
        .add_track(Instrument::Synth(SynthKind::Astra), "Keys".into(), 0)
        .unwrap();
    let melody = workspace
        .arrangement
        .model
        .insert(keys, ClipSource::Piano(PatternId(1)), 0, TICKS_PER_BAR)
        .unwrap();
    workspace.open_clip(melody);
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    assert_eq!(workspace.piano.instrument(), SynthKind::Astra);
    workspace.select_sound(Some(SynthKind::Graphite));
    assert_eq!(workspace.editor_track(), Some(keys));
    assert_eq!(workspace.piano.instrument(), SynthKind::Astra);
    assert_eq!(workspace.inspector_track, None);
    workspace.set_editor(EditorTab::Sequencer);
    assert_eq!(workspace.editor_track(), Some(drum));
    workspace.select_sound(Some(SynthKind::Bass));
    workspace.set_editor(EditorTab::PianoRoll);
    assert_eq!(workspace.editor_track(), Some(keys));
    assert_eq!(workspace.piano.instrument(), SynthKind::Astra);
}

#[test]
fn creating_clips_from_tracks_keeps_timbres_and_patterns_independent() {
    use arrangement::Action;
    use soundedithor_instruments::SynthParam;
    use soundedithor_sequencer::{SongPattern, TICKS_PER_BAR, TrackSound};

    let mut workspace = workspace();
    let kind = SynthKind::Astra;
    let instrument = Instrument::Synth(kind);
    let first = workspace
        .arrangement
        .model
        .add_track(instrument, "Keys".into(), 1)
        .unwrap();
    let second = workspace
        .arrangement
        .model
        .add_track(instrument, "Lead".into(), 3)
        .unwrap();
    workspace.arrangement_action(Action::NewClip(first, 0));
    let first_clip = workspace.editor_clips[EditorTab::PianoRoll as usize].unwrap();
    let original_sound = workspace.patch_for(Some(first), kind);
    let mut new_sound = original_sound;
    new_sound.set(SynthParam::Cutoff, 320.0);
    workspace.set_patch_for(Some(first), kind, new_sound);

    workspace.arrangement_action(Action::NewClip(second, 0));
    let second_clip = workspace.editor_clips[EditorTab::PianoRoll as usize].unwrap();
    assert_eq!(workspace.editor_track(), Some(second));
    assert_eq!(workspace.patch_for(Some(second), kind), original_sound);
    let (_, first_data) = workspace.arrangement.model.clip(first_clip).unwrap();
    let (_, second_data) = workspace.arrangement.model.clip(second_clip).unwrap();
    assert_ne!(first_data.source, second_data.source);
    let linked = workspace
        .arrangement
        .model
        .duplicate(first_clip, 4 * TICKS_PER_BAR)
        .unwrap();
    workspace.arrangement_action(Action::MakeUnique(linked));
    let (_, copied) = workspace.arrangement.model.clip(linked).unwrap();
    assert_eq!(copied.start, 4 * TICKS_PER_BAR);
    assert_eq!(copied.duration, first_data.duration);
    assert_ne!(copied.source, first_data.source);
    assert_eq!(
        workspace.arrangement.model.clip(first_clip).unwrap().1,
        first_data
    );

    workspace.select_sound(Some(SynthKind::Graphite));
    assert_eq!(workspace.piano.instrument(), kind);
    let defaults = workspace.drums.kit();
    let patches = SynthKind::ALL.map(|kind| workspace.synth.patch(kind));
    let score = workspace.arrangement.playback(
        workspace.sequencer.patterns(),
        &workspace.piano,
        defaults,
        patches,
    );
    let SongPattern::Piano(keys) = &score.patterns[score.tracks[0].clips[0].pattern] else {
        panic!("expected keys");
    };
    let SongPattern::Piano(lead) = &score.patterns[score.tracks[1].clips[0].pattern] else {
        panic!("expected lead");
    };
    assert_eq!(keys.patch, new_sound);
    assert_eq!(lead.patch, original_sound);
    assert_eq!(
        workspace.arrangement.model.track(second).unwrap().sound,
        Some(TrackSound::Synth(original_sound))
    );
}

#[test]
fn splitting_a_rhythm_preserves_its_other_clip_and_keeps_one_sound_per_new_track() {
    use arrangement::Action;
    use soundedithor_sequencer::{ClipSource, PatternId, TICKS_PER_BAR};

    let mut workspace = workspace();
    let group = workspace
        .arrangement
        .model
        .add_track(Instrument::Drums, "Kit".into(), 0)
        .unwrap();
    workspace.inspect_track(group);
    let source = ClipSource::Drums(PatternId(1));
    let to_split = workspace
        .arrangement
        .model
        .insert(group, source, 0, TICKS_PER_BAR)
        .unwrap();
    let linked = workspace
        .arrangement
        .model
        .duplicate(to_split, TICKS_PER_BAR)
        .unwrap();
    let original = workspace.sequencer.pattern(PatternId(1)).unwrap().clone();
    workspace.arrangement_action(Action::SplitPads(to_split));
    assert!(workspace.arrangement.model.clip(to_split).is_none());
    assert_eq!(
        workspace.arrangement.model.clip(linked).unwrap().1.source,
        source
    );
    assert_eq!(workspace.sequencer.pattern(PatternId(1)), Some(&original));
    let parts: Vec<_> = original.split_pads().collect();
    for (track, (drum, pattern)) in workspace.arrangement.model.tracks()[1..].iter().zip(&parts) {
        let [clip] = track.clips() else {
            panic!("one clip per pad");
        };
        let ClipSource::Drums(id) = clip.source else {
            panic!("rhythmic source");
        };
        assert_eq!(track.title, drum.name());
        assert_eq!((clip.start, clip.duration), (0, TICKS_PER_BAR));
        assert_eq!(
            track.sound,
            workspace.arrangement.model.track(group).unwrap().sound
        );
        let mut actual = workspace.sequencer.pattern(id).unwrap().clone();
        actual.id = pattern.id;
        assert_eq!(&actual, pattern);
    }
    assert_eq!(workspace.arrangement.model.tracks().len(), parts.len() + 1);
}

#[test]
fn mixer_shortcut_preserves_the_editor_tab_and_leaves_the_arrangement_visible() {
    let ctx = Context::default();
    let mut workspace = workspace();
    workspace.set_editor(EditorTab::PianoRoll);
    frame(&ctx, &mut workspace, Modifiers::NONE, vec![]);
    key(&ctx, &mut workspace, Key::Num4, Modifiers::CTRL);
    assert!(workspace.mixer_shown());
    assert!(!workspace.dock_shown(Dock::Editor));
    let bounds = Rect::from_min_size(pos2(0.0, 0.0), vec2(840.0, 560.0));
    let rects = WorkspaceRects::fit(bounds, &workspace.layout, true);
    let mixer = rects.editor.unwrap();
    assert_eq!(mixer.body.x_range(), bounds.x_range());
    assert_eq!(rects.browser.unwrap().body.bottom(), mixer.divider.top());
    assert_eq!(rects.arrangement.bottom(), mixer.divider.top());
    key(&ctx, &mut workspace, Key::Num2, Modifiers::CTRL);
    assert!(workspace.dock_shown(Dock::Editor));
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
}

#[test]
fn workspace_shortcuts_preserve_collapsed_docks_through_editor_focus() {
    let ctx = Context::default();
    let mut workspace = workspace();
    frame(&ctx, &mut workspace, Modifiers::NONE, vec![]);
    key(&ctx, &mut workspace, Key::Num3, Modifiers::CTRL);
    assert!(!workspace.layout.inspector_visible);
    key(&ctx, &mut workspace, Key::E, FOCUS_EDITOR.modifiers);
    assert!(workspace.layout.editor_focused);
    key(&ctx, &mut workspace, Key::E, FOCUS_EDITOR.modifiers);
    assert!(!workspace.layout.editor_focused);
    assert!(!workspace.layout.inspector_visible);
}

#[test]
fn divider_resizes_with_pointer_and_focused_arrow_keys() {
    let ctx = Context::default();
    let mut workspace = workspace();
    let id = Id::unique(text::RESIZE_BROWSER);
    frame(&ctx, &mut workspace, Modifiers::NONE, vec![]);
    let start = ctx.read_response(id).unwrap().rect.center();
    let end = start + vec2(32.0, 0.0);
    let pointer = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    frame(
        &ctx,
        &mut workspace,
        Modifiers::NONE,
        vec![Event::PointerMoved(start), pointer(start, true)],
    );
    frame(
        &ctx,
        &mut workspace,
        Modifiers::NONE,
        vec![Event::PointerMoved(end)],
    );
    frame(
        &ctx,
        &mut workspace,
        Modifiers::NONE,
        vec![pointer(end, false)],
    );
    assert_eq!(
        workspace.layout.browser_width,
        LayoutPreferences::default().browser_width + 32.0
    );

    for _ in 0..12 {
        if ctx.memory(|memory| memory.has_focus(id)) {
            break;
        }
        key(&ctx, &mut workspace, Key::Tab, Modifiers::NONE);
    }
    assert!(ctx.memory(|memory| memory.has_focus(id)));
    key(&ctx, &mut workspace, Key::ArrowRight, Modifiers::NONE);
    key(&ctx, &mut workspace, Key::ArrowLeft, Modifiers::SHIFT);
    assert_eq!(
        workspace.layout.browser_width,
        LayoutPreferences::default().browser_width + 39.0
    );
}
