use rusttype::{Font, Scale, point};
use std::collections::HashMap;
use std::path::PathBuf;
use crate::canvas::Canvas;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontKind { Header, Body, Mono }

pub struct Fonts {
    pub header: Font<'static>,
    pub body: Font<'static>,
    pub mono: Font<'static>,
    cache: HashMap<(u8, char, u32), (usize, usize, Vec<u8>, i32, i32, f32)>,
}
fn load_one(names: &[&str]) -> Font<'static> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    // cwd assets
    for n in names { candidates.push(PathBuf::from(format!("assets/fonts/{}", n))); }
    // exe-relative
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for n in names {
                candidates.push(dir.join(format!("assets/fonts/{}", n)));
                candidates.push(dir.join(format!("../assets/fonts/{}", n)));
                candidates.push(dir.join(format!("../../assets/fonts/{}", n)));
            }
        }
    }
    if let Ok(m) = std::env::var("CARGO_MANIFEST_DIR") {
        for n in names { candidates.push(PathBuf::from(format!("{}/assets/fonts/{}", m, n))); }
    }
    // system fallbacks
    candidates.push(PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSansMono-Bold.ttf"));
    candidates.push(PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"));
    candidates.push(PathBuf::from("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf"));
    for p in &candidates {
        if let Ok(bytes) = std::fs::read(p) {
            let leaked: &'static [u8] = Box::leak(bytes.into_boxed_slice());
            if let Some(f) = Font::try_from_bytes(leaked) { return f; }
        }
    }
    panic!("MAGMASANTI: could not load any font for {:?}. Run scripts/fetch-fonts.sh to download fonts into assets/fonts/", names);
}
impl Fonts {
    pub fn load() -> Self {
        Self {
            header: load_one(&["Oswald-Bold.ttf"]),
            body: load_one(&["ArchivoNarrow-Bold.ttf"]),
            mono: load_one(&["Mono.ttf"]),
            cache: HashMap::new(),
        }
    }
    pub fn font(&self, kind: FontKind) -> &Font<'static> {
        match kind { FontKind::Header => &self.header, FontKind::Body => &self.body, FontKind::Mono => &self.mono }
    }
    pub fn measure(&self, kind: FontKind, size: f32, text: &str) -> f32 {
        let font = self.font(kind);
        let scale = Scale::uniform(size);
        let v = font.v_metrics(scale);
        let _ = v;
        let mut w = 0f32;
        for ch in text.chars() { w += font.glyph(ch).scaled(scale).h_metrics().advance_width; }
        w
    }
    pub fn char_width(&self, kind: FontKind, size: f32) -> f32 { self.measure(kind, size, "M") }
    pub fn draw(&mut self, canvas: &mut Canvas, kind: FontKind, x: i32, y_top: i32, size: f32, color: u32, text: &str) {
        // y_top is top of line; rusttype baseline = y_top + ascent
        let (font_clone, ) = (self.font(kind).clone(),);
        let scale = Scale::uniform(size);
        let v = font_clone.v_metrics(scale);
        let baseline = y_top as f32 + v.ascent;
        let mut cx = x as f32;
        let kind_id = match kind { FontKind::Header=>0, FontKind::Body=>1, FontKind::Mono=>2 };
        for ch in text.chars() {
            let glyph = font_clone.glyph(ch);
            let sg = glyph.scaled(scale);
            let adv = sg.h_metrics().advance_width;
            if ch != ' ' && ch != '\t' {
                let key = (kind_id, ch, size.to_bits());
                if !self.cache.contains_key(&key) {
                    let pg = sg.positioned(point(0.0, 0.0));
                    if let Some(bb) = pg.pixel_bounding_box() {
                        let w = bb.width() as usize; let h = bb.height() as usize;
                        let mut data = vec![0u8; w*h];
                        pg.draw(|gx, gy, v| {
                            if (gy as usize) < h && (gx as usize) < w { data[gy as usize * w + gx as usize] = (v*255.0) as u8; }
                        });
                        self.cache.insert(key, (w,h,data, bb.min.x, bb.min.y, adv));
                    } else {
                        self.cache.insert(key, (0,0,Vec::new(),0,0,adv));
                    }
                }
                if let Some((w,h,data,minx,miny,_)) = self.cache.get(&key).cloned() {
                    let gx0 = cx as i32 + minx;
                    let gy0 = baseline as i32 + miny;
                    for gy in 0..h as i32 {
                        for gx in 0..w as i32 {
                            let a = data[gy as usize * w + gx as usize] as f32 / 255.0;
                            if a > 0.02 { canvas.blend_pixel(gx0+gx, gy0+gy, color, a); }
                        }
                    }
                }
            }
            cx += if ch=='\t' { adv*4.0 } else { adv };
        }
    }
}
