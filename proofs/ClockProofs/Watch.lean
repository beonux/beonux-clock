/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  src/watch.rs as a model: the rounds of the stopwatch.
-/

namespace Clock.Watch

/-- `Watch::rounds`: each mark less the one before it, the first less `start`. -/
def rounds (start : Int) : List Int → List Int
  | [] => []
  | mark :: rest => (mark - start) :: rounds mark rest

/-- The last mark, or the start when there is none. -/
def last (start : Int) : List Int → Int
  | [] => start
  | mark :: rest => last mark rest

/-- There is one round for each mark. -/
theorem one_each (start : Int) (marks : List Int) :
    (rounds start marks).length = marks.length := by
  induction marks generalizing start with
  | nil => rfl
  | cons mark rest step => simp [rounds, step]

/-- The rounds add up to what the watch showed at the last mark. -/
theorem sum_is_last (start : Int) (marks : List Int) :
    (rounds start marks).sum = last start marks - start := by
  induction marks generalizing start with
  | nil => simp [rounds, last]
  | cons mark rest step =>
    simp only [rounds, last, List.sum_cons, step]
    omega

/-- With the round that still runs they add up to all that the watch shows. -/
theorem sum_is_shown (marks : List Int) (shown : Int) :
    (rounds 0 marks).sum + (shown - last 0 marks) = shown := by
  rw [sum_is_last]
  omega

/-- What the watch shows, `Watch::shown`, when it runs since `since`. -/
def shown (before since now : Int) : Int := before + max 0 (now - since)

/-- The watch never goes back, also when the clock of the computer does. -/
theorem shown_never_falls (before since now later : Int) (after : now ≤ later) :
    before ≤ shown before since now ∧ shown before since now ≤ shown before since later := by
  unfold shown
  omega

end Clock.Watch
