---
title: front matter is hidden
---

# mp — Markdown Preview

A terminal renderer for **Markdown** that tries to look like a *web page*.
It supports `inline code`, ~~strikethrough~~, [links](https://example.com),
and footnotes[^1].

## Headings get smaller

### Third level

#### Fourth level

##### Fifth level

###### Sixth level

## Tables

| Tool      | Language | Stars | Notes                                   |
|:----------|:--------:|------:|-----------------------------------------|
| mp        | Rust     |     1 | Renders tables, headings and code       |
| glow      | Go       | 15000 | A much bigger project with many options |
| mdcat     | Rust     |  2000 | Supports images in some terminals       |

## Lists

- First item
- Second item with a long line of text that should wrap neatly under the start of the text, not under the bullet
  - Nested item
    - Deeper item
- [x] Finished task
- [ ] Open task

1. Step one
2. Step two
3. Step three

## Code

```rust
fn main() {
    let name = "world";
    println!("Hello, {name}!"); // greet
}
```

    indented code block

## Quotes

> Simple things should be simple, complex things should be possible.
> — Alan Kay

> [!WARNING]
> This is a GitHub-style alert.

Term
: Definition of the term.

---

Line one\
line two after a hard break.

[^1]: This is the footnote text.
