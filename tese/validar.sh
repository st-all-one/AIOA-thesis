#!/usr/bin/env bash
# Validação da tese oficial. Rode sempre depois de qualquer alteração.
set -uo pipefail
cd "$(dirname "$0")"
issues=0
say() { printf '%s\n' "$*"; }
bad() { printf 'FALHA: %s\n' "$*" >&2; issues=$((issues + 1)); }

mapfile -t docs < <(find . -name '*.md' -type f | sort)
say "documentos markdown: ${#docs[@]}"

# Capítulos canônicos 00–26, com README aceito como índice.
expected_chapters='00-contrato-exemplos.md 00-resumo-executivo.md 01-tese.md 02-principios.md 03-modelo-de-modulo.md 04-contrato-e-cli.md 05-ciclo-de-decisao.md 06-universalidade.md 07-confianca.md 08-comparacao.md 09-padroes-criacionais.md 10-padroes-estruturais.md 11-padroes-comportamentais.md 12-construcao-como-ast.md 13-despacho-por-dado.md 14-implementacao.md 15-medicao.md 16-adocao-e-limites.md 17-glossario.md 18-decisoes-registradas.md 19-catalogo-de-gates.md 20-cli-e-operacao.md 21-medicao-do-agente.md 22-universalidade-em-produto.md 23-seguranca-operacional.md 24-memoria-e-handoff.md 25-limites-e-verificacao-humana.md 26-catalogo-historico.md'
for chapter in $expected_chapters; do
  [ -f "$chapter" ] || bad "capítulo ausente: $chapter"
done
for f in "${docs[@]}"; do
  case "$(basename "$f")" in
    README.md|README.*|*.md) ;;
    *) bad "arquivo markdown fora do conjunto: $f";;
  esac
done
say "capítulos esperados: 00–26 + README"

# Conjunto fechado de erros da AST em 12; schema.invalid é usado em 03 e documentado no README.
ast_errors_doc=$(cat 12-construcao-como-ast.md)
for code in ast.signature ast.version ast.exhaustive schema.invalid policy.mismatch; do
  printf '%s\n' "$ast_errors_doc" | grep -Fq "\`$code\`" || bad "12: código de erro da AST ausente: $code"
done

# Enum canônico de nature, fonte única em 06; nenhum valor fora do conjunto.
canonical_nature='text money date time duration percentage identifier quantity boolean enum status action link media group'
nature_doc=$(cat 06-universalidade.md)
for value in $canonical_nature; do
  printf '%s\n' "$nature_doc" | grep -Fq "\`$value\`" || bad "06: nature não declara o valor canônico $value"
done
while IFS= read -r hit; do
  [ -n "$hit" ] && bad "06/22: valor de nature fora do enum canônico -> $hit"
done < <(printf '%s\n' "$nature_doc" "$(cat 22-universalidade-em-produto.md)" | grep -oE '"nature"[[:space:]]*:[[:space:]]*"[^"]+"' | grep -vE '"nature"[[:space:]]*:[[:space:]]*"(text|money|date|time|duration|percentage|identifier|quantity|boolean|enum|status|action|link|media|group)"' || true)
if grep -q 'Enum fechado de `nature`.*amount' 06-universalidade.md; then bad '06: amount aparece como valor de nature'; fi

# Ordem congelada dos 14 gates em 19.
expected_gates='manifest.valid token.unique surface.exports boundary.imports boundary.data test.located commands.live verify.only_gate ctx.always_verifies index.fresh gen.only_path determinism.injected errors.structured dispatch.fail_loud'
actual_gates=$(grep -oE '^\| [0-9]+ \| `[a-z._]+`' 19-catalogo-de-gates.md | sed -E 's/^\| [0-9]+ \| `([a-z._]+)`/\1/' | tr '\n' ' ' | sed 's/ $//')
[ "$actual_gates" = "$expected_gates" ] || bad "19: ordem dos gates divergente ($actual_gates)"

# Frase-síntese canônica em 00.
phrase=$(cat 00-resumo-executivo.md)
printf '%s\n' "$phrase" | grep -Fq 'A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar' || bad '00: frase-síntese ausente'
printf '%s\n' "$phrase" | grep -Fq 'Universal é horizonte, nunca selo; tecnologia assistiva continua necessária.' || bad '00: frase-síntese incompleta'

for f in "${docs[@]}"; do
  raw=$(cat "$f")
  fences=$(printf '%s\n' "$raw" | grep -c '^```' || true)
  if [ $((fences % 2)) -ne 0 ]; then bad "$f: cercas markdown desbalanceadas ($fences)"; fi
  if printf '%s\n' "$raw" | grep -nP '[\x{4e00}-\x{9fff}]' >/dev/null 2>&1; then bad "$f: caractere CJK acidental"; fi
  while IFS= read -r hit; do
    [ -n "$hit" ] && bad "$f: referência proibida -> $hit"
  done < <(printf '%s\n' "$raw" | grep -nE 'draft/|\.\./draft|reference/|\.\./reference|toVerbalA11y|MY-SECRET-SALT|correção aplicada' || true)
  # TODO tese docs only; examples are owned by another agent.
  while IFS= read -r hit; do
    [ -n "$hit" ] && bad "$f: schema de evento proibido -> $hit"
  done < <(printf '%s\n' "$raw" | grep -n 'schema:event/1' || true)
  while IFS= read -r hit; do
    case "$hit" in
      *'"system"[[:space:]]*:*') ;;
      *) continue;;
    esac
    printf '%s\n' "$hit" | grep -Eq '"system"[[:space:]]*:[[:space:]]*"(01-faturamento|02-pagamentos|03-calculo-universal)"' || bad "$f: system de envelope inválido -> $hit"
  done < <(printf '%s\n' "$raw" | grep -n '"system"[[:space:]]*:' || true)
  # links locais, ignorando cerca de código
  awk '/^```/{f=!f;next} !f' "$f" | grep -oE '\]\([^)]+\)' | sed -E 's/^\]\(//;s/\)$//' | while read -r target; do
    path=${target%%#*}
    [ -z "$path" ] && continue
    case "$path" in http*|mailto:*) continue;; esac
    [ -e "$(dirname "$f")/$path" ] || bad "$f: link quebrado -> $target"
  done
done

for system in exemplos/sistemas/*; do
  [ -d "$system" ] || continue
  for lang in rust typescript go php java; do
    impl="$system/$lang"
    [ -f "$impl/MODULE.md" ] || bad "$impl: MODULE.md ausente"
    [ -f "$impl/run.sh" ] || bad "$impl: run.sh ausente"
    [ -x "$impl/run.sh" ] || bad "$impl: run.sh não executável"
    [ -d "$impl/golden" ] || bad "$impl: golden/ ausente"
  done
done

if [ -f exemplos/medicoes.jsonl ]; then
  n=$(wc -l < exemplos/medicoes.jsonl | tr -d ' ')
  [ "$n" -eq 15 ] || bad "medicoes.jsonl: esperadas 15 linhas, encontradas $n"
  jq -e 'select(.status != "pass")' exemplos/medicoes.jsonl >/dev/null 2>&1 && bad "medicoes.jsonl: algum status diferente de pass"
  while IFS= read -r system; do
    case "$system" in 01-faturamento|02-pagamentos|03-calculo-universal) ;; *) bad "medicoes.jsonl: system inválido $system";; esac
  done < <(jq -r '.system' exemplos/medicoes.jsonl)
else
  bad "medicoes.jsonl ausente — rode exemplos/medir.sh"
fi
# Código sem documentação descritiva: contrato vive em MODULE.md.
if grep -r -n -E '(/\*\*|^\s*\*\s|///|/\*|//\s)' exemplos \
  --include='*.rs' --include='*.ts' --include='*.go' --include='*.php' --include='*.java' \
  --exclude-dir=target --exclude-dir=node_modules --exclude-dir=obj \
  --exclude-dir=build --exclude-dir=out --exclude-dir=golden 2>/dev/null | head -20; then
  : # linhas acima são evidência
fi
if grep -r -l -E '(/\*\*|^\s*\*\s|///|/\*|//\s)' exemplos \
  --include='*.rs' --include='*.ts' --include='*.go' --include='*.php' --include='*.java' \
  --exclude-dir=target --exclude-dir=node_modules --exclude-dir=obj \
  --exclude-dir=build --exclude-dir=out --exclude-dir=golden 2>/dev/null | grep -q .; then
  bad 'exemplos: documentação descritiva em código (JSDoc/doc-comment/comentário de propósito)'
fi

# Sidecars golden: um por payload, com exatamente oito chaves na ordem canônica.
payload_count=0
sidecar_count=0
while IFS= read -r golden; do
  [ -n "$golden" ] || continue
  payload_count=$((payload_count + 1))
  sidecar="${golden%.json}.meta.json"
  if [ ! -f "$sidecar" ]; then bad "$sidecar: sidecar ausente para $golden"; continue; fi
  sidecar_count=$((sidecar_count + 1))
  keys=$(jq -r 'keys_unsorted | join(",")' "$sidecar" 2>/dev/null || true)
  expected='format,generator,module,verb,contract_schema,input_fingerprint,marker,golden_sha256'
  [ "$keys" = "$expected" ] || bad "$sidecar: chaves não canônicas ($keys)"
  [ "$(jq -r '.format' "$sidecar" 2>/dev/null || true)" = 'golden.meta/1' ] || bad "$sidecar: format inválido"
  [ "$(jq -r '.generator' "$sidecar" 2>/dev/null || true)" = 'repo gen' ] || bad "$sidecar: generator inválido"
  [ "$(jq -r '.marker' "$sidecar" 2>/dev/null || true)" = '@generated by repo gen — do not edit' ] || bad "$sidecar: marker inválido"
  module=$(jq -r '.module' "$sidecar" 2>/dev/null || true)
  verb=$(jq -r '.verb' "$sidecar" 2>/dev/null || true)
  schema=$(jq -r '.contract_schema' "$sidecar" 2>/dev/null || true)
  case "$schema" in contract/1|event/1) ;; *) bad "$sidecar: contract_schema inválido";; esac
  [ "$verb" = "$(basename "$golden" .json)" ] || bad "$sidecar: verbo divergente do payload"
  fingerprint=$(jq -r '.input_fingerprint' "$sidecar" 2>/dev/null || true)
  printf '%s\n' "$fingerprint" | grep -Eq '^sha256:[0-9a-f]{64}$' || bad "$sidecar: input_fingerprint fora do formato"
  canonical_fingerprint=$(printf '%s|%s|%s' "$module" "$verb" "$schema" | sha256sum | cut -d' ' -f1)
  [ "$fingerprint" = "sha256:$canonical_fingerprint" ] || bad "$sidecar: input_fingerprint divergente"
  golden_hash=$(sha256sum "$golden" | cut -d' ' -f1)
  [ "$(jq -r '.golden_sha256' "$sidecar" 2>/dev/null || true)" = "$golden_hash" ] || bad "$sidecar: golden_sha256 divergente"
  if grep -nEi 'draft/|reference/|rascunho|revisão|correção aplicada|my-secret-salt|@?[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}|/[[:alpha:]]+/[[:alpha:]]+/|20[0-9]{2}-[0-9]{2}-[0-9]{2}T|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}' "$sidecar" >/dev/null 2>&1; then
    bad "$sidecar: padrão proibido no sidecar"
  fi
done < <(find exemplos/sistemas -type f -path '*/golden/*.json' ! -name '*.meta.json' | sort)
[ "$payload_count" -gt 0 ] || bad 'golden: nenhum payload encontrado'
[ "$sidecar_count" -eq "$payload_count" ] || bad "sidecars: $sidecar_count para $payload_count payloads"
say "golden payloads: $payload_count; sidecars: $sidecar_count"

# Sidecars não são payload golden nem linhas de código-fonte.
source_lines=$(find exemplos/sistemas -type f \( -name '*.rs' -o -name '*.ts' -o -name '*.go' -o -name '*.php' -o -name '*.java' \) \
  ! -path '*/target/*' ! -path '*/node_modules/*' ! -path '*/bin/*' ! -path '*/obj/*' \
  ! -path '*/build/*' ! -path '*/out/*' ! -path '*/golden/*' | wc -l | tr -d ' ')
[ "$source_lines" -gt 0 ] || bad 'source_lines: nenhum arquivo de código encontrado fora de golden/'
if [ "$issues" -eq 0 ]; then say 'OK: tese válida.'; else say "$issues problema(s)."; exit 1; fi
