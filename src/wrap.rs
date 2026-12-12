//! Word wrapping of styled text.

use crate::style::{Span, Style};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn width(spans: &[Span]) -> usize {
    spans.iter().map(|s| s.text.width()).sum()
}

enum Tok {
    Word(Vec<Span>),
    Space(Style),
    Break,
}

fn push_char(spans: &mut Vec<Span>, c: char, style: &Style) {
    match spans.last_mut() {
        Some(last) if last.style == *style => last.text.push(c),
        _ => spans.push(Span::new(c.to_string(), style.clone())),
    }
}

fn tokenize(spans: &[Span]) -> Vec<Tok> {
    let mut toks = Vec::new();
    let mut word: Vec<Span> = Vec::new();
    for span in spans {
        for c in span.text.chars() {
            if c == '\n' || c.is_whitespace() {
                if !word.is_empty() {
                    toks.push(Tok::Word(std::mem::take(&mut word)));
                }
                toks.push(if c == '\n' {
                    Tok::Break
                } else {
                    Tok::Space(span.style.clone())
                });
            } else {
                push_char(&mut word, c, &span.style);
            }
        }
    }
    if !word.is_empty() {
        toks.push(Tok::Word(word));
    }
    toks
}

/// Wrap styled text to `max` columns. Runs of whitespace collapse to a single
/// space; a `'\n'` forces a line break.
pub fn wrap(spans: &[Span], max: usize) -> Vec<Vec<Span>> {
    let max = max.max(1);
    let mut lines: Vec<Vec<Span>> = Vec::new();
    let mut cur: Vec<Span> = Vec::new();
    let mut cur_w = 0;
    let mut space: Option<Style> = None;

    for tok in tokenize(spans) {
        match tok {
            Tok::Break => {
                lines.push(std::mem::take(&mut cur));
                cur_w = 0;
                space = None;
            }
            Tok::Space(st) => {
                if cur_w > 0 && space.is_none() {
                    space = Some(st);
                }
            }
            Tok::Word(w) => {
                let ww = width(&w);
                if cur_w > 0 && cur_w + 1 + ww > max {
                    lines.push(std::mem::take(&mut cur));
                    cur_w = 0;
                }
                if cur_w > 0
                    && let Some(st) = space.take()
                {
                    cur.push(Span::new(" ", st));
                    cur_w += 1;
                }
                space = None;
                if ww <= max - cur_w {
                    cur_w += ww;
                    cur.extend(w);
                } else {
                    // A single word longer than the line: split it.
                    for part in hard_wrap(&w, max) {
                        if cur_w > 0 {
                            lines.push(std::mem::take(&mut cur));
                        }
                        cur_w = width(&part);
                        cur = part;
                    }
                }
            }
        }
    }
    if !cur.is_empty() || lines.is_empty() {
        lines.push(cur);
    }
    lines
}

/// Break text into rows of at most `max` columns without regard to words.
/// Used for code, where whitespace is significant.
pub fn hard_wrap(spans: &[Span], max: usize) -> Vec<Vec<Span>> {
    let max = max.max(1);
    let mut rows = vec![Vec::new()];
    let mut w = 0;
    for span in spans {
        for c in span.text.chars() {
            let cw = c.width().unwrap_or(0);
            if w + cw > max && w > 0 {
                rows.push(Vec::new());
                w = 0;
            }
            push_char(rows.last_mut().unwrap(), c, &span.style);
            w += cw;
        }
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(lines: &[Vec<Span>]) -> Vec<String> {
        lines
            .iter()
            .map(|l| l.iter().map(|s| s.text.as_str()).collect())
            .collect()
    }

    #[test]
    fn wraps_words() {
        let l = wrap(&[Span::plain("the quick brown fox jumps")], 10);
        assert_eq!(texts(&l), ["the quick", "brown fox", "jumps"]);
    }

    #[test]
    fn keeps_styles_across_words() {
        let bold = Style::default().bold();
        let l = wrap(
            &[
                Span::plain("a "),
                Span::new("bold", bold.clone()),
                Span::plain("!"),
            ],
            80,
        );
        assert_eq!(texts(&l), ["a bold!"]);
        assert_eq!(l[0][2].style, bold);
    }

    #[test]
    fn splits_long_words() {
        let l = wrap(&[Span::plain("ab abcdefgh")], 4);
        assert_eq!(texts(&l), ["ab", "abcd", "efgh"]);
    }

    #[test]
    fn forced_breaks() {
        let l = wrap(&[Span::plain("one\ntwo")], 80);
        assert_eq!(texts(&l), ["one", "two"]);
    }

    #[test]
    fn wide_chars() {
        let l = hard_wrap(&[Span::plain("日本語")], 4);
        assert_eq!(texts(&l), ["日本", "語"]);
    }
}
