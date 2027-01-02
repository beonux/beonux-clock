// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What a person does with the clock, in a real window.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

#[path = "support/about.rs"]
mod about;
#[path = "support/laps.rs"]
mod laps;
#[path = "support/looks.rs"]
mod looks;
#[path = "support/pages.rs"]
mod pages;
#[path = "support/program.rs"]
mod program;
#[path = "support/rings.rs"]
mod rings;
#[path = "support/stage.rs"]
mod stage;
#[path = "support/undo.rs"]
mod undo;

/// A name, and what is tried.
type Try = (&'static str, fn());

const TRIES: [Try; 36] = [
    ("a city that is typed gets a row", pages::adds_a_city),
    ("a city goes away again", pages::removes_a_city),
    (
        "a zone without a city still has its time",
        pages::has_no_city,
    ),
    ("digits and Return set an alarm", pages::adds_an_alarm),
    ("the wheels set an alarm", pages::sets_with_the_wheels),
    (
        "an alarm can be changed and taken away",
        pages::changes_an_alarm,
    ),
    ("a wheel turns under every hand", pages::turns_a_wheel),
    (
        "a wheel is drawn anew all over",
        pages::draws_all_of_a_wheel,
    ),
    ("a chosen sound is heard once", pages::hears_a_sound),
    ("one press starts a timer", pages::starts_a_timer),
    ("the wheels start a timer", pages::starts_with_the_wheels),
    ("a timer is changed while it runs", pages::changes_a_timer),
    ("what was taken away comes back", undo::brings_back),
    (
        "another desktop gets no promise",
        undo::promises_only_what_is_true,
    ),
    ("the stopwatch takes laps", laps::takes_laps),
    ("every key does its deed", pages::keys),
    ("the menu tells about the app", about::tells),
    ("and it does so in French", about::tells_in_french),
    (
        "the guide opens once, and Quit closes the window",
        about::guides,
    ),
    ("an alarm rings, and again nine minutes later", rings::again),
    ("two that ring at once wait for each other", rings::both),
    ("a timer rings and gets a minute more", rings::timer),
    (
        "an alarm that came too late is told in silence",
        rings::late,
    ),
    ("what rings comes before a missed alarm", rings::missed),
    (
        "the lock screen hears what rings, and answers",
        rings::locked,
    ),
    ("whoever closes the card has heard it", rings::closed),
    ("a change that cannot be kept is told", rings::unkept),
    (
        "a clock without a player still shows its card",
        rings::silent,
    ),
    ("every page has its look", looks::tour),
    ("a narrow window has room for everything", looks::narrow),
    ("recent timers wait below the wheels", looks::recent),
    ("the largest letters have room too", looks::large),
    (
        "a long word stays off the ends of its button",
        looks::words_in_round_buttons,
    ),
    ("every control has room for a finger", looks::finger),
    ("every symbol is a drawing", looks::symbols),
    ("the program opens, rings and ends", program::run),
];

fn main() {
    gtk::init().expect("a screen, such as that of xvfb-run");
    beonux_clock_app::program::install_the_style();
    let wanted = std::env::args().nth(1).unwrap_or_default();
    for (name, attempt) in TRIES.into_iter().filter(|(name, _)| name.contains(&wanted)) {
        attempt();
        println!("ok    {name}");
    }
    if wanted.is_empty() {
        stage::reach::assert_that_so_many_were_tried(100);
    }
}
