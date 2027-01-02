/-
  SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
  SPDX-License-Identifier: MIT OR Apache-2.0

  The calendar of src/day.rs, as a model: every number has one date and every
  date one number. All numbers are whole numbers without an end, where the code
  has 64 bits.
-/

namespace Clock.Day

/-- `Date` of src/day.rs. -/
structure Date where
  year : Int
  month : Int
  day : Int
  deriving DecidableEq

/-- Days from 1 March of year 0 to the first day of a year that begins in
March, for the year `e` of its 400 years. -/
def before (e : Int) : Int := 365 * e + e / 4 - e / 100

/-- `Date::number`. -/
def number (date : Date) : Int :=
  let year := date.year - (if date.month ≤ 2 then 1 else 0)
  let month := (date.month + 9) % 12
  let ofYear := (153 * month + 2) / 5 + date.day - 1
  year / 400 * 146097 + (year % 400 * 365 + year % 400 / 4 - year % 400 / 100) + ofYear - 719468

/-- The year of its 400 years, for day `c` of the cycle. -/
def ofEra (c : Int) : Int := (c - c / 1460 + c / 36524 - c / 146096) / 365

/-- The date on day `y`, counted from 1 March, of year `e` of the cycle `k`. -/
def date (k e y : Int) : Date :=
  let month := (5 * y + 2) / 153
  let calendar := if month < 10 then month + 3 else month - 9
  { year := k * 400 + e + (if calendar ≤ 2 then 1 else 0)
    month := calendar
    day := y - (153 * month + 2) / 5 + 1 }

/-- `Date::from_number`. -/
def fromNumber (number : Int) : Date :=
  let shifted := number + 719468
  let c := shifted % 146097
  date (shifted / 146097) (ofEra c) (c - before (ofEra c))

/-- Day `t` of the four years `s` of the hundred years `q` lies in this year. -/
theorem era_parts (q s t : Int) (q0 : 0 ≤ q) (q1 : q ≤ 3) (s0 : 0 ≤ s) (s1 : s ≤ 24) (t0 : 0 ≤ t)
    (t1 : t < 1461) (inside : 1461 * s + t < 36524) :
    ∃ r, 0 ≤ r ∧ r ≤ 3 ∧ ofEra (36524 * q + 1461 * s + t) = 100 * q + 4 * s + r ∧
      0 ≤ t - 365 * r ∧ t - 365 * r < 366 ∧ (t - 365 * r = 365 → r = 3 ∧ s < 24) := by
  obtain ⟨d, hd⟩ : ∃ d, d = (24 * q + s + t) / 1460 := ⟨_, rfl⟩
  have four : (36524 * q + 1461 * s + t) / 1460 = 25 * q + s + d := by omega
  have hundred : (36524 * q + 1461 * s + t) / 36524 = q := by omega
  have whole : (36524 * q + 1461 * s + t) / 146096 = 0 := by omega
  refine ⟨(t - d) / 365, by omega, by omega, ?_, by omega, by omega, by omega⟩
  unfold ofEra
  rw [four, hundred, whole]
  omega

/-- The days before year `r` of the four years `s` of the hundred years `q`. -/
theorem before_parts (q s r : Int) (s0 : 0 ≤ s) (s1 : s ≤ 24) (r0 : 0 ≤ r) (r1 : r ≤ 3) :
    before (100 * q + 4 * s + r) = 36524 * q + 1461 * s + 365 * r := by
  have four : (100 * q + 4 * s + r) / 4 = 25 * q + s := by omega
  have hundred : (100 * q + 4 * s + r) / 100 = q := by omega
  unfold before
  rw [four, hundred]
  omega

/-- Each day of the cycle is in one of its 400 years and on one of 366 days,
and day 365 is there only when the year after it has 366 days. -/
theorem era_bounds (c : Int) (low : 0 ≤ c) (high : c < 146097) :
    0 ≤ ofEra c ∧ ofEra c < 400 ∧ 0 ≤ c - before (ofEra c) ∧ c - before (ofEra c) < 366 ∧
      (c - before (ofEra c) = 365 →
        (ofEra c + 1) % 4 = 0 ∧ ((ofEra c + 1) % 100 ≠ 0 ∨ ofEra c = 399)) := by
  by_cases last : c = 146096
  · subst last
    decide
  · obtain ⟨q, hq⟩ : ∃ q, q = c / 36524 := ⟨_, rfl⟩
    obtain ⟨s, hs⟩ : ∃ s, s = (c - 36524 * q) / 1461 := ⟨_, rfl⟩
    obtain ⟨t, ht⟩ : ∃ t, t = c - 36524 * q - 1461 * s := ⟨_, rfl⟩
    have is : c = 36524 * q + 1461 * s + t := by omega
    obtain ⟨r, r0, r1, year, d0, d1, d2⟩ :=
      era_parts q s t (by omega) (by omega) (by omega) (by omega) (by omega) (by omega) (by omega)
    have days := before_parts q s r (by omega) (by omega) r0 r1
    rw [is, year, days]
    omega

/-- The number of a date that is made from its cycle, year and day. -/
theorem number_date (k e y : Int) (h0 : 0 ≤ e) (h1 : e < 400) (h2 : 0 ≤ y) (h3 : y < 366) :
    number (date k e y) = k * 146097 + before e + y - 719468 := by
  unfold number date before
  dsimp only
  have months : 0 ≤ (5 * y + 2) / 153 ∧ (5 * y + 2) / 153 < 12 := by omega
  by_cases late : (5 * y + 2) / 153 < 10
  · have after : ¬ ((5 * y + 2) / 153 + 3 ≤ 2) := by omega
    simp only [late, after, ite_true, ite_false]
    have month : ((5 * y + 2) / 153 + 3 + 9) % 12 = (5 * y + 2) / 153 := by omega
    have year : (k * 400 + e + 0 - 0) / 400 = k := by omega
    have rest : (k * 400 + e + 0 - 0) % 400 = e := by omega
    rw [month, year, rest]
    omega
  · have early : (5 * y + 2) / 153 - 9 ≤ 2 := by omega
    simp only [late, early, ite_true, ite_false]
    have month : ((5 * y + 2) / 153 - 9 + 9) % 12 = (5 * y + 2) / 153 := by omega
    have year : (k * 400 + e + 1 - 1) / 400 = k := by omega
    have rest : (k * 400 + e + 1 - 1) % 400 = e := by omega
    rw [month, year, rest]
    omega

/-- Every number comes back from its date. -/
theorem number_fromNumber (n : Int) : number (fromNumber n) = n := by
  have bounds := era_bounds ((n + 719468) % 146097) (by omega) (by omega)
  unfold fromNumber
  dsimp only
  rw [number_date _ _ _ bounds.1 bounds.2.1 bounds.2.2.1 bounds.2.2.2.1]
  omega

/-- Whether a year has 366 days, `is_leap`. -/
def leap (year : Int) : Bool := year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)

/-- How many days a month has. -/
def length (year month : Int) : Int :=
  if month = 2 then (if leap year then 29 else 28)
  else if month = 4 ∨ month = 6 ∨ month = 9 ∨ month = 11 then 30 else 31

/-- A date that is in the calendar. -/
def Right (date : Date) : Prop :=
  1 ≤ date.month ∧ date.month ≤ 12 ∧ 1 ≤ date.day ∧ date.day ≤ length date.year date.month

/-- A later year has at least 365 more days before it for each year. -/
theorem before_grows (e f : Int) (less : e ≤ f) : before e + 365 * (f - e) ≤ before f := by
  have one : e / 100 = e / 4 / 25 := by omega
  have two : f / 100 = f / 4 / 25 := by omega
  have three : e / 4 ≤ f / 4 := by omega
  unfold before
  rw [one, two]
  generalize e / 4 = a at three ⊢
  generalize f / 4 = b at three ⊢
  omega

/-- The year is found again from its number of days. -/
theorem era_found (e y : Int) (h0 : 0 ≤ e) (h1 : e < 400) (h2 : 0 ≤ y) (h3 : y < 366)
    (last : y = 365 → (e + 1) % 4 = 0 ∧ ((e + 1) % 100 ≠ 0 ∨ e = 399)) :
    ofEra (before e + y) = e := by
  have low : 0 ≤ before e + y := by unfold before; omega
  have high : before e + y < 146097 := by unfold before; omega
  have bounds := era_bounds _ low high
  generalize ofEra (before e + y) = f at bounds ⊢
  have next (g : Int) (g1 : g < 399) (leap : (g + 1) % 4 = 0 ∧ ((g + 1) % 100 ≠ 0 ∨ g = 399)) :
      before (g + 1) = before g + 366 := by
    unfold before
    omega
  have order : f < e ∨ f = e ∨ e < f := by omega
  rcases order with less | same | more
  · have grows := before_grows (f + 1) e (by omega)
    have step := before_grows f (f + 1) (by omega)
    have leap := next f (by omega) (bounds.2.2.2.2 (by omega))
    omega
  · exact same
  · have grows := before_grows (e + 1) f (by omega)
    have step := before_grows e (e + 1) (by omega)
    have leap := next e (by omega) (last (by omega))
    omega

/-- A number that is made from a cycle, a year and a day has that date. -/
theorem fromNumber_date (k e y : Int) (h0 : 0 ≤ e) (h1 : e < 400) (h2 : 0 ≤ y) (h3 : y < 366)
    (last : y = 365 → (e + 1) % 4 = 0 ∧ ((e + 1) % 100 ≠ 0 ∨ e = 399)) :
    fromNumber (k * 146097 + (before e + y) - 719468) = date k e y := by
  have low : 0 ≤ before e + y := by unfold before; omega
  have high : before e + y < 146097 := by unfold before; omega
  have cycle : (k * 146097 + (before e + y) - 719468 + 719468) / 146097 = k := by omega
  have rest : (k * 146097 + (before e + y) - 719468 + 719468) % 146097 = before e + y := by omega
  unfold fromNumber
  dsimp only
  rw [cycle, rest, era_found e y h0 h1 h2 h3 last]
  congr 1
  omega

/-- The 29th of February is there only when the year has 366 days. -/
theorem february (year day : Int) (right : day ≤ length year 2) :
    day ≤ 29 ∧ (day = 29 → year % 4 = 0 ∧ (year % 100 ≠ 0 ∨ year % 400 = 0)) := by
  unfold length at right
  by_cases is : leap year = true
  · simp only [is, ite_true] at right
    simp [leap] at is
    omega
  · simp only [is, ite_true] at right
    simp at right
    omega

/-- The number of a date, from its cycle, its year and its day. -/
theorem number_parts (year month day start of : Int)
    (hs : start = year - (if month ≤ 2 then 1 else 0))
    (ho : of = (153 * ((month + 9) % 12) + 2) / 5 + day - 1) :
    number ⟨year, month, day⟩ =
      start / 400 * 146097 + (before (start % 400) + of) - 719468 := by
  unfold number before
  dsimp only
  rw [← hs]
  omega

/-- One month of `fromNumber_number`: `m` counts from March, and `of` days of
the year are before it. -/
theorem one_month (year month day m of : Int)
    (hm : m = (month + 9) % 12) (ho : of = (153 * m + 2) / 5)
    (month_is : (5 * (of + day - 1) + 2) / 153 = m)
    (back : month = if m < 10 then m + 3 else m - 9)
    (last : of + day - 1 = 365 → year % 4 = 0 ∧ (year % 100 ≠ 0 ∨ year % 400 = 0))
    (end_is : of + day - 1 = 365 → month ≤ 2) (m1 : 0 ≤ of ∧ of + day - 1 < 366) :
    fromNumber (number ⟨year, month, day⟩) = ⟨year, month, day⟩ := by
  rw [number_parts year month day _ (of + day - 1) rfl (by rw [ho, hm])]
  by_cases early : month ≤ 2
  · simp only [early, ite_true]
    rw [fromNumber_date _ _ _ (by omega) (by omega) (by omega) (by omega) (by omega)]
    unfold date
    dsimp only
    rw [month_is, ← back, ← ho]
    simp only [early, ite_true, Date.mk.injEq]
    refine ⟨by omega, trivial, by omega⟩
  · simp only [early, ite_false]
    rw [fromNumber_date _ _ _ (by omega) (by omega) (by omega) (by omega) (by omega)]
    unfold date
    dsimp only
    rw [month_is, ← back, ← ho]
    simp only [early, ite_false, Date.mk.injEq]
    refine ⟨by omega, trivial, by omega⟩

/-- Every date of the calendar comes back from its number. -/
theorem fromNumber_number (one : Date) (right : Right one) : fromNumber (number one) = one := by
  obtain ⟨year, month, day⟩ := one
  obtain ⟨m0, m1, d0, d1⟩ := right
  dsimp only at m0 m1 d0 d1
  have months : month = 1 ∨ month = 2 ∨ month = 3 ∨ month = 4 ∨ month = 5 ∨ month = 6 ∨
      month = 7 ∨ month = 8 ∨ month = 9 ∨ month = 10 ∨ month = 11 ∨ month = 12 := by omega
  rcases months with is | is | is | is | is | is | is | is | is | is | is | is <;> subst is
  case inr.inl =>
    have ends := february year day d1
    exact one_month year 2 day 11 337 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  all_goals
    simp [length] at d1
  · exact one_month year 1 day 10 306 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 3 day 0 0 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 4 day 1 31 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 5 day 2 61 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 6 day 3 92 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 7 day 4 122 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 8 day 5 153 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 9 day 6 184 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 10 day 7 214 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 11 day 8 245 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)
  · exact one_month year 12 day 9 275 (by decide) (by decide) (by omega) (by decide)
      (by omega) (by omega) (by omega)

end Clock.Day
