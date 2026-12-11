# 10 — Construção como AST: da política ao rastro reidratável

> **Nota de escopo:** documento de background anterior à revisão dos dois pilares. Onde usa `a11y`
> como nome de projeção, leia `semantic`; a forma canônica está em `README`, `18` e `auy/07`.
O trecho observado com `@st-all-one/calc-auy` não é apenas um cálculo de juros. É um **protocolo de
construção**: política injetada, builder fluente, AST imutável, selo único, várias projeções e uma
trilha que pode ser reaberta. Este documento generaliza esse formato para qualquer construção de
domínio e o incorpora à arquitetura proposta.

> `[INFERENCE]` O código compartilhado não mostra a implementação de `commit()`/`hydrate()`. Assume-se
> aqui que elas validam, assinam e verificam; se não o fizerem, os invariantes abaixo viram gate.

## 1. O que o exemplo já realizava

| Trecho | Mecanismo | Conceito desta arquitetura |
|---|---|---|
| `CalcAUY.create({ salt, encoder, roundingStrategy, contextLabel })` | Política injetada na instância | `root.owned` (`INV-22`), perfil como dado |
| `.from().mult().add().group().pow()` | Builder de passos nomeados | `build.validates` (`INV-23`) |
| AST com `literal`, `operation`, `group`, `metadata` | Domínio como dado estruturado | Contrato em `api/`, não no caso de uso |
| `.commit()` | Colapso e selo | Ponto único de validação e assinatura |
| `toMonetary / toUnicode / toVerbalA11y / toAuditTrace` | Projeções determinísticas | Uma verdade, muitas saídas |
| `{ n: "96702579", d: "6400" }` | Racional exato | `exact.numeric` (`INV-26`) |
| `signature` + `hydrate(trace)` | Evidência reidratável | `trace.replayable` (`INV-25`) |

O comentário “Lacre global” é uma pista valiosa: o lacre **não** é variável global mutável — é uma
política possuída pela instância criada no root. É exatamente a distinção entre Singleton clássico e
instância possuída pelo composition root.

## 2. Tese estendida

> Toda construção que tem regras, precisa de explicação, pode ser auditada ou possui múltiplas saídas
> deve virar **dado estruturado antes de virar valor**.

O Root-owned Builder descrito em [08](08-creational-patterns.md) e [09](09-root-owned-builder-examples.md)
produz um DTO imutável. Isso já resolve descoberta, decisão e verificação para casos simples. Quando
há cálculo, regra normativa, rastreabilidade ou acessibilidade verbal, o DTO é insuficiente: ele
guarda o resultado, mas não o caminho.

A AST guarda o **caminho**. Isso muda os três custos:

| Custo | Sem AST | Com AST |
|---|---|---|
| Descoberta | Valor opaco; explicação mora em código | Operação inspecionável como dado |
| Decisão | Cada saída reimplementa a regra | Uma construção, várias projeções |
| Verificação | Só o número final é comparável | Estrutura, política, assinatura e replay são comparáveis |

## 3. Pipeline genérico

```mermaid
flowchart LR
  P["Política no root"] --> B["Builder: passos nomeados"]
  B --> A["AST de domínio imutável"]
  A --> S["Selo: valida + calcula + assina"]
  S --> V["toValue()"]
  S --> E["toExplanation()"]
  S --> C["toA11y()"]
  S --> T["toAuditTrace()"]
  T --> H["hydrate(trace): replay + revisão"]
```

| Estágio | Papel | Regra |
|---|---|---|
| Política | `rounding`, `context`, `timezone`, `schema`, `salt` | Vem de config/segredo injetado; nunca literal no código |
| Builder | Acumula passos nomeados | Sem `new`/`resolve` fora do root; ordem explícita |
| AST | `kind`, `type`, `operands`, `metadata`, `policy` | Dado imutável, versionado, em `api/` |
| Selo | Valida, resolve o resultado e assina | Único ponto de transição para valor; falha antes do I/O |
| Projeções | Entregam valor, explicação, a11y, evidência | Todas leem a mesma AST; nenhuma reconstrói a regra |
| Trilha | Evidência com assinatura | Append-only; versão anterior preservada |
| Hidratação | Reabre a trilha | Verifica assinatura e schema antes de qualquer reuso |

Vocabulário: no código observado o selo chama-se `commit()`. Nesta arquitetura prefira `build()` ou
`seal()` para não colidir com `commit` transacional de banco.

## 4. Forma canônica da AST

Schema agnóstico de linguagem, ilustrado com uma regra de elegibilidade — não financeira, para deixar
clara a generalização:

```json
{
  "schema": "domain-ast/1",
  "kind": "operation",
  "type": "and",
  "operands": [
    {
      "kind": "operation",
      "type": "gte",
      "operands": [
        { "kind": "ref", "name": "idade" },
        { "kind": "literal", "value": 65 }
      ],
      "metadata": { "ref": "Lei X, art. 2" }
    },
    {
      "kind": "operation",
      "type": "lte",
      "operands": [
        { "kind": "ref", "name": "renda" },
        { "kind": "literal", "value": { "n": "1800", "d": "1" } }
      ],
      "metadata": { "ref": "Decreto Y, art. 5" }
    }
  ],
  "policy": {
    "context": "beneficios",
    "rounding": "NBR5891",
    "timezone": "America/Sao_Paulo"
  },
  "result": { "n": "1", "d": "1" },
  "signature": "..."
}
```

Fatos entram por referência (`ref`), não por valor sensível. O ator da auditoria é um snapshot, nunca
um campo da projeção pública.

## 5. Projeções: saídas da AST selada, não portas novas

| Projeção | Saída | Restrição |
|---|---|---|
| `toValue()` | Número, decisão ou objeto de domínio | Nunca contém metadado de ator |
| `toExplanation()` | Notação Unicode/matemática | Determinística, sem PII |
| `toA11y()` | Texto verbal | Acessibilidade como projeção de primeira classe, não posterior |
| `toAuditTrace()` | AST + resultado + política + assinatura | Único lugar onde ator e `calc_token` aparecem |
| `toPublicJson() / toCsv()` | Dados abertos | Allowlist de campos; sem PII |
| `toTelemetry()` | Dimensões escalares | `scalar|null`, sem PII |
| `toGolden()` | Fixture de teste | Compara estrutura, não só resultado |

> **GANHO — `INV-27`:** nenhuma saída reimplementa a regra. Se a explicação diverge do valor, o gate
> pega na AST, não na textual.
>
> `toTelemetry()` e `toAuditTrace()` são **projeções da AST selada**, não uma porta de telemetria nem
> uma nova costura de persistência. Ambas derivam de um único dado (`scalar|null`, PII bloqueado por
> `INV-29`); telemetria/auditoria só viram porta ou costura nomeada com ADR, nunca por padrão.

## 6. Reidratação e revisão

```ts
trace  = construcao.toAuditTrace()
reopen = await DomainAst.hydrate(trace)             # lê trace.policy; verifica assinatura e schema
approved = await reopen
  .setMetadata("review", { status: "aprovado", actor: snapshot })
  .seal()
nova_trace = approved.toAuditTrace()               # nova assinatura, antiga preservada
```

Regras:

1. `hydrate(trace)` lê **sempre** `trace.policy`, a política selada na trilha; nunca recomputa com
   `ctx.policy`. Se `ctx.policy` divergir de `trace.policy`, falha `policy.mismatch` — replay sob
   política corrente não muda o resultado.
2. `hydrate` também falha loud se assinatura ou versão não baterem.
3. Revisão é **append-only**: metadado novo, AST antiga intacta.
4. Cada selo gera nova assinatura; rastros formam cadeia, não substituição.
5. Comando de verificação: `repo replay module=X trace=<id>`.
6. Replay usa os mesmos `clock`/`ids` injetados; nunca `now()` interno.
7. Emissão de evento usa `event_id = trace.signature` (ou hash de `op.id + input`) como chave de
   idempotência: reemissão não produz segundo efeito. Outbox/broker só com ADR; não é padrão.

Isso é event-sourcing **estreito**: não um event store global, apenas evidência reconstruível por
construção.

## 7. Quando usar e quando não usar

| Sinal | Usar AST? | Motivo |
|---|---|---|
| Cálculo com arredondamento normativo | Sim | Exatidão e explicação são requisito |
| Regra legal/normativa com referência | Sim | Proveniência no nó |
| Auditoria com possibilidade de revisão | Sim | Trilha reidratável |
| Múltiplas saídas (valor, texto, a11y, CSV) | Sim | Uma fonte, várias projeções |
| Decisão binária simples | Às vezes | Só se precisar explicar ou auditar |
| CRUD de formulário | Não | Builder simples já basta |
| Listagem/consulta sem regra | Não | Complexidade sem ganho |

Simplicidade continua vencendo: AST é para construções com **conteúdo explicável**, não para toda
feature.

Onde a construção emite evento, `event_id = trace.signature` (ou hash de `op.id + input`) é a chave
de idempotência: dupla emissão não produz segundo efeito. Outbox/broker só com ADR, não por padrão.

## 8. Relação com os padrões criacionais

| Padrão | Papel no pipeline |
|---|---|
| Builder | Acumula passos e produz a AST |
| Factory Method | Função injetada escolhe política/adaptador no root |
| Abstract Factory | Perfil de dados no root (`policy`), não hierarquia de classes |
| Prototype | Hidratação a partir de dados imutáveis, não `clone()` de objeto |
| Singleton | Instância única possuída pelo root, sem acesso global |

O pipeline é, portanto, uma composição — não um padrão novo rival. O que há de novo é o **status da
AST como contrato público e evidência**, e não apenas como detalhe interno do builder.

## 9. Exemplo genérico: regra de elegibilidade

```text
# composition root
policy = Policy.from(config.secao("regras"), clock, ids)   # salt/encoder/context injetados

rule = RuleBuilder(policy)
  .from(facts.idade)
  .gte(65).setMetadata("ref", "Lei X, art. 2")
  .and(
      RuleBuilder(policy)
        .from(facts.renda)
        .lte(limit)
        .setMetadata("ref", "Decreto Y, art. 5")
  )
  .seal()                                                  # valida + assina

decision  = rule.toValue()          # true
math      = rule.toExplanation()    # (idade ≥ 65) ∧ (renda ≤ 1800)
spoken    = rule.toA11y()           # "idade maior ou igual a sessenta e cinco e renda..."
trace     = rule.toAuditTrace()     # evidência assinada

reopen    = await DomainAst.hydrate(trace)          # usa trace.policy; ctx.policy divergente falha
reviewed  = await reopen.setMetadata("review", {
              status: "aprovado",
              actor: { id: 1, name: "One", at: clock.now() },
            }).seal()
```

Nada aqui é financeiro. O que se generaliza é a forma: **regra → AST → selo → projeções → trilha →
replay**.

## 10. Novos invariantes

Estes entram no catálogo em [06-reflection-invariants.md](06-reflection-invariants.md):

| ID | Invariante | Sinal observável | Gate | Melhoria |
|---|---|---|---|---|
| `INV-25` | `trace.replayable` | Trilha sem `hydrate` verificável | Replay em sandbox | Evidência reproduzível |
| `INV-26` | `exact.numeric` | `float` em valor monetário/taxa | Gate de tipo | Determinismo entre linguagens |
| `INV-27` | `projection.single_source` | Projeção reconstrói regra em vez de ler AST | AST diff | Uma verdade, muitas saídas |
| `INV-28` | `ast.versioned` | AST sem `schema` versionado | Schema check | Replay sobrevive à evolução |
| `INV-29` | `trace.pii_boundary` | Ator/token em projeção pública ou telemetria | Gate de saída | Auditoria rica, saída limpa |

`INV-25` cobre a idempotência por `event_id = trace.signature` na emissão; `INV-29` cobre a fronteira
de PII nas projeções.

## 11. Riscos e correções

| Risco | Correção |
|---|---|
| `SALT` literal no código | Injetar de store de segredos; nunca versionar |
| `JSON.parse(trace).roundStrategy` para ler um campo | Manter `AuditTrace` tipado; ler `trace.roundStrategy` |
| `commit()` confundido com transação | Usar `build()`/`seal()` no vocabulário |
| `hydrate` aceitar AST adulterada ou `ctx.policy` divergente | Verificar assinatura, versão e `trace.policy`; divergência falha `policy.mismatch` |
| AST mudar sem versão | `schema: domain-ast/1` obrigatório; migrar explicitamente |
| PII vazar em `toA11y()` ou telemetria | `trace.pii_boundary` (`INV-29`) |
| Aplicar a CRUD simples | Critério da seção 7; complexidade precisa de ganho |

## 12. Integração ao contrato do módulo

No `MODULE.md`, uma construção com AST passa a ser declarada como contrato:

```yaml
operations:
  - id: elegibilidade
    ast: api/ast/elegibilidade.schema
    policy: regras # seção de config injetada no root
    projections: [value, explanation, a11y, audit, public-json, telemetry]
    replay: repo replay module=beneficios trace=<id>
    events:
      - name: ElegibilidadeAvaliada
        event_id: trace.signature   # reemissão não gera segundo efeito
```

`api/` guarda o schema da AST; `use-cases/` guarda o builder; `adapters/` só renderiza e faz I/O. O
índice gerado passa a registrar `operação → AST → projeções → comando de replay`, alimentando o `ctx`
como mais uma entrada ordenada. `operations` é a tabela canônica do manifesto
([18 §3.6](18-global-review-and-minimal-core.md)); não use `constructions:`.

## 13. Frase-síntese

> O Builder constrói; a AST preserva; o selo prova; as projeções entregam; a trilha reabre.
> Uma construção que precisa ser explicada ou auditada não deve virar string opaca — deve virar dado.

A forma estrutural que realiza esta AST está em
[11-structural-patterns.md](11-structural-patterns.md); o exemplo executável, em
[12-root-owned-data-composite-examples.md](12-root-owned-data-composite-examples.md).

