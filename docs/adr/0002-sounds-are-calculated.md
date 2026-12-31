<!-- SPDX-License-Identifier: MIT OR Apache-2.0 -->

# ADR 0002: The sounds are calculated

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

An alarm needs a sound. A recording brings a file, a licence and somebody whose name has to stand beside it.

## Decision

`src/tone.rs` calculates four sounds, and PipeWire plays them.

## What follows

- The program needs no sound file, and no licence of somebody else.
- There are four sounds and no way to bring your own in 0.0.1.
