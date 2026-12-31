# Beonux Clock Agent Instructions

Until the owner says that 0.0.1 is ready and merges its pull request to `origin/main`, keep all release work on `feat/v0.0.1`. It has no date.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Release names:** A release is called `beonux-clock 0.0.1 (Prodigy)`. The name of the series is the one in the `AGENTS.md` of beonux-core. Tags and branches have the number only.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Verification:** Run `make test`, `make coverage` and `make lean`, and name what you did not run.
- **Time:** No function of the library asks what time it is, but for `system::now`. A test decides the time.
- **Rust:** 1.85, the version of Debian Stable, for the library and the command; 1.92 for the window, as GTK asks for it. No unsafe code.
- **Dependencies:** None. A new one needs the owner's yes by name.
- **Proofs:** `sorry`, `admit`, `axiom` and `native_decide` stay out. Say "proved" only for what a theorem in `proofs/` states.
