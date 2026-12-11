# 18 — Decisões registradas

Este apêndice é o índice de decisões da tese. Uma decisão não é opinião: ela nomeia o gatilho,
registra as alternativas que poderiam ser testadas, escolhe uma, paga o custo e deixa um comando
que prova a escolha. Nenhuma afirmação normativa dos capítulos [00](00-resumo-executivo.md) a
[17](17-glossario.md) depende de concordância; cada uma aponta para um mecanismo, um erro e uma
prova. O catálogo de gates está em [19 — Catálogo de gates](19-catalogo-de-gates.md); a fiscalização
da ADR no diff está em [20 — CLI e operação](20-cli-e-operacao.md). O catálogo histórico de
invariantes vive em [26 — Catálogo histórico](26-catalogo-historico.md), como rastreabilidade — não
como gate operacional.

## 1. Template obrigatório

| Campo | Conteúdo exigido | Falha se ausente |
|---|---|---|
| Gatilho | sinal observável que obriga a decidir; não é "boa prática" | A decisão vira preferência estética |
| Contexto | camada, população e custo que estavam em jogo no momento | Não se sabe quem paga a escolha |
| Alternativas testáveis | ao menos uma alternativa com comando que poderia prová-la e o motivo pelo qual foi descartada | "Alternativa" vira espantalho retórico |
| Custo | o que se paga com a escolha: arquivos, bytes, indireção, latência, trabalho operacional | A escolha parece gratuita |
| Escolha | forma canônica única, com nome e mecanismo | Duas formas corretas passam a coexistir |
| Consequência | erro evitado, comportamento observável e população beneficiada | Gate fica verde sem mudar resultado |
| Arquivos afetados | caminhos concretos em `tese/` e nos artefatos que a decisão altera | A decisão não aparece no diff |
| Comando de prova | comando executável que distingue a escolha da alternativa | A decisão não pode ser reaberta |

Uma alternativa é testável quando existe um comando que a tornaria observável. "Poderia ser mais
simples" não é alternativa; "manter `root.owned` como gate separado e medir o diff ao desligá-lo"
é. Quando a alternativa voltar a ser razoável, o gatilho de reavaliação a traz de volta ao código:
a página viaja com o diff que a introduziu, não com um relatório posterior
([05 — Ciclo de decisão](05-ciclo-de-decisao.md)).

## 2. Inventário

| # | Decisão | Gatilho | Escolha | Alternativa descartada | Seção |
|---|---|---|---|---|---|
| D01 | Inventário de invariantes | Catálogo histórico de 64 IDs sem fiscalização | 14 de base + condicionais nomeadas + diferidos sem gate | Publicar os 64 como gates obrigatórios | §3 |
| D02 | Unidade de deploy | Necessidade de localidade e verificação em segundos | Monólito modular | Extração preventiva de serviços | §4 |
| D03 | Vocabulário de acessibilidade | `aria-label` decidido no adaptador | `semantic` como projeção-base; remoção de `a11y` | Projeção e campo `a11y.capabilities` paralelos | §5 |
| D04 | Segurança como pilar | Tentativa de criar terceiro pilar de qualidade | Invariante de confiança dentro dos dois pilares | Pilar "segurança" com checklist próprio | §6 |
| D05 | Campo de segurança no manifesto | Desejo de marcar módulos "seguros" | Nenhum `security.*`, nenhuma projeção `security` | Campo booleano derivado | §6 |
| D06 | Extração de serviço | Escala, propriedade, isolamento ou residência medidos | Exceção com ADR anexada ao diff | Microserviço como pré-condição de arquitetura | §7 |
| D07 | AST e trilha | Explicação, auditoria, replay ou múltiplas saídas | Construção condicional, selo e política na trilha | AST obrigatória em todo caso de uso | §8 |
| D08 | Kernel de despacho | Variação real entre operações | Kernel opt-in; CRUD direto permanece | Quatro tabelas em toda operação | §9 |
| D09 | Memória e handoff | Produto real que precisa retomar entre sessões | Condicionais, byte-estáveis, proposta→aceite | Memória persistente por omissão | §10 |
| D10 | Erro de despacho | Operação ausente no registro fechado | Classe `unmatched.error`; código observável `unmatched.operation` | Ação padrão silenciosa | §11 |
| D11 | Idempotência de evento | Reemissão de trilha ou operação sem trilha | `event_id = trace.signature`; sem trilha, `sha256(canonical(op.id + input))` | Identificador gerado por emissão | §11 |
| D12 | Cabeçalho de golden | Necessidade de versionar origem do snapshot | Sidecar `.meta.json`; payload permanece puro | Envelope `_generated` dentro do golden | §12 |
| D13 | Superfície importada de outro sistema | Nomes e códigos conhecidos de um CLI externo | Contrato próprio, conjunto fechado e matriz por verbo | Copiar quinze verbos, códigos e IDs sem prova | §13 |
| D14 | Rastreabilidade histórica | Catálogo de 64 IDs sem valor operacional | Catálogo em 26 como rastreabilidade; linha de base permanece a matriz de 19 | Promover os 64 IDs a gates de `verify` | §15 |
| D15 | Remapeamento documental | Fontes antigas e capítulos atuais com numeração divergente | Remapeamento explicado nesta página; nenhuma fonte anterior é citada como autoridade | Manter dupla numeração sem ponte | §16 |
| D16 | Nomes dos doze princípios | Quatro nomes históricos não correspondem à lista normativa atual | A tese mantém os doze nomes de [02](02-principios.md) e registra os mecanismos que substituem os quatro nomes antigos | Adotar os nomes históricos como quinto princípio | §17 |
| D18 | Duas métricas de custo | `tokens por decisão correta` e custo até primeira edição correta medem grandezas distintas | Razão agregada em lote em [21](21-medicao-do-agente.md); grandeza de primeira edição com nome próprio | Fundir as duas métricas em uma só | §18 |
| D17 | Latência como alvo | Loop de edição caro | Orçamento declarado por verbo; medição por `run.sh measure` | Promessa de desempenho sem medição | §19 |

## 3. D01 — De 64 invariantes para 14 de base, condicionais e diferidos

| Campo | Registro |
|---|---|
| Gatilho | Um catálogo de 64 IDs nomeia práticas, mas só uma parte altera diff, erro ou custo. ID sem sinal é dívida de contexto. |
| Contexto | Agente em contexto limpo precisa saber quais regras são executadas por `repo verify` e quais são julgamento. Leitor, integrador e operador precisam da mesma distinção. |
| Alternativas testáveis | (a) promover todos os IDs a gates, inflando `verify` e exigindo prova para regra de domínio; (b) manter o catálogo como documentação separada: dois conjuntos de verdade; (c) publicar só os 14 com matriz fechada. (a) e (b) falham no teste de remoção descrito em [02 — Princípios de forma](02-principios.md). |
| Custo | Algumas regras legítimas ficam fora de `verify` e exigem decisão ligada ao diff quando usadas. A matriz é menor, mas precisa de disciplina de reavaliação. |
| Escolha | 14 gates de base em ordem fixa; condicionais `secrets.absent`, `semantic.contract`, `semantic.exhaustive` e `evidence.semantic` com gatilho próprio; demais IDs diferidos ou históricos. Nenhum ID entra em `verify` sem entry na matriz de [19](19-catalogo-de-gates.md). |
| Consequência | `verify` passa a ter custo previsível e erro acionável por gate. Regra de domínio deixa de ser gate de forma e passa a exigir invariante nomeada e teste. |
| Arquivos afetados | [02](02-principios.md), [04](04-contrato-e-cli.md), [05](05-ciclo-de-decisao.md), [17](17-glossario.md), [19](19-catalogo-de-gates.md). |
| Comando de prova | `repo verify module=X` imprime os gates em ordem fixa; `./run.sh verify` imprime o envelope com a lista; `bash tese/validar.sh` checa os documentos. |

O corte segue a regra de conversão: sinal observável → gate barato → erro com próximo passo →
medição antes e depois. Gate que muda diff mas não reduz custo também sai; gate que reduz custo
para o time mas não muda a exclusão da população não ganha selo de universalidade
([06 — Universalidade](06-universalidade.md)).

## 4. D02 — Monólito modular como linha de base

| Campo | Registro |
|---|---|
| Gatilho | Tarefa típica precisa de localidade, transação única e verificação em segundos; nenhum gatilho de escala, propriedade, isolamento ou residência foi medido. |
| Contexto | Agente abre poucos arquivos; operador recebe menos runbooks; pessoa usuária depende de um contrato que muda junto com o produto. |
| Alternativas testáveis | Extrair um serviço e medir descoberta de contrato, superfície de falha, verificação ponta a ponta e jurisdições; manter monólito sem fronteira fiscalizada e medir acoplamento. Ambas foram descartadas: a primeira aumenta os três custos sem evidência; a segunda destrói localidade. |
| Custo | Fronteiras internas precisam de dono, contrato publicado e gates `boundary.imports`/`boundary.data`; disciplina de módulo não é gratuita. |
| Escolha | Um deploy, módulos com dono e token, fronteira verificada dentro do mesmo processo; monólito clássico é estágio transitório de adoção, não destino. |
| Consequência | `repo test module=X` e `repo verify module=X` curtos; mudança de contrato é serializada e fiscalizada; nenhuma jurisdição nova aparece por preferência estética. |
| Arquivos afetados | [03](03-modelo-de-modulo.md), [08](08-comparacao.md), [16](16-adocao-e-limites.md). |
| Comando de prova | `repo verify module=X` com `boundary.imports` e `boundary.data` verdes; teste do agente sem memória em poucos arquivos, conforme [01 — Tese](01-tese.md). |

## 5. D03 — `a11y` renomeado para `semantic`

| Campo | Registro |
|---|---|
| Gatilho | `aria-label` aplicado depois da decisão fica desatualizado, não traduzido ou mascara `<label>` visível ausente. |
| Contexto | Quem lê, ouve, navega por teclado ou amplia texto depende da mesma verdade que o código usa; dois caminhos divergem na primeira mudança. |
| Alternativas testáveis | Manter projeção `a11y` ao lado de `visual` e medir divergência entre as duas; criar `a11y.capabilities` no manifesto e medir quantas decisões ele altera. Nenhuma muda o contrato: geram fila de adaptação e versão separada. |
| Custo | Todo nó com significado precisa de `SemanticNode` completo e de projetores registrados por `kind`; exaustividade é verificada, não presumida. |
| Escolha | `semantic` é a projeção-base; `json`, `summary`, `trace`, `visual`, `voice` e `cli` derivam dela; nenhuma projeção `a11y`, nenhum modo acessível paralelo. |
| Consequência | Informação necessária a teclado, leitor de tela e escala de texto não pode ser cortada por `--brief`; erro de contrato aparece quando `id`, `name`, `nature`, `value` ou `lang` falta. |
| Arquivos afetados | [03](03-modelo-de-modulo.md), [06](06-universalidade.md), [10](10-padroes-estruturais.md), [17](17-glossario.md), [19](19-catalogo-de-gates.md), [22](22-universalidade-em-produto.md). |
| Comando de prova | `./run.sh demo` imprime a projeção `semantic`; gates condicionais `semantic.contract` e `semantic.exhaustive` em [19](19-catalogo-de-gates.md). |

## 6. D04 e D05 — Nenhum terceiro pilar e nenhum `security.*`

| Campo | Registro |
|---|---|
| Gatilho | Caminho barato pode ser perigoso; produto fluido pode excluir quem não consegue recuperar conta, pagar ou sair. |
| Contexto | Segurança precisa entrar na mesma decisão dos dois pilares, antes da primeira edição. |
| Alternativas testáveis | Criar pilar "segurança" com métrica própria e medir quantas decisões ele muda; adicionar `security.*` ao manifesto e medir se algum gate passa a falhar. O campo é decorativo: não autoriza, não valida e não protege. |
| Custo | Toda projeção precisa carregar a fronteira; não existe atalho de um campo booleano. Autenticação utilizável precisa de operações nomeadas no mesmo contrato. |
| Escolha | Invariante de confiança: linguagem é dado, modelo propõe, adaptador valida, sistema de destino autoriza, proveniência é verificável. Nenhum `security.*`, nenhuma projeção `security`, nenhum firewall de modelo como juiz de intenção. |
| Consequência | Erro estruturado aponta a fronteira violada; estado de segurança é `status` no `SemanticNode`; nenhuma ferramenta aberta entra no registro de funções. |
| Arquivos afetados | [00](00-resumo-executivo.md), [03](03-modelo-de-modulo.md), [04](04-contrato-e-cli.md), [07](07-confianca.md), [17](17-glossario.md), [23](23-seguranca-operacional.md). |
| Comando de prova | `repo verify module=X` com os 14 de base; teste adversarial em [23](23-seguranca-operacional.md) com payload em linguagem e saída `unmatched.error`. |

## 7. D06 — Microserviço como exceção

| Campo | Registro |
|---|---|
| Gatilho | Evidência de escala autônoma, propriedade organizacional distinta, isolamento de falha impossível no mesmo deploy ou exigência de residência de dados. |
| Contexto | Cada extração acrescenta contrato versionado, runbook, verificação ponta a ponta e jurisdição operacional. |
| Alternativas testáveis | Manter fronteira interna e medir incidentes, tempo de verificação e ritmo de deploy; extrair e medir os mesmos sinais. Sem diferença observável, a extração é preferência. |
| Custo | Página de decisão anexada ao diff, contrato versionado, observação por operadores e responsabilidade por quem integra. |
| Escolha | Monólito modular permanece; extração só com gatilho medido e ADR ligada ao diff. |
| Consequência | Nenhum serviço novo entra por dogma; quando entra, a ADR nomeia quem paga o custo operacional. |
| Arquivos afetados | [03](03-modelo-de-modulo.md), [08](08-comparacao.md), [16](16-adocao-e-limites.md). |
| Comando de prova | `repo verify module=X` antes e depois; ADR presente no diff que introduz o contrato versionado, fiscalizada conforme [20](20-cli-e-operacao.md). |

## 8. D07 — AST condicional

| Campo | Registro |
|---|---|
| Gatilho | Cálculo com arredondamento normativo, regra com referência, auditoria com registro posterior ou várias saídas da mesma construção. |
| Contexto | Valor sozinho guarda resultado; sem caminho estruturado, cada projeção reconstrói a regra e diverge. |
| Alternativas testáveis | Usar builder simples com `build()` validado e medir divergência entre saídas; usar AST e medir custo da estrutura em CRUD trivial. Onde não há explicação nem auditoria, a árvore não paga. |
| Custo | Nó selado, walker único, registro exaustivo de projeções, política selada na trilha e verificação de assinatura no replay. |
| Escolha | `seal()` congela; `hydrate(trace)` lê a política selada na trilha; divergência com política corrente falha `policy.mismatch` no root de replay; assinatura inválida falha `ast.signature`; schema desconhecido falha `ast.version`. |
| Consequência | Replay nunca recomputa o passado com a política corrente; dupla emissão não gera segundo efeito porque `event_id = trace.signature`. |
| Arquivos afetados | [09](09-padroes-criacionais.md), [11](11-padroes-comportamentais.md), [12](12-construcao-como-ast.md), [16](16-adocao-e-limites.md). |
| Comando de prova | `repo replay module=X trace=<id>` compara resultado com golden normalizado; teste com política divergente, assinatura adulterada e `kind` sem projetor. |

## 9. D08 — Kernel de despacho opt-in

| Campo | Registro |
|---|---|
| Gatilho | Várias operações no módulo, política explicável com auditoria, integração entre módulos ou pipeline de guardas com ordem observável. |
| Contexto | Toda variação como tabela reduz decisão repetida, mas quatro tabelas em CRUD trivial aumentam descoberta. |
| Alternativas testáveis | Aplicar kernel a CRUD estável e medir arquivos abertos; manter função direta em módulo com várias operações e medir condicionais espalhados. |
| Custo | Um `run()` com passo terminal, `edge.in`/`edge.out` declarados e listeners com ordem; tabela desatualizada é erro de manifesto. |
| Escolha | Kernel opt-in com quatro tabelas (`operations`, `adapters`, `policies`, `events`) e registro de funções; `edge.in` e `edge.out` são sequência declarada, não quinta tabela. |
| Consequência | Operação ausente falha com `unmatched.error`; cadeia sem terminal e evento sem emissor, listener ou ordem falham em `repo verify`, não em produção. |
| Arquivos afetados | [10](10-padroes-estruturais.md), [11](11-padroes-comportamentais.md), [13](13-despacho-por-dado.md), [16](16-adocao-e-limites.md). |
| Comando de prova | `repo verify module=X` com `dispatch.fail_loud` verde; `repo run op=<id>` com operação inexistente para observar o erro. |

## 10. D09 — Memória e handoff condicionais

| Campo | Registro |
|---|---|
| Gatilho | Produto real precisa retomar trabalho entre sessões; sem esse gatilho, memória é trueque de disciplina por estado persistente. |
| Contexto | Handoff é envelope de `ctx` guardado no fim do turno; saída de execução realimentada como verdade envenena o próximo turno. |
| Alternativas testáveis | Persistir memória em todo módulo e medir divergência entre sessões; manter handoff condicional e medir retomada com os mesmos bytes. |
| Custo | `prime` byte-idêntico por versão, `context_id`, esquema de proposta→aceite, fonte read-only, id por conteúdo, âncora/aresta, idade como dado e shard por agente. |
| Escolha | Emissão canônica e leitura tolerante; `why` é vocabulário fechado **dentro do protocolo condicional**, não gate de módulo; nenhum gate de memória sem gatilho observável. |
| Consequência | Retomada 1:1 para os mesmos bytes; divergência de versão é erro explícito, não reconstrução silenciosa. |
| Arquivos afetados | [05](05-ciclo-de-decisao.md), [16](16-adocao-e-limites.md), [24](24-memoria-e-handoff.md). |
| Comando de prova | `repo ctx module=X --brief` seguido de retomada com os mesmos bytes e verificação das mesmas respostas; protocolo completo em [24](24-memoria-e-handoff.md). |

## 11. D10 e D11 — Um erro, uma chave de idempotência

| Campo | Registro |
|---|---|
| Gatilho | Operação ausente, reemissão de evento e necessidade de erro que ensine em vez de explorar de novo. |
| Contexto | Nomes divergentes entre prosa e exemplo custam voltas; identificador gerado por emissão duplica efeito. |
| Alternativas testáveis | Usar apenas `unmatched.operation` e medir ambiguidade com a classe normativa; gerar `event_id` novo a cada emissão e medir duplicação no destino. |
| Custo | Um código observável congelado nos exemplos, uma classe normativa nos documentos e uma regra de derivação verificável por golden. |
| Escolha | `unmatched.error` é a classe normativa; `unmatched.operation` é o código observável nos exemplos. `event_id = trace.signature` quando há trilha; sem trilha, `sha256(canonical(op.id + input))`. |
| Consequência | Erro lista operações válidas, traz `reproduce` e `retryable: false`; reemissão não produz segundo efeito. |
| Arquivos afetados | [04](04-contrato-e-cli.md), [11](11-padroes-comportamentais.md), [13](13-despacho-por-dado.md), [17](17-glossario.md), [20](20-cli-e-operacao.md). |
| Comando de prova | `repo run op=desconhecida` e golden de dupla emissão em `./run.sh golden`; comparação de hashes com `event_id` estável. |

## 12. D12 — Sidecar de golden

| Campo | Registro |
|---|---|
| Gatilho | Golden precisa de versão de formato, schema do contrato, origem da entrada e hash verificável sem deixar de ser payload puro. |
| Contexto | Comparação byte a byte em `run.sh golden`, hashes publicados em `medicoes.jsonl` e varredura de `secrets.absent` leem o arquivo inteiro. |
| Alternativas testáveis | Envelope `_generated` dentro do JSON: quebra `cmp -s`, `jq -S -c .`, `JSON.parse` e cria dois níveis de verdade em envelopes de CLI; YAML frontmatter real: quebra JSON rigoroso e cria segunda convenção de metadado. |
| Custo | Um arquivo por golden, gerado pelo mesmo `repo gen`, com oito chaves em ordem fixa: `format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`, `golden_sha256`. |
| Escolha | `golden/<módulo>/<verbo>.meta.json` ao lado de `golden/<módulo>/<verbo>.json`. `input_fingerprint` é `sha256:` concatenado ao sha256 de `<module>|<verb>|<contract_schema>` — redação exata em [04 — Contrato e CLI](04-contrato-e-cli.md) —, sem argv cru, caminho, ator ou segredo; `golden_sha256` é o hash do payload `.json`, nunca dos sidecars. |
| Consequência | Payload permanece pequeno, normalizado e comparável; sidecar não entra em `ctx`, não é verdade e não é impresso por `run.sh golden`; `gen.only_path` falha se o par estiver ausente ou divergente. |
| Arquivos afetados | [00 — Contrato dos exemplos](00-contrato-exemplos.md), [04](04-contrato-e-cli.md), [07](07-confianca.md), [14](14-implementacao.md), [15](15-medicao.md), [17](17-glossario.md), [20](20-cli-e-operacao.md), [23](23-seguranca-operacional.md). |
| Comando de prova | `repo gen --check` compara os bytes do par; `./run.sh golden` imprime só o `.json`; `repo verify module=X` aplica `secrets.absent` ao par. |

## 13. D13 — O que não foi copiado de outro sistema de CLI

| Campo | Registro |
|---|---|
| Gatilho | Nomes de comandos, códigos de saída e IDs de invariantes de um sistema externo são tentadores por já serem conhecidos. |
| Contexto | Um CLI externo tem dono, histórico e semântica próprios; copiar a superfície sem copiar as provas produz vocabulário órfão. |
| Alternativas testáveis | Importar os quinze verbos e seus códigos e medir quantos têm matriz de aceite e golden; manter IDs históricos como gates e medir `verify`. Nenhum passa no teste de remoção. |
| Custo | Matriz verbo × entrada × saída × erro × exit × estado em disco precisa ser escrita para cada verbo que entra; nomes são escolhidos pelo contrato da tese. |
| Escolha | Conjunto fechado próprio, exits `2, 3, 4, 5, 6, 7, 8, 70`, nenhum código `9` ou `101` importado; `commit.staged` não existe como operação de memória; `why` só é fechado dentro do protocolo condicional de [24](24-memoria-e-handoff.md); IDs órfãos não entram em `verify`. |
| Consequência | Exit novo exige matriz de aceite e golden; dica nunca repete valor sensível; nenhum módulo herda poder de pertencer ao repositório. |
| Arquivos afetados | [04](04-contrato-e-cli.md), [14](14-implementacao.md), [17](17-glossario.md), [20](20-cli-e-operacao.md), [24](24-memoria-e-handoff.md). |
| Comando de prova | `--json 2>/dev/null` parseia; `repo verify module=X` falha com código, arquivo e linha quando um comando declarado não resolve. |

## 15. D14 — Catálogo histórico como rastreabilidade

| Campo | Registro |
|---|---|
| Gatilho | Um inventário de 64 IDs sobrevive fora da matriz operacional e precisa ser consultado sem virar linha de base. |
| Contexto | Agente em contexto limpo e operador precisam distinguir o que `verify` executa do que só registra a origem de uma regra. |
| Alternativas testáveis | Promover os 64 IDs a gates e medir `verify`; apagar o inventário e medir a perda de rastreabilidade; manter os dois conjuntos separados e medir a ambiguidade. A primeira infla o caminho; a segunda apaga a linhagem; a terceira é a escolha. |
| Custo | Um capítulo adicional de consulta, sem efeito em `verify`; cada ID histórico precisa de ponte explícito para o mecanismo atual quando houver. |
| Escolha | [26 — Catálogo histórico](26-catalogo-historico.md) contém os 64 IDs e as reclassificações A/B/C como rastreabilidade. A matriz operacional permanece a de [19](19-catalogo-de-gates.md), na ordem fixa do contrato. |
| Consequência | Nenhum ID histórico entra em `verify` sem entrar antes na matriz de 19; a consulta ao passado não altera o sinal de pronto. |
| Arquivos afetados | [18](18-decisoes-registradas.md), [19](19-catalogo-de-gates.md), [26](26-catalogo-historico.md), [README](README.md). |
| Comando de prova | `bash tese/validar.sh` confere a ordem dos 14 gates em 19; `repo verify module=X` imprime só os gates da matriz. |

## 16. D15 — Remapeamento entre numerções

| Campo | Registro |
|---|---|
| Gatilho | A numeração antiga e a numeração oficial divergem: a seção de inventário e a seção de gates trocaram de lugar, e o registro de decisões migrou. |
| Contexto | Quem consulta um mapa antigo precisa encontrar o capítulo oficial equivalente sem supor que as duas numerações coincidem. |
| Alternativas testáveis | Manter dois mapas sem ponte e medir voltas de quem procurava o inventário; renumerar os capítulos oficiais e medir links quebrados; publicar ponte explícito e medir a consulta. A primeira gera ambiguidade; a segunda destrói a numeração congelada; a terceira preserva as duas sem duplicar conteúdo. |
| Custo | Uma tabela de ponte nesta página e um capítulo de rastreabilidade em 26. |
| Escolha | A seção 6 antiga, de inventário de invariantes, corresponde hoje a [26](26-catalogo-historico.md) e à matriz de [19](19-catalogo-de-gates.md) §2; o capítulo 19 antigo, de correções, corresponde a esta página de decisões; o catálogo de 64 IDs vive em [26](26-catalogo-historico.md). |
| Consequência | A consulta histórica encontra o destino oficial; nenhum texto atual apresenta uma fonte anterior como autoridade normativa. |
| Arquivos afetados | [18](18-decisoes-registradas.md), [19](19-catalogo-de-gates.md), [26](26-catalogo-historico.md), [README](README.md). |
| Comando de prova | `bash tese/validar.sh` verifica links locais e a presença dos capítulos 00–26. |

## 17. D16 — Nomes dos doze princípios

| Campo | Registro |
|---|---|
| Gatilho | Quatro nomes históricos — baixo raio de explosão/reversibilidade, documentação como contexto executável, sem magia e ordem e previsibilidade — não aparecem como entradas da lista normativa de doze princípios. |
| Contexto | Quem compara inventários precisa entender que a divergência é nominal: os mecanismos sobrevivem em princípios, gates e capítulos com outros nomes. |
| Alternativas testáveis | Acrescentar os quatro nomes à lista e medir treze ou dezesseis entradas onde o contrato diz doze; apagá-los sem ponte e medir a perda de rastreabilidade; manter a lista de doze e mapear os nomes antigos para os mecanismos atuais. As duas primeiras quebram a lista fechada; a terceira preserva a norma e a história. |
| Custo | Uma nota de relacionamento em [02](02-principios.md) e esta página; nenhum gate novo. |
| Escolha | A lista normativa continua sendo a de [02](02-principios.md). Baixo raio de explosão/reversibilidade sobrevive em derivado não é verdade, erro que ensina, fronteira de propriedade e no orçamento de `[3]` costuras; documentação como contexto executável em metadados legíveis por máquina, um caminho de ouro e verificação como especificação; sem magia em contrato público explícito, derivado não é verdade e `determinism.injected`; ordem e previsibilidade em comandos determinísticos, verificação como especificação e `dispatch.fail_loud`. |
| Consequência | Nenhum quinto princípio surge por sinônimo; a busca por nome histórico encontra o mecanismo verificável. |
| Arquivos afetados | [02](02-principios.md), [17](17-glossario.md), [18](18-decisoes-registradas.md), [26](26-catalogo-historico.md). |
| Comando de prova | `bash tese/validar.sh` confere o enum de `nature` e a lista de capítulos; a tabela de doze linhas em 02 permanece intacta. |

## 18. D18 — Razão agregada e custo até primeira edição correta

| Campo | Registro |
|---|---|
| Gatilho | Duas grandezas diferentes — razão por decisão correta em lote e bytes/voltas até a primeira edição correta — circulam com nomes intercambiáveis. |
| Contexto | Um pacote maior com contrato correto pode reduzir voltas, e um pacote curto ambíguo pode aumentá-las; fundir as grandezas inverte a conclusão. |
| Alternativas testáveis | Publicar só a razão e medir a perda do sinal de primeira edição; publicar só o sinal de primeira edição e medir a perda da razão; nomear as duas separadamente e medir a correção da leitura. As duas primeiras escondem partes da conta; a terceira preserva os dois sinais. |
| Custo | Dois nomes distintos no glossário, em [21](21-medicao-do-agente.md) e nos sinais componentes. |
| Escolha | `tokens por decisão correta` é a razão agregada em lote, com fórmula em [21](21-medicao-do-agente.md) §1; `custo até primeira edição correta` é grandeza distinta, observada por `tokens_to_first_correct_edit`, `turns` e `files_opened`. |
| Consequência | Nenhuma das duas é confundida com tamanho bruto de prompt ou com `medicoes.jsonl`, que mede sinais do runner. |
| Arquivos afetados | [00](00-resumo-executivo.md), [01](01-tese.md), [15](15-medicao.md), [17](17-glossario.md), [21](21-medicao-do-agente.md). |
| Comando de prova | A fórmula em [21](21-medicao-do-agente.md) §1 e a linha `agent-measure/1` com `ctx_bytes`, `turns` e `correct_decisions` separados. |

## 19. D17 — Latência como alvo declarado

| Campo | Registro |
|---|---|
| Gatilho | Feedback serial caro faz o agente parar de testar; suíte completa não pode ser mecanismo de aprendizado. |
| Contexto | Operador precisa de resposta legível em terminal simples; pessoa que usa leitor de tela precisa do mesmo dado sem cor e sem terminal moderno. |
| Alternativas testáveis | Medir apenas a suíte completa e observar voltas; medir o loop do módulo e observar redução de voltas. A suíte permanece gate final, não ferramenta de decisão. |
| Custo | Orçamento por verbo precisa ser declarado e medido; diferença de runner é explicitada, nunca atribuída à linguagem. |
| Escolha | Alvos de projeto: `ctx` abaixo de um segundo, `test` em segundos, `verify --strict` abaixo de um minuto, `index` em segundos e geração de caso de uso abaixo de um segundo. São alvos, não medições publicadas. |
| Consequência | `./run.sh measure` publica `elapsed_ms` para teste + verificação + golden dentro do runner; `runner: native|podman` declara o custo de inicialização. |
| Arquivos afetados | [02](02-principios.md), [04](04-contrato-e-cli.md), [14](14-implementacao.md), [15](15-medicao.md), [20](20-cli-e-operacao.md), [21](21-medicao-do-agente.md). |
| Comando de prova | `./run.sh measure` e `cd tese/exemplos && ./medir.sh`; nenhum número de latência é copiado de execução anterior. |

---

[05 — Ciclo de decisão](05-ciclo-de-decisao.md) · [19 — Catálogo de gates](19-catalogo-de-gates.md) · [20 — CLI e operação](20-cli-e-operacao.md)
