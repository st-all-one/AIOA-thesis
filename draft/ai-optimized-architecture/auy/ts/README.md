# billing — exemplo TS executável

Duas pastas (`billing/`, `payments/`), um monólito modular, uma superfície de máquina (`repo`). Node 22, sem dependências, sem rede, sem segredos. Type stripping nativo: **não há `tsc`**; testes usam `node:test`.

**Norte filosófico:** otimizar *tokens por decisão correta*, não linhas de código. Módulo pequeno com fronteira explícita, comando previsível com envelope estável, erro acionável com `code`, `reproduce` e `hint`. Um agente lê pouco, decide rápido, verifica com um comando.

## Como rodar

Na pasta `ai-optimized-architecture/auy/ts/`:

```sh
./repo index --all                         # grava index.json (hash FNV-1a dos manifestos)
./repo ctx module=billing                 # 3 primeiros read_first + verify no fim
./repo ctx module=billing --full           # todos os read_first, com dropped/reason
./repo test --all                          # node:test, 14 testes
./repo verify module=billing               # 14 gates, em ordem fixa
./repo verify --all                        # os dois módulos
./repo run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
./repo run op=add_discount --input '{"id":"INV-0001","percent":10}'
./repo run op=cancel_invoice --input '{"id":"INV-0001"}'
./repo gen                                 # regenerate events + golden/<module>/<verb>.json
./repo gen --check                         # falha se algum artefato gerado mudou
```

Equivalente direto: `node --experimental-strip-types repo.ts <mesmo comando>`. Para testes sem o CLI: `npm test` (usa `--test` com arquivos explícitos).

Cada `run` é autosseado: operações que não emitem criam `INV-0001` primeiro, com o mesmo relógio e gerador de ids determinísticos (`2026-01-02T03:04:05Z`, `INV-0001`, `INV-0002`, …). Nenhum estado de processo vaza entre comandos.

## O que é demonstrado

- **Contratos explícitos:** `billing/api/` exporta `Invoicing`, `Invoices`, `Clock`, `IdGen`, `EventBus`, `Telemetry`, `Invoice`, `Line`, `DomainEvent`, `AppError`, `InvoiceDoc` e `EVENTS` (gerado). Fora de `api/` nenhum símbolo é exportado: módulos registram funções em tabelas da API como efeito colateral. *Por quê:* a fronteira é verificável por regex, e um agente sabe onde procurar contratos.
- **Casos de uso sem construção:** `use-cases/issue_invoice.ts`, `cancel_invoice.ts`, `add_discount.ts` recebem `OpContext` com portas injetadas e registram `{terminal, error, run}`. *Por quê:* tempo e id são controláveis; o teste substitui a telemetria sem tocar em globals.
- **Payments só escuta:** importa `billing/api`, nunca implementação. `wirePayments` assina `InvoiceIssued` e expõe `received()` com `{invoiceId, at}`, sem e-mail bruto.
- **AST + projeções:** `InvoiceDoc` imutável (`seal`, `walk`), projeções exaustivas `json`/`summary`/`trace` e `semantic` (obrigatória): `SemanticNode` = `{id, name, nature, value, lang, status?, alternative?}` derivado do mesmo `walk()`, sem visão de acessibilidade separada. Cada evento carrega uma política congelada na construção; o replay lê essa política, nunca uma global mutável. Id desconhecido → `E_UNMATCHED`.
- **Despacho por dado:** `OPERATIONS` é a única tabela de decisão; `projections` é outra. Adicionar operação não cria `if`/`switch`.
- **CLI como superfície:** `stdout` é um envelope JSON por linha; `stderr` só recebe logs (saída dos testes). `EPIPE` encerra com `0`.
- **Erro estruturado:** sempre `code`, `message`, `reproduce`, `hint?`, `retryable`; nunca prosa solta.
- **Gates reais:** leem arquivos e executam verificações; `verify` acumula falhas e reporta `{id,status,file,line,hint,ms}` plus `totalMs`.

## Forma ruim × forma canônica

```ts
// Ruim: prosa solta, sem como reproduzir nem categoria.
throw new Error("não deu para cancelar");
// Canônico: erro que o agente consegue agir.
throw fail("E_CONFLICT", `invoice '${id}' is already cancelled`, REPRODUCE);
```

```ts
// Ruim: caso de uso conhece a implementação concreta.
import { MemoryInvoices } from "../adapters/memory.ts";
// Canônico: caso de uso conhece só a porta; o root injeta.
import type { Invoices } from "../api/contracts.ts";
```

```ts
// Ruim: toda operação nueva exige editar a cadeia de decisão.
if (op === "issue_invoice") ... else if (op === "cancel_invoice") ...
// Canônico: dados descrevem as opções; a tabela é a fonte da verdade.
registerOperation("issue_invoice", { terminal: true, error: "E_INVALID", run });
```

```ts
// Ruim: documento mutável, política de replay lida no momento da leitura.
doc.lines.push(line); const redacted = CURRENT_POLICY.redactEmails;
// Canônico: nó selado e política copiada/congelada na construção.
const sealed = doc.seal(); replayTrace(events); // usa event.policy
```

```sh
# Ruim: stdout mistura log, texto humano e JSON; exit code não diz nada.
echo "verificando..." && node verify
# Canônico: um envelope, um código de saída.
./repo verify module=billing
# {"success":true,"command":"verify","data":{...},"warnings":[]}
```

## Envelope e códigos

Sucesso: `{"success":true,"command":"...","data":{...},"warnings":[]}`.
Falha: `{"success":false,"command":"...","error":{"code":"...","message":"...","retryable":false},"warnings":[]}` (com `reproduce`/`hint` e detalhes de gate quando aplicável).

Exit: `0` ok · `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config · `8` schema · `70` interno. `EPIPE` → `0`.

Conjuntos fechados: `module` ∈ {billing,payments}; `op` ∈ {issue_invoice,cancel_invoice,add_discount}; `projection` ∈ {json,summary,trace,semantic}. Valor inválido devolve a lista válida e uma sugestão. Listas aceitam repetição (`module=billing module=payments`) ou vírgula (`module=billing,payments`); forma por espaço não existe. `verify`/`index` sem `module=` exigem `--all`.

`manifestsHash` é FNV-1a 32 bits (8 hex minúsculos) sobre os manifestos ordenados por token, com as linhas de front matter na ordem do arquivo. `index.json` e `golden/<module>/<verb>.json` são artefatos gerados; nunca edite à mão. Cada golden é um snapshot normalizado do contrato do verbo, com `sha256` + seed mínima para saídas grandes; não entra em `ctx` e só muda com mudança intencional de contrato/ADR.

## Os 14 gates (`verify`)

| id | checagem real |
| --- | --- |
| `manifest.valid` | chaves obrigatórias do front matter, `id` e token válidos |
| `token.unique` | tokens únicos entre módulos |
| `surface.exports` | nenhum `export` em `.ts` fora de `api/` do módulo |
| `boundary.imports` | casos de uso importam só `../api/` (payments também `../../billing/api/`) |
| `boundary.data` | `billing.invoices` aparece apenas em `billing/adapters/` |
| `test.located` | testes colocalizados cobrem as três operações / o evento ouvido |
| `commands.live` | comandos do manifesto chamam verbos implementados com `module=` |
| `verify.only_gate` | os 14 ids existem e só aparecem em `tools/gates.ts` |
| `ctx.always_verifies` | `ctx` termina com `repo verify module=<id>` (curto e `--full`) |
| `index.fresh` | hash e ordem dos módulos em `index.json` conferem |
| `gen.only_path` | marcador `@generated by repo gen` só nos caminhos declarados |
| `determinism.injected` | nenhum `Date.now`/`randomUUID`/`Math.random`/`new Date(` nos casos de uso |
| `errors.structured` | nenhum `throw new Error`; erro desconhecido tem os quatro campos |
| `dispatch.fail_loud` | tabela exata de operações e `E_UNMATCHED` com as opções válidas |

## Árvore

```
repo, repo.ts, package.json, index.json, golden/<module>/<verb>.json
tools/        manifest, ctx, gates, gen, commands, verbs
billing/      MANIFEST.md, MODULE.md, api/, use-cases/, adapters/, projections.ts, composition.ts, tests/
payments/     MANIFEST.md, MODULE.md, api/, use-cases/, adapters/, composition.ts, tests/
```

## Por que cada mecanismo existe

| Mecanismo | Justificativa curta |
|---|---|
| `api/` separado | O consumidor decide sem abrir `adapters/` |
| Caso de uso por arquivo | A unidade de mudança cabe na janela de contexto |
| Portas injetadas | Relógio e id viram parâmetros; teste não flakeia |
| Tabela `operations` | Novo verbo é uma entrada, não um `if` escondido |
| AST selada + walker | Uma verdade, quatro projeções (`semantic` é a obrigatória), replay com a política original |
| CLI com envelope | A máquina não adivinha qual linha é dado |

Regra: se um mecanismo não reduz descoberta, decisão ou verificação, ele não entra. O norte é
sempre o mesmo — `tokens por decisão correta`.

