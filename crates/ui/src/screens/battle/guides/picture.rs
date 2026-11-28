//! A Guides topic's picture (ticket 0469, ADR-0136,
//! `docs/design/tutorial.md`, *A picture of each topic*): its staged
//! battle played in a game of its own, the player's actions fed in at
//! their times, again from the start when they run out. The game is the
//! real one, so its skins paint it in the player's look and theme
//! (ADR-0038). It has its own context, a copy over the same content:
//! silent, no tips, no lessons, its own clock, nothing saved, so it
//! changes nothing of the game it is shown in.

use trpg_content::guide_picture::{GuidePicture, Step};

use crate::console::ConsoleSpec;
use crate::game::Game;
use crate::glyph_buffer::{Cell, GlyphBuffer};
use crate::screen::{Ctx, SkinSet};
use crate::{GraphicsTier, Rgb};

/// A topic's picture, playing.
pub struct Picture {
    def: GuidePicture,
    /// The staged game; `None` once it couldn't start.
    game: Option<Game>,
    /// The next step.
    next: usize,
    /// Milliseconds left of the wait under way.
    wait_ms: f32,
    /// The cell the crop is centred on now ([`Step::Show`]).
    centre: (i32, i32),
}

impl core::fmt::Debug for Picture {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // check-text: not player text (a debug name)
        f.debug_struct("Picture")
            .field("topic", &self.def.topic)
            .field("next", &self.next)
            .finish_non_exhaustive()
    }
}

/// Whether pictures show on this target: only at the `Full` graphics tier
/// (ADR-0131), so never on the Playdate, in the Playdate's skins or not.
pub fn shown(ctx: &Ctx) -> bool {
    ctx.platform.graphics == GraphicsTier::Full && ctx.game.skin_set == SkinSet::Glyph
}

/// A context for a staged game over `ctx`'s content, painted as `ctx` is
/// (its settings, so its look, zoom and theme; its map skin, screen and
/// platform) but with nothing of its own: no tips or lessons, silent,
/// storage in memory. `None` if its palette can't be made.
fn staged_ctx(ctx: &Ctx) -> Option<Ctx> {
    let mut staged =
        <Ctx as crate::screen::ShuyiCtx>::from_content(ctx.game.content.clone()).ok()?;
    staged.preview_settings(|s| *s = ctx.settings().clone());
    staged.console = ctx.console;
    staged.platform = ctx.platform.clone();
    staged.idle_motion = ctx.idle_motion;
    staged.game.map_skin = ctx.game.map_skin.clone();
    staged.game.lead = ctx.game.lead.clone();
    staged.game.key_caps = ctx.game.key_caps;
    // The player's layout, so a key a picture shows is theirs.
    Some(match ctx.layout() {
        Some(layout) => staged.with_layout(layout),
        None => staged,
    })
}

impl Picture {
    /// `def`'s picture over `ctx`, at its first frame. `None` where
    /// pictures aren't [`shown`].
    pub fn new(ctx: &Ctx, def: &GuidePicture) -> Option<Self> {
        if !shown(ctx) {
            return None;
        }
        let game = staged_ctx(ctx).and_then(|c| crate::game::start_on_battle(c, &def.battle).ok());
        let mut picture = Self {
            def: def.clone(),
            game,
            next: 0,
            wait_ms: 0.0,
            centre: def.centre,
        };
        picture.run_steps();
        Some(picture)
    }

    /// The staged game, if it started.
    pub fn game(&self) -> Option<&Game> {
        self.game.as_ref()
    }

    /// Whether every step of the loop has been played since it last
    /// started over: the wait at its end is under way.
    pub fn at_end(&self) -> bool {
        self.next >= self.def.steps.len()
    }

    /// Lets `dt` seconds pass: the staged game moves on, and each step due
    /// is played; after the last wait it starts over.
    pub fn tick(&mut self, dt: f32) {
        let Some(game) = self.game.as_mut() else {
            return;
        };
        game.frame(&[], dt);
        self.wait_ms -= dt * 1000.0;
        self.run_steps();
    }

    /// Plays the steps due: every action until a wait that hasn't run out.
    /// Past the last step, the battle starts afresh and so do the steps.
    fn run_steps(&mut self) {
        // One more turn than there are steps: a loop always has a wait
        // (its file is checked), so a whole loop never passes in one call
        // unless `dt` is longer than it, and then it starts over once.
        for _ in 0..=self.def.steps.len() {
            if self.wait_ms > 0.0 {
                return;
            }
            let Some(&step) = self.def.steps.get(self.next) else {
                self.restart();
                continue;
            };
            self.next += 1;
            match step {
                #[expect(clippy::cast_precision_loss)]
                Step::Wait(ms) => self.wait_ms += ms as f32,
                Step::Show(at) => self.centre = at,
                Step::Act(action) => {
                    if let Some(game) = self.game.as_mut() {
                        game.act(action);
                    }
                }
            }
        }
    }

    /// The battle afresh and the first step next.
    fn restart(&mut self) {
        self.next = 0;
        self.wait_ms = self.wait_ms.max(0.0);
        self.centre = self.def.centre;
        let Some(game) = self.game.take() else {
            return;
        };
        let ctx = game.into_ctx();
        self.game = crate::game::start_on_battle(ctx, &self.def.battle).ok();
    }

    /// The `cols` × `rows` cells of the staged game's screen around the
    /// cell the picture shows now, kept inside the screen; `None` if it
    /// didn't start.
    pub fn crop(&self, cols: i32, rows: i32) -> Option<GlyphBuffer> {
        let frame = self.game.as_ref()?.buffer();
        let (w, h) = (i32::from(frame.width()), i32::from(frame.height()));
        let (cx, cy) = self.centre;
        let x = (cx - cols / 2).clamp(0, (w - cols).max(0));
        let y = (cy - rows / 2).clamp(0, (h - rows).max(0));
        let spec = ConsoleSpec {
            cols: u16::try_from(cols).ok()?,
            rows: u16::try_from(rows).ok()?,
            ..frame.spec()
        };
        let blank = frame.get(x, y).copied().unwrap_or(Cell::new(
            ' ',
            Rgb::new(0, 0, 0),
            Rgb::new(0, 0, 0),
        ));
        let mut out = GlyphBuffer::with_spec(spec, blank).with_widths(frame.widths().clone());
        out.blit(frame, -x, -y);
        Some(out)
    }
}

#[cfg(test)]
mod tests;
