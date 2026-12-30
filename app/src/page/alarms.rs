// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Alarms. The next one stands at the top, so a wrong day is seen the evening before.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_clock::alarm::{first, Alarm, Days};
use beonux_clock::book::SOUND;
use beonux_clock::status::clock;
use beonux_clock::words::time;
use beonux_clock::zone::Zone;
use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::Orientation;

use super::{Link, Quiet};
use crate::glyph::Glyph;
use crate::maker::Maker;
use crate::parts::{button, clear, entry, heading, note, page, Entry, Head};
use crate::say;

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
    /// The name of the page, the field for a time, and the plus.
    pub head: Head,
    /// Sets a new alarm, or changes one.
    pub maker: Rc<Maker>,
    link: Link,
    next: Entry,
    change: gtk::Button,
    others: gtk::Label,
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

impl Alarms {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let head = Head::new(
            &say("Alarms"),
            &say("Such as 7:30 Get up"),
            &say("New alarm"),
        );
        let parts = [(24, "", "Hours"), (60, "", "Minutes")];
        let maker = Maker::new(&link, &parts, (Glyph::Tick, "Done"));
        maker.all.set_visible(false);
        let (next, change) = (entry(), button(&say("Change"), "plain"));
        change.set_valign(gtk::Align::Center);
        let first = gtk::Box::builder().spacing(13).css_classes(["row"]).build();
        first.append(&next.all);
        first.append(&change);
        let after = note(&say(
            "After a restart, alarms ring once you have signed in.",
        ));
        let (others, rows) = (
            heading(&say("All alarms")),
            gtk::Box::new(Orientation::Vertical, 0),
        );
        let below = gtk::Box::new(Orientation::Vertical, 0);
        let list = gtk::Box::new(Orientation::Vertical, 0);
        list.append(&heading(&say("Next alarm")));
        list.append(&first);
        list.append(&others);
        list.append(&rows);
        list.append(&after);
        below.append(&maker.all);
        below.append(&list);
        let alarms = Rc::new(Self {
            all: page(&head, &below),
            head,
            maker,
            link,
            next,
            change,
            others,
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
            (&self.head.plus, |own| own.begin(None)),
            (&self.change, |own| own.begin(own.first())),
            (&self.maker.deck.left, |own| own.open_the_wheels(false)),
            (&self.maker.deck.right, |own| own.finish()),
            (&self.maker.remove, |own| own.remove()),
        ];
        for (button, deed) in deeds {
            let own = Rc::downgrade(self);
            button.connect_clicked(move |_| own.upgrade().iter().for_each(deed));
        }
        let own = Rc::downgrade(self);
        self.head
            .field
            .connect_activate(move |_| own.upgrade().iter().for_each(|own| own.take()));
    }

    /// The number of the alarm that rings first.
    fn first(&self) -> Option<u32> {
        let session = &self.link.session;
        let (now, home) = (session.now().div_euclid(1000), session.home().1);
        first(&session.book().alarms, now, &home).map(|(_, alarm)| alarm.id)
    }

    /// Either the wheels or the list. One thing at a time is easier to read.
    fn open_the_wheels(&self, is_open: bool) {
        self.maker.all.set_visible(is_open);
        self.list.set_visible(!is_open);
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
        self.maker.remove.set_visible(there.is_some());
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

    /// Set the alarm that the wheels show.
    fn finish(&self) {
        let (maker, id) = (&self.maker, self.open.get());
        let time = maker.time();
        let minute = (time[0] * 60 + time[1]) as u16;
        let (name, sound, days) = (
            maker.name.text(),
            maker.sounds.chosen(),
            maker.chosen_days(),
        );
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
        self.link.change(|book, _| book.remove(id));
    }

    /// Set the alarm that was typed.
    fn take(&self) {
        let Some((minute, name)) = time(&self.head.field.text()) else {
            self.head.refuse();
            return;
        };
        self.link.change(|book, _| {
            book.add_alarm(minute, &name);
        });
        self.head.field.set_text("");
    }

    /// Show every alarm, the earliest of the day first.
    pub fn show(self: &Rc<Self>) {
        let session = &self.link.session;
        let (now, home) = (session.now().div_euclid(1000), session.home().1);
        let mut alarms = session.book().alarms;
        alarms.sort_by_key(|alarm| (alarm.minute, alarm.id));
        self.show_the_next(&alarms, now, &home);
        self.after.set_visible(!alarms.is_empty());
        self.others.set_visible(!alarms.is_empty());
        let is_same = self
            .shown
            .borrow()
            .iter()
            .map(|row| row.id)
            .eq(alarms.iter().map(|alarm| alarm.id));
        if !is_same {
            clear(&self.rows);
            self.shown
                .replace(alarms.iter().map(|alarm| self.row(alarm.id)).collect());
        }
        let rows = self.shown.borrow();
        self.quiet.during(|| {
            for (row, alarm) in rows.iter().zip(&alarms) {
                self.fill(row, alarm, now, &home);
            }
        });
    }

    fn show_the_next(&self, alarms: &[Alarm], now: i64, home: &Zone) {
        let session = &self.link.session;
        let next = first(alarms, now, home);
        let text = next.as_ref().map(|(at, _)| clock(home.local(*at).1));
        self.next
            .time
            .set_label(&text.unwrap_or_else(|| session.say("No alarm")));
        self.next
            .note
            .set_label(&session.say(&say::next(next.as_ref().map(|next| next.0), now)));
        self.next.set_quiet(next.is_none());
        self.change.set_visible(next.is_some());
    }

    fn fill(&self, row: &Row, alarm: &Alarm, now: i64, home: &Zone) {
        let days = say::days(alarm, now, home, &self.link.session.language);
        let time = clock(i64::from(alarm.minute) * 60);
        let name = if alarm.name.is_empty() {
            days
        } else {
            say::after(&alarm.name, &days, &self.link.session.language)
        };
        row.entry.time.set_label(&time);
        row.entry.note.set_label(&name);
        row.entry.set_quiet(!alarm.on);
        let all = format!("{time}, {name}");
        row.entry.press.update_property(&[Property::Label(&all)]);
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
