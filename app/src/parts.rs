// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What several pages are made of.

use beonux_look::button;
use beonux_look::colours::{Colours, DUSK, PORCELAIN};
use beonux_look::style::room;
use gtk::prelude::*;
use gtk::Orientation;

/// A person has made the letters of the desktop larger.
#[must_use]
pub fn has_large_letters() -> bool {
    room(100) < 100
}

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

/// One of the two large round buttons that a page is there for. The main one has the accent.
#[must_use]
pub fn large(symbol: &str, name: &str, is_main: bool) -> gtk::Button {
    let button = button::round(symbol, name);
    enlarge(&button, is_main);
    button
}

/// The same with a word, for what no symbol says. A long word makes it longer than high.
#[must_use]
pub fn large_word(is_main: bool) -> gtk::Button {
    let button = gtk::Button::builder().css_classes(["round"]).build();
    enlarge(&button, is_main);
    button.add_css_class("worded");
    button
}

fn enlarge(button: &gtk::Button, is_main: bool) {
    button::ground(button, is_main);
    button::enlarge(button);
    // After a click the keys still belong to the page.
    button.set_focus_on_click(false);
}

/// A round button with a ground at the end of a row.
#[must_use]
pub fn ball(symbol: &str, name: &str) -> gtk::Button {
    let button = button::round(symbol, name);
    button::ground(&button, false);
    button.set_focus_on_click(false);
    button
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
    /// How long it is until then, where somebody wants to know.
    pub soon: gtk::Label,
}

/// See [`Entry`].
#[must_use]
pub fn entry() -> Entry {
    let (time, note, soon) = (line("digits"), note(""), note(""));
    time.set_ellipsize(gtk::pango::EllipsizeMode::None);
    let words = gtk::Box::new(Orientation::Vertical, 0);
    words.append(&time);
    soon.set_css_classes(&["heading", "soon"]);
    soon.set_visible(false);
    words.append(&note);
    words.append(&soon);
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
        soon,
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

/// The top of a page, with its name. What a person can do there comes after it.
#[must_use]
pub fn head(name: &str) -> (gtk::Box, gtk::Label) {
    let title = line("display");
    title.set_label(name);
    title.set_hexpand(true);
    // As high as what stands beside it, also where nothing does.
    title.set_size_request(-1, 44);
    title.set_accessible_role(gtk::AccessibleRole::Heading);
    let head = gtk::Box::builder()
        .spacing(13)
        .css_classes(["head"])
        .build();
    head.append(&title);
    (head, title)
}

/// The plus in the head of a page. It is the way to a new one, so it is easy to see.
#[must_use]
pub fn plus(name: &str) -> gtk::Button {
    let plus = button::round("list-add-symbolic", name);
    button::ground(&plus, true);
    plus.set_valign(gtk::Align::Center);
    plus
}

/// A page: its head, and below it what can be scrolled.
#[must_use]
pub fn page(head: &gtk::Box, below: &gtk::Box) -> gtk::Box {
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
    all.append(&gtk::WindowHandle::builder().child(head).build());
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
