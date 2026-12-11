# 21 — Medição do agente

A métrica-modelo da tese é **tokens por decisão correta**: custo de contexto dividido pelas decisões
corretas no mesmo conjunto de tarefas. Um pacote de 2.000 tokens com contrato, caso de uso e prova
certos pode ser mais barato que um pacote de 300 tokens ambíguo que exige três voltas
([01 — Tese](01-tese.md), [15 — Medição](15-medicao.md)). A razão mede o agente; o resultado gerado
continua sendo julgado por quem lê, integra, opera e usa o produto com tecnologia assistiva.


`custo até primeira edição correta` é grandeza distinta da razão: observa `tokens_to_first_correct_edit`,
`files_opened` e `turns` até a primeira edição que passa `repo verify`, sem dividir por decisões em lote.
As duas grandezas não se substituem; a razão agregada em lote é a métrica-modelo, e o custo até
primeira edição correta é sinal componente que explica por que um pacote maior pode ser mais barato
([18 — Decisões registradas](18-decisoes-registradas.md) §18).

## 1. Fórmula e unidades

Para uma tarefa *t* em um conjunto fixo *T*:

$$\text{tokens por decisão correta} = \frac{\sum_{t \in T} \text{ctx\_bytes}_t / 4 + \text{output\_tokens}_t}{\sum_{t \in T} \text{correct\_decisions}_t}$$

`ctx_bytes / 4` é a aproximação declarada de tokens do pacote de contexto; `output_tokens` vem do
provedor quando disponível e é `null` quando não há contador — nesse caso a razão não é publicada
como número de tokens, apenas o sinal `ctx_bytes`. Nenhuma conversão é apresentada como medição
exata de tokenizador. A unidade é "bytes de contexto por decisão correta" quando se usa diretamente
`ctx_bytes`; a unidade "tokens por decisão correta" exige contador de tokens disponível.

| Símbolo | Definição operacional | Origem |
|---|---|---|
| `ctx_bytes` | Soma dos bytes dos arquivos entregues ao agente mais o prompt de tarefa, antes da primeira edição | Instrumento de `repo ctx`, com `included` e `dropped` registrados |
| `output_tokens` | Tokens de saída contados pelo provedor; `null` quando ausente | Registro do runtime, não estimativa |
| `correct_decisions` | Decisões corretas segundo o critério da tarefa, julgadas por `repo verify` e por asserções nomeadas, não por autorrelato | Dataset fechado |
| `files_opened` | Arquivos efetivamente lidos antes da primeira edição correta | Log do runtime |
| `turns` | Voltas até a primeira edição correta e até `verify` verde | Log do runtime |
| `verification_latency` | Milissegundos até `repo verify module=X` verde duas vezes seguidas | `elapsed_ms` do runner |

Os custos do teste do agente sem memória continuam separados: descoberta (`files_opened`), decisão
(`turns` até a primeira edição correta), verificação (`verification_latency`) e a oitava pergunta —
fronteira de confiança, dado versus autoridade e poder sobre efeito —, verificada por erro
estruturado e fronteira declarada. Nenhuma é meta isolada: otimizar uma à custa de exclusão invalida
o resultado
([01 — Tese](01-tese.md), [18 — Decisões registradas](18-decisoes-registradas.md) §2).

## 2. Sinais componentes

| Sinal | O que observa | Como é coletado | O que não prova |
|---|---|---|---|
| `ctx_bytes` | Custo de contexto entregue antes da edição | Byte-count dos arquivos do pacote + prompt | Que o pacote foi compreendido |
| `files_opened` | Varredura necessária para responder entrada, operação, prova, comando e dono | Log de leitura do runtime | Que o arquivo certo foi escolhido |
| `turns` | Voltas após erro, confirmação ou divergência | Contagem de mensagens até marco | Que a decisão foi correta sem verificação |
| `correct_decisions` | Número de decisões que passam no critério da tarefa | Asserções do dataset e `verify` | Valor do produto para pessoas |
| `verification_latency` | Tempo até verde estável, sem flake | `run.sh measure` e `repo verify` duplo | Correção de domínio não coberta por teste |

`medicoes.jsonl` atual mede `tests`, `assertions`, `gates`, `golden_sha256`, `elapsed_ms`,
`runner`, `source_lines` e `module_bytes` para as quinze implementações dos exemplos
([15 — Medição](15-medicao.md)). Ele **não** mede tokens, decisões corretas, voltas nem
`files_opened`: é instrumento de sinais componentes do runner, não a razão completa. Publicar a
razão a partir dessas linhas seria falsificar a métrica-modelo. A tese não contém valor numérico para
tokens por decisão correta até que o protocolo desta seção seja executado.

## 3. Dataset de tarefas fixas

| Campo | Regra |
|---|---|
| `task_id` | Identificador estável por tarefa; nunca muda entre execuções |
| `family` | Família da tarefa: contrato mínimo, builder com validação, composite com projeções, despacho com fail-loud, golden sem segredo |
| `prompt` | Texto fixo, versionado, sem pista de solução e sem referência a arquivo fora do pacote |
| `correct_decisions` | Lista nomeada de decisões com critério verificável por `repo verify` e asserções |
| `baseline` | Commit fixado do repositório medido; `git_sha` registrado |
| `image_digest` | Digest da imagem quando há contêiner; `native` quando não há |
| `expected_files` | Arquivos que a solução deve tocar, usados para contar raio de explosão sem exigir uma única forma de código |

Regras do dataset: nenhuma tarefa é criada depois de ver o resultado; nenhuma tarefa é descartada
depois de falhar; o critério de acerto é executável antes da execução; a oitava pergunta — fronteira
de confiança, dado versus autoridade e poder sobre efeito — entra como decisão verificável quando a
tarefa toca efeito consequente. Tarefas que dependem de julgamento estético não entram.

## 4. Formato JSONL

Cada execução grava uma linha. Repetições produzem linhas distintas com o mesmo `task_id`; a
agregação publica mediana e variância, nunca só o melhor resultado.

```json
{"schema":"agent-measure/1","task_id":"contract-minimal/01","language":"rust","git_sha":"<sha>","image_digest":"native","runtime":"node 24|jvm 25|go 1.25|php-fpm|native","ctx_bytes":0,"output_tokens":null,"files_opened":0,"turns":0,"correct_decisions":0,"verification_latency_ms":0,"status":"pass","repo_verify":"<sha do relatório>","notes":null}
```

| Campo | Papel |
|---|---|
| `schema` | Versão do formato; campo desconhecido é erro de schema, não aviso |
| `git_sha`, `image_digest`, `runtime` | Fixam proveniência; sem eles a linha não é comparável |
| `ctx_bytes`, `output_tokens` | Numerador da razão; `output_tokens: null` impede publicação em tokens |
| `files_opened`, `turns` | Sinais de descoberta e decisão |
| `correct_decisions` | Denominador; zero é resultado inválido para a razão, não divisão por zero |
| `verification_latency_ms` | Sinal de verificação; medido duas vezes seguidas |
| `status`, `repo_verify` | Estado observado e hash do relatório, não autorrelato |
| `notes` | Texto curto quando a execução foi interrompida; nunca justificativa de resultado inválido |

A linha não contém e-mail, ator, credencial, caminho absoluto, timestamp gerado ou UUID. Saída
grande vira `sha256` mais seed. Nenhum campo de autorrelato — "senti que ficou mais fácil" — entra.

## 5. Honestidade sobre a razão completa

| Afirmação | Estado |
|---|---|
| `medicoes.jsonl` mede custo de teste, verificação e golden por linguagem | Verdadeiro, com `runner` declarado |
| `medicoes.jsonl` mede tokens por decisão correta | Falso; não há tokens nem decisões no arquivo |
| A tese publica um valor medido de tokens por decisão correta | Falso até execução do instrumento descrito aqui |
| A razão é a métrica-modelo do primeiro pilar | Verdadeiro como critério; a medição é obtida por protocolo, não por estimativa |
| Menos `ctx_bytes` sempre melhora o resultado | Falso; pacote curto ambíguo aumenta `turns` e pode reduzir `correct_decisions` |

O comando de prova da razão é o agregador deste protocolo, executado sobre o mesmo `git_sha` e o
mesmo dataset. Nenhum número de uma execução anterior é reutilizado em capítulo posterior
([15 — Medição](15-medicao.md)).

## 6. Protocolo sem autorrelato

| Passo | Ação | Saída |
|---|---|---|
| 1 | Fixar `git_sha`, imagem e runtime; congelar o dataset | Proveniência registrada |
| 2 | Entregar ao agente o pacote `repo ctx module=X --brief`, sem histórico | `ctx_bytes`, `included`, `dropped` |
| 3 | Executar a tarefa com logs de leitura e voltas | `files_opened`, `turns` |
| 4 | Rodar `repo verify module=X` duas vezes seguidas | `verification_latency_ms`, `status` |
| 5 | Julgar `correct_decisions` pelas asserções nomeadas do dataset | Denominador observável |
| 6 | Repetir por configuração; agregar mediana e variância | Razão com incerteza explícita |
| 7 | Comparar com a linha de base; publicar somente se a diferença sobreviver à variância | Decisão registrada quando a alternativa é descartada |

O julgamento de `correct_decisions` é feito por verificador externo ao agente, com critério
executável. O agente não atribui nota a si mesmo; o operador não converte impressão em número.
Quando o verificador e o agente discordam, o critério do dataset é corrigido antes da próxima
execução, e a correção é registrada — nunca aplicada ao resultado já publicado.

## 7. O que não medir

| Não medir | Razão |
|---|---|
| Tamanho bruto de prompt como qualidade | Prompt curto e ambíguo exige mais rodadas |
| Linhas de código como meta | Menos linhas podem esconder erro implícito; a métrica é descritiva |
| Cobertura como universalidade | Cobertura não pergunta quem fica de fora nem substitui uso com tecnologia assistiva |
| Gate verde sem teste de remoção | Gate que não muda diff ou custo é cerimônia |
| Autorrelato de produtividade | Não é observável nem reproduzível |
| Número de uma execução anterior | A tese exige execução real registrada no mesmo `git_sha` |
| Razão com `output_tokens: null` publicada como tokens | A conversão por `ctx_bytes / 4` é aproximação declarada, não contagem |
| Melhor de várias execuções como resultado único | Esconde variância e incentiva flake |
| Amostragem com pessoas substituída por contador | Nenhum sinal de agente prova uso real por populações |

---

[01 — Tese](01-tese.md) · [15 — Medição](15-medicao.md) · [18 — Decisões registradas](18-decisoes-registradas.md)
