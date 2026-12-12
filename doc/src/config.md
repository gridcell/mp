# Set colours, themes and the pager

`mp` has no configuration file. You control it with options and environment
variables. To make a setting permanent, set the variable in the startup file
of your shell, for example `~/.bashrc`.

## Select a theme

`mp` has a dark theme (the default) and a light theme.

```sh
mp --theme=light README.md
```

![The light theme](img/light.png)

To make the light theme the default, set `MP_THEME`:

```sh
export MP_THEME=light
```

If you give no theme, `mp` reads the `COLORFGBG` variable. Some terminals set
this variable to their colours. If it shows a light background, `mp` uses the
light theme.

## Turn colour on or off

The `--color` option has three values:

| Value    | Effect                                                        |
|----------|---------------------------------------------------------------|
| `auto`   | Colour only when the output is a terminal. This is the default |
| `always` | Colour always, also in a pipe or a file                       |
| `never`  | No colour                                                     |

`--color` without a value means `always`. The value must be attached to the
option: `--color=never` or `-cnever`.

With `auto`, `mp` also turns colour off in these conditions:

- The `NO_COLOR` variable is set and not empty. See <https://no-color.org>.
- The `TERM` variable is `dumb`.

Without colour, `mp` uses a plain-text layout. For example, code blocks are
indented and links show their address.

## Use 24-bit colour for code

If `COLORTERM` is `truecolor` or `24bit`, syntax highlighting uses 24-bit
colour. If not, `mp` uses the nearest colours of the 256-colour palette. Most
current terminals set `COLORTERM`.

## Set the pager

The `-p` option runs the first of these that is set:

1. The command in `MP_PAGER`
2. The command in `PAGER`
3. `less`

```sh
export MP_PAGER='less -R --mouse'
```

If the `LESS` variable is not set, `mp` sets it to `FRX` for the pager. With
these flags, `less` shows colour, exits if the output fits on one screen, and
leaves the output on the screen when you quit.

`mp` uses the pager only when its output is a terminal.

## Environment variables

| Variable    | Effect                                                         |
|-------------|----------------------------------------------------------------|
| `MP_THEME`  | Default theme: `dark` or `light`                               |
| `MP_PAGER`  | Pager command for `-p`. Used in preference to `PAGER`          |
| `PAGER`     | Pager command for `-p`                                         |
| `LESS`      | Flags for `less`. If not set, `mp` uses `FRX`                  |
| `NO_COLOR`  | If set and not empty, no colour unless `--color=always`        |
| `TERM`      | If `dumb`, no colour unless `--color=always`                   |
| `COLORTERM` | If `truecolor` or `24bit`, 24-bit colour for code              |
| `COLORFGBG` | Used to select the light theme on a light background           |
| `COLUMNS`   | Width when the output is not a terminal and `-w` is not given  |
