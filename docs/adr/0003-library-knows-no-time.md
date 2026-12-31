<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0003: The library never asks for the time

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

A clock that asks for the time by itself can be tested only at the moment when somebody looks. The hour when clocks change comes twice a year.

## Decision

Each function gets the time as a number. Only `system::now` asks the computer, and the window and the command call it.

## What follows

- A test decides what time it is, also in the night when clocks change.
- Lean can hold the same rules on a model, because they are plain sums.
