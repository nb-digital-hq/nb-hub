# Privacy Statement

NB Hub runs locally without requiring an account, email address or telemetry. It stores its
own preferences, public trust records, authorized resources and explicit operation state.
It does not read private databases or configuration files of other suite applications.

Network access has specific purposes: user-requested signed downloads/update checks, explicitly
enabled local Mesh connections and optional mDNS discovery. Discovery does not grant trust.
Cloud/Turbo remote connectors are disconnected in Step 1. A locally stored anonymous token is
not a remote connection, balance or completed upload.

BIP-39 phrases and anonymous tokens are held in memory or, with separate consent, in the native
keychain. They are not stored in plain preference files or logs. Backup manifests and contents are
encrypted; file sizes remain observable. Consumer references may disclose a model path only to
authorized clients. Same-user malware and a compromised operating system are outside IPC isolation.

See the [privacy audit](docs/audit/privacy.md), [threat model](docs/audit/threat-model.md) and
[data protection policy](docs/legal/data-protection.md). Do not include personal data or secrets
in bug reports. Vulnerabilities follow [SECURITY.md](SECURITY.md).
