# 19 — Catálogo de gates

Este catálogo é a matriz fechada dos gates de `repo verify` e `./run.sh verify`. A ordem é parte do
contrato: falhas são acumuladas, não interrompem a execução no primeiro erro, e cada item traz
`id`, `status`, `file`, `line`, `hint` e `ms`
([04 — Contrato e CLI](04-contrato-e-cli.md), [14 — Implementação](14-implementacao.md)).
Nenhum ID de catálogo histórico entra em `verify` sem constar aqui; a decisão do corte está em
[18 — Decisões registradas](18-decisoes-registradas.md).

## 1. Como ler cada gate

| Coluna | Pergunta que responde |
|---|---|
| Sinal | O que muda no arquivo, no índice ou no diff quando a regra é violada |
| Arquivo/linha no erro | Onde o erro aponta; `file` e `line` são obrigatórios quando há origem localizável |
| Custo evitado | Volta, varredura, divergência, efeito indevido ou retrabalho que deixa de acontecer |
| População beneficiada | Quem deixa de ser excluído nesta camada — agente, integrador, operador ou pessoa que usa o produto |
| Comando de prova | Como observar o gate verde e a falha |
| Teste de remoção | O que muda quando o gate é desligado por um run isolado |

Gate que não muda diff, erro ou custo no teste de remoção sai da matriz. Gate de universalidade não
ganha valor ao virar checklist: a pergunta de exclusão precisa alterar contrato e gerador
([05 — Ciclo de decisão](05-ciclo-de-decisao.md), [06 — Universalidade](06-universalidade.md)).

## 2. Os 14 gates de base

| # | Gate | Sinal | Arquivo/linha no erro | Custo evitado | População beneficiada | Comando de prova | Teste de remoção |
|---|---|---|---|---|---|---|---|
| 1 | `manifest.valid` | `owner` ausente, chave obrigatória ausente, invariante não estruturada | `MODULE.md` na chave ausente | Agente para de inferir dono e volta a perguntar | Mantenedor, integrador, operador | `repo verify module=X` | Sem ele, manifesto sem dono passa e o comando de prova some do `ctx` |
| 2 | `token.unique` | Mesmo par `(id, token)` em dois donos; alias não declarado | `MODULE.md` no token duplicado | Busca por nome canônico deixa de ser ambígua | Quem lê em outro idioma, com leitor de tela ou sob carga cognitiva | `repo verify module=X`; `repo ctx module=X` | Sem ele, dois módulos respondem ao mesmo token e a decisão divergente só aparece em produção |
| 3 | `surface.exports` | Símbolo público fora do papel de contrato declarado | Arquivo de contrato na linha da exportação | Consumidor deixa de ler implementação alheia para descobrir a superfície | Integrador, mantenedor, agente em contexto limpo | `repo verify module=X` | Sem ele, export acidental vira contrato não declarado e a fronteira de propriedade some do diff |
| 4 | `boundary.imports` | Import direto entre módulos fora do contrato publicado | Arquivo de caso de uso na linha do import | Mudança interna deixa de propagar para outro módulo | Times que trabalham em paralelo; operador que precisa prever raio de explosão | `repo verify module=X` | Sem ele, acoplamento some do diff e a fronteira vira convenção oral |
| 5 | `boundary.data` | SQL ou ORM em tabela alheia | Arquivo adaptador na linha da consulta | Escrita em schema alheio deixa de corromper propriedade e jurisdição | Dono do dado, operador, pessoas sob residência fixada | `repo verify module=X` | Sem ele, leitura direta substitui contrato e o índice de dono perde efeito |
| 6 | `test.located` | Caso de uso sem teste declarado no manifesto/índice | Arquivo do caso de uso, quando ausente o teste | Prova deixa de ser descoberta no mesmo pacote | Agente, mantenedor, pessoa que depende do comportamento observado | `repo test module=X`; `repo verify module=X` | Sem ele, teste cerimonial em suíte distante passa e ninguém o encontra na unidade de mudança |
| 7 | `commands.live` | Comando do manifesto não resolve | `MODULE.md` na linha do comando | Erro deixa de aparecer só quando o operador digita o comando | Operador, agente que segue `reproduce` | `repo verify module=X`; executar cada `commands.*` | Sem ele, `reproduce` cita comando inexistente e a volta aumenta |
| 8 | `verify.only_gate` | Verde fora de `repo verify`; golden divergente sem decisão ligada ao diff | `MODULE.md` ou `golden/<módulo>/<verbo>.json` | Resultado deixa de depender de execução isolada | Quem precisa confiar em um único sinal de pronto | `./run.sh verify`; `repo verify module=X` | Sem ele, teste isolado é confundido com pronto e golden muda sem rastro |
| 9 | `ctx.always_verifies` | Saída de `ctx` sem comando de prova ou acima do orçamento | Envelope de `ctx`, campo `reason` | Pacote de contexto deixa de terminar sem como provar | Agente em contexto limpo, leitor com orçamento de atenção | `repo ctx module=X --brief` | Sem ele, `ctx` fica grande e o agente volta a varrer o repositório |
| 10 | `index.fresh` | Hash do índice diferente dos manifestos | `index.json` e `MODULE.md` | Decisão deixa de ser tomada a partir de índice desatualizado | Integrador, operador, leitor de tabela | `repo index --all --check`; `repo verify module=X` | Sem ele, token, comando e tabela mudam sem o índice acompanhar |
| 11 | `gen.only_path` | Arquivo gerado sem marcador, golden não normalizado ou sidecar ausente/divergente | Arquivo gerado no marcador; `golden/<verbo>.meta.json` | Derivado deixa de ser editado à mão e confundido com verdade | Mantenedor que compara hashes; operador que reproduz snapshot | `repo gen --check`; `./run.sh golden` | Sem ele, golden é editado diretamente e a divergência parece mudança de contrato |
| 12 | `determinism.injected` | `now()`, `rand()`, `new`, `resolve()`, `Instance()` ou SQL direto no caso de uso | Caso de uso na linha da chamada | Golden e trilha deixam de mudar entre execuções | Quem compara resultados, reexecuta replay ou integra em paralelo | `repo verify module=X`; `repo replay module=X trace=<id>` | Sem ele, teste passa uma vez e falha na próxima; raiz do caso de uso some no diff |
| 13 | `errors.structured` | Erro sem `code`, `message` ou `reproduce` | Ponto de emissão do erro | Agente deixa de voltar a explorar depois da falha | Operador, leitor de erro em outro idioma, usuário de leitor de tela | `repo run op=desconhecida --json 2>/dev/null` | Sem ele, erro diz "falhou" sem próximo passo e a mesma decisão é refeita |
| 14 | `dispatch.fail_loud` | Operação não declarada; pipeline sem passo terminal; evento sem emissor, listener ou ordem | Manifesto ou registro de funções na entrada ausente | Ação padrão silenciosa deixa de mascarar decisão não tomada | Integrador, operador, pessoa que depende de efeito previsível | `repo run op=desconhecida`; `repo verify module=X` | Sem ele, comando passivo-agressivo vira fato e cadeia engole pedido sem resposta |

**Reconciliação de `root.owned`.** `determinism.injected` é o gate 12 e permanece o 12. Ele inclui,
sem criar um décimo quinto gate de base, a proibição explícita de `new`, `resolve()` e
`Instance()` no papel de caso de uso: a escolha de implementação concreta pertence ao composition
root ([03 — Modelo de módulo](03-modelo-de-modulo.md),
[09 — Padrões criacionais](09-padroes-criacionais.md),
[14 — Implementação](14-implementacao.md)). O erro acionável é
`now()/rand()/SQL em <verbo> (papel caso de uso); injete a porta do dono; veja MODULE.md → "Não
fazer"`; a mesma dica cobre `new`, `resolve()` e `Instance()`. Não existe gate `root.owned` separado:
ele não acrescentaria sinal, erro, população nem custo observável ao gate 12.

A ordem dos gates não é substituível por uma lista alfabética: relatórios acumulados são
comparáveis entre módulos e linguagens porque o gate *n* é sempre o mesmo.

## 3. Gate condicional de conteúdo: `secrets.absent`

| Campo | Registro |
|---|---|
| Gatilho | Existe CLI e `golden/<módulo>/<verbo>.json` no módulo |
| Sinal | E-mail, ator ou PII; marcador de chave privada, bearer/API token, `password=` ou `secret=` com valor não redigido; caminho absoluto; timestamp gerado; UUID; no golden, no `ctx` ou no sidecar `.meta.json` |
| Arquivo/linha no erro | `file` e `key` do valor detectado; a dica nunca repete o valor |
| Custo evitado | Credencial real deixa de ser versionada, comparada em golden e redistribuída em relatório |
| População beneficiada | Operador, pessoa cuja identidade apareceria em log, integrador que reproduz o snapshot |
| Comando de prova | `repo verify module=X`; `./run.sh verify` com CLI e golden presentes |
| Teste de remoção | Injetar e-mail e token falsos em cópia do `.json` ou do `.meta.json`: com o gate ativo `verify` falha; desligado, os 14 de base permanecem verdes. A falha registra `value_echoed:false`. |

O gate casa padrões de valor, não nomes legítimos de domínio (`billing.invoice`, `contract_schema`,
`input_fingerprint`). Sidecar fora das oito chaves prescritas, `input_fingerprint` fora de
`^sha256:[0-9a-f]{64}$`, `generator` ou `marker` divergentes do literal do gerador também falham.
Ator em golden aparece só como rótulo curto fixo sob política selada; `event_id` é hash canônico,
não dado de pessoa ([07 — Invariante de confiança](07-confianca.md)).

## 4. Gates condicionais de superfície de produto

Estes três entram quando o módulo entrega interface a pessoas e o contrato publica `SemanticNode` e
projeções. Não são checklist de acessibilidade: medem propriedades do produto gerado, e a
amostragem com pessoas continua necessária
([06 — Universalidade](06-universalidade.md), [22 — Universalidade em produto](22-universalidade-em-produto.md)).

| Gate | Sinal | Arquivo/linha no erro | Custo evitado | População beneficiada | Comando de prova | Teste de remoção |
|---|---|---|---|---|---|---|
| `semantic.contract` | Nó com significado sem `id`, `name`, `nature`, `value`, `lang`; mídia sem `alternative`; estado representado só por cor, ícone ou posição; operação sem contrato de meio | Contrato público no nó; produto gerado no elemento | Decisão deixa de ser tomada no adaptador, onde não aparece no diff | Leitor de tela, teclado, ampliação, voz, pessoa em outro idioma | `./run.sh demo`; `repo verify module=X` | Sem ele, `aria-label` fora da ordem de foco passa e a operação existe só por ponteiro |
| `semantic.exhaustive` | `kind` novo sem projetor; projeção que reconstrói regra em vez de ler a AST selada; `summary`, `json`, `trace`, `visual`, `voice` ou `cli` divergentes de `semantic` | Registro de projeções na entrada ausente | Várias saídas deixam de divergir na primeira mudança de contrato | Integrador, operador que usa CLI, pessoa que usa voz ou visualização | `./run.sh demo` comparado entre projeções; `repo verify module=X` | Sem ele, nova saída é implementada sem contrato e a divergência só aparece no produto |
| `evidence.semantic` | Mudança de fronteira de uso sem evidência de amostragem: tarefa, participantes, tecnologia assistiva, divergência e decisão resultante ligadas ao diff | ADR ligada ao diff; registro de evidência referenciado | Achado de uso real deixa de ser tratado como relatório separado | Populações que usam NVDA, VoiceOver, TalkBack, Braille, teclado alternativo e ampliador | `repo verify module=X`; evidência citada na ADR do diff | Sem ele, gate fica verde e o produto continua excluindo quem a amostragem identificou |

`evidence.semantic` não substitui pessoas: ele exige que o achado volta ao contrato e ao gerador
quando muda a fronteira. A tese não prova uso real por todas as populações
([25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)).

## 5. Critério de entrada e saída

| Verificação | Resultado |
|---|---|
| O sinal muda quando a regra é violada? | Não: é opinião |
| O erro diz arquivo, linha e próximo passo? | Não: é ruído de contexto |
| Com o gate desligado, diff, erro ou custo mudam? | Não: é cerimônia; remova |
| Alguém deixa de ser excluído nesta camada? | Não: o gate prova forma, não resultado |
| Quem ganha poder com o gate, e o texto lido é dado ou autoridade? | Se o texto não mudar contrato ou permissão, é texto de segurança, não fronteira |

Um gate novo entra com cinco artefatos: sinal observável, erro acionável, população beneficiada,
teste de remoção e medição de linha de base. A sequência é sinal → gate barato → erro com próximo
passo → medição antes e depois ([02 — Princípios de forma](02-principios.md)). A decisão que cria o
gate é registrada em [18](18-decisoes-registradas.md) e viaja com o diff.

---

[04 — Contrato e CLI](04-contrato-e-cli.md) · [18 — Decisões registradas](18-decisoes-registradas.md) · [20 — CLI e operação](20-cli-e-operacao.md)
