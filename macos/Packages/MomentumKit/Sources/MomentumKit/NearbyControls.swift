// SPDX-License-Identifier: GPL-3.0-or-later
import struct MomentumCore.NearbyDevice
import SwiftUI

private func nearbyText(_ key: String) -> String {
    Bundle.module.localizedString(forKey: key, value: nil, table: "Nearby")
}

public struct TailnetPreference: View {
    let enabled: Bool
    let save: @MainActor (Bool) async throws -> Void
    @State private var failed = false
    @State private var saving = false

    public init(enabled: Bool, save: @escaping @MainActor (Bool) async throws -> Void) {
        self.enabled = enabled
        self.save = save
    }

    public var body: some View {
        Section {
            Toggle(nearbyText("prefer_tailscale"), isOn: Binding(get: { enabled }, set: { next in
                saving = true
                Task {
                    defer { saving = false }
                    do { try await save(next); failed = false }
                    catch { failed = true }
                }
            }))
            .disabled(saving)
            if failed { Text(nearbyText("tailscale_error")).foregroundStyle(.red) }
        } footer: {
            Text(nearbyText("tailscale_hint"))
        }
    }
}

public struct LastSyncAddress: View {
    private let device: NearbyDevice

    public init(_ device: NearbyDevice) { self.device = device }

    public var body: some View {
        if let ip = device.lastSyncIp {
            Text(verbatim: String(format: nearbyText("last_sync_ip"), ip))
                .foregroundStyle(.secondary)
                .textSelection(.enabled)
                .fixedSize(horizontal: false, vertical: true)
        }
    }
}

public struct PeerEditButton: View {
    let device: NearbyDevice
    let save: @MainActor (String, String) async throws -> Void
    @State private var editing = false
    @State private var name = ""
    @State private var address = ""
    @State private var failed = false
    @State private var saving = false

    public init(device: NearbyDevice, save: @escaping @MainActor (String, String) async throws -> Void) {
        self.device = device
        self.save = save
    }

    public var body: some View {
        Button(nearbyText("edit_device"), systemImage: "pencil") {
            name = device.name
            address = device.manualAddress ?? ""
            failed = false
            editing = true
        }
        .buttonStyle(.borderless)
        .accessibilityValue(device.name)
        #if os(iOS)
        .labelStyle(.iconOnly)
        .frame(minWidth: 44, minHeight: 44)
        #endif
        .sheet(isPresented: $editing) {
            NavigationStack {
                Form {
                    Section {
                        TextField(nearbyText("local_name"), text: $name)
                        TextField(nearbyText("manual_ip"), text: $address)
                            .autocorrectionDisabled()
                            #if os(iOS)
                            .textInputAutocapitalization(.never)
                            #endif
                        if let current = device.address {
                            Text(verbatim: String(format: nearbyText("saved_address"), current))
                                .foregroundStyle(.secondary).textSelection(.enabled)
                        }
                    } footer: {
                        Text(nearbyText("manual_hint"))
                    }
                    if failed { Text(nearbyText("edit_peer_error")).foregroundStyle(.red) }
                }
                .formStyle(.grouped)
                .navigationTitle(nearbyText("edit_device"))
                .toolbar {
                    ToolbarItem(placement: .cancellationAction) {
                        Button(nearbyText("cancel")) { editing = false }
                    }
                    ToolbarItem(placement: .confirmationAction) {
                        Button(nearbyText("save")) {
                            saving = true
                            Task {
                                defer { saving = false }
                                do { try await save(name, address); editing = false }
                                catch { failed = true }
                            }
                        }.disabled(saving)
                    }
                }
            }
            #if os(macOS)
            .frame(minWidth: 420, minHeight: 320)
            #endif
        }
    }
}
