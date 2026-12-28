//
//  SettingsView.swift
//  SignBox
//
//  Adapted from KSign's original SettingsView. Original UI/tab structure retained.
//  SignBox maintenance actions: certificate export and network-cache clearing.
//

import SwiftUI
import NimbleViews

struct SettingsView: View {
    @AppStorage("feather.selectedCert") private var _storedSelectedCert: Int = 0
    @State private var _showSettingsAlert = false
    @State private var _settingsAlertTitle = ""
    @State private var _settingsAlertMessage = ""
    @FetchRequest(
        entity: CertificatePair.entity(),
        sortDescriptors: [NSSortDescriptor(keyPath: \\CertificatePair.date, ascending: false)],
        animation: .snappy
    ) private var _certificates: FetchedResults<CertificatePair>

    private var selectedCertificate: CertificatePair? {
        guard _storedSelectedCert >= 0, _storedSelectedCert < _certificates.count else { return nil }
        return _certificates[_storedSelectedCert]
    }

    private let _donationsUrl = "https://github.com/sponsors/nyasami"
    private let _githubUrl = "https://github.com/Dev-Jailed/SignBox"
    private let _discordUrl = "https://discord.gg/sfbZfQzVdQ"

    var body: some View {
        NBNavigationView(.localized("Settings")) {
            Form {
                SettingsDonationCellView(site: _donationsUrl)
                _feedback()

                Section {
                    NavigationLink(destination: AppIconView()) {
                        Label(.localized("App Icon"), systemImage: "app.badge")
                    }
                    NavigationLink(destination: AppearanceView()) {
                        Label(.localized("Appearance"), systemImage: "paintbrush")
                    }
                }

                NBSection(.localized("Certificates")) {
                    if let cert = selectedCertificate {
                        CertificatesCellView(cert: cert)
                    } else {
                        Text(.localized("No Certificate"))
                            .font(.footnote)
                            .foregroundColor(.disabled())
                    }
                    NavigationLink(destination: CertificatesView()) {
                        Label(.localized("Certificates"), systemImage: "signature")
                    }
                } footer: {
                    Text(.localized("Add and manage certificates used for signing applications."))
                }

                NBSection("Account & Maintenance") {
                    Button {
                        exportSigningCertificate()
                    } label: {
                        Label("Export Signing Certificate", systemImage: "square.and.arrow.up")
                    }
                    .disabled(selectedCertificate == nil || selectedCertificate.flatMap {
                        Storage.shared.getFile(.certificate, from: $0)
                    } == nil)

                    Button(role: .destructive) {
                        ResetView.clearNetworkCache()
                        _settingsAlertTitle = "Network Cache Cleared"
                        _settingsAlertMessage = "Cached responses, cookies, and cached images were removed. Certificates and signed apps were not changed."
                        _showSettingsAlert = true
                    } label: {
                        Label("Clear Network Cache", systemImage: "trash")
                    }
                } footer: {
                    Text("Export the selected .p12 certificate with its existing password protection, or clear temporary network and image cache data.")
                }

                NBSection(.localized("Features")) {
                    NavigationLink(destination: LogsView(manager: LogsManager.shared)) {
                        Label(.localized("Logs"), systemImage: "apple.terminal")
                    }
                    NavigationLink(destination: AppFeaturesView()) {
                        Label(.localized("App Features"), systemImage: "sparkles")
                    }
                    NavigationLink(destination: ConfigurationView()) {
                        Label(.localized("Signing Options"), systemImage: "gear")
                    }
                    NavigationLink(destination: ArchiveView()) {
                        Label(.localized("Archive & Extraction"), systemImage: "archivebox")
                    }
                    NavigationLink(destination: InstallationView()) {
                        Label(.localized("Installation"), systemImage: "server.rack")
                    }
                }

                _directories()

                Section {
                    NavigationLink(destination: ResetView()) {
                        Label(.localized("Reset"), systemImage: "trash")
                    }
                } footer: {
                    Text("Reset the applications sources, certificates, apps, and general contents.")
                }
            }
            .alert(_settingsAlertTitle, isPresented: $_showSettingsAlert) {
                Button("OK", role: .cancel) { }
            } message: {
                Text(_settingsAlertMessage)
            }
        }
    }

    private func exportSigningCertificate() {
        guard let certificate = selectedCertificate,
              let certificateURL = Storage.shared.getFile(.certificate, from: certificate),
              FileManager.default.fileExists(atPath: certificateURL.path) else {
            _settingsAlertTitle = "Could Not Export Certificate"
            _settingsAlertMessage = "The selected certificate file could not be found."
            _showSettingsAlert = true
            return
        }
        UIActivityViewController.show(activityItems: [certificateURL])
    }

    @ViewBuilder
    private func _feedback() -> some View {
        Section {
            NavigationLink(destination: AboutNyaView()) {
                Label(.localized("About"), systemImage: "info.circle")
            }
            Button(.localized("Telegram Channel"), systemImage: "paperplane.circle") {
                UIApplication.open("https://t.me/KhoinDNS")
            }
            Button(.localized("GitHub Repository"), systemImage: "safari") {
                UIApplication.open(_githubUrl)
            }
            Button(.localized("Discord Server"), systemImage: "safari") {
                UIApplication.open(_discordUrl)
            }
        }
    }

    @ViewBuilder
    private func _directories() -> some View {
        NBSection(.localized("Misc")) {
            Button(.localized("Open Documents"), systemImage: "folder") {
                UIApplication.open(URL.documentsDirectory.toSharedDocumentsURL()!)
            }
            Button(.localized("Open Archives"), systemImage: "folder") {
                UIApplication.open(FileManager.default.archives.toSharedDocumentsURL()!)
            }
        } footer: {
            Text("All of SignBox files except certificates are contained in the documents directory, here are some quick links to these.")
        }
    }
}
