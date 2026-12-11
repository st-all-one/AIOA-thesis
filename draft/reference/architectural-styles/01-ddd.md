# 01 — Domain-Driven Design (DDD)

## 1. Pergunta central

**Qual é o modelo do domínio, em que contexto ele é válido e onde esse contexto termina?**

DDD não é, na fonte primária, uma receita de pastas. É uma abordagem de desenvolvimento
de software complexo ancorada em modelo, linguagem compartilhada e fronteiras explícitas.

**Fonte (Evans, 2015, p. 1, tradução nossa):** "Domain-Driven Design is an approach to the
development of complex software in which we: 1. Focus on the core domain. 2. Explore models
in a creative collaboration of domain practitioners and software practitioners. 3. Speak a
ubiquitous language within an explicitly bounded context." (`downloads/ddd-reference-eric-evans-2015.pdf`)

**Fonte (Evans, 2015, p. vi, tradução nossa):** *bounded context* é "a description of a
boundary (typically a subsystem, or the work of a particular team) within which a particular
model is defined and applicable". Nota: o PDF define *context* como "the setting in which a
word or statement appears that determines its meaning".

## 2. Princípios (o que a fonte afirma)

### 2.1 Estratégia antes de tática

**Fonte (Evans, 2015, p. 1, tradução nossa):** "Tactics and strategy must be combined to
succeed, and DDD addresses both tactical and strategic design." A mesma página alerta que
"many projects do modeling work without getting much real benefit in the end".

### 2.2 Bounded context

**Fonte (Evans, 2015, p. 2, tradução nossa):** modelos múltiplos são inevitáveis; quando
código baseado em modelos distintos é combinado, "software becomes buggy, unreliable, and
difficult to understand". A solução prescrita: "Explicitly define the context within which a
model applies. Explicitly set boundaries in terms of team organization, usage within
specific parts of the application, and physical manifestations such as code bases and
database schemas." A mesma página recomenda *continuous integration* dentro dos limites
para manter conceitos e termos consistentes.

### 2.3 Linguagem ubíqua

**Fonte (Evans, 2015, p. 3, tradução nossa):** "Use the model as the backbone of a language.
Commit the team to exercising that language relentlessly in all communication within the
team and in the code. Within a bounded context, use the same language in diagrams, writing,
and especially speech. Recognize that a change in the language is a change to the model."
A definição na p. vi acrescenta que a linguagem é "used by all team members within a bounded
context to connect all the activities of the team with the software".

### 2.4 Blocos de construção táticos

**Fonte (Evans, 2015, índice pp. ii–iii e seções II/III):** os padrões táticos incluem
*Layered Architecture, Entities, Value Objects, Domain Events, Services, Modules, Aggregates,
Repositories, Factories*, além de *Intention-Revealing Interfaces, Side-Effect-Free
Functions, Assertions, Standalone Classes, Closure of Operations* e *Declarative Design*.

**Fonte (Evans, 2015, p. 20, tradução nossa):** "Place as much of the logic of the program as
possible into functions, operations that return results with no observable side effects.
Strictly segregate commands (methods which result in modifications to observable state) into
very simple operations that do not return domain information."

**Fonte (Evans, 2015, p. 21, tradução nossa):** "State post-conditions of operations and
invariants of classes and aggregates. If assertions cannot be coded directly in your
programming language, write automated unit tests for them."

**Fonte (Evans, 2015, p. 17, tradução nossa):** repositórios fornecem "Query access to
aggregates expressed in the ubiquitous language"; a mesma seção alerta que a complexidade
técnica de acesso a banco pode "swamp the client code", levando a um *domain layer* empobrecido.

### 2.5 Mapeamento de contexto e núcleo

**Fonte (Evans, 2015, índice pp. ii–iii):** a parte IV cobre *Context Map, Partnership,
Shared Kernel, Customer/Supplier Development, Conformist, Anticorruption Layer, Open-host
Service, Published Language, Separate Ways* e *Big Ball of Mud*. A parte V cobre *Core
Domain, Generic Subdomains, Domain Vision Statement, Highlighted Core, Cohesive Mechanisms,
Segregated Core* e *Abstract Core*.

**Fonte (Evans, 2015, p. 33, tradução nossa):** sobre *Anticorruption Layer*, "when control
or communication is not adequate to pull off a shared kernel, partner or customer/supplier
relationship, translation becomes more complex. The translation layer takes on a more
defensive tone." A razão: "A large interface with an upstream system can eventually
overwhelm the intent of the downstream model altogether".

**Fonte (Evans, 2015, p. 13, tradução nossa):** um *domain event* é "a full-fledged part of
the domain model, a representation of something that happened in the domain". O autor
recomenda "Ignore irrelevant domain activity while making explicit the events that the
domain experts want to track or be notified of".

### 2.6 Contraponto: modelo anêmico

**Fonte (Fowler, 2003, `reference/fundamentals/downloads/fowler-anemic-domain-model.html`):**
Fowler descreve como "anemic domain model" interfaces que "is essentially a bag of getters
and setters", com serviços separados contendo a lógica de negócio. Não é uma condenação de
DTOs em si: o problema é a separação entre dados e comportamento quando se esperava um
modelo de domínio. (Material da trilha de fundamentos; citado aqui apenas como contraponto.)

## 3. Layout ou fluxo concreto

**Síntese (layout recomendado pela tese, não prescrito por Evans):**

```
src/<contexto>/
  MODULE.md            # dono, token canônico, comando de verificação
  api/                 # contrato público do bounded context
  domain/              # modelo, invariantes, eventos de domínio (quando há complexidade)
  application/         # casos de uso; orquestração
  infra/               # persistência e adaptadores (detalhe, não centro)
  tests/               # colocalizados com o comportamento
```

**Fluxo de decisão (síntese):**

1. Existe um conceito com mais de um significado legítimo em áreas diferentes? → separar
   *bounded contexts* e dar um token canônico a cada um.
2. Existe uma invariante nomeável que deve valer em toda mudança? → modelo rico/agregado
   local; caso contrário, caso de uso + persistência direta.
3. Um contexto upstream tem modelo incompatível e não coopera? → *anticorruption layer*
   na fronteira, não dentro do domínio.
4. Um evento é algo que especialistas querem rastrear? → evento de domínio; se for só
   sinal técnico de sincronização, tratá-lo como integração (ver `04-…`).

## 4. Tradeoffs

| Dimensão | Fonte / síntese | Efeito |
|---|---|---|
| Fronteira explícita | **Fonte** (Evans, p. 2): definir limites por time, uso e manifestações físicas | Reduz ambiguidade de modelo; aumenta número de contratos |
| Modelo rico | **Fonte** (Evans, pp. 1, 20–21): foco no núcleo, funções sem efeito, invariantes e asserções | Expressividade e testabilidade; exige modeladores experientes |
| Repositórios | **Fonte** (Evans, p. 17): acesso em linguagem ubíqua; risco de "swamp the client code" | Úteis quando a consulta é conceito de domínio; cerimônia quando é CRUD |
| Eventos de domínio | **Fonte** (Evans, p. 13): evento é parte do modelo, não log técnico | Rastreabilidade; excesso vira ruído |
| Context mapping | **Fonte** (Evans, pp. 33–36): ACL, shared kernel, conformist etc. | Protege o modelo; custa tradução |
| Risco de modelo anêmico | **Fonte** (Fowler, 2003) | DTO + serviços com lógica fora do modelo |
| Risco de overengineering | **Síntese** | Aplicar táticas pesadas a domínio simples aumenta contexto e tempo de verificação |

**Síntese (tradeoff central para a tese):** DDD otimiza **estabilidade semântica**; ele não
otimiza, por si, **custo de contexto por decisão**. Modelar bem pode reduzir decisões
futuras, mas modelo rico espalhado por muitas pastas aumenta o custo imediato de descoberta.

## 5. Relação com a tese AI-first

**Compatível (síntese, alinhada a `draft/ai-optimized-architecture/04-comparison.md` §3):**

- *bounded context* → módulo com dono e token;
- linguagem ubíqua → nome canônico repetido em pasta, contrato, rota, tabela, evento e teste;
- contrato de contexto → `api/` do módulo;
- eventos de domínio → sinais de integração quando há valor de negócio;
- ADRs → decisões já tomadas, evitando reabertura pelo agente.

**Deliberadamente diferente (síntese):**

| DDD tradicional | AI-first desta tese |
|---|---|
| Agregado é a unidade de consistência | Transação + constraint + caso de uso; agregado só quando a invariante pede |
| Domínio livre de framework | Framework permitido no núcleo; portas apenas onde há troca real |
| Repositório por agregado | Persistência direta quando não há costura real |
| Modelo rico é o centro | Contrato e contexto são o centro |
| Testes puros do domínio são o ideal | Testes rápidos e determinísticos são o contrato operacional |

**Síntese:** o AI-first não nega as táticas de Evans; torna-as **opcionais e locais**. Um
módulo financeiro pode ter objetos de valor, invariantes e eventos ricos; um módulo de
listagem pode ser apenas caso de uso + persistência. A arquitetura global não obriga um
único nível de sofisticação. Isso é extensão da tese, não afirmação de Evans.

## 6. Quando escolher

| Cenário | Escolha (síntese) | Justificativa |
|---|---|---|
| Domínio complexo, equipe experiente, horizonte longo | DDD estratégico + tático seletivo | A fonte associa DDD a "complex software" e colaboração com especialistas |
| Muitos significados para o mesmo termo | Bounded contexts separados, ACL se necessário | Fonte: modelos distintos combinados geram software "buggy, unreliable" |
| CRUD estável, poucas regras | DDD estratégico leve; sem agregados por dogma | Fonte: muitos projetos modelam "without getting much real benefit" |
| Muitos agentes em paralelo | DDD-lite com módulos + contrato + token | Síntese: localidade e contrato reduzem decisão e descoberta |
| Necessidade de auditoria histórica/rastreabilidade ampla | Avaliar CQRS/ES em contexto específico, não global | Ver `04-cqrs-event-sourcing-event-driven.md` |

## 7. Tabela de fontes

| Fonte | URL | Autor | Ano | Licença / nota | Acesso |
|---|---|---|---|---|---|
| *Domain-Driven Design Reference: Definitions and Pattern Summaries* — `downloads/ddd-reference-eric-evans-2015.pdf` | https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf | Eric Evans | 2015 (texto datado de junho de 2014; PDF de março de 2015) | **CC BY 4.0**, declarada no corpo: "This work is licensed under the Creative Commons Attribution 4.0 International License." | 2026-12-11 |
| *Anemic Domain Model* — `reference/fundamentals/downloads/fowler-anemic-domain-model.html` | https://martinfowler.com/bliki/AnemicDomainModel.html | Martin Fowler | 2003 (data da entrada, conforme o espelho) | Licença não declarada no espelho consultado; uso aqui limitado a citação curta e atribuída | 2026-12-11 |
| Capítulo comparativo da tese (contexto, não fonte primária) | — | projeto AIOA-thesis | — | Documento interno do repositório | 2026-12-11 |

### Verificação rápida das afirmações

| Afirmação | Localizador no espelho |
|---|---|
| Definição de DDD em três pontos | `ddd-reference-eric-evans-2015.pdf`, p. 1 |
| Definição de bounded context | p. vi (definições) e p. 2 (padrão) |
| Linguagem ubíqua como backbone | p. 3 |
| Side-effect-free functions | p. 20 |
| Assertions / invariantes | p. 21 |
| Repositories e risco de "swamp the client code" | p. 17 |
| Anticorruption Layer | p. 33 |
| Domain Events | p. 13 |
