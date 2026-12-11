#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")" || exit 70
cmd="${1:-}"
bin="./target/debug/faturamento"

build() { cargo build --offline >/dev/null 2>&1; }
measure_counts() {
  tests=$(printf '%s\n' "$1" | grep '^test result:' | awk '{split($0,a,";"); split(a[1],b," "); sum+=b[4]} END{print sum+0}')
  assertions=$(grep -hEo 'assert(_eq|_ne)?!\(' src/*.test.rs | wc -l)
  gates=$(printf '%s\n' "$2" | jq -r '[.. | objects | .gates? | select(. != null)] | map(if type == "array" then length elif type == "object" then keys | length else 0 end) | max // 0')
  printf '%s %s %s\n' "$tests" "$assertions" "$gates"
}

case "$cmd" in
  test)
    build || exit 70
    cargo test --offline --quiet 2>/dev/null | grep -E '^test result:' >&2
    exit "${PIPESTATUS[0]}"
    ;;
  verify) ../../../verificar.sh . all ;;
  ctx) ../../../verificar.sh . ctx ;;
  demo)
    build || exit 70
    "$bin" semantic
    ;;
  golden)
    build || exit 70
    cat golden/issue_invoice.json golden/add_discount.json golden/cancel_invoice.json golden/unmatched.json
    ;;
  measure)
    build || exit 70
    started=$(date +%s%3N)
    test_out=$(./run.sh test 2>&1); test_rc=$?
    ver_out=$(./run.sh verify 2>&1); ver_rc=$?
    counts=$(measure_counts "$test_out" "$ver_out")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    gates=$(printf '%s\n' "$counts" | awk '{print $3}')
    "$bin" run issue_invoice >/tmp/fat-rust-1.json 2>/dev/null
    "$bin" run add_discount >/tmp/fat-rust-2.json 2>/dev/null
    "$bin" run cancel_invoice >/tmp/fat-rust-3.json 2>/dev/null
    cmp -s /tmp/fat-rust-1.json golden/issue_invoice.json && cmp -s /tmp/fat-rust-2.json golden/add_discount.json && cmp -s /tmp/fat-rust-3.json golden/cancel_invoice.json
    golden_rc=$?
    elapsed=$(( $(date +%s%3N) - started ))
    status=pass
    [ "$test_rc" -eq 0 ] && [ "$ver_rc" -eq 0 ] && [ "$golden_rc" -eq 0 ] || status=fail
    jq -cn --arg language rust --arg system 01-faturamento --arg status "$status" \
      --argjson tests "$tests" --argjson assertions "$assertions" --argjson gates "$gates" \
      --arg golden_sha256 "$(sha256sum golden/issue_invoice.json | cut -d' ' -f1)" \
      --argjson elapsed_ms "$elapsed" --arg runner native \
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
    build || exit 70
    "$bin" run "${2:-}"
    ;;
  *)
    printf 'run.sh: all|test|verify|ctx|golden|measure\n' >&2
    exit 2
    ;;
esac
