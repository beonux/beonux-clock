// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The card that comes when it rings.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_clock::book::Ring;
use beonux_clock::status::clock;
use beonux_look::button::{words, Weight};
use gtk::prelude::*;
use gtk::{gdk, glib, Orientation};

use crate::glyph::{self, Glyph};
use crate::page::Link;
use crate::parts::{line, note};
use crate::sound::{Sound, ROUNDS};

/// So long a card that has changed by itself takes no press: the hand was on its way to the one before.
const PAUSE: Duration = Duration::from_millis(610);

/// One thing that rings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call {
    /// The number of the alarm or the timer.
    pub id: u32,
    /// The time of the alarm. A timer shows that nothing is left.
    pub time: String,
    /// What the person wrote.
    pub name: String,
    /// Its sound. One that is too late has none.
    pub sound: Option<String>,
    /// Whether it is a timer.
    pub is_timer: bool,
}

/// The card, and what waits behind it.
pub struct Card {
    /// The window of the card.
    pub window: gtk::Window,
    link: Link,
    glyphs: [gtk::Widget; 2],
    time: gtk::Label,
    name: gtk::Label,
    hint: gtk::Label,
    hands: gtk::Box,
    more: gtk::Button,
    stop: gtk::Button,
    calls: RefCell<VecDeque<Call>>,
    sound: RefCell<Option<Sound>>,
    is_done: Cell<bool>,
    /// When something else took the place of what the person saw.
    taken: Cell<Option<Instant>>,
}

impl std::fmt::Debug for Card {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("Card")
            .field("calls", &self.calls)
            .finish_non_exhaustive()
    }
}

/// What these rings are, with everything that the card says about them.
#[must_use]
pub fn calls(link: &Link, rings: Vec<Ring>) -> Vec<Call> {
    let mut book = link.session.book();
    let call = |ring| match ring {
        Ring::Alarm(id, is_late) => book.alarm(id).map(|alarm| Call {
            id,
            time: clock(i64::from(alarm.minute) * 60),
            name: alarm.name.clone(),
            sound: (!is_late).then(|| alarm.sound.clone()),
            is_timer: false,
        }),
        Ring::Timer(id) => book.timer(id).map(|timer| Call {
            id,
            time: "00:00".into(),
            name: timer.name.clone(),
            sound: Some(timer.sound.clone()),
            is_timer: true,
        }),
    };
    let mut calls: Vec<_> = rings.into_iter().filter_map(call).collect();
    in_order(&mut calls);
    calls
}

/// What rings goes before what was only missed: that makes no sound, and nobody would know that more waits behind it.
fn in_order(calls: &mut [Call]) {
    calls.sort_by_key(|call| call.sound.is_none());
}

impl Card {
    /// A card for these calls, which are at least one.
    #[must_use]
    pub fn new(app: &gtk::Application, link: Link, calls: Vec<Call>) -> Rc<Self> {
        let glyphs = [Glyph::Alarm, Glyph::Timer].map(|one| glyph::new(one, 29));
        let (time, name, hint) = (line("large"), line("title"), note(""));
        for label in [&time, &name] {
            label.set_halign(gtk::Align::Center);
        }
        hint.set_halign(gtk::Align::Center);
        hint.set_justify(gtk::Justification::Center);
        let (more, stop) = (words("", Weight::Plain), words("", Weight::Plain));
        let hands = gtk::Box::builder().spacing(13).homogeneous(true).build();
        hands.append(&stop);
        hands.append(&more);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["ringing"])
            .width_request(476)
            .height_request(294)
            .build();
        for glyph in &glyphs {
            glyph.add_css_class("symbol");
            all.append(glyph);
        }
        for part in [
            time.upcast_ref::<gtk::Widget>(),
            name.upcast_ref(),
            hands.upcast_ref(),
            hint.upcast_ref(),
        ] {
            all.append(part);
        }
        let window = gtk::Window::builder()
            .application(app)
            .title(link.session.say("Clock"))
            .child(&all)
            .resizable(false)
            .css_classes(["beonux", "ringer"])
            .decorated(link.session.setup.has_buttons)
            .build();
        let card = Rc::new(Self {
            window,
            link,
            glyphs,
            time,
            name,
            hint,
            hands,
            more,
            stop,
            calls: RefCell::new(calls.into()),
            sound: RefCell::default(),
            is_done: Cell::default(),
            taken: Cell::default(),
        });
        card.listen();
        card.show();
        card
    }

    fn listen(self: &Rc<Self>) {
        let own = Rc::downgrade(self);
        self.more.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| own.pressed(true));
        });
        let own = Rc::downgrade(self);
        self.stop.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| own.pressed(false));
        });
        let keys = gtk::EventControllerKey::new();
        keys.set_propagation_phase(gtk::PropagationPhase::Capture);
        let own = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, _| {
            own.upgrade()
                .map_or(glib::Propagation::Proceed, |own| own.press(key))
        });
        self.window.add_controller(keys);
        // Whoever closes the card has heard it.
        let own = Rc::downgrade(self);
        self.window.connect_close_request(move |_| {
            own.upgrade()
                .map_or(glib::Propagation::Proceed, |own| own.leave())
        });
    }

    /// Somebody closes the card. After a change of its own it stays.
    fn leave(&self) -> glib::Propagation {
        if self.is_done.get() {
            return glib::Propagation::Proceed;
        }
        if self.has_just_changed() {
            return glib::Propagation::Stop;
        }
        self.close_all();
        glib::Propagation::Proceed
    }

    /// Any key gives nine minutes more, but one that only helps other keys does nothing.
    fn press(&self, key: gdk::Key) -> glib::Propagation {
        let is_helper = gdk::Key::Shift_L <= key && key <= gdk::Key::Hyper_R;
        let is_move = matches!(
            key,
            gdk::Key::Tab | gdk::Key::ISO_Left_Tab | gdk::Key::Left | gdk::Key::Right
        );
        let is_press = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space);
        if self.has_just_changed() {
            return glib::Propagation::Stop;
        }
        if key == gdk::Key::Escape {
            self.answer(false);
        } else if is_helper || is_move || is_press || !self.is_alarm() {
            // The button with the focus takes Enter and the space bar.
            return glib::Propagation::Proceed;
        } else {
            self.answer(true);
        }
        glib::Propagation::Stop
    }

    fn is_alarm(&self) -> bool {
        self.calls
            .borrow()
            .front()
            .is_some_and(|call| !call.is_timer && call.sound.is_some())
    }

    /// Ring these as well, after those that ring already. One that was only missed gives way.
    pub fn add(&self, calls: Vec<Call>) {
        let first = self.calls.borrow().front().cloned();
        self.calls.borrow_mut().extend(calls);
        in_order(self.calls.borrow_mut().make_contiguous());
        if self.calls.borrow().front() != first.as_ref() {
            self.taken.set(Some(Instant::now()));
            self.show();
        }
    }

    fn has_just_changed(&self) -> bool {
        self.taken.get().is_some_and(|then| then.elapsed() < PAUSE)
    }

    /// A button was pressed.
    fn pressed(&self, is_later: bool) {
        if !self.has_just_changed() {
            self.answer(is_later);
        }
    }

    /// Do what a button of the card does, for the lock screen. One that came too late can only be closed.
    pub fn order(&self, is_later: bool) {
        let has_later = self
            .calls
            .borrow()
            .front()
            .is_some_and(|call| call.sound.is_some());
        if has_later || !is_later {
            self.answer(is_later);
        }
    }

    /// Ring again later, or be done with it. Then comes the next one, if there is one.
    fn answer(&self, is_later: bool) {
        self.sound.take();
        let call = self.calls.borrow_mut().pop_front();
        call.iter().for_each(|call| self.settle(call, is_later));
        if self.calls.borrow().is_empty() {
            self.is_done.set(true);
            self.link.session.setup.places.hide_ringing();
            self.window.close();
        } else {
            self.show();
        }
    }

    fn settle(&self, call: &Call, is_later: bool) {
        self.link
            .change(|book, now| match (call.is_timer, is_later) {
                (true, true) => book
                    .timer(call.id)
                    .into_iter()
                    .for_each(|timer| timer.add(60_000, now)),
                (true, false) => book.remove(call.id),
                (false, true) => book
                    .alarm(call.id)
                    .into_iter()
                    .for_each(|alarm| alarm.snooze(now.div_euclid(1000))),
                // It is off since it began to ring.
                (false, false) => {}
            });
    }

    fn close_all(&self) {
        while !self.calls.borrow().is_empty() && !self.is_done.get() {
            self.answer(false);
        }
    }

    fn show(&self) {
        self.calls
            .borrow()
            .front()
            .iter()
            .for_each(|call| self.tell(call));
    }

    fn tell(&self, call: &Call) {
        self.draw_anew();
        self.glyphs[0].set_visible(!call.is_timer);
        self.glyphs[1].set_visible(call.is_timer);
        let name = self.say(&call.name, call);
        self.time.set_label(&call.time);
        self.name.set_label(&name);
        let spoken = format!("{} {name}", call.time);
        self.window
            .update_property(&[gtk::accessible::Property::Label(&spoken)]);
        self.offer(call);
        self.sound(call);
        self.tell_the_lock_screen(call);
    }

    /// Give the whole card another ground that nobody sees. GTK draws again only where something changed. Around letters
    /// that is a little too small, so a line of the last name stayed.
    fn draw_anew(&self) {
        let all = self.window.child().filter(|all| !all.has_css_class("odd"));
        self.window
            .child()
            .iter()
            .for_each(|all| all.remove_css_class("odd"));
        all.iter().for_each(|all| all.add_css_class("odd"));
    }

    /// Say what rings and never its name. What came too late does not ring.
    fn tell_the_lock_screen(&self, call: &Call) {
        let places = &self.link.session.setup.places;
        places.hide_ringing();
        if call.sound.is_some() {
            // Without it the lock screen says nothing, and the clock still rings.
            let _ = places.show_ringing(call.is_timer, &call.time);
        }
    }

    /// What the person wrote, or what it is.
    fn say(&self, name: &str, call: &Call) -> String {
        let say = |text: &str| self.link.session.say(text);
        match (name.is_empty(), call.is_timer) {
            (false, _) => name.to_owned(),
            (_, true) => say("The time is up"),
            _ => say("Alarm"),
        }
    }

    /// What can be done about it. Most people want a little more sleep, and an end to a timer.
    fn offer(&self, call: &Call) {
        let say = |text: &str| self.link.session.say(text);
        let (more, stop, hint) = match (call.is_timer, call.sound.is_none()) {
            (_, true) => (
                "",
                "Close",
                "It could not ring: the computer was off or asleep.",
            ),
            (true, _) => ("One minute more", "Stop", "Escape stops it."),
            _ => (
                "9 minutes more",
                "Stop",
                "Any key gives you 9 minutes more. Escape stops it.",
            ),
        };
        self.more.set_visible(!more.is_empty());
        self.more.set_label(&say(more));
        self.stop.set_label(&say(stop));
        self.hint.set_label(&say(hint));
        if self.is_alarm() {
            self.lead(&self.more, &self.stop);
        } else {
            self.lead(&self.stop, &self.more);
        }
    }

    /// The main button has the accent and the keys, and it is the last one.
    fn lead(&self, main: &gtk::Button, other: &gtk::Button) {
        main.set_css_classes(&["main"]);
        other.set_css_classes(&["plain"]);
        self.hands.reorder_child_after(main, Some(other));
        main.grab_focus();
    }

    fn sound(&self, call: &Call) {
        let setup = &self.link.session.setup;
        let sound = call.sound.as_deref();
        self.sound
            .replace(sound.map(|sound| Sound::new(&setup.player, &setup.folder, sound, ROUNDS)));
    }

    /// What rings, and what waits.
    #[must_use]
    pub fn calls(&self) -> Vec<Call> {
        self.calls.borrow().iter().cloned().collect()
    }
}
