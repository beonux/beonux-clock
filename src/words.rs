// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Reading what a person types: "7:30 Get up" or "10 min tea".
//!
//! A person types a time or a length first and a name after it, if they want
//! one. English and French ways to write both are understood.

/// A number at the start of `text`, of at most four digits, and what follows.
fn number(text: &str) -> Option<(u32, usize, &str)> {
    let end = text
        .find(|letter: char| !letter.is_ascii_digit())
        .unwrap_or(text.len());
    let (digits, rest) = text.split_at(end);
    let number = digits.parse().ok().filter(|_| end <= 4)?;
    Some((number, end, rest))
}

/// The word at the start of `text` in small letters, without the space before it.
fn word(text: &str) -> (String, &str) {
    let text = text.trim_start();
    let end = text
        .find(|letter: char| !letter.is_alphabetic())
        .unwrap_or(text.len());
    let (word, rest) = text.split_at(end);
    (word.to_lowercase(), rest)
}

/// The name that follows, without spaces around it. It must be a word of its own.
fn name(rest: &str) -> Option<String> {
    let is_apart = rest.is_empty() || rest.starts_with([' ', ',', '\u{a0}', '\u{202f}']);
    is_apart.then(|| tidy(rest.trim_start_matches(','), 60))
}

/// A name in one line, of at most `most` letters.
pub fn tidy(text: &str, most: usize) -> String {
    let words = text.split(|letter: char| letter.is_whitespace() || letter.is_control());
    let line = words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    line.chars()
        .take(most)
        .collect::<String>()
        .trim_end()
        .to_owned()
}

/// A time of the day, as minutes after midnight, and the name that follows.
///
/// ```
/// use beonux_clock::words::time;
/// assert_eq!(time("7:30 Get up"), Some((450, "Get up".into())));
/// assert_eq!(time("6 pm"), Some((1080, "".into())));
/// assert_eq!(time("7h30 Marché"), Some((450, "Marché".into())));
/// ```
pub fn time(text: &str) -> Option<(u16, String)> {
    let (first, digits, rest) = number(text.trim())?;
    let (hour, minute, rest) = if digits > 2 {
        (first / 100, first % 100, rest) // 730 and 1930
    } else {
        let (minute, rest) = minutes(rest)?;
        (first, minute, rest)
    };
    let (hour, rest) = half_day(hour, rest);
    let name = name(rest)?;
    (hour < 24 && minute < 60).then_some(((hour * 60 + minute) as u16, name))
}

/// The minutes after an hour, as in `:30`, `.30`, `h30`, `h` or nothing.
fn minutes(rest: &str) -> Option<(u32, &str)> {
    let Some(after) = rest.strip_prefix([':', '.', 'h', 'H']) else {
        return Some((0, rest));
    };
    match number(after) {
        Some((minutes, 2, after)) => Some((minutes, after)),
        None if !rest.starts_with([':', '.']) => Some((0, after)), // 7h
        _ => None,
    }
}

/// The hour of the day, when `am` or `pm` follows.
fn half_day(hour: u32, rest: &str) -> (u32, &str) {
    let (half, after) = word(rest);
    match (half.as_str(), hour) {
        ("am", 1..=12) => (hour % 12, after),
        ("pm", 1..=12) => (hour % 12 + 12, after),
        _ => (hour, rest),
    }
}

/// How many seconds a word stands for.
fn unit(word: &str) -> Option<u32> {
    match word {
        "h" | "hr" | "hrs" | "hour" | "hours" | "heure" | "heures" => Some(3600),
        "m" | "mn" | "min" | "mins" | "minute" | "minutes" => Some(60),
        "s" | "sec" | "secs" | "second" | "seconds" | "seconde" | "secondes" => Some(1),
        _ => None,
    }
}

/// The longest timer, a day.
pub const LONGEST: u32 = 86_400;

/// A length in seconds and the name that follows. A number alone means minutes.
///
/// ```
/// use beonux_clock::words::length;
/// assert_eq!(length("10 min tea"), Some((600, "tea".into())));
/// assert_eq!(length("1h30"), Some((5400, "".into())));
/// assert_eq!(length("1:30 egg"), Some((90, "egg".into())));
/// ```
pub fn length(text: &str) -> Option<(u32, String)> {
    let text = text.trim();
    let (first, _, rest) = number(text)?;
    let (sum, rest) = if let Some(after) = rest.strip_prefix(':') {
        let (second, _, rest) = number(after).filter(|part| part.1 == 2 && part.0 < 60)?;
        (first * 60 + second, rest)
    } else {
        parts(first, rest)
    };
    let name = name(rest)?;
    (1..=LONGEST).contains(&sum).then_some((sum, name))
}

/// The unit of a number without one: "5 tea" are five minutes, and so are the
/// last two digits of "1h30".
fn smaller(before: u32) -> u32 {
    before.min(3600) / 60
}

/// Add up "1 h 30 min 5 s", from the first number on. A smaller unit follows a larger one.
fn parts(first: u32, rest: &str) -> (u32, &str) {
    let (mut sum, mut count, mut before, mut rest) = (0, first, u32::MAX, rest);
    loop {
        let (word, after) = word(rest);
        let Some(unit) = unit(&word).filter(|&unit| unit < before) else {
            return (sum + count * smaller(before), rest);
        };
        (sum, before, rest) = (sum + count * unit, unit, after);
        // Nothing is smaller than a second, so a number after one is a name.
        let next = number(after.trim_start()).filter(|_| unit > 1);
        let Some(next) = next else {
            return (sum, rest);
        };
        (count, rest) = (next.0, next.2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_time_is_understood_in_many_forms() {
        let right = [
            ("7:30", 450, ""),
            (" 07:30 Get  up ", 450, "Get up"),
            ("7.30, Get up", 450, "Get up"),
            ("730 bread", 450, "bread"),
            ("1930", 1170, ""),
            ("7", 420, ""),
            ("7 bread", 420, "bread"),
            ("7h", 420, ""),
            ("7H05 train", 425, "train"),
            ("7h train", 420, "train"),
            ("12 am", 0, ""),
            ("12:05 pm lunch", 725, "lunch"),
            ("7pm", 1140, ""),
            ("7 PM dinner", 1140, "dinner"),
            ("7 amber", 420, "amber"),
            ("0:00", 0, ""),
            ("23:59", 1439, ""),
        ];
        for (typed, minutes, name) in right {
            assert_eq!(time(typed), Some((minutes, name.into())), "{typed}");
        }
    }

    #[test]
    fn what_is_no_time_is_not_taken_for_one() {
        for wrong in [
            "", "tea", "24:00", "7:60", "7:3", "7:", "7:x", "7:300", "7h3", "12345", "7x", "-7",
            "13 pm", "790",
        ] {
            let taken = time(wrong);
            assert!(taken.is_none() || wrong == "13 pm", "{wrong} {taken:?}");
        }
        assert_eq!(time("13 pm"), Some((780, "pm".into())), "then it is a name");
    }

    #[test]
    fn a_length_is_understood_in_many_forms() {
        let right = [
            ("10 min tea", 600, "tea"),
            ("10", 600, ""),
            ("5 tea", 300, "tea"),
            ("90s", 90, ""),
            ("1h30", 5400, ""),
            ("1h30 bread", 5400, "bread"),
            ("1 h 30 min 5 s walk", 5405, "walk"),
            ("2 heures sieste", 7200, "sieste"),
            ("1:30", 90, ""),
            ("3min30 egg", 210, "egg"),
            ("10 min 5 eggs", 605, "eggs"),
            ("5 s 3", 5, "3"),
            ("3 minutes, œuf", 180, "œuf"),
            ("24h", 86_400, ""),
        ];
        for (typed, seconds, name) in right {
            assert_eq!(length(typed), Some((seconds, name.into())), "{typed}");
        }
    }

    #[test]
    fn what_is_no_length_starts_no_timer() {
        for wrong in [
            "", "tea", "0", "0 min", "25h", "1:3", "1:60", "1:", "12345", "5-3",
        ] {
            assert_eq!(length(wrong), None, "{wrong}");
        }
    }

    #[test]
    fn a_name_is_one_short_line() {
        assert_eq!(tidy(" a\n\tb \u{7} c ", 60), "a b c");
        assert_eq!(tidy("one two three", 8), "one two");
    }
}
