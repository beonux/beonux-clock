# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
complete -c beonux-clock-window -f
complete -c beonux-clock-window -l help -s h -d 'Show the options'
complete -c beonux-clock-window -l help-all -d 'Show all options'
complete -c beonux-clock-window -l help-gapplication -d 'Show the options that GTK adds'
complete -c beonux-clock-window -l page -d 'Open at this page' -x -a 'world alarms stopwatch timers'
complete -c beonux-clock-window -l ring -d 'Ring what is due'
