// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! World times. A band shows the day of each city.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use beonux_clock::city::{matches, City};
use beonux_clock::status::clock;
use beonux_clock::zone::Zone;
use beonux_look::button::{words, Weight};
use beonux_look::field;
use gtk::accessible::{Property, State};
use gtk::prelude::*;
use gtk::Orientation;

use super::band::{Band, Light};
use super::Link;
use crate::parts::{clear, head, line, note, page};
use crate::say;

/// So many cities are offered while a person types.
const OFFERED: usize = 5;

/// One city.
#[derive(Debug)]
struct Row {
    zone: String,
    all: gtk::Box,
    name: gtk::Label,
    gap: gtk::Label,
    sun: gtk::Label,
    /// The same below the name, where there is no room beside the time.
    low: gtk::Label,
    time: gtk::Label,
    band: Band,
}

impl Row {
    fn turn(&self, is_narrow: bool) {
        self.sun.set_visible(!is_narrow);
        self.low.set_visible(is_narrow);
    }

    fn show(&self, name: &str, city: Option<&City>, zone: &Zone, link: &Link, now: i64) {
        let home = link.session.home().1;
        let time = zone.local(now).1;
        let is_home = self.zone.is_empty();
        let gap = if is_home {
            "Here".into()
        } else {
            say::gap(now, zone, &home)
        };
        let gap = link.session.say(&gap);
        let (light, sun) = city.map_or_else(Default::default, |city| say::light(now, city, zone));
        let (shown, sun) = (clock(time), link.session.say(&sun));
        let all = format!("{name}, {shown}. {gap}. {sun}");
        self.all.update_property(&[Property::Label(&all)]);
        self.name.set_label(name);
        self.gap.set_label(&gap);
        self.sun.set_label(&sun);
        self.low.set_label(&sun);
        self.time.set_label(&shown);
        self.band.show(Light {
            rise: light.0,
            set: light.1,
            now: time as f64 / 86_400.0,
        });
    }
}

/// The page.
#[derive(Debug)]
pub struct World {
    /// All of it.
    pub all: gtk::Box,
    /// The field for a city.
    pub field: gtk::Entry,
    head: gtk::Box,
    link: Link,
    rows: gtk::Box,
    offers: gtk::Box,
    popover: gtk::Popover,
    empty: gtk::Label,
    shown: RefCell<Vec<Row>>,
    is_narrow: Cell<bool>,
}

impl World {
    /// Nothing is shown yet.
    #[must_use]
    pub fn new(link: Link) -> Rc<Self> {
        let say = |text: &str| link.session.say(text);
        let (head, _) = head(&say("World"));
        let field = field::search(&say("Find a city"));
        field.set_width_request(233);
        head.append(&field);
        let offers = gtk::Box::new(Orientation::Vertical, 0);
        let popover = gtk::Popover::builder()
            .child(&offers)
            .has_arrow(false)
            .autohide(false)
            .css_classes(["lines"])
            .build();
        popover.set_parent(&field);
        let below = gtk::Box::new(Orientation::Vertical, 0);
        let rows = gtk::Box::new(Orientation::Vertical, 0);
        let empty = note(&say("Type the name of a city to see its time here."));
        below.append(&rows);
        below.append(&empty);
        let world = Rc::new(Self {
            all: page(&head, &below),
            field,
            head,
            link,
            rows,
            offers,
            popover,
            empty,
            shown: RefCell::default(),
            is_narrow: Cell::default(),
        });
        world.listen();
        world
    }

    fn listen(self: &Rc<Self>) {
        let own = Rc::downgrade(self);
        self.field.connect_changed(move |_| {
            own.upgrade().iter().for_each(Self::offer);
        });
        let own = Rc::downgrade(self);
        self.field.connect_activate(move |_| {
            own.upgrade().iter().for_each(|own| own.take());
        });
        // A popover that hangs on a widget has to go before it.
        let popover = self.popover.clone();
        self.field.connect_destroy(move |_| popover.unparent());
    }

    fn found(&self) -> Vec<City> {
        let session = &self.link.session;
        let typed = self.field.text();
        let found = matches(&session.all, &typed, |city| session.name(city));
        found.into_iter().take(OFFERED).cloned().collect()
    }

    /// Show the cities that begin with what was typed.
    fn offer(self: &Rc<Self>) {
        clear(&self.offers);
        let found = self.found();
        for city in &found {
            let name = gtk::Label::new(Some(&self.link.session.name(city)));
            name.set_xalign(0.0);
            let offer = gtk::Button::builder().child(&name).build();
            let (own, zone) = (Rc::downgrade(self), city.zone.clone());
            offer.connect_clicked(move |_| {
                own.upgrade().iter().for_each(|own| own.add(&zone));
            });
            self.offers.append(&offer);
        }
        if found.is_empty() {
            self.popover.popdown();
        } else {
            self.popover.popup();
        }
    }

    /// Take the first one that is offered.
    fn take(&self) {
        match self.found().first() {
            Some(city) => self.add(&city.zone),
            None => field::refuse(&self.field),
        }
    }

    fn add(&self, zone: &str) {
        self.link.change(|book, _| book.add_city(zone));
        self.field.set_text("");
    }

    /// Show what time it is everywhere.
    pub fn show(&self) {
        let session = &self.link.session;
        let (now, home, cities) = (
            session.now().div_euclid(1000),
            session.home(),
            session.cities(),
        );
        let zones =
            std::iter::once(String::new()).chain(cities.iter().map(|(city, _)| city.zone.clone()));
        let zones: Vec<String> = zones.collect();
        let is_same = self.shown.borrow().iter().map(|row| &row.zone).eq(&zones);
        if !is_same {
            clear(&self.rows);
            self.shown
                .replace(zones.into_iter().map(|zone| self.row(zone)).collect());
        }
        let rows = self.shown.borrow();
        let here = home.0.as_ref();
        let name = here.map_or_else(|| session.say("This computer"), |city| session.name(city));
        rows[0].show(&name, here, &home.1, &self.link, now);
        for (row, (city, zone)) in rows[1..].iter().zip(&cities) {
            row.show(&session.name(city), Some(city), zone, &self.link, now);
        }
        self.empty.set_visible(cities.is_empty());
    }

    /// Where the window is narrow, the sun goes below the name of the city, and the field below
    /// the name of the page.
    pub fn turn(&self, is_narrow: bool) {
        self.head.set_orientation(if is_narrow {
            Orientation::Vertical
        } else {
            Orientation::Horizontal
        });
        self.field.set_hexpand(is_narrow);
        self.is_narrow.set(is_narrow);
        self.shown
            .borrow()
            .iter()
            .for_each(|row| row.turn(is_narrow));
    }

    /// A row. A press on a city that the person chose offers to take it away.
    fn row(&self, zone: String) -> Row {
        let [name, gap, low, sun, time] = ["city", "note", "note", "note sun", "digits"].map(line);
        let left = gtk::Box::new(Orientation::Vertical, 3);
        left.set_valign(gtk::Align::Center);
        left.add_css_class("words");
        left.append(&name);
        left.append(&gap);
        left.append(&low);
        name.set_hexpand(true);
        sun.set_ellipsize(gtk::pango::EllipsizeMode::None);
        for words in [&gap, &low] {
            words.set_ellipsize(gtk::pango::EllipsizeMode::None);
            words.set_wrap(true);
        }
        time.set_ellipsize(gtk::pango::EllipsizeMode::None);
        time.set_xalign(1.0);
        let top = gtk::Box::new(Orientation::Horizontal, 0);
        for part in [
            left.upcast_ref::<gtk::Widget>(),
            sun.upcast_ref(),
            time.upcast_ref(),
        ] {
            top.append(part);
        }
        let band = Band::dark();
        let inner = gtk::Box::new(Orientation::Vertical, 0);
        inner.append(&top);
        inner.append(&band.all);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["place"])
            .accessible_role(gtk::AccessibleRole::Group)
            .build();
        if zone.is_empty() {
            all.append(&inner);
        } else {
            self.make_open(&all, &inner, &zone);
        }
        self.rows.append(&all);
        let row = Row {
            zone,
            all,
            name,
            gap,
            sun,
            low,
            time,
            band,
        };
        row.turn(self.is_narrow.get());
        row
    }

    fn make_open(&self, all: &gtk::Box, inner: &gtk::Box, zone: &str) {
        let press = gtk::Button::builder()
            .child(inner)
            .css_classes(["open"])
            .build();
        let remove = words(&self.link.session.say("Remove"), Weight::Danger);
        remove.set_halign(gtk::Align::End);
        remove.set_visible(false);
        press.update_state(&[State::Expanded(Some(false))]);
        let shown = remove.clone();
        press.connect_clicked(move |press| {
            shown.set_visible(!shown.is_visible());
            press.update_state(&[State::Expanded(Some(shown.is_visible()))]);
        });
        let (link, zone) = (self.link.clone(), zone.to_owned());
        remove.connect_clicked(move |_| {
            link.take_away("City removed", |book| {
                book.cities.retain(|city| *city != zone);
            });
        });
        all.append(&press);
        all.append(&remove);
    }
}
