# Contributing to beonux-clock

1. Branch from `main` as `feat/v<next-version>` (never commit directly to `main`).
2. Run `make test` and `make coverage` locally and ensure all checks pass.
3. Add no unapproved third-party dependencies.
4. Open a pull request against `main`.

## A form of typing a time

Write the test first in `src/words.rs`: the text that a person types, and what it must mean. Add a wrong text that looks like it, so that one form does not swallow another. Then keep both as seeds for the fuzz target `typed`.

## A time zone that is wrong

The zones come from your system and not from this repository. If `date` is wrong as well, report it to the [time zone database](https://www.iana.org/time-zones). If only this program is wrong, open an issue with the name of the zone and the moment.

## Typography

Write command output as plain terminal text. Use Beonux Sans in illustrated release notes. [Beonux typography standard](https://github.com/beonux/beonux-fonts/blob/feat/v0.0.1/docs/TYPOGRAPHY.md).
