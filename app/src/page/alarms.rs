// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Alarms. Type a time and press Enter: that is all.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_clock::alarm::Alarm;
use beonux_clock::status::clock;
use beonux_clock::tone::SOUNDS;
use beonux_clock::words::time;
use beonux_clock::zone::Zone;
use gtk::accessible::{Property, State};
use gtk::prelude::*;
use gtk::Orientation;

use super::{Link, Quiet};
use crate::parts::{button, clear, line, note, page, Head};
use crate::say;

/// One alarm.
#[derive(Debug)]
struct Row {
    id: u32,
    all: gtk::Box,
    press: gtk::Button,
    days: gtk::Label,
    switch: gtk::Switch,
    more: gtk::FlowBox,
    ways: Vec<gtk::ToggleButton>,
    sounds: Vec<gtk::CheckButton>,
}

/// The page.
#[derive(Debug)]
pub struct Alarms {
    /// All of it.
    pub all: gtk::Box,
    /// The name of the page, and the field for a time.
    pub head: Head,
    link: Link,
    next: gtk::Label,
    rows: gtk::Box,
    after: gtk::Label,
    shown: RefCell<Vec<Row>>,
    /// The alarm that shows its days, by its number.
    open: Rc<Cell<Option<u32>>>,
    quiet: Quiet,
}

impl Alarms {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let head = Head::new(&say("Alarms"), &say("Such as 7:30 Get up"));
        let next = note("");
        let after = note(&say(
            "After a restart, alarms ring once you have signed in.",
        ));
        let rows = gtk::Box::new(Orientation::Vertical, 0);
        let below = gtk::Box::new(Orientation::Vertical, 0);
        for part in [
            next.upcast_ref::<gtk::Widget>(),
            rows.upcast_ref(),
            after.upcast_ref(),
        ] {
            below.append(part);
        }
        let alarms = Rc::new(Self {
            all: page(&head, &below),
            head,
            link,
            next,
            rows,
            after,
            shown: RefCell::default(),
            open: Rc::default(),
            quiet: Quiet::default(),
        });
        let own = Rc::downgrade(&alarms);
        alarms.head.field.connect_activate(move |_| {
            own.upgrade().iter().for_each(|own| own.take());
        });
        alarms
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
        self.next
            .set_label(&session.say(&say::next(&alarms, now, &home)));
        self.after.set_visible(!alarms.is_empty());
        let is_same = self
            .shown
            .borrow()
            .iter()
            .map(|row| row.id)
            .eq(alarms.iter().map(|alarm| alarm.id));
        if !is_same {
            clear(&self.rows);
            self.shown
                .replace(alarms.iter().map(|alarm| self.row(alarm)).collect());
        }
        let rows = self.shown.borrow();
        self.quiet.during(|| {
            for (row, alarm) in rows.iter().zip(&alarms) {
                self.fill(row, alarm, now, &home);
            }
        });
    }

    fn fill(&self, row: &Row, alarm: &Alarm, now: i64, home: &Zone) {
        let session = &self.link.session;
        let days = say::days(alarm, now, home, &session.language);
        row.days.set_label(&days);
        let time = clock(i64::from(alarm.minute) * 60);
        let all = format!("{time} {}, {days}", alarm.name);
        row.press.update_property(&[Property::Label(&all)]);
        row.switch.update_property(&[Property::Label(&all)]);
        row.switch.set_active(alarm.on);
        if alarm.on {
            row.all.remove_css_class("off");
        } else {
            row.all.add_css_class("off");
        }
        for (day, way) in row.ways.iter().enumerate() {
            way.set_active(alarm.days.has(day as u8));
        }
        for (sound, name) in row.sounds.iter().zip(SOUNDS) {
            sound.set_active(alarm.sound == name);
        }
        let is_open = self.open.get() == Some(alarm.id);
        row.more.set_visible(is_open);
        row.press.update_state(&[State::Expanded(Some(is_open))]);
    }

    fn row(self: &Rc<Self>, alarm: &Alarm) -> Row {
        let id = alarm.id;
        let time = line("digits");
        time.set_label(&clock(i64::from(alarm.minute) * 60));
        time.set_ellipsize(gtk::pango::EllipsizeMode::None);
        let (name, days) = (line("heading"), line("note"));
        name.set_label(&alarm.name);
        name.set_visible(!alarm.name.is_empty());
        // A narrow window has room for two lines of it, and none of it may be missing.
        days.set_ellipsize(gtk::pango::EllipsizeMode::None);
        days.set_wrap(true);
        let words = gtk::Box::new(Orientation::Vertical, 3);
        words.set_valign(gtk::Align::Center);
        words.set_hexpand(true);
        words.append(&name);
        words.append(&days);
        let inner = gtk::Box::new(Orientation::Horizontal, 0);
        inner.append(&time);
        inner.append(&words);
        let press = gtk::Button::builder()
            .child(&inner)
            .hexpand(true)
            .css_classes(["open"])
            .build();
        let own = Rc::downgrade(self);
        press.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| {
                own.open.set((own.open.get() != Some(id)).then_some(id));
                own.show();
            });
        });
        let switch = self.switch(id);
        let top = gtk::Box::new(Orientation::Horizontal, 13);
        top.append(&press);
        top.append(&switch);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["card"])
            .build();
        let (more, ways, sounds) = self.more(id);
        all.append(&top);
        all.append(&more);
        self.rows.append(&all);
        Row {
            id,
            all,
            press,
            days,
            switch,
            more,
            ways,
            sounds,
        }
    }

    fn switch(&self, id: u32) -> gtk::Switch {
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
        switch
    }

    /// The days, the sound and Remove. They go below each other where there is no room.
    fn more(&self, id: u32) -> (gtk::FlowBox, Vec<gtk::ToggleButton>, Vec<gtk::CheckButton>) {
        let days = gtk::Box::new(Orientation::Horizontal, 0);
        let ways: Vec<_> = (0..7).map(|day| self.day(id, day)).collect();
        ways.iter().for_each(|way| days.append(way));
        let (sound, sounds) = self.sound(id);
        let remove = button(&self.link.session.say("Remove"), "plain");
        let link = self.link.clone();
        remove.connect_clicked(move |_| link.change(|book, _| book.remove(id)));
        let hands = gtk::Box::new(Orientation::Horizontal, 8);
        hands.set_halign(gtk::Align::End);
        hands.append(&sound);
        hands.append(&remove);
        let more = gtk::FlowBox::builder()
            .selection_mode(gtk::SelectionMode::None)
            .max_children_per_line(2)
            .css_classes(["more"])
            .build();
        for part in [&days, &hands] {
            let child = gtk::FlowBoxChild::builder()
                .child(part)
                .focusable(false)
                .build();
            more.insert(&child, -1);
        }
        (more, ways, sounds)
    }

    fn day(&self, id: u32, day: u8) -> gtk::ToggleButton {
        let session = &self.link.session;
        let at = usize::from(day);
        let way = gtk::ToggleButton::builder()
            .label(session.say(say::SHORT[at]))
            .css_classes(["day"])
            .build();
        way.update_property(&[Property::Label(&session.say(say::DAYS[at]))]);
        let (link, quiet) = (self.link.clone(), self.quiet.clone());
        way.connect_toggled(move |_| {
            if !quiet.is_on() {
                link.change(|book, _| {
                    let alarm = book.alarm(id);
                    alarm
                        .into_iter()
                        .for_each(|alarm| alarm.days = alarm.days.toggled(day));
                });
            }
        });
        way
    }

    /// The sounds. One that is chosen is heard once.
    fn sound(&self, id: u32) -> (gtk::MenuButton, Vec<gtk::CheckButton>) {
        let list = gtk::Box::new(Orientation::Vertical, 0);
        let popover = gtk::Popover::builder()
            .child(&list)
            .has_arrow(false)
            .css_classes(["lines"])
            .build();
        let mut all: Vec<gtk::CheckButton> = Vec::new();
        for (name, shown) in SOUNDS.into_iter().zip(["Bell", "Chimes", "Wood", "Pulse"]) {
            let choice = gtk::CheckButton::with_label(&self.link.session.say(shown));
            choice.set_group(all.first());
            let (link, quiet) = (self.link.clone(), self.quiet.clone());
            choice.connect_active_notify(move |choice| {
                if choice.is_active() && !quiet.is_on() {
                    link.change(|book, _| {
                        let alarm = book.alarm(id);
                        alarm
                            .into_iter()
                            .for_each(|alarm| alarm.sound = name.into());
                    });
                    (link.hear)(name);
                }
            });
            list.append(&choice);
            all.push(choice);
        }
        let open = gtk::MenuButton::builder()
            .label(self.link.session.say("Sound"))
            .popover(&popover)
            .css_classes(["choice"])
            .build();
        (open, all)
    }
}
