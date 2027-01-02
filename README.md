<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

<p align="center">
  <img src="https://cloudcdn.pro/beonux-icons/v1/logos/beonux-icons.svg" alt="Beonux b logo" width="128" />
</p>

<h1 align="center">beonux-clock</h1>

<p align="center">
  Clock for the Beonux desktop: world times, alarms, a stopwatch and timers. In preparation.
</p>

<p align="center">
  <a href="https://github.com/beonux/beonux-clock/actions"><img src="https://img.shields.io/github/actions/workflow/status/beonux/beonux-clock/ci.yml?style=for-the-badge&amp;logo=github" alt="Build" height="28" /></a>
  <a href="https://github.com/beonux/beonux-clock/tree/main"><img src="https://img.shields.io/badge/source-v0.0.1-fc8d62?style=for-the-badge&amp;logo=github" alt="Source v0.0.1" height="28" /></a>
  <a href="DEVELOPMENT.md"><img src="https://img.shields.io/badge/docs-guide-4349C8?style=for-the-badge&amp;labelColor=555555&amp;logo=readthedocs" alt="Docs" height="28" /></a>
  <a href="https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-clock"><img src="https://img.shields.io/ossf-scorecard/github.com/beonux/beonux-clock?style=for-the-badge&amp;label=OpenSSF%20Scorecard&amp;logo=openssf" alt="OpenSSF Scorecard" height="28" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--or--later-blue.svg?style=for-the-badge" alt="License: GPL-3.0-or-later" height="28" /></a>
  <a href="#requirements"><img src="https://img.shields.io/badge/Rust-1.85-93450a.svg?style=for-the-badge&amp;logo=rust" alt="Rust 1.85 or later" height="28" /></a>
</p>

<p align="center">
  <img src="https://cloudcdn.pro/beonux-clock/v1/images/demo-0.0.1.webp" alt="Clock in light beside Clock in dark." width="100%" />
</p>

---

## Contents

**Getting started**

- [Install](#install)
- [Requirements](#requirements)
- [Quick Start](#quick-start)

**The beonux-clock ecosystem**

- [The beonux-clock ecosystem](#the-beonux-clock-ecosystem)

**Reference**

- [Capabilities at a glance](#capabilities-at-a-glance)
- [Ecosystem comparison](#ecosystem-comparison)
- [Benchmarks](#benchmarks)
- [Features](#features)
- [Configuration](#configuration)
- [Examples](#examples)

**Operational**

- [When not to use beonux-clock](#when-not-to-use-beonux-clock)
- [Development](#development)
- [Security](#security)
- [Documentation](#documentation)
- [Stability guarantees](#stability-guarantees)
- [License](#license)

---

## Install

```sh
git clone https://github.com/beonux/beonux-clock.git
cd beonux-clock
make build
```

The window is then `target/release/beonux-clock-window`, and the command `target/release/beonux-clock`. `sudo make install` puts both under `/usr`, with the menu entry; [the page for packagers](docs/PACKAGING.md) says more.

---

## Requirements

Linux with systemd, PipeWire and GTK 4.18 or later. To build it needs Rust 1.92 or later, Git, Make and the headers of GTK. The time zones come from `/usr/share/zoneinfo`, which most distributions call `tzdata`.

The library and the command alone need no GTK and no other crates, and build with Rust 1.85, the version of Debian Stable: `cargo build --release`.

---

## Quick Start

```sh
./target/release/beonux-clock-window
```

Type the name of a city to see its time. Under Alarms, type `730` and press Enter, or press the plus and turn the wheels. Under Timers, turn the wheels and press the round start button. [The user manual](docs/USER-MANUAL.md) has the rest.

---

## The beonux-clock ecosystem

Start with the [Beonux website](https://beonux.com/) for a tour of the desktop, or read the [USB guide](https://github.com/beonux/beonux-core/blob/main/docs/LIVE-ISO.md) to try it on your computer.

| Component | Purpose | Use case |
| :--- | :--- | :--- |
| [beonux.github.io](https://github.com/beonux/beonux.github.io) | The website, beonux.com. | Discover |
| [beonux-wiki](https://github.com/beonux/beonux-wiki) | The handbook, from the first start to troubleshooting. | Discover |
| [beonux-typography](https://github.com/beonux/beonux-typography) | How Beonux uses type, as a website in English and French. | Discover |
| [beonux-core](https://github.com/beonux/beonux-core) | The system image, its installer and its image tests. | Install |
| [beonux-mac](https://github.com/beonux/beonux-mac) | A Mac app that puts Beonux beside macOS. In preparation. | Install |
| [beonux-iso](https://github.com/beonux/beonux-iso) | The earlier builder of a live USB key. Archived: beonux-core does this now. | Install |
| [beonux-calamares](https://github.com/beonux/beonux-calamares) | The earlier graphical installer. Archived: beonux-core does this now. | Install |
| [beonux-shell](https://github.com/beonux/beonux-shell) | The top bar, dock, launcher, control centre and lock screen. | Desktop |
| [beonux-makiniri](https://github.com/beonux/beonux-makiniri) | The window manager of Beonux, and a Mac app with the same layout. | Desktop |
| [beonux-settings](https://github.com/beonux/beonux-settings) | System Settings, one app for every setting. | Desktop |
| [beonux-ai](https://github.com/beonux/beonux-ai) | The offline assistant, off until you turn it on. | Desktop |
| [beonux-fonts](https://github.com/beonux/beonux-fonts) | Beonux Sans, its terminal cut, and fonts for other languages. | Desktop |
| [beonux-icons](https://github.com/beonux/beonux-icons) | The icons, for light and dark. | Desktop |
| [beonux-wallpapers](https://github.com/beonux/beonux-wallpapers) | The wallpapers, each for light and dark. | Desktop |
| [beonux-plymouth](https://github.com/beonux/beonux-plymouth) | The picture while the computer starts. | Desktop |
| [beonux-common](https://github.com/beonux/beonux-common) | The code that the Beonux apps share. In preparation. | Apps |
| [beonux-preview](https://github.com/beonux/beonux-preview) | Pictures and PDF files. In preparation. | Apps |
| [beonux-video](https://github.com/beonux/beonux-video) | Video Player. In preparation. | Apps |
| [beonux-music](https://github.com/beonux/beonux-music) | Audio Player. In preparation. | Apps |
| [beonux-terminal](https://github.com/beonux/beonux-terminal) | Terminal, for people who type commands. In preparation. | Apps |
| [beonux-calculator](https://github.com/beonux/beonux-calculator) | Calculator, with exact fractions, units and a list of sums. In preparation. | Apps |
| [beonux-app-store](https://github.com/beonux/beonux-app-store) | A small set of apps, each tried on Beonux, installed with one press. In preparation. | Apps |
| [beonux-text-editor](https://github.com/beonux/beonux-text-editor) | Write and change texts and code. In preparation. | Apps |
| [beonux-calendar](https://github.com/beonux/beonux-calendar) | Calendar, kept in one file on the computer. In preparation. | Apps |
| [beonux-clock](https://github.com/beonux/beonux-clock) | Clock: world times, alarms, a stopwatch and timers. In preparation. | Apps |
| [beonux-qr](https://github.com/beonux/beonux-qr) | QR codes, as a Rust library. | System |
| [beonux-passkey](https://github.com/beonux/beonux-passkey) | Passkeys kept on the computer. In preparation. | System |
| [beonux-decisions](https://github.com/beonux/beonux-decisions) | The rules for updates and for going back, with their proofs. | System |
| [beonux-upgrade](https://github.com/beonux/beonux-upgrade) | Updates: look for one, try it, keep it or go back. | Maintenance |
| [beonux-recovery](https://github.com/beonux/beonux-recovery) | Tools that repair a computer that does not start. | Maintenance |
| [beonux-press](https://github.com/beonux/beonux-press) | Pictures, artwork and facts for reviewers. | Project |
| [beonux-inventory](https://github.com/beonux/beonux-inventory) | Search everything that Beonux is made of. | System |
| [beonux-i18n](https://github.com/beonux/beonux-i18n) | The words of every translation, their style rules and one check. | Project |
| [.github](https://github.com/beonux/.github) | The page of the organisation and the rules of the community. | Project |

---

## Capabilities at a glance

| Area | Capability | Status |
| :--- | :--- | :--- |
| World times | Time, day, sunrise and sunset of each city, without a network | Works in the tests |
| Alarms | Once or on days of the week, with a name, a sound and "9 minutes more" | Works in the tests |
| Timers | Several at once, each up to a day, with a name. One press starts a recent one again | Works in the tests |
| Setting a time | Wheels for a finger, a mouse, the arrow keys or typed digits | Works in the tests |
| Stopwatch | Up to 999 laps, with the fastest and the slowest | Works in the tests |
| Ringing | Also while the window is closed, as systemd starts it | Works in the tests |
| Other programs | Everything as one line of JSON, once or after each change | Works in the tests |
| Languages | English and French | Works in the tests |
| Staying awake | On Beonux the computer does not go to sleep by itself before a ring | Works in the tests |
| Sleep | An alarm wakes a sleeping computer | Not there |

---

## Ecosystem comparison

| Project | Start here for | What you get | What you need |
| :--- | :---: | :---: | :---: |
| beonux-clock | A clock that also speaks to other programs | Window, command and Rust library | GTK, systemd, PipeWire |
| GNOME Clocks | A finished clock with a window | World times, alarms, timers, stopwatch | GTK, libadwaita |
| systemd timers | Starting a program at a time | Units that wake the computer | systemd |

See [the comparison](docs/COMPARISON.md) for the limits.

---

## Benchmarks

| Scenario | Result | Environment |
| :--- | ---: | :--- |
| Open the window at the page with 99 alarms | 81 ms | Ryzen AI 9 HX 370, 30 December 2026 |
| The state with 99 alarms, timers and cities | 493 µs | Ryzen AI 9 HX 370, 30 December 2026 |

See [every step and how to measure it](docs/BENCHMARKS.md).

---

## Features

### Wheels for the time

A finger, the wheel of a mouse, the arrow keys and typed digits all turn them, and no spelling has to be learned. When a wheel has its digits the next one takes over, so `730` is half past seven. The last eight timers wait below, each with its name, its sound and one button to start it again.

### It reads what a person says

The library also understands typed words, for programs that take text. `7:30 Get up`, `6 pm`, `1930 train` and `7h30 Marché` are times. `10 min tea`, `1h30` and `1:30 egg` are lengths. English and French forms work in both languages.

### It rings while the window is closed

After each change the clock asks systemd to start it at the next alarm or timer, and to keep an idle computer awake until then. When it could not ring in time, as the computer was off or asleep, it says so without a sound.

### The time zones of your system

The clock reads the same files as `date`, with the rules for the years after their last entry. In the hour that comes twice an alarm rings the first time. In the hour that is left out it rings as much later as the clocks go forward.

### Sunrise and sunset without a network

The places come from the list of the time zones on your computer. The equations are the full ones of the solar calculator of the American weather service. A test holds them against a second method for five years: they agree to 15 seconds up to 65 degrees north and south, and to 90 seconds from 68 to 72. Hills and the weather are not counted.

### A file that cannot break it

The clock remembers everything in one short text file. A line that is damaged costs that line and nothing else, and [fuzz targets](fuzz/fuzz_targets/) try what no person would write.

### Rules with a proof

[Lean proofs](proofs/ClockProofs/) show on a model of the code that every day has one date, that an alarm never rings in the past, that a timer ends exactly at zero, that a timer rings once however often the clock looks, and that the rounds add up to the whole. [Anneal](proofs/anneal/ended/Spec.lean) checks the decision that makes a timer ring on the compiled code.

---

## Configuration

| Variable | What it changes |
| :--- | :--- |
| `TZ` | The zone of this computer, by its name, such as `Asia/Tokyo` |
| `TZDIR` | The folder of the time zones |
| `XDG_STATE_HOME` | Where `beonux-clock/clock.txt` is, usually `~/.local/state` |

---

## Examples

After `sudo make install`:

```sh
beonux-clock-window --page=timers
beonux-clock status --json
beonux-clock status --follow
```

`--follow` writes the line again after each change. The library reads what a person types:

```rust
use beonux_clock::words::{length, time};

assert_eq!(time("7:30 Get up"), Some((450, "Get up".into())));
assert_eq!(length("10 min tea"), Some((600, "tea".into())));
```

---

## When not to use beonux-clock

It does not wake a sleeping computer and does not turn one on. A closed lid silences it, so do not rely on it alone when you must get up. It rings only while you are signed in. It does not set the clock of the computer, and it knows only cities that have a time zone of their own.

---

## Development

```sh
make test
make coverage
```

[The guide](DEVELOPMENT.md) lists every command and what it needs.

---

## Security

Clock reads the time zones and its own file, and opens no network connection. It holds no unsafe code of its own. [The threat model](docs/THREAT_MODEL.md) says what it protects. Use the [security policy](SECURITY.md) for vulnerability reports.

---

## Documentation

- [User manual](docs/USER-MANUAL.md), also [in French](docs/USER-MANUAL.fr.md): the window, the command, its JSON and the file. Also [in the Beonux handbook](https://docs.beonux.com/manuals/clock/) from release 0.0.1 on
- [How it is built](docs/ARCHITECTURE.md)
- [Threat model](docs/THREAT_MODEL.md)
- [Dependencies](docs/DEPENDENCIES.md): what comes from elsewhere, and why
- [Check who signed it](docs/VERIFYING.md): commits, tags and files
- [Decisions](docs/adr/README.md): what was decided, and why
- [Plan](docs/IMPLEMENTATION-PLAN.md): what is done and what is left
- [Packaging](docs/PACKAGING.md)
- [Beonux organisation](https://github.com/beonux)

---

## Stability guarantees

Until the first release, the command, the JSON, the file and the library can change. The first number of the JSON, `version`, goes up when a program that reads it must change.

---

## License

The app is under [GPL 3.0 or later](LICENSE). The library in `src`, with the command `beonux-clock`, is under [MIT](LICENSES/MIT.txt) or [Apache 2.0](LICENSES/Apache-2.0.txt), as you prefer.
