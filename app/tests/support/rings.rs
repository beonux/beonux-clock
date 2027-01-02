// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! The card that rings.

use std::time::Duration;

use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::stage::{for_a_while, key, press, says, until, Stage};

const NONE: ModifierType = ModifierType::empty();

pub fn again() {
    // 08:13 is a minute from now.
    let stage = Stage::with("again", "en_GB.UTF-8", |book, _| {
        book.add_alarm(493, "Get up");
    });
    stage.clock.look();
    assert!(stage.clock.card().is_none());
    stage.pass(60);
    let card = stage.card();
    assert!(says(&card.window, "08:13") && says(&card.window, "Get up"));
    until("it sounds", || stage.played() == ["bell.wav"]);
    assert!(card.window.default_width() <= 476 && card.window.width() == 476);
    // A key that only helps other keys is no answer.
    assert!(!key(&card.window, Key::Shift_L, NONE) && stage.clock.card().is_some());
    assert!(key(&card.window, Key::a, NONE));
    assert!(stage.clock.card().is_none());
    until("the card is gone", || !card.window.is_visible());
    let heard = || {
        std::fs::read_to_string(stage.folder.join("played"))
            .unwrap()
            .len()
    };
    let before = heard();
    for_a_while(Duration::from_millis(400));
    assert_eq!(heard(), before, "it is quiet");
    stage.pass(539);
    assert!(stage.clock.card().is_none());
    stage.pass(1);
    let card = stage.card();
    assert!(key(&card.window, Key::Escape, NONE));
    stage.pass(3600);
    assert!(stage.clock.card().is_none() && !stage.book().alarms[0].on);
}

pub fn both() {
    let stage = Stage::with("both", "en_GB.UTF-8", |book, now| {
        book.add_alarm(493, "Get up");
        book.add_timer(60, "Tea", now);
        book.add_timer(70, "Egg", now);
    });
    stage.pass(60);
    let card = stage.card();
    assert!(format!("{card:?}").contains("Tea"));
    // The third one ends while the card is there.
    stage.pass(10);
    assert_eq!(card.calls().len(), 3);
    press(&card.window, "Stop");
    assert!(says(&card.window, "Tea") && !says(&card.window, "Escape stops it."));
    // Any key is only an answer to an alarm.
    assert!(!key(&card.window, Key::a, NONE));
    press(&card.window, "Stop");
    press(&card.window, "Stop");
    assert!(stage.clock.card().is_none() && stage.book().timers.is_empty());
}

pub fn timer() {
    let stage = Stage::with("up", "fr_FR.UTF-8", |book, now| {
        book.add_timer(60, "", now);
    });
    stage.pass(60);
    let card = stage.card();
    assert!(says(&card.window, "00:00") && says(&card.window, "C’est l’heure"));
    // The page shows it too, with an empty ring, and there is nothing to pause.
    let window = stage.usual("timers");
    assert!(says(&window.timers.all, "00:00"));
    for_a_while(Duration::from_millis(100));
    until("it sounds", || stage.played() == ["chimes.wav"]);
    press(&card.window, "Une minute de plus");
    assert!(stage.clock.card().is_none());
    assert!(says(&window.timers.all, "01:00"));
    stage.pass(60);
    assert!(stage.clock.card().is_some());
}

pub fn locked() {
    let folder =
        std::env::temp_dir().join(format!("beonux-clock-app-{}-locked", std::process::id()));
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("ringing.json"), "from before").unwrap();
    let stage = Stage::with("locked", "en_GB.UTF-8", |book, now| {
        book.add_alarm(493, "Doctor");
        book.add_timer(70, "Egg", now);
    });
    assert_eq!(stage.told(), None, "nothing rings yet");
    // Without a card both do nothing.
    stage.order("stop");
    stage.order("later");
    stage.pass(60);
    let card = stage.card();
    // Everybody can read a lock screen, so the name is not there.
    let alarm = "{\"kind\":\"alarm\",\"time\":\"08:13\"}\n";
    assert_eq!(stage.told().unwrap(), alarm);
    stage.pass(10);
    stage.order("later");
    assert!(says(&card.window, "Egg"));
    let timer = "{\"kind\":\"timer\",\"time\":\"00:00\"}\n";
    assert_eq!(stage.told().unwrap(), timer);
    stage.order("stop");
    assert!(stage.clock.card().is_none() && stage.told().is_none());
    assert!(stage.book().timers.is_empty());
    stage.pass(540);
    assert_eq!(stage.told().unwrap(), alarm, "nine minutes later");
    stage.order("stop");
    assert!(stage.told().is_none());
}

pub fn late() {
    let stage = Stage::with("late", "en_GB.UTF-8", |book, _| {
        book.add_alarm(493, "");
    });
    stage.pass(7200);
    let card = stage.card();
    assert!(says(&card.window, "Alarm"));
    assert!(says(
        &card.window,
        "It could not ring: the computer was off or asleep."
    ));
    assert!(!says(&card.window, "9 Minutes More"));
    // It does not ring, so the lock screen has nothing to say, and there is nothing to put off.
    assert_eq!(stage.told(), None);
    stage.order("later");
    assert!(stage.clock.card().is_some());
    assert!(
        !key(&card.window, Key::a, NONE),
        "a key gives nothing more here"
    );
    press(&card.window, "Close");
    assert!(stage.clock.card().is_none() && stage.played().is_empty());
}

pub fn closed() {
    let stage = Stage::with("closed", "en_GB.UTF-8", |book, now| {
        book.add_timer(60, "Tea", now);
        book.add_timer(60, "Egg", now);
    });
    stage.pass(60);
    let card = stage.card();
    card.window.close();
    until("both are heard", || stage.clock.card().is_none());
    assert!(stage.book().timers.is_empty());
}

pub fn unkept() {
    let stage = Stage::new("unkept");
    let window = stage.usual("alarms");
    let told = "The last change could not be kept on this computer.";
    assert!(!says(&window.frame.all, told));
    // Where its file belongs there is a folder now.
    let file = stage.folder.join("state/clock.txt");
    std::fs::remove_file(&file).unwrap();
    std::fs::create_dir_all(file.join("in the way")).unwrap();
    window.alarms.enter(7);
    window.alarms.maker.wheels[1].set(0);
    window.alarms.maker.finish();
    assert!(says(&window.frame.all, told) && says(&window.alarms.all, "07:00"));
    // A clock that could not read it writes nothing over it later.
    let setup = stage.clock.session.setup.clone();
    std::fs::remove_dir_all(&file).unwrap();
    std::fs::write(&file, vec![b'a'; 2 << 20]).unwrap();
    let session = beonux_clock_app::session::Session::new(setup);
    assert!(session.has_failed());
    session.change(|book, _| book.add_city("Asia/Tokyo"));
    assert!(session.has_failed() && std::fs::metadata(&file).unwrap().len() == 2 << 20);
}

pub fn silent() {
    let stage = Stage::with("silent", "en_GB.UTF-8", |book, _| {
        book.add_alarm(493, "Get up");
    });
    // The folder for the sounds cannot be made.
    std::fs::write(stage.folder.join("sounds"), "").unwrap();
    stage.pass(60);
    let card = stage.card();
    for_a_while(Duration::from_millis(200));
    assert!(says(&card.window, "Get up") && stage.played().is_empty());
    press(&card.window, "9 Minutes More");
}

/// What rings never waits behind an alarm that was only missed.
pub fn missed() {
    let stage = Stage::with("missed", "en_GB.UTF-8", |book, now| {
        book.add_alarm(493, "Get up");
        book.add_timer(80, "Tea", now);
        book.add_alarm(613, "Train");
    });
    // It slept through both, and only the timer can still ring.
    stage.pass(1200);
    let card = stage.card();
    let ground = || card.window.child().unwrap().has_css_class("odd");
    let first = ground();
    assert!(says(&card.window, "Tea") && says(&card.window, "00:00"));
    assert!(stage.told().unwrap().contains("timer"));
    stage.order("stop");
    assert!(says(&card.window, "08:13") && says(&card.window, "Get up"));
    assert_eq!(stage.told(), None, "a missed one does not ring");
    assert_ne!(ground(), first, "nothing of the last name stays");
    // Nobody has closed it when the next alarm is due.
    stage.pass(6060);
    assert!(says(&card.window, "10:13") && says(&card.window, "Train"));
    assert!(stage.told().unwrap().contains("alarm"));
    // A hand that was on its way to the missed one comes too early.
    press(&card.window, "Stop");
    assert!(key(&card.window, Key::Escape, NONE) && key(&card.window, Key::Return, NONE));
    card.window.close();
    assert!(says(&card.window, "Train"), "it still rings");
    for_a_while(Duration::from_millis(700));
    press(&card.window, "Stop");
    assert!(says(&card.window, "Get up"), "it is still told");
    press(&card.window, "Close");
    assert!(stage.clock.card().is_none());
}
