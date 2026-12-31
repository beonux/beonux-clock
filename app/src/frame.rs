// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The frame of the window: the four ways beside the page, or below it where the window is
//! narrow.

use gtk::prelude::*;
use gtk::Orientation;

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
    base: gtk::Box,
    side: gtk::Box,
    tabs: gtk::Box,
    top: gtk::WindowHandle,
    left: gtk::Label,
}

/// The menu behind the Beonux symbol.
fn menu(language: &Language) -> gtk::MenuButton {
    let say = |text: &str| language.say(text);
    let names = ["New alarm", "New timer", "Close"].map(say);
    let line = |symbol, name, keys, action| Line {
        symbol,
        name,
        keys,
        action,
    };
    menu::of(
        &say("Menu"),
        &[
            line("list-add-symbolic", &names[0], "Ctrl N", "win.new::alarms"),
            line("list-add-symbolic", &names[1], "Ctrl T", "win.new::timers"),
            line("window-close-symbolic", &names[2], "Ctrl W", "window.close"),
        ],
    )
}

/// The four ways, with the action that opens each page.
fn ways(language: &Language, into: &gtk::Box, size: i32, make: Make) -> Vec<Way> {
    let ways = WAYS.map(|(page, name, glyph)| {
        let way = make(&glyph::new(glyph, size), &language.say(name));
        way.button
            .set_detailed_action_name(&format!("win.page::{page}"));
        into.append(&way.button);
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
        let tabs = gtk::Box::builder()
            .homogeneous(true)
            .css_classes(["tabs"])
            .build();
        let left = line("left");
        left.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let beside = ways(language, &side, 18, way::side);
        beside[WAYS.len() - 1].parts.append(&left);
        let below = ways(language, &tabs, 21, way::tab);
        // Each takes its part of the room that is left.
        below.iter().for_each(|way| way.button.set_hexpand(true));
        let pages = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let upper = gtk::Box::builder().css_classes(["upper"]).build();
        upper.append(&menu(language));
        let top = gtk::WindowHandle::builder().child(&upper).build();
        let trouble = trouble(language);
        let right = gtk::Box::new(Orientation::Vertical, 0);
        right.append(&top);
        right.append(&trouble);
        right.append(&pages);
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
    pub fn turn(&self, is_narrow: bool, is_slim: bool) {
        self.side.set_visible(!is_narrow);
        self.top.set_visible(is_narrow);
        self.tabs.set_visible(is_narrow);
        // Four ways as wide as the longest word may be wider than the window.
        self.tabs.set_homogeneous(!is_slim);
    }

    /// The time that is left stands beside Timers, but not while that page is open.
    pub fn tell(&self, left: Option<&str>) {
        let is_open = self.page() == "timers";
        self.left
            .set_label(left.filter(|_| !is_open).unwrap_or_default());
    }
}
