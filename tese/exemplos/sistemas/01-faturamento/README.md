# Sistema 01 — Faturamento

Operações: `issue_invoice`, `add_discount`, `cancel_invoice`. Entrada fixa: duas linhas
(`A` 2 × 10000, `B` 1 × 5000), subtotal 25000 minor. Desconto de 10 por cento produz total
22500 minor. Cancelamento preserva o total e registra `InvoiceCancelled`. Relógio fixo
`2026-01-01T00:00:00Z`, id injetado `INV-0001`. Evento de emissão: `InvoiceIssued`,
`event/1`, `listeners:[payments.record_received]`, `order:1`.

Projeção-base `semantic` (pt-BR, natureza `money`, valor `R$ 225,00`); `json`, `summary` e
`trace` derivam dela. Não há projeção `a11y` nem `security`. Fronteira de confiança: linguagem
é dado; efeito é declarado, limitado (0–100) e reversível; proveniência é verificável nos golden.

## Árvore

```text
01-faturamento/
├── README.md
├── rust/{MODULE.md,Cargo.toml,contract.rs,*.rs,*.test.rs,adapter.rs,composition.rs,golden/,run.sh}
├── typescript/{MODULE.md,contract.ts,*.ts,*.test.ts,adapter.ts,composition.ts,golden/,run.sh}
├── go/{MODULE.md,go.mod,contract.go,*.go,*_test.go,adapter.go,composition.go,golden/,run.sh}
├── php/{MODULE.md,bootstrap.php,contract.php,*.php,*.test.php,adapter.php,composition.php,golden/,run.sh}
└── java/{MODULE.md,Contract.java,*.java,*Test.java,Adapter.java,Composition.java,golden/,run.sh}
```

Cada implementação expõe `./run.sh all|test|verify|demo|golden|measure`. `verify` imprime 15
gates: os 14 de base na ordem do contrato mais `secrets.absent`. `demo` imprime a projeção
`semantic` canônica; `golden` imprime os quatro snapshots sem timestamp, UUID ou path; `measure`
imprime o envelope com `system:"01-faturamento"`.

## Comparação — medição real

Números de `./run.sh measure` e do agregador `exemplos/medir.sh`, obtidos em 2026-12-11.
`elapsed_ms` inclui teste + verificação + golden; em Go, PHP e Java inclui o custo de iniciar
o contêiner.

| Linguagem | Linhas | MODULE.md (bytes) | Testes | Asserções | Gates | sha256 (issue) | ms | Runner |
|---|---:|---:|---:|---:|---:|---|---:|---|
| Rust | 532 | 4073 | 9 | 30 | 15 | `390de8db…331b31ad` | 690 | native |
| TypeScript | 385 | 3826 | 3 | 35 | 15 | `390de8db…331b31ad` | 735 | native |
| Go | 465 | 3911 | 4 | 23 | 15 | `390de8db…331b31ad` | 21469 | podman |
| PHP | 383 | 4015 | 3 | 30 | 15 | `390de8db…331b31ad` | 1372 | podman |
| Java | 376 | 3971 | 3 | 31 | 15 | `390de8db…331b31ad` | 5868 | podman |

sha256 completo do golden canônico de `issue_invoice.json`:
`390de8db0526216c119d702ab6a2e8055bbb2cd6993c3d1892ab161e331b31ad`.

## Decisões de fronteira

- **Rust** — `Result` e tipos imutáveis tornam o erro explícito no tipo; `contract.rs` isola a
  superfície e `adapter.rs` é a única porta para o mundo. Custo: mais linhas para o mesmo efeito.
- **TypeScript** — união discriminada e guards em cada transição; type stripping do Node 24
  mantém zero dependências. Custo: disciplina manual para a imutabilidade.
- **Go** — funções curtas e `*StructuredError` explícito; fronteira por pacote único e
  `composition.go`. Custo: nenhum type-level guarda contra transições inválidas.
- **PHP** — `declare(strict_types=1)` e classes curtas domam o legado sem framework; bootstrap
  próprio substitui Composer em tempo de execução. Custo: erro estruturado é convenção, não tipo.
- **Java** — `record` + `Result` formalizam estado e falha; `javac` direto, sem build system.
  Custo: verbosidade na declaração de contratos.

Em todas, o verbo desconhecido retorna `unmatched.operation` com
`hint: "Operações válidas: issue_invoice, add_discount, cancel_invoice"` e `retryable:false`.
Nenhuma implementação aceita shell, URL, caminho livre ou credencial do chamador.

## Teste de remoção de `secrets.absent`

O gate condicional está isolado em uma lista de gates por implementação. Com ele desligado,
os 14 de base permanecem verdes e na ordem canônica:

| Linguagem | Comando do teste de remoção | Resultado |
|---|---|---|
| Rust | `cargo test --offline` — `base_gates_survive_secret_gate_removal` | 14 base, sem `secrets.absent` |
| TypeScript | `./run.sh test` — `testGates` | 14 base, sem `secrets.absent` |
| Go | `go test ./...` — `TestBaseGates` | 14 base, sem `secrets.absent` |
| PHP | `./run.sh test` — `test_gates` | 14 base, sem `secrets.absent` |
| Java | `javac *.java && java IssueInvoiceTest` — `testGates` | 14 base, sem `secrets.absent` |

Cada teste verifica `len(base)=14`, `len(without)=14`, `len(with)=15`, primeiro
`manifest.valid` e último `dispatch.fail_loud`. O golden não contém e-mail, ator, credencial,
caminho absoluto, timestamp gerado nem UUID.

## Verificação executada

`./run.sh all` e `./run.sh measure` passaram nas cinco implementações; o agregador
`exemplos/medir.sh` produziu a tabela acima. O arquivo `exemplos/medicoes.jsonl` registra as
medições brutas.

Leitura relacionada: [contrato dos exemplos](../../../00-contrato-exemplos.md),
[agregador de medição](../../medir.sh).
