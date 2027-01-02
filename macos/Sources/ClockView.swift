// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import SwiftUI

/// Golden-ratio layout constants shared with Beonux apps (Fibonacci steps).
enum ClockGolden {
    static let step5: CGFloat = 5
    static let step8: CGFloat = 8
    static let step13: CGFloat = 13
    static let step21: CGFloat = 21
    static let step34: CGFloat = 34
    static let step44: CGFloat = 44
    static let macSafeTop: CGFloat = 21
    static let logoSize: CGFloat = 21
    static let minWindowWidth: CGFloat = 377
    static let minWindowHeight: CGFloat = 466
    static let defaultWindowWidth: CGFloat = 466
    static let defaultWindowHeight: CGFloat = 578
}

/// Exact Beonux `beonux-common` Dusk / Porcelain chrome tokens (WCAG AAA).
struct ClockPalette {
    let ground: Color
    let raised: Color
    let text: Color
    let muted: Color
    let accent: Color
    let green: Color
    let red: Color
    let border: Color
    let pageNSColor: NSColor

    static func forScheme(_ scheme: ColorScheme) -> ClockPalette {
        if scheme == .dark {
            return ClockPalette(
                ground: Color(red: 13 / 255, green: 13 / 255, blue: 24 / 255),
                raised: Color(red: 22 / 255, green: 23 / 255, blue: 42 / 255),
                text: Color(red: 241 / 255, green: 240 / 255, blue: 248 / 255),
                muted: Color(red: 180 / 255, green: 180 / 255, blue: 206 / 255),
                accent: Color(red: 172 / 255, green: 178 / 255, blue: 255 / 255),
                green: Color(red: 149 / 255, green: 219 / 255, blue: 179 / 255),
                red: Color(red: 255 / 255, green: 169 / 255, blue: 163 / 255),
                border: Color(red: 168 / 255, green: 172 / 255, blue: 230 / 255, opacity: 0.18),
                pageNSColor: NSColor(srgbRed: 13 / 255, green: 13 / 255, blue: 24 / 255, alpha: 1)
            )
        }
        return ClockPalette(
            ground: Color(red: 242 / 255, green: 236 / 255, blue: 227 / 255),
            raised: Color(red: 251 / 255, green: 248 / 255, blue: 243 / 255),
            text: Color(red: 42 / 255, green: 35 / 255, blue: 32 / 255),
            muted: Color(red: 74 / 255, green: 64 / 255, blue: 58 / 255),
            accent: Color(red: 62 / 255, green: 66 / 255, blue: 154 / 255),
            green: Color(red: 24 / 255, green: 80 / 255, blue: 57 / 255),
            red: Color(red: 140 / 255, green: 29 / 255, blue: 24 / 255),
            border: Color(red: 74 / 255, green: 58 / 255, blue: 46 / 255, opacity: 0.18),
            pageNSColor: NSColor(srgbRed: 242 / 255, green: 236 / 255, blue: 227 / 255, alpha: 1)
        )
    }
}

/// Vector Beonux `b` mark matching `beonux-calculator` pixel-for-pixel.
struct ClockLogoView: View {
    let color: Color
    let ground: Color
    let size: CGFloat

    var body: some View {
        Canvas { context, canvasSize in
            let unit = min(canvasSize.width, canvasSize.height) / 16.0
            let stem = CGRect(x: 2.504 * unit, y: 0.48 * unit, width: 2.225 * unit, height: 10.655 * unit)
            let outer = CGRect(x: 2.504 * unit, y: 4.526 * unit, width: 10.992 * unit, height: 10.993 * unit)
            let inner = CGRect(x: 4.729 * unit, y: 6.752 * unit, width: 6.542 * unit, height: 6.541 * unit)
            context.fill(Path(roundedRect: stem, cornerRadius: 1.112 * unit), with: .color(color))
            context.fill(Path(roundedRect: outer, cornerRadius: 3.9 * unit), with: .color(color))
            context.fill(Path(roundedRect: inner, cornerRadius: 2.1 * unit), with: .color(ground))
        }
        .frame(width: size, height: size)
    }
}

/// Configures the hosting `NSWindow` for seamless Beonux chrome with zero launch flash.
struct ClockWindowBridge: NSViewRepresentable {
    let backgroundColor: NSColor

    func makeNSView(context: Context) -> NSView {
        let view = NSView()
        DispatchQueue.main.async {
            if let window = view.window {
                window.titlebarAppearsTransparent = true
                window.titleVisibility = .hidden
                window.backgroundColor = backgroundColor
                window.isMovableByWindowBackground = true
            }
        }
        return view
    }

    func updateNSView(_ nsView: NSView, context: Context) {
        nsView.window?.backgroundColor = backgroundColor
    }
}

/// Native Beonux Clock window view.
struct ClockView: View {
    @ObservedObject var model: ClockModel
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        let palette = ClockPalette.forScheme(colorScheme)
        VStack(spacing: 0) {
            headerBar(palette: palette)
            if let alert = model.activeAlert {
                alertBanner(alert, palette: palette)
            }
            sectionTabs(palette: palette)
            ScrollView {
                sectionBody(palette: palette)
                    .padding(ClockGolden.step13)
            }
        }
        .background(palette.ground.ignoresSafeArea())
        .background(ClockWindowBridge(backgroundColor: palette.pageNSColor))
        .frame(minWidth: ClockGolden.minWindowWidth, minHeight: ClockGolden.minWindowHeight)
        .task(id: model.stopwatchRunning) {
            while !Task.isCancelled {
                let sleepNanos = UInt64(model.tickIntervalSeconds * 1_000_000_000)
                try? await Task.sleep(nanoseconds: sleepNanos)
                if !Task.isCancelled {
                    model.refresh(at: ClockModel.currentMilliseconds())
                }
            }
        }
    }

    private func headerBar(palette: ClockPalette) -> some View {
        HStack(spacing: ClockGolden.step8) {
            Button(action: { model.showAppMenu.toggle() }) {
                ClockLogoView(color: palette.text, ground: palette.ground, size: ClockGolden.logoSize)
                    .frame(width: ClockGolden.step44, height: ClockGolden.step44)
                    .contentShape(RoundedRectangle(cornerRadius: ClockGolden.step13))
            }
            .buttonStyle(.plain)
            .accessibilityLabel("Beonux menu")
            .popover(isPresented: $model.showAppMenu, arrowEdge: .bottom) {
                appMenuPopover(palette: palette)
            }

            Text("Clock")
                .font(.system(size: 13, weight: .semibold))
                .foregroundColor(palette.text)
            Spacer()
        }
        .padding(.horizontal, ClockGolden.step13)
        .padding(.top, ClockGolden.macSafeTop)
        .frame(height: ClockGolden.step44 + ClockGolden.macSafeTop)
        .overlay(alignment: .bottom) {
            Rectangle().fill(palette.border).frame(height: 1)
        }
    }

    private func alertBanner(_ message: String, palette: ClockPalette) -> some View {
        HStack(spacing: ClockGolden.step8) {
            Image(systemName: "bell.fill")
                .foregroundColor(palette.accent)
            Text(message)
                .font(.system(size: 12, weight: .semibold))
                .foregroundColor(palette.text)
                .lineLimit(1)
            Spacer()
            Button("Dismiss") {
                model.dismissAlert()
            }
            .buttonStyle(.plain)
            .font(.system(size: 12, weight: .semibold))
            .foregroundColor(palette.accent)
        }
        .padding(.horizontal, ClockGolden.step13)
        .padding(.vertical, ClockGolden.step8)
        .background(palette.raised)
        .overlay(alignment: .bottom) {
            Rectangle().fill(palette.border).frame(height: 1)
        }
    }

    private func appMenuPopover(palette: ClockPalette) -> some View {
        VStack(alignment: .leading, spacing: ClockGolden.step5) {
            ForEach(ClockSection.allCases) { tab in
                Button(tab.rawValue) {
                    model.section = tab
                    model.showAppMenu = false
                }
                .buttonStyle(.plain)
                .foregroundColor(palette.text)
            }
            Divider()
            Button("About Beonux Clock") {
                model.showAppMenu = false
                NSApp.orderFrontStandardAboutPanel(nil)
            }
            .buttonStyle(.plain)
            .foregroundColor(palette.text)
            Button("Quit") {
                NSApp.terminate(nil)
            }
            .buttonStyle(.plain)
            .foregroundColor(palette.text)
        }
        .padding(ClockGolden.step13)
        .frame(width: 200)
        .background(palette.raised)
    }

    private func sectionTabs(palette: ClockPalette) -> some View {
        HStack(spacing: ClockGolden.step5) {
            ForEach(ClockSection.allCases) { tab in
                Button(tab.rawValue) {
                    model.section = tab
                }
                .buttonStyle(.plain)
                .font(.system(size: 12, weight: model.section == tab ? .semibold : .regular))
                .foregroundColor(model.section == tab ? palette.accent : palette.muted)
                .padding(.horizontal, ClockGolden.step13)
                .padding(.vertical, ClockGolden.step8)
                .background(model.section == tab ? palette.raised : Color.clear)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
            }
        }
        .padding(.horizontal, ClockGolden.step13)
        .padding(.vertical, ClockGolden.step8)
    }

    @ViewBuilder
    private func sectionBody(palette: ClockPalette) -> some View {
        switch model.section {
        case .world:
            worldSection(palette: palette)
        case .alarms:
            alarmsSection(palette: palette)
        case .timers:
            timersSection(palette: palette)
        case .stopwatch:
            stopwatchSection(palette: palette)
        }
    }

    private func worldSection(palette: ClockPalette) -> some View {
        VStack(spacing: ClockGolden.step8) {
            TextField("Add city (e.g. Sydney, Berlin)…", text: $model.cityQuery)
                .textFieldStyle(.plain)
                .font(.system(size: 12))
                .foregroundColor(palette.text)
                .padding(.horizontal, ClockGolden.step13)
                .padding(.vertical, ClockGolden.step8)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

            let suggestions = model.matchingZones()
            if !suggestions.isEmpty {
                VStack(alignment: .leading, spacing: ClockGolden.step5) {
                    ForEach(suggestions, id: \.self) { zone in
                        Button("+ \(zone)") {
                            model.addCity(zone, at: ClockModel.currentMilliseconds())
                        }
                        .buttonStyle(.plain)
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundColor(palette.accent)
                    }
                }
                .frame(maxWidth: .infinity, alignment: .leading)
                .padding(ClockGolden.step8)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
            }

            ForEach(model.worldCities) { city in
                HStack {
                    VStack(alignment: .leading, spacing: 2) {
                        Text(city.cityName)
                            .font(.system(size: 14, weight: .semibold))
                            .foregroundColor(palette.text)
                        Text("\(city.dateText) · \(city.offsetLabel)")
                            .font(.system(size: 11, design: .monospaced))
                            .foregroundColor(palette.muted)
                    }
                    Spacer()
                    Text(city.clockText)
                        .font(.system(size: 20, weight: .medium, design: .monospaced))
                        .foregroundColor(palette.text)
                    Button("×") {
                        model.removeCity(city.zoneIdentifier, at: ClockModel.currentMilliseconds())
                    }
                    .buttonStyle(.plain)
                    .foregroundColor(palette.muted)
                    .accessibilityLabel("Remove \(city.cityName)")
                }
                .padding(ClockGolden.step13)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
            }
        }
    }

    private func alarmsSection(palette: ClockPalette) -> some View {
        VStack(spacing: ClockGolden.step13) {
            HStack(spacing: ClockGolden.step8) {
                Stepper(value: $model.newAlarmHour, in: 0...23) {
                    Text(String(format: "%02d", model.newAlarmHour))
                        .font(.system(size: 13, design: .monospaced))
                        .foregroundColor(palette.text)
                }
                Text(":").foregroundColor(palette.muted)
                Stepper(value: $model.newAlarmMinute, in: 0...59) {
                    Text(String(format: "%02d", model.newAlarmMinute))
                        .font(.system(size: 13, design: .monospaced))
                        .foregroundColor(palette.text)
                }
                TextField("Label", text: $model.newAlarmLabel)
                    .textFieldStyle(.plain)
                    .font(.system(size: 12))
                    .foregroundColor(palette.text)
                Button("Add") {
                    model.addAlarm(
                        hour: model.newAlarmHour,
                        minute: model.newAlarmMinute,
                        label: model.newAlarmLabel
                    )
                }
                .buttonStyle(.plain)
                .font(.system(size: 12, weight: .semibold))
                .foregroundColor(palette.accent)
            }
            .padding(ClockGolden.step13)
            .background(palette.raised)
            .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

            if model.alarms.isEmpty {
                Text("No alarms yet. Choose a time above and press Add.")
                    .font(.system(size: 12))
                    .foregroundColor(palette.muted)
                    .padding(.top, ClockGolden.step21)
            } else {
                ForEach(model.alarms) { alarm in
                    HStack {
                        VStack(alignment: .leading, spacing: 2) {
                            Text(alarm.timeText)
                                .font(.system(size: 20, weight: .medium, design: .monospaced))
                                .foregroundColor(palette.text)
                            Text("\(alarm.label) · \(model.nextAlarmSummary(for: alarm, at: ClockModel.currentMilliseconds() / 1000))")
                                .font(.system(size: 11))
                                .foregroundColor(palette.muted)
                        }
                        Spacer()
                        Button(alarm.enabled ? "On" : "Off") {
                            model.toggleAlarm(id: alarm.id)
                        }
                        .buttonStyle(.plain)
                        .font(.system(size: 12, weight: .semibold))
                        .foregroundColor(alarm.enabled ? palette.accent : palette.muted)
                        .padding(.horizontal, ClockGolden.step13)
                        .padding(.vertical, ClockGolden.step5)
                        .background(palette.ground)
                        .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

                        Button("×") {
                            model.removeAlarm(id: alarm.id)
                        }
                        .buttonStyle(.plain)
                        .foregroundColor(palette.muted)
                        .accessibilityLabel("Delete \(alarm.label)")
                    }
                    .padding(ClockGolden.step13)
                    .background(palette.raised)
                    .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
                }
            }
        }
    }

    private func timersSection(palette: ClockPalette) -> some View {
        VStack(spacing: ClockGolden.step13) {
            HStack(spacing: ClockGolden.step8) {
                presetTimerButton("1 min", seconds: 60, palette: palette)
                presetTimerButton("5 min", seconds: 300, palette: palette)
                presetTimerButton("15 min", seconds: 900, palette: palette)
            }

            HStack(spacing: ClockGolden.step8) {
                Stepper(value: $model.customTimerMinutes, in: 0...180) {
                    Text("\(model.customTimerMinutes)m")
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundColor(palette.text)
                }
                Stepper(value: $model.customTimerSeconds, in: 0...59) {
                    Text("\(model.customTimerSeconds)s")
                        .font(.system(size: 12, design: .monospaced))
                        .foregroundColor(palette.text)
                }
                TextField("Label", text: $model.customTimerLabel)
                    .textFieldStyle(.plain)
                    .font(.system(size: 12))
                    .foregroundColor(palette.text)
                Button("Start") {
                    let total = Int64(model.customTimerMinutes * 60 + model.customTimerSeconds)
                    model.addTimer(label: model.customTimerLabel, seconds: total, at: ClockModel.currentMilliseconds())
                }
                .buttonStyle(.plain)
                .font(.system(size: 12, weight: .semibold))
                .foregroundColor(palette.accent)
            }
            .padding(ClockGolden.step13)
            .background(palette.raised)
            .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

            if model.timers.isEmpty {
                Text("No active timers. Pick a preset or set a custom duration above.")
                    .font(.system(size: 12))
                    .foregroundColor(palette.muted)
                    .padding(.top, ClockGolden.step21)
            } else {
                ForEach(model.timers) { timer in
                    VStack(spacing: ClockGolden.step8) {
                        HStack {
                            VStack(alignment: .leading, spacing: 2) {
                                Text(timer.remainingText)
                                    .font(.system(size: 22, weight: .medium, design: .monospaced))
                                    .foregroundColor(timer.isFinished ? palette.red : palette.text)
                                Text(timer.label)
                                    .font(.system(size: 12))
                                    .foregroundColor(palette.muted)
                            }
                            Spacer()
                            Button("+1m") {
                                model.extendTimer(id: timer.id, seconds: 60, at: ClockModel.currentMilliseconds())
                            }
                            .buttonStyle(.plain)
                            .foregroundColor(palette.accent)
                            Button(timer.isRunning ? "Pause" : "Resume") {
                                model.toggleTimer(id: timer.id, at: ClockModel.currentMilliseconds())
                            }
                            .buttonStyle(.plain)
                            .foregroundColor(palette.text)
                            Button("×") {
                                model.removeTimer(id: timer.id, at: ClockModel.currentMilliseconds())
                            }
                            .buttonStyle(.plain)
                            .foregroundColor(palette.muted)
                        }
                        GeometryReader { geo in
                            ZStack(alignment: .leading) {
                                Capsule().fill(palette.ground)
                                Capsule()
                                    .fill(timer.isFinished ? palette.red : palette.accent)
                                    .frame(width: geo.size.width * timer.progress)
                            }
                        }
                        .frame(height: 4)
                    }
                    .padding(ClockGolden.step13)
                    .background(palette.raised)
                    .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
                }
            }
        }
    }

    private func stopwatchSection(palette: ClockPalette) -> some View {
        VStack(spacing: ClockGolden.step21) {
            Text(model.stopwatchText)
                .font(.system(size: 40, weight: .light, design: .monospaced))
                .foregroundColor(palette.text)
                .padding(.top, ClockGolden.step21)
            HStack(spacing: ClockGolden.step13) {
                Button(model.stopwatchRunning ? "Stop" : "Start") {
                    model.toggleStopwatch(at: ClockModel.currentMilliseconds())
                }
                .buttonStyle(.plain)
                .font(.system(size: 13, weight: .semibold))
                .foregroundColor(palette.accent)
                .padding(.horizontal, ClockGolden.step21)
                .padding(.vertical, ClockGolden.step8)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

                Button("Lap") {
                    model.markLap(at: ClockModel.currentMilliseconds())
                }
                .buttonStyle(.plain)
                .foregroundColor(palette.text)
                .padding(.horizontal, ClockGolden.step13)
                .padding(.vertical, ClockGolden.step8)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))

                Button("Reset") {
                    model.resetStopwatch(at: ClockModel.currentMilliseconds())
                }
                .buttonStyle(.plain)
                .foregroundColor(palette.muted)
                .padding(.horizontal, ClockGolden.step13)
                .padding(.vertical, ClockGolden.step8)
                .background(palette.raised)
                .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
            }
            VStack(spacing: ClockGolden.step5) {
                ForEach(model.stopwatchRounds.reversed()) { round in
                    HStack {
                        Text("Lap \(round.id)")
                            .font(.system(size: 12, design: .monospaced))
                            .foregroundColor(palette.muted)
                        Spacer()
                        Text(ClockFormatting.hundredths(round.durationMilliseconds))
                            .font(.system(size: 13, design: .monospaced))
                            .foregroundColor(
                                round.pace == .fastest
                                    ? palette.green
                                    : (round.pace == .slowest ? palette.red : palette.text)
                            )
                    }
                    .padding(.horizontal, ClockGolden.step13)
                    .padding(.vertical, ClockGolden.step5)
                    .background(palette.raised)
                    .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step5))
                }
            }
        }
    }

    private func presetTimerButton(_ title: String, seconds: Int64, palette: ClockPalette) -> some View {
        Button("+ \(title)") {
            model.addTimer(label: title, seconds: seconds, at: ClockModel.currentMilliseconds())
        }
        .buttonStyle(.plain)
        .font(.system(size: 12, weight: .semibold))
        .foregroundColor(palette.accent)
        .padding(.horizontal, ClockGolden.step13)
        .padding(.vertical, ClockGolden.step8)
        .background(palette.raised)
        .clipShape(RoundedRectangle(cornerRadius: ClockGolden.step8))
    }
}
