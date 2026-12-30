# Architecture of beonux-clock

The part without a window decides everything: what time it is where, what rings next, how much is left. A window and a bar only show it. No function of the library asks for the time itself, but for `system::now`, so a test decides what time it is.

```mermaid
%%{init: {"flowchart": {"nodeSpacing": 48, "rankSpacing": 76}}}%%
flowchart TB
    ZONES["<b>Time zones</b><br/>files of the system"]:::ingress
    FILE["<b>State file</b><br/>clock.txt"]:::storage
    RULES["<b>Rules</b><br/>zone.rs, sun.rs, alarm.rs, timer.rs, watch.rs"]:::security
    STATUS["<b>State as JSON</b><br/>status.rs"]:::control
    READER["<b>Another program</b><br/>follows the lines"]:::ingress
    ZONES --> RULES
    FILE --> RULES
    RULES --> STATUS
    STATUS --> READER
    classDef ingress fill:#E8F0FE,stroke:#1D4ED8,stroke-width:2px,color:#0F172A
    classDef control fill:#FEF3E2,stroke:#9A4A00,stroke-width:2px,color:#0F172A
    classDef security fill:#E7F6EC,stroke:#166534,stroke-width:2px,color:#0F172A
    classDef storage fill:#EEF2F6,stroke:#334155,stroke-width:2px,color:#0F172A
```

Figure 1. How the state comes about - the rules read the time zones of the
system and the file of the person, and the command says the result to another
program as one line of JSON.

**Legend:** blue is outside the clock, grey is what it keeps, green are the
rules, amber is what it says. A solid line shows where data goes.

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
| `src/cli.rs`, `src/main.rs` | The command |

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
| `sum_is_last`, `sum_is_shown` | The rounds add up to what the stopwatch shows | Lean, on a model |

Nothing checks the compiled Rust yet: a proof with Anneal is missing. The models are all there is.

A model is written by hand after the code. The tests hold both together, a proof does not. The models count with whole numbers without an end, and the code with 64 bits.
