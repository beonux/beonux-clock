// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a person sees, and reaches with a finger.

use beonux_clock::book::Book;
use gtk::prelude::*;

use beonux_clock_app::parts::theme;
use beonux_look::colours::{DUSK, PORCELAIN};

use super::stage::{darken, press, seen, shoot, texts, until, Stage};

/// The things that the drawings show.
fn drawn(book: &mut Book, now: i64) {
    for zone in ["America/New_York", "Asia/Tokyo", "Australia/Sydney"] {
        book.add_city(zone);
    }
    let alarms = [
        (420, "Get up", 0b1_1111),
        (510, "Market", 0b10_0000),
        (1125, "Bread out of the oven", 0),
    ];
    for (minute, name, days) in alarms {
        let id = book.add_alarm(minute, name).unwrap();
        let alarm = book.alarm(id).unwrap();
        alarm.days = beonux_clock::alarm::Days::from_bits(days);
        alarm.on = days != 0;
    }
    book.add_timer(300, "Tea", now - 162_000);
    book.add_timer(900, "Bread", now - 139_000);
    book.watch.toggle(now - 207_460);
    for ago in [160_010, 112_100, 53_380, 12_300] {
        book.watch.mark(now - ago);
    }
}

const PAGES: [&str; 4] = ["world", "alarms", "stopwatch", "timers"];

pub fn tour() {
    let locale = std::env::var("LOCALE").unwrap_or_else(|_| "en_GB.UTF-8".into());
    let stage = Stage::with("tour", &locale, drawn);
    let window = stage.usual("world");
    for page in PAGES {
        window.go(page);
        assert!(texts(&window.frame.pages).len() > 5);
        assert_eq!(
            (window.window.width(), window.window.height()),
            (770, 476),
            "{page}"
        );
        shoot(&window.window, page);
    }
    window.go("world");
    press(&window.world.all, "Tokyo");
    shoot(&window.window, "world-open");
    window.world.field.set_text("s");
    let offers = || {
        let all = seen(&window.world.field).into_iter();
        let mut all = all.filter_map(|one| one.downcast::<gtk::Popover>().ok());
        all.next()
    };
    until("cities are offered", || offers().is_some());
    shoot(&offers().unwrap(), "offers");
    window.world.field.set_text("");
    window.go("alarms");
    press(&window.alarms.all, "Get up, Monday to Friday");
    shoot(&window.window, "alarms-change");
    // At noon on Friday the alarm of the morning is over, and the timers are too.
    stage.pass(22 * 3600 + 48 * 60);
    let card = stage.card();
    for name in ["Get up", "Tea"] {
        until("the card", || {
            texts(&card.window).iter().any(|text| text == name) || {
                press(&card.window, "Stop");
                false
            }
        });
        shoot(&card.window, &format!("card-{}", &name[..3]));
    }
}

/// What goes beyond the edge of the window: from where to where, and what it is.
fn cut_off(window: &gtk::ApplicationWindow) -> Vec<String> {
    let width = window.width() as f32;
    let cut = seen(window).into_iter().filter_map(|widget| {
        let place = widget.compute_bounds(window).unwrap();
        let (from, to) = (place.x(), place.x() + place.width());
        let words = || (widget.css_name(), widget.css_classes(), texts(&widget));
        (from < -1.0 || to > width + 1.0).then(|| format!("{from} {to} {:?}", words()))
    });
    cut.collect()
}

/// Nothing goes beyond the edge of the window.
fn assert_that_all_fits(window: &gtk::ApplicationWindow, page: &str) {
    // A busy computer needs a moment for the places.
    for _ in 0..20 {
        if cut_off(window).is_empty() {
            break;
        }
        super::stage::for_a_while(std::time::Duration::from_millis(50));
    }
    let cut = cut_off(window);
    assert!(
        cut.is_empty(),
        "{page}: {:?}",
        cut.iter().rev().take(8).collect::<Vec<_>>()
    );
    let labels = seen(window)
        .into_iter()
        .filter_map(|one| one.downcast::<gtk::Label>().ok());
    for label in labels {
        assert!(
            !label.layout().is_ellipsized(),
            "{page} cuts {}",
            label.label()
        );
    }
}

/// The words beside the wheels end before the band that lies behind them does.
fn assert_that_the_band_holds_its_words(window: &gtk::ApplicationWindow, page: &str) {
    let end = |widget: &gtk::Widget| {
        let place = widget.compute_bounds(window).unwrap();
        place.x() + place.width()
    };
    let is_of = |one: &gtk::Widget, class: &str| one.has_css_class(class);
    for wheels in seen(window).iter().filter(|one| is_of(one, "wheels")) {
        let words = seen(wheels);
        let words = words.iter().filter(|one| is_of(one, "heading"));
        let last = words.map(end).fold(0.0, f32::max);
        assert!(last + 5.0 <= end(wheels), "{page}: {last}, {}", end(wheels));
    }
}

/// Every page of a window that is as wide as this, with its wheels and what a press opens.
fn look_at_all(window: &beonux_clock_app::window::Window, at: &str) {
    let look = |name: &str| {
        super::stage::for_a_while(std::time::Duration::from_millis(100));
        assert_that_all_fits(&window.window, &format!("{name} {at}"));
        assert_that_the_band_holds_its_words(&window.window, &format!("{name} {at}"));
        shoot(&window.window, &format!("narrow-{at}-{name}"));
    };
    for page in PAGES {
        window.go(page);
        look(page);
    }
    press(&window.timers.all, "Tea, 5 min");
    look("open");
    press(&window.timers.all, "Tea, 5 min");
    window.begin("alarms");
    look("wheels");
    window.alarms.leave();
    // A watch that stands still has other words in its buttons.
    window.go("stopwatch");
    window.watch.toggle();
    look("still");
    window.watch.toggle();
}

/// A phone, a quarter and a half of a small screen, and a wide window. A quarter and a half once
/// had no room for the buttons that start something.
pub fn narrow() {
    for locale in ["en_GB.UTF-8", "fr_FR.UTF-8"] {
        let stage = Stage::with("narrow", locale, drawn);
        let window = stage.open("world", (390, 631));
        until("it is narrow", || window.window.has_css_class("narrow"));
        assert!(window.frame.ways[1][0].is_mapped() && !window.frame.ways[0][0].is_mapped());
        for width in [390, 302, 612, 900] {
            window.window.set_default_size(width, 631);
            until("it has its width", || window.window.width() == width);
            look_at_all(&window, &format!("{}-{width}", &locale[..2]));
            assert_eq!(window.window.width(), width, "{locale}");
        }
        assert!(window.frame.ways[0][0].is_mapped(), "it is wide");
    }
}

/// A person without a running timer finds the wheels first, and the recent timers below them.
pub fn recent() {
    let stage = Stage::with("recent", "en_GB.UTF-8", |book, now| {
        for (seconds, name) in [(120, ""), (900, "Bread"), (300, "Tea")] {
            let id = book.add_timer(seconds, name, now).unwrap();
            book.remove(id);
        }
    });
    let window = stage.open("timers", (390, 844));
    until("it is narrow", || window.window.has_css_class("narrow"));
    let shown = texts(&window.timers.all);
    let at = |text: &str| shown.iter().position(|one| one == text).expect(text);
    assert!(at("hours") < at("Recent") && at("Recent") < at("Tea, 5 min"));
    assert!(at("Tea, 5 min") < at("Bread, 15 min") && at("Bread, 15 min") < at("2 min"));
    super::stage::for_a_while(std::time::Duration::from_millis(100));
    assert_that_all_fits(&window.window, "recent");
    shoot(&window.window, "narrow-recent");
    // What a press on a line offers has room there too.
    press(&window.timers.all, "Tea, 5 min");
    super::stage::for_a_while(std::time::Duration::from_millis(100));
    assert_that_all_fits(&window.window, "remove");
    shoot(&window.window, "narrow-remove");
}

/// Run this with the largest letters that System Settings offers.
fn with_large_letters(attempt: impl FnOnce()) {
    let settings = gtk::Settings::default().unwrap();
    let usual = settings.gtk_xft_dpi();
    settings.set_gtk_xft_dpi(usual * 3 / 2);
    attempt();
    settings.set_gtk_xft_dpi(usual);
}

pub fn large() {
    with_large_letters(|| {
        narrow();
        recent();
    });
}

/// A long word in a large round button does not touch its ends.
pub fn words_in_round_buttons() {
    with_large_letters(|| {
        let stage = Stage::with("words", "fr_FR.UTF-8", |_, _| ());
        let window = stage.open("stopwatch", (770, 631));
        let is_round = |one: &gtk::Widget| one.is::<gtk::Button>() && one.has_css_class("large");
        let all: Vec<_> = seen(&window.watch.all)
            .into_iter()
            .filter(is_round)
            .collect();
        assert_eq!(all.len(), 2);
        for button in all
            .iter()
            .filter_map(|one| one.downcast_ref::<gtk::Button>())
        {
            let word = button.label().unwrap();
            let long = button.create_pango_layout(Some(&word)).pixel_size().0;
            // All of the button, with the room around its word.
            let width = || button.compute_bounds(button).unwrap().width() as i32;
            until(&word, || width() - long >= 2 * 8);
            assert!(width() >= button.height(), "{word}");
        }
    });
}

/// Everything that takes a press.
fn pressed(root: &impl IsA<gtk::Widget>) -> Vec<gtk::Widget> {
    let is_pressed = |widget: &gtk::Widget| {
        widget.is::<gtk::Button>()
            || widget.is::<gtk::Switch>()
            || widget.is::<gtk::Entry>()
            || widget.is::<beonux_clock_app::wheel::Wheel>()
    };
    seen(root).into_iter().filter(is_pressed).collect()
}

/// It is 44 wide and high, each one.
fn assert_for_a_finger(root: &impl IsA<gtk::Widget>, place: &str) -> usize {
    until("everything has its place", || {
        pressed(root).iter().all(|widget| widget.width() > 0)
    });
    let all = pressed(root);
    for widget in &all {
        let size = widget.compute_bounds(widget).unwrap();
        let is_enough = size.width() >= 44.0 && size.height() >= 44.0;
        assert!(is_enough, "{place}: {:?} {size:?}", texts(widget));
    }
    all.len()
}

pub fn finger() {
    let stage = Stage::with("finger", "en_GB.UTF-8", drawn);
    for size in [(770, 476), (390, 631)] {
        let window = stage.open("world", size);
        until("its width", || {
            window.window.has_css_class("narrow") == (size.0 == 390)
        });
        let mut count = 0;
        for page in PAGES {
            window.go(page);
            if page == "alarms" {
                super::stage::for_a_while(std::time::Duration::from_millis(50));
                count += assert_for_a_finger(&window.window, page);
                press(&window.alarms.all, "Get up, Monday to Friday");
            }
            super::stage::for_a_while(std::time::Duration::from_millis(50));
            count += assert_for_a_finger(&window.window, page);
        }
        assert!(window.alarms.leave());
        assert!(count > 45, "{count}");
    }
    let window = stage.usual("alarms");
    press(&window.alarms.all, "Get up, Monday to Friday");
    let openers = super::stage::all::<gtk::MenuButton>(&window.alarms.all, "Bell");
    openers[0].popup();
    let list = openers[0].popover().unwrap();
    until("the list", || list.is_mapped() && list.width() > 0);
    assert_eq!(assert_for_a_finger(&list, "sounds"), 4);
    shoot(&list, "sounds");
    list.popdown();
    stage.pass(22 * 3600 + 48 * 60);
    assert_eq!(assert_for_a_finger(&stage.card().window, "card"), 2);
}

/// A picture made of pixels is not sharp on every screen. What this theme lacks is no fault here.
pub fn symbols() {
    let stage = Stage::with("symbols", "en_GB.UTF-8", drawn);
    let window = stage.usual("world");
    // They have the colour of the text in both themes, as all of them have one that is dark.
    for (dark, colours) in [(true, DUSK), (false, PORCELAIN)] {
        darken(dark);
        until("the colours", || theme(&window.window).page == colours.page);
    }
    let icons = gtk::IconTheme::for_display(&WidgetExt::display(&window.window));
    let mut names = Vec::new();
    for page in PAGES {
        window.go(page);
        super::stage::for_a_while(std::time::Duration::from_millis(50));
        let all = seen(&window.window).into_iter();
        let all = all.filter_map(|one| one.downcast::<gtk::Image>().ok());
        names.extend(all.filter_map(|image| image.icon_name()));
    }
    assert!(names.len() > 10, "{names:?}");
    for name in names {
        assert!(name.ends_with("-symbolic"), "{name}");
        let (size, way) = (21, gtk::TextDirection::Ltr);
        let found = icons.lookup_icon(&name, &[], size, 1, way, gtk::IconLookupFlags::empty());
        let place = found.file().map(|file| file.uri().to_string());
        let place = place.filter(|_| icons.has_icon(&name));
        assert!(place.is_none_or(|place| place.ends_with(".svg")), "{name}");
    }
}
