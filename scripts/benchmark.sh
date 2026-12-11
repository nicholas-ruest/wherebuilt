#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
actual_file="$(mktemp)"
trap 'rm -f "$actual_file"' EXIT

cd "$project_dir"
cargo run --locked --quiet --bin benchmark > "$actual_file"
diff -u evidence/frontier-result.json "$actual_file"
echo "frontier benchmark matches the frozen result"
