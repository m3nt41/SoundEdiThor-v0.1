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
        presets: presets::Presets::default(),
        synth: synth::SynthPanel::new(&presets::Presets::default()),
        piano: piano::PianoRoll::default(),
        show_piano: true,
    }
}

#[test]
fn choosing_sounds_keeps_the_active_editor_and_opening_a_clip_changes_it() {
    use soundedithor_sequencer::PatternId;

    let mut workspace = workspace();
    workspace.set_editor(EditorTab::PianoRoll);
    workspace.select_sound(None);
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    workspace.select_sound(Some(SynthKind::Bass));
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    assert_eq!(workspace.piano.instrument(), SynthKind::Bass);

    workspace.open_clip(Instrument::Drums, ClipSource::Drums(PatternId(1)));
    assert_eq!(workspace.editor_tab, EditorTab::Sequencer);
    assert_eq!(workspace.instrument, None);
    workspace.select_sound(Some(SynthKind::Graphite));
    assert_eq!(workspace.editor_tab, EditorTab::Sequencer);
    workspace.open_clip(
        Instrument::Synth(SynthKind::Astra),
        ClipSource::Piano(PatternId(1)),
    );
    assert_eq!(workspace.editor_tab, EditorTab::PianoRoll);
    assert_eq!(workspace.piano.instrument(), SynthKind::Astra);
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
