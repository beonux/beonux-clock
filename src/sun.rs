// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! When the sun rises and sets.
//!
//! The equations are those of the solar calculator of the National Oceanic and
//! Atmospheric Administration of the United States. They are right to about a
//! minute between 72 degrees north and south.

use crate::day::{Date, SECONDS};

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

/// How many minutes a sundial is ahead, and how many radians north the sun
/// stands, at `turn` radians after the start of the year.
fn position(turn: f64) -> (f64, f64) {
    let ahead = 229.18
        * (0.000_075 + 0.001_868 * turn.cos()
            - 0.032_077 * turn.sin()
            - 0.014_615 * (2.0 * turn).cos()
            - 0.040_849 * (2.0 * turn).sin());
    let north = 0.006_918 - 0.399_912 * turn.cos() + 0.070_257 * turn.sin()
        - 0.006_758 * (2.0 * turn).cos()
        + 0.000_907 * (2.0 * turn).sin()
        - 0.002_697 * (3.0 * turn).cos()
        + 0.001_48 * (3.0 * turn).sin();
    (ahead, north)
}

/// What the sun does at `place` on the day that has this number there.
pub fn sun(place: Place, day: i64) -> Sun {
    let year = Date::from_number(day).year;
    let first = Date {
        year,
        month: 1,
        day: 1,
    }
    .number();
    // Noon there, as a part of the day of universal time.
    let noon = 0.5 - place.east / 360.0;
    let turn = std::f64::consts::TAU / 365.0 * ((day - first) as f64 + noon - 0.5);
    let (ahead, north) = position(turn);
    let latitude = place.north.to_radians();
    let height =
        (HORIZON.to_radians().cos() / north.cos() - latitude.sin() * north.tan()) / latitude.cos();
    if height >= 1.0 {
        return Sun::Down;
    }
    if height <= -1.0 {
        return Sun::Up;
    }
    let noon = noon - ahead / 1440.0;
    let half = height.acos() / std::f64::consts::TAU;
    let moment = |part: f64| day * SECONDS + (part * SECONDS as f64).round() as i64;
    Sun::Rises(moment(noon - half), moment(noon + half))
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
