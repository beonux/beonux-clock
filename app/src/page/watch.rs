// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The stopwatch, to the hundredth, with laps.

use std::cell::Cell;
use std::rc::Rc;

use beonux_clock::watch::{hundredths, Pace, Watch};
use gtk::prelude::*;
use gtk::Orientation;

use super::Link;
use crate::deck::Deck;
use crate::parts::{clear, has_large_letters, head, large_word, line, page};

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
    width: Cell<Width>,
}

/// How much room the window has for a line.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Width {
    Wide,
    Narrow,
    Slim,
}

/// A line of the list: its name, what is special, its length, and what the watch showed.
fn row(width: Width) -> (gtk::Grid, [gtk::Label; 4]) {
    let parts = ["name", "pace", "heading even", "note even"].map(line);
    let all = gtk::Grid::builder().css_classes(["lap-row"]).build();
    for (part, column) in parts.iter().zip(0..) {
        all.attach(part, column, 0, 1, 1);
    }
    parts[0].set_hexpand(true);
    for part in &parts[2..] {
        part.set_xalign(1.0);
    }
    lay(&all, &parts, width);
    (all, parts)
}

/// Its four columns are equal. In a narrow window and with large letters what is
/// special stands below the name. In a slim one the columns are
/// as wide as their words, and with large letters what the watch showed stands below the length.
fn lay(all: &gtk::Grid, parts: &[gtk::Label; 4], width: Width) {
    let places = match (width, has_large_letters()) {
        (Width::Slim, true) => [(0, 0), (0, 1), (1, 0), (1, 1)],
        (Width::Wide, false) => [(0, 0), (1, 0), (2, 0), (3, 0)],
        _ => [(0, 0), (0, 1), (1, 0), (2, 0)],
    };
    for (part, (column, line)) in parts.iter().zip(places) {
        all.remove(part);
        all.attach(part, column, line, 1, 1);
    }
    all.set_column_homogeneous(width != Width::Slim);
}

impl Stopwatch {
    /// At zero.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let session = Rc::clone(&link.session);
        let (head, _) = head(&session.say("Stopwatch"));
        let time = line("large");
        time.set_halign(gtk::Align::Center);
        time.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let (lap, start) = (large_word(false), large_word(true));
        // One long word would make one of them round and the other not.
        let pair = gtk::SizeGroup::new(gtk::SizeGroupMode::Horizontal);
        pair.add_widget(&lap);
        pair.add_widget(&start);
        let deck = Deck::new(lap.clone(), &time, start.clone());
        let (below, rows) = (
            gtk::Box::new(Orientation::Vertical, 0),
            gtk::Box::new(Orientation::Vertical, 0),
        );
        let now = row(Width::Wide);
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
            width: Cell::new(Width::Wide),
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
        // Large words have no room beside the time, and in a slim window none beside each other.
        let is_large = has_large_letters();
        self.deck.turn(is_narrow || is_large, is_slim && is_large);
        self.width.set(match (is_narrow, is_slim) {
            (_, true) => Width::Slim,
            (true, _) => Width::Narrow,
            _ => Width::Wide,
        });
        lay(&self.now.0, &self.now.1, self.width.get());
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
            (false, _) => "Go On",
        };
        self.start.set_label(&session.say(start));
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
        // An empty line below the name would only take room.
        let has_column = self.width.get() == Width::Wide && !has_large_letters();
        parts[1].set_visible(!pace.is_empty() || has_column);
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
            let (all, parts) = row(self.width.get());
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
