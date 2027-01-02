// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The window of the clock. See the library.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

use std::path::PathBuf;
use std::rc::Rc;

use beonux_clock::plan::{plan, run as run_one};
use beonux_clock::system::{now, Places};
use beonux_clock_app::planner::Planner;
use beonux_clock_app::program::run;
use beonux_clock_app::session::Setup;
use gtk::glib;

/// What a person chose in the settings is in the first of these that is set.
fn locale() -> String {
    let names = ["LC_ALL", "LC_MESSAGES", "LANG"];
    let set = names
        .into_iter()
        .filter_map(|name| std::env::var(name).ok());
    set.into_iter()
        .find(|value| !value.is_empty())
        .unwrap_or_default()
}

/// Ask systemd for the next ring, and say what went wrong.
fn plan_next(places: &Places, rings: bool) {
    let done = plan(places, now(), rings, &mut run_one);
    done.err()
        .iter()
        .for_each(|error| eprintln!("beonux-clock-window: {error}"));
}

fn main() -> glib::ExitCode {
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let places = Places::new(|name| std::env::var_os(name));
    let session =
        std::env::var_os("XDG_RUNTIME_DIR").map_or_else(std::env::temp_dir, PathBuf::from);
    let planner = Planner::new({
        let places = places.clone();
        move |rings| plan_next(&places, rings)
    });
    let code = run(Setup {
        places,
        now: Rc::new(now),
        locale: locale(),
        player: ["pw-play", "--media-role=Notification"]
            .map(str::to_owned)
            .into(),
        folder: session.join("beonux-clock/sounds"),
        plan: planner.asker(),
        // Beonux draws the frame of each window, and closes it.
        has_buttons: !desktop.to_lowercase().contains("beonux"),
    });
    // The last change may still be on its way to systemd.
    planner.finish();
    code
}
