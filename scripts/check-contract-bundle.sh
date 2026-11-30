#!/usr/bin/env bash
set -euo pipefail

repo_root="$(git rev-parse --show-toplevel)"
check_root="$(mktemp -d "${TMPDIR:-/tmp}/norm-contract-check.XXXXXX")"

cleanup() {
  case "$check_root" in
    "${TMPDIR:-/tmp}"/norm-contract-check.*) rm -rf -- "${check_root:?}" ;;
    *) echo "refusing to remove unexpected contract-check path: $check_root" >&2 ;;
  esac
}
trap cleanup EXIT

cd "$repo_root"
# Every shipped bundle: its lock must regenerate byte-identically and its export
# must verify and execute against the compiled candidate under its own suite.
suites=(
  "tests/contract|norm-spec/a1-cli/v1|82"
  "tests/contract-collect-v2|norm-spec/collect-v2-cli/v1|24"
)
index=0
for entry in "${suites[@]}"; do
  IFS='|' read -r contract_dir suite_id case_count <<<"$entry"
  index=$((index + 1))
  bash scripts/update-contract-lock.sh "$contract_dir" "$suite_id" "$case_count"
  if ! git diff --exit-code -- "$contract_dir/bundle.lock.json"; then
    echo "contract bundle lock is stale for $suite_id; regenerate and commit it" >&2
    exit 1
  fi
  bash scripts/export-contract-bundle.sh "$check_root/bundle-$index" "$contract_dir" >/dev/null
  export_paths[index]="$check_root/bundle-$index"
  suite_ids[index]="$suite_id"
done

cargo build -p norm-spec-cli --bins

target_root="${CARGO_TARGET_DIR:-$repo_root/target}"
if [[ "$target_root" != /* ]]; then
  target_root="$repo_root/$target_root"
fi
candidate="$target_root/debug/norm"
runner="$target_root/debug/norm-spec-conformance"
if [[ ! -x "$candidate" ]] || [[ ! -x "$runner" ]]; then
  echo "built contract candidate or runner is unavailable" >&2
  exit 1
fi

for i in "${!export_paths[@]}"; do
  "$runner" --candidate "$candidate" --contract-dir "${export_paths[$i]}" --suite "${suite_ids[$i]}"
done
echo "Locked contract bundles and arbitrary-candidate conformance passed for every suite."
