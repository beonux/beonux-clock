// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The four pages.

use std::cell::Cell;
use std::rc::Rc;

use beonux_clock::book::{Book, Ring};

use crate::session::Session;

pub mod alarms;
pub mod band;
pub mod dial;
pub mod timers;
pub mod watch;
pub mod world;

/// What a page needs from the window: the clock, and a way to change it.
#[derive(Clone)]
pub struct Link {
    /// The clock.
    pub session: Rc<Session>,
    /// Hears what is to ring after a change, and that everything has to be shown again.
    pub after: Rc<dyn Fn(Vec<Ring>)>,
    /// Plays a sound once, so that a person hears what they choose.
    pub hear: Rc<dyn Fn(&str)>,
}

impl std::fmt::Debug for Link {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("Link").finish_non_exhaustive()
    }
}

impl Link {
    /// Change the book, and show it.
    pub fn change(&self, how: impl FnOnce(&mut Book, i64)) {
        (self.after)(self.session.change(how));
    }

    /// Take something away that can come back. `what` says what it was.
    pub fn take_away(&self, what: &'static str, how: impl FnOnce(&mut Book)) {
        (self.after)(self.session.take_away(what, how));
    }
}

/// What a control shows without telling anybody, while the page puts it there.
#[derive(Clone, Debug, Default)]
pub struct Quiet(Rc<Cell<bool>>);

impl Quiet {
    /// Do this without an answer.
    pub fn during(&self, what: impl FnOnce()) {
        self.0.set(true);
        what();
        self.0.set(false);
    }

    /// Whether the page itself is changing it.
    #[must_use]
    pub fn is_on(&self) -> bool {
        self.0.get()
    }
}
