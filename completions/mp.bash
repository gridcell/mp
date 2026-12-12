# bash completion for mp                                   -*- shell-script -*-
#
# This file does not need the bash-completion package, and it works with
# bash 3.2 (the version that macOS ships). bash 3.2 has no mapfile, so the
# word lists use COMPREPLY=($(compgen ...)). The words have no spaces.
# shellcheck shell=bash disable=SC2207

_mp() {
    local cur prev eq='' f
    cur=${COMP_WORDS[COMP_CWORD]}
    prev=${COMP_WORDS[COMP_CWORD-1]}
    COMPREPLY=()

    # Readline splits "--opt=value" into the words "--opt", "=" and "value".
    if [[ $cur == = ]]; then
        cur='' eq=1
    elif [[ $prev == = && $COMP_CWORD -ge 2 ]]; then
        prev=${COMP_WORDS[COMP_CWORD-2]} eq=1
    fi

    case $prev in
        -w | --width)
            return
            ;;
        -t | --theme)
            COMPREPLY=($(compgen -W 'dark light' -- "$cur"))
            return
            ;;
        --color | --colour)
            # WHEN is optional, so it is an argument only after "=".
            if [[ -n $eq ]]; then
                COMPREPLY=($(compgen -W 'auto always never' -- "$cur"))
                return
            fi
            ;;
    esac

    if [[ $cur == -* ]]; then
        COMPREPLY=($(compgen -W '--width= --pager --no-pager --color --color=
            --theme= --help --version' -- "$cur"))
        if [[ ${#COMPREPLY[@]} -eq 1 && ${COMPREPLY[0]} == *= ]]; then
            type compopt >/dev/null 2>&1 && compopt -o nospace 2>/dev/null
        fi
        return
    fi

    # Directories, and files that have a Markdown extension.
    while IFS= read -r f; do
        COMPREPLY+=("$f")
    done < <(compgen -d -- "$cur")
    while IFS= read -r f; do
        case $f in
            *.md | *.MD | *.markdown | *.mdown | *.mkd | *.mkdn | *.mdx)
                [[ -d $f ]] || COMPREPLY+=("$f")
                ;;
        esac
    done < <(compgen -f -- "$cur")
}

complete -o filenames -F _mp mp
