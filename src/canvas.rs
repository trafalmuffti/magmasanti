#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Self { Self { x, y, w, h } }
    pub fn contains(&self, px: i32, py: i32) -> bool { px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h }
    pub fn right(&self) -> i32 { self.x + self.w }
    pub fn bottom(&self) -> i32 { self.y + self.h }
}
pub struct Canvas { pub w: usize, pub h: usize, pub pixels: Vec<u32>, pub clip: Rect }
impl Canvas {
    pub fn new(w: usize, h: usize) -> Self { Self { w, h, pixels: vec![0; w*h], clip: Rect::new(0,0,w as i32,h as i32) } }
    pub fn clear(&mut self, color: u32) { for p in self.pixels.iter_mut() { *p = color; } }
    pub fn set_clip(&mut self, r: Rect) { self.clip = r; }
    pub fn reset_clip(&mut self) { self.clip = Rect::new(0,0,self.w as i32,self.h as i32); }
    #[inline]
    pub fn pixel(&mut self, x: i32, y: i32, color: u32) {
        if x < self.clip.x || y < self.clip.y || x >= self.clip.right() || y >= self.clip.bottom() { return; }
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return; }
        self.pixels[y as usize * self.w + x as usize] = color;
    }
    pub fn blend_pixel(&mut self, x: i32, y: i32, color: u32, alpha: f32) {
        if alpha <= 0.0 { return; }
        if alpha >= 1.0 { self.pixel(x,y,color); return; }
        if x < self.clip.x || y < self.clip.y || x >= self.clip.right() || y >= self.clip.bottom() { return; }
        if x < 0 || y < 0 || x >= self.w as i32 || y >= self.h as i32 { return; }
        let idx = y as usize * self.w + x as usize;
        let bg = self.pixels[idx];
        let r = (((bg>>16)&0xff) as f32 * (1.0-alpha) + ((color>>16)&0xff) as f32 * alpha) as u32;
        let g = (((bg>>8)&0xff) as f32 * (1.0-alpha) + ((color>>8)&0xff) as f32 * alpha) as u32;
        let b = ((bg&0xff) as f32 * (1.0-alpha) + (color&0xff) as f32 * alpha) as u32;
        self.pixels[idx] = (r<<16)|(g<<8)|b;
    }
    pub fn rect(&mut self, r: Rect, color: u32) {
        for y in r.y..r.bottom() { for x in r.x..r.right() { self.pixel(x,y,color); } }
    }
    pub fn outline(&mut self, r: Rect, color: u32, t: i32) {
        self.rect(Rect::new(r.x, r.y, r.w, t), color);
        self.rect(Rect::new(r.x, r.bottom()-t, r.w, t), color);
        self.rect(Rect::new(r.x, r.y, t, r.h), color);
        self.rect(Rect::new(r.right()-t, r.y, t, r.h), color);
    }
    pub fn hline(&mut self, x: i32, y: i32, w: i32, color: u32) { self.rect(Rect::new(x,y,w,2), color); }
}
