# 12 — Root-owned Data Composite: exemplos profundos

> **Nota de escopo:** documento de background anterior à revisão dos dois pilares. Onde usa `a11y`
> como nome de projeção, leia `semantic`; a forma canônica está em `README`, `18` e `auy/07`.
Este arquivo materializa a decisão de [11-structural-patterns.md](11-structural-patterns.md): a AST de
[10-construction-as-ast.md](10-construction-as-ast.md) como **Composite de dados imutável**, com
projeções em registro, bordas declaradas e replay verificável. O exemplo usa uma regra de
elegibilidade — não financeira — para deixar clara a generalização.

## 1. O que este exemplo prova

| Propriedade | Como aparece | Invariante |
|---|---|---|
| Árvore imutável | `tagged union` + `Object.freeze` após `seal()` | `INV-30` |
| Uma construção, N saídas | registro `projections`, um único `walk` | `INV-27`/`INV-31` |
| Erro antes do I/O | `validate()` dentro de `seal()` | `INV-23` |
| Instância possuída pelo root | `BuildContext` injetado, sem global | `INV-22` |
| Trilha reidratável | `hydrate()` verifica schema + assinatura | `INV-25`/`INV-28` |
| PII só na trilha | ator entra em `toAuditTrace()`, nunca no nó | `INV-29` |

## 2. Árvore canônica do módulo

```text
beneficios/
├── MODULE.md                       # contrato + edge: + operations:
├── api/
│   ├── ast/node.ts                 # tagged union + OPERATION_TYPES
│   ├── ast/elegibilidade.schema    # schema versionado (domain-ast/1)
│   ├── projections.ts              # registro de projeções + walker
│   ├── contracts.ts                # interface pública do módulo
│   └── events.ts                   # ElegibilidadeAvaliada; event_id = trace.signature
├── use-cases/
│   └── evaluate-eligibility.ts     # RuleBuilder + caso de uso
├── domain/
│   └── policy.ts                   # Policy + BuildContext
├── adapters/
│   ├── clock.ts                    # gerado de ports: (real/fake)
│   └── signer.ts                   # gerado de ports: (real/fake)
├── edge/
│   └── guards.ts                   # gerado de edge: — nunca escrito à mão
├── tests/
│   ├── golden/beneficios/evaluate-eligibility.json  # snapshot canônico gerado, nunca no ctx
│   └── evaluate-eligibility.test.ts
└── README.md
```

Nada de `src/controllers/`, `src/models/` ou árvore global: a estrutura é local ao módulo, como em
[02-module-contract.md](02-module-contract.md).

## 3. Exemplo TypeScript

### 3.1 O nó é dado, não classe

```ts
// api/ast/node.ts
export type Rational = { n: string; d: string };
export type Value = Rational | boolean | string;
export type Meta = { ref?: string; label?: string };

export type Node =
  | { kind: 'literal'; value: Value; metadata?: Meta }
  | { kind: 'ref'; name: string; metadata?: Meta }
  | {
      kind: 'operation';
      type: 'and' | 'gte' | 'lte' | 'mul' | 'add';
      operands: Node[];
      metadata?: Meta;
    };

export const OPERATION_TYPES = ['and', 'gte', 'lte', 'mul', 'add'] as const;

export type SealedAst = Readonly<{
  schema: 'domain-ast/1';
  node: Node;
  policy: Policy;
  result: Value;
  signedAt: string;
  signature: string;
}>;
```

Não há `class Component`, `add()` ou `remove()`. O Composite é uma união discriminada: folha e grupo
são valores do mesmo tipo.

### 3.2 Política e contexto possuídos pelo root

```ts
// domain/policy.ts
export type Policy = Readonly<{
  context: string;
  rounding: 'NBR5891' | 'HALF_EVEN';
  timezone: string;
  schema: 'domain-ast/1';
}>;

export type BuildContext = Readonly<{
  policy: Policy;
  clock: { now(): string };
  ids: { next(): string };
  signer: {
    sign(canonical: string): string;
    verify(canonical: string, signature: string): boolean;
  };
  actorSnapshot(): { id: string; name: string; email: string };
}>;
```

`BuildContext` é o “lacre” do exemplo original: uma política e dependências **injetadas**, nunca uma
variável global.

### 3.3 Builder que produz a árvore

```ts
// use-cases/evaluate-eligibility.ts
export class RuleBuilder {
  private constructor(private readonly ctx: BuildContext, private readonly node: Node) {}

  static from(ctx: BuildContext, name: string): RuleBuilder {
    return new RuleBuilder(ctx, { kind: 'ref', name });
  }

  static fromAst(ast: SealedAst, ctx: BuildContext): RuleBuilder {
    return new RuleBuilder(ctx, clone(ast.node)); // clone estrutural; sem mutação
  }

  gte(value: Rational, metadata?: Meta): RuleBuilder {
    return new RuleBuilder(this.ctx, {
      kind: 'operation', type: 'gte', operands: [this.node, { kind: 'literal', value }], metadata,
    });
  }

  lte(value: Rational, metadata?: Meta): RuleBuilder {
    return new RuleBuilder(this.ctx, {
      kind: 'operation', type: 'lte', operands: [this.node, { kind: 'literal', value }], metadata,
    });
  }

  and(other: RuleBuilder): RuleBuilder {
    return new RuleBuilder(this.ctx, {
      kind: 'operation', type: 'and', operands: [this.node, other.node],
    });
  }

  setMetadata(metadata: Meta): RuleBuilder {
    return new RuleBuilder(this.ctx, { ...this.node, metadata: { ...this.node.metadata, ...metadata } });
  }

  seal(): SealedAst {
    validate(this.node, this.ctx.policy);                  // ANTES de qualquer I/O
    const result = evaluate(this.node, evaluators(this.ctx.policy));
    const signedAt = this.ctx.clock.now();
    const signature = this.ctx.signer.sign(canonical({ node: this.node, policy: this.ctx.policy, result, signedAt }));
    return Object.freeze({
      schema: this.ctx.policy.schema,
      node: deepFreeze(this.node),
      policy: Object.freeze(this.ctx.policy),
      result,
      signedAt,
      signature,
    });
  }
}
```

Uso no composition root:

```ts
const ast = RuleBuilder.from(ctx, 'idade')
  .gte({ n: '65', d: '1' }, { ref: 'Lei X, art. 2' })
  .and(
    RuleBuilder.from(ctx, 'renda')
      .lte({ n: '1800', d: '1' }, { ref: 'Decreto Y, art. 5' }),
  )
  .seal();
```

### 3.4 Um walker, N projeções

```ts
// api/projections.ts
type Visitors<T> = {
  literal: (n: Extract<Node, { kind: 'literal' }>) => T;
  ref: (n: Extract<Node, { kind: 'ref' }>) => T;
  operation: {
    [K in (typeof OPERATION_TYPES)[number]]: (n: Node & { kind: 'operation'; type: K }) => T;
  };
};

function walk<T>(node: Node, visitors: Visitors<T>): T {
  switch (node.kind) {
    case 'literal': return visitors.literal(node);
    case 'ref': return visitors.ref(node);
    case 'operation': return visitors.operation[node.type](node as never);
  }
}

function assertExhaustive(keys: readonly string[], covered: readonly string[]): void {
  const missing = keys.filter((key) => !covered.includes(key));
  if (missing.length > 0) {
    throw domainError('ast.exhaustive', { where: 'api/projections.ts', missing });
  }
}

const evaluators = (policy: Policy): Visitors<Value> => ({ /* ... */ });
const explainers = (): Visitors<string> => ({ /* ... */ });
const speakers   = (): Visitors<string> => ({ /* ... */ });

export function assertAllProjections(policy: Policy): void {
  assertExhaustive(OPERATION_TYPES, Object.keys(evaluators(policy).operation));
}

export const projections = {
  value:        (ast: SealedAst) => walk(ast.node, evaluators(ast.policy)),
  explanation:  (ast: SealedAst) => walk(ast.node, explainers()),
  a11y:         (ast: SealedAst) => walk(ast.node, speakers()),
  'public-json': (ast: SealedAst) => ({ schema: ast.schema, result: ast.result }),
  golden:       (ast: SealedAst) => ({ schema: ast.schema, result: ast.result, signature: ast.signature }),
  audit:        (ast: SealedAst, ctx: BuildContext) => ({
    ...ast,
    actor: ctx.actorSnapshot(),   // PII SOMENTE na trilha
    requestId: ctx.ids.next(),
  }),
} satisfies Record<string, (ast: SealedAst, ctx?: BuildContext) => unknown>;
```

Saídas:

```ts
projections.value(ast, ctx)        // true
projections.explanation(ast, ctx)  // '(idade ≥ 65) ∧ (renda ≤ 1800)'
projections.a11y(ast, ctx)         // 'idade maior ou igual a sessenta e cinco e renda menor ou igual a mil e oitocentos'
projections['public-json'](ast)    // { schema: 'domain-ast/1', result: true }
```

No root, `assertAllProjections(ctx.policy)` roda antes do primeiro `seal()`. Nenhuma projeção
reimplementa a regra: todas leem o mesmo nó.

### 3.5 Hidratação, assinatura e revisão append-only

```ts
type AuditTrace = SealedAst & {
  actor: { id: string; name: string; email: string };
  requestId: string;
};

// verifySealed reusa o signer injetado no root; a chamada pública é hydrate(trace).
export async function hydrate(trace: AuditTrace): Promise<SealedAst> {
  if (trace.schema !== trace.policy.schema) {
    throw domainError('ast.version', { where: 'api/projections.ts::hydrate', expected: trace.policy.schema });
  }
  if (!verifySealed(trace)) {
    throw domainError('ast.signature', { where: 'api/projections.ts::hydrate' });
  }
  return Object.freeze({
    schema: trace.schema,
    node: deepFreeze(trace.node),
    policy: Object.freeze(trace.policy),            // política selada, nunca ctx.policy
    result: trace.result,
    signedAt: trace.signedAt,
    signature: trace.signature,
  });
}

// No root de replay, ctx.policy divergente falha loud antes da hidratação.
export const checkPolicy = (trace: AuditTrace, ctx: BuildContext): void => {
  if (canonical(ctx.policy) !== canonical(trace.policy)) {
    throw domainError('policy.mismatch', {
      where: 'repo replay::hydrate',
      reproduce: 'repo replay module=beneficios trace=<id>',
    });
  }
};

const trace = projections.audit(ast, ctx);
checkPolicy(trace, ctx);                            // ctx.policy divergente -> policy.mismatch
const reopened = await hydrate(trace);              // lê trace.policy; resultado inalterado

const reviewed = RuleBuilder.fromAst(reopened, ctx)
  .setMetadata('review', { status: 'aprovado' })  // sem PII no nó
  .seal();                                        // nova assinatura; trace antigo intacto
```

A emissão de `ElegibilidadeAvaliada` usa `event_id = trace.signature` (ou hash de `op.id + input`)
como chave de idempotência: reemissão não gera segundo efeito. Outbox/broker entra só com ADR,
nunca por padrão.

O ator entra como snapshot apenas na projeção `audit`. `hydrate(trace)` reconstrói a AST com
`trace.policy`; `ctx.policy` alterado não recomputa o resultado — falha `policy.mismatch` no check do
root. A revisão acrescenta metadado e gera nova assinatura; a trilha anterior permanece como evidência.

### 3.6 Erro acionável

```json
{
  "code": "ast.exhaustive",
  "where": "api/projections.ts::operation",
  "message": "Operador(es) sem projetor: pow. Adicione em value, explanation, a11y e audit.",
  "reproduce": "repo verify module=beneficios"
}
```

Formato de [03-examples.md](03-examples.md) e `INV-15`: o erro diz onde corrigir e como reproduzir,
sem exigir leitura de implementação alheia.

## 4. Exemplo Python

```python
from dataclasses import dataclass
from typing import Callable, Literal, Mapping

@dataclass(frozen=True)
class LiteralNode:
    value: tuple[int, int] | bool | str

@dataclass(frozen=True)
class RefNode:
    name: str

@dataclass(frozen=True)
class OperationNode:
    type: Literal["and", "gte", "lte", "mul", "add"]
    operands: tuple["Node", ...]

Node = LiteralNode | RefNode | OperationNode

@dataclass(frozen=True)
class SealedAst:
    schema: Literal["domain-ast/1"]
    node: Node
    policy: Policy                 # injetada no composition root
    result: object
    signed_at: str
    signature: str

def walk(node: Node, visitors: Mapping[str, object]) -> object:
    if isinstance(node, LiteralNode):
        return visitors["literal"](node)
    if isinstance(node, RefNode):
        return visitors["ref"](node)
    return visitors["operation"][node.type](node)  # type: ignore[index]

PROJECTIONS: dict[str, Callable[[SealedAst], object]] = {
    "value": lambda ast: walk(ast.node, evaluators(ast.policy)),
    "explanation": lambda ast: walk(ast.node, explainers()),
    "a11y": lambda ast: walk(ast.node, speakers()),
    "golden": lambda ast: {"schema": ast.schema, "result": ast.result, "signature": ast.signature},
}

assert set(PROJECTIONS) >= {"value", "explanation", "a11y", "golden"}
```

`dataclass(frozen=True)` dá o mesmo efeito de `Object.freeze`: a árvore não muda depois de selada.
Novos nós são criados por construção, nunca por mutação.

## 5. Comparativo TypeScript × Python

| Aspecto | TypeScript | Python | Contrato comum |
|---|---|---|---|
| União discriminada | `kind: 'literal' \| ...` | `LiteralNode \| RefNode \| ...` | Mesmo JSON da AST |
| Congelamento | `Object.freeze` | `@dataclass(frozen=True)` | Imutabilidade após `seal()` |
| Registro de projeções | `satisfies Record<...>` | `dict[str, Callable]` | Chaves fechadas + gate de exaustividade |
| Walker | `switch (node.kind)` | `isinstance` + `operation[type]` | Um único percurso |
| Assinatura | `signer.sign(canonical(...))` | `signer.sign(canonical(...))` | Canonical idêntico entre linguagens |
| Erro | `domainError(code, {where, reproduce})` | mesma forma | `INV-15` |

A portabilidade não é acidente: o contrato é o **schema da AST**, não a linguagem que a produziu.

## 6. Teste determinístico (snapshot canônico de contrato)

```ts
test('golden: AST, projeções e replay determinísticos', async () => {
  const ctx = fakeContext({
    now: '2026-12-11T12:00:00Z',
    ids: ['trace-1'],
    actor: { id: '1', name: 'One', email: 'one@example.test' },
  });

  const ast = RuleBuilder.from(ctx, 'idade')
    .gte({ n: '65', d: '1' }, { ref: 'Lei X, art. 2' })
    .and(RuleBuilder.from(ctx, 'renda').lte({ n: '1800', d: '1' }))
    .seal();

  expect({ schema: ast.schema, result: ast.result, signature: ast.signature })
    .toMatchFile('golden/beneficios/evaluate-eligibility.json');
  expect(projections.value(ast, ctx)).toBe(true);
  expect(projections.explanation(ast, ctx)).toBe('(idade ≥ 65) ∧ (renda ≤ 1800)');
  expect(projections.a11y(ast, ctx)).toContain('sessenta e cinco');
  expect(ast.signature).toMatch(/^[0-9a-f]{64}$/);

  const trace = projections.audit(ast, ctx);
  checkPolicy(trace, ctx);
  const reopened = await hydrate(trace);            // política vem de trace.policy
  expect(canonical(reopened)).toBe(canonical(ast));

  // ctx.policy alterado: replay não recomputa; divergência falha loud
  const diverged = { ...ctx, policy: { ...ctx.policy, rounding: 'HALF_EVEN' as const } };
  expect(canonical(await hydrate(trace))).toBe(canonical(ast));
  expect(() => checkPolicy(trace, diverged)).toThrow(
    expect.objectContaining({ code: 'policy.mismatch' }),
  );

  const tampered = { ...trace, result: { n: '0', d: '1' } };
  await expect(hydrate(tampered)).rejects.toMatchObject({ code: 'ast.signature' });
});
```

Relógio e ids são injetados (`INV-14`); a assinatura é estável; a adulteração da trilha é detectada.
> O golden é um snapshot pequeno, normalizado e gerado (sem timestamps/ids/paths), versionado por
> schema; ASTs grandes não são despejadas — viram `sha256` + seed/fixture mínima, e só mudam com
> mudança intencional de contrato/ADR. Golden nunca entra no `ctx`.
O snapshot cobre `ctx.policy` divergente: `hydrate(trace)` devolve a mesma AST selada e o check do root
falha `policy.mismatch`. O teste compara estrutura, não só resultado.

## 7. Por que registro de funções, não Visitor OO

Visitor clássico exige uma hierarquia de classes visitantes e acopla cada nó a `accept()`. Aqui:

- o nó é **dado puro**, sem método `accept()`;
- o walker é **um** (`walk`), não N implementações espalhadas;
- adicionar projeção é acrescentar uma entrada no registro;
- adicionar operador é acrescentar no `union` **e** cobrir em todos os visitores — e o gate avisa.

É o Bridge de [11](11-structural-patterns.md) sem hierarquia: abstração (nó) e implementação
(projetor) evoluem separadamente, ligadas por uma chave de registro.

## 8. Diffs típicos

| Mudança | Diff | Gate |
|---|---|---|
| Nova projeção `csv` | 1 linha no registro | `projection.exhaustive` confirma cobertura |
| Novo operador `pow` | 1 linha no union + entradas nos visitores | `ast.exhaustive` falha até cobrir todos |
| Trocar storage local por S3 | `.env` | Bridge de dados; nenhum código de módulo |
| Mudar regra de arredondamento | 1 valor em `Policy` | snapshot e assinatura mudam; replay antigo é preservado |
| Novo guard de acesso | 1 item em `edge.guards` | `edge.declared` garante aplicação no entrypoint |

Nenhuma mudança exige abrir `adapters/` ou editar outro módulo.

## 9. Gates e invariantes

| Invariante | Sinal no exemplo | Verificação |
|---|---|---|
| `INV-22` `root.owned` | `BuildContext` injetado; nenhum `globalThis` | AST gate no root |
| `INV-23` `build.validates` | `validate()` dentro de `seal()` | contract test |
| `INV-25` `trace.replayable` | `hydrate(trace)` com `trace.policy`; `event_id = trace.signature` | replay em sandbox; snapshot pequeno de dupla emissão |
| `INV-28` `ast.versioned` | `schema: 'domain-ast/1'` | schema check |
| `INV-29` `trace.pii_boundary` | ator só em `projections.audit` | varredura de saída |
| `INV-30` `composite.immutable` | `Object.freeze` / `frozen=True` | freeze check |
| `INV-31` `projection.exhaustive` | `assertExhaustive(OPERATION_TYPES, ...)` | cobertura do registro |
| `INV-32` `adapter.generated` | `ports:` no `MODULE.md` | diff do gerador |
| `INV-33` `edge.declared` | `edge.guards` no `MODULE.md` | AST gate no root |

## 10. Pontos de ganho consolidados

| Ganho | Onde aparece | Invariante | Custo reduzido |
|---|---|---|---|
| Forma única | `Node` como tagged union | `INV-30` | Descoberta |
| Uma árvore, N saídas | registro `projections` | `INV-27`/`INV-31` | Decisão |
| Sem hierarquia | nenhum `Component`/`Visitor` abstrato | `INV-24` | Decisão |
| Sem global | `BuildContext` no root | `INV-22` | Paralelismo |
| Erro antes do I/O | `validate()` em `seal()` | `INV-23` | Verificação |
| Evidência reproduzível | `hydrate` + assinatura | `INV-25` | Verificação |
| PII confinado | ator na projeção `audit` | `INV-29` | Segurança |
| Borda previsível | `ports:`/`edge:` gerados | `INV-32`/`INV-33` | Descoberta |
| Pacote mínimo | `ctx` com schema + projeções + comando de verificação; golden fora do `ctx` | `INV-08`/`INV-09` | Descoberta |

## 11. Frase-síntese

> O Builder constrói a árvore; o Composite a mantém inteira; o registro a traduz; a assinatura a
> defende; o replay a reabre. Uma construção que precisa ser explicada não vira código espalhado —
> vira um dado que qualquer projetor pode ler.

A camada comportamental — como esse dado é pedido, variado, percorrido, selado e despachado — está em
[13-behavioral-patterns.md](13-behavioral-patterns.md),
[14-behavioral-patterns-in-practice.md](14-behavioral-patterns-in-practice.md) e
[15-data-driven-dispatch.md](15-data-driven-dispatch.md).

