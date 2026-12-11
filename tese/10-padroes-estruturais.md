# 10 — Padrões estruturais

A estrutura da tese é uma árvore de dados com um único percurso, cercada por contratos. O
**Composite de dados imutável** dá a forma; o adaptador dá a borda; o contrato público dá o nome;
o registro de projeções dá as saídas. Hierarquia de classes não é mecanismo de estrutura aqui.

A ordem de aderência é Composite → Adapter → Proxy → Bridge → Facade → Decorator → Flyweight. O
critério é o custo de contexto: quantos arquivos o agente abre para encontrar a regra, quantas
voltas até verde e quantos tipos aparecem no caminho. O que exige menos leitura e mais prova vem
primeiro; o que exige hierarquia ou cache mutável vem por último e quase sempre sai.

## 1. Matriz dos padrões

| Padrão | Gatilho medido | Custo pago | Mecanismo canônico | Contraexemplo | Consequência | Comando de prova | Quando sai |
|---|---|---|---|---|---|---|---|
| Adapter | Troca, fake determinístico ou falha externa real observados | Uma porta, um adaptador gerado e um fake; persistência e telemetria só com `seam` nomeado e ADR | Porta declarada no manifesto, adaptador gerado no root, fake gerado da porta | Adaptador escrito à mão onde o manifesto declara a porta | Fonte dupla de verdade; troca não testada | `repo verify module=X` falha em `gen.only_path`; teste troca e injeta falha | Dependência estável, interna e sem simulação: chamada direta |
| Composite de dados | Partes, regras aninhadas ou várias saídas da mesma verdade | Um `seal()` e um `walk()`; nenhuma classe por tipo de nó | Tagged union imutável com `kind`, `type`, `operands`, `metadata`, `policy`, `result`, `signature`; `seal()` congela; `walk()` percorre; projeções derivadas | Nó acrescentado sem projeção correspondente | Explicação, valor e auditoria divergem porque cada saída reconstrói a regra | Teste adiciona `kind` novo sem projetor e falha `ast.exhaustive`; golden compara a árvore | Valor plano, sem parte-todo e sem explicação: estrutura sai |
| Decorator como projeção | Várias entregas — valor, explicação, `semantic`, auditoria, CSV, telemetria — de uma construção | Um registro de projeções testado por exaustividade | Projeção lê a AST selada; não vira tipo de nó nem porta; `semantic` é base das demais; telemetria/auditoria são `scalar\|null` sem PII | Projeção reconstrói a regra ou acrescenta campo de ator à saída pública | Duas verdades e vazamento de PII | `repo test module=X --grep projections` cobre produto cartesiano de projetores × `kind`/`type` | Saída única: projeção vira retorno do caso de uso |
| Facade como contrato | Outros módulos e agentes precisam entrar sem conhecer arquivos internos | Manifesto legível e índice gerado | Papel de contrato público no manifesto, `ctx` derivado do índice; comandos de prova no manifesto | Fachada concentra regra ou esconde dono | Segunda fonte de verdade; dono some do diff | `repo ctx module=X` mostra só contrato, caso de uso e prova; `index.fresh` verde | Contrato cresce para objeto-deus: dividir por operação com dono |
| Proxy como guarda | Política de acesso ou guarda operacional muda independentemente da regra | Guardas declarados em `edge.in`/`edge.out`, aplicados no entrypoint | Sequência ordenada de guardas com passo terminal; nenhuma ferramenta aberta no registro de funções | Guarda escondida no caso de uso | Autoridade some do diff; ordem depende de inicialização | `repo verify module=X` falha se guarda não declarada ou cadeia sem terminal | Guarda não muda em relação à regra: entra no próprio caso de uso |
| Bridge | Dois implementores reais e estáveis com contrato testado | Hierarquia de abstração + implementação | **Rejeitado como hierarquia**: variação vira registro de funções `chave → política/adaptador`, escolhida no root e declarada no manifesto | "Abstração" criada para implementação futura | Tipos extras sem nova decisão no diff | Teste de remoção: retirar a abstração não muda resultado | Segundo implementor aparece com evidência: vira duas funções registradas |
| Flyweight | Pressão de memória medida e valores compartilhados imutáveis | Cache e invalidação | **Rejeitado como padrão**: política, schema e símbolos são internados como dado no root; nenhum cache mutável cruza módulos | Cache mutável compartilhado entre módulos | Isolamento e determinismo quebrados | Suite paralela com dois módulos; nenhum estado compartilhado no golden | Ganho medido com valor imutável: internar como dado, não como padrão |

## 2. Distinções que sustentam a forma

| Distinção | Regra | Mecanismo de prova |
|---|---|---|
| Composite × Decorator | Composite compõe partes em um nó; Decorator acrescenta saída sobre um nó. Acessibilidade é projeção de primeira classe, não filho da árvore | `walk()` único; tabela de projeções não contém `kind` de acessibilidade |
| Adapter × Bridge | Adapter traduz uma borda; Bridge exige duas implementações reais. Sem a segunda, o mecanismo é registro de funções | `repo verify` conta implementores declarados |
| Facade × fachada-deus | Contrato público expõe operações nomeadas e comandos de prova; não concentra regra nem esconde dono | `repo ctx` lista operações e dono; regra permanece no caso de uso |
| Proxy × regra de negócio | Guarda controla efeito no entrypoint; regra permanece no caso de uso puro | Teste com guarda desligada falha no entrypoint, não na regra |
| Internamento × cache | Valor imutável internado no root é dado; cache mutável entre módulos quebra isolamento | Dois módulos em paralelo produzem golden distinto e estável |
| `edge.in/out` como sequência | São a ordem declarada do despacho, não quinta tabela do manifesto | `repo verify` rejeita `edge:` como tabela e valida a sequência |

## 3. Consequências verificáveis

Um nó novo sem projeção correspondente falha `ast.exhaustive`. Um adapter escrito à mão onde o
manifesto declara uma porta falha `gen.only_path`. Uma guarda aplicada fora do entrypoint falha a
checagem de efeito declarado. Um cache mutável compartilhado falha o teste de paralelismo. Nenhum
desses sinais depende de leitura de hierarquia: todos aparecem no manifesto, no índice gerado ou no
diff. A exaustividade é produto cartesiano entre projetores registrados e todos os `kind`/`type`,
não apenas uma checagem de operadores contra avaliadores.

A forma completa da árvore, do selo, das projeções e da trilha está em
[12-construcao-como-ast.md](12-construcao-como-ast.md). O despacho que liga contrato, guards e
eventos está em [13-despacho-por-dado.md](13-despacho-por-dado.md).

---

[09 — Padrões criacionais](09-padroes-criacionais.md) · [11 — Padrões comportamentais](11-padroes-comportamentais.md) · [12 — Construção como AST](12-construcao-como-ast.md)
