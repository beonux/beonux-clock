// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Round buttons at both edges, and between them what they are about. In a narrow window they
//! stand below it, where the thumbs are, and below each other when their words have no room side by side.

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
            .row_spacing(13)
            .css_classes(["deck"])
            .build();
        for button in [&left, &right] {
            button.set_valign(Align::Center);
        }
        let deck = Self {
            all,
            left,
            right,
            middle: middle.clone().upcast(),
        };
        deck.put(false, false);
        deck
    }

    fn put(&self, is_narrow: bool, is_stacked: bool) {
        let (over, row) = if is_narrow { ((0, 3), 1) } else { ((1, 1), 0) };
        let sides = if is_stacked {
            [Align::Fill; 2]
        } else {
            [Align::Start, Align::End]
        };
        self.left.set_halign(sides[0]);
        self.right.set_halign(sides[1]);
        self.all.attach(&self.middle, over.0, 0, over.1, 1);
        if is_stacked {
            self.all.attach(&self.right, 0, 1, 3, 1);
            self.all.attach(&self.left, 0, 2, 3, 1);
        } else {
            self.all.attach(&self.left, 0, row, 1, 1);
            self.all.attach(&self.right, 2, row, 1, 1);
        }
        self.middle.set_hexpand(true);
        self.right.set_hexpand(is_narrow);
    }

    /// The buttons below the middle where the window is narrow, and there also below each other.
    pub fn turn(&self, is_narrow: bool, is_stacked: bool) {
        for part in [
            &self.middle,
            self.left.upcast_ref(),
            self.right.upcast_ref(),
        ] {
            self.all.remove(part);
        }
        self.put(is_narrow, is_stacked);
    }
}
