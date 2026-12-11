# 14 — Padrões comportamentais em prática

> **Nota de escopo:** documento de background anterior à revisão dos dois pilares. Onde usa `a11y`
> como nome de projeção, leia `semantic`; a forma canônica está em `README`, `18` e `auy/07`.
Este arquivo demonstra em profundidade os padrões ganhadores de
[13-behavioral-patterns.md](13-behavioral-patterns.md) na filosofia da proposta: **dados antes de
classes, root antes de global, manifesto antes de convenção, gate antes de disciplina**. O exemplo
continua sendo a regra de elegibilidade de [12](12-root-owned-data-composite-examples.md).

## 1. O que cada padrão vira em código

| Padrão | Artefato no módulo | Papel |
|---|---|---|
| Command | `api/commands/envelope.ts` + caso de uso por verbo | Pedido autosuficiente, serializável |
| Strategy | `api/strategies.ts` | Registro de funções puras |
| Iterator | `api/projections.ts::walk` | Percurso único da AST |
| Memento | `api/trace.ts` | Snapshot estreito e assinado |
| Mediator | registro de funções no Core | Porte registrado, sem import cruzado |
| Observer | `MODULE.md::events` | Evento nativo com ordem declarada |
| Chain | `MODULE.md::edge` | Pipeline com passo terminal |

## 2. Árvore canônica

```text
beneficios/
├── MODULE.md                         # operations, strategies, edge, events, replay
├── api/
│   ├── commands/evaluate-eligibility.schema
│   ├── commands/envelope.ts          # Command como dado
│   ├── ast/node.ts                   # Composite de [12]
│   ├── projections.ts                # Iterator + Visitor-like + Strategy
│   ├── strategies.ts                 # registro de funções
│   ├── trace.ts                      # Memento estreito
│   └── events.ts                     # contrato do evento
├── use-cases/
│   └── evaluate-eligibility.ts       # única função de entrada
├── domain/policy.ts                  # BuildContext de [12]
├── adapters/                         # gerado de ports:
├── edge/                             # gerado de edge:
├── tests/
│   ├── golden/beneficios/evaluate-eligibility.json  # snapshot canônico gerado, nunca no ctx
│   └── behavior.test.ts
└── README.md
```

Nenhuma classe `Invoker`, nenhum `State` com backreference, nenhum `subscribe()` escondido.

## 3. Command como dado

```ts
// api/commands/envelope.ts
export type Command = Readonly<{
  id: 'evaluate-eligibility';
  schema: 'command/1';
  input: Readonly<{ idade: number; renda: Rational }>;
  ast: Node;                 // a construção de [12]
  metadata: { ref: string };
}>;
```

Não há `execute()`. O comando é **a descrição completa do pedido**; a execução é uma função pura:

```ts
// use-cases/evaluate-eligibility.ts
export function evaluateEligibility(command: Command, ctx: BuildContext): Evaluation {
  validate(command, COMMAND_SCHEMA);                    // INV-23: antes de qualquer I/O
  const ast = RuleBuilder.fromAst(command.ast, ctx).seal();
  return {
    value: projections.value(ast, ctx),
    trace: projections.audit(ast, ctx),                  // Memento
  };
}
```

Fila e adiamento não precisam de objeto com receiver: serialize `canonical(command)` e reidrate no
worker. É o mesmo contrato que permite `repo replay module=beneficios trace=<id>`.

```ts
await queue.push({
  module: 'beneficios',
  command: 'evaluate-eligibility',
  payload: canonical(command),   // JSON determinístico
  requestId: ctx.ids.next(),
});
```

> Regra negativa (`INV-35`): comando sem entrada no manifesto não é despachado.

## 4. Strategy como registro de funções

```ts
// api/strategies.ts
type StrategySet = {
  rounding: (n: Rational) => Rational;
  serializer: (value: unknown) => string;
  locale: (key: string) => string;
};

export const strategies = {
  rounding:   (policy: Policy) => roundBy(policy.rounding),
  serializer: (policy: Policy) => serializeBy(policy.serializer),
  locale:     (policy: Policy) => translateBy(policy.locale),
} satisfies { [K in keyof StrategySet]: (policy: Policy) => StrategySet[K] };
```

O root escolhe; o objeto não troca de algoritmo no meio da execução:

```ts
export function selectStrategy<K extends keyof StrategySet>(
  name: K, ctx: BuildContext,
): StrategySet[K] {
  return strategies[name](ctx.policy) as StrategySet[K];
}
```

Diferenças frente ao GoF:

| GoF Strategy | Aqui |
|---|---|
| `setStrategy()` no contexto | escolha única no composition root |
| classes concretas | funções puras registradas por chave |
| cliente precisa conhecer variantes | política vem de config versionada |
| troca em runtime | troca é mudança de dados + snapshot canônico novo, gerado por contrato/ADR |

`INV-40 strategy.budget` impede dezenas de variantes sem ADR.

## 5. Iterator: um `walk` para todas as saídas

O percurso de [12](12-root-owned-data-composite-examples.md) é reutilizado sem alteração:

```ts
const value       = walk(command.ast, evaluators(ctx.policy));
const explanation = walk(command.ast, explainers());
const a11y        = walk(command.ast, speakers());
```

Nenhuma projeção sabe se o nó é folha ou grupo. Nenhuma classe iteradora é criada. Se um novo
operador aparecer, `assertAllProjections(ctx.policy)` falha até todos os visitores cobrirem — é o
`INV-31` em ação.

## 6. Memento estreito

```ts
// api/trace.ts
export type Trace = SealedAst & {
  actor: { id: string; name: string; email: string };  // snapshot, só na trilha
  requestId: string;
};

export function compact(trace: Trace): CompactTrace {
  return {
    schema: trace.schema,
    node: trace.node,
    result: trace.result,
    signedAt: trace.signedAt,
    signature: trace.signature,
  };                                                   // sem ator
}
```

`hydrate()` verifica schema e assinatura antes de qualquer reuso. O ator entra apenas na projeção
`audit` (`INV-29`); o `CompactTrace` pode alimentar um hash de contrato, telemetria e dados abertos
sem PII.

| Memento clássico | Aqui |
|---|---|
| Caretaker guarda estado opaco do originator | trilha é dado inspecionável e versionado |
| Restauração revela detalhes internos | `hydrate` valida e reconstrói a AST pública |
| Snapshot do objeto inteiro | AST + política + resultado + assinatura |

## 7. Mediator: registro de funções no Core

O módulo **registra portes**; nunca importa outro módulo:

```ts
// module.ts do módulo beneficios
export function register(registries: CoreRegistries): void {
  registries.search.registerSource({
    token: 'beneficios',
    kind: 'elegibilidade',
    locate: (q) => locateEligibility(q),
  });
  registries.exports.registerSource({
    token: 'beneficios',
    columns: ['protocolo', 'status', 'atualizado_em'],
  });
}
```

É o princípio de [04-comparison.md](04-comparison.md): o ponto de coordenação é pequeno — um Core, um
registro de funções, um índice. Nada de `Mediator` global com lógica de domínio; o registro só liga
nomes a funções.

## 8. Observer declarado

```yaml
# MODULE.md
events:
  - name: ElegibilidadeAvaliada
    schema: event/1
    payload: api/events/elegibilidade-avaliada.schema
    listeners: [auditoria.registrar, metricas.registrar]
    order: [auditoria.registrar, metricas.registrar]
```

`api/events/*.schema` declara `schema: event/1`, `listeners` e `order`; cada listener referencia um
`operation.id` existente. Evento/listener órfão ou "passive-aggressive command" falha com erro
estruturado. `event_id = trace.signature` (ou hash de `op.id + input`) torna a reemissão idempotente;
outbox/broker só com ADR.

```ts
await eventBus.emit(
  new ElegibilidadeAvaliada({ requestId: trace.requestId, result: evaluation.value }),
  { order: manifest.events[0].order },   // ordem explícita, determinística
);
```

O `eventBus` é nativo; a novidade é que a assinatura está no manifesto. `INV-37` falha se um listener
for registrado em código fora dele. Evento não carrega linhas, nomes nem e-mail — apenas ponteiros.

## 9. Chain declarado e terminal

```yaml
# MODULE.md
edge:
  in:  [module.activation, permission, rate-limit, validate]
  out: [audit.record, telemetry.emit, cache.tag]
```

```ts
type Step = {
  id: string;
  terminal?: boolean;
  run: (value: Value, ctx: BuildContext) => Promise<Value>;
};

export function assertTerminal(steps: readonly Step[]): void {
  if (steps.at(-1)?.terminal !== true) {
    throw domainError('pipeline.terminal', {
      where: 'MODULE.md::edge.in',
      message: 'O último passo deve ser terminal; nenhum pedido pode ser engolido.',
      reproduce: 'repo verify module=beneficios',
    });
  }
}

export async function runPipeline(steps: readonly Step[], input: Value, ctx: BuildContext): Promise<Value> {
  assertTerminal(steps);
  let value = input;
  for (const step of steps) value = await step.run(value, ctx);
  return value;
}
```

A ordem é um dado ordenável e testável. Não há handler que “decide passar adiante” por conta própria;
a cadeia é um pipeline explícito (`INV-36`).

## 10. Teste determinístico

```ts
test('comportamento: comando, estratégia, cadeia, evento e replay', async () => {
  const ctx = fakeContext({ now: '2026-12-11T12:00:00Z', ids: ['req-1'] });
  const command = buildCommand(ctx, { idade: 70, renda: { n: '1500', d: '1' } });

  const result = await runPipeline(edges.in, command, ctx);
  const evaluation = evaluateEligibility(result, ctx);

  expect({ schema: evaluation.trace.schema, result: evaluation.trace.result, signature: evaluation.trace.signature })
    .toMatchFile('golden/beneficios/evaluate-eligibility.json');
  expect(selectStrategy('serializer', ctx)(evaluation.value)).toBe('true');
  expect(emitted).toEqual(['auditoria.registrar', 'metricas.registrar']);

  const reopened = await hydrate(evaluation.trace);
  const expected = RuleBuilder.fromAst(command.ast, evaluation.trace.policy).seal();
  expect(canonical(reopened)).toBe(canonical(expected));

  const tampered = { ...evaluation.trace, result: { n: '0', d: '1' } };
  await expect(hydrate(tampered)).rejects.toMatchObject({ code: 'ast.signature' });

  const diverged = { ...ctx, policy: { ...ctx.policy, rounding: 'half-up' } };
  await expect(hydrate(evaluation.trace, diverged)).rejects.toMatchObject({ code: 'policy.mismatch' });

  expect(() => assertTerminal(edges.in.slice(0, -1))).toThrow('pipeline.terminal');
});
```

Relógio, ids e ordem são injetados. O teste compara **estrutura, ordem e assinatura**, não só resultado.
> O golden é um snapshot pequeno e normalizado (sem timestamps/ids/paths), versionado por schema;
> traços grandes não são despejados — viram `sha256` + seed/fixture mínima, só mudam com
> contrato/ADR e nunca entram no `ctx`.

## 11. Invariantes exercitados

| Invariante | Onde aparece |
|---|---|
| `INV-22` `root.owned` | `BuildContext` em todo exemplo |
| `INV-23` `build.validates` | `validate(command)` antes do I/O |
| `INV-25` `trace.replayable` | `hydrate` no teste |
| `INV-29` `trace.pii_boundary` | ator só em `Trace`, `CompactTrace` limpo |
| `INV-31` `projection.exhaustive` | `assertAllProjections` |
| `INV-35` `dispatch.declared` | comando no manifesto |
| `INV-36` `pipeline.terminal` | `assertTerminal` |
| `INV-37` `event.declared` | `events:` no `MODULE.md` com `schema: event/1`, `listeners`, `order` e listener ligado a `operation.id` |
| `INV-40` `strategy.budget` | registro de funções |

## 12. Pontos de ganho consolidados

| Ganho | Artefato | Custo reduzido |
|---|---|---|
| Pedido inspecionável | `Command` como dado | descoberta |
| Um caminho de execução | caso de uso como função | decisão |
| Variação sem hierarquia | registro de funções | decisão |
| Percurso único | `walk` | verificação |
| Evidência reproduzível | `Trace` assinado | verificação |
| Acoplamento visível | registro de funções no Core | descoberta |
| Ordem auditável | `events:` + `edge:` | verificação |

## 13. Frase-síntese

> O comando é dado, a estratégia é registro de funções, o percurso é único, a trilha é assinada, o
> acoplamento é registrado. Nenhum comportamento ganhador precisa de classe abstrata — precisa de
> contrato visível.

A forma ainda mais enxuta, que unifica estes sete em um único kernel, está em
[15-data-driven-dispatch.md](15-data-driven-dispatch.md).
