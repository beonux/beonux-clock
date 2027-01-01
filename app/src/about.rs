// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The window on Clock itself, behind the last line of its menu.

use beonux_look::about::{self, About};
use beonux_texts::Language;
use gtk::prelude::*;

/// Open it over the window of the app.
pub fn open(over: &impl IsA<gtk::Window>, language: &Language) -> gtk::Window {
    let say = |text: &str| language.say(text);
    about::open(
        over,
        &About {
            title: &say("About Clock"),
            name: &say("Clock"),
            version: &say(concat!("Version ", env!("CARGO_PKG_VERSION"))),
            sentence: &say("World times, alarms, timers and a stopwatch"),
            licence: &[
                say("© 2026 Sebastien Rousseau and Beonux contributors"),
                say(concat!("Free software, ", env!("CARGO_PKG_LICENSE"))),
            ]
            .join("\n"),
            page: (&say("Website"), "https://beonux.com"),
            close: &say("Close"),
        },
    )
}
