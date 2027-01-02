// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The windows behind the last lines of the menu: the guide, and the one on Clock itself.

use std::rc::Rc;

use crate::session::Session;
use beonux_look::about::{self, About};
use beonux_look::guide;
use beonux_texts::Language;
use gtk::gio;
use gtk::prelude::*;

/// The manual in both languages, which is a part of the program.
const MANUAL: &str = include_str!("USER-MANUAL.md");
const FRENCH: &str = include_str!("USER-MANUAL.fr.md");

/// The manual in the language of the person.
fn manual(language: &Language) -> &'static str {
    if language.is_other() {
        FRENCH
    } else {
        MANUAL
    }
}

/// Let the menu of this window open both.
pub fn link(window: &gtk::ApplicationWindow, session: &Rc<Session>) {
    for name in ["about", "guide"] {
        let action = gio::SimpleAction::new(name, None);
        let (over, session) = (window.downgrade(), Rc::clone(session));
        action.connect_activate(move |_, _| {
            over.upgrade().iter().for_each(|over| {
                if name == "about" {
                    open(over, &session.language);
                } else {
                    guide::open(
                        over,
                        &session.say("Clock User Guide"),
                        manual(&session.language),
                    );
                }
            });
        });
        window.add_action(&action);
    }
}

/// Open the window on the app over its own.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_gets_the_guide_in_their_language() {
        for (locale, text) in [
            ("fr_FR.UTF-8", FRENCH),
            ("en_GB.UTF-8", MANUAL),
            ("de_DE.UTF-8", MANUAL),
        ] {
            assert_eq!(
                manual(&Language::new(locale, "Clock = Horloge")),
                text,
                "{locale}"
            );
        }
    }
}
