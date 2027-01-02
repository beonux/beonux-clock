// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import Foundation

/// Active section of the Beonux Clock window.
enum ClockSection: String, CaseIterable, Identifiable {
    case world = "World"
    case alarms = "Alarms"
    case timers = "Timers"
    case stopwatch = "Stopwatch"

    var id: String { rawValue }
}

/// One city row in the world clock list.
struct WorldCityItem: Identifiable, Equatable {
    let id: String
    let zoneIdentifier: String
    let cityName: String
    let clockText: String
    let dateText: String
    let offsetLabel: String
}

/// One alarm item in the alarms list.
struct AlarmItem: Identifiable, Equatable {
    let id: UInt32
    var label: String
    var minute: UInt16
    var daysBits: UInt8
    var enabled: Bool
    var snoozedUntilSeconds: Int64?

    var timeText: String {
        String(format: "%02d:%02d", minute / 60, minute % 60)
    }
}

/// Snapshot of one countdown timer.
struct TimerItem: Identifiable, Equatable {
    let id: UInt32
    let label: String
    let remainingText: String
    let progress: Double
    let isRunning: Bool
    let isFinished: Bool
}

/// Window state and headless CLI logic for the native macOS Beonux Clock.
@MainActor
final class ClockModel: ObservableObject {
    @Published var section: ClockSection = .world
    @Published var showAppMenu: Bool = false
    @Published var cityQuery: String = ""
    @Published var newAlarmHour: Int = 7
    @Published var newAlarmMinute: Int = 30
    @Published var newAlarmLabel: String = ""
    @Published var customTimerMinutes: Int = 5
    @Published var customTimerSeconds: Int = 0
    @Published var customTimerLabel: String = ""
    @Published private(set) var activeAlert: String?
    @Published private(set) var worldCities: [WorldCityItem] = []
    @Published private(set) var alarms: [AlarmItem] = []
    @Published private(set) var timers: [TimerItem] = []
    @Published private(set) var stopwatchText: String = "00:00.00"
    @Published private(set) var stopwatchRunning: Bool = false
    @Published private(set) var stopwatchRounds: [StopwatchRound] = []

    private var zoneIdentifiers: [String] = [
        "UTC",
        "Europe/London",
        "Europe/Paris",
        "America/New_York",
        "Asia/Tokyo",
    ]
    private let stopwatch = StopwatchEngine()
    private var timerEngines: [CountdownEngine] = []
    private var alertedTimerIdentifiers: Set<UInt32> = []
    private var lastCheckedAlarmSecond: Int64?
    private var nextIdentifier: UInt32 = 1
    private let playSound: Bool

    init(nowMilliseconds: Int64? = nil, playSound: Bool = true) {
        self.playSound = playSound
        refresh(at: nowMilliseconds ?? ClockModel.currentMilliseconds())
    }

    nonisolated static func currentMilliseconds() -> Int64 {
        Int64(Date().timeIntervalSince1970 * 1000.0)
    }

    /// Adaptive refresh interval: 20 Hz only while stopwatch runs, 1 Hz otherwise.
    var tickIntervalSeconds: Double {
        stopwatchRunning ? 0.05 : 1.0
    }

    func refresh(at nowMilliseconds: Int64) {
        let nowSeconds = nowMilliseconds / 1000
        let nowDate = Date(timeIntervalSince1970: TimeInterval(nowSeconds))
        worldCities = zoneIdentifiers.map { identifier in
            let zone = TimeZone(identifier: identifier) ?? TimeZone(secondsFromGMT: 0)!
            let offset = Int32(zone.secondsFromGMT(for: nowDate))
            let fields = ClockFormatting.localTime(epochSeconds: nowSeconds, offsetSeconds: offset)
            let hours = offset / 3600
            let sign = hours >= 0 ? "+" : ""
            return WorldCityItem(
                id: identifier,
                zoneIdentifier: identifier,
                cityName: ClockFormatting.cityName(for: identifier),
                clockText: fields.clockText,
                dateText: fields.dateText,
                offsetLabel: "UTC\(sign)\(hours)"
            )
        }
        timers = timerEngines.map { engine in
            let leftMs = engine.leftMilliseconds(at: nowMilliseconds)
            let leftSeconds = (leftMs + 999) / 1000
            let ratio = engine.totalMilliseconds > 0
                ? Double(leftMs) / Double(engine.totalMilliseconds)
                : 0.0
            let finished = engine.isFinished(at: nowMilliseconds)
            if finished && !alertedTimerIdentifiers.contains(engine.identifier) {
                alertedTimerIdentifiers.insert(engine.identifier)
                triggerAlert(title: "Timer finished: \(engine.label)")
            }
            return TimerItem(
                id: engine.identifier,
                label: engine.label,
                remainingText: ClockFormatting.minutes(leftSeconds),
                progress: min(max(ratio, 0.0), 1.0),
                isRunning: engine.isRunning,
                isFinished: finished
            )
        }
        checkAlarms(at: nowSeconds)
        stopwatchText = ClockFormatting.hundredths(stopwatch.shownMilliseconds(at: nowMilliseconds))
        stopwatchRunning = stopwatch.isRunning
        stopwatchRounds = stopwatch.rounds()
    }

    func matchingZones(limit: Int = 8) -> [String] {
        let trimmed = cityQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else { return [] }
        return TimeZone.knownTimeZoneIdentifiers
            .filter { !zoneIdentifiers.contains($0) && $0.localizedCaseInsensitiveContains(trimmed) }
            .prefix(limit)
            .map { $0 }
    }

    func addCity(_ zoneIdentifier: String, at nowMilliseconds: Int64) {
        guard !zoneIdentifier.isEmpty,
              TimeZone(identifier: zoneIdentifier) != nil,
              !zoneIdentifiers.contains(zoneIdentifier) else { return }
        zoneIdentifiers.append(zoneIdentifier)
        cityQuery = ""
        refresh(at: nowMilliseconds)
    }

    func removeCity(_ zoneIdentifier: String, at nowMilliseconds: Int64) {
        zoneIdentifiers.removeAll { $0 == zoneIdentifier }
        refresh(at: nowMilliseconds)
    }

    func addAlarm(hour: Int, minute: Int, label: String, daysBits: UInt8 = 0) {
        let clampedHour = min(max(hour, 0), 23)
        let clampedMinute = min(max(minute, 0), 59)
        let identifier = nextIdentifier
        nextIdentifier += 1
        let cleanLabel = label.trimmingCharacters(in: .whitespacesAndNewlines)
        alarms.append(
            AlarmItem(
                id: identifier,
                label: cleanLabel.isEmpty ? "Alarm" : cleanLabel,
                minute: UInt16(clampedHour * 60 + clampedMinute),
                daysBits: daysBits,
                enabled: true,
                snoozedUntilSeconds: nil
            )
        )
        newAlarmLabel = ""
    }

    func toggleAlarm(id: UInt32) {
        guard let position = alarms.firstIndex(where: { $0.id == id }) else { return }
        alarms[position].enabled.toggle()
        alarms[position].snoozedUntilSeconds = nil
    }

    func snoozeAlarm(id: UInt32, at nowSeconds: Int64) {
        guard let position = alarms.firstIndex(where: { $0.id == id }) else { return }
        alarms[position].enabled = true
        alarms[position].snoozedUntilSeconds = nowSeconds + 9 * 60
        activeAlert = nil
    }

    func removeAlarm(id: UInt32) {
        alarms.removeAll { $0.id == id }
    }

    func nextAlarmSummary(for alarm: AlarmItem, at nowSeconds: Int64, offsetSeconds: Int32 = 0) -> String {
        if let snoozed = alarm.snoozedUntilSeconds, snoozed > nowSeconds {
            let fields = ClockFormatting.localTime(epochSeconds: snoozed, offsetSeconds: offsetSeconds)
            return "Snoozed until \(fields.clockText)"
        }
        guard let epoch = ClockFormatting.nextAlarmEpoch(
            minute: alarm.minute,
            daysBits: alarm.daysBits,
            enabled: alarm.enabled,
            nowSeconds: nowSeconds,
            offsetSeconds: offsetSeconds
        ) else {
            return "Off"
        }
        let fields = ClockFormatting.localTime(epochSeconds: epoch, offsetSeconds: offsetSeconds)
        return "Next: \(fields.dateText) \(fields.clockText)"
    }

    func addTimer(label: String, seconds: Int64, at nowMilliseconds: Int64) {
        guard seconds > 0 else { return }
        let identifier = nextIdentifier
        nextIdentifier += 1
        let cleanLabel = label.trimmingCharacters(in: .whitespacesAndNewlines)
        let title = cleanLabel.isEmpty ? ClockFormatting.minutes(seconds) : cleanLabel
        let engine = CountdownEngine(
            identifier: identifier,
            label: title,
            lengthMilliseconds: seconds * 1000,
            nowMilliseconds: nowMilliseconds
        )
        timerEngines.append(engine)
        customTimerLabel = ""
        refresh(at: nowMilliseconds)
    }

    func toggleTimer(id: UInt32, at nowMilliseconds: Int64) {
        guard let engine = timerEngines.first(where: { $0.identifier == id }) else { return }
        engine.toggle(at: nowMilliseconds)
        refresh(at: nowMilliseconds)
    }

    func extendTimer(id: UInt32, seconds: Int64, at nowMilliseconds: Int64) {
        guard let engine = timerEngines.first(where: { $0.identifier == id }) else { return }
        engine.addMilliseconds(seconds * 1000, at: nowMilliseconds)
        alertedTimerIdentifiers.remove(id)
        refresh(at: nowMilliseconds)
    }

    func removeTimer(id: UInt32, at nowMilliseconds: Int64) {
        timerEngines.removeAll { $0.identifier == id }
        alertedTimerIdentifiers.remove(id)
        refresh(at: nowMilliseconds)
    }

    func dismissAlert() {
        activeAlert = nil
    }

    func toggleStopwatch(at nowMilliseconds: Int64) {
        stopwatch.toggle(at: nowMilliseconds)
        refresh(at: nowMilliseconds)
    }

    func markLap(at nowMilliseconds: Int64) {
        stopwatch.mark(at: nowMilliseconds)
        refresh(at: nowMilliseconds)
    }

    func resetStopwatch(at nowMilliseconds: Int64) {
        stopwatch.reset()
        refresh(at: nowMilliseconds)
    }

    @discardableResult
    func applyDeepLink(_ url: URL) -> Bool {
        guard url.scheme == "beonux", url.host == "clock" else { return false }
        let route = url.path.trimmingCharacters(in: CharacterSet(charactersIn: "/")).lowercased()
        switch route {
        case "world": section = .world
        case "alarms": section = .alarms
        case "timers": section = .timers
        case "stopwatch": section = .stopwatch
        default: return false
        }
        return true
    }

    private func checkAlarms(at nowSeconds: Int64) {
        let previous = lastCheckedAlarmSecond
        lastCheckedAlarmSecond = nowSeconds
        guard let previous, nowSeconds > previous else { return }
        let offset = Int32(TimeZone.current.secondsFromGMT(for: Date(timeIntervalSince1970: TimeInterval(nowSeconds))))
        for index in alarms.indices where alarms[index].enabled {
            let alarm = alarms[index]
            if let snoozed = alarm.snoozedUntilSeconds, snoozed > previous, snoozed <= nowSeconds {
                alarms[index].snoozedUntilSeconds = nil
                triggerAlert(title: "Alarm: \(alarm.label) (\(alarm.timeText))")
                continue
            }
            if let next = ClockFormatting.nextAlarmEpoch(
                minute: alarm.minute,
                daysBits: alarm.daysBits,
                enabled: true,
                nowSeconds: previous,
                offsetSeconds: offset
            ), next <= nowSeconds {
                if alarm.daysBits == 0 {
                    alarms[index].enabled = false
                }
                triggerAlert(title: "Alarm: \(alarm.label) (\(alarm.timeText))")
            }
        }
    }

    private func triggerAlert(title: String) {
        activeAlert = title
        if playSound {
            if let chime = NSSound(named: NSSound.Name("Glass")) {
                chime.play()
            } else {
                NSSound.beep()
            }
        }
    }

    /// Headless CLI `--now-json [ZONE]` returning a structured JSON world-time receipt.
    nonisolated static func evaluateCommandLine(
        _ arguments: [String],
        nowSeconds: Int64? = nil
    ) -> (code: Int32, output: String)? {
        guard !arguments.isEmpty, arguments[0] == "--now-json" else { return nil }
        let zoneName = arguments.count >= 2 ? arguments[1] : "UTC"
        guard let zone = TimeZone(identifier: zoneName) else {
            return (2, "{\"ok\":false,\"error\":\"unknown timezone\"}")
        }
        let epoch = nowSeconds ?? Int64(Date().timeIntervalSince1970)
        let offset = Int32(zone.secondsFromGMT(for: Date(timeIntervalSince1970: TimeInterval(epoch))))
        let fields = ClockFormatting.localTime(epochSeconds: epoch, offsetSeconds: offset)
        let city = ClockFormatting.cityName(for: zoneName)
        let json = "{\"ok\":true,"
            + "\"zone\":\"\(ClockFormatting.escapeJSON(zoneName))\","
            + "\"city\":\"\(ClockFormatting.escapeJSON(city))\","
            + "\"date\":\"\(fields.dateText)\","
            + "\"time\":\"\(fields.clockText)\","
            + "\"offset_seconds\":\(offset)}"
        return (0, json)
    }
}
