#!/usr/bin/env bash
set -euo pipefail
hub_root="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$hub_root/target/preview/nb-hub"
