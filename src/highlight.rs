//! Syntax highlighting for fenced code blocks, via syntect.

use crate::style::{Color, Span, Style};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::SyntaxSet;
use syntect::util::LinesWithEndings;

pub struct Highlighter {
    syntaxes: SyntaxSet,
    themes: ThemeSet,
}

impl Highlighter {
    pub fn new() -> Self {
        Highlighter {
            syntaxes: SyntaxSet::load_defaults_newlines(),
            themes: ThemeSet::load_defaults(),
        }
    }

    /// Highlight `code`, returning one span list per source line. Returns
    /// `None` if the language is unknown.
    pub fn lines(&self, lang: &str, code: &str, theme: &str) -> Option<Vec<Vec<Span>>> {
        let syntax = self.syntaxes.find_syntax_by_token(lang)?;
        let theme = self.themes.themes.get(theme)?;
        let mut h = HighlightLines::new(syntax, theme);
        let mut out = Vec::new();
        for line in LinesWithEndings::from(code) {
            let regions = h.highlight_line(line, &self.syntaxes).ok()?;
            let spans = regions
                .into_iter()
                .map(|(st, text)| {
                    let c = st.foreground;
                    let style = Style {
                        fg: Some(Color::Rgb(c.r, c.g, c.b)),
                        bold: st.font_style.contains(FontStyle::BOLD),
                        italic: st.font_style.contains(FontStyle::ITALIC),
                        underline: st.font_style.contains(FontStyle::UNDERLINE),
                        ..Default::default()
                    };
                    Span::new(text.trim_end_matches(['\n', '\r']), style)
                })
                .filter(|s| !s.text.is_empty())
                .collect();
            out.push(spans);
        }
        Some(out)
    }
}
