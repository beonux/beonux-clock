// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Round buttons at both edges, and between them what they are about. In a narrow window they
//! stand below it, where the thumbs are.

use gtk::prelude::*;
use gtk::Align;

/// See above.
#[derive(Debug)]
pub struct Deck {
    /// All of it.
    pub all: gtk::Grid,
    /// The button at the left edge.
    pub left: gtk::Button,
    /// The one at the right edge, which most people want.
    pub right: gtk::Button,
    middle: gtk::Widget,
}

impl Deck {
    /// Beside each other, as in a wide window.
    #[must_use]
    pub fn new(left: gtk::Button, middle: &impl IsA<gtk::Widget>, right: gtk::Button) -> Self {
        let all = gtk::Grid::builder()
            .row_spacing(21)
            .css_classes(["deck"])
            .build();
        for button in [&left, &right] {
            button.set_valign(Align::Center);
        }
        left.set_halign(Align::Start);
        right.set_halign(Align::End);
        let deck = Self {
            all,
            left,
            right,
            middle: middle.clone().upcast(),
        };
        deck.put(false);
        deck
    }

    fn put(&self, is_narrow: bool) {
        let (over, row) = if is_narrow { ((0, 3), 1) } else { ((1, 1), 0) };
        self.all.attach(&self.middle, over.0, 0, over.1, 1);
        self.all.attach(&self.left, 0, row, 1, 1);
        self.all.attach(&self.right, 2, row, 1, 1);
        self.middle.set_hexpand(true);
        self.right.set_hexpand(is_narrow);
    }

    /// Below each other where the window is narrow.
    pub fn turn(&self, is_narrow: bool) {
        for part in [
            &self.middle,
            self.left.upcast_ref(),
            self.right.upcast_ref(),
        ] {
            self.all.remove(part);
        }
        self.put(is_narrow);
    }
}
