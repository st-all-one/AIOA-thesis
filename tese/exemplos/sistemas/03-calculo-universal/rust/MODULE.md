---
id: calculo-universal
language: rust
token: amount
name: Cálculo universal
owner: equipe-calculo
summary: Produz uma AST selada, quatro projeções exatas e replay verificável por assinatura e política.
public:
  contracts: [Ast, Policy, Rational, Trace, Projections, StructuredError]
  events: []
data:
  tables: [calculo.projections]
commands:
  test: ./run.sh test
  verify: ./run.sh verify
  context: ./run.sh ctx
read_first: [MODULE.md, src/contract.rs, src/commit.rs, src/commit.test.rs]
invariants:
  - id: amount.exact-rational
    rule: "Aritmética usa i128 em pares n/d reduzidos por gcd; nenhum ponto flutuante participa da decisão."
    test: exact_rational_and_nbr5891_rounding
  - id: amount.single-ast
    rule: "commit emite semantic, json, summary e trace da mesma AST; não existe projeção de acessibilidade paralela."
    test: deterministic_projections_match_golden
  - id: amount.policy-boundary
    rule: "hydrate lê a política selada na trilha; divergência com a política corrente falha policy.mismatch no root de replay."
    test: policy_mismatch_fails
  - id: amount.replay-stable
    rule: "Replay com a mesma política reproduz a mesma assinatura; estratégia fora do conjunto fechado falha antes de recomputar."
    test: replay_reproduces_same_signature
  - id: amount.no-pii
    rule: "actorHash é rótulo curto fixo; nenhum segredo, e-mail, usuário, token ou UUID aparece em código ou golden."
    test: pii_absent_from_projections
---

# Cálculo universal / Rust

`commit` produz uma única AST imutável e quatro projeções: `semantic`, `json`, `summary` e
`trace`. `hydrate` lê a trilha, valida a política selada nela e o conjunto fechado de estratégias,
recomputa a assinatura e só então reemite as projeções. Divergência entre a política da trilha e a
política corrente falha `policy.mismatch` no root de replay; assinatura inválida falha
`ast.signature`; schema desconhecido falha `ast.version`.

A aritmética usa `i128` em pares `n/d` reduzidos por máximo divisor comum; NBR 5891 compara o
dobro do resto ao denominador. A política é injetada: `sealPolicyId`, `encoder: HEX`,
`roundStrategy: NBR5891` e `contextLabel: financial`. `actorHash` é rótulo curto fixo sob essa
política, não credencial. `semantic` responde à pergunta de exclusão com `lang`, `nature`,
`status` e `alternative`; `summary` repete o valor em linguagem corrente e `trace` expõe
proveniência verificável sem exigir confiança no envelope.

## Como mudar
- Regra de arredondamento: editar a estratégia em `commit.rs` e o conjunto fechado em `contract.rs`, atualizar golden com decisão ligada ao diff e rodar `./run.sh test`.
- Nova projeção: nascer de `semantic` em `projections`; criar projeção paralela de acessibilidade ou segurança é erro de contrato.
- Mudança de política: alterar o valor selado em `contract.rs` e provar `policy.mismatch` com `hydrate` antes de trocar o golden.
- Novo erro: declarar `code`, `message`, `reproduce`, `hint` e `retryable`; erro sem esses campos falha `errors.structured`.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal nem SALT em código ou golden; `actorHash` não é autorização.
- Não criar modo acessível paralelo nem projeção `a11y` ou `security`: a resposta está em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não usar ponto flutuante na decisão nem ler política do ambiente; a política é injetada e selada na trilha.
- Não grave evento duplicado: `event_id` é `trace.signature` quando há trilha; sem trilha, `sha256(canonical(op.id + input))`.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
