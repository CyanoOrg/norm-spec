#!/usr/bin/env bash
set -euo pipefail

if [[ "$#" -lt 1 || "$#" -gt 2 ]]; then
  echo "usage: scripts/export-contract-bundle.sh <empty-destination> [contract-dir]" >&2
  exit 2
fi

repo_root="$(git rev-parse --show-toplevel)"
contract_source="$repo_root/${2:-tests/contract}"
destination="$1"
if [[ ! -d "$contract_source" ]]; then
  echo "contract directory is unavailable: $contract_source" >&2
  exit 2
fi

if [[ -e "$destination" ]] && [[ ! -d "$destination" ]]; then
  echo "contract destination is not a directory: $destination" >&2
  exit 2
fi
mkdir -p "$destination"

if find "$destination" -mindepth 1 -print -quit | grep -q .; then
  echo "contract destination must be empty: $destination" >&2
  exit 2
fi

cp "$contract_source/bundle.lock.json" "$destination/bundle.lock.json"
cp "$contract_source/manifest.tsv" "$destination/manifest.tsv"
cp "$contract_source/requirements.tsv" "$destination/requirements.tsv"
cp -R "$contract_source/expected" "$destination/expected"
cp -R "$contract_source/fixtures" "$destination/fixtures"
cp -R "$contract_source/layouts" "$destination/layouts"
mkdir -p "$destination/schema/profiles"
cp "$repo_root/schema/norm-schema.json" "$destination/schema/norm-schema.json"
cp "$repo_root/schema/profiles/"*.json "$destination/schema/profiles/"

echo "Exported the locked contract bundle from $contract_source to $destination"
