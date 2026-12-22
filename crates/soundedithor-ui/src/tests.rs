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

#[test]
fn workspace_shortcuts_preserve_collapsed_docks_through_editor_focus() {
    let ctx = Context::default();
    let mut workspace = Workspace {
        layout: LayoutPreferences::default(),
        version: "0.1.0",
        transport: None,
        drums: drums::DrumPanel::default(),
        sequencer: sequencer::SequencerPanel::default(),
        show_pads: false,
        instrument: None,
        presets: presets::Presets::default(),
        synth: synth::SynthPanel::new(&presets::Presets::default()),
        piano: piano::PianoRoll::default(),
        show_piano: true,
    };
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
    let mut workspace = Workspace {
        layout: LayoutPreferences::default(),
        version: "0.1.0",
        transport: None,
        drums: drums::DrumPanel::default(),
        sequencer: sequencer::SequencerPanel::default(),
        show_pads: false,
        instrument: None,
        presets: presets::Presets::default(),
        synth: synth::SynthPanel::new(&presets::Presets::default()),
        piano: piano::PianoRoll::default(),
        show_piano: true,
    };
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
