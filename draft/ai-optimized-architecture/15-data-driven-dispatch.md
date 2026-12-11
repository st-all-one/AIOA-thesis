# 15 — Despacho por Dado: a alternativa unificada

Este arquivo é dedicado a uma única proposta: **substituir a multiplicidade de padrões comportamentais
por um kernel mínimo de despacho, cuja variação toda vive em tabelas declaradas**. É a evolução natural
de [08](08-creational-patterns.md) (root-owned Builder), [11](11-structural-patterns.md) (Composite de
dados), [12](12-root-owned-data-composite-examples.md) (AST) e
[14](14-behavioral-patterns-in-practice.md) (padrões ganhadores).

## 1. Tese

> Toda variação de comportamento deve ser uma entrada de tabela no manifesto, ligada pelo root a
> primitivas nativas. O runtime não decide: ele **despacha dados**.

Não é um framework novo. É uma convenção sobre `container`, `Pipeline`, event dispatcher e `Gate` —
todos nativos. O que se adiciona é a **forma canônica** e os gates que a defendem.

## 2. Forma canônica

```yaml
# MODULE.md (trecho)
operations:
  - id: evaluate-eligibility
    input: api/commands/evaluate-eligibility.schema
    ast: api/ast/elegibilidade.schema
    output: api/events/elegibilidade-avaliada.schema
strategies:
  rounding:   policy.rounding
  serializer: config.serializer
  locale:     policy.locale
edge:
  in:  [module.activation, permission, rate-limit, validate]
  out: [audit.record, telemetry.emit, cache.tag]
events:
  - name: ElegibilidadeAvaliada
    schema: event/1
    listeners: [auditoria.registrar, metricas.registrar]
    order: [auditoria.registrar, metricas.registrar]
replay: repo replay module=beneficios trace=<id>
```

`api/events/*.schema` usa `schema: event/1` com `listeners` e `order` declarados; todo listener deve
referenciar um `operation.id` existente. Evento ou listener órfão, emissor sem declaração e
"passive-aggressive command" falham com erro estruturado (`{code,message,reproduce,hint?,retryable?}`),
nunca com fallback silencioso.

Quatro tabelas, um replay:

| Tabela | Pergunta que responde | Padrões que substitui |
|---|---|---|
| `operations` | o que posso pedir? | Command, Interpreter |
| `strategies` | como variar o algoritmo? | Strategy |
| `edge` | por onde o pedido passa? | Chain, Decorator, Proxy, Observer de saída |
| `events` | quem fica sabendo? | Observer, Mediator |

## 3. Runtime em cinco passos

```mermaid
flowchart LR
  A["1. resolve operation"] --> B["2. aplica edge.in"]
  B --> C["3. executa handler puro"]
  C --> D["4. sela trace"]
  D --> E["5. aplica edge.out + events"]
```

1. **Resolve** — `registro de funções.get(op.id)`; ausência é erro, não fallback.
2. **Aplica `edge.in`** — ordem do manifesto, último passo terminal.
3. **Executa** — função pura com `BuildContext` injetado.
4. **Sela** — AST + resultado + política + assinatura (`Memento` estreito).
5. **Emite** — `edge.out` e `events` na ordem declarada; `event_id = trace.signature` (ou hash de
   `op.id + input`), reemissão é idempotente e outbox/broker só entra com ADR ligado ao diff.

## 4. Implementação mínima

```ts
// root/dispatch.ts — único ponto de composição
export async function dispatch(
  opId: OperationId, input: unknown, ctx: BuildContext,
): Promise<{ result: Value; trace: Trace }> {
  const spec = manifest.operations.find((op) => op.id === opId);
  if (!spec) throw domainError('dispatch.declared', { where: 'MODULE.md::operations', opId });

  const handler = registroDeFuncoes.get(spec.id);              // Command + Strategy
  const prepared = await runPipeline(manifest.edge.in, input, ctx); // Chain
  const evaluated = handler(prepared, ctx);
  const trace = seal(evaluated.ast, ctx);                      // Memento
  await runPipeline(manifest.edge.out, trace, ctx);
  await emit(manifest.events, evaluated, trace);               // Observer declarado
  return { result: evaluated.value, trace };
}
```

Versão Python equivalente, com o mesmo contrato de dados:

```python
async def dispatch(op_id: str, payload: dict, ctx: BuildContext) -> Result:
    spec = manifest.operations.get(op_id)
    if spec is None:
        raise DomainError("dispatch.declared", where="MODULE.md::operations", op_id=op_id)

    prepared = await run_pipeline(manifest.edge["in"], payload, ctx)
    evaluated = registroDeFuncoes[spec.id](prepared, ctx)
    trace = seal(evaluated.ast, ctx)
    await run_pipeline(manifest.edge["out"], trace, ctx)
    await emit(manifest.events, evaluated, trace)
    return Result(evaluated.value, trace)
```

O `walk` de [12](12-root-owned-data-composite-examples.md) continua sendo o único percurso da AST.

## 5. Comparativo com o GoF clássico

| Dimensão | GoF clássico | Kernel de despacho | Impacto |
|---|---|---|---|
| Comando | `execute()` em classe, receiver acoplado | dado serializável + função pura | replay e fila sem hierarquia |
| Strategy | interface + classes concretas + setter | registro de funções no root | troca é mudança de config |
| Chain | handler decide processar ou passar | pipeline ordenado e terminal | ordem visível, fail-loud |
| Observer | `subscribe()` dentro do sujeito | `events:` no manifesto | listeners descoberíveis |
| Mediator | objeto com lógica de coordenação | registro de funções com portes | sem deus central |
| Memento | snapshot opaco do originator | trilha inspecionável e assinada | verificação sem abrir objeto |
| State | classes com backreference | dado + transições como comandos | mudança aparece no `diff` |
| Template Method | herança com etapas abstratas | pipeline composto no root | sem hierarquia oculta |
| Visitor | dupla despacho com `accept()` | registro por `kind` + gate | exaustividade barata |

## 6. Comparativo com os documentos anteriores

| Documento | Forma anterior | Como o kernel a absorve |
|---|---|---|
| [08](08-creational-patterns.md) | Root-owned Builder | `operations` registra o builder; root o possui |
| [10](10-construction-as-ast.md) | AST + `seal()` + projeções | `seal` é o passo 4 do `dispatch` |
| [11](11-structural-patterns.md) | Composite de dados | `walk` é o percurso do handler |
| [12](12-root-owned-data-composite-examples.md) | projeções + replay | `replay:` é o espelho do `dispatch` |
| [14](14-behavioral-patterns-in-practice.md) | sete padrões separados | todos viram entradas de tabela |

Nada é descartado: o kernel é a **forma unificada**, não uma reescrita.

## 7. Prós

| Pró | Evidência | Custo evitado |
|---|---|---|
| Um lugar para olhar | `MODULE.md` responde o que, como, por onde e para quem | descoberta |
| Um caminho para mudar | acrescentar uma entrada na tabela | decisão |
| Ordem determinística | `edge.in`, `edge.out` e `events.order` são listas | verificação |
| Fail-loud natural | operação ausente e cadeia sem terminal são erros | depuração |
| Replay gratuito | o mesmo `trace` alimenta `repo replay` | evidência |
| Sem hierarquia | nenhum `accept()`, `setStrategy()`, `subscribe()` ou classe de estado | manutenção |
| Paralelismo por módulo | contrato estável, tabela local, Core pequeno | coordenação |

## 8. Contras

| Contra | Onde dói | Mitigação |
|---|---|---|
| Manifesto pode virar config-deus | módulo com dezenas de operações e listeners | `strategy.budget` + ADR para exceder; quatro tabelas canônicas (`operations`, `strategies`, `edge`, `events`) |
| Tabelas desatualizadas | código muda, YAML não | gerador + `index.fresh` + gate de diff |
| Indireção extra | duas linhas para achar a função real | `ctx` mostra `op.id → handler` em uma entrada |
| Exaustividade depende de gate | sem gate, handler ausente some silenciosamente | `INV-35` e `INV-31` |
| Não paga em CRUD simples | uma tela de listagem com uma operação | use caso de uso direto; kernel é opt-in |
| Risco de “decode do pedido” virar parsing perigoso | payload livre vindo de fora | schema antes de I/O + `INV-23` |
| Estado ainda precisa ser modelado | dado não resolve invariante de negócio | domínio rico quando a invariante pedir (ADR local) |

## 9. Quando usar

| Cenário | Usar kernel? | Motivo |
|---|---|---|
| Módulo com várias operações e variações | Sim | tabela substitui várias classes |
| Regra explicável com auditoria | Sim | `trace` e replay já caem no caminho |
| Integração entre vários módulos | Sim | registro de funções e eventos declarados |
| Pipeline de guardas/cache/auditoria | Sim | ordem explícita e terminal |
| CRUD simples e estável | Não | uma função direta é mais barata |
| Domínio com invariante complexa | Kernel + domínio rico | dado não substitui modelagem |
| Serviço externo instável | Kernel + porta com ADR | variação real precisa de evidência |

## 10. Invariantes

| ID | Invariante | Sinal observável | Gate |
|---|---|---|---|
| `INV-35` | `dispatch.declared` | operação fora de `operations:` | registro de funções + AST gate |
| `INV-36` | `pipeline.terminal` | cadeia sem terminal ou que engole pedido | checagem da cadeia |
| `INV-37` | `event.declared` | `event/1` sem `listeners`/`order`, listener fora de `events:` ou que não referencia `operation.id` declarado; evento órfão ou "passive-aggressive command" | `repo verify` + erro estruturado com `{code,message,reproduce,hint?,retryable?}` |
| `INV-38` | `state.as_data` | classe de estado com backreference | AST gate |
| `INV-39` | `no.template.inheritance` | herança de esqueleto em `use-cases/` | gate de arquitetura |
| `INV-40` | `strategy.budget` | strategies acima do limite sem ADR | contagem + `adr.linked` |

## 11. Adoção incremental

1. **Um módulo piloto** — escolher o módulo com mais variações; escrever as quatro tabelas.
2. **Gerar** — `repo gen` produz handlers, adapters e entrada no índice a partir do manifesto.
3. **Medir** — comparar tokens/decisão antes e depois no `ctx`; o gate tem de mudar o resultado.
4. **Estender** — só quando houver evidência; cada nova tabela acima do orçamento exige ADR.

A regra de [06](06-reflection-invariants.md) vale aqui: se remover o gate não mudar o comportamento do
agente, o gate é cerimônia.

## 12. Frase-síntese

> O kernel não adiciona um padrão: ele remove a necessidade de escolher entre dez. Operação, variação,
> ordem e notificação viram tabela; o root liga a tabela ao que o framework já faz; o replay prova que
> o pedido foi o mesmo.

Voltar aos padrões ganhadores em [14-behavioral-patterns-in-practice.md](14-behavioral-patterns-in-practice.md)
e à decisão em [13-behavioral-patterns.md](13-behavioral-patterns.md).

A filosofia de informação que fundamenta este kernel — as doze ideias incorporadas, o mapa
quente/morno/frio e a política de geração derivada — está em
[16-data-driven-philosophy.md](16-data-driven-philosophy.md).

A forma como a CLI e a memória se comportam como protocolo de máquina — e os nomes para as
decisões que a tornam agradável de usar — está em
[17-ai-first-cli-and-memory.md](17-ai-first-cli-and-memory.md).


