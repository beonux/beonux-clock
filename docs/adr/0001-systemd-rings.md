<!-- SPDX-License-Identifier: GPL-3.0-or-later -->

# ADR 0001: The system rings, and no program waits

- **Status:** Accepted
- **Date:** 2026-12-30
- **Decided by:** The author of the code. The owner confirms it with the signed release

## Context

An alarm has to ring while the window is closed. A program that waits in the background takes memory all day for a moment that may come once.

## Decision

After each change the clock asks systemd for one timer at the next alarm or timer. systemd then starts the window with `--ring`. At sign-in a service plans the next one again.

## What follows

- Nothing of the clock runs while nothing rings. Since 2 January 2027 `systemd-inhibit` holds a lock while something is planned, so that an idle computer stays awake. It takes under 3 MB. The owner decided it.
- Without systemd nothing rings while the window is closed.
- A sleeping computer does not wake: Linux keeps that for the system, not for a person's timer.
- The lock is the one for an idle computer. The lock for sleep would also refuse the person who chooses Sleep.
