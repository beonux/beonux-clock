<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# Packaging beonux-clock

For people who make a package for a distribution. Nothing is released yet; the addresses below are those that a release will have. [`pkg/`](../pkg/) has a recipe for Arch and one for Debian and Ubuntu.

## What you take

A release has these files, and `SHA256SUMS` over all of them:

| File | What it is |
| :--- | :--- |
| `beonux-clock-VERSION.tar.gz` | The source, as Git has it at the tag. It needs no crates, so there is nothing else to fetch |
| `beonux-clock-VERSION-x86_64-linux.tar.gz`, `-aarch64-linux.tar.gz` | The built files, laid out as below |
| `beonux-clock-VERSION.spdx.json` | The list of parts |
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

`MIT OR Apache-2.0`. Both texts are in `LICENSES/`.

## What it needs

Rust 1.85 or later, that of Debian Stable, and make. To run it needs the C library and the time zones of the system, `/usr/share/zoneinfo`, which most distributions call `tzdata`. The oldest Rust goes up only when a release says so in the changelog.

## Build and test without a network

```sh
tar xf beonux-clock-0.0.1.tar.gz
cd beonux-clock-0.0.1
CARGO_NET_OFFLINE=true make build
cargo test --frozen
make install PREFIX=/usr DESTDIR=/the/folder/of/your/package
```

## Where the files go

| File below the prefix | What it is |
| :--- | :--- |
| `bin/beonux-clock` | The program, without a window |
| `share/man/man1/beonux-clock.1` | The manual page |
| `share/licenses/beonux-clock/` | The licences |

`make verify-install` compares an installation with this list.
