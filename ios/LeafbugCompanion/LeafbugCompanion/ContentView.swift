import SwiftUI

struct ContentView: View {
    var body: some View {
        VStack(spacing: 16) {
            Text("Leafbug").font(.largeTitle.bold())
            Text("Kirim buku ke komputer Anda").foregroundStyle(.secondary)
            // TODO: tombol "Pindai QR" -> QRScanner, "Pilih Buku" -> BookPickerService
        }
        .padding()
    }
}
