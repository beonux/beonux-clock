// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Where a person sets a time: the wheels, a round button to leave and one to be done, and below
//! them the name, the sound and the days.

use std::rc::Rc;

use beonux_clock::alarm::Days;
use beonux_clock::tone::SOUNDS;
use beonux_look::button::{ground, words, Weight};
use beonux_look::choice::Choice;
use beonux_look::{field, row};
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use crate::deck::Deck;
use crate::page::Link;
use crate::parts::{large, line, note};
use crate::say;
use crate::wheel::Wheel;

/// The sounds as a person reads them, in the order of [`SOUNDS`].
pub const NAMES: [&str; 4] = ["Bell", "Chimes", "Wood", "Pulse"];

/// See above.
#[derive(Debug)]
pub struct Maker {
    /// All of it.
    pub all: gtk::Box,
    /// The wheels with their buttons: leave, and done.
    pub deck: Deck,
    /// One for each part of the time.
    pub wheels: Vec<Wheel>,
    /// The name.
    pub name: gtk::Entry,
    /// The sound.
    pub sounds: Choice,
    /// From Monday on.
    pub days: Vec<gtk::ToggleButton>,
    /// Takes away what is being changed.
    pub remove: gtk::Button,
    /// What a person has to know about it.
    pub hint: gtk::Label,
    ring: gtk::Grid,
    repeat: gtk::Box,
    last: gtk::Box,
}

/// The wheels over their band. Each one may have a word behind it.
fn wheels(all: &[(Wheel, String)]) -> gtk::Overlay {
    let band = gtk::Box::builder()
        .valign(gtk::Align::Center)
        .css_classes(["band"])
        .build();
    let row = gtk::Box::builder()
        .halign(gtk::Align::Center)
        .css_classes(["wheels"])
        .build();
    for two in all.windows(2) {
        two[0].0.lead_to(&two[1].0);
    }
    for (wheel, word) in all {
        let part = gtk::Box::new(Orientation::Horizontal, 0);
        part.append(wheel);
        let label = line("heading");
        label.set_label(word);
        label.set_ellipsize(gtk::pango::EllipsizeMode::None);
        label.set_visible(!word.is_empty());
        part.append(&label);
        row.append(&part);
    }
    let over = gtk::Overlay::builder()
        .child(&band)
        .halign(gtk::Align::Center)
        .build();
    over.add_overlay(&row);
    over.set_measure_overlay(&row, true);
    over
}

/// Put so many days beside each other.
fn lay(ring: &gtk::Grid, days: &[gtk::ToggleButton], count: i32) {
    for (at, day) in (0..).zip(days) {
        ring.remove(day);
        ring.attach(day, at % count, at / count, 1, 1);
    }
}

/// A circle for each day of the week.
fn days(link: &Link) -> (gtk::Grid, Vec<gtk::ToggleButton>) {
    let ring = gtk::Grid::builder()
        .column_homogeneous(true)
        .css_classes(["days"])
        .build();
    let days = say::SHORT.iter().zip(say::DAYS).map(|(short, name)| {
        let day = gtk::ToggleButton::builder()
            .label(link.session.say(short))
            .halign(gtk::Align::Center)
            .css_classes(["round"])
            .build();
        ground(&day, false);
        day.update_property(&[Property::Label(&link.session.say(name))]);
        day
    });
    let days: Vec<_> = days.collect();
    for (at, day) in (0..).zip(&days) {
        ring.attach(day, at, 0, 1, 1);
    }
    (ring, days)
}

impl Maker {
    /// `parts` are the wheels: how many numbers, the word behind them, and the name for a person
    /// who does not see them. `done` is the symbol of the right button, with its name.
    #[must_use]
    pub fn new(link: &Link, parts: &[(u32, &str, &str)], done: (&str, &str)) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let made = parts.iter().map(|&(count, word, name)| {
            (Wheel::new(count, word.is_empty(), &say(name)), say(word))
        });
        let made: Vec<_> = made.collect();
        let leave = large("window-close-symbolic", &say("Cancel"), false);
        let right = large(done.0, &say(done.1), true);
        let deck = Deck::new(leave, &wheels(&made), right);
        let name = field::field("", &say("Name"));
        name.set_width_request(233);
        let names = NAMES.map(say);
        let hear = Rc::clone(&link.hear);
        let sounds = Choice::new(&say("Sound"), &names, 0, move |at| hear(SOUNDS[at]));
        let (ring, days) = days(link);
        let repeat = row::line(&say("Repeat"), &ring);
        let remove = words(&say("Remove"), Weight::Danger);
        let (last, hint) = (
            gtk::Box::builder()
                .spacing(13)
                .css_classes(["last"])
                .build(),
            note(""),
        );
        hint.set_hexpand(true);
        last.append(&hint);
        last.append(&remove);
        let sheet = row::sheet();
        sheet.append(&row::line(&say("Name"), &name));
        sheet.append(&row::line(&say("Sound"), &sounds.button));
        sheet.append(&repeat);
        sheet.append(&last);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["maker"])
            .build();
        all.append(&deck.all);
        all.append(&sheet);
        let maker = Rc::new(Self {
            all,
            deck,
            wheels: made.into_iter().map(|part| part.0).collect(),
            name,
            sounds,
            days,
            remove,
            hint,
            ring,
            repeat,
            last,
        });
        let own = Rc::downgrade(&maker);
        maker
            .name
            .connect_activate(move |_| own.upgrade().iter().for_each(|own| own.finish()));
        maker
    }

    /// Without what only an alarm has: days, and an end.
    pub fn hide_the_days(&self) {
        self.repeat.set_visible(false);
        self.last.set_visible(false);
    }

    /// Whether there is something to take away.
    pub fn allow_the_end(&self, is_there: bool) {
        self.remove.set_visible(is_there);
    }

    /// Where the window is narrow, the buttons stand below the wheels and the days below their
    /// name. Where it is slim, the days need two rows.
    pub fn turn(&self, is_narrow: bool, is_slim: bool) {
        self.deck.turn(is_narrow, false);
        self.name.set_width_request(if is_slim { 144 } else { 233 });
        lay(&self.ring, &self.days, if is_slim { 4 } else { 7 });
        let (way, gap) = if is_narrow {
            (Orientation::Vertical, 0)
        } else {
            (Orientation::Horizontal, 13)
        };
        self.repeat.set_orientation(way);
        self.repeat.set_spacing(gap);
    }

    /// Press the main button, as Return does in the name and on a wheel.
    pub fn finish(&self) {
        if self.deck.right.is_sensitive() {
            self.deck.right.emit_clicked();
        }
    }

    /// Whether the keys belong to a wheel.
    #[must_use]
    pub fn is_turning(&self) -> bool {
        self.wheels.iter().any(gtk::prelude::WidgetExt::is_focus)
    }

    /// A digit that was typed beside the wheels goes to this one.
    pub fn enter(&self, wheel: usize, digit: u32) {
        self.wheels[wheel].grab_focus();
        self.wheels[wheel].enter(digit);
    }

    /// The chosen sound, by the name that the book keeps.
    #[must_use]
    pub fn sound(&self) -> &'static str {
        SOUNDS[self.sounds.chosen()]
    }

    /// Choose a sound in silence.
    pub fn choose(&self, name: &str) {
        let at = SOUNDS.iter().position(|sound| *sound == name);
        self.sounds.choose(at.unwrap_or_default());
    }

    /// The numbers of the wheels.
    #[must_use]
    pub fn time(&self) -> Vec<u32> {
        self.wheels.iter().map(Wheel::value).collect()
    }

    /// Show this.
    pub fn show(&self, time: &[u32], name: &str, sound: &str, days: Days) {
        for (wheel, value) in self.wheels.iter().zip(time) {
            wheel.set(*value);
        }
        self.name.set_text(name);
        self.choose(sound);
        for (day, way) in self.days.iter().enumerate() {
            way.set_active(days.has(day as u8));
        }
    }

    /// The days that are chosen.
    #[must_use]
    pub fn chosen_days(&self) -> Days {
        let chosen = self
            .days
            .iter()
            .enumerate()
            .filter(|(_, way)| way.is_active());
        chosen.fold(Days::ONCE, |days, (day, _)| days.toggled(day as u8))
    }
}
