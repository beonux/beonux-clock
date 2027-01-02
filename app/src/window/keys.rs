// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! What the keys of the window do.

use gtk::gdk::{Key, ModifierType};
use gtk::prelude::*;

use super::Window;
use crate::frame::WAYS;

impl Window {
    /// The keys that no field and no button took.
    pub(super) fn press(&self, key: Key, state: ModifierType) -> bool {
        if state.contains(ModifierType::CONTROL_MASK) {
            return self.command(key);
        }
        match (self.frame.page().as_str(), key) {
            (_, Key::F1) => {
                return WidgetExt::activate_action(&self.window, "win.guide", None).is_ok()
            }
            ("stopwatch", Key::space) => self.watch.toggle(),
            ("stopwatch", Key::l | Key::L) => self.watch.mark(),
            ("alarms", Key::Escape) => return self.alarms.leave(),
            ("timers", Key::Escape) => return self.timers.leave(),
            (page, Key::Return | Key::KP_Enter) => return self.finish(page),
            (page, _) => return self.type_on(page, key),
        }
        true
    }

    /// The keys that work on every page.
    fn command(&self, key: Key) -> bool {
        let pages = [Key::_1, Key::_2, Key::_3, Key::_4];
        if let Some(at) = pages.iter().position(|page| *page == key) {
            self.go(WAYS[at].0);
            return true;
        }
        match key {
            Key::n => self.begin("alarms"),
            Key::t => self.begin("timers"),
            Key::z if self.session.gone().is_some() => self.undo(),
            Key::w | Key::q => self.window.close(),
            _ => return false,
        }
        true
    }

    /// Return on a wheel does what the main button does.
    fn finish(&self, page: &str) -> bool {
        let maker = if page == "alarms" {
            &self.alarms.maker
        } else {
            &self.timers.maker
        };
        let is_turning = maker.is_turning();
        if is_turning {
            maker.finish();
        }
        is_turning
    }

    /// Whoever begins to type needs no click first: a letter goes to the field for a city, and a
    /// digit to the wheels. Neither takes the keys by itself: on a tablet a field would open the
    /// keyboard on the screen each time.
    fn type_on(&self, page: &str, key: Key) -> bool {
        let Some(sign) = key.to_unicode().filter(|sign| sign.is_alphanumeric()) else {
            return false;
        };
        match (page, sign.to_digit(10)) {
            ("world", _) => {
                let field = &self.world.field;
                field.grab_focus();
                field.set_text(&sign.to_string());
                field.set_position(-1);
            }
            ("alarms", Some(digit)) => self.alarms.enter(digit),
            ("timers", Some(digit)) => self.timers.enter(digit),
            _ => return false,
        }
        true
    }
}
