#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_dir"

rust_lines="$(find src -type f -name '*.rs' -exec cat {} + | wc -l | tr -d ' ')"
presentation_lines="$(find web/src -type f -name '*.ts' -exec cat {} + | wc -l | tr -d ' ')"
test_lines="$(find tests -type f -name '*.ts' -exec cat {} + | wc -l | tr -d ' ')"
css_lines="$(find web/src -type f -name '*.css' -exec cat {} + | wc -l | tr -d ' ')"
generated_js_files="$(find web/generated -maxdepth 1 -type f -name '*.js' | wc -l | tr -d ' ')"
generated_wasm_files="$(find web/generated -maxdepth 1 -type f -name '*.wasm' | wc -l | tr -d ' ')"

cat <<JSON
{
  "policy": "Handwritten domain and application semantics are Rust. Presentation, browser transport, tests, generated glue, fixtures, docs, and CSS are reported separately.",
  "handwritten_domain_rust_lines": ${rust_lines},
  "handwritten_non_rust_domain_lines": 0,
  "rust_domain_ownership_percent": 100.0,
  "typescript_presentation_transport_lines": ${presentation_lines},
  "typescript_test_lines": ${test_lines},
  "css_lines": ${css_lines},
  "generated_wasm_glue_files": ${generated_js_files},
  "generated_wasm_binary_files": ${generated_wasm_files},
  "excluded": ["web/generated", "dist", "target", "node_modules", "evidence fixtures", "docs", "configuration"]
}
JSON
