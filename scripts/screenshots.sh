#!/bin/sh
# Make the screenshots for the README and the documentation site.
#
#     scripts/screenshots.sh [path/to/mp]
#
# The script runs mp on the files in examples/ and draws the output with
# scripts/ansi2png.py, which needs Pillow and the DejaVu fonts. Set PYTHON to
# use a Python interpreter other than python3.
set -eu

cd "$(dirname "$0")/.."
mp=${1:-target/release/mp}
python=${PYTHON:-python3}
out=doc/src/img
cols=76

# shot NAME THEME TITLE: read Markdown from standard input, write $out/NAME.png.
shot() {
    COLORTERM=truecolor "$mp" --color=always --theme="$2" --width="$cols" |
        "$python" scripts/ansi2png.py -o "$out/$1.png" --theme "$2" --cols "$cols" --title "$3"
}

mkdir -p "$out"

shot preview dark 'mp examples/release-notes.md' < examples/release-notes.md
shot light light 'mp --theme=light examples/release-notes.md' < examples/release-notes.md

# Parts of the demo file: the headings (with the footnote that the first
# paragraph refers to), then the other elements.
sed -n -e '1,/^## Tables/{/^## Tables/!p;}' -e '/^\[^1\]/p' examples/demo.md |
    shot headings dark 'mp examples/demo.md'
sed -n '/^## Lists/,/^\[^1\]/p' examples/demo.md | sed '$d' |
    shot elements dark 'mp examples/demo.md'
