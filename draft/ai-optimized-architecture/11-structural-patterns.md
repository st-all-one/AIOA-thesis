# 11 — Padrões estruturais: Composite como encaixe natural

> **Nota de escopo:** documento de background anterior à revisão dos dois pilares. Onde usa `a11y`
> como nome de projeção, leia `semantic`; a forma canônica está em `README`, `18` e `auy/07`.
Este documento registra a análise dos sete padrões estruturais (Adapter, Bridge, Composite,
Decorator, Facade, Flyweight, Proxy) frente à proposta construída em [01](01-thesis-and-principles.md) até [10](10-construction-as-ast.md).
A conclusão é uma decisão de forma, não uma lista de permissões: **Composite é o padrão estrutural
que melhor realiza a proposta**.

## 1. Veredito

> Adote o **Composite de dados imutável** como forma estrutural canônica. Use **Adapter** como
> condição de borda e **Proxy declarativo** como mecanismo operacional. Bridge, Decorator, Facade e
> Flyweight viram mecanismos derivados — registrados, gerados ou declarados —, não hierarquias
> escritas à mão.

A ressalva é essencial: não é o Composite OO com `add()`/`remove()` e classe `Component` abstrata.
É a **tagged union** de [10](10-construction-as-ast.md): `literal`, `ref`, `operation`, `group`,
imutável depois de `seal()`. Muitos nós são tratados como um nó só por quem os percorre.

## 2. Matriz de aderência

| Padrão | Aderência | Onde já aparece | Por que não é o principal |
|---|---:|---|---|
| **Composite** | **9/10** | AST da construção; pacote `ctx`; manifesto + índice; árvore de navegação | É a própria forma da construção, não um detalhe |
| **Adapter** | 8/10 | `adapters/` + portas; clock/id/storage/mail/HTTP | É higiene de fronteira; sem orçamento vira explosão de portas |
| **Proxy** | 7/10 | `module.activation`, permissão, rate limit, cache/ETag, auditoria | É transversal; não define a forma do domínio |
| **Bridge** | 6/10 | `api/` × `adapters/`; RustFS × AWS S3 por `.env` | Só é Bridge quando há **dois implementores reais**; senão é Adapter |
| **Facade** | 6/10 | `ctx`, `repo verify`, `api/`, `MODULE.md` + índice | Já existe; o risco é virar objeto-deus escrito à mão |
| **Decorator** | 5/10 | `@layer a11y`, telemetria/auditoria, slots do shell | Cadeia de wrappers esconde ordem e quebra localidade |
| **Flyweight** | 3/10 | catálogo de ícones, tokens de tema, locale, schema da AST | Só paga quando medido; estado mutável compartilhado destrói isolamento |

Ordem recomendada: **Composite → Adapter → Proxy → Bridge → Facade → Decorator → Flyweight**.

## 3. Adequação do Composite à proposta

O Composite é adequado porque ele ataca diretamente os três custos da tese em
[01-thesis-and-principles.md](01-thesis-and-principles.md):

| Custo | Sem Composite | Com Composite de dados |
|---|---|---|
| Descoberta | Valor opaco; explicação mora em código | Um schema de nó descreve toda a construção |
| Decisão | Cada saída reimplementa a regra | Uma árvore, N projeções (`INV-27`) |
| Verificação | Só o resultado final é comparável | Estrutura, política, assinatura e replay são comparáveis |

Onde o padrão já se manifesta:

- **AST:** `operation → operands → literal/ref`. `toValue()`, `toExplanation()`, `toA11y()` e
  `toAuditTrace()` são chamados na raiz; folha e grupo respondem ao mesmo walker.
- **Contexto:** o pacote `ctx` é uma árvore ordenada de entradas (`MODULE.md`, `api/`, caso de uso,
  teste) entregue como um objeto só.
- **Manifesto + índice:** módulos são folhas agregadas em um índice; o `index.fresh` compara o todo.
- **Navegação:** grupo → módulo → subitem é uma árvore, com o mesmo contrato de item em cada nível.

Composite é o análogo estrutural do **Root-owned Builder** de
[08-creational-patterns.md](08-creational-patterns.md): o Builder cria, o Composite preserva.

## 4. Composite × Decorator

Os dois parecem semelhantes, mas resolvem problemas distintos:

- **Composite compõe muitos em um** — `(idade ≥ 65) ∧ (renda ≤ 1800)` é um nó `and` com dois filhos;
  quem consome não sabe se está diante de uma folha ou de um grupo.
- **Decorator embrulha um para adicionar comportamento** — a11y, telemetria e auditoria **não** são
  filhos da AST; são camadas/projeções sobre ela.

Manter essa distinção evita o erro comum de transformar `toA11y()` em um novo tipo de nó. Acessibilidade
é projeção de primeira classe, não subclasses da árvore.

## 5. Onde os outros entram

| Padrão | Forma correta aqui | Forma a evitar |
|---|---|---|
| Adapter | Gerado a partir da porta no manifesto; fake gerado junto | Adapter manual por caso, inflando `ports.budget` |
| Proxy | Declarado no manifesto e aplicado no `entrypoint` | Wrapper escondido dentro do caso de uso |
| Bridge | Registro de funções: `{ value, explanation, a11y, audit }` como funções | Duas hierarquias de classes abstratas |
| Facade | `ctx` derivado do índice, com teto de tokens | Fachada escrita à mão que vira segunda fonte de verdade |
| Decorator | Pipeline ordenado no composition root | Cadeia aninhada de wrappers com ordem implícita |
| Flyweight | Valores imutáveis internados no root: `policy`, `schema`, `iconSet` | Cache compartilhado mutável entre módulos |

O ponto sutil sobre **Bridge**: a proposta não admite hierarquias abstratas. Então o Bridge não deve
ser implementado como classes — ele se realiza como **registro de funções**. Onde há troca real
de implementação (storage local vs S3 do cliente, relógio real vs fake), o Bridge é legítimo, mas a
escolha continua sendo de dados, não de herança.

## 6. Versão otimizada: Root-owned Data Composite (RDC)

A versão mais enxuta não adiciona sete padrões ao código. Reduz todos a uma forma canônica:

```ts
// api/ast/node.ts — tagged union, sem classes, sem add/remove
type Node =
  | { kind: 'literal'; value: Value; metadata?: Meta }
  | { kind: 'ref'; name: string; metadata?: Meta }
  | { kind: 'operation'; type: 'and' | 'gte' | 'lte' | 'mul' | 'add'; operands: Node[]; metadata?: Meta };

// api/projections.ts — registro de funções, não hierarquia
type Projector<T> = (node: Node, policy: Policy) => T;

const projections = {
  value:       (n, p) => evaluate(n, p),
  explanation: (n)    => explain(n),
  a11y:        (n)    => speak(n),
  audit:       (n, p) => seal(n, p),
} satisfies Record<string, Projector<unknown>>;

// composition root
const ast = RuleBuilder(policy).from(facts.idade).gte(65).and(...).seal();
const out = registroDeFuncoes[name](ast, policy);   // um walker, N saídas
```

As bordas passam a ser **metadados**, não código. O mecanismo é o **registro de funções**: uma
entrada para Strategy, Bridge, projeções e strategies — não quatro conceitos.

```yaml
# MODULE.md
ports:
  - name: Clock
    fake: fixed            # repo gen produz adapter + fake
edge:
  guards: [module.activation, permission, rate-limit]
  cache: { etag: true }
  audit: { area: cms }
operations:
  - id: elegibilidade
    ast: api/ast/elegibilidade.schema
    projections: [value, explanation, a11y, audit, public-json]
    replay: repo replay module=beneficios trace=<id>
```

| Elemento | Desenho atual (01–10) | Versão otimizada | Ganho |
|---|---|---|---|
| AST | árvore com métodos `toX()` | árvore de dados + registro de funções | nova saída não toca no domínio |
| Composição | Builder produz AST | Builder possuído pelo root produz AST imutável | replay idêntico |
| Adapter | `adapters/` escritos por módulo | gerados de `ports:` no manifesto | menos decisão, fake garantido |
| Proxy | guards em código | `edge:` declarado, aplicado no entrypoint | comportamento visível no `diff` |
| Decorator | wrappers/layers | pipeline ordenado no root | ordem testável |
| Facade | `ctx` montado por comando | `ctx` derivado do índice | sem deriva |
| Flyweight | implícito | internamento explícito de valores imutáveis | sem estado compartilhado mutável |

O exemplo executável completo está em
[12-root-owned-data-composite-examples.md](12-root-owned-data-composite-examples.md).

## 7. Invariantes adicionados

Estes entram no catálogo em [06-reflection-invariants.md](06-reflection-invariants.md):

| ID | Invariante | Sinal observável | Gate | Melhoria |
|---|---|---|---|---|
| `INV-30` | `composite.immutable` | Nó com `add`/`remove` ou mutação após `seal()` | AST gate + freeze check | Replay idêntico, paralelismo seguro |
| `INV-31` | `projection.exhaustive` | `kind`/`type` novo sem projetor correspondente | Cobertura do registro de funções | Uma verdade, N saídas sem divergência |
| `INV-32` | `adapter.generated` | Adapter manual onde o manifesto declara porta | Diff do gerador | Fronteira previsível, fake garantido |
| `INV-33` | `edge.declared` | Guard/cache/audit aplicado fora do entrypoint | AST gate no root | Efeito visível no diff, sem magia |
| `INV-34` | `flyweight.immutable` | Objeto compartilhado mutável entre módulos | Freeze check no root | Isolamento preservado |

## 8. Riscos e correções

| Risco | Correção |
|---|---|
| Composite mutável com `add/remove` | Construção imutável; `seal()` congela a árvore |
| Bridge por herança | Registro de funções; nenhuma classe abstrata |
| Proxy invisível no domínio | `edge:` no manifesto, aplicado no entrypoint |
| Decorator aninhado | Pipeline explícito e ordenado no root |
| Flyweight mutável | Somente valores congelados internados no root |
| Nó novo sem projeção | `INV-31` falha o gate até todos os projetores cobrirem |

## 9. Frase-síntese

> O Composite dá a forma; o Adapter dá a borda; o Proxy dá o controle; o registro de funções dá a
> saída. Nada disso precisa de hierarquia: uma árvore de dados, um walker e um manifesto já bastam.
