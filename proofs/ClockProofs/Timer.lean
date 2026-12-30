/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  src/timer.rs as a model: how much of a timer is left.
-/

namespace Clock.Timer

/-- The longest timer, one day in milliseconds. -/
def longest : Int := 86400000

/-- Between nothing and the longest, `clamp`. -/
def clamp (value : Int) : Int := max 0 (min value longest)

inductive State where
  | runs (ends : Int)
  | paused (left : Int)

/-- `Timer::left`. -/
def left : State → Int → Int
  | .runs ends, now => clamp (ends - now)
  | .paused rest, _ => rest

/-- `Timer::is_over`. -/
def over : State → Int → Prop
  | .runs ends, now => ends ≤ now
  | .paused _, _ => False

/-- `Timer::rings`: it came to its end after the last look. -/
def rings : State → Int → Int → Prop
  | .runs ends, before, now => before < ends ∧ ends ≤ now
  | .paused _, _, _ => False

/-- `Timer::toggle`. -/
def toggle : State → Int → State
  | .runs ends, now => .paused (left (.runs ends) now)
  | .paused rest, now => .runs (now + rest)

/-- What is left never grows while time goes on. -/
theorem left_never_grows (state : State) (now later : Int) (after : now ≤ later) :
    left state later ≤ left state now := by
  cases state <;> simp only [left, clamp, longest] <;> omega

/-- It is never less than nothing and never more than a day. -/
theorem left_bounds (ends now : Int) :
    0 ≤ left (.runs ends) now ∧ left (.runs ends) now ≤ longest := by
  simp only [left, clamp, longest]
  omega

/-- Nothing is left exactly when the timer is over. -/
theorem zero_at_end (ends now : Int) : left (.runs ends) now = 0 ↔ over (.runs ends) now := by
  simp only [left, clamp, longest, over]
  omega

/-- To stand still for any time and go on again takes nothing away. -/
theorem pause_keeps_rest (ends now later : Int) :
    left (toggle (toggle (.runs ends) now) later) later = left (.runs ends) now := by
  simp only [toggle, left, clamp, longest]
  omega

/-- It rings exactly when it is over now and was not at the last look. -/
theorem rings_when_newly_over (state : State) (before now : Int) :
    rings state before now ↔ over state now ∧ ¬ over state before := by
  cases state with
  | paused rest => simp [rings, over]
  | runs ends => simp only [rings, over]; omega

/-- One more look in between changes nothing: a timer rings at one of the two
looks and never at both. So it rings once, however often the clock looks. -/
theorem rings_once (state : State) (before between now : Int)
    (first : before ≤ between) (second : between ≤ now) :
    (rings state before now ↔ rings state before between ∨ rings state between now) ∧
      ¬ (rings state before between ∧ rings state between now) := by
  cases state with
  | paused rest => simp [rings]
  | runs ends => simp only [rings]; omega

end Clock.Timer
