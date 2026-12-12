# Use mp with other tools

`mp` reads standard input and writes standard output, so you can connect it to
other programs.

## Preview files in fzf

[fzf](https://github.com/junegunn/fzf) shows a preview of the selected file.
`--color=always` is necessary because the preview is not a terminal.

```sh
fzf --preview 'mp --color=always -w "$FZF_PREVIEW_COLUMNS" {}'
```

## Read a file from a git revision

```sh
git show main:README.md | mp -p
```

## Read a file from the web

```sh
curl -s https://raw.githubusercontent.com/gridcell/mp/main/README.md | mp -p
```

## Read a GitHub issue

The GitHub CLI can print the Markdown text of an issue or a pull request.

```sh
gh issue view 12 --json body --jq .body | mp
```

## Convert Markdown to plain text

```sh
mp -w 72 notes.md > notes.txt
```

## Use your own pager options

```sh
mp --color=always README.md | less -R
```

## Search the formatted text

```sh
mp CHANGELOG.md | grep -n -i 'fixed'
```
