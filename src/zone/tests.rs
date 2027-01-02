// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;
use std::path::Path;
use std::process::Command;

fn hours(text: &str, moment: i64) -> f64 {
    Zone::from_rule(text).expect(text).at(moment).offset as f64 / 3600.0
}

const JANUARY: i64 = 1_767_225_600; // 1 January 2026
const JULY: i64 = 1_782_864_000; // 1 July 2026

#[test]
fn a_rule_says_when_it_is_summer() {
    let zones = [
        ("UTC0", 0.0, 0.0),
        ("<-03>3", -3.0, -3.0),
        ("GMT0BST,M3.5.0/1,M10.5.0", 0.0, 1.0),
        ("IST-1GMT0,M10.5.0,M3.5.0/1", 0.0, 1.0),
        ("AEST-10AEDT,M10.1.0,M4.1.0/3", 11.0, 10.0),
        ("<+0330>-3:30", 3.5, 3.5),
        ("<+00>0<+02>-2,M3.5.0/1,M10.5.0/3", 0.0, 2.0),
        ("EST5EDT,0/0,J365/25", -4.0, -4.0),
        (
            "AAA-1:30:30BBB,J60,J300",
            1.508_333_333_333_333_3,
            2.508_333_333_333_333_5,
        ),
        ("AAA+1BBB,59,300", -1.0, 0.0),
    ];
    for (text, january, july) in zones {
        assert_eq!(
            (hours(text, JANUARY), hours(text, JULY)),
            (january, july),
            "{text}"
        );
    }
}

#[test]
fn a_day_that_is_counted_without_the_leap_day_keeps_its_date() {
    // Day 60 is the first of March in every year, also in 2028.
    let february = 1_835_438_400;
    let hours = [february, february + 86_400].map(|noon| hours("AAA0BBB,J60,J300", noon));
    assert_eq!(hours, [0.0, 1.0]);
}

#[test]
fn a_wrong_rule_gives_no_zone() {
    let wrong = [
        "",
        "GMT",
        "GM0",
        "<+03",
        "<+03>",
        "GMT999",
        "GMT0:99",
        "GMT0:0:99",
        "GMT0BST",
        "GMT0B,1,2",
        "GMT0BST-",
        "GMT0BST-x,1,2",
        "GMT0BST,M3.5.0",
        "GMT0BST,M13.1.0,1",
        "GMT0BST,M0.1.0,1",
        "GMT0BST,M1.0.0,1",
        "GMT0BST,M1.6.0,1",
        "GMT0BST,M1.1.7,1",
        "GMT0BST,M1,1",
        "GMT0BST,M1.1,1",
        "GMT0BST,J0,1",
        "GMT0BST,J366,1",
        "GMT0BST,366,1",
        "GMT0BST,1/x,2",
        "GMT0BST,1,2,3",
        "GMT0BST,1,2 ",
    ];
    for text in wrong {
        assert_eq!(Zone::from_rule(text), None, "{text}");
    }
}

/// A file with these changes, in the form with short or long numbers.
fn file(long: bool, changes: &[(i64, u8)], kinds: &[i32], end: &str) -> Vec<u8> {
    if !long {
        return part(0, 4, changes, kinds);
    }
    let mut bytes = part(b'2', 4, &[], kinds);
    bytes.extend(part(b'2', 8, changes, kinds));
    bytes.extend(end.as_bytes());
    bytes
}

/// One part of such a file, with moments of `width` bytes.
fn part(version: u8, width: usize, changes: &[(i64, u8)], kinds: &[i32]) -> Vec<u8> {
    let mut bytes = b"TZif".to_vec();
    bytes.push(version);
    bytes.extend([0; 15]);
    for count in [1, 1, 1, changes.len(), kinds.len(), 4] {
        bytes.extend((count as u32).to_be_bytes());
    }
    let moments = changes.iter().map(|change| change.0.to_be_bytes());
    bytes.extend(moments.flat_map(|moment| moment.into_iter().skip(8 - width)));
    bytes.extend(changes.iter().map(|change| change.1));
    for kind in kinds {
        bytes.extend(kind.to_be_bytes());
        bytes.extend([u8::from(*kind == 3600), 0]);
    }
    bytes.extend(b"GMT\0");
    bytes.extend(vec![0; width + 4 + 2]);
    bytes
}

#[test]
fn a_file_lists_each_change() {
    for long in [false, true] {
        let zone = Zone::read(&file(long, &[(-100, 1), (1000, 0)], &[0, 3600], "\n\n")).unwrap();
        let offsets = [-101, -100, 999, 1000, i64::MAX].map(|moment| zone.at(moment).offset);
        assert_eq!(offsets, [0, 3600, 3600, 0, 0]);
        assert!(zone.at(0).summer && !zone.at(1000).summer);
    }
    let with_rule = Zone::read(&file(true, &[(1000, 1)], &[0, 3600], "\nCET-1\n")).unwrap();
    assert_eq!(
        [999, 1000].map(|moment| with_rule.at(moment).offset),
        [0, 3600]
    );
    let only_rule = Zone::read(&file(true, &[], &[0], "\nCET-1\n")).unwrap();
    assert_eq!(only_rule.at(0).offset, 3600);
}

#[test]
fn a_damaged_file_gives_no_zone() {
    let good = file(true, &[(5, 1), (9, 0)], &[0, 3600], "\nGMT0\n");
    assert!(Zone::read(&good).is_some());
    for end in 0..good.len() - 6 {
        assert_eq!(Zone::read(&good[..end]), None, "cut at {end}");
    }
    let bad = [
        file(true, &[(9, 1), (5, 0)], &[0, 3600], "\nGMT0\n"),
        file(true, &[(5, 2)], &[0, 3600], "\nGMT0\n"),
        file(true, &[(5, 0)], &[200_000], "\nGMT0\n"),
        file(true, &[], &[], "\nGMT0\n"),
        file(true, &[(5, 0)], &[0], "\nGMT\n"),
        file(false, &[], &[], ""),
        [b"no zone".as_slice(), &[0; 60]].concat(),
    ];
    for file in bad {
        assert_eq!(Zone::read(&file), None);
    }
    let mut no_text = good.clone();
    no_text.push(0xff);
    assert_eq!(Zone::read(&no_text), None);
    for place in 0..24 {
        let mut large = good.clone();
        large[20 + place] = 0xff;
        assert_eq!(
            Zone::read(&large),
            None,
            "a count that is too large, at {place}"
        );
    }
}

#[test]
fn clocks_show_the_moment_that_was_asked_for() {
    let london = Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").unwrap();
    for day in 20_454..20_819 {
        for hour in 0..24 {
            let moment = london.moment(day, hour * 3600 + 60);
            let left_out = (day, hour) == (20_541, 1); // 29 March 2026
            let shown = if left_out { hour + 1 } else { hour };
            assert_eq!(
                london.local(moment),
                (day, shown * 3600 + 60),
                "{day} {hour}"
            );
        }
    }
    // On 25 October 2026 the hour from 1 to 2 comes twice, and the first one counts.
    let twice = london.moment(20_751, 5400);
    assert!(london.at(twice).summer);
    assert_eq!(london.local(twice + 3600), (20_751, 5400));
}

#[test]
fn the_next_change_is_found_to_the_second() {
    let london = Zone::from_rule("GMT0BST,M3.5.0/1,M10.5.0").unwrap();
    assert_eq!(london.next_change(JANUARY), Some(1_774_746_000));
    assert_eq!(london.next_change(1_774_746_000), Some(1_792_890_000));
    assert_eq!(Zone::universal().next_change(JANUARY), None);
}

#[test]
fn every_moment_that_a_number_can_name_has_a_time() {
    for text in ["UTC0", "GMT0BST,M3.5.0/1,M10.5.0"] {
        let zone = Zone::from_rule(text).unwrap();
        for moment in [i64::MIN / 4, -1, 0, i64::MAX / 4] {
            zone.next_change(moment);
            zone.moment(zone.local(moment).0, 0);
        }
    }
}

/// Compare with the C library of this computer, for each zone and many moments.
#[test]
fn clocks_agree_with_the_system_everywhere() {
    let root = Path::new("/usr/share/zoneinfo");
    let table = std::fs::read_to_string(root.join("zone.tab")).unwrap_or_default();
    for name in table
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split('\t').nth(2))
        .step_by(7)
    {
        let zone = Zone::read(&std::fs::read(root.join(name)).unwrap()).expect(name);
        let moments: Vec<i64> = (0..60)
            .map(|step| 400_000_000 + step * 44_444_444)
            .collect();
        let mut date = Command::new("date");
        date.env("TZ", name).args(["+%s %z", "-f", "/dev/stdin"]);
        let lines: String = moments
            .iter()
            .map(|moment| format!("@{moment}\n"))
            .collect();
        for (line, moment) in answer(date, &lines).lines().zip(moments) {
            let sign = if line.contains(" -") { -1 } else { 1 };
            let (hours, minutes) = line[line.len() - 4..].split_at(2);
            let offset =
                sign * (hours.parse::<i64>().unwrap() * 60 + minutes.parse::<i64>().unwrap());
            // `date` leaves out seconds, which only times before 1972 have.
            assert_eq!(zone.at(moment).offset / 60, offset, "{name} at {moment}");
        }
    }
}

fn answer(mut command: Command, input: &str) -> String {
    use std::io::Write;
    use std::process::Stdio;
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap()
}
