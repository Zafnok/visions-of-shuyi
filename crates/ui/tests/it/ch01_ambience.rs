//! Chapter 1's sound beds (ticket 1335; Nick's picks, 1324, `audio.md`,
//! *Chapter 1's beds*): the battle and each of the scenes' places plays
//! the bed picked for it, through the headless harness, whose speaker
//! holds the sounds playing. The real content (ADR-0118): they skip
//! without it.

use trpg_content::bundle::skip_without_the_game;
use trpg_core::LeadGender;
use trpg_ui::Ctx;
use trpg_ui::ShuyiCtx;
use trpg_ui::harness::Harness;
use trpg_ui::input::RIGHT_HANDED;

/// The beds playing now (a fading one included).
fn beds(h: &Harness) -> Vec<String> {
    let beds = h.sounds_playing().into_iter().map(|s| s.cue.clone());
    beds.filter(|cue| cue.starts_with("bed_")).collect()
}

/// The bed the game's one bed player holds.
fn bed(h: &Harness) -> Option<String> {
    h.game().ctx().game.ambience.cue().map(str::to_owned)
}

/// The game opened on `scene`, as `--scene` does.
fn preview(scene: &str) -> Harness {
    let ctx = Ctx::embedded()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_layout(RIGHT_HANDED);
    let game = trpg_ui::game::start_on_scene(ctx, scene, LeadGender::Male)
        .unwrap_or_else(|e| panic!("{e}"));
    Harness::from_game(game)
}

/// Acceptance: Chapter 1's battle begins with its bed (the meadow, the
/// river and the leaves), and it is the only one playing.
#[test]
fn chapter_1s_battle_begins_its_bed() {
    if skip_without_the_game() {
        return;
    }
    let ctx = Ctx::embedded()
        .unwrap_or_else(|e| panic!("{e}"))
        .with_layout(RIGHT_HANDED);
    let game = trpg_ui::game::start_on_battle(ctx, "ch01").unwrap_or_else(|e| panic!("{e}"));
    let mut h = Harness::from_game(game);
    h.wait(1.0);
    assert_eq!(bed(&h).as_deref(), Some("bed_meadow_river"));
    assert_eq!(beds(&h), ["bed_meadow_river"]);
    let content = &h.game().ctx().game.content;
    assert_eq!(content.ambience.battles["ch01"], "meadow");
}

/// Acceptance: each of Chapter 1's scenes plays the bed picked for its
/// place once its place shows: the yard and the hall by their maps, the
/// two scenes over the battle's map by their own `@ambience`, not the
/// battle's bed.
#[test]
fn chapter_1s_scenes_play_the_beds_picked_for_their_places() {
    if skip_without_the_game() {
        return;
    }
    for (scene, picked) in [
        ("ch01_intro", "bed_dawn_fire"),
        ("ch01_prebattle", "bed_river_leaves"),
        ("ch01_victory", "bed_crows_river"),
        ("ch01_tbc", "bed_hall_night"),
    ] {
        let mut h = preview(scene);
        // The intro's place shows after its opening captions.
        for _ in 0..8 {
            h.wait(1.0);
            if bed(&h).is_some() {
                break;
            }
            h.keys("f");
        }
        assert_eq!(bed(&h).as_deref(), Some(picked), "{scene}");
        h.wait(1.0);
        assert_eq!(beds(&h), [picked], "{scene}: one bed playing");
    }
}

/// Acceptance: no place of Chapter 1 plays another bed in another light
/// (1324: none follows the light), and the two beds over the battle's
/// map sit 6 dB under the others (their cues' volume, 90).
#[test]
fn chapter_1s_beds_follow_no_light_and_the_scenes_over_the_battle_sit_lower() {
    if skip_without_the_game() {
        return;
    }
    let ctx = Ctx::embedded().unwrap_or_else(|e| panic!("{e}"));
    let content = &ctx.game.content;
    let table = &content.ambience;
    for id in [
        "meadow",
        "dawn_fire",
        "river_leaves",
        "crows_river",
        "hall_night",
    ] {
        let beds = &table.ambiences[id];
        assert_eq!(beds.keys().collect::<Vec<_>>(), ["noon"], "{id}");
    }
    assert_eq!(table.places["harrowby_yard"], "dawn_fire");
    assert_eq!(table.places["veyne_study"], "hall_night");
    let volume = |cue: &str| content.audio.sounds[cue].volume;
    for cue in ["bed_meadow_river", "bed_dawn_fire", "bed_hall_night"] {
        assert_eq!(volume(cue), 100, "{cue}");
    }
    for cue in ["bed_river_leaves", "bed_crows_river"] {
        assert_eq!(volume(cue), 90, "{cue}");
    }
}
