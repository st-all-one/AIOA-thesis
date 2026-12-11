# 18 — Revisão global: estado ideal, implementação completa e o corte necessário

> **Escopo:** revisão de todo o corpus `ai-optimized-architecture/`, com as buscas por invariantes,
> exemplos e decisões já feitas nas seções anteriores e com a revisão dos dois pilares.
> **Veredito:** o corpus é uma boa **exploração** e um péssimo **contrato**, e tratava a
> universalidade como fora de escopo. O que falta não é mais um documento: é menos documento, com
> mais coisa executável e com o produto gerado construído para quem o usa.
> Correções prioritárias aplicadas nesta revisão estão registradas em
> [`09-sintese-de-incorporacao.md`](../../reference/analise-por-referencia/09-sintese-de-incorporacao.md);
> a revisão dos dois pilares está em [19-two-pillars-corrections.md](19-two-pillars-corrections.md).
> A incorporação da segurança como invariante de confiança está em
> [20-seguranca-por-construcao.md](20-seguranca-por-construcao.md); a pesquisa está em
> [reference/seguranca/](../../reference/seguranca/README.md).

## 1. Veredito em uma frase

A arquitetura ideal aqui é um monólito modular onde **um módulo responde a cinco perguntas em poucos
arquivos, uma CLI responde por todas as mudanças, todo o resto é gerado ou descartado — e o produto
gerado é universal por construção em cada camada**.

O acúmulo atual conta a mesma história sete vezes: tese em `README.md:11`, `01:3`, `04:3`, `05:3`,
`06:1`, `07:1` e `15:1`. A taxonomia A/B/C é reimpressa em `README`, `01:7`, `02:10`, `04:9`, `05:12`
e `06:3`; o catálogo de invariantes é reproduzido em `06:5`, `02:10`, `05:12`, `15`, `16` e `17`.
Isso viola o próprio princípio de nome único (`01 §6.2`) e a própria regra de que derivado não é
verdade (`17`). A revisão dos dois pilares consolidou as fontes e removeu as reimpressões.

| Diagnóstico | Evidência | Ação |
|---|---|---|
| Teses excelentes, contrato operacional ausente | Não há `module.schema.json`, `repo`, gate ou teste dono entre os artefatos operacionais descritos; `auy/` é background | Tornar 18 a síntese executável; o resto vira evidência |
| 64 invariantes, 19 deles importados de outro produto | `06:54-118` | 14 de linha de base; resto condicional ou diferido |
| Nove métricas em `05`, nenhuma medida antes/depois | `05:5` | Reduzir a três métricas de custo; `metrics.observed` é diferido |
| Padrões e exemplos com código que não compila | `12:154,244,263`; `14:216,222,238,256`; `15:28` | Corrigir ou marcar como ilustração não-canônica |
| Nomes concorrentes para o mesmo mecanismo | Bridge/Strategy/projeções/strategies em `11:78`, `13:25`, `12:175`, `14:87` | **Registro de funções**: um nome, uma tabela |

## 2. Estado ideal — o que a arquitetura promete

Seis propriedades observáveis. Se alguma falta, o resto é prosa:

1. **Módulo autocontido.** Em poucos arquivos, um agente sem memória responde: entrada pública,
   operação principal, testes, comando de prova, dependências (`01:77-89`).
2. **Um único caminho.** `repo gen|ctx|test|verify` é a única forma de criar, ler e provar. Gerador
   é o único produtor da árvore canônica (`01:137`, `INV-17`).
3. **Verdade mínima.** Manifesto + papel de contrato público + teste são a verdade; índice, fake, fixture, doc de
   contexto e handoff são derivados com hash (`02:207-233`, `17:131`).
4. **Falha antes do erro.** Invariante é sinal observável → gate barato → erro acionável → medição
   (`06:30-49`). Se remover o gate por um run não muda o diff nem o custo, ele sai (`06:48`).
5. **Erro que ensina.** Todo erro tem `{code, message, reproduce, hint?, retryable?}`; `stdout` é dado,
   `stderr` é log, exit codes são congelados (`17:38-58`).
6. **Produto universal por construção.** Cada camada responde quem é excluído; a resposta está no
   contrato e no gerador. Universal é horizonte, não selo, e não dispensa tecnologia assistiva.
7. **Confiança por construção.** Linguagem é dado, efeito é declarado e limitado, proveniência é
   verificável. Nenhum prompt, descritor ou saída de modelo autoriza ação; o destino media.

Não promete eliminar complexidade de domínio, substituir modelagem, dispensar revisão de efeito
consequente, garantir segurança sem sandbox, permissões mínimas e fronteiras declaradas (`01 §8`). Também
não concede selo de universal, não substitui teste com pessoas diversas e não elimina leitores de
tela, Braille, voz ou ampliadores. Monólito modular é a linha de base; microserviço é exceção com
ADR ligado ao diff (`07`).

## 3. Implementação completa — o que seria construído

### 3.1 Artefatos do núcleo

| Artefato | Papel | Status hoje |
|---|---|---|
| `schema/module.schema.json` | Campos obrigatórios/opcionais do manifesto; único consumidor: `repo index`/`verify` | Ausente (`02:269`) |
| `repo` (uma CLI) | `gen`, `index`, `ctx`, `test`, `verify`; `handoff` só se houver memória persistente | Nomes citados, sem contrato implementado |
| `MODULE.md` | Verdade legível e machine-readable do módulo | Especificado (`02:52-110`) |
| Papéis obrigatórios (contrato, caso de uso, mundo, prova) | papéis obrigatórios, layout plano por padrão; `api/`, `use-cases/`, `adapters/`, `tests/` só por volume/evidência | Especificado (`02:15-50`) |
| `composition root` | Único lugar que escolhe implementações; nenhum `new`/`resolve` no caso de uso | Especificado (`02:139`, `INV-22`) |
| `index.json` gerado | token → módulo, contratos, eventos, tabelas, comandos, dependências | Especificado (`02:207`), não gerado |
| `golden/<module>/<verb>.json` | Snapshot **derivado** e pequeno do contrato por módulo/verb/invariante, normalizado (sem timestamps, ids gerados ou paths locais) e versionado pelo schema; saídas grandes viram `sha256` + seed/fixture mínima; nunca carregado em `ctx`; muda só com mudança intencional de contrato e ADR ligada ao diff | Ausente; política canônica em §3.4/§3.5 |
| `decisions/` | Um ADR por exceção, com alternativas descartadas | Difuso entre 04/07/15/16/17 |

Todo artefato daqui é julgado por três perguntas: reduz custo de descoberta, decisão e verificação;
quem é excluído na camada que ele toca; e quem pode agir, com que autoridade, se este conteúdo for
malicioso. Nenhuma das três é respondida por checklist final.

### 3.2 Papéis obrigatórios, layout plano por padrão

```text
<module>/
├── MODULE.md            # único documento: frontmatter curto + prosa curta
├── <contrato>           # significado público legível sem contexto oculto
├── <verbo>              # ação nomeada para quem lê e para quem usa
├── <mundo>              # I/O; operadores e integradores incluídos na decisão
└── <verbo>.test         # prova também do comportamento de uso do produto
```

Os **papéis** são obrigatórios; as pastas não. Comece plano, com os arquivos na raiz do módulo.
Abra `api/`, `use-cases/`, `adapters/` e `tests/` só quando volume ou evidência justificar:
mais de três casos de uso, mais de duas integrações externas ou mais de um store, mais de um
arquivo de contrato, ou quantidade de testes/framework que exija separação. Gates leem os papéis
declarados no manifesto e no índice gerado, nunca nomes de pasta. Código não tem frontmatter nem
cabeçalho de papel: metadados ficam no `MODULE.md` e no índice.
Isso não é checklist: é o que o gerador produz por padrão. O papel de contrato carrega
`SemanticNode` (`id`, nome, natureza, valor, idioma, estado e alternativa quando houver mídia) e a
projeção `semantic` é a base das demais.

O gerador produz só o que é derivado (índice, golden, fakes, fixtures) e `gen.only_path` fiscaliza
esses arquivos; não existe `layout.guard`. Domínio rico entra só com invariante nomeada e testada;
agregado/repository não é gate de forma. Views são fragmento interno; entrypoints são adaptadores;
receitas só existem quando a tarefa realmente se repete. Pastas técnicas globais
(`src/controllers/`, `src/models/`, `src/tests/`) não existem (`02:45`).

### 3.3 Manifesto mínimo

```yaml
---
id: billing
owner: equipe-financeiro
token: invoice
public:
  contracts: [Invoicing]
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [shipping.reserve-stock]
      order: 1
data:
  tables: [billing.invoices]
commands:
  test: repo test module=billing
  verify: repo verify module=billing
  context: ctx module=billing
read_first: [MODULE.md, billing.contract, issue-invoice]
invariants:
  - id: invoice.immutable
    rule: Nota emitida não pode ser alterada
    test: issue-invoice.immutable
---
```

`owner` é obrigatório no manifesto e no índice. `token` é único por par `(id, token)` — o índice
expõe `billing.invoice`; alias não declarado falha com o token canônico. Campo ausente = erro de
schema, não warning.
Antes de fechar o manifesto, pergunte quem é excluído pelo contrato, pelo comando e pela saída, em
cada camada. A resposta muda o contrato e o gerador; **não** vira campo novo no manifesto.

Orçamento de portas: **três costuras declaradas** — relógio/id, integração intermodular e no máximo
uma costura adicional nomeada, com ADR ligado ao diff. Persistência e telemetria não são portas por
padrão; `ports.budget` é condicional, com gatilho na segunda costura ou em porta sem justificativa.
Não há token `seam` separado.

### 3.4 Contrato da CLI

- `stdout` = dados; `stderr` = logs. Com `--json`, `stdout` contém apenas
  `{success, command, data?, error{code,message,reproduce,hint?,retryable?}, warnings?}`.
- Exit codes congelados: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout ·
  `7` config · `8` schema · `70` interno. `EPIPE` → `0`.
- Enum/flag de lista é conjunto fechado: valor inválido devolve opções + sugestão (`--type fact`
  não aceita `fcat`). Lista aceita repetição ou vírgula; forma por espaço não existe.
- Varredura global exige escopo ou `--all` explícito: ausência = exit `2`.
- Revelação progressiva: `--brief` é default, `--full-content` é opt-in; saída longa é orçada e
  declara `included`, `dropped` e `reason`.
- Toda saída de `ctx` termina com um comando existente de prova (`INV-08`).

Os tetos de contexto, tempo, custo e efeito são contrato, não humor de sessão: `--brief` é default,
`--full-content` é opt-in, `--max-tokens`/handoff declaram `dropped` e `reason`, nenhum laço de
agente incrementa consumo sem limite explícito, e operações destrutivas exigem `dry-run` com diff e
confirmação antes do efeito. Nenhuma ferramenta aberta aparece no registro de funções.
`--brief` reduz custo de contexto, nunca informação necessária para usar o produto com teclado,
leitor de tela ou escala de texto. A universalidade é construída na saída, não opção de verbose.
- Golden é **snapshot derivado**, não verdade: um arquivo pequeno por `golden/<module>/<verb>.json` (e por invariante), normalizado — sem timestamps, ids gerados ou paths locais. Saída grande vira `sha256` + seed/fixture mínima, nunca o corpo integral. Golden é gerado, versionado pelo schema do contrato e nunca entra em `ctx`; diverge só com mudança intencional de contrato, registrada em ADR ligada ao diff (`INV-45` derived.generated, `INV-46/47`).

### 3.5 `repo verify` — o único sinal de pronto

Ordem determinística, relatório acumulado (não para no primeiro erro), tempo por gate. Cada item:

```json
{"id":"boundary.imports","status":"fail","file":"issue-invoice.ts","line":12,
 "hint":"importe apenas do papel de contrato público de billing; veja MODULE.md §3"}
```

`repo verify module=X` é a única fonte de verde (`INV-19`). Um teste que passa fora dele é
informação, não pronto. Comando citado no manifesto que não resolve falha o gate (`INV-07`).
Golden em `verify` é comparação de contrato, não leitura de verdade: `golden/<module>/<verb>.json` é um snapshot normalizado e pequeno (sem timestamps, ids gerados ou paths), gerado e versionado pelo schema; saídas grandes são comparadas por `sha256` + seed/fixture mínima. Golden nunca é carregado em `ctx`. Divergência sem mudança intencional de contrato com ADR falha o gate; a ADR e o snapshot atualizado andam juntos (`INV-45`, `INV-46/47`).
Quando o módulo entrega interface, CLI ou API, `verify` checa propriedades do produto gerado (nome
legível, erro acionável, saída utilizável), não a presença de uma lista de acessibilidade. Gate de
processo não prova universalidade.

Quando há golden/CLI, o gate condicional `secrets.absent` completa a checagem de conteúdo: falha
com ator, PII, credencial ou caminho absoluto dentro do golden ou do `ctx`, com dica redigida. Não
é gate de linha de base e passa pelo mesmo teste de remoção dos outros.
Para lote procedural, o resultado é `{processed, failed, errors[]}`; `repo verify module=X --strict`
falha quando `failed > 0`. Nenhum `except` transforma trabalho parcial em sucesso. Nenhum ID novo
entra: reusam-se `errors.structured`, `verify.only_gate` e `unmatched.error`.

### 3.6 Despacho por dado — quando o módulo tem variação real

Quatro tabelas, um registry, um único `run()`:

| Tabela | Conteúdo |
|---|---|
| `operations` | `id → {validate, execute, error, terminal}` |
| `adapters` | `porta → implementação` (escolhida no composition root) |
| `policies` | regras puras por operação; nunca I/O |
| `events` | `schema: event/1`, `listeners`, `order`; todo listener referencia `operation.id` declarado |
Evento sem emissor, listener ou posição declarados cai em erro estruturado. `event_id` é
`trace.signature` (ou hash de `op.id + input`): reemissão não produz segundo efeito. Outbox/broker
só com ADR ligado ao diff; não é forma padrão.

Pedido sem casamento cai em `unmatched.error` — nunca em ação padrão silenciosa (`INV-41`).
Ids de operação e mensagens de `unmatched.error` usam o token canônico por extenso e listam as
opções válidas em linguagem direta; a saída é legível por máquina e por quem integra.
Pipeline sem passo terminal é erro de manifesto (`INV-36`). Para CRUD trivial o kernel é **opt-in**:
uma tabela e um `run()` bastam (`15:149`). O nome unificado é **registro de funções**; não use
Bridge, Strategy, projeção e strategies como quatro conceitos para a mesma coisa.

### 3.7 AST, projeções e trilha — só quando há uma verdade estruturada

Se o conteúdo é AST: schema versionado, nó imutável após `seal()`, walker único, registro de
projeções exaustivo, política selada na trilha e PII barrado na saída (`10:27`, `12:175`,
INV-27/28/31/29). `hydrate(trace)` lê `trace.policy`; divergência com `ctx.policy` falha
`policy.mismatch` — replay nunca recomputa com a política corrente. Telemetria e auditoria são
projeções da trilha (`scalar|null`, sem PII), não uma porta nova. O exemplo da regra booleana com
assinatura, salt, replay, CSV e telemetria (`10:45-151`) é demonstração de mecanismo, não forma
canônica: o próprio `10:152-164` admite que não paga.

### 3.8 Handoff e memória — só se houver estado persistente

Handoff é derivado, orçado e byte-estável para os mesmos inputs; retomada não re-busca o corpus.
Mutação passa por proposta → aceite; fonte do agente é read-only para a ferramenta; confiança e
expiração são projeções, nunca campos (`17:59-88`). Nada disso entra na linha de base sem um
produto real que precise — é apêndice, não arquitetura de módulo.
Barrar PII e selar `trace.policy` também protege pessoas, não só determinismo. Nada disso vira gate
de linha de base nem substitui tecnologia assistiva.

### 3.9 Fases de entrega

| Fase | Entrega | Critério de saída |
|---|---|---|
| 1 | Schema + CLI + envelope/exits/erro | Golden por verbo; `--json 2>/dev/null` parseia |
| 2 | Papéis + layout plano + gerador + índice | `repo gen` reproduz o derivado byte-idêntico; `index.fresh` verde |
| 3 | Gates de fronteira, dados, teste, comando | `repo verify module=X` falha com arquivo/linha/hint |
| 4 | Um caso vertical real | Teste do agente sem memória passa em 5 arquivos |
| 5 | Despacho por dado + fail-loud (se houver variação) | `unmatched.error` e terminal cobertos |
| 6 | AST/handoff/memória (condicionais) | Gatilho documentado; nenhum gate órfão entra |

### 3.10 Critério de aceite

1. Agente limpo responde as cinco perguntas do `01 §3` em poucos arquivos.
2. `repo verify module=X` verde **duas vezes seguidas**, sem flake.
3. Para cada gate, um run com o gate desligado mostra mudança de diff ou de custo; se não mostrar,
   o gate é removido (`06 §7`, `05 §12`).
4. Métricas vêm de execução real, não de autorrelato (`INV-18`).
5. O produto gerado responde, em cada camada, quem é excluído; a resposta aparece no contrato e no
   gerador, não em relatório.
6. As três fronteiras de confiança aparecem no contrato; nenhuma ferramenta aberta existe no registro
   de funções e `secrets.absent` passa quando houver golden/CLI.

Nenhuma fase nova é criada para acessibilidade: ela é construída nas fases 1–4.

## 4. Auditoria de overengineering

### 4.1 O que é sobrecarga real

| Cluster | Veredito | Evidência |
|---|---|---|
| 64 invariantes, com 19 importados do knudge | **Cortar** para 14 + condicionais | `06:54-118`, `17:122-140` |
| `commit.staged`, `determinism.linted`, `edge.catalog`, `id.derived` etc. | **Diferir**: engenharia de memória persistente, não de módulo | `06:111-118` |
| Nove métricas | **Reduzir** a três | `05:100-116` |
| A/B/C e teste de teatro repetidos 5× | **Fundir** em `03-operations` | `README:52`, `01:185`, `02:256`, `03:323`, `04:142`, `06:17` |
| Catálogo de invariantes repetido 4× | **Fonte única**; demais citam IDs | `06:54`, `15:170`, `16:178`, `17:122` |
| Tripla implementação TS/Python/Go do mesmo caso | **Uma referência executável** | `03:85-199` |
| Builder de ~60 linhas e 5 portas para DTO de 4 campos | **Um snippet curto** | `09:47-155` |
| Gates para Flyweight/Decorator/Facade/Bridge | **Cortar**; só exaustividade e borda declarada sobrevivem | `11:29,68-82,151` |
| Kernel de 4 tabelas em CRUD trivial | **Opt-in** | `15:149` |
| `07` com oito seções para uma decisão | **Uma página de ADR** | `07:1-135` |
| `16` inteiro | **Cortar** do conjunto operacional: analogia DOD sem mecanismo | `16:12-16,164` |
| `17` com checkout externo sem commit fixado | **Apêndice condicional**, com commit pinado | `17:4-5` |
| Universal como checklist/gate separado ou relatório final | **Cortar** | pergunta de exclusão na construção; nenhum selo nem lista |

### 4.2 Contradições que impedem confiança

**Resolvidos nesta revisão:**
- **Dois pilares:** AI-first (descoberta/decisão/verificação) e universal por construção passam a
  estar em `README`, `01`, `02`, `04`, `05`, `06` e `auy/07`; nenhum campo `universal.*` foi criado.
- **Contradições removidas:** `01` (resumo no arquivo, pastas obrigatórias), `05` (`ctx` com
  pastas, nove métricas, checklist cerimonial), `02` (eventos/`read_first`/ids), `auy/02` (pastas
  obrigatórias), `auy/03`/`07` (`a11y` como projeção separada), `18` (parágrafo duplicado e ponteiro
  errado para `MODULE.md §4`).

**Contradições corrigidas nesta passagem:**

- **Erro:** schema único `{code,message,reproduce,hint?,retryable?}`; `hint` e `retryable` são
  opcionais, `reproduce` é obrigatório (`03`, `05`, `12`, `15`).
- **Manifesto:** `operations` é a chave canônica; `constructions:` saiu de `10`, `11` e `12`. As
  quatro tabelas do §3.6 são a forma única (`operations`, `adapters`, `policies`, `events`).
- **Portas:** relógio/id e costura intermodular são portas; persistência e telemetria só com `seam`
  nomeado e ADR (`02 §5/§10`, `04 §4`). `ports.budget` é condicional.
- **Layout:** papéis obrigatórios, layout plano por padrão; pastas só por volume/evidência; `gen.only_path` cobre só arquivos gerados (`02 §1`).
- **Contexto:** contrato, caso de uso e teste são quentes; histórico é morno (`05`, `16 §3`).
- **Forma:** monólito modular é a linha de base; clássico é MVP transitório; microserviço é exceção
  com ADR ligado ao diff (`07 §6-8`).
- **IDs órfãos:** `dispatch.budget` e `rules.budget` removidos; `strategy.budget` e o orçamento de
  portas existente cobrem os casos (`15`, `16`).
- **Replay:** `hydrate(trace)` lê `trace.policy`; divergência de `ctx.policy` falha
  `policy.mismatch` (`10`, `12`, `14`).

**Pendente (dívida de exemplo, não de contrato):** trechos ilustrativos que ainda não compilam —
`assertTerminal` (`14:216,222`), `runPipeline` (`14:238,256`), `setMetadata` (`12:154,263`) e
`canonical()`/`stripAuditFields()` (`12:244-249`). Corrigir na próxima passagem de código; não
usar como verdade de gate.
Pendência real: exemplos TS/Rust/PHP precisam manter a projeção `semantic` nos registros e nos
testes; a documentação não deve afirmar que a fatia já prova universalidade de infraestrutura ou
de produto sem teste com pessoas.

### 4.3 O que fica, sem negociação

Módulo como unidade; **papel de contrato público** como única superfície (a pasta `api/` é opcional);
dados com dono; teste colocalizado; comando determinístico; índice gerado; composição explícita;
relógio/id/random injetados; erro estruturado; fail-loud; uma verdade com projeção `semantic` como
base das demais quando há AST; CLI como superfície de máquina; golden como snapshot derivado do
contrato — normalizado, versionado, nunca carregado em `ctx`; e o teste de remoção de gate.

### 4.4 Regra para gate novo

Quatro perguntas (`06:140-148`): qual sinal muda? quem paga? o erro diz o próximo passo? remover o
gate muda o diff ou o custo? Se a primeira ou a terceira falham, é opinião; se a quarta falha, é
cerimônia. Gate novo entra com teste executável, erro acionável e medição; reprova no teste de
teatro, sai.

## 5. Conjunto mínimo de informação e pastas

### 5.1 Destino dos 17 documentos

| Documento | Destino |
|---|---|
| `README.md`, `01`, `02`, `05`, `06`, `18` | **Conjunto canônico de seis arquivos**; `18` é a síntese operacional |
| `03` | Um exemplo executável dentro do contrato do módulo |
| `04`, `16` | `decisions/` (uma página) ou background |
| `08-14`, `19` | `decisions/` ou background, com a revisão dos dois pilares registrada em `19` |
| `15`, `17` | Decisões condicionais; `17` com commit externo fixado |

"Background" não é deleção: é conteúdo fora do pacote de contexto. Ele continua como evidência das
decisões, mas `ctx` nunca o inclui por default.
Fonte única: [`06-reflection-invariants.md`](06-reflection-invariants.md) é o catálogo completo;
este §6 é a linha de base operacional. Os demais documentos devem citar IDs, não republicar o
catálogo.

### 5.2 Conjunto canônico alvo (6 arquivos)

```text
ai-optimized-architecture/
├── README.md          # tese em 10 linhas, glossário, mapa canônico/background
├── 01-thesis.md       # três custos, teste do agente, o que não promete
├── 02-module.md       # árvore, schema, fronteiras, um exemplo, gates do módulo
├── 03-operations.md   # CLI, envelope, exits, invariantes de linha de base, métricas
├── 04-patterns.md     # comando como dado, registro de funções, AST/projeção/trilha
└── 05-decisions.md    # monólito modular, despacho por dado, CLI/memória — 1 página cada
```

Qualquer documento fora desses seis entra no pacote só por referência explícita de uma decisão.
Nada de índice longo: o agente começa por `18` §2–§6.

### 5.3 Regra de pastas no repositório implementado

- Papéis obrigatórios, layout plano por padrão: uma pasta por feature/módulo, nunca uma pasta técnica global para pedaços de várias features.
- O papel de contrato público é a única superfície que outro módulo pode importar (`api/` é apenas uma forma de hospedá-lo); SQL cru contra tabela alheia é erro.
- `index.json`, `golden/<module>/<verb>.json`, fakes e fixtures são **gerados** — nunca lidos como verdade, nunca
  editados à mão. Golden é snapshot normalizado por módulo/verb e versionado pelo schema; saídas grandes viram `sha256` + seed/fixture mínima; muda só com mudança intencional de contrato e ADR; nunca entra em `ctx`.
- `decisions/` tem no máximo uma página por decisão, com alternativas descartadas e gatilho.
- `background/` não é carregado por `ctx`.
`index.json`, golden e fakes são gerados também para quem opera: nenhum operador deve precisar ler
fonte para entender estado ou efeito de um comando.

## 6. Invariantes de linha de base

Estes 14 gates provam falha antes do erro no agente. **Nenhum deles prova universalidade do
produto**: ela é construída no contrato, no gerador e no produto final. `02` e `06` são fontes de
IDs; a contagem operacional é esta.

| # | Invariante | Sinal | Erro |
|---|---|---|---|
| 1 | `manifest.valid` (+ `owner`, token único por par, invariantes estruturadas) | Schema incompleto, dono ausente ou token duplicado | Campo/arquivo + correção |
| 2 | `surface.exports` | Símbolo público fora do papel de contrato declarado | Arquivo, linha, "declare no contrato em `MODULE.md`" |
| 3 | `boundary.imports` | Import direto entre módulos | "importe apenas do contrato público declarado de `B`" |
| 4 | `boundary.data` | SQL/ORM em tabela alheia | Tabela, dono, porta a usar |
| 5 | `test.located` | Caso de uso sem teste declarado | Caso, teste esperado |
| 6 | `commands.live` | Comando do manifesto não resolve | Comando + origem |
| 7 | `verify.only_gate` | Verde vindo de fora de `repo verify`, ou golden divergente sem mudança de contrato | Comando canônico + ADR da mudança de contrato |
| 8 | `ctx.always_verifies` (+ bounded) | Saída sem comando ou acima do orçamento | Comando faltante / corte explícito |
| 9 | `index.fresh` | Hash do índice ≠ hash dos manifestos | "rode `repo index`"; índice é derivado, não verdade |
| 10 | `gen.only_path` | Arquivo gerado sem checksum, ou golden divergente sem contrato versionado | "rode `repo gen`"; golden é snapshot normalizado por módulo/verb — se o contrato mudou, registre ADR |
| 11 | `determinism.injected` | `now()`/`rand()`/SQL no papel de caso de uso | "injete a porta do dono; veja `MODULE.md` → 'Não fazer'" |
| 12 | `errors.structured` | Erro fora de `{code,message,reproduce,hint?,retryable?}` | Campo ausente |
| 13 | `root.owned` | `new`/`resolve` ou estado global no caso de uso | "decida no composition root" |
| 14 | `dispatch.fail_loud` (+35/36/41) | Operação não declarada, pipeline sem terminal | Pedido, operações válidas |

**Condicionais (entram com o mecanismo, não antes):**

- CLI: `stdio.contract`, `exit.frozen`, `closed.sets`, `list.unambiguous`, `scope.required`,
  `disclosure.gradual`, `degrade.warned` (INV-46..51, 56).
- AST: `projection.single_source`, `projection.exhaustive`, `ast.versioned`, `trace.pii_boundary`
  (INV-27/28/29/31).
- Portas/AST/eventos: `ports.budget`, `adr.linked`, `event.declared`, `event_id = trace.signature`,
  `trace.policy` com `policy.mismatch` (INV-12/13/25/28/37).
- Memória/handoff: `handoff.budgeted`, `propose.accept`, `protocol.static`, `why.closed`, `id.derived`
  (INV-52/53/62/63/64).
- Segurança: `secrets.absent` (ativo com CLI + golden; conteúdo sensível em golden/`ctx`, dica redigida).

**Diferidos com gatilho explícito:** `metrics.observed`, `commit.staged`, `determinism.linted`,
`edges.explicit`, `edge.catalog`, `agent.source.readonly`, e todos os gates de padrões específicos
que não sejam mecanismo load-bearing.
**Validação com pessoas diversas:** contínua, manual, não vira gate nem selo. Tecnologia assistiva
continua necessária; universalidade é horizonte, não conformidade verificada uma vez.

## 7. O que permanece para o humano

- **Commit:** nenhum foi feito; a regra do repositório é "só o humano comita". `kd write` registra a
  decisão localmente; `kd sync` é passo do dono.
- **Mover documentos para `background/`:** proposto, não executado — muda a estrutura que o dono
  ainda usa como histórico. 18 já é suficiente para operar sem a mudança física.
- **Checkout externo citado em 17:** fixar em commit antes de virar evidência canônica.
- **Medição antes/depois:** nenhuma foi feita; "barato" ainda é opinião até o primeiro run real.
- **Orçamento de portas = 3 costuras declaradas** e **schema de erro com `reproduce` obrigatório**:
  decisões aplicadas nesta revisão; uma ADR de uma linha cada as registra.

> O knudge é agradável porque a ferramenta decide pouco e prova muito. Esta arquitetura deve ser
> agradável pelo mesmo motivo: **um módulo pequeno, um comando previsível, um erro que aponta o
> próximo passo, nenhum documento que o agente precise ler para saber o que já é verdade — e um
> produto gerado em que ninguém precisa pedir adaptação para usar.** Pergunte quem é excluído em
> cada camada; tecnologia assistiva continua necessária.

[Voltar ao índice](README.md).
