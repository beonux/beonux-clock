// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The four pages, as a person uses them.

use std::time::Duration;

use beonux_clock::alarm::Days;
use beonux_clock::timer::State;
use beonux_clock_app::wheel::Wheel;
use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::stage::{all, enter, for_a_while, key, press, says, seen, texts, until, Stage, NOW};

pub fn adds_a_city() {
    let stage = Stage::new("city");
    let window = stage.usual("world");
    let (page, field) = (&window.world.all, &window.world.field);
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
    let asleep = "Alarms ring only while you are signed in and the computer is awake.";
    let stage = Stage::new("alarm");
    let window = stage.usual("alarms");
    let (page, maker) = (&window.alarms.all, &window.alarms.maker);
    assert!(says(page, "No alarm") && says(page, "Press + to set one.") && !says(page, "Change"));
    assert!(!says(page, asleep), "nothing can be missed yet");
    let none = ModifierType::empty();
    // Only digits: they open the wheels, and the second wheel follows the first.
    assert!(!key(&window.window, Key::a, none) && !maker.all.is_mapped());
    assert!(key(&window.window, Key::_7, none) && maker.wheels[1].is_focus());
    // Beside the wheels a digit begins at the first one again.
    assert!(key(&window.window, Key::_7, none) && maker.wheels[1].is_focus());
    assert_eq!(maker.time(), [7, 12]);
    assert!(key(&maker.wheels[1], Key::_0, none) && key(&maker.wheels[1], Key::_0, none));
    enter(&maker.name, "Get up");
    assert!(!maker.all.is_mapped(), "Return is done with it");
    assert!(says(page, asleep), "a person hears it with the first alarm");
    assert!(!key(&window.window, Key::Return, none));
    assert!(key(&window.window, Key::_9, none));
    assert!(key(&maker.wheels[1], Key::_3, none) && key(&maker.wheels[1], Key::_0, none));
    assert!(key(&window.window, Key::Return, none));
    let book = stage.book();
    let set: Vec<_> = book
        .alarms
        .iter()
        .map(|alarm| (alarm.minute, alarm.name.as_str()))
        .collect();
    assert_eq!(set, [(420, "Get up"), (570, "")]);
    let shown = texts(page);
    let at = |text: &str| {
        shown
            .iter()
            .rposition(|one| one == text)
            .expect("it is shown")
    };
    assert!(
        shown.iter().position(|one| one == "09:30") < Some(at("07:00")),
        "the next one is at the top"
    );
    assert!(
        at("07:00") < at("09:30"),
        "the earliest of the day comes first in the list"
    );
    for text in [
        "Rings in 1 hour 18 minutes",
        "Get up, once, tomorrow",
        "Once, today",
    ] {
        assert!(says(page, text), "{text}: {shown:?}");
    }
    assert_eq!(stage.plans.get(), 2, "each change is planned");
}

/// The round button that is said to do this.
fn ball(root: &impl IsA<gtk::Widget>, name: &str) -> gtk::Button {
    let all = seen(root)
        .into_iter()
        .filter_map(|one| one.downcast::<gtk::Button>().ok());
    let mut all = all.filter(|one| one.tooltip_text().is_some_and(|text| text == name));
    all.next()
        .unwrap_or_else(|| panic!("no round button says {name}"))
}

fn click(button: &gtk::Button) {
    button.emit_clicked();
    for_a_while(Duration::from_millis(30));
}

pub fn sets_with_the_wheels() {
    let stage = Stage::new("wheels");
    let window = stage.usual("alarms");
    let (page, maker) = (&window.alarms.all, &window.alarms.maker);
    click(&ball(page, "New alarm"));
    // They begin at the time that it is.
    assert_eq!(maker.time(), [8, 12]);
    assert!(!says(page, "Remove") && maker.chosen_days() == Days::ONCE);
    click(&ball(page, "Cancel"));
    assert!(!maker.all.is_mapped() && stage.book().alarms.is_empty());
    click(&ball(page, "New alarm"));
    assert!(key(&window.window, Key::Escape, ModifierType::empty()) && !maker.all.is_mapped());
    assert!(!key(&window.window, Key::Escape, ModifierType::empty()));
    assert!(key(&window.window, Key::n, ModifierType::CONTROL_MASK));
    maker.wheels[0].turn(-1);
    maker.wheels[1].turn(-13);
    assert_eq!(maker.time(), [7, 59], "each wheel turns alone");
    maker.name.set_text(" Get  up ");
    maker.days[0].set_active(true);
    click(&ball(page, "Done"));
    let alarm = stage.book().alarms[0].clone();
    assert_eq!(
        (alarm.minute, &*alarm.name, alarm.days.bits()),
        (479, "Get up", 1)
    );
    assert!(alarm.on && says(page, "Get up, Monday"));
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
    let (page, maker) = (&window.alarms.all, &window.alarms.maker);
    // The days that are on, and what the row says then.
    for (days, said) in [
        (0b010_0000, "Market, Saturday"),
        (0b010_0001, "Market, Mo Sa"),
        (0b001_1111, "Market, Monday to Friday"),
        (0b111_1111, "Market, every day"),
        (0b110_0000, "Market, Saturday and Sunday"),
    ] {
        let row = all::<gtk::Button>(page, "08:30");
        click(row.last().unwrap());
        assert_eq!(
            (maker.time(), maker.name.text().as_str()),
            (vec![8, 30], "Market")
        );
        let wanted = Days::from_bits(days);
        for (day, way) in maker.days.iter().enumerate() {
            way.set_active(wanted.has(day as u8));
        }
        click(&ball(page, "Done"));
        assert_eq!(stage.book().alarm(2).unwrap().days, wanted);
        assert!(says(page, said), "{said}: {:?}", texts(page));
    }
    switches(page)[1].set_active(false);
    assert!(says(page, "Market, Saturday and Sunday, off") && !stage.book().alarm(2).unwrap().on);
    switches(page)[0].set_active(false);
    assert!(says(page, "No alarm"));
    // Whoever changes the time of an alarm wants it to ring.
    press(page, "07:00");
    maker.wheels[1].turn(5);
    click(&ball(page, "Done"));
    let alarm = stage.book().alarms[0].clone();
    assert!(alarm.on && alarm.minute == 425 && says(page, "Rings in 22 hours 53 minutes"));
    press(page, "Change");
    assert_eq!(maker.time(), [7, 5]);
    press(page, "Remove");
    assert!(stage.book().alarm(1).is_none() && !maker.all.is_mapped() && says(page, "08:30"));
}

pub fn hears_a_sound() {
    let stage = Stage::with("sound", "en_GB.UTF-8", |book, _| {
        book.add_alarm(420, "Get up");
    });
    let window = stage.usual("alarms");
    let (page, maker) = (&window.alarms.all, &window.alarms.maker);
    press(page, "Change");
    let opener = all::<gtk::MenuButton>(page, "Bell")[0].clone();
    opener.popup();
    let list = opener.popover().unwrap();
    until("the list", || list.is_mapped());
    all::<gtk::ToggleButton>(&list, "Wood")[0].emit_clicked();
    assert_eq!(maker.sound(), "wood");
    until("it is heard", || stage.played() == ["wood.wav"]);
    until("the list goes", || !list.is_visible());
    click(&ball(page, "Done"));
    assert_eq!(stage.book().alarms[0].sound, "wood");
    press(page, "Change");
    for_a_while(Duration::from_millis(300));
    let log = std::fs::read_to_string(stage.folder.join("played")).unwrap();
    assert_eq!(log, "wood.wav\n", "once is enough");
}

/// The one controller of this kind that a wheel has.
fn hand<T: IsA<gtk::EventController> + IsA<gtk::glib::Object>>(wheel: &Wheel) -> T {
    let all = wheel.observe_controllers();
    let mut all = all
        .iter::<gtk::glib::Object>()
        .filter_map(|one| one.unwrap().downcast::<T>().ok());
    all.next().expect("the wheel listens")
}

/// No line of the last number stays: each drawing of a wheel is another one all over it, so the
/// screen takes all of it anew.
pub fn draws_all_of_a_wheel() {
    let stage = Stage::new("sheet");
    let window = stage.usual("timers");
    let wheel = &window.timers.maker.wheels[1];
    let sheet = || {
        let snapshot = gtk::Snapshot::new();
        let (width, height) = (wheel.width().into(), wheel.height().into());
        gtk::WidgetPaintable::new(Some(wheel)).snapshot(&snapshot, width, height);
        let drawn = snapshot.to_node()?.serialize();
        let drawn = String::from_utf8_lossy(&drawn).into_owned();
        let sheet = drawn.split("color {").nth(1)?.split('}').next()?.to_owned();
        Some(sheet)
    };
    until("the wheel is drawn", || sheet().is_some());
    let first = sheet().unwrap();
    let bounds = format!("bounds: 0 0 {} {};", wheel.width(), wheel.height());
    assert!(first.contains(&bounds), "{first}");
    wheel.queue_draw();
    until("another sheet", || {
        sheet().is_some_and(|sheet| sheet != first)
    });
}

pub fn turns_a_wheel() {
    let stage = Stage::new("wheel");
    let window = stage.usual("timers");
    let wheel = &window.timers.maker.wheels[1];
    let none = ModifierType::empty();
    let drag = |from: f64, down: f64| {
        let hand = hand::<gtk::GestureDrag>(wheel);
        hand.emit_by_name::<()>("drag-begin", &[&20.0, &from]);
        hand.emit_by_name::<()>("drag-update", &[&0.0, &down]);
        hand.emit_by_name::<()>("drag-end", &[&0.0, &down]);
        for_a_while(Duration::from_millis(400));
        wheel.value()
    };
    assert_eq!(wheel.value(), 5);
    // Two numbers and a half up, and then as far back.
    assert_eq!((drag(72.0, -80.0), drag(72.0, 80.0)), (7, 5));
    let scroll = hand::<gtk::EventControllerScroll>(wheel);
    assert!(scroll.emit_by_name::<bool>("scroll", &[&0.0, &3.0]));
    assert_eq!(wheel.value(), 8);
    assert!(key(wheel, Key::Up, none) && key(wheel, Key::Up, none) && key(wheel, Key::Down, none));
    assert_eq!(wheel.value(), 9);
    // Digits belong together as long as there is such a number.
    for (digit, value) in [(Key::_4, 4), (Key::_5, 45), (Key::_7, 7)] {
        assert!(key(wheel, digit, none));
        assert_eq!(wheel.value(), value);
    }
    assert!(!key(wheel, Key::a, none) && !key(wheel, Key::_1, ModifierType::CONTROL_MASK));
    // Without movement on this computer the number is there at once.
    let settings = wheel.settings();
    settings.set_gtk_enable_animations(false);
    wheel.turn(1);
    assert_eq!(wheel.value(), 8);
    settings.set_gtk_enable_animations(true);
    wheel.turn(0);
    // A press on the chosen number changes nothing, and one on the next number chooses that.
    assert_eq!((drag(72.0, 0.0), drag(105.0, 0.0)), (8, 9));
    // Whoever comes back to a wheel begins a new number.
    assert!(key(wheel, Key::_1, none));
    hand::<gtk::EventControllerFocus>(wheel).emit_by_name::<()>("enter", &[]);
    assert!(key(wheel, Key::_2, none) && wheel.value() == 2);
}

pub fn starts_a_timer() {
    let stage = Stage::new("timer");
    let window = stage.usual("timers");
    let (page, maker) = (&window.timers.all, &window.timers.maker);
    let none = ModifierType::empty();
    let asleep = "If the computer is asleep at the end, a timer rings when it wakes.";
    assert!(says(page, "To begin with") && !maker.deck.left.is_sensitive());
    assert!(!says(page, asleep));
    click(&ball(page, "Start"));
    assert!(says(page, asleep), "it stands below the timer that runs");
    assert!(!key(&window.window, Key::a, none));
    assert!(key(&window.window, Key::_1, none) && key(&maker.wheels[1], Key::_0, none));
    assert!(maker.wheels[2].is_focus() && maker.time() == [0, 10, 0]);
    enter(&maker.name, "Tea");
    let set: Vec<_> = stage
        .book()
        .timers
        .into_iter()
        .map(|timer| (timer.length, timer.name))
        .collect();
    assert_eq!(set, [(300_000, String::new()), (600_000, "Tea".into())]);
    assert!(says(page, "05:00") && says(page, "10:00") && says(page, "Tea, 10 min"));
    assert!(says(page, "Recent") && says(page, "Tea, 10 min"));
    stage.pass(1);
    assert!(says(page, "04:59"));
    // Beside the ways stands the one that ends first, but not above the same digits.
    assert!(!says(&window.frame.ways[0][3], "04:59"));
    window.go("world");
    assert!(says(&window.frame.ways[0][3], "04:59"));
}

pub fn starts_with_the_wheels() {
    let stage = Stage::new("start");
    let window = stage.usual("timers");
    let (page, maker) = (&window.timers.all, &window.timers.maker);
    assert!(key(&window.window, Key::t, ModifierType::CONTROL_MASK));
    maker.wheels[1].set(0);
    assert!(!maker.deck.right.is_sensitive(), "nothing would run");
    maker.wheels[2].grab_focus();
    assert!(key(&window.window, Key::KP_Enter, ModifierType::empty()));
    assert!(stage.book().timers.is_empty());
    maker.wheels[2].set(90);
    maker.name.set_text("Egg");
    maker.choose("pulse");
    assert!(maker.deck.right.is_sensitive());
    click(&maker.deck.right);
    let timer = stage.book().timers[0].clone();
    assert_eq!(
        (timer.length, &*timer.name, &*timer.sound),
        (30_000, "Egg", "pulse")
    );
    assert_eq!(maker.time(), [0, 5, 0], "ready for the next one");
    maker.wheels[0].turn(1);
    click(&maker.deck.left);
    assert_eq!(maker.time(), [0, 5, 0]);
    // The same one again, with one press.
    click(&ball(page, "Start Egg, 30 sec"));
    assert_eq!(stage.book().timers[1].sound, "pulse");
    let rows = all::<gtk::Button>(page, "Egg, 30 sec");
    click(rows.last().unwrap());
    press(page, "Remove");
    assert!(stage.book().recent.is_empty() && says(page, "To begin with"));
}

pub fn changes_a_timer() {
    let stage = Stage::with("pause", "en_GB.UTF-8", |book, now| {
        book.add_timer(300, "Tea", now);
    });
    let window = stage.usual("timers");
    let page = &window.timers.all;
    assert!(!says(page, "End"));
    press(page, "Tea, 5 min");
    assert!(says(page, "+1 min") && says(page, "End"));
    press(page, "Tea, 5 min");
    assert!(!says(page, "End"), "a second press closes it");
    click(&ball(page, "Pause"));
    assert_eq!(stage.book().timers[0].state, State::Paused(300_000));
    stage.pass(60);
    assert!(says(page, "05:00"), "it stands");
    press(page, "+1 min");
    click(&ball(page, "Go on"));
    assert_eq!(stage.book().timers[0].state, State::Runs(NOW + 420_000));
    assert!(says(page, "06:00"));
    press(page, "Tea, 6 min");
    press(page, "End");
    assert!(stage.book().timers.is_empty() && !says(page, "End"));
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
        (Key::_4, "timers"),
        (Key::_3, "stopwatch"),
        (Key::_2, "alarms"),
        (Key::_1, "world"),
    ] {
        assert!(key(&window.window, digit, control));
        assert_eq!(window.frame.page(), page);
    }
    assert!(key(&window.window, Key::n, control));
    assert!(window.alarms.maker.wheels[0].is_focus());
    assert!(key(&window.window, Key::t, control));
    assert!(window.frame.page() == "timers" && window.timers.maker.wheels[1].is_focus());
    // Whoever types is in the field already.
    window.go("world");
    assert!(key(&window.window, Key::t, ModifierType::empty()));
    assert_eq!(window.world.field.text(), "t");
    window.go("timers");
    // Nothing happens to keys that mean nothing here.
    assert!(!key(&window.window, Key::x, control));
    assert!(!key(&window.window, Key::space, ModifierType::empty()));
    WidgetExt::activate_action(&window.window, "win.page", Some(&"stopwatch".to_variant()))
        .unwrap();
    assert_eq!(window.frame.page(), "stopwatch");
    window.go("nowhere");
    assert_eq!(window.frame.page(), "stopwatch");
    assert!(format!("{window:?}").contains("Link"));
    assert!(key(&window.window, Key::w, control));
    until("it is closed", || !window.window.is_visible());
    // Whoever asks again gets a new one.
    assert_eq!(stage.usual("world").frame.page(), "world");
}
