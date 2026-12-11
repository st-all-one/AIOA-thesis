# 12 — Construção como AST

Toda construção que tem regras, precisa de explicação, pode ser auditada ou possui várias saídas
deve virar **dado estruturado antes de virar valor**. O valor sozinho guarda o resultado; a AST
guarda o caminho. O caminho é o que permite explicar, verificar e reabrir a decisão sem reconstruir
a regra em cada saída.

A AST entra por gatilho medido: número de saídas da mesma construção, necessidade de auditoria com
registro posterior, ou referência normativa que deve sobreviver ao replay. Quando nenhum gatilho
aparece, builder com `build()` validado ou fábrica + root resolve o caso com menos tipos e menos
leitura. A AST não reduz custo por si: ela troca um valor simples por um contrato versionado, um
walker e uma bateria de projeções.

A investida completa, com as cinco linguagens e o mesmo comportamento observável, está em
[03-composite-de-dados.md](exemplos/comparativos/03-composite-de-dados.md) e
[05-evento-e-projecao.md](exemplos/comparativos/05-evento-e-projecao.md).

## 1. Schema canônico `domain-ast/1`

O contrato é uma serialização canônica, agnóstica de linguagem. Gerador converte outras formas;
nunca existem duas descrições da mesma chave. O nó é tagged union imutável e cada campo tem papel:

| Campo | Papel | Restrição verificável |
|---|---|---|
| `schema` | Versão do contrato | Valor fechado `domain-ast/1`; desconhecido falha `ast.version` antes do reuso |
| `kind` | Papel estrutural do nó | Conjunto fechado: `literal`, `ref`, `operation`, `group`; novo valor exige projeções e avaliador |
| `type` | Operação quando `kind = operation` | Conjunto fechado por domínio; desconhecido falha `ast.exhaustive` |
| `operands` | Filhos do nó | Lista ordenada de nós; ordem participa da assinatura |
| `metadata.ref` | Proveniência normativa do nó | Referência versionada a lei, decreto ou regra; não substitui `SemanticNode` em dado com significado |
| `policy` | Política selada com a qual a decisão foi tomada | `sealPolicyId`, `actorHash`, `roundStrategy` fechado, `context`, `timezone`; viaja na trilha |
| `result` | Resultado exato da avaliação | Número exato ou valor determinístico; nunca recalculado no replay |
| `signature` | Selo da árvore canônica, resultado e política | Recalculado em `seal`; divergência falha `ast.signature` no `hydrate` |

Um nó com `metadata.ref` carrega a norma no próprio dado: a referência sobrevive ao replay mesmo
quando o sistema que a publicou muda de endereço. O ator da auditoria é `actorHash` sob política
selada, não campo de projeção pública.

## 2. Pipeline obrigatório

| Estágio | Papel | Regra verificável | Contraexemplo | Comando de prova |
|---|---|---|---|---|
| Política no root | `sealPolicyId`, `actorHash`, `roundStrategy` fechado, idioma, fuso | Injeta valor de configuração selado; nenhum literal de política no caso de uso | `SALT` global mascara a política usada na decisão | `repo verify module=X` falha se política aparece como literal fora do root |
| Builder | Acumula passos nomeados em ordem explícita | Possuído pelo root; `build()` valida schema e congela | Estado inválido avança até o I/O | `repo test module=X --grep build` com fake que falha se chamado |
| Nó selado | `literal`, `ref`, `operation`, `group` com os campos do schema | Imutável após `seal()`; sem laço, estado mutável ou I/O | `add`/`remove` depois do selo muda a assinatura sem nova versão | Teste de mutação falha `ast.signature` |
| Walker único | Um `walk()` da árvore para todas as saídas | Nó novo sem projeção falha exaustividade | Um percurso por saída reconstrói a regra | Teste com `kind` novo falha `ast.exhaustive` |
| Registro de projeções | `semantic`, valor, explicação, verbalização, auditoria, CSV, telemetria, golden | Produto cartesiano de projetores × `kind`/`type`; `semantic` é base | Projeção paralela de acessibilidade cria "modo acessível" divergente | `repo test module=X --grep projections` cobre a matriz inteira |
| Trilha | AST + resultado + política + assinatura em `trace` | Append-only; cada selo produz nova assinatura | Evento duplicado por reemissão | Teste de dupla emissão prova um único `event_id` |
| Reidratação | `hydrate(trace)` + `checkPolicy` no root de replay | `hydrate` verifica assinatura e schema; `checkPolicy` compara política selada com a corrente | Política corrente recalcula o passado | `repo replay module=X trace=<id>` falha `policy.mismatch` quando divergem |

Os erros da AST formam conjunto fechado: `ast.signature` (assinatura inválida no `hydrate`),
`ast.version` (schema desconhecido no `hydrate`), `ast.exhaustive` (projetor ou avaliador ausente),
`schema.invalid` (traço malformado antes da verificação de assinatura: estratégia, política, AST ou
assinatura ausentes ou fora do conjunto fechado)
e `policy.mismatch` (divergência detectada por `checkPolicy` no root de replay). Cada um carrega
`code`, `message` e `reproduce`.

## 3. Selo, replay e anti-exemplo corrigido

| Forma proibida | Forma canônica | Mecanismo de correção | Prova |
|---|---|---|---|
| `SALT` literal global | `sealPolicyId`: identificador público da política selada na trilha | Política viaja com a decisão; nada é lido de variável de ambiente no replay | `policy.mismatch` quando a política corrente diverge da selada |
| `calc_token` com ator em claro | `actorHash` sob política selada | Ator vira hash não reversível; PII não entra em URL, log ou golden | `repo verify` com `secrets.absent`; golden não contém identificador |
| Projeção paralela de acessibilidade à saída de valor | `semantic` como projeção de primeira classe, verbalização derivada dela | Uma verdade estruturada, saídas equivalentes; nenhum "modo acessível" separado | Teste de equivalência de meios com a mesma AST selada |
| `roundStrategy` não validado | Conjunto fechado de estratégias validado no `build()` | Estratégia desconhecida falha antes de I/O com erro estruturado | Teste de valor inválido falha com `code` e `reproduce` |
| `hydrate(trace, policy)` com política do chamador | `hydrate(trace)` lê a política selada na trilha | Fonte única de verdade; `checkPolicy` no root compara com a corrente | Assinatura da função não aceita parâmetro de política |
| Rastro rico publicado | `CompactTrace` e projeção `scalar\|null` sem PII | Allowlist de campos em saídas públicas; auditoria separada | Teste com `value_echoed:false` e nenhum PII no CSV |
| `commit()` como sinônimo de selo | `seal()` produz assinatura; commit é estágio de persistência condicional | Vocabulário separado: selar é contrato, commit é efeito | `repo verify` rejeita `commit()` no avaliador |
| `JSON.parse(trace)` para ler política | Leitura via `hydrate`, que valida assinatura e schema | Nenhum campo de política lido por caminho direto | Gate de estrutura aponta leitura direta |

Telemetria e auditoria são **projeções da trilha selada**, não portas adicionais. Ambas derivam de
um único dado, com saída `scalar|null` e PII bloqueado; viram costura nomeada só com troca, fake ou
falha real e ADR ligada ao diff. Redação ocorre antes da primeira projeção.

## 4. Exaustividade e manifesto

Exaustividade não é contagem de operadores contra avaliadores: é o produto cartesiano entre todos
os projetores registrados e todos os `kind`/`type` da AST. Um `kind` novo exige que cada projetor
tenha resposta; se isso vira mudança transversal cara, a forma da árvore está errada e a decisão de
forma volta ao contrato com ADR.

O manifesto declara quatro blocos quando a AST entra:

| Bloco | Conteúdo | Pergunta que responde | Prova |
|---|---|---|---|
| `ast` | `schema: domain-ast/1`, conjunto fechado de `kind`/`type` | Que forma pode ser selada? | `ast.version` e `ast.exhaustive` |
| `policy` | `sealPolicyId`, `roundStrategy`, `timezone`, `actorHash` | Com que política a decisão foi tomada? | `policy.mismatch` no replay |
| `projections` | Nomes, saídas e restrição de PII por projetor | Que verdades derivam da mesma árvore? | Matriz projetores × `kind`/`type` no golden |
| `replay` | `hydrate`, `checkPolicy`, relógio e id injetados | A decisão reabre idêntica? | `repo replay module=X trace=<id>` |

## 5. Quando usar e quando não usar

| Sinal | Uso | Gatilho medido | Custo | Quando sai |
|---|---|---|---|---|
| Cálculo com arredondamento normativo | Sim | Exatidão e explicação são requisito do contrato | Schema, avaliador, golden exato | Regra vira valor único sem referência |
| Regra legal com `metadata.ref` | Sim | Referência deve sobreviver ao replay | Proveniência versionada no nó | Referência some do contrato por decisão registrada |
| Auditoria com registro posterior | Sim | Decisão precisa ser reaberta com política selada | Trilha append-only e `CompactTrace` | Auditoria convencional basta, com ADR |
| Várias saídas da mesma construção | Sim | Duas ou mais projeções divergiriam sem AST | Walker, registro de projeções e teste de exaustividade | Uma saída única: retorno direto |
| Decisão binária simples | Só se precisar explicar ou auditar | Nenhum dos gatilhos acima | Cerimônia sem informação nova | Fábrica + root |
| CRUD de formulário | Não | Sem regra explicável | Builder com `build()` basta | N/A |
| Listagem ou consulta sem regra | Não | Árvore sem conteúdo explicável | Leitura e projeção sem conteúdo | N/A |

A AST não substitui modelagem de domínio: invariante complexa continua nomeada e testada no caso de
uso. Ela também não concede selo de universalidade nem de segurança; a verbalização e a fronteira
de PII são propriedades construídas no contrato e no gerador. A prova mínima cobre assinatura,
adulteração, dupla emissão, `policy.mismatch`, `ast.version` e `pipeline.terminal` no mesmo
golden.

## 6. Relação com os demais capítulos

O builder que produz a AST é descrito em [09-padroes-criacionais.md](09-padroes-criacionais.md); a
árvore como forma estrutural, em [10-padroes-estruturais.md](10-padroes-estruturais.md); o walker
exaustivo, em [11-padroes-comportamentais.md](11-padroes-comportamentais.md); o despacho que sela a
trilha e emite eventos, em [13-despacho-por-dado.md](13-despacho-por-dado.md). Golden, segredos e
gate de conteúdo são detalhados em [14-implementacao.md](14-implementacao.md).

---

[11 — Padrões comportamentais](11-padroes-comportamentais.md) · [13 — Despacho por dado](13-despacho-por-dado.md) · [14 — Implementação](14-implementacao.md)
