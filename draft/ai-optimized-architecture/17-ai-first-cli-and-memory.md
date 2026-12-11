# 17 — Lições do knudge: CLI como protocolo e memória como gráfico

Este arquivo responde a uma pergunta concreta: **o que exatamente torna o knudge tão agradável de
usar, de implementar e de explicar a um agente?** A análise foi somente-leitura sobre
`../../one/knudge/` (os caminhos citados são relativos à raiz do checkout). Ela complementa
[16-data-driven-philosophy.md](16-data-driven-philosophy.md): lá veio a filosofia da informação; aqui
vem a **superfície e a mecânica de confiança**.

O critério continua o de [06-reflection-invariants.md](06-reflection-invariants.md): um aspecto só
entra se reduzir descoberta, decisão ou verificação **e puder ser provado sem conversa**.

## 1. Os nomes que faltavam

O que causa admiração não é uma técnica única, mas um conjunto de decisões com nomes precisos:

| Nome | O que é |
|---|---|
| **Superfície de máquina** | CLI cuja saída é contrato: canais separados, envelope estável, exit codes congelados. |
| **Protocolo estático × estado retomável** | `prime` é byte-idêntico por versão; `rewind` é dinâmico, orçado e retomável 1:1. |
| **Revelação progressiva** | O pipe dá ponteiros; o corpo aparece só para o hit que decide. |
| **`why` fechado, `channels` abertos** | A explicação é enum; a contribuição de cada canal é numérica e auditável. |
| **Identidade endereçada por conteúdo** | O id deriva da afirmação normalizada; o prefixo é histórico, nunca reescrito. |
| **Buscar antes de gravar** | Toda escrita passa por uma fase de proposta com limiares calibrados. |
| **Âncora = onde, aresta = como** | O arquivo é o único link para o código; a relação entre notas é um dos 12 tipos fechados. |
| **Derivações em vez de campos que mentem** | Confiança, papel, modo, progresso, impacto e expiração são funções puras, não estado gravado. |
| **Nomeação antes de mutação** | `learn`/`compact`/`prune` propõem; `forget`/`write` aplicam sob aceite explícito. |
| **Evidência fecha trabalho** | `task close` exige resultado de validator; `outcome` é inferido, nunca declarado. |
| **Envelhecimento como dado** | Shelf-life por classe, renovação por uso que só estende, decaimento que só propõe. |
| **Degradação com `warnings[]`** | Canal opcional fora do ar devolve resultado parcial; `strict` é config de projeto, não flag. |
| **Commit em estágio** | `tmp + rename`, nota antes do evento, rebuild double-buffer, lock RAII sem roubo. |
| **Determinismo como erro de compilação** | Relógio/FS/RNG/HashMap/panic proibidos por lint no núcleo puro. |
| **Borda catalogada** | Cada borda potencial tem mitigação e o teste que a trava. |
| **Matriz de aceite por verbo** | Para cada comando: pipe, envelope, erro, exit e estado esperado em disco. |
| **Fronteira read-only da memória do agente**| O knudge indexa; o agente possui. Nenhum `migrate`, nenhuma escrita no shard alheio. |
| **Docs como produto de superfície** | `llms.txt`, `SKILL.md`, `prime`, guia por comando e ADRs são entregáveis, não afterthought. |
| **Honestidade de adoção** | O quickstart diz explicitamente quando **não** adotar. |

## 2. Superfície de máquina: a CLI como contrato

| Padrão | Evidência | Mecanismo | Benefício para o agente | Onde entra |
|---|---|---|---|---|
| Canais separados | `SKILL.md:39,144`; `llms.txt:22-23`; `17_matriz_aceitacao.md:6,84`; `crates/knudge-cli/src/output.rs:3,55` | `emit_stdout` para dado, `emit_stderr` para log; `--json` nunca é poluído | Zero decisão sobre "qual parte é dado"; `--json 2>/dev/null \| jq .` sempre válido | `INV-46 stdio.contract` |
| Envelope único | `wiki/usage/02_ciclo.md:97-105`; `envelope.rs:29,63` | `{success, command, data?, error?, warnings?}` em todo verbo; campos novos são aditivos | Um parser para todos os comandos; variação não quebra consumidor | `INV-46` |
| Exit codes congelados + `retryable` | `crates/knudge-core/src/error.rs:73,129,185`; `17_matriz_aceitacao.md:6-8` | `2` uso · `3` not found · `4` conflict · `5` io · `6` timeout · `7` config · `8` schema · `9` unsafe · `70` internal (`101` panic); retry só em `Timeout` | "Mude a entrada" vs. "tente de novo" sem ler prosa | `INV-47 exit.frozen` |
| Sentinelas de borda | `SKILL.md:146`; `output.rs:56-61`; `D152` | `EPIPE → 0`; busca vazia → `[no_results]`, exit 0 | `kd … \| head` e "vazio" não viram falso negativo em pipeline | `INV-47` |
| Conjuntos fechados com correção | `SKILL.md:102-122`; `schema/suggest.rs:44,60-63`; `D212` | Valor inválido → lista completa + "você quis dizer" por distância; flag ausente não valida | Erro acionável em uma edição, sem abrir docs | `INV-48 closed.sets` |
| Listas sem ambiguidade | `SKILL.md:124-129`; `D210`; `tests/list_args.rs` | `--tag a --tag b` ≡ `--tag a,b`; forma por espaço não existe; texto livre nunca dividido; `--params '<json>'`/`-` para arrays | Uma sintaxe para toda flag de seleção; nenhum valor silenciosamente descartado | `INV-49 list.unambiguous` |
| Escopo obrigatório | `llms.txt:191-193,327-329`; `D143/D144` | `map`, `ask --rank`, `maintenance learn/compact/prune`, `task list` sem filtro nem `--universe` → exit 2 | Varredura cara nunca acidental; `--universe` é opt-in explícito | `INV-50 scope.required` |
| Revelação progressiva | `busca.md:116-121`; `cli/commands/ask/render.rs:24-108`; `D161` | 1º hit com corpo, 2–5 truncados a `preview_chars=280`, 6+ só `id\|statement\|score\|why`; `--brief`/`--full-content` | Contexto gasto só onde há decisão; o corte é recuperável por `--id` | `INV-51 disclosure.gradual` |
| `why` fechado, contribuições abertas | `retrieval/why.rs:12-68`; `busca.md:123-127`; `D151` | Enum de 7 motivos com prioridade fixa; `channels` numérico por canal no `--json`; pipe inalterado | Coluna parseável + diagnóstico de ranking sem LLM | `INV-63 why.closed` |
| Anti-patterns no skill do agente | `SKILL.md:212-223,234-245` | Nove proibições nomeadas (gravar sem `ask`, inventar id, `--type task`, aresta por flag, log no stdout, fechar sem `outcome`…) + checklist final | A proibição viaja com o agente; não precisa ser inferida do código | disciplina + `INV-11` |
| Matriz de aceite + catálogo de bordas | `17_matriz_aceitacao.md:1-12`; `wiki/specs/DIVERGENCES.md:4-8` | Cada verbo tem pipe/envelope/erro/estado; cada borda tem risco, mitigação e teste que a trava | Mapa de impacto legível por IA; nenhuma mudança "sem teste dono" | `INV-60 edge.catalog` |

**Único ponto de entrada:** `kd` sozinho é `kd help` (exit 0) e `kd <verbo>` sem args mostra o help
do verbo (`16_cli_surface.md:29,137`; `17_matriz_aceitacao.md:18,20,85`). O posicional é sempre
conteúdo — corpo em `write`/`task new`, query em `ask`; ids e afirmações vão em `--id`/`--summary`
(D140). Isso é a instância concreta do nosso `INV-49`: **metadado nunca disputa o posicional**.

## 3. Sessão: protocolo estático e handoff orçado

| Padrão | Evidência | Mecanismo | Benefício | Onde entra |
|---|---|---|---|---|
| `prime` byte-idêntico por versão | `wiki/usage/04_prime.md:5,9-10,70`; `D57/D166`; snapshot `golden/knudge/prime.json` | Texto estático, compacto por default, `--long` sob demanda, em inglês token-optimized; snapshot de contrato pequeno trava prosa nova | Protocolo colado uma vez por sessão; mudança não intencional é teste vermelho | `INV-62 protocol.static` |
| `rewind` com orçamento e `next:`/`fresh:` | `handoff/budget.rs:14-80`; `handoff/manifest.rs:17-68`; `16_cli_surface.md:146-167` | `ceil(chars/4)`, `DEFAULT_BUDGET=4000`, `MIN_TAIL=100`, `dropped` explícito; `next:` por impacto, `fresh:` = `stale/expiring/pending` | Custo previsível; o agente sabe o que foi cortado e o que está obsoleto | `INV-52 handoff.budgeted` + `INV-43` |
| `context_id` e retomada 1:1 | `handoff/context.rs:14-85`; `D88/D227` | `ctx_<base36(hash(texto))>` em `.idx/contexts/`; `--resume` devolve bytes idênticos; `--with-refs` é opt-in com id próprio | Retomar não re-executa retrieval; variante enriquecida não muda o default | `INV-52` |
| Ordem por confiança derivada | `handoff/manifest.rs`; `ARCHITECTURE.md` §10 | `star*100 + foundational*50 + tactical*20 + observational*10`, desempate por data/id | O próximo agente começa pelo que é confiável e acionável | `INV-43 ctx.hot_first` |
| Custo medido fora do runtime | `bench/custo.md`; `D229` | `bytes_counterfactual/bytes_out` em bancada; nenhum `.idx/token_log`, nenhum verbo novo | Prova econômica sem criar segunda verdade nem custo por leitura | `INV-18 metrics.observed` |

> **A distinção que importa:** `prime` responde "como se usa esta memória"; `rewind` responde "onde
> eu estava". Misturá-los é o que faz protocolos de agente crescerem sem limite. Aqui a separação é
> um contrato de bytes, não uma preferência de estilo. `[INFERENCE]` O benefício de cache e de
> retomada é deduzido do desenho; o mecanismo (snapshots de contrato, `context_id`) é observado.

## 4. Memória como gráfico de verdades

| Padrão | Evidência | Mecanismo | Benefício | Onde entra |
|---|---|---|---|---|
| Verdade, auditoria e derivados nomeados | `wiki/specs/persistencia.md:10-22`; `ARCHITECTURE.md` §5; `retrieval/index/mod.rs:1-12` | `notas/` é verdade; `eventos/` é auditoria; `.idx/` (índice, âncoras, drift, uso, sugestões, contextos) é descartável; `INDEX_FORMAT` invalida; remoção dispara `purge_derived` | Nunca há duas verdades; rebuild byte-idêntico; recuperação previsível | `INV-10 index.fresh`, `INV-45 derived.generated` |
| ID endereçado por conteúdo | `schema/id.rs:11,19-33`; `wiki/specs/TOON.md:127-132`; `D01/D95` | `id = <prefixo>_base36(8)(SHA-256(type + U+001F + normalize(statement)))`; reclassificar não reescreve; `body_hash` cobre statement + corpo | Retry idempotente; arestas sobrevivem à mudança de tipo; edição invalida derivado | `INV-64 id.derived` |
| Buscar antes de gravar, em duas fases | `escrita-e-dedup.md:17-35`; `write/dedup/mod.rs:21-32,161-215` | Recall lexical de candidatos + Dice; `<0,75` cria, `[0,75,0,92)` mescla, `≥0,92` rejeita; `≥256` notas densas usam MinHash/LSH **só para propor** | A memória cresce por adição verificada; escala sem fundir silenciosamente | `INV-53 propose.accept` |
| Âncora é "onde"; aresta é "como" | `ARCHITECTURE.md` §7; `graph/extract.rs:1-8,48`; `graph/suggestions.rs:1-10` | 12 `EdgeKind` em frontmatter; regex/wikilinks viram sugestão em `.idx/suggestions.jsonl`; `expand` percorre só o explícito | O LLM pode sugerir sem contaminar o grafo; a memória fica situada no working set | `INV-59 edges.explicit` |
| Tarefa como view derivada | `tarefas.md:4,37-40,76-95`; `task/{role,mode,progress,impact}.rs` | Marcador no corpo é verdade; `results_in` é projeção; papel, modo, progresso, impacto e fluxo são funções puras do grafo/log | Hierarquia legível sem ferramenta; nenhum campo de status que mente | `INV-55 derived.not_stored` |
| Evidência fecha trabalho | `health/evidence.rs:67-125`; `D55`; `lifecycle/beta.rs:16-57` | Validators rodam na borda; `outcome` inferido da severidade; `Beta(1+s,1+f)` + limite inferior de Wilson; confirmação tarefa→nota pela âncora compartilhada | "Concluído" é lastro; 1 sucesso não empata com 20; fechar trabalho confirma conhecimento sem escrever nota | `INV-54 close.evidence` |
| Envelhecimento como dado | `ciclo-de-vida.md:11-25`; `lifecycle/{retention,usage,plan}.rs` | `foundational` nunca expira; `tactical=365`, `observational=30`; sucesso estende 50% e reseta a origem; uso **só estende**; `Expired`/`AnchorDecay`/`Contradicted`/`Defeated`/`Drifted` só propõem, `forget` exige evidência e confiança < 0,5 | Conhecimento obsoleto é sinalizado, não apagado por ruído; `review` ≠ `forget` | `INV-53`, `INV-55` |
| O agente possui a fonte; o knudge só indexa | `wiki/specs/fontes.md:15-17,33-37,175`; `corpus/source.rs:1-10`; `D218–D224` | Um shard `<agent_id>.jsonl` por escritor; `O_APPEND`, leitura concorrente sem lock; linha ruim é skip + warning; sem `kd ai migrate` e sem escrita na fonte | Nenhum adaptador por agente; crash de um escritor não corrompe outro; contrato é o documento, não o schema interno | `INV-61 agent.source.readonly` |
| Emissão canônica, leitura tolerante | `wiki/specs/TOON.md:11-15,79-86`; `schema/frontmatter.rs:37-40,69-92` | 31 chaves em ordem fixa, opcionais omitidos nunca `null`; chave desconhecida: erro no write, warning no read; tipo desconhecido: skip + orientação | Diff byte-estável e migração parcial sem derrubar comando | `INV-56 degrade.warned` |
| Data contract por espécie | `modelo-de-dados.md` §Data contract; `schema/slots.rs` | `decision`→Alternativas/Por quê/Consequência; `error`→Causa/Correção; `risk`→Probabilidade/Impacto; casamento por cabeçalho com fold de diacríticos | Orientação de conteúdo sem novo schema rígido; aviso no default, erro só em `strict` | `INV-56` |

## 5. Engenharia de confiança

| Padrão | Evidência | Mecanismo | Benefício | Onde entra |
|---|---|---|---|---|
| Portas para todo o mundo externo | `crates/knudge-core/src/ports/mod.rs:21,27,33,65,98`; `ARCHITECTURE.md` §3 | `Clock`, `Rng`, `Env`, `Fs`, `Git`, `HookRunner`, `Logger`, `Embedder` como traits `Send + Sync`; adaptadores `std` isolados | Tempo, FS e Git trocáveis sem tocar no domínio; comportamento replayable | `INV-14 determinism.injected`, `INV-58` |
| Fakes com injeção de falha | `ports/fakes/mod.rs:23,57,95,120,209,234`; `ports/fakes/fs/faulty.rs:14,35,40` | `FixedClock`, `SeqRng`, `FakeEnv`, `FakeGit`, `NoopHookRunner`, `RecordingLogger`; `FaultyFs` falha escritas/renames por `needle` | Crash, lock e concorrência testados sem sistema operacional | `INV-58 determinism.linted` |
| Determinismo como erro de compilação | `clippy.toml:114-145`; `Cargo.toml:31-101,142-147`; `plan/implementation/15_clippy_config.md:17-29` | Valores proibidos em `clippy.toml` (`Rc`/`RefCell`/`HashMap`/`SystemTime::now`/`process::exit`/`panic!`) **e** níveis em `[workspace.lints]` — as duas camadas são necessárias | O agente não precisa auditar iteração, relógio ou aleatoriedade: o compilador audita | `INV-58` |
| Commit em estágio e leitura nunca parcial | `store/mod.rs:159`; `store/commit.rs:3-18`; `store/rebuild.rs:15,66-92`; `store/lock.rs:38,46,59,69,83,113,124` | `write_atomic` com tmp+`rename` no mesmo dir; nota antes de evento; `.idx.new/` + rename com `DropGuard`; lock `O_EXCL`, stale 30 s, reclaim por rename, RAII | Pior caso é nota sem evento (recuperável), nunca evento órfão nem índice pela metade; dois processos não sofrem *lost update* | `INV-57 commit.staged` |
| Varredura que não rouba lock vivo | `DIVERGENCES.md §88`; `store/tests/sweep.rs:11` | Só `*.tmp`/`*.stale` antigos são removidos; `.locks/` nunca é varrido | Reinício após crash limpa lixo sem destruir trabalho de outro agente | `INV-57` |
| Erro como valor fechado + redação no logger | `error.rs:13,36-67,73,129`; `logging.rs:14-32,44-70`; `adapters/hook.rs:53-85` | `#[non_exhaustive]`, `Error::io(path, src)`, `[REDACTED:<tipo>]`, hooks sem shell com timeout e kill de grupo | Erro é dado; logs podem colados em prompt sem vazar segredo; nenhuma interpolação de shell | `INV-47`, `INV-15`, `INV-29` |
| `doctor` e `--fix` idempotente | `llms.txt:251-260`; `ARCHITECTURE.md` §11 | 13 checks; `healthy` só com zero achados, advisório = `degraded`; `--fix` corrige só o reversível | Saúde é sinal de máquina, não opinião; reparo não reescreve conhecimento | `INV-60 edge.catalog` |
| Docs como produto de superfície | `SKILL.md:212-245`; `llms.txt`; `wiki/usage/README.md:65-75` | Protocolo injetado em `AGENTS.md` e skill versionada; um guia por verbo; `llms.txt` como índice para modelo; anti-patterns e checklist no próprio skill que o agente carrega | Descoberta acontece antes da primeira ferramenta; regras viajam com o agente | `INV-62`, `INV-11` |

## 6. O que entra agora, o que espera, o que não copiar

| Prioridade | Ideia | Gate |
|---|---|---|
| **Agora** | canais separados + envelope + exit congelado; conjuntos fechados com sugestão; escopo obrigatório; `prime` estático/`rewind` orçado | `INV-46..52`, `INV-62` |
| **Agora** | nomes: âncora/aresta, derivado/campo, proposta/aceite, evidência/fechamento | `INV-53..55`, `INV-59` |
| **Próximo** | id endereçado por conteúdo com prefixo histórico; `why` fechado e `channels` auditáveis; degradação com `warnings[]` e `strict` por projeto | `INV-56`, `INV-63`, `INV-64` |
| **Próximo** | commit em estágio com crash-injection; lints de proibição no núcleo; catálogo de bordas com teste dono | `INV-57`, `INV-58`, `INV-60` |
| **Depois** | shelf-life FSRS/confiança Beta no contexto gerado; shards read-only por agente; custo em bancada | `INV-53`, `INV-61`, `INV-18` |
| **Não trazer** | Rust, TOON, os 230 `Dxx` literalmente, worker/embeddings locais, `kd sync` como commit obrigatório | — |

O catálogo de `Dxx` do knudge é decisão **dele**, não receita para o nosso: o que importa é o
*mecanismo* de registrar a decisão, propagá-la aos documentos e travá-la com teste. A regra de ouro
do quickstart — "não adote se o corpus é minúsculo e estável" — também vale aqui: não transformar
cerimônia em arquitetura.

## 7. Invariantes adicionados

| ID | Invariante | Sinal observável | Gate | Melhoria garantida | Origem |
|---|---|---|---|---|---|
| INV-46 | `stdio.contract` | Log em stdout ou envelope divergente entre verbos | `--json 2>/dev/null` + snapshot canônico por verbo (`golden/knudge/<verbo>.json`) | Uma máquina lê a saída sem adivinhar | 17 |
| INV-47 | `exit.frozen` | Código novo/mudado sem matriz e snapshot canônico do verbo | Matriz por verbo + `golden/knudge/<verbo>.json` | Erro acionável sem prosa | 17 |
| INV-48 | `closed.sets` | Enum/flag de lista aceita valor fora do conjunto sem sugestão | Validação fechada com sugestão | Correção em uma edição | 17 |
| INV-49 | `list.unambiguous` | Forma por espaço, alias duplo ou posicional usado como metadado | Parser gate | Nenhum valor descartado em silêncio | 17 |
| INV-50 | `scope.required` | Varredura global sem filtro nem opt-in explícito | Exit 2 no comando | Custo e ruído nunca acidentais | 17 |
| INV-51 | `disclosure.gradual` | Saída default entrega corpo completo de todos os hits | Custo de contexto medido | Contexto gasto no hit que decide | 17 |
| INV-52 | `handoff.budgeted` | Handoff sem orçamento, `dropped` ou retomada 1:1 | Teste de bytes idênticos | Retomada sem re-busca e sem estouro | 17 |
| INV-53 | `propose.accept` | Escrita/merge/forget sem fase de proposta e aceite | Diff de propostas | Nenhuma mutação silenciosa | 17 |
| INV-54 | `close.evidence` | Tarefa fechada sem `outcome` inferido de validator | Gate de evidência | "Pronto" com lastro | 17 |
| INV-55 | `derived.not_stored` | Confiança, papel, progresso, impacto ou expiração gravados como campo | AST/schema gate | Uma verdade, N projeções sem mentira | 17 |
| INV-56 | `degrade.warned` | Canal opcional falha sem `warnings[]` ou muda exit | Envelope + `strict` config | Degradação visível sem falso verde | 17 |
| INV-57 | `commit.staged` | Escrita multiarquivo sem ordem segura ou rebuild parcial | Crash-injection + stress | Leitor nunca vê estado pela metade | 17 |
| INV-58 | `determinism.linted` | Relógio/FS/RNG/HashMap/panic diretos no núcleo | Lint de proibição | Determinismo checado pelo compilador | 17 |
| INV-59 | `edges.explicit` | Extração textual virada aresta canônica | Diff do grafo | Sugestão não contamina a verdade | 17 |
| INV-60 | `edge.catalog` | Borda ou verbo novo sem teste que o trava | Matriz + catálogo | Mapa de impacto legível por IA | 17 |
| INV-61 | `agent.source.readonly` | Ferramenta escreve na fonte de memória do agente | Permissão de escrita no adaptador | Posse clara, sem migração de schema alheio | 17 |
| INV-62 | `protocol.static` | Protocolo injetado muda com estado ou versão sem snapshot de contrato | `golden/knudge/prime.json` byte-idêntico; texto grande vira `sha256` + seed/fixture | Cache e retomada estáveis | 17 |
| INV-63 | `why.closed` | Motivo livre ou contribuição de canal ausente no `--json` | Enum + envelope | Explicação parseável e diagnóstico sem LLM | 17 |
| INV-64 | `id.derived` | Id inventado, reescrito na reclassificação ou `body_hash` divergente | Recálculo determinístico | Linhagem estável sob retry e movimento | 17 |

Os snapshots de contrato vivem em `golden/<módulo>/<verbo>.json`: são derivados, normalizados (sem
timestamps/ids/paths), versionados por schema e nunca carregados no `ctx`. Saídas grandes viram
`sha256` + seed/fixture mínima; uma troca só acontece por mudança intencional de contrato/ADR.

## 8. Riscos da adoção

| Risco | Correção |
|---|---|
| Copiar superfície de 15 verbos sem os 230 testes que a sustentam | Começar pelos invariantes, não pelos nomes; cada verbo novo entra com matriz de aceite |
| `strict` virar flag por chamada | É config de projeto: rigor muda com aceite, não com humor do agente |
| Avisos virarem ruído e serem ignorados | `freshness`, `warnings[]` e `pending_proposals` aparecem no envelope; `doctor` resume |
| Aproximação (LSH, embeddings) virar verdade | Toda aproximação só propõe; decisão passa pelo mesmo aceite |
| Doc gerada virar segunda fonte | Gerador é dono do derivado; `index.fresh` e `protocol.static` |
| "Não adotar" esquecido | Quickstart honesto: cerimônia sem consumidor é dívida, não arquitetura |

## 9. Frase-síntese

> O que você admira no knudge tem um nome: **a ferramenta é um protocolo legível por máquina, a
> memória é um gráfico de verdades com derivados descartáveis, e toda mutação passa por proposta,
> evidência e aceite**. Implementação bonita é consequência — o que a torna utilizável por IA é o
> fato de cada decisão custar menos do que a alternativa de adivinhar.

O desenho das tabelas de comportamento está em
[15-data-driven-dispatch.md](15-data-driven-dispatch.md); a filosofia de informação em
[16-data-driven-philosophy.md](16-data-driven-philosophy.md); o catálogo completo de invariantes em
[06-reflection-invariants.md](06-reflection-invariants.md).
