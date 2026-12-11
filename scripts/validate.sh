#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
inventory_file="$(mktemp)"
package_file="$(mktemp)"
trap 'rm -f "$inventory_file" "$package_file"' EXIT
cd "$project_dir"

bash -n scripts/*.sh
cargo fmt --check
cargo clippy --locked --all-targets --all-features -- -D warnings
cargo test --locked --all-features
cargo build --locked --release --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --locked --no-deps --all-features
cargo package --locked --allow-dirty --list > "$package_file"
rg -q '^src/lib.rs$' "$package_file"
rg -q '^README.md$' "$package_file"

if rg -n "unsafe\s*\{" src; then
  echo "first-party unsafe Rust is not allowed" >&2
  exit 1
fi
cargo audit

npm ci
npm run wasm
npm run typecheck
npm run lint
npm test
npm run build
npm run audit:prod
./scripts/contract-drift.sh
./scripts/benchmark.sh
npm run e2e

test -s docs/screenshots/desktop.png
test -s docs/screenshots/mobile.png
for asset in docs/assets/*.svg; do xmllint --noout "$asset"; done
./scripts/language-inventory.sh > "$inventory_file"
diff -u evidence/language-inventory.json "$inventory_file"

echo "all fixed local validation gates passed"
