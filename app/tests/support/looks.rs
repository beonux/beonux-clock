// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What a person sees, and reaches with a finger.

use beonux_clock::book::Book;
use gtk::prelude::*;

use super::stage::{press, seen, shoot, texts, until, Stage};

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
    window.go("alarms");
    press(&window.alarms.all, "Change");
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

/// Nothing goes beyond the edge of the window.
fn assert_that_all_fits(window: &gtk::ApplicationWindow, page: &str) {
    let width = window.width() as f32;
    for widget in seen(window) {
        let place = widget.compute_bounds(window).unwrap();
        let ends = place.x() + place.width();
        assert!(
            place.x() >= -1.0 && ends <= width + 1.0,
            "{page}: {widget:?} {place:?}"
        );
    }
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

pub fn narrow() {
    for locale in ["en_GB.UTF-8", "fr_FR.UTF-8"] {
        let stage = Stage::with("narrow", locale, drawn);
        let window = stage.open("world", (390, 631));
        until("it is narrow", || window.window.has_css_class("narrow"));
        assert_eq!(window.window.width(), 390, "{locale}");
        assert!(window.frame.ways[1][0].is_mapped() && !window.frame.ways[0][0].is_mapped());
        for page in PAGES {
            window.go(page);
            super::stage::for_a_while(std::time::Duration::from_millis(100));
            assert_that_all_fits(&window.window, page);
            shoot(&window.window, &format!("narrow-{}-{page}", &locale[..2]));
        }
        window.begin("alarms");
        super::stage::for_a_while(std::time::Duration::from_millis(100));
        assert_that_all_fits(&window.window, "wheels");
        shoot(&window.window, &format!("narrow-{}-wheels", &locale[..2]));
        window.window.set_default_size(900, 631);
        until("it is wide", || window.frame.ways[0][0].is_mapped());
        for page in PAGES {
            window.go(page);
            super::stage::for_a_while(std::time::Duration::from_millis(50));
            assert_that_all_fits(&window.window, page);
        }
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
}

/// Everything that takes a press, and is 44 wide and high.
fn assert_for_a_finger(root: &impl IsA<gtk::Widget>, place: &str) -> usize {
    let mut count = 0;
    for widget in seen(root) {
        let is_pressed = widget.is::<gtk::Button>()
            || widget.is::<gtk::Switch>()
            || widget.is::<gtk::Entry>()
            || widget.is::<gtk::CheckButton>()
            || widget.is::<beonux_clock_app::wheel::Wheel>();
        if is_pressed {
            let size = widget.compute_bounds(&widget).unwrap();
            let is_enough = size.width() >= 44.0 && size.height() >= 44.0;
            assert!(is_enough, "{place}: {:?} {size:?}", texts(&widget));
            count += 1;
        }
    }
    count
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
    press(&window.alarms.all, "Change");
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
