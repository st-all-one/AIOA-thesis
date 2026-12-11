# 24 — Memória e handoff condicionais

Memória persistente e handoff entram quando há produto real que precisa retomar trabalho entre
sessões. Sem esse gatilho, estado persistente é dívida de contexto: duplica verdade, envelhece sem
dono e vira autoridade informal. A decisão de linha de base está em
[18 — Decisões registradas](18-decisoes-registradas.md) §10; as fases de adoção em
[16 — Adoção e limites](16-adocao-e-limites.md).

## 1. Gatilho e limites

| Gatilho | O que entra | Evidência exigida | O que não entra |
|---|---|---|---|
| Produto real precisa retomar entre sessões | Prime byte-idêntico por versão, `context_id`, bytes de handoff, proposta→aceite | Tarefa repetida com retomada e mesmo resultado | Memória em todo módulo por omissão |
| Múltiplos agentes com escopo próprio | Shard por agente com fonte read-only para os demais | Dono do shard e protocolo de publicação | Escrita cruzada em shard alheio |
| Conhecimento acumulado precisa ser reencontrado | Id por conteúdo, âncora e aresta, idade como dado | Busca antes de gravar; deduplicação com limiar | Item órfão sem âncora e sem comando de prova |
| Retrospectiva e auditoria | Emissão canônica e leitura tolerante; `why` fechado dentro do protocolo | Versão e esquema declarados | Gate de módulo para cada campo de memória |

`why` é vocabulário fechado **do protocolo de memória**, não conceito transportado para
`MODULE.md`, manifesto ou gates de módulo. `commit.staged` não é operação deste contrato: o
resultado de um turno é uma proposta, não um commit implícito. Nenhum campo de memória cria gate sem
gatilho observável; quando o gatilho desaparece, o mecanismo sai pelo teste de remoção
([05 — Ciclo de decisão](05-ciclo-de-decisao.md), [19 — Catálogo de gates](19-catalogo-de-gates.md)).

## 2. Prime e retomada

| Regra | Contrato | Falha que evita |
|---|---|---|
| `prime` byte-idêntico por versão | A mesma versão do protocolo produz os mesmos bytes em qualquer sessão | Duas sessões começam com fatias diferentes do mapa |
| `context_id` | Identifica a versão do protocolo, o escopo e a política de corte; viaja no handoff | Retomada com regras diferentes sem aviso |
| Retomada 1:1 | Os mesmos bytes de handoff produzem as mesmas respostas; nenhuma busca é refeita | Agente refaz descoberta e gasta contexto de novo |
| Ordem declarada | Contrato, caso de uso, prova, comando e fronteira de confiança, nesta ordem | Informação necessária cai fora do orçamento |
| `next:` e `fresh:` | Campos explícitos dizem o que vem depois e o que precisa de contexto limpo | Continuação silenciosa com estado invisível |

Handoff é envelope de `repo ctx` guardado ao fim do turno. Ele é derivado: gerado, byte-estável para
os mesmos inputs, nunca editado à mão. Divergência de `context_id` é erro explícito, não
reconstrução silenciosa ([04 — Contrato e CLI](04-contrato-e-cli.md)).

## 3. Proposta → aceite

| Estado | Significado | Transição | Erro |
|---|---|---|---|
| `proposed` | Agente produziu uma escrita candidata com fonte e âncora declaradas | `accept` com dono e razão nomeada | Aceite sem proposta é erro de ordem |
| `accepted` | Escrita passou a fazer parte da fonte do shard | `supersede` com novo id por conteúdo | Aceite sem dono é órfão |
| `superseded` | Versão anterior preservada, não apagada | Consulta histórica permitida | Reescrita destrutiva é erro de protocolo |
| `rejected` | Candidatura recusada com motivo | Nenhuma promoção automática | Rejeição sem motivo vira ruído |

Nenhuma saída de execução se promove a memória confiável. Uma linha de log, um golden ou um trecho
de resposta só entra como proposta quando passa pelo mecanismo de validação do dono do shard. Isso
mantém a fronteira de proveniência: derivado tem hash e escritor único, não autoridade
([07 — Invariante de confiança](07-confianca.md)).

## 4. Fonte read-only e id por conteúdo

| Regra | Mecanismo | Consequência |
|---|---|---|
| Fonte read-only | Cada agente lê os demais shards sem escrever; publicação vai por proposta ao dono | Nenhum agente corrompe memória alheia por conveniência |
| Id por conteúdo | Identificador derivado do conteúdo canônico; o mesmo texto não gera dois IDs | Deduplicação sem tabela central de sinônimos |
| Busca antes de gravar | Buscar por conteúdo e por âncora antes da proposta | Duplicata vira atualização, não item novo |
| Âncora e aresta | Toda memória aponta para arquivo, token, comando ou decisão; arestas declaram relação | Item órfão não entra no `ctx` e não vira verdade |
| Idade como dado | Timestamp de observação é metadado da fonte, não id; expiração é política explícita | Idade não é usada para inventar autoridade |

A tese não adota ID sequencial global, nem tabela de aliases paralela ao conteúdo. Nome canônico
continua sendo o mecanismo de descoberta; id por conteúdo é mecanismo de identidade dentro do
protocolo condicional ([02 — Princípios de forma](02-principios.md)).

## 5. Emissão canônica e leitura tolerante

| Lado | Regra | Por quê |
|---|---|---|
| Emissão | Esquema fechado, ordem fixa de chaves, bytes estáveis, versão explícita | Golden e assinatura comparáveis entre sessões |
| Leitura | Aceita campo ausente com default declarado e campo desconhecido com aviso; nunca converte aviso em verdade | Versões antigas continuam legíveis sem bloquear o produto |
| Incompatibilidade | `context_id` divergente falha com código, versão esperada e comando de reprovação | Silêncio aqui produz decisão tomada com política errada |
| Redação | Nenhum valor sensível entra em shard, handoff ou saída | Mesma classe de valor barrada por `secrets.absent` em golden e `ctx` |

Emissão canônica e leitura tolerante são complementares: rigor na escrita, tolerância na leitura.
O inverso — escrita livre e leitura rígida — produz derivados divergentes e obriga cada consumidor a
reconstruir o contrato.

## 6. `why` fechado

`why` tem vocabulário fechado dentro do protocolo de memória: `trigger`, `evidence`,
`alternative_rejected`, `cost`, `consequence`, `revaluation`. Cada valor aponta para um artefato
verificável — gatilho observado, evidência com comando, alternativa testável, custo pago,
consequência no contrato, gatilho de reavaliação. Texto livre não é aceito como `why`: vira
justificativa irrepetível. Valor fora do conjunto falha com as opções válidas e uma sugestão, pelo
mesmo algoritmo de conjunto fechado da CLI
([20 — CLI e operação](20-cli-e-operacao.md)).

Nada disso cria gate de módulo. Gate de memória só entra com gatilho observável, sinal mensurável,
erro acionável, população beneficiada, teste de remoção e medição antes e depois
([19](19-catalogo-de-gates.md) §5).

## 7. Relação com replay e com a tese

| Artefato | Papel | Não confundir com |
|---|---|---|
| Handoff | Envelope de `ctx` para retomada | Memória persistente de domínio |
| Shard | Registro de agente com fonte e âncora | Contrato público do módulo |
| Trilha | Evidência append-only de uma decisão com política e assinatura | Histórico conversacional |
| `hydrate(trace)` | Reabertura verificável que lê `trace.policy` | Leitura de memória por idade |
| Golden | Snapshot normalizado do contrato | Registro de conversa |

`hydrate(trace)` lê a política selada na trilha; divergência com a política corrente falha
`policy.mismatch` no root de replay, assinatura inválida falha `ast.signature` e schema desconhecido
falha `ast.version`
([12 — Construção como AST](12-construcao-como-ast.md)). Memória não substitui replay: replay
reabre decisão com política própria; memória organiza continuação de trabalho entre sessões.

---

[05 — Ciclo de decisão](05-ciclo-de-decisao.md) · [18 — Decisões registradas](18-decisoes-registradas.md) · [20 — CLI e operação](20-cli-e-operacao.md)
