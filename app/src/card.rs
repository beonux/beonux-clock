// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The card that comes when it rings.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

use beonux_clock::book::Ring;
use beonux_clock::status::clock;
use gtk::prelude::*;
use gtk::{gdk, glib, Orientation};

use crate::glyph::{self, Glyph};
use crate::page::Link;
use crate::parts::{button, line, note};
use crate::sound::{Sound, ROUNDS};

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
    glyphs: [gtk::DrawingArea; 2],
    time: gtk::Label,
    name: gtk::Label,
    hint: gtk::Label,
    more: gtk::Button,
    stop: gtk::Button,
    calls: RefCell<VecDeque<Call>>,
    sound: RefCell<Option<Sound>>,
    is_done: Cell<bool>,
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
            sound: Some(alarm.sound.clone()).filter(|_| !is_late),
            is_timer: false,
        }),
        Ring::Timer(id) => book.timer(id).map(|timer| Call {
            id,
            time: "00:00".into(),
            name: timer.name.clone(),
            sound: Some("chimes".into()),
            is_timer: true,
        }),
    };
    rings.into_iter().filter_map(call).collect()
}

impl Card {
    /// A card for these calls, which are at least one.
    #[must_use]
    pub fn new(app: &gtk::Application, link: Link, calls: Vec<Call>) -> Rc<Self> {
        let glyphs = [Glyph::Alarm, Glyph::Hourglass].map(|one| glyph::new(one, 29));
        let (time, name, hint) = (line("large"), line("title"), note(""));
        for label in [&time, &name] {
            label.set_halign(gtk::Align::Center);
        }
        hint.set_halign(gtk::Align::Center);
        hint.set_justify(gtk::Justification::Center);
        let (more, stop) = (button("", "main"), button("", "plain"));
        let hands = gtk::Box::builder().spacing(13).homogeneous(true).build();
        hands.append(&more);
        hands.append(&stop);
        let all = gtk::Box::builder()
            .orientation(Orientation::Vertical)
            .css_classes(["ringing"])
            .width_request(476)
            .height_request(294)
            .build();
        glyphs.iter().for_each(|glyph| all.append(glyph));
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
            more,
            stop,
            calls: RefCell::new(calls.into()),
            sound: RefCell::default(),
            is_done: Cell::default(),
        });
        card.listen();
        card.show();
        card
    }

    fn listen(self: &Rc<Self>) {
        let own = Rc::downgrade(self);
        self.more.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| own.answer(true));
        });
        let own = Rc::downgrade(self);
        self.stop.connect_clicked(move |_| {
            own.upgrade().iter().for_each(|own| own.answer(false));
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
                .iter()
                .filter(|own| !own.is_done.get())
                .for_each(|own| own.close_all());
            glib::Propagation::Proceed
        });
    }

    /// Any key gives nine minutes more, but one that only helps other keys does nothing.
    fn press(&self, key: gdk::Key) -> glib::Propagation {
        let is_helper = gdk::Key::Shift_L <= key && key <= gdk::Key::Hyper_R;
        let is_move = matches!(
            key,
            gdk::Key::Tab | gdk::Key::ISO_Left_Tab | gdk::Key::Left | gdk::Key::Right
        );
        let is_press = matches!(key, gdk::Key::Return | gdk::Key::KP_Enter | gdk::Key::space);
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

    /// Ring these as well, after those that are there.
    pub fn add(&self, calls: Vec<Call>) {
        self.calls.borrow_mut().extend(calls);
    }

    /// Ring again later, or be done with it. Then comes the next one, if there is one.
    fn answer(&self, is_later: bool) {
        self.sound.take();
        let Some(call) = self.calls.borrow_mut().pop_front() else {
            return;
        };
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
        if self.calls.borrow().is_empty() {
            self.is_done.set(true);
            self.window.close();
        } else {
            self.show();
        }
    }

    fn close_all(&self) {
        while !self.calls.borrow().is_empty() && !self.is_done.get() {
            self.answer(false);
        }
    }

    fn show(&self) {
        let calls = self.calls.borrow();
        let Some(call) = calls.front() else {
            return;
        };
        let say = |text: &str| self.link.session.say(text);
        let is_late = call.sound.is_none();
        self.glyphs[0].set_visible(!call.is_timer);
        self.glyphs[1].set_visible(call.is_timer);
        self.time.set_label(&call.time);
        let none = if call.is_timer {
            "The time is up"
        } else {
            "Alarm"
        };
        let name = if call.name.is_empty() {
            say(none)
        } else {
            call.name.clone()
        };
        self.name.set_label(&name);
        self.more.set_label(&say(if call.is_timer {
            "One minute more"
        } else {
            "9 minutes more"
        }));
        self.more.set_visible(!is_late);
        self.stop
            .set_label(&say(if is_late { "Close" } else { "Stop" }));
        self.hint.set_label(&say(match (call.is_timer, is_late) {
            (_, true) => "It could not ring: the computer was off or asleep.",
            (true, _) => "Escape stops it.",
            _ => "Any key gives you 9 minutes more. Escape stops it.",
        }));
        let spoken = format!("{} {name}", call.time);
        self.window
            .update_property(&[gtk::accessible::Property::Label(&spoken)]);
        let setup = &self.link.session.setup;
        let sound = call.sound.as_deref();
        self.sound
            .replace(sound.map(|sound| Sound::new(&setup.player, &setup.folder, sound, ROUNDS)));
        let first = if is_late || call.is_timer {
            &self.stop
        } else {
            &self.more
        };
        first.grab_focus();
    }

    /// What rings, and what waits.
    #[must_use]
    pub fn calls(&self) -> Vec<Call> {
        self.calls.borrow().iter().cloned().collect()
    }
}
