// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What several pages are made of.

use beonux_look::colours::{Colours, DUSK, PORCELAIN};
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::{Align, Orientation};

use crate::glyph::{round, Glyph};

/// A line of text that is cut with three dots where there is no room.
#[must_use]
pub fn line(class: &str) -> gtk::Label {
    gtk::Label::builder()
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .css_classes(class.split(' ').collect::<Vec<_>>())
        .build()
}

/// A text of as many lines as it needs.
#[must_use]
pub fn note(text: &str) -> gtk::Label {
    gtk::Label::builder()
        .label(text)
        .xalign(0.0)
        .wrap(true)
        .css_classes(["note"])
        .build()
}

/// A button with a word on it. `class` is `plain` or `main`.
#[must_use]
pub fn button(word: &str, class: &str) -> gtk::Button {
    gtk::Button::builder()
        .label(word)
        // After a click the keys still belong to the page.
        .focus_on_click(false)
        .css_classes([class])
        .build()
}

/// The name of a part of a page.
#[must_use]
pub fn heading(text: &str) -> gtk::Label {
    let label = line("part");
    label.set_label(text);
    label.set_accessible_role(gtk::AccessibleRole::Heading);
    label
}

/// A line of a list: large digits, and below them what they are.
#[derive(Clone, Debug)]
pub struct Entry {
    /// All of it.
    pub all: gtk::Box,
    /// The part that takes a press.
    pub press: gtk::Button,
    /// The digits.
    pub time: gtk::Label,
    /// What they are.
    pub note: gtk::Label,
}

/// See [`Entry`].
#[must_use]
pub fn entry() -> Entry {
    let (time, note) = (line("digits"), note(""));
    time.set_ellipsize(gtk::pango::EllipsizeMode::None);
    let words = gtk::Box::new(Orientation::Vertical, 0);
    words.append(&time);
    words.append(&note);
    let press = gtk::Button::builder()
        .child(&words)
        .focus_on_click(false)
        .hexpand(true)
        .css_classes(["open"])
        .build();
    let all = gtk::Box::new(Orientation::Vertical, 0);
    all.append(&press);
    Entry {
        all,
        press,
        time,
        note,
    }
}

impl Entry {
    /// Quieter, because it is off.
    pub fn set_quiet(&self, is_quiet: bool) {
        if is_quiet {
            self.time.add_css_class("off");
        } else {
            self.time.remove_css_class("off");
        }
    }
}

/// The top of a page: its name, the field in which a person types what they want, and a plus.
#[derive(Debug)]
pub struct Head {
    /// All of it.
    pub all: gtk::Box,
    /// The field. A page without one hides it.
    pub field: gtk::Entry,
    /// Opens the wheels. A page without them hides it.
    pub plus: gtk::Button,
}

impl Head {
    /// With the name of the page, what the field takes as an example, and what the plus adds.
    #[must_use]
    pub fn new(name: &str, hint: &str, more: &str) -> Self {
        let title = line("display");
        title.set_label(name);
        title.set_hexpand(true);
        // As high as the field beside it, also where there is none.
        title.set_size_request(-1, 44);
        title.set_accessible_role(gtk::AccessibleRole::Heading);
        let field = gtk::Entry::builder()
            .placeholder_text(hint)
            .valign(Align::Center)
            .css_classes(["field"])
            .visible(!hint.is_empty())
            .build();
        field.set_size_request(233, -1);
        field.update_property(&[Property::Label(hint)]);
        field.connect_changed(|field| field.remove_css_class("wrong"));
        let plus = round(Glyph::Plus, more);
        plus.set_valign(Align::Center);
        plus.set_visible(!more.is_empty());
        let all = gtk::Box::builder()
            .spacing(13)
            .css_classes(["head"])
            .build();
        all.append(&title);
        all.append(&field);
        all.append(&plus);
        Self { all, field, plus }
    }

    /// A narrow window has no room for the field beside the name. It goes below it, or away where
    /// the wheels do the same.
    pub fn turn(&self, is_narrow: bool, needs_field: bool) {
        let is_below = is_narrow && needs_field;
        let way = if is_below {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        };
        self.all.set_orientation(way);
        self.field.set_hexpand(is_below);
        self.field.set_visible(needs_field || !is_narrow);
    }

    /// Show that nobody understood what was typed.
    pub fn refuse(&self) {
        self.field.add_css_class("wrong");
        self.field.error_bell();
    }
}

/// A page: its head, and below it what can be scrolled.
#[must_use]
pub fn page(head: &Head, below: &gtk::Box) -> gtk::Box {
    let all = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .css_classes(["page"])
        .build();
    below.add_css_class("below");
    let scrolled = gtk::ScrolledWindow::builder()
        .child(below)
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .build();
    // A person can take hold of the window there, and move it.
    all.append(&gtk::WindowHandle::builder().child(&head.all).build());
    all.append(&scrolled);
    all
}

/// Take away everything that is in a box.
pub fn clear(from: &gtk::Box) {
    while let Some(child) = from.first_child() {
        from.remove(&child);
    }
}

/// The theme that a widget wears. Its text is light in the dark one.
#[must_use]
pub fn theme(widget: &impl IsA<gtk::Widget>) -> Colours {
    let text = widget.color();
    if text.red() + text.green() + text.blue() > 1.5 {
        DUSK
    } else {
        PORCELAIN
    }
}

/// Draw with this colour.
pub fn ink(cr: &gtk::cairo::Context, colour: &str) {
    // Our own colours are always written right.
    let colour = gtk::gdk::RGBA::parse(colour).unwrap_or(gtk::gdk::RGBA::BLACK);
    cr.set_source_color(&colour);
}
