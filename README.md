# SignBox

Private iOS sideloading development project.

## Foundation status

- KSign is the base project; its original interface and tab structure are preserved.
- The app display name is changed to **SignBox**.
- Bundle identifier: `com.devjailed.signbox`.
- SideInstaller is a reference for the Apple ID login flow only. No SideInstaller pairing or WireGuard features are in scope.
- AltStore settings adaptation and the Apple login integration are not yet complete.

The current source foundation archive is being prepared separately for inspection. This repository currently contains the build workflow and this status file; it does not yet contain the complete KSign source tree, so the IPA workflow must not be treated as a successful app build.

## Build

The workflow is in `.github/workflows/main.yml`. It can build only after the KSign project and its required dependencies are present in the repository.

## Licensing

Keep upstream license notices and dependency attributions intact. Review the licenses of each component before any redistribution.
