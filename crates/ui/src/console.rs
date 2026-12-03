//! The console sizes this game picks (ADR-0070 §6). The console itself
//! and fitting it to a window are Shuyi Engine's
//! (`shuyi_ui::frame::console`, ticket 1108); the game fills the window
//! by a fraction ([`ScaleMode::Fit`], ticket 1320, ADR-0138).

pub use shuyi_ui::frame::console::{
    ConsoleSpec, Factor, Layout, Placement, ScaleMode, frame_of, layout, place,
};

/// This game's console sizes, as `ConsoleSpec::PC` and
/// `ConsoleSpec::PLAYDATE` (import the trait to name them).
pub trait ConsoleSizes {
    /// The PC (and web) console: 100 × 32 cells of 8 × 16 pixels.
    const PC: ConsoleSpec;

    /// The Playdate's 400 × 240 screen: 50 × 15 cells of 8 × 16 pixels
    /// (`docs/design/playdate.md`, *Size*).
    const PLAYDATE: ConsoleSpec;
}

impl ConsoleSizes for ConsoleSpec {
    const PC: ConsoleSpec = ConsoleSpec::text(100, 32);
    const PLAYDATE: ConsoleSpec = ConsoleSpec::text(50, 15);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn l(scale: u32, offset_x: f32, offset_y: f32) -> Layout {
        Layout {
            scale,
            offset_x,
            offset_y,
        }
    }

    #[test]
    fn the_pc_console_fits_1080p_at_2x() {
        assert_eq!(ConsoleSpec::PC.px(), (800, 512));
        assert_eq!(ConsoleSpec::PC.cell_px(), (8, 16));
        assert_eq!(layout(ConsoleSpec::PC, 800.0, 512.0), l(1, 0.0, 0.0));
        // 1080p: 2x (1600x1024), bars of 160 px left/right and 28 top/bottom.
        assert_eq!(layout(ConsoleSpec::PC, 1920.0, 1080.0), l(2, 160.0, 28.0));
    }

    /// `Fit` and today's `layout` (`Integer`) side by side at the window
    /// sizes players have (ticket 1320): `Fit` uses at least 90 % of one
    /// side everywhere, and keeps the sharp whole scale where that is
    /// already 90 % of the fit (1080p and 800 × 600). Placed by the
    /// game's own default, so the Steam Deck's 1280 × 800 fills its height
    /// (ticket 0935).
    #[test]
    fn the_pc_console_fills_common_windows() {
        /// A window, today's whole scale in it, and `Fit`'s picture
        /// (w × h) and scale.
        struct Row {
            window: (u16, u16),
            whole: u32,
            size: (u32, u32),
            scale: Factor,
        }
        let frame = frame_of(ConsoleSpec::PC);
        let row = |window, whole, size, scale| Row {
            window,
            whole,
            size,
            scale,
        };
        let fraction = |num| Factor { num, den: 512 };
        let default =
            <crate::settings::ShuyiSettings as crate::settings::GameSettings>::DEFAULT_SCALE;
        assert_eq!(default, ScaleMode::Fit);
        let rows = [
            row((1280, 720), 1, (1125, 720), fraction(720)),
            row((1366, 768), 1, (1200, 768), fraction(768)),
            row((1600, 900), 1, (1406, 900), fraction(900)),
            // The Steam Deck in Game Mode (ticket 0935): × 1.5625.
            row((1280, 800), 1, (1250, 800), fraction(800)),
            row((1920, 1080), 2, (1600, 1024), Factor::whole(2)),
            row((800, 600), 1, (800, 512), Factor::whole(1)),
            row((800, 512), 1, (800, 512), Factor::whole(1)),
        ];
        for Row {
            window: (width, height),
            whole,
            size,
            scale,
        } in rows
        {
            let today = layout(ConsoleSpec::PC, f32::from(width), f32::from(height));
            let window = (u32::from(width), u32::from(height));
            assert_eq!(today.scale, whole, "{window:?}");
            let fit = place(default, frame, window);
            assert_eq!((fit.w, fit.h), size, "{window:?}");
            assert_eq!(fit.scale, scale, "{window:?}");
            let fills = |used: u32, of: u32| used * 10 >= of * 9;
            assert!(
                fills(fit.w, window.0) || fills(fit.h, window.1),
                "{window:?}: {fit:?}"
            );
            // Centred in the window, a leftover odd pixel on the right.
            let centred = |edge: i32, used: u32, of: u32| {
                (2 * i64::from(edge) + i64::from(used)).abs_diff(i64::from(of)) <= 1
            };
            assert!(centred(fit.x, fit.w, window.0), "{window:?}: {fit:?}");
            assert!(centred(fit.y, fit.h, window.1), "{window:?}: {fit:?}");
        }
        // Today's 1× at 1280 × 720 fills 71 % of the height, 63 % of the
        // width: under 90 % of either.
        let today = layout(ConsoleSpec::PC, 1280.0, 720.0);
        assert_eq!(today, l(1, 240.0, 104.0));
    }

    #[test]
    fn the_playdate_console_fits_its_own_size() {
        let pd = ConsoleSpec::PLAYDATE;
        assert_eq!(pd.px(), (400, 240));
        assert_eq!(pd.cell_px(), (8, 16));
        assert_eq!(layout(pd, 400.0, 240.0), l(1, 0.0, 0.0));
        // The PC's 1080p window takes it at 4x: 1600 × 960, bars of 160 and 60.
        assert_eq!(layout(pd, 1920.0, 1080.0), l(4, 160.0, 60.0));
    }
}
