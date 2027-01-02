// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import BeonuxClockFFI
import Foundation

/// Pace comparison of a stopwatch round.
enum LapPace: UInt8, Equatable, Sendable {
    case between = 0
    case fastest = 1
    case slowest = 2
}

/// One recorded stopwatch round.
struct StopwatchRound: Identifiable, Equatable, Sendable {
    let id: Int
    let durationMilliseconds: Int64
    let pace: LapPace
}

/// Broken-out local calendar fields from Rust `beonux_clock::day`.
struct LocalClockFields: Equatable, Sendable {
    let year: Int64
    let month: Int64
    let day: Int64
    let weekday: UInt8
    let hour: UInt8
    let minute: UInt8
    let second: UInt8

    var clockText: String {
        String(format: "%02d:%02d:%02d", hour, minute, second)
    }

    var dateText: String {
        String(format: "%04lld-%02lld-%02lld", year, month, day)
    }
}

/// Safe Swift wrapper around Rust `BeonuxWatch`.
final class StopwatchEngine {
    private let pointer: OpaquePointer

    init() {
        guard let handle = beonux_watch_new() else {
            fatalError("beonux_watch_new returned null")
        }
        pointer = handle
    }

    deinit {
        beonux_watch_free(pointer)
    }

    var isRunning: Bool {
        beonux_watch_running(pointer)
    }

    func toggle(at nowMilliseconds: Int64) {
        beonux_watch_toggle(pointer, nowMilliseconds)
    }

    func mark(at nowMilliseconds: Int64) {
        beonux_watch_mark(pointer, nowMilliseconds)
    }

    func reset() {
        beonux_watch_reset(pointer)
    }

    func shownMilliseconds(at nowMilliseconds: Int64) -> Int64 {
        beonux_watch_shown(pointer, nowMilliseconds)
    }

    func rounds() -> [StopwatchRound] {
        let total = beonux_watch_round_count(pointer)
        var list: [StopwatchRound] = []
        list.reserveCapacity(total)
        for offset in 0..<total {
            let duration = beonux_watch_round_at(pointer, offset)
            let pace = LapPace(rawValue: beonux_watch_pace_at(pointer, offset)) ?? .between
            list.append(StopwatchRound(id: offset + 1, durationMilliseconds: duration, pace: pace))
        }
        return list
    }
}

/// Safe Swift wrapper around Rust `BeonuxTimer`.
final class CountdownEngine {
    let identifier: UInt32
    let label: String
    let totalMilliseconds: Int64
    private let pointer: OpaquePointer

    init(identifier: UInt32, label: String, lengthMilliseconds: Int64, nowMilliseconds: Int64) {
        self.identifier = identifier
        self.label = label
        self.totalMilliseconds = lengthMilliseconds
        let bytes = Array(label.utf8)
        let handle = bytes.withUnsafeBufferPointer { source in
            beonux_timer_new(identifier, source.baseAddress, source.count, lengthMilliseconds, nowMilliseconds)
        }
        guard let handle else {
            fatalError("beonux_timer_new returned null")
        }
        pointer = handle
    }

    deinit {
        beonux_timer_free(pointer)
    }

    var isRunning: Bool {
        beonux_timer_running(pointer)
    }

    func leftMilliseconds(at nowMilliseconds: Int64) -> Int64 {
        beonux_timer_left(pointer, nowMilliseconds)
    }

    func isFinished(at nowMilliseconds: Int64) -> Bool {
        beonux_timer_is_over(pointer, nowMilliseconds)
    }

    func toggle(at nowMilliseconds: Int64) {
        beonux_timer_toggle(pointer, nowMilliseconds)
    }

    func addMilliseconds(_ more: Int64, at nowMilliseconds: Int64) {
        beonux_timer_add(pointer, more, nowMilliseconds)
    }
}

/// Formatting and world-time helpers backed by `beonux-clock-ffi`.
enum ClockFormatting {
    static func hundredths(_ milliseconds: Int64) -> String {
        copyString { to, room in beonux_clock_format_hundredths(milliseconds, to, room) }
    }

    static func minutes(_ seconds: Int64) -> String {
        copyString { to, room in beonux_clock_format_minutes(seconds, to, room) }
    }

    static func cityName(for zone: String) -> String {
        let bytes = Array(zone.utf8)
        return bytes.withUnsafeBufferPointer { source in
            copyString { to, room in beonux_clock_city_name(source.baseAddress, source.count, to, room) }
        }
    }

    static func localTime(epochSeconds: Int64, offsetSeconds: Int32) -> LocalClockFields {
        let raw = beonux_clock_local_time(epochSeconds, offsetSeconds)
        return LocalClockFields(
            year: raw.year,
            month: raw.month,
            day: raw.day,
            weekday: raw.weekday,
            hour: raw.hour,
            minute: raw.minute,
            second: raw.second
        )
    }

    static func nextAlarmEpoch(
        minute: UInt16,
        daysBits: UInt8,
        enabled: Bool,
        nowSeconds: Int64,
        offsetSeconds: Int32
    ) -> Int64? {
        let next = beonux_clock_alarm_next(minute, daysBits, enabled, nowSeconds, offsetSeconds)
        return next >= 0 ? next : nil
    }

    static func escapeJSON(_ text: String) -> String {
        text
            .replacingOccurrences(of: "\\", with: "\\\\")
            .replacingOccurrences(of: "\"", with: "\\\"")
    }

    private static func copyString(_ query: (UnsafeMutablePointer<UInt8>?, Int) -> Int) -> String {
        let needed = query(nil, 0)
        if needed <= 0 { return "" }
        var buffer = [UInt8](repeating: 0, count: needed)
        _ = buffer.withUnsafeMutableBufferPointer { query($0.baseAddress, needed) }
        return String(decoding: buffer, as: UTF8.self)
    }
}
