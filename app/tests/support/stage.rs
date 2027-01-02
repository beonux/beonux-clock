// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! A clock to try things with. It has its own time, which only moves when a test says so.

use std::cell::Cell;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

use beonux_clock::book::Book;
use beonux_clock::system::Places;
use beonux_clock_app::card::Card;
use beonux_clock_app::parts::theme;
use beonux_clock_app::session::Setup;
use beonux_clock_app::window::{Clock, Window};
use beonux_look::colours::{DUSK, PORCELAIN};
use gtk::prelude::*;
use gtk::{gdk, gio, glib};

#[path = "reach.rs"]
pub mod reach;

/// Thursday, 31 December 2026, 08:12 in London.
pub const NOW: i64 = 1_798_704_720_000;
/// No step takes so long.
const LONGEST: Duration = Duration::from_secs(20);

thread_local! {
    /// One for all windows, as in the program.
    static APP: gtk::Application = {
        let app = gtk::Application::new(None::<&str>, gio::ApplicationFlags::NON_UNIQUE);
        app.register(gio::Cancellable::NONE).unwrap();
        app
    };
}

/// A person with a clock.
pub struct Stage {
    pub folder: PathBuf,
    pub now: Rc<Cell<i64>>,
    pub plans: Rc<Cell<u32>>,
    pub clock: Rc<Clock>,
}

/// The setup of a person whose things are in this folder.
pub fn setup(folder: &Path, locale: &str, now: &Rc<Cell<i64>>, plans: &Rc<Cell<u32>>) -> Setup {
    let (time, count) = (Rc::clone(now), Rc::clone(plans));
    let log = folder.join("played");
    // It writes down what it is to play, and takes as long as a very short sound.
    let script = format!("basename \"$0\" >> '{}'; sleep 0.1", log.display());
    Setup {
        places: Places {
            home: "/usr/share/zoneinfo/Europe/London".into(),
            zones: "/usr/share/zoneinfo".into(),
            book: folder.join("state/clock.txt"),
            listeners: folder.join("session"),
            ringing: folder.join("ringing.json"),
        },
        now: Rc::new(move || time.get()),
        locale: locale.to_owned(),
        player: vec!["/bin/sh".into(), "-c".into(), script],
        folder: folder.join("sounds"),
        plan: Rc::new(move |_| count.set(count.get() + 1)),
        has_buttons: false,
    }
}

impl Stage {
    pub fn new(name: &str) -> Self {
        Self::with(name, "en_GB.UTF-8", |_, _| {})
    }

    /// With what the clock remembers from before.
    pub fn with(name: &str, locale: &str, before: impl FnOnce(&mut Book, i64)) -> Self {
        let own = format!("beonux-clock-app-{}-{name}", std::process::id());
        let folder = std::env::temp_dir().join(own);
        let (now, plans) = (Rc::new(Cell::new(NOW)), Rc::new(Cell::new(0)));
        let setup = setup(&folder, locale, &now, &plans);
        let mut book = Book::default();
        book.wake(NOW, &setup.places.home_zone());
        before(&mut book, NOW);
        setup.places.keep(&book).unwrap();
        let clock = APP.with(|app| Clock::new(app, setup));
        Self {
            folder,
            now,
            plans,
            clock,
        }
    }

    /// The window at a page, with this width and height.
    pub fn open(&self, page: &str, size: (i32, i32)) -> Rc<Window> {
        let window = self.clock.window();
        window.window.set_default_size(size.0, size.1);
        window.go(page);
        window.window.present();
        until("the window is there", || window.window.width() > 0);
        for_a_while(Duration::from_millis(50));
        window
    }

    pub fn usual(&self, page: &str) -> Rc<Window> {
        self.open(page, (770, 476))
    }

    /// Let so many seconds pass.
    pub fn pass(&self, seconds: i64) {
        self.now.set(self.now.get() + seconds * 1000);
        self.clock.look();
    }

    pub fn book(&self) -> Book {
        self.clock.session.setup.places.book().unwrap()
    }

    pub fn card(&self) -> Rc<Card> {
        let card = self.clock.card().expect("something rings");
        until("the card", || card.window.width() > 0);
        card
    }

    /// What the lock screen is told, or nothing.
    pub fn told(&self) -> Option<String> {
        std::fs::read_to_string(self.folder.join("ringing.json")).ok()
    }

    /// Press a button of the card on the lock screen.
    pub fn order(&self, name: &str) {
        APP.with(|app| app.activate_action(name, None));
    }

    /// The sounds that were played, each one once.
    pub fn played(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.folder.join("played")).unwrap_or_default();
        let mut all: Vec<String> = text.lines().map(str::to_owned).collect();
        all.dedup();
        all
    }
}

impl Drop for Stage {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            reach::assert_that_each_control_is_reached(&self.clock.window().window);
        }
        if let Some(card) = self.clock.card() {
            card.window.close();
        }
        self.clock.window().window.close();
        while glib::MainContext::default().iteration(false) {}
        std::fs::remove_dir_all(&self.folder).unwrap();
    }
}

/// Let the window work until this holds.
pub fn until(what: &str, holds: impl Fn() -> bool) {
    let start = Instant::now();
    while !holds() {
        assert!(start.elapsed() < LONGEST, "never: {what}");
        glib::MainContext::default().iteration(false);
        std::thread::sleep(Duration::from_millis(1));
    }
}

pub fn for_a_while(time: Duration) {
    let start = Instant::now();
    until("a while passes", || start.elapsed() >= time);
}

/// Everything that can be seen in a widget, and itself.
pub fn seen(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Widget> {
    let mut all = vec![root.clone().upcast::<gtk::Widget>()];
    let mut child = root.first_child();
    while let Some(widget) = child {
        if widget.is_mapped() {
            all.extend(seen(&widget));
        }
        child = widget.next_sibling();
    }
    all
}

/// Every text that can be read there.
pub fn texts(root: &impl IsA<gtk::Widget>) -> Vec<String> {
    let labels = seen(root)
        .into_iter()
        .filter_map(|one| one.downcast::<gtk::Label>().ok());
    labels
        .map(|label| label.label().into())
        .filter(|text: &String| !text.is_empty())
        .collect()
}

/// Whether this can be read there.
pub fn says(root: &impl IsA<gtk::Widget>, text: &str) -> bool {
    texts(root).iter().any(|one| one == text)
}

/// The things of one kind that can be pressed and carry this text.
pub fn all<T: IsA<gtk::Widget>>(root: &impl IsA<gtk::Widget>, text: &str) -> Vec<T> {
    let all = seen(root)
        .into_iter()
        .filter_map(|one| one.downcast::<T>().ok());
    all.filter(|one| says(one, text)).collect()
}

/// Press the first button with this text.
pub fn press(root: &impl IsA<gtk::Widget>, text: &str) {
    let found = all::<gtk::Button>(root, text);
    let button = found
        .first()
        .unwrap_or_else(|| panic!("no button says {text}: {:?}", texts(root)));
    button.emit_clicked();
    for_a_while(Duration::from_millis(30));
}

/// Type into a field and press Enter.
pub fn enter(field: &gtk::Entry, text: &str) {
    field.set_text(text);
    field.emit_activate();
    for_a_while(Duration::from_millis(30));
}

/// Press a key in a window, and say whether somebody took it.
pub fn key(window: &impl IsA<gtk::Widget>, key: gdk::Key, state: gdk::ModifierType) -> bool {
    let all = window.observe_controllers();
    let mut keys = all
        .iter::<glib::Object>()
        .filter_map(|one| one.unwrap().downcast::<gtk::EventControllerKey>().ok());
    let taken = keys.any(|keys| {
        keys.emit_by_name::<bool>(
            "key-pressed",
            &[&glib::translate::IntoGlib::into_glib(key), &0_u32, &state],
        )
    });
    for_a_while(Duration::from_millis(30));
    taken
}

/// Whether the desktop asks for the dark theme. Everything on the screen follows.
pub fn darken(dark: bool) {
    let settings = gio::Settings::new("org.gnome.desktop.interface");
    let scheme = if dark { "prefer-dark" } else { "default" };
    settings.set_string("color-scheme", scheme).unwrap();
    for_a_while(Duration::from_millis(100));
}

/// Save what a window looks like in both themes, when somebody wants to see it.
pub fn shoot(window: &(impl IsA<gtk::Widget> + IsA<gtk::Native>), name: &str) {
    let Some(folder) = std::env::var_os("SHOTS") else {
        return;
    };
    for (dark, end) in [(true, "dark"), (false, "light")] {
        darken(dark);
        let wanted = if dark { DUSK } else { PORCELAIN };
        until("the colours", || theme(window).page == wanted.page);
        // The third time that it is drawn, the first one is done, with the new colours.
        let drawn = Rc::new(Cell::new(0));
        let count = Rc::clone(&drawn);
        window.add_tick_callback(move |window, _| {
            window.queue_draw();
            count.set(count.get() + 1);
            glib::ControlFlow::from(count.get() < 3)
        });
        until("it is drawn anew", || drawn.get() == 3);
        for_a_while(Duration::from_millis(400));
        draw(
            window,
            &Path::new(&folder).join(format!("{name}-{end}.png")),
        );
    }
}

fn draw(widget: &(impl IsA<gtk::Widget> + IsA<gtk::Native>), file: &Path) {
    let paintable = gtk::WidgetPaintable::new(Some(widget));
    let draw = || {
        let snapshot = gtk::Snapshot::new();
        // Every symbol is a drawing, so that it is sharp at each scale.
        snapshot.scale(4.0, 4.0);
        paintable.snapshot(&snapshot, widget.width().into(), widget.height().into());
        snapshot.to_node()
    };
    until("something is drawn", || draw().is_some());
    let renderer = widget.renderer().expect("it is shown");
    renderer
        .render_texture(draw().unwrap(), None)
        .save_to_png(file)
        .unwrap();
}
