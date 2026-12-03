//! The picture in the guide's box (ticket 1321, `docs/design/tutorial.md`,
//! *A picture of each topic*): the tip's or lesson's Guides picture
//! ([`Picture`], 0469), started when its box opens, played on while it
//! shows and dropped when it closes. The box shows a smaller frame of it
//! beside the text ([`crate::tips::glyph::PICTURE_CELLS`]), the topic's
//! region whole (1459).

use trpg_content::guide_picture::Topic;

use super::guides::picture::Picture;
use crate::glyph_buffer::GlyphBuffer;
use crate::screen::Ctx;
use crate::tips::glyph::PICTURE_CELLS;

/// The picture of the box on screen, playing, and the topic it is of.
#[derive(Debug, Default)]
pub struct BoxPicture(Option<(Topic, Picture)>);

/// A copy of the battle has no picture playing: its box starts its own
/// afresh on its next frame (a staged game can't be copied).
impl Clone for BoxPicture {
    fn clone(&self) -> Self {
        Self(None)
    }
}

impl BoxPicture {
    /// Plays the picture of `topic`, the box on screen's, on by `dt`
    /// seconds: started (at its first frame) if the box just opened or
    /// changed, dropped if there is no box or its topic has no picture.
    pub fn play(&mut self, ctx: &Ctx, topic: Option<Topic>, dt: f32) {
        let Some(topic) = topic else {
            self.0 = None;
            return;
        };
        if let Some((_, picture)) = self.0.as_mut().filter(|(of, _)| *of == topic) {
            picture.tick(dt);
            return;
        }
        let def = ctx.game.content.guide_pictures.of(&topic);
        self.0 = def.and_then(|d| Picture::new(ctx, d)).map(|p| (topic, p));
    }

    /// The picture playing, if it is `topic`'s.
    pub fn of(&self, topic: &Topic) -> Option<&Picture> {
        self.0
            .as_ref()
            .filter(|(of, _)| of == topic)
            .map(|(_, p)| p)
    }

    /// The box's frame of `topic`'s picture now, if it is playing.
    pub fn frame(&self, topic: &Topic) -> Option<GlyphBuffer> {
        self.of(topic)?.frame(PICTURE_CELLS.0, PICTURE_CELLS.1)
    }
}
