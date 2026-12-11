#!/usr/bin/env bash
set -uo pipefail
cd "$(dirname "$0")" || exit 70
cmd="${1:-}"
IMG="docker.io/library/eclipse-temurin:25-jdk"
java_cmd() { podman run --rm -v "$PWD:/work:Z" -w /work "$IMG" "$@" 2>/dev/null; }
javac_run() { java_cmd sh -c "rm -rf /tmp/fat-out && mkdir -p /tmp/fat-out && javac -d /tmp/fat-out /work/*.java && $1"; }
measure_counts() {
  tests=$(printf '%s\n' "$1" | grep -c '^ok ')
  assertions=$(grep -hEo '\bcheck\(' *Test.java | wc -l)
  gates=$(printf '%s\n' "$2" | jq -r '[.. | objects | .gates? | select(. != null)] | map(if type == "array" then length elif type == "object" then keys | length else 0 end) | max // 0')
  printf '%s %s %s\n' "$tests" "$assertions" "$gates"
}

case "$cmd" in
  test)
    test_out=$(javac_run 'for t in IssueInvoiceTest AddDiscountTest CancelInvoiceTest; do java -cp /tmp/fat-out "$t" || exit 1; done') || exit 70
    printf '%s\n' "$test_out" | grep '^ok '
    ;;
  verify) ../../../verificar.sh . all ;;
  ctx) ../../../verificar.sh . ctx ;;
  demo)
    javac_run 'java -cp /tmp/fat-out Main semantic' || exit 70
    ;;
  golden)
    cat golden/issue_invoice.json golden/add_discount.json golden/cancel_invoice.json golden/unmatched.json
    ;;
  measure)
    started=$(date +%s%3N)
    test_out=$(./run.sh test 2>/dev/null); test_rc=$?
    ver_out=$(./run.sh verify 2>/dev/null); ver_rc=$?
    counts=$(measure_counts "$test_out" "$ver_out")
    tests=$(printf '%s\n' "$counts" | awk '{print $1}')
    assertions=$(printf '%s\n' "$counts" | awk '{print $2}')
    gates=$(printf '%s\n' "$counts" | awk '{print $3}')
    rc=0
    for v in issue_invoice add_discount cancel_invoice; do
      javac_run "java -cp /tmp/fat-out Main run $v" > "/tmp/fat-java-$v.json" 2>/dev/null
      cmp -s "/tmp/fat-java-$v.json" "golden/$v.json" || rc=1
    done
    elapsed=$(( $(date +%s%3N) - started ))
    status=pass; [ "$test_rc" -eq 0 ] && [ "$ver_rc" -eq 0 ] && [ "$rc" -eq 0 ] || status=fail
    jq -cn --arg language java --arg system 01-faturamento --arg status "$status" \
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
    javac_run "java -cp /tmp/fat-out Main run ${2:-}" || exit 70
    ;;
  *)
    printf 'run.sh: all|test|verify|ctx|golden|measure\n' >&2
    exit 2
    ;;
esac
