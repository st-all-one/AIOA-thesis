# 02 — Pagamentos

Um fato publicado por faturamento produz um recibo em pagamentos. Faturamento publica um contrato;
pagamentos consome esse contrato. Nenhuma implementação de faturamento é importada, nenhuma tabela
de faturamento é lida e nenhum objeto de faturamento é passado diretamente. A fronteira é o evento:
`event/1`, operação declarada `record_received`, `InvoiceIssued`, `invoice_id:INV-0001`,
`amountMinor:22500`. O `event_id` é o hash canônico do emissor mais a entrada:

```text
8df9d7e9e66d34443f97b1c8dc518885ed90b34e06f814b9b8abc9572fd16571
```

O efeito é gravar `REC-0001` em memória. Reemitir o mesmo evento não cria segundo recibo. Evento com
schema desconhecido ou listener não declarado termina em `unmatched.error` com opções explícitas.
A projeção canônica é:

```json
{"id":"payments.receipt","name":"Recebimento REC-0001","nature":"money","value":"R$ 225,00","lang":"pt-BR","status":"saved","alternative":"recebimento da nota INV-0001, sem dados de pagador"}
```

Nenhum e-mail, token, nome ou id de pessoa entra em golden ou trace. Ator, quando necessário,
aparece como `actor_hash` fixo sob política selada (`94bcaaa4`). Relógio, id e hash são portas
injetadas; o caso de uso não chama relógio do sistema, não gera aleatoriedade, não executa SQL e não
acessa rede. Linguagem é dado, efeito é declarado, limitado e reversível, proveniência é verificável.

## Fronteira entre faturamento e pagamentos

| Aspecto | Faturamento | Pagamentos |
|---|---|---|
| Dono do dado | nota fiscal | recibo de recebimento |
| Publicação | `InvoiceIssued` com `event/1` | nenhuma; consome o fato |
| Dependência | nenhuma sobre pagamentos | contrato publicado de faturamento, nunca importação direta da implementação |
| Identidade | `invoice_id` | `event_id` canônico, idempotente |
| Erro | operação desconhecida | `unmatched.error` com opções |

Se o contrato publicado muda, pagamentos reage ao contrato. Se a implementação de faturamento muda,
pagamentos não muda. Essa é a fronteira: o fato publicado, não o módulo que o produziu.

## Superfície

Cada implementação expõe `./run.sh all|test|verify|demo|golden|measure`. `stdout` é dado; `stderr`
é log. `verify` imprime o envelope com os 14 gates de linha de base e `secrets.absent`. Os golden
versionados estão em `golden/record_received.json`, `golden/replay.json` e `golden/unmatched.json`,
com a mesma forma nas cinco linguagens.

## Comparação medida

Valores obtidos com `./run.sh measure` em cada linguagem e agregados por
[`../../medir.sh`](../../medir.sh). `source_lines` conta linhas não vazias de código-fonte fora de
`target`, `node_modules`, `bin`, `obj`, `build`, `out` e `golden`; `module_bytes` é o tamanho de
`MODULE.md`. `elapsed_ms` inclui teste, verificação, golden e, quando marcado, o custo de iniciar o
contêiner.

| Linguagem | Status | Testes | Asserções | Gates | Linhas de código | MODULE.md (bytes) | elapsed_ms | runner |
|---|---|---:|---:|---:|---:|---:|---:|---|
| Rust | pass | 6 | 8 | 15 | 574 | 3920 | 272 | native |
| TypeScript | pass | 5 | 12 | 15 | 305 | 3907 | 469 | native |
| Go | pass | 5 | 9 | 15 | 322 | 3896 | 11808 | podman |
| PHP | pass | 5 | 9 | 15 | 369 | 3839 | 872 | podman |
| Java | pass | 5 | 9 | 15 | 363 | 3856 | 2790 | podman |

| Linguagem | Fronteira | Erro | Prova | O que a linguagem torna grátis | O que exige disciplina |
|---|---|---|---|---|---|
| Rust | traits e tipos `&'static str` | `Result<Semantic, AppError>` | `cargo test` | imutabilidade e erro explícito no tipo | evitar `unwrap` fora do composition root |
| TypeScript | interfaces estruturadas | união discriminada por `code` | `node --test` | contrato legível e execução direta | não suprimir erros de tipo; não importar implementações |
| Go | interfaces implícitas | ponteiro de erro estruturado | `go test` | simplicidade procedural e injeção explícita | manter a fronteira por convenção de import |
| PHP | interfaces explícitas e tipos estritos | objeto `AppError` | PHP puro | domesticar legado sem framework | resistir a globals e dependências ocultas |
| Java | records e interfaces formais | `Decision` com valor ou erro | `java` direto | contrato nominal verboso e verificável | manter o caso de uso livre de detalhes de runtime |

A leitura final: a forma justifica sua complexidade quando torna a fronteira impossível de atravessar
por acidente; não a justifica quando apenas repete o mesmo contrato com mais cerimônia. O contrato é
o mesmo nas cinco; o que muda é o preço que cada linguagem cobra para expressá-lo.

## Teste de idempotência

Cada linguagem cobre o replay em teste colocalizado e na superfície:

```bash
cd rust && ./run.sh test && ./run.sh golden
cd ../typescript && ./run.sh test && ./run.sh golden
cd ../go && ./run.sh test && ./run.sh golden
cd ../php && ./run.sh test && ./run.sh golden
cd ../java && ./run.sh test && ./run.sh golden
```

`./run.sh golden` emite o snapshot normalizado do caso principal. `golden/replay.json` registra
`receipt_count: 1` após duas emissões do mesmo `event_id`.

## Teste de remoção do gate

O gate `secrets.absent` é removido com a variável de ambiente `PAGAMENTOS_DISABLE_SECRETS=1`,
sem alterar código:

```bash
PAGAMENTOS_DISABLE_SECRETS=1 ./run.sh verify
```

Nesse modo, `verify` imprime os 14 gates de linha de base e nenhum deles muda de status. A remoção
não desliga nenhuma outra verificação; ela apenas retira o gate condicional do envelope.
