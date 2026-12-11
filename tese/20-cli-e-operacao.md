# 20 — CLI e operação

`repo` é a superfície de máquina da tese e a superfície de operação do módulo. Um agente em contexto
limpo, um operador em terminal simples e uma pessoa usando leitor de tela leem o mesmo contrato:
nome estável, entrada declarada, saída orçada, erro acionável e comando de prova
([04 — Contrato e CLI](04-contrato-e-cli.md), [14 — Implementação](14-implementacao.md)). A tese
não oferece uma segunda interface para "modo humano": a mesma verdade é percebida e operada por
teclado, CLI, voz e projeção visual, derivada de `semantic`
([06 — Universalidade](06-universalidade.md)).

## 1. Matriz verbo × entrada × saída × erro × exit × estado em disco

`stdout` contém apenas dado; `stderr` contém log. Com `--json`, `stdout` é sempre
`{success, command, data?, error, warnings?}`. Erro estruturado é
`{code, message, reproduce, hint?, retryable?}`. `message` usa o token canônico por extenso e descreve o efeito
para quem usa o produto; `reproduce` contém um comando que existe; `hint` dá a próxima ação sem
repetir valor sensível; `retryable` é explícito
([07 — Invariante de confiança](07-confianca.md), [23 — Segurança operacional](23-seguranca-operacional.md)).
Códigos congelados: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config · `8` schema ·
`70` interno. Exit novo exige matriz de aceite e golden; nenhum código é importado de outro
sistema por familiaridade ([18 — Decisões registradas](18-decisoes-registradas.md), §13).

| Verbo | Entrada | Saída | Erro principal | Exit | Estado em disco |
|---|---|---|---|---|---|
| `repo gen [--check]` | Manifesto, contratos, política de geração; `--check` compara bytes | Árvore canônica e derivados; com `--json`, envelope com `data.generated` | Schema inválido (`8`), arquivo gerado divergente (`4`) | `0`, `4`, `8` | Cria ou atualiza `index.json`, fakes, fixtures e pares golden `.json` + `.meta.json`; `--check` não escreve |
| `repo index [--all]` | Manifestos ordenados por `(id, token)`; `--all` para varredura global | `manifestsHash` e entradas por módulo; `data.index` | Escopo ausente sem `--all` (`2`), manifesto ausente (`3`) | `0`, `2`, `3` | Grava `index.json`; nenhum manifesto é editado |
| `repo ctx module=X [--brief\|--full-content]` | `module`, orçamento, opção de revelação; conjuntos fechados | Pacote ordenado que termina com `repo verify module=X`; `included`, `dropped`, `reason` | Módulo fora do conjunto (`2`), orçamento impossível (`2`) | `0`, `2` | Nenhum; golden nunca entra no pacote, sidecar nunca entra |
| `repo test module=X` | `module` declarado | Resumo de testes com nomes comportamentais; logs em `stderr` | Módulo desconhecido (`3`); falha de teste é sinal do runner, nunca promovida a "pronto" | `0`, `3` | Nenhum; pronto só com `verify` |
| `repo verify module=X [--all] [--strict]` | `module` ou `--all`; gates em ordem fixa | Envelope com lista acumulada `{id,status,file,line,hint,ms}`; lote com `{processed, failed, errors[]}` | Gate falho com arquivo, linha e dica; variedade global sem `--all` (`2`) | `0`, `2`; com `--strict`, `failed > 0` dá não zero | Nenhum; relatório é dado, não verdade |
| `repo run op=<id> [--projection <kind>] [--dry-run]` | `op.id` do registro fechado; projeção de conjunto fechado; preferências do root | Projeção `semantic` por padrão; `json`, `summary`, `trace`, `visual`, `voice` ou `cli` derivadas | `unmatched.error` com código observável `unmatched.operation` (`2`); schema (`8`) | `0`, `2`, `8` | Nenhum sem efeito declarado; efeito consequente exige `dry-run` com diff e confirmação |
| `repo replay module=X trace=<id>` | Trilha selada com política assinada | Resultado reidratado comparado a golden normalizado | `policy.mismatch` (`4`), `ast.signature` (`8`), `ast.version` (`8`) | `0`, `4`, `8` | Nenhum; auditoria é projeção da trilha, não nova porta por omissão |
| `./run.sh all\|test\|verify\|demo\|golden\|measure` | Subcomandos fixos da superfície de máquina dos exemplos | `all`: testes + verificação + demonstração; `demo`: `semantic`; `golden`: payload `.json`; `measure`: envelope de medição | Gate falho, comando ausente ou golden divergente | `0` ou não zero | `measure` lê derivados; nenhum subcomando imprime sidecar |

Quando o erro vai para humano, `lang` acompanha a superfície e o estado aparece como `status` no
`SemanticNode`, nunca apenas por cor, cadeado ou posição.

## 2. Revelação progressiva e orçamento

| Opção | Contrato | O que não faz |
|---|---|---|
| `--brief` | Padrão. Ordena o pacote: `MODULE.md` → contrato → caso de uso → teste → regra pura → receita quando há tarefa repetida → comando de prova. Respeita o orçamento e declara `included`, `dropped`, `reason`. | Nunca remove informação necessária a teclado, leitor de tela, contraste, escala de texto, idioma, estado ou alternativa de mídia. Universalidade é construída na saída, não opção de `verbose`. |
| `--full-content` | Opt-in. Inclui o conteúdo integral dos papéis quando a tarefa exige leitura completa. | Não inclui golden, sidecar, segredo, ator nem caminho absoluto. |
| `--all` | Exigido para varredura global de índice e verificação. Sem escopo e sem `--all`, exit `2`. | Não transforma comando local em varredura silenciosa. |
| `dropped` / `reason` | Toda saída orçada nomeia o que ficou de fora e por quê; quando a tarefa toca superfície de produto, `reason` nomeia meio e população afetados. | Não devolve corte mudo nem "resumo" que esconde exclusão. |
| `--dry-run` | Mostra o diff da operação consequente antes do efeito. | Não autoriza; o sistema de destino autoriza por requisição. |

Hierarquia de busca, em ordem: manifesto/token → AST ou símbolo → grep exato → semântica → pergunta
ao humano como último recurso. Busca semântica primeiro desloca decisão para o modelo e aumenta
voltas; a pergunta de exclusão não é etapa da busca, é resposta no contrato
([01 — Tese](01-tese.md), [02 — Princípios de forma](02-principios.md)).

## 3. Conjuntos fechados e sugestão

`module`, `op` e `projection` vêm de listas declaradas no manifesto e no índice. Valor inválido
devolve as opções válidas e uma sugestão; nunca cai em ação padrão. Lista aceita repetição ou
vírgula, nunca espaço. Forma por espaço é ambiguidade: `module=a b` não é dois módulos.

**Algoritmo de sugestão de conjunto fechado.** A recomendação é determinística e não usa modelo:

| Passo | Regra |
|---|---|
| 1 | Normalizar a entrada: minúsculas, remover `:`/`-`/`_` e acentos para comparação; manter a forma original no erro. |
| 2 | Para cada opção do conjunto, calcular distância de Levenshtein limitada entre a entrada normalizada e a opção normalizada. |
| 3 | Escolher a menor distância; empate é resolvido por ordem lexicográfica da opção canônica. |
| 4 | Se a menor distância exceder metade do comprimento da opção, não sugerir: devolver apenas a lista completa. |
| 5 | `issu` → `issue_invoice`; `invoic` → `issue_invoice` por empate resolvido; `xyz` → lista sem sugestão. |

A sugestão é envelope de erro, não autorização: ela nomeia uma opção declarada e nada mais. O
destino continua autorizando a operação por requisição
([13 — Despacho por dado](13-despacho-por-dado.md)).

## 4. Lote e modo estrito

Entrada com mais de um item devolve `{processed, failed, errors[]}` em schema fechado:
`processed` conta sucessos, `failed` conta falhas e `errors[]` repete o erro estruturado de cada
item com o identificador do item. Nenhum `except`, `catch` ou ramo de "melhor esforço" transforma
trabalho parcial em sucesso. `repo verify --strict` falha com `failed > 0`; sem `--strict`, o
relatório ainda expõe `failed` e `errors[]`, mas o exit pode ser `0` para inspeção. O modo estrito
é decisão de operação, não afrouxamento de contrato.

| Situação | `processed` | `failed` | `--strict` | Consequência |
|---|---|---|---|---|
| Todos os itens válidos | n | `0` | `0` | Lote pronto |
| Um item com schema inválido | n−1 | `1` | não zero | Erro com `code`, `reproduce` e identificador do item |
| Um item sem autorização no destino | n−1 | `1` | não zero | Efeito não acontece; destino autoriza por requisição |
| Exceção capturada para "continuar" | não reportada | não reportada | — | Proibido: falha mascarada é pior que falha explícita |

## 5. Latência-alvo e medição

| Comando | Alvo de projeto | O que é medido | Onde aparece |
|---|---|---|---|
| `repo ctx module=X --brief` | Abaixo de um segundo | Tempo até o pacote ordenado e orçado | `ctx` com `ms` quando aplicável |
| `repo test module=X` | Segundos | Testes do módulo, nomes comportamentais | `./run.sh measure`, campo `elapsed_ms` |
| `repo verify --strict` | Abaixo de um minuto | Gates em ordem fixa, relatório acumulado | `./run.sh measure`, campo `elapsed_ms` |
| `repo index` | Segundos | Geração do índice e comparação de manifestos | `index.fresh` |
| `repo gen use-case` | Abaixo de um segundo | Geração de caso de uso e prova colocalizada | `gen.only_path` |

São alvos de projeto, não números publicados. `elapsed_ms` mede teste + verificação + golden dentro
do runner; quando há contêiner, o custo de iniciá-lo entra em `elapsed_ms` e `runner: podman`
declara a diferença. Nenhuma diferença de inicialização é atribuída à linguagem
([15 — Medição](15-medicao.md), [21 — Medição do agente](21-medicao-do-agente.md)).

## 6. Golden, sidecar e derivação

`golden/<módulo>/<verbo>.json` é payload puro: pequeno, normalizado, versionado pelo schema do
contrato, sem timestamp gerado, id aleatório, caminho absoluto, ator, e-mail ou segredo. Saída
grande vira `sha256` mais seed ou fixture mínima. Golden nunca entra em `ctx` e muda só com mudança
intencional de contrato registrada em decisão ligada ao diff
([14 — Implementação](14-implementacao.md), [18](18-decisoes-registradas.md) §12).

O sidecar `golden/<módulo>/<verbo>.meta.json` tem exatamente oito chaves em ordem fixa:
`format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`,
`golden_sha256`. `format` é `golden.meta/1`; `input_fingerprint` é `sha256:` mais 64 hex sobre a
forma canônica da entrada, sem valor cru; `golden_sha256` é o hash do `.json` correspondente, o
mesmo publicado por `run.sh measure`. `repo gen --check` compara os bytes do par;
`gen.only_path` falha se o sidecar estiver ausente, divergente ou editado à mão. `run.sh golden`
imprime só o `.json`; nenhum subcomando expõe o sidecar. `secrets.absent` varre o par inteiro, com
a mesma dica redigida e `value_echoed:false`.

## 7. CLI como superfície de operador

| Regra | Mecanismo | Falha que evita |
|---|---|---|
| `stdout` é dado, `stderr` é log | Envelope único; pipes e redirecionamentos não misturam progresso com contrato | Operador que filtra JSON recebe texto de log |
| Saída legível sem cor e sem terminal moderno | Estado e severidade em texto no `SemanticNode`; símbolos não são única codificação | Quem usa terminal antigo, leitor de tela ou alto contraste perde informação |
| Idioma e fuso explicitados | `lang` da superfície; log com fuso declarado; preferências resolvidas no composition root | Operador interpreta prazo e timestamp no fuso errado |
| Erro com próximo passo | `reproduce` executável e `hint` sem valor sensível | Volta exploratória depois de cada falha |
| Efeito consequente nomeado | `dry-run` com diff e confirmação; destino autoriza | Publicar, cobrar, enviar, apagar, alterar permissão ou deploy sem revisão |

A CLI não é "modo avançado" nem adapter de acessibilidade: é um dos meios derivados da mesma
operação. Handler paralelo de teclado, voz ou ponteiro cria modo separado e é recusado
([22 — Universalidade em produto](22-universalidade-em-produto.md)).

## 8. ADR ligada ao diff e sua fiscalização

Uma página de decisão é obrigatória quando a mudança abre costura além das três declaradas, muda
contrato público, cria porta de persistência ou telemetria, extrai serviço, introduz DSL/gerador/
padrão/gate novo, renuncia a meio considerado padrão ou afrouxa default seguro
([05 — Ciclo de decisão](05-ciclo-de-decisao.md)). A página contém gatilho, contexto, população
afetada, alternativas testáveis, custo, escolha, consequência e comando de prova; o template está
em [18](18-decisoes-registradas.md) §1.

`verify.only_gate` falha quando a decisão é exigida e o arquivo não está no diff: o erro traz
código, caminho esperado e o gatilho que tornou a página obrigatória. A fiscalização não lê
intenção em prosa: compara o diff com os gatilhos declarados no manifesto e com a presença do
arquivo de decisão. Quando o gatilho de reavaliação dispara, o texto volta ao código; quando não
dispara, a página permanece anexada ao diff que a introduziu, não a um relatório posterior.

---

[04 — Contrato e CLI](04-contrato-e-cli.md) · [18 — Decisões registradas](18-decisoes-registradas.md) · [19 — Catálogo de gates](19-catalogo-de-gates.md)
