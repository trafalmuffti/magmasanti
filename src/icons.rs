//! Window-button icons, drawn as real SVG and rasterized with `resvg`.
//!
//! The SVG sources live in `assets/icons/` and are embedded at compile
//! time. Each is rendered once at startup into a small RGBA bitmap, then
//! blitted onto the framebuffer like any other rectangle — the anti-aliased
//! edges blend, everything else stays flat and brutalist.
//!
//! - minimize: a flat bar
//! - maximize: an X with elongated points at each tip (fullscreen style);
//!   when the window is maximized the button shows the restore icon
//!   (overlapping squares) instead
//! - close: a circle with a dot in the middle
use crate::canvas::Canvas;
use resvg::tiny_skia;
use resvg::usvg;

/// Edge length (px) the icons are rasterized at. Buttons are 28x24, so an
/// 18px icon centres with a 5px / 3px margin.
pub const ICON_PX: u32 = 18;

const MINIMIZE_SVG: &str = include_str!("../assets/icons/minimize.svg");
const MAXIMIZE_SVG: &str = include_str!("../assets/icons/maximize.svg");
const RESTORE_SVG: &str = include_str!("../assets/icons/restore.svg");
const CLOSE_SVG: &str = include_str!("../assets/icons/close.svg");

/// A rasterized icon: premultiplied RGBA bytes, `w * h * 4` long.
pub struct IconImage {
    pub w: u32,
    pub h: u32,
    pub rgba: Vec<u8>,
}

fn rasterize(svg: &str, size: u32) -> IconImage {
    let opt = usvg::Options::default();
    let tree = usvg::Tree::from_str(svg, &opt).expect("window-button SVG must parse");
    let tree_size = tree.size().to_int_size();
    let scale = (size as f32 / tree_size.width() as f32)
        .min(size as f32 / tree_size.height() as f32);
    let transform = tiny_skia::Transform::from_scale(scale, scale);
    let mut pixmap = tiny_skia::Pixmap::new(size, size).expect("icon pixmap");
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    IconImage { w: size, h: size, rgba: pixmap.data().to_vec() }
}

/// All four window-button icons, rasterized once.
pub struct Icons {
    pub minimize: IconImage,
    pub maximize: IconImage,
    pub restore: IconImage,
    pub close: IconImage,
}
impl Icons {
    pub fn load() -> Self {
        Self {
            minimize: rasterize(MINIMIZE_SVG, ICON_PX),
            maximize: rasterize(MAXIMIZE_SVG, ICON_PX),
            restore: rasterize(RESTORE_SVG, ICON_PX),
            close: rasterize(CLOSE_SVG, ICON_PX),
        }
    }
}

/// Draw a rasterized icon onto the canvas at (x, y), honouring its alpha
/// (tiny-skia output is premultiplied, so un-premultiply before blending).
pub fn blit(c: &mut Canvas, img: &IconImage, x: i32, y: i32) {
    for py in 0..img.h as i32 {
        for px in 0..img.w as i32 {
            let i = ((py as u32 * img.w + px as u32) * 4) as usize;
            let a = img.rgba[i + 3] as u32;
            if a == 0 {
                continue;
            }
            let un = |v: u8| -> u32 { (((v as u32 * 255) + a / 2) / a).min(255) };
            let col = (un(img.rgba[i]) << 16)
                | (un(img.rgba[i + 1]) << 8)
                | un(img.rgba[i + 2]);
            if a == 255 {
                c.pixel(x + px, y + py, col);
            } else {
                c.blend_pixel(x + px, y + py, col, a as f32 / 255.0);
            }
        }
    }
}
