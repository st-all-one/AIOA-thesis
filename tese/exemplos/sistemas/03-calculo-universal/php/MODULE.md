---
id: calculo-universal
language: php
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
read_first: [MODULE.md, contract.php, commit.php, commit.test.php]
invariants:
  - id: amount.exact-rational
    rule: "Aritmética com bcmath em strings n/d reduzidas por gcd; nenhum float participa da decisão."
    test: commit.test.php
  - id: amount.single-ast
    rule: "commit emite semantic, json, summary e trace da mesma AST; não existe projeção de acessibilidade paralela."
    test: commit.test.php
  - id: amount.policy-boundary
    rule: "hydrate lê a política selada na trilha; divergência com a política corrente falha policy.mismatch no root de replay."
    test: commit.test.php
  - id: amount.replay-stable
    rule: "Replay com a mesma política reproduz a mesma assinatura; estratégia fora do conjunto fechado falha antes de recomputar."
    test: commit.test.php
  - id: amount.no-pii
    rule: "actorHash é rótulo curto fixo; nenhum segredo, e-mail, usuário, token ou UUID aparece em código ou golden."
    test: commit.test.php
---

# Cálculo universal / PHP

PHP 8.4 na imagem fixa, sem framework; `bcmath` executa a aritmética racional com strings: `n/d`
é reduzido por gcd, a potência é multiplicação exata e NBR 5891 compara o dobro do resto ao
denominador. Nenhum `float` participa da decisão; a conversão numérica ocorre só na serialização
de inteiros pequenos já validados.

`commit` produz uma AST e as projeções `semantic`, `json`, `summary` e `trace`. `hydrate` valida a
estratégia contra conjunto fechado, a assinatura e a política selada na trilha antes de
recomputar. Divergência de política falha `policy.mismatch`; assinatura inválida falha
`ast.signature`; schema desconhecido falha `ast.version`. A política é injetada; `actorHash` é
curto e fixo. `semantic` responde à pergunta de exclusão com `lang`, `nature`, `status` e
`alternative`, sem relatório paralelo.

## Como mudar
- Regra de arredondamento: editar `commit.php` e o conjunto fechado em `contract.php`, atualizar golden com decisão ligada ao diff e rodar `./run.sh test`.
- Nova projeção: nascer de `semantic`; criar projeção paralela de acessibilidade ou segurança é erro de contrato.
- Mudança de política: alterar o valor selado em `contract.php` e provar `policy.mismatch` com `hydrate` antes de trocar o golden.
- Novo erro: declarar `code`, `message`, `reproduce`, `hint` e `retryable`; erro sem esses campos falha `errors.structured`.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal nem SALT em código ou golden; `actorHash` não é autorização.
- Não criar modo acessível paralelo nem projeção `a11y` ou `security`: a resposta está em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não usar `float` na decisão nem ler política do ambiente; a política é injetada e selada na trilha.
- Não duplicar evento: `event_id` é `trace.signature` quando há trilha; sem trilha, `sha256(canonical(op.id + input))`.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
