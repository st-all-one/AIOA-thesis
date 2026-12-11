#!/usr/bin/env bash
set -uo pipefail
root="$(cd "$(dirname "$0")" && pwd)"
out="$root/medicoes.jsonl"
: > "$out"
fail=0
literal_pattern='"(tests|assertions|gates)"[[:space:]]*:[[:space:]]*[0-9]+|--argjson[[:space:]]+(tests|assertions|gates)[[:space:]]+[0-9]+|(tests|assertions|gates)=[0-9]+|\$([a-z_]+)="?(tests|assertions|gates)"?[[:space:]]*=[[:space:]]*[0-9]+'
check_measure() {
  local measure_path="$1" runner_path="$2" measure_status measure_tests measure_gates
  measure_status=$(jq -r '.status // empty' "$measure_path")
  measure_tests=$(jq -r '.tests // empty' "$measure_path")
  measure_gates=$(jq -r '.gates // empty' "$measure_path")
  if [ "$measure_status" != pass ]; then
    printf 'status inválido em %s: %s\n' "$runner_path" "$measure_status" >&2
    return 1
  fi
  if ! [[ "$measure_tests" =~ ^[0-9]+$ ]] || [ "$measure_tests" -le 0 ]; then
    printf 'tests inválido em %s: %s\n' "$runner_path" "$measure_tests" >&2
    return 1
  fi
  if ! [[ "$measure_gates" =~ ^[0-9]+$ ]] || [ "$measure_gates" -ne 15 ]; then
    printf 'gates inválido em %s: %s\n' "$runner_path" "$measure_gates" >&2
    return 1
  fi
  while IFS=: read -r line match; do
    case "$match" in
      *'$(printf'*|*'$(./run.sh'*|*'$(go '*) continue ;;
    esac
    printf 'measure com literal detectável: %s:%s: %s\n' "$runner_path" "$line" "$match" >&2
    return 1
  done < <(grep -nE "$literal_pattern" "$runner_path")
}
for system in "$root"/sistemas/*; do
  [ -d "$system" ] || continue
  sid="$(basename "$system")"
  for impl in "$system"/{rust,typescript,go,php,java}; do
    [ -x "$impl/run.sh" ] || { printf 'missing run.sh: %s\n' "$impl" >&2; fail=1; continue; }
    measure_tmp="$(mktemp)"
    if ! (cd "$impl" && ./run.sh measure 2>/dev/null) > "$measure_tmp"; then
      printf 'measure falhou: %s\n' "$impl" >&2
      rm -f "$measure_tmp"
      fail=1
      continue
    fi
    if ! jq -e . "$measure_tmp" >/dev/null 2>&1; then
      printf 'JSON inválido: %s\n' "$impl" >&2
      rm -f "$measure_tmp"
      fail=1
      continue
    fi
    if ! check_measure "$measure_tmp" "$impl/run.sh"; then
      rm -f "$measure_tmp"
      fail=1
      continue
    fi
    lines="$(find "$impl" -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.go' -o -name '*.php' -o -name '*.java' \) \
      -not -path '*/target/*' -not -path '*/node_modules/*' \
      -not -path '*/obj/*' -not -path '*/build/*' -not -path '*/out/*' -not -path '*/bin/*' -not -path '*/golden/*' \
      -exec cat {} + 2>/dev/null | grep -c '[^[:space:]]' || true)"
    bytes="$(wc -c < "$impl/MODULE.md" | tr -d ' ')"
    jq -c --arg system "$sid" --argjson source_lines "${lines:-0}" --argjson module_bytes "$bytes" \
      '. + {system:$system, source_lines:$source_lines, module_bytes:$module_bytes}' "$measure_tmp" >> "$out"
    rm -f "$measure_tmp"
  done
done
jq -r '[.system,.language,.status,(.tests|tostring),(.assertions|tostring),(.gates|tostring),(.source_lines|tostring),(.module_bytes|tostring),(.elapsed_ms|tostring),.runner] | @tsv' "$out" \
  | column -t -N SYSTEM,LANG,STATUS,TESTS,ASSERTIONS,GATES,LINES,MODULE_BYTES,ELAPSED_MS,RUNNER
printf '\njsonl: %s\n' "$out"
exit "$fail"
