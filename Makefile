# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make app       the command and the window, fast
# make install   put them, the menu entry, the unit for systemd, the manual page and the licences
#                under DESTDIR
# make window    the window: lint, every line and region reached by a test, and how long a person
#                waits. It needs GTK 4.18, and xvfb for a screen that nobody sees
# make coverage  every line, function and region is reached by a test
# make bench     how long each public step takes
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      run each fuzz target for twenty seconds (nightly)
# make lean      what is proved about the rules, checked by Lean
# make anneal    what is proved about the compiled Rust, checked by Anneal
# make licences  every file names its licence (reuse)

# The library, FFI and command build without GTK. `make window` is for the window.
CORE := -p beonux-clock -p beonux-clock-ffi
# Another screen that nobody sees can take the place of xvfb: make window SCREEN='...'
SCREEN ?= env GDK_BACKEND=x11 xvfb-run -a
# The tests have settings of their own, and the program that draws the screen does not get them.
ALONE := env GSK_RENDERER=cairo GSETTINGS_BACKEND=memory GTK_A11Y=none GSETTINGS_SCHEMA_DIR=$(CURDIR)/target/schemas

.PHONY: uninstall check test app build install verify-install window macos macos-test macos-coverage macos-install macos-uninstall fmt lint doc deny complexity dependencies names pages coverage bench seeds fuzz lean anneal licences clean
PREFIX ?= /usr
DESTDIR ?=

test: check seeds
	@cargo test --locked $(CORE)

# Recipes for packages call it like this in every repository.
build: app

app:
	@cargo build --release --locked --workspace --bins

# The unit names the program with its folder, which is another one with another PREFIX.
install: app
	@install -Dm0755 -t "$(DESTDIR)$(PREFIX)/bin" target/release/beonux-clock target/release/beonux-clock-window
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/applications" app/data/org.beonux.Clock.desktop
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/lib/systemd/user" app/data/beonux-clock.service
	@sed -i 's|^ExecStart=/usr/bin/|ExecStart=$(PREFIX)/bin/|' "$(DESTDIR)$(PREFIX)/lib/systemd/user/beonux-clock.service"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/man/man1" man/beonux-clock.1 man/beonux-clock-window.1
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/man/fr/man1" man/fr/beonux-clock.1 man/fr/beonux-clock-window.1
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock" LICENSES/GPL-3.0-or-later.txt LICENSES/MIT.txt LICENSES/Apache-2.0.txt
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/doc/beonux-clock" docs/USER-MANUAL.md docs/USER-MANUAL.fr.md
	@install -Dm0644 completions/beonux-clock.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-clock"
	@install -Dm0644 completions/beonux-clock-window.bash "$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-clock-window"
	@install -Dm0644 completions/beonux-clock-window.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-clock-window.fish"
	@install -Dm0644 completions/beonux-clock.fish "$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-clock.fish"
	@install -Dm0644 completions/_beonux-clock "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-clock"
	@install -Dm0644 completions/_beonux-clock-window "$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-clock-window"

uninstall:
	@rm -f "$(DESTDIR)$(PREFIX)/bin/beonux-clock" \
		"$(DESTDIR)$(PREFIX)/bin/beonux-clock-window" \
		"$(DESTDIR)$(PREFIX)/lib/systemd/user/beonux-clock.service" \
		"$(DESTDIR)$(PREFIX)/share/applications/org.beonux.Clock.desktop" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-clock" \
		"$(DESTDIR)$(PREFIX)/share/bash-completion/completions/beonux-clock-window" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-clock-window.fish" \
		"$(DESTDIR)$(PREFIX)/share/fish/vendor_completions.d/beonux-clock.fish" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-clock.1" \
		"$(DESTDIR)$(PREFIX)/share/man/fr/man1/beonux-clock.1" \
		"$(DESTDIR)$(PREFIX)/share/man/man1/beonux-clock-window.1" \
		"$(DESTDIR)$(PREFIX)/share/man/fr/man1/beonux-clock-window.1" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-clock" \
		"$(DESTDIR)$(PREFIX)/share/zsh/site-functions/_beonux-clock-window"
	@rm -f "$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock/GPL-3.0-or-later.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock/MIT.txt" \
		"$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock/Apache-2.0.txt"
	@rm -f "$(DESTDIR)$(PREFIX)/share/doc/beonux-clock/USER-MANUAL.md"
	@rm -f "$(DESTDIR)$(PREFIX)/share/doc/beonux-clock/USER-MANUAL.fr.md"
	@# A folder goes only when it is empty: what somebody else put there stays.
	@rmdir "$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock" 2>/dev/null || true
	@rmdir "$(DESTDIR)$(PREFIX)/share/doc/beonux-clock" 2>/dev/null || true

verify-install:
	@rm -rf target/stage
	@$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-clock.1 target/stage/usr/bin/beonux-clock
	@python3 -I scripts/check_manual.py man/fr/beonux-clock.1 target/stage/usr/bin/beonux-clock
	@python3 -I scripts/check_manual.py man/beonux-clock-window.1 target/stage/usr/bin/beonux-clock-window --help-all
	@python3 -I scripts/check_manual.py man/fr/beonux-clock-window.1 target/stage/usr/bin/beonux-clock-window --help-all
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-clock
	@python3 -I scripts/check_completions.py target/stage/usr/bin/beonux-clock-window
	@touch target/stage/usr/share/licenses/beonux-clock/of-somebody-else
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@rm target/stage/usr/share/licenses/beonux-clock/of-somebody-else # it stayed, or this fails
	@$(MAKE) --no-print-directory uninstall PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage --gone
	@test ! -e target/stage/usr/share/licenses/beonux-clock

window:
	@cargo clippy -p beonux-clock-app --all-targets --locked -- -D warnings
	@RUSTDOCFLAGS='-D warnings' cargo doc -p beonux-clock-app --no-deps --locked
	@mkdir -p target/schemas && glib-compile-schemas --strict --targetdir=target/schemas app/tests/schemas
	@$(SCREEN) $(ALONE) bash scripts/coverage.sh app
	@$(SCREEN) $(ALONE) cargo bench --locked -p beonux-clock-app

MACOS_APP_DIR ?= /Applications

macos:
	@scripts/build_macos.sh app

macos-test:
	@scripts/build_macos.sh test

macos-coverage:
	@python3 -I scripts/coverage_swift.py

macos-install: macos
	@mkdir -p "$(MACOS_APP_DIR)"
	@rm -rf "$(MACOS_APP_DIR)/Beonux Clock.app"
	@cp -R "dist/Beonux Clock.app" "$(MACOS_APP_DIR)/Beonux Clock.app"

macos-uninstall:
	@rm -rf "$(MACOS_APP_DIR)/Beonux Clock.app"

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt --all -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy $(CORE) --all-targets --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc $(CORE) --no-deps --locked

deny:
	@cargo deny --locked --workspace check

complexity:
	@python3 -I scripts/complexity_check.py

names:
	@python3 -I scripts/check_names.py
	@python3 -I scripts/check_unsafe.py ffi/src/lib.rs

dependencies:
	@python3 -I scripts/dependency_check.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_form.py
	@python3 -B -m unittest discover -q -s tests
	@python3 -I scripts/check_versions.py

coverage:
	@cargo llvm-cov --locked $(CORE) --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	@cargo bench --locked $(CORE)

seeds:
	@bash scripts/check_seeds.sh

fuzz:
	@for target in zone typed book; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=20 -max_len=4000 || exit 1; \
	done

# What is proved about the compiled Rust, checked by Anneal.
anneal:
	@cargo anneal verify --request proofs/anneal/ended.json

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

licences:
	@reuse lint --quiet

clean:
	@cargo clean
