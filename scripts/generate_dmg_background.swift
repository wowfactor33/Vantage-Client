import AppKit
import Foundation

let outputPath = CommandLine.arguments.dropFirst().first ?? "src-tauri/dmg/background.png"
let url = URL(fileURLWithPath: outputPath)
let directory = url.deletingLastPathComponent()
try? FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)

let width: CGFloat = 1200
let height: CGFloat = 720
let size = NSSize(width: width, height: height)
let image = NSImage(size: size)

image.lockFocus()
guard let context = NSGraphicsContext.current?.cgContext else {
    fputs("Failed to create drawing context.\n", stderr)
    exit(1)
}

let rect = CGRect(origin: .zero, size: size)

let colors = [NSColor(calibratedRed: 0.04, green: 0.07, blue: 0.12, alpha: 1.0).cgColor,
              NSColor(calibratedRed: 0.03, green: 0.09, blue: 0.17, alpha: 1.0).cgColor] as CFArray
let colorSpace = CGColorSpaceCreateDeviceRGB()
let gradient = CGGradient(colorsSpace: colorSpace, colors: colors, locations: [0.0, 1.0])!
context.drawLinearGradient(gradient, start: CGPoint(x: 0, y: height), end: CGPoint(x: width, y: 0), options: [])

func fillCircle(center: CGPoint, radius: CGFloat, color: NSColor, alpha: CGFloat = 1.0) {
    context.setFillColor(color.withAlphaComponent(alpha).cgColor)
    context.fillEllipse(in: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2))
}

let diskCenter = CGPoint(x: width * 0.33, y: height * 0.50)
fillCircle(center: diskCenter, radius: 220, color: NSColor(calibratedRed: 0.08, green: 0.24, blue: 0.18, alpha: 1.0))
fillCircle(center: diskCenter, radius: 208, color: NSColor(calibratedRed: 0.17, green: 0.63, blue: 0.33, alpha: 1.0), alpha: 0.95)
fillCircle(center: diskCenter, radius: 196, color: NSColor(calibratedRed: 0.10, green: 0.20, blue: 0.14, alpha: 1.0), alpha: 0.86)
fillCircle(center: diskCenter, radius: 138, color: NSColor(calibratedRed: 0.17, green: 0.70, blue: 0.38, alpha: 1.0), alpha: 0.28)
fillCircle(center: diskCenter, radius: 56, color: NSColor(calibratedRed: 0.89, green: 0.97, blue: 0.94, alpha: 1.0), alpha: 0.92)

context.setStrokeColor(NSColor.white.withAlphaComponent(0.08).cgColor)
context.setLineWidth(5)
context.strokeEllipse(in: CGRect(x: diskCenter.x - 208, y: diskCenter.y - 208, width: 416, height: 416))

let cutoutColor = NSColor(calibratedRed: 0.03, green: 0.08, blue: 0.05, alpha: 0.92).cgColor
context.setFillColor(cutoutColor)

let tile: CGFloat = 44
let gap: CGFloat = 16
let patternOrigin = CGPoint(x: diskCenter.x - ((tile * 3 + gap * 2) / 2), y: diskCenter.y - ((tile * 3 + gap * 2) / 2))
let activeTiles = [
    (0, 2), (1, 2), (2, 2),
    (0, 1),         (2, 1),
    (0, 0), (1, 0), (2, 0)
]

for (column, row) in activeTiles {
    let x = patternOrigin.x + CGFloat(column) * (tile + gap)
    let y = patternOrigin.y + CGFloat(row) * (tile + gap)
    context.fill(CGRect(x: x, y: y, width: tile, height: tile))
}

context.setStrokeColor(NSColor.white.withAlphaComponent(0.06).cgColor)
context.setLineWidth(6)
context.stroke(CGRect(x: patternOrigin.x - 18, y: patternOrigin.y - 18, width: tile * 3 + gap * 2 + 36, height: tile * 3 + gap * 2 + 36))

let accent = NSColor(calibratedRed: 0.31, green: 0.65, blue: 1.0, alpha: 1.0)
fillCircle(center: CGPoint(x: width * 0.81, y: height * 0.78), radius: 140, color: accent, alpha: 0.08)
fillCircle(center: CGPoint(x: width * 0.88, y: height * 0.25), radius: 88, color: NSColor(calibratedRed: 0.22, green: 0.77, blue: 0.57, alpha: 1.0), alpha: 0.08)

let titleStyle = NSMutableParagraphStyle()
titleStyle.alignment = .left

let titleAttributes: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 58, weight: .heavy),
    .foregroundColor: NSColor(calibratedRed: 0.92, green: 0.95, blue: 1.0, alpha: 1.0),
    .paragraphStyle: titleStyle
]

let subtitleAttributes: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 24, weight: .medium),
    .foregroundColor: NSColor(calibratedRed: 0.59, green: 0.69, blue: 0.84, alpha: 1.0),
    .paragraphStyle: titleStyle
]

let badgeAttributes: [NSAttributedString.Key: Any] = [
    .font: NSFont.monospacedSystemFont(ofSize: 18, weight: .bold),
    .foregroundColor: accent,
    .paragraphStyle: titleStyle
]

let hintAttributes: [NSAttributedString.Key: Any] = [
    .font: NSFont.systemFont(ofSize: 26, weight: .semibold),
    .foregroundColor: NSColor(calibratedRed: 0.86, green: 0.91, blue: 0.98, alpha: 1.0),
    .paragraphStyle: titleStyle
]

NSAttributedString(string: "Vantage Client", attributes: titleAttributes)
    .draw(in: CGRect(x: 590, y: 445, width: 480, height: 80))
NSAttributedString(string: "PvP launcher build", attributes: badgeAttributes)
    .draw(in: CGRect(x: 592, y: 402, width: 260, height: 30))
NSAttributedString(string: "Drag the app into Applications to install.", attributes: hintAttributes)
    .draw(in: CGRect(x: 590, y: 315, width: 520, height: 36))
NSAttributedString(string: "Custom DMG art with a blocky green install-disk vibe.", attributes: subtitleAttributes)
    .draw(in: CGRect(x: 592, y: 270, width: 520, height: 60))

context.setStrokeColor(accent.withAlphaComponent(0.35).cgColor)
context.setLineWidth(8)
context.setLineCap(.round)
context.move(to: CGPoint(x: 840, y: 205))
context.addLine(to: CGPoint(x: 1020, y: 205))
context.strokePath()
context.move(to: CGPoint(x: 994, y: 224))
context.addLine(to: CGPoint(x: 1020, y: 205))
context.addLine(to: CGPoint(x: 994, y: 186))
context.strokePath()

image.unlockFocus()

guard
    let tiff = image.tiffRepresentation,
    let bitmap = NSBitmapImageRep(data: tiff),
    let png = bitmap.representation(using: .png, properties: [:])
else {
    fputs("Failed to encode PNG output.\n", stderr)
    exit(1)
}

try png.write(to: url)
print("Wrote \(outputPath)")
