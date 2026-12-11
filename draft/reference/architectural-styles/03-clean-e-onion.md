# 03 — Clean Architecture e Onion Architecture

## 1. Pergunta central

**Como manter as regras de negócio no centro da aplicação e garantir que as dependências
de código-fonte apontem para esse centro, não para frameworks, UI ou banco?**

As duas são variantes da mesma família. **Fonte (Martin, 2012):** "The Clean Architecture"
lista explicitamente *Hexagonal Architecture (a.k.a. Ports and Adapters)*, *Onion
Architecture*, *Screaming Architecture*, *DCI* e *BCE*, e afirma: "Though these architectures
all vary somewhat in their details, they are very similar. They all have the same objective,
which is the separation of concerns."
(`downloads/clean-architecture-uncle-bob.html`)

**Fonte (Garg/Thoughtworks, 2022):** Clean, Hexagonal e Onion "are trying to advocate similar
ideas" e "all three patterns are aligned on this principle; it emphasizes that source code
dependencies should only point inward".
(`downloads/thoughtworks-demystifying-architecture-patterns.html`)

## 2. Clean Architecture — princípios (o que a fonte afirma)

### 2.1 Regra da dependência

**Fonte (Martin, 2012, tradução nossa):** "The overriding rule that makes this architecture
work is The Dependency Rule. This rule says that source code dependencies can only point
inwards. Nothing in an inner circle can know anything at all about something in an outer
circle. In particular, the name of something declared in an outer circle must not be mentioned
by the code in the an inner circle. That includes, functions, classes. variables, or any other
named software entity." A mesma seção acrescenta: "The outer circles are mechanisms. The
inner circles are policies."

### 2.2 Os quatro círculos

**Fonte (Martin, 2012, tradução nossa):**

| Círculo | Definição textual |
|---|---|
| Entities | "encapsulate Enterprise wide business rules. An entity can be an object with methods, or it can be a set of data structures and functions." |
| Use Cases | "contains application specific business rules. It encapsulates and implements all of the use cases of the system. These use cases orchestrate the flow of data to and from the entities" |
| Interface Adapters | "a set of adapters that convert data from the format most convenient for the use cases and entities, to the format most convenient for some external agency such as the Database or the Web" — inclui "Presenters, Views, and Controllers" |
| Frameworks and Drivers | "generally composed of frameworks and tools such as the Database, the Web Framework, etc. Generally you don't write much code in this layer other than glue code" |

**Fonte (Martin, 2012, tradução nossa):** "The Web is a detail. The database is a detail. We
keep these things on the outside where they can do little harm." E: "No, the circles are
schematic. You may find that you need more than just these four. There's no rule that says you
must always have just these four."

### 2.3 Cruzando fronteiras

**Fonte (Martin, 2012, tradução nossa):** "if the use case needs to call the presenter [...]
this call must not be direct because that would violate The Dependency Rule: No name in an
outer circle can be mentioned by an inner circle. So we have the use case call an interface
(Shown here as Use Case Output Port) in the inner circle, and have the presenter in the outer
circle implement it." O autor chama isso de "dependency inversion" e nota que as dependências
de código-fonte "oppose the flow of control".

**Fonte (Martin, 2012, tradução nossa):** "Typically the data that crosses the boundaries is
simple data structures. [...] We don't want to cheat and pass Entities or Database rows." E:
"when we pass data across a boundary, it is always in the form that is most convenient for the
inner circle."

### 2.4 Propriedades visadas

**Fonte (Martin, 2012, tradução nossa):** sistemas produzidos por essas arquiteturas são
"Independent of Frameworks", "Testable", "Independent of UI", "Independent of Database" e
"Independent of any external agency". Conclusão: "you will create a system that is
intrinsically testable" e partes obsoletas como banco ou framework web podem ser substituídas
"with a minimum of fuss".

## 3. Onion Architecture — princípios (o que a fonte afirma)

### 3.1 Motivação e escopo

**Fonte (Palermo, 2008, parte 1, tradução nossa):** "This architecture is not appropriate for
small websites. It is appropriate for long-lived business applications as well as
applications with complex behavior. It emphasizes the use of interfaces for behavior
contracts, and it forces the externalization of infrastructure." O autor reclama que a
"biggest offender" é "the coupling of UI and business logic to data access" e que "Transitive
dependencies are still dependencies".

### 3.2 Regra de acoplamento

**Fonte (Palermo, 2008, parte 1, tradução nossa):** "The fundamental rule is that all code
can depend on layers more central, but code cannot depend on layers further out from the core.
In other words, all coupling is toward the center." E: "In the very center we see the Domain
Model, which represents the state and behavior combination that models truth for the
organization." A primeira camada ao redor contém "interfaces that provide object saving and
retrieving behavior, called repository interfaces"; a implementação fica na borda.

**Fonte (Palermo, 2008, parte 1, tradução nossa):** "There are no database applications. There
are applications that might use a database as a storage service but only though some external
infrastructure code that implements an interface which makes sense to the application core."

### 3.3 Quatro tenets

**Fonte (Palermo, 2008, parte 3, literal):**

> Key tenets of Onion Architecture:
> The application is built around an independent object model
> Inner layers define interfaces. Outer layers implement interfaces
> Direction of coupling is toward the center
> All application core code can be compiled and run separate from infrastructure

O mesmo texto observa: "any outer layer can directly call any inner layer", enquanto na
arquitetura em camadas tradicional "a layer can only call the layer directly beneath it".
Sobre IoC: "Although I don't call out an IoC container as a key tenet, when using a mainstream
language like Java or C#, an IoC container makes the code fit together very easily."

### 3.4 Exemplo concreto do autor

**Fonte (Palermo, 2008, parte 2, tradução nossa):** `SpeakerController` pertence à UI e é
acoplado ao ASP.NET MVC; "The controller only depends on interfaces, which are defined in the
application core. Remember that all dependencies are toward the center." As classes
`ConferenceRepository` e `UserSession` ficam "in layers outside of the application core" e
implementam interfaces definidas mais para dentro. "At runtime, our Inversion of Control
container will look at its registry and construct the proper classes to satisfy the
constructor dependencies."

### 3.5 Diferença declarada em relação ao modelo em camadas

**Fonte (Palermo, 2008, parte 3, tradução nossa):** "The big difference is that any outer
layer can directly call any inner layer. With traditionally layered architecture, a layer can
only call the layer directly beneath it. This is one of the key points that makes Onion
Architecture different from traditional layered architecture." E: "the application core
doesn't have to change as: the UI changes, data access changes, web service and messaging
infrastructure changes, I/O techniques change."

### 3.6 Contraste das três famílias

**Fonte (Garg/Thoughtworks, 2022, tradução nossa):** Onion "took important steps beyond
hexagonal architecture as it expanded on the idea of defining a Core Business Layer within an
application and the various layers surrounding it". Clean "has a slightly different
terminology. Here, the domain model is referred to as an 'entity'. Entity contains
business-specific rules and logic, while the application operation specific logic sits in the
use case." O artigo resume: "they all encourage us to think about business logic in the same
way" e lista quatro liberdades do núcleo: persistência, exposição, framework e dependências
externas.

## 4. Layout ou fluxo concreto

**Síntese (layout unificado do ponto de vista Clean/Onion; não é um desenho literal dos autores):**

```
src/<modulo>/
  domain/            # entities / object model: regras empresariais (centro)
  application/       # use cases: regras específicas da aplicação; portas de saída aqui
  interfaceadapters/ # controllers, presenters, DTOs, repositórios concretos
  framework/         # web framework, ORM, config, drivers (borda)
```

**Setas (síntese):** `framework → interfaceadapters → application → domain`. Fluxo de
controle pode ir de fora para dentro e voltar para fora via porta de saída implementada na
camada externa; a dependência de código-fonte permanece para dentro.

**Fluxo de uma requisição (síntese; compatível com Martin §"Crossing boundaries" e Palermo parte 2):**

```
HTTP controller (adapter)
  → DTO simples
  → use case (define interface de saída)
  → entity / domain model
  → presenter implementa a porta de saída
  → resposta
```

**Fonte (Martin, 2012, tradução nossa):** o fluxo de controle "begins in the controller, moves
through the use case, and then winds up executing in the presenter", enquanto "Each one of
[the source code dependencies] points inwards towards the use cases."

## 5. Tradeoffs

| Dimensão | Fonte / síntese | Efeito |
|---|---|---|
| Testabilidade | **Fonte** (Martin: "intrinsically testable"; Palermo parte 3: core "compiled and run separate from infrastructure") | Teste do core sem UI/banco |
| Troca de UI, DB, framework | **Fonte** (Martin: "Independent of UI/Database/Frameworks"; Palermo parte 3) | Baixo acoplamento a detalhes |
| Indireção por portas | **Fonte** (Martin: *Use Case Output Port*; Palermo parte 1: repository interfaces) | Exige DIP, IoC e fakes |
| Número de camadas | **Fonte** (Martin: "circles are schematic", pode haver mais que quatro) | Não há receita fixa de pastas |
| Escopo de aplicação | **Fonte** (Palermo parte 1: "not appropriate for small websites") | Cerimônia pode não compensar |
| Acoplamento transitivo | **Fonte** (Palermo parte 1: "Transitive dependencies are still dependencies") | Exige checagem das setas, não apenas da camada imediata |
| Localidade | **Síntese** | Camadas globais separam uma feature em várias árvores, aumentando o contexto necessário para editá-la |
| DTOs entre camadas | **Fonte** (Martin: "simple data structures"; não passar entidades ou linhas de DB) | Evita vazamento; adiciona mapeamento |

**Síntese (distinção útil):** Clean enfatiza *política versus mecanismo* e o vocabulário de
*entities/use cases/adapters*; Onion enfatiza *modelo de objeto independente* e os quatro
tenets. Na prática, convergem para a mesma regra: **núcleo sem nomes de infraestrutura**.

## 6. Relação com a tese AI-first

**Compatível (síntese; ver `draft/ai-optimized-architecture/04-comparison.md` §5):**

- *dependency rule* dá um vocabulário para as setas verificáveis por gate de arquitetura;
- portas de saída possibilitam testes determinísticos, requisito dos princípios 6.7 e 6.8;
- separação entre regras empresariais e específicas da aplicação ajuda a nomear o que muda.

**Deliberadamente diferente (síntese):**

| Clean/Onion tradicional | AI-first desta tese |
|---|---|
| Camadas globais concêntricas | Fronteira por **módulo**, não por camada global |
| Pureza do domínio como ideal | Contrato público e localidade antes de pureza absoluta |
| Entidade no centro, DTO em toda travessia | Tipos explícitos; DTO/porta só onde há travessia real |
| Quatro círculos como layout | Círculos como vocabulário; `api/`, `core/`, `adapters/` dentro do módulo |
| IoC container para ligar implementações | Composition root explícito e injetado (princípio 6.11) |

**Síntese:** o problema das camadas globais para um agente é a **perda de localidade**: uma
feature vira fatias em vários diretórios. Clean/Onion continuam úteis para dizer *para onde
apontam as setas*, mas não como layout de repositório quando o objetivo é minimizar contexto.
A tese mantém a regra da dependência como gate, não como árvore de diretórios.

## 7. Quando escolher

| Cenário | Escolha (síntese) | Justificativa |
|---|---|---|
| Aplicação de negócio de longa vida, comportamento complexo | Clean ou Onion completos | Fonte: Palermo descreve exatamente esse escopo |
| Regras devem sobreviver a troca de UI, ORM, framework | Clean/Onion + portas | Fontes: independência de UI/database/framework |
| Equipe pequena, CRUD estável, site simples | Evitar cerimônia | Fonte: "not appropriate for small websites" (Palermo) |
| Muitos agentes/humanos em paralelo | Camadas dentro do módulo + contrato público; gate de setas | Síntese: localidade e verificabilidade |
| Já se usa Hexagonal | Não trocar por Clean/Onion só por nomenclatura | Fonte: Martin e Garg afirmam convergência de objetivos |
| Necessidade de rastrear decisões | ADRs curtos como mecanismo de enforcement | **Fonte** (Grzybek, 2020, ver `05-…`): ADRs tornam decisões públicas e aceleram code review |

## 8. Tabela de fontes

| Fonte | URL | Autor | Ano | Licença / nota | Acesso |
|---|---|---|---|---|---|
| *The Clean Architecture* — `downloads/clean-architecture-uncle-bob.html` | https://blog.cleancoder.com/uncle-bob/2012/08/13/the-clean-architecture.html | Robert C. Martin (Uncle Bob) | 2012-08-13 (data no corpo: "13 August 2012") | Blog pessoal; licença não declarada no espelho consultado; citação curta e atribuída | 2026-12-11 |
| *The Onion Architecture: part 1* — `downloads/onion-architecture-palermo-part1.html` | https://jeffreypalermo.com/2008/07/the-onion-architecture-part-1/ | Jeffrey Palermo | 2008-07-29 (metadado `article:published_time`) | Blog pessoal; licença não declarada no espelho; citação curta e atribuída | 2026-12-11 |
| *The Onion Architecture: part 2* — `downloads/onion-architecture-palermo-part2.html` | https://jeffreypalermo.com/2008/07/the-onion-architecture-part-2/ | Jeffrey Palermo | 2008-07-30 | Blog pessoal; licença não declarada no espelho | 2026-12-11 |
| *The Onion Architecture: part 3* — `downloads/onion-architecture-palermo-part3.html` | https://jeffreypalermo.com/2008/08/the-onion-architecture-part-3/ | Jeffrey Palermo | 2008-08-04 | Blog pessoal; licença não declarada no espelho | 2026-12-11 |
| *Demystifying software architecture patterns* — `downloads/thoughtworks-demystifying-architecture-patterns.html` | https://www.thoughtworks.com/insights/blog/architecture/demystify-software-architecture-patterns | Rahul Garg | 2022-10-04 | Disclaimer no corpo: opiniões dos autores, não necessariamente da Thoughtworks | 2026-12-11 |

### Verificação rápida das afirmações

| Afirmação | Localizador no espelho |
|---|---|
| Regra da dependência; círculos como mecanismo/política | `clean-architecture-uncle-bob.html`, seção "The Dependency Rule" |
| Quatro círculos e "Web/database are details" | ib., seções "Entities" a "Only Four Circles?" |
| Use Case Output Port e DTOs | ib., seções "Crossing boundaries" e "What data crosses the boundaries" |
| Propriedades visadas e conclusão | ib., parágrafo "Each of these architectures produce systems that are" e "Conclusion" |
| Escopo: não para sites pequenos | `onion-architecture-palermo-part1.html`, primeiro parágrafo do artigo |
| Acoplamento para o centro; banco é externo | ib., parágrafos centrais |
| Quatro tenets (literal) | `onion-architecture-palermo-part3.html`, lista "Key tenets of Onion Architecture" |
| Exemplo `SpeakerController` | `onion-architecture-palermo-part2.html`, parágrafos iniciais |
| Convergência das três famílias | `thoughtworks-demystifying-architecture-patterns.html`, seções introdutórias e "Dependency rule" |
