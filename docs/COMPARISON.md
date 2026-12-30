# beonux-clock · choosing where to start

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-clock | A clock that also speaks to other programs | Window, command and Rust library | GTK, systemd, PipeWire |
| GNOME Clocks | A finished clock with a window | World times, alarms, timers, stopwatch | GTK, libadwaita |
| systemd timers | Starting a program at a time | Units that wake the computer | systemd |

[GNOME Clocks](https://apps.gnome.org/Clocks/) is released and part of many distributions; beonux-clock is not released yet. [systemd timers](https://www.freedesktop.org/software/systemd/man/latest/systemd.timer.html) can wake a sleeping computer, which beonux-clock does not do. It uses them to ring while its window is closed.

None of them was measured against this one.
