//! Visual styles, colour themes and ANSI escape generation.

use std::fmt::Write as _;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Color {
    /// Index into the xterm 256-colour palette.
    Idx(u8),
    /// 24-bit colour (used by syntax highlighting).
    Rgb(u8, u8, u8),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    pub fg: Option<Color>,
    pub bg: Option<Color>,
    pub bold: bool,
    pub dim: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    /// Target of an OSC 8 hyperlink.
    pub link: Option<String>,
}

impl Style {
    pub fn fg(c: u8) -> Self {
        Style {
            fg: Some(Color::Idx(c)),
            ..Default::default()
        }
    }
    pub fn bold(mut self) -> Self {
        self.bold = true;
        self
    }
    pub fn italic(mut self) -> Self {
        self.italic = true;
        self
    }
    pub fn on(mut self, bg: u8) -> Self {
        self.bg = Some(Color::Idx(bg));
        self
    }
    /// Fill in background (and other unset fields) from `base`.
    pub fn over(mut self, base: &Style) -> Self {
        if self.bg.is_none() {
            self.bg = base.bg;
        }
        if self.fg.is_none() {
            self.fg = base.fg;
        }
        self.bold |= base.bold;
        self.italic |= base.italic;
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub style: Style,
}

impl Span {
    pub fn new(text: impl Into<String>, style: Style) -> Self {
        Span {
            text: text.into(),
            style,
        }
    }
    pub fn plain(text: impl Into<String>) -> Self {
        Span {
            text: text.into(),
            style: Style::default(),
        }
    }
}

pub struct Theme {
    pub h1: (u8, u8), // (fg, bg)
    pub h2: (u8, u8),
    pub h3: (u8, u8),
    pub h4: u8,
    pub h5: u8,
    pub h6: u8,
    pub code_bg: u8,
    pub code_fg: u8,
    pub code_label: u8,
    pub inline_code: (u8, u8),
    pub link: u8,
    pub image: u8,
    pub quote_bar: u8,
    pub rule: u8,
    pub border: u8,
    pub table_head: (u8, u8),
    pub bullet: u8,
    pub task_done: u8,
    pub task_open: u8,
    pub alerts: [u8; 5], // note, tip, important, warning, caution
    pub syntax: &'static str,
}

pub const DARK: Theme = Theme {
    h1: (231, 25),
    h2: (231, 31),
    h3: (117, 237),
    h4: 75,
    h5: 110,
    h6: 246,
    code_bg: 235,
    code_fg: 252,
    code_label: 244,
    inline_code: (216, 237),
    link: 75,
    image: 141,
    quote_bar: 242,
    rule: 240,
    border: 243,
    table_head: (231, 237),
    bullet: 75,
    task_done: 78,
    task_open: 244,
    alerts: [75, 78, 141, 214, 203],
    syntax: "base16-ocean.dark",
};

pub const LIGHT: Theme = Theme {
    h1: (231, 25),
    h2: (231, 31),
    h3: (24, 153),
    h4: 25,
    h5: 31,
    h6: 243,
    code_bg: 255,
    code_fg: 236,
    code_label: 245,
    inline_code: (124, 254),
    link: 26,
    image: 91,
    quote_bar: 248,
    rule: 250,
    border: 246,
    table_head: (16, 254),
    bullet: 25,
    task_done: 28,
    task_open: 245,
    alerts: [26, 28, 91, 130, 160],
    syntax: "InspiredGitHub",
};

/// Turns styled spans into strings, with or without escape sequences.
pub struct Painter {
    pub color: bool,
    pub truecolor: bool,
}

impl Painter {
    pub fn line(&self, spans: &[Span]) -> String {
        let mut out = String::new();
        let mut i = 0;
        while i < spans.len() {
            // Merge adjacent spans that share a style to keep output small.
            let style = &spans[i].style;
            let mut text = String::new();
            while i < spans.len() && spans[i].style == *style {
                text.push_str(&spans[i].text);
                i += 1;
            }
            self.paint(&mut out, &text, style);
        }
        out
    }

    fn paint(&self, out: &mut String, text: &str, s: &Style) {
        if !self.color || text.is_empty() {
            out.push_str(text);
            return;
        }
        if let Some(url) = &s.link {
            let _ = write!(out, "\x1b]8;;{url}\x1b\\");
        }
        let mut codes: Vec<String> = Vec::new();
        if s.bold {
            codes.push("1".into());
        }
        if s.dim {
            codes.push("2".into());
        }
        if s.italic {
            codes.push("3".into());
        }
        if s.underline {
            codes.push("4".into());
        }
        if s.strike {
            codes.push("9".into());
        }
        if let Some(c) = s.fg {
            codes.push(self.color_code(c, 38));
        }
        if let Some(c) = s.bg {
            codes.push(self.color_code(c, 48));
        }
        if codes.is_empty() {
            out.push_str(text);
        } else {
            let _ = write!(out, "\x1b[{}m{text}\x1b[0m", codes.join(";"));
        }
        if s.link.is_some() {
            out.push_str("\x1b]8;;\x1b\\");
        }
    }

    fn color_code(&self, c: Color, base: u8) -> String {
        match c {
            Color::Idx(n) => format!("{base};5;{n}"),
            Color::Rgb(r, g, b) if self.truecolor => format!("{base};2;{r};{g};{b}"),
            Color::Rgb(r, g, b) => format!("{base};5;{}", rgb_to_256(r, g, b)),
        }
    }
}

/// Nearest xterm-256 colour for an RGB value.
pub fn rgb_to_256(r: u8, g: u8, b: u8) -> u8 {
    const STEPS: [u8; 6] = [0, 95, 135, 175, 215, 255];
    let near = |v: u8| -> usize {
        (0..6)
            .min_by_key(|&i| (STEPS[i] as i32 - v as i32).abs())
            .unwrap()
    };
    let (ri, gi, bi) = (near(r), near(g), near(b));
    let cube = 16 + 36 * ri + 6 * gi + bi;
    let dist = |a: (u8, u8, u8)| {
        let d = |x: u8, y: u8| (x as i32 - y as i32).pow(2);
        d(a.0, r) + d(a.1, g) + d(a.2, b)
    };
    let cube_d = dist((STEPS[ri], STEPS[gi], STEPS[bi]));
    let avg = (r as u32 + g as u32 + b as u32) / 3;
    let gi_ = ((avg.saturating_sub(8)) / 10).min(23) as u8;
    let gv = 8 + 10 * gi_;
    if dist((gv, gv, gv)) < cube_d {
        232 + gi_
    } else {
        cube as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_painter_emits_no_escapes() {
        let p = Painter {
            color: false,
            truecolor: false,
        };
        let s = p.line(&[Span::new("hi", Style::fg(1).bold())]);
        assert_eq!(s, "hi");
    }

    #[test]
    fn colour_painter_merges_spans() {
        let p = Painter {
            color: true,
            truecolor: false,
        };
        let st = Style::fg(1);
        let s = p.line(&[Span::new("a", st.clone()), Span::new("b", st)]);
        assert_eq!(s, "\x1b[38;5;1mab\x1b[0m");
    }

    #[test]
    fn rgb_mapping() {
        assert_eq!(rgb_to_256(0, 0, 0), 16);
        assert_eq!(rgb_to_256(255, 255, 255), 231);
        assert_eq!(rgb_to_256(128, 128, 128), 244);
    }
}
