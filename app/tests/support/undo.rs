// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What was taken away comes back, and the page promises only what is true.

use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::stage::{key, press, says, shoot, until, Stage};

pub fn brings_back() {
    let stage = Stage::with("undo", "en_GB.UTF-8", |book, now| {
        book.add_alarm(420, "Get up");
        book.add_timer(300, "Tea", now);
        book.add_city("Asia/Tokyo");
        book.add_city("Africa/Cairo");
    });
    let window = stage.usual("alarms");
    let (all, before) = (&window.frame.all, stage.book());
    let control = ModifierType::CONTROL_MASK;
    assert!(!says(all, "Undo") && !key(&window.window, Key::z, control));
    press(&window.alarms.all, "07:00");
    press(&window.alarms.all, "Remove");
    assert!(says(all, "Alarm removed") && says(&window.alarms.all, "No alarm"));
    shoot(&window.window, "gone");
    // It stays there while time goes on.
    stage.pass(1);
    press(all, "Undo");
    assert_eq!(stage.book().alarms, before.alarms);
    assert!(!says(all, "Alarm removed") && says(all, "07:00"));
    window.go("timers");
    press(&window.timers.all, "Tea, 5 min");
    press(&window.timers.all, "End");
    assert!(stage.book().timers.is_empty() && says(all, "Timer removed"));
    assert!(key(&window.window, Key::z, control));
    assert_eq!(stage.book().timers, before.timers);
    press(&window.timers.all, "Tea, 5 min");
    press(&window.timers.all, "End");
    press(&window.timers.all, "Tea, 5 min");
    press(&window.timers.all, "Remove");
    press(all, "Undo");
    assert_eq!(stage.book().recent, before.recent);
    window.go("world");
    press(&window.world.all, "Tokyo");
    press(&window.world.all, "Remove");
    assert_eq!(stage.book().cities, ["Africa/Cairo"]);
    press(all, "Undo");
    assert_eq!(stage.book().cities, before.cities, "at its old place");
    press(&window.world.all, "Tokyo");
    press(&window.world.all, "Remove");
    assert!(says(all, "City removed"));
    // Whoever goes on does not want it back.
    window.go("alarms");
    assert!(!says(all, "Undo") && !key(&window.window, Key::z, control));
}

/// Another desktop may send the computer to sleep, so nothing is promised there.
pub fn promises_only_what_is_true() {
    let stage = Stage::with("other", "en_GB.UTF-8", |book, _| {
        book.add_alarm(420, "Get up");
    });
    let mut setup = stage.clock.session.setup.clone();
    setup.has_buttons = true;
    let app = stage.clock.window().window.application().unwrap();
    let clock = beonux_clock_app::window::Clock::new(&app, setup);
    let window = clock.window();
    window.go("alarms");
    window.window.present();
    until("the window", || window.window.width() > 0);
    let said = "Alarms ring only while you are signed in and the computer is awake.";
    assert!(says(&window.alarms.all, said));
    window.window.close();
}
