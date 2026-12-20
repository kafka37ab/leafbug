import UniformTypeIdentifiers

/// Pengganti PhotoLibraryService di Everlast: memilih file buku dari app Files.
enum BookPickerService {
    static let supportedTypes: [UTType] = [.epub, .pdf]
    // TODO: UIDocumentPickerViewController / .fileImporter, akses security-scoped URL
}
