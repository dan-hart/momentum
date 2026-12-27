// SPDX-License-Identifier: GPL-3.0-or-later
import Foundation
import Observation
import MomentumCore

/// Advertise the existing Rust listener while the pairing screen is open.
/// Bonjour only supplies candidates. Trust, codes and sync stay in the core.
@MainActor @Observable
final class LibreSyncBonjour: NSObject, @preconcurrency NetServiceBrowserDelegate, @preconcurrency NetServiceDelegate {
    private static let type = "_libresync._tcp."
    private static let app = "io.github.dan_hart.Momentum"
    private var browser: NetServiceBrowser?
    private var publisher: NetService?
    private var services: [String: NetService] = [:]
    private var results: [String: NearbyDevice] = [:]
    private var localID = ""

    var devices: [NearbyDevice] { results.values.sorted { $0.deviceId < $1.deviceId } }

    func start(_ info: P2pInfo) {
        stop()
        guard (1...65535).contains(info.port) else { return }
        localID = info.deviceId
        let service = NetService(domain: "local.", type: Self.type, name: localID, port: Int32(info.port))
        publisher = service
        service.delegate = self
        service.setTXTRecord(Self.record(for: info))
        service.publish()
        let search = NetServiceBrowser()
        browser = search
        search.delegate = self
        search.searchForServices(ofType: Self.type, inDomain: "local.")
    }

    func stop() {
        browser?.delegate = nil
        browser?.stop()
        browser = nil
        publisher?.delegate = nil
        publisher?.stop()
        publisher = nil
        for service in services.values {
            service.delegate = nil
            service.stop()
        }
        services.removeAll()
        results.removeAll()
    }

    func netServiceBrowser(_ browser: NetServiceBrowser, didFind service: NetService, moreComing: Bool) {
        guard browser === self.browser, service.name != localID, services[service.name] == nil else { return }
        services[service.name] = service
        service.delegate = self
        service.resolve(withTimeout: 8)
    }

    func netServiceBrowser(_ browser: NetServiceBrowser, didRemove service: NetService, moreComing: Bool) {
        guard browser === self.browser else { return }
        let old = services.removeValue(forKey: service.name)
        old?.delegate = nil
        old?.stop()
        results.removeValue(forKey: service.name)
    }

    func netService(_ sender: NetService, didNotResolve errorDict: [String: NSNumber]) {
        guard services[sender.name] === sender else { return }
        sender.delegate = nil
        services.removeValue(forKey: sender.name)
    }

    func netServiceDidResolveAddress(_ sender: NetService) {
        guard services[sender.name] === sender, let txt = sender.txtRecordData() else { return }
        results[sender.name] = Self.resolve(NetService.dictionary(fromTXTRecord: txt),
                                            addresses: sender.addresses ?? [], port: sender.port, localID: localID)
    }

    static func record(for info: P2pInfo) -> Data {
        NetService.data(fromTXTRecord: [
            "app_id": Data(app.utf8), "device_id": Data(info.deviceId.utf8),
            "user_id": Data(info.deviceName.utf8.prefix(240))
        ])
    }

    static func resolve(_ txt: [String: Data], addresses: [Data], port: Int, localID: String) -> NearbyDevice? {
        guard txt["app_id"] == Data(app.utf8), (1...65535).contains(port),
              let rawID = txt["device_id"], let id = String(data: rawID, encoding: .utf8),
              !id.isEmpty, id != localID, let user = txt["user_id"],
              let name = String(data: user, encoding: .utf8), !name.isEmpty else { return nil }
        for data in addresses where data.count >= MemoryLayout<sockaddr_in>.size {
            let socket = data.withUnsafeBytes { $0.loadUnaligned(as: sockaddr_in.self) }
            guard socket.sin_family == AF_INET else { continue }
            let host = withUnsafeBytes(of: socket.sin_addr) { $0.map(String.init).joined(separator: ".") }
            return NearbyDevice(deviceId: id, name: name, address: "\(host):\(port)",
                                lastSeenMs: nil, linked: false)
        }
        return nil
    }

    static func combine(_ native: [NearbyDevice], _ core: [NearbyDevice], linked: [NearbyDevice]) -> [NearbyDevice] {
        var seen = Set(linked.map(\.deviceId))
        return (native + core).filter { seen.insert($0.deviceId).inserted }
    }
}
