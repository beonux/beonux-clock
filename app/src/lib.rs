// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The window of the Beonux Clock.
//!
//! [`session`] holds what the clock remembers and changes it, and [`say`] puts
//! it into words. Both need no widget. The rest shows it: the frame with the
//! four pages, and the card that rings.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod about;
pub mod card;
pub mod deck;
pub mod frame;
pub mod glyph;
pub mod maker;
pub mod page;
pub mod parts;
pub mod planner;
pub mod program;
pub mod say;
pub mod session;
pub mod sound;
pub mod wheel;
pub mod window;
