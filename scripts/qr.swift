// Writes a QR code PNG using macOS Core Image (no extra packages).
// Usage: swift scripts/qr.swift <text> <out.png>
import AppKit
import CoreImage

let args = CommandLine.arguments
guard args.count == 3, let data = args[1].data(using: .utf8) else {
    FileHandle.standardError.write("usage: qr.swift <text> <out.png>\n".data(using: .utf8)!)
    exit(1)
}
let filter = CIFilter(name: "CIQRCodeGenerator")!
filter.setValue(data, forKey: "inputMessage")
filter.setValue("M", forKey: "inputCorrectionLevel")
let image = filter.outputImage!.transformed(by: CGAffineTransform(scaleX: 14, y: 14))
let rep = NSBitmapImageRep(ciImage: image)
// add a white quiet zone around the code so phones and iPads read it reliably
let pad = 56
let size = NSSize(width: rep.pixelsWide + pad * 2, height: rep.pixelsHigh + pad * 2)
let canvas = NSImage(size: size)
canvas.lockFocus()
NSColor.white.setFill()
NSRect(origin: .zero, size: size).fill()
NSGraphicsContext.current?.imageInterpolation = .none
rep.draw(in: NSRect(x: pad, y: pad, width: rep.pixelsWide, height: rep.pixelsHigh))
canvas.unlockFocus()
guard let tiff = canvas.tiffRepresentation,
      let png = NSBitmapImageRep(data: tiff)?.representation(using: .png, properties: [:]) else { exit(1) }
try png.write(to: URL(fileURLWithPath: args[2]))
