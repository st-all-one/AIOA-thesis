# 03 — Programação procedural versus a tese AI-first

**Escopo.** Este documento confronta a síntese local de programação procedural
([`reference/fundamentals/03-programacao-procedural.md`](../fundamentals/03-programacao-procedural.md))
com a tese AI-first
([`draft/ai-optimized-architecture/README.md`](../../draft/ai-optimized-architecture/README.md)).
Não reavalia OO ou FP em profundidade: elas aparecem só onde a referência as usa como contraste.
A distinção é explícita nas seções 2 e 3: **"fonte diz"** identifica uma afirmação atribuída a uma
publicação externa registrada em [`reference/fontes.md`](../fontes.md); **"síntese nossa"** identifica
uma conclusão produzida no corpus local, inclusive quando ela aparece dentro do arquivo de referência.
As citações curtas abaixo são as que já constam na síntese local, em tradução/paráfrase; nenhuma foi
lida diretamente na publicação para este documento.

## 1. O que a referência afirma

**Fonte diz** — HaskellWiki, *Functional programming*
([original](https://wiki.haskell.org/Functional_programming);
[`reference/fundamentals/downloads/haskell-functional-programming-wiki.html`](../fundamentals/downloads/haskell-functional-programming-wiki.html)):
programação imperativa — da qual o procedural é uma forma corrente — compõe programas de *statements*
que alteram estado global quando executados; a funcional avalia expressões e evita estado mutável. A
mesma página observa que muitos laços `for` podem ser reescritos com `map`/`fold`. Registrado em
`03-programacao-procedural.md` §1.

**Fonte diz** — Robert C. Martin, *Design Principles and Design Patterns*, 2000, p. 13–14
([original](http://objectmentor.com/resources/articles/Principles_and_Patterns.pdf);
[`reference/fundamentals/downloads/solid-martin-2000.pdf`](../fundamentals/downloads/solid-martin-2000.pdf)):
a estrutura de dependência procedural típica "começa no topo e aponta para baixo, em direção aos
detalhes"; o autor a chama de "intrinsecamente fraca" porque política de alto nível não deveria
depender dos detalhes que a implementam. A alternativa nomeada é DIP, expressa em OO. Registrado em
`03-programacao-procedural.md` §1 e §2.3.

**Fonte diz** — Martin Fowler, *Anemic Domain Model*, 2003
([original](https://martinfowler.com/bliki/AnemicDomainModel.html);
[`reference/fundamentals/downloads/fowler-anemic-domain-model.html`](../fundamentals/downloads/fowler-anemic-domain-model.html)):
quando toda a lógica sai dos objetos de domínio para serviços, "você basicamente acaba com
*Transaction Scripts* e perde as vantagens que um modelo de domínio pode trazer". Na mesma página,
porém, modelos de domínio "nem sempre são a melhor ferramenta": *Transaction Script* é uma forma de
organizar lógica, não apenas um defeito. Registrado em `03-programacao-procedural.md` §1.

**Fonte diz** — Eric Evans, *DDD Reference*, 2015, "Declarative Design" p. 24 e "Side-Effect-Free
Functions" p. 21
([original](https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf);
[`reference/fundamentals/downloads/ddd-reference-eric-evans-2015.pdf`](../fundamentals/downloads/ddd-reference-eric-evans-2015.pdf)):
"não pode haver garantias reais em software procedural", porque uma asserção não exclui efeitos
colaterais adicionais; comandos que modificam estado observável devem ser separados rigorosamente de
funções que não retornam informação de domínio. Mesmo um projeto bem orientado a modelo ainda escreve
procedimentos para produzir efeitos de interações conceituais, e parte do tempo vai para *boilerplate*.
Registrado em `03-programacao-procedural.md` §1 e §2.4.

**Síntese nossa (não atribuída às fontes).** A referência define procedural como **fluxo explícito**:
"faça A, depois B, depois C", com variáveis para estado intermediário. Isso é adequado quando o
fluxo é curto, a ordem é informação relevante e poucas regras competem pelo mesmo estado. Ao crescer,
dois custos aparecem juntos: efeitos implícitos (Evans) e dependência de alto nível para detalhes
(Martin). A mesma síntese afirma que a injeção de costuras **não sai do estilo procedural** — a
sequência permanece explícita; muda apenas a direção das dependências (§2.3). A tabela final de
"quando usar" (§5) já inclui uma recomendação voltada a sistemas com muitos agentes editando; como ela
é declaramente escrita "em diálogo com a tese AI-first", não é evidência independente contra a tese.

## 2. O que a tese afirma

- A meta é **menos tokens por decisão correta**, não menos tokens brutos; os três custos são
  descoberta, decisão e verificação ([`README.md`](../../draft/ai-optimized-architecture/README.md), "Tese";
  [`01-thesis-and-principles.md`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §2).
- A unidade é o **módulo autocontido**, não o procedimento: contrato, casos de uso, adaptadores e
  testes na mesma árvore; **um caso de uso por arquivo, nomeado por verbo**; teste colocalizado
  ([`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md) §1;
  [`01-thesis-and-principles.md`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §4).
- A sequência deve ser **visível e determinística**: ordem explícita de registros, slots, eventos e
  saídas; nada de `now()` ou aleatoriedade soltos; relógio/id injetados; erro estruturado
  ([`01-thesis-and-principles.md`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §6.11–6.12;
  [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6, invariants 11–12).
- Setas apontam para contratos, não para detalhes: `api/` é a única superfície cross-módulo;
  composição explícita no root; nenhum `new`/`resolve` escondido no caso de uso
  ([`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md) §3–§5;
  [`04-comparison.md`](../../draft/ai-optimized-architecture/04-comparison.md) §4).
- Portas custam contexto: **porta é uma aposta de mudança**. Relógio/id/random e integrações reais
  justificam a costura; ORM do próprio módulo, view e config, por padrão, não
  ([`04-comparison.md`](../../draft/ai-optimized-architecture/04-comparison.md) §4;
  [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.3).
- Domínio rico é **julgamento condicionado a invariante nomeada**, não forma obrigatória; CRUD simples
  e estável fica com arquitetura modular simples, e o kernel de despacho é *opt-in*
  ([`04-comparison.md`](../../draft/ai-optimized-architecture/04-comparison.md) §3 e §7;
  [`15-data-driven-dispatch.md`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §9;
  [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.2).
- Quando há variação real, a ordem vira **dado** (`edge.in`, `edge.out`, `events.order`), o handler é
  puro e a trilha é selada; operação sem casamento e pipeline sem terminal são erro explícito
  ([`15-data-driven-dispatch.md`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §3;
  [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.6).
- Verificação é `repo verify module=X`, a única fonte de "pronto"; disciplina só vira vantagem quando
  é sinal observável, gate barato, erro acionável e medição antes/depois
  ([`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.5;
  [`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md) §4).

**Leitura correta da relação.** A tese não prescreve nem proíbe procedural como paradigma; ela
prescreve forma de módulo, direção de seta e prova executável. O que ela toma do estilo procedural é a
**coordenação curta e legível**; o que ela rejeita é o pacote completo: política dependente de detalhe,
estado global e efeitos não declarados.

## 3. Prós: o que a referência adota e fortalece na tese

| Afirmação da referência | Onde a tese já a realiza | Fortalecimento concreto |
|---|---|---|
| Fluxo explícito e ordem como requisito (síntese §2.1; laços em HaskellWiki §1) | Um caso de uso por arquivo, nomeado por verbo ([`02`](../../draft/ai-optimized-architecture/02-module-contract.md) §1); `edge.in`/`edge.out`/`events.order` como listas ([`15`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §3) | O agente lê a sequência de cima para baixo em um arquivo; a ordem deixa de ser convenção escondida e passa a constar no manifesto e no diff |
| Decomposição sem hierarquia de interfaces (síntese §2.2) | `domain/` opcional ([`02`](../../draft/ai-optimized-architecture/02-module-contract.md) §1); "domínio rico só com invariante" ([`04`](../../draft/ai-optimized-architecture/04-comparison.md) §3); corte de padrões em [`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §4.1 | Menos cerimônia para módulos finos: o custo de contexto não é pago onde não há invariante que o justifique |
| DIP sem exigir OO (síntese §2.3, atribuída a Martin) | Portas em `api/`, composição no root ([`02`](../../draft/ai-optimized-architecture/02-module-contract.md) §4–§5); `determinism.injected` e `ports.budget` em [`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6 | A direção das setas é corrigida com um custo baixo: injeta-se a costura, não uma hierarquia de classes; casa com "porta é aposta de mudança" ([`04`](../../draft/ai-optimized-architecture/04-comparison.md) §4) |
| Separação entre cálculo sem efeito e comando simples (Evans, p. 21) | Handler puro no passo 3 do despacho ([`15`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §3); `domain/` sem I/O e SQL só no dono ([`02`](../../draft/ai-optimized-architecture/02-module-contract.md) §4 e §6) | Teste determinístico e replay deixam de depender de mundo real; o efeito fica localizado em `adapters/` e visível no diff |
| *Transaction Script* é uma forma legítima, não always um erro (Fowler, "nem sempre são a melhor ferramenta") | "CRUD simples e estável → arquitetura modular simples" ([`04`](../../draft/ai-optimized-architecture/04-comparison.md) §7); kernel *opt-in* ([`15`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §9) | A tese pode adotar o script transacional como caminho de ouro para o caso fino sem trair sua própria regra de não sobrecarregar o módulo |
| Efeitos devem ser nomeados e limitados (Evans, p. 24) | "Sem magia": injeção explícita, efeitos nomeados, erro estruturado ([`01`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §6.11); `errors.structured` e `dispatch.fail_loud` ([`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6) | Erro aponta o próximo passo em vez de virar depuração; a verificação observa efeitos declarados, não comportamento adivinhado |
| Legibilidade linear de cima para baixo (síntese §2.1) | Teste do agente sem memória: entrada, operação, testes, comando e dependências em poucos arquivos ([`01`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §3; [`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §2) | O estilo procedural é a forma mais barata de passar nesse teste quando o caso de uso é realmente curto |

## 4. Contras: onde a referência custa contexto/decisão/verificação ou contradiz a tese

| Custo na referência | Onde a tese hoje não cobre sozinha | Consequência para o agente |
|---|---|---|
| "Não pode haver garantias reais em software procedural" (Evans, p. 24): asserção não exclui efeito colateral adicional | `repo verify` produz **evidência executável**, não prova formal; a tese explicita que não elimina complexidade nem substitui revisão de efeito consequente ([`01`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §8; [`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §2) | Risco de tratar "verde" como pureza demonstrada. O gate prova os casos cobertos; fora deles, o efeito implícito continua podendo existir e precisa de sandbox/ADR, não de fé no gate |
| Estrutura "topo → detalhes" (Martin, p. 13) é o **default** do estilo: `datetime.now()`, `requests.post()`, SQL direto na regra | Os gates `boundary.imports`, `boundary.data`, `determinism.injected` e `root.owned` existem ([`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6), mas a receita de como inverter a costura sem adotar OO é implícita em [`02`](../../draft/ai-optimized-architecture/02-module-contract.md) §4–§5 | O agente escreve a versão mais curta, leva a falha do gate e gasta uma volta para descobrir onde a porta mora; é custo de decisão pago toda vez que o caso de uso toca I/O |
| *Transaction Script* repetido (Fowler): o segundo caso de uso (estorno, cancelamento) duplica a condição do primeiro | Nome canônico e `test.located` reduzem ambiguidade de nome e de teste, mas **nenhum gate detecta a mesma regra de negócio implementada em dois casos de uso**; [`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §4.2 trata duplicação como problema documental | A regra diverge silenciosamente: dois scripts verdes com comportamentos diferentes, e o agente precisa abrir ambos para decidir qual corrigir |
| Estado mutável compartilhado entre iterações (HaskellWiki; síntese §2.2) | Paralelismo por módulo ([`01`](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) §5), replay e trilha selada ([`15`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §3) pressupõem diffs comparáveis e execução reproduzível | Acumuladores fora da trilha tornam o resultado dependente de ordem não declarada; dois agentes ou dois runs podem produzir saídas diferentes com o mesmo manifesto |
| "Argument hopping": procedimentos decomposições crescem em parâmetros e estado compartilhado (síntese §3) | `ports.budget` limita o **número de portas**, não o tamanho das assinaturas; não há sinal para "função com many parâmetros" | Cada nova costura entra como mais um argumento em vários procedimentos; o agente lê mais assinaturas antes de decidir, e o pacote de contexto cresce sem gate que o sobre |
| *Boilerplate* de validação e persistência em cada caso de uso (Evans, "Declarative Design", p. 24) | A tese corta cerimônia de modelo, mas continua exigindo manifesto, `api/`, teste e comando por caso de uso; gerador cobre estrutura, não ainda todos os derivados ([`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.1, §4.1) | O mesmo bloco de validação é lido e testado várias vezes; o custo não é de modelo, é de repetição de informação que deveria ser derivada |
| Lote procedural com `try/except` acumulando erros (síntese §2.2) pode devolver "sucesso" com trabalho incompleto | `unmatched.error`, `pipeline.terminal`, `errors.structured` e `verify.only_gate` exigem falha explícita ([`18`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6) | Um script de importação pode terminar com a lista de erros preenchida e o gate ainda verde: verificação enganosa no caso mais comum de uso procedural em lote |
| Procedural como **identidade arquitetural** ("tudo é sequência") | A síntese própria da tese é "DDD-lite dá o mapa; Hexagonal-lite dá a direção das setas; AI-first dá o pacote de contexto e o loop de prova" ([`04`](../../draft/ai-optimized-architecture/04-comparison.md) §8) | Trocar a unidade módulo/contrato pela unidade procedimento desfaz fronteira, posse de dados e paralelismo — o agente volta a varrer o repositório |

## 5. Ideias incorporáveis

1. **Receita de inversão de costura para o caso de uso procedural.**
   - **Gatilho:** novo `use-cases/<verbo>` precisa de relógio, id, persistência ou HTTP.
   - **Onde entra:** [`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md) §4–§5, como `recipes/add-use-case.md`; síntese operacional em [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.2–§3.3.
   - **Gate/invariante:** `determinism.injected` + `ports.budget`; persistência ou integração nova exige `adr.linked`. Falha com arquivo, linha e "injete a porta do dono; veja `MODULE.md` §4" — não apenas "evite `now()`".
   - **Evidência necessária:** dois runs comparados, com o gate ligado e desligado: contagem de `now()`/SQL cru em `use-cases/` e tokens/decisão no `ctx`. Entra só se o gate mudar o diff ou o custo ([`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md) §4).

2. **Registro de regra com dono único (`rule.single_owner`).**
   - **Gatilho:** a mesma condição de domínio aparece pela segunda vez em outro caso de uso.
   - **Onde entra:** [`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md) §6/§10 e, como **invariante condicional**, na linha de base de [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §6 — respeitando a ressalva de [`16-data-driven-philosophy.md`](../../draft/ai-optimized-architecture/16-data-driven-philosophy.md) §4 de que `rules:` não entra sem evidência de regra que muda sem código.
   - **Gate/invariante:** manifesto com `rules: [{id, owner, test}]`; gate AST reprova reimplementação do mesmo `id` fora do dono e aponta arquivo/linha do dono. Não é gate de "modelar rico": é gate de **uma regra, uma fonte**.
   - **Evidência necessária:** mutação intencional da regra no dono; o outro caso de uso deve falhar ou sinalizar dependência. Medir voltas do agente antes/depois em tarefa de alteração de regra.

3. **Sequência procedural como dado, não como código principal.**
   - **Gatilho:** módulo com variação real (mais de uma operação, guardas, listeners ou auditoria).
   - **Onde entra:** [`15-data-driven-dispatch.md`](../../draft/ai-optimized-architecture/15-data-driven-dispatch.md) §3 e §9; forma canônica em [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.6.
   - **Gate/invariante:** `dispatch.declared` + `pipeline.terminal` + `ast.closed` + `trace.replayable` (INV-25): handler puro, nenhum laço/estado mutável dentro da AST, ordem lida do manifesto, política selada na trilha.
   - **Evidência necessária:** `repo replay` com a mesma trilha e a política selada produz o mesmo resultado; a troca de ordem aparece como diff do manifesto, sem edição de código. Sem isso, a "sequência como dado" é só mais uma tabela para ler.

4. **Lote procedural com falha agregada explícita.**
   - **Gatilho:** script de migração/importação com `for` e acumulador de erros — o caso canônico da referência §2.2.
   - **Onde entra:** um exemplo executável em [`03-examples.md`](../../draft/ai-optimized-architecture/03-examples.md) e o contrato de saída em [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §3.5.
   - **Gate/invariante:** `unmatched.error`/`dispatch.fail_loud` + `errors.structured` + `sandbox.clean`; resultado com `{processed, failed, errors[]}` em schema fechado; nenhum `except` que converta falha em sucesso; modo estrito falha `repo verify` quando `failed > 0`.
   - **Evidência necessária:** fixture com uma linha inválida produz exit codificado, arquivo/linha e correção sugerida — nunca gate verde com trabalho parcial.

5. **Fronteira de efeitos: cálculo puro, comando simples, I/O só em `adapters/`.**
   - **Gatilho:** caso de uso que calcula e grava no mesmo procedimento (Evans, p. 21).
   - **Onde entra:** [`02-module-contract.md`](../../draft/ai-optimized-architecture/02-module-contract.md) §4–§5 e a política de "o que não vira gate" em [`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md) §6 — o gate é sobre I/O, não sobre riqueza de domínio.
   - **Gate/invariante:** `boundary.data` + `root.owned` + `surface.exports`; AST gate falha se `use-cases/` chama `datetime.now()`, `rand()`, `requests.*` ou `conn.execute()`, com erro "mova para `adapters/` e injete a porta".
   - **Evidência necessária:** teste de mutação — mover a chamada para o adaptador torna o gate verde e `repo verify module=X` passa duas vezes seguidas, sem flake.

6. **Medir o estilo procedural por decisão, não por linha.**
   - **Gatilho:** ADR discutindo "script direto é mais simples" como argumento de forma.
   - **Onde entra:** [`04-comparison.md`](../../draft/ai-optimized-architecture/04-comparison.md) §7/§9 e a regra de gate novo em [`18-global-review-and-minimal-core.md`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) §4.4.
   - **Gate/invariante:** `metrics.observed` + teste de remoção de gate ([`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md) §4): toda defesa do script direto tem de registrar tokens/decisão, voltas e latência de `verify`, com a alternativa descartada nomeada no ADR.
   - **Evidência necessária:** execução real com fixtures determinísticas; nenhuma métrica autorrelatada pelo agente. Se a diferença desaparecer, a preferência é estilo, não arquitetura — e sai do `ctx`.

## 6. Veredito

**Adapt.** Adotar o procedural como forma de execução de casos de uso finos e de scripts de borda, mas
rejeitá-lo como princípio global de dependência ou de estado — a tese só o mantém quando a sequência é
visível no manifesto, as costuras são injetadas no root e cada efeito é provado por gate barato.
