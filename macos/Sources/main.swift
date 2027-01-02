// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import Foundation
import SwiftUI

struct BeonuxClockApp: App {
    @StateObject private var model = ClockModel()

    var body: some Scene {
        WindowGroup("Clock") {
            ClockView(model: model)
                .onOpenURL { url in
                    _ = model.applyDeepLink(url)
                }
        }
        .windowStyle(.hiddenTitleBar)
        .defaultSize(
            width: ClockGolden.defaultWindowWidth,
            height: ClockGolden.defaultWindowHeight
        )
        .commands {
            CommandMenu("Clock") {
                Button("World") { model.section = .world }
                    .keyboardShortcut("1", modifiers: .command)
                Button("Alarms") { model.section = .alarms }
                    .keyboardShortcut("2", modifiers: .command)
                Button("Timers") { model.section = .timers }
                    .keyboardShortcut("3", modifiers: .command)
                Button("Stopwatch") { model.section = .stopwatch }
                    .keyboardShortcut("4", modifiers: .command)
            }
        }
    }
}

let cliArguments = Array(CommandLine.arguments.dropFirst())
if let outcome = ClockModel.evaluateCommandLine(cliArguments) {
    print(outcome.output)
    Foundation.exit(outcome.code)
}

BeonuxClockApp.main()
