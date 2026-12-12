# What mp shows

`mp` supports [CommonMark](https://commonmark.org) and the extensions of
[GitHub Flavored Markdown](https://github.github.com/gfm/). It also supports
definition lists.

![Lists, code blocks, quotes, an alert and a definition list](img/elements.png)

| Markdown element            | How mp shows it                                              |
|-----------------------------|--------------------------------------------------------------|
| Headings                    | Levels 1 and 2 are coloured blocks. Levels 3 to 6 are smaller at each level |
| Bold, italic, strikethrough | The matching terminal text style                             |
| Inline code                 | A different colour, on a shaded background                   |
| Links                       | Underlined. Clickable if the terminal supports OSC 8 hyperlinks |
| Images                      | The alternative text, with a link to the image file. `mp` does not draw images |
| Fenced code blocks          | A shaded block with syntax highlighting and a language label |
| Indented code blocks        | A shaded block                                               |
| Tables                      | Borders, a shaded header row and column alignment            |
| Bullet and numbered lists   | Nested lists are indented, with a different bullet at each level |
| Task lists                  | A box with or without a check mark                           |
| Block quotes                | A bar at the left                                            |
| Alerts (`> [!NOTE]`)        | A coloured bar and a title. The five GitHub types are supported |
| Footnotes                   | A number in the text, and the notes at the end of the file   |
| Definition lists            | The term in bold, and the definition indented                |
| Horizontal rules            | A line across the page                                       |
| Front matter (YAML or TOML) | Not shown                                                    |
| HTML                        | The tags are removed and the text is kept. `<br>` breaks the line |
| Math (`$x^2$`)              | Shown as written                                             |

## Syntax highlighting

`mp` highlights a fenced code block when the block names its language:

````markdown
```python
print("hello")
```
````

`mp` knows the languages in the default syntax set of
[syntect](https://github.com/trishume/syntect), which are the languages of
Sublime Text. They include C, C++, CSS, Go, HTML, Java, JavaScript, JSON,
Markdown, Python, Ruby, Rust, shell, SQL and YAML. A block with an unknown
language has no highlighting.

## Tables

A table uses its natural width when it fits. When a table is too wide for the
terminal, `mp` makes the columns narrower and wraps the text in the cells.
Then it draws a line between the rows.
