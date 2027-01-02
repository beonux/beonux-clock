// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The stopwatch.

use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::stage::{all, key, press, says, texts, Stage};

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
    press(page, "Go On");
    stage.pass(3600);
    assert!(says(page, "1:03:28.00"));
    press(page, "Stop");
    press(page, "Reset");
    assert!(says(page, "00:00.00") && !says(page, "Lap 1"));
}
