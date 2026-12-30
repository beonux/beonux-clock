# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0

# make test      everything that must pass before a push; CI runs the same
# make install   put the program, its manual page and the licences under DESTDIR
# make coverage  every line, function and region is reached by a test
# make bench     how long each public step takes
# make seeds     every kept input once through its fuzz target, with normal Rust
# make fuzz      run each fuzz target for twenty seconds (nightly)
# make lean      what is proved about the rules, checked by Lean
# make licences  every file names its licence (reuse)

.PHONY: check test fmt lint doc deny complexity dependencies names pages coverage bench seeds fuzz lean licences build install verify-install clean
PREFIX ?= /usr/local
DESTDIR ?=

test: check seeds
	@cargo test --locked

check: fmt lint doc deny complexity dependencies names pages

fmt:
	@cargo fmt -- --check
	@cargo fmt --manifest-path fuzz/Cargo.toml -- --check

lint:
	@cargo clippy --all-targets --locked -- -D warnings

doc:
	@RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --locked

deny:
	@cargo deny --locked check

complexity:
	@python3 -I scripts/complexity_check.py

names:
	@python3 -I scripts/check_names.py
	@python3 -I scripts/check_unsafe.py

dependencies:
	@python3 -I scripts/dependency_check.py

pages:
	@python3 scripts/check-readme.py
	@python3 scripts/check-name.py
	@python3 scripts/check-diagrams.py
	@python3 -I scripts/check_links.py
	@python3 -I scripts/check_versions.py

coverage:
	@cargo llvm-cov --locked --fail-under-lines 100 --fail-under-functions 100 --fail-under-regions 100

bench:
	@cargo bench --locked

seeds:
	@bash scripts/check_seeds.sh

fuzz:
	@for target in zone typed book; do \
		mkdir -p fuzz/found/$$target; \
		cargo +nightly fuzz run $$target fuzz/found/$$target fuzz/corpus/$$target -- \
			-max_total_time=20 -max_len=4000 || exit 1; \
	done

lean:
	@! grep -rnwE 'sorry|admit|axiom|native_decide' proofs --include='*.lean' --exclude-dir=.lake
	@PATH="$$HOME/.elan/bin:$$PATH" bash -c 'cd proofs && lake build'

licences:
	@reuse lint --quiet

build:
	@cargo build --release --locked

install: build
	@install -Dm0755 target/release/beonux-clock "$(DESTDIR)$(PREFIX)/bin/beonux-clock"
	@install -Dm0644 man/beonux-clock.1 "$(DESTDIR)$(PREFIX)/share/man/man1/beonux-clock.1"
	@install -Dm0644 -t "$(DESTDIR)$(PREFIX)/share/licenses/beonux-clock" \
		LICENSES/MIT.txt LICENSES/Apache-2.0.txt

verify-install:
	@$(MAKE) --no-print-directory install PREFIX=/usr DESTDIR="$(CURDIR)/target/stage"
	@python3 -I scripts/check_install.py target/stage
	@python3 -I scripts/check_manual.py man/beonux-clock.1 target/stage/usr/bin/beonux-clock

clean:
	@cargo clean
