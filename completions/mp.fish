# fish completion for mp

complete -c mp -s w -l width -x -d 'Wrap output at COLS columns'
complete -c mp -s p -l pager -d 'Send output through a pager'
complete -c mp -l no-pager -d 'Do not use a pager'
complete -c mp -s c -l color -f -a 'auto always never' -d 'Colorize output'
complete -c mp -s t -l theme -x -a 'dark light' -d 'Colour theme'
complete -c mp -s h -l help -d 'Display help and exit'
complete -c mp -s V -l version -d 'Output version information and exit'
