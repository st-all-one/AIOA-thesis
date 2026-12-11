# Programação funcional e pureza vs. tese AI-first

**Escopo.** Este documento confronta a síntese local de programação funcional (FP) e pureza —
[`fundamentals/02-programacao-funcional-e-pureza.md`](../fundamentals/02-programacao-funcional-e-pureza.md) —
com a tese AI-first de
[`draft/ai-optimized-architecture/`](../../draft/ai-optimized-architecture/), em especial
[`README.md`](../../draft/ai-optimized-architecture/README.md),
[`01-thesis-and-principles.md`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md),
[`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md),
[`04-comparison.md`](../../draft/ai-optimized-architecture/04-comparison.md),
[`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md),
[`15-data-driven-dispatch.md`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md),
[`16-data-driven-philosophy.md`](../../draft/ai-optimized-architecture/16-data-driven-philosophy.md),
[`17-ai-first-cli-and-memory.md`](../../draft/ai-optimized-architecture/17-ai-first-cli-and-memory.md) e
[`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md).
A pergunta não é "a tese é funcional?", mas **qual parte da disciplina FP reduz descoberta, decisão ou
verificação para um agente e qual parte apenas adiciona conceito a descobrir**. Não avalio Haskell como
linguagem nem proponho tradução de efeitos para mônadas.

**Convenção de autoria.** "Fonte diz" abaixo reproduce o que o resumo local registra como tal, com a
fonte primária linkada conforme [`../fontes.md`](../fontes.md). Trechos entre aspas são os que o
resumo local atribui à fonte. "Síntese nossa" marca inferência do corpus local, não citação. Em
particular, a regra "decida e depois aplique" é **síntese nossa** (§2.5 do resumo), não frase de Evans
ou da HaskellWiki; atribuí-la a uma fonte seria inventar citação.

## O que a referência afirma

### O núcleo: o resultado como função de entradas explícitas

- **Fonte diz** — [HaskellWiki, *Functional programming* (revisão 2025-07-14)](https://wiki.haskell.org/index.php?title=Functional_programming&oldid=67436),
  registrada em [`fontes.md`](../fontes.md#fundamentos) e resumida na
  [§1](../fundamentals/02-programacao-funcional-e-pureza.md#1-o-que-as-fontes-dizem>): FP modela
  computações como **avaliação de expressões**, em oposição a *statements* que alteram estado global;
  programas funcionais "tipicamente evitam usar estado mutável". A mesma fonte define funções de
  primeira classe e *closures*, funções de ordem superior (HOFs), imutabilidade com compartilhamento
  das partes não alteradas e transparência referencial: a mesma chamada produz o mesmo valor, o que
  habilita **raciocínio equacional** — trocar `y = f x` por `g = h (f x) (f x)` em `g = h y y`
  preserva o resultado e muda apenas eficiência.
- **Fonte diz** — [Hudak, Peterson e Fasel, *A Gentle Introduction to Haskell: Functions* (1998)](https://www.haskell.org/tutorial/functions.html):
  `add x y = x + y` é *curried*; `inc = add 1` é aplicação parcial; `map` é definido por equações;
  `(.) :: (b->c) -> (a->b) -> (a->c)` compõe funções. A não estriteza dá `const1 bot = 1` e permite
  estruturas infinitas como `ones = 1 : ones`, das quais `take` extrai uma parte finita. A
  [introdução](https://www.haskell.org/tutorial/intro.html) descreve Haskell como "typeful": tipos são
  pervasivos.
- **Fonte diz** — [Evans, *Domain-Driven Design Reference* (2015, p. 12 e 21)](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf):
  trate Value Objects como imutáveis, com operações sem efeitos colaterais que não dependem de estado
  mutável; coloque tanta lógica quanto possível em funções que retornam resultados sem efeitos
  observáveis e isole comandos em operações simples. A imutabilidade de VOs sem identidade evita, nas
  palavras registradas no resumo, trabalho analítico e embaralhamento do modelo.
- **Fonte diz, com ressalva** — [Martin (2012)](http://blog.cleancoder.com/uncle-bob/2012/08/24/functional-programming-for-the-object-oriented-programmer.html)
  é uma **resenha** do livro de Marick sobre a ponte OO→FP ("necessidade crescente de programadores
  funcionais", "em termos fáceis de entender"). O próprio resumo local recusa atribuir-lhe uma
  definição técnica de pureza; aqui faço o mesmo.

**Síntese nossa:** o núcleo reivindicado não é "evitar `for`", é tornar o resultado dependente apenas
de entradas explícitas — o que viabiliza teste determinístico, recomputação segura e paralelismo sem
coordenação. A fronteira de pureza é escolha de desenho: o sistema precisa de I/O, relógio e
aleatoriedade; o que se pede é mantê-los fora do cálculo (§2.1 e §2.5 do resumo).

### Os custos que a própria referência registra

A [tabela de tradeoffs](../fundamentals/02-programacao-funcional-e-pureza.md#3-tradeoffs) do resumo
local, ainda com atribuição às fontes, lista: pureza exige passar entrada explícita (relógio, ID,
config) e desenhar uma borda; imutabilidade custa cópias e alocação onde não há compartilhamento; HOFs
e composição introduzem indireção que pode obscurecer o fluxo, e *closures* capturam recursos; não
estriteza cria *thunks*, espaço de memória e ordem de erro menos previsível; recursão depende de
otimização de chamada de cauda e pode estourar a pilha; estilo funcional em OO **não elimina** a
necessidade de modelar identidade, agregados e transações. A afirmação da HaskellWiki sobre programas
mais curtos e produtividade por linha de código é, na
[síntese local](../fundamentals/02-programacao-funcional-e-pureza.md#3-tradeoffs), uma alegação sobre
linguagens — não garantia de que reescrever para FP reduza esforço de uma equipe.

## O que a tese afirma

### O critério de corte

A tese mede **tokens por decisão correta**, não tokens brutos, e define os três custos — descoberta,
decisão, verificação — em [`README.md:9-28`](../../draft/ai-optimized-architecture/README.md) e em
[`01 §2`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md). O critério de entrada é
mais estreito que "é boa engenharia": só entra o que reduz um dos três custos **e pode ser provado sem
conversa** ([`06 §2`](../../draft/ai-optimized-architecture/06-reflection-invariants.md)). Aplicação
prática: sinal observável → gate barato → erro acionável → medição antes/depois (`06 §4`); "se remover
o gate o resultado do agente não muda, o gate é cerimônia" (`06:48`). A classificação A/B/C
(`README:46-59`, `06:16-28`) separa benefício direto, disciplina mecanizável e julgamento legítimo;
um princípio escrito sem gate é contexto consumido, não contexto economizado.

### Pureza já existe na tese — como mecanismo local e condicionado

- **Determinismo.** `01 §6.12` exige ordem explícita e diz "nada de `now()` ou aleatoriedade soltos";
  a garantia é `INV-14 determinism.injected` ([`06:70`](../../draft/ai-optimized-architecture/06-reflection-invariants.md))
  e, no extremo, `INV-58 determinism.linted`: relógio/FS/RNG/HashMap/panic proibidos por lint no núcleo
  ([`17:31,95`](../../draft/ai-optimized-architecture/17-ai-first-cli-and-memory.md)).
- **Borda de efeitos.** `02:109,133-140` mantém o relógio real em `adapters/`, `domain/` sem dependência
  externa e o composition root fora dos casos de uso. `15 §3` descreve o *dispatch* em cinco passos,
  com "função pura com `BuildContext` injetado", selo da trilha e só depois `edge.out`/eventos.
- **Imutabilidade e recomputação.** AST imutável após `seal()` e projeções determinísticas em
  [`10`](../../draft/ai-optimized-architecture/10-construction-as-ast.md) e
  [`12`](../../draft/ai-optimized-architecture/12-root-owned-data-composite-examples.md);
  `INV-30 composite.immutable`. Em `17:25,79,82`, derivações (confiança, papel, progresso, impacto) são
  funções puras do grafo/log — `INV-55 derived.not_stored` — e o ID é derivado do conteúdo normalizado
  — `INV-64 id.derived`. `INV-45 derived.generated` e `INV-10 index.fresh` fecham o ciclo.
- **Pureza não é dogma.** [`02:260`](../../draft/ai-optimized-architecture/02-module-contract.md)
  classifica "Dogma de pureza" como **C**; `04:98` prefere "contrato público antes de pureza absoluta";
  `04:128` registra que DDD-lite **não** agrega pureza de domínio; `04:50` troca agregado por transação +
  constraint + caso de uso, com agregado "só quando a invariante pede". O orçamento de portas de
  `04 §4` traduz a regra "porta é uma aposta de mudança" (`INV-12`), e
  `18 §3.6` unifica o vocabulário em **registro de funções** — não quatro conceitos para o mesmo mecanismo.
- **Paralelismo é por módulo e contrato**, não por subexpressão: `01 §5`, `INV-04 boundary.imports` e
  `INV-22 root.owned`. O `18 §6` fixa 14 invariantes de linha de base; o restante é condicional ou
  diferido — critério diretamente aplicável a práticas FP importadas.

## Prós: o que fortalece a tese

| Mecanismo na referência | Onde a tese já o usa | Ganho observável | Limite |
|---|---|---|---|
| Transparência referencial: mesma entrada, mesma saída | `INV-14`/`INV-58`, golden de CLI (`18 §3.4-3.5`), `INV-08 ctx.always_verifies` | Reduz verificação: o gate é comparável, sem flake nem banco/relógio/fake de rede | Só vira vantagem se o gate existir; afirmação de pureza em prosa é cerimônia (`06:48`) |
| Imutabilidade com cópia em vez de mutação; compartilhamento das partes não alteradas | AST imutável pós `seal()` (`10:33,63`), `INV-30`, `INV-25 trace.replayable` | Reduz decisão e verificação: replay idêntico, histórico barato, estrutura comparável no `diff` | Custo de alocação e perda de compartilhamento em linguagens sem estrutura persistente |
| "Decida e depois aplique" (**síntese nossa** do resumo, §2.5) | `15 §3` (calcular → selar → emitir), composition root em `02:139`, orçamento de portas em `04 §4` | Reduz decisão: o caso de uso não escolhe adaptador; efeito aparece no diff da borda | Exige declarar a borda; porta sem troca/fake real é indireção (`04:85`) |
| Evans: funções sem efeito dentro do modelo; comandos isolados | `02:133-134` (`domain/` nada externo), `04:50` (agregado só com invariante), `04:168` | Reduz verificação: regra de domínio testável sem infraestrutura | Vale **quando há invariante nomeada e testada**; VO por dogma vira ruído (`06:129-133`) |
| Funções como valores transportáveis, sem hierarquia de classes | Registro de funções em `18:142` e `15 §5`; `policies` em `18 §3.6` | Reduz decisão: variar algoritmo é mudar entrada de tabela, não escrever `setStrategy()` | A indireção tem de aparecer em uma linha do `ctx` (`15:147`), senão vira descoberta |
| Mesma entrada → mesmo valor; substituição por valor | Envelope estável, exits congelados e golden por verbo (`18 §3.4`), `INV-46/47` | Reduz verificação: um parser para todos os comandos; erro acionável sem prosa | Contrato de saída é o que é puro; o mundo fora da CLI continua impuro por desenho |
| Recomputação segura | `INV-45 derived.generated`, `INV-10 index.fresh`, handoff byte-idêntico (`17:65`), `INV-64` | Reduz verificação e contexto: derivado é descartável; regenerar substitui "procurar todos os consumidores" (`16 §2.8`) | Só se o gerador for dono único; segunda fonte de verdade invalida o ganho (`18:188`) |

## Contras: onde a referência custa contexto/decisão/verificação ou contradiz a tese

| Prática da referência | Custo para o agente | Contradição com a tese | O que fica |
|---|---|---|---|
| **Não estriteza**: `const1 bot = 1`, estruturas infinitas, ordem de avaliação livre (tutorial 1998; HaskellWiki) | A ordem em que um erro aparece deixa de ser previsível; *thunks* escondem trabalho e espaço. Para o agente, "não calcular o que não se usa" não compensa um gate não reproduzível | `01 §6.12` exige ordem e previsibilidade; `INV-14`/`INV-58` proíbem determinismo solto. Raciocínio com `bot` não é observável em teste de módulo | Nada como importação arquitetural. A analogia com iterador/generator em linguagem estrita é **síntese nossa**, sem equacionalidade (resumo §2.4) |
| **Efeitos confinados a *actions* ordenadas por mônadas** (HaskellWiki) | Cada efeito ganha um conceito a descobrir (que mônada, onde está a instância, qual a ordem), e o agente precisa ler a implementação para antecipar o resultado | A tese resolve a mesma fronteira com **portas orçadas** (`04 §4`, `INV-12`) e composition root (`02:139`), mais baratos de descobrir; `01 §6.11` exige "sem magia" | A separação cálculo/efeito; a tipagem de efeito não. `15 §3` já tem a borda sem o aparato |
| **"Escrever parte significativa de forma pura"; código impuro "é mais propenso a erros"** (HaskellWiki) | Regra universal sem sinal observável vira exortação: o agente não pode provar obediência, e a prosa entra no `ctx` | `02:260` classifica dogma de pureza como **C**; `04:98` põe contrato antes de pureza absoluta; `06:48` remove gate que não muda resultado | Pureza como invariante negativa e barata (ausência de `now()`/`rand()`/I/O no caso de uso), não como virtude global |
| **Currying, HOFs, composição point-free, *closures*** (tutorial; HaskellWiki) | O próprio resumo registra que indireção obscurece o fluxo e *closures* capturam recursos: estado capturado não aparece no `diff`. `add 1` reutiliza bem, mas não é verificável | `01 §6.11` ("sem magia"), `01 §6.4` (um caminho de ouro) e `18:142` (um nome: registro de funções). Cadeias de composição criam variação criativa onde a tese quer tabela | Função como valor registrado no root; sem corrente de closures capturando estado mutável fora do composition root |
| **Recursão como iteração canônica com otimização de cauda** (HaskellWiki) | Depende de implementação da linguagem, contrariando a proposta "independente de linguagem" (`README:3`); sem otimização, risco de pilha; laços podem ser mais claros | A DSL da tese é fechada: `INV-42 ast.closed` exclui laço, estado mutável e I/O fora da allowlist; recursão como iteração não é mecanismo de módulo | Política e AST como dados percorridos por um `walk` único (`12`, `15:101`), não recursão de controle |
| **"Programas mais curtos → mais produtividade"** (HaskellWiki, "Benefits") | Métrica errada: densidade sintática pode reduzir linhas e aumentar tokens de decodificação. O agente paga por decisão, não por caractere | `README:11` mede tokens por decisão correta; `INV-18 metrics.observed` exige medição em execução real, não autorrelato de produtividade | Nenhuma meta de "menos linhas". Critério de corte é `06 §7` (sinal, quem paga, erro acionável, mudança no diff/custo) |
| **Paralelismo decorrente da pureza de subexpressões** (HaskellWiki) | É paralelismo de runtime, não de trabalho: duas funções puras não impedem que dois agentes editem o mesmo arquivo | `01 §5` define paralelismo por **módulo e contrato**; a coordenação é por posse (`INV-04`, `INV-22`), não por ausência de efeito | Imutabilidade ajuda o paralelismo apenas como permissão de isolamento; não substitui fronteira de posse |
| **VOs imutáveis como regra geral do domínio** (Evans) | Sem invariante nomeada, cria cerimônia: mais tipos para o agente abrir sem mudar nenhum gate | `04:50`, `04:168` e `06:129-133`: domínio rico é decisão C, com ADR; `02:260` recusa dogma | VO quando houver invariante nomeada e testada (`INV-06 test.located`); DTO/tagged union antes de tipo sob medida (`16 §2.5`) |

## Ideias incorporáveis

Cada proposta abaixo segue o critério de `06 §7`: se o gatilho não produz sinal observável com erro
acionável, ela não entra. Não crio ID novo para conceito novo (`18:214-215`); reuso invariantes
existentes ou a própria prova de remoção de gate.

| # | Proposta | Gatilho | Onde entra na tese | Gate / invariante executável | Evidência necessária |
|---|---|---|---|---|---|
| FP-1 | **Pureza como contrato medido, não credo.** Converter "função pura" em propriedade negativa verificável: nenhum `now()`/`rand()`/I/O em `use-cases/` e `domain/`; entradas (clock, id, política, config) explícitas no `BuildContext` | Alguém propõe regra "o domínio deve ser puro" ou escreve "função pura" em `MODULE.md`/prosa | `02 §4` (matriz de dependências) e `18 §3.2-3.3`; manter `02:260` como C e `04:98` como política | `INV-14 determinism.injected` + `INV-58 determinism.linted` no núcleo; `teste de teatro` de `06:48` decide se o gate fica | Um módulo medido antes/depois: tokens por decisão no `ctx` e falhas de gate com `now()` injetado; se o gate desligado não muda o diff, proposta é rejeitada |
| FP-2 | **"Decida e depois aplique" como contrato do despacho.** Handler calcula e sela a trilha; `edge.out`, eventos, auditoria e telemetria só depois do selo, na ordem do manifesto | Novo efeito (relógio, id, random, e-mail, fila, telemetria, auditoria) aparece dentro de um caso de uso | `15 §3` (passos 3–5) e `15 §2` (`edge.in`/`edge.out`/`events`); `02 §4` para o composition root | `INV-33 edge.declared`, `INV-12 ports.budget`, `INV-25 trace.replayable` | Caso vertical onde acrescentar o efeito exige zero edição em `use-cases/`; golden da trilha permanece idêntico com fake e com adaptador real |
| FP-3 | **Transparência referencial aplicada à identidade e ao replay.** O `id` e a assinatura da trilha derivam de `input + AST + política selada`, e o replay lê a política da trilha — nunca `ctx.policy` corrente | Replay, reclassificação/renomeação, retry, ou troca de política de arredondamento/locale | `17 §2` (identidade endereçada por conteúdo) e `10/12` (`seal`/`hydrate`); corrige a contradição registrada em `18:216-217` | `INV-64 id.derived` + `INV-25 trace.replayable` reforçado; `INV-28 ast.versioned` para mudança de forma | Golden byte-idêntico após retry e após reclassificar; teste que muda `ctx.policy` sem mudar a trilha e exige o mesmo resultado (ou falha loud) |
| FP-4 | **Registro de funções substitui HOF encadeado e closure capturadora.** Variação entra como chave de tabela no manifesto; o root liga chave → função; nenhuma composição point-free em `use-cases/` | Proposta de `map/fold/compose`, Strategy com setter, curry parcial ou closure que captura estado fora do root | `18 §3.6` ("registro de funções", nome unificado) e `15 §2` (`strategies`), `16 §2.5` | `INV-35 dispatch.declared` + `INV-40 strategy.budget` + `INV-42 ast.closed`; `ctx` mostra `op.id → handler` em uma entrada (`15:147`) | Medição de tokens/decisão ao trocar uma regra por tabela versus por cadeia de funções; diff mostra a nova chave e nada mais |
| FP-5 | **Imutabilidade como permissão de paralelismo por módulo.** Árvore selada e dados possuídos pelo root permitem dois agentes trabalhar em módulos distintos sem compartilhar estado mutável | Dois agentes (ou duas tarefas) escrevem no mesmo módulo; aparece estado global ou aliasing entre módulos | `01 §5` (paralelismo por módulo), `11/12` (Composite de dados), `17 §2` (fronteira read-only) | `INV-30 composite.immutable`, `INV-22 root.owned`, `INV-04 boundary.imports`, `INV-34 flyweight.immutable` | Dois runs paralelos com contrato estável: zero conflito de arquivo e `repo verify module=X` verde duas vezes seguidas (`18 §3.10`) |
| FP-6 | **Filtro negativo para importações FP.** Não estriteza, sistema de efeitos monádico, otimização de cauda e metas de linhas de código entram como **não-adotados** com justificativa registrada, não como gates órfãos | Proposta de adotar "pureza total", lazy evaluation ou mônadas "para tornar o núcleo puro" | `04 §5` e `04 §8` (o que AI-first não agrega), `16 §4` (priorização), `06 §6` (o que não deve virar invariante) | Nenhum ID novo: aplicar as quatro perguntas de `06 §7`; se sinal ou erro acionável faltam, a regra é opinião; se remover não muda diff/custo, é cerimônia | Registro de decisão com o teste de remoção e um caso concreto de erro com ordem de avaliação não reproduzível; nenhum gate adicionado sem esse par |

## Veredito

**Adaptar**: incorporar transparência referencial, imutabilidade e a separação cálculo/efeito apenas quando
convertidas em invariantes baratos e checáveis (`INV-14`, `INV-25`, `INV-30`, `INV-64`), e rejeitar
não estriteza, mônadas de efeito, currying/closures capturadores, recursão como iteração e metas de
produtividade por linha — todas custam descoberta ou quebram verificação previsível sem mudar o
resultado do agente.
