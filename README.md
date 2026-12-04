# NB Hub

<p align="center">
  <img src="docs/assets/branding/NB_Hub.svg" alt="NB Hub" width="112" height="112">
</p>

<p align="center">
  <strong>Local desktop hub for the NB Digital suite. On your device, under your control.</strong>
</p>

<p align="center">
  <img alt="License: Apache 2.0" src="https://img.shields.io/badge/license-Apache%202.0-blue.svg">
  <img alt="Version 1.0" src="https://img.shields.io/badge/version-1.0-informational.svg">
  <img alt="Platforms: Linux, Windows, macOS" src="https://img.shields.io/badge/platforms-Linux%20%7C%20Windows%20%7C%20macOS-lightgrey.svg">
  <img alt="Built with Rust and Tauri 2" src="https://img.shields.io/badge/Rust%20%2B%20Tauri%202-runtime-orange.svg">
  <img alt="Svelte 5" src="https://img.shields.io/badge/Svelte%205-interface-ff3e00.svg">
  <img alt="Zero telemetry" src="https://img.shields.io/badge/telemetry-none-success.svg">
</p>

<p align="center">
  <strong>English</strong> · <a href="README.es.md">Español</a>
</p>

---

## TL;DR

NB Hub is the free, open-source desktop hub of NB Digital. It coordinates installation,
verified updates, shared AI resources, local device pairing, encrypted backups and explicit
application permissions while letting every application keep ownership of its own data and rules.
It runs locally without telemetry, needs no account, and opens outgoing network connections only
when you explicitly trigger update checks, downloads or catalog incorporation.

## Features

| Area | What you get |
| --- | --- |
| **Applications** | Six-app overview, dynamic pre-computed filters, bounded local discovery, executable selection and per-user signed package install, pause, resume, update and removal |
| **Connections** | Supervised local service over Unix sockets / Named Pipes, persistent authorization with **NB Sound** across restarts and bilateral backup-frequency sync |
| **NB Mesh** | Local device pairing over TLS 1.3 and Ed25519 with OS hostname defaults, manual or QR invitations, bilateral SAS verification and persistent revocation |
| **AI Models** | Shared verified local model storage with cryptographic catalog verification and pause/resume controls |
| **Backups** | Sovereign BIP-39 recovery key custody in native OS keyring and authenticated offline `.nbbackup` encryption and verification |
| **NB Cloud / Turbo** | Offline-first local size estimation and request queues; remote connectors stay disconnected without explicit action |
| **Interface** | Spanish, English and Portuguese switched instantly; Material, Cupertino and Fluent design languages, 100 official themes, five bundled local fonts and native `75%`–`150%` scaling |

## Privacy guarantees

Enforced by code, architecture contracts and automated checks. See [PRIVACY.md](PRIVACY.md) and
[audit](docs/audit/README.md).

- **Zero telemetry.** No analytics, crash dumps or usage tracking.
- **Per-app isolation.** NB Hub never reads private application databases or grants permissions simply by detecting an installed executable.
- **Explicit network actions.** Opening NB Hub does not contact remote endpoints; checks, package downloads and catalog verification run only on explicit request.
- **Native keyring custody.** Identity keys and Sovereign BIP-39 keys stay in the operating system keyring.

## Architecture at a glance

```mermaid
flowchart LR
  UI["Desktop UI<br/>Svelte 5 + TypeScript<br/>Material / Cupertino / Fluent"] -- "Tauri IPC" --> HOST["Desktop Host<br/>Rust + Tauri 2"]
  HOST -- "Unix socket / Named Pipe" --> SVC["nb-service<br/>broker · discovery · resources"]
  SVC --> MESH["NB Mesh<br/>TLS 1.3 + Ed25519"]
  SVC --> BACK["Respaldos<br/>BIP-39 + .nbbackup"]
  SVC <--> APP["Authorized NB Apps<br/>(NB Sound)"]
```

More detail in [docs/architecture](docs/architecture/README.md) (Spanish).

## Screenshots and video

[![NB Hub 1.0 walkthrough](docs/assets/screenshots/demo-poster.webp)](docs/assets/video/nb-hub-demo.mp4)

*A short walkthrough recorded from the application ([MP4](docs/assets/video/nb-hub-demo.mp4)).*

| Applications | Connections & NB Mesh | Shared AI Models |
| --- | --- | --- |
| ![Applications hub with dynamic filters and profile greeting](docs/assets/screenshots/apps.webp) | ![Connections: this computer, the linked apps and NB Mesh setup](docs/assets/screenshots/connections.webp) | ![Resources view showing shared verified AI model storage](docs/assets/screenshots/resources-models.webp) |

| Backups & Sovereign Key | NB Cloud / NB Turbo | Appearance |
| --- | --- | --- |
| ![Resources view for BIP-39 Sovereign Key and .nbbackup containers](docs/assets/screenshots/resources-backups.webp) | ![Resources view for offline-first estimators and queues](docs/assets/screenshots/resources-cloud.webp) | ![Appearance settings with design languages, 100 themes and local fonts](docs/assets/screenshots/settings.webp) |

| Profile |
| --- |
| ![Profile view with display name and picture, separate from Settings](docs/assets/screenshots/profile.webp) |

Names and workspace identifiers shown in these images belong to a synthetic demonstration profile.

## Quick install

Download the package for your platform from the
[release page](https://github.com/nb-digital-hq/nb-hub/releases)
and verify it against `hub-release.json` and `hub-release.json.sig` using `nbctl hub-release verify` and [distribution/hub.pub](distribution/hub.pub).

| System | Package |
| --- | --- |
| Debian, Ubuntu and derivatives | `.deb` |
| Fedora, openSUSE and derivatives | `.rpm` |
| Arch and any other distribution | `.tar.gz` (uses the system WebKitGTK) |
| Portable, no installation | AppImage |
| Windows 10 and 11 | `-setup.exe` or `.msi` |
| macOS on Apple Silicon | `.dmg` / `.app.tar.gz` |

Linux is natively tested on desktop. Windows and macOS packages are built and signed by CI **without testing on physical hardware** and carry no commercial Microsoft Authenticode or Apple Developer ID certificate.

## Build and verify

Requires Rust 1.98+, Node 22.18+, pnpm 11 and the platform libraries required by Tauri.

```bash
pnpm --dir apps/desktop install --frozen-lockfile
node scripts/verify.mjs
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace
node scripts/build-preview.mjs
./scripts/open-preview.sh
```

## Documentation

| If you want to... | Read |
| --- | --- |
| Use the application | [User guide](docs/user/README.md) |
| Understand architecture | [Architecture](docs/architecture/README.md) |
| Review decisions | [ADR index](docs/adr/README.md) |
| Review audit evidence | [Audit reports](docs/audit/README.md) |
| Contribute | [CONTRIBUTING.md](CONTRIBUTING.md) and [Developer guide](docs/developer/README.md) |
| Work with an AI agent | [AGENTS.md](AGENTS.md) |

## Source and licensing

Canonical repository: <https://github.com/nb-digital-hq/nb-hub>.
Code is licensed under [Apache-2.0](LICENSE). [NOTICE](NOTICE) preserves attribution and the
NB Digital / NB Hub trademark boundary. Third-party components and complete license texts are
listed in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).
