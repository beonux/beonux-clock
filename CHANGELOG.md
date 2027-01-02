# Changelog

All notable changes to this project will be documented in this file.

## [0.0.1] - Unreleased

### Highlights

* **World times**: the time in your cities, with sunrise and sunset.
* **Alarms that ring with the window closed**: the system starts the clock at the right moment, and no program waits in the background.
* **Timers and a stopwatch**: set with a finger, the mouse, arrow keys or typed digits.

### Changes

- The computer stays awake for an alarm and a timer: on Beonux it does not go to sleep by itself before it rings. The form of an
  alarm says what still silences it.
- What was removed comes back with "Undo" or Ctrl+Z: an alarm, a timer or a city. It was gone at once.
- The next alarm says on its own line when it rings. The block above the list is gone, and so are the key instructions on the card.
- "Stop" stays on the left of the card, for an alarm and for a timer. It changed sides.
- While a timer runs, the plus opens the wheels for one more. The form for it was cut at the lower edge.
- The form says "New Alarm" or "Change Alarm", the plus is easy to see, and the laps stand in the middle of their lines.
- The user guide and the manual pages are there in French too. F1 opens the guide in the language of the person.
- A round button with a word grows with it, and a narrow window shows the fastest and the slowest lap below its name. "Réinitialiser" and "Le plus rapide" had no room.
- The app is under GPL 3.0 or later, like the other apps of Beonux. Its library stays under MIT or Apache 2.0.
- The sun rises and sets at the right minute. It was up to 4 minutes wrong in London, and far more in the north of Norway.
- A press that was meant for a missed alarm no longer stops a timer that has just begun to ring. After such a change the card takes no press for 0.6 seconds.
- The menu behind the b ends like that of every Beonux app: the user guide, which F1 opens too, "About Clock" with the version, the licence and the website, and "Quit Clock".
- The words of a button stay in one line where there is room. "+1 min" took two.
- A timer that ends while the computer sleeps rings as soon as it wakes. It waited behind the card of a missed alarm.
  The page of the timers says what happens during sleep.
- The page of the alarms says that they ring only while you are signed in and the computer is awake. Only the manual said it.
- The window comes also when you open the app at the moment in which it ends. Nothing came then.
- A release needs the day of its version in this file, and its tag a commit of the main branch.
- Letters follow the text size that a person chose for the desktop. Nothing is cut with the largest ones in a window of 302 points, in
  English and French: the four ways stand in two rows there, and so does each lap.
- With the largest letters a long word, such as "Démarrer", stays off the ends of its round button.
- Symbols that the icons of another desktop do not have are shown by a similar one.
- The window comes after a second where the portal of the desktop does not answer. It did not come at all there.
- Every page fits at half and at a quarter of a small screen, in English and French. The buttons that start a timer or the stopwatch were
  cut off there. The window measures how much room its pages need, and a slim one has smaller digits. No word touches the end of a band
  or of a button there, in French either.
- The lock screen can say what rings and stop it: Clock tells it the time, never the name, and hears `stop` and `later`.
- Quiet text by night and the accent by day are a shade clearer, so words reach 7 to 1 under the pointer too.
- `make uninstall` takes away each file by its name, and a folder only when it is empty.
- A release has its list of parts as CycloneDX too, beside SPDX. Tests hold the text of a release, both lists and the form of the pages.
- [COMPARISON.md](docs/COMPARISON.md) has the steps for people who come from another clock.
- CI checks the form of every page.
- A release is described in the layout of the organisation: highlights, changes, checksums. Each package is built, installed,
  used and taken away on Debian, Ubuntu, Fedora and Arch Linux before a release.
- `KEYS.asc` has the owner's keys, and `docs/VERIFYING.md` says how to check a commit, a tag and a file with them.
- bash, fish and zsh offer the options on Tab.
- `beonux-clock-window` has a manual page and answers `--help`. A wrong option ends it; it opened the window before.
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
