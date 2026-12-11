# 04 — CQRS, Event Sourcing e arquitetura orientada a eventos

## 1. Pergunta central

**Quando separar os modelos de leitura e escrita, quando persistir uma sequência de eventos
como fonte da verdade e quando reagir a eventos — e o que essas três decisões têm de comum
(e de diferente)?**

**Fonte (Fowler, 2017, "Making sense of these patterns", tradução nossa):** "The core problem
is confusing the different patterns." O autor relata um projeto em que se dizia que event
sourcing era um desastre porque "any change took twice the work to update both the read and
write models" e comenta: "in that phrase I can detect a potential confusion between
event-sourcing and CQRS".
(`downloads/fowler-event-driven.html`)

**Síntese:** este documento separa os três padrões antes de combiná-los. São decisões
independentes: CQRS separa modelos; ES muda a fonte da verdade; EDA muda o modo de
comunicação.

## 2. CQRS

### 2.1 Definição

**Fonte (Fowler, 2011, tradução nossa):** "CQRS stands for Command Query Responsibility
Segregation. It's a pattern that I first heard described by Greg Young. At its heart is the
notion that you can use a different model to update information than the model you use to
read information. For some situations, this separation can be valuable, but beware that for
most systems CQRS adds risky complexity."
(`downloads/fowler-cqrs.html`)

**Fonte (Fowler, 2011, tradução nossa):** "The change that CQRS introduces is to split that
conceptual model into separate models for update and display, which it refers to as Command
and Query respectively". A razão: "for many problems, particularly in more complicated
domains, having the same conceptual model for commands and queries leads to a more complex
model that does neither well."

### 2.2 Variações concretas

**Fonte (Fowler, 2011, tradução nossa):**

- "The in-memory models may share the same database, in which case the database acts as the
  communication between the two models."
- "they may also use separate databases, effectively making the query-side's database into a
  real-time ReportingDatabase. In this case there needs to be some communication mechanism
  between the two models or their databases."
- "The two models might not be separate object models, it could be that the same objects have
  different interfaces for their command side and their query side, rather like views in
  relational databases. But usually when I hear of CQRS, they are clearly separate models."
- Exemplo web: "a user looking at a web page that's rendered using the query model. If they
  initiate a change that change is routed to the separate command model for processing, the
  resulting change is communicated to the query model to render the updated state."

**Fonte (Fowler, 2011, tradução nossa):** "CQRS naturally fits with some other architectural
patterns": UI baseada em tarefas, programação baseada em eventos, serviços separados que se
comunicam por *Event Collaboration* e, comummente, Event Sourcing. "Having separate models
raises questions about how hard to keep those models consistent, which raises the likelihood
of using eventual consistency."

### 2.3 Quando usar — posição do autor

**Fonte (Fowler, 2011, tradução nossa):** "CQRS should only be used on specific portions of a
system (a BoundedContext in DDD lingo) and not the system as a whole." E: "CQRS is suited to
complex domains, the kind that also benefit from Domain-Driven Design."

**Fonte (Fowler, 2011, tradução nossa):** benefícios em duas direções: "(1) a few complex
domains may be easier to tackle by using CQRS. I must stress, however, that such suitability
for CQRS is very much the minority case. Usually there's enough overlap between the command
and query sides that sharing a model is easier." e "(2) handling high performance
applications. CQRS allows you to separate the load from reads and writes allowing you to scale
each independently."

**Fonte (Fowler, 2011, tradução nossa):** alerta: "so far the majority of cases I've run into
have not been so good, with CQRS seen as a significant force for getting a software system
into serious difficulties". Alternativa: "remember that you can still use a ReportingDatabase"
quando o problema é apenas desempenho de consultas.

## 3. Event Sourcing

### 3.1 Definição

**Fonte (Fowler, 2005, tradução nossa):** "Event Sourcing ensures that all changes to
application state are stored as a sequence of events. Not just can we query these events, we
can also use the event log to reconstruct past states, and as a foundation to automatically
adjust the state to cope with retroactive changes."
(`downloads/fowler-event-sourcing.html`)

**Fonte (Fowler, 2005, tradução nossa):** "the fundamental idea of Event Sourcing is that of
ensuring every change to the state of an application is captured in an event object, and that
these event objects are themselves stored in the sequence they were applied for the same
lifetime as the application state itself." O autor distingue "an application state and an
event log".

**Fonte (Fowler, 2005, tradução nossa):** "The key to Event Sourcing is that we guarantee that
all changes to the domain objects are initiated by the event objects." Sem essa garantia, um
log de auditoria ou histórico de posições não é event sourcing — são apenas logs.

### 3.2 Facilidades decorrentes

**Fonte (Fowler, 2005, tradução nossa):**

| Facilidade | Definição do autor |
|---|---|
| Complete Rebuild | "We can discard the application state completely and rebuild it by re-running the events from the event log on an empty application." |
| Temporal Query | "We can determine the application state at any point in time", inclusive múltiplas linhas do tempo, "analogous to branching in a version control system" |
| Event Replay | "If we find a past event was incorrect, we can compute the consequences by reversing it and later events and then replaying the new event and later events" |

**Fonte (Fowler, 2005, tradução nossa):** o autor usa controle de versão como exemplo e
nota: "Enterprise applications that use Event Sourcing are rarer, but I have seen a few
applications (or parts of applications) that use it." A seção sobre *Application State
Storage* descreve snapshots para evitar recomputar do início.

### 3.3 Problemas e quando usar

**Fonte (Fowler, 2017, tradução nossa):** "Replaying events becomes problematic when results
depend on interactions with outside systems. We have to figure out how to deal with changes
in the schema of events over time. Many people find the event processing adds a lot of
complexity to an application". No mesmo texto: "There's no need for event processing to be
asynchronous" e "knowledge of the event log can be limited" — nem todos os componentes
precisam acessar o log; pode haver "multiple working copies with different schema".

**Fonte (Fowler, 2005, tradução nossa):** "Packaging up every change to an application as an
event is an interface style that not everyone is comfortable with, and many find to be
awkward. As a result it's not a natural choice and to use it means that you expect to get some
form of return." Retornos citados: *Audit Log*, debugging com replay em ambiente de teste
("with the ability to stop, rewind, and replay just like you can when executing tests in a
debugger"), e ser fundamento para *Parallel Models* ou *Retroactive Events* — nesse caso,
"it isn't wise to leave this decision to later refactoring".

**Fonte (Fowler, 2005, tradução nossa):** sobre auditoria alternativa: "you could also do this
with more regular logging mechanisms, and that way not have to deal with the odd interface."

## 4. Arquitetura orientada a eventos (EDA)

**Fonte (Fowler, 2017, "What do you mean by 'Event-Driven'?", tradução nossa):** workshop com
colegas da Thoughtworks concluiu que "when people talk about 'events', they actually mean some
quite different things". O autor separa:

### 4.1 Event Notification

**Fonte (Fowler, 2017, tradução nossa):** "a system sends event messages to notify other
systems of a change in its domain. A key element of event notification is that the source
system doesn't really care much about the response." Vantagem: "implies a low level of
coupling, and is pretty simple to set up". Risco: "if there really is a logical flow that runs
over various event notifications [...] it can be hard to see such a flow as it's not explicit
in any program text. Often the only way to figure out this flow is from monitoring a live
system."

**Fonte (Fowler, 2017, tradução nossa):** armadilha nomeada: "when an event is used as a
passive-aggressive command. This happens when the source system expects the recipient to carry
out an action, and ought to use a command message to show that intention, but styles the
message as an event instead." O evento pode carregar "just some id information and a link back
to the sender".

### 4.2 Event-Carried State Transfer

**Fonte (Fowler, 2017, tradução nossa):** o padrão aparece "when you want to update clients of
a system in such a way that they don't need to contact the source system in order to do further
work", com eventos contendo os dados alterados. Desvantagem: "lots of data schlepped around
and lots of copies". Vantagens: "greater resilience", "We reduce latency, as there's no remote
call required", menos carga no sistema de origem. Custo: "more complexity on the receiver,
since it has to sort out maintaining all the state".

### 4.3 Event Sourcing e CQRS dentro do mesmo mapa

**Fonte (Fowler, 2017, tradução nossa):** "Strictly CQRS isn't really about events, since you
can use CQRS without any events present in your design. But commonly people do combine CQRS
with the earlier patterns here, hence their presence at the summit." E, sobre a confusão
diagnosticada: "we have to beware that all these patterns are good in the right place and bad
when put on the wrong terrain. But it's hard to figure out what the right terrain is when we
conflate the patterns."

### 4.4 Consistência

**Fonte (Fowler, 2011, tradução nossa):** modelos separados "raises questions about how hard
to keep those models consistent, which raises the likelihood of using eventual consistency".
**Fonte (Fowler, 2005):** "If we find a past event was incorrect [...] handling events received
in the wrong sequence — a common problem with systems that communicate with asynchronous
messaging."

## 5. Layout ou fluxo concreto

**Fonte (Fowler, 2011, tradução nossa):** fluxo do exemplo web (descrito na seção 2.2): página
renderizada pelo modelo de consulta → mudança roteada ao modelo de comando → resultado
comunicado ao modelo de consulta.

**Síntese (fluxo combinado, não atribuído a Fowler):**

```
Comando → modelo de escrita (command) → evento de domínio / log de eventos
                                      ↘ projeção (read model) → consultas
Notificação → outro contexto (event notification: só id + link)
Transferência → outro contexto mantém cópia dos dados (ECST)
```

**Síntese (layout dentro de um módulo da tese):**

```
src/<modulo>/
  api/commands/        # intenção de mudança
  api/queries/         # leitura (projeção)
  application/         # handlers de comando; publicação de eventos
  domain/              # eventos de domínio nomeados, se houver valor
  projections/         # read models; reconstruíveis a partir do log
  infra/events/        # broker / store (detalhe de tecnologia)
```

**Fonte (Fowler, 2017, tradução nossa):** para quem implementa ES, "we can have multiple
working copies with different schema, if that helps; but usually there should be a clear
separation between domain processing and deriving a working copy from the event log" e
"often useful to build snapshots of the working copy so that you don't have to process all the
events from scratch every time".

## 6. Tradeoffs

| Dimensão | Fonte / síntese | Efeito |
|---|---|---|
| CQRS: modelos separados | **Fonte** (2011): "For many problems [...] the same conceptual model [...] does neither well" | Simplifica cada lado; duplica contratos e exige sincronização |
| CQRS: escopo | **Fonte** (2011): "only on specific portions of a system", não no sistema todo | Evita complexidade global |
| CQRS: escala | **Fonte** (2011): separar carga de leitura e escrita | Útil quando há grande disparidade read/write |
| CQRS: risco | **Fonte** (2011): "majority of cases I've run into have not been so good" | Alta exigência de disciplina da equipe; alternativa: reporting database |
| ES: auditoria/replay | **Fonte** (2005): rebuild, temporal query, event replay | Poderoso para auditoria, depuração e retroatividade |
| ES: custo | **Fonte** (2005): interface "awkward"; 2017: schema de eventos e dependências externas tornam replay problemático | Decisão difícil de adotar depois ("hard to retrofit") |
| EDA: acoplamento | **Fonte** (2017): notification "low level of coupling", mas fluxo invisível | Facilita extensão; dificulta depuração |
| EDA: comunicação intencional | **Fonte** (2017): "passive-aggressive command" | Evento usado como comando esconde intenção |
| ECST: resiliência | **Fonte** (2017): receptores funcionam sem a origem; latência menor | Mais cópias e estado no receptor |
| Consistência | **Fonte** (2011): "likelihood of using eventual consistency" | Verificação ponta a ponta fica mais cara |

**Síntese (o tradeoff para agentes):** fluxos implementados como eventos não aparecem como
uma chamada textual única. Isso aumenta o custo de descoberta: o agente precisa encontrar
publicador, assinantes, contrato do evento e projeções. É o mesmo risco descrito por Fowler
("hard to see such a flow as it's not explicit in any program text"), agora multiplicado pela
necessidade de contexto explícito do agente.

## 7. Relação com a tese AI-first

**Compatível (síntese):**

- separar comandos de consultas pode reduzir ambiguidade de contrato — um comando diz
  intenção, uma query diz forma de leitura;
- eventos de domínio nomeados (Evans, ver `01-ddd.md`) podem servir de contrato entre
  módulos, desde que o significado seja estável;
- projeções reconstruíveis são uma forma forte de tornar a verificação determinística
  (princípio 6.8 da tese: verificação como especificação).

**Tensão (síntese; alinhada a `draft/ai-optimized-architecture/04-comparison.md`):**

| Padrão | Tensão com AI-first | Política da tese |
|---|---|---|
| CQRS global | Duplica modelos e contratos; aumenta decisões | Só em contexto específico, com evidência de complexidade ou escala |
| Event Sourcing | Replay exige determinismo de tempo/id/entradas externas | Só quando auditoria/retroatividade paga o custo; relógio e id já são portas no orçamento |
| Event-driven | Fluxo invisível no código; publicador e assinantes separados | Evento de domínio é integração explícita com contrato versionado e índice; comando permanece comando |
| Consistência eventual | Verificação ponta a ponta fica lenta e não determinística | Preferir transação única no monólito modular; distribuição é exceção com ADR |

**Síntese:** o princípio 6.12 da tese ("Ordem e previsibilidade: nada de `now()` ou
aleatoriedade soltos") é pré-requisito para event sourcing confiável. Fowler descreve o
problema como "results depend on interactions with outside systems"; a tese resolve uma parte
disso com relógio/id injetados e saídas em golden. O restante — sistemas externos — permanece
fora do escopo da tese, que declara explicitamente não resolver consistência distribuída.

## 8. Quando escolher

| Cenário | Escolha (síntese) | Fundamento |
|---|---|---|
| CRUD comum, leitura e escrita coincidem | Modelo único | Fonte (Fowler 2011): maioria dos sistemas cabe em CRUD; CQRS adiciona risco |
| Domínio complexo com modelos de leitura e escrita divergentes | CQRS dentro de um bounded context | Fonte (Fowler 2011): "suited to complex domains" e "specific portions" |
| Consultas caras, mas escrita simples | ReportingDatabase antes de CQRS | Fonte (Fowler 2011): alternativa explícita |
| Grande disparidade read/write ou otimizações distintas | CQRS (possivelmente stores separados) | Fonte (Fowler 2011): escala independente |
| Auditoria completa, replay, estado temporal, retroatividade | Event Sourcing | Fonte (Fowler 2005): rebuild, temporal query, replay |
| Apenas "log de auditoria" | Logging convencional pode bastar | Fonte (Fowler 2005): "more regular logging mechanisms" |
| Notificar outros sistemas sem esperar resposta | Event Notification | Fonte (Fowler 2017) — mas nomear o fluxo para não perdê-lo |
| Receptor deve trabalhar sem a origem | Event-Carried State Transfer | Fonte (Fowler 2017): resiliência e latência |
| Agentes trabalhando em paralelo | Evitar EDA difuso; contratos e índice primeiro | Síntese: descoberta de fluxo é custo de contexto |

## 9. Tabela de fontes

| Fonte | URL | Autor | Ano | Licença / nota | Acesso |
|---|---|---|---|---|---|
| *CQRS* — `downloads/fowler-cqrs.html` | https://martinfowler.com/bliki/CQRS.html | Martin Fowler | 2011-07-14 | Site pessoal; licença não declarada no espelho consultado; citação curta e atribuída | 2026-12-11 |
| *Event Sourcing* — `downloads/fowler-event-sourcing.html` | https://martinfowler.com/eaaDev/EventSourcing.html | Martin Fowler | 2005-12-12 | Site pessoal; texto classificado pelo autor como "very much in draft form"; licença não declarada no espelho | 2026-12-11 |
| *What do you mean by "Event-Driven"?* — `downloads/fowler-event-driven.html` | https://www.martinfowler.com/articles/201701-event-driven.html | Martin Fowler | 2017-02-07 (atualizado 2017-02-08) | Site pessoal; licença não declarada no espelho | 2026-12-11 |

### Verificação rápida das afirmações

| Afirmação | Localizador no espelho |
|---|---|
| Definição de CQRS e alerta de complexidade | `fowler-cqrs.html`, parágrafos iniciais |
| Variações (DB compartilhado, DB separado, mesmos objetos) | ib., parágrafos "The in-memory models…" |
| "only on specific portions of a system" e benefícios | ib., seção "When to use it" |
| Definição de event sourcing e as três facilidades | `fowler-event-sourcing.html`, seções iniciais e "How it Works" |
| "When to Use It" e alternativa de logging | ib., seção "When to Use It" |
| Quatro padrões de eventos e confusão entre eles | `fowler-event-driven.html`, seções "Event Notification", "Event-Carried State Transfer", "Event-Sourcing", "CQRS", "Making sense of these patterns" |
| "passive-aggressive command" | ib., seção "Event Notification" |
