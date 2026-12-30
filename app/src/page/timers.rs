// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Timers. One press starts one, and several run at once.

use std::cell::RefCell;
use std::rc::Rc;

use beonux_clock::timer::{sort, State, Timer};
use beonux_clock::watch::minutes;
use beonux_clock::words::length;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use super::dial::Dial;
use super::Link;
use crate::parts::{button, line, page, Head};

/// The lengths that one press starts, in minutes.
pub const READY: [u32; 6] = [1, 3, 5, 10, 15, 30];

/// The seconds that a person reads: one that has begun counts as whole, so that a timer shows
/// 00:00 only when it is over.
#[must_use]
pub fn left(timer: &Timer, now: i64) -> String {
    minutes((timer.left(now) + 999).div_euclid(1000))
}

/// One timer.
#[derive(Debug)]
struct Card {
    id: u32,
    time: gtk::Label,
    dial: Dial,
    pause: gtk::Button,
}

/// The page.
#[derive(Debug)]
pub struct Timers {
    /// All of it.
    pub all: gtk::Box,
    /// The name of the page, and the field for a length.
    pub head: Head,
    link: Link,
    ready: gtk::FlowBox,
    cards: gtk::FlowBox,
    shown: RefCell<Vec<Card>>,
}

fn flow(least: u32, most: u32, gap: u32) -> gtk::FlowBox {
    gtk::FlowBox::builder()
        .selection_mode(gtk::SelectionMode::None)
        .homogeneous(true)
        .min_children_per_line(least)
        .max_children_per_line(most)
        .column_spacing(gap)
        .row_spacing(gap)
        .build()
}

fn put(flow: &gtk::FlowBox, part: &impl IsA<gtk::Widget>) {
    let child = gtk::FlowBoxChild::builder()
        .child(part)
        .focusable(false)
        .build();
    flow.insert(&child, -1);
}

impl Timers {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let session = Rc::clone(&link.session);
        let head = Head::new(&session.say("Timers"), &session.say("Such as 10 min tea"));
        let ready = flow(3, 6, 8);
        for count in READY {
            let start = button(&session.say(&format!("{count} min")), "plain");
            let own = link.clone();
            start.connect_clicked(move |_| {
                own.change(|book, now| {
                    book.add_timer(count * 60, "", now);
                });
            });
            put(&ready, &start);
        }
        let below = gtk::Box::new(Orientation::Vertical, 0);
        let cards = flow(1, 3, 13);
        below.append(&ready);
        below.append(&cards);
        let timers = Rc::new(Self {
            all: page(&head, &below),
            head,
            link,
            ready,
            cards,
            shown: RefCell::default(),
        });
        let own = Rc::downgrade(&timers);
        timers.head.field.connect_activate(move |_| {
            own.upgrade().iter().for_each(|own| own.take());
        });
        timers
    }

    /// Three lengths beside each other where the window is narrow, and six where it is not.
    pub fn turn(&self, is_narrow: bool) {
        let most = if is_narrow { 3 } else { 6 };
        self.ready.set_max_children_per_line(most);
    }

    /// Start the timer that was typed.
    fn take(&self) {
        let Some((seconds, name)) = length(&self.head.field.text()) else {
            self.head.refuse();
            return;
        };
        self.link.change(|book, now| {
            book.add_timer(seconds, &name, now);
        });
        self.head.field.set_text("");
    }

    /// Show every timer, the one that ends first before the others.
    pub fn show(&self) {
        let session = &self.link.session;
        let (now, mut timers) = (session.now(), session.book().timers);
        sort(&mut timers);
        let is_same = self
            .shown
            .borrow()
            .iter()
            .map(|card| card.id)
            .eq(timers.iter().map(|timer| timer.id));
        if !is_same {
            while let Some(child) = self.cards.first_child() {
                self.cards.remove(&child);
            }
            self.shown
                .replace(timers.iter().map(|timer| self.card(timer)).collect());
        }
        for (card, timer) in self.shown.borrow().iter().zip(&timers) {
            card.time.set_label(&left(timer, now));
            card.dial
                .show(timer.left(now) as f64 / timer.length.max(1) as f64);
            let runs = matches!(timer.state, State::Runs(_));
            card.pause
                .set_label(&session.say(if runs { "Pause" } else { "Go on" }));
            card.pause.set_sensitive(!timer.is_over(now));
        }
    }

    fn card(&self, timer: &Timer) -> Card {
        let (link, id) = (&self.link, timer.id);
        let (time, name, dial) = (line("digits even"), line("note"), Dial::new());
        name.set_label(&timer.name);
        for label in [&time, &name] {
            label.set_xalign(0.5);
        }
        name.set_max_width_chars(18);
        time.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let words = gtk::Box::new(Orientation::Vertical, 0);
        words.set_halign(gtk::Align::Center);
        words.set_valign(gtk::Align::Center);
        words.append(&time);
        words.append(&name);
        let ring = gtk::Overlay::builder().child(&dial.all).build();
        ring.add_overlay(&words);
        let hand = |word: &str, class: &str, how: fn(&mut beonux_clock::book::Book, u32, i64)| {
            let hand = button(&link.session.say(word), class);
            let link = link.clone();
            hand.connect_clicked(move |_| link.change(|book, now| how(book, id, now)));
            hand
        };
        let more = hand("+1 min", "plain", |book, id, now| {
            book.timer(id)
                .into_iter()
                .for_each(|timer| timer.add(60_000, now));
        });
        let pause = hand("Pause", "main", |book, id, now| {
            book.timer(id)
                .into_iter()
                .for_each(|timer| timer.toggle(now));
        });
        let end = hand("End", "plain", |book, id, _| book.remove(id));
        more.update_property(&[Property::Label(&link.session.say("One minute more"))]);
        pause.set_hexpand(true);
        let hands = gtk::Box::new(Orientation::Horizontal, 8);
        for part in [&more, &pause, &end] {
            hands.append(part);
        }
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .spacing(34)
            .css_classes(["card", "timer"])
            .build();
        all.append(&ring);
        all.append(&hands);
        put(&self.cards, &all);
        Card {
            id,
            time,
            dial,
            pause,
        }
    }
}
