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
| `beonux-clock status` and `plan` | [command.rs](../tests/command.rs) |
| The window with its four pages, and ringing | [window.rs](../app/tests/window.rs), on a screen that nobody sees |
| Ringing while the window is closed | the tests of [plan.rs](../src/plan.rs), and [program.rs](../app/tests/support/program.rs) with a systemd that only writes down what it is asked; on 30 December 2026 also by hand in an image of Beonux with the real one, two timers one after the other |
| `make install`, recipes for Arch and Debian, a manual page | `make verify-install`, [PACKAGING.md](PACKAGING.md) |

## Left

| What | Why it is open |
| :--- | :--- |
| Every line of the window reached by a test | `make window` names those that are not |
| Waking a sleeping computer | a person may not do that; it needs a service of the system |
| The clock in the top bar | beonux-shell will read `status --follow` |
| More proofs on the compiled Rust, with Anneal | The decision that makes a timer ring is proved ([ended.rs](../src/timer/ended.rs)). Anneal also reads `is_leap` in [day.rs](../src/day.rs), but its symbolic run stops at the remainder `%`, so that proof has to be written step by step |

## What the owner decides

- The release. [release.yml](../.github/workflows/release.yml) builds one on trial; a signed tag makes a draft.
- crates.io. `publish = false` stays in Cargo.toml until the whole family is released together.
