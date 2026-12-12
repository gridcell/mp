//! Lays out the document tree as lines of terminal text.

use std::cell::OnceCell;

use crate::highlight::Highlighter;
use crate::parse::{Alert, Align, Block, DefEntry, Inline, Item};
use crate::style::{Color, Painter, Span, Style, Theme};
use crate::wrap::{hard_wrap, width, wrap};
use unicode_width::UnicodeWidthStr;

const BULLETS: [&str; 3] = ["•", "◦", "▪"];
const TAB: &str = "    ";

pub struct Renderer {
    theme: &'static Theme,
    painter: Painter,
    highlighter: OnceCell<Highlighter>,
}

fn pad(n: usize, style: &Style) -> Span {
    Span::new(" ".repeat(n), style.clone())
}

fn repeat(s: &str, n: usize, style: Style) -> Span {
    Span::new(s.repeat(n), style)
}

fn shrink(w: usize, by: usize) -> usize {
    w.saturating_sub(by).max(1)
}

/// Prefix the first line with `first` and the rest with `rest`.
fn indent(lines: Vec<String>, first: &str, rest: &str) -> Vec<String> {
    lines
        .into_iter()
        .enumerate()
        .map(|(i, l)| {
            let p = if i == 0 { first } else { rest };
            if l.is_empty() {
                p.trim_end().to_string()
            } else {
                format!("{p}{l}")
            }
        })
        .collect()
}

impl Renderer {
    pub fn new(theme: &'static Theme, painter: Painter) -> Self {
        Renderer {
            theme,
            painter,
            highlighter: OnceCell::new(),
        }
    }

    fn color(&self) -> bool {
        self.painter.color
    }

    fn st(&self, style: Style) -> Style {
        if self.color() {
            style
        } else {
            Style::default()
        }
    }

    fn paint(&self, spans: &[Span]) -> String {
        self.painter.line(spans)
    }

    pub fn render(&self, blocks: &[Block], width: usize) -> Vec<String> {
        self.blocks(blocks, width.max(10), 0, false)
    }

    fn blocks(&self, blocks: &[Block], w: usize, depth: usize, tight: bool) -> Vec<String> {
        let mut out = Vec::new();
        for (i, b) in blocks.iter().enumerate() {
            if i > 0 && !tight {
                out.push(String::new());
            }
            out.extend(self.block(b, w, depth));
        }
        out
    }

    fn block(&self, b: &Block, w: usize, depth: usize) -> Vec<String> {
        match b {
            Block::Heading(level, inl) => self.heading(*level, inl, w),
            Block::Paragraph(inl) => wrap(&self.spans(inl, &Style::default()), w)
                .iter()
                .map(|l| self.paint(l))
                .collect(),
            Block::Code { lang, text } => self.code(lang, text, w),
            Block::Quote(kind, blocks) => self.quote(*kind, blocks, w, depth),
            Block::List {
                start,
                tight,
                items,
            } => self.list(*start, *tight, items, w, depth),
            Block::Table { aligns, head, rows } => self.table(aligns, head, rows, w),
            Block::DefList(entries) => self.deflist(entries, w, depth),
            Block::Footnotes(notes) => self.footnotes(notes, w, depth),
            Block::Rule => vec![self.paint(&[repeat("─", w, self.st(Style::fg(self.theme.rule)))])],
        }
    }

    /// Map semantic inline attributes to visual spans on top of `base`.
    fn spans(&self, inl: &Inline, base: &Style) -> Vec<Span> {
        let t = self.theme;
        let mut out = Vec::new();
        let mut link_text = String::new();
        for (i, f) in inl.iter().enumerate() {
            let a = &f.attr;
            if !self.color() {
                out.push(Span::plain(f.text.clone()));
                // Without colour there are no hyperlinks, so show the target.
                if let Some(url) = &a.link {
                    link_text.push_str(&f.text);
                    let next = inl.get(i + 1).and_then(|n| n.attr.link.as_ref());
                    if next != Some(url) {
                        let shown = link_text.trim().trim_start_matches("▣ ");
                        if shown != url && !url.starts_with('#') && !url.is_empty() {
                            out.push(Span::plain(format!(" <{url}>")));
                        }
                        link_text.clear();
                    }
                }
                continue;
            }
            let mut st = base.clone();
            st.bold |= a.bold;
            st.italic |= a.italic;
            st.strike |= a.strike;
            if let Some(url) = &a.link {
                st.fg = Some(Color::Idx(t.link));
                st.underline = !a.image;
                st.link = Some(url.clone());
            }
            if a.code {
                st.fg = Some(Color::Idx(t.inline_code.0));
                st.bg = Some(Color::Idx(t.inline_code.1));
            }
            if a.image {
                st.fg = Some(Color::Idx(t.image));
                st.italic = true;
            }
            if a.footref {
                st.fg = Some(Color::Idx(t.link));
                st.bold = true;
            }
            out.push(Span::new(f.text.clone(), st));
        }
        out
    }

    fn heading(&self, level: u8, inl: &Inline, w: usize) -> Vec<String> {
        let t = self.theme;
        if !self.color() {
            let lines = wrap(&self.spans(inl, &Style::default()), w);
            let tw = lines.iter().map(|l| width(l)).max().unwrap_or(0);
            let mut out: Vec<String> = lines.iter().map(|l| self.paint(l)).collect();
            match level {
                1 => {
                    out.insert(0, "═".repeat(w));
                    out.push("═".repeat(w));
                }
                2 => out.push("─".repeat(w)),
                3 => out.push("─".repeat(tw)),
                _ => {}
            }
            return out;
        }
        match level {
            1 | 2 => {
                // A full-width banner. Half-block characters give it soft
                // top and bottom edges; H1 is two rows taller than H2.
                let (fg, bg) = if level == 1 { t.h1 } else { t.h2 };
                let base = Style::fg(fg).on(bg).bold();
                let edge = Style::fg(bg);
                let lines = wrap(&self.spans(inl, &base), shrink(w, 4));
                let mut out = vec![self.paint(&[repeat("▄", w, edge.clone())])];
                if level == 1 {
                    out.push(self.paint(&[pad(w, &base)]));
                }
                for l in lines {
                    let lw = width(&l);
                    let left = if level == 1 {
                        w.saturating_sub(lw) / 2
                    } else {
                        2
                    };
                    let mut row = vec![pad(left, &base)];
                    row.extend(l);
                    row.push(pad(w.saturating_sub(left + lw), &base));
                    out.push(self.paint(&row));
                }
                if level == 1 {
                    out.push(self.paint(&[pad(w, &base)]));
                }
                out.push(self.paint(&[repeat("▀", w, edge)]));
                out
            }
            3 => {
                // A label-sized block that hugs the text.
                let base = Style::fg(t.h3.0).on(t.h3.1).bold();
                let lines = wrap(&self.spans(inl, &base), shrink(w, 2));
                let bw = lines.iter().map(|l| width(l)).max().unwrap_or(0);
                lines
                    .into_iter()
                    .map(|l| {
                        let lw = width(&l);
                        let mut row = vec![pad(1, &base)];
                        row.extend(l);
                        row.push(pad(bw - lw + 1, &base));
                        self.paint(&row)
                    })
                    .collect()
            }
            _ => {
                let base = match level {
                    4 => Style {
                        underline: true,
                        ..Style::fg(t.h4).bold()
                    },
                    5 => Style::fg(t.h5).bold(),
                    _ => Style::fg(t.h6).bold().italic(),
                };
                wrap(&self.spans(inl, &base), w)
                    .iter()
                    .map(|l| self.paint(l))
                    .collect()
            }
        }
    }

    fn code(&self, lang: &str, text: &str, w: usize) -> Vec<String> {
        let text = text.trim_end_matches('\n').replace('\t', TAB);
        if !self.color() {
            return text
                .split('\n')
                .flat_map(|l| hard_wrap(&[Span::plain(l)], shrink(w, 4)))
                .map(|row| indent(vec![self.paint(&row)], TAB, TAB).remove(0))
                .collect();
        }
        let t = self.theme;
        let bg = Style::default().on(t.code_bg);
        let inner = shrink(w, 4);
        let lines = (!lang.is_empty())
            .then(|| {
                self.highlighter
                    .get_or_init(Highlighter::new)
                    .lines(lang, &text, t.syntax)
            })
            .flatten()
            .unwrap_or_else(|| {
                text.split('\n')
                    .map(|l| vec![Span::new(l, Style::fg(t.code_fg))])
                    .collect()
            });

        let mut out = Vec::new();
        // Top padding row, with the language as a label on the right.
        let label = Style::fg(t.code_label).on(t.code_bg).italic();
        let lw = lang.width();
        if lw > 0 && lw + 2 <= w {
            out.push(self.paint(&[pad(w - lw - 2, &bg), Span::new(lang, label), pad(2, &bg)]));
        } else {
            out.push(self.paint(&[pad(w, &bg)]));
        }
        for line in lines {
            for row in hard_wrap(&line, inner) {
                let rw = width(&row);
                let mut spans = vec![pad(2, &bg)];
                spans.extend(row.into_iter().map(|s| Span {
                    style: s.style.over(&bg),
                    ..s
                }));
                spans.push(pad(w.saturating_sub(rw + 2), &bg));
                out.push(self.paint(&spans));
            }
        }
        out.push(self.paint(&[pad(w, &bg)]));
        out
    }

    fn quote(&self, kind: Option<Alert>, blocks: &[Block], w: usize, depth: usize) -> Vec<String> {
        let t = self.theme;
        let (color, title) = match kind {
            None => (t.quote_bar, None),
            Some(a) => {
                let (i, title) = match a {
                    Alert::Note => (0, "ℹ Note"),
                    Alert::Tip => (1, "✓ Tip"),
                    Alert::Important => (2, "✦ Important"),
                    Alert::Warning => (3, "▲ Warning"),
                    Alert::Caution => (4, "✖ Caution"),
                };
                (t.alerts[i], Some(title))
            }
        };
        let mut body = Vec::new();
        if let Some(title) = title {
            body.push(self.paint(&[Span::new(title, self.st(Style::fg(color).bold()))]));
        }
        body.extend(self.blocks(blocks, shrink(w, 2), depth, false));
        let bar = if self.color() {
            self.paint(&[Span::new("▌ ", Style::fg(color))])
        } else {
            "│ ".to_string()
        };
        body.into_iter().map(|l| format!("{bar}{l}")).collect()
    }

    /// Lay out items that each have a marker (bullet, number, label) and an
    /// indented body.
    fn marked(
        &self,
        entries: Vec<(Vec<Span>, Vec<String>)>,
        right: bool,
        gap: bool,
    ) -> Vec<String> {
        let mw = entries.iter().map(|(m, _)| width(m)).max().unwrap_or(0);
        let rest = " ".repeat(mw + 1);
        let mut out = Vec::new();
        for (i, (marker, body)) in entries.into_iter().enumerate() {
            if i > 0 && gap {
                out.push(String::new());
            }
            let slack = " ".repeat(mw - width(&marker));
            let m = self.paint(&marker);
            let first = if right {
                format!("{slack}{m} ")
            } else {
                format!("{m}{slack} ")
            };
            let body = if body.is_empty() {
                vec![String::new()]
            } else {
                body
            };
            out.extend(indent(body, &first, &rest));
        }
        out
    }

    fn list(
        &self,
        start: Option<u64>,
        tight: bool,
        items: &[Item],
        w: usize,
        depth: usize,
    ) -> Vec<String> {
        let t = self.theme;
        let bullet = self.st(Style::fg(t.bullet));
        let markers: Vec<Vec<Span>> = items
            .iter()
            .enumerate()
            .map(|(i, item)| {
                let mut m = Vec::new();
                match start {
                    Some(n) => m.push(Span::new(format!("{}.", n + i as u64), bullet.clone())),
                    None if item.task.is_none() => {
                        m.push(Span::new(BULLETS[depth % BULLETS.len()], bullet.clone()))
                    }
                    None => {}
                }
                if let Some(done) = item.task {
                    if !m.is_empty() {
                        m.push(Span::plain(" "));
                    }
                    m.push(match done {
                        true => Span::new("☑", self.st(Style::fg(t.task_done).bold())),
                        false => Span::new("☐", self.st(Style::fg(t.task_open))),
                    });
                }
                m
            })
            .collect();
        let mw = markers.iter().map(|m| width(m)).max().unwrap_or(0);
        let inner = shrink(w, mw + 1);
        let entries = markers
            .into_iter()
            .zip(items)
            .map(|(m, item)| (m, self.blocks(&item.blocks, inner, depth + 1, tight)))
            .collect();
        self.marked(entries, start.is_some(), !tight)
    }

    fn deflist(&self, entries: &[DefEntry], w: usize, depth: usize) -> Vec<String> {
        let mut out = Vec::new();
        for (i, e) in entries.iter().enumerate() {
            if i > 0 {
                out.push(String::new());
            }
            let term = self.spans(&e.term, &self.st(Style::default().bold()));
            out.extend(wrap(&term, w).iter().map(|l| self.paint(l)));
            for def in &e.defs {
                let body = self.blocks(def, shrink(w, 4), depth, false);
                out.extend(indent(body, TAB, TAB));
            }
        }
        out
    }

    fn footnotes(&self, notes: &[(String, Vec<Block>)], w: usize, depth: usize) -> Vec<String> {
        let style = self.st(Style::fg(self.theme.link).bold());
        let mw = notes.iter().map(|(l, _)| l.width() + 2).max().unwrap_or(0);
        let entries = notes
            .iter()
            .map(|(label, blocks)| {
                let m = vec![Span::new(format!("[{label}]"), style.clone())];
                (m, self.blocks(blocks, shrink(w, mw + 1), depth, false))
            })
            .collect();
        let mut out =
            vec![self.paint(&[repeat("─", w.min(20), self.st(Style::fg(self.theme.rule)))])];
        out.extend(self.marked(entries, false, false));
        out
    }

    fn table(
        &self,
        aligns: &[Align],
        head: &[Inline],
        rows: &[Vec<Inline>],
        w: usize,
    ) -> Vec<String> {
        let t = self.theme;
        let ncols = rows
            .iter()
            .map(Vec::len)
            .chain([aligns.len(), head.len()])
            .max()
            .unwrap_or(0);
        if ncols == 0 {
            return Vec::new();
        }
        let head_style = self.st(Style::fg(t.table_head.0).on(t.table_head.1).bold());
        let cells = |row: &[Inline], base: &Style| -> Vec<Vec<Span>> {
            (0..ncols)
                .map(|c| row.get(c).map(|i| self.spans(i, base)).unwrap_or_default())
                .collect()
        };
        let head = cells(head, &head_style);
        let body: Vec<_> = rows.iter().map(|r| cells(r, &Style::default())).collect();

        // Natural width: widest unwrapped line. Minimum: longest word.
        let mut nat = vec![1; ncols];
        let mut min = vec![1; ncols];
        for row in std::iter::once(&head).chain(&body) {
            for (c, cell) in row.iter().enumerate() {
                let text: String = cell.iter().map(|s| s.text.as_str()).collect();
                for line in text.split('\n') {
                    nat[c] = nat[c].max(line.width());
                }
                for word in text.split_whitespace() {
                    min[c] = min[c].max(word.width());
                }
            }
        }
        let widths = fit(&nat, &min, w.saturating_sub(3 * ncols + 1));

        let b = self.st(Style::fg(t.border));
        let rule = |l: &str, m: &str, r: &str, fill: &str| {
            let mut s = vec![Span::new(l, b.clone())];
            for (i, cw) in widths.iter().enumerate() {
                if i > 0 {
                    s.push(Span::new(m, b.clone()));
                }
                s.push(repeat(fill, cw + 2, b.clone()));
            }
            s.push(Span::new(r, b.clone()));
            self.paint(&s)
        };
        let row_lines = |row: &[Vec<Span>], base: &Style| -> Vec<String> {
            let wrapped: Vec<_> = row
                .iter()
                .zip(&widths)
                .map(|(c, cw)| wrap(c, *cw))
                .collect();
            let height = wrapped.iter().map(Vec::len).max().unwrap_or(1);
            (0..height)
                .map(|r| {
                    let mut s = vec![Span::new("│", b.clone())];
                    for (c, lines) in wrapped.iter().enumerate() {
                        let content = lines.get(r).cloned().unwrap_or_default();
                        let space = widths[c].saturating_sub(width(&content));
                        let (l, rt) = match aligns.get(c).copied().unwrap_or(Align::Left) {
                            Align::Left => (0, space),
                            Align::Right => (space, 0),
                            Align::Center => (space / 2, space - space / 2),
                        };
                        s.push(pad(1 + l, base));
                        s.extend(content);
                        s.push(pad(rt + 1, base));
                        s.push(Span::new("│", b.clone()));
                    }
                    self.paint(&s)
                })
                .collect()
        };

        let body_lines: Vec<Vec<String>> = body
            .iter()
            .map(|r| row_lines(r, &Style::default()))
            .collect();
        let separate = body_lines.iter().any(|r| r.len() > 1);
        let mut out = vec![rule("┌", "┬", "┐", "─")];
        out.extend(row_lines(&head, &head_style));
        out.push(rule("╞", "╪", "╡", "═"));
        for (i, r) in body_lines.into_iter().enumerate() {
            if i > 0 && separate {
                out.push(rule("├", "┼", "┤", "─"));
            }
            out.extend(r);
        }
        out.push(rule("└", "┴", "┘", "─"));
        out
    }
}

/// Choose column widths that fit `avail` columns. Columns keep their natural
/// width when everything fits; otherwise each gets at least its longest word
/// (if possible) and the remaining space is shared in proportion to need.
fn fit(nat: &[usize], min: &[usize], avail: usize) -> Vec<usize> {
    let avail = avail.max(nat.len());
    if nat.iter().sum::<usize>() <= avail {
        return nat.to_vec();
    }
    let mut w: Vec<usize> = nat
        .iter()
        .zip(min)
        .map(|(n, m)| (*m).min(*n).max(1))
        .collect();
    let floor: usize = w.iter().sum();
    if floor >= avail {
        return w.iter().map(|x| (x * avail / floor).max(1)).collect();
    }
    let spare = avail - floor;
    let want: Vec<usize> = nat.iter().zip(&w).map(|(n, x)| n - x).collect();
    let total: usize = want.iter().sum();
    let mut given = 0;
    for (x, need) in w.iter_mut().zip(&want) {
        let add = need * spare / total;
        *x += add;
        given += add;
    }
    // Hand out the rounding remainder one column at a time.
    let mut left = spare - given;
    while left > 0 {
        let mut progressed = false;
        for (x, n) in w.iter_mut().zip(nat) {
            if left > 0 && *x < *n {
                *x += 1;
                left -= 1;
                progressed = true;
            }
        }
        if !progressed {
            break;
        }
    }
    w
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parse::parse;
    use crate::style::DARK;

    fn plain(md: &str, w: usize) -> String {
        let r = Renderer::new(
            &DARK,
            Painter {
                color: false,
                truecolor: false,
            },
        );
        r.render(&parse(md), w).join("\n")
    }

    #[test]
    fn fit_keeps_natural_widths() {
        assert_eq!(fit(&[3, 4], &[3, 4], 20), vec![3, 4]);
    }

    #[test]
    fn fit_shrinks_to_available() {
        let w = fit(&[40, 10], &[8, 5], 30);
        assert_eq!(w.iter().sum::<usize>(), 30);
        assert!(w[0] >= 8 && w[1] >= 5);
    }

    #[test]
    fn table_box() {
        let out = plain("| Name | Qty |\n|------|----:|\n| apple | 3 |\n", 80);
        assert_eq!(
            out,
            "┌───────┬─────┐\n\
             │ Name  │ Qty │\n\
             ╞═══════╪═════╡\n\
             │ apple │   3 │\n\
             └───────┴─────┘"
        );
    }

    #[test]
    fn table_wraps_to_width() {
        let md = "| a | b |\n|---|---|\n| one two three four five six | x |\n";
        for line in plain(md, 20).lines() {
            assert!(line.width() <= 20, "{line:?} too wide");
        }
    }

    #[test]
    fn nested_lists() {
        let out = plain("1. one\n2. two\n   - sub\n", 80);
        assert_eq!(out, "1. one\n2. two\n   • sub".replace("• sub", "◦ sub"));
    }

    #[test]
    fn task_list() {
        assert_eq!(plain("- [x] a\n- [ ] b\n", 80), "☑ a\n☐ b");
    }

    #[test]
    fn plain_links_show_target() {
        assert_eq!(
            plain("[site](https://x.io) and <https://y.io>", 80),
            "site <https://x.io> and https://y.io"
        );
    }

    #[test]
    fn headings_plain() {
        let out = plain("# Title\n\n## Sub\n", 10);
        assert_eq!(out, "══════════\nTitle\n══════════\n\nSub\n──────────");
    }

    #[test]
    fn code_block_plain_is_indented() {
        assert_eq!(
            plain("```rust\nfn main() {}\n```\n", 80),
            "    fn main() {}"
        );
    }

    #[test]
    fn colour_lines_have_equal_width() {
        let r = Renderer::new(
            &DARK,
            Painter {
                color: true,
                truecolor: true,
            },
        );
        let lines = r.render(&parse("# Big title\n\n```sh\necho hi\n```\n"), 40);
        for l in lines.iter().filter(|l| !l.is_empty()) {
            assert_eq!(strip_ansi(l).width(), 40, "{l:?}");
        }
    }

    fn strip_ansi(s: &str) -> String {
        let mut out = String::new();
        let mut chars = s.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                match chars.next() {
                    Some('[') => while chars.next().is_some_and(|c| !c.is_ascii_alphabetic()) {},
                    Some(']') => {
                        while let Some(c) = chars.next() {
                            if c == '\x1b' {
                                chars.next();
                                break;
                            }
                        }
                    }
                    _ => {}
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}
