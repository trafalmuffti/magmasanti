use crate::apps::{editor::Editor, files::Files, terminal::Terminal};
use crate::canvas::{Canvas, Rect};
use crate::icons::{blit, IconImage, Icons};
use crate::text::{Fonts, FontKind};
use crate::theme::*;
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AppKind { Editor, Terminal, Files }
impl AppKind {
    pub fn title(&self) -> &'static str { match self { AppKind::Editor=>"TEXT EDITOR", AppKind::Terminal=>"TERMINAL", AppKind::Files=>"FILE EXPLORER" } }
    pub fn label(&self) -> &'static str { match self { AppKind::Editor=>"EDITOR", AppKind::Terminal=>"TERMINAL", AppKind::Files=>"FILES" } }
    /// Maximize is a toolkit option: the shell offers it to every
    /// application, and an application that does not use it says so in
    /// its own module (`USES_MAXIMIZE`). Every current application
    /// declares `false`, so no current window gets a maximize button.
    /// A new AppKind will not compile until it makes this declaration.
    pub fn uses_maximize(&self) -> bool {
        match self {
            AppKind::Editor => crate::apps::editor::USES_MAXIMIZE,
            AppKind::Terminal => crate::apps::terminal::USES_MAXIMIZE,
            AppKind::Files => crate::apps::files::USES_MAXIMIZE,
        }
    }
}
pub enum App { Editor(Editor), Terminal(Terminal), Files(Files) }

pub struct Window {
    pub id: usize, pub kind: AppKind, pub x: i32, pub y: i32, pub w: i32, pub h: i32,
    pub minimized: bool, pub app: App,
    /// Maximized windows fill the desktop between the top bar and taskbar;
    /// `restore` holds the pre-maximize rectangle to return to.
    pub maximized: bool, pub restore: Option<(i32, i32, i32, i32)>,
}
impl Window {
    pub fn rect(&self) -> Rect { Rect::new(self.x, self.y, self.w, self.h) }
    pub fn body_rect(&self) -> Rect { Rect::new(self.x+2, self.y+TITLEBAR_H, self.w-4, self.h-TITLEBAR_H-2) }
    pub fn title_rect(&self) -> Rect { Rect::new(self.x, self.y, self.w, TITLEBAR_H) }
}

pub struct Shell {
    pub windows: Vec<Window>,
    pub focused: Option<usize>,
    pub next_id: usize,
    pub start_open: bool,
    pub clock: String,
    pub drag: Option<(usize, i32, i32)>,
    pub last_click: Option<(std::time::Instant, i32, i32, Option<usize>)>,
    pub blink: bool,
    /// Window-button icons, rasterized from SVG via resvg at startup.
    pub icons: Icons,
}
impl Shell {
    pub fn new() -> Self { Self { windows: vec![], focused: None, next_id: 1, start_open: false, clock: current_clock(), drag: None, last_click: None, blink: true, icons: Icons::load() } }
    pub fn open_app(&mut self, kind: AppKind) -> usize {
        // if already open, focus it
        if let Some(w) = self.windows.iter().find(|w| w.kind==kind) { let id=w.id; self.focus(id); if let Some(w)=self.windows.iter_mut().find(|w|w.id==id){w.minimized=false;} return id; }
        let n = self.windows.len() as i32;
        let (x,y,w,h) = match kind {
            AppKind::Editor => (180+n*30, 90+n*24, 760, 520),
            AppKind::Terminal => (120+n*30, 110+n*24, 720, 460),
            AppKind::Files => (240+n*30, 80+n*24, 700, 500),
        };
        let id = self.next_id; self.next_id+=1;
        let app = match kind { AppKind::Editor=>App::Editor(Editor::new()), AppKind::Terminal=>App::Terminal(Terminal::new()), AppKind::Files=>App::Files(Files::new()) };
        self.windows.push(Window{id, kind, x,y,w,h, minimized:false, app, maximized:false, restore:None});
        self.focused = Some(id);
        id
    }
    pub fn open_files_at(&mut self, p: PathBuf) -> usize {
        let id=self.next_id; self.next_id+=1;
        self.windows.push(Window{id, kind:AppKind::Files, x:260, y:90, w:700, h:500, minimized:false, app:App::Files(Files::new_at(p)), maximized:false, restore:None});
        self.focused=Some(id); id
    }
    pub fn focus(&mut self, id: usize) {
        if let Some(pos)=self.windows.iter().position(|w|w.id==id){ let w=self.windows.remove(pos); self.windows.push(w); self.focused=Some(id); }
    }
    pub fn close(&mut self, id: usize){ self.windows.retain(|w|w.id!=id); self.focused=self.windows.last().map(|w|w.id); }
    /// Maximize fills the desktop between top bar and taskbar; toggling
    /// again restores the rectangle the window had before.
    pub fn toggle_maximize(&mut self, id: usize, screen_w: i32, screen_h: i32) {
        if let Some(w) = self.window_mut(id) {
            if w.maximized {
                if let Some((x, y, ww, hh)) = w.restore { w.x = x; w.y = y; w.w = ww; w.h = hh; }
                w.maximized = false; w.restore = None;
            } else {
                w.restore = Some((w.x, w.y, w.w, w.h));
                w.x = 0; w.y = TOPBAR_H; w.w = screen_w;
                w.h = (screen_h - TOPBAR_H - TASKBAR_H).max(120);
                w.maximized = true;
            }
        }
    }
    pub fn window_mut(&mut self, id: usize) -> Option<&mut Window>{ self.windows.iter_mut().find(|w|w.id==id) }

    pub fn render(&self, c: &mut Canvas, fonts: &mut Fonts) {
        // need mutable apps for render (scroll state) — use interior trick: render via unsafe? Instead shell render takes &mut self in caller wrapper.
        // This method is not used; see render_mut.
        let _ = (c, fonts);
    }
    pub fn render_mut(&mut self, c: &mut Canvas, fonts: &mut Fonts) {
        c.clear(DESKTOP);
        // desktop texture: flat grid of darker squares (no gradient)
        for gy in (TOPBAR_H..c.h as i32-TASKBAR_H).step_by(64) {
            for gx in (0..c.w as i32).step_by(64) {
                c.outline(Rect::new(gx, gy, 64, 64), 0x5E5E5E, 1);
            }
        }
        // desktop icons
        let icons = [(AppKind::Editor,"ED"),(AppKind::Terminal,"$_"),(AppKind::Files,"DIR")];
        for (i,(kind,glyph)) in icons.iter().enumerate() {
            let x=28; let y=70+i as i32*132;
            let r=Rect::new(x,y,96,96);
            c.rect(r, DARK); c.outline(r, BLACK, 2);
            c.rect(Rect::new(x+12,y+12,72,44), YELLOW); c.outline(Rect::new(x+12,y+12,72,44), BLACK, 2);
            let gw=fonts.measure(FontKind::Header, 22.0, glyph);
            fonts.draw(c, FontKind::Header, x+(96-gw as i32)/2, y+20, 22.0, BLACK, glyph);
            let lw=fonts.measure(FontKind::Header, 16.0, kind.label());
            fonts.draw(c, FontKind::Header, x+(96-lw as i32)/2, y+66, 16.0, WHITE, kind.label());
        }
        // big watermark
        fonts.draw(c, FontKind::Header, 880, 620, 42.0, 0x5A5A5A, "MAGMASANTI");
        fonts.draw(c, FontKind::Body, 882, 664, 16.0, 0x4A4A4A, "NO SHADOWS. NO ROUNDED CORNERS. NO MERCY.");

        // windows in z order
        let ids: Vec<usize> = self.windows.iter().map(|w|w.id).collect();
        for id in ids {
            // extract window temporarily to avoid borrow issues: render inline by index
            let idx = self.windows.iter().position(|w|w.id==id).unwrap();
            if self.windows[idx].minimized { continue; }
            let (wx,wy,ww,wh,kind,focused,maximized) = { let w=&self.windows[idx]; (w.x,w.y,w.w,w.h,w.kind,self.focused==Some(id),w.maximized) };
            let uses_max = kind.uses_maximize();
            // body bg + border
            let wr=Rect::new(wx,wy,ww,wh);
            c.rect(wr, PAPER); c.outline(wr, BLACK, 2);
            // title bar
            c.rect(Rect::new(wx,wy,ww,TITLEBAR_H), BLACK);
            c.rect(Rect::new(wx+8, wy+9, 16, 16), YELLOW);
            fonts.draw(c, FontKind::Header, wx+34, wy+7, 18.0, if focused{YELLOW}else{WHITE}, kind.title());
            if !focused { fonts.draw(c, FontKind::Body, wx+34+fonts.measure(FontKind::Header,18.0,kind.title()) as i32+12, wy+9, 13.0, MID, ""); }
            // Window buttons — SVG icons (resvg), drawn right to left:
            // [close: circle with a dot] [maximize/restore: fullscreen X]
            // [minimize: flat bar]. The maximize button is a toolkit
            // option the application itself can decline (uses_maximize);
            // when it is absent the other two slide back to their
            // two-button positions.
            let mut bx = wx + ww - 36;
            draw_window_button(c, &self.icons.close, bx, wy + 5);
            if uses_max {
                bx -= 32;
                let icon = if maximized { &self.icons.restore } else { &self.icons.maximize };
                draw_window_button(c, icon, bx, wy + 5);
            }
            bx -= 32;
            draw_window_button(c, &self.icons.minimize, bx, wy + 5);
            // app body
            let body = Rect::new(wx+2, wy+TITLEBAR_H, ww-4, wh-TITLEBAR_H-2);
            let show_cursor = self.blink;
            // temporarily take app out
            let mut app = std::mem::replace(&mut self.windows[idx].app, App::Terminal(Terminal::new()));
            match &mut app {
                App::Editor(e)=> e.render(c, fonts, body, focused, show_cursor),
                App::Terminal(t)=> t.render(c, fonts, body, focused, show_cursor),
                App::Files(f)=> f.render(c, fonts, body, focused),
            }
            self.windows[idx].app = app;
        }

        // start menu
        if self.start_open {
            let mr=Rect::new(0, c.h as i32-TASKBAR_H-132, 220, 132);
            c.rect(mr, BLACK); c.outline(mr, YELLOW, 2);
            fonts.draw(c, FontKind::Header, 12, mr.y+8, 16.0, YELLOW, "START — LAUNCH");
            for (i,kind) in [AppKind::Editor,AppKind::Terminal,AppKind::Files].iter().enumerate() {
                let y=mr.y+36+i as i32*30;
                c.rect(Rect::new(8,y,204,26), DARK2); c.outline(Rect::new(8,y,204,26), MID, 1);
                c.rect(Rect::new(14,y+6,14,14), YELLOW);
                fonts.draw(c, FontKind::Body, 38, y+5, 15.0, WHITE, kind.title());
            }
        }
        // top bar
        c.rect(Rect::new(0,0,c.w as i32,TOPBAR_H), BLACK);
        c.rect(Rect::new(0,TOPBAR_H-3,c.w as i32,3), YELLOW);
        c.rect(Rect::new(10,9,20,20), YELLOW);
        fonts.draw(c, FontKind::Header, 40, 7, 22.0, WHITE, "MAGMASANTI");
        fonts.draw(c, FontKind::Body, 190, 11, 15.0, MID, "DESKTOP ENVIRONMENT  —  BRUTALIST  —  RUST");
        // taskbar
        let ty=c.h as i32-TASKBAR_H;
        c.rect(Rect::new(0,ty,c.w as i32,TASKBAR_H), BLACK);
        c.rect(Rect::new(0,ty,c.w as i32,3), YELLOW);
        // START block
        let sr=Rect::new(8,ty+7,96,32);
        c.rect(sr, YELLOW); c.outline(sr, BLACK, 2);
        let sw=fonts.measure(FontKind::Header, 17.0, "START");
        fonts.draw(c, FontKind::Header, 8+(96-sw as i32)/2, ty+13, 17.0, BLACK, "START");
        // task buttons
        let mut bx=116;
        for w in &self.windows {
            let bw=170; let br=Rect::new(bx, ty+7, bw, 32);
            let active=self.focused==Some(w.id) && !w.minimized;
            c.rect(br, if active{DARK2}else{DARK}); c.outline(br, MID, 1);
            if active { c.rect(Rect::new(bx, ty+35, bw, 4), YELLOW); }
            fonts.draw(c, FontKind::Body, bx+10, ty+14, 14.0, if active{YELLOW}else{LIGHT}, w.kind.title());
            bx+=bw+6;
        }
        // taskbar clock right
        let cw2=fonts.measure(FontKind::Mono, 16.0, &self.clock);
        fonts.draw(c, FontKind::Mono, c.w as i32-14-cw2 as i32, ty+14, 16.0, WHITE, &self.clock);
    }

    pub fn desktop_icon_at(&self, mx: i32, my: i32) -> Option<AppKind> {
        let kinds=[AppKind::Editor,AppKind::Terminal,AppKind::Files];
        for (i,k) in kinds.iter().enumerate(){ let r=Rect::new(28,70+i as i32*132,96,96); if r.contains(mx,my){return Some(*k);} }
        None
    }
    pub fn handle_click(&mut self, mx: i32, my: i32, screen_w: i32, screen_h: i32) {
        let now=std::time::Instant::now();
        let double = self.last_click.map(|(t,px,py,_)| now.duration_since(t).as_millis()<450 && (px-mx).abs()<8 && (py-my).abs()<8).unwrap_or(false);
        // top/taskbar
        let ty=screen_h-TASKBAR_H;
        if my>=ty {
            if mx>=8 && mx<104 { self.start_open=!self.start_open; self.last_click=Some((now,mx,my,None)); return; }
            // task buttons
            let mut bx=116;
            let ids: Vec<usize>=self.windows.iter().map(|w|w.id).collect();
            for id in ids { if mx>=bx && mx<bx+170 { if let Some(w)=self.window_mut(id){w.minimized=false;} self.focus(id); self.last_click=Some((now,mx,my,None)); return; } bx+=176; }
            return;
        }
        if self.start_open && my>=ty-132 && mx<220 {
            let idx=((my-(ty-132+36))/30) as usize;
            if my>=ty-132+36 && idx<3 { let kind=[AppKind::Editor,AppKind::Terminal,AppKind::Files][idx]; self.start_open=false; self.open_app(kind); return; }
        }
        if my<TOPBAR_H { return; }
        // windows topmost first
        let order: Vec<usize>=self.windows.iter().rev().filter(|w|!w.minimized).map(|w|w.id).collect();
        for id in order {
            let wrect={let w=self.windows.iter().find(|w|w.id==id).unwrap(); w.rect()};
            if wrect.contains(mx,my){
                self.focus(id);
                // title bar buttons — zones match the drawn buttons:
                // close [-36..], maximize [-68..-36] (only when the app
                // uses the toolkit maximize option), minimize [-100..-68]
                // with the maximize button, [-68..-36] without it.
                if my>=wrect.y && my<wrect.y+TITLEBAR_H {
                    let has_max = self.windows.iter().find(|w|w.id==id).map(|w|w.kind.uses_maximize()).unwrap_or(false);
                    if mx>=wrect.right()-36 { self.close(id); return; }
                    if has_max && mx>=wrect.right()-68 { self.toggle_maximize(id, screen_w, screen_h); return; }
                    let min_left = if has_max { wrect.right()-100 } else { wrect.right()-68 };
                    if mx>=min_left { if let Some(w)=self.window_mut(id){w.minimized=true;} self.focused=self.windows.iter().rev().find(|w|!w.minimized && w.id!=id).map(|w|w.id); return; }
                    // maximized windows do not drag
                    let is_max = self.windows.iter().find(|w|w.id==id).map(|w|w.maximized).unwrap_or(false);
                    if !is_max { self.drag=Some((id, mx-wrect.x, my-wrect.y)); }
                    return;
                }
                // app click
                let body={let w=self.windows.iter().find(|w|w.id==id).unwrap(); w.body_rect()};
                // need mutable app handling: extract index
                let idx=self.windows.iter().position(|w|w.id==id).unwrap();
                let mut opened_file: Option<std::path::PathBuf>=None;
                match &mut self.windows[idx].app {
                    App::Editor(e)=>{ e.toolbar_click(body,mx,my); },
                    App::Files(f)=>{ opened_file=f.click(body,mx,my,double); },
                    App::Terminal(_)=>{},
                }
                if let Some(p)=opened_file {
                    // open text file in editor
                    let eid=self.open_app(AppKind::Editor);
                    if let Some(w)=self.window_mut(eid){ if let App::Editor(e)=&mut w.app { e.path=p.clone(); e.open(); } }
                }
                self.last_click=Some((now,mx,my,Some(id))); return;
            }
        }
        // desktop icons
        if let Some(kind)=self.desktop_icon_at(mx,my){
            if double { self.open_app(kind); }
            self.last_click=Some((now,mx,my,None)); return;
        }
        self.start_open=false;
        self.last_click=Some((now,mx,my,None));
    }
    pub fn handle_mouse_move(&mut self, mx: i32, my: i32){
        if let Some((id,dx,dy))=self.drag { if let Some(w)=self.window_mut(id){ w.x=mx-dx; w.y=my-dy.max(TOPBAR_H); if w.y<TOPBAR_H{w.y=TOPBAR_H;} } }
    }
    pub fn handle_mouse_release(&mut self){ self.drag=None; }
}
/// One flat window button: dark square, 1px mid-grey outline, SVG icon
/// centred inside (28x24 button, 18px icon -> 5px / 3px margins).
fn draw_window_button(c: &mut Canvas, icon: &IconImage, bx: i32, by: i32) {
    let br = Rect::new(bx, by, 28, 24);
    c.rect(br, DARK2); c.outline(br, MID, 1);
    blit(c, icon, bx + 5, by + 3);
}

pub fn current_clock() -> String {
    let s = std::process::Command::new("date").arg("+%H:%M:%S").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    if s.is_empty() { "00:00:00".into() } else { s }
}
