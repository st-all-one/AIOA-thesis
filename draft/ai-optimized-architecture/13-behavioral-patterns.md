# 13 — Padrões comportamentais: decisão de forma

Este arquivo registra a análise dos padrões comportamentais frente à proposta. A pergunta não é
“quais padrões são bons?”, mas **quais reduzem os três custos — descoberta, decisão, verificação —
sem introduzir hierarquia, estado oculto ou comportamento invisível no `diff`**.

O critério vem de [06-reflection-invariants.md](06-reflection-invariants.md): só beneficia o agente o
que pode ser provado sem conversa. Implementações profundas estão em
[14-behavioral-patterns-in-practice.md](14-behavioral-patterns-in-practice.md); a alternativa unificada
em [15-data-driven-dispatch.md](15-data-driven-dispatch.md).

## 1. Veredito

> Adote **Command como dado**, **Strategy como registro de funções**, **Iterator como walker único**,
> **Memento como trilha assinada** e **Mediator como registros no Core**. **Observer** e **Chain** só
> quando declarados no manifesto. Rejeite **State OO** e **Template Method**. **Visitor** já está
> resolvido como registro *visitor-like* em [12](12-root-owned-data-composite-examples.md).

## 2. Ranking

| Padrão | Veredito | Forma adequada aqui | Custo reduzido | Risco |
|---|---|---|---|---|
| **Command** | **Adotar** | Caso de uso por verbo + AST imutável | descoberta, decisão, verificação | camada invoker/receiver sem ganho |
| **Strategy** | **Adotar** | Função pura escolhida no root, registrada por chave | decisão | variação que não existe |
| **Iterator** | **Adotar como mecanismo** | Um único `walk` sobre a AST | descoberta, verificação | classe iteradora por coleção |
| **Memento** | **Adotar como trilha** | AST + resultado + política + assinatura | verificação, replay | snapshot amplo com PII |
| **Mediator** | **Adotar no Core** | Registries: Search, Import, Export, Sitemap, Retention, Widget | acoplamento entre módulos | objeto-deus central |
| **Observer** | Condicionado | Eventos nativos **declarados** no manifesto | integração entre módulos | ordem de listeners invisível |
| **Chain** | Condicionado | `edge.in` / `edge.out` ordenado e **terminal** | guardas, cache, auditoria | cadeia que engole o pedido |
| **Visitor** | Já resolvido | Registro por `kind` + `assertExhaustive` | verificação | dupla despacho e `accept()` |
| **State** | Rejeitar OO | Estado como dado + transições como comandos | — | esconde mudança de comportamento |
| **Template Method** | Rejeitar | Pipeline funcional composto no root | — | herança proibida |

### O 11º padrão ausente: Interpreter

A lista clássica inclui **Interpreter**. Não foi citada, mas é a que a AST de
[10-construction-as-ast.md](10-construction-as-ast.md) executa: `gte`, `lte`, `and` são uma mini-linguagem
com avaliador. Trate-a como **motor interno**, confinado a `api/projections.ts` — não como um padrão a
replicar por feature.

## 3. Por que Command lidera

[Command](https://refactoring.guru/design-patterns/command) transforma uma requisição em objeto
autônomo com toda a informação necessária: permite fila, adiamento, histórico e operações reversíveis.
É exatamente a forma da AST — `idade ≥ 65 ∧ renda ≤ 1800` é um **pedido descrito**, não uma chamada
mágica.

| Efeito | Manifestação no desenho |
|---|---|
| Descoberta | caso de uso nomeado por verbo, um arquivo por operação ([02](02-module-contract.md)) |
| Decisão | um caminho: registrar o comando, não criar `Invoker`/`Receiver` |
| Verificação | `seal()` produz evidência; `hydrate()` reabre o mesmo pedido |

Command + [Memento](https://refactoring.guru/design-patterns/memento) viram o par `seal`/`hydrate`. A
referência alerta que backups de estado consomem memória e esbarram em estado privado; por isso o
"backup" aqui é estreito: AST + política + assinatura, nunca o grafo completo do agregado.

## 4. Strategy sim, State não

[Strategy](https://refactoring.guru/design-patterns/strategy) e [State](https://refactoring.guru/design-patterns/state)
têm estrutura parecida — contexto delega para objeto auxiliar — mas intenções opostas:

- **Strategy:** algoritmos independentes, escolhidos pelo cliente; o contexto não muda sozinho.
- **State:** estados podem se conhecer e alterar o contexto; o objeto “parece mudar de classe”.

A segunda propriedade é incompatível com a tese. Se o comportamento muda porque um objeto interno
trocou de identidade, o agente não vê a mudança no `diff`, na trilha nem no contrato. Máquina de
estados deve ser **dado + transições como comandos**:

```yaml
state: moderacao
transitions:
  - publish: [authorize, validate, mutate, record]
```

Strategy é legítima quando há variação real — arredondamento, serialização, locale, storage — mas
implementada como **registro de funções puras escolhidas no root**, sem `setStrategy()` em runtime. A
própria referência observa que linguagens modernas permitem funções no lugar de classes de strategy e
que duas variantes estáveis não justificam interfaces extras.

## 5. Observer e Chain: condicionados

- **Observer** é aceito como **evento nativo declarado**, não como `subscribe()` dentro do objeto.
  Listener oculto é custo de descoberta e ordem de execução implícita. O manifesto deve listar eventos,
  listeners e ordem.
- **Chain** é aceito como pipeline `edges.in` / `edges.out` com passo terminal obrigatório. Cadeia que
  engole o pedido sem resposta quebra fail-loud.

## 6. Visitor: decisão já tomada

Não há trabalho a refazer. [Visitor é um trade, não um default](https://stackpractices.com/patterns/visitor-pattern/):
facilita adicionar operações a uma hierarquia estável, mas torna cada novo tipo de nó uma mudança
transversal. O experimento citado mede **3** diagnósticos para união discriminada com `assertNever`
contra **12** do Visitor clássico ao acrescentar um nó; a interface `TreeVisitor` do `javac` cresceu de
**53** para **69** métodos entre JDK 8 e 21.

ESLint e Babel mantêm a forma *visitor-like* — objeto com handlers por tipo — mas deixam a travessia
para o framework. É o nosso `projections` + `walk` + `INV-31 projection.exhaustive`, sem `accept()`.

## 7. Matriz custo × padrão

| Padrão | Descoberta | Decisão | Verificação |
|---|---|---|---|
| Command (dado) | nome canônico do caso de uso | um caminho de registro | golden + replay |
| Strategy (registro) | tabela única de variantes | root escolhe, objeto não muda | troca testável por chave |
| Iterator (walker) | representação escondida | um percurso para todas as saídas | cobertura nodal |
| Memento (trilha) | evidência em um artefato | restaurar é comando explícito | assinatura verificável |
| Mediator (registry) | ponto único de coordenação | porte registrado, não importado | manifesto + gates |
| Observer (evento) | listeners no manifesto | ordem declarada | emissão auditável |
| Chain (pipeline) | ordem em `edge:` | passo terminal obrigatório | teste de ordem |

## 8. Invariantes adicionados

| ID | Invariante | Sinal observável | Gate | Melhoria |
|---|---|---|---|---|
| `INV-35` | `dispatch.declared` | Operação executada sem entrada no manifesto | Registro de funções + AST gate | Comportamento descoberível |
| `INV-36` | `pipeline.terminal` | Pipeline sem passo terminal ou que engole o pedido | Checagem da cadeia | Fail-loud preservado |
| `INV-37` | `event.declared` | `event/1` sem `listeners`/`order`, listener fora de `events:` ou que não referencia `operation.id` declarado; evento órfão ou "passive-aggressive command" | `repo verify` + erro estruturado com `{code,message,reproduce,hint?,retryable?}` | Ordem e autoria visíveis |
| `INV-38` | `state.as_data` | Objeto de estado com backreference ao contexto | AST gate | Mudança visível no `diff` |
| `INV-39` | `no.template.inheritance` | Herança de esqueleto de algoritmo em `use-cases/` | Gate de arquitetura | Sem hierarquia oculta |
| `INV-40` | `strategy.budget` | Registro de funções acima do limite sem ADR | Contagem + `adr.linked` | Variação com evidência |

## 9. Riscos e correções

| Risco | Correção |
|---|---|
| Comando com `execute()` que muta receiver | Comando é dado; caso de uso é função pura |
| Strategy trocada em runtime por objeto | Escolha no root, a partir de config |
| Estado mutável escondido em classe | Estado como dado + transição nomeada |
| Listener órfão | `INV-37` |
| Cadeia sem terminal | `INV-36` |
| Visitor com estado acumulado | Projeções puras; estado só na trilha |

## 10. Frase-síntese

> Comando dá ao pedido um nome e uma forma; Strategy dá à variação um lugar; Iterator dá ao percurso
> um único caminho; Memento dá à evidência uma assinatura; Mediator dá ao acoplamento uma fronteira.
> Estado e herança não entram: comportamento que muda precisa aparecer no `diff`.
