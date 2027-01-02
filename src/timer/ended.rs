// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The one decision that makes a timer ring. It needs nothing else, so that
//! Anneal can read this file by itself.

/// Whether a timer that ends at `end` rings at `now`, when the clock last
/// looked at `before`: it has ended since then, and not earlier.
pub(crate) const fn ended(end: i64, before: i64, now: i64) -> bool {
    (before < end) & (end <= now)
}
