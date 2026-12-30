// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The program: one clock, whoever asks for it.

use std::cell::OnceCell;
use std::rc::Rc;

use gtk::prelude::*;
use gtk::{gio, glib};

use crate::session::Setup;
use crate::window::{Clock, STYLE};

/// What the words of the command line ask for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Wish {
    /// Ring what is to ring now, without the window.
    Ring,
    /// Open the window, perhaps at a page.
    Open(Option<String>),
}

/// Read the words after the name of the program.
#[must_use]
pub fn wish(words: &[String]) -> Wish {
    let page = words.iter().find_map(|word| word.strip_prefix("--page="));
    if words.iter().any(|word| word == "--ring") {
        Wish::Ring
    } else {
        Wish::Open(page.map(str::to_owned))
    }
}

/// Do what was asked for.
pub fn answer(clock: &Rc<Clock>, wish: Wish) {
    if let Wish::Open(page) = wish {
        let window = clock.window();
        page.iter().for_each(|page| window.go(page));
        window.window.present();
    }
    clock.look();
}

/// Start the program. If it runs already, that one gets the words.
pub fn run(setup: Setup) -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Clock")
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    let clock: Rc<OnceCell<Rc<Clock>>> = Rc::default();
    app.connect_startup(|_| install_the_style());
    app.connect_command_line(move |app, line| {
        let words = line.arguments().into_iter().skip(1);
        let words: Vec<String> = words
            .map(|word| word.to_string_lossy().into_owned())
            .collect();
        let clock = clock.get_or_init(|| Clock::new(app, setup.clone()));
        answer(clock, wish(&words));
        glib::ExitCode::SUCCESS
    });
    app.run()
}

/// The rules that all apps share, and those of this window.
pub fn install_the_style() {
    beonux_look::style::install(STYLE);
}
