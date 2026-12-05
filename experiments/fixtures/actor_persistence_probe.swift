import Foundation

actor Store {
    private var cache = 1
    private let url: URL
    init(url: URL) { self.url = url }
    func save(_ n: Int) throws {
        cache = n
        try Data(String(n).utf8).write(to: url, options: .atomic)
    }
    func read() -> Int { cache }
}
@main struct Probe {
    static func main() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: false)
        defer { try? FileManager.default.removeItem(at: root) }
        let store = Store(url: root.appendingPathComponent("absent/state"))
        do { try await store.save(2); fatalError("expected failure") }
        catch { print("atomic write failed as expected") }
        let cached = await store.read()
        precondition(cached == 2)
        precondition(!FileManager.default.fileExists(atPath: root.appendingPathComponent("absent/state").path))
        print("actor isolation did not imply durable commit")
    }
}
