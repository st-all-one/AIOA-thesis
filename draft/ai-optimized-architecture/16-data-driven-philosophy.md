# 16 — Filosofia data-driven: o que trazer para a arquitetura

Este arquivo registra as ideias benéficas do **data-driven design** que passam a fazer parte da
proposta. Ele complementa [15-data-driven-dispatch.md](15-data-driven-dispatch.md): lá está o kernel;
aqui está a **filosofia de informação** que o sustenta — comportamento como dado, estrutura imutável e
desenho orientado por padrões de acesso.

O critério continua sendo o de [06-reflection-invariants.md](06-reflection-invariants.md): só entra o
que reduz descoberta, decisão ou verificação **e pode ser provado sem conversa**.

## 1. Três vertentes, três objetivos

Yehonathan Sharvit distingue ([fonte](https://blog.klipse.tech/visualization/2021/02/16/data-related-paradigms.html)):

| Vertente | Objetivo | Foco | Onde já está aqui |
|---|---|---|---|
| **Data-driven programming** | clareza, menos bugs de implementação | comportamento descrito como dado | `operations`/`edge`/`events` em [15](15-data-driven-dispatch.md) |
| **Data-oriented programming (DOP)** | reduzir complexidade | estruturas imutáveis genéricas + funções gerais | AST + `walk` + projeções em [12](12-root-owned-data-composite-examples.md) |
| **Data-oriented design (DOD)** | desempenho | *layout* e padrões de acesso aos dados | parcialmente ausente — é a maior oportunidade |

A [Wikipedia](https://en.wikipedia.org/wiki/Data-driven_programming) define a primeira: instruções
descrevem **qual dado casar e qual processamento aplicar**, não uma sequência de passos. É o modelo
condição→ação de `awk`, `sed`, `XSLT` e `sieve` — o mesmo do kernel de despacho. O
[livro de DOD](https://dataorienteddesign.com/dodbook/node2.html) acrescenta: **“dado não é o domínio
do problema”** e **“dado é tipo, frequência, quantidade, forma e probabilidade”**.

## 2. As doze ideias incorporadas

### 2.1 Regra condição→ação com default de erro

No data-driven clássico costuma existir uma **ação padrão** quando nada casa: `sed` imprime a linha,
`sieve` entrega a mensagem. Aqui isso é invertido: **nenhum casamento é `domainError`**, nunca
“deixa passar”.

```yaml
rules:
  - when: renda <= limite
    then: elegivel
  - when: idade >= 65
    then: elegivel
  default:
    error: dispatch.unmatched
```

Entra em [15](15-data-driven-dispatch.md) como extensão opcional de `operations`, com
`INV-41 unmatched.error`. Ganho: verificação e fail-loud. Risco: default servindo de
“pau-para-todo-trabalho” — mitigado pelo erro explícito e pelo teste de regra não casada.

### 2.2 DSL deliberadamente limitada

A Wikipedia cita `sieve` e `pcap` como linguagens intencionalmente pobres: sem variáveis ou laços,
apenas filtro e ação. **Poder limitado reduz decisão e verificação.** O `OPERATION_TYPES` fechado de
[12](12-root-owned-data-composite-examples.md) já é isso; formalize como regra: AST não ganha laço,
estado mutável nem I/O. O que é poderoso fica no root. Gate: `INV-42 ast.closed`.

### 2.3 Significado nas projeções, não no armazenamento

“Dado não é o domínio” não abandona DDD — apenas impede que o **layout do dado carregue uma única
interpretação**. `ref`, `literal`, `operation` não sabem se são limiar de benefício, regra de
publicação ou composição de menu; o sentido vem da projeção. É a tradução exata de ADR-017
(dado desacoplado de UI) e de `INV-28 ast.versioned`: ao mudar a representação, cria-se versão e
replay — nunca reinterpretação silenciosa.

A Wikipedia alerta o risco oposto: objeto definido pela representação quebra funções quando a
estrutura muda. Gate: **toda mudança de forma exige bump de schema + hash de contrato regenerado**.

### 2.4 Projete por frequência de acesso

Aqui está a versão DOD de “otimizar informação”. `[INFERENCE]` Se no DOD o alvo é o cache da CPU,
na arquitetura AI-first o alvo é a **janela de contexto**. “Access patterns matter” vira:

| Temperatura | Conteúdo | Regra |
|---|---|---|
| **Quente** | `MODULE.md`, schema da operação, registro de projeções, comando `verify` | sempre no `ctx`, primeiro |
| **Morno** | caso de uso, snapshot canônico de contrato, contrato de evento | entra só quando a tarefa pede; golden nunca entra no `ctx` |
| **Frio** | adapters, migrations, histórico, seeds | nunca entra no `ctx` por padrão |

Entra em [05-tooling-and-adoption.md](05-tooling-and-adoption.md) como política de montagem do `ctx`
e em `INV-43 ctx.hot_first`. É analogia de atenção, não promessa de cache real.

### 2.5 Estruturas genéricas antes de tipos especiais

O DOP recomenda mapas/vetores imutáveis e funções gerais (`map`, `filter`, `group`, `sort`) antes de
classes sob medida. Tradução: prefira a tagged union e funções gerais; crie um tipo novo **somente
quando houver invariante nomeada e testada**. É o que [04](04-comparison.md) já decide (“domínio rico
só com invariante”) e o que [08](08-creational-patterns.md) aplica ao Builder.

### 2.6 Metadado como meio de design iterável

O [InfoQ](https://www.infoq.com/articles/metadata-and-agile/) traz a ideia mais afim ao projeto: o
metadata é o **meio sobre o qual se aplica Agile ao próprio design** — refatora-se a arquitetura
antes de existir código, e poucas mudanças na estrutura comunicam parágrafos de intenção. É o papel do
`MODULE.md` + manifesto em [02](02-module-contract.md).

Extensão obrigatória: **toda mudança de comportamento por dados passa pelo mesmo gate que mudança de
código**. Trocar `rounding` ou `edge.guards` é mudança de design, não ajuste informal de config. Isso
preserva a regra “nothing changes without acceptance”.

### 2.7 Schema-first: derivar todo o mecânico

[Tom Bee (2026)](https://tombee.io/blog/schema-first-development): a spec é fonte única; stubs,
validadores, SDKs, mocks, fixtures, docs e testes são **gerados**. Só a lógica de negócio é escrita à
mão. O artigo resume a tese desta arquitetura:

> LLMs são bons em mudanças locais coerentes com o contexto imediato e ruins em segurar o sistema
> inteiro na cabeça. Schema-first troca “segure o sistema” por “segure o contrato e deixe o type
> checker dizer o que quebrou”.

Entra em [05](05-tooling-and-adoption.md) e [15](15-data-driven-dispatch.md): `repo gen` passa a
produzir **handlers, fakes, `ctx`, snapshot de contrato derivado e documentação de referência** a
partir do mesmo manifesto. Hoje o gerador cobre estrutura; faltam os derivados de informação.
Gate: `INV-45 derived.generated`; snapshots ficam em `golden/<módulo>/<verbo>.json`, são gerados,
normalizados e versionados por schema, e só mudam com contrato/ADR.

### 2.8 Diff é a lista de mudanças; gate é o teste de regressão

No mesmo artigo: mudar um campo obrigatório vira `spec → gen → typecheck → consertar erros`. Não
existe “procurar todos os consumidores”. `index.fresh` + gates de exaustividade já fazem isso;
explicite a regra: **o relatório do gate é a lista de consumidores afetados**. É a tradução operacional
de descoberta e verificação.

### 2.9 Humano lê pequeno; máquina lê bundle

O artigo recomenda spec multi-arquivo: cada operação/esquema em arquivo próprio; `bundle` para consumo
das ferramentas. É o par **manifesto legível + índice gerado** de [02](02-module-contract.md).
Reforce: índice nunca editado à mão e fresco por hash — `INV-10 index.fresh`.

### 2.10 Lint do contrato e documentação gerada

Spectral/Redocly no CI recusam spec que foge ao estilo da casa. Aqui: estenda `name-check` ao
**schema lint do manifesto** — toda operação tem contrato, todo evento tem listeners nomeados, todo
`edge` tem terminal — e faça a referência de `api/` ser **renderizada do schema**, nunca escrita.
“Atualizar docs” deixa de existir como tarefa. Gate: `INV-44 manifest.linted`.

### 2.11 Comandos idempotentes e commit em estágio

O DOD resgata ACID, staged commits e funções idempotentes para integridade. `seal()`/`hydrate()` em
[12](12-root-owned-data-composite-examples.md) já é um *staged commit* com evidência. Formalize:
comando aplicado duas vezes produz o mesmo `trace` assinado; replay nunca cria segundo efeito. É
ADR-001 com vocabulário de dados, coberto por `INV-25 trace.replayable`.

### 2.12 Testes com dados concretos e simples

O livro recomenda testar com dados **reais, porém simples**, não tipos genéricos. Os snapshots canônicos
de contrato de [14](14-behavioral-patterns-in-practice.md) fazem isso: uma projeção pequena e
normalizada por módulo/verbo/invariante, em `golden/<módulo>/<verbo>.json`, versionada por schema e
gerada — saídas grandes viram `sha256` + seed/fixture mínima, nunca payload. Mantenha: a fixture é
o contrato observável; propriedades gerais vêm depois, não no lugar.

## 3. Mapa de informação: quente, morno, frio

```mermaid
flowchart LR
  Q["Quente: contrato + caso de uso + teste"] --> M["Morno: hash de contrato + evento + histórico"]
  M --> F["Frio: adapters + migrations"]
```

A ordem do `ctx` segue a temperatura; o teto segue `ctx.bounded`. A medição vem de execuções reais
(`INV-18 metrics.observed`), não da intuição de quem escreve o manifesto. Se uma entrada fria passa a
ser lida em toda tarefa, ela **sobe de temperatura** e o manifesto é refatorado — é o Agile aplicado
ao design, de [06](06-reflection-invariants.md).

## 4. Priorização

| Prioridade | Ideia | Onde entra | Gate/ADR |
|---|---|---|---|
| **Agora** | default de erro + DSL fechada | `15`, `operations`/`edge` | `INV-41`, `INV-42` |
| **Agora** | quente/morno/frio no `ctx` | `05`, `INV-09` | medição de tokens/decisão |
| **Agora** | lint do manifesto | `05`, `tools/name-check` | `INV-44` |
| **Próximo** | `repo gen` deriva docs, fakes e fixtures | `05`, `15` | `INV-45`, `INV-17` |
| **Próximo** | schema-first no fluxo de feature | `02`, `CONTRIBUTING` | ADR de contrato antes de código |
| **Depois** | tabela opcional `rules:` condição→ação | extensão de `operations` | orçamento existente: `strategy.budget`/`operations` ([15 §2](15-data-driven-dispatch.md), [18 §3.6](18-global-review-and-minimal-core.md)) |
| **Depois** | visão relacional das projeções | `api/`, jsonb | `INV-27` |

A tabela `rules:` **não** entra no catálogo agora: ela só se justifica com evidência de regras que
realmente mudam sem código. Até lá, `operations` com condições cobre o caso.

## 5. Invariantes adicionados

| ID | Invariante | Sinal observável | Gate | Melhoria |
|---|---|---|---|---|
| `INV-41` | `unmatched.error` | Regra/pedido sem casamento cai em ação padrão silenciosa | Cobertura de `default.error` | Fail-loud na borda |
| `INV-42` | `ast.closed` | Operador, laço, estado mutável ou I/O fora da allowlist da DSL | AST gate | Poder limitado, decisão barata |
| `INV-43` | `ctx.hot_first` | Entrada fria antes da quente ou ordem sem política de frequência | Ordem do `ctx` + medição | Contexto quente primeiro |
| `INV-44` | `manifest.linted` | Manifesto fora do schema/lint da casa | Schema lint no CI | Contrato consistente antes do código |
| `INV-45` | `derived.generated` | Doc/fake/fixture escrito à mão onde o schema pode gerar | Diff do gerador | Uma fonte, N derivados |

## 6. Riscos da adoção

| Risco | Correção |
|---|---|
| Metadado virar fonte de verdade paralela | gerador é o único dono do derivado; `index.fresh` |
| Mudança de representação quebrar funções | `schema: domain-ast/1`, bump explícito, replay antigo preservado |
| Gerador não cobrir caso real | orçamento de templates customizados + ADR (o artigo recomenda investigar antes) |
| “lgtm” em spec virar erro caro | revisão da decisão, não só do diff; lint tira o trivial da pauta |
| Data-driven virar config-deus | use `strategy.budget` e as quatro tabelas canônicas (`operations`, `adapters`, `policies`, `events`) em [15 §2](15-data-driven-dispatch.md) / [18 §3.6](18-global-review-and-minimal-core.md); domínio rico quando a invariante pede |
| Confundir DOD com otimização de CPU | é analogia de atenção/contexto — rotulada `[INFERENCE]`, sem promessa de cache |

## 7. Frase-síntese

> Data-driven dá o comportamento como dado; DOP dá a forma imutável e as funções gerais; DOD dá a
> disciplina de acesso. O projeto já tinha as duas primeiras — a terceira fecha a filosofia: tratar a
> janela de contexto como recurso quente e desenhar o manifesto pela frequência de leitura.

A decisão de forma está em [15-data-driven-dispatch.md](15-data-driven-dispatch.md); as ferramentas
que materializam a geração estão em [05-tooling-and-adoption.md](05-tooling-and-adoption.md).

A camada operacional que materializa essa filosofia em superfície e confiança está em
[17-ai-first-cli-and-memory.md](17-ai-first-cli-and-memory.md).

