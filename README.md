# mp

[![CI](https://github.com/gridcell/mp/actions/workflows/ci.yml/badge.svg)](https://github.com/gridcell/mp/actions/workflows/ci.yml)

`mp` previews Markdown files in the terminal. It draws headings, tables, lists
and highlighted code, so that a file looks like the rendered web page.

<img src="doc/src/img/preview.png" width="680" alt="The output of mp for a file with a table, a code block and a task list">

## Install

Download a package for Linux or macOS from the
[releases page](https://github.com/gridcell/mp/releases/latest). Each package
has the program, the man page and the completions for bash, zsh and fish.

| System                 | Command                                         |
|------------------------|-------------------------------------------------|
| Debian, Ubuntu         | `sudo apt install ./mp_0.1.0-1_amd64.deb`       |
| Fedora, RHEL           | `sudo dnf install ./mp-0.1.0-1.x86_64.rpm`      |
| Other Linux, and macOS | Extract the `.tar.gz` file, then copy `mp` to a directory in your `PATH` |

To build from source, you need a Rust toolchain and `make`:

```sh
make
sudo make install                 # installs to /usr/local
make install prefix=$HOME/.local  # or installs for your user only
```

The [install guide](https://gridcell.github.io/mp/install.html) has the steps
for each system.

## Use

```sh
mp README.md                   # show a file
mp -p docs/*.md                # show several files in a pager
curl -s https://example.com/README.md | mp   # read standard input
mp --theme=light README.md     # use the light theme
mp -w 72 notes.md > notes.txt  # write plain text, 72 columns wide
```

<img src="doc/src/img/light.png" width="680" alt="The same file in the light theme">

| Option                 | Effect                                            |
|------------------------|---------------------------------------------------|
| `-w`, `--width=COLS`   | Wrap at `COLS` columns (default: terminal width)  |
| `-p`, `--pager`        | Send the output through a pager                   |
| `--no-pager`           | Do not use a pager. Overrides an earlier `-p`     |
| `-c`, `--color[=WHEN]` | Use colour: `auto` (default), `always` or `never` |
| `-t`, `--theme=THEME`  | Colour theme: `dark` (default) or `light`         |
| `-h`, `--help`         | Show help                                         |
| `-V`, `--version`      | Show the version                                  |

`mp` works as a filter. With no file, it reads standard input. When its output
is not a terminal, it writes plain text without colour codes. It honours
`NO_COLOR`.

## Documentation

- `man mp` and `mp --help`
- The documentation site: <https://gridcell.github.io/mp/>
- [CHANGELOG.md](CHANGELOG.md)

## License

[MIT](LICENSE)
