// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! World times, alarms, timers and a stopwatch: the part of the Beonux Clock
//! that has no window.
//!
//! Every function takes the time as a number, so a test decides what time it
//! is. A moment is counted in seconds since 1970, or in milliseconds where a
//! person can see a hundredth.
//!
//! ```
//! use beonux_clock::zone::Zone;
//!
//! let london = Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").unwrap();
//! assert_eq!(london.at(1_782_864_000).offset, 3600); // 1 July 2026
//! ```

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod alarm;
pub mod book;
pub mod city;
pub mod cli;
pub mod day;
pub mod plan;
pub mod status;
pub mod sun;
pub mod system;
pub mod timer;
pub mod tone;
pub mod watch;
pub mod words;
pub mod zone;
