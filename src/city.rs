// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The cities that a person can choose, from the list of the system.
//!
//! Linux names each time zone after a city and keeps a list with the place of
//! each one, `/usr/share/zoneinfo/zone.tab`. So a city needs no internet.

use crate::sun::Place;

/// A city, and the time zone that has its name.
#[derive(Clone, Debug, PartialEq)]
pub struct City {
    /// The name of the zone, such as `America/New_York`.
    pub zone: String,
    /// The country, as two letters.
    pub country: String,
    /// Where it is.
    pub place: Place,
}

/// Whether this can be the name of a zone, so that it names a file inside the
/// folder of zones and no other one.
///
/// ```
/// use beonux_clock::city::is_zone;
/// assert!(is_zone("America/Port-au-Prince"));
/// assert!(!is_zone("../passwd"));
/// ```
pub fn is_zone(name: &str) -> bool {
    let is_part = |part: &str| {
        part.starts_with(|first: char| first.is_ascii_alphabetic())
            && part
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || "_-+".contains(letter))
    };
    name.len() <= 64 && name.split('/').all(is_part)
}

/// The English name of the city that a zone is named after.
///
/// ```
/// assert_eq!(beonux_clock::city::name("America/New_York"), "New York");
/// ```
pub fn name(zone: &str) -> String {
    let last = zone.rsplit('/').next().unwrap_or_default();
    last.replace('_', " ")
}

/// Degrees from `+DDMM`, `+DDMMSS`, `+DDDMM` or `+DDDMMSS`.
fn degrees(text: &str, whole: usize) -> Option<f64> {
    let west = text.strip_prefix('-');
    let digits = west.or_else(|| text.strip_prefix('+'))?;
    if !digits.bytes().all(|digit| digit.is_ascii_digit())
        || ![2, 4].contains(&digits.len().checked_sub(whole)?)
    {
        return None;
    }
    // Without seconds the last part is not there. The others are digits, as was just seen.
    let part = |from: usize, to: usize| {
        let part = digits.get(from..to).unwrap_or_default();
        part.parse::<f64>().unwrap_or_default()
    };
    let sum = part(0, whole) + part(whole, whole + 2) / 60.0 + part(whole + 2, whole + 4) / 3600.0;
    Some(if west.is_some() { -sum } else { sum })
}

fn place(text: &str) -> Option<Place> {
    let east = 1 + text.get(1..)?.find(['+', '-'])?;
    let (north, east) = (degrees(&text[..east], 2)?, degrees(&text[east..], 3)?);
    (north.abs() <= 90.0 && east.abs() <= 180.0).then_some(Place { north, east })
}

/// Every city of the list. A line that is not understood is left out.
pub fn read(table: &str) -> Vec<City> {
    let city = |line: &str| {
        let parts: Vec<_> = line.split('\t').collect();
        let [country, at, zone, ..] = parts[..] else {
            return None;
        };
        is_zone(zone).then_some(City {
            zone: zone.to_owned(),
            country: country.to_owned(),
            place: place(at)?,
        })
    };
    let lines = table.lines().filter(|line| !line.starts_with('#'));
    lines.filter_map(city).collect()
}

/// Letters with an accent, and the letter that people type for them.
const ACCENTS: [(&str, char); 7] = [
    ("àáâãäå", 'a'),
    ("ç", 'c'),
    ("èéêë", 'e'),
    ("ìíîï", 'i'),
    ("ñ", 'n'),
    ("òóôõö", 'o'),
    ("ùúûü", 'u'),
];

/// The letter without its accent, and a space for a sign that is no letter.
fn bare(letter: char) -> char {
    let same = ACCENTS.iter().find(|accents| accents.0.contains(letter));
    let other = if letter.is_alphanumeric() {
        letter
    } else {
        ' '
    };
    same.map_or(other, |accents| accents.1)
}

/// A text without what makes two spellings of one name different.
fn plain(text: &str) -> String {
    let letters = text.chars().flat_map(char::to_lowercase).map(bare);
    letters
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The cities whose name in the language of the person begins with what was
/// typed, and then those in which a later word does. `named` gives that name.
pub fn matches<'a>(
    cities: &'a [City],
    typed: &str,
    named: impl Fn(&City) -> String,
) -> Vec<&'a City> {
    let typed = plain(typed);
    if typed.is_empty() {
        return Vec::new();
    }
    let mut found: Vec<(bool, String, &City)> = cities
        .iter()
        .filter_map(|city| {
            let name = plain(&named(city));
            let is_first = name.starts_with(&typed);
            let later = name.contains(&format!(" {typed}"));
            (is_first || later).then_some((!is_first, name, city))
        })
        .collect();
    found.sort_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    found.into_iter().map(|(_, _, city)| city).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "# a remark\n\
        GB\t+513030-0000731\tEurope/London\n\
        US\t+404251-0740023\tAmerica/New_York\tEastern (most areas)\n\
        AU\t-3352+15113\tAustralia/Sydney\n\
        XX\t+9999+00000\tWrong/Place\n\
        XX\tnowhere\tWrong/Place\n\
        XX\t\tWrong/Place\n\
        XX\t5130+00007\tWrong/Place\n\
        XX\t+5+00007\tWrong/Place\n\
        XX\t+5130+\tWrong/Place\n\
        XX\n\
        XX\t+5130\tWrong/Place\n\
        XX\t+51300+0000\tWrong/Place\n\
        XX\t+5130+0000x\tWrong/Place\n\
        XX\t+5130+00007\t../../etc/passwd\n\
        XX\t+5130+00007\n";

    #[test]
    fn the_list_gives_each_city_with_its_place() {
        let cities = read(TABLE);
        let names: Vec<_> = cities.iter().map(|city| name(&city.zone)).collect();
        assert_eq!(names, ["London", "New York", "Sydney"]);
        let york = &cities[1];
        assert_eq!(york.country, "US");
        assert!(
            (york.place.north - 40.714).abs() < 0.001 && (york.place.east + 74.006).abs() < 0.001
        );
        assert!((cities[2].place.north + 33.867).abs() < 0.001);
    }

    #[test]
    fn a_name_that_leaves_the_folder_is_no_zone() {
        for wrong in [
            "",
            "/etc/passwd",
            "a//b",
            "a/../b",
            "a/.b",
            "a b",
            "é",
            &"a".repeat(65),
        ] {
            assert!(!is_zone(wrong), "{wrong}");
        }
        for right in ["UTC", "America/Argentina/Buenos_Aires", "Etc/GMT+3"] {
            assert!(is_zone(right), "{right}");
        }
    }

    #[test]
    fn a_few_letters_find_a_city() {
        let cities = read(TABLE);
        let find = |typed: &str| {
            let found = matches(&cities, typed, |city| match city.zone.as_str() {
                "Europe/London" => "Londrès".to_owned(),
                zone => name(zone),
            });
            found
                .into_iter()
                .map(|city| name(&city.zone))
                .collect::<Vec<_>>()
        };
        assert_eq!(find("LONDRES"), ["London"]);
        assert_eq!(find("new-y"), ["New York"]);
        assert_eq!(find("york"), ["New York"], "a later word");
        assert!(find("").is_empty() && find("  ").is_empty() && find("ondon").is_empty());
    }

    #[test]
    fn the_first_word_counts_more_than_a_later_one() {
        let table =
            "A\t+0000+00000\tA/Port_Louis\nA\t+0000+00000\tA/Louis\nA\t+0000+00000\tA/Louisa\n";
        let cities = read(table);
        let found: Vec<_> = matches(&cities, "lou", |city| name(&city.zone));
        let names: Vec<_> = found.iter().map(|city| city.zone.as_str()).collect();
        assert_eq!(names, ["A/Louis", "A/Louisa", "A/Port_Louis"]);
    }

    #[test]
    fn letters_with_an_accent_are_found_without_it() {
        assert_eq!(plain("  Çàèìñòù-ÿ! ÂÊÎÔÛ "), "caeinou ÿ aeiou");
    }

    #[test]
    fn the_list_of_this_computer_is_understood_whole() {
        let table = std::fs::read_to_string("/usr/share/zoneinfo/zone.tab").unwrap_or_default();
        let lines = table.lines().filter(|line| !line.starts_with('#')).count();
        assert_eq!(read(&table).len(), lines);
    }
}
