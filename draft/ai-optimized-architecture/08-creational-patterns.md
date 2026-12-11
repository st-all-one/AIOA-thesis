# 08 — Padrões criacionais na arquitetura AI-first

Resumo de referência: [Refactoring Guru — Padrões de projeto criacionais](https://refactoring.guru/pt-br/design-patterns/creational-patterns).

Os cinco padrões clássicos resolvem problemas reais de criação. Mas esta proposta não pergunta
qual é o padrão mais elegante: pergunta **qual reduz descoberta, decisão e verificação sem
introduzir magia, estado global ou hierarquia extra**.

## 1. Critério de avaliação

| Pergunta | O que mede |
|---|---|
| Quem cria o quê aparece no diff? | Explicitidade; sem construção escondida |
| Relógio, id e random são injetados? | Determinismo e teste |
| Dá para isolar um teste sem afetar outros agentes? | Paralelismo |
| Quantos tipos o agente precisa abrir para entender a variação? | Custo de descoberta |
| A criação tem um ponto de validação nomeado? | Verificação barata |

## 2. Avaliação individual

| Padrão | Vantagem | Desvantagem | Encaje nesta arquitetura | Veredito |
|---|---|---|---|---|
| Factory Method | Varia o tipo criado sem o cliente conhecer a classe concreta | Exige superclasse/subclasses; override escondido; mais tipos para descobrir | Aceito como **função injetada**, não como hierarquia | Adaptado |
| Abstract Factory | Mantém famílias relacionadas consistentes; troca tudo de uma vez | Interface explosion; cada produto novo altera todas as factories | Só como **perfil de dados** no composition root | Exceção estreita |
| Builder | Construção ordenada, nomeada, com pontos de validação e representações diferentes | Boilerplate; estado intermediário mutável; excessivo para objetos simples | **Melhor encaixe**, desde que `build()` valide e seja determinístico | **Preferido** |
| Prototype | Reusa objetos configurados sem depender da classe | Cópia rasa/profunda, estado compartilhado, origem desconhecida | Não como `clone()`; sim como **template de dados gerado** | Adaptado |
| Singleton | Garante uma instância com ponto de acesso conveniente | Estado global, dependência oculta, ordem de inicialização, testes e paralelismo quebrados | Rejeitado como global; aceito como **instância possuída pelo root** | Rejeitado na forma clássica |

### 2.1 Factory Method

**Vantagem real:** a variação fica localizada. O cliente conhece apenas o criador, não o produto
concreto. Em termos de agente, é uma decisão a menos espalhada pelo código.

**Desvantagem real:** a forma canônica depende de superclasse e subclasses. Cada nova variante cria
um tipo novo e um ponto de override que o agente precisa descobrir. É uma hierarquia criada só para
resolver uma decisão que poderia ser um parâmetro.

**Leitura AI-first:** mantenha a intenção, descarte a maquinaria. Use uma **factory function
injetada** — `(config) -> Porta` — decidida no composition root. Se um framework exigir hooks de
criação (`provider`, `factory` de framework), confine-os a `entrypoints/`; nunca em `use-cases/`.

### 2.2 Abstract Factory

**Vantagem real:** invariant de família. Relógio, ids, storage, fila e telemetria vêm do mesmo
perfil, então não aparece uma combinação inválida como “relógio real + storage em memória”.

**Desvantagem real:** é o padrão mais caro em contexto. Cada novo produto exige mudar a interface da
factory e todas as implementações. Se os produtos não são realmente uma família estável, a
abstração vira especulação.

**Leitura AI-first:** represente a família como **dado de perfil** escolhido no composition root —
uma seção de config com `perfil: teste|producao`, por exemplo — e não como uma árvore de classes.
Só use uma interface de factory se houver família real e estável, com contrato testado e ADR
ligado (`ports.budget` + `adr.linked`).

### 2.3 Builder

**Vantagem real:** é o único padrão cuja forma é quase idêntica ao loop do agente. Passos nomeados,
ordem explícita, e um `build()` que funciona como ponto de verificação. Permite diferentes
representações com o mesmo código de construção e, se os passos acumularem uma especificação
imutável, não expõe estado inválido.

**Desvantagem real:** boilerplate e estado intermediário. Se a validação ficar só no fim, o builder
aceita combinações impossíveis até a última linha. Para objetos simples, é cerimônia.

**Leitura AI-first:** é o **melhor encaixe**. O `build()` é o gate: valida schema, aplica
determinismo (clock/id/random injetados) e devolve erro estruturado quando falha. Os passos são
nomeáveis, então entram no pacote de contexto do `ctx`. Gere o builder com `repo gen` para não
criar uma segunda convenção.

### 2.4 Prototype

**Vantagem real:** reuso barato de uma instância já configurada, sem repetir lógica de construção.

**Desvantagem real:** semântica de cópia ambígua. Estado mutável compartilhado aparece sem aviso, a
identidade do objeto fica confusa e o agente precisa responder “de onde veio este protótipo?” —
custo de descoberta.

**Leitura AI-first:** não use `clone()` de objeto mutável. Use **template de dados imutável**,
gerado pelo gerador canônico, copiado explicitamente com id e relógio injetados. Você mantém o reuso
sem acoplamento de classe nem estado oculto. É o mesmo benefício com proveniência clara.

### 2.5 Singleton

**Vantagem real:** garante uma única instância e oferece acesso conveniente para registros,
telemetria ou configuração.

**Desvantagem real:** é o padrão mais hostil a esta arquitetura. Estado global mutável, dependência
oculta, ordem de inicialização implícita, testes que interferem entre si e paralelismo de agentes
quebrado. É exatamente a “magia” que a proposta proíbe.

**Leitura AI-first:** rejeite o acesso global, mas mantenha a unicidade com outra ownership. Crie
**uma instância no composition root e injete-a** onde for necessária. Nenhum `Instance()`,
`getInstance()` ou registro global dentro de caso de uso. Unicidade sem globalidade.

## 3. Nova alternativa: Root-owned Builder

A composição que melhor serve a arquitetura não é um dos cinco padrões puros. É uma combinação:

> **Root-owned Builder** = Builder determinístico + factory function injetada + instância única
> possuída pelo composition root. Nunca acesso global, nunca `new` no caso de uso.

Forma agnóstica:

```text
# composition root — único lugar que conhece implementações concretas
clock = RealClock()
ids   = Ids.next
store = ObjectStore(config)

# builder com dependências injetadas
spec = InvoiceBuilder(clock, ids)
         .with_items(items)
         .with_currency(currency)
         .build()          # valida schema; erro estruturado se inválido

# caso de uso recebe colaboradores prontos
use_case = IssueInvoice(store, events, audit)
use_case.execute(spec)
```

Propriedades que importam:

1. Passos nomeados e em ordem — descoberta barata.
2. `build()` valida — verificação antes do I/O.
3. Instância possuída pelo root — sem global, sem init implícita.
4. Gerador canônico — um único caminho de construção.
5. Clock/id/random injetados — determinismo e golden estável.

Isso não substitui injeção de dependências. É a forma de construir **os objetos que o DI vai
injetar**, mantendo o composition root como único ponto de decisão concreta.

## 4. Composição recomendada

```mermaid
flowchart LR
  D["Template de dados imutável"] --> B["Builder com dependências injetadas"]
  B --> V["build(): valida schema"]
  V --> R["Instância possuída pelo composition root"]
  R --> U["Caso de uso recebe por injeção"]
```

| Situação | Escolha |
|---|---|
| Objeto simples, sem regras | Construtor direto/record; sem padrão |
| Objeto complexo com invariantes | **Root-owned Builder** |
| Variação de tipo | Factory function injetada (`config -> Porta`) |
| Família real e estável de adaptadores | Perfil de dados no root; Abstract Factory só se comprovado |
| Template reutilizável | Dado imutável gerado, não `clone()` |
| Serviço cross-cutting único | Instância do root, nunca global |

## 5. Exceções legítimas

| Exceção | Como conter |
|---|---|
| Framework exige Factory Method (providers, hooks) | Ficar em `entrypoints/`; nunca vazar para `use-cases/` |
| Biblioteca expõe Singleton | Adaptar no composition root; não deixar o acesso global vazar |
| Abstract Factory com família estável | Um contrato pequeno, teste de contrato e ADR ligado |
| Prototype de objeto mutável | Não adotar; trocar por template de dados gerado |

## 6. Invariantes adicionados

Estes três entram no catálogo da [reflexão](06-reflection-invariants.md):

| ID | Invariante | Sinal | Gate | Melhoria |
|---|---|---|---|---|
| INV-22 | `root.owned` | Acesso global/estático a instância mutável | AST gate no root | Testes e agentes isolados |
| INV-23 | `build.validates` | Builder sem validação no `build()` | Contract test + schema | Erro antes do I/O |
| INV-24 | `factory.as.port` | Herança de criador em `use-cases/` | Gate de arquitetura | Variação sem hierarquia oculta |

## 7. Frase-síntese

> Entre os cinco, o **Builder** é o que melhor conversa com a arquitetura. O Factory Method sobrevive
> como função injetada, o Abstract Factory como perfil de dados, o Prototype como template gerado e
> o Singleton como instância possuída pelo root — nunca como global. A composição canônica é o
> **Root-owned Builder**: criação explícita, validada, determinística e sem magia.

A evolução desta composição — quando o builder produz uma AST em vez de um DTO, com projeções e
trilha reidratável — está em [10-construction-as-ast.md](10-construction-as-ast.md).

