# billing + payments — fatia Rust

Exemplo completo e autônomo de uma arquitetura AI-first: dois módulos pequenos (`billing`, `payments`), contratos explícitos, CLI como superfície de máquina, gates executáveis, despacho por dado, AST selada, trilha com política congelada e handoff orçado.

## Norte filosófico

**Tokens por decisão correta.** Um agente não deve precisar reconstruir intenção: o módulo é pequeno o bastante para caber no contexto, o comando é previsível o bastante para ser digitado sem discussão e o erro é acionável o bastante para dizer qual é o próximo comando. Onde a decisão é ambígua, a resposta falha alto com o conjunto fechado de opções — nunca chuta.

- **Módulo pequeno:** tudo que é público está em `api/`; o resto é `pub(crate)` e invisível para outros módulos.
- **Comando previsível:** seis verbos, `key=value`, listas por repetição ou vírgula, envelope JSON idêntico em sucesso e falha.
- **Erro acionável:** `code`, `message`, `reproduce`, `hint?`, `retryable`. Prosa não é erro.

## Como rodar

Na raiz desta pasta:

```sh
cargo test
cargo run --bin repo -- --json verify module=billing
cargo run --bin repo -- --json verify module=payments
cargo run --bin repo -- --json verify --all
cargo run --bin repo -- --json ctx module=billing
cargo run --bin repo -- --json ctx module=payments
cargo run --bin repo -- --json ctx module=billing --full
cargo run --bin repo -- --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
cargo run --bin repo -- --json run op=add_discount --input '{"id":"INV-0001","percent":10}'
cargo run --bin repo -- --json run op=cancel_invoice --input '{"id":"INV-0001"}'
cargo run --bin repo -- --json test --all
cargo run --bin repo -- --json index --all
cargo run --bin repo -- --json gen --check
cargo run --bin repo -- --json gen
```

Sem dependências externas, sem rede, sem segredos. `cargo test` executa 16 testes; `repo test` executa os mesmos invariantes como dados.

Comandos declarados nos manifestos (idênticos aos acima): `cargo test`, `cargo run --bin repo -- --json verify module=billing`, `cargo run --bin repo -- --json verify module=payments`, `cargo run --bin repo -- --json ctx module=billing`, `cargo run --bin repo -- --json ctx module=payments`.

## Forma canônica ≠ forma ruim

**Erro estruturado, não prosa.**

```text
ruim:  "não foi possível aplicar o desconto"
bom:   {"code":"E_INVALID","message":"percent must be between 0 and 100",
        "reproduce":"repo run op=add_discount --input '{\"id\":\"INV-0001\",\"percent\":101}'",
        "hint":"send an integer percentage in the closed interval 0..100","retryable":false}
```

`--json` é uma flag global: pode aparecer em qualquer posição (`repo --json verify module=billing` ou `repo verify --json module=billing`) e o envelope é sempre o formato de saída, com ou sem ela.

```rust
// ruim: pub struct Invoice em adapters/,pub fn emitir em use-cases/
// bom: api/mod.rs é a única porta pública; tudo fora dela é pub(crate)
pub use model::{Invoice, Line};
pub use ports::{Clock, EventBus, IdGen, Invoices, Invoicing, Telemetry};
```

Rust usa traits onde idiomático — a regra "sem traits" é específica de PHP. Ainda assim, `pub` fora de `api/` é proibido pelo gate `surface.exports`; `pub(crate)` não é exportação pública.

**Tabela de despacho, não if-chain.**

```rust
// ruim: if op == "issue_invoice" {...} else if op == "cancel_invoice" {...}
// bom: uma linha por operação; desconhecido => E_UNMATCHED com as opções válidas
const OPERATIONS: &[Operation] = &[
    Operation { id: "issue_invoice", terminal: true, error: "E_INVALID", run: issue_invoice::run },
    // ...
];
```

**AST selada, não objeto mutável.**

```rust
// ruim: doc.number = "0002"; doc.lines.push(...); política lida de config no replay

// bom: campos privados, seal(), walk() exaustivo e política capturada em new()
let doc = InvoiceDoc::new(&invoice.number, &invoice.lines, Policy::trace_v1()).seal();
```

**Projeção `semantic`, não projeção de acessibilidade à parte.**

```rust
// ruim: registro `a11y` separado, com regras próprias e adaptador que decide o que anunciar
// bom: `semantic` é obrigatória; json/summary/trace derivam da mesma AST selada
let view = project("semantic", &context)?; // SemanticNode: id, name, nature, value, lang, status?, alternative?
```

`semantic` percorre o mesmo `walk()` e produz um nó por elemento com significado; nenhum dado
pessoal entra na projeção. `json`, `summary` e `trace` permanecem byte-estáveis para o mesmo input.

**Envelope, não stdout sujo.**

```text
ruim:  issue INV-0001 OK  (prints avisos no meio)
bom:   {"success":true,"command":"run op=issue_invoice ...","data":{...},"warnings":[]}
```

`stdout` contém apenas o envelope; `stderr` contém apenas logs (`repo: <comando> ok`). `EPIPE` termina com `0`.

## Por que cada mecanismo existe

| Mecanismo | Por que existe |
| --- | --- |
| `MODULE.md` de cada módulo | Único doc do módulo: front matter machine-readable + prosa curta; `README.md` e `module.yaml` não são fontes de verdade. |
| `api/` como única porta pública | Um módulo pode ser lido e mudado sem conhecer adapters de outro. |
| Portas injetadas (`Clock`, `IdGen`, `EventBus`, `Telemetry`, `Invoices`) | Relógio e id são determinísticos (`2026-01-02T03:04:05Z`, `INV-0001`); nenhum `SystemTime`/`rand::` nos casos de uso. |
| `telemetry.span` e `log_event` com o mesmo nome | Uma única chave (`billing.issue_invoice`) correlaciona medição e log; o teste usa telemetry de gravação. |
| `payments` via `EventBus` | O único cruzamento é o fato publicado; `payments` importa `billing/api`, nunca implementação. `received()` devolve `{invoiceId, at}`. |
| `InvoiceDoc` imutável + `walk()` | Projeções exaustivas (`semantic`, `json`, `summary`, `trace`) percorrem a mesma árvore; id desconhecido é `E_UNMATCHED`. |
| `semantic` obrigatório sobre a AST selada | Todo nó com significado já carrega nome, natureza, valor, idioma e estado/alternativa quando aplicável; nenhuma projeção de acessibilidade separada. |
| Política selada na construção | Replay de `trace` usa a política da trilha, não uma config mutável; `actorHash` nunca contém e-mail. |
| `ctx` com orçamento de 3 | Contexto suficiente para agir, não para vazar; `--full` devolve `dropped` e `reason`. Todo `ctx` termina com `verify`. |
| `manifestsHash` FNV-1a 32 sobre manifestos ordenados por token | Uma edição silenciosa de contrato muda o hash e o gate `index.fresh` falha. |
| `@generated by repo gen` | Artefatos gerados têm um único escritor; `--check` compara bytes. |
| Gates em ordem fixa | Verificação é determinística, acumula falhas e devolve `{id,status,file,line,hint,ms}` por gate. |

Os campos `ms` e `totalMs` são as únicas saídas com medição real de tempo. Todos os dados de
domínio, `ctx`, `index` e `gen` são byte-estáveis para o mesmo input. Golden é derivado por
módulo/verbo/invariante em `golden/<module>/<verb>.json`: snapshots normalizados (sem
timestamps/ids/paths), `sha256` + seed mínima para saídas grandes, versionado por schema, gerado por
`repo gen`, nunca carregado em `ctx` e mudado só com mudança intencional de contrato/ADR.

## Conjuntos fechados e códigos de saída

- `module` ∈ `billing,payments`; `op` ∈ `issue_invoice,cancel_invoice,add_discount`; `projection` ∈ `json,summary,trace,semantic`. Valor inválido devolve a lista e uma sugestão.
- Listas aceitam repetição (`module=billing module=payments`) ou vírgula (`module=billing,payments`). Não existe forma por espaço.
- `verify` e `index` sem `module=` exigem `--all`.
- `run op=add_discount` e `run op=cancel_invoice` semeiam `INV-0001` diretamente no adapter para que cada invocação seja autônoma; nenhum `InvoiceIssued` é fabricado por esse seed. A sequência completa sem seed está em `cargo test`.

| Código | Significado | Exemplo |
| --- | --- | --- |
| `0` | sucesso (inclusive `EPIPE`) | `repo ctx module=billing` |
| `2` | inválido / não casado | `module=foo`, `op=nope` |
| `3` | não encontrado | `E_NOT_FOUND` |
| `4` | conflito | `E_CONFLICT` |
| `5` | IO | falha de escrita |
| `6` | timeout | `E_TIMEOUT` |
| `7` | config | manifesto inválido |
| `8` | schema | JSON inválido |
| `70` | interno | `E_INTERNAL` |

## Gates (ordem fixa)

1. `manifest.valid` — dois manifestos, chaves obrigatórias e `id` coerente com o diretório.
2. `token.unique` — tokens únicos e iguais ao id do módulo.
3. `surface.exports` — nenhum `pub` público fora de `api/`; toda contract do manifesto é reexportada.
4. `boundary.imports` — casos de uso não importam adapters/CLI/tooling; `payments` só importa `billing/api`.
5. `boundary.data` — `billing.invoices` aparece apenas no adapter em memória; sem SQL em `api/` ou casos de uso.
6. `test.located` — cada módulo tem testes em `tests/` com `#[test]`.
7. `commands.live` — comandos dos manifestos existem no README, no binário `repo` e no `Cargo.toml`.
8. `verify.only_gate` — a suíte de gates é executada somente pelo handler de `verify`.
9. `ctx.always_verifies` — `ctx` termina com `repo verify module=<id>` em modo normal e `--full`.
10. `index.fresh` — `manifestsHash` gravado confere com os bytes atuais dos manifestos.
11. `gen.only_path` — `events.rs` tem o marcador, bate com as fontes e tem um único escritor; o golden por módulo/verbo é normalizado, versionado e nunca entra em `ctx`.
12. `determinism.injected` — casos de uso sem `SystemTime`/`rand::`/construtores de adapter; span e log_event com nome `billing.*`.
13. `errors.structured` — `AppError` com todos os campos; casos de uso devolvem `Result<_, AppError>` e não usam `panic!`/`unwrap`.
14. `dispatch.fail_loud` — três linhas `terminal`/`error`/`run`; operação desconhecida devolve `E_UNMATCHED` com opções e sugestão.

## Árvore

```text
rust/
├── README.md                  # receita de execução, não fonte de verdade
├── index.json                 # gerado por: repo index --all
├── golden/                    # gerado por: repo gen; um arquivo por módulo/verbo
│   └── billing/               # ex.: issue_invoice.json, cancel_invoice.json, add_discount.json
├── billing/
│   ├── MODULE.md              # único doc do módulo: front matter + prosa curta
│   ├── api/                   # contratos públicos + EVENTS gerado
│   ├── use-cases/             # um arquivo por caso + tabela de despacho
│   ├── adapters/              # clock, id, memória, bus, telemetry
│   ├── composition.rs         # único lugar que constrói adapters
│   └── tests/
└── payments/
    ├── MODULE.md              # único doc do módulo: front matter + prosa curta
    ├── api/                   # Payments, Receipt
    ├── adapters/              # assinante de InvoiceIssued
    ├── composition.rs
    └── tests/
```
