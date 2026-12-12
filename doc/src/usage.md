# Preview Markdown files

```text
mp [OPTION]... [FILE]...
```

## Show a file

```sh
mp README.md
```

`mp` writes the formatted text to the terminal and then exits. The output
stays in the scrollback of your terminal.

![The first part of the output of mp for the demo file](img/headings.png)

## Show a long file in a pager

```sh
mp -p README.md
```

The `-p` option sends the output through a pager, which is `less` unless you
[set a different one](config.md#set-the-pager). If the output fits on one
screen, `less` exits immediately.

To always use a pager, add an alias to the startup file of your shell:

```sh
alias mp='mp -p'
```

With the alias, `mp --no-pager README.md` shows a file without the pager.

## Show more than one file

```sh
mp -p docs/*.md
```

`mp` shows the files in the order that you give them, with an empty line
between them. If `mp` cannot read a file, it writes an error message, shows the
other files, and exits with status 1.

## Read from standard input

With no file, or with `-` as the file, `mp` reads standard input.

```sh
curl -s https://example.com/README.md | mp
git show HEAD~1:README.md | mp -p
```

## Set the width

`mp` wraps the text at the width of the terminal. Use `-w` to set a different
width.

```sh
mp -w 60 README.md
```

Tables that are wider than this width wrap the text in their cells.

## Write plain text

When the output is not a terminal, `mp` does not write colour codes. You can
redirect the output or pipe it to a different program.

```sh
mp -w 72 notes.md > notes.txt
mp notes.md | grep -i todo
```

In this mode, `mp` wraps at the value of `COLUMNS`, or at 80 columns if
`COLUMNS` is not set. A link shows its address in angle brackets after the
link text.

To keep the colour in a pipe, use `--color=always`:

```sh
mp --color=always README.md | less -R
```

## Options

| Option                 | Effect                                              |
|------------------------|-----------------------------------------------------|
| `-w`, `--width=COLS`   | Wrap at `COLS` columns (default: terminal width)    |
| `-p`, `--pager`        | Send the output through a pager                     |
| `--no-pager`           | Do not use a pager. Overrides an earlier `-p`       |
| `-c`, `--color[=WHEN]` | Use colour: `auto` (default), `always` or `never`   |
| `-t`, `--theme=THEME`  | Colour theme: `dark` (default) or `light`           |
| `-h`, `--help`         | Show help                                           |
| `-V`, `--version`      | Show the version                                    |

You can group short options: `mp -pw80 README.md`. The argument `--` ends the
options, so `mp -- -odd-name.md` shows a file whose name starts with `-`.

## Exit status

| Status | Meaning                                         |
|--------|-------------------------------------------------|
| 0      | Success                                         |
| 1      | A file could not be read, or the output failed  |
| 2      | Usage error, for example an unknown option      |
