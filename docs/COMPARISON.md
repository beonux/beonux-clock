# beonux-clock · choosing where to start

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-clock | A clock that also speaks to other programs | Window, command and Rust library | GTK, systemd, PipeWire |
| GNOME Clocks | A finished clock with a window | World times, alarms, timers, stopwatch | GTK, libadwaita |
| systemd timers | Starting a program at a time | Units that wake the computer | systemd |

[GNOME Clocks](https://apps.gnome.org/Clocks/) is released and part of many distributions; beonux-clock is not released yet. [systemd timers](https://www.freedesktop.org/software/systemd/man/latest/systemd.timer.html) can wake a sleeping computer, which beonux-clock does not do. It uses them to ring while its window is closed.

None of them was measured against this one.

## Coming from GNOME Clocks

There is no file to bring along, so write your cities and alarms once more. It is quick with the keyboard: type a city and press Enter; type `730` for an alarm and press Enter. The days and the sound are below the wheels.

Remove or turn off the alarms in the old clock, or both ring.

If you have many, write them into the file, one on each line. The [manual](USER-MANUAL.md#the-file) says what each part means:

```sh
mkdir -p ~/.local/state/beonux-clock
printf '%s\n' 'city Asia/Tokyo' 'alarm 1 450 31 on - bell Get up' >> ~/.local/state/beonux-clock/clock.txt
beonux-clock plan
```

This is an alarm at 7:30 (450 minutes after midnight) from Monday to Friday (31). `plan` tells systemd about it. Do this while the window is closed.

## Coming from a timer of systemd, or from at and sleep

Keep them for programs. Clock only rings, and needs you to be signed in. For something that rings, a line such as the one above takes their place, and `beonux-clock status --json` tells a script what comes next.
