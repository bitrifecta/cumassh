use portable_pty::PtySize;

use super::Viewport;

pub fn pty_size(viewport: Viewport) -> PtySize {
    let viewport = viewport.clamp_minimum();

    PtySize {
        rows: viewport.rows(),
        cols: viewport.columns(),
        pixel_width: 0,
        pixel_height: 0,
    }
}
