# billing — fatia PHP auto-contida

Exemplo executável da arquitetura: filosofia, contratos explícitos, monólito
modular, CLI como superfície de máquina, gates, despacho por dado, AST/projeções/trilha
e handoff orçado. Tudo vive aqui: sem dependências, sem rede, sem segredos e sem
referência a documentos externos. O exemplo é a verdade.

**Norte filosófico:** tokens por decisão correta. Módulo pequeno, comando previsível, erro
acionável. Um agente lê três arquivos, roda um comando, recebe um envelope e
sabe exatamente o que fazer — sem adivinhar estrutura, estado ou intenção.

## Como rodar

Com PHP 8.5 no PATH, a partir desta pasta:

```sh
php bin/repo --json index --all
php bin/repo --json gen
php bin/repo --json test module=billing module=payments
php bin/repo --json verify module=billing
php bin/repo --json ctx module=billing
php bin/repo --json ctx module=billing --full
php bin/repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
php bin/repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}' op=add_discount --input '{"id":"INV-0001","percent":10}' op=cancel_invoice --input '{"id":"INV-0001"}'
php bin/repo --json gen --check
```

Não há PHP no host deste exemplo. Usando a imagem Podman **já presente**:

```sh
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json index --all
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json gen
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json test module=billing module=payments
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json verify module=billing
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json ctx module=billing
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
podman run --rm -v "$PWD":/app -w /app --entrypoint php docker.io/concordia/php-fpm:local bin/repo --json gen --check
```

`composer.json` declara apenas `php >= 8.5`; `bin/repo` é executável. O código
usa sintaxe compatível com 8.4/8.5 para poder ser exercitado na imagem local
(8.4.27), mas o alvo declarado é 8.5.

## O que é demonstrado

- Cada módulo tem um único `MODULE.md`: front matter chato (uma chave por linha, listas por
  vírgula) com os metadados machine-readable e prosa curta. `README.md` e `module.yaml` não são
  fontes de verdade; os metadados também vivem no manifesto/índice da ferramenta.
- Contrato, caso de uso, mundo adaptado, teste e dado possuído são papéis obrigatórios — lidos do
  manifesto/índice, não de nomes de pasta. O layout é plano por padrão; `api/`, `use-cases/`,
  `adapters/` e `tests/` existem aqui porque o volume justifica, não por ritual.
- Casos de uso recebem portas injetadas; relógio `2026-01-02T03:04:05Z` e ids
  `INV-0001`, `INV-0002` são determinísticos. O root compõe adaptadores.
- `payments` escuta `InvoiceIssued` pelo `EventBus` e expõe `received()` com
  `{invoiceId, at}`; só importa `Billing\Api`.
- `InvoiceDoc` é uma AST readonly com `seal()` e `walk()`. Projeções `semantic`,
  `json`, `summary` e `trace` são uma tabela fechada; id desconhecido é `E_UNMATCHED`.
  `semantic` deriva um `SemanticNode` por nó visitado (`id`, `name`, `nature`,
  `value`, `lang`, `status?`, `alternative?`) e não lê ator nem PII. É a base
  das demais projeções; não existe projeção `a11y` separada.
  O `trace` guarda evento, `at`, `actorHash` (sem PII) e política selada na
  construção; `replay()` usa a política da trilha, não a atual.
- `operations` é uma tabela com `terminal`, `error` e `run` para
  `issue_invoice`, `cancel_invoice` e `add_discount`. Despacho sem casamento
  falha alto com as opções válidas.
- `index.json` é artefato gerado: `index` calcula FNV-1a 32 bits (8 hex minúsculos) sobre
  manifestos ordenados por token; `gen` escreve os artefatos e `gen --check` confere.
- Golden é derivado por módulo/verbo/invariante em `golden/<module>/<verb>.json`, nunca um
  `golden/cli.json` global: snapshots normalizados (sem timestamps/ids/paths), `sha256` + seed
  mínima para saídas grandes, versionados por schema, gerados por `repo gen` e nunca carregados em
  `ctx`. Muda só com mudança intencional de contrato/ADR.

## Contrato da CLI

Verbos: `index`, `ctx`, `test`, `verify`, `run`, `gen --check`. `stdout` é
sempre um envelope:

```json
{"success":true,"command":"run","data":{},"warnings":[]}
{"success":false,"command":"run","error":{"code":"E_UNMATCHED","message":"...","reproduce":{},"retryable":false},"warnings":[]}
```

`stderr` contém apenas logs estruturados. Exit codes: `0` ok · `2` inválido ·
`3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config ·
`8` schema · `70` interno; `EPIPE` termina com `0`.

Conjuntos fechados: `module` ∈ {billing,payments}; `op` ∈ {issue_invoice,
cancel_invoice,add_discount}; `projection` ∈ {json,summary,trace,semantic}. Valor
inválido devolve a lista válida e uma sugestão. Listas aceitam repetição
(`module=billing module=payments`) ou vírgula (`module=billing,payments`);
forma por espaço não existe. `verify`/`index` sem `module=` exigem `--all`.
`ctx` limita `read_first` a 3 arquivos (use `--full` para todos, com `dropped`
e `reason`) e termina com `verify:"repo verify module=billing"`.

## Gates (ordem fixa, falhas acumuladas)

`manifest.valid` · `token.unique` · `surface.exports` · `boundary.imports` ·
`boundary.data` · `test.located` · `commands.live` · `verify.only_gate` ·
`ctx.always_verifies` · `index.fresh` · `gen.only_path` ·
`determinism.injected` · `errors.structured` · `dispatch.fail_loud`.

Depois dos 14 gates baseline, `secrets.absent` roda como gate **condicional**:
varre o golden normalizado e o ctx renderizado, recusa e-mail/ator, token,
caminho absoluto ou timestamp, e devolve sempre a dica redigida
`remova ator/token do golden/ctx; saídas grandes viram sha256 + seed/fixture`
(nunca o valor encontrado).

Cada gate lê arquivos ou executa uma checagem real e reporta
`{id,status,file,line,hint,ms}` mais o tempo total. `verify` não para no
primeiro erro.

## Por que estes mecanismos existem — forma ruim × forma canônica

**Erro prosa × estruturado.** Ruim: `throw new Exception("não deu para faturar")`
— o agente não sabe se corrige o input, recarrega ou muda config. Canônico:
`AppError(code, message, reproduce, hint?, retryable)`; `E_NOT_FOUND` vira
exit 3, `E_CONFLICT` vira exit 4, `E_UNMATCHED` traz as opções válidas.

```php
// ruim
if (!$invoice) { throw new Exception("falhou"); }
// canônico
if ($current === null) {
    return error('E_NOT_FOUND', "invoice '{$id}' not found", ['op' => 'add_discount', 'id' => $id]);
}
```

**Classe pública fora de `Api` × contrato explícito.** Ruim:
`class InvoiceService` em `Billing\Services`, importado diretamente por outro
módulo e substituível só com `new`. Canônico: interface em `Billing\Api`,
adaptador anônimo no root; o gate `surface.exports` recusa tipo público fora
do namespace `Api` e `boundary.imports` limita payments a `Billing\Api`.

```php
// ruim
$service = new \Billing\Services\InvoiceService(new MysqlRepo());
// canônico
function issue_invoice(Invoicing $invoices, Clock $clock, IdGen $ids,
                       EventBus $events, Telemetry $telemetry, array $input): InvoiceDoc|AppError
```

**If-chain × tabela de despacho.** Ruim: `switch ($op)` com caso novo esquecido
e erro genérico no `default`. Canônico: `operations()` com
`{terminal, error, run}`; `dispatch()` recusa op desconhecido com
`E_UNMATCHED` e sugestão. O gate `dispatch.fail_loud` prova o comportamento.

**AST mutável × selada.** Ruim: `$doc->lines[] = ...` e uma política lida do
estado global no replay — duas execuções divergem. Canônico: `InvoiceDoc`
readonly, `walk()` em ordem explícita, `seal()` estável e política selada na
trilha; `replay()` lê `trace()['policy']`.

**stdout sujo × envelope.** Ruim: `echo` misturado com `var_dump` e log na
saída — o agente faz parse de prosa. Canônico: um JSON por linha em stdout,
log estruturado em stderr, exit code por classe de erro, `EPIPE` gracefully.

```sh
# ruim
php bin/repo verify module=billing   # implica texto livre e status opaco
# canônico
php bin/repo --json verify module=billing   # envelope + gates + ms
```
