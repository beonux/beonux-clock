// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The frame of the window: the four ways beside the page, or below it where the window is
//! narrow.

use gtk::prelude::*;
use gtk::Orientation;

use beonux_look::button::{words, Weight};
use beonux_look::menu::{self, Line};
use beonux_look::way::{self, Way};
use beonux_texts::Language;

use crate::glyph::{self, Glyph};
use crate::parts::line;

/// The pages: the name for the action, the name to read, and the symbol.
pub const WAYS: [(&str, &str, Glyph); 4] = [
    ("world", "World", Glyph::World),
    ("alarms", "Alarms", Glyph::Alarm),
    ("stopwatch", "Stopwatch", Glyph::Watch),
    ("timers", "Timers", Glyph::Timer),
];
/// The least width of the window. A quarter of a screen of 1280 points is 304.
const LEAST: i32 = 300;
/// What the ground of the ways at the lower edge needs at their left and right.
const EDGES: i32 = 36;

/// Makes a way from its symbol and its name.
type Make = fn(&gtk::Widget, &str) -> Way;

/// The widgets around the pages.
#[derive(Debug)]
pub struct Frame {
    /// All of it.
    pub all: gtk::Overlay,
    /// The pages, by the names of their ways.
    pub pages: gtk::Stack,
    /// The ways beside the page, and those below it.
    pub ways: [Vec<gtk::ToggleButton>; 2],
    /// Says how wide the window is.
    pub ruler: gtk::DrawingArea,
    /// Tells that something could not be kept.
    pub trouble: gtk::Label,
    /// Says what was taken away, and brings it back.
    pub gone: gtk::Box,
    what: gtk::Label,
    base: gtk::Box,
    side: gtk::Box,
    tabs: gtk::Grid,
    top: gtk::WindowHandle,
    left: gtk::Label,
}

/// The menu behind the Beonux symbol.
fn menu(language: &Language) -> gtk::MenuButton {
    let say = |text: &str| language.say(text);
    let names = [
        "New alarm",
        "New timer",
        "Clock User Guide",
        "About Clock",
        "Quit Clock",
    ]
    .map(say);
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    let end = menu::End {
        guide: &names[2],
        about: &names[3],
        quit: &names[4],
    };
    menu::whole(
        &say("Menu"),
        &[
            line("list-add-symbolic", &names[0], "Ctrl N", "win.new::alarms"),
            line("list-add-symbolic", &names[1], "Ctrl T", "win.new::timers"),
        ],
        &end,
    )
}

/// The four ways, with the action that opens each page.
fn ways(language: &Language, size: i32, make: Make) -> Vec<Way> {
    let ways = WAYS.map(|(page, name, glyph)| {
        let way = make(&glyph::new(glyph, size), &language.say(name));
        way.button
            .set_detailed_action_name(&format!("win.page::{page}"));
        way
    });
    ways.into()
}

/// The ways beside the page, below the menu.
fn side(language: &Language) -> gtk::Box {
    let side = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .css_classes(["side"])
        .build();
    side.set_size_request(182, -1);
    // Its words want all the room of a way, and not more of the window.
    side.set_hexpand(false);
    let first = gtk::Box::builder().css_classes(["first"]).build();
    first.append(&menu(language));
    side.append(&gtk::WindowHandle::builder().child(&first).build());
    side
}

/// Says that a change could not be kept.
fn trouble(language: &Language) -> gtk::Label {
    let trouble = line("trouble");
    trouble.set_label(&language.say("The last change could not be kept on this computer."));
    trouble.set_wrap(true);
    trouble.set_visible(false);
    trouble
}

/// What was taken away, and the way back. A screen reader says it by itself.
fn gone(language: &Language) -> (gtk::Box, gtk::Label) {
    let what = gtk::Label::builder()
        .xalign(0.0)
        .wrap(true)
        .hexpand(true)
        .accessible_role(gtk::AccessibleRole::Status)
        .build();
    let undo = words(&language.say("Undo"), Weight::Plain);
    undo.set_action_name(Some("win.undo"));
    let gone = gtk::Box::builder()
        .spacing(13)
        .css_classes(["gone"])
        .visible(false)
        .build();
    gone.append(&what);
    gone.append(&undo);
    (gone, what)
}

/// Without this no window could get narrower than what stands beside each other in it, and it
/// would never hear that it is narrow.
fn room(base: &gtk::Box) -> gtk::ScrolledWindow {
    gtk::ScrolledWindow::builder()
        .child(base)
        .hscrollbar_policy(gtk::PolicyType::External)
        .vscrollbar_policy(gtk::PolicyType::Never)
        .min_content_width(LEAST)
        .build()
}

impl Frame {
    /// Without pages.
    #[must_use]
    pub fn new(language: &Language) -> Self {
        let side = side(language);
        let tabs = gtk::Grid::builder().css_classes(["tabs"]).build();
        let left = line("left");
        left.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let beside = ways(language, 18, way::side);
        beside.iter().for_each(|way| side.append(&way.button));
        beside[WAYS.len() - 1].parts.append(&left);
        let below = ways(language, 21, way::tab);
        for (way, column) in below.iter().zip(0..) {
            // Each takes its part of the room that is left.
            way.button.set_hexpand(true);
            tabs.attach(&way.button, column, 0, 1, 1);
        }
        let pages = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let upper = gtk::Box::builder().css_classes(["upper"]).build();
        upper.append(&menu(language));
        let top = gtk::WindowHandle::builder().child(&upper).build();
        let trouble = trouble(language);
        let (gone, what) = gone(language);
        let right = gtk::Box::new(Orientation::Vertical, 0);
        right.append(&top);
        right.append(&trouble);
        right.append(&pages);
        right.append(&gone);
        right.append(&tabs);
        let base = gtk::Box::new(Orientation::Horizontal, 0);
        base.append(&side);
        base.append(&right);
        let ruler = gtk::DrawingArea::builder()
            .can_target(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        let all = gtk::Overlay::builder().child(&room(&base)).build();
        all.add_overlay(&ruler);
        let buttons = |ways: Vec<Way>| ways.into_iter().map(|way| way.button).collect();
        Self {
            all,
            pages,
            ways: [buttons(beside), buttons(below)],
            ruler,
            trouble,
            gone,
            what,
            base,
            side,
            tabs,
            top,
            left,
        }
    }

    /// Show the page with this name, and mark its way.
    pub fn go(&self, page: &str) {
        self.pages.set_visible_child_name(page);
        for ways in &self.ways {
            for (way, (name, ..)) in ways.iter().zip(WAYS) {
                way.set_active(name == page);
            }
        }
    }

    /// The name of the page that is shown.
    #[must_use]
    pub fn page(&self) -> String {
        self.pages.visible_child_name().unwrap_or_default().into()
    }

    /// The room that all parts need beside each other, in this language and size of text.
    #[must_use]
    pub fn needs(&self) -> i32 {
        self.base.measure(Orientation::Horizontal, -1).0
    }

    /// Put the ways where this width has room for them.
    pub fn turn(&self, is_narrow: bool) {
        self.side.set_visible(!is_narrow);
        self.top.set_visible(is_narrow);
        self.tabs.set_visible(is_narrow);
    }

    /// The ways at the lower edge stand in one row, or in two where the letters are large and the window is narrow.
    /// All are as wide as the longest word, where there is room for that.
    pub fn fold(&self, width: i32) {
        let room = width - EDGES;
        let wide = self.ways[1]
            .iter()
            .map(|way| way.measure(Orientation::Horizontal, -1).0);
        let (all, longest) = wide.fold((0, 0), |(all, longest), one| (all + one, longest.max(one)));
        let row = if all > room { 2 } else { 4 };
        if self.tabs.query_child(&self.ways[1][2]).0 != 2 % row {
            self.put(row);
        }
        self.tabs.set_column_homogeneous(longest * row <= room);
    }

    /// So many ways in a row at the lower edge.
    fn put(&self, row: i32) {
        for (way, at) in self.ways[1].iter().zip(0..) {
            self.tabs.remove(way);
            self.tabs.attach(way, at % row, at / row, 1, 1);
        }
    }

    /// Offer to bring this back.
    pub fn offer(&self, gone: Option<&str>) {
        self.what.set_label(gone.unwrap_or_default());
        self.gone.set_visible(gone.is_some());
    }

    /// The time that is left stands beside Timers, but not while that page is open.
    pub fn tell(&self, left: Option<&str>) {
        let is_open = self.page() == "timers";
        self.left
            .set_label(left.filter(|_| !is_open).unwrap_or_default());
    }
}
