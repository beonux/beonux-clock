# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
_beonux_clock_window() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    case ${COMP_WORDS[COMP_CWORD - 1]} in
    --page)
        mapfile -t COMPREPLY < <(compgen -W 'world alarms stopwatch timers' -- "$word")
        return
        ;;
    esac
    mapfile -t COMPREPLY < <(compgen -W '-h --help --help-all --help-gapplication --page --ring' -- "$word")
}
complete -F _beonux_clock_window beonux-clock-window
