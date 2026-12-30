<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# beonux-clock: user manual

`beonux-clock` has no window yet, and nothing rings yet. Today the command says what the clock knows, for a bar or another program.

## The command

| Call | What it does |
| :--- | :--- |
| `beonux-clock status --json` | Writes everything as one line of JSON |
| `beonux-clock status --follow` | Writes that line, and again after each change, until nobody reads any more |
| `beonux-clock --version`, `-V` | Writes the version |
| `beonux-clock --help`, `-h` | Writes a short help |

It ends with 0 when all is right, with 1 when a file cannot be read, and with 2 when the call is wrong.

## The JSON

| Name | What it is |
| :--- | :--- |
| `version` | 1. It goes up when a program that reads the line must change |
| `now` | This moment, in seconds since 1970 |
| `next_alarm` | `null`, or the alarm that rings next: its `id`, `name`, the moment `at` in seconds since 1970, and the `time` of the day |
| `timers` | Each timer: `id`, `name`, `state` (`runs`, `paused` or `over`), `length_ms`, `end_ms` while it runs and `left_ms` while it stands still |
| `stopwatch` | `since_ms`, when it was started, or `null`; and `before_ms`, what it had counted before that |
| `cities` | Each city: `zone`, `city`, `country`, `offset` in seconds from UTC, `offset_until`, when that changes, `time`, `day` (1 is tomorrow, -1 is yesterday), `sunrise`, `sunset` and `is_day` |

A program can count down by itself from `end_ms`, so `--follow` writes nothing while only time goes on.

## The file

`~/.local/state/beonux-clock/clock.txt` has one thing in each line. You can change it with an editor. A line that is not understood is left out.

```text
city Asia/Tokyo
alarm 1 450 31 on - bell Get up
timer 2 600000 paused 420000 chimes Tea
recent 600 chimes Tea
```

| Line | What follows |
| :--- | :--- |
| `city` | The name of a time zone, as in `/usr/share/zoneinfo` |
| `alarm` | Number, minutes after midnight, days, `on` or `off`, when it rings again or `-`, sound, name. The days are a sum: Monday 1, Tuesday 2, Wednesday 4, Thursday 8, Friday 16, Saturday 32, Sunday 64. 0 rings once |
| `timer` | Number, length, `runs` with its end or `paused` with what is left, sound, name. The lengths in milliseconds |
| `recent` | A timer that was started before: its length in seconds, sound, name. The last 8 are kept |
| `watch` | What the stopwatch had counted, and when it was started. Each `round` after it is a mark |

There is room for 99 alarms, 99 timers and 99 cities. A name has at most 60 letters.

## Settings

`TZ=Asia/Tokyo` lets the program take another zone for that of the computer. `TZDIR` names another folder of time zones, and `XDG_STATE_HOME` another place for the file.
