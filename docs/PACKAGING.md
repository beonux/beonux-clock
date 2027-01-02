<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# Packaging beonux-clock

For people who make a package for a distribution. Nothing is released yet; the addresses below are those that a release will have. [`pkg/`](../pkg/) has recipes for Arch Linux, Fedora, and Debian and Ubuntu. Before each release, CI builds the package on Debian, Ubuntu, Fedora and Arch Linux, installs it, uses it and takes it away.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `beonux-clock-VERSION.tar.gz` | The source, as Git has it at the tag |
| `beonux-clock-VERSION-crates.tar.gz` | Every crate it needs. Unpack it after the source, over it. Then nothing is fetched |
| `beonux-clock-VERSION-x86_64-linux.tar.gz`, `-aarch64-linux.tar.gz` | The built files, laid out as below |
| `beonux-clock-VERSION.spdx.json`, `beonux-clock-VERSION.cdx.json` | The list of parts, as SPDX and as CycloneDX |
| `PKGBUILD` | The recipe for Arch, with the checksum of this release |

## Check where it comes from

The tag is signed with the owner's key. The keys that count are those of [the owner's account on GitHub](https://github.com/sebastienrousseau.keys).

```sh
git tag -v v0.0.1
sha256sum -c SHA256SUMS
gh attestation verify beonux-clock-0.0.1.tar.gz --repo beonux/beonux-clock
```

The last line asks GitHub whether our release workflow built the file.

## Licence

The app is under `GPL-3.0-or-later`, its library under `MIT OR Apache-2.0`. The texts are in `LICENSES/`.

## What it needs

| To build | To run |
| :--- | :--- |
| Rust 1.92 or later, make, pkg-config, Python 3 | systemd, for alarms while the window is closed and for `systemd-inhibit` |
| GTK 4.18 or later, with its headers | GTK 4.18 or later |
| | `pw-play` of PipeWire, for the sounds |
| | The time zones in `/usr/share/zoneinfo` |

- `pw-play` is in `pipewire-audio` on Arch and in `pipewire-bin` on Debian and Ubuntu.
- The window takes its symbols by name from the icon theme that is chosen. [beonux-icons](https://github.com/beonux/beonux-icons) has them all. A theme such as Adwaita lacks `emblem-web-symbolic`, `gnome-break-timer-symbolic` and `emblem-ok-symbolic`, and shows its sign for a missing picture there.
- The library and the command alone build with Rust 1.85, that of Debian Stable, and need no GTK: `cargo build --release --locked`.
- The oldest Rust goes up only when a release says so in the changelog.

## Build and test without a network

```sh
tar xf beonux-clock-0.0.1.tar.gz
tar xf beonux-clock-0.0.1-crates.tar.gz
cd beonux-clock-0.0.1
CARGO_NET_OFFLINE=true make app
cargo test --frozen
make install DESTDIR=/the/folder/of/your/package
```

`cargo test --frozen` tests the library and the command. `make window` needs xvfb and is meant for our CI.

## One step that is yours

`make install` turns nothing on. When a person signs in, `beonux-clock.service` plans the next alarm again, as systemd has forgotten it. Without it an alarm from before a restart rings only after somebody has opened Clock. So let your package turn it on for everybody:

```sh
systemctl --global enable beonux-clock.service
```

Our recipe for Arch does this inside the package. That for Debian does not yet, so there the step is still open.

## Where the files go

| File below the prefix | What it is |
| :--- | :--- |
| `bin/beonux-clock` | The command |
| `bin/beonux-clock-window` | The window, which also rings |
| `share/applications/org.beonux.Clock.desktop` | The entry in the menu |
| `lib/systemd/user/beonux-clock.service` | Plans the next alarm at sign-in |
| `share/man/man1/beonux-clock.1`, `beonux-clock-window.1` | The manual pages |
| `share/bash-completion/completions/`, `share/fish/vendor_completions.d/`, `share/zsh/site-functions/` | What each shell offers on Tab |
| `share/licenses/beonux-clock/` | The licences. The recipes add `crates.txt`, with the licence text of every crate inside the program, as most of them ask |

The prefix is `/usr`. Another one, `make install PREFIX=/usr/local`, is written into the unit as well.

`make verify-install` compares an installation with this list.

The menu entry names the icon `beonux-clock`. It is not in this repository: it belongs to [beonux-icons](https://github.com/beonux/beonux-icons), with a licence of its own.
