# Beonux Clock Agent Instructions

Until the January 1, 2027 launch merge to `origin/main`, keep all release work on `feat/v0.0.1`. Do not increment the release version or merge the launch PR before then.

- **Versioning:** Starts at `0.0.1` and increments by `0.0.1`.
- **Branching:** Work on `feat/v<next-version>`; `main` stays empty until PR merge.
- **Verification:** Run `make test`, `make coverage` and `make lean`, and name what you did not run.
- **Time:** No function of the library asks what time it is, but for `system::now`. A test decides the time.
- **Rust:** 1.85, the version of Debian Stable, for the library and the command; 1.92 for the window, as GTK asks for it. No unsafe code.
- **Dependencies:** None. A new one needs the owner's yes by name.
- **Proofs:** `sorry`, `admit`, `axiom` and `native_decide` stay out. Say "proved" only for what a theorem in `proofs/` states.
