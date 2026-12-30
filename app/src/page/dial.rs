// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The ring around the time that a timer has left.

use std::cell::Cell;
use std::f64::consts::{FRAC_PI_2, TAU};
use std::rc::Rc;

use gtk::cairo::LineCap;
use gtk::prelude::*;

use crate::parts::{ink, theme};

/// The middle of the line is so far from the middle of the ring.
const RADIUS: f64 = 89.0;
/// How thick the line is.
const LINE: f64 = 8.0;

/// The ring.
#[derive(Clone, Debug)]
pub struct Dial {
    /// The widget.
    pub all: gtk::DrawingArea,
    part: Rc<Cell<f64>>,
}

impl Default for Dial {
    fn default() -> Self {
        Self::new()
    }
}

impl Dial {
    /// A whole one.
    #[must_use]
    pub fn new() -> Self {
        let part = Rc::new(Cell::new(1.0));
        let size = (2.0 * RADIUS + LINE) as i32;
        let all = gtk::DrawingArea::builder()
            .content_width(size)
            .content_height(size)
            .halign(gtk::Align::Center)
            .accessible_role(gtk::AccessibleRole::Presentation)
            .build();
        let shown = Rc::clone(&part);
        all.set_draw_func(move |area, cr, width, height| {
            let colours = theme(area);
            let middle = (f64::from(width) / 2.0, f64::from(height) / 2.0);
            cr.set_line_cap(LineCap::Round);
            cr.set_line_width(LINE);
            cr.arc(middle.0, middle.1, RADIUS, 0.0, TAU);
            ink(cr, colours.raised);
            let _ = cr.stroke_preserve();
            cr.set_line_width(1.0);
            ink(cr, colours.edge);
            let _ = cr.stroke();
            let part = shown.get();
            if part > 0.0 {
                cr.set_line_width(LINE);
                cr.arc(
                    middle.0,
                    middle.1,
                    RADIUS,
                    -FRAC_PI_2,
                    TAU * part - FRAC_PI_2,
                );
                ink(cr, colours.accent);
                let _ = cr.stroke();
            }
        });
        Self { all, part }
    }

    /// Show that this part is left, from 0 to 1.
    pub fn show(&self, part: f64) {
        if self.part.replace(part) != part {
            self.all.queue_draw();
        }
    }
}
