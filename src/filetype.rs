//! File-type classification, in the spirit of `file(1)` — not a single
//! heuristic. A file is classified by, in order:
//!
//! 1. **Magic signatures** at fixed offsets (PNG, JPEG, ELF, PDF, ZIP,
//!    SQLite, …) — these decide even when the rest looks like text.
//! 2. **Byte-order marks** — UTF-8 text is editable; UTF-16 text is
//!    recognised as text but reported as unsupported by the Editor,
//!    which works in UTF-8.
//! 3. **Content heuristics** over the first 8 KiB — NUL bytes and a high
//!    control-byte ratio mean binary; clean UTF-8 means text; non-UTF-8
//!    bytes that are mostly printable mean legacy-encoded text, which is
//!    again recognised but unsupported rather than silently mangled.
//!
//! Extensions are never trusted: a PNG renamed to `.txt` is still a PNG.
use std::io::Read;
use std::path::Path;

/// How the classifier sees a file.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileClass {
    /// Plain UTF-8 (or ASCII, or empty) text — the Editor may open it.
    Text,
    /// A recognised binary format; the label names it ("PNG IMAGE", …).
    Binary(&'static str),
    /// Text, but in a form the Editor does not handle ("UTF-16 TEXT", …).
    Unsupported(&'static str),
    /// Could not be read at all.
    Unreadable,
}
impl FileClass {
    /// Short label for the Explorer's type column.
    pub fn label(&self) -> &'static str {
        match self {
            FileClass::Text => "TEXT",
            FileClass::Binary(l) => l,
            FileClass::Unsupported(l) => l,
            FileClass::Unreadable => "NO ACCESS",
        }
    }
    /// Only Text may be handed to the Editor.
    pub fn editable(&self) -> bool { matches!(self, FileClass::Text) }
    /// Why a non-editable file is not editable, for status lines.
    pub fn refusal(&self) -> String {
        match self {
            FileClass::Binary(l) => format!("NOT A TEXT FILE — {}", l),
            FileClass::Unsupported(l) => format!("{} — NOT EDITABLE (EDITOR WORKS IN UTF-8)", l),
            FileClass::Unreadable => "NOT A TEXT FILE — UNREADABLE".to_string(),
            FileClass::Text => String::new(),
        }
    }
}

const SAMPLE: usize = 8192;

fn has_prefix(b: &[u8], magic: &[u8]) -> bool { b.len() >= magic.len() && &b[..magic.len()] == magic }

/// Recognised binary signatures. Returns the label when one matches.
fn magic_label(b: &[u8]) -> Option<&'static str> {
    if has_prefix(b, &[0x89, 0x50, 0x4E, 0x47]) { return Some("PNG IMAGE"); }
    if has_prefix(b, &[0xFF, 0xD8, 0xFF]) { return Some("JPEG IMAGE"); }
    if has_prefix(b, b"GIF8") { return Some("GIF IMAGE"); }
    if has_prefix(b, b"%PDF") { return Some("PDF"); }
    if has_prefix(b, &[0x50, 0x4B, 0x03, 0x04]) { return Some("ZIP ARCHIVE"); }
    if has_prefix(b, &[0x1F, 0x8B]) { return Some("GZIP ARCHIVE"); }
    if has_prefix(b, &[0x7F, 0x45, 0x4C, 0x46]) { return Some("ELF BINARY"); }
    if has_prefix(b, b"SQLite format 3\0") { return Some("SQLITE DB"); }
    if has_prefix(b, b"ID3") || has_prefix(b, &[0xFF, 0xFB]) { return Some("MP3 AUDIO"); }
    if has_prefix(b, b"RIFF") && b.len() >= 12 && &b[8..12] == b"WAVE" { return Some("WAV AUDIO"); }
    if has_prefix(b, &[0x25, 0x21]) && b.windows(2).take(64).any(|w| w == b"PS") { return Some("POSTSCRIPT"); }
    None
}

/// Classify the file at `path` by content. Directories are the caller's
/// problem; anything that is not a regular readable file is Unreadable.
pub fn classify(path: &Path) -> FileClass {
    let mut f = match std::fs::File::open(path) {
        Ok(f) => f,
        Err(_) => return FileClass::Unreadable,
    };
    let mut buf = vec![0u8; SAMPLE];
    let mut n = 0usize;
    while n < SAMPLE {
        match f.read(&mut buf[n..]) {
            Ok(0) => break,
            Ok(k) => n += k,
            Err(_) => return FileClass::Unreadable,
        }
    }
    let b = &buf[..n];
    if b.is_empty() { return FileClass::Text; } // an empty file is an empty text file

    // 1. Magic signatures first — they outrank every heuristic.
    if let Some(l) = magic_label(b) { return FileClass::Binary(l); }

    // 2. Byte-order marks.
    if has_prefix(b, &[0xEF, 0xBB, 0xBF]) { return FileClass::Text; } // UTF-8 BOM
    if has_prefix(b, &[0xFF, 0xFE]) || has_prefix(b, &[0xFE, 0xFF]) {
        return FileClass::Unsupported("UTF-16 TEXT");
    }

    // 3. Content heuristics.
    if b.contains(&0) { return FileClass::Binary("BINARY DATA"); }
    match std::str::from_utf8(b) {
        Ok(_) => FileClass::Text,
        Err(e) => {
            // A sample cut mid-codepoint at the 8 KiB boundary is still
            // text when everything before the cut is valid UTF-8.
            if e.error_len().is_none() && n == SAMPLE { return FileClass::Text; }
            // Non-UTF-8 but mostly printable: legacy-encoded text
            // (Latin-1 and friends). Recognised, not editable.
            let printable = b.iter().filter(|&&c| c >= 0x20 || c == b'\t' || c == b'\n' || c == b'\r').count();
            if printable * 100 / b.len().max(1) >= 85 {
                FileClass::Unsupported("NON-UTF-8 TEXT")
            } else {
                FileClass::Binary("BINARY DATA")
            }
        }
    }
}
