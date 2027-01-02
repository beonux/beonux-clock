// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Timers. The wheels or one press on a recent one start a timer, and several run at once.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_clock::alarm::Days;
use beonux_clock::book::Recent;
use beonux_clock::timer::{sort, State, Timer, SOUND};
use beonux_clock::watch::minutes;
use beonux_look::button::{change, words, Weight};
use beonux_look::row::part;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use super::dial::Dial;
use super::Link;
use crate::maker::Maker;
use crate::parts::{ball, clear, entry, head, note, page, plus, Entry};
use crate::say;

/// The lengths that are offered to a person who has not started a timer yet, in minutes.
pub const READY: [u32; 3] = [5, 10, 30];
/// No program of a person can wake a computer, so the page says what happens instead.
const ASLEEP: &str = "If the computer is asleep at the end, a timer rings when it wakes.";
/// The symbols of the round buttons.
const START: &str = "media-playback-start-symbolic";
const PAUSE: &str = "media-playback-pause-symbolic";
/// What the wheels show at first, in hours, minutes and seconds.
const FIRST: [u32; 3] = [0, 5, 0];

/// The seconds that a person reads: one that has begun counts as whole, so that a timer shows
/// 00:00 only when it is over.
#[must_use]
pub fn left(timer: &Timer, now: i64) -> String {
    minutes((timer.left(now) + 999).div_euclid(1000))
}

/// One timer that runs, waits or is over.
#[derive(Debug)]
struct Line {
    id: u32,
    entry: Entry,
    dial: Dial,
    pause: gtk::Button,
    /// More time, and the end. They are there while the timer waits, and after a press on it.
    hands: gtk::Box,
    is_open: Rc<Cell<bool>>,
}

/// The page.
#[derive(Debug)]
pub struct Timers {
    /// All of it.
    pub all: gtk::Box,
    /// The wheels.
    pub maker: Rc<Maker>,
    /// Opens the wheels while a timer is there.
    pub plus: gtk::Button,
    title: gtk::Label,
    /// A person wants one more timer.
    is_open: Cell<bool>,
    link: Link,
    lines: gtk::Box,
    shown: RefCell<Vec<Line>>,
    /// What happens to the running ones while the computer sleeps.
    asleep: gtk::Label,
    part: gtk::Label,
    rows: gtk::Box,
    /// The recent ones that the rows show.
    recent: RefCell<Option<Vec<Recent>>>,
}

/// So long do the wheels say, in seconds.
fn seconds(time: &[u32]) -> u32 {
    time.iter().fold(0, |sum, part| sum * 60 + part)
}

impl Timers {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let session = Rc::clone(&link.session);
        let (head, title) = head(&session.say("Timers"));
        let plus = plus(&session.say("New timer"));
        head.append(&plus);
        let parts = [
            (24, "hours", "Hours"),
            (60, "min", "Minutes"),
            (60, "sec", "Seconds"),
        ];
        let maker = Maker::new(&link, &parts, (START, "Start"));
        maker.hide_the_days();
        let lines = gtk::Box::new(Orientation::Vertical, 0);
        lines.add_css_class("running");
        let asleep = note(&session.say(ASLEEP));
        let (part, rows) = (part(""), gtk::Box::new(Orientation::Vertical, 0));
        let below = gtk::Box::new(Orientation::Vertical, 0);
        below.append(&lines);
        below.append(&asleep);
        below.append(&maker.all);
        below.append(&part);
        below.append(&rows);
        let timers = Rc::new(Self {
            all: page(&head, &below),
            maker,
            plus,
            title,
            is_open: Cell::default(),
            link,
            lines,
            shown: RefCell::default(),
            asleep,
            part,
            rows,
            recent: RefCell::default(),
        });
        timers.listen();
        timers.empty();
        timers.fold(false);
        timers
    }

    fn listen(self: &Rc<Self>) {
        let does = |deed: fn(&Self)| {
            let own = Rc::downgrade(self);
            move || own.upgrade().iter().for_each(|own| deed(own))
        };
        let (start, leave, typed) = (does(Self::start), does(Self::cancel), does(Self::look));
        let (deck, open) = (&self.maker.deck, does(Self::open));
        deck.right.connect_clicked(move |_| start());
        deck.left.connect_clicked(move |_| leave());
        self.plus.connect_clicked(move |_| open());
        self.maker.name.connect_changed(move |_| typed());
        for wheel in &self.maker.wheels {
            wheel.connect_changed(does(Self::look));
        }
    }

    /// The buttons only offer what there is to do.
    fn look(&self) {
        let time = self.maker.time();
        let is_first = time == FIRST && self.maker.name.text().is_empty();
        let can_leave = !is_first || self.is_open.get();
        self.maker.deck.left.set_sensitive(can_leave);
        self.maker.deck.right.set_sensitive(seconds(&time) > 0);
    }

    /// The wheels as they were at first.
    fn empty(&self) {
        self.maker.show(&FIRST, "", SOUND, Days::ONCE);
        self.look();
    }

    /// Either the timers that run or the wheels for one more. One thing at a time is easier to read.
    fn fold(&self, has_timers: bool) {
        let is_new = self.is_open.get() && has_timers;
        self.is_open.set(is_new);
        self.maker.all.set_visible(is_new || !has_timers);
        self.plus.set_visible(has_timers && !is_new);
        for part in [
            self.lines.upcast_ref::<gtk::Widget>(),
            self.asleep.upcast_ref(),
        ] {
            part.set_visible(has_timers && !is_new);
        }
        let title = if is_new { "New timer" } else { "Timers" };
        self.title.set_label(&self.link.session.say(title));
    }

    /// Show the wheels, and give them the keys.
    pub fn open(&self) {
        let has_timers = !self.link.session.book().timers.is_empty();
        self.is_open.set(has_timers);
        self.fold(has_timers);
        self.look();
        self.maker.wheels[1].grab_focus();
    }

    /// A digit begins the length of a new timer.
    pub fn enter(&self, digit: u32) {
        if !self.maker.all.is_visible() {
            self.open();
        }
        self.maker.enter(1, digit);
    }

    /// Go back to the timers that run. Says whether there was something to leave.
    pub fn leave(&self) -> bool {
        let was_open = self.is_open.get();
        if was_open {
            self.cancel();
        }
        was_open
    }

    fn cancel(&self) {
        self.is_open.set(false);
        self.fold(!self.link.session.book().timers.is_empty());
        self.empty();
    }

    /// Start what the wheels say.
    fn start(&self) {
        let like = Recent {
            seconds: seconds(&self.maker.time()),
            sound: self.maker.sound().into(),
            name: self.maker.name.text().into(),
        };
        self.is_open.set(false);
        self.begin(like);
        self.empty();
    }

    fn begin(&self, like: Recent) {
        self.link.change(|book, now| {
            book.start(like, now);
        });
    }

    /// Show every timer, the one that ends first before the others, and the recent ones.
    pub fn show(self: &Rc<Self>) {
        let session = &self.link.session;
        let (now, book) = (session.now(), session.book());
        let mut timers = book.timers;
        sort(&mut timers);
        let is_same = self
            .shown
            .borrow()
            .iter()
            .map(|line| line.id)
            .eq(timers.iter().map(|timer| timer.id));
        if !is_same {
            clear(&self.lines);
            self.shown
                .replace(timers.iter().map(|timer| self.line(timer)).collect());
        }
        self.fold(!timers.is_empty());
        for (line, timer) in self.shown.borrow().iter().zip(&timers) {
            self.fill(line, timer, now);
        }
        self.list(book.recent);
    }

    /// The recent ones. A person without any gets some to begin with.
    fn list(self: &Rc<Self>, recent: Vec<Recent>) {
        if self.recent.borrow().as_ref() == Some(&recent) {
            return;
        }
        clear(&self.rows);
        let part = if recent.is_empty() {
            "To begin with"
        } else {
            "Recent"
        };
        self.part.set_label(&self.link.session.say(part));
        let ready = READY.map(|count| Recent {
            seconds: count * 60,
            sound: SOUND.into(),
            name: String::new(),
        });
        for like in &recent {
            self.row(like, true);
        }
        if recent.is_empty() {
            ready.iter().for_each(|like| self.row(like, false));
        }
        self.recent.replace(Some(recent));
    }

    /// A press on it offers to take it away, and the round button starts it.
    fn row(&self, like: &Recent, can_go: bool) {
        let session = &self.link.session;
        let entry = entry();
        let time = minutes(i64::from(like.seconds));
        let name = self.words(&like.name, like.seconds);
        entry.time.set_label(&time);
        entry.note.set_label(&name);
        entry.press.update_property(&[Property::Label(&name)]);
        entry.press.set_sensitive(can_go);
        let remove = words(&session.say("Remove"), Weight::Danger);
        remove.set_visible(false);
        let shown = remove.clone();
        entry
            .press
            .connect_clicked(move |_| shown.set_visible(!shown.is_visible()));
        let (link, old) = (self.link.clone(), like.clone());
        remove.connect_clicked(move |_| {
            link.take_away("Timer removed", |book| book.forget(&old));
        });
        let start = ball(START, &format!("{} {name}", session.say("Start")));
        let (link, like) = (self.link.clone(), like.clone());
        start.connect_clicked(move |_| {
            let like = like.clone();
            link.change(|book, now| {
                book.start(like, now);
            });
        });
        let all = gtk::Box::builder().spacing(13).css_classes(["row"]).build();
        all.append(&entry.all);
        all.append(&remove);
        all.append(&start);
        self.rows.append(&all);
    }

    fn fill(&self, line: &Line, timer: &Timer, now: i64) {
        let runs = matches!(timer.state, State::Runs(_));
        let word = self.link.session.say(if runs { "Pause" } else { "Go on" });
        let name = self.words(&timer.name, (timer.length / 1000) as u32);
        line.entry.time.set_label(&left(timer, now));
        if line.entry.note.text() != name {
            line.entry.note.set_label(&name);
            line.entry.press.update_property(&[Property::Label(&name)]);
        }
        line.dial
            .show(timer.left(now) as f64 / timer.length.max(1) as f64);
        if line.pause.tooltip_text().is_none_or(|text| text != word) {
            change(&line.pause, if runs { PAUSE } else { START }, &word);
        }
        line.pause.set_sensitive(!timer.is_over(now));
        line.hands
            .set_visible(line.is_open.get() || !runs || timer.is_over(now));
    }

    /// The name and the length, as a line says them.
    fn words(&self, name: &str, seconds: u32) -> String {
        let span = self.link.session.say(&say::length(seconds));
        if name.is_empty() {
            span
        } else {
            format!("{name}, {span}")
        }
    }

    fn line(self: &Rc<Self>, timer: &Timer) -> Line {
        let (id, entry, is_open) = (timer.id, entry(), Rc::new(Cell::new(false)));
        let (own, open) = (Rc::downgrade(self), Rc::clone(&is_open));
        entry.press.connect_clicked(move |_| {
            open.set(!open.get());
            own.upgrade().iter().for_each(Self::show);
        });
        let (pause, dial) = (ball(PAUSE, ""), Dial::whole());
        self.hear(&pause, id, |timer, now| timer.toggle(now));
        let ring = gtk::Overlay::builder()
            .child(&dial.all)
            .valign(gtk::Align::Center)
            .css_classes(["ring"])
            .build();
        ring.add_overlay(&pause);
        let top = gtk::Box::new(Orientation::Horizontal, 13);
        top.append(&entry.all);
        top.append(&ring);
        let hands = self.hands(id);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["row"])
            .build();
        all.append(&top);
        all.append(&hands);
        self.lines.append(&all);
        Line {
            id,
            entry,
            dial,
            pause,
            hands,
            is_open,
        }
    }

    fn hear(&self, button: &gtk::Button, id: u32, how: fn(&mut Timer, i64)) {
        let link = self.link.clone();
        button.connect_clicked(move |_| {
            link.change(|book, now| book.timer(id).into_iter().for_each(|timer| how(timer, now)));
        });
    }

    fn hands(&self, id: u32) -> gtk::Box {
        let say = |word: &str| self.link.session.say(word);
        let (end, more) = (
            words(&say("End"), Weight::Danger),
            words(&say("+1 min"), Weight::Plain),
        );
        more.update_property(&[Property::Label(&say("One minute more"))]);
        self.hear(&more, id, |timer, now| timer.add(60_000, now));
        let link = self.link.clone();
        end.connect_clicked(move |_| {
            link.take_away("Timer removed", |book| book.remove(id));
        });
        let hands = gtk::Box::new(Orientation::Horizontal, 13);
        hands.append(&end);
        hands.append(&more);
        hands
    }
}
