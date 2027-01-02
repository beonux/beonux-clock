// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window of the clock.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};
use std::time::Duration;

use beonux_clock::book::Ring;
use beonux_clock::timer::{sort, State};
use beonux_look::style::room;
use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;
use gtk::{gio, glib};

use crate::about;
use crate::card::{calls, Card};
use crate::frame::{Frame, WAYS};
use crate::page::alarms::Alarms;
use crate::page::timers::{left, Timers};
use crate::page::watch::Stopwatch;
use crate::page::world::World;
use crate::page::Link;
use crate::parts::has_large_letters;
use crate::session::{Session, Setup};
use crate::sound::Sound;

/// The rules of this window, behind those that all apps share.
pub const STYLE: &str = include_str!("style.css");

/// Below this width, that of a phone, digits and margins are smaller. A quarter of a screen of
/// 1280 points is 304 wide.
const SLIM: i32 = 377;

/// How the parts stand in the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Form {
    /// The ways beside the page.
    #[default]
    Wide,
    /// The ways below the page.
    Narrow,
    /// The same, and everything takes less room.
    Slim,
}

/// What a word asks of the window.
type Deed = fn(&Window, &str);

/// The clock on the screen: its window while there is one, and the card that rings.
pub struct Clock {
    /// What it remembers.
    pub session: Rc<Session>,
    app: gtk::Application,
    window: RefCell<Option<Rc<Window>>>,
    card: RefCell<Option<Rc<Card>>>,
    /// A sound that a person has just chosen.
    heard: Rc<RefCell<Option<Sound>>>,
}

impl std::fmt::Debug for Clock {
    fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        to.debug_struct("Clock")
            .field("card", &self.card)
            .finish_non_exhaustive()
    }
}

/// The window with its pages.
#[derive(Debug)]
pub struct Window {
    /// The window.
    pub window: gtk::ApplicationWindow,
    /// The ways, and the pages.
    pub frame: Frame,
    /// The page with the cities.
    pub world: Rc<World>,
    /// The page with the alarms.
    pub alarms: Rc<Alarms>,
    /// The page with the timers.
    pub timers: Rc<Timers>,
    /// The page with the stopwatch.
    pub watch: Rc<Stopwatch>,
    session: Rc<Session>,
    minute: Cell<i64>,
    /// The least width in which the ways stand beside the page.
    wide: Cell<i32>,
    form: Cell<Form>,
}

impl Clock {
    /// A clock without a window.
    #[must_use]
    pub fn new(app: &gtk::Application, setup: Setup) -> Rc<Self> {
        // A clock that was stopped while it rang could not take this away.
        setup.places.hide_ringing();
        let own = Rc::new(Self {
            session: Rc::new(Session::new(setup)),
            app: app.clone(),
            window: RefCell::default(),
            card: RefCell::default(),
            heard: Rc::default(),
        });
        own.take_orders();
        own
    }

    /// The lock screen can press the buttons of the card, as nobody reaches the card behind it.
    fn take_orders(self: &Rc<Self>) {
        for (name, is_later) in [("stop", false), ("later", true)] {
            let (action, own) = (gio::SimpleAction::new(name, None), Rc::downgrade(self));
            action.connect_activate(move |_, _| {
                let card = own.upgrade().and_then(|own| own.card());
                card.iter().for_each(|card| card.order(is_later));
            });
            self.app.add_action(&action);
        }
        let (quit, own) = (gio::SimpleAction::new("quit", None), Rc::downgrade(self));
        quit.connect_activate(move |_, _| {
            // A card that rings stays. The program ends with its last window.
            let window = own.upgrade().and_then(|own| own.window.borrow().clone());
            window.iter().for_each(|own| own.window.close());
        });
        self.app.add_action(&quit);
    }

    fn link(self: &Rc<Self>) -> Link {
        let own = Rc::downgrade(self);
        let after = move |rings: Vec<Ring>| {
            own.upgrade()
                .iter()
                .for_each(|own| own.after(rings.clone()))
        };
        let (heard, session) = (Rc::clone(&self.heard), Rc::downgrade(&self.session));
        let hear = move |name: &str| {
            let setup = session.upgrade().map(|session| session.setup.clone());
            heard.replace(setup.map(|setup| Sound::new(&setup.player, &setup.folder, name, 1)));
        };
        Link {
            session: Rc::clone(&self.session),
            after: Rc::new(after),
            hear: Rc::new(hear),
        }
    }

    /// Ring what is to ring now, and show everything again.
    pub fn look(self: &Rc<Self>) {
        self.after(self.session.look());
    }

    fn after(self: &Rc<Self>, rings: Vec<Ring>) {
        if !rings.is_empty() {
            self.ring(rings);
        }
        let window = self.window.borrow().clone();
        window.iter().for_each(|window| window.show());
    }

    fn ring(self: &Rc<Self>, rings: Vec<Ring>) {
        self.heard.take();
        let link = self.link();
        let new = calls(&link, rings);
        let open = self
            .card
            .borrow()
            .clone()
            .filter(|card| !card.calls().is_empty());
        if let Some(card) = open {
            card.add(new);
        } else {
            let card = Card::new(&self.app, link, new);
            card.window.present();
            self.card.replace(Some(card));
        }
    }

    /// The card that rings now.
    #[must_use]
    pub fn card(&self) -> Option<Rc<Card>> {
        self.card
            .borrow()
            .clone()
            .filter(|card| !card.calls().is_empty())
    }

    /// The window that is there, or a new one.
    pub fn window(self: &Rc<Self>) -> Rc<Window> {
        let there = self.window.borrow().clone();
        there.unwrap_or_else(|| {
            let window = Window::new(self);
            self.window.replace(Some(Rc::clone(&window)));
            let own = Rc::downgrade(self);
            window.window.connect_close_request(move |_| {
                own.upgrade().iter().for_each(|own| drop(own.window.take()));
                glib::Propagation::Proceed
            });
            window
        })
    }
}

impl Window {
    fn new(clock: &Rc<Clock>) -> Rc<Self> {
        let (link, session) = (clock.link(), Rc::clone(&clock.session));
        let window = gtk::ApplicationWindow::builder()
            .application(&clock.app)
            .title(session.say("Clock"))
            .default_width(770)
            .default_height(476)
            .css_classes(["beonux"])
            // Beonux draws the frame of each window, and closes it.
            .decorated(session.setup.has_buttons)
            .build();
        let frame = Frame::new(&session.language);
        window.set_child(Some(&frame.all));
        let own = Rc::new(Self {
            window,
            frame,
            world: World::new(link.clone()),
            alarms: Alarms::new(link.clone()),
            timers: Timers::new(link.clone()),
            watch: Stopwatch::new(link),
            session,
            minute: Cell::default(),
            wide: Cell::default(),
            form: Cell::default(),
        });
        let pages = [
            &own.world.all,
            &own.alarms.all,
            &own.watch.all,
            &own.timers.all,
        ];
        for (page, (name, ..)) in pages.into_iter().zip(WAYS) {
            own.frame.pages.add_named(page, Some(name));
        }
        own.act();
        own.measure();
        // With its digits, so that it tells how wide it is before it is seen.
        own.watch.show();
        own.turn(Form::Wide);
        own.go("world");
        own.window.connect_map(|window| {
            let window = window.downgrade();
            // GTK gives the keys to the first field, but only when the window is there.
            glib::idle_add_local_once(move || {
                let window = window.upgrade();
                window
                    .iter()
                    .for_each(|window| GtkWindowExt::set_focus(window, None::<&gtk::Widget>));
            });
        });
        tick(&Rc::downgrade(&own), &Rc::downgrade(clock));
        own
    }

    /// The deeds that the ways, the menu and the keys share.
    fn act(self: &Rc<Self>) {
        let word = glib::VariantTy::STRING;
        let deeds: [(&str, Deed); 2] = [("page", Self::go), ("new", Self::begin)];
        for (name, deed) in deeds {
            let action = gio::SimpleAction::new(name, Some(word));
            let own = Rc::downgrade(self);
            action.connect_activate(move |_, page| {
                let page = page.and_then(glib::Variant::str).unwrap_or_default();
                own.upgrade().iter().for_each(|own| deed(own, page));
            });
            self.window.add_action(&action);
        }
        about::link(&self.window, &self.session);
        let keys = gtk::EventControllerKey::new();
        let own = Rc::downgrade(self);
        keys.connect_key_pressed(move |_, key, _, state| {
            let is_done = own.upgrade().is_some_and(|own| own.press(key, state));
            if is_done {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.window.add_controller(keys);
    }

    /// The keys that no field and no button took.
    fn press(&self, key: Key, state: ModifierType) -> bool {
        if state.contains(ModifierType::CONTROL_MASK) {
            return self.command(key);
        }
        match (self.frame.page().as_str(), key) {
            (_, Key::F1) => {
                return WidgetExt::activate_action(&self.window, "win.guide", None).is_ok()
            }
            ("stopwatch", Key::space) => self.watch.toggle(),
            ("stopwatch", Key::l | Key::L) => self.watch.mark(),
            ("alarms", Key::Escape) => return self.alarms.leave(),
            (page, Key::Return | Key::KP_Enter) => return self.finish(page),
            (page, _) => return self.type_on(page, key),
        }
        true
    }

    /// The keys that work on every page.
    fn command(&self, key: Key) -> bool {
        let pages = [Key::_1, Key::_2, Key::_3, Key::_4];
        if let Some(at) = pages.iter().position(|page| *page == key) {
            self.go(WAYS[at].0);
            return true;
        }
        match key {
            Key::n => self.begin("alarms"),
            Key::t => self.begin("timers"),
            Key::w | Key::q => self.window.close(),
            _ => return false,
        }
        true
    }

    /// Return on a wheel does what the main button does.
    fn finish(&self, page: &str) -> bool {
        let maker = if page == "alarms" {
            &self.alarms.maker
        } else {
            &self.timers.maker
        };
        let is_turning = maker.is_turning();
        if is_turning {
            maker.finish();
        }
        is_turning
    }

    /// Whoever begins to type needs no click first: a letter goes to the field for a city, and a
    /// digit to the wheels. Neither takes the keys by itself: on a tablet a field would open the
    /// keyboard on the screen each time.
    fn type_on(&self, page: &str, key: Key) -> bool {
        let Some(sign) = key.to_unicode().filter(|sign| sign.is_alphanumeric()) else {
            return false;
        };
        match (page, sign.to_digit(10)) {
            ("world", _) => {
                let field = &self.world.field;
                field.grab_focus();
                field.set_text(&sign.to_string());
                field.set_position(-1);
            }
            ("alarms", Some(digit)) => self.alarms.enter(digit),
            ("timers", Some(digit)) => self.timers.maker.enter(1, digit),
            _ => return false,
        }
        true
    }

    /// Show this page. An unknown one changes nothing.
    pub fn go(&self, page: &str) {
        if WAYS.iter().any(|way| way.0 == page) {
            self.frame.go(page);
            self.show();
        }
    }

    /// Open a page at its wheels.
    pub fn begin(&self, page: &str) {
        self.go(page);
        if page == "alarms" {
            self.alarms.begin(None);
        } else {
            self.timers.maker.wheels[1].grab_focus();
        }
    }

    /// Hear when the window gets another width.
    fn measure(self: &Rc<Self>) {
        let own = Rc::downgrade(self);
        self.frame.ruler.connect_resize(move |_, width, _| {
            let own = own.clone();
            // Nothing may change its place while GTK gives out the places.
            glib::idle_add_local_once(move || {
                own.upgrade().iter().for_each(|own| own.fit(width));
            });
        });
    }

    /// Below what the pages need beside the ways, the ways go to the lower edge, near the thumb.
    fn fit(&self, width: i32) {
        if self.form.get() == Form::Wide {
            self.wide.set(self.frame.needs());
        }
        let form = if room(width) < SLIM {
            Form::Slim
        } else if width < self.wide.get() {
            Form::Narrow
        } else {
            Form::Wide
        };
        if self.form.replace(form) != form {
            self.turn(form);
        }
        self.frame.fold(width);
    }

    fn turn(&self, form: Form) {
        let (is_narrow, is_slim) = (form != Form::Wide, form == Form::Slim);
        self.frame.turn(is_narrow);
        self.world.turn(is_narrow);
        self.watch.turn(is_narrow, is_slim);
        for maker in [&self.alarms.maker, &self.timers.maker] {
            maker.turn(is_narrow, is_slim);
        }
        for (class, is_on) in [
            ("narrow", is_narrow),
            ("slim", is_slim),
            ("big", is_slim && has_large_letters()),
        ] {
            if is_on {
                self.window.add_css_class(class);
            } else {
                self.window.remove_css_class(class);
            }
        }
    }

    /// Show the page that is open, and what stands beside the ways.
    pub fn show(&self) {
        let now = self.session.now();
        // Whoever travels gets the time of the new place within a minute.
        if self.minute.replace(now.div_euclid(60_000)) != now.div_euclid(60_000) {
            self.session.arrive();
            // With its first hour the stopwatch needs more room.
            let width = self.frame.ruler.width();
            if width > 0 {
                self.fit(width);
            }
        }
        match self.frame.page().as_str() {
            "world" => self.world.show(),
            "alarms" => self.alarms.show(),
            "timers" => self.timers.show(),
            _ => self.watch.show(),
        }
        let mut timers = self.session.book().timers;
        sort(&mut timers);
        let first = timers
            .iter()
            .find(|timer| matches!(timer.state, State::Runs(_)));
        self.frame
            .tell(first.map(|timer| left(timer, now)).as_deref());
        self.frame.trouble.set_visible(self.session.has_failed());
    }
}

/// Look again when something that is shown changes by itself, for as long as the window is there.
fn tick(window: &Weak<Window>, clock: &Weak<Clock>) {
    let (Some(own), Some(all)) = (window.upgrade(), clock.upgrade()) else {
        return;
    };
    let is_watch = own.frame.page() == "stopwatch";
    let wait = all.session.quiet(is_watch);
    let (window, clock) = (window.clone(), clock.clone());
    // A change may come while it waits, so it never waits longer than a fifth of a second.
    glib::timeout_add_local_once(Duration::from_millis(wait.min(200)), move || {
        clock.upgrade().iter().for_each(Clock::look);
        tick(&window, &clock);
    });
}

#[cfg(test)]
mod tests {
    use beonux_look::style::uneven;

    use super::*;

    #[test]
    fn every_size_is_a_golden_step() {
        // 144 is the next step for space, and 47 and 76 are the next ones for text.
        let own = ["47", "76", "144"];
        let odd: Vec<_> = uneven(STYLE)
            .into_iter()
            .filter(|size| !own.contains(size))
            .collect();
        assert_eq!(odd, [""; 0]);
        assert!(STYLE.matches("px").count() > 50, "the sheet is read");
        // Each step is the one before times the golden ratio, to the nearest whole.
        let golden = (1.0 + 5.0_f64.sqrt()) / 2.0;
        for (small, large) in [(29.0, 47.0), (47.0, 76.0), (89.0, 144.0)] {
            assert_eq!((small * golden).round(), large);
        }
        // The window and the card are as wide as they are high, times the same.
        for (height, width) in [(476.0, 770.0), (294.0, 476.0), (390.0, 631.0)] {
            assert_eq!((height * golden).round(), width);
        }
    }
}
