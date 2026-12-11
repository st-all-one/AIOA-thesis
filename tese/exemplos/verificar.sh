#!/usr/bin/env bash
# Sinais estáticos e baratos dos 15 gates. Nada aqui inventa evidência: cada gate
# observa um arquivo ou comando real; os limites dos sinais estão em MODULE.md.
# Uso: ./verificar.sh <diretorio-da-implementacao> <all|index.fresh|ctx.always_verifies|gen.only_path|ctx>
set -uo pipefail
impl="${1:-}"
gate="${2:-}"

fail() { printf '%s\n' "$1" >&2; exit 1; }
[ -n "$impl" ] && [ -d "$impl" ] || fail "verificar.sh: diretório de implementação ausente"
cd "$impl" || fail "verificar.sh: não entrou em $impl"

GATES='manifest.valid token.unique surface.exports boundary.imports boundary.data test.located commands.live verify.only_gate ctx.always_verifies index.fresh gen.only_path determinism.injected errors.structured dispatch.fail_loud secrets.absent'
declare -A RESULT=()
failures=()
why=''

mapfile -t SRC < <(find . -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.go' -o -name '*.php' -o -name '*.java' \) \
  ! -path './target/*' ! -path './node_modules/*' ! -path './build/*' ! -path './out/*' \
  ! -path './obj/*' ! -path './bin/*' ! -path './golden/*' | sort)
mapfile -t TESTS < <(for f in "${SRC[@]}"; do case "$f" in *test*|*Test*) printf '%s\n' "$f";; esac; done)

in_files() {
  local pattern="$1"; shift
  [ "$#" -gt 0 ] || return 1
  grep -Eqi -- "$pattern" "$@" >/dev/null 2>&1
}
literal_in_files() {
  local needle="$1"; shift
  [ "$#" -gt 0 ] || return 1
  grep -Fq -- "$needle" "$@" >/dev/null 2>&1
}

manifest_contracts() {
  awk '
    /^---$/ { if (seen++) exit }
    /^  contracts:/ {
      line=$0; sub(/^[^[]*\[/, "", line); sub(/\].*$/, "", line)
      n=split(line, a, ",")
      for (i=1;i<=n;i++) { gsub(/^[[:space:]]+|[[:space:]]+$/, "", a[i]); if (a[i] != "") print a[i] }
    }
    /^  events:/ { in_events=1; next }
    in_events && /^    - id:/ {
      line=$0; sub(/^[[:space:]]*- id:[[:space:]]*/, "", line)
      gsub(/^["\047]|["\047]$/, "", line); if (line != "") print line
    }
    in_events && /^  [a-z]/ { in_events=0 }
  ' MODULE.md 2>/dev/null
}
manifest_tests() {
  awk '
    /^---$/ { if (seen++) exit }
    /^invariants:/ { inv=1; next }
    inv && /^    test:/ {
      line=$0; sub(/^[[:space:]]*test:[[:space:]]*/, "", line)
      gsub(/^["\047]|["\047]$/, "", line); if (line != "") print line
    }
  ' MODULE.md 2>/dev/null
}
manifest_commands() {
  awk -F': ' '/^  (test|verify|context):/ {print $2}' MODULE.md 2>/dev/null
}

manifest_check() {
  local key
  [ -f MODULE.md ] || { why='MODULE.md ausente'; return 1; }
  for key in owner token summary; do
    grep -Eq "^${key}:[[:space:]]*[^[:space:]]" MODULE.md || { why="$key ausente ou vazio em MODULE.md"; return 1; }
  done
  for key in commands invariants; do
    grep -Eq "^${key}:" MODULE.md || { why="seção $key ausente em MODULE.md"; return 1; }
  done
}
token_check() {
  local n value
  n=$(grep -c '^token:' MODULE.md 2>/dev/null || true)
  [ "$n" -eq 1 ] || { why="token declarado $n vezes em MODULE.md"; return 1; }
  value=$(awk -F': ' '/^token:/{print $2; exit}' MODULE.md)
  [ -n "$value" ] || { why='token vazio em MODULE.md'; return 1; }
}
surface_check() {
  local name
  while IFS= read -r name; do
    [ -n "$name" ] || continue
    literal_in_files "$name" "${SRC[@]}" || { why="símbolo $name ausente em código-fonte"; return 1; }
  done < <(manifest_contracts)
}
boundary_imports_check() {
  if in_files '\.\./(01-faturamento|02-pagamentos|03-calculo-universal)/' "${SRC[@]}"; then
    why='código referencia implementação de outro sistema por caminho relativo'; return 1
  fi
}
boundary_data_check() {
  if in_files '\b(SELECT|INSERT|UPDATE)[[:space:]]|DELETE[[:space:]]+FROM' "${SRC[@]}"; then
    why='SQL/ORM cru presente em código-fonte'; return 1
  fi
}
test_located_check() {
  local name f found
  while IFS= read -r name; do
    [ -n "$name" ] || continue
    found=0
    for f in "${TESTS[@]}"; do
      case "$(basename "$f")" in *"$name"*) found=1;; esac
      grep -Fq -- "$name" "$f" 2>/dev/null && found=1
    done
    [ "$found" -eq 1 ] || { why="teste $name ausente em arquivo de teste"; return 1; }
  done < <(manifest_tests)
}
commands_live_check() {
  local command sub
  while IFS= read -r command; do
    [ -n "$command" ] || continue
    case "$command" in
      ./run.sh\ *) sub="${command#./run.sh }" ;;
      *) why="comando $command não usa ./run.sh"; return 1 ;;
    esac
    grep -Eq "^[[:space:]]*${sub}\)" run.sh || { why="subcomando $sub ausente em run.sh"; return 1; }
  done < <(manifest_commands)
}
verify_only_gate_check() {
  local branch
  grep -Eq '^[[:space:]]*verify\)' run.sh || { why='ramo verify ausente em run.sh'; return 1; }
  grep -Eq 'verificar\.sh[[:space:]]+\.[[:space:]]+all' run.sh || { why='verify não chama verificar.sh . all'; return 1; }
  branch=$(awk '/^[[:space:]]*verify\)/{f=1;next} f && /^[[:space:]]*[a-zA-Z_*]+\)/{exit} f' run.sh)
  if printf '%s\n' "$branch" | grep -Eq '"status"[[:space:]]*:[[:space:]]*"pass"|--arg[[:space:]]+status[[:space:]]+pass'; then
    why='ramo verify contém emissor fixo de status pass'; return 1
  fi
}
ctx_always_verifies_check() {
  local command output last
  command=$(awk -F': ' '/^  context:/{print $2; exit}' MODULE.md 2>/dev/null)
  [ "$command" = './run.sh ctx' ] || { why='commands.context não aponta para ./run.sh ctx'; return 1; }
  output=$(./run.sh ctx 2>/dev/null)
  last=$(printf '%s\n' "$output" | tail -n 1)
  [ "$last" = './run.sh verify' ] || { why='saída de ctx não termina em ./run.sh verify'; return 1; }
}
index_fresh_check() {
  local expected actual
  [ -f MODULE.md ] || { why='MODULE.md ausente'; return 1; }
  [ -f index.json ] || { why='index.json ausente'; return 1; }
  expected="sha256:$(sha256sum MODULE.md | cut -d' ' -f1)"
  actual=$(jq -r '.manifestsHash // empty' index.json 2>/dev/null)
  [ "$actual" = "$expected" ] || { why="manifestsHash divergente: $actual"; return 1; }
}
gen_only_path_check() {
  local found=0 payload sidecar marker expected actual
  for payload in golden/*.json; do
    [ -f "$payload" ] || continue
    case "$payload" in *.meta.json) continue;; esac
    found=1
    sidecar="${payload%.json}.meta.json"
    [ -f "$sidecar" ] || { why="sidecar ausente para $payload"; return 1; }
    marker=$(jq -r '.marker // empty' "$sidecar" 2>/dev/null)
    [ "$marker" = '@generated by repo gen — do not edit' ] || { why="marcador ausente em $sidecar"; return 1; }
    expected=$(jq -r '.golden_sha256 // empty' "$sidecar" 2>/dev/null)
    actual=$(sha256sum "$payload" | cut -d' ' -f1)
    [ "$expected" = "$actual" ] || { why="golden_sha256 divergente em $sidecar"; return 1; }
  done
  [ "$found" -eq 1 ] || { why='nenhum golden encontrado'; return 1; }
}
determinism_check() {
  local f ports=() use=()
  for f in "${SRC[@]}"; do case "${f,,}" in *contract*|*adapter*) ports+=("$f");; esac; done
  in_files 'FixedClock|FIXED_CLOCK|fixed_now|Clock|clock|IDGen|FixedIds|FIXED_ID|Hasher|hasher|sha256|hash' "${ports[@]}" \
    || { why='nenhuma porta de relógio/id/hash em contract ou adapter'; return 1; }
  for f in "${SRC[@]}"; do
    case "${f,,}" in *contract*|*adapter*|*composition*|*main*|*cli*|*json*|*projection*|*test*) continue;; esac
    use+=("$f")
  done
  if [ "${#use[@]}" -gt 0 ] && in_files '(^|[^.[:alnum:]_>])(now|rand)\(\)|Date\.now\(\)|time\.Now\(\)|LocalDateTime\.now\(\)|System\.currentTimeMillis\(\)|uniqid\(' "${use[@]}"; then
    why='now()/rand() solto em caso de uso'; return 1
  fi
}
errors_check() {
  local f ok=1
  for f in "${SRC[@]}"; do
    if in_files '\bcode\b' "$f" && in_files '\bmessage\b' "$f" && in_files '\breproduce\b' "$f"; then ok=0; break; fi
  done
  [ "$ok" -eq 0 ] || { why='code/message/reproduce não coexistem em arquivo de erro'; return 1; }
}
dispatch_check() {
  in_files 'unmatched' "${SRC[@]}" || { why='código observável unmatched ausente'; return 1; }
  grep -Eq 'exit[[:space:]]+([1-9][0-9]*|\$\?)|exit\([1-9][0-9]*\)' run.sh \
    || { why='run.sh não sai com código não-zero em erro'; return 1; }
}
secrets_check() {
  local pattern files=()
  shopt -s nullglob
  files=(golden/*.json)
  shopt -u nullglob
  [ "${#files[@]}" -gt 0 ] || { why='nenhum golden ou sidecar encontrado'; return 1; }
  pattern='[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}|/(home|usr|var|tmp|etc|root|Users)/|20[0-9]{2}-[0-9]{2}-[0-9]{2}T|(secret|password)[[:space:]]*[=:]'
  if grep -Eqi -- "$pattern" "${files[@]}"; then why='padrão proibido em golden ou sidecar'; return 1; fi
}

run_gate() {
  local name="$1" fn="$2"
  why=''
  if "$fn"; then RESULT["$name"]=pass; else
    RESULT["$name"]=fail
    failures+=("$name: ${why:-falha sem diagnóstico}")
  fi
}

emit_all() {
  local status=pass gates_json='{' sep='' g system language failures_json
  for g in $GATES; do
    [ -z "$sep" ] || gates_json+=','
    sep=1
    gates_json+="\"$g\":\"${RESULT[$g]:-fail}\""
  done
  gates_json+='}'
  if [ "${#failures[@]}" -gt 0 ]; then
    status=fail
    failures_json=$(printf '%s\n' "${failures[@]}" | jq -R . | jq -sc .)
  else
    failures_json='[]'
  fi
  system=$(basename "$(dirname "$PWD")")
  language=$(awk -F': ' '/^language:/{print $2; exit}' MODULE.md 2>/dev/null)
  printf '{"status":"%s","system":"%s","language":"%s","gates":%s,"failures":%s}\n' \
    "$status" "$system" "$language" "$gates_json" "$failures_json"
}

case "$gate" in
  all)
    run_gate manifest.valid manifest_check
    run_gate token.unique token_check
    run_gate surface.exports surface_check
    run_gate boundary.imports boundary_imports_check
    run_gate boundary.data boundary_data_check
    run_gate test.located test_located_check
    run_gate commands.live commands_live_check
    run_gate verify.only_gate verify_only_gate_check
    run_gate ctx.always_verifies ctx_always_verifies_check
    run_gate index.fresh index_fresh_check
    run_gate gen.only_path gen_only_path_check
    run_gate determinism.injected determinism_check
    run_gate errors.structured errors_check
    run_gate dispatch.fail_loud dispatch_check
    run_gate secrets.absent secrets_check
    emit_all
    ;;
  index.fresh)
    index_fresh_check || fail "index.fresh: $why"
    ;;
  ctx.always_verifies)
    ctx_always_verifies_check || fail "ctx.always_verifies: $why"
    ;;
  ctx)
    awk -F': ' '/^read_first:/{gsub(/^\[|\]$/, "", $2); n=split($2, a, ", "); for (i=1;i<=n;i++) print a[i]; exit}' MODULE.md
    printf '%s\n' './run.sh verify'
    ;;
  gen.only_path)
    gen_only_path_check || fail "gen.only_path: $why"
    ;;
  *)
    fail "verificar.sh: gate desconhecido: $gate"
    ;;
esac
