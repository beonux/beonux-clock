// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! What the pages say, in English. Every text is looked up in the language of
//! the person before it is shown.

use beonux_clock::alarm::{Alarm, Days};
use beonux_clock::city::City;
use beonux_clock::sun::{sun, Sun};
use beonux_clock::zone::Zone;
use beonux_texts::Language;

/// The days from Monday on, as a person reads them.
pub const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
/// The same with two letters.
pub const SHORT: [&str; 7] = ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"];

fn many(count: i64, one: &str, more: &str) -> String {
    format!("{count} {}", if count == 1 { one } else { more })
}

/// A length to the minute, such as `22 hours 48 minutes`. The seconds are left out.
#[must_use]
pub fn span(seconds: i64) -> String {
    let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
    let hour = || many(hours, "hour", "hours");
    let minute = || many(minutes, "minute", "minutes");
    match (hours, minutes) {
        (0, 0) => "less than a minute".into(),
        (0, _) => minute(),
        (_, 0) => hour(),
        _ => format!("{} {}", hour(), minute()),
    }
}

/// What follows a name begins with a small letter, except for the name of a day where a language
/// writes it large.
#[must_use]
pub fn after(name: &str, text: &str, language: &Language) -> String {
    let first = text.split([' ', ',']).next().unwrap_or_default();
    let is_day = DAYS.contains(&first) || SHORT.iter().any(|day| language.say(day) == first);
    let (large, rest) = text.split_at(text.chars().next().map_or(0, char::len_utf8));
    let small = if is_day {
        large.into()
    } else {
        large.to_lowercase()
    };
    format!("{name}, {small}{rest}")
}

/// The length of a timer, such as `1 min 30 sec`.
#[must_use]
pub fn length(seconds: u32) -> String {
    let parts = [
        (seconds / 3600, "h"),
        (seconds / 60 % 60, "min"),
        (seconds % 60, "sec"),
    ];
    let parts = parts.into_iter().filter(|part| part.0 > 0);
    parts
        .map(|(count, unit)| format!("{count} {unit}"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// The day in another zone, seen from here: 0 is today.
fn day(ahead: i64) -> &'static str {
    match ahead {
        0 => "Today",
        1.. => "Tomorrow",
        _ => "Yesterday",
    }
}

/// How far the clock of a city is from the one of this computer.
#[must_use]
pub fn gap(now: i64, zone: &Zone, home: &Zone) -> String {
    let ahead = zone.at(now).offset - home.at(now).offset;
    let day = day(zone.local(now).0 - home.local(now).0);
    match ahead {
        0 => format!("{day}, same time"),
        1.. => format!("{day}, {} ahead", span(ahead)),
        _ => format!("{day}, {} behind", span(-ahead)),
    }
}

/// When the sun rises and sets, as parts of the day there, and in words.
#[must_use]
pub fn light(now: i64, city: &City, zone: &Zone) -> ((f64, f64), String) {
    let part = |moment: i64| zone.local(moment).1 as f64 / 86_400.0;
    let read = |moment: i64| {
        // To the nearest minute, as almanacs have it.
        beonux_clock::status::clock(zone.local(moment + 30).1)
    };
    match sun(city.place, zone.local(now).0) {
        Sun::Rises(rise, set) => (
            (part(rise), part(set)),
            format!("Sun {} to {}", read(rise), read(set)),
        ),
        Sun::Up => ((0.0, 1.0), "The sun stays up".into()),
        Sun::Down => ((0.0, 0.0), "The sun stays down".into()),
    }
}

/// The days on which an alarm rings, in the language of the person.
#[must_use]
pub fn days(alarm: &Alarm, now: i64, home: &Zone, language: &Language) -> String {
    let text = match alarm.days.bits() {
        0 => language.say(once(alarm, now, home)),
        0b0111_1111 => language.say("Every day"),
        0b0001_1111 => language.say("Monday to Friday"),
        0b0110_0000 => language.say("Saturday and Sunday"),
        _ => several(alarm.days, language),
    };
    if alarm.on {
        text
    } else {
        language.say(&format!("{text}, off"))
    }
}

/// One that rings once does so today or tomorrow.
fn once(alarm: &Alarm, now: i64, home: &Zone) -> &'static str {
    let (_, second) = home.local(now);
    if i64::from(alarm.minute) * 60 > second {
        "Once, today"
    } else {
        "Once, tomorrow"
    }
}

/// One day has its whole name, and several have the short ones.
fn several(days: Days, language: &Language) -> String {
    let chosen: Vec<usize> = (0..7).filter(|&day| days.has(day as u8)).collect();
    if let [one] = chosen[..] {
        return language.say(DAYS[one]);
    }
    let short = chosen.iter().map(|&day| language.say(SHORT[day]));
    short.collect::<Vec<_>>().join(" ")
}

/// How long it is until the next alarm rings, at the second `next`.
#[must_use]
pub fn next(next: Option<i64>, now: i64) -> String {
    next.map_or_else(
        || "Press + to set one.".into(),
        |next| format!("Rings in {}", span(next - now + 59)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: i64 = 1_798_704_720;

    fn zone(name: &str) -> Zone {
        Zone::read(&std::fs::read(format!("/usr/share/zoneinfo/{name}")).unwrap()).unwrap()
    }

    #[test]
    fn what_follows_a_name_begins_small() {
        let session = |locale: &str| Language::new(locale, crate::session::FRENCH);
        let (english, french) = (session("en_GB.UTF-8"), session("fr_FR.UTF-8"));
        for (text, language, line) in [
            ("Every day", &english, "Run, every day"),
            ("Monday to Friday", &english, "Run, Monday to Friday"),
            ("Mo Sa", &english, "Run, Mo Sa"),
            ("Samedi", &french, "Run, samedi"),
            ("Lu Sa", &french, "Run, Lu Sa"),
            ("", &french, "Run, "),
        ] {
            assert_eq!(after("Run", text, language), line);
        }
        assert_eq!(length(3_690), "1 h 1 min 30 sec");
    }

    #[test]
    fn a_length_is_said_to_the_minute() {
        let said = [59, 60, 3600, 3660, 82_080].map(span);
        let texts = [
            "less than a minute",
            "1 minute",
            "1 hour",
            "1 hour 1 minute",
            "22 hours 48 minutes",
        ];
        assert_eq!(said, texts);
    }

    #[test]
    fn a_city_says_its_day_and_how_far_it_is() {
        let home = zone("Europe/London");
        let said = |name: &str, now| gap(now, &zone(name), &home);
        assert_eq!(said("Africa/Abidjan", NOW), "Today, same time");
        assert_eq!(said("Asia/Kolkata", NOW), "Today, 5 hours 30 minutes ahead");
        assert_eq!(said("Pacific/Honolulu", NOW), "Yesterday, 10 hours behind");
        assert_eq!(
            said("Pacific/Auckland", NOW + 6 * 3600),
            "Tomorrow, 13 hours ahead"
        );
    }

    #[test]
    fn the_far_north_has_no_sun_in_december() {
        let places = beonux_clock::system::Places::new(|_| None);
        let city = |name: &str| {
            places
                .all_cities()
                .into_iter()
                .find(|city| city.zone == name)
                .unwrap()
        };
        let north = city("Arctic/Longyearbyen");
        let zone = zone("Europe/Oslo");
        assert_eq!(
            light(NOW, &north, &zone),
            ((0.0, 0.0), "The sun stays down".into())
        );
        let summer = NOW + 180 * 86_400;
        assert_eq!(
            light(summer, &north, &zone),
            ((0.0, 1.0), "The sun stays up".into())
        );
    }
}
