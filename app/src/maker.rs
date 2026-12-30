// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Where a person sets a time: the wheels, a round button to leave and one to be done, and below
//! them the name, the sound and the days.

use std::cell::Cell;
use std::rc::Rc;

use beonux_clock::alarm::Days;
use beonux_clock::tone::SOUNDS;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use crate::deck::Deck;
use crate::glyph::{round, Glyph};
use crate::page::Link;
use crate::parts::{button, line};
use crate::say;
use crate::wheel::Wheel;

/// The sounds as a person reads them, in the order of [`SOUNDS`].
pub const NAMES: [&str; 4] = ["Bell", "Chimes", "Wood", "Pulse"];

/// A list of sounds. One that is chosen is heard once.
#[derive(Debug)]
pub struct Sounds {
    /// Opens the list, and shows the name of the chosen one.
    pub open: gtk::MenuButton,
    choices: Vec<gtk::CheckButton>,
    chosen: Rc<Cell<usize>>,
    is_quiet: Rc<Cell<bool>>,
}

impl Sounds {
    fn new(link: &Link) -> Self {
        let list = gtk::Box::new(Orientation::Vertical, 0);
        let popover = gtk::Popover::builder()
            .child(&list)
            .has_arrow(false)
            .css_classes(["lines"])
            .build();
        let open = gtk::MenuButton::builder()
            .popover(&popover)
            .css_classes(["choice"])
            .build();
        let (chosen, is_quiet) = (Rc::new(Cell::new(0)), Rc::new(Cell::new(false)));
        let mut choices: Vec<gtk::CheckButton> = Vec::new();
        for (at, name) in NAMES.into_iter().enumerate() {
            let choice = gtk::CheckButton::with_label(&link.session.say(name));
            choice.set_group(choices.first());
            let (link, opener) = (link.clone(), open.downgrade());
            let (chosen, is_quiet) = (Rc::clone(&chosen), Rc::clone(&is_quiet));
            choice.connect_active_notify(move |choice| {
                if choice.is_active() {
                    chosen.set(at);
                    let name = link.session.say(name);
                    opener
                        .upgrade()
                        .iter()
                        .for_each(|open| open.set_label(&name));
                    if !is_quiet.get() {
                        (link.hear)(SOUNDS[at]);
                    }
                }
            });
            list.append(&choice);
            choices.push(choice);
        }
        Self {
            open,
            choices,
            chosen,
            is_quiet,
        }
    }

    /// The chosen one, by the name that the book keeps.
    #[must_use]
    pub fn chosen(&self) -> &'static str {
        SOUNDS[self.chosen.get()]
    }

    /// Choose one in silence.
    pub fn choose(&self, name: &str) {
        let at = SOUNDS
            .iter()
            .position(|sound| *sound == name)
            .unwrap_or_default();
        self.is_quiet.set(true);
        self.choices[at].set_active(true);
        self.is_quiet.set(false);
    }
}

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
    pub sounds: Sounds,
    /// From Monday on.
    pub days: Vec<gtk::ToggleButton>,
    /// Takes away what is being changed.
    pub remove: gtk::Button,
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
        .spacing(8)
        .build();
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

fn row(word: &str, end: &impl IsA<gtk::Widget>) -> gtk::Box {
    let row = gtk::Box::builder()
        .spacing(13)
        .css_classes(["line"])
        .build();
    let label = line("name");
    label.set_label(word);
    label.set_ellipsize(gtk::pango::EllipsizeMode::None);
    row.append(&label);
    end.set_hexpand(true);
    row.append(end);
    row
}

impl Maker {
    /// `parts` are the wheels: how many numbers, the word behind them, and the name for a person
    /// who does not see them. `done` is the symbol of the right button, with its name.
    #[must_use]
    pub fn new(link: &Link, parts: &[(u32, &str, &str)], done: (Glyph, &str)) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let made = parts.iter().map(|&(count, word, name)| {
            (Wheel::new(count, word.is_empty(), &say(name)), say(word))
        });
        let made: Vec<_> = made.collect();
        let (leave, right) = (
            round(Glyph::Cross, &say("Cancel")),
            round(done.0, &say(done.1)),
        );
        right.add_css_class("main");
        let deck = Deck::new(leave, &wheels(&made), right);
        let name = gtk::Entry::builder()
            .placeholder_text(say("None"))
            .xalign(1.0)
            .css_classes(["flat"])
            .build();
        name.update_property(&[Property::Label(&say("Name"))]);
        let sounds = Sounds::new(link);
        sounds.open.set_halign(gtk::Align::End);
        let sheet = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["sheet"])
            .build();
        sheet.append(&row(&say("Name"), &name));
        sheet.append(&row(&say("Sound"), &sounds.open));
        let ring = gtk::Box::builder()
            .css_classes(["days"])
            .halign(gtk::Align::End)
            .build();
        let days: Vec<_> = (0..7)
            .map(|day| {
                let way = gtk::ToggleButton::builder()
                    .label(say(say::SHORT[day]))
                    .css_classes(["day"])
                    .build();
                way.update_property(&[Property::Label(&say(say::DAYS[day]))]);
                ring.append(&way);
                way
            })
            .collect();
        let remove = button(&say("Remove"), "plain");
        remove.set_halign(gtk::Align::End);
        let last = gtk::Box::new(Orientation::Vertical, 0);
        last.append(&ring);
        last.append(&remove);
        last.add_css_class("line");
        sheet.append(&last);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["maker"])
            .build();
        all.append(&deck.all);
        all.append(&sheet);
        let wheels = made.into_iter().map(|part| part.0).collect();
        Rc::new(Self {
            all,
            deck,
            wheels,
            name,
            sounds,
            days,
            remove,
            last,
        })
    }

    /// Without days, as for a timer.
    pub fn hide_the_days(&self) {
        self.last.set_visible(false);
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
        self.sounds.choose(sound);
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
