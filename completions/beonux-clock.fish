# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
complete -c beonux-clock -f
complete -c beonux-clock -n __fish_use_subcommand -a status -d 'Say everything as JSON'
complete -c beonux-clock -n __fish_use_subcommand -a plan -d 'Plan the next ring'
complete -c beonux-clock -l json -d 'Write one line of JSON'
complete -c beonux-clock -l follow -d 'Write a line after each change'
complete -c beonux-clock -l version -d 'Show the version'
complete -c beonux-clock -l help -d 'Show the help'
