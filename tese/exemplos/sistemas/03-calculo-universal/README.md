# 03 — cálculo universal

Este sistema demonstra uma operação única, `commit`, e sua reemissão verificável, `hydrate`, nas
cinco linguagens do contrato de exemplos. A entrada é uma expressão algébrica com valor
`C = 10000`, taxa `j = 14,75%` e prazo `t = 3`. A aritmética é exata por racional:

$$M = 10000 \times \left(1 + \frac{1475}{10000}\right)^3 = \frac{96702579}{6400} = 15109{,}77796875$$

O arredondamento NBR 5891 para duas casas produz `15109,78`. A política é selada e injetada:
`sealPolicyId = policy.calculo.v1`, `encoder = HEX`, `roundStrategy = NBR5891` e
`contextLabel = financial`. `actorHash` é `a7f3c9`, rótulo curto fixo sob essa política — não é
e-mail, usuário, token nem UUID. Não existe SALT literal nem outro segredo no código.

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `commit` | AST selada com expressão, política e arredondamento | quatro projeções da mesma AST | `policy.mismatch` se a política divergir | política injetada, nunca lida do ambiente |
| `hydrate` | traço com `ast`, `finalResult(n,d)`, `roundStrategy`, `signature` e política selada | projeções reproduzidas com a mesma assinatura | `unmatched.operation`, `schema.invalid`, `policy.mismatch` | estratégia validada contra conjunto fechado antes de recomputar |

A assinatura é FNV-1a determinístico da forma canônica
`calc.v1|C=10000|J=1475/10000|T=3|N=96702579|D=6400|R=NBR5891|P=2|E=HEX|X=financial|S=policy.calculo.v1|A=a7f3c9`,
igual a `2eb85872`. Reemitir com a mesma política reproduz a mesma assinatura.

## Universal e seguro por construção

Uma AST selada gera quatro projeções — `semantic`, `json`, `summary` e `trace`. `semantic` é a
projeção-base:

```json
{"id":"calc.amount","name":"Montante","nature":"money","value":"R$ 15.109,78","lang":"pt-BR","status":"saved","alternative":"10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas"}
```

`json` é a mesma estrutura com chaves ordenadas; `summary` repete o valor em linguagem corrente;
`trace` guarda AST, racional exato, estratégia e assinatura. Não existem projeções de
acessibilidade ou segurança paralelas: a informação de acessibilidade está dentro de `semantic`,
não em uma superfície separada.

A pergunta de exclusão é respondida na saída: `lang` e `nature` identificam moeda e idioma,
`alternative` explica a conta em palavras, `status` diz que o valor foi salvo, `summary` dispensa
notação algébrica e `trace` permite verificação sem confiar no envelope. Quem não lê notação
financeira obtém o mesmo dado útil; ninguém precisa de credencial para auditar a operação.

Segurança não é pilar separado nem projeção à parte. Linguagem é dado — a AST e suas projeções
são o dado; efeito é declarado, limitado e reversível — `commit` grava no máximo uma projeção
`status: saved` e `hydrate` não altera estado; proveniência é verificável — o traço contém o
racional, a estratégia e a assinatura que qualquer implementação recomputa.

## Superfície

Cada implementação expõe `./run.sh all|test|verify|demo|golden|measure`. `verify` imprime 15 gates:
os 14 de linha de base e `secrets.absent`. `golden` imprime o envelope normalizado. `demo` imprime
a projeção `semantic`. `measure` imprime tests, assertions, gates, hash dos golden, tempo e runner.

Os golden ficam em `golden/` na raiz do sistema e são replicados em cada implementação. Cada payload
tem um sidecar `golden/<nome>.meta.json` gerado por `repo gen`; o hash canônico atual é
`b35de09b4b0d43c8fdcfeb35aed8fd15ed6579424e0dae6a3c53f43008032d69`.

## Comparação medida

Valores observados nesta execução com `./run.sh measure` em cada implementação. `elapsed_ms`
inclui teste, verificação e golden; quando o runner é `podman`, inclui o início do contêiner.
`source_lines` conta linhas não vazias de código, exceto `target`, `build` e `golden`;
`module_bytes` é o tamanho de `MODULE.md`.

| Linguagem | Runner | Testes | Asserções | Gates | Linhas de código | MODULE.md (bytes) | elapsed_ms |
|---|---|---:|---:|---:|---:|---:|---:|
| Rust | native | 8 | 20 | 15 | 776 | 4410 | 277 |
| TypeScript | native | 8 | 23 | 15 | 385 | 4198 | 343 |
| Go | podman | 6 | 23 | 15 | 572 | 4211 | 6839 |
| PHP | podman | 8 | 26 | 15 | 530 | 4137 | 499 |
| Java | podman | 8 | 28 | 15 | 629 | 4540 | 1449 |

Rust explicita as fronteiras no tipo e paga em volume de código. TypeScript mantém o contrato
estruturado com `BigInt` e o menor corpo de implementação. Go tem o menor número de testes porque
agrupa verificações relacionadas em funções únicas. PHP usa `bcmath` para precisão decimal sem
framework; Java usa records e `BigInteger` para contratos formais. O custo de podman em Go e Java
reflete inicialização de imagem, não lógica do sistema.

## Teste de remoção do gate

Para verificar que os 14 gates de base permanecem verdes sem `secrets.absent`, remova o token
`secrets.absent` da variável `GATES` no `run.sh` de uma implementação e rode `./run.sh verify`.
O envelope continua com `status: pass` e 14 gates; restaure o token em seguida. O teste foi executado nas cinco implementações em 2026-12-11: todas permaneceram verdes com 14 gates e voltaram a 15 após a restauração. O teste é
registrado aqui porque nenhuma implementação deve desligar o gate em operação normal.

## Links internos

- [`rust/MODULE.md`](rust/MODULE.md) · [`typescript/MODULE.md`](typescript/MODULE.md) · [`go/MODULE.md`](go/MODULE.md) · [`php/MODULE.md`](php/MODULE.md) · [`java/MODULE.md`](java/MODULE.md)
- [`golden/commit.json`](golden/commit.json) · [`golden/replay.json`](golden/replay.json) · [`golden/policy_mismatch.json`](golden/policy_mismatch.json) · [`golden/unmatched.json`](golden/unmatched.json)
