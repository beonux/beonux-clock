// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The four pages, as a person uses them.

use std::time::Duration;

use beonux_clock::alarm::Days;
use beonux_clock::timer::State;
use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::stage::{all, enter, for_a_while, key, press, says, seen, texts, until, Stage, NOW};

pub fn adds_a_city() {
    let stage = Stage::new("city");
    let window = stage.usual("world");
    let (page, field) = (&window.world.all, &window.world.head.field);
    assert!(says(page, "London") && says(page, "Here") && says(page, "08:12"));
    assert!(says(page, "Type the name of a city to see its time here."));
    field.grab_focus();
    field.set_text("Tok");
    until("Tokyo is offered", || {
        !all::<gtk::Button>(field, "Tokyo").is_empty()
    });
    press(field, "Tokyo");
    assert_eq!(field.text(), "");
    enter(field, "new york");
    assert_eq!(stage.book().cities, ["Asia/Tokyo", "America/New_York"]);
    let shown = texts(page);
    for text in [
        "17:12",
        "Today, 9 hours ahead",
        "03:12",
        "Today, 5 hours behind",
        "Sun 08:06 to 16:00",
    ] {
        assert!(shown.iter().any(|one| one == text), "{text}: {shown:?}");
    }
    // Nobody knows such a city, so the words stay and the field says so.
    enter(field, "Atlantis");
    assert!(field.has_css_class("wrong") && field.text() == "Atlantis");
    field.set_text("Atl");
    assert!(!field.has_css_class("wrong"));
    // A minute later every row says so.
    stage.pass(60);
    assert!(says(page, "17:13") && says(page, "08:13"));
}

pub fn removes_a_city() {
    let stage = Stage::with("remove", "fr_FR.UTF-8", |book, _| {
        book.add_city("Asia/Tokyo");
        book.add_city("Africa/Cairo");
    });
    let window = stage.usual("world");
    let page = &window.world.all;
    assert!(says(page, "Londres") && says(page, "Aujourd’hui, 9 heures d’avance"));
    press(page, "Le Caire");
    press(page, "Supprimer");
    assert_eq!(stage.book().cities, ["Asia/Tokyo"]);
    assert!(!says(page, "Le Caire"));
    // A second press on a city hides it again.
    press(page, "Tokyo");
    press(page, "Tokyo");
    assert!(!says(page, "Supprimer"));
}

pub fn has_no_city() {
    let stage = Stage::new("nowhere");
    let mut setup = stage.clock.session.setup.clone();
    setup.places.home = "/usr/share/zoneinfo/Etc/UTC".into();
    assert!(format!("{setup:?}").contains("Etc/UTC"));
    let app = stage.clock.window().window.application().unwrap();
    let clock = beonux_clock_app::window::Clock::new(&app, setup);
    let window = clock.window();
    window.window.present();
    until("the window", || window.window.width() > 0);
    assert!(says(&window.world.all, "This computer") && says(&window.world.all, "08:12"));
    assert!(format!("{clock:?}").contains("card"));
    window.window.close();
}

pub fn adds_an_alarm() {
    let stage = Stage::new("alarm");
    let window = stage.usual("alarms");
    let (page, field) = (&window.alarms.all, &window.alarms.head.field);
    assert!(says(page, "Type a time and press Enter."));
    enter(field, "7:00 Get up");
    enter(field, "9:30");
    enter(field, "soon");
    assert!(field.has_css_class("wrong"));
    let book = stage.book();
    let set: Vec<_> = book
        .alarms
        .iter()
        .map(|alarm| (alarm.minute, alarm.name.as_str()))
        .collect();
    assert_eq!(set, [(420, "Get up"), (570, "")]);
    assert!(says(page, "The next one rings in 1 hour 18 minutes."));
    let shown = texts(page);
    let at = |text: &str| {
        shown
            .iter()
            .position(|one| one == text)
            .expect("it is shown")
    };
    assert!(at("07:00") < at("09:30"), "the earliest comes first");
    assert!(says(page, "Once, tomorrow") && says(page, "Once, today"));
    assert_eq!(stage.plans.get(), 2, "each change is planned");
}

fn switches(root: &gtk::Box) -> Vec<gtk::Switch> {
    seen(root)
        .into_iter()
        .filter_map(|one| one.downcast().ok())
        .collect()
}

pub fn changes_an_alarm() {
    let stage = Stage::with("changes", "en_GB.UTF-8", |book, _| {
        book.add_alarm(420, "Get up");
        book.add_alarm(510, "Market");
    });
    let window = stage.usual("alarms");
    let page = &window.alarms.all;
    press(page, "Market");
    let day = |name| all::<gtk::ToggleButton>(page, name)[0].clone();
    day("Sa").set_active(true);
    assert!(says(page, "Saturday"));
    assert_eq!(stage.book().alarm(2).unwrap().days, Days::ONCE.toggled(5));
    day("Mo").set_active(true);
    assert!(says(page, "Mo Sa"));
    for name in ["Tu", "We", "Th", "Fr"] {
        day(name).set_active(true);
    }
    day("Sa").set_active(false);
    assert!(says(page, "Monday to Friday"));
    day("Sa").set_active(true);
    day("Su").set_active(true);
    assert!(says(page, "Every day"));
    for name in ["Mo", "Tu", "We", "Th", "Fr"] {
        day(name).set_active(false);
    }
    assert!(says(page, "Saturday and Sunday"));
    switches(page)[1].set_active(false);
    assert!(says(page, "Saturday and Sunday, off") && !stage.book().alarm(2).unwrap().on);
    switches(page)[0].set_active(false);
    assert!(says(page, "No alarm is on."));
    switches(page)[1].set_active(true);
    assert!(stage.book().alarm(2).unwrap().on);
    // Another alarm opens in its place, and Remove belongs to that one.
    press(page, "Get up");
    assert_eq!(all::<gtk::Button>(page, "Remove").len(), 1);
    press(page, "Remove");
    assert!(stage.book().alarm(1).is_none() && says(page, "Market"));
    press(page, "Market");
    press(page, "Market");
    assert!(all::<gtk::Button>(page, "Remove").is_empty());
}

pub fn hears_a_sound() {
    let stage = Stage::with("sound", "en_GB.UTF-8", |book, _| {
        book.add_alarm(420, "Get up");
    });
    let window = stage.usual("alarms");
    let page = &window.alarms.all;
    press(page, "Get up");
    let opener = all::<gtk::MenuButton>(page, "Sound")[0].clone();
    opener.popup();
    let list = opener.popover().unwrap();
    until("the list", || list.is_mapped());
    let choices = all::<gtk::CheckButton>(&list, "Wood");
    choices[0].set_active(true);
    assert_eq!(stage.book().alarms[0].sound, "wood");
    until("it is heard", || stage.played() == ["wood.wav"]);
    for_a_while(Duration::from_millis(300));
    let log = std::fs::read_to_string(stage.folder.join("played")).unwrap();
    assert_eq!(log, "wood.wav\n", "once is enough");
    list.popdown();
}

pub fn starts_a_timer() {
    let stage = Stage::new("timer");
    let window = stage.usual("timers");
    let (page, field) = (&window.timers.all, &window.timers.head.field);
    press(page, "5 min");
    enter(field, "10 min Tea");
    enter(field, "now");
    assert!(field.has_css_class("wrong"));
    let set: Vec<_> = stage
        .book()
        .timers
        .into_iter()
        .map(|timer| (timer.length, timer.name))
        .collect();
    assert_eq!(set, [(300_000, String::new()), (600_000, "Tea".into())]);
    assert!(says(page, "05:00") && says(page, "10:00") && says(page, "Tea"));
    stage.pass(1);
    assert!(says(page, "04:59"));
    // Beside the ways stands the one that ends first, but not above the same digits.
    assert!(!says(&window.frame.ways[0][2], "04:59"));
    window.go("world");
    assert!(says(&window.frame.ways[0][2], "04:59"));
}

pub fn changes_a_timer() {
    let stage = Stage::with("pause", "en_GB.UTF-8", |book, now| {
        book.add_timer(300, "Tea", now);
    });
    let window = stage.usual("timers");
    let page = &window.timers.all;
    press(page, "Pause");
    assert_eq!(stage.book().timers[0].state, State::Paused(300_000));
    stage.pass(60);
    assert!(says(page, "05:00"), "it stands");
    press(page, "Go on");
    press(page, "+1 min");
    assert_eq!(stage.book().timers[0].state, State::Runs(NOW + 420_000));
    assert!(says(page, "06:00"));
    press(page, "End");
    assert!(stage.book().timers.is_empty() && !says(page, "Tea"));
}

pub fn takes_laps() {
    let stage = Stage::new("laps");
    let window = stage.usual("stopwatch");
    let page = &window.watch.all;
    let none = ModifierType::empty();
    assert!(says(page, "00:00.00") && !all::<gtk::Button>(page, "Lap")[0].is_sensitive());
    assert!(key(&window.window, Key::space, none));
    for seconds in [47, 58, 41, 50] {
        stage.pass(seconds);
        assert!(key(&window.window, Key::l, none));
    }
    stage.pass(12);
    let shown = texts(page);
    for text in [
        "03:28.00", "Lap 5", "00:12.00", "Fastest", "Slowest", "00:41.00", "02:26.00",
    ] {
        assert!(shown.iter().any(|one| one == text), "{text}: {shown:?}");
    }
    let at = |text: &str| {
        shown
            .iter()
            .position(|one| one == text)
            .expect("it is shown")
    };
    assert!(at("Lap 5") < at("Lap 4") && at("Fastest") < at("Slowest"));
    press(page, "Stop");
    stage.pass(5);
    assert!(says(page, "03:28.00"), "it stands");
    press(page, "Go on");
    stage.pass(3600);
    assert!(says(page, "1:03:28.00"));
    press(page, "Stop");
    press(page, "Reset");
    assert!(says(page, "00:00.00") && !says(page, "Lap 1"));
}

pub fn keys() {
    let stage = Stage::new("keys");
    let window = stage.usual("world");
    let control = ModifierType::CONTROL_MASK;
    for (digit, page) in [
        (Key::_4, "stopwatch"),
        (Key::_3, "timers"),
        (Key::_2, "alarms"),
        (Key::_1, "world"),
    ] {
        assert!(key(&window.window, digit, control));
        assert_eq!(window.frame.page(), page);
    }
    assert!(key(&window.window, Key::n, control));
    assert!(
        window.alarms.head.field.has_focus() || window.alarms.head.field.focus_child().is_some()
    );
    assert!(key(&window.window, Key::t, control));
    assert_eq!(window.frame.page(), "timers");
    // Whoever types is in the field already.
    window.go("alarms");
    assert!(key(&window.window, Key::_7, ModifierType::empty()));
    assert_eq!(window.alarms.head.field.text(), "7");
    window.go("timers");
    // Nothing happens to keys that mean nothing here.
    assert!(!key(&window.window, Key::x, control));
    assert!(!key(&window.window, Key::space, ModifierType::empty()));
    WidgetExt::activate_action(&window.window, "win.page", Some(&"stopwatch".to_variant()))
        .unwrap();
    assert_eq!(window.frame.page(), "stopwatch");
    window.go("nowhere");
    assert_eq!(window.frame.page(), "stopwatch");
    assert!(key(&window.window, Key::w, control));
    until("it is closed", || !window.window.is_visible());
    // Whoever asks again gets a new one.
    assert_eq!(stage.usual("world").frame.page(), "world");
}
