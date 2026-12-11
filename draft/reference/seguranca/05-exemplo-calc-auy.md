# 05 — Exemplo `CalcAUY`: universalidade sim, segurança ainda não

Exemplo trazido pelo usuário: cálculo de juros compostos com `CalcAUY.create`, AST imutável,
`commit()`, várias projeções (`toMonetary`, `toUnicode`, `toVerbalA11y`, `toAuditTrace`), replay por
`hydrate()` e segundo `commit()` com aprovação.

## Veredito
**Sim**, é um bom exemplo de **universalidade por construção** e de vários mecanismos do Pilar 1:
uma verdade estruturada, operação nomeada, política selada, saídas derivadas e rastro reidratável.

**Não**, como está escrito, é um exemplo adequado do invariante de confiança. Ele contém três
anti-padrões que a revisão de segurança acabou de remover da tese: segredo literal no código, ator e
token dentro do rastro, e uma projeção chamada `a11y` ao lado das outras. A correção é pequena e
torna o exemplo *mais* fiel à tese, não menos.

## O que o exemplo acerta

| Propriedade | Onde aparece | Correspondência na tese |
|---|---|---|
| Uma verdade, N saídas | `montante.commit()` → `toMonetary()`, `toUnicode()`, verbal, `toAuditTrace()` | `semantic` como base; projeções derivadas da mesma AST (`auy/02` §6, `auy/07` §3) |
| Dado imutável e selado | construtor fluente → `commit()` → assinatura | `seal()`, `walk()`, `ast.versioned`, `trace.policy` selada (`18` §3.7) |
| Número exato | `{n:"59",d:"400"}`, `{n:"96702579",d:"6400"}` | `exact.numeric` (INV-26), determinismo entre linguagens |
| Replay verificável | `CalcAUY.hydrate(RastroAuditavel, ...)` | `hydrate(trace)` lê política selada; divergência falha (`10`, `18` §3.7) |
| Equivalência de meios | valor monetário, notação Unicode, verbal e rastro | `visual`/`voice`/`cli` derivados de `semantic`, não verdades paralelas |
| Referência rastreável | `setMetadata("ref", "SELIC, mar/26")` | metadado com significado viaja na AST, não em adapter |

## O que falha e como corrigir

| Trecho | Problema | Correção canônica |
|---|---|---|
| `const SALT = "MY-SECRET-SALT-2026"` | Segredo literal no código e passado na criação. Viola "nenhum segredo no default" e proveniência | Se for **segredo**, injetar como porta do composition root e fixar por hash/commit; se for apenas semente determinística de selo, renomear para `sealPolicyId`, tratá-la como config pública e parar de chamá-la de segredo |
| `usuário: { id, calc_token: "...UUID...", username }` dentro de `metadata.meta` | Ator, token e identificador entram na AST e no `toAuditTrace()`. O próprio exemplo imprime o token | Substituir por `actorHash` sob política selada, com `redact_pii: true`; `calc_token` nunca entra em AST, golden, log ou projeção pública (`trace.pii_boundary`, `secrets.absent`) |
| `toVerbalA11y()` | Nome cria uma "saída acessível" ao lado das demais — exatamente o anti-padrão `a11y` corrigido em `auy/07` | Renomear para `toSemantic()`/`toVerbal()`, devolvendo `SemanticNode` com `lang`, `nature`, `value`, `status` e `alternative` quando houver mídia |
| `commit({ roundStrategy: JSON.parse(RastroAuditavel).roundStrategy })` | Rastro é dado não confiável; `JSON.parse` de objeto já é inválido no trecho ilustrativo, e o valor decide arredondamento sem validação | Validar `roundStrategy` contra conjunto fechado (`NBR5891`, ...) e contra `trace.policy` selada; divergência falha com `E_SCHEMA`, não aceita silenciosamente |
| `hydrate(RastroAuditavel, { salt, encoder })` | Política de selo reapresentada pelo chamador; abre margem para reidratação com política diferente | `hydrate(trace)` lê a política selada na trilha; parâmetros externos só são aceitos como exceção com ADR ligada ao diff |
| `setMetadata("review", { status:"aprovado", usuario:{...} })` | Aprovação como metadado livre com PII; `status` de segurança fora do `SemanticNode` | Aprovação é capacidade verificada; `status: "approved"` no `SemanticNode`, ator como hash, comando de aprovação explícito e `dry-run` quando consequente |
| Rastro inteiro com `originalInput`, `meta` e `review` | Golden/auditoria rica demais e com dados sensíveis | Manter auditoria rica na trilha selada, mas publicar projeção sem PII; saída grande vira `sha256` + seed/fixture mínima |

## Forma canônica (esboço, não código compilado)

```ts
// composition root: política é injetada, não escrita no caso de uso
const calc = CalcAUY.create({
  sealPolicy: sealPolicyPort.fromPinnedConfig("calc-seal/v1"), // hash/commit fixado
  encoder: "HEX",
  roundingStrategy: "NBR5891",
  contextLabel: "financial",
});

const montante = calc
  .from(10_000)
  .mult(calc.from(1).add("14.75%").setMetadata("ref", "SELIC, mar/26").group().pow(3))
  .setMetadata("actor", actorHash(sealedPolicy)); // sem e-mail, token ou username

const resultado = await montante.commit();

resultado.toSemantic();
// { id:"calc.amount", name:"Montante", nature:"money", value:"R$ 15.109,78",
//   lang:"pt-BR", status:"saved",
//   alternative:"10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891" }

await CalcAUY.hydrate(resultado.toAuditTrace(), { policy: sealedPolicy }); // lê a política selada
```

`toAuditTrace()` continua rico para auditoria, mas a projeção pública e o golden passam por
`redact_pii`; `secrets.absent` falharia se `calc_token` reaparecesse no rastro publicado.

## O que isso confirma na tese

1. **Universalidade é forma, não adaptação:** o mesmo nó gera valor monetário, notação, fala e
   auditoria. Renomear `toVerbalA11y` não remove universalidade — remove a ideia de que ela é uma
   versão paralela.
2. **Segurança é fronteira, não temperamento:** o salto de "segredo no código" para "política
   injetada e selada" muda o contrato e a trilha; não depende de lembrar de não vazar.
3. **Texto é dado:** `RastroAuditavel`, `roundStrategy` e `review.status` não decidem sozinhos;
   conjunto fechado e política selada decidem.
4. **Gate de conteúdo faz sentido aqui:** um `calc_token` no rastro seria exatamente o que
   `secrets.absent` detecta, com dica redigida, sem repetir o segredo.

## Limites

Este é um esboço de desenho, não uma implementação compilada nem prova de resistência a ataque.
O exemplo original permanece valioso como demonstração de AST, projeções e replay; a correção
mostra que segurança e universalidade não competem — ambas exigem que a informação certa nasça na
raiz e que a superfície derivada não carregue o que não deve ser visto.
