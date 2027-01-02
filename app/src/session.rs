// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the clock remembers, and every change of it.

use std::cell::{Cell, RefCell};
use std::fmt;
use std::path::PathBuf;
use std::rc::Rc;

use beonux_clock::book::{Book, Ring};
use beonux_clock::city::City;
use beonux_clock::system::Places;
use beonux_clock::zone::Zone;
use beonux_texts::Language;

/// The French of every text, `English = French`.
pub const FRENCH: &str = include_str!("fr.txt");

/// What the clock needs from outside.
#[derive(Clone)]
pub struct Setup {
    /// Where the zones and the book are.
    pub places: Places,
    /// What time it is, in milliseconds since 1970.
    pub now: Rc<dyn Fn() -> i64>,
    /// The locale of the person, such as `fr_FR.UTF-8`.
    pub locale: String,
    /// The command that plays a sound. The file comes after its words.
    pub player: Vec<String>,
    /// The folder of the session, for the files with the sounds.
    pub folder: PathBuf,
    /// Asks somebody to ring while no window is open. It hears whether something rings now.
    pub plan: Rc<dyn Fn(bool)>,
    /// The desktop draws no buttons to close a window, so the window has its own.
    pub has_buttons: bool,
}

impl fmt::Debug for Setup {
    fn fmt(&self, to: &mut fmt::Formatter<'_>) -> fmt::Result {
        to.debug_struct("Setup")
            .field("places", &self.places)
            .finish_non_exhaustive()
    }
}

/// The clock of one person.
#[derive(Debug)]
pub struct Session {
    /// What it was started with.
    pub setup: Setup,
    /// The language of the person.
    pub language: Language,
    /// Every city of this computer.
    pub all: Vec<City>,
    home: RefCell<(Option<City>, Zone)>,
    cities: RefCell<Vec<(City, Zone)>>,
    book: RefCell<Book>,
    /// The book could not be read, so nothing may be written over it.
    is_locked: bool,
    has_failed: Cell<bool>,
    /// The book before something was taken away, and what that was.
    gone: RefCell<Option<(Book, &'static str)>>,
}

impl Session {
    /// Read what the clock remembers.
    #[must_use]
    pub fn new(setup: Setup) -> Self {
        let read = setup.places.book();
        let session = Self {
            language: Language::new(&setup.locale, FRENCH),
            all: setup.places.all_cities(),
            home: RefCell::new((None, Zone::universal())),
            cities: RefCell::default(),
            is_locked: read.is_err(),
            has_failed: Cell::new(read.is_err()),
            book: RefCell::new(read.unwrap_or_default()),
            gone: RefCell::default(),
            setup,
        };
        session.arrive();
        session
    }

    /// Look again where the computer is, and at the zones of the cities.
    pub fn arrive(&self) {
        let places = &self.setup.places;
        self.home.replace((places.home_city(), places.home_zone()));
        self.cities.replace(places.cities(&self.book.borrow()));
    }

    /// What time it is, in milliseconds.
    #[must_use]
    pub fn now(&self) -> i64 {
        (self.setup.now)()
    }

    /// A text in the language of the person.
    #[must_use]
    pub fn say(&self, text: &str) -> String {
        self.language.say(text)
    }

    /// The name of a city in the language of the person.
    #[must_use]
    pub fn name(&self, city: &City) -> String {
        self.say(&beonux_clock::city::name(&city.zone))
    }

    /// What it remembers.
    #[must_use]
    pub fn book(&self) -> Book {
        self.book.borrow().clone()
    }

    /// The city and the zone of this computer.
    #[must_use]
    pub fn home(&self) -> (Option<City>, Zone) {
        self.home.borrow().clone()
    }

    /// The cities that the person chose.
    #[must_use]
    pub fn cities(&self) -> Vec<(City, Zone)> {
        self.cities.borrow().clone()
    }

    /// Whether the last change could not be kept.
    #[must_use]
    pub fn has_failed(&self) -> bool {
        self.has_failed.get()
    }

    /// Change the book, and keep it. What was to ring in the meantime comes back, so that a
    /// change never hides an alarm.
    pub fn change(&self, how: impl FnOnce(&mut Book, i64)) -> Vec<Ring> {
        self.let_go();
        self.renew(how)
    }

    /// Take something away. Until the next change it can come back, and `what` says what it was.
    pub fn take_away(&self, what: &'static str, how: impl FnOnce(&mut Book)) -> Vec<Ring> {
        let before = self.book();
        let rings = self.change(|book, _| how(book));
        self.gone.replace(Some((before, what)));
        rings
    }

    /// Put back what was taken away last.
    pub fn undo(&self) -> Vec<Ring> {
        let gone = self.gone.take();
        gone.map(|(before, _)| self.change(|book, _| book.put_back(&before)))
            .unwrap_or_default()
    }

    /// What can come back.
    #[must_use]
    pub fn gone(&self) -> Option<&'static str> {
        self.gone.borrow().as_ref().map(|gone| gone.1)
    }

    /// Nobody wants it back.
    pub fn let_go(&self) {
        self.gone.take();
    }

    fn renew(&self, how: impl FnOnce(&mut Book, i64)) -> Vec<Ring> {
        let now = self.now();
        let mut book = self.book();
        let rings = book.wake(now, &self.home.borrow().1);
        how(&mut book, now);
        let is_kept = !self.is_locked && self.setup.places.keep(&book).is_ok();
        self.has_failed.set(!is_kept);
        self.book.replace(book);
        self.cities
            .replace(self.setup.places.cities(&self.book.borrow()));
        (self.setup.plan)(!rings.is_empty());
        rings
    }

    /// What is to ring now. The book is only written when there is something.
    pub fn look(&self) -> Vec<Ring> {
        let rings = self.book().wake(self.now(), &self.home.borrow().1);
        if rings.is_empty() {
            return rings;
        }
        self.renew(|_, _| {})
    }

    /// How long nothing that is shown changes by itself, in milliseconds. A person who looks at
    /// the stopwatch sees its hundredths.
    #[must_use]
    pub fn quiet(&self, sees_the_watch: bool) -> u64 {
        let (now, book) = (self.now(), self.book.borrow());
        if sees_the_watch && book.watch.since.is_some() {
            return 33;
        }
        let minute = 60_000 - now.rem_euclid(60_000);
        let run = book.timers.iter().filter(|timer| timer.left(now) > 0);
        let runs = run.filter(|timer| matches!(timer.state, beonux_clock::timer::State::Runs(_)));
        // The shown second is the one that is not over yet.
        let second = runs
            .map(|timer| (timer.left(now) - 1).rem_euclid(1000) + 1)
            .min();
        second.unwrap_or(minute).min(minute).unsigned_abs()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{frame, say};

    /// The texts that stand between `say("` and the next quote.
    fn said(source: &str) -> Vec<String> {
        let tight: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
        let tight = tight.replace("say( ", "say(");
        let after = tight.split("say(\"").skip(1);
        after
            .filter_map(|rest| rest.split_once('"'))
            .map(|(text, _)| text.to_owned())
            .collect()
    }

    /// Texts that are put together, or chosen from several.
    const MADE: [&str; 50] = [
        "New Alarm",
        "New Timer",
        "Close",
        "Every day",
        "Monday to Friday",
        "Saturday and Sunday",
        "Once, today",
        "Once, tomorrow",
        "Bell",
        "Chimes",
        "Wood",
        "Pulse",
        "Go On",
        "End",
        "9 Minutes More",
        "The time is up",
        "The computer stays awake for alarms, but closing the lid or turning it off silences them.",
        "Alarms ring only while you are signed in and the computer is awake.",
        "Start",
        "Stop",
        "Reset",
        "Lap",
        "Change Alarm",
        "Alarm removed",
        "Fastest",
        "Slowest",
        "Lap 3",
        "It could not ring: the computer was off or asleep.",
        "The sun stays up",
        "Alarm",
        "The sun stays down",
        "Sun 08:06 to 16:00",
        "Today, same time",
        "less than a minute",
        "Yesterday, 1 hour behind",
        "Tomorrow, 5 hours 30 minutes ahead",
        "No alarm",
        "To begin with",
        "Recent",
        "Timer removed",
        "City removed",
        "Hours",
        "Minutes",
        "Seconds",
        "hours",
        "sec",
        "30 sec",
        "Rings in 1 minute",
        "Undo",
        "1 hour 1 minute",
    ];

    #[test]
    fn every_text_is_there_in_french() {
        let french = Language::new("fr_FR.UTF-8", FRENCH);
        let sources = [
            include_str!("card.rs"),
            include_str!("maker.rs"),
            include_str!("frame.rs"),
            include_str!("window.rs"),
            include_str!("page/world.rs"),
            include_str!("page/alarms.rs"),
            include_str!("page/timers.rs"),
            include_str!("page/watch.rs"),
        ];
        let mut texts: Vec<String> = sources.into_iter().flat_map(said).collect();
        assert!(texts.len() > 15, "{texts:?}");
        texts.extend(frame::WAYS.map(|way| way.1.to_owned()));
        texts.extend(say::DAYS.map(str::to_owned));
        texts.extend(MADE.map(str::to_owned));
        // These are the same word in both languages.
        let same = ["Menu", "Pause", "Minutes", "1 minute", "+1 min"];
        for text in texts.iter().filter(|text| !same.contains(&text.as_str())) {
            assert_ne!(&french.say(text), text);
        }
        assert_eq!(
            french.say("Tomorrow, 5 hours 30 minutes ahead"),
            "Demain, 5 heures 30 minutes d’avance"
        );
        assert_eq!(
            french.say("Rings in 1 hour 1 minute"),
            "Sonne dans 1 heure 1 minute"
        );
    }
}
