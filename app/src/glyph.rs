// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The four symbols of the pages. They are drawn here, so that they look the
//! same with every icon theme.

use std::f64::consts::TAU;

use gtk::cairo::{Context, LineCap, LineJoin};
use gtk::prelude::*;

/// Which one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// The world.
    Globe,
    /// A clock.
    Alarm,
    /// An hourglass.
    Hourglass,
    /// A stopwatch.
    Watch,
}

/// The symbol in the colour of the text around it, `size` high.
#[must_use]
pub fn new(glyph: Glyph, size: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    area.set_draw_func(move |area, cr, width, height| {
        cr.set_source_color(&area.color());
        // Every symbol is drawn on 16 by 16.
        let scale = f64::from(width.min(height)) / 16.0;
        cr.scale(scale, scale);
        draw(cr, glyph);
    });
    area
}

/// Cairo keeps an error, and the next picture begins anew.
fn line(cr: &Context) {
    let _ = cr.stroke();
}

fn draw(cr: &Context, glyph: Glyph) {
    cr.set_line_width(1.5);
    cr.set_line_cap(LineCap::Round);
    cr.set_line_join(LineJoin::Round);
    cr.new_path();
    match glyph {
        Glyph::Globe => globe(cr),
        Glyph::Alarm => alarm(cr),
        Glyph::Hourglass => hourglass(cr),
        Glyph::Watch => watch(cr),
    }
}

fn globe(cr: &Context) {
    cr.arc(8.0, 8.0, 6.25, 0.0, TAU);
    line(cr);
    cr.move_to(1.75, 8.0);
    cr.line_to(14.25, 8.0);
    line(cr);
    let _ = cr.save();
    cr.translate(8.0, 8.0);
    cr.scale(0.45, 1.0);
    cr.arc(0.0, 0.0, 6.25, 0.0, TAU);
    // Back to an even scale, so that the line has one width everywhere.
    let _ = cr.restore();
    line(cr);
}

fn alarm(cr: &Context) {
    cr.arc(8.0, 8.0, 6.25, 0.0, TAU);
    line(cr);
    cr.move_to(8.0, 4.5);
    cr.line_to(8.0, 8.0);
    cr.line_to(10.25, 9.25);
    line(cr);
}

fn hourglass(cr: &Context) {
    for edge in [1.75, 14.25] {
        cr.move_to(3.5, edge);
        cr.line_to(12.5, edge);
    }
    line(cr);
    for side in [4.75, 11.25] {
        cr.move_to(side, 2.0);
        cr.curve_to(side, 6.0, 8.0, 6.5, 8.0, 8.0);
        cr.curve_to(8.0, 9.5, side, 10.0, side, 14.0);
    }
    line(cr);
}

fn watch(cr: &Context) {
    cr.arc(8.0, 9.0, 5.75, 0.0, TAU);
    line(cr);
    cr.move_to(8.0, 9.0);
    cr.line_to(8.0, 6.0);
    cr.move_to(6.25, 1.25);
    cr.line_to(9.75, 1.25);
    cr.move_to(12.6, 3.4);
    cr.line_to(13.6, 4.4);
    line(cr);
}
