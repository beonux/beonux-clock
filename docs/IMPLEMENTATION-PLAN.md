<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Plan of beonux-clock

As of 30 December 2026, for version 0.0.1. Nothing is released yet.

## Done

| What | Shown by |
| :--- | :--- |
| Time zones, calendar, cities, sunrise and sunset | the tests beside the code, [Day.lean](../proofs/ClockProofs/Day.lean), [Zone.lean](../proofs/ClockProofs/Zone.lean), the fuzz target `zone` |
| Alarms, timers and the stopwatch | the tests beside the code, [Alarm.lean](../proofs/ClockProofs/Alarm.lean), [Timer.lean](../proofs/ClockProofs/Timer.lean), [Watch.lean](../proofs/ClockProofs/Watch.lean) |
| Typed times and lengths | the tests of [words.rs](../src/words.rs), the fuzz target `typed` |
| The state file | [tests.rs](../src/book/tests.rs), the fuzz target `book` |
| `beonux-clock status` | [command.rs](../tests/command.rs) |
| `make install`, recipes for Arch and Debian, a manual page | `make verify-install`, [PACKAGING.md](PACKAGING.md) |

## Left

| What | Why it is open |
| :--- | :--- |
| The window, with the pages World, Alarms, Stopwatch and Timers | it is being built; the owner approved the drawings on 30 December 2026 |
| Ringing, also when the window is closed or the computer sleeps | it needs a timer of systemd that wakes the computer |
| The clock in the top bar | beonux-shell will read `status --follow` |
| French names of cities | they are in beonux-i18n |
| A proof on the compiled Rust, with Anneal | Anneal reads `is_leap` in [day.rs](../src/day.rs), but its symbolic run stops at the remainder `%`, so that proof has to be written step by step |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together.
