// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The window on the app itself.

use crate::stage::{all, press, says, Stage};
use gtk::prelude::*;

/// The window over that of the app, if it is open.
fn told() -> Option<gtk::Window> {
    let windows = gtk::Window::list_toplevels().into_iter();
    let mut windows = windows.filter_map(|window| window.downcast::<gtk::Window>().ok());
    windows.find(|window| window.is_visible() && window.is_modal())
}

pub fn tells() {
    let stage = Stage::new("about");
    let window = stage.usual("world");
    assert!(told().is_none());
    WidgetExt::activate_action(&window.window, "win.about", None).unwrap();
    let about = told().expect("the window opens");
    assert_eq!(
        about.transient_for().as_ref(),
        Some(window.window.upcast_ref())
    );
    for text in ["Clock", "Version 0.0.1", "Website"] {
        assert!(says(&about, text), "{text}");
    }
    let licence =
        "© 2026 Sebastien Rousseau and Beonux contributors\nFree software, MIT OR Apache-2.0";
    assert!(says(&about, licence));
    assert_eq!(all::<gtk::Button>(&about, "Close").len(), 1);
    press(&about, "Close");
    assert!(told().is_none());
}

pub fn tells_in_french() {
    let language = beonux_texts::Language::new("fr_FR.UTF-8", include_str!("../../src/fr.txt"));
    let over = gtk::Window::new();
    let about = beonux_clock_app::about::open(&over, &language);
    assert_eq!(about.title().as_deref(), Some("À propos d’Horloge"));
    for text in ["Horloge", "Version 0.0.1", "Site web", "Fermer"] {
        assert!(says(&about, text), "{text}");
    }
    let licence = "© 2026 Sebastien Rousseau et les contributeurs de Beonux\nLogiciel libre, MIT OR Apache-2.0";
    assert!(says(&about, licence));
    about.close();
    over.destroy();
}
