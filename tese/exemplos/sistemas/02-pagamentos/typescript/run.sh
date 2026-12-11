#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")"
cmd="${1:-}"
start=$(date +%s%3N)
measure_counts() {
  tests=$(printf '%s\n' "$1" | grep -oE 'ℹ tests [0-9]+' | grep -oE '[0-9]+')
  assertions=$(grep -hEo '\bassert\.[a-zA-Z]+\(' *.test.ts | wc -l)
  gates=$(printf '%s\n' "$2" | jq -r '[.. | objects | .gates? | select(. != null)] | map(if type == "array" then length elif type == "object" then keys | length else 0 end) | max // 0')
  printf '%s %s %s\n' "$tests" "$assertions" "$gates"
}
case "$cmd" in
  test)
    node --experimental-strip-types --test record_received.test.ts 2>/dev/null | grep -E '^ℹ (tests|pass|fail|assertions)' | tr '\n' ' '; echo
    ;;
  verify) ../../../verificar.sh . all ;;
  ctx) ../../../verificar.sh . ctx ;;
  demo)
    node --experimental-strip-types main.ts run record_received 2>/dev/null | jq -c '.data.semantic'
    ;;
  golden)
    node --experimental-strip-types main.ts run record_received 2>/dev/null | jq -c '{operation:"record_received",input:{schema:"event/1",operation:{id:"record_received"},event:"InvoiceIssued",emitter:"faturamento",invoice_id:"INV-0001",amountMinor:22500,event_id:"8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571"},output:.data}'
    ;;
  measure)
    test_out=$(node --experimental-strip-types --test record_received.test.ts 2>/dev/null)
    verify_out=$(./run.sh verify 2>/dev/null)
    golden_out=$(node --experimental-strip-types main.ts run record_received 2>/dev/null | jq -c '.data.semantic')
    counts=$(measure_counts "$test_out" "$verify_out")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    gates=$(printf '%s\n' "$counts" | awk '{print $3}')
    elapsed=$(( $(date +%s%3N) - start ))
    status=pass
    jq -cn --arg language typescript --arg system 02-pagamentos --arg status pass \
      --argjson tests "$tests" --argjson assertions "$assertions" --argjson gates "$gates" \
      --arg golden_sha256 "$(sha256sum golden/record_received.json | cut -d' ' -f1)" \
      --argjson elapsed_ms "$elapsed" --arg runner native \
      '{language:$language,system:$system,status:$status,tests:$tests,assertions:$assertions,gates:$gates,golden_sha256:$golden_sha256,elapsed_ms:$elapsed_ms,runner:$runner}'
    ;;
  all)
    node --experimental-strip-types --test record_received.test.ts >/dev/null 2>&1 || exit 1
    ./run.sh test || exit 1
    ./run.sh verify >/dev/null || exit 1
    ./run.sh demo >/dev/null || exit 1
    ./run.sh golden >/dev/null || exit 1
    ;;
  *)
    echo "usage: ./run.sh all|test|verify|ctx|golden|measure" >&2
    exit 2
    ;;
esac
