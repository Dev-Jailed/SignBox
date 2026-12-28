# SignBox

Private development project based on the KSign iOS app. The original KSign interface and tab structure are retained.

## Build pipeline

GitHub Actions checks out the upstream KSign source, applies the maintained SignBox SettingsView patch and app identity, then builds an unsigned iOS IPA. The build artifact is available from the Actions run when the build succeeds.

- Upstream source: https://github.com/Nyasami/Ksign
- SignBox settings patch: `signbox-patches/SettingsView.swift`
- App display name: `SignBox`
- Bundle identifier: `com.devjailed.signbox`

## Settings adaptation

The Settings tab keeps KSign's original navigation and working features. The maintained patch adds:
- Export the selected signing certificate (`.p12`) through the iOS share sheet.
- Clear temporary network and image cache data.
- Keep the existing certificates, logs, appearance, app icon, signing options, installation, archive, directories, and reset functions.

AltStore-only features that have no matching SignBox/KSign backend (such as Remote AltServer pairing, AltStore background refresh, and exploit-specific switches) are not shown as fake controls.

## Apple account authentication

Apple Login is **not yet integrated**. The SideInstaller authentication implementation is being evaluated as a separate Rust/Swift FFI component. No login success or account state is simulated.

## Licensing

This project retains upstream notices. Review the KSign GPL-3.0 and all third-party component licenses before redistribution or combining components. SideInstaller-derived authentication code has additional license and attribution requirements; its terms must be followed if that code is incorporated.
