// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Alarms. The next one says how long it is until it rings, so a wrong day is seen the evening before.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_clock::alarm::{first, Alarm, Days};
use beonux_clock::book::SOUND;
use beonux_clock::status::clock;
use beonux_look::button::{words, Weight};
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use super::{Link, Quiet};
use crate::maker::Maker;
use crate::parts::{clear, entry, head, line, note, page, plus, Entry};
use crate::say;

/// What a person has to know about a ring that may not come. Beonux stays awake for an alarm.
const AWAKE: &str =
    "The computer stays awake for alarms, but closing the lid or turning it off silences them.";
/// Other desktops may go to sleep.
const ASLEEP: &str = "Alarms ring only while you are signed in and the computer is awake.";

/// What a button does with the page.
type Deed = fn(&Rc<Alarms>);

/// One alarm.
#[derive(Debug)]
struct Row {
    id: u32,
    entry: Entry,
    switch: gtk::Switch,
}

/// The page.
#[derive(Debug)]
pub struct Alarms {
    /// All of it.
    pub all: gtk::Box,
    /// Opens the wheels for a new alarm.
    pub plus: gtk::Button,
    /// Sets a new alarm, or changes one.
    pub maker: Rc<Maker>,
    link: Link,
    title: gtk::Label,
    /// What stands there while there is no alarm.
    empty: gtk::Box,
    first: gtk::Button,
    /// All that is not the wheels.
    list: gtk::Box,
    rows: gtk::Box,
    after: gtk::Label,
    shown: RefCell<Vec<Row>>,
    /// The alarm that is being changed, by its number.
    open: Cell<Option<u32>>,
    quiet: Quiet,
}

/// The numbers of the wheels for a minute of the day.
fn wheels(minute: u16) -> [u32; 2] {
    [u32::from(minute) / 60, u32::from(minute) % 60]
}

/// The page without an alarm: what is missing, and the way to one.
fn empty(nothing: &str, new: &str) -> (gtk::Box, gtk::Button) {
    let all = gtk::Box::builder()
        .orientation(Orientation::Vertical)
        .halign(gtk::Align::Center)
        .css_classes(["empty"])
        .build();
    let (title, first) = (line("title"), words(new, Weight::Main));
    title.set_label(nothing);
    title.set_halign(gtk::Align::Center);
    first.set_halign(gtk::Align::Center);
    all.append(&title);
    all.append(&first);
    (all, first)
}

impl Alarms {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let (head, title) = head(&say("Alarms"));
        let plus = plus(&say("New Alarm"));
        head.append(&plus);
        let parts = [(24, "", "Hours"), (60, "", "Minutes")];
        let maker = Maker::new(&link, &parts, ("emblem-ok-symbolic", "Done"));
        maker.all.set_visible(false);
        let (empty, first) = empty(&say("No alarm"), &say("New Alarm"));
        let is_beonux = !link.session.setup.has_buttons;
        let truth = say(if is_beonux { AWAKE } else { ASLEEP });
        let after = note(&truth);
        maker.hint.set_label(&truth);
        let rows = gtk::Box::new(Orientation::Vertical, 0);
        let below = gtk::Box::new(Orientation::Vertical, 0);
        let list = gtk::Box::new(Orientation::Vertical, 0);
        list.append(&empty);
        list.append(&rows);
        list.append(&after);
        below.append(&maker.all);
        below.append(&list);
        let alarms = Rc::new(Self {
            all: page(&head, &below),
            plus,
            maker,
            link,
            title,
            empty,
            first,
            list,
            rows,
            after,
            shown: RefCell::default(),
            open: Cell::default(),
            quiet: Quiet::default(),
        });
        alarms.listen();
        alarms
    }

    fn listen(self: &Rc<Self>) {
        let deeds: [(&gtk::Button, Deed); 5] = [
            (&self.plus, |own| own.begin(None)),
            (&self.first, |own| own.begin(None)),
            (&self.maker.deck.left, |own| own.open_the_wheels(false)),
            (&self.maker.deck.right, |own| own.finish()),
            (&self.maker.remove, |own| own.remove()),
        ];
        for (button, deed) in deeds {
            let own = Rc::downgrade(self);
            button.connect_clicked(move |_| own.upgrade().iter().for_each(deed));
        }
    }

    /// Either the wheels or the list. One thing at a time is easier to read.
    fn open_the_wheels(&self, is_open: bool) {
        self.maker.all.set_visible(is_open);
        self.list.set_visible(!is_open);
        self.plus.set_visible(!is_open);
        let title = match (is_open, self.open.get()) {
            (false, _) => "Alarms",
            (true, None) => "New Alarm",
            (true, Some(_)) => "Change Alarm",
        };
        self.title.set_label(&self.link.session.say(title));
    }

    /// Go back to the list. Says whether the wheels were there.
    pub fn leave(&self) -> bool {
        let was_open = self.maker.all.is_visible();
        self.open_the_wheels(false);
        was_open
    }

    /// Open the wheels, for this alarm or for a new one.
    pub fn begin(self: &Rc<Self>, id: Option<u32>) {
        let session = &self.link.session;
        let mut book = session.book();
        let there = id.and_then(|id| book.alarm(id).cloned());
        self.open.set(there.as_ref().map(|alarm| alarm.id));
        self.maker.allow_the_end(there.is_some());
        if let Some(alarm) = there {
            self.maker
                .show(&wheels(alarm.minute), &alarm.name, &alarm.sound, alarm.days);
        } else {
            let (_, second) = session.home().1.local(session.now().div_euclid(1000));
            self.maker
                .show(&wheels((second / 60) as u16), "", SOUND, Days::ONCE);
        }
        self.open_the_wheels(true);
        self.maker.wheels[0].grab_focus();
    }

    /// A digit begins the time of a new alarm.
    pub fn enter(self: &Rc<Self>, digit: u32) {
        if !self.maker.all.is_visible() {
            self.begin(None);
        }
        self.maker.enter(0, digit);
    }

    /// Set the alarm that the wheels show.
    fn finish(&self) {
        let (maker, id) = (&self.maker, self.open.get());
        let time = maker.time();
        let minute = (time[0] * 60 + time[1]) as u16;
        let (name, sound, days) = (maker.name.text(), maker.sound(), maker.chosen_days());
        self.open_the_wheels(false);
        self.link.change(|book, _| {
            let id = id.or_else(|| book.add_alarm(minute, ""));
            let alarm = id.and_then(|id| book.alarm(id));
            alarm.into_iter().for_each(|alarm| {
                alarm.minute = minute;
                alarm.name = beonux_clock::words::tidy(&name, beonux_clock::book::NAME);
                alarm.sound = sound.into();
                alarm.days = days;
                // Whoever sets it wants it to ring, and not at the time that it had before.
                alarm.switch(false);
                alarm.switch(true);
            });
        });
    }

    fn remove(&self) {
        self.open_the_wheels(false);
        let id = self.open.take().unwrap_or_default();
        self.link.take_away("Alarm removed", |book| book.remove(id));
    }

    /// Show every alarm, the earliest of the day first.
    pub fn show(self: &Rc<Self>) {
        let session = &self.link.session;
        let (now, home) = (session.now().div_euclid(1000), session.home().1);
        let mut alarms = session.book().alarms;
        alarms.sort_by_key(|alarm| (alarm.minute, alarm.id));
        self.empty.set_visible(alarms.is_empty());
        self.list(&alarms);
        self.after.set_visible(!alarms.is_empty());
        let next = first(&alarms, now, &home).map(|(at, alarm)| (alarm.id, say::next(at, now)));
        let rows = self.shown.borrow();
        self.quiet.during(|| {
            for (row, alarm) in rows.iter().zip(&alarms) {
                let soon = next.as_ref().filter(|(id, _)| *id == alarm.id);
                let days = say::days(alarm, now, &home, &session.language);
                self.fill(row, alarm, &days, soon.map(|(_, text)| session.say(text)));
            }
        });
    }

    /// A row for each, and new rows only when there are others.
    fn list(self: &Rc<Self>, alarms: &[Alarm]) {
        let ids: Vec<u32> = alarms.iter().map(|alarm| alarm.id).collect();
        let is_same = self.shown.borrow().iter().map(|row| &row.id).eq(&ids);
        if !is_same {
            clear(&self.rows);
            let rows = ids.into_iter().map(|id| self.row(id));
            self.shown.replace(rows.collect());
        }
    }

    /// The next one also says how soon it rings.
    fn fill(&self, row: &Row, alarm: &Alarm, days: &str, soon: Option<String>) {
        let time = clock(i64::from(alarm.minute) * 60);
        let name = if alarm.name.is_empty() {
            days.to_owned()
        } else {
            say::after(&alarm.name, days, &self.link.session.language)
        };
        let soon = soon.unwrap_or_default();
        row.entry.soon.set_label(&soon);
        row.entry.soon.set_visible(!soon.is_empty());
        row.entry.time.set_label(&time);
        row.entry.note.set_label(&name);
        row.entry.set_quiet(!alarm.on);
        let all = format!("{time}, {name}");
        let spoken = format!("{all}. {soon}");
        row.entry.press.update_property(&[Property::Label(&spoken)]);
        row.switch.update_property(&[Property::Label(&all)]);
        row.switch.set_active(alarm.on);
    }

    /// A press on it opens the wheels.
    fn row(self: &Rc<Self>, id: u32) -> Row {
        let entry = entry();
        let own = Rc::downgrade(self);
        entry.press.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| own.begin(Some(id)));
        });
        let switch = gtk::Switch::builder().valign(gtk::Align::Center).build();
        let (link, quiet) = (self.link.clone(), self.quiet.clone());
        switch.connect_active_notify(move |switch| {
            if !quiet.is_on() {
                let on = switch.is_active();
                link.change(|book, _| {
                    book.alarm(id)
                        .into_iter()
                        .for_each(|alarm| alarm.switch(on))
                });
            }
        });
        let all = gtk::Box::builder().spacing(13).css_classes(["row"]).build();
        all.append(&entry.all);
        all.append(&switch);
        self.rows.append(&all);
        Row { id, entry, switch }
    }
}
