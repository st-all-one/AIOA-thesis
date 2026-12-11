# 01 — Tese

## 1. Tokens por decisão correta

A métrica-modelo não é o tamanho bruto do prompt. É o custo de contexto por decisão correta, observado por instrumentação: `tokens_to_first_correct_edit` é o número de bytes/tokens entregues até a primeira edição que passa `repo verify module=X`; `discovery_time` é o tempo até o agente nomear entrada, operação, prova, comando e dono; `verification_latency` é o tempo até o gate que prova a edição. A razão principal é `tokens_to_first_correct_edit` dividida pelo número de decisões corretas no mesmo lote de tarefas. As três são sinais componentes, não metas isoladas: otimizar `discovery_time` cortando o contrato aumenta as voltas e piora a razão.

`medicoes.jsonl` mede sinais componentes das implementações — bytes de `MODULE.md`, tempo de teste e verificação, contagens derivadas do runner. Não contém tokens por decisão nem taxa de acerto e, portanto, não é evidência da razão completa; instrumentação de agente separada é necessária ([21 — Medição do agente](21-medicao-do-agente.md)). Um pacote de 2.000 tokens com contrato e teste corretos custa menos que um pacote de 300 tokens ambíguo que exige três voltas. Cada volta gasta contexto e adiciona risco de divergência; a conta aparece em `tokens_to_first_correct_edit`, não no primeiro `ctx`.

**Quatro diferenças entre humano e agente.** Nenhuma é defeito moral do agente; todas são condições de projeto:

| Humano | Agente em contexto limpo | Consequência arquitetural |
|---|---|---|
| Pergunta ao colega quando falta informação | Não pergunta: preenche a lacuna com palpite plausível | Contrato precisa responder sozinho; `MODULE.md` é a única fonte |
| Infere intenção de história compartilhada | Não infere intenção não escrita | Regra e exclusão precisam estar no diff, não no oral |
| Tolera feedback serial e volta depois | Cada volta consome janela e aumenta divergência | Feedback rápido com erro estruturado e `reproduce` |
| Pode olhar ao redor informalmente | Depende de caminhos explícitos | Índice gerado, token canônico e busca exata antes da semântica |

Localidade, nome único e verificação rápida ajudam aos dois. Metadado legível por máquina, comando determinístico e erro com próximo passo são críticos para o agente. A quarta linha funda a exigência de índice: sem ele, o agente precisa de uma conversa que não existe.

O resultado gerado é julgado também pelo segundo pilar. Se a decisão exclui leitor, integrador, operador ou pessoa que usa tecnologia assistiva, o resultado não está pronto; ajusta-se contrato e gerador, não relatório final.

## 2. Os três custos

| Custo | Pergunta | Mecanismo que paga | Antes → depois | Gatilho de adoção | Quando não paga | Erro emitido |
|---|---|---|---|---|---|---|
| **Descoberta** | Onde está? | Token canônico em AST, contrato, rota, tabela, evento, teste, CLI e rótulo; manifesto com entrada, contrato, dados e comandos; índice por símbolo, rota, tabela e permissão; busca exata antes da semântica | Abrir o repo inteiro → abrir o pacote do módulo e responder em poucos arquivos | Mesmo conceito aparece com segundo nome, ou agente abre mais que cinco arquivos | Módulo único, sem consumidor externo e com um arquivo só: índice é custo sem ganho | `token.unique` com par `(id, token)` e dono |
| **Decisão** | Qual é o jeito certo? | Um caminho de ouro por tipo de mudança, gerador, contrato explícito, regras negativas, exemplos funcionais e ADR com alternativas descartadas | Duas formas corretas e escolha errada → uma forma gerada e uma exceção registrada | Segunda implementação da mesma operação, ou divergência observada entre agentes | Variedade real de domínio sem padrão repetido: forçar caminho único congela erro | `gen.only_path` ou `verify.only_gate` |
| **Verificação** | Como sei que ficou certo? | Teste por módulo, nomes comportamentais, tipos e schemas, architecture tests, erro estruturado com arquivo/linha/código/dica, sandbox com banco descartável e fixtures determinísticas | Suíte longa e exame manual → loop do módulo em segundos e gate final em < 60 s | Gate fraco exame humano, ou `verify` falha com flake | Mudança puramente documental sem contrato nem produto: gate adicional é cerimônia | `test.located`, `determinism.injected`, `errors.structured` |

Contraexemplo de decisão. Dois módulos oferecem `cancel` e `cancel_invoice` para a mesma operação; o contrato publica o primeiro e o teste nomeia o segundo. O agente escolhe o nome do teste e integra contra um símbolo que não existe no contrato. A regra de decisão é eliminar uma das formas no gerador e registrar a escolha, não escrever uma recomendação em prosa. Exemplo funcional executável vale mais que especificação abstrata: o comando de prova elimina a ambiguidade que a frase deixaria.

Contraexemplo de verificação. Teste `test_o_k` passa com comportamento errado; teste nomeado `reemissao_nao_cobra_segunda_vez` falha antes do efeito. Nomes comportamentais são especificação, não checklist. Sandbox impede que o efeito real seja usado como fixture: banco descartável, fixtures fixas e operações destrutivas explícitas. Segredo real nunca entra no ambiente de edição ([07 — Invariante de confiança](07-confianca.md)).

## 3. O teste do agente sem memória

Abra um módulo em contexto limpo, sem histórico e com `repo ctx module=X --brief`. O agente deve responder **oito** perguntas em no máximo cinco arquivos:

1. qual é a entrada pública;
2. qual é a operação principal;
3. onde ficam os testes;
4. qual comando verifica;
5. de quem o módulo depende;
6. por quais meios a mesma verdade pode ser percebida, operada, compreendida e verificada;
7. quem é excluído por esta decisão, nesta camada, para esta população;
8. qual é a fronteira de confiança: o que é dado e o que pode virar autoridade, quem valida o efeito antes dele acontecer e de onde vieram prompt, ferramenta e dependência.

Falha em qualquer uma impede o módulo de ser pronto. A sexta proíbe modo de uso paralelo: teclado, ponteiro, voz e CLI projetam a mesma `operations`. A sétima exige população nomeada e resposta executada no contrato e no gerador. A oitava é fronteira de confiança, não terceiro pilar: pergunta se o próprio contrato separa honestamente dado de autoridade e intenção de efeito. Sem ela, o teste verificaria conveniência de leitura e deixaria passar um módulo no qual `SemanticNode.value` decide destino de efeito consequente.

Decisão registrada. As oito perguntas são o critério canônico e viajam juntas; a alternativa descartada é fundir autoridade na pergunta de exclusão, que produziria resposta curta e perderia a distinção entre "quem fica de fora" e "quem pode agir". O glossário usa a mesma lista ([17 — Glossário](17-glossario.md)).

Um caso de uso, seu teste e seu contrato cabem juntos em uma janela de contexto. Isso não impõe arquivos minúsculos por dogma: impõe que a **unidade de mudança** seja compreendida de uma vez. O teto é operacional: cinco arquivos e 12.288 bytes de `ctx --brief` por módulo, com `--full-content` opt-in ([00 — Resumo executivo](00-resumo-executivo.md)).

| Regra | Consequência verificável |
|---|---|
| Um caso de uso por arquivo, nomeado por verbo | A intenção é encontrada sem abrir a implementação |
| No máximo 8 entradas, acima disso ADR | `operations` cabe no pacote e o registro de funções não vira config-deus |
| Teste colocalizado com o caso de uso | A prova é descoberta no mesmo pacote |
| Metadado em `MODULE.md`, nunca em arquivo de código | Nenhum cabeçalho de papel competindo com a implementação; código começa pela implementação |
| Resumo no `MODULE.md` | A primeira leitura responde entrada, operação, prova e dono |

`ctx` ordena a saída em passo fixo — `MODULE.md`, contrato, caso de uso, teste, regra pura, receita aplicável, comando — respeita o teto e declara o que foi cortado e quais populações ou meios ficaram fora. `--brief` é o default; reduz custo, nunca informação necessária a teclado, leitor de tela, contraste ou escala de texto. Golden nunca entra em `ctx`: saídas grandes viram `sha256` mais seed ou fixture. Se a unidade exige dez arquivos antes da primeira linha, ela é grande demais para edição segura; migração acontece como codemod sobre uma fronteira por vez, não como reescrita do repositório.

## 4. Paralelismo por módulo

O módulo é a unidade natural de paralelismo: um agente por módulo evita conflito de arquivos e sobreposição de contexto. Contratos estáveis permitem trabalho simultâneo sem conversa prévia. O ponto de coordenação é pequeno — índice, registro de funções e `invariants[]` — e mudanças nele são serializadas e mais exigentes em prova.

Protocolo de mudança de contrato:

| Passo | Ação | Gate |
|---|---|---|
| 1 | Declarar mudança de superfície com versão e dono em `MODULE.md` | `manifest.valid` |
| 2 | Atualizar índice e contrato publicado antes de tocar em casos de uso | `index.fresh`, `surface.exports` |
| 3 | Avisar consumidores por diff, não por conversa | `boundary.imports` |
| 4 | Rodar `repo verify module=X --strict` no módulo e em cada consumidor | `commands.live` |
| 5 | Registrar ADR quando a mudança altera meio, idioma, ordem de foco ou autoridade | Decisão ligada ao diff |

Fronteira é propriedade, e propriedade permite paralelismo. Todo módulo com paralelismo por contrato
deve também responder à pergunta de exclusão em cada camada tocada; a razão agregada em lote e o
custo até primeira edição correta são instrumentos do mesmo resultado, não metas concorrentes
([02 — Princípios de forma](02-principios.md), [21 — Medição do agente](21-medicao-do-agente.md)).

---

[02 — Princípios de forma](02-principios.md) · [03 — Modelo de módulo](03-modelo-de-modulo.md) · [05 — Ciclo de decisão](05-ciclo-de-decisao.md)
