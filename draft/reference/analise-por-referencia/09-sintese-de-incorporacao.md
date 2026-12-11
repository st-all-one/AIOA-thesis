# 09 — Síntese de incorporação: o que a tese deve ganhar com o referencial

Este documento responde à pergunta final do corpus: frente a [`reference/`](../README.md), o que
deve **efetivamente** entrar em [`draft/ai-optimized-architecture/`](../../draft/ai-optimized-architecture/README.md)
sem inflar a tese? A resposta é curta: **pouca coisa nova; mais fechamento de contradições e
tornar explícito o que já é prometido**. Nenhuma alteração foi aplicada ao `draft/`; isto é uma
proposta priorizada.

## Veredito

A tese já absorveu o que importa das oito referências: módulo com contrato, nome único, fronteira
verificável, índice gerado, comando determinístico, erro estruturado, composição explícita e teste de
remoção de gate. O referencial acrescenta **ajustes de contrato**, não uma nova arquitetura.

Três princípios de incorporação:

1. **Corrigir antes de adicionar.** Uma contradição entre documentos custa mais contexto do que um
   conceito novo.
2. **Tornar o gate existente acionável.** Melhorar a mensagem de um gate é mais barato que criar
   outro.
3. **Medir antes de promover.** Toda ideia que não muda diff, custo ou erro quando removida é
   cerimônia ([06 §4](../../draft/ai-optimized-architecture/06-reflection-invariants.md),
   [18 §4.4](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md)).

## Incorporações ADOPT_NOW — baixo custo, alto ganho

| # | Incorporação | O que muda exatamente | Onde entra | Complexidade | Gate/evidência |
|---|---|---|---|---|---|
| A1 | **Fechar o replay com a política selada na trilha** | `hydrate(trace)` lê `trace.policy`; se `ctx.policy` divergir, falha `policy.mismatch`. Nunca recomputa com a política corrente | [10 §6](../../draft/ai-optimized-architecture/10-construction-as-ast.md), [18 §3.7 e §4.2](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md); reforço de INV-25/INV-28 | 0 conceito, 0 arquivo, ~30 tokens, 1 golden | `repo replay` com `ctx.policy` alterado produz o mesmo resultado ou erro explícito; duas execuções sem flake |
| A2 | **Frase canônica para a porta de persistência** | Relógio/id e costura intermodular são portas; persistência/telemetria só com `seam` nomeado (troca, fake, falha) e ADR. `ports.budget` conta portas **declaradas**, em `api/` ou `adapters/` | [02 §5 e §10](../../draft/ai-optimized-architecture/02-module-contract.md), [04 §4](../../draft/ai-optimized-architecture/04-comparison.md), [18 §3.3, §4.2, §6](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 1 campo (`seam`), 0 comando; resolve 3 contradições | `manifest.valid` rejeita porta sem `seam`; `adr.linked` para persistência/telemetria; medir reaberturas da dúvida "persistência é padrão?" |
| A3 | **Invariante nomeada com dono e teste** | `invariants` passa de string para `{id, rule, test, aggregate?}`; `domain/` entra só quando há invariante nomeada; agregado/repository não é gate de forma | [02 §2 e §10](../../draft/ai-optimized-architecture/02-module-contract.md), [06 §6](../../draft/ai-optimized-architecture/06-reflection-invariants.md), [18 §3.3](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 1 mudança de forma, 0 conceito novo, reusa INV-06/INV-13 | `test.located` cobre cada invariante; `adr.linked` se `domain/`/agregado entra; mutação da regra no dono prova o teste |
| A4 | **Contexto como par `(contexto, token)`** | `billing.invoice` e `shipping.invoice` coexistem; `token.unique` passa a ser único por par, com colisão apontando ambos os donos | [02 §2 e §8](../../draft/ai-optimized-architecture/02-module-contract.md), INV-02 em [06 §5](../../draft/ai-optimized-architecture/06-reflection-invariants.md), [18 §3.3](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 1 regra de schema, 0 comando | Buscas desambiguadas e escolhas erradas de módulo antes/depois; alias não declarado falha |
| A5 | **ADR ligado ao diff deixa de ser diferido** | Nova porta, export público ou extração de serviço exige `decisions/<id>.md` com gatilho, evidência, alternativas descartadas e consequência; o caminho aparece no diff | [04 §9](../../draft/ai-optimized-architecture/04-comparison.md), [07 §6-7](../../draft/ai-optimized-architecture/07-modular-monolith-path.md), [18 §3.1 e §6](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 0 arquivo/ID/comando novo; reusa `decisions/` e `repo verify` | `adr.linked` sai de "diferido" para "condicional"; erro com caminho ausente; menos reaberturas de decisão em revisão |
| A6 | **Evento como contrato: versão, ordem, listener declarado** | `api/events/*.schema` com `schema: event/1`, `listeners` e `order`; listener deve referenciar `operation.id` existente; "passive-aggressive command" vira erro de manifesto | [02 §3 e §8](../../draft/ai-optimized-architecture/02-module-contract.md), [15 §2 e §10](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) | 1 schema por evento, 0 comando; estende INV-35/INV-37 | `repo verify` com evento órfão ou listener inexistente falha com `{code,message,reproduce,hint?}` |
| A7 | **Idempotência por assinatura da trilha, sem outbox por padrão** | `event_id = trace.signature` (ou hash de `op.id + input`); reemissão não gera segundo efeito. Outbox/broker só com ADR | [15 §3](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md), [10 §6](../../draft/ai-optimized-architecture/10-construction-as-ast.md), [18 §3.6](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 1 campo no envelope, 0 tabela/comando | Golden de dupla execução; pergunta pós-retry "já aplicou?" desaparece da decisão |
| A8 | **Observabilidade como projeção da trilha** | `toTelemetry()` e `toAuditTrace()` leem AST selada (`scalar|null`, sem PII); não adicionar porta de telemetria nem correlação de logs | [10 §5-6](../../draft/ai-optimized-architecture/10-construction-as-ast.md), [18 §3.7](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md), INV-27/INV-29 | 0 arquivo/comando, reusa projeções | Telemetria com PII falha; decisão auditável sai de log vivo para projeção determinística |
| A9 | **Erro acionável na inversão de costura** | Trocar a mensagem genérica de `determinism.injected` por: "`now()/rand()/SQL em use-cases/<verbo>`; injete a porta do dono; veja `MODULE.md §4`" | [02 §4-5](../../draft/ai-optimized-architecture/02-module-contract.md), linha 11 de [18 §6](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | ~120 tokens, 0 conceito/comando | Gate existente; medir voltas e tokens do `ctx` após falha |
| A10 | **Falha agregada explícita em lote procedural** | Contrato `{processed, failed, errors[]}`; `--strict` em `repo verify module=X` falha com `failed > 0`; nenhum `except` que transforme falha em sucesso | [18 §3.5](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md), exemplo em [03](../../draft/ai-optimized-architecture/03-examples.md) | 1 fixture, 1 flag, 0 ID novo | "Verde com trabalho parcial" antes/depois; exit codificado com arquivo/linha |
| A11 | **Dono do módulo como campo de verdade** | Tornar `owner` obrigatório no manifesto/índice; corrigir a frase de [18 §3.3](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) que o diz opcional | [02 §1-2 e §8](../../draft/ai-optimized-architecture/02-module-contract.md), [18 §3.1 e §3.3](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | 1 frase corrigida | `manifest.valid` + `index.fresh`; tempo até o dono correto |
| A12 | **Corrigir o catálogo/trueza canônica** | Uma árvore canônica: `layout.guard` sai (absorvido por `gen.only_path`); nomes únicos para o "registro de funções"; IDs órfãos `dispatch.budget`/`rules.budget` removidos; erro com schema único `{code,message,reproduce,hint?,retryable?}`; `operations/strategies/edge/events` como quatro tabelas canônicas | [02 §1](../../draft/ai-optimized-architecture/02-module-contract.md), [18 §1, §4.2, §5.2, §6](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) | −1 conceito, −2 IDs órfãos, 3 linhas editadas | `gen.only_path`, `stdio.contract`, `exit.frozen`; nenhum gate novo |

**Critério das doze:** todas reduzem ambiguidade ou tornam gate existente acionável. Nenhuma cria
pacote, serviço, camada global ou mecanismo de execução novo. A1 e A12 corrigem bugs já registrados
pela própria tese; A2, A5 e A11 alinham documentos que hoje se contradizem.

## PILOT — entra só com evidência

| # | Ideia | Gatilho | Por que não é linha de base ainda |
|---|---|---|---|
| P1 | `rules: [{id, owner, test}]` com gate AST de dono único | Mesma regra aparece em dois casos de uso | Risco de falso positivo; precisa de mutação intencional mostrando voltas antes/depois |
| P2 | Orçamento de assinatura: >3 parâmetros viram `BuildContext` | Assinaturas crescem em tarefas reais | `BuildContext` já existe; só vira gate se medição mostrar tokens evitados |
| P3 | ACL como `translations: [{upstream_term, local_term}]`, restrita a `adapters/` | Vocabulário upstream contamina `use-cases/` | Só paga quando upstream realmente coage o modelo; medir termos e edições |
| P4 | Registro de portas no `ctx`: `required → implementação → fake` | Agente pergunta "de quem depende este caso de uso?" | Custo confessado pelas fontes; entra se o `ctx` estiver no loop real |
| P5 | `boundary.imports` derivado de `index.json`, com contagem de contratos consumidos | Violação de fronteira exige descoberta transglobal | Fontes mandam tratar força/estabilidade como métrica derivada, não novo ID |
| P6 | `ctx.bounded` como erro `MODULE_TOO_LARGE` quando `read_first` > 5 arquivos | Módulo estoura a janela do agente | Limite já é critério de aceite; falta medir se o erro muda o diff |
| P7 | `read_models` derivados no manifesto, com `read_model → fonte` no índice | Leitura se repete ou cruza módulo | Separação de intenção é barata; modelos duplicados precisam de evidência |

## REJECT — não incorporar

| Ideia | Razão |
|---|---|
| Mônadas, não estriteza, currying, HOF por forma, metas de linha | Ordem de erro imprevisível e conceitos extras; pureza útil já é INV-14/INV-58 |
| Modelo rico/agregado/repository por dogma, VO e hierarquia por prevenção | Já capturado como decisão local com invariante nomeada; gate de forma é cerimônia |
| CQRS global, event store, modelos duplicados, consistência eventual, coreografia de listeners, outbox por padrão | Multiplica contexto e verificação; a tese admite só trilha estreita e ADR com evidência |
| Círculos globais Clean/Onion, IoC container mágico, porta por adaptador | Quebram localidade; `root.owned`, `ports.budget` e fronteira local já entregam o mecanismo |
| `layout.guard` separado, `composition.root`, `dispatch.budget`, `rules.budget` | Conceitos órfãos ou duplicados; um nome, uma tabela |

## Ordem recomendada

1. **Lote 1 — correções de verdade:** A12, A2, A11, A1. Eliminam contradições que já estão
   documentadas; custo de edição, zero mecanismo novo.
2. **Lote 2 — contratos que o agente lê:** A3, A4, A5, A6, A7, A8, A9, A10. Todos reutilizam gates
   existentes; entrada natural em `02`, `10`, `15` e `18`.
3. **Lote 3 — pilotos:** P1–P7, cada um com run controlado e medição antes/depois. Promover só o que
   mudar diff ou custo.

## O que não mudar

A tese central, os três custos, a unidade de módulo, o monólito modular como linha de base, a
regra A/B/C, os 14 invariantes operacionais e a frase-síntese de [18 §8](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md).
O ganho pretendido é **mais precisão com o mesmo tamanho**, não mais arquitetura.

## Proveniência

AsIncorporações A1–A12 e P1–P7 são síntese deste corpus, não citações das fontes primárias. As
afirmações atribuídas estão em [`analise-por-referencia/`](README.md) e, atrás delas, em
[`fontes.md`](../fontes.md). Nenhuma medição foi executada aqui; benefícios são hipóteses até o
primeiro run real, conforme [18 §7](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md).
