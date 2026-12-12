# mp

`mp` previews Markdown files in the terminal. It draws headings, tables, lists
and highlighted code, so that a file looks like the rendered web page.

![The output of mp for a file with a table, a code block and a task list](img/preview.png)

```sh
mp README.md
```

## What mp does

- Headings are coloured blocks that get smaller at each level.
- Tables have borders, a shaded header row and column alignment. Wide tables
  wrap their cells to fit the terminal.
- Fenced code blocks have a background and syntax highlighting.
- Links are clickable in terminals that support hyperlinks (OSC 8).
- `mp` works as a filter. It reads files or standard input. When its output is
  not a terminal, it writes plain text.

## Where to go next

- [Install mp](install.md)
- [Preview Markdown files](usage.md)
- [Man page](man.md)

The source code is at <https://github.com/gridcell/mp>. `mp` has the MIT
license.
