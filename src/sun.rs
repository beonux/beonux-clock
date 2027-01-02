// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! When the sun rises and sets.
//!
//! The equations are those of the solar calculator of the National Oceanic and
//! Atmospheric Administration of the United States, in their full form. A test
//! holds them against a second method between 72 degrees north and south.

use crate::day::SECONDS;

/// A place on the earth, in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    /// Degrees north, and south below zero.
    pub north: f64,
    /// Degrees east, and west below zero.
    pub east: f64,
}

/// What the sun does on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sun {
    /// It rises and sets at these moments.
    Rises(i64, i64),
    /// It stays up for the whole day.
    Up,
    /// It stays down for the whole day.
    Down,
}

/// The angle between the zenith and the sun when its upper edge touches the
/// horizon, with the light that the air bends.
const HORIZON: f64 = 90.833;

/// Midnight of 1 January 1970, in days after noon of 1 January 2000, from which the equations count.
const START: f64 = -10_957.5;

/// What the earth's way around the sun gives at one moment.
struct Position {
    /// How much a sundial is ahead, as a part of a day.
    ahead: f64,
    /// How many radians north of the equator the sun stands.
    north: f64,
}

/// The position so many days after the start of 1970, in universal time.
fn position(days: f64) -> Position {
    let century = (days + START) / 36_525.0;
    let mean = (280.466_46 + century * (36_000.769_83 + century * 0.000_303_2)).to_radians();
    let turn = (357.529_11 + century * (35_999.050_29 - century * 0.000_153_7)).to_radians();
    // The earth is faster where it is near to the sun.
    let centre = turn.sin() * (1.914_602 - century * 0.004_817)
        + (2.0 * turn).sin() * (0.019_993 - century * 0.000_101)
        + (3.0 * turn).sin() * 0.000_289;
    let moon = (125.04 - 1934.136 * century).to_radians();
    let along = mean + (centre - 0.005_69 - 0.004_78 * moon.sin()).to_radians();
    let tilt = (23.439_291 - century * 0.013_004 + 0.002_56 * moon.cos()).to_radians();
    Position {
        ahead: ahead(mean, turn, tilt, 0.016_708_634 - century * 0.000_042_037),
        north: (tilt.sin() * along.sin()).asin(),
    }
}

/// How much a sundial is ahead. `round` says how far the way of the earth is from a circle.
fn ahead(mean: f64, turn: f64, tilt: f64, round: f64) -> f64 {
    let lean = (tilt / 2.0).tan().powi(2);
    let angle = lean * (2.0 * mean).sin() - 2.0 * round * turn.sin()
        + 4.0 * round * lean * turn.sin() * (2.0 * mean).cos()
        - 0.5 * lean * lean * (4.0 * mean).sin()
        - 1.25 * round * round * (2.0 * turn).sin();
    angle / std::f64::consts::TAU
}

/// Noon at a place and half the length of its day, as parts of a day, or why there are none.
fn half_a_day(place: Place, days: f64) -> Result<(f64, f64), Sun> {
    let Position { ahead, north } = position(days);
    let latitude = place.north.to_radians();
    let height =
        (HORIZON.to_radians().cos() / north.cos() - latitude.sin() * north.tan()) / latitude.cos();
    if height >= 1.0 {
        Err(Sun::Down)
    } else if height <= -1.0 {
        Err(Sun::Up)
    } else {
        let noon = 0.5 - place.east / 360.0 - ahead;
        Ok((noon, height.acos() / std::f64::consts::TAU))
    }
}

/// What the sun does at `place` on the day that has this number there.
pub fn sun(place: Place, day: i64) -> Sun {
    let start = day as f64;
    let (noon, half) = match half_a_day(place, start + 0.5 - place.east / 360.0) {
        Ok(found) => found,
        Err(sun) => return sun,
    };
    // The sun moves on between noon and its rise, so both are found once more at their own moment.
    let moment = |side: f64| {
        let part = half_a_day(place, start + noon + side * half)
            .map_or(noon + side * half, |(noon, half)| noon + side * half);
        day * SECONDS + (part * SECONDS as f64).round() as i64
    };
    Sun::Rises(moment(-1.0), moment(1.0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::day::Date;

    /// Minutes after midnight of universal time.
    fn minutes(place: (f64, f64), day: (i64, i64, i64)) -> Option<(i64, i64)> {
        let day = Date {
            year: day.0,
            month: day.1,
            day: day.2,
        }
        .number();
        let place = Place {
            north: place.0,
            east: place.1,
        };
        match sun(place, day) {
            Sun::Rises(rise, set) => {
                Some(((rise - day * SECONDS) / 60, (set - day * SECONDS) / 60))
            }
            _ => None,
        }
    }

    #[test]
    fn the_sun_rises_and_sets_at_the_published_minutes() {
        // On the equator at 0 degrees, at the equinox, a day of a little more than twelve hours.
        let (rise, set) = minutes((0.0, 0.0), (2026, 3, 20)).unwrap();
        assert!(
            (rise - 364).abs() <= 2 && (set - 1090).abs() <= 2,
            "{rise} {set}"
        );
        // London on the last day of 2026: 08:06 and 16:01.
        let (rise, set) = minutes((51.507, -0.128), (2026, 12, 31)).unwrap();
        assert!(
            (rise - 486).abs() <= 2 && (set - 961).abs() <= 2,
            "{rise} {set}"
        );
        // Sydney on the same day, eleven hours ahead: 05:47 and 20:09.
        let (rise, set) = minutes((-33.869, 151.209), (2026, 12, 31)).unwrap();
        assert!(
            (rise + 660 - 347).abs() <= 2 && (set + 660 - 1209).abs() <= 2,
            "{rise} {set}"
        );
    }

    #[test]
    fn far_in_the_north_the_sun_stays_up_or_down() {
        assert_eq!(minutes((78.2, 15.6), (2026, 6, 21)), None);
        let north = Place {
            north: 78.2,
            east: 15.6,
        };
        assert_eq!(
            sun(
                north,
                Date {
                    year: 2026,
                    month: 6,
                    day: 21
                }
                .number()
            ),
            Sun::Up
        );
        assert_eq!(
            sun(
                north,
                Date {
                    year: 2026,
                    month: 12,
                    day: 21
                }
                .number()
            ),
            Sun::Down
        );
    }

    #[test]
    fn the_sun_sets_after_it_has_risen_everywhere() {
        for north in (-90..=90).step_by(5) {
            for day in (20_454..20_819).step_by(9) {
                for east in [-180.0, 0.0, 180.0] {
                    let place = Place {
                        north: f64::from(north),
                        east,
                    };
                    if let Sun::Rises(rise, set) = sun(place, day) {
                        assert!(rise < set && set - rise < SECONDS, "{place:?} {day}");
                    }
                }
            }
        }
    }

    /// The short method of the Astronomical Almanac, which has other numbers and gives a
    /// hundredth of a degree: the sundial as a part of a day, and the radians north.
    fn almanac(days: f64) -> (f64, f64) {
        let days = days + START;
        let mean = 280.460 + 0.985_647_4 * days;
        let turn = (357.528 + 0.985_600_3 * days).to_radians();
        let along = (mean + 1.915 * turn.sin() + 0.020 * (2.0 * turn).sin()).to_radians();
        let tilt = (23.439 - 0.000_000_4 * days).to_radians();
        let right = (tilt.cos() * along.sin()).atan2(along.cos()).to_degrees();
        let ahead = (mean - right + 180.0).rem_euclid(360.0) - 180.0;
        (ahead / 360.0, (tilt.sin() * along.sin()).asin())
    }

    /// The rise and the set by that method, in seconds. Each is found again until it stands still.
    fn by_the_almanac(north: f64, day: i64) -> Option<[f64; 2]> {
        let at = |days: f64, side: f64| {
            let (ahead, sun) = almanac(days);
            let place = north.to_radians();
            let height =
                (HORIZON.to_radians().cos() - place.sin() * sun.sin()) / (place.cos() * sun.cos());
            (height.abs() < 1.0).then(|| 0.5 - ahead + side * height.acos() / std::f64::consts::TAU)
        };
        let mut both = [-1.0, 1.0].map(|side| at(day as f64 + 0.5, side));
        for _ in 0..8 {
            for (moment, side) in both.iter_mut().zip([-1.0, 1.0]) {
                *moment = moment.and_then(|part| at(day as f64 + part, side).or(Some(part)));
            }
        }
        Some(both.map(|part| (day as f64 + part.unwrap_or(f64::NAN)) * SECONDS as f64))
            .filter(|both| both.iter().all(|moment| moment.is_finite()))
    }

    /// On a day when the sun only touches the horizon, a hundredth of a degree is more than a
    /// minute. So the limit is wider beyond the polar circle, and the circle itself is left out.
    #[test]
    fn a_second_method_finds_the_same_minute_up_to_72_degrees() {
        for (north, limit) in [
            (0.0, 15.0),
            (35.0, 15.0),
            (51.5, 15.0),
            (60.0, 15.0),
            (65.0, 15.0),
            (68.0, 90.0),
            (70.0, 90.0),
            (72.0, 90.0),
        ] {
            // Every second day of 2026 to 2030, in the north and in the south.
            for (north, day) in (20_454..22_280)
                .step_by(2)
                .flat_map(|day| [(north, day), (-north, day)])
            {
                let place = Place { north, east: 0.0 };
                match (sun(place, day), by_the_almanac(north, day)) {
                    (Sun::Rises(rise, set), Some([first, second])) => assert!(
                        (rise as f64 - first).abs() < limit && (set as f64 - second).abs() < limit,
                        "{north} {day}: {} {}",
                        rise as f64 - first,
                        set as f64 - second
                    ),
                    (found, other) => assert!(
                        !matches!(found, Sun::Rises(..)) && other.is_none(),
                        "{north} {day}: {found:?} {other:?}"
                    ),
                }
            }
        }
    }
}
