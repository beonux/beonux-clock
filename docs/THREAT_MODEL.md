<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Threat model (beonux-clock)

## What is protected

The alarms and timers of a person must not be lost, and nobody else on the computer must read when a person gets up. A file that is damaged or made to do harm must not stop the clock.

Clock has no network, no rights of its own and no unsafe code of its own. GTK, which draws the window, is a large library in C. Clock reads three things from outside: the time zones of the system, its own file, and what a person types.

## Threats

| # | Threat | What stops it | Shown by |
| :--- | :--- | :--- | :--- |
| T1 | A damaged time zone, or one made to do harm | Each count and each place in the file is checked before it is used, and a wrong file is none | the fuzz target `zone` |
| T2 | A damaged file of alarms | A line that is not understood is left out alone | `a_wrong_line_is_left_out_alone` in [tests.rs](../src/book/tests.rs), the fuzz target `book` |
| T3 | A city whose name leads out of the folder of zones | Only the letters of a zone are taken, and no part may be `..` | `is_zone` in [city.rs](../src/city.rs), the fuzz target `typed` |
| T4 | A name that breaks the JSON, or adds a line to the file | Signs that nobody sees go from names, and the rest is quoted | the fuzz target `book` |
| T5 | The clock of the computer is set back or far ahead | A timer never shows more than a day or less than nothing | [Timer.lean](../proofs/ClockProofs/Timer.lean), the tests of [timer.rs](../src/timer.rs) |
| T6 | A file that is too large | At most one megabyte is read | [system.rs](../src/system.rs) |
| T7 | Somebody else on the computer reads the alarms | Only the person can open the file | `nobody_else_can_read_when_a_person_gets_up` in [tests.rs](../src/system/tests.rs) |
| T8 | A name that a person typed becomes a command | systemd gets the moment and fixed words only, and `pw-play` the file of one of four sounds. No shell is asked | `commands` in [plan.rs](../src/plan.rs), `written` in [sound.rs](../app/src/sound.rs) |
| T9 | A change hides an alarm that was to ring | What was to ring in the meantime is looked for before each change | `change` in [session.rs](../app/src/session.rs) |
| T10 | Whoever stands at the locked computer reads the name of an alarm | The lock screen gets the kind and the time only | `the_lock_screen_hears_what_rings` in [tests.rs](../src/system/tests.rs) |

## What is not stopped

- **Another program of the same person.** It can read and change the file, and send a sign to whoever follows.
- **The clock of the computer.** Whoever may set it moves every alarm.
- **A computer that is off or asleep.** Nothing here turns it on or wakes it.
- **Whoever stands at the open computer.** The card that rings shows the name of the alarm. At a locked one they can stop an alarm, as anybody in the room can with an alarm clock.

## Reports

A file that stops the program, or a way to lose alarms, is worth a private report. [SECURITY.md](../SECURITY.md) says how.
