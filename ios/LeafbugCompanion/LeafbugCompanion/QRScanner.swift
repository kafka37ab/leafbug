import Foundation

/// Hasil pemindaian QR dari desktop: leafbug://pair?h=<ip>&p=<port>&t=<token>
struct PairingInfo {
    let host: String
    let port: Int
    let token: String

    init?(url: URL) {
        guard url.scheme == "leafbug", url.host == "pair",
              let c = URLComponents(url: url, resolvingAgainstBaseURL: false),
              let h = c.queryItems?.first(where: { $0.name == "h" })?.value,
              let p = c.queryItems?.first(where: { $0.name == "p" })?.value.flatMap(Int.init),
              let t = c.queryItems?.first(where: { $0.name == "t" })?.value
        else { return nil }
        host = h; port = p; token = t
    }
}

// TODO: AVCaptureSession + AVCaptureMetadataOutput (.qr) dibungkus UIViewControllerRepresentable
