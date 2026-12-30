/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  `Alarm::next` of src/alarm.rs as a model: when an alarm rings the next time.
  The search over nine days is one search here, where the code has a filter, a
  map and a search.
-/

namespace Clock.Alarm

/-- Seconds of a day. -/
def day : Int := 86400

/-- The day of the week, 0 is Monday, `weekday`. Day 0 was a Thursday. -/
def weekday (number : Int) : Int := (number + 3) % 7

/-- Whether an alarm with these days rings on a day. Without any it rings on
the first that comes. -/
def rings (days : Int → Bool) (once : Bool) (number : Int) : Bool :=
  once || days (weekday number)

/-- The first of the nine days from `today` on whose moment is after `now`. -/
def planned (moment : Int → Int) (days : Int → Bool) (once : Bool) (today now : Int) : Option Int :=
  ((List.range 9).find? fun i : Nat =>
    rings days once (today + (i : Int)) && decide (now < moment (today + (i : Int)))).map
      fun i : Nat => moment (today + (i : Int))

/-- The earlier one of two moments, if there are any. -/
def earlier : Option Int → Option Int → Option Int
  | some a, some b => some (min a b)
  | some a, none => some a
  | none, b => b

/-- `Alarm::next`. `again` is the moment after "9 minutes more". -/
def next (moment : Int → Int) (days : Int → Bool) (once on : Bool) (again : Option Int)
    (today now : Int) : Option Int :=
  if on then earlier (planned moment days once today now) (again.filter fun m => decide (now < m))
  else none

theorem planned_later (moment : Int → Int) (days : Int → Bool) (once : Bool) (today now m : Int)
    (is : planned moment days once today now = some m) : now < m := by
  unfold planned at is
  rw [Option.map_eq_some_iff] at is
  obtain ⟨i, found, rfl⟩ := is
  have := List.find?_some found
  simp at this
  exact this.2

/-- In whatever zone: the next ringing is never over and never now. -/
theorem next_later (moment : Int → Int) (days : Int → Bool) (once on : Bool) (again : Option Int)
    (today now m : Int) (is : next moment days once on again today now = some m) : now < m := by
  unfold next at is
  cases on with
  | false => simp at is
  | true =>
    simp only [ite_true] at is
    cases one : planned moment days once today now with
    | none =>
      rw [one] at is
      simp only [earlier, Option.filter_eq_some_iff] at is
      simpa using is.2
    | some a =>
      have first := planned_later _ _ _ _ _ _ one
      rw [one] at is
      cases two : again.filter fun m => decide (now < m) with
      | none =>
        rw [two] at is
        simp only [earlier, Option.some.injEq] at is
        omega
      | some b =>
        have second : now < b := by
          rw [Option.filter_eq_some_iff] at two
          simpa using two.2
        rw [two] at is
        simp only [earlier, Option.some.injEq] at is
        omega

/-- An alarm that is off never rings. -/
theorem off_never (moment : Int → Int) (days : Int → Bool) (once : Bool) (again : Option Int)
    (today now : Int) : next moment days once false again today now = none := rfl

/-- The moment of an alarm on a day, where clocks are not changed. -/
def steady (offset minute : Int) (number : Int) : Int := number * day + minute * 60 - offset

/-- An alarm that is on, and rings once or on one day of the week at least, has
a next ringing at most seven days away, where clocks are not changed. -/
theorem next_within_week (offset minute now : Int) (days : Int → Bool) (once : Bool)
    (again : Option Int) (m0 : 0 ≤ minute) (m1 : minute < 1440)
    (some_day : once = true ∨ ∃ d, 0 ≤ d ∧ d < 7 ∧ days d = true) :
    ∃ m, next (steady offset minute) days once true again ((now + offset) / day) now = some m ∧
      now < m ∧ m ≤ now + 7 * day := by
  obtain ⟨today, ht⟩ : ∃ today, today = (now + offset) / day := ⟨_, rfl⟩
  rw [← ht]
  -- One of the days from today to today in a week rings, and is in time.
  have candidate : ∃ k : Nat, k < 9 ∧ rings days once (today + (k : Int)) = true ∧
      now < steady offset minute (today + (k : Int)) ∧
      steady offset minute (today + (k : Int)) ≤ now + 7 * day := by
    have wanted : ∃ d, 0 ≤ d ∧ d < 7 ∧ (once = true ∨ days d = true) := by
      rcases some_day with yes | ⟨d, d0, d1, yes⟩
      · exact ⟨0, by omega, by omega, Or.inl yes⟩
      · exact ⟨d, d0, d1, Or.inr yes⟩
    obtain ⟨d, d0, d1, yes⟩ := wanted
    have rings_on (k : Nat) (same : weekday (today + (k : Int)) = d) :
        rings days once (today + (k : Int)) = true := by
      unfold rings
      rw [same]
      rcases yes with yes | yes <;> simp [yes]
    unfold weekday at rings_on
    obtain ⟨k, hk⟩ : ∃ k : Nat, (k : Int) = (d - (today + 3)) % 7 :=
      ⟨((d - (today + 3)) % 7).toNat, by omega⟩
    by_cases late : now < steady offset minute (today + (k : Int))
    · refine ⟨k, by omega, rings_on k (by omega), late, ?_⟩
      unfold steady day at *
      omega
    · have first : k = 0 := by
        unfold steady day at *
        omega
      refine ⟨k + 7, by omega, rings_on (k + 7) (by omega), ?_, ?_⟩
      · unfold steady day at *
        omega
      · unfold steady day at *
        omega
  obtain ⟨k, k1, on_day, after, near⟩ := candidate
  -- The search finds this one or an earlier one.
  have found : ∃ m, planned (steady offset minute) days once today now = some m ∧
      m ≤ now + 7 * day := by
    unfold planned
    cases search : (List.range 9).find? fun i : Nat => rings days once (today + (i : Int)) &&
        decide (now < steady offset minute (today + (i : Int))) with
    | none =>
      rw [List.find?_eq_none] at search
      have := search k (List.mem_range.mpr k1)
      simp [on_day, after] at this
    | some i =>
      refine ⟨_, rfl, ?_⟩
      rw [List.find?_range_eq_some] at search
      have order : i ≤ k := by
        by_cases less : k < i
        · have := search.2.2 k less
          simp [on_day, after] at this
        · omega
      unfold steady day at *
      dsimp only
      omega
  obtain ⟨m, is, most⟩ := found
  obtain ⟨n, all, less⟩ : ∃ n, next (steady offset minute) days once true again today now = some n ∧
      n ≤ m := by
    unfold next
    rw [is]
    cases again.filter fun m => decide (now < m) with
    | none => exact ⟨m, rfl, by omega⟩
    | some b => exact ⟨min m b, rfl, by omega⟩
  exact ⟨n, all, next_later _ _ _ _ _ _ _ _ all, by omega⟩

end Clock.Alarm
