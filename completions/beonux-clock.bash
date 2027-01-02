# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
_beonux_clock() {
    COMPREPLY=()
    local word=${COMP_WORDS[COMP_CWORD]}
    mapfile -t COMPREPLY < <(compgen -W 'status plan --json --follow --version --help' -- "$word")
}
complete -F _beonux_clock beonux-clock
