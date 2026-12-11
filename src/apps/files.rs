use crate::canvas::{Canvas, Rect};
use crate::text::{Fonts, FontKind};
use crate::theme::*;
use crate::filetype::{classify, FileClass};
use crate::widgets::{percent_text, progress_bar};
use std::path::PathBuf;

/// Toolkit option declaration: maximize is a shell (toolkit) option,
/// offered to every application unless the application says it does not
/// use it. The file explorer says so here — its windows get no maximize
/// button.
pub const USES_MAXIMIZE: bool = false;

/// Height of the storage progress band above the status bar.
pub const PROGRESS_BAND_H: i32 = 36;

#[derive(Clone)]
pub struct Entry { pub name: String, pub is_dir: bool, pub size: u64, pub class: FileClass }
pub struct Files {
    pub cwd: PathBuf,
    pub entries: Vec<Entry>,
    pub selected: Option<usize>,
    pub status: String,
    /// Fraction of the filesystem holding `cwd` that is in use (0.0..=1.0).
    pub disk_fraction: f32,
    /// Human label for the storage bar, e.g. "18.2 GB FREE".
    pub disk_label: String,
}
impl Files {
    pub fn new() -> Self { let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")); let mut f=Self{cwd, entries:vec![], selected:None, status:String::new(), disk_fraction:0.0, disk_label:String::new()}; f.refresh(); f }
    pub fn new_at(p: PathBuf) -> Self { let mut f=Self{cwd:p, entries:vec![], selected:None, status:String::new(), disk_fraction:0.0, disk_label:String::new()}; f.refresh(); f }
    /// Read real storage usage for the filesystem containing `cwd` via `df`.
    fn refresh_disk(&mut self) {
        self.disk_fraction = 0.0;
        self.disk_label = "SIZE UNKNOWN".to_string();
        let out = std::process::Command::new("df").arg("-P").arg(&self.cwd).output();
        if let Ok(o) = out {
            let text = String::from_utf8_lossy(&o.stdout);
            if let Some(line) = text.lines().nth(1) {
                let f: Vec<&str> = line.split_whitespace().collect();
                // df -P fields: Filesystem, 1024-blocks, Used, Available, Capacity%, Mounted
                if f.len() >= 4 {
                    if let (Ok(used), Ok(avail)) = (f[2].parse::<f64>(), f[3].parse::<f64>()) {
                        let total = used + avail;
                        if total > 0.0 {
                            self.disk_fraction = (used / total) as f32;
                            self.disk_label = format!("{:.1} GB FREE", avail * 1024.0 / 1_000_000_000.0);
                        }
                    }
                }
            }
        }
    }
    pub fn refresh(&mut self) {
        self.entries.clear();
        if let Ok(rd) = std::fs::read_dir(&self.cwd) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let path = e.path();
                let is_dir = path.is_dir();
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                // Classify by content (magic + encoding + heuristics,
                // see filetype.rs) — never by extension.
                let class = if is_dir { FileClass::Text } else { classify(&path) };
                self.entries.push(Entry{name,is_dir,size,class});
            }
        }
        self.entries.sort_by(|a,b| match (a.is_dir,b.is_dir){(true,false)=>std::cmp::Ordering::Less,(false,true)=>std::cmp::Ordering::Greater,_=>a.name.to_lowercase().cmp(&b.name.to_lowercase())});
        self.status = format!("{} ITEMS", self.entries.len());
        if self.selected.map(|s| s>=self.entries.len()).unwrap_or(false) { self.selected=None; }
        self.refresh_disk();
    }
    pub fn up(&mut self) { if let Some(p)=self.cwd.parent(){ self.cwd=p.to_path_buf(); self.selected=None; self.refresh(); } }
    pub fn activate_selected(&mut self) -> Option<PathBuf> {
        if let Some(i)=self.selected { if i<self.entries.len() {
            let p = self.cwd.join(&self.entries[i].name);
            if self.entries[i].is_dir { self.cwd=p; self.selected=None; self.refresh(); return None; }
            // Only editable text goes to the Editor. Anything else is
            // refused here, with the classified reason in the status bar.
            if self.entries[i].class.editable() { return Some(p); }
            self.status = self.entries[i].class.refusal();
            return None;
        }}
        None
    }
    pub fn render(&mut self, c: &mut Canvas, fonts: &mut Fonts, area: Rect, _focused: bool) {
        c.rect(area, LIGHT);
        // toolbar / path bar
        c.rect(Rect::new(area.x, area.y, area.w, 36), DARK2);
        c.rect(Rect::new(area.x, area.y+36, area.w, 2), BLACK);
        let up = Rect::new(area.x+8, area.y+6, 72, 24);
        c.rect(up, YELLOW); c.outline(up, BLACK, 2);
        fonts.draw(c, FontKind::Header, area.x+18, area.y+9, 14.0, BLACK, "^ UP");
        // path field
        let pf = Rect::new(area.x+90, area.y+6, area.w-98, 24);
        c.rect(pf, WHITE); c.outline(pf, BLACK, 2);
        fonts.draw(c, FontKind::Body, pf.x+6, pf.y+4, 15.0, BLACK, &self.cwd.display().to_string());
        // header row
        let hy = area.y+38;
        c.rect(Rect::new(area.x, hy, area.w, 24), MID);
        c.rect(Rect::new(area.x, hy+24, area.w, 2), BLACK);
        fonts.draw(c, FontKind::Header, area.x+40, hy+4, 14.0, BLACK, "NAME");
        fonts.draw(c, FontKind::Header, area.right()-150, hy+4, 14.0, BLACK, "TYPE / SIZE");
        // rows
        let rows_bottom = area.bottom()-24-PROGRESS_BAND_H;
        let row_h=26i32; let top=hy+26;
        let visible = ((rows_bottom-top)/row_h).max(0) as usize;
        c.set_clip(Rect::new(area.x, top, area.w, rows_bottom-top));
        for (i,e) in self.entries.iter().take(visible).enumerate() {
            let y = top + i as i32*row_h;
            let sel = self.selected==Some(i);
            if sel { c.rect(Rect::new(area.x, y, area.w, row_h), YELLOW); }
            else if i%2==1 { c.rect(Rect::new(area.x, y, area.w, row_h), 0xB8B8B8); }
            // marker
            let marker_col = if e.is_dir { YELLOW } else { MID };
            let mr = Rect::new(area.x+10, y+6, 14, 14);
            c.rect(mr, marker_col); c.outline(mr, BLACK, 2);
            fonts.draw(c, FontKind::Body, area.x+40, y+4, 16.0, BLACK, &e.name);
            let info = if e.is_dir { "DIR".to_string() } else { format!("{} — {} B", e.class.label(), e.size) };
            fonts.draw(c, FontKind::Body, area.right()-150, y+4, 15.0, BLACK, &info);
            c.rect(Rect::new(area.x, y+row_h-1, area.w, 1), MID);
        }
        c.reset_clip();
        // storage progress band: STORAGE label + progress bar + % / free label.
        // The bar is the shared widget: black rectangle, light grey when
        // empty, yellow progress.
        let pb = Rect::new(area.x, area.bottom()-24-PROGRESS_BAND_H, area.w, PROGRESS_BAND_H);
        c.rect(pb, DARK2);
        c.rect(Rect::new(pb.x, pb.y, pb.w, 2), BLACK);
        fonts.draw(c, FontKind::Header, pb.x+10, pb.y+10, 15.0, WHITE, "STORAGE");
        let pct = percent_text(self.disk_fraction);
        let pct_w = fonts.measure(FontKind::Header, 15.0, &pct);
        let free_w = fonts.measure(FontKind::Body, 14.0, &self.disk_label);
        let bar = Rect::new(pb.x+96, pb.y+8, (pb.w-96-24-pct_w as i32-10-free_w as i32).max(40), 20);
        progress_bar(c, bar, self.disk_fraction);
        fonts.draw(c, FontKind::Header, bar.right()+10, pb.y+10, 15.0, YELLOW, &pct);
        fonts.draw(c, FontKind::Body, bar.right()+20+pct_w as i32, pb.y+11, 14.0, LIGHT, &self.disk_label);
        let sb = Rect::new(area.x, area.bottom()-24, area.w, 24);
        c.rect(sb, BLACK);
        fonts.draw(c, FontKind::Body, sb.x+8, sb.y+4, 14.0, YELLOW, &format!("{}  —  DOUBLE-CLICK FOLDER TO ENTER, TEXT FILE TO OPEN IN EDITOR", self.status));
    }
    pub fn click(&mut self, area: Rect, mx: i32, my: i32, double: bool) -> Option<PathBuf> {
        if my>=area.y+6 && my<area.y+30 && mx>=area.x+8 && mx<area.x+80 { self.up(); return None; }
        let top = area.y+38+26; let row_h=26;
        if my>=top {
            let idx = ((my-top)/row_h) as usize;
            if idx < self.entries.len() {
                if double && self.selected==Some(idx) { return self.activate_selected(); }
                self.selected=Some(idx);
                if double { return self.activate_selected(); }
            }
        }
        None
    }
}
