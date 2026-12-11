use crate::canvas::{Canvas, Rect};
use crate::text::{Fonts, FontKind};
use crate::theme::*;
use std::path::PathBuf;

/// Toolkit option declaration: maximize is a shell (toolkit) option,
/// offered to every application unless the application says it does not
/// use it. The text editor says so here — its windows get no maximize
/// button.
pub const USES_MAXIMIZE: bool = false;

pub struct Editor {
    pub lines: Vec<String>,
    pub row: usize, pub col: usize,
    pub path: PathBuf,
    pub status: String,
    pub scroll: usize,
}
impl Editor {
    pub fn new() -> Self {
        let mut p = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        p.push("note.txt");
        Self { lines: vec![String::new()], row: 0, col: 0, path: p, status: "READY".into(), scroll: 0 }
    }
    pub fn default_path_display(&self) -> String { self.path.display().to_string() }
    pub fn set_text(&mut self, t: &str) {
        self.lines = t.split('\n').map(|s| s.to_string()).collect();
        if self.lines.is_empty() { self.lines.push(String::new()); }
        self.row = self.lines.len()-1; self.col = self.lines[self.row].chars().count();
    }
    pub fn text(&self) -> String { self.lines.join("\n") }
    pub fn save(&mut self) {
        match std::fs::write(&self.path, self.text()) {
            Ok(_) => self.status = format!("SAVED -> {}", self.path.display()),
            Err(e) => self.status = format!("SAVE FAILED: {}", e),
        }
    }
    pub fn open(&mut self) {
        // Guard the Editor's own OPEN path too, not just the Explorer's:
        // refuse non-text (classified by content) and oversized files
        // instead of loading them and letting a save mangle them.
        let class = crate::filetype::classify(&self.path);
        if !class.editable() {
            self.status = format!("OPEN FAILED: {}", class.refusal());
            return;
        }
        if let Ok(m) = std::fs::metadata(&self.path) {
            const LIMIT: u64 = 4 * 1024 * 1024;
            if m.len() > LIMIT {
                self.status = format!("OPEN FAILED: {} MB — EDITOR LIMIT 4 MB", m.len() / (1024 * 1024));
                return;
            }
        }
        match std::fs::read_to_string(&self.path) {
            Ok(t) => { self.set_text(&t); self.row=0; self.col=0; self.status = format!("OPENED {}", self.path.display()); }
            Err(e) => self.status = format!("OPEN FAILED: {}", e),
        }
    }
    pub fn insert_char(&mut self, c: char) {
        let byte = byte_idx(&self.lines[self.row], self.col);
        self.lines[self.row].insert(byte, c); self.col+=1;
    }
    pub fn newline(&mut self) {
        let byte = byte_idx(&self.lines[self.row], self.col);
        let rest = self.lines[self.row][byte..].to_string();
        self.lines[self.row].truncate(byte);
        self.row+=1; self.lines.insert(self.row, rest); self.col=0;
    }
    pub fn backspace(&mut self) {
        if self.col>0 {
            let byte = byte_idx(&self.lines[self.row], self.col-1);
            self.lines[self.row].remove(byte); self.col-=1;
        } else if self.row>0 {
            let cur = self.lines.remove(self.row);
            self.row-=1; self.col = self.lines[self.row].chars().count();
            self.lines[self.row].push_str(&cur);
        }
    }
    pub fn delete(&mut self) {
        let len = self.lines[self.row].chars().count();
        if self.col < len { let b=byte_idx(&self.lines[self.row], self.col); self.lines[self.row].remove(b); }
        else if self.row+1 < self.lines.len() { let nxt=self.lines.remove(self.row+1); self.lines[self.row].push_str(&nxt); }
    }
    pub fn move_left(&mut self){ if self.col>0{self.col-=1;} else if self.row>0{self.row-=1; self.col=self.lines[self.row].chars().count();} }
    pub fn move_right(&mut self){ let len=self.lines[self.row].chars().count(); if self.col<len{self.col+=1;} else if self.row+1<self.lines.len(){self.row+=1;self.col=0;} }
    pub fn move_up(&mut self){ if self.row>0{self.row-=1; self.col=self.col.min(self.lines[self.row].chars().count());} }
    pub fn move_down(&mut self){ if self.row+1<self.lines.len(){self.row+=1; self.col=self.col.min(self.lines[self.row].chars().count());} }

    pub fn render(&mut self, c: &mut Canvas, fonts: &mut Fonts, area: Rect, focused: bool, show_cursor: bool) {
        // toolbar
        c.rect(Rect::new(area.x, area.y, area.w, 36), DARK2);
        c.rect(Rect::new(area.x, area.y+36, area.w, 2), BLACK);
        for (i,label) in ["NEW","OPEN","SAVE"].iter().enumerate() {
            let bx = area.x+8+i as i32*76;
            let br = Rect::new(bx, area.y+6, 68, 24);
            c.rect(br, YELLOW); c.outline(br, BLACK, 2);
            let w = fonts.measure(FontKind::Header, 14.0, label);
            fonts.draw(c, FontKind::Header, bx + (68.0-w) as i32/1 - (w as i32)/2 + 34 - (w as i32)/2 + (w as i32)/2, area.y+8, 14.0, BLACK, label); // simplified below overwritten? keep
            // redraw centred properly:
            c.rect(br, YELLOW); c.outline(br, BLACK, 2);
            fonts.draw(c, FontKind::Header, bx + (68 - w as i32)/2, area.y+9, 14.0, BLACK, label);
        }
        let path_txt = format!("PATH: {}", self.path.display());
        fonts.draw(c, FontKind::Body, area.x+240, area.y+10, 15.0, WHITE, &truncate(&path_txt, 52));
        // text area
        let ta = Rect::new(area.x, area.y+38, area.w, area.h-38-24);
        c.rect(ta, 0xE8E8E8);
        // line numbers gutter
        c.rect(Rect::new(ta.x, ta.y, 42, ta.h), LIGHT);
        c.rect(Rect::new(ta.x+42, ta.y, 2, ta.h), BLACK);
        let line_h = 20i32; let visible = (ta.h / line_h).max(1) as usize;
        if self.row < self.scroll { self.scroll = self.row; }
        if self.row >= self.scroll+visible { self.scroll = self.row+1-visible; }
        c.set_clip(ta);
        for vi in 0..visible {
            let li = self.scroll+vi; if li>=self.lines.len(){break;}
            let y = ta.y+4+vi as i32*line_h;
            fonts.draw(c, FontKind::Mono, ta.x+6, y, 14.0, DARK, &format!("{:>3}", li+1));
            fonts.draw(c, FontKind::Mono, ta.x+52, y, 15.0, BLACK, &self.lines[li]);
            if focused && show_cursor && li==self.row {
                let prefix: String = self.lines[li].chars().take(self.col).collect();
                let cw = fonts.measure(FontKind::Mono, 15.0, &prefix);
                c.rect(Rect::new(ta.x+52+cw as i32, y+1, 10, 17), YELLOW);
                if self.col < self.lines[li].chars().count() {
                    let ch: String = self.lines[li].chars().skip(self.col).take(1).collect();
                    fonts.draw(c, FontKind::Mono, ta.x+52+cw as i32, y, 15.0, BLACK, &ch);
                }
            }
        }
        c.reset_clip();
        // status bar
        let sb = Rect::new(area.x, area.bottom()-24, area.w, 24);
        c.rect(sb, BLACK);
        fonts.draw(c, FontKind::Body, sb.x+8, sb.y+4, 14.0, YELLOW, &format!("LN {}  COL {}   {}", self.row+1, self.col+1, self.status));
    }
    pub fn toolbar_click(&mut self, area: Rect, mx: i32, my: i32) -> bool {
        if my < area.y || my >= area.y+36 { return false; }
        for i in 0..3 { let bx=area.x+8+i*76; if mx>=bx && mx<bx+68 {
            match i { 0=>{self.lines=vec![String::new()]; self.row=0; self.col=0; self.status="NEW BUFFER".into();}, 1=>self.open(), _=>self.save() }
            return true;
        }}
        false
    }
}
pub fn byte_idx(s: &str, char_idx: usize) -> usize { s.char_indices().nth(char_idx).map(|(i,_)|i).unwrap_or(s.len()) }
pub fn truncate(s: &str, n: usize) -> String { if s.chars().count()<=n { s.to_string() } else { format!("{}…", s.chars().take(n-1).collect::<String>()) } }
