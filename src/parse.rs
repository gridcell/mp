//! Converts pulldown-cmark events into a small document tree that is easy to
//! lay out (tables and lists need to see all their content before drawing).

use pulldown_cmark::{
    Alignment, BlockQuoteKind, CodeBlockKind, Event, HeadingLevel, Options, Parser, Tag, TagEnd,
};

/// Semantic attributes of a piece of inline text. The renderer maps these to
/// colours, so the tree stays independent of themes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Attr {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    pub image: bool,
    pub footref: bool,
    pub link: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frag {
    pub text: String,
    pub attr: Attr,
}

pub type Inline = Vec<Frag>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Alert {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

#[derive(Debug)]
pub struct Item {
    pub task: Option<bool>,
    pub blocks: Vec<Block>,
}

#[derive(Debug)]
pub struct DefEntry {
    pub term: Inline,
    pub defs: Vec<Vec<Block>>,
}

#[derive(Debug)]
pub enum Block {
    Heading(u8, Inline),
    Paragraph(Inline),
    Code {
        lang: String,
        text: String,
    },
    Quote(Option<Alert>, Vec<Block>),
    List {
        start: Option<u64>,
        tight: bool,
        items: Vec<Item>,
    },
    Table {
        aligns: Vec<Align>,
        head: Vec<Inline>,
        rows: Vec<Vec<Inline>>,
    },
    DefList(Vec<DefEntry>),
    Footnotes(Vec<(String, Vec<Block>)>),
    Rule,
}

enum Frame {
    Root(Vec<Block>),
    Quote(Option<Alert>, Vec<Block>),
    List {
        start: Option<u64>,
        loose: bool,
        items: Vec<Item>,
    },
    Item(Option<bool>, Vec<Block>),
    Footnote(String, Vec<Block>),
    Table {
        aligns: Vec<Align>,
        head: Vec<Inline>,
        rows: Vec<Vec<Inline>>,
        row: Vec<Inline>,
    },
    DefList(Vec<DefEntry>),
    DefDef(Vec<Block>),
}

#[derive(Clone)]
enum Mod {
    Bold,
    Italic,
    Strike,
    Link(String),
    Image,
}

struct Builder {
    stack: Vec<Frame>,
    inline: Option<Inline>,
    mods: Vec<Mod>,
    code: Option<(String, String)>,
    html: Option<String>,
    in_meta: bool,
    footnotes: Vec<(String, Vec<Block>)>,
}

pub fn parse(src: &str) -> Vec<Block> {
    let opts = Options::ENABLE_TABLES
        | Options::ENABLE_FOOTNOTES
        | Options::ENABLE_STRIKETHROUGH
        | Options::ENABLE_TASKLISTS
        | Options::ENABLE_GFM
        | Options::ENABLE_DEFINITION_LIST
        | Options::ENABLE_YAML_STYLE_METADATA_BLOCKS
        | Options::ENABLE_PLUSES_DELIMITED_METADATA_BLOCKS;
    let mut b = Builder {
        stack: vec![Frame::Root(Vec::new())],
        inline: None,
        mods: Vec::new(),
        code: None,
        html: None,
        in_meta: false,
        footnotes: Vec::new(),
    };
    for ev in Parser::new_ext(src, opts) {
        b.event(ev);
    }
    b.flush_implicit();
    let mut blocks = match b.stack.swap_remove(0) {
        Frame::Root(v) => v,
        _ => unreachable!(),
    };
    if !b.footnotes.is_empty() {
        blocks.push(Block::Footnotes(b.footnotes));
    }
    blocks
}

impl Builder {
    fn attr(&self) -> Attr {
        let mut a = Attr::default();
        for m in &self.mods {
            match m {
                Mod::Bold => a.bold = true,
                Mod::Italic => a.italic = true,
                Mod::Strike => a.strike = true,
                Mod::Link(u) => a.link = Some(u.clone()),
                Mod::Image => a.image = true,
            }
        }
        a
    }

    fn push_text(&mut self, text: &str, attr: Attr) {
        let inline = self.inline.get_or_insert_with(Vec::new);
        match inline.last_mut() {
            Some(f) if f.attr == attr => f.text.push_str(text),
            _ => inline.push(Frag {
                text: text.to_string(),
                attr,
            }),
        }
    }

    /// Text that appears directly inside a tight list item has no paragraph
    /// wrapper; turn it into one before any sibling block is added.
    fn flush_implicit(&mut self) {
        if let Some(inl) = self.inline.take()
            && !inl.is_empty()
        {
            self.push_block(Block::Paragraph(inl));
        }
    }

    fn push_block(&mut self, block: Block) {
        if let Some(
            Frame::Root(v)
            | Frame::Quote(_, v)
            | Frame::Item(_, v)
            | Frame::Footnote(_, v)
            | Frame::DefDef(v),
        ) = self.stack.last_mut()
        {
            v.push(block)
        }
    }

    fn event(&mut self, ev: Event) {
        if self.in_meta {
            if let Event::End(TagEnd::MetadataBlock(_)) = ev {
                self.in_meta = false;
            }
            return;
        }
        match ev {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.end(tag),
            Event::Text(t) => {
                if let Some((_, code)) = &mut self.code {
                    code.push_str(&t);
                } else if let Some(h) = &mut self.html {
                    h.push_str(&t);
                } else {
                    let a = self.attr();
                    self.push_text(&t, a);
                }
            }
            Event::Code(t) => {
                let mut a = self.attr();
                a.code = true;
                self.push_text(&t, a);
            }
            Event::InlineMath(t) | Event::DisplayMath(t) => {
                let mut a = self.attr();
                a.code = true;
                self.push_text(&t, a);
            }
            Event::Html(t) => match &mut self.html {
                Some(h) => h.push_str(&t),
                None => self.html = Some(t.to_string()),
            },
            Event::InlineHtml(t) => {
                let tag = t
                    .trim_start_matches('<')
                    .trim_start_matches('/')
                    .to_ascii_lowercase();
                if tag.starts_with("br") {
                    let a = self.attr();
                    self.push_text("\n", a);
                }
            }
            Event::FootnoteReference(label) => {
                let a = Attr {
                    footref: true,
                    ..Default::default()
                };
                self.push_text(&format!("[{label}]"), a);
            }
            Event::SoftBreak => {
                let a = self.attr();
                self.push_text(" ", a);
            }
            Event::HardBreak => {
                let a = self.attr();
                self.push_text("\n", a);
            }
            Event::Rule => {
                self.flush_implicit();
                self.push_block(Block::Rule);
            }
            Event::TaskListMarker(done) => {
                if let Some(Frame::Item(task, _)) = self.stack.last_mut() {
                    *task = Some(done);
                }
            }
        }
    }

    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => {
                self.flush_implicit();
                let in_item = matches!(self.stack.last(), Some(Frame::Item(..)));
                if let (true, Some(Frame::List { loose, .. })) =
                    (in_item, self.stack.iter_mut().rev().nth(1))
                {
                    *loose = true;
                }
                self.inline = Some(Vec::new());
            }
            Tag::Heading { .. } | Tag::TableCell | Tag::DefinitionListTitle => {
                self.flush_implicit();
                self.inline = Some(Vec::new());
            }
            Tag::BlockQuote(kind) => {
                self.flush_implicit();
                let alert = kind.map(|k| match k {
                    BlockQuoteKind::Note => Alert::Note,
                    BlockQuoteKind::Tip => Alert::Tip,
                    BlockQuoteKind::Important => Alert::Important,
                    BlockQuoteKind::Warning => Alert::Warning,
                    BlockQuoteKind::Caution => Alert::Caution,
                });
                self.stack.push(Frame::Quote(alert, Vec::new()));
            }
            Tag::CodeBlock(kind) => {
                self.flush_implicit();
                let lang = match kind {
                    CodeBlockKind::Fenced(info) => info
                        .split(|c: char| c.is_whitespace() || c == ',' || c == '{')
                        .next()
                        .unwrap_or("")
                        .to_string(),
                    CodeBlockKind::Indented => String::new(),
                };
                self.code = Some((lang, String::new()));
            }
            Tag::HtmlBlock => {
                self.flush_implicit();
                self.html = Some(String::new());
            }
            Tag::List(start) => {
                self.flush_implicit();
                self.stack.push(Frame::List {
                    start,
                    loose: false,
                    items: Vec::new(),
                });
            }
            Tag::Item => self.stack.push(Frame::Item(None, Vec::new())),
            Tag::FootnoteDefinition(label) => {
                self.flush_implicit();
                self.stack
                    .push(Frame::Footnote(label.to_string(), Vec::new()));
            }
            Tag::DefinitionList => {
                self.flush_implicit();
                self.stack.push(Frame::DefList(Vec::new()));
            }
            Tag::DefinitionListDefinition => {
                self.flush_implicit();
                self.stack.push(Frame::DefDef(Vec::new()));
            }
            Tag::Table(aligns) => {
                self.flush_implicit();
                let aligns = aligns
                    .into_iter()
                    .map(|a| match a {
                        Alignment::Center => Align::Center,
                        Alignment::Right => Align::Right,
                        _ => Align::Left,
                    })
                    .collect();
                self.stack.push(Frame::Table {
                    aligns,
                    head: Vec::new(),
                    rows: Vec::new(),
                    row: Vec::new(),
                });
            }
            Tag::TableHead | Tag::TableRow => {
                if let Some(Frame::Table { row, .. }) = self.stack.last_mut() {
                    row.clear();
                }
            }
            Tag::Emphasis => self.mods.push(Mod::Italic),
            Tag::Strong => self.mods.push(Mod::Bold),
            Tag::Strikethrough => self.mods.push(Mod::Strike),
            Tag::Superscript | Tag::Subscript => {}
            Tag::Link { dest_url, .. } => self.mods.push(Mod::Link(dest_url.to_string())),
            Tag::Image { dest_url, .. } => {
                self.mods.push(Mod::Link(dest_url.to_string()));
                self.mods.push(Mod::Image);
                let a = self.attr();
                self.push_text("▣ ", a);
            }
            Tag::MetadataBlock(_) => self.in_meta = true,
        }
    }

    fn end(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph => {
                let inl = self.inline.take().unwrap_or_default();
                self.push_block(Block::Paragraph(inl));
            }
            TagEnd::Heading(level) => {
                let inl = self.inline.take().unwrap_or_default();
                let n = match level {
                    HeadingLevel::H1 => 1,
                    HeadingLevel::H2 => 2,
                    HeadingLevel::H3 => 3,
                    HeadingLevel::H4 => 4,
                    HeadingLevel::H5 => 5,
                    HeadingLevel::H6 => 6,
                };
                self.push_block(Block::Heading(n, inl));
            }
            TagEnd::BlockQuote(_) => {
                self.flush_implicit();
                if let Some(Frame::Quote(kind, blocks)) = self.stack.pop() {
                    self.push_block(Block::Quote(kind, blocks));
                }
            }
            TagEnd::CodeBlock => {
                if let Some((lang, text)) = self.code.take() {
                    self.push_block(Block::Code { lang, text });
                }
            }
            TagEnd::HtmlBlock => {
                if let Some(h) = self.html.take() {
                    let text = strip_html(&h).trim().to_string();
                    if !text.is_empty() {
                        let inl = vec![Frag {
                            text,
                            attr: Attr::default(),
                        }];
                        self.push_block(Block::Paragraph(inl));
                    }
                }
            }
            TagEnd::List(_) => {
                self.flush_implicit();
                if let Some(Frame::List {
                    start,
                    loose,
                    items,
                }) = self.stack.pop()
                {
                    self.push_block(Block::List {
                        start,
                        tight: !loose,
                        items,
                    });
                }
            }
            TagEnd::Item => {
                self.flush_implicit();
                if let Some(Frame::Item(task, blocks)) = self.stack.pop()
                    && let Some(Frame::List { items, .. }) = self.stack.last_mut()
                {
                    items.push(Item { task, blocks });
                }
            }
            TagEnd::FootnoteDefinition => {
                self.flush_implicit();
                if let Some(Frame::Footnote(label, blocks)) = self.stack.pop() {
                    self.footnotes.push((label, blocks));
                }
            }
            TagEnd::DefinitionList => {
                if let Some(Frame::DefList(entries)) = self.stack.pop() {
                    self.push_block(Block::DefList(entries));
                }
            }
            TagEnd::DefinitionListTitle => {
                let term = self.inline.take().unwrap_or_default();
                if let Some(Frame::DefList(entries)) = self.stack.last_mut() {
                    entries.push(DefEntry {
                        term,
                        defs: Vec::new(),
                    });
                }
            }
            TagEnd::DefinitionListDefinition => {
                self.flush_implicit();
                if let Some(Frame::DefDef(blocks)) = self.stack.pop()
                    && let Some(Frame::DefList(entries)) = self.stack.last_mut()
                {
                    match entries.last_mut() {
                        Some(e) => e.defs.push(blocks),
                        None => entries.push(DefEntry {
                            term: Vec::new(),
                            defs: vec![blocks],
                        }),
                    }
                }
            }
            TagEnd::TableCell => {
                let cell = self.inline.take().unwrap_or_default();
                if let Some(Frame::Table { row, .. }) = self.stack.last_mut() {
                    row.push(cell);
                }
            }
            TagEnd::TableHead => {
                if let Some(Frame::Table { head, row, .. }) = self.stack.last_mut() {
                    *head = std::mem::take(row);
                }
            }
            TagEnd::TableRow => {
                if let Some(Frame::Table { rows, row, .. }) = self.stack.last_mut() {
                    rows.push(std::mem::take(row));
                }
            }
            TagEnd::Table => {
                if let Some(Frame::Table {
                    aligns, head, rows, ..
                }) = self.stack.pop()
                {
                    self.push_block(Block::Table { aligns, head, rows });
                }
            }
            TagEnd::Emphasis | TagEnd::Strong | TagEnd::Strikethrough | TagEnd::Link => {
                self.mods.pop();
            }
            TagEnd::Image => {
                self.mods.pop();
                self.mods.pop();
            }
            TagEnd::Superscript | TagEnd::Subscript | TagEnd::MetadataBlock(_) => {}
        }
    }
}

/// Remove tags and comments from raw HTML, keeping the text between them.
fn strip_html(html: &str) -> String {
    let mut out = String::new();
    let mut rest = html;
    while let Some(i) = rest.find('<') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let end = if rest.starts_with("<!--") {
            rest.find("-->").map(|e| e + 3)
        } else {
            let tag = rest[1..].trim_start_matches('/').to_ascii_lowercase();
            if tag.starts_with("br") || tag.starts_with("p>") || tag.starts_with("p ") {
                out.push('\n');
            }
            rest.find('>').map(|e| e + 1)
        };
        match end {
            Some(e) => rest = &rest[e..],
            None => {
                rest = "";
            }
        }
    }
    out.push_str(rest);
    decode_entities(&out)
}

fn decode_entities(s: &str) -> String {
    s.replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tight_and_loose_lists() {
        let b = parse("- a\n- b\n");
        assert!(matches!(&b[0], Block::List { tight: true, items, .. } if items.len() == 2));
        let b = parse("- a\n\n- b\n");
        assert!(matches!(&b[0], Block::List { tight: false, .. }));
    }

    #[test]
    fn table_structure() {
        let b = parse("| a | b |\n|:-|-:|\n| 1 | 2 |\n| 3 | 4 |\n");
        match &b[0] {
            Block::Table { aligns, head, rows } => {
                assert_eq!(aligns, &[Align::Left, Align::Right]);
                assert_eq!(head.len(), 2);
                assert_eq!(rows.len(), 2);
                assert_eq!(rows[1][0][0].text, "3");
            }
            other => panic!("expected table, got {other:?}"),
        }
    }

    #[test]
    fn tasks_and_nesting() {
        let b = parse("- [x] done\n  - child\n");
        match &b[0] {
            Block::List { items, .. } => {
                assert_eq!(items[0].task, Some(true));
                assert!(matches!(items[0].blocks[1], Block::List { .. }));
            }
            _ => panic!(),
        }
    }

    #[test]
    fn front_matter_is_skipped() {
        let b = parse("---\ntitle: x\n---\n\n# Hi\n");
        assert_eq!(b.len(), 1);
        assert!(matches!(b[0], Block::Heading(1, _)));
    }

    #[test]
    fn alerts() {
        let b = parse("> [!WARNING]\n> careful\n");
        assert!(matches!(b[0], Block::Quote(Some(Alert::Warning), _)));
    }

    #[test]
    fn html_is_stripped() {
        assert_eq!(
            strip_html("<p align=\"center\">Hi &amp; bye</p><!-- x -->"),
            "\nHi & bye\n"
        );
    }
}
