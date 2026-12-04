# Contributing to NB Hub

Read the [constitution](docs/architecture/constitution.md), [architecture](docs/architecture/README.md)
and [coding standards](docs/developer/coding-standards.md) before changing behavior.
Architecture or trust-boundary changes need an ADR and proportionate executable validation.

## Ownership and scope

Applications own their transactions and data. Do not read another application's private database,
copy its engine into the hub or advertise unimplemented capabilities. Fixtures are not real apps.
Do not modify Sound, Books or SelfCare as part of the current Step 1 quality closure.

## Contributions

Use a focused branch and descriptive Conventional Commits. New contributions use a DCO sign-off:

```bash
git commit -s -m "docs(architecture): clarify the model lease contract"
```

You retain copyright and license your contribution under [Apache-2.0](LICENSE); no CLA or
copyright assignment is required. Preserve provenance and third-party notices when reusing code.
Do not rewrite previous contributors' history to add retrospective sign-offs.

## Validation

Run `node scripts/verify.mjs` and the strict Rustdoc command in the
[testing guide](docs/developer/testing.md). Update documentation and provide native evidence for
visible changes. Report platform limits explicitly. Never commit profiles, credentials, signing
keys, downloaded packages or test databases. Retain reviewed screenshots and reproducible tests.

Canonical source: <https://github.com/nb-digital-hq/nb-hub>.
