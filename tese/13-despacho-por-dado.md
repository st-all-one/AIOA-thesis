# 13 — Despacho por dado

O runtime não decide qual algoritmo usar: ele **despacha dados**. O nome unificado do mecanismo é
**registro de funções**; Bridge, Strategy, projeção e o nome histórico `strategies` não são quatro
conceitos para a mesma coisa.

A variação entra como tabela quando há critério medido: mais de uma operação no módulo, política
explicável com auditoria, integração entre módulos ou pipeline de guardas com ordem observável.
CRUD direto permanece como função nomeada; o kernel é **opt-in**, não obrigação universal.

A forma comparada em cinco linguagens está em
[04-despacho-por-dado.md](exemplos/comparativos/04-despacho-por-dado.md); a emissão e a projeção
derivada, em [05-evento-e-projecao.md](exemplos/comparativos/05-evento-e-projecao.md).

## 1. Quatro tabelas canônicas

| Tabela | Conteúdo | Pergunta que responde | Papel | O que substitui | Orçamento padrão |
|---|---|---|---|---|---|
| `operations` | `id → {input, validate, execute, error, terminal}`; quando há AST, declara `ast`, `policy`, `projections`, `replay` | O que posso pedir, com que limite e com que forma de decisão? | Nomeia a operação e seus limites; **não autoriza efeito** | Command e Interpreter | 8 entradas; acima disso, ADR ligada ao diff |
| `adapters` | `porta → implementação`, escolhida no composition root, com `seam` de troca, fake ou falha | Quem fala com o mundo por esta fronteira? | Declara capacidade mínima; o destino autoriza por requisição | Fábrica por adaptador e injeção mágica | 3 entradas; acima disso, ADR |
| `policies` | Regras puras por operação, sem I/O | Como o algoritmo varia sem mudar o caso de uso? | Registro de funções puras; nome histórico: `strategies` | Strategy como classe e `setStrategy()` | 4 variantes por operação; acima disso, ADR |
| `events` | `schema: event/1`, emissor, `listeners`, `order` | Quem fica sabendo do fato, e em que ordem? | Contrato de fato passado; mensagem é dado, destino autoriza | Observer com `subscribe()` e Mediator objeto-deus | 6 listeners; acima disso, ADR |

`edge.in` e `edge.out` complementam as quatro tabelas com a **sequência** declarada de guardas,
validação, auditoria e telemetria, aplicada no entrypoint. Não são quinta tabela: o nome histórico
`edge` designava tabela no vocabulário antigo; a forma canônica é sequência. Guarda que muda
contrato ou gate muda o manifesto e o diff, não só uma chave de configuração.

Orçamento é contrato: exceder qualquer linha exige ADR ligada ao diff com gatilho medido, custo de
descoberta antes/depois e alternativa descartada. Sem gatilho, a entrada extra é cerimônia.

## 2. Um único `run()` em cinco passos

O pseudo-código canônico, agnóstico de linguagem, descreve o contrato de execução. As funções são
internas ao núcleo; nenhuma delas autoriza efeito.

| Passo | Operação | Falha |
|---|---|---|
| 1 | Resolver `spec = operations[op.id]` no registro de funções | Ausente: erro `unmatched.error`, código observável `unmatched.operation` |
| 2 | Aplicar `edge.in` na ordem do manifesto; último passo é terminal | Cadeia sem resposta: `pipeline.terminal` em `repo verify`, nunca em produção |
| 3 | Validar `prepared` pelo schema; avaliador `policies[spec.id]` aplicado a `prepared` com `ctx` | Schema inválido: erro estruturado antes de I/O |
| 4 | `trace = seal(avaliado.ast, avaliado.result, ctx.policy, ctx.relógio, ctx.id)` | Assinatura inválida: `ast.signature`; schema desconhecido: `ast.version` |
| 5 | Aplicar `edge.out`; emitir `events` na ordem declarada | `event_id = trace.signature` com trilha; sem trilha, `sha256(canonical(op.id + input))` |
| Devolver | `{resultado, trace}` | Nenhuma ação padrão em nenhum passo |


| Passo | Entrada | Saída | Falha | Erro acionável |
|---|---|---|---|---|
| 1 | `op.id` do comando serializado `schema: command/1` | Especificação da operação | Operação ausente | `unmatched.operation` com nome canônico, opções válidas, `reproduce`, `retryable: false` |
| 2 | Input cru e sequência `edge.in` | Input preparado | Cadeia sem terminal | `pipeline.terminal` no manifesto, detectado por `repo verify` |
| 3 | Input preparado e política selada | AST avaliada e resultado | Schema inválido | Envelope com `code`, `message`, `reproduce`, `hint?`, `retryable?`, antes de I/O |
| 4 | AST, resultado, política, relógio e id injetados | Trilha selada | Assinatura ou versão inválida | `ast.signature` ou `ast.version` no `hydrate` |
| 5 | Trilha e eventos declarados | Efeitos na ordem declarada | Emissor, listener ou ordem ausente | Erro de manifesto em `repo verify` |

O registro é único: a mesma tabela `operations` alimenta o `ctx`, o comando de prova, o golden e o
despacho. Nenhum `if` de opção escolhe implementação dentro do caso de uso; nenhuma varredura
global acontece sem `--all`. O `hydrate` lê a política selada na trilha; `checkPolicy` no root de
replay compara com a política corrente e falha `policy.mismatch` na divergência. Nunca existe
evento duplicado: a chave deriva da assinatura da trilha ou do hash canônico da entrada.

## 3. Fail-loud e eventos declarados

`unmatched.error` é a classe normativa; `unmatched.operation` é o código observável nos exemplos e
no envelope. A mensagem usa o nome canônico por extenso, lista as opções válidas em linguagem direta,
fornece `reproduce` e declara `retryable: false`. Não existe fallback silencioso, operação implícita
nem alias não declarado. **`unmatched` não é ação padrão**: nenhuma operação é executada "por
segurança" quando o nome não é reconhecido. A forma completa do erro está em
[04-contrato-e-cli.md](04-contrato-e-cli.md).

Todo evento é contrato: `schema: event/1`, emissor referenciado, `listeners` e `order` declarados.
Todo listener referencia um `operation.id` existente. Evento órfão, listener fora de `events:` e
"comando passivo-agressivo" — uma intenção de mudança disfarçada de fato passado — falham com erro
estruturado. A ordem de execução é parte da prova, não detalhe de framework. `dispatch.declared`,
nome histórico de gate, está fundido em `dispatch.fail_loud`: um único código para operação
ausente.

A chave de idempotência é `event_id = trace.signature` quando há trilha; sem trilha,
`event_id = sha256(canonical(op.id + input))`. Reemissão não gera segundo efeito. Outbox e broker só
entram com ADR ligada ao diff; não são forma padrão.

## 4. Kernel opt-in e gatilho medido

O kernel de despacho não é obrigatório em toda operação. CRUD trivial permanece como função
nomeada com teste do caso de uso; uma lista de leitura não precisa de quatro tabelas nem de trilha
assinada. O kernel entra quando há variação real com critério observável.

| Sinal medido | Kernel | Custo evitado ou pago | Motivo |
|---|---|---|---|
| Mais de uma operação no módulo com escolha repetida | Sim | Substitui classes e decisão repetida | Tabela única no `ctx` |
| Política explicável com auditoria | Sim | Selo e trilha já estão no caminho | `event_id` e `policy.mismatch` vêm da trilha |
| Integração entre vários módulos | Sim | Substitui importações cruzadas | Listeners declarados e registro de funções |
| Pipeline de guardas, cache e auditoria com ordem observável | Sim | Ordem explícita e terminal | `edge.in/out` como sequência |
| CRUD simples e estável | Não | Função direta é mais barata | Nenhuma variação para despachar |
| Domínio com invariante complexa | Kernel mais domínio rico | Dado não substitui modelagem da invariante | Invariante nomeada e testada |
| Serviço externo instável | Kernel mais porta com ADR | Variação real exige evidência de troca ou falha | `seam` nomeado |

O gatilho medido é o que separa adoção de cerimônia: sem variação contada, o kernel sai no teste de
remoção. Com variação acima do orçamento de entradas por tabela, a ADR é obrigatória e ligada ao
diff.

## 5. Limites do mecanismo

Manifesto pode virar configuração-deus; tabelas podem ficar desatualizadas; a indireção custa uma
linha extra para achar o handler. Os contratos são o orçamento de variações por tabela, `index.fresh`,
o `ctx` com `op.id → handler` e a checagem de exaustividade. Cada contra vira condição de saída:

| Risco | Sinal | Saída |
|---|---|---|
| Configuração-deus | Tabela acima do orçamento sem ADR | Dividir por módulo com dono ou rejeitar entrada |
| Tabela desatualizada | `index.fresh` falha | Regenerar índice; não editar derivado à mão |
| Indireção sem ganho | Remover registro não muda diff, erro ou voltas | Teste de remoção elimina o mecanismo |
| Exaustividade dependente de gate | `ast.exhaustive` não cobre matriz de projeções | Corrigir a checagem ou retirar a afirmação |
| CRUD com kernel | Operação estável sem variação | Função direta |
| Parsing perigoso | Texto recuperado vira comando | Toda entrada é dado; comando só é reconhecido por nome canônico e schema |

Se remover o gate não mudar o comportamento do agente, o gate sai — o teste de remoção em
[05-ciclo-de-decisao.md](05-ciclo-de-decisao.md) vale aqui.

O despacho não autoriza nada por si: nenhuma ferramenta aberta aparece no registro de funções, o
destino autoriza o efeito a cada requisição e operações consequentes exigem nome explícito e
confirmação. A fronteira de confiança está em [07-confianca.md](07-confianca.md).

---

[12 — Construção como AST](12-construcao-como-ast.md) · [14 — Implementação](14-implementacao.md) · [19 — Catálogo de gates](19-catalogo-de-gates.md)
