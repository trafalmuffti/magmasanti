//! Reusable brutalist widgets. Rectangles only. No shadows, no gradients,
//! no rounded corners — here or anywhere else in Magmasanti.
use crate::canvas::{Canvas, Rect};
use crate::theme::*;

/// Progress bar, exactly as specified:
///
/// - the bar is a **black rectangle**,
/// - the empty portion is filled **light grey**,
/// - the completed portion (the progress itself) is **yellow**.
///
/// `fraction` is clamped to 0.0..=1.0. The yellow fill grows from the left.
/// The light grey track sits inside the black rectangle with a hard black
/// frame of `FRAME` px on every side, so the bar reads as a black block
/// even at 0% (all light grey) and at 100% (all yellow).
pub const PROGRESS_FRAME: i32 = 3;

pub fn progress_bar(c: &mut Canvas, r: Rect, fraction: f32) {
    let f = fraction.clamp(0.0, 1.0);
    // Black rectangle: body + frame in one hard block.
    c.rect(r, BLACK);
    // Empty track: light grey.
    let inner = Rect::new(
        r.x + PROGRESS_FRAME,
        r.y + PROGRESS_FRAME,
        (r.w - 2 * PROGRESS_FRAME).max(0),
        (r.h - 2 * PROGRESS_FRAME).max(0),
    );
    if inner.w <= 0 || inner.h <= 0 {
        return;
    }
    c.rect(inner, LIGHT);
    // Progress: yellow, from the left.
    let fill_w = (inner.w as f32 * f).round() as i32;
    if fill_w > 0 {
        c.rect(Rect::new(inner.x, inner.y, fill_w, inner.h), YELLOW);
    }
}

/// Percentage label for a fraction, e.g. `62%`.
pub fn percent_text(fraction: f32) -> String {
    format!("{}%", (fraction.clamp(0.0, 1.0) * 100.0).round() as i32)
}
