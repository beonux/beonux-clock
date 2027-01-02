// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

//! Audited C ABI bridge over `beonux-clock` for the native macOS SwiftUI app.

#![deny(unsafe_code)]
#![warn(missing_docs)]

use beonux_clock::alarm::{Alarm, Days};
use beonux_clock::city;
use beonux_clock::day::{weekday, Date, SECONDS};
use beonux_clock::timer::{State, Timer};
use beonux_clock::watch::{hundredths, minutes, Pace, Watch};
use beonux_clock::zone::Zone;
use std::slice;

/// Opaque stopwatch handle owned across the C boundary.
pub struct BeonuxWatch(Watch);

/// Opaque timer handle owned across the C boundary.
pub struct BeonuxTimer(Timer);

/// Calendar date and clock time broken out for a UTC offset.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BeonuxLocalTime {
    /// Year, such as 2026.
    pub year: i64,
    /// Month from 1 to 12.
    pub month: i64,
    /// Day of the month from 1 to 31.
    pub day: i64,
    /// Weekday where 0 is Monday and 6 is Sunday.
    pub weekday: u8,
    /// Hour from 0 to 23.
    pub hour: u8,
    /// Minute from 0 to 59.
    pub minute: u8,
    /// Second from 0 to 59.
    pub second: u8,
}

#[allow(unsafe_code)]
fn read_bytes<'a>(pointer: *const u8, length: usize) -> &'a [u8] {
    if pointer.is_null() || length == 0 {
        return &[];
    }
    // SAFETY: Caller supplies a valid readable buffer of `length` bytes for this call.
    unsafe { slice::from_raw_parts(pointer, length) }
}

#[allow(unsafe_code)]
fn copy_bytes(source: &[u8], to: *mut u8, room: usize) -> usize {
    if !to.is_null() && room > 0 {
        let count = source.len().min(room);
        // SAFETY: Caller supplies a valid writable buffer of `room` bytes.
        let target = unsafe { slice::from_raw_parts_mut(to, count) };
        target.copy_from_slice(&source[..count]);
    }
    source.len()
}

#[allow(unsafe_code)]
fn watch_ref<'a>(watch: *const BeonuxWatch) -> Option<&'a Watch> {
    // SAFETY: Caller passes null or a live pointer returned by `beonux_watch_new`.
    unsafe { watch.as_ref().map(|inner| &inner.0) }
}

#[allow(unsafe_code)]
fn watch_mut<'a>(watch: *mut BeonuxWatch) -> Option<&'a mut Watch> {
    // SAFETY: Caller passes null or an exclusively borrowed pointer from `beonux_watch_new`.
    unsafe { watch.as_mut().map(|inner| &mut inner.0) }
}

#[allow(unsafe_code)]
fn timer_ref<'a>(timer: *const BeonuxTimer) -> Option<&'a Timer> {
    // SAFETY: Caller passes null or a live pointer returned by `beonux_timer_new`.
    unsafe { timer.as_ref().map(|inner| &inner.0) }
}

#[allow(unsafe_code)]
fn timer_mut<'a>(timer: *mut BeonuxTimer) -> Option<&'a mut Timer> {
    // SAFETY: Caller passes null or an exclusively borrowed pointer from `beonux_timer_new`.
    unsafe { timer.as_mut().map(|inner| &mut inner.0) }
}

#[allow(unsafe_code)]
fn drop_boxed<T>(pointer: *mut T) {
    if !pointer.is_null() {
        // SAFETY: Pointer was allocated via `Box::into_raw` by this library.
        unsafe { drop(Box::from_raw(pointer)) };
    }
}

/// Create a new stopwatch at zero.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_new() -> *mut BeonuxWatch {
    Box::into_raw(Box::new(BeonuxWatch(Watch::default())))
}

/// Free a stopwatch created by `beonux_watch_new`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_free(watch: *mut BeonuxWatch) {
    drop_boxed(watch);
}

/// Start or stop the stopwatch at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_toggle(watch: *mut BeonuxWatch, now_ms: i64) {
    if let Some(inner) = watch_mut(watch) {
        inner.toggle(now_ms);
    }
}

/// Record a lap mark at `now_ms` while running.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_mark(watch: *mut BeonuxWatch, now_ms: i64) {
    if let Some(inner) = watch_mut(watch) {
        inner.mark(now_ms);
    }
}

/// Reset the stopwatch to zero and clear all rounds.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_reset(watch: *mut BeonuxWatch) {
    if let Some(inner) = watch_mut(watch) {
        inner.reset();
    }
}

/// Elapsed milliseconds shown at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_shown(watch: *const BeonuxWatch, now_ms: i64) -> i64 {
    watch_ref(watch).map_or(0, |inner| inner.shown(now_ms))
}

/// Whether the stopwatch is currently running.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_running(watch: *const BeonuxWatch) -> bool {
    watch_ref(watch).is_some_and(|inner| inner.since.is_some())
}

/// Number of recorded rounds.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_round_count(watch: *const BeonuxWatch) -> usize {
    watch_ref(watch).map_or(0, |inner| inner.marks.len())
}

/// Duration in milliseconds of the round at `index`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_round_at(watch: *const BeonuxWatch, index: usize) -> i64 {
    watch_ref(watch)
        .and_then(|inner| inner.rounds().get(index).copied())
        .unwrap_or(0)
}

/// Pace classification of the round at `index` (`0` between, `1` fastest, `2` slowest).
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_watch_pace_at(watch: *const BeonuxWatch, index: usize) -> u8 {
    watch_ref(watch)
        .and_then(|inner| inner.paces().get(index).copied())
        .map_or(0, |pace| match pace {
            Pace::Between => 0,
            Pace::Fastest => 1,
            Pace::Slowest => 2,
        })
}

/// Create a new running timer of `length_ms` starting at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_new(
    id: u32,
    name: *const u8,
    name_len: usize,
    length_ms: i64,
    now_ms: i64,
) -> *mut BeonuxTimer {
    let label = String::from_utf8_lossy(read_bytes(name, name_len)).into_owned();
    Box::into_raw(Box::new(BeonuxTimer(Timer::new(
        id, label, length_ms, now_ms,
    ))))
}

/// Free a timer created by `beonux_timer_new`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_free(timer: *mut BeonuxTimer) {
    drop_boxed(timer);
}

/// Remaining milliseconds at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_left(timer: *const BeonuxTimer, now_ms: i64) -> i64 {
    timer_ref(timer).map_or(0, |inner| inner.left(now_ms))
}

/// Whether the timer is running and has reached zero at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_is_over(timer: *const BeonuxTimer, now_ms: i64) -> bool {
    timer_ref(timer).is_some_and(|inner| inner.is_over(now_ms))
}

/// Whether the timer is running.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_running(timer: *const BeonuxTimer) -> bool {
    timer_ref(timer).is_some_and(|inner| matches!(inner.state, State::Runs(_)))
}

/// Pause or resume the timer at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_toggle(timer: *mut BeonuxTimer, now_ms: i64) {
    if let Some(inner) = timer_mut(timer) {
        inner.toggle(now_ms);
    }
}

/// Add `more_ms` to the timer at `now_ms`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_timer_add(timer: *mut BeonuxTimer, more_ms: i64, now_ms: i64) {
    if let Some(inner) = timer_mut(timer) {
        inner.add(more_ms, now_ms);
    }
}

/// Format milliseconds as `MM:SS.HH` (or `H:MM:SS.HH`).
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_clock_format_hundredths(ms: i64, to: *mut u8, room: usize) -> usize {
    copy_bytes(hundredths(ms).as_bytes(), to, room)
}

/// Format seconds as `MM:SS` (or `H:MM:SS`).
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_clock_format_minutes(seconds: i64, to: *mut u8, room: usize) -> usize {
    copy_bytes(minutes(seconds).as_bytes(), to, room)
}

/// Return the display city name for an IANA zone string such as `America/New_York`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_clock_city_name(
    zone: *const u8,
    len: usize,
    to: *mut u8,
    room: usize,
) -> usize {
    let text = String::from_utf8_lossy(read_bytes(zone, len));
    copy_bytes(city::name(&text).as_bytes(), to, room)
}

/// Break an epoch timestamp into local calendar fields for a fixed UTC `offset_seconds`.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_clock_local_time(
    epoch_seconds: i64,
    offset_seconds: i32,
) -> BeonuxLocalTime {
    let local = epoch_seconds.saturating_add(i64::from(offset_seconds));
    let day_number = local.div_euclid(SECONDS);
    let of_day = local.rem_euclid(SECONDS);
    let date = Date::from_number(day_number);
    BeonuxLocalTime {
        year: date.year,
        month: date.month,
        day: date.day,
        weekday: weekday(day_number),
        hour: (of_day / 3600) as u8,
        minute: ((of_day % 3600) / 60) as u8,
        second: (of_day % 60) as u8,
    }
}

/// Compute the next ring epoch second for an alarm in a fixed UTC offset zone, or `-1` if off.
#[allow(unsafe_code)]
#[no_mangle]
pub extern "C" fn beonux_clock_alarm_next(
    minute: u16,
    days_bits: u8,
    on: bool,
    now_seconds: i64,
    offset_seconds: i32,
) -> i64 {
    let alarm = Alarm {
        id: 1,
        minute: minute % 1440,
        days: Days::from_bits(days_bits),
        on,
        name: String::new(),
        sound: String::new(),
        again: None,
    };
    let zone = fixed_zone(offset_seconds);
    alarm.next(now_seconds, &zone).unwrap_or(-1)
}

fn fixed_zone(offset_seconds: i32) -> Zone {
    // POSIX TZ sign is inverted: UTC+01:00 is "UTC-01:00:00".
    let sign = if offset_seconds >= 0 { '-' } else { '+' };
    let total = i64::from(offset_seconds).abs();
    let hours = total / 3600;
    let mins = (total % 3600) / 60;
    let secs = total % 60;
    let rule = format!("UTC{sign}{hours:02}:{mins:02}:{secs:02}");
    Zone::from_rule(&rule).unwrap_or_else(Zone::universal)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read_utf8(fill: impl Fn(*mut u8, usize) -> usize) -> String {
        let len = fill(std::ptr::null_mut(), 0);
        let mut buffer = vec![0u8; len];
        assert_eq!(fill(buffer.as_mut_ptr(), buffer.len()), len);
        String::from_utf8(buffer).unwrap()
    }

    #[test]
    fn stopwatch_rounds_and_null_guards_cross_the_boundary() {
        beonux_watch_free(std::ptr::null_mut());
        beonux_watch_toggle(std::ptr::null_mut(), 0);
        beonux_watch_mark(std::ptr::null_mut(), 0);
        beonux_watch_reset(std::ptr::null_mut());
        assert_eq!(beonux_watch_shown(std::ptr::null(), 0), 0);
        assert!(!beonux_watch_running(std::ptr::null()));
        assert_eq!(beonux_watch_round_count(std::ptr::null()), 0);
        assert_eq!(beonux_watch_round_at(std::ptr::null(), 0), 0);
        assert_eq!(beonux_watch_pace_at(std::ptr::null(), 0), 0);

        let watch = beonux_watch_new();
        assert!(!beonux_watch_running(watch));
        beonux_watch_toggle(watch, 1000);
        assert!(beonux_watch_running(watch));
        beonux_watch_mark(watch, 2000);
        beonux_watch_mark(watch, 5000);
        beonux_watch_mark(watch, 7000);
        assert_eq!(beonux_watch_shown(watch, 7500), 6500);
        assert_eq!(beonux_watch_round_count(watch), 3);
        assert_eq!(beonux_watch_round_at(watch, 0), 1000);
        assert_eq!(beonux_watch_round_at(watch, 1), 3000);
        assert_eq!(beonux_watch_round_at(watch, 2), 2000);
        assert_eq!(beonux_watch_pace_at(watch, 0), 1);
        assert_eq!(beonux_watch_pace_at(watch, 1), 2);
        assert_eq!(beonux_watch_pace_at(watch, 2), 0);
        beonux_watch_reset(watch);
        assert_eq!(beonux_watch_round_count(watch), 0);
        beonux_watch_free(watch);
    }

    #[test]
    fn timer_formatting_city_and_alarm_cross_the_boundary() {
        beonux_timer_free(std::ptr::null_mut());
        beonux_timer_toggle(std::ptr::null_mut(), 0);
        beonux_timer_add(std::ptr::null_mut(), 1000, 0);
        assert_eq!(beonux_timer_left(std::ptr::null(), 0), 0);
        assert!(!beonux_timer_is_over(std::ptr::null(), 0));
        assert!(!beonux_timer_running(std::ptr::null()));

        let timer = beonux_timer_new(1, b"Tea".as_ptr(), 3, 60_000, 10_000);
        assert!(beonux_timer_running(timer));
        assert_eq!(beonux_timer_left(timer, 25_000), 45_000);
        assert!(!beonux_timer_is_over(timer, 25_000));
        beonux_timer_toggle(timer, 25_000);
        assert!(!beonux_timer_running(timer));
        beonux_timer_add(timer, 15_000, 30_000);
        assert_eq!(beonux_timer_left(timer, 30_000), 60_000);
        beonux_timer_toggle(timer, 30_000);
        assert!(beonux_timer_is_over(timer, 95_000));
        beonux_timer_free(timer);

        assert_eq!(
            read_utf8(|to, room| beonux_clock_format_hundredths(207_469, to, room)),
            "03:27.46"
        );
        assert_eq!(
            read_utf8(|to, room| beonux_clock_format_minutes(3723, to, room)),
            "1:02:03"
        );
        assert_eq!(
            read_utf8(|to, room| beonux_clock_city_name(
                b"America/New_York".as_ptr(),
                16,
                to,
                room
            )),
            "New York"
        );
        assert_eq!(
            read_utf8(|to, room| beonux_clock_city_name(std::ptr::null(), 0, to, room)),
            ""
        );

        let local = beonux_clock_local_time(0, 3600);
        assert_eq!(local.year, 1970);
        assert_eq!(local.month, 1);
        assert_eq!(local.day, 1);
        assert_eq!(local.hour, 1);
        assert_eq!(local.minute, 0);
        assert_eq!(local.second, 0);

        assert_eq!(beonux_clock_alarm_next(450, 0, false, 0, 0), -1);
        assert_eq!(beonux_clock_alarm_next(450, 0, true, 0, 0), 450 * 60);
        assert_eq!(beonux_clock_alarm_next(450, 0, true, 0, -3600), 510 * 60);
    }
}
