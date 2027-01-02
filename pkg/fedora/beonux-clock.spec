# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
# Cargo strips the programs, so there is nothing for a package of symbols.
%global debug_package %{nil}

Name:           beonux-clock
Version:        0.0.1
Release:        1%{?dist}
Summary:        World times, alarms, timers and a stopwatch
License:        GPL-3.0-or-later AND (MIT OR Apache-2.0)
URL:            https://github.com/beonux/beonux-clock
Source0:        %{url}/releases/download/v%{version}/%{name}-%{version}.tar.gz
Source1:        %{url}/releases/download/v%{version}/%{name}-%{version}-crates.tar.gz
ExclusiveArch:  x86_64 aarch64

BuildRequires:  cargo >= 1.92
BuildRequires:  gcc
BuildRequires:  make
BuildRequires:  python3
BuildRequires:  pkgconfig(gtk4) >= 4.18
BuildRequires:  systemd-rpm-macros
Requires:       pipewire-utils
Requires:       systemd
Requires:       tzdata

%description
Clock shows the time in the cities of a person with sunrise and sunset, rings
alarms and timers, and counts with rounds. A command says the same to other
programs as JSON, once or after each change.

%prep
%setup -q
# The crates come after the source, because both bring a .cargo/config.toml.
tar -C .. -xf %{SOURCE1}

%build
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make build PREFIX=%{_prefix}

%check
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
cargo test --frozen

%install
export CARGO_NET_OFFLINE=true RUSTFLAGS="--remap-path-prefix=$PWD=/usr/src/%{name}"
make install PREFIX=%{_prefix} DESTDIR=%{buildroot}
# Most crates ask that their licence goes along with the program.
python3 -I scripts/crate_licences.py > %{buildroot}%{_datadir}/licenses/%{name}/crates.txt

%post
%systemd_user_post beonux-clock.service

%preun
%systemd_user_preun beonux-clock.service

%files
%license %{_datadir}/licenses/%{name}
%{_bindir}/beonux-clock
%{_bindir}/beonux-clock-window
%{_userunitdir}/beonux-clock.service
%{_datadir}/applications/org.beonux.Clock.desktop
%{_datadir}/bash-completion/completions/beonux-clock
%{_datadir}/bash-completion/completions/beonux-clock-window
%{_datadir}/fish/vendor_completions.d/beonux-clock-window.fish
%{_datadir}/fish/vendor_completions.d/beonux-clock.fish
%dir %{_docdir}/%{name}
%{_docdir}/%{name}/USER-MANUAL.md
%{_docdir}/%{name}/USER-MANUAL.fr.md
%{_mandir}/man1/beonux-clock-window.1*
%{_mandir}/fr/man1/beonux-clock-window.1*
%{_mandir}/man1/beonux-clock.1*
%{_mandir}/fr/man1/beonux-clock.1*
%{_datadir}/zsh/site-functions/_beonux-clock
%{_datadir}/zsh/site-functions/_beonux-clock-window

%changelog
* Thu Dec 31 2026 Sebastien Rousseau <sebastienrousseau@users.noreply.github.com> - 0.0.1-1
- First package. It is not released yet.
