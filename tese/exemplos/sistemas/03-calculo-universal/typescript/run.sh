#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")"
SYSTEM="03-calculo-universal"
LANGUAGE="typescript"
START=$(date +%s%3N)
NODE="${NODE:-node}"
measure_counts() {
  tests=$(printf '%s\n' "$1" | grep -oE '[0-9]+ tests passed' | grep -oE '[0-9]+' | head -1)
  assertions=$(printf '%s\n' "$1" | grep -oE '[0-9]+ assertions' | grep -oE '[0-9]+' | head -1)
  gates=$(printf '%s\n' "$2" | jq -r '[.. | objects | .gates? | select(. != null)] | map(if type == "array" then length elif type == "object" then keys | length else 0 end) | max // 0')
  printf '%s %s %s\n' "$tests" "$assertions" "$gates"
}

case "${1:-all}" in
  all)
    ./run.sh test >/dev/null 2>&1 || exit 1
    ./run.sh verify | jq -e '.status=="pass"' >/dev/null || exit 1
    ./run.sh demo >/dev/null || exit 1
    ./run.sh golden >/dev/null || exit 1
    ;;
  test)
    test_out=$($NODE commit.test.ts 2>/dev/null); test_rc=$?
    printf '%s\n' "$test_out" | head -1
    counts=$(measure_counts "$test_out" "")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    printf '{"status":"%s","tests":%s,"assertions":%s,"system":"%s"}\n' "$([ "$test_rc" -eq 0 ] && echo pass || echo fail)" "$tests" "$assertions" "$SYSTEM"
    [ "$test_rc" -eq 0 ]
    ;;
  verify) ../../../verificar.sh . all ;;
  ctx) ../../../verificar.sh . ctx ;;
  demo) $NODE -e 'import("./commit.ts").then(async m=>{const {stringify}=await import("./json.ts");process.stdout.write(stringify(m.ok("commit",m.projections(m.AST))))})' 2>/dev/null | jq -c '.data.projections.semantic' ;;
  golden) $NODE -e 'import("./commit.ts").then(async m=>{const {stringify}=await import("./json.ts");process.stdout.write(stringify(m.ok("commit",m.projections(m.AST))))})' 2>/dev/null | jq -S -c '.' ;;
  measure)
    test_out=$($NODE commit.test.ts 2>/dev/null); test_rc=$?
    [ "$test_rc" -eq 0 ] || exit 1
    verify_out=$(./run.sh verify 2>/dev/null)
    printf '%s\n' "$verify_out" | jq -e '.status=="pass"' >/dev/null || exit 1
    counts=$(measure_counts "$test_out" "$verify_out")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    gates=$(printf '%s\n' "$counts" | awk '{print $3}')
    golden_sha=$(sha256sum ../golden/commit.json | cut -d' ' -f1)
    elapsed=$(( $(date +%s%3N) - START ))
    status=pass
    [ "$test_rc" -eq 0 ] || status=fail
    printf '{"language":"%s","system":"%s","status":"%s","tests":%s,"assertions":%s,"gates":%s,"golden_sha256":"%s","elapsed_ms":%s,"runner":"native"}\n' "$LANGUAGE" "$SYSTEM" "$status" "$tests" "$assertions" "$gates" "$golden_sha" "$elapsed"
    ;;
  *) printf '{"status":"fail","error":"unmatched.operation"}\n'; exit 2 ;;
esac
