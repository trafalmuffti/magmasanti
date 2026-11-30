use crate::canvas::{Canvas, Rect};
use crate::text::{Fonts, FontKind};
use crate::theme::*;
use std::path::PathBuf;

#[derive(Clone)]
pub struct Entry { pub name: String, pub is_dir: bool, pub size: u64 }
pub struct Files {
    pub cwd: PathBuf,
    pub entries: Vec<Entry>,
    pub selected: Option<usize>,
    pub status: String,
}
impl Files {
    pub fn new() -> Self { let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")); let mut f=Self{cwd, entries:vec![], selected:None, status:String::new()}; f.refresh(); f }
    pub fn new_at(p: PathBuf) -> Self { let mut f=Self{cwd:p, entries:vec![], selected:None, status:String::new()}; f.refresh(); f }
    pub fn refresh(&mut self) {
        self.entries.clear();
        if let Ok(rd) = std::fs::read_dir(&self.cwd) {
            for e in rd.flatten() {
                let name = e.file_name().to_string_lossy().to_string();
                let is_dir = e.path().is_dir();
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                self.entries.push(Entry{name,is_dir,size});
            }
        }
        self.entries.sort_by(|a,b| match (a.is_dir,b.is_dir){(true,false)=>std::cmp::Ordering::Less,(false,true)=>std::cmp::Ordering::Greater,_=>a.name.to_lowercase().cmp(&b.name.to_lowercase())});
        self.status = format!("{} ITEMS", self.entries.len());
        if self.selected.map(|s| s>=self.entries.len()).unwrap_or(false) { self.selected=None; }
    }
    pub fn up(&mut self) { if let Some(p)=self.cwd.parent(){ self.cwd=p.to_path_buf(); self.selected=None; self.refresh(); } }
    pub fn activate_selected(&mut self) -> Option<PathBuf> {
        if let Some(i)=self.selected { if i<self.entries.len() {
            let p = self.cwd.join(&self.entries[i].name);
            if self.entries[i].is_dir { self.cwd=p; self.selected=None; self.refresh(); return None; } else { return Some(p); }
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
        let row_h=26i32; let top=hy+26;
        let visible = ((area.bottom()-24-top)/row_h).max(0) as usize;
        c.set_clip(Rect::new(area.x, top, area.w, area.bottom()-24-top));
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
            let info = if e.is_dir { "DIR".to_string() } else { format!("{} B", e.size) };
            fonts.draw(c, FontKind::Body, area.right()-150, y+4, 15.0, BLACK, &info);
            c.rect(Rect::new(area.x, y+row_h-1, area.w, 1), MID);
        }
        c.reset_clip();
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
