# Security Policy

Do not disclose vulnerabilities through a public issue. Use GitHub private vulnerability reporting
when available, or contact the shared NB Digital mailbox **nbdigitalsas@gmail.com** with subject
prefix `[NB Hub][Seguridad]`. Include the affected commit, impact and a minimal reproduction
without private data, credentials, recovery phrases or signing keys.

The scope includes the desktop bridge, local host authentication, package/catalog verification,
Mesh pairing, model references, backup parsing and the build/release supply chain. Third-party
services and a compromised operating system are outside this repository's control.

The project is in source development. No unsupported release, platform guarantee, incident
response SLA or external cryptographic audit is implied. Confirmed fixes must include a regression
check and an accurate disclosure of tested scope. Coordinate disclosure with maintainers before
publishing an exploit.

See [security procedure](docs/legal/security-policy.md),
[threat model](docs/audit/threat-model.md) and [supply chain](docs/audit/supply-chain.md).
