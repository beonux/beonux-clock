// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! The symbols of the four pages. Two of them come from the theme. It has nothing that is clearly
//! an alarm or a stopwatch, only the face of a clock, so these two are drawn here.

use std::f64::consts::TAU;

use beonux_look::symbol::known;
use gtk::cairo::{Context, LineCap, LineJoin};
use gtk::prelude::*;

/// Which one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// The world.
    World,
    /// An alarm clock with its two bells.
    Alarm,
    /// A stopwatch with its button.
    Watch,
    /// An hourglass.
    Timer,
}

/// The symbol in the colour of the text around it, `size` high.
#[must_use]
pub fn new(glyph: Glyph, size: i32) -> gtk::Widget {
    match glyph {
        Glyph::World => named("emblem-web-symbolic", size),
        Glyph::Timer => named("gnome-break-timer-symbolic", size),
        Glyph::Alarm => drawn(alarm, size),
        Glyph::Watch => drawn(watch, size),
    }
}

fn named(name: &str, size: i32) -> gtk::Widget {
    let image = gtk::Image::from_icon_name(known(name));
    image.set_pixel_size(size);
    image.set_accessible_role(gtk::AccessibleRole::Presentation);
    image.upcast()
}

fn drawn(draw: fn(&Context), size: i32) -> gtk::Widget {
    let area = gtk::DrawingArea::builder()
        .content_width(size)
        .content_height(size)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .accessible_role(gtk::AccessibleRole::Presentation)
        .build();
    area.set_draw_func(move |area, cr, width, height| {
        cr.set_source_color(&area.color());
        // Every symbol is drawn on 16 by 16, and leaves as much room at its edges as those of
        // the theme do.
        let scale = f64::from(width.min(height)) / 16.0;
        cr.scale(scale, scale);
        cr.translate(1.5, 1.5);
        cr.scale(13.0 / 16.0, 13.0 / 16.0);
        cr.set_line_width(1.5);
        cr.set_line_cap(LineCap::Round);
        cr.set_line_join(LineJoin::Round);
        draw(cr);
    });
    area.upcast()
}

/// Cairo keeps an error, and the next picture begins anew.
fn line(cr: &Context) {
    let _ = cr.stroke();
}

fn alarm(cr: &Context) {
    cr.arc(8.0, 8.75, 5.5, 0.0, TAU);
    line(cr);
    cr.move_to(8.0, 5.75);
    cr.line_to(8.0, 8.75);
    cr.line_to(10.0, 10.0);
    line(cr);
    cr.move_to(1.5, 4.0);
    cr.line_to(3.75, 1.75);
    cr.move_to(14.5, 4.0);
    cr.line_to(12.25, 1.75);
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
