//! Scripted tests of the player's key bindings through the real game
//! (ticket 0217, `docs/design/controls.md` *Rebinding keys*): rebinding
//! takes effect at once, `Esc` always cancels, and custom keys persist per
//! layout across restarts.

use trpg_ui::harness::Harness;
use trpg_ui::input::{Action, Chord, Layout, LayoutBindings};
use trpg_ui::input::{LEFT_HANDED, RIGHT_HANDED};
use trpg_ui::screen::KEYBINDINGS_KEY;
use trpg_ui::{MemoryStorage, Storage};

fn chord(s: &str) -> Chord {
    Chord::parse(s).unwrap_or_else(|e| panic!("{e}"))
}

/// `layout`'s current bindings with `edit` applied.
fn edited(h: &Harness, layout: Layout, edit: impl FnOnce(&mut LayoutBindings)) -> LayoutBindings {
    let mut b = h.game().ctx().layout_bindings(layout);
    edit(&mut b);
    b
}

/// Rebinds `layout` as the Key bindings screen would.
fn rebind(h: &mut Harness, layout: Layout, edit: impl FnOnce(&mut LayoutBindings)) {
    let b = edited(h, layout, edit);
    if let Err(e) = h.ctx_mut().set_layout_bindings(layout, b) {
        panic!("saving key bindings: {e}");
    }
}

#[test]
fn the_layout_picker_has_escape_as_cancel() {
    let mut h = Harness::new();
    h.keys("z");
    assert_eq!(h.top_screen(), "layout_picker");
    assert_eq!(
        h.game().ctx().keymap.action(chord("Escape")),
        Some(Action::Cancel)
    );
}

#[test]
fn a_left_handed_edit_leaves_right_handed_alone() {
    let mut h = Harness::with_layout(RIGHT_HANDED);
    rebind(&mut h, LEFT_HANDED, |b| {
        assert_eq!(b.bind(Action::Confirm, 0, chord("h")), Ok(None));
    });
    h.keys("f");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
    h.keys("d");
    h.ctx_mut().choose_layout(LEFT_HANDED).ok();
    h.keys("j");
    assert_eq!(h.screens(), ["title"]);
    h.keys("h");
    assert_eq!(h.screens(), ["title", "game_flow", "mode_select"]);
}

#[test]
fn corrupt_old_or_clashing_saved_keys_start_repaired() {
    let clash = "PlayerKeys(version: 1, layouts: {\"RightHanded\": {\"Info\": [Some(\"f\")]}})";
    for saved in [
        "not ron at all",
        "PlayerKeys(version: 0, layouts: {})",
        clash,
    ] {
        let mut storage = MemoryStorage::new();
        storage.write("layout", "RightHanded").ok();
        storage.write(KEYBINDINGS_KEY, saved).ok();
        let mut h = Harness::with_storage(Box::new(storage));
        // The defaults: `f` still confirms.
        h.keys("f");
        assert_eq!(
            h.screens(),
            ["title", "game_flow", "mode_select"],
            "{saved}"
        );
        assert_eq!(
            h.game().ctx().layout_bindings(RIGHT_HANDED),
            LayoutBindings::defaults(&h.game().ctx().game.content.keymap, RIGHT_HANDED),
            "{saved}"
        );
    }
}
