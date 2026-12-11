# 08 — Monólito modular e outras formas de deployment vs. tese AI-first

> **Escopo.** Contrastar `../architectural-styles/05-monolito-modular-e-outras.md` com a tese em
> `../../../draft/ai-optimized-architecture/`, especificamente a decisão de **forma** (monólito
> clássico, monólito modular, microsserviços), a modularização por fatia vertical, os contratos
> entre módulos e o enforcement da fronteira. Não reavalio aqui modelagem de domínio, setas de
> dependência nem despacho por evento — esses recortes pertencem a outros documentos desta série.
> **Convenção:** itens marcados **Fonte** são afirmações registradas no dossiê (citações curtas,
> tradução nossa); itens marcados **Síntese** são inferências nossas, inclusive quando o dossiê
> as apresenta como posição da tese. Links de proveniência: `../fontes.md` (acesso em 2026-12-11).

## O que a referência afirma

**Fonte — Grzybek, *Modular Monolith: A Primer* (2019):** "Monolith is nothing more than a system
that has exactly one deployment unit. No less no more." O mesmo texto recusa a equiparação entre
monólito e mau design: "Monolith architecture does not imply that the system is poor designed, not
modular or bad. It does not say anything about quality."
([original](https://www.kamilgrzybek.com/blog/posts/modular-monolith-primer);
[espelho](../architectural-styles/downloads/modular-monolith-primer-kamil-grzybek.html);
[registro local](../architectural-styles/05-monolito-modular-e-outras.md), §2.1).

**Fonte — Grzybek (2019):** um módulo deve ser "independent and interchangeable", conter
"everything necessary to provide desired functionality" e ter "a defined interface". A
independência é medida por "number of dependencies", "strength of dependencies" e "stability of
the modules on which the module depends". O módulo de negócio que entrega feature completa é
chamado de "Vertical Slices"; o autor o contrasta com módulos técnicos (GUI, lógica de aplicação,
acesso a dados), nos quais uma mudança de feature atravessa todos os pacotes. O contrato é "an
'entry point' to our module", deve ser "unambiguous", estável e esconder o resto por
encapsulation; pode ser fachada síncrona ou evento publicado (§2.2, mesmo link acima).

**Fonte — Grzybek (2019):** "as an IT industry we have made a false start adopting microservice
architecture to such an extent"; microsserviços "solve some problems by generating others in
return" (§1, mesmo link acima).

**Fonte — Simon Brown, *Modular monolith and "package by component"*:** "package by component"
reúne as responsabilidades de um componente de granularidade grossa em um único pacote; o ganho
citado é "if you're writing code that needs to do something with orders, there's once place to go
— the OrdersComponent". O autor caracteriza "package by layer" como três baldes grandes que
"doesn't 'scream' anything about the business domain", e diz que tanto layer quanto feature são
"suboptimal". Componentes bem definidos são "a stepping stone to a microservices architecture";
a diferença é o *decoupling mode* — o contrato já permite extração posterior
([original](https://simonbrown.je/modular-monolith);
[espelho](../architectural-styles/downloads/modular-monolith-simon-brown.html);
[registro local](../architectural-styles/05-monolito-modular-e-outras.md), §2.3).

**Fonte — Brown, sobre enforcement:** a resposta típica dos times é "we enforce this principle
through good discipline and code reviews, because we trust our developers"; "far smaller number"
usa análise estática (NDepend, Structure101/Sonar, Checkstyle, ArchUnit) para checar violações no
build. O autor conclui que essas abordagens são "fallible", com "feedback loop [...] longer than
it should be", e preferiria "use the compiler to enforce my architecture if at all possible"
(§2.4, mesmo link acima).

**Fonte — Grzybek, *Architecture Enforcement* (2020), citando George Fairbanks:** "Your
architecture models and your source code will not show the same things. The difference between
them is the model-code gap"; com prazo e features, "our implementation begins to differ
significantly from the design" e, no monólito modular, perde-se "modularity, independence and
everything begins to communicate with everything". Os três níveis são "through the compiler,
automated tests and code review"; a recomendação é "private by default", architecture tests
("NetArchTests or ArchUnit") e ADRs com "context, decision and consequences", para que no code
review se possa "paste the link to the appropriate ADR". Fecho: "we should use the computer as
much as possible and treat code-review as the last line of defense"
([original](https://kamilgrzybek.com/blog/posts/modular-monolith-architecture-enforcement);
[espelho](../architectural-styles/downloads/modular-monolith-enforcement-kamil-grzybek.html);
[registro local](../architectural-styles/05-monolito-modular-e-outras.md), §3).

**Fonte — Brown:** "if people can't build monoliths properly, microservices won't help"
(§1, link de Brown acima).

**Síntese do dossiê, não citação das fontes:** o monólito clássico tem um deploy e transação
única, mas pior descoberta; o monólito modular entrega localidade e contrato sem rede ao preço de
enforcement; microsserviços compram isolamento de deploy/falha/propriedade com mais contratos,
repositórios e pior verificabilidade ponta a ponta (§5). A frase de fechamento — "DDD decide o que
é estável; Hexagonal decide onde fica a seta; Clean/Onion dão o vocabulário da seta; CQRS/ES
decidem se o tempo entra no modelo; o monólito modular decide o raio de explosão; AI-first exige
que a decisão seja detectável no diff" — é extensão explícita da tese (§9). A tabela de fontes
também registra Garg/Thoughtworks (2022), com disclaimer de que são opiniões dos autores; o
dossiê não atribui a ela nenhuma afirmação específica, portanto não a uso como evidência aqui
(`../fontes.md`, "Estilos arquiteturais").

## O que a tese afirma

**Síntese da tese (posição declarada, não fonte externa):** o objetivo é "menos tokens por decisão
correta", medido em descoberta, decisão e verificação
([README](../../draft/ai-optimized-architecture/README.md), "Tese";
[01](../../draft/ai-optimized-architecture/01-thesis-and-principles.md), §§1–2). Um módulo é ao mesmo
tempo unidade de contexto, trabalho, verificação, paralelismo e propriedade; a árvore canônica
separa `MODULE.md`, `api/`, `use-cases/`, `adapters/`, `tests/` e declara tabelas e comandos no
manifesto ([02](../../draft/ai-optimized-architecture/02-module-contract.md), §§1–2). Fronteira
"honesta" exige sinais observáveis: `surface.exports`, `boundary.imports`, `boundary.data`,
`test.located`, `commands.live`, `index.fresh` (02, §10).

**Síntese da tese (decisão de forma):** "Esta proposta **não é neutra** quanto à forma de
deployment"; o monólito modular é a forma preferencial, o clássico é diagnóstico/estágio
transitório e microsserviço é "exceção condicionada a evidência de escala, propriedade ou
isolamento de falha"
([07](../../draft/ai-optimized-architecture/07-modular-monolith-path.md), cabeçalho e §§1–3). A
tese paga a fronteira "em código, dentro de um único repositório", sem taxa de rede,
versionamento entre serviços, consistência eventual ou deploy coordenado, e atribui ao agente
`ctx` e invariantes executáveis (07, §2). A regra é "não extraia serviço para satisfazer
arquitetura"; toda saída exige ADR, contrato versionado, índice federado e e2e distribuído (07,
§§4 e 6). A comparação registra a mesma decisão e a política: nova porta só com troca/fake real,
novo módulo com manifesto+contrato+teste+comando, extrair serviço só com evidência
([04](../../draft/ai-optimized-architecture/04-comparison.md), §§6, 9 e 10).

**Síntese da tese (síntese canônica e limites):** a revisão global fixa "modular para trabalho
novo; clássico só como MVP transitório", reduz o catálogo a 14 invariantes de linha de base e
exige que `repo verify module=X` seja a única fonte de verde, com erro contendo arquivo, linha e
`hint`
([18](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md), §§2, 3.5, 4.2 e
6). Extração de serviço permanece julgamento de classe C: vira ADR com gatilho, não gate de forma
(01, §7). A tese declara explicitamente que **não** resolve distribuição e consistência de
sistemas distribuídos (01, §8); a escolha do monólito modular serve justamente para manter esses
custos fora do loop do agente (05 do dossiê, §6).

## Prós: o que a referência fortalece na tese

| Afirmação da referência | Fortalecimento na tese | Onde entra / condição |
|---|---|---|
| "exactly one deployment unit" (Grzybek 2019) | Dá lastro à transação única e ao loop de verificação sem contract test nem e2e distribuído | [07 §2](../../draft/ai-optimized-architecture/07-modular-monolith-path.md); condição: não confundir "um deploy" com "um módulo para tudo" |
| "Vertical Slices": módulo com tudo que a feature precisa | É a forma física da localidade (6.1) e da unidade de trabalho de [02](../../draft/ai-optimized-architecture/02-module-contract.md) | Gate: `boundary.imports` + `test.located`; sem eles, fatia é só pasta |
| Contrato como entry point estável e encapsulado; fachada síncrona **ou** evento publicado | Justifica `api/` como superfície exclusiva e eventos como contrato, sem exigir rede | [02 §3](../../draft/ai-optimized-architecture/02-module-contract.md), `surface.exports`; [04 §1](../../draft/ai-optimized-architecture/04-comparison.md) |
| Independência medida por número, força e estabilidade das dependências | Transforma "baixo acoplamento" de slogan em grandeza observável, compatível com a cobrança de sinal de [06](../../draft/ai-optimized-architecture/06-reflection-invariants.md) §4 | Aplicar como métrica derivada de `index.json`, não como novo ID de gate sem prova |
| Brown: "there's once place to go" | Apoia a regra anti-pasta-técnica-global e o teste do agente sem memória | [02 §1](../../draft/ai-optimized-architecture/02-module-contract.md); [01 §3](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) |
| Brown: disciplina e code review são falíveis; compilador é preferível | Corrobora a conversão B → garantia e o "teste de teatro" | [06 §4](../../draft/ai-optimized-architecture/06-reflection-invariants.md); [18 §4.4](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) |
| Grzybek 2020: model-code gap e degradação sob prazo | Justifica hash de staleness, índice gerado e `index.fresh` como verdade derivada, não prosa | [01 §6.10](../../draft/ai-optimized-architecture/01-thesis-and-principles.md); [18 §2.3](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md) |
| Três níveis: compilador → testes de arquitetura → revisão com ADR | Ordem coincide com a preferência da tese por gate barato antes de humano | [18 §3.5](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md), relatório acumulado de `repo verify` |
| Microsserviços "solve some problems by generating others" e "if people can't build monoliths properly..." | Sustenta "exceção com evidência" em vez de adoção por moda | [07 §§4 e 7](../../draft/ai-optimized-architecture/07-modular-monolith-path.md); [04 §6](../../draft/ai-optimized-architecture/04-comparison.md) |

## Contras: onde a referência custa contexto/decisão/verificação ou contradiz a tese

| Limite da referência | Custo ou contradição para a tese | Correção exigida pela tese |
|---|---|---|
| "good discipline and code reviews, because we trust our developers" (Brown) é a resposta majoritária descrita | Para agente, é disciplina de classe B: convenção escrita vira contexto consumido e decisão repetida; a fonte oferece poucos mecanismos automáticos | Classificar como B e mecanizar: `surface.exports`/`boundary.imports` com erro acionável ([06 §3](../../draft/ai-optimized-architecture/06-reflection-invariants.md)) |
| "private by default" e uso do compilador pressupõem módulos fortes de linguagem (ex.: `internal` em .NET) | A tese é agnóstica de linguagem; em TS/Python, visibilidade por convenção não é gate e o agente precisa adivinhar a fronteira | Allowlist explícita de exports checada por AST com arquivo/linha/`hint`, não confiança no compilador ([02 §10](../../draft/ai-optimized-architecture/02-module-contract.md)) |
| Architecture test de Grzybek verifica dependência domain → application | Não cobre acoplamento por dados: `SELECT` em tabela alheia passa no teste de imports e cria fronteira invisível ao AST | `boundary.data` com dono de tabela no manifesto e guard de SQL ([02 §6](../../draft/ai-optimized-architecture/02-module-contract.md)) |
| Teste de arquitetura é descrito como "unit tests" com `AssertArchTestResult` | Booleano de passa/falha sem `{code,message,reproduce,hint}` obriga o agente a reexplorar; latência do loop não é especificada | Relatório acumulado de `repo verify`, erro estruturado, orçamento de latência ([18 §3.5](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md); [05 §5](../../draft/ai-optimized-architecture/05-tooling-and-adoption.md)) |
| ADR com "context, decision and consequences" e link colado no code review | Falta gatilho, alternativas descartadas e ligação ao diff; "colar link" pressupõe revisor humano na loop, não agente autônomo | Uma página por decisão em `decisions/`, `adr.linked` e alternativas descartadas ([18 §§3.1 e 4.2](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md); [04 §9](../../draft/ai-optimized-architecture/04-comparison.md)) |
| Brown chama componentes bem definidos de "stepping stone to a microservices architecture" | Introduz extração como destino implícito: contrato versionado e portas cedo viram contexto pago antes da evidência; a tese inverte a seta | Extração só com escala/propriedade/falha medida; porta só com troca/fake real ([07 §4](../../draft/ai-optimized-architecture/07-modular-monolith-path.md); [04 §4](../../draft/ai-optimized-architecture/04-comparison.md)) |
| "everything necessary" do módulo vertical e "once place to go" do componente não limitam tamanho | Componente pode virar mini-monólito interno: localidade continua, mas a unidade estoura a janela e o raio de explosão | Um caso de uso por arquivo, `read_first` curto, `ctx` limitado; dividir módulo quando o teste de cinco perguntas falha ([01 §4](../../draft/ai-optimized-architecture/01-thesis-and-principles.md); [18 §3.9](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md)) |
| "exactly one deployment unit" é neutro quanto a qualidade, mas acopla falha e release da aplicação inteira | `6.9` (baixo raio de explosão) vale para edição, não para runtime: um bug em qualquer módulo derruba o único deploy; a fonte não oferece mitigação | Tratar isolamento de falha como evidência legítima de extração, sem reclassificar cada módulo como serviço ([07 §3](../../draft/ai-optimized-architecture/07-modular-monolith-path.md), §6) |
| "number, strength, stability" ficam como conceitos, sem limiar ou comando | Sem sinal e gate, mesmo métrica vira opinião; a tese exige medição antes/depois sob pena de cerimônia | Publicar contagem derivada no índice e exigir medição do efeito no agente antes de criar gate ([06 §4](../../draft/ai-optimized-architecture/06-reflection-invariants.md)) |
| Modelo de Grzybek assume módulos de negócio "independentes", mas não trata `platform/`, composition root nem dados compartilhados | A tese reduz a árvore obrigatória (sem `domain/`, `ui/`, `recipes/` obrigatórios) e centraliza decisão de implementação no root; seguir "tudo no módulo" ao pé da letra duplica infraestrutura e reabre ambiguidade | Manter plataforma e root explícitos; módulo dono de dados, não de toda a infra ([18 §3.2](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md); [02 §5](../../draft/ai-optimized-architecture/02-module-contract.md)) |
| A fonte não endereça agentes, nem promete resolver consistência distribuída | Usar a citação de Brown como prova empírica de ganho de contexto seria extrapolação; o próprio recorte da tese reconhece o limite | Manter a distinção **Fonte**/**Síntese** e não creditar a referência a métricas `tokens_to_first_correct_edit` ou `verification_latency` ([01 §8](../../draft/ai-optimized-architecture/01-thesis-and-principles.md); [05 §5](../../draft/ai-optimized-architecture/05-tooling-and-adoption.md)) |

## Ideias incorporáveis

1. **Orçamento de dependências intermodulares derivado dos três fatores de Grzybek.** *Gatilho:*
   novo crossing `A → B/api/` ou aumento do número de contratos consumidos. *Onde entra:* estender
   a política de [04 §9](../../draft/ai-optimized-architecture/04-comparison.md) e o índice de
   [02 §8](../../draft/ai-optimized-architecture/02-module-contract.md), sem criar ID novo até
   validação (18 §4.2 proíbe ID órfão). *Gate:* `boundary.imports` passa a emitir, além do erro de
   arquivo/linha, a contagem de dependências e a estabilidade do módulo dependido calculadas por
   `repo index`; `index.fresh` falha se o relatório divergir do código. *Evidência:* executar um run
   com o relatório desligado e outro com ele ligado, comparando arquivos abertos e tokens até a
   primeira edição correta; só promover a métrica a gate se houver diferença.

2. **Fechar o model-code gap com staleness de contrato e documento.** *Gatilho:* `MODULE.md`,
   `api/` ou receita citam símbolo, comando ou tabela que não existe mais. *Onde entra:*
   [18 §2.3 e §3.5](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md)
   (manifesto como verdade, índice/fake/doc como derivados com hash). *Gate:* `index.fresh` mais
   hash de staleness em `repo verify`, com erro `{code,message,reproduce,hint}` apontando o
   arquivo morto e o comando de regeneração. *Evidência:* mutação controlada — alterar um contrato
   sem atualizar o manifesto deve falhar em segundos; medir voltas do agente com e sem o gate.

3. **Architecture tests como gates de `repo verify`, não como suíte paralela.** *Gatilho:* módulo
   importa implementação alheia, define regra de negócio em `adapters/` ou usa `now()` fora da
   plataforma. *Onde entra:* [02 §10](../../draft/ai-optimized-architecture/02-module-contract.md)
   e [18 §3.5](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md).
   *Gate:* `surface.exports`, `boundary.imports`, `root.owned` e `determinism.injected` no mesmo
   relatório acumulado, com arquivo, linha e dica de correção; nenhum "verde" fora de
   `repo verify` conta como pronto (`verify.only_gate`). *Evidência:* mutation test por gate e
   medição da latência do loop editar→verificar; remover o gate por um run e exigir piora
   observável no diff ou no custo.

4. **ADR do dossiê convertido em rastro ligado ao diff.** *Gatilho:* extrair serviço, abrir porta
   pública ou mudar contrato publicado. *Onde entra:* `decisions/` de
   [18 §3.1](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md), política de
   [04 §9](../../draft/ai-optimized-architecture/04-comparison.md) e exceções de
   [07 §6](../../draft/ai-optimized-architecture/07-modular-monolith-path.md). *Gate:* `adr.linked`
   (acrescido de `ports.budget` quando o excesso de portas é o motivo), com campos obrigatórios
   gatilho, evidência, alternativas descartadas e consequência. *Evidência:* PR sem ADR falha;
   medir reaberturas da mesma decisão e tokens gastos em code review antes/depois.

5. **Limite de janela para a "fatia vertical".** *Gatilho:* módulo exige abrir mais do que poucos
   arquivos para responder às cinco perguntas do teste do agente sem memória. *Onde entra:*
   [01 §§3–4](../../draft/ai-optimized-architecture/01-thesis-and-principles.md) e checklist de
   [02 §9](../../draft/ai-optimized-architecture/02-module-contract.md). *Gate:* `repo ctx module=X`
   respeita `--max-tokens`, termina com comando de prova e inclui `read_first` com no máximo cinco
   arquivos; `test.located` vincula cada caso de uso ao seu teste. *Evidência:* agente limpo
   responde entrada, operação, testes, comando e dependências; se falhar, dividir o módulo e
   comparar `tokens_to_first_correct_edit` antes/depois.

6. **Allowlist de exports como tradução de "private by default" para linguagens sem módulos
   fortes.** *Gatilho:* alvo de implementação sem visibilidade `internal`/equivalente. *Onde entra:*
   matriz de dependências de [02 §§3–4](../../draft/ai-optimized-architecture/02-module-contract.md)
   e árvore mínima de
   [18 §3.2](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md). *Gate:*
   `surface.exports` falha com arquivo, linha e "mova para `api/`"; teste negativo importa
   `adapters/` de outro módulo e deve falhar. *Evidência:* rodar com o gate desligado e verificar
   se o agente passa a ler a implementação alheia; se não passar, o gate é cerimônia e sai.

7. **Inverter "stepping stone" em critério de extração com evidência.** *Gatilho:* escala própria,
   propriedade organizacional ou isolamento de falha passam a ser medidos, não apenas desejados.
   *Onde entra:* [07 §§4 e 6](../../draft/ai-optimized-architecture/07-modular-monolith-path.md),
   `decisions/` de
   [18 §5.1](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md). *Gate:*
   `adr.linked` + `index.fresh` + contrato versionado + e2e distribuído; sem evidência, a decisão
   permitida é permanecer no monólito modular. *Evidência:* antes/depois de latência, taxa de
   falha e ritmo de deploy por dono; registrar explicitamente o custo extra de contexto para o
   agente, que a tese não promete eliminar.

## Veredito

**Veredito — adaptar:** adotamos a forma do monólito modular como linha de base (um deploy,
transação única, fatias verticais com contrato sem rede), mas rejeitamos enforcement por
disciplina/revisão e a extração como destino, exigindo que cada mecanismo da referência vire sinal
observável, gate barato e ADR ligado ao diff antes de entrar no pacote de contexto da tese.
