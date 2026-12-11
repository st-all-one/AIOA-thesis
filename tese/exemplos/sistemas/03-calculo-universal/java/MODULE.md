---
id: calculo-universal
language: java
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
read_first: [MODULE.md, src/main/java/calculouniversal/Contract.java, src/main/java/calculouniversal/Commit.java, src/main/java/calculouniversal/CommitTest.java]
invariants:
  - id: amount.exact-rational
    rule: "Aritmética com BigInteger em pares n/d exatos; nenhum ponto flutuante participa da decisão."
    test: CommitTest
  - id: amount.single-ast
    rule: "commit emite semantic, json, summary e trace da mesma AST; não existe projeção de acessibilidade paralela."
    test: CommitTest
  - id: amount.policy-boundary
    rule: "hydrate lê a política selada na trilha; divergência com a política corrente falha policy.mismatch no root de replay."
    test: CommitTest
  - id: amount.replay-stable
    rule: "Replay com a mesma política reproduz a mesma assinatura; estratégia fora do conjunto fechado falha antes de recomputar."
    test: CommitTest
  - id: amount.no-pii
    rule: "actorHash é rótulo curto fixo; nenhum segredo, e-mail, usuário, token ou UUID aparece em código ou golden."
    test: CommitTest
---

# Cálculo universal / Java

Java 25, `javac` direto, sem build system e sem dependências externas. Records tornam AST,
política, traço e erro estruturado tipos nominais imutáveis; `BigInteger` mantém a aritmética
racional exata e a comparação NBR 5891 sem ponto flutuante. `commit` emite `semantic`, `json`,
`summary` e `trace` da mesma AST selada. `hydrate` valida conjunto fechado de estratégias,
assinatura e política selada na trilha antes de recomputar. `Contract.java`, `Commit.java`,
`CommitTest.java`, `Hydrate.java`, `Adapter.java` e `Composition.java` vivem em
`src/main/java/calculouniversal/`.

Divergência de política falha `policy.mismatch`; assinatura inválida falha `ast.signature`; schema
desconhecido falha `ast.version`. A política é injetada; `actorHash` é curto e fixo. `semantic`
carrega `lang`, `nature`, `status` e `alternative`: a saída responde a quem não lê notação
financeira sem produzir relatório paralelo. Proveniência é o traço com racional exato, estratégia
e assinatura FNV-1a. `Contract.java` publica os tipos, `Commit.java` e `Hydrate.java` são os casos
de uso, `Adapter.java` e `Composition.java` injetam relógio, id e eventos.

## Como mudar
- Regra de arredondamento: editar `Commit.java` e o conjunto fechado em `Contract.java`, atualizar golden com decisão ligada ao diff e rodar `./run.sh test`.
- Nova projeção: nascer de `semantic`; criar projeção paralela de acessibilidade ou segurança é erro de contrato.
- Mudança de política: alterar o valor selado em `Contract.java` e provar `policy.mismatch` com `hydrate` antes de trocar o golden.
- Novo erro: declarar `code`, `message`, `reproduce`, `hint` e `retryable`; erro sem esses campos falha `errors.structured`.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal nem SALT em código ou golden; `actorHash` não é autorização.
- Não criar modo acessível paralelo nem projeção `a11y` ou `security`: a resposta está em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não usar ponto flutuante na decisão nem ler política do ambiente; a política é injetada e selada na trilha.
- Não duplicar evento: `event_id` é `trace.signature` quando há trilha; sem trilha, `sha256(canonical(op.id + input))`.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
