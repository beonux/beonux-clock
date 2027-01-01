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

/// Read the options that came with this call.
#[must_use]
pub fn wish(options: &glib::VariantDict) -> Wish {
    if options.contains("ring") {
        Wish::Ring
    } else {
        Wish::Open(options.lookup("page").ok().flatten())
    }
}

/// The options of the window, for `--help` and for reading them.
fn add_the_options(app: &gtk::Application) {
    let add = |name, kind, about, value| {
        app.add_main_option(
            name,
            b'\0'.into(),
            glib::OptionFlags::NONE,
            kind,
            about,
            value,
        );
    };
    let pages = "Open at this page: world, alarms, stopwatch or timers";
    add("page", glib::OptionArg::String, pages, Some("PAGE"));
    let ring = "Ring what is to ring now, without the window";
    add("ring", glib::OptionArg::None, ring, None);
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
    beonux_look::portal::run(|| app(setup.clone()))
}

fn app(setup: Setup) -> gtk::Application {
    let app = gtk::Application::builder()
        .application_id("org.beonux.Clock")
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();
    add_the_options(&app);
    let clock: Rc<OnceCell<Rc<Clock>>> = Rc::default();
    app.connect_startup(|_| install_the_style());
    app.connect_command_line(move |app, line| {
        let clock = clock.get_or_init(|| Clock::new(app, setup.clone()));
        answer(clock, wish(&line.options_dict()));
        glib::ExitCode::SUCCESS
    });
    app
}

/// The rules that all apps share, and those of this window.
pub fn install_the_style() {
    beonux_look::style::install(STYLE);
}
