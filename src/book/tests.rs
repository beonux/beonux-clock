// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use crate::day::SECONDS;

/// Thursday, 31 December 2026, 08:12 of universal time, in milliseconds.
const NOW: i64 = (20_818 * SECONDS + 8 * 3600 + 12 * 60) * 1000;

fn full() -> Book {
    let mut book = Book {
        seen: NOW,
        ..Book::default()
    };
    for zone in ["Europe/London", "Asia/Tokyo", "Europe/London", "../passwd"] {
        book.add_city(zone);
    }
    let up = book.add_alarm(420, " Get  up ").unwrap();
    book.alarm(up).unwrap().days = Days::from_bits(0b001_1111);
    let market = book.add_alarm(500, "").unwrap();
    book.alarm(market).unwrap().again = Some(NOW / 1000 + 540);
    let bread = book.add_alarm(1125, "Bread").unwrap();
    book.alarm(bread).unwrap().switch(false);
    let tea = book.add_timer(300, "Tea", NOW).unwrap();
    let nap = book.add_timer(0, "", NOW).unwrap();
    book.timer(nap).unwrap().toggle(NOW);
    book.timer(nap).unwrap().sound = "wood".into();
    assert_eq!((up, market, bread, tea, nap), (1, 2, 3, 4, 5));
    book.watch = Watch {
        since: Some(NOW),
        before: 500,
        marks: vec![100, 300],
    };
    book
}

#[test]
fn what_was_written_comes_back() {
    let book = full();
    assert_eq!(book.cities, ["Europe/London", "Asia/Tokyo"]);
    assert_eq!(Book::read(&book.text()), book);
    let mut stopped = book;
    stopped.watch.since = None;
    assert_eq!(Book::read(&stopped.text()), stopped);
    assert_eq!(Book::read(""), Book::default());
}

#[test]
fn a_wrong_line_is_left_out_alone() {
    let wrong = [
        "",
        " ",
        "hello",
        "seen",
        "seen x",
        "seen 99999999999999999999",
        "seen 99999999999999999",
        "alarm",
        "timer",
        "timer 1",
        "alarm 1",
        "alarm 1 1440 0 on - bell",
        "alarm 1 7 300 on - bell",
        "alarm 1 7 0 yes - bell",
        "alarm 1 7 0 on x bell",
        "alarm 1 7 0 on -",
        "alarm 1 7 0 on",
        "alarm 1 7 0",
        "alarm -1 7 0 on - bell",
        "timer 1 0 runs 5",
        "timer 1 5 walks 5",
        "timer 1 5 runs",
        "timer 1 5",
        "timer 1 86400001 runs 5 bell",
        "timer 1 5 runs 5",
        "recent",
        "recent 5",
        "recent 0 bell",
        "recent 86401 bell",
        "watch",
        "round",
        "round -1",
        "city",
        "city a b",
    ];
    for line in wrong {
        let text = format!("city Europe/Paris\n{line}\nround 5\nround 4\n");
        let book = Book::read(&text);
        assert_eq!(
            (book.cities.len(), &book.watch.marks[..]),
            (1, &[5][..]),
            "{line}"
        );
        let left = Book {
            cities: vec![],
            watch: Watch::default(),
            ..book
        };
        assert_eq!(left, Book::default(), "{line}");
    }
}

#[test]
fn no_number_stands_for_two_things_of_a_kind() {
    let book = Book::read("alarm 7 1 0 on - bell a\nalarm 7 2 0 on - bell b\ntimer 7 5 paused 5 bell\ntimer 7 6 paused 6 bell\n");
    assert_eq!((book.alarms.len(), book.timers.len()), (1, 1));
    let mut last = Book::read("alarm 4294967295 1 0 on - bell\nalarm 1 1 0 on - bell\n");
    assert_eq!(last.add_alarm(5, ""), Some(2));
    assert_eq!(last.add_timer(5, "", NOW), Some(3));
    assert_eq!(last.add_timer(5, "", NOW), Some(4));
    last.remove(3);
    last.remove(1);
    let left = |book: &Book| (book.alarms.len(), book.timers.len());
    assert_eq!(left(&last), (2, 1));
}

#[test]
fn there_is_room_for_so_many_and_no_more() {
    let mut book = Book::default();
    for number in 0..MOST {
        assert!(book.add_alarm(1440, "").is_some() && book.add_timer(5, "", NOW).is_some());
        book.add_city(&format!("Zone/A{number}"));
    }
    assert_eq!(
        (book.add_alarm(1, ""), book.add_timer(1, "", NOW)),
        (None, None)
    );
    book.add_city("Zone/More");
    let text = book.text() + "alarm 999 1 0 on - bell\ntimer 999 5 paused 5\ncity Zone/More\n";
    let read = Book::read(&text);
    assert_eq!(
        (read.alarms.len(), read.timers.len(), read.cities.len()),
        (MOST, MOST, MOST)
    );
    assert_eq!(read.alarms[0].minute, 0);
    let rounds = "round 1\n".repeat(2000);
    assert_eq!(Book::read(&rounds).watch.marks.len(), watch::MOST);
}

#[test]
fn everything_rings_once_and_in_its_order() {
    let zone = Zone::universal();
    let mut book = full();
    assert_eq!(book.next(NOW, &zone), Some(NOW / 1000 + 300), "the tea");
    assert_eq!(
        book.next(NOW + 300_000, &zone),
        Some(NOW / 1000 + 480),
        "the market at 08:20"
    );
    assert_eq!(book.wake(NOW + 1000, &zone), []);
    assert_eq!(
        book.wake(NOW + 480_000, &zone),
        [Ring::Alarm(2, false), Ring::Timer(4)]
    );
    assert!(!book.alarm(2).unwrap().on, "it was to ring once");
    assert_eq!(book.wake(NOW + 481_000, &zone), []);
    assert_eq!(book.wake(NOW, &zone), [], "the clock was set back");
    let friday = NOW + 86_400_000;
    assert_eq!(
        book.wake(friday, &zone),
        [Ring::Alarm(1, true), Ring::Timer(4)]
    );
    assert!(book.alarm(1).unwrap().on, "it rings each working day");
}

#[test]
fn the_next_ring_is_never_before_the_end_of_a_timer() {
    let mut book = Book::default();
    let zone = Zone::universal();
    assert_eq!(book.next(NOW, &zone), None);
    book.add_timer(5, "", NOW + 1);
    assert_eq!(book.next(NOW, &zone), Some(NOW / 1000 + 6));
    book.timers[0].state = State::Runs(NOW + 5000);
    assert_eq!(book.next(NOW, &zone), Some(NOW / 1000 + 5));
    assert_eq!(book.next(NOW + 5000, &zone), None);
    book.remove(1);
    assert_eq!(book.timers, []);
    assert!(book.timer(1).is_none());
}

#[test]
fn the_sound_of_an_alarm_stays_one_word() {
    // Neither of these blanks ends a word of the file.
    let book = Book::read("alarm 1 420 0 on - soft\tbell Get up\nalarm 2 420 0 on - \u{7} x\n");
    let sounds: Vec<_> = book.alarms.iter().map(|one| one.sound.as_str()).collect();
    assert_eq!(sounds, ["soft-bell"], "a sound without a letter is none");
    assert_eq!(Book::read(&book.text()), book);
}

#[test]
fn the_last_timers_can_be_started_again() {
    let mut book = Book::default();
    for (seconds, name) in [(300, "Tea"), (60, ""), (300, " Tea "), (300, "Egg")] {
        book.add_timer(seconds, name, NOW).unwrap();
    }
    let shown = |book: &Book| -> Vec<(u32, String)> {
        let all = book.recent.iter();
        all.map(|one| (one.seconds, one.name.clone())).collect()
    };
    let tea = (300, "Tea".to_owned());
    let egg = (300, "Egg".to_owned());
    assert_eq!(
        shown(&book),
        [egg.clone(), tea.clone(), (60, String::new())]
    );
    let mut like = book.recent[1].clone();
    like.sound = "wood".into();
    let id = book.start(like, NOW).unwrap();
    assert_eq!(book.timer(id).unwrap().sound, "wood");
    assert_eq!(
        (shown(&book)[0].clone(), &*book.recent[0].sound),
        (tea, "wood")
    );
    book.forget(&book.recent[0].clone());
    assert_eq!(shown(&book), [egg, (60, String::new())]);
    for seconds in 1..20 {
        book.add_timer(seconds, "", NOW).unwrap();
    }
    assert_eq!((book.recent.len(), book.recent[0].seconds), (RECENT, 19));
    assert_eq!(Book::read(&book.text()), book);
    // Two that are the same, and more than there is room for.
    let many: String = (1..20)
        .map(|second| format!("recent {second} bell a\n"))
        .collect();
    let read = Book::read(&format!("recent 1 wood a\n{many}"));
    assert_eq!((read.recent.len(), read.recent[1].seconds), (RECENT, 2));
}

#[test]
fn what_was_taken_away_comes_back_to_its_place() {
    let before = full();
    let mut book = before.clone();
    book.put_back(&before);
    assert_eq!(book, before, "nothing comes twice");
    let like = book.recent[0].clone();
    book.forget(&like);
    for id in [1, 4] {
        book.remove(id);
    }
    book.cities.remove(0);
    // Meanwhile something else changed, and that stays.
    book.alarm(2).unwrap().minute = 510;
    book.put_back(&before);
    assert_eq!(
        (&book.cities, &book.recent),
        (&before.cities, &before.recent)
    );
    assert_eq!(book.alarm(1).cloned(), before.clone().alarm(1).cloned());
    assert_eq!(book.timer(4).cloned(), before.clone().timer(4).cloned());
    assert_eq!((book.alarms.len(), book.timers.len()), (3, 2));
    assert_eq!(book.alarm(2).unwrap().minute, 510);
}
