# Changelog

All notable changes to NB Hub are documented in this file. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the project uses [Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-11

First release of NB Hub.

### Added

- Resident desktop shell shared with NB Sound, NB Books and NB SelfCare: collapsible sidebar, 100 suite themes,
  Tonal, Soft and Crisp design languages, five bundled local font families, interface scale from 75 % to
  150 % and Spanish, English and Portuguese with instant switching.
- Applications view with bounded local discovery, cards for the six suite apps, filters, four view densities, a
  greeting with the system user name and signed per-user package management (`tar.gz`, `deb`, `rpm`, `AppImage`,
  `exe`, `msi`, `app.tar.gz`, `dmg`).
- Background mode for the suite: NB Sound, NB Books and NB SelfCare keep NB Hub running without a window while
  they are open. Closing the window can keep NB Hub in the tray or quit it, as chosen in Settings.
- Persistent local link with NB Sound, NB Books and NB SelfCare over a Unix socket on Linux: approval inside each
  app, shared backup frequency in both directions, authorization that survives restarts and explicit revocation. The
  Hub transport also builds for macOS (Unix socket) and Windows (named pipe); the applications enable the link on
  Linux.
- NB Mesh local device pairing over TLS 1.3 and Ed25519, with manual and QR invitations, bilateral code
  verification and persistent revocation.
- Resources view for signed shared AI model storage, a BIP-39 recovery phrase kept in the native keyring with
  offline `.nbbackup` encryption and verification, and offline NB Cloud and NB Turbo estimators and queues.
- Self-update signed with the suite editorial key, inside Settings > About.
- Embedded offline licenses and third-party notices.

### Platforms

Linux desktop builds, unit and integration suites, Rustdoc, documentation guards and live WebKitGTK rendering are
verified natively. Windows and macOS packages are built and tested in native CI but have not been run on a real
desktop, and carry no Authenticode or Apple Developer ID signature.
