# 05 — Monólito modular e outras formas de deployment

## 1. Pergunta central

**Qual forma de deployment e modularização entrega fronteiras fortes e verificação rápida sem
pagar o custo de contextos distribuídos?**

**Fonte (Grzybek, 2019, tradução nossa):** "as an IT industry we have made a false start
adopting microservice architecture to such an extent. Instead of focusing on architectural
drivers, we believed that microservices are medicine for all the evil that sits in monolithic
applications. [...] Each architecture has its pros and cons — microservices are no exception.
They solve some problems by generating others in return."
(`downloads/modular-monolith-primer-kamil-grzybek.html`)

**Fonte (Brown, collection page):** "if people can't build monoliths properly, microservices
won't help."
(`downloads/modular-monolith-simon-brown.html`)

**Síntese:** este documento trata de **onde ficam as fronteiras de propriedade e de deploy**.
Ele complementa `01-ddd.md` (modelo), `02-hexagonal.md` (setas de dependência),
`03-clean-e-onion.md` (camadas internas) e `04-…` (comunicação por eventos).

## 2. Definições (o que a fonte afirma)

### 2.1 Monólito

**Fonte (Grzybek, 2019, tradução nossa):** "Monolith is nothing more than a system that has
exactly one deployment unit. No less no more." O autor rejeita a associação automática com
má qualidade: "Monolith architecture does not imply that the system is poor designed, not
modular or bad. It does not say anything about quality."

### 2.2 Modularidade

**Fonte (Grzybek, 2019, tradução nossa):** para ser modular, um módulo deve ser
"independent and interchangeable", conter "everything necessary to provide desired
functionality" e ter "a defined interface". A independência é medida por três fatores:
"number of dependencies", "strength of dependencies" e "stability of the modules on which the
module depends".

**Fonte (Grzybek, 2019, tradução nossa):** "the module in the Modular Monolith is a business
module that is able to fully provide a set of desired features. This kind of design is called
'Vertical Slices'". O autor contrasta com módulos técnicos (GUI, lógica de aplicação, acesso a
dados): mudanças de funcionalidade de negócio atravessam todos eles, enquanto mudanças
técnicas são raras.

**Fonte (Grzybek, 2019, tradução nossa):** "A Contract is what we make available outside so it
is very important. It is an 'entry point' to our module. Good Contract should be unambiguous
and contain only what clients of a given contract need. We should keep it stable (to not break
our clients) and hide everything else behind it (Encapsulation)." O contrato pode ser "some
kind of facade for synchronous calls (e.g. public method or REST service)" ou "an published
event for asynchronous communication".

**Fonte (Grzybek, 2019, tradução nossa, resumo do autor):** "Modular Monolith architecture is
a explicit name for a Monolith system designed in a modular way. To achieve a high level of
modularization each module must be independent, has everything necessary to provide desired
functionality (separation by business area), encapsulated and have a well-defined
interface/contract."

### 2.3 Package by component (Simon Brown)

**Fonte (Brown, tradução nossa):** "package by component" é "a hybrid approach to everything
we've seen so far, with the goal of bundling all of the responsibilities related to a single
coarse-grained component into a single Java package". A definição vem do modelo C4:
"a grouping of related functionality behind a well-defined interface, which resides inside an
execution environment (i.e. an application)".

**Fonte (Brown, tradução nossa):** comparação com as alternativas:

| Abordagem | Caracterização do autor (tradução nossa) |
|---|---|
| Package by layer | "one layer for the web code, one for 'business logic' and one for persistence"; rápido no início, mas "once your software grows in scale and complexity, you will quickly find that having three large buckets of code isn't sufficient"; "doesn't 'scream' anything about the business domain" |
| Package by feature | "a 'vertical' slicing, based upon related features, domain concepts, bounded contexts, or aggregate roots"; o código "screams something about the business domain"; segundo o autor, tanto layer quanto feature são "suboptimal" |
| Ports and adapters / Hexagonal / Onion / Clean | "business/domain focussed code is independent and separate from the technical implementation details such as frameworks and databases"; "The major rule here is that the 'outside' depends on the 'inside'; never the other way around" |
| Package by component | "a key benefit [...] if you're writing code that needs to do something with orders, there's once place to go — the OrdersComponent. Inside the component is still a separation of concerns, so the 'business logic' is separate from data persistence, but that's a component implementation detail that consumers don't need to know about." |

**Fonte (Brown, tradução nossa):** "You can think of well-defined components in a monolithic
application as being a stepping stone to a microservices architecture." A diferença é o
*"decoupling mode"* — o componente pode ser extraído depois porque já tem contrato.

### 2.4 Aplicação da regra da dependência por ferramentas

**Fonte (Brown, tradução nossa):** uma regra típica é "'web controllers should never access
repositories directly'". Perguntado como enforcement, o autor diz que muitos times respondem
"we enforce this principle through good discipline and code reviews, because we trust our
developers", mas "far smaller number of teams tell me that they use static analysis tools
(e.g. NDepend, Structure101/Sonar, Checkstyle, ArchUnit, etc) to check and automatically
enforce architecture violations at build time". Exemplo de regra: "types in package **/web
should not access types in **/data". Também cita "Spring Modulith" com testes automáticos que
falham se as definições de módulo são rompidas. Conclusão: "The problem with such approaches
is that they are fallible, and the feedback loop is longer than it should be. [...] I'd
personally like to use the compiler to enforce my architecture if at all possible."

## 3. Enforcement: o modelo-code gap

**Fonte (Grzybek, 2020, citando George Fairbanks, tradução nossa):** "Your architecture models
and your source code will not show the same things. The difference between them is the
model-code gap." E: "Initially, the code and models might correspond perfectly, but over time
they tend to diverge. Code evolves as features are added and bugs are fixed. Models evolve in
response to challenges or planning needs."

**Fonte (Grzybek, 2020, tradução nossa):** a degradação típica: "at some point it is not easy
anymore. Functionalities and code are increasing, requirements changes are starting to appear,
deadlines are chasing. We start making shortcuts and our implementation begins to differ
significantly from the design. In the case of the Modular Monolith architecture, we most often
lose [...] modularity, independence and everything begins to communicate with everything."

**Fonte (Grzybek, 2020, tradução nossa):** três níveis de enforcement — "through the compiler,
automated tests and code review". Sobre o compilador: "The compiler is your best friend"
e "private by default. If something cannot be private, let it be available within the
module's range, but still inaccessible to others." Sobre testes de arquitetura: "these are unit
tests, but instead of testing business functionalities they test our codebase in the context
of architecture", com bibliotecas como "NetArchTests or ArchUnit". Exemplo literal do autor:

```csharp
// Architecture test - domain layer does not have dependency to infrastructure
[Test]
public void DomainLayer_DoesNotHaveDependency_ToInfrastructureLayer()
{
 var result = Types.InAssembly(DomainAssembly)
 .Should()
 .NotHaveDependencyOn(ApplicationAssembly.GetName().Name)
 .GetResult();
 AssertArchTestResult(result);
}
```

**Fonte (Grzybek, 2020, tradução nossa):** sobre ADRs, citando a definição popular: "an
architectural decision record (ADR) is a document that captures an important architectural
decision made along with its context and consequences". Template sugerido: "context, decision,
and consequences". Benefícios no code review: "instead of writing why something is wrong, you
can just paste the link to the appropriate ADR instead of explaining why we do it like that".
Conclusão: "we should use the computer as much as possible and treat code-review as the last
line of defense."

## 4. Layout ou fluxo concreto

**Síntese (layout do monólito modular na tese):**

```
src/
  modules/
    billing/
      MODULE.md        # dono, token canônico, contrato, comando de verificação
      api/             # contrato público: fachada síncrona e/ou eventos publicados
      domain/          # regras de negócio (quando há complexidade)
      application/     # casos de uso
      infra/           # persistência e adaptadores do módulo
      tests/           # teste rápido do módulo
    catalog/
    identity/
  platform/            # infraestrutura comum, registries, config
  main/                # composition root / bootstrap
```

**Fluxo entre módulos (síntese; compatível com Grzybek 2019, §"Module must have defined
interface"):**

```
módulo A → api/ de B (fachada síncrona)  OU  evento publicado por A → assinante em B
nunca: A → infra/ de B
```

**Fonte (Grzybek, 2019, tradução nossa):** módulos devem ser "independent and interchangeable"
e tudo o que é compartilhado "outside" é "the public API of the module; therefore,
encapsulation is an inseparable element of modularity".

## 5. Tradeoffs

| Dimensão | Fonte / síntese | Efeito |
|---|---|---|
| Um deployment unit | **Fonte** (Grzybek 2019): "exactly one deployment unit" | Transação única, deploy simples; acoplamento de falha e de release |
| Vertical slices | **Fonte** (Grzybek 2019): módulo de negócio com tudo que precisa | Mudança de feature toca um módulo; exige disciplina de fronteira |
| Contrato explícito | **Fonte** (Grzybek 2019): entry point estável, encapsulation | Permite paralelismo; contrato mal dimensionado vaza implementação |
| Independência | **Fonte** (Grzybek 2019): número, força e estabilidade das dependências | Medida concreta, não slogan |
| Package by component | **Fonte** (Brown): "there's once place to go" | Localidade; componente grande pode virar mini-monólito interno |
| Encapsulation por compilador | **Fonte** (Grzybek 2020): "private by default", assembly/internal em .NET | Melhor feedback; em linguagens sem módulos fortes exige convenção + teste |
| Architecture tests | **Fonte** (Grzybek 2020); **Fonte** (Brown): ArchUnit, NetArchTests, Spring Modulith | Detecta violações cedo; escrever e manter regras tem custo |
| Code review como último recurso | **Fonte** (Grzybek 2020): "people can be wrong" e consome tempo | ADRs reduzem repetição, não eliminam erro humano |
| Model-code gap | **Fonte** (Grzybek 2020, citando Fairbanks) | Sem checagem, a arquitetura se degrada com prazo e features |
| Microsserviços | **Fonte** (Grzybek 2019): resolvem problemas gerando outros; **Fonte** (Brown): "if people can't build monoliths properly, microservices won't help" | Separar deployment não corrige modularidade ausente |

**Síntese (comparação das três formas):**

| Forma | Vantagem para a tese | Custo para a tese |
|---|---|---|
| Monólito clássico (sem módulos) | Um deploy, transação única, setup simples | Pior descoberta: agente varre o repositório para achar a feature |
| Monólito modular | Localidade + contrato sem rede + verificação em segundos | Exige enforcement (compilador/testes/ADRs) |
| Microsserviços | Isolamento de deploy, propriedade e falha | Mais contratos, mais repositórios, verificabilidade ponta a ponta pior |

## 6. Relação com a tese AI-first

**Compatível (síntese; ver `draft/ai-optimized-architecture/04-comparison.md` §§6 e 10 e
`draft/ai-optimized-architecture/07-modular-monolith-path.md`):**

- módulo com dono e token é a unidade natural de paralelismo entre agentes (princípio 6.5
  da tese: metadados legíveis por máquina);
- `api/` é o contrato público explícito (princípio 6.3), permitindo distinguir "posso mudar"
  de "afeta outros módulos";
- architecture tests são a mecanização das regras negativas (princípio 6.4: um caminho de
  ouro, e só um);
- ADRs são documentação como contexto executável (princípio 6.10), com o mesmo efeito descrito
  por Grzybek: evitar reabrir decisão no code review;
- "private by default" e arquitetura checada por compilador correspondem ao princípio 6.11
  ("Sem magia") e ao baixo raio de explosão (6.9).

**Síntese (posição da tese):** o monólito modular é a **recomendação padrão de forma**. Ele
mantém transação única e um único deploy, mas entrega ao agente localidade, contrato sem
rede, fronteira checada e verificação em segundos. Extração de serviço é consequência de
escala, domínio ou propriedade organizacional — nunca pré-condição para "arquitetura boa".
Essa é uma decisão da tese, não uma prescrição literal de Grzybek ou Brown.

**Delimitação (síntese):** a tese reconhece que não resolve distribuição e consistência de
sistemas distribuídos (`01-thesis-and-principles.md` §8). O monólito modular é escolhido em
parte para manter esses custos fora do loop do agente.

## 7. Quando escolher

| Cenário | Escolha (síntese) | Fundamento |
|---|---|---|
| Produto novo, escopo incerto, equipe/agentes em paralelo | Monólito modular + contratos | Grzybek: módulo de negócio com tudo que precisa; Brown: localidade do componente |
| Monólito clássico já existente | Modularizar por fatia vertical antes de pensar em serviços | Brown: "if people can't build monoliths properly, microservices won't help" |
| Muitas mudanças de feature, poucas mudanças de framework | Módulos de negócio, não módulos técnicos | Grzybek 2019: comparação entre módulos técnicos e verticais |
| Fronteira se degrada com o tempo | Compilador → architecture tests → code review com ADRs | Grzybek 2020: três níveis de enforcement |
| Necessidade real de escala/propriedade/isolamento de falha | Extrair serviço com contrato versionado + ADR + índice | Síntese da tese; Grzybek 2019: microserviços resolvem e geram problemas |
| Contexto com portas e adaptadores já bem estabelecido | Manter portas dentro do módulo; não adotar camada global | Brown: pacote por componente preserva separação como detalhe interno |
| Dúvida entre package by layer e feature | Package by component (Brown) ou vertical slice (Grzybek) | Fontes: ambos apontam para um único lugar para mudar a feature |

## 8. Tabela de fontes

| Fonte | URL | Autor | Ano | Licença / nota | Acesso |
|---|---|---|---|---|---|
| *Modular Monolith: A Primer* — `downloads/modular-monolith-primer-kamil-grzybek.html` | https://www.kamilgrzybek.com/blog/posts/modular-monolith-primer | Kamil Grzybek | 2019-12-02 | Blog pessoal; licença não declarada no espelho; citação curta e atribuída | 2026-12-11 |
| *Modular Monolith: Architecture Enforcement* — `downloads/modular-monolith-enforcement-kamil-grzybek.html` | https://www.kamilgrzybek.com/blog/posts/modular-monolith-architecture-enforcement | Kamil Grzybek | 2020-03-22 | Blog pessoal; inclui citação de George Fairbanks, *Just Enough Software Architecture*; licença não declarada no espelho | 2026-12-11 |
| *Modular monolith and "package by component"* — `downloads/modular-monolith-simon-brown.html` | https://simonbrown.je/modular-monolith | Simon Brown | Coleção publicada no site do autor; post original "Coding the Architecture" 2016, palestras desde ~2013; citação "if people can't build monoliths properly" datada de 2015-03-04 no espelho | Site pessoal; licença não declarada no espelho | 2026-12-11 |
| *Demystifying software architecture patterns* — `downloads/thoughtworks-demystifying-architecture-patterns.html` | https://www.thoughtworks.com/insights/blog/architecture/demystify-software-architecture-patterns | Rahul Garg | 2022-10-04 | Disclaimer: opiniões dos autores, não necessariamente da Thoughtworks | 2026-12-11 |

### Verificação rápida das afirmações

| Afirmação | Localizador no espelho |
|---|---|
| "false start" com microsserviços | `modular-monolith-primer-kamil-grzybek.html`, "Introduction" |
| Definição de monólito como um deployment unit | ib., seção "What is Modular Monolith?" → "Monolith" |
| Três atributos de modularidade; vertical slices; contrato | ib., seções "Module must be independent…", "…everything necessary…", "…defined interface" e "Summary" |
| "private by default", três níveis de enforcement, ADRs | `modular-monolith-enforcement-kamil-grzybek.html`, seções "Architecture enforcement", "Compile-time", "Architecture tests", "Code review", "Architecture Decisions Records (ADR)" |
| Código do architecture test | ib., seção "Architecture tests" |
| Comparação layer/feature/hexagonal/component | `modular-monolith-simon-brown.html`, seções "Package by layer" a "Package by component" |
| "stepping stone to a microservices architecture" | ib., penúltimo parágrafo da seção "Package by component" |

## 9. Fechamento do dossiê (síntese)

A contribuição destes cinco documentos para a tese não é um catálogo de estilos, mas um
mapa de **decisões que devem aparecer no diff**:

| Estilo | Decisão rastreável | Invariante na tese |
|---|---|---|
| DDD | que modelo vale em que contexto | token canônico + fronteira de módulo |
| Hexagonal | onde fica a seta e quais portas existem | orçamento de portas + composition root |
| Clean/Onion | para onde apontam as dependências | gate de arquitetura (setas para dentro) |
| CQRS/ES/EDA | se leitura/escrita divergem e se o log é a verdade | evidência por contexto; determinismo; contrato de evento |
| Monólito modular | onde fica a propriedade e o deploy | `MODULE.md` + contrato + teste + ADR para extrair |

Frase síntese (nossa): **DDD decide o que é estável; Hexagonal decide onde fica a seta;
Clean/Onion dão o vocabulário da seta; CQRS/ES decidem se o tempo entra no modelo;
o monólito modular decide o raio de explosão; AI-first exige que a decisão seja detectável
no diff.** Esta frase é extensão da tese, não citação de qualquer fonte acima.
