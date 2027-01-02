# Development (beonux-clock)

| Command | What it does | Needs |
| :--- | :--- | :--- |
| `make test` | Format, lints, documentation, licences of crates, complexity, pages, tests | cargo-deny, rust-code-analysis-cli |
| `make app`, `make install DESTDIR=…` | Builds the command and the window, and puts them where a package has them | GTK 4.18 |
| `make window` | The window: lints, every line, function and region reached by a test on a screen that nobody sees, and how long a person waits | GTK 4.18, xvfb, llvm-tools |
| `make verify-install` | Installs into `target/stage`, tries the program there, and compares the files and the manual page with what they must be | GTK 4.18; groff for the layout of the page |
| `scripts/release.sh beonux-clock source` | Writes the archives of a release into `dist/`, and sends nothing | Rust, Git |
| `make coverage` | Fails below 100 percent of lines, functions and regions | cargo-llvm-cov |
| `make bench` | Times each public step, and fails when one is over its limit | Rust |
| `make seeds` | Replays every kept input through its fuzz target | a C++ compiler |
| `make fuzz` | Runs each fuzz target for twenty seconds | nightly Rust, cargo-fuzz |
| `make lean` | Checks the proofs of the rules | Lean, by elan |
| `make anneal` | Checks what is proved about the compiled Rust | cargo-anneal, as in [ci.yml](.github/workflows/ci.yml) |
| `make licences` | Checks that every file names its licence | reuse |

`cargo build` builds the library and the command alone and needs Rust only.

`pre-commit install --hook-type pre-commit --hook-type pre-push` runs the quick checks before each commit and `make test` before each push.

An editor that knows containers opens `.devcontainer`, which has all that these commands need except Lean, Anneal and the fuzzers.

## Why 100 percent

An alarm that stays silent is found out too late. So the limit of `make coverage` is every line and every region, and not a number below it. With 95 percent, somebody would have to decide with each change which lines may stay out. Those would be the ones for a broken file or a full disk.

A line that no test can reach is written in another way or taken out. The number says only that each line ran. Whether the answer was right is for the tests themselves, the fuzzer and the proofs.

## A release

1. The branch `feat/v<next>` holds everything for the release. Raise `version` in Cargo.toml by 0.0.1; `make pages` names every other file that must follow.
2. Start the workflow Release by hand. It is a trial, and keeps its files for a week.
3. Merge into `main`, and wait until its checks are green.
4. The owner signs and pushes the tag `v<version>`. The workflow checks the signature and makes a draft, and the owner publishes it.

See `AGENTS.md` for repository rules and versioning (`0.0.1` increments).
