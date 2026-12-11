#!/usr/bin/env bash
set -euo pipefail

project_dir="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$project_dir"

required_exports=(
  seed_corpus_json empty_overlay_json search_json import_corpus_json
  import_github_json import_saved_html_json apply_feedback_json
  overlay_diff_json benchmark_json
)

for export_name in "${required_exports[@]}"; do
  rg -q "export function ${export_name}\(" web/generated/wherebuilt.d.ts
  rg -q "pub fn ${export_name}\(" src/lib.rs
done

required_contract_fields=(
  canonical_ref openable state source_coverage used_exact_fallback
  rugraph_receipt replay_receipt graph_nodes graph_edges
)

for field_name in "${required_contract_fields[@]}"; do
  rg -q "${field_name}" src web/src/types.ts
done

if rg -n "function .*search|const .*search.*=>|class .*Search" web/src --glob '*.ts' | rg -v 'search_json|runSearch|URLSearchParams'; then
  echo "unexpected TypeScript search implementation detected" >&2
  exit 1
fi

echo "WASM exports and checked presentation contract are aligned"
