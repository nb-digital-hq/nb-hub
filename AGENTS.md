# AGENTS.md: operating contract for automated contributors

This file is the working contract of the repository for any automated coding tool and for humans who want the
same rules in one place. It applies **without anyone having to repeat it**. Tool-specific configuration is never
versioned in this repository and must never duplicate or contradict this file.

The project documentation is written in Spanish; this file and the root community files are in English. Code
identifiers and comments are in Spanish.

---

## 1. Before writing code

Read [README.md](README.md), the [Constitution](docs/architecture/constitution.md), the
[capability ownership model](docs/architecture/capabilities.md) and the contract under
`docs/architecture/contracts/` that the change touches.

## 2. Ownership and privacy

* Applications own domain rules, private databases and confirmed revisions. NB Hub uses explicit ports.
* Never read another app's private database or configuration, move its engine into NB Hub or invent capabilities.
* A write is confirmed only by the owner, with revision comparison and persistence in one transaction.
* Fixtures are never registered as real apps. Temporary SQLite tests do not prove a real integration.
* Keep credentials, phrases, private paths and content out of logs, arguments and errors.
* Preserve existing user changes, data and dependency/license provenance.

## 3. Scope

NB Hub 1.0.0 manages NB Sound, NB Books and NB SelfCare. NB Capital, NB Vault and NB Memory appear in the catalog as
not yet published and expose no capabilities. Changes to the owner applications are made in their own repositories.
The suite icon catalog (`apps/desktop/src/iconos.ts` and `apps/desktop/src/SuiteIcon.svelte`) stays synchronized
with the NB Digital suite specification.

## 4. Verification

Run `node scripts/verify.mjs` and strict Rustdoc after every change. After host or contract changes also run:

```bash
cargo run --locked -p nbctl -- ping
cargo run --locked -p nbctl -- capabilities
cargo run --locked -p nbctl -- host-check
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --workspace
```

Check visible changes in a native WebKitGTK window with an isolated profile. Clean only the temporary processes,
profiles and keychain accounts the task created. Native CI on Windows and macOS is not the same as running the
desktop there; never claim the latter from the former.

## 5. Source and design

* Document public Rust APIs in Spanish with `# Errors` / `# Panics` where applicable, exported TypeScript APIs with
  JSDoc and Svelte components with `@component`. Comments explain **why**, not what.
* Keep the Material 3 `--m3c-*` roles and canonical colors. Use only the shared SVG catalog at stroke 1.5; never
  alter the seven official application logos.
* Professional register, **no emoji** and no context-free TODOs in source, documentation or commits.

## 6. Commits

```bash
git commit -s -m "feat(service): añadir la capacidad de una app"
```

* Conventional Commits in Spanish; `-s` adds the Developer Certificate of Origin.
* Commits are signed off by NB Digital and carry no tool or co-author trailers.

## 7. What requires asking

* Approving or changing an ADR, adding a dependency or changing a licence.
* Publishing, pushing to a remote, or any outward-facing action.
* Anything that contradicts this file or the Constitution.
