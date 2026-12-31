# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

- `docs/DEPENDENCIES.md` gives the reason for each package from elsewhere, and `make dependencies` fails when one has none. A security
  report gets an answer within 14 days.
- The check for functions that are hard to read measures every Rust and Python file that git knows. It had a list of folders.
- Add time zones, read from the files of the system, and the calendar.
- Add cities with sunrise and sunset, from the list of the system.
- Add alarms, timers and a stopwatch with rounds.
- Add the reading of typed times and lengths, in English and French.
- Add the window: world times, alarms, a stopwatch and timers, in English and French.
- Set times with wheels, by finger, mouse, arrow keys or typed digits, and start a recent timer again with one press.
- Ring with one of four calculated sounds, also while the window is closed, as systemd starts the clock at the next ring.
- Remember the last eight timers in the state file.
- End the program with its last window. It stayed in the memory before, without a window.
- Add `beonux-clock plan`, which asks systemd for the next ring.
- Add `beonux-clock status`, which says everything as JSON, once or after each change.
- Keep the sound of an alarm one word, so that no part of it moves into the name. A fuzz target found this.
- Let only the person read the file with the alarms.
- Add a user manual, a manual page, recipes for Arch and Debian, and a release on trial with a list of its parts.
- Draw a wheel anew all over when it turns. A thin line of the last number could stay beside the new one.
