/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  `Zone::at` of src/zone.rs as a model: which change of the clocks counts at a
  moment. The changes of a zone stand in their order, which `Zone::read` checks.
-/

namespace Clock.Zone

/-- A change: from this moment on clocks have this offset. -/
structure Change where
  moment : Int
  offset : Int

/-- How many changes at the beginning are not after `now`, `partition_point`. -/
def passed (changes : List Change) (now : Int) : Nat :=
  (changes.takeWhile (·.moment ≤ now)).length

/-- In the order of time, without two at one moment. -/
def Ordered (changes : List Change) : Prop :=
  changes.Pairwise (·.moment < ·.moment)

/-- A change is counted exactly when it is not after `now`. -/
theorem counted_iff (changes : List Change) (now : Int) (ordered : Ordered changes)
    (i : Nat) (inside : i < changes.length) :
    i < passed changes now ↔ changes[i].moment ≤ now := by
  induction changes generalizing i with
  | nil => simp at inside
  | cons first rest step =>
    unfold Ordered at ordered
    rw [List.pairwise_cons] at ordered
    unfold passed at step ⊢
    by_cases early : first.moment ≤ now
    · simp only [List.takeWhile_cons, early, decide_true, ite_true, List.length_cons]
      cases i with
      | zero => simp [early]
      | succ j =>
        have := step ordered.2 j (by simpa using inside)
        simpa using this
    · simp only [List.takeWhile_cons, early, decide_false]
      cases i with
      | zero => simp [early]
      | succ j =>
        have later := ordered.1 (rest[j]'(by simpa using inside)) (List.getElem_mem _)
        simp
        omega

/-- What clocks show at `now`: the offset of the last change that is counted,
or the first one of the zone when there was none. -/
def offset (first : Int) (changes : List Change) (now : Int) : Int :=
  match changes[passed changes now - 1]? with
  | some change => if passed changes now = 0 then first else change.offset
  | none => first

theorem passed_le (changes : List Change) (now : Int) : passed changes now ≤ changes.length :=
  (List.takeWhile_sublist _).length_le

/-- If any change is not after `now`, the offset is that of the last one of
them: every change after it is later than `now`. -/
theorem last_change_counts (first : Int) (changes : List Change) (now : Int)
    (ordered : Ordered changes) (some_passed : 0 < passed changes now) :
    ∃ i, ∃ inside : i < changes.length,
      changes[i].moment ≤ now ∧ offset first changes now = changes[i].offset ∧
        ∀ j, ∀ inside : j < changes.length, i < j → now < changes[j].moment := by
  have most := passed_le changes now
  have inside : passed changes now - 1 < changes.length := by omega
  refine ⟨passed changes now - 1, inside, ?_, ?_, ?_⟩
  · exact (counted_iff changes now ordered _ inside).mp (by omega)
  · unfold offset
    rw [List.getElem?_eq_getElem inside]
    simp only []
    rw [ite_eq_right_of_eq_false]
    simp
    omega
  · intro j within after
    have not_counted := mt (counted_iff changes now ordered j within).mpr (by omega)
    omega

/-- Before the first change clocks show what the zone begins with. -/
theorem before_all (first : Int) (changes : List Change) (now : Int)
    (none_passed : passed changes now = 0) : offset first changes now = first := by
  unfold offset
  split <;> simp [none_passed]

end Clock.Zone
