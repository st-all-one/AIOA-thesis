# 00 — Resumo executivo

> A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar —
> **e converte disciplina em invariantes que falham antes do agente errar**. Co-igualmente, constrói
> o produto gerado para quem o usa: pergunta, em cada camada, quem é excluído. O que não pode ser
> observado é contexto; o que não pode ser checado é esperança; o que exclui pessoas não está pronto.
> Texto é dado, efeito é declarado e proveniência é verificável: confiança também é construção, não
> vigilância. Universal é horizonte, nunca selo; tecnologia assistiva continua necessária.

## 1. Definição operacional de ótimo

"Ótimo" não é superlativo retórico. Uma escolha é ótima, dentro de uma fronteira declarada, quando minimiza o custo de contexto para produzir uma decisão correta **sem** deslocar custo para quem lê, integra, opera ou usa o produto, e **sem** ampliar a superfície de efeito além do necessário. A definição tem quatro operandos e todos são verificáveis:

| Operando | Definição operacional | Comando de prova |
|---|---|---|
| Custo de contexto | Bytes entregues ao agente mais voltas até a primeira edição correta | `repo ctx module=X --brief --json` e contagem de voltas no mesmo lote de tarefas |
| Decisão correta | Edição que passa `repo verify module=X` sem mudar contrato não declarado | `repo verify module=X --strict` |
| População | Quem lê, integra, opera ou usa, nomeado por camada | Resposta escrita no diff e projetada em `SemanticNode` e `operations` |
| Superfície de efeito | Operações executáveis, destinos nomeados e capacidades por requisição | Registro de funções e `invariants[]` no manifesto |

Contraexemplo. Um pacote de 300 tokens que omite o contrato da operação parece mais barato na primeira leitura; o agente escolhe um nome plausível, relê três arquivos e edita duas vezes. O pacote de 2.000 tokens com contrato, teste e comando de prova produz a edição correta na primeira volta. Medir só o tamanho do primeiro pacote inverte a conclusão. Por isso a métrica-modelo é `tokens_to_first_correct_edit` combinada com `discovery_time` e `verification_latency` ([21 — Medição do agente](21-medicao-do-agente.md)); nenhuma das três é meta isolada e nenhuma é autorrelato.

Decisão registrada. Adota-se mínimo local dentro da fronteira declarada, não mínimo global: reduzir custo removendo a pergunta de exclusão ou a fronteira de autoridade é deslocar a conta, não pagá-la. A alternativa descartada é a otimização irrestrita de bytes, que falha no contraexemplo acima e em qualquer produto cuja saída dependa de meio único.

Independência de linguagem e framework é condição de portabilidade da verdade, não garantia de universalidade. A verdade estruturada sobrevive à troca de runtime; quem a usa continua podendo ficar de fora ([06 — Universalidade](06-universalidade.md)).

## 2. Os dois pilares

| Pilar | Sinal observável | Custo evitado (antes → depois) | Erro emitido quando falha | População beneficiada |
|---|---|---|---|---|
| Otimizado para IA/LLM | Arquivos abertos e voltas até a primeira edição correta | Varredura do repo e três voltas → contrato, teste e comando no mesmo pacote | `errors.structured` com `reproduce`, `hint` e próximo comando | Agente em contexto limpo; mantenedor sob carga cognitiva |
| Produto universal por construção | Operação com mais de um meio e `SemanticNode` completo | "Versão normal" mais adaptação posterior → uma verdade projetada em `visual`, `voice` e `cli` | `semantic.contract` com nó, campo e linha | Leitor, integrador, operador, pessoa que usa teclado, leitor de tela, contraste ou escala |

**Pilar 1 — caminho mais barato.** O mecanismo não é "documentar mais": é tornar a próxima ação correta descoberta por token canônico, decidida por contrato público e provada por teste colocalizado. O sinal que discrimina é a volta evitada. Contraexemplo de falha: dois nomes para o mesmo conceito em contrato e rótulo; o agente encontra o primeiro e integra contra o segundo, e `token.unique` falha com par `(id, token)` e dono. Consequência: o erro vira o próximo comando em vez de virar nova busca. Prova: `repo verify module=X --strict` com relatório acumulado.

**Pilar 2 — resultado utilizável.** A pergunta "quem é excluído por esta decisão, nesta camada, para esta população?" é feita antes da primeira edição e respondida no contrato e no gerador. Não é checklist, não é campo `a11y.capabilities`, não é projeção paralela. Contraexemplo de falha: botão com `aria-label` correto, porém fora da ordem de foco e com alvo de 20 px; quem navega por teclado não alcança a operação e quem usa ponteiro não a aciona com segurança. A resposta altera `SemanticNode`, `operations` e a ordem do documento, não um relatório final. Prova: `semantic.contract`, `semantic.exhaustive` e amostragem com tecnologia assistiva, conforme [06](06-universalidade.md).

Os dois pilares são co-iguais e são feitos na mesma decisão. Resultado correto que exclui quem o consome não está pronto; ganho de custo que retira informação necessária a teclado, leitor de tela ou escala de texto não é ganho.

## 3. Invariante de confiança

Segurança não é terceiro pilar, campo `security.*` nem projeção paralela. É a condição que impede o caminho barato de se tornar o caminho inseguro. A frase normativa é precisa: **contrato nomeia a operação; adaptador valida; sistema de destino autoriza por requisição.** Dizer que o contrato autoriza é erro de modelo: um contrato declarado confere vocabulário e forma, não poder sobre efeito.

| Fronteira | Regra | Erro quando violada | Comando de prova |
|---|---|---|---|
| Linguagem | Prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem de agente par são dados. Fora do conjunto fechado, falha explícita com opções válidas. | `unmatched.error` com código observável `unmatched.operation` e lista de operações | `repo verify module=X` com caso de entrada não casada |
| Efeito | O modelo não nomeia comando, caminho, credencial ou destino; adaptador valida antes do efeito; destino autoriza a cada requisição. Efeitos consequentes — publicar, cobrar, enviar, alterar permissão, apagar, deploy — exigem `dry-run` e confirmação. | Envelope `fail` com `code`, `message`, `reproduce`, `hint?`, `retryable?` | `repo run <op> --dry-run --json` |
| Proveniência | Dependência, prompt e descritor externos fixados por hash ou commit; saída de run não se promove a verdade; protocolo injetado é público. | `policy.mismatch`, `ast.signature` ou `ast.version` no root de replay | `repo run replay --json` com trilha selada |

`manifestsHash` prova derivação e freshness, não integridade adversária. Nenhuma ferramenta aberta aparece no registro de funções. O detalhe está em [07 — Invariante de confiança](07-confianca.md).

## 4. Sete propriedades observáveis

Cada propriedade entra com gate que falha antes do erro, erro acionável e comando de prova. Propriedade sem esses três artefatos é credo.

| # | Propriedade | Gate que a defende | Erro emitido | Comando de prova | Contraexemplo de ausência |
|---|---|---|---|---|---|
| 1 | Módulo autocontido | `test.located`, `ctx.always_verifies` | Caso de uso sem teste declarado no pacote | `repo ctx module=X --brief` | Agente abre doze arquivos e ainda não sabe a entrada pública |
| 2 | Um único caminho | `gen.only_path`, `verify.only_gate` | Arquivo gerado editado à mão; verde fora de `verify` | `repo gen --check` + `repo verify module=X` | Dois geradores produzem árvores diferentes para o mesmo manifesto |
| 3 | Verdade mínima | `index.fresh`, `gen.only_path` | Hash do índice diverge do manifesto | `repo index --check` | Golden editado contradiz o contrato e ninguém percebe |
| 4 | Falha antes do erro | Gate com teste de remoção e medição antes/depois | Regra escrita que não muda diff nem custo | Gate desligado por um run | Checklist verde com a mesma taxa de erro de antes |
| 5 | Erro que ensina | `errors.structured` | Erro sem `code`, `message` ou `reproduce` | `repo run <op> --json` com entrada inválida | Agente volta a varrer o repositório após cada falha |
| 6 | Produto universal por construção | `semantic.contract`, `semantic.exhaustive` | Nó sem `id`/`name`/`nature`/`value`/`lang`; `kind` sem projetor | `repo verify module=X`, amostragem com AT | Modo acessível separado diverge do caminho principal |
| 7 | Confiança por construção | `dispatch.fail_loud`, `secrets.absent`, fronteira em `invariants[]` | Operação não declarada; segredo em golden; fronteira sem dono | `repo verify module=X --strict` | Texto recuperado escolhe destino de efeito consequente |

A quarta propriedade não diz que todo gate é útil para sempre: um gate cuja remoção não altera diff, erro ou custo sai do conjunto. A sexta e a sétima não provam uso real por todas as populações; dizem que a forma foi construída para isso e que a verificação com pessoas continua obrigatória.

## 5. Critério de pronto com orçamentos

| Orçamento | Limiar normativo | Medição | Quando o limiar é insuficiente |
|---|---|---|---|
| Arquivos para responder as oito perguntas | No máximo cinco, incluindo `MODULE.md`, contrato, caso de uso, teste e adaptador quando há I/O | `repo ctx module=X --brief` | Domínio com invariantes adicionais entra por decisão ligada ao diff |
| Bytes de `ctx --brief` | ≤ 12.288 bytes por módulo; `--full-content` é opt-in e nunca remove informação necessária a teclado, leitor, contraste ou escala | `repo ctx module=X --brief --json` | Orçamento estourado corta `reproduce`, `lang` ou `operations`: o corte é erro, não compressão |
| Latência | `ctx` < 1 s; teste do módulo em segundos; `verify --strict` < 60 s; custo de contêiner entra no tempo medido | `run.sh measure` e `medicoes.jsonl` | Gate lento vira incentivo para não verificar; dividir por módulo antes de relaxar o limite |
| Flake | Duas execuções consecutivas de `repo verify module=X --strict` verdes, mesmo resultado e mesmo golden | Repetição com mesmo commit e mesma imagem | Qualquer divergência converge para relógio, id ou aleatoriedade soltos: `determinism.injected` falha |
| Efeito | Teto de contexto, tempo, custo e número de ações declarado no contrato | Envelope e registro de funções | Laço de agente não incrementa consumo além do teto sem decisão ligada ao diff |

Decisão registrada. Os números são limites de engenharia para a unidade de mudança, não medição de desempenho da tese: abaixo de cinco arquivos a janela comporta o caso de uso com sua prova; acima de 12.288 bytes o custo de descoberta volta a crescer; 60 s preserva o loop de verificação. A alternativa descartada é "o menor número possível de arquivos", que fragmenta contrato e prova e aumenta o número de costuras.

Critério de pronto, em ordem: o agente em contexto limpo responde as **oito** perguntas do teste canônico ([01 — Tese](01-tese.md)); `repo verify module=X --strict` fica verde duas vezes seguidas com os gates em ordem fixa e relatório acumulado; cada camada tocada respondeu a pergunta de exclusão no contrato; a fronteira de confiança de toda porta, evento, tabela e comando consequente está em `invariants[]` ou decisão ligada ao diff; nenhuma ferramenta aberta existe no registro de funções; `secrets.absent` passa quando há CLI e golden.

## 6. Como ler esta tese

[01 — Tese](01-tese.md) fixa métrica, três custos e o teste do agente sem memória. [02 — Princípios de forma](02-principios.md) classifica os doze princípios em A/B/C e converte sinal em gate. [03 — Modelo de módulo](03-modelo-de-modulo.md) define papéis, índice e propriedade. [04 — Contrato e CLI](04-contrato-e-cli.md) congela manifesto, comandos e envelopes. [05 — Ciclo de decisão](05-ciclo-de-decisao.md) descreve estados, ADR e receitas. [06 — Universalidade](06-universalidade.md) e [07 — Invariante de confiança](07-confianca.md) tratam as condições transversais. Os capítulos [18 — Decisões registradas](18-decisoes-registradas.md) a [25 — Limites e verificação humana](25-limites-e-verificacao-humana.md) aprofundam decisões, gates, operação, medição, produto, segurança, memória e limites; [26 — Catálogo histórico](26-catalogo-historico.md) conserva a linhagem dos 64 IDs como rastreabilidade, não como gate.

---

[01 — Tese](01-tese.md) · [02 — Princípios de forma](02-principios.md) · [07 — Invariante de confiança](07-confianca.md)
