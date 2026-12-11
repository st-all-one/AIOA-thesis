# 07 — CQRS, Event Sourcing e Event-Driven vs. a tese AI-first

> **Escopo:** contraste entre a síntese local de CQRS, Event Sourcing (ES) e arquitetura orientada a
> eventos ([`04-cqrs-event-sourcing-event-driven.md`](../architectural-styles/04-cqrs-event-sourcing-event-driven.md))
> e a tese AI-first de [`draft/ai-optimized-architecture/`](../../draft/ai-optimized-architecture/).
> A pergunta não é "CQRS/ES/EDA são bons?", mas **quais das três decisões pagam os três custos do
> agente — descoberta, decisão, verificação — e quais apenas importam complexidade disfarçada de
> arquitetura**. Mantêm-se separadas as afirmações atribuídas a Fowler (via fontes primárias
> registradas em [`fontes.md`](../fontes.md)) e a síntese deste documento.

## 1. O que a referência afirma

Três decisões independentes, não um pacote: CQRS separa modelos, ES troca a fonte da verdade, EDA
troca o modo de comunicação. A confusão entre elas é o diagnóstico inicial: Fowler relata um projeto
em que se dizia que ES era um desastre porque "any change took twice the work to update both the
read and write models", e nota que nessa frase detecta "a potential confusion between
event-sourcing and CQRS" (Fowler, 2017, `architectural-styles/downloads/fowler-event-driven.html`,
seção "Making sense of these patterns"; índice em [`fontes.md:37`](../fontes.md#L37)).

**CQRS.** "CQRS stands for Command Query Responsibility Segregation" e "you can use a different
model to update information than the model you use to read information"; o alerta é explícito: "for
most systems CQRS adds risky complexity" (Fowler, 2011, `fowler-cqrs.html`, parágrafos iniciais;
[`fontes.md:35`](../fontes.md#L35)). A justificativa é que "having the same conceptual model for
commands and queries leads to a more complex model that does neither well" (ib.). As variações
incluem modelos sobre o mesmo banco, bancos separados com "real-time ReportingDatabase", ou os
mesmos objetos com interfaces distintas — "usually when I hear of CQRS, they are clearly separate
models" (ib., parágrafos "The in-memory models…"). A recomendação de escopo é estreita: "CQRS should
only be used on specific portions of a system (a BoundedContext in DDD lingo) and not the system as
a whole"; é "suited to complex domains", além do caso de desempenho em que separar carga de leitura e
escrita permite escalar cada lado (ib., seção "When to use it"). O próprio autor resume a
experiência: "the majority of cases I've run into have not been so good, with CQRS seen as a
significant force for getting a software system into serious difficulties", e oferece a alternativa
mais barata: "remember that you can still use a ReportingDatabase" (ib.). Modelos separados "raises
questions about how hard to keep those models consistent, which raises the likelihood of using
eventual consistency" (ib.).

**Event Sourcing.** "Event Sourcing ensures that all changes to application state are stored as a
sequence of events", permitindo "reconstruct past states" e "adjust the state to cope with
retroactive changes" (Fowler, 2005, `fowler-event-sourcing.html`, seções iniciais;
[`fontes.md:36`](../fontes.md#L36)). A garantia que distingue ES de log comum é: "The key to Event
Sourcing is that we guarantee that all changes to the domain objects are initiated by the event
objects" (ib.) — sem isso, "um log de auditoria ou histórico de posições não é event sourcing"
([síntese local](../architectural-styles/04-cqrs-event-sourcing-event-driven.md#L93)). As três
facilidades nomeadas são *Complete Rebuild* ("discard the application state completely and rebuild
it by re-running the events"), *Temporal Query* ("determine the application state at any point in
time", com linhas paralelas "analogous to branching in a version control system") e *Event Replay*
(reverter evento passado e eventos posteriores, recomputar) (ib., seção "How it Works"); snapshots
existem "so that you don't have to process all the events from scratch every time" (Fowler, 2017,
`fowler-event-driven.html`). Os custos são nomeados: a interface "is an interface style that not
everyone is comfortable with, and many find to be awkward" e "not a natural choice"; "Replaying
events becomes problematic when results depend on interactions with outside systems. We have to
figure out how to deal with changes in the schema of events over time. Many people find the event
processing adds a lot of complexity to an application" (Fowler, 2005 e 2017, ib.). Para auditoria
simples, "you could also do this with more regular logging mechanisms, and that way not have to
deal with the odd interface" (Fowler, 2005, ib.); para recursos como *Parallel Models*/*Retroactive
Events*, "it isn't wise to leave this decision to later refactoring" (ib., "When to Use It").

**EDA.** Fowler separa quatro sentidos de "evento": *Event Notification* — "the source system
doesn't really care much about the response", com "low level of coupling", mas cujo fluxo "can be
hard to see such a flow as it's not explicit in any program text. Often the only way to figure out
this flow is from monitoring a live system"; *Event-Carried State Transfer* (ECST) — receptores
recebem os dados alterados e não precisam contactar a origem, com "greater resilience", "no remote
call required" e "less load on the source system", ao preço de "lots of data schlepped around and
lots of copies" e "more complexity on the receiver"; ES e CQRS (Fowler, 2017,
`fowler-event-driven.html`, seções "Event Notification", "Event-Carried State Transfer", "Event
Sourcing", "CQRS"; [`fontes.md:37`](../fontes.md#L37)). A armadilha nomeada é o "passive-aggressive
command": "when an event is used as a passive-aggressive command", isto é, o emissor espera uma ação
do receptor mas disfarça a intenção como evento, algumas vezes com "just some id information and a link
back to the sender" (ib.). Sobre CQRS dentro desse mapa: "Strictly CQRS isn't really about events,
since you can use CQRS without any events present in your design" (ib.). O fechamento vale como
critério de corte: "all these patterns are good in the right place and bad when put on the wrong
terrain. But it's hard to figure out what the right terrain is when we conflate the patterns" (ib.).

**Síntese local, não atribuída a Fowler:** o fluxo combinado (Comando → modelo de escrita → log →
projeção; notificação só com id/link; transferência com cópia no receptor) e o layout dentro de um
módulo da tese (`api/commands`, `api/queries`, `application`, `domain`, `projections`,
`infra/events`) aparecem em
[`04-cqrs-event-sourcing-event-driven.md:186-211`](../architectural-styles/04-cqrs-event-sourcing-event-driven.md#L186).
A seção 7 desse mesmo documento já registra a tensão com a tese, inclusive a política "evento de
domínio é integração explícita com contrato versionado e índice; comando permanece comando" e a
dependência de `6.12` para replay confiável
([`04-cqrs-event-sourcing-event-driven.md:234-258`](../architectural-styles/04-cqrs-event-sourcing-event-driven.md#L234)).
**Este documento não repete essa política como conclusão: testing-a contra o corpus canônico é o
trabalho abaixo.**

## 2. O que a tese afirma

A métrica é "menos tokens por decisão correta"; os três custos são descoberta, decisão e verificação
([`README.md:11-28`](../../draft/ai-optimized-architecture/README.md#L11),
[`01-thesis-and-principles.md:21-67`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L21)).
A unidade é o módulo autocontido, com `api/` como única superfície crossing e manifesto legível por
máquina ([`02-module-contract.md:1-50`](../../draft/ai-optimized-architecture/02-module-contract.md#L1),
[`02-module-contract.md:114-165`](../../draft/ai-optimized-architecture/02-module-contract.md#L114)).
O princípio `6.12` exige "Ordem explícita de registros, slots, eventos e saídas. Nada de `now()` ou
aleatoriedade soltos" ([`01:178-182`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L178));
o teste do agente sem memória exige, em poucos arquivos, entrada, operação, testes, comando de prova e
dependências ([`01:77-89`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L77)).

Sobre eventos especificamente, a tese já tem uma posição mais firme do que a síntese da referência
admite:

- eventos publicados são `public` no manifesto, com "Nome estável, payload mínimo, sem dado
  sensível" ([`02-module-contract.md:64-95`](../../draft/ai-optimized-architecture/02-module-contract.md#L64),
  [`02:118-126`](../../draft/ai-optimized-architecture/02-module-contract.md#L118)); o índice gerado
  registra `published_events` ([`02:207-233`](../../draft/ai-optimized-architecture/02-module-contract.md#L207)).
- `INV-37 event.declared`: "Evento/listener emitido fora do manifesto", com gate "diff do manifesto"
  e melhoria "Ordem e autoria visíveis"; `INV-35 dispatch.declared` e `INV-36 pipeline.terminal`
  cobrem operação e cadeia ([`06-reflection-invariants.md:89-91`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L89),
  [`15-data-driven-dispatch.md:165-174`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md#L165)).
- "Observer é aceito como **evento nativo declarado**, não como `subscribe()` dentro do objeto.
  Listener oculto é custo de descoberta e ordem de execução implícita. O manifesto deve listar
  eventos, listeners e ordem" ([`13-behavioral-patterns.md:81-87`](../../draft/ai-optimized-architecture/13-behavioral-patterns.md#L81));
  em código, `eventBus.emit(..., { order: manifest.events[0].order })` e "Evento não carrega linhas,
  nomes nem e-mail — apenas ponteiros"
  ([`14-behavioral-patterns-in-practice.md:191-210`](../../draft/ai-optimized-architecture/14-behavioral-patterns-in-practice.md#L191)).
- A tabela canônica de `events` tem `name`, `payload`, `listeners`, `order`; o runtime em cinco passos
  termina em `edge.out + events` ([`15-data-driven-dispatch.md:19-63`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md#L19)).
- Replay na tese **não é event store**: é "event-sourcing **estreito**: não um event store global,
  apenas evidência reconstruível por construção" — AST imutável, `seal()`, projeções exaustivas,
  trilha append-only, `hydrate(trace)` e `repo replay module=X trace=<id>`
  ([`10-construction-as-ast.md:59-67`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L59),
  [`10:130-151`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L130),
  [`10:149-165`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L149)).
- A tese não promete "resolver distribuição e consistência de sistemas distribuídos"
  ([`01:211-221`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L211)); a ADR de
  forma registra "transação única" e "não paga consistência eventual" como vantagens do monólito
  modular, com microsserviço como exceção condicionada a evidência
  ([`07-modular-monolith-path.md:6-8`](../../draft/ai-optimized-architecture/07-modular-monolith-path.md#L6),
  [`07:25-42`](../../draft/ai-optimized-architecture/07-modular-monolith-path.md#L25),
  [`07:90-108`](../../draft/ai-optimized-architecture/07-modular-monolith-path.md#L90)).
- A síntese canônica corta o AST/replay ao mecanismo condicional e aponta uma contradição aberta:
  "`12:244-259` hidrata com `ctx.policy`, não com a política selada na trilha — replay sob política
  alterada muda o resultado sem erro"; ainda assim mantém "uma verdade com projeções exaustivas
  quando há AST" como não negociável
  ([`18-global-review-and-minimal-core.md:145-151`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L145),
  [`18:216-217`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L216),
  [`18:223-228`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L223)).
- A regra para gate novo é: sinal observável, quem paga, erro que diz o próximo passo, medição
  antes/depois; "se remover o gate o resultado do agente não muda, o gate é cerimônia"
  ([`06-reflection-invariants.md:30-49`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L30),
  [`README.md:46-59`](../../draft/ai-optimized-architecture/README.md#L46)).

**Síntese (não atribuída às fontes):** a tese já incorporou a parte de EDA que é barata para um
agente — evento como tabela declarada — e já incorporou a parte de ES que é barata — trilha por
construção. O que ela rejeita explicitamente é justamente o que CQRS, ES e EDA adicionam quando
aplicados ao sistema todo: modelos duplicados, fonte da verdade duplicada, fluxo implícito e
consistência eventual.

## 3. Prós: o que a referência fortalece na tese

| Afirmação da referência | O que fortalece na tese | Onde entra |
|---|---|---|
| "you can use a different model to update information than the model you use to read information" (Fowler, 2011) | Dá vocabulário para separar intenção (`api/commands/`) de forma de leitura, reduzindo ambiguidade de contrato sem exigir dois stores | [`02-module-contract.md:15-41`](../../draft/ai-optimized-architecture/02-module-contract.md#L15); [`14:46-74`](../../draft/ai-optimized-architecture/14-behavioral-patterns-in-practice.md#L46) |
| "CQRS should only be used on specific portions of a system", "suited to complex domains" (Fowler, 2011) | É o mesmo formato da política C da tese: decisão local com gatilho e ADR, não gate global — casa com "domínio rico só quando a invariante pede" | [`01:207-209`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L207); [`02:279-283`](../../draft/ai-optimized-architecture/02-module-contract.md#L279) |
| "remember that you can still use a ReportingDatabase" (Fowler, 2011) | Oferece a alternativa de baixo custo antes de duplicar modelos; ecoa "simplicidade continua vencendo" e o corte de overengineering | [`10:161-165`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L161); [`18:178-195`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L178) |
| "all changes to the domain objects are initiated by the event objects" (Fowler, 2005) | Justifica a exigência de que a trilha seja a evidência da decisão, não um log acessório — casa com "verificação como especificação" | [`01:158-162`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L158); [`10:130-151`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L130) |
| *Complete Rebuild*, *Temporal Query*, *Event Replay* (Fowler, 2005) | São a forma mais antiga do que a tese chama `trace.replayable` e `hydrate(trace)`: prova reproduzível sem humano | [`06:79`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L79); [`10:59-67`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L59) |
| "multiple working copies with different schema" e snapshots para não reprocessar tudo (Fowler, 2017) | Apoia `schema: domain-ast/1` versionado e projeções como derivados, em vez de reescrever a regra em cada saída | [`10:72-126`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L72); [`06:81-83`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L81) |
| "passive-aggressive command" e "low level of coupling" (Fowler, 2017) | Dá o nome do erro que `INV-35 dispatch.declared` já pune: intenção de comando disfarçada de notificação esconde a operação do manifesto | [`13:81-87`](../../draft/ai-optimized-architecture/13-behavioral-patterns.md#L81); [`15:59-63`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md#L59) |
| "order: [auditoria.registrar, metricas.registrar]" não é Fowler, é a tese; Fowler fornece o motivo pelo qual ordem declarada importa: fluxo invisível no texto (2017) | Transforma uma convenção escrita em invariante com sinal observável — exatamente a conversão B → garantia | [`14:191-210`](../../draft/ai-optimized-architecture/14-behavioral-patterns-in-practice.md#L191); [`06:30-49`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L30) |

## 4. Contras: onde a referência custa contexto/decisão/verificação ou contradiz a tese

| Custo da referência | Diagnóstico crítico (síntese) | Contradição com a tese / evidência na tese |
|---|---|---|
| CQRS duplica contratos e modelos ("twice the work", na versão confundida com ES) | Dois modelos significam dois conjuntos de nomes, dois schemas e duas decisões por mudança; o agente precisa provar a sincronização, não só a regra | `6.2` "um conceito, um nome" e `6.3` contrato único em `api/`; [`01:127-135`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L127), [`02:114-126`](../../draft/ai-optimized-architecture/02-module-contract.md#L114) |
| CQRS "raises the likelihood of using eventual consistency" (Fowler, 2011) | Consistência eventual transforma verificação determinística em observação de estado convergindo; o gate deixa de ser local | "transação única" é vantagem explícita do monólito modular; [`07:36-42`](../../draft/ai-optimized-architecture/07-modular-monolith-path.md#L36), [`07:103-104`](../../draft/ai-optimized-architecture/07-modular-monolith-path.md#L103) |
| "the majority of cases I've run into have not been so good" (Fowler, 2011) | A referência desaconselha o default; adotar CQRS por moda paga a taxa antes de haver evidência de escala ou domínio | Regra para gate novo (`18:230-235`) e política de exceção com ADR (`04:160-168`); [`18:230-235`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L230), [`04:160-168`](../../draft/ai-optimized-architecture/04-comparison.md#L160) |
| ES: "Replaying events becomes problematic when results depend on interactions with outside systems" e "changes in the schema of events over time" (Fowler, 2017) | Replay exige determinismo global de relógio, id, ordem e entradas externas. A tese garante relógio/id (`determinism.injected`), mas declara explicitamente que não resolve sistemas distribuídos | [`01:178-182`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L178), [`01:211-221`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L211), [`18:11`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L11) |
| ES: interface "awkward", "not a natural choice"; auditoria pode usar "more regular logging mechanisms" (Fowler, 2005) | Fonte da verdade como log de eventos troca uma leitura simples por reconstrução; para auditoria comum, a trilha estreita da tese entrega o mesmo com menos mecanismo | "event-sourcing estreito: não um event store global"; [`10:149-151`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L149), [`10:152-165`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L152) |
| ES: "it isn't wise to leave this decision to later refactoring" (Fowler, 2005) | A decisão é difícil de reverter; na tese isso é uma decisão C com ADR e gatilho, não um gate de forma — impor ES cedo congela o modelo errado | [`06:129-141`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L129), [`04:160-168`](../../draft/ai-optimized-architecture/04-comparison.md#L160) |
| EDA: fluxo "not explicit in any program text", só visível "from monitoring a live system" (Fowler, 2017) | É o custo de descoberta multiplicado: publicador, assinantes, contrato e ordem deixam de estar no diff. O agente precisa de monitoração para responder "onde está?" | `INV-37` exige evento e listener no manifesto; teste do agente sem memória; [`06:91`](../../draft/ai-optimized-architecture/06-reflection-invariants.md#L91), [`01:77-89`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md#L77) |
| ECST: "lots of data schlepped around and lots of copies" e "more complexity on the receiver" (Fowler, 2017) | Cópia no receptor cria uma segunda verdade a sincronizar e um dono ambíguo para cada campo — o oposto de "dados com dono" | "Evento não carrega linhas, nomes nem e-mail — apenas ponteiros"; [`14:209-210`](../../draft/ai-optimized-architecture/14-behavioral-patterns-in-practice.md#L209), [`02:154-165`](../../draft/ai-optimized-architecture/02-module-contract.md#L154) |
| "passive-aggressive command" (Fowler, 2017) | Evento que espera resposta esconde a intenção do manifesto e quebra `fail-loud`: ninguém sabe qual operação falhou | `unmatched.error`, `dispatch.declared`; [`15:59-63`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md#L59), [`18:140-141`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L140) |
| Contradição interna identificada pela própria tese: replay hidrata com `ctx.policy` em vez da política selada | A referência diz que schema e dependências externas tornam replay problemático; a tese encontra o problema em casa, e ele muda o resultado sem erro — pior que flake, é falso verde | [`18:216-217`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L216), [`10:141-147`](../../draft/ai-optimized-architecture/10-construction-as-ast.md#L141) |
| CQRS/ES/EDA como pacote ("three patterns conflated") | Combinar os três multiplica decisões: viram quatro modelos, duas fontes da verdade e um fluxo implícito — exatamente o que o corte de overengineering remove | "menos documento, com mais coisa executável"; [`18:1-6`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L1), [`18:178-195`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md#L178) |

## 5. Ideias incorporáveis

1. **Separar vocabulário de comando e consulta dentro de `api/`, sem duplicar store nem entidade.**
   - *Gatilho:* módulo com mais de uma leitura que reconstrói regra para montar resposta; um caso de uso de escrita e uma projeção de leitura divergem no nome do mesmo campo.
   - *Onde entra:* `draft/ai-optimized-architecture/02-module-contract.md` §3 (Superfície pública x interna) e `14-behavioral-patterns-in-practice.md` §1.
   - *Gate/invariante:* `surface.exports` (`INV-03`) continua único; `projection.single_source` (`INV-27`) proíbe que a projeção reimplemente a regra; nenhum `data.tables` duplicado por módulo.
   - *Evidência:* diff de um módulo piloto antes/depois medindo arquivos abertos e tokens/decisão no `ctx`; teste que falha quando projeção e valor divergem.

2. **Registrar `read_models` derivados no manifesto, na mesma lista de `published_events`.**
   - *Gatilho:* aparece uma projeção consumida por outro módulo ou uma consulta reimplementada em dois lugares.
   - *Onde entra:* `02-module-contract.md` §2 (`MODULE.md` front matter) e §8 (índice gerado); síntese em `18-global-review-and-minimal-core.md` §3.3.
   - *Gate/invariante:* `index.fresh` (`INV-10`) cobre `read_model → fonte`; `derived.generated` (`INV-45`) impede edição manual; `boundary.data` (`INV-05`) continua proibindo leitura direta de tabela alheia.
   - *Evidência:* `repo index` mostrando a aresta; run com o gate desligado deve mudar o diff ou o custo, conforme `06` §4.

3. **Transformar o "passive-aggressive command" em erro de manifesto explícito.**
   - *Gatilho:* um listener nomeado no `events:` chama uma operação que não está em `operations:` ou espera resposta do emissor.
   - *Onde entra:* `15-data-driven-dispatch.md` §10 (invariantes) e `13-behavioral-patterns.md` §5 (Observer/Chain condicionados).
   - *Gate/invariante:* estender `INV-37 event.declared` com checagem de que todo listener referencia uma `operation.id` declarada; ausência cai em `dispatch.declared`/`unmatched.error` com `{code, message, reproduce, hint}`.
   - *Evidência:* teste com evento órfão e com evento que dispara operação inexistente; golden do erro com próxima ação.

4. **Publicar contrato de evento versionado com payload de ponteiros e ordem, não dados copiados.**
   - *Gatilho:* novo evento cruza módulo; receptor passa a precisar de campo que hoje vive no dono do dado.
   - *Onde entra:* `02-module-contract.md` §3, `14-behavioral-patterns-in-practice.md` §8 e `15-data-driven-dispatch.md` §2 (tabela `events`).
   - *Gate/invariante:* `schema: event/1` no `api/events/*.schema`, `listeners`/`order` obrigatórios, `trace.pii_boundary` (`INV-29`) barrando PII; `event.declared` (`INV-37`) falha se emissor ou listener estiverem em código fora do manifesto. Se o receptor precisar de cópia, ADR com evidência de latência/resiliência — não evento gordo.
   - *Evidência:* contract test que compara `canonical(event)` ao schema; medição de payload e de falhas de contract test antes/depois.

5. **Corrigir o replay com a política selada na trilha (ou falhar loud) antes de qualquer extensão de ES.**
   - *Gatilho:* qualquer `repo replay`, `hydrate(trace)` ou mudança de regra de arredondamento/contexto; é bug aberto apontado pela revisão canônica.
   - *Onde entra:* `10-construction-as-ast.md` §6 e §11; `12-root-owned-data-composite-examples.md` §3.5 (Hidratação, assinatura e revisão append-only); `18-global-review-and-minimal-core.md` §4.2.
   - *Gate/invariante:* `ast.versioned` (`INV-28`) + `trace.replayable` (`INV-25`); `hydrate` usa `trace.policy`, nunca `ctx.policy`, e rejeita divergência com `ast.signature`; golden cobre replay sob política alterada.
   - *Evidência:* teste determinístico que muda `ctx.policy` e exige o mesmo resultado do trace (ou erro `policy.mismatch`), rodando duas vezes seguidas sem flake.

6. **Delimitar ES ao escopo de construção e exigir ADR para qualquer event store.**
   - *Gatilho:* alguém propõe "persistir eventos como fonte da verdade" para auditoria, retroatividade ou replay temporal no nível do módulo.
   - *Onde entra:* `10-construction-as-ast.md` §7 (Quando usar e quando não usar), `01-thesis-and-principles.md` §7 (decisões C) e `07-modular-monolith-path.md` §6 (exceções registradas).
   - *Gate/invariante:* `adr.linked` (`INV-13`) obrigatório com alternativa "logging convencional" e "trilha estreita" descartadas por escrito; nenhum gate de forma impondo ES; transação única permanece a linha de base.
   - *Evidência:* ADR de uma página ligada ao diff; medição de que a trilha estreita responde as mesmas perguntas de auditoria com menos arquivos abertos.

7. **Medir o custo de descoberta do fluxo de eventos como métrica de adoção.**
   - *Gatilho:* auditoria de módulo com eventos; revisão de PR que adiciona listener.
   - *Onde entra:* `18-global-review-and-minimal-core.md` §3.9/§3.10 e `05-tooling-and-adoption.md` (métricas).
   - *Gate/invariante:* teste do agente sem memória (`01:77-89`) aplicado ao módulo: emitente, contrato, listeners e ordem devem aparecer no pacote `ctx`; `ctx.always_verifies` (`INV-08`) garante comando de prova na saída.
   - *Evidência:* contagem de arquivos abertos e tokens/decisão antes/depois da declaração `events:`; `metrics.observed` (`INV-18`) com coleta em execução real.

## 6. Veredito

**Adaptar, com rejeição explícita do pacote CQRS + ES + EDA como arquitetura padrão:** aceitar a separação intenção/leitura e eventos declarados como contrato versionado, manter replay restrito à trilha estreita por construção, e recusar modelos duplicados, event store global e consistência eventual sem evidência — porque a tese mede o custo por decisão correta, e é exatamente aí que as três patologias nomeadas por Fowler cobram mais caro.
