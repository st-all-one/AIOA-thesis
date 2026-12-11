# 06 — Rastreabilidade e orientação

Este é o **único** arquivo de `auy/` que olha para trás. Ele não é necessário para operar o
sistema — é necessário para orientar quem chega com as três consolidações anteriores na cabeça e
procura nomes que aqui não existem mais. Depois de lido, sai do pacote de contexto.

## 1. Por que esta orientação existe

As reflexões antigas respondiam a pergunta *"por que este mecanismo é melhor?"*. `auy/` responde a
pergunta *"onde ele está e como eu o aciono?"*. Quem leu
[`15-data-driven-dispatch.md`](../15-data-driven-dispatch.md),
[`12-root-owned-data-composite-examples.md`](../12-root-owned-data-composite-examples.md) e
[`09-root-owned-builder-examples.md`](../09-root-owned-builder-examples.md) pode procurar
`manifest.strategies`, `RuleBuilder`, `accept()` ou `InvoiceCmdBuilder` e concluir, errado, que o
exemplo está incompleto.

Não está incompleto: está **digerido**. Os mecanismos sobreviveram; as classes, os exemplos
paralelos e as seções de manifesto que só explicavam a ideia não.

## 2. Mapa rápido

| Consolidação antiga | Forma em `auy/` | TS | Rust | PHP | Prova |
|---|---|---|---|---|---|
| Despacho por dado (15) | tabela `operations` + registro de funções + `E_UNMATCHED` | `billing/api/operations.ts:12-40` | `billing/use-cases/mod.rs:35-73` | `tools/Dispatch.php:9-73` | 14 gates, `dispatch.fail_loud` |
| Composite de dados (12) | `InvoiceDoc` selada, `walk()`, 4 projeções (`semantic`, `json`, `summary`, `trace`) com replay de política selada | `billing/api/invoice-doc.ts:61-66`, `billing/api/projections.ts:16-46` | `billing/api/doc.rs:78-102`, `src/tooling/projections.rs:20-92` | `billing/api/InvoiceDoc.php`, `billing/api/projections.php:9-94` | testes de selo/walk/replay |
- `verify` reporta **14 de base + condicionais**: os 14 fixos, `semantic.contract`, `semantic.exhaustive` e `evidence.semantic` quando há superfície de produto, e `secrets.absent` quando há `golden/<module>/<verb>.json` ou payload de `ctx` exposto a entrada externa. `secrets.absent` é condicional, nunca conta entre os 14 nem entra quando não há artefato que ele proteja.

Os conceitos correspondentes em prosa estão em
[`02-arquitetura.md`](02-arquitetura.md) §§3, 5, 6 e 11;
[`03-contratos.md`](03-contratos.md) §3 e gate 14;
[`04-operacoes.md`](04-operacoes.md) §§2 e 13;
[`05-exemplos.md`](05-exemplos.md) §§2 e 6.

Os gates e a fronteira de confiança seguem o mesmo caminho. `verify` continua em ordem fixa:
**14 de base + condicionais**. Entre os condicionais, `secrets.absent` procura e-mail/PII, literal
com forma de credencial, caminho absoluto proibido e timestamp em golden e payload limitado de
`ctx`, falha com dica redigida (sem o valor) e prova sua utilidade pelo teste de remoção com segredo
falso injetado. Entrada externa é dado, nunca autoridade; o modelo não nomeia caminho, comando,
credencial ou destino; proveniência externa fica fixada por hash/commit. Segurança é invariante
transversal, tratada em [segurança por construção](../20-seguranca-por-construcao.md) — não é pilar
novo, projeção `security` nem campo `security.*`.

## 3. Despacho por dado — antes 15, agora tabela executável

**O que existia:** quatro tabelas (`operations`, `strategies`, `edge`, `events`), cinco passos de
runtime (`resolve → edge.in → handler → seal → edge.out/events`) e um verbo `repo replay`.

**Onde está agora:**

- **TS** — `ts/billing/api/operations.ts` define `OP_IDS`, `OPERATIONS`, `registerOperation()` e
  `dispatch()`; operação ausente devolve `E_UNMATCHED` com as opções válidas (`:28-36`), e operação
  sem `terminal: true` é `E_INTERNAL` (`:37-39`). `ts/tools/commands.ts:215-216` aplica conjuntos
  fechados a `op` e `projection`.
- **Rust** — `rust/billing/use-cases/mod.rs:35-73` mantém `OPERATIONS` como tabela de funções com
  `terminal`, `error` e `run`; `:119-125` testa que as três operações são terminais.
- **PHP** — `php/tools/Dispatch.php:9-73` diz explicitamente no comentário: *"Tabela, não if-chain"*;
  devolve `E_UNMATCHED` para op fora da lista.

**O que mudou e por quê:** `strategies:` e `edge:` saíram do manifesto. A variação de algoritmo
morava em adaptadores escolhidos no composition root, e os guards viraram gates de `verify`.
Manter quatro tabelas no texto criaria um config-deus sem ganho de verificação. O que ficou —
operação declarada, ordem explícita, fail-loud e tabela em vez de `if` — é exatamente o mecanismo
load-bearing. `replay` deixou de ser verbo separado: a projeção `trace` lê a política selada e os
testes provam a repetição.

## 4. Composite de dados possuído pela raiz — antes 12, agora `InvoiceDoc`

**O que existia:** AST `tagged union`, `RuleBuilder` encadeável, `Object.freeze` em `seal()`,
 walker único, registro de sete projeções, `hydrate()` com assinatura e auditoria com ator.

**Onde está agora:**

- **TS** — `ts/billing/api/invoice-doc.ts:61-66` (`seal()` e `walk()`); `:83-91` reconstrói o
  documento sem conhecer o caso de uso. `ts/billing/api/projections.ts:16` fixa o conjunto fechado
  `semantic/json/summary/trace`; `:26-35` falha com `E_UNMATCHED` para projeção desconhecida; `:46` deixa
  claro que o replay lê só a política selada no evento, nunca `CURRENT_POLICY`.
- **Rust** — `rust/billing/api/doc.rs:1,78-83,102` documenta e implementa `seal`, `is_sealed` e
  `walk`; `rust/src/tooling/projections.rs` registra as quatro projeções, com `semantic` como base.
- **PHP** — `php/billing/api/InvoiceDoc.php` guarda o documento selado;
  `php/billing/api/projections.php:9-94` tem `projection_table()`, `walk()` no resumo e `replay()`
  que compara a política selada com a atual.

**O que mudou e por quê:** a regra booleana de elegibilidade (idade/renda) foi trocada por uma nota
fiscal com linhas — mesmo papel estrutural, domínio mais simples e alinhado aos três exemplos. Não
há `Component`, `accept()` nemVisitor OO: o nó é dado, o walker é um, a projeção é uma entrada de
registro. PII continua confinado: o ator vira `actorHash`, nunca e-mail em projeção, log ou URL.

## 5. Construção possuída pela raiz — antes 09, agora fábrica + raiz

**O que existia:** `InvoiceCmdBuilder` com `withCustomer/withItems/withCurrency/build()`, relógio e
id injetados no construtor, `StoreFactory` como função e um composition root com o único `new`.

**Onde está agora:**

- **TS** — `ts/billing/composition.ts:14-22` chama `registerApp()`, obtém `makeAdapters()` e monta
  `Invoicing` por cima de `dispatch()`. `ts/billing/api/registry.ts:23-45` expõe `provideClock`,
  `provideIdGen`, `provideInvoices`, `provideBus`, `provideTelemetry` e `createApp()`, que falha com
  `E_INTERNAL` se o root não foi carregado —Composition root ainda é o único dono das instâncias.
- **Rust** — `rust/billing/composition.rs:70-74` concentra `Service::new(ports)`; casos de uso
  recebem `Ports`, não constroem nada.
- **PHP** — `php/billing/api/factories.php:6-43` contém fábricas puras de valores e o comentário
  normativo: os casos de uso não chamam `new`, não resolvem dependências e não conhecem
  adaptadores; `php/billing/bootstrap.php` faz o wiring.

**O que mudou e por quê:** não há classe `InvoiceCmdBuilder` — para um comando de quatro campos ela
era cerimônia. A garantia veio junto: validação acontece no `seal()` da AST e nos gates de schema;
relógio/id vêm de portas; nenhum `new`/`resolve` aparece em `use-cases/`. O que se perdeu foi a
forma, não a propriedade.

## 6. O que deliberadamente não veio

| Item antigo | Por que não está em `auy/` |
|---|---|
| `abstract class WriterFactory` e subclasses | Substituído por função/fábrica injetada; zero hierarquia oculta |
| `ClockSingleton.instance()` | Estado global proibido: relógio é porta |
| Versões TS + Python + Go do mesmo caso | Uma linguagem por fatia; as três pastas já cobrem a portabilidade |
| `accept()`/Visitor OO | Walker único + registro por `kind` com checagem de exaustividade |
| `strategies:`/`edge.guards` no manifesto | Vira adaptador no root e gate no `verify`; menos config para manter |
| Sete projeções (value, explanation, a11y, public-json, golden, audit, ...) | Quatro projeções com contrato observável: `semantic` (base obrigatória), `json`, `summary`, `trace`; `visual`, `voice` e `cli` são superfícies derivadas de `semantic`, não verdades paralelas. `a11y` deixa de existir como projeção separada |
| `repo replay` como verbo | Replay é a projeção `trace` com política selada + teste determinístico |

## 7. Como verificar sem sair de `auy/`

```sh
# TypeScript
cd ts && ./repo --json verify module=billing && ./repo --json test --all

# Rust
cd rust && cargo test --offline && cargo run --bin repo -- --json verify module=billing

# PHP
cd php && php bin/repo --json verify module=billing && php bin/repo --json test module=billing
```
As fronteiras de confiança seguem o mesmo caminho: entrada externa é dado, nunca autoridade; o modelo não nomeia caminho, comando, credencial ou destino; proveniência externa fica fixada por hash/commit. Segurança é invariante transversal, tratada em [segurança por construção](../20-seguranca-por-construcao.md) — não é pilar novo, projeção `security` nem campo `security.*`.

Em qualquer uma das três, `run op=issue_invoice` deve devolver `INV-0001`, total `1000`, evento
`InvoiceIssued` e projeção `semantic` com `json/summary/trace` derivados — com relógio, id e política
determinísticos. Depois, verifique as quatro camadas: o token é o mesmo do banco ao rótulo; a
operação funciona por teclado, CLI e saída textual sem handler paralelo; o operador tem custo,
jurisdição e degradação declarados; o produto oferece o mesmo fluxo por mais de um meio.

## 8. Frase-síntese

> As reflexões antigas viraram mecanismos aqui: **tabela no lugar de `if`, árvore selada no lugar de
> objeto mutável, raiz possuidora no lugar de singleton, semântica na raiz no lugar de acessibilidade
> acrescentada**. O que sobrou de cada uma é o que pode ser verificado por um comando — e a pergunta
> "quem fica de fora?" que o comando obriga a responder.

[Voltar ao índice](README.md).
