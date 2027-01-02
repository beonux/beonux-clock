// SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
// SPDX-License-Identifier: MIT OR Apache-2.0

import AppKit
import CoreGraphics
import Foundation

/// Renders an opaque, full-bleed square Beonux Clock icon PNG at `size × size` pixels.
/// Uses Beonux Dusk ground (#0D0D18), crisp white clock hands (10:10), and Dusk accent dot (#ACB2FF).
private func renderIconPNG(size: Int) throws -> Data {
    guard let context = CGContext(
        data: nil,
        width: size,
        height: size,
        bitsPerComponent: 8,
        bytesPerRow: 0,
        space: CGColorSpaceCreateDeviceRGB(),
        bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
    ) else {
        throw NSError(domain: "BeonuxClockIcon", code: 1)
    }

    let full = CGFloat(size)
    // Opaque full-bleed Beonux Dusk ground (#0D0D18); macOS applies the squircle mask.
    context.setFillColor(red: 13.0 / 255.0, green: 13.0 / 255.0, blue: 24.0 / 255.0, alpha: 1.0)
    context.fill(CGRect(x: 0, y: 0, width: full, height: full))

    let center = CGPoint(x: full * 0.5, y: full * 0.5)
    let radius = full * 0.36
    let dialRect = CGRect(
        x: center.x - radius,
        y: center.y - radius,
        width: radius * 2.0,
        height: radius * 2.0
    )
    context.setFillColor(red: 22.0 / 255.0, green: 22.0 / 255.0, blue: 38.0 / 255.0, alpha: 1.0)
    context.fillEllipse(in: dialRect)

    context.setStrokeColor(red: 1.0, green: 1.0, blue: 1.0, alpha: 0.92)
    context.setLineWidth(max(1.2, full * 0.038))
    context.strokeEllipse(in: dialRect)

    context.setLineCap(.round)
    // Hour hand pointing to ~10 o'clock.
    context.setStrokeColor(red: 1.0, green: 1.0, blue: 1.0, alpha: 1.0)
    context.setLineWidth(max(1.5, full * 0.055))
    context.beginPath()
    context.move(to: center)
    context.addLine(to: CGPoint(x: center.x - radius * 0.45, y: center.y + radius * 0.28))
    context.strokePath()

    // Minute hand pointing to ~2 o'clock.
    context.setLineWidth(max(1.2, full * 0.042))
    context.beginPath()
    context.move(to: center)
    context.addLine(to: CGPoint(x: center.x + radius * 0.56, y: center.y + radius * 0.34))
    context.strokePath()

    // Center hub in Beonux Dusk accent (#ACB2FF).
    let hub = max(1.5, full * 0.055)
    context.setFillColor(red: 172.0 / 255.0, green: 178.0 / 255.0, blue: 255.0 / 255.0, alpha: 1.0)
    context.fillEllipse(in: CGRect(x: center.x - hub, y: center.y - hub, width: hub * 2.0, height: hub * 2.0))

    guard let image = context.makeImage() else {
        throw NSError(domain: "BeonuxClockIcon", code: 2)
    }
    let rep = NSBitmapImageRep(cgImage: image)
    guard let png = rep.representation(using: .png, properties: [:]) else {
        throw NSError(domain: "BeonuxClockIcon", code: 3)
    }
    return png
}

private func bigEndianUInt32(_ value: UInt32) -> Data {
    var big = value.bigEndian
    return Data(bytes: &big, count: 4)
}

guard CommandLine.arguments.count == 2 else {
    fputs("Usage: make_macos_icon <output.icns>\n", stderr)
    Foundation.exit(EXIT_FAILURE)
}

let chunks: [(String, Int)] = [
    ("icp4", 16),
    ("icp5", 32),
    ("ic11", 32),
    ("icp6", 64),
    ("ic12", 64),
    ("ic07", 128),
    ("ic13", 256),
    ("ic08", 256),
    ("ic14", 512),
    ("ic09", 512),
    ("ic10", 1024),
]

var body = Data()
for (code, pixels) in chunks {
    let png = try renderIconPNG(size: pixels)
    body.append(Data(code.utf8))
    body.append(bigEndianUInt32(UInt32(8 + png.count)))
    body.append(png)
}

var icns = Data("icns".utf8)
icns.append(bigEndianUInt32(UInt32(8 + body.count)))
icns.append(body)

let outputURL = URL(fileURLWithPath: CommandLine.arguments[1])
try icns.write(to: outputURL)
