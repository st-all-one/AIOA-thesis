# 26 — Catálogo histórico

Este capítulo é **rastreabilidade**, não gate operacional. Ele conserva a linhagem dos 64 IDs
históricos de invariantes e as reclassificações A/B/C para quem precisa responder de onde veio uma
regra. A linha de base executável é a matriz fechada de [19 — Catálogo de gates](19-catalogo-de-gates.md),
na ordem do contrato em [04 — Contrato e CLI](04-contrato-e-cli.md); nenhum ID deste capítulo entra
em `repo verify` sem entrar antes nessa matriz. A decisão do corte está em
[18 — Decisões registradas](18-decisoes-registradas.md) §15.

## 1. As três classes e a exceção do produto

| Classe | Definição | Efeito no agente |
|---|---|---|
| **A — benefício direto** | O mecanismo reduz um dos três custos por si | Decide e prova sem explorar |
| **B — disciplina mecanizável** | Boa prática que só vira vantagem com sinal, gate, erro e medição | Deixa de ser texto e passa a ser sinal |
| **C — julgamento legítimo** | Decisão com evidência, não forma fixa | Vira ADR com gatilho, não regra rígida |

A universalidade do produto não é A, B ou C: é construída no contrato, no gerador e no produto
gerado. Segurança é invariante de confiança transversal, não classe e não checklist; entra nas três
fronteiras de [07 — Invariante de confiança](07-confianca.md). O que muda só para pessoas é
justamente o produto, e por isso não merece ser descartado por "disciplina".

A conversão de B em garantia segue quatro passos: sinal observável → gate barato → erro acionável →
medição antes/depois. Se remover o gate não muda resultado, ele é cerimônia. O princípio de forma
correspondente está em [02 — Princípios de forma](02-principios.md) §2.

## 2. Catálogo HISTÓRICO INV-01…INV-64

Os 64 IDs abaixo são registros históricos. INV-20 (`layout.guard`) foi removido e não é gate;
INV-21 (`module.layout`) é o mesmo mecanismo de `gen.only_path` e não entra como ID separado;
INV-45/46/47/62 são políticas de golden/CLI, não gates independentes.

| ID | Invariante | Sinal observável | Gate histórico | Melhoria garantida | Origem |
|---|---|---|---|---|---|
| INV-01 | `manifest.valid` | Front matter incompleto | Schema do manifesto | `ctx` não começa com dado errado | 01/02 |
| INV-02 | `token.unique` | Mesmo `(id, token)` em dois donos ou alias não declarado | Checagem de aliases; índice expõe `context.token`, falha com token canônico | Uma busca desambiguada, uma decisão | 01/02 |
| INV-03 | `surface.exports` | Símbolo público fora do papel de contrato declarado | Gate de superfície por papel | Consumidor não lê implementação | 02 |
| INV-04 | `boundary.imports` | Import direto entre módulos | AST/arch gate | Paralelismo sem coordenação prévia | 02/04 |
| INV-05 | `boundary.data` | SQL/ORM em tabela alheia | Guard de propriedade | Acoplamento invisível detectado | 02 |
| INV-06 | `test.located` | Caso de uso sem teste mapeado | Manifesto + `repo test` | Verificação por unidade | 01/02/03 |
| INV-07 | `commands.live` | Comando do manifesto não resolve | Snapshot do comando | Autonomia não quebra com deriva | 01/05 |
| INV-08 | `ctx.always_verifies` | Saída do `ctx` sem comando final | Checagem da saída | Agente sempre sabe como provar | 03/05 |
| INV-09 | `ctx.bounded` | Pacote acima de `--max-tokens` | Orçamento + corte explícito | Contexto não estoura silenciosamente | 05 |
| INV-10 | `index.fresh` | Hash do índice ≠ hash dos manifestos | Freshness gate | Mapa estrutural confiável | 02/05 |
| INV-11 | `recipes.executable` | Comando ou arquivo citado não existe | Lint de receita | Prompt eficiente não apodrece | 02/05 |
| INV-12 | `ports.budget` (condicional) | Portas declaradas acima do limite; segunda costura ou porta sem justificativa | Contagem + `adr.linked` | Decisão de costura não se repete | 02/04 |
| INV-13 | `adr.linked` (condicional ativo) | Nova porta/serviço ou diff sem ADR referenciado | Gatilho no diff, ADR ligado ao diff | Julgamento vira registro recuperável | 04/05 |
| INV-14 | `determinism.injected` | Relógio/id/random soltos no caso de uso | AST gate | Gate comparável, sem flake | 01/03 |
| INV-15 | `errors.structured` | Erro fora do schema acordado | Schema de erro | Correção sem abrir o repositório | 01/03/05 |
| INV-16 | `sandbox.clean` | Segredo real ou efeito externo no teste | Sandbox guard | Reversibilidade e sem vazamento | 01/05 |
| INV-17 | `gen.only_path` | Arquivo gerado sem checksum reconhecível | Gate do gerador | Caminho de ouro de fato único | 01/05 |
| INV-18 | `metrics.observed` | Métrica autorrelatada pelo agente | Coleta em execução real | Melhoria mensurável, não narrada | 05 |
| INV-19 | `verify.only_gate` | "Verde" vindo de fora de `repo verify` | Gate único de pronto | Fim de tarefa inequívoco | 05 |
| INV-20 | `layout.guard` | Pasta fora do layout prescrito | Guard de layout | Forma consistente | 01/02 |
| INV-21 | `module.layout` | Papel do módulo fora do layout prescrito | Checagem de layout | Papéis previsíveis | 01/02 |
| INV-22 | `root.owned` | Acesso global/estático a instância mutável | AST gate no composition root | Testes e agentes isolados | 08 |
| INV-23 | `build.validates` | Builder sem validação no `build()` | Contract test + schema | Erro antes de qualquer I/O | 08 |
| INV-24 | `factory.as.port` | Herança de criador dentro de casos de uso | Gate de arquitetura | Variação sem hierarquia oculta | 08 |
| INV-25 | `trace.replayable` | Trilha sem `hydrate` verificável; `trace.policy` ausente no replay | Replay em sandbox lendo `trace.policy` | Evidência reproduzível | 10 |
| INV-26 | `exact.numeric` | `float` em valor monetário ou taxa | Gate de tipo | Determinismo entre linguagens | 10 |
| INV-27 | `projection.single_source` | Projeção reconstrói regra em vez de ler a AST | AST diff | Uma verdade, muitas saídas | 10 |
| INV-28 | `ast.versioned` | AST sem `schema` versionado; replay sem `trace.policy` selado | Schema check + política selada na trilha | Replay sobrevive à evolução | 10 |
| INV-29 | `trace.pii_boundary` | Ator/token em projeção pública ou telemetria | Gate de saída | Auditoria rica, saída limpa | 10 |
| INV-30 | `composite.immutable` | Nó com `add`/`remove` ou mutação após `seal()` | AST gate + freeze check | Replay idêntico, paralelismo seguro | 11/12 |
| INV-31 | `projection.exhaustive` | `kind`/`type` novo sem projetor correspondente | Cobertura do registro de projeções | Uma verdade, N saídas sem divergência | 11/12 |
| INV-32 | `adapter.generated` | Adapter manual onde o manifesto declara porta | Diff do gerador | Fronteira previsível, fake garantido | 11/12 |
| INV-33 | `edge.declared` | Guard/cache/audit aplicado fora do entrypoint | AST gate no root | Efeito visível no diff, sem magia | 11/12 |
| INV-34 | `flyweight.immutable` | Objeto compartilhado mutável entre módulos | Freeze check no root | Isolamento preservado | 11/12 |
| INV-35 | `dispatch.declared` | Operação executada sem entrada no manifesto | Registry + AST gate | Comportamento descoberível | 13/14/15 |
| INV-36 | `pipeline.terminal` | Pipeline sem passo terminal ou que engole o pedido | Checagem da cadeia | Fail-loud preservado | 13/14/15 |
| INV-37 | `event.declared` | Evento/listener fora do manifesto; listener sem `operation.id` declarado | Diff do manifesto: `schema: event/1` e `order` no evento | Ordem e autoria visíveis | 13/14/15 |
| INV-38 | `state.as_data` | Objeto de estado com backreference ao contexto | AST gate | Mudança visível no `diff` | 13/14/15 |
| INV-39 | `no.template.inheritance` | Herança de esqueleto de algoritmo em casos de uso | Gate de arquitetura | Sem hierarquia oculta | 13/14/15 |
| INV-40 | `strategy.budget` | Registro de strategies acima do limite sem ADR | Contagem + `adr.linked` | Variação com evidência | 13/14/15 |
| INV-41 | `unmatched.error` | Regra/pedido sem casamento cai em ação padrão silenciosa | Cobertura de `default.error` | Fail-loud na borda | 16 |
| INV-42 | `ast.closed` | Operador, laço, estado mutável ou I/O fora da allowlist da DSL | AST gate | Poder limitado, decisão barata | 16 |
| INV-43 | `ctx.hot_first` | Entrada fria antes da quente ou ordem sem política de frequência | Ordem do `ctx` + medição | Contexto quente primeiro | 16 |
| INV-44 | `manifest.linted` | Manifesto fora do schema/lint da casa | Schema lint no CI | Contrato consistente antes do código | 16 |
| INV-45 | `derived.generated` | Doc/fake/fixture/golden escrito à mão onde o schema pode gerar | Diff do gerador | Uma fonte, N derivados | — |
| INV-46 | `stdio.contract` | Log em stdout ou envelope divergente entre verbos | `--json 2>/dev/null` + golden por módulo/verbo/invariante | Uma máquina lê a saída sem adivinhar | — |
| INV-47 | `exit.frozen` | Código novo/mudado sem matriz e golden derivado | Matriz por verbo + `golden/<module>/<verb>.json` versionado por schema | Erro acionável sem prosa | — |
| INV-48 | `closed.sets` | Enum/flag de lista aceita valor fora do conjunto sem sugestão | Validação fechada com sugestão | Correção em uma edição | 17 |
| INV-49 | `list.unambiguous` | Forma por espaço, alias duplo ou posicional usado como metadado | Parser gate | Nenhum valor descartado em silêncio | 17 |
| INV-50 | `scope.required` | Varredura global sem filtro nem opt-in explícito | Exit 2 no comando | Custo e ruído nunca acidentais | 17 |
| INV-51 | `disclosure.gradual` | Saída default entrega corpo completo de todos os hits | Custo de contexto medido | Contexto gasto no hit que decide | 17 |
| INV-52 | `handoff.budgeted` | Handoff sem orçamento, `dropped` ou retomada 1:1 | Teste de bytes idênticos | Retomada sem re-busca e sem estouro | 17 |
| INV-53 | `propose.accept` | Escrita/merge/forget sem fase de proposta e aceite | Diff de propostas | Nenhuma mutação silenciosa | 17 |
| INV-54 | `close.evidence` | Tarefa fechada sem `outcome` inferido de validator | Gate de evidência | "Pronto" com lastro | 17 |
| INV-55 | `derived.not_stored` | Confiança, papel, progresso, impacto ou expiração gravados como campo | AST/schema gate | Uma verdade, N projeções sem mentira | 17 |
| INV-56 | `degrade.warned` | Canal opcional falha sem `warnings[]` ou muda exit | Envelope + `strict` config | Degradação visível sem falso verde | 17 |
| INV-57 | `commit.staged` | Escrita multiarquivo sem ordem segura ou rebuild parcial | Crash-injection + stress | Leitor nunca vê estado pela metade | 17 |
| INV-58 | `determinism.linted` | Relógio/FS/RNG/HashMap/panic diretos no núcleo | Lint de proibição | Determinismo checado pelo compilador | 17 |
| INV-59 | `edges.explicit` | Extração textual virada aresta canônica | Diff do grafo | Sugestão não contamina a verdade | 17 |
| INV-60 | `edge.catalog` | Borda ou verbo novo sem teste que o trava | Matriz + catálogo | Mapa de impacto legível por IA | 17 |
| INV-61 | `agent.source.readonly` | Ferramenta escreve na fonte de memória do agente | Permissão de escrita no adaptador | Posse clara, sem migração de schema alheio | 17 |
| INV-62 | `protocol.static` | Protocolo injetado muda com estado ou versão sem golden derivado | Golden por módulo/verbo/invariante, `sha256` + seed/fixture mínima para saídas grandes | Cache e retomada estáveis | — |
| INV-63 | `why.closed` | Motivo livre ou contribuição de canal ausente no `--json` | Enum + envelope | Explicação parseável e diagnóstico sem LLM | 17 |
| INV-64 | `id.derived` | Id inventado, reescrito na reclassificação ou `body_hash` divergente | Recálculo determinístico | Linhagem estável sob retry e movimento | 17 |

INV-20 e INV-21 estão listados para completar a linhagem dos 64 IDs, mas foram removidos: o layout
é papel declarado no manifesto, não forma de pasta. Eles não têm gate correspondente na matriz de
[19](19-catalogo-de-gates.md).

## 3. Reclassificações A/B/C relevantes

A tabela registra a classe histórica de cada um dos doze princípios de forma e os nomes que a lista
normativa de [02 — Princípios de forma](02-principios.md) usa hoje. Quatro nomes históricos não são
entradas da lista atual; os mecanismos que os substituem estão nomeados na última coluna.

| # | Nome histórico | Classe | Nome normativo atual | Mecanismo que substitui o nome antigo |
|---|---|---|---|---|
| 6.1 | Localidade de contexto | A | Localidade de contexto | `ctx.always_verifies` com orçamento e `test.located` |
| 6.2 | Nome canônico | B | Nome canônico | `token.unique` com token único por par `(id, token)` |
| 6.3 | Contrato explícito | A | Contrato público explícito | `surface.exports`, `boundary.imports` e `root.owned` reconcilado em `determinism.injected` |
| 6.4 | Caminho de ouro | B | Um caminho de ouro | `gen.only_path` com gerador único |
| 6.5 | Metadados legíveis | B | Metadados legíveis por máquina | `manifest.valid` e `index.fresh` |
| 6.6 | Comandos determinísticos | A | Comandos determinísticos | `commands.live` e `verify.only_gate` |
| 6.7 | Feedback rápido | A | Feedback rápido | Orçamento de latência em `ctx.always_verifies` |
| 6.8 | Verificação como spec | A/B | Verificação como especificação | Nome de teste comportamental e `test.located` |
| 6.9 | Baixo raio de explosão/reversibilidade | B | Derivado não é verdade; erro que ensina; fronteira de propriedade | Orçamento de costuras, sandbox, `dry-run`, `boundary.imports` e `boundary.data` |
| 6.10 | Documentação como contexto executável | B | Metadados legíveis por máquina; um caminho de ouro; verificação como especificação | `MODULE.md`, receitas só para tarefa repetida e teste como especificação |
| 6.11 | Sem magia | B | Contrato público explícito; derivado não é verdade | `determinism.injected` cobre `new`, `resolve()` e `Instance()` fora do composition root |
| 6.12 | Ordem e previsibilidade | A | Comandos determinísticos; verificação como especificação | Relógio/id injetados, ordem de registros e saída em golden, `dispatch.fail_loud` |

A lista normativa permanece com doze entradas; os nomes históricos são aliases de consulta, não
princípios adicionais. A decisão que congela essa leitura está em
[18 — Decisões registradas](18-decisoes-registradas.md) §17.

## 4. Recorte operacional

O recorte que entra em `ctx` é o da matriz de [19](19-catalogo-de-gates.md): os 14 gates de base na
ordem exata do contrato, mais `secrets.absent` quando há CLI e golden, e os gates condicionais de
superfície de produto quando há contrato `SemanticNode`. Todos os outros IDs acima são
rastreabilidade: ajudam a responder por que uma regra existe, não a decidir se o módulo está pronto.
Golden é snapshot derivado do contrato, não verdade; o `golden_sha256` publicado é o hash do payload
`.json`, nunca dos sidecars.

---

[18 — Decisões registradas](18-decisoes-registradas.md) · [19 — Catálogo de gates](19-catalogo-de-gates.md) · [25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)
