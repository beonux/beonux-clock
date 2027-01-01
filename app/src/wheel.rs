// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! A wheel with numbers, as a person knows it from a suitcase. It turns under a finger, with the
//! wheel of a mouse, by a press on a number and with the keys.

use std::cell::{Cell, RefCell};
use std::f64::consts::FRAC_PI_2;
use std::rc::Rc;

use gtk::accessible::Property;
use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{gdk, glib, graphene};

use crate::parts::theme;

/// The numbers in the middle are so far from each other.
pub const ROW: f64 = 34.0;
/// How large the wheel is, from its middle to its edge.
const RADIUS: f64 = 89.0;
/// So much of it can be seen: five numbers, and not those at the edge that nobody can read.
const HEIGHT: i32 = 144;
/// So many numbers above and below the chosen one come into view while it turns.
const MOST: i64 = 3;
/// So far from its word does a number end.
const NEAR: f64 = 8.0;
/// What a finger moves by less than this is a press.
const PRESS: f64 = 5.0;

/// What hears that the number is another one.
type Heard = Rc<dyn Fn()>;

mod imp {
    use super::*;

    /// See [`super::Wheel`].
    #[derive(Default)]
    pub struct Wheel {
        /// So many numbers, from 0 on.
        pub(super) count: Cell<u32>,
        /// Each number has two digits.
        pub(super) is_wide: Cell<bool>,
        /// The number that is chosen.
        pub(super) value: Cell<u32>,
        /// How many numbers the wheel still has to turn until the chosen one stands in the middle.
        pub(super) rest: Cell<f64>,
        /// The chosen number when a finger came, and where it came.
        pub(super) begun: Cell<(u32, f64)>,
        /// What was typed so far, while another digit can follow.
        pub(super) typed: Cell<Option<u32>>,
        /// The wheel that gets the keys when nothing more can follow here.
        pub(super) next: glib::WeakRef<super::Wheel>,
        pub(super) turns: Cell<bool>,
        /// Whether the wheel was drawn an odd number of times.
        pub(super) is_odd: Cell<bool>,
        pub(super) heard: RefCell<Vec<Heard>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for Wheel {
        const NAME: &'static str = "BeonuxClockWheel";
        type Type = super::Wheel;
        type ParentType = gtk::Widget;
    }

    impl ObjectImpl for Wheel {}
    impl WidgetImpl for Wheel {
        fn measure(&self, way: gtk::Orientation, _: i32) -> (i32, i32, i32, i32) {
            // A finger needs 44, and beside large words in a narrow window there is no more.
            match way {
                gtk::Orientation::Horizontal => (44, 55, -1, -1),
                _ => (HEIGHT, HEIGHT, -1, -1),
            }
        }

        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            self.obj().cover(snapshot);
            self.obj().paint(snapshot);
        }
    }
}

glib::wrapper! {
    /// The wheel.
    pub struct Wheel(ObjectSubclass<imp::Wheel>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

/// Where a number stands that is so many numbers from the middle: how far below it in pixels,
/// and how high it looks, as a part of its height. Nothing for one on the back of the wheel.
#[must_use]
pub fn place(steps: f64) -> Option<(f64, f64)> {
    let turn = steps * ROW / RADIUS;
    (turn.abs() < FRAC_PI_2).then(|| (RADIUS * turn.sin(), turn.cos()))
}

/// The number that is so many steps from another one. After the last comes the first.
#[must_use]
pub fn step(value: u32, steps: i64, count: u32) -> u32 {
    let sum = i64::from(value) + steps;
    sum.rem_euclid(i64::from(count.max(1))) as u32
}

impl Wheel {
    /// So many numbers from 0 on. `name` is for a person who does not see it.
    #[must_use]
    pub fn new(count: u32, is_wide: bool, name: &str) -> Self {
        let wheel: Self = glib::Object::builder()
            .property("css-name", "wheel")
            .property("accessible-role", gtk::AccessibleRole::SpinButton)
            .property("focusable", true)
            .property("overflow", gtk::Overflow::Hidden)
            .build();
        wheel.imp().count.set(count);
        wheel.imp().is_wide.set(is_wide);
        wheel.update_property(&[
            Property::Label(name),
            Property::ValueMin(0.0),
            Property::ValueMax(f64::from(count) - 1.0),
        ]);
        wheel.tell();
        wheel.hear_a_finger();
        wheel.hear_a_mouse();
        wheel.hear_keys();
        wheel
    }

    /// The chosen number.
    #[must_use]
    pub fn value(&self) -> u32 {
        self.imp().value.get()
    }

    /// Choose a number at once.
    pub fn set(&self, value: u32) {
        let own = self.imp();
        own.rest.set(0.0);
        if own.value.replace(step(value, 0, own.count.get())) != value {
            self.tell();
        }
        self.queue_draw();
    }

    /// Turn it by so many numbers.
    pub fn turn(&self, steps: i64) {
        let own = self.imp();
        if steps == 0 {
            return;
        }
        own.value.set(step(own.value.get(), steps, own.count.get()));
        own.rest.set(own.rest.get() + steps as f64);
        self.tell();
        self.roll();
    }

    /// Hear each change.
    pub fn connect_changed(&self, heard: impl Fn() + 'static) {
        self.imp().heard.borrow_mut().push(Rc::new(heard));
    }

    fn tell(&self) {
        let value = self.value();
        self.update_property(&[
            Property::ValueNow(value.into()),
            Property::ValueText(&self.text(value)),
        ]);
        let heard = self.imp().heard.borrow().clone();
        heard.iter().for_each(|heard| heard());
    }

    fn text(&self, value: u32) -> String {
        if self.imp().is_wide.get() {
            format!("{value:02}")
        } else {
            value.to_string()
        }
    }

    /// Turn until the chosen number stands in the middle.
    fn roll(&self) {
        let is_calm = !self.settings().is_gtk_enable_animations();
        if is_calm {
            self.imp().rest.set(0.0);
        }
        self.queue_draw();
        if is_calm || self.imp().turns.replace(true) {
            return;
        }
        self.add_tick_callback(|own, _| {
            let rest = own.imp().rest.get() * 0.618;
            let is_there = rest.abs() < 0.01;
            own.imp().rest.set(if is_there { 0.0 } else { rest });
            own.queue_draw();
            own.imp().turns.set(!is_there);
            if is_there {
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    /// A finger turns it, and a press on a number chooses it.
    fn hear_a_finger(&self) {
        let drag = gtk::GestureDrag::new();
        let own = self.downgrade();
        drag.connect_drag_begin(move |drag, _, start| {
            // Nothing else may move under this finger.
            drag.set_state(gtk::EventSequenceState::Claimed);
            own.upgrade().iter().for_each(|own| {
                own.grab_focus();
                own.imp().begun.set((own.value(), start));
            });
        });
        let own = self.downgrade();
        drag.connect_drag_update(move |_, _, down| {
            own.upgrade().iter().for_each(|own| own.pull(down));
        });
        let own = self.downgrade();
        drag.connect_drag_end(move |_, _, down| {
            own.upgrade().iter().for_each(|own| own.leave(down));
        });
        self.add_controller(drag);
    }

    /// So does the wheel of a mouse, one number at a time.
    fn hear_a_mouse(&self) {
        let flags =
            gtk::EventControllerScrollFlags::VERTICAL | gtk::EventControllerScrollFlags::DISCRETE;
        let scroll = gtk::EventControllerScroll::new(flags);
        let own = self.downgrade();
        scroll.connect_scroll(move |_, _, down| {
            own.upgrade().iter().for_each(|own| own.turn(down as i64));
            glib::Propagation::Stop
        });
        self.add_controller(scroll);
    }

    fn hear_keys(&self) {
        let keys = gtk::EventControllerKey::new();
        let own = self.downgrade();
        keys.connect_key_pressed(move |_, key, _, state| {
            let is_plain = !state.contains(gdk::ModifierType::CONTROL_MASK);
            let own = own.upgrade().filter(|_| is_plain);
            if own.is_some_and(|own| own.press(key)) {
                glib::Propagation::Stop
            } else {
                glib::Propagation::Proceed
            }
        });
        self.add_controller(keys);
        // Whoever comes back begins a new number.
        let focus = gtk::EventControllerFocus::new();
        let own = self.downgrade();
        focus.connect_enter(move |_| {
            own.upgrade()
                .iter()
                .for_each(|own| own.imp().typed.set(None));
        });
        self.add_controller(focus);
    }

    /// A finger has moved the wheel so many pixels down since it came.
    fn pull(&self, down: f64) {
        let own = self.imp();
        let steps = -down / ROW;
        let value = step(own.begun.get().0, steps.round() as i64, own.count.get());
        let is_new = own.value.replace(value) != value;
        own.rest.set(steps.round() - steps);
        if is_new {
            self.tell();
        }
        self.queue_draw();
    }

    /// The finger is gone. If it did not move, it pressed on a number.
    fn leave(&self, down: f64) {
        if down.abs() >= PRESS {
            self.roll();
            return;
        }
        let from = self.imp().begun.get().1 - f64::from(self.height()) / 2.0;
        let near = |steps: &i64| {
            let place = place(*steps as f64).map_or(f64::MAX, |place| place.0);
            (place - from).abs()
        };
        let all = -MOST..=MOST;
        self.turn(
            all.min_by(|a, b| near(a).total_cmp(&near(b)))
                .unwrap_or_default(),
        );
    }

    fn press(&self, key: gdk::Key) -> bool {
        match key {
            gdk::Key::Up => self.turn(1),
            gdk::Key::Down => self.turn(-1),
            _ => {
                return key
                    .to_unicode()
                    .and_then(|sign| sign.to_digit(10))
                    .map(|digit| self.enter(digit))
                    .is_some()
            }
        }
        true
    }

    /// When this wheel has all its digits, that one takes the next.
    pub fn lead_to(&self, next: &Self) {
        self.imp().next.set(Some(next));
    }

    /// A digit follows the one before, as long as there is such a number.
    pub fn enter(&self, digit: u32) {
        let (own, count) = (self.imp(), self.imp().count.get());
        let long = own.typed.get().map(|before| before * 10 + digit);
        let long = long.filter(|long| *long < count);
        let value = long.unwrap_or(digit);
        let can_follow = long.is_none() && digit * 10 < count;
        own.typed.set(can_follow.then_some(value));
        self.set(value);
        if !can_follow {
            own.next.upgrade().iter().for_each(|next| {
                next.grab_focus();
            });
        }
    }

    /// Where the numbers end: in the middle, or near the word that follows them.
    fn end(&self, width: f64) -> f64 {
        let whole = f64::from(self.width());
        if self.imp().is_wide.get() {
            (whole + width) / 2.0
        } else {
            whole - NEAR
        }
    }

    /// A sheet that nobody sees, over all of the wheel and each time another one. GTK draws again
    /// only where something changed. Around letters that are squeezed that is a little too small,
    /// so a line of the last number stayed.
    fn cover(&self, snapshot: &gtk::Snapshot) {
        let is_odd = !self.imp().is_odd.get();
        self.imp().is_odd.set(is_odd);
        let sheet = gdk::RGBA::new(0.0, 0.0, 0.0, if is_odd { 0.0005 } else { 0.001 });
        let all = graphene::Rect::new(0.0, 0.0, self.width() as f32, self.height() as f32);
        snapshot.append_color(&sheet, &all);
    }

    fn paint(&self, snapshot: &gtk::Snapshot) {
        let own = self.imp();
        let middle = f64::from(self.height()) / 2.0;
        let quiet = gdk::RGBA::parse(theme(self).quiet).unwrap_or(self.color());
        for steps in -MOST..=MOST {
            let far = steps as f64 + own.rest.get().clamp(-(MOST as f64), MOST as f64);
            let Some((down, high)) = place(far) else {
                continue;
            };
            let layout = self.create_pango_layout(Some(&self.text(step(
                own.value.get(),
                steps,
                own.count.get(),
            ))));
            let (width, height) = layout.pixel_size();
            let colour = if far.abs() < 0.5 { self.color() } else { quiet };
            snapshot.save();
            snapshot.translate(&graphene::Point::new(
                self.end(width.into()) as f32,
                (middle + down) as f32,
            ));
            snapshot.scale(1.0, high as f32);
            snapshot.translate(&graphene::Point::new(-width as f32, -height as f32 / 2.0));
            snapshot.append_layout(&layout, &colour);
            snapshot.restore();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_numbers_go_round() {
        assert_eq!(
            [step(0, -1, 60), step(59, 1, 60), step(5, 130, 60)],
            [59, 0, 15]
        );
        assert_eq!(step(7, 1, 0), 0, "a wheel without numbers stands still");
    }

    #[test]
    fn a_number_turns_away_from_the_middle() {
        assert_eq!(place(0.0), Some((0.0, 1.0)));
        let seen: Vec<_> = (0..=4)
            .filter_map(|steps| place(f64::from(steps)))
            .collect();
        assert!(seen
            .windows(2)
            .all(|two| two[0].0 < two[1].0 && two[0].1 > two[1].1));
        assert!(place(-1.0).unwrap().0 < 0.0 && place(5.0).is_none());
        // One number is the lesser part of the golden ratio further round the wheel.
        assert!((ROW / RADIUS - 0.382).abs() < 0.001);
    }
}
