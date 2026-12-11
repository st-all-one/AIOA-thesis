# 11 — Padrões comportamentais

Comportamento na tese precisa aparecer no contrato, na ordem de execução e na trilha. O que muda
deve mudar no diff. A variação não vira classe, herança ou assinatura escondida: vira entrada de
tabela ligada pelo composition root a uma função pura.

O ranking segue o custo de contexto medido em três sinais: arquivos abertos para entender a
variação, voltas até verde e tipos no caminho da escolha. Chain, Command e estratégia como dado
vêm primeiro porque substituem decisão espalhada por uma entrada declarada. Visitor e Interpreter
vêm depois porque só pagam quando há árvore e várias saídas. Memento vem por último e estreito.

## 1. Matriz dos padrões

| Padrão | Gatilho medido | Custo pago | Mecanismo canônico | Contraexemplo | Consequência | Comando de prova | Quando sai |
|---|---|---|---|---|---|---|---|
| Chain | Guardas de entrada/saída, autorização ou cache com ordem observável | Uma sequência declarada e um passo terminal | `edge.in`/`edge.out` no manifesto, aplicados no entrypoint; cadeia que não responde falha loud | Cadeia engole o pedido sem resposta | Ausência de resposta vira sucesso; `pipeline.terminal` só aparece em produção | `repo verify module=X` rejeita cadeia sem terminal antes do deploy | Guarda única e estável: vira validação no caso de uso |
| Command | Operação precisa de descoberta, replay, fila ou confirmação | Um registro `operations` e serialização canônica | Comando serializável com `schema: command/1`, `{id,input,metadata}`; handler puro; replay reidrata o mesmo pedido | `execute()` muta receiver acoplado | Replay compara estado de objeto, não o pedido; fila perde a intenção | `repo replay module=X command=<id>` reproduz o mesmo golden em worker separado | Detalhe interno sem nome público e sem efeito consequente: chamada direta |
| Observer / evento | Consumidor real em outro módulo com ordem auditável | `event_id` derivado, `listeners` e `order` declarados | `events` com `schema: event/1`, emissor referenciado, `listeners`, `order`; listener referencia `operation.id` existente | Listener registrado em runtime, sem ordem; "evento" é comando disfarçado | Fluxo invisível e reemissão com segundo efeito | Teste de dupla emissão prova `event_id = trace.signature` e um único efeito | Consumidor único no mesmo módulo: chamada direta com nome |
| Strategy como política pura | Variação real — arredondamento, locale, serialização, regra normativa — com mais de uma implementação testada | Um registro de funções e orçamento explícito de variantes | Política escolhida no root a partir de `policies` e config selada; nenhum `setStrategy()` no caso de uso | Troca em runtime por objeto mutável | Mudança não aparece no diff nem na trilha | Teste troca a política e falha se o caso de uso a importa | Variante única: função direta no root; acima do orçamento, ADR ligada ao diff |
| State como conjunto fechado | Modos finitos e nomeados que precisam aparecer na trilha | Tabela de transições e validação no limite | Conjunto fechado como dado; transições são comandos nomeados com validação | Classe de estado com referência de volta ao contexto | Comportamento muda por troca de identidade, escondida do diff | Teste de transição inválida falha com `code` e `reproduce` antes do efeito | Modos não são finitos ou não aparecem na trilha: dado simples com validação |
| Visitor como walker exaustivo | Várias saídas sobre a mesma árvore com cobertura de tipos provável | Um `walk()` e tabela de projetores por `kind` | Percurso único sobre AST selada; registro de projeções com checagem de exaustividade; novo `kind` exige cobrir todos os projetores | Novo `kind` sem projetor, ou `accept()` com duplo despacho | Saídas divergem; custo de novo tipo é mudança transversal cara — sinal de que a forma da árvore está errada | Teste adiciona `kind` e falha `ast.exhaustive`; golden cobre matriz projetores × `kind`/`type` | Saída única: projeção vira retorno direto do avaliador |
| Interpreter | Expressão restrita precisa ser avaliada por várias saídas | Conjunto fechado de `kind`/`type` e avaliador único | Motor interno do avaliador da AST, confinado ao núcleo; sem laço, estado mutável ou I/O | Interpretador ganha laço, I/O ou comando de efeito | AST deixa de ser replayável; `hydrate` perde a garantia de pureza | Teste de novo `type` sem avaliador falha `ast.exhaustive`; replay é idêntico | Expressão vira programa com laço ou efeito: sai da AST e vira caso de uso com ADR |
| Mediator como registro de funções | Coordenação conhecida, limitada, com ponto único de descoberta | Registro por operação; nenhuma dependência cruzada importada | Tabelas declaradas e registro de funções no núcleo | Mediador vira objeto-deus com regra própria | Regra some do caso de uso e ninguém a dona | `repo verify` falha se caso de uso importa outro módulo | Coordenação some: registro vira chamada direta |
| Template Method como receita | Sequência estável remove decisão repetida em tarefa recorrente | Pipeline composto no root | Receita curta que referencia comandos reais; nenhuma herança de algoritmo | Esqueleto abstrato com override invisível | Hierarquia sem contrato; diff não mostra a etapa alterada | `repo run op=<id>` executa a receita e o golden lista as etapas | Sequência muda por caso: vira dado `edge.in/out` declarado |
| Memento como trilha | Decisão pode ser auditada, revisada ou reexecutada | `CompactTrace` estreito: AST, resultado, política selada, assinatura, sem ator em claro | `hydrate(trace)` lê política e assinatura da trilha; sem trilha, `event_id = sha256(canonical(op.id + input))` | Snapshot amplo com PII ou ator em claro | Vazamento em saída pública e proibição de auditoria segura | Teste de dupla emissão e `policy.mismatch` no root de replay | Decisão não precisa ser reaberta: valor simples e teste do caso de uso |

## 2. Regras de despacho

| Regra | Mecanismo | Contraexemplo | Consequência | Comando de prova |
|---|---|---|---|---|
| Operação ausente falha com `unmatched.error` | `unmatched.operation` é o código observável nos exemplos; a classe normativa é `unmatched.error`; mensagem lista operações válidas em nome canônico | Alias não declarado cai em ação padrão | Operação errada executa sem erro; ninguém descobre pelo texto | `repo run op=desconhecida` imprime `unmatched.operation` com `reproduce` e `retryable: false` |
| Cadeia sem passo terminal é erro de manifesto | `pipeline.terminal` emitido em `repo verify` | Cadeia engole pedido em produção | Ausência de resposta parece sucesso | `repo verify module=X` falha antes do deploy |
| Evento sem emissor, listener ou ordem é erro de manifesto | `events` declarado com `schema: event/1` | Comando passivo-agressivo disfarçado de fato | Autoria e posição ausentes da prova | `repo verify module=X` aponta o evento órfão |
| Toda variação com critério entra como tabela | `policies`/`adapters` escolhidos no root | `if` de opção dentro do caso de uso | Escolha some do diff e da trilha | `repo ctx module=X` mostra `op.id → política` |
| Comando é dado, não invoker acoplado | `schema: command/1` serializável | Replay depende de receiver mutável | Golden diverge entre worker e processo original | `repo replay` com o mesmo comando em outro processo |
| `dispatch.declared` fundido em `dispatch.fail_loud` | Nenhum gate órfão com nome histórico | Dois códigos para a mesma falha | Erro acionável vira disputa de vocabulário | `repo verify` emite um único código para operação ausente |

## 3. O que não entra

| Forma recusada | Falha observada | Substituto |
|---|---|---|
| `subscribe()` dentro do sujeito | Listener invisível e ordem implícita aumentam descoberta | `events` declarado no manifesto |
| Cadeia que engole o pedido | Quebra fail-loud e transforma ausência de resposta em sucesso | Passo terminal obrigatório e `pipeline.terminal` |
| `setStrategy()` em runtime | Mudança de comportamento não aparece no diff nem na trilha | Política selada e registro de funções |
| Classe de estado com backreference | Esconde a transição e cria comportamento por troca de identidade | Conjunto fechado e transições como comandos |
| Herança de esqueleto de algoritmo | Cria override invisível e hierarquia sem contrato | Pipeline composto no root e receita executável |
| Visitor com `accept()` e estado acumulado | Duplo despacho e exaustividade cara | Walker único e projeções puras |
| Interpretador com laço, I/O ou estado mutável | AST perde replay e assinatura estável | Avaliador puro confinado à projeção |
| Memento amplo com ator em claro | PII em saída pública e golden instável | `CompactTrace` e `actorHash` sob política selada |

O mecanismo unificado está em [13-despacho-por-dado.md](13-despacho-por-dado.md): quatro tabelas,
um registro de funções e um único `run()`. A árvore percorrida por essas projeções está em
[12-construcao-como-ast.md](12-construcao-como-ast.md); a prova comparativa, em
[05-evento-e-projecao.md](exemplos/comparativos/05-evento-e-projecao.md).

---

[10 — Padrões estruturais](10-padroes-estruturais.md) · [12 — Construção como AST](12-construcao-como-ast.md) · [13 — Despacho por dado](13-despacho-por-dado.md)
