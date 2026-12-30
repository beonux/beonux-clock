// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The frame of the window: the four ways beside the page, or below it where the window is
//! narrow.

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use beonux_look::menu::{self, Line};
use beonux_texts::Language;

use crate::glyph::{self, Glyph};
use crate::parts::line;

/// The pages: the name for the action, the name to read, and the symbol.
pub const WAYS: [(&str, &str, Glyph); 4] = [
    ("world", "World", Glyph::Globe),
    ("alarms", "Alarms", Glyph::Alarm),
    ("timers", "Timers", Glyph::Hourglass),
    ("stopwatch", "Stopwatch", Glyph::Watch),
];
/// Below this width the ways go to the lower edge, near the thumb.
pub const NARROW: i32 = 620;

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

fn way(at: usize, language: &Language, is_tab: bool) -> (gtk::ToggleButton, gtk::Box) {
    let (page, name, glyph) = WAYS[at];
    let name = language.say(name);
    let parts = gtk::Box::new(Orientation::Horizontal, 13);
    let symbol = glyph::new(glyph, 18);
    if is_tab {
        parts.set_orientation(Orientation::Vertical);
        parts.set_spacing(0);
        let pill = gtk::Box::builder()
            .halign(gtk::Align::Center)
            .css_classes(["pill"])
            .build();
        symbol.set_hexpand(true);
        pill.append(&symbol);
        pill.set_size_request(68, 34);
        parts.append(&pill);
    } else {
        parts.append(&symbol);
    }
    let word = line("name");
    word.set_label(&name);
    word.set_xalign(if is_tab { 0.5 } else { 0.0 });
    word.set_hexpand(true);
    parts.append(&word);
    let way = gtk::ToggleButton::builder()
        .child(&parts)
        // After a click the keys still belong to the page.
        .focus_on_click(false)
        .css_classes([if is_tab { "tab" } else { "way" }])
        .build();
    way.set_detailed_action_name(&format!("win.page::{page}"));
    way.update_property(&[Property::Label(&name)]);
    (way, parts)
}

impl Frame {
    /// Without pages.
    #[must_use]
    pub fn new(language: &Language) -> Self {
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
        let tabs = gtk::Box::builder()
            .homogeneous(true)
            .css_classes(["tabs"])
            .build();
        let left = line("left");
        left.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let ways = [false, true].map(|is_tab| {
            let ways = (0..WAYS.len()).map(|at| {
                let (way, parts) = way(at, language, is_tab);
                if !is_tab && WAYS[at].0 == "timers" {
                    parts.append(&left);
                }
                if is_tab { &tabs } else { &side }.append(&way);
                way
            });
            ways.collect::<Vec<_>>()
        });
        let pages = gtk::Stack::builder().hexpand(true).vexpand(true).build();
        let upper = gtk::Box::builder().css_classes(["upper"]).build();
        upper.append(&menu(language));
        let top = gtk::WindowHandle::builder().child(&upper).build();
        let trouble = line("trouble");
        trouble.set_label(&language.say("The last change could not be kept on this computer."));
        trouble.set_wrap(true);
        trouble.set_visible(false);
        let right = gtk::Box::new(Orientation::Vertical, 0);
        for part in [
            top.upcast_ref::<gtk::Widget>(),
            trouble.upcast_ref(),
            pages.upcast_ref(),
            tabs.upcast_ref(),
        ] {
            right.append(part);
        }
        let base = gtk::Box::new(Orientation::Horizontal, 0);
        base.append(&side);
        base.append(&right);
        let ruler = gtk::DrawingArea::builder()
            .can_target(false)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        // Without this no window could get narrower than what stands beside each other in it, and
        // it would never hear that it is narrow.
        let room = gtk::ScrolledWindow::builder()
            .child(&base)
            .hscrollbar_policy(gtk::PolicyType::External)
            .vscrollbar_policy(gtk::PolicyType::Never)
            .min_content_width(360)
            .build();
        let all = gtk::Overlay::builder().child(&room).build();
        all.add_overlay(&ruler);
        Self {
            all,
            pages,
            ways,
            ruler,
            trouble,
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

    /// Put the ways where this width has room for them.
    pub fn turn(&self, is_narrow: bool) {
        self.side.set_visible(!is_narrow);
        self.top.set_visible(is_narrow);
        self.tabs.set_visible(is_narrow);
    }

    /// The time that is left stands beside Timers, but not while that page is open.
    pub fn tell(&self, left: Option<&str>) {
        let is_open = self.page() == "timers";
        self.left
            .set_label(left.filter(|_| !is_open).unwrap_or_default());
    }
}
