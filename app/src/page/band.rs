// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A band with the day of a city: gold is daylight, and the ring is now.

use std::cell::Cell;
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use std::rc::Rc;

use gtk::cairo::{Context, LinearGradient};
use gtk::prelude::*;

use crate::parts::{ink, theme};

/// The night, in both themes. White and gold can be seen on it.
pub const NIGHT: &str = "#23245A";
/// The daylight, in both themes.
pub const DAY: &str = "#F5B23A";
/// How high the band is, and the ring with its edge.
const HEIGHT: f64 = 13.0;
const RING: f64 = 10.5;
/// Dawn and dusk take so much of the day on each side.
const DAWN: f64 = 0.02;

/// Parts of the day in the city: sunrise, sunset and now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Light {
    /// Sunrise.
    pub rise: f64,
    /// Sunset. Before the sunrise where the sun goes down after midnight.
    pub set: f64,
    /// Now.
    pub now: f64,
}

/// How bright it is at a part of the day, from 0 to 1.
#[must_use]
pub fn brightness(light: &Light, at: f64) -> f64 {
    // A day without a sunset is whole, and one without a sunrise is nothing.
    match light.set - light.rise {
        1.0 => 1.0,
        0.0 => 0.0,
        length => {
            let near = to_the_edge(length.rem_euclid(1.0), (at - light.rise).rem_euclid(1.0));
            ((near + DAWN) / (2.0 * DAWN)).clamp(0.0, 1.0)
        }
    }
}

/// How far it is to the nearer end of the daylight, less than nothing at night. `past` is the time
/// since sunrise.
fn to_the_edge(length: f64, past: f64) -> f64 {
    let midnight = (1.0 + length) / 2.0;
    // In the later half of the night the next sunrise is nearer.
    let past = if past > midnight { past - 1.0 } else { past };
    past.min(length - past)
}

/// The band.
#[derive(Clone, Debug)]
pub struct Band {
    /// The widget.
    pub all: gtk::DrawingArea,
    light: Rc<Cell<Light>>,
}

impl Band {
    /// A whole night.
    #[must_use]
    pub fn dark() -> Self {
        let light = Rc::new(Cell::new(Light::default()));
        let all = gtk::DrawingArea::builder()
            .content_height(24)
            .hexpand(true)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        let shown = Rc::clone(&light);
        all.set_draw_func(move |area, cr, width, height| {
            draw(area, cr, (width.into(), height.into()), &shown.get());
        });
        Self { all, light }
    }

    /// Show this day.
    pub fn show(&self, light: Light) {
        if self.light.replace(light) != light {
            self.all.queue_draw();
        }
    }
}

/// A bar with round ends.
fn bar(cr: &Context, (x, y, width, height): (f64, f64, f64, f64)) {
    let end = height / 2.0;
    cr.new_path();
    cr.arc(x + width - end, y + end, end, -FRAC_PI_2, FRAC_PI_2);
    cr.arc(x + end, y + end, end, FRAC_PI_2, PI + FRAC_PI_2);
    cr.close_path();
}

fn draw(area: &gtk::DrawingArea, cr: &Context, (width, height): (f64, f64), light: &Light) {
    let colours = theme(area);
    let (top, middle) = ((height - HEIGHT) / 2.0, height / 2.0);
    let sky = LinearGradient::new(0.0, 0.0, width, 0.0);
    let parts = |colour: &str| {
        let colour = gtk::gdk::RGBA::parse(colour).unwrap_or(gtk::gdk::RGBA::BLACK);
        [colour.red(), colour.green(), colour.blue()].map(f64::from)
    };
    let (night, day) = (parts(NIGHT), parts(DAY));
    // Two steps in each hundredth of a day are finer than a pixel of the dawn.
    for step in 0..=200 {
        let at = f64::from(step) / 200.0;
        let bright = brightness(light, at);
        let [red, green, blue] =
            [0, 1, 2].map(|part| night[part] + (day[part] - night[part]) * bright);
        sky.add_color_stop_rgb(at, red, green, blue);
    }
    bar(cr, (0.0, top, width, HEIGHT));
    // Cairo keeps an error, and the next picture begins anew.
    let _ = cr.set_source(&sky).and_then(|()| cr.fill());
    bar(cr, (0.5, top + 0.5, width - 1.0, HEIGHT - 1.0));
    ink(cr, colours.edge);
    cr.set_line_width(1.0);
    let _ = cr.stroke();
    // The ring stays on the band at both ends of the day.
    let place = (width * light.now).clamp(RING + 1.5, (width - RING - 1.5).max(RING + 1.5));
    cr.new_path();
    cr.arc(place, middle, RING, 0.0, TAU);
    ink(cr, colours.raised);
    let _ = cr.fill_preserve();
    ink(cr, colours.text);
    cr.set_line_width(3.0);
    let _ = cr.stroke();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_day_is_bright_between_sunrise_and_sunset() {
        let usual = Light {
            rise: 0.3,
            set: 0.7,
            now: 0.5,
        };
        for (at, bright) in [
            (0.0, 0.0),
            (0.27, 0.0),
            (0.3, 0.5),
            (0.5, 1.0),
            (0.7, 0.5),
            (0.9, 0.0),
        ] {
            assert!((brightness(&usual, at) - bright).abs() < 1e-9, "{at}");
        }
        // In the far north the sun goes down after midnight.
        let north = Light {
            rise: 0.1,
            set: 0.02,
            now: 0.5,
        };
        for (at, bright) in [(0.0, 1.0), (0.06, 0.0), (0.5, 1.0), (0.99, 1.0)] {
            assert!((brightness(&north, at) - bright).abs() < 1e-9, "{at}");
        }
        let (up, down) = (
            Light {
                rise: 0.0,
                set: 1.0,
                now: 0.0,
            },
            Light::default(),
        );
        assert_eq!((brightness(&up, 0.0), brightness(&down, 0.5)), (1.0, 0.0));
    }
}
