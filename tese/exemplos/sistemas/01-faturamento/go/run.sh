#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")" || exit 70
cmd="${1:-}"
IMG="docker.io/library/golang:1.25"
go_cmd() { podman run --rm -v "$PWD:/work:Z" -w /work "$IMG" "$@" 2>/dev/null; }
measure_counts() {
  tests=$(printf '%s\n' "$1" | jq -r 'select(.Action=="pass" and (.Test//"") != "") | .Test' | sort -u | wc -l)
  assertions=$(grep -hEo '\bt\.(Fatal|Fatalf|Error|Errorf)\(' *_test.go | wc -l)
  gates=$(printf '%s\n' "$2" | jq -r '[.. | objects | .gates? | select(. != null)] | map(if type == "array" then length elif type == "object" then keys | length else 0 end) | max // 0')
  printf '%s %s %s\n' "$tests" "$assertions" "$gates"
}
case "$cmd" in
  test)
    go_cmd go test -count=1 -json ./... | jq -r 'select(.Action == "pass" and (.Test // "") != "") | "ok " + .Test'
    ;;
  verify) ../../../verificar.sh . all ;;
  ctx) ../../../verificar.sh . ctx ;;
  demo)
    go_cmd go run . semantic
    ;;
  golden)
    cat golden/issue_invoice.json golden/add_discount.json golden/cancel_invoice.json golden/unmatched.json
    ;;
  measure)
    started=$(date +%s%3N)
    test_out=$(go_cmd go test -count=1 -json ./... 2>/dev/null); test_rc=$?
    ver_out=$(./run.sh verify 2>/dev/null); ver_rc=$?
    counts=$(measure_counts "$test_out" "$ver_out")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    gates=$(printf '%s\n' "$counts" | awk '{print $3}')
    rc=0
    for v in issue_invoice add_discount cancel_invoice; do
      ok=0
      for attempt in 1 2; do
        go_cmd go run . run "$v" > "/tmp/fat-go-$v.json" 2>/dev/null
        if cmp -s "/tmp/fat-go-$v.json" "golden/$v.json"; then ok=1; break; fi
      done
      [ "$ok" -eq 1 ] || rc=1
    done
    elapsed=$(( $(date +%s%3N) - started ))
    status=pass; [ "$test_rc" -eq 0 ] && [ "$ver_rc" -eq 0 ] && [ "$rc" -eq 0 ] || status=fail
    jq -cn --arg language go --arg system 01-faturamento --arg status "$status" \
      --argjson tests "$tests" --argjson assertions "$assertions" --argjson gates "$gates" \
      --arg golden_sha256 "$(sha256sum golden/issue_invoice.json | cut -d' ' -f1)" \
      --argjson elapsed_ms "$elapsed" --arg runner podman \
      '{language:$language,system:$system,status:$status,tests:$tests,assertions:$assertions,gates:$gates,golden_sha256:$golden_sha256,elapsed_ms:$elapsed_ms,runner:$runner}'
    ;;
  all)
    ./run.sh test >/dev/null || exit 1
    ./run.sh verify >/dev/null || exit 1
    ./run.sh demo >/dev/null || exit 1
    ./run.sh golden >/dev/null || exit 1
    ./run.sh measure >/dev/null || exit 1
    printf 'all: pass\n' >&2
    ;;
  run)
    go_cmd go run . run "${2:-}"
    ;;
  *)
    printf 'run.sh: all|test|verify|ctx|golden|measure\n' >&2
    exit 2
    ;;
esac
