# Architecture of beonux-clock

The library decides everything: what time it is where, what rings next, how much is left. The window and a bar only show it. No function of the library asks for the time itself, but for `system::now`, so a test decides what time it is.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    ZONES["<b>Time zones</b><br/>files of the system"]:::ingress
    FILE["<b>State file</b><br/>clock.txt"]:::storage
    RULES["<b>Rules</b><br/>zone.rs, sun.rs, alarm.rs, timer.rs, watch.rs"]:::security
    STATUS["<b>State as JSON</b><br/>status.rs"]:::control
    READER["<b>Another program</b><br/>follows the lines"]:::ingress
    WINDOW["<b>Window</b><br/>app/, shows, changes and rings"]:::control
    PLAN["<b>systemd</b><br/>starts the window at the next ring"]:::ingress
    ZONES --> RULES
    FILE --> RULES
    RULES --> STATUS
    STATUS --> READER
    RULES --> WINDOW
    WINDOW --> FILE
    WINDOW --> PLAN
    PLAN --> WINDOW
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How the parts work together - the rules read the time zones of the
system and the file of the person. The window shows the result, writes each
change and asks systemd for the next ring. The command says the same to another
program as one line of JSON.

**Legend:** blue is outside the clock, grey is what it keeps, green are the
rules, amber is what shows or says the result. A solid line shows where data goes.

**Terms & units:** JSON: a text format for data. Moments are in seconds since
1970, and in milliseconds for timers and the stopwatch.

| Part | What it does |
| :--- | :--- |
| `src/day.rs` | The calendar: the number of a day and its date |
| `src/zone.rs`, `src/zone/rule.rs` | Time zones: the files of the system, and the rule for the years after them |
| `src/city.rs`, `src/sun.rs` | Cities, sunrise and sunset |
| `src/alarm.rs`, `src/timer.rs`, `src/watch.rs` | Alarms, timers and the stopwatch |
| `src/words.rs` | What a person types |
| `src/book.rs` | What the clock remembers, as a text |
| `src/status.rs` | The same as JSON |
| `src/system.rs` | The only part that touches files, sockets and the clock of the computer |
| `src/plan.rs` | Asks systemd for the next ring |
| `src/tone.rs` | Calculates the four sounds, so that no recording comes with the program |
| `src/cli.rs`, `src/main.rs` | The command |
| `app/src/session.rs`, `app/src/say.rs` | What the window knows and says, without a widget |
| `app/src/window.rs`, `app/src/page/` | The window and its four pages |
| `app/src/card.rs`, `app/src/sound.rs` | The card that rings, and what is heard |

The library and the command have no other crates. The window has GTK, and beonux-common for the colours and the translations.

## How it rings

After each change the window asks systemd for one timer of the session, `beonux-clock-next-` with the moment in its name, at the next alarm or timer. That starts `beonux-clock-window --ring`. If the window is open already, the running program gets the word instead, so nothing rings twice.

Beside that timer stands the lock `beonux-clock-awake-`, a `systemd-inhibit` for an idle computer. A desktop that honours it, as Beonux does, does not go to sleep by itself before the ring. Sleep that a person chooses and a closed lid go on as before. The lock goes with the next change, or ten minutes after the ring, when the card is quiet.

systemd forgets the timer when the person signs out. `beonux-clock.service` runs `beonux-clock plan` at the next sign-in. A timer of a person cannot wake a sleeping computer: Linux keeps that for the system.

`pw-play` of PipeWire plays the sound, for at most ten minutes. The card stays until somebody has seen it.

The lock screen covers the card. So while something rings, `$XDG_RUNTIME_DIR/beonux-clock-ringing.json` has one line:

```json
{"kind":"alarm","time":"07:30"}
```

`kind` is `alarm` or `timer`, and `time` is the text on the card. The file goes when the card closes, and at the next start if the clock was stopped. The lock screen presses the buttons with `gapplication action org.beonux.Clock stop`, or `later` in the place of `stop`. Without a card both do nothing.

## How a change gets round

Whoever changes the file writes a new one beside it and puts it in the place of the old one, so nobody reads half a file. Then it sends an empty message to each socket in `$XDG_RUNTIME_DIR/beonux-clock/listeners`. `status --follow` has such a socket, wakes, and writes a line when something other than the time is new.

## What is proved

| Theorem | What it says | Checked by |
| :--- | :--- | :--- |
| `number_fromNumber`, `fromNumber_number` | Every day has one date, and every date of the calendar one day | Lean, on a model |
| `last_change_counts`, `before_all` | At each moment the last change of the clocks counts that is not after it, and before the first one the beginning of the zone | Lean, on a model |
| `next_later` | The next ringing of an alarm is never over and never now, in whatever zone | Lean, on a model |
| `next_within_week` | An alarm that is on rings within seven days, where clocks are not changed | Lean, on a model |
| `left_never_grows`, `zero_at_end`, `pause_keeps_rest` | What is left of a timer never grows, is zero exactly at its end, and stays the same while it stands still | Lean, on a model |
| `rings_once`, `rings_when_newly_over` | A timer rings once, however often the clock looks | Lean, on a model |
| `ended` | For all moments of 64 bits a timer rings exactly when its end lies after the last look and not after now, and the function never panics | Anneal, on the compiled Rust |
| `sum_is_last`, `sum_is_shown` | The rounds add up to what the stopwatch shows | Lean, on a model |

Anneal is alpha software, and its receipt says "experimental". It checks that one function; all other rules are proved on models only.

A model is written by hand after the code. The tests hold both together, a proof does not. The models count with whole numbers without an end, and the code with 64 bits.
