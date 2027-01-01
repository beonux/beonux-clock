// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The stopwatch, to the hundredth, with laps.

use std::cell::Cell;
use std::rc::Rc;

use beonux_clock::watch::{hundredths, Pace, Watch};
use gtk::prelude::*;
use gtk::Orientation;

use super::Link;
use crate::deck::Deck;
use crate::parts::{clear, give_room, has_large_letters, head, large_word, line, page};

/// The page.
#[derive(Debug)]
pub struct Stopwatch {
    /// All of it.
    pub all: gtk::Box,
    /// The round buttons, with the time between them.
    pub deck: Deck,
    link: Link,
    time: gtk::Label,
    /// A lap while it runs, and back to zero while it stands.
    lap: gtk::Button,
    start: gtk::Button,
    /// The lap that is not over yet.
    now: (gtk::Grid, [gtk::Label; 4]),
    rows: gtk::Box,
    shown: Cell<Option<usize>>,
    is_slim: Cell<bool>,
}

/// A line of the list: its name, what is special, its length, and what the watch showed.
fn row(is_slim: bool) -> (gtk::Grid, [gtk::Label; 4]) {
    let parts = ["name", "pace", "heading even", "note even"].map(line);
    let all = gtk::Grid::builder().css_classes(["lap-row"]).build();
    for (part, column) in parts.iter().zip(0..) {
        all.attach(part, column, 0, 1, 1);
    }
    parts[0].set_hexpand(true);
    for part in &parts[2..] {
        part.set_xalign(1.0);
    }
    lay(&all, &parts, is_slim);
    (all, parts)
}

/// Its four columns are equal, or as wide as their words where the window is slim. Large letters have no room there
/// for four: what is special then stands below the name, and what the watch showed below the length.
fn lay(all: &gtk::Grid, parts: &[gtk::Label; 4], is_slim: bool) {
    let places = if is_slim && has_large_letters() {
        [(0, 0), (0, 1), (1, 0), (1, 1)]
    } else {
        [(0, 0), (1, 0), (2, 0), (3, 0)]
    };
    for (part, (column, line)) in parts.iter().zip(places) {
        all.remove(part);
        all.attach(part, column, line, 1, 1);
    }
    all.set_column_homogeneous(!is_slim);
}

impl Stopwatch {
    /// At zero.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let session = Rc::clone(&link.session);
        let head = head(&session.say("Stopwatch"));
        let time = line("large");
        time.set_halign(gtk::Align::Center);
        time.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let (lap, start) = (large_word(false), large_word(true));
        let deck = Deck::new(lap.clone(), &time, start.clone());
        let (below, rows) = (
            gtk::Box::new(Orientation::Vertical, 0),
            gtk::Box::new(Orientation::Vertical, 0),
        );
        let now = row(false);
        below.append(&deck.all);
        below.append(&now.0);
        below.append(&rows);
        let own = link.clone();
        start.connect_clicked(move |_| own.change(|book, now| book.watch.toggle(now)));
        let own = link.clone();
        lap.connect_clicked(move |_| {
            own.change(|book, now| {
                if book.watch.since.is_some() {
                    book.watch.mark(now);
                } else {
                    book.watch.reset();
                }
            });
        });
        Rc::new(Self {
            all: page(&head, &below),
            deck,
            link,
            time,
            lap,
            start,
            now,
            rows,
            shown: Cell::new(None),
            is_slim: Cell::new(false),
        })
    }

    /// Start or stop it, as the space bar does.
    pub fn toggle(&self) {
        self.start.emit_clicked();
    }

    /// Take a lap, as L does.
    pub fn mark(&self) {
        self.lap.emit_clicked();
    }

    /// The window is narrow, or even slim.
    pub fn turn(&self, is_narrow: bool, is_slim: bool) {
        self.deck.turn(is_narrow);
        self.is_slim.set(is_slim);
        lay(&self.now.0, &self.now.1, is_slim);
        self.shown.set(None);
        self.show();
    }

    /// Show the time and the laps.
    pub fn show(&self) {
        let session = &self.link.session;
        let (now, watch) = (session.now(), session.book().watch);
        let (shown, runs) = (watch.shown(now), watch.since.is_some());
        let text = hundredths(shown);
        // With hours it needs more room than a narrow window has.
        if text.len() > 8 {
            self.time.add_css_class("long");
        } else {
            self.time.remove_css_class("long");
        }
        self.time.set_label(&text);
        let start = match (runs, shown) {
            (true, _) => "Stop",
            (false, 0) => "Start",
            (false, _) => "Go on",
        };
        self.start.set_label(&session.say(start));
        give_room(&self.start);
        give_room(&self.lap);
        self.lap
            .set_label(&session.say(if runs || shown == 0 { "Lap" } else { "Reset" }));
        self.lap.set_sensitive(shown > 0);
        let last = watch.marks.last().copied().unwrap_or_default();
        self.now.0.set_visible(!watch.marks.is_empty());
        self.fill(
            &self.now.1,
            watch.marks.len() + 1,
            "",
            (shown - last, shown),
        );
        if self.shown.replace(Some(watch.marks.len())) != Some(watch.marks.len()) {
            self.list(&watch);
        }
    }

    fn fill(
        &self,
        parts: &[gtk::Label; 4],
        number: usize,
        pace: &str,
        (length, shown): (i64, i64),
    ) {
        let session = &self.link.session;
        parts[0].set_label(&session.say(&format!("Lap {number}")));
        parts[1].set_label(&session.say(pace));
        parts[2].set_label(&hundredths(length));
        parts[3].set_label(&hundredths(shown));
    }

    /// The laps that are over, the newest first.
    fn list(&self, watch: &Watch) {
        clear(&self.rows);
        let laps = watch
            .rounds()
            .into_iter()
            .zip(watch.paces())
            .zip(&watch.marks);
        for (at, ((length, pace), &mark)) in laps.enumerate().rev() {
            let (all, parts) = row(self.is_slim.get());
            let pace = match pace {
                Pace::Fastest => "Fastest",
                Pace::Slowest => "Slowest",
                Pace::Between => "",
            };
            self.fill(&parts, at + 1, pace, (length, mark));
            self.rows.append(&all);
        }
    }
}
