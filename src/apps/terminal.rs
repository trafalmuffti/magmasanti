use crate::canvas::{Canvas, Rect};
use crate::text::{Fonts, FontKind};
use crate::theme::*;
use std::path::PathBuf;

/// Toolkit option declaration: maximize is a shell (toolkit) option,
/// offered to every application unless the application says it does not
/// use it. The terminal says so here — its windows get no maximize
/// button.
pub const USES_MAXIMIZE: bool = false;

pub struct Terminal {
    pub lines: Vec<String>,
    pub input: String,
    pub cwd: PathBuf,
    pub scroll: usize,
}
impl Terminal {
    pub fn new() -> Self {
        let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let mut t = Self { lines: vec!["MAGMASANTI TERMINAL — TYPE 'help'".into(), String::new()], input: String::new(), cwd, scroll: 0 };
        t.prompt_line();
        t
    }
    fn prompt_line(&mut self) {}
    pub fn prompt(&self) -> String { format!("magmasanti:{} $ ", self.cwd.display()) }
    pub fn run(&mut self, cmdline: &str) {
        let cmdline = cmdline.trim().to_string();
        self.lines.push(format!("magmasanti:{} $ {}", self.cwd.display(), cmdline));
        if cmdline.is_empty() { return; }
        let parts: Vec<String> = split_args(&cmdline);
        if parts.is_empty() { return; }
        let cmd = parts[0].as_str();
        let out: Vec<String> = match cmd {
            "help" => vec!["COMMANDS:".into(),"  help            THIS LIST".into(),"  echo <text>     PRINT TEXT".into(),"  pwd             PRINT WORKING DIRECTORY".into(),"  ls [path]       LIST DIRECTORY".into(),"  cd <path>       CHANGE DIRECTORY".into(),"  cat <file>      PRINT FILE".into(),"  clear           CLEAR TERMINAL".into(),"  date            CURRENT DATE / TIME".into(),"  uname           SYSTEM NAME".into(),"  whoami          CURRENT USER".into(),"  about           ABOUT MAGMASANTI".into(),"  <anything else> RUN VIA sh -c".into()],
            "echo" => vec![parts[1..].join(" ")],
            "pwd" => vec![self.cwd.display().to_string()],
            "ls" => {
                let target = if parts.len()>1 { self.resolve(&parts[1]) } else { self.cwd.clone() };
                match std::fs::read_dir(&target) {
                    Ok(rd) => { let mut names: Vec<String> = rd.flatten().map(|e| { let n=e.file_name().to_string_lossy().to_string(); if e.path().is_dir(){format!("{}/",n)}else{n} }).collect(); names.sort(); if names.is_empty(){vec!["(EMPTY)".into()]}else{names} }
                    Err(e) => vec![format!("ls: {}", e)],
                }
            },
            "cd" => {
                if parts.len()<2 { vec!["cd: MISSING PATH".into()] } else {
                    let t = self.resolve(&parts[1]);
                    if t.is_dir() { self.cwd = t; vec![] } else { vec![format!("cd: NOT A DIRECTORY: {}", parts[1])] }
                }
            },
            "cat" => {
                if parts.len()<2 { vec!["cat: MISSING FILE".into()] } else {
                    match std::fs::read_to_string(self.resolve(&parts[1])) { Ok(s)=> s.lines().map(|l|l.to_string()).collect(), Err(e)=> vec![format!("cat: {}", e)] }
                }
            },
            "clear" => { self.lines.clear(); return; },
            "date" => vec![run_capture("date")],
            "uname" => vec!["Magmasanti 0.1.0 x86_64 Rust".into()],
            "whoami" => vec![std::env::var("USER").unwrap_or_else(|_| "user".into())],
            "about" => vec!["MAGMASANTI DESKTOP ENVIRONMENT".into(),"BRUTALIST. RECTANGULAR. NO SHADOWS. NO GRADIENTS.".into(),"GREY / BLACK / YELLOW #FFD400".into(),"FONTS: OSWALD BOLD / ARCHIVO NARROW BOLD / COURIER PRIME".into(),"WRITTEN IN RUST. RENDERING: RUSTTYPE + SOFTBUFFER.".into()],
            _ => {
                match std::process::Command::new("sh").arg("-c").arg(&cmdline).current_dir(&self.cwd).output() {
                    Ok(o) => { let mut v: Vec<String> = String::from_utf8_lossy(&o.stdout).lines().map(|l|l.to_string()).collect(); v.extend(String::from_utf8_lossy(&o.stderr).lines().map(|l|l.to_string())); if v.len()>60 { v.truncate(60); v.push("[OUTPUT CAPPED]".into()); } if v.is_empty(){v.push(String::new());} v }
                    Err(e) => vec![format!("sh: {}", e)],
                }
            }
        };
        self.lines.extend(out);
    }
    fn resolve(&self, p: &str) -> PathBuf {
        let pb = PathBuf::from(p);
        if pb.is_absolute() { pb } else { self.cwd.join(pb) }
    }
    pub fn submit(&mut self) { let cmd = self.input.clone(); self.input.clear(); self.run(&cmd); }
    pub fn render(&mut self, c: &mut Canvas, fonts: &mut Fonts, area: Rect, _focused: bool, show_cursor: bool) {
        c.rect(area, BLACK);
        let line_h = 19i32;
        // Build display lines: history + current prompt line
        let mut display: Vec<String> = self.lines.clone();
        display.push(format!("magmasanti:{} $ {}", self.cwd.display(), self.input));
        let visible = (area.h / line_h).max(1) as usize;
        let start = if display.len() > visible { display.len()-visible } else { 0 };
        c.set_clip(area);
        for (i, line) in display.iter().skip(start).enumerate() {
            let y = area.y+6+i as i32*line_h;
            let col = if line.contains('$') && i+start==display.len()-1 { YELLOW } else if line.starts_with("MAGMASANTI") || line.starts_with("COMMANDS") { YELLOW } else { LIGHT };
            // wrap long lines crudely by truncating to fit
            let max_chars = ((area.w-16) as f32 / fonts.measure(FontKind::Mono, 14.0, "M")) as usize;
            let txt = if line.chars().count()>max_chars { line.chars().take(max_chars).collect::<String>() } else { line.clone() };
            fonts.draw(c, FontKind::Mono, area.x+8, y, 14.0, col, &txt);
        }
        if show_cursor {
            let cur_line = display.last().cloned().unwrap_or_default();
            let w = fonts.measure(FontKind::Mono, 14.0, &cur_line);
            let y = area.y+6+((display.len()-start-1) as i32)*line_h;
            // only draw block if fits
            if area.x+8+w as i32 + 10 < area.right() {
                c.rect(Rect::new(area.x+8+w as i32, y+1, 9, 15), YELLOW);
            }
        }
        c.reset_clip();
    }
}
pub fn split_args(s: &str) -> Vec<String> { s.split_whitespace().map(|x|x.to_string()).collect() }
pub fn run_capture(cmd: &str) -> String {
    std::process::Command::new("sh").arg("-c").arg(cmd).output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_else(|_| "UNKNOWN".into())
}
