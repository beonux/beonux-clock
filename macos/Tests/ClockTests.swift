// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import Foundation

private func verifyTrue(_ condition: Bool, _ message: String, file: StaticString = #file, line: UInt = #line) {
    if !condition {
        fputs("FAIL \(file):\(line): \(message)\n", stderr)
        Foundation.exit(EXIT_FAILURE)
    }
}

private func verifyEqual<T: Equatable>(
    _ actual: T,
    _ expected: T,
    _ message: String = "",
    file: StaticString = #file,
    line: UInt = #line
) {
    if actual != expected {
        fputs("FAIL \(file):\(line): \(message) expected \(expected), got \(actual)\n", stderr)
        Foundation.exit(EXIT_FAILURE)
    }
}

private func bridgeStopwatchTimerAndFormattingWork() {
    let watch = StopwatchEngine()
    verifyTrue(!watch.isRunning, "stopwatch starts stopped")
    watch.toggle(at: 1000)
    verifyTrue(watch.isRunning, "stopwatch starts running")
    watch.mark(at: 2000)
    watch.mark(at: 5000)
    watch.mark(at: 7000)
    verifyEqual(watch.shownMilliseconds(at: 7500), 6500)
    let rounds = watch.rounds()
    verifyEqual(rounds.count, 3)
    verifyEqual(rounds[0].pace, .fastest)
    verifyEqual(rounds[1].pace, .slowest)
    verifyEqual(rounds[2].pace, .between)
    watch.reset()
    verifyEqual(watch.rounds().count, 0)

    let timer = CountdownEngine(identifier: 7, label: "Tea", lengthMilliseconds: 60_000, nowMilliseconds: 10_000)
    verifyTrue(timer.isRunning, "timer starts running")
    verifyEqual(timer.leftMilliseconds(at: 25_000), 45_000)
    verifyTrue(!timer.isFinished(at: 25_000), "timer not finished early")
    timer.toggle(at: 25_000)
    verifyTrue(!timer.isRunning, "timer pauses")
    timer.addMilliseconds(15_000, at: 30_000)
    verifyEqual(timer.leftMilliseconds(at: 30_000), 60_000)
    timer.toggle(at: 30_000)
    verifyTrue(timer.isFinished(at: 95_000), "timer finishes after duration")

    verifyEqual(ClockFormatting.hundredths(207_469), "03:27.46")
    verifyEqual(ClockFormatting.minutes(3723), "1:02:03")
    verifyEqual(ClockFormatting.cityName(for: "America/New_York"), "New York")
    verifyEqual(ClockFormatting.cityName(for: ""), "")
    let fields = ClockFormatting.localTime(epochSeconds: 0, offsetSeconds: 3600)
    verifyEqual(fields.dateText, "1970-01-01")
    verifyEqual(fields.clockText, "01:00:00")
    verifyEqual(ClockFormatting.nextAlarmEpoch(minute: 450, daysBits: 0, enabled: false, nowSeconds: 0, offsetSeconds: 0), nil)
    verifyEqual(ClockFormatting.nextAlarmEpoch(minute: 450, daysBits: 0, enabled: true, nowSeconds: 0, offsetSeconds: 0), 450 * 60)
    verifyEqual(ClockFormatting.escapeJSON("a\"b\\c"), "a\\\"b\\\\c")
}

@MainActor
private func clockModelWorldAlarmsTimersStopwatchAndCommandLineWork() {
    let model = ClockModel(nowMilliseconds: 1_782_864_000_000, playSound: false)
    verifyEqual(model.section, .world)
    verifyEqual(model.section.id, "World")
    verifyEqual(model.tickIntervalSeconds, 1.0)
    verifyEqual(model.worldCities.count, 5)
    model.cityQuery = "Sydney"
    verifyTrue(model.matchingZones().contains("Australia/Sydney"), "zone search finds Sydney")
    model.addCity("Australia/Sydney", at: 1_782_864_000_000)
    model.addCity("Australia/Sydney", at: 1_782_864_000_000)
    verifyEqual(model.worldCities.count, 6)
    model.removeCity("Australia/Sydney", at: 1_782_864_000_000)
    verifyEqual(model.worldCities.count, 5)

    verifyEqual(model.alarms.count, 0)
    model.addAlarm(hour: 7, minute: 30, label: "Morning")
    model.addAlarm(hour: 9, minute: 0, label: "")
    verifyEqual(model.alarms.count, 2)
    verifyEqual(model.alarms[0].timeText, "07:30")
    verifyTrue(model.nextAlarmSummary(for: model.alarms[0], at: 0).hasPrefix("Next: "), "enabled alarm has next summary")
    model.snoozeAlarm(id: model.alarms[0].id, at: 100)
    verifyTrue(model.nextAlarmSummary(for: model.alarms[0], at: 150).hasPrefix("Snoozed until "), "snoozed alarm summary")
    model.refresh(at: 100 * 1000)
    model.refresh(at: (100 + 9 * 60 + 1) * 1000)
    verifyTrue(model.activeAlert?.contains("Morning") == true, "snoozed alarm fires alert when due")
    model.dismissAlert()
    model.toggleAlarm(id: model.alarms[1].id)
    verifyEqual(model.nextAlarmSummary(for: model.alarms[1], at: 0), "Off")
    model.toggleAlarm(id: 999)
    model.snoozeAlarm(id: 999, at: 100)
    model.removeAlarm(id: model.alarms[1].id)
    verifyEqual(model.alarms.count, 1)

    model.addTimer(label: "", seconds: 0, at: 1_000)
    verifyEqual(model.timers.count, 0)
    model.addTimer(label: "Focus", seconds: 10, at: 1_000)
    verifyEqual(model.timers.count, 1)
    let timerId = model.timers[0].id
    model.refresh(at: 12_000)
    verifyTrue(model.activeAlert?.contains("Focus") == true, "finished timer fires alert")
    model.dismissAlert()
    verifyEqual(model.activeAlert, nil)
    model.toggleTimer(id: timerId, at: 12_000)
    verifyTrue(!model.timers[0].isRunning, "paused timer reports not running")
    model.extendTimer(id: timerId, seconds: 60, at: 12_000)
    model.toggleTimer(id: 999, at: 12_000)
    model.extendTimer(id: 999, seconds: 60, at: 12_000)
    model.removeTimer(id: timerId, at: 12_000)
    verifyEqual(model.timers.count, 0)

    model.toggleStopwatch(at: 1_000)
    verifyEqual(model.tickIntervalSeconds, 0.05)
    model.markLap(at: 2_500)
    verifyEqual(model.stopwatchRounds.count, 1)
    model.resetStopwatch(at: 3_000)
    verifyEqual(model.stopwatchText, "00:00.00")

    verifyTrue(model.applyDeepLink(URL(string: "beonux://clock/alarms")!), "alarms deep link works")
    verifyEqual(model.section, .alarms)
    verifyTrue(model.applyDeepLink(URL(string: "beonux://clock/timers")!), "timers deep link works")
    verifyEqual(model.section, .timers)
    verifyTrue(model.applyDeepLink(URL(string: "beonux://clock/stopwatch")!), "stopwatch deep link works")
    verifyEqual(model.section, .stopwatch)
    verifyTrue(model.applyDeepLink(URL(string: "beonux://clock/world")!), "world deep link works")
    verifyEqual(model.section, .world)
    verifyTrue(!model.applyDeepLink(URL(string: "beonux://clock/unknown")!), "unknown route rejected")
    verifyTrue(!model.applyDeepLink(URL(string: "https://beonux.com")!), "non-beonux scheme rejected")

    let utc = ClockModel.evaluateCommandLine(["--now-json"], nowSeconds: 0)
    verifyEqual(utc?.code, 0)
    verifyTrue(utc?.output.contains("\"date\":\"1970-01-01\"") == true, "CLI returns UTC date")
    let tokyo = ClockModel.evaluateCommandLine(["--now-json", "Asia/Tokyo"], nowSeconds: 0)
    verifyEqual(tokyo?.code, 0)
    verifyTrue(tokyo?.output.contains("\"time\":\"09:00:00\"") == true, "Tokyo is UTC+9")
    verifyEqual(ClockModel.evaluateCommandLine(["--now-json", "Mars/Olympus"])?.code, 2)
    verifyEqual(ClockModel.evaluateCommandLine([])?.code, nil)
    verifyTrue(ClockModel.currentMilliseconds() > 0, "currentMilliseconds returns positive epoch")
}

@main
struct ClockTestRunner {
    @MainActor
    static func main() {
        let suite: [(String, @MainActor () -> Void)] = [
            ("bridge stopwatch timer and formatting work", bridgeStopwatchTimerAndFormattingWork),
            ("clock model world alarms timers stopwatch and command line work", clockModelWorldAlarmsTimersStopwatchAndCommandLineWork),
        ]
        for (name, check) in suite {
            check()
            print("ok    \(name)")
        }
    }
}
