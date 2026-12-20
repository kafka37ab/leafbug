import Foundation

/// Klien HTTP ke server desktop (lihat desktop/src-tauri/src/server.rs).
final class Transfer {
    let pairing: PairingInfo
    init(pairing: PairingInfo) { self.pairing = pairing }

    private func endpoint(_ path: String) -> URL {
        URL(string: "http://\(pairing.host):\(pairing.port)\(path)")!
    }

    // TODO: hello(), upload(fileURL:), syncProgress(), finish() — kirim token di header
}
