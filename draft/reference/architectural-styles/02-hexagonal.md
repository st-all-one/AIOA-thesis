# 02 — Arquitetura Hexagonal (Portas e Adaptadores)

## 1. Pergunta central

**Como a aplicação conversa com usuários, bancos, testes e outros sistemas sem conhecer a
natureza tecnológica de nenhum deles?**

**Fonte (Cockburn, 2005, "Intent", tradução nossa):** "Allow an application to equally be
driven by users, programs, automated test or batch scripts, and to be developed and tested
in isolation from its eventual run-time devices and databases."
(`downloads/hexagonal-architecture-alistair-cockburn-2005.html`)

**Fonte (Cockburn, 2023, slide 3, tradução nossa):** "Create your application to work
without either a UI or a database so you can run automated regression-tests against it, work
when the database becomes unavailable, upgrade to new technology, and link applications
together." (`downloads/hexagonal-architecture-2023-cockburn.pdf`)

## 2. Princípios (o que a fonte afirma)

### 2.1 A assimetria explorada é dentro/fora, não esquerda/direita

**Fonte (Cockburn, 2005, "Nature of the Solution", tradução nossa):** "Both the user-side
and the server-side problems actually are caused by the same error in design and programming
— the entanglement between the business logic and the interaction with external entities.
The asymmetry to exploit is not that between left and right sides of the application but
between inside and outside of the application. The rule to obey is that code pertaining to
the inside part should not leak into the outside part." A mesma seção chama isso de
"ports and adapters" e diz que o formato hexagonal evita a "one-dimensional layer drawing"
quando há mais de duas portas.

### 2.2 Porta é protocolo; adaptador converte protocolo em tecnologia

**Fonte (Cockburn, 2005, tradução nossa):** "The word 'port' is supposed to evoke thoughts
of ports in an operating system, where any device that adheres to the protocols of a port can
be plugged into it [...]. The protocol for a port is given by the purpose of the conversation
between the two devices. The protocol takes the form of an application program interface
(API)." E: "For each external device there is an adapter that converts the API definition to
the signals needed by that device and vice versa."

**Fonte (Cockburn, 2005, tradução nossa):** sobre a porta de banco, "if the database is moved
from a SQL database to a flat file or any other kind of database, the conversation across the
API should not change", e cita explicitamente "an adapter to a 'mock' database, one that sits
in memory and doesn't depend on the presence of the real database at all".

### 2.3 A aplicação possui a interface

**Fonte (Cockburn, 2023, slide 16):** "Driving ports: The app owns the interface" e "Driven
ports: The app owns the interface".

**Fonte (Cockburn, 2023, slide 17, tradução nossa):** "Make sure the required interface's
definition belongs to the calculator, not to the repository!" O slide 15 distingue
*provided interface* (API pública, útil para quem aciona a aplicação) de *required interface*
(contrato que a aplicação exige de seus dependências).

### 2.4 Dirigida e dependente (*driving* e *driven*)

**Fonte (Cockburn, 2023, slides 8–11):** portas *driving* ("For configuring", "For using",
"For admin'ing") são entradas na aplicação — GUI, testes, CLI, outros apps. Portas *driven*
("For notifying", "For getting data", "For controlling something") são saídas — bancos,
repositórios, dispositivos, receivers. O mesmo adaptador pode ser trocado entre teste e
produção: slides 9 e 10 mostram "Test harness"/"Mocked receivers"/"Test database" contra
"GUI"/"actual receivers"/"Production database".

### 2.5 Configurador (composition root)

**Fonte (Cockburn, 2023, slides 14 e 18–19):** o código de ligação é explicitamente rotulado
"the 'configurator' (aka Composition Root)". O slide 14 declara "(Note: no interface
declarations)" para o exemplo Ruby; os slides 25–26 mostram duas estratégias: *setter method*
(Dependency Injection) e *repository broker* (Dependency Lookup).

### 2.6 Sequência de desenvolvimento

**Fonte (Cockburn, 2023, slide 12):** "Development Sequence: tests + mocks first". Slide 13
usa um calculador de impostos com *Mock tax rate repository* e *Production tax rate
repository*; os slides 14/17/18 trazem o código.

**Fonte (Cockburn, 2023, slide 17, código Java literal):**

```java
interface ForGettingTaxRates {
double taxRate(double amount); }

class TaxCalculator {
private ForGettingTaxRates taxRateRepository;
public TaxCalculator(ForGettingTaxRates taxRateRepository) {
this.taxRateRepository = taxRateRepository;
}
public double taxOn(double amount) {
return amount * taxRateRepository. taxRate( amount );
}
}
```

A seguir, no mesmo slide: "Make sure the required interface's definition belongs to the
calculator, not to the repository!" (`downloads/hexagonal-architecture-2023-cockburn.pdf`).

### 2.7 Benefícios e custos declarados pelo autor

**Fonte (Cockburn, 2023, slides 4–5 e 27–28, tradução nossa):**

| Benefícios (slide 4/27) | Custos (slide 5/28) |
|---|---|
| decidir os atores dirigentes na inicialização, ao longo de anos ou em tempo real | adicionar uma variável de instância por ator dirigido |
| trocar conexões de produção por harnesses de teste e voltar sem mudar código-fonte | adicionar parâmetro de construtor, setter ou chamada ao configurador |
| evitar mudar o código-fonte e recompilar a cada mudança desses atores | projetar e adicionar um configurador |
| impedir vazamento de lógica de negócio para UI/dados e vice-versa | em linguagens tipadas: declarar as *required interfaces* e criar pastas para elas |

**Fonte (Cockburn, 2005, "Motivation", tradução nossa):** a tentativa fracassada descrita é
criar "a new layer in the architecture, with the promise that this time, really and truly, no
business logic will be put into the new layer"; sem mecanismo para detectar a violação, anos
depois a camada está "cluttered with business logic".

## 3. Layout ou fluxo concreto

**Fonte (Cockburn, 2023, slides 21–24):** no exemplo *Blue Zone*, o autor mostra "The folders:
Port declarations and Adapters", com "Port declaration folders in the app" e "Adapter
folders outside the app" (o repositório de exemplo creditado é
https://github.com/jmgarridopaz/bluezone).

**Síntese (layout na tese, inspirado no espelho, não literal dele):**

```
src/<modulo>/
  api/                       # portas dirigentes (o que o módulo oferece)
  ports/                     # interfaces required, definidas pelo módulo
  core/                      # aplicação + regras; sem nomes de tecnologia
  adapters/
    http/                    # traduz HTTP → chamada à porta dirigente
    sql/                     # implementa a porta de leitura/escrita
    events/                  # implementa notificação
  config/                    # composition root único
tests/                       # troca os adaptadores por fakes
```

**Fluxo (síntese; espelha slides 9–10 do autor):**

```
CLI / HTTP / teste ──(porta dirigente, definida pelo core)──▶ core
core ──(porta dependente, definida pelo core)──▶ adaptador SQL / fila / mail / fake
configurador liga as duas pontas; nada dentro do core importa o adaptador
```

**Fonte (Cockburn, 2023, slide 18, código literal do configurador):**

```java
class Main {
public static void main(String[] args) {
ForGettingTaxRates taxRateRepository = new FixedTaxRateRepository();
TaxCalculator myCalculator = new TaxCalculator( taxRateRepository );
System.out.println( myCalculator.taxOn( 100 ) );
}
}
```

## 4. Tradeoffs

| Dimensão | Fonte / síntese | Efeito |
|---|---|---|
| Testabilidade sem banco | **Fonte** (2005, "Motivation"; 2023 slides 3, 9, 12) | Testes rápidos e determinísticos; exige fakes para cada dependência |
| Troca de tecnologia | **Fonte** (2023 slide 3: "upgrade to new technology") | Isolamento de framework e storage |
| Vazamento de lógica | **Fonte** (2023 slides 4/27) | A arquitetura *permite* impedir; não garante sozinha — depende de checagem |
| Custo explícito | **Fonte** (2023 slides 5/28): variáveis, parâmetros, configurador, interfaces, pastas | Cada porta adiciona indireção e decisões |
| Tipagem | **Fonte** (2023 slides 15–17): em linguagens tipadas, declarar *required interfaces* | Solução para o problema em tempo de compilação; em Ruby, o autor nota que não há declaração de interface |
| Reversibilidade | **Fonte** (2023 slides 9–10): trocar produção por teste sem recompilar | Forte para quem troca atores; neutro para quem nunca troca |
| Risco de explosão de portas | **Síntese** | Muitas interfaces = mais contexto para o agente e mais fakes para manter |

**Síntese (decisão econômica):** porta é uma **aposta de mudança**. Se ninguém vai trocar,
isolar ou fakear aquilo, a porta adiciona indireção sem reduzir risco. O custo listado pelo
próprio autor (slide 5) é o argumento primário para um *orçamento de portas*.

## 5. Relação com a tese AI-first

**Compatível (síntese; ver `draft/ai-optimized-architecture/04-comparison.md` §4):**

- portas nomeadas tornam visíveis as costuras do sistema;
- fakes permitem testes determinísticos sem infraestrutura — requisito do princípio 6.12
  ("Ordem e previsibilidade");
- o *configurador* de Cockburn corresponde ao "composition root único" do princípio 6.11
  ("Sem magia").

**Tensão resolvida na tese:** cada interface é uma decisão a mais para o agente — quem
implementa, onde está o fake, qual contrato testar, essa porta é estável? A tese adota a
ideia com **orçamento de portas** (síntese; quadro completo no §4 do capítulo comparativo):

| Dependência | Porta? (síntese da tese) | Motivo |
|---|---|---|
| Relógio, id, random | Sim | Não determinismo, teste |
| Storage, mail, HTTP externo | Sim | I/O, falha, troca de provedor |
| SSO, pagamento, assinatura | Sim | Política externa e segurança |
| Fila/cache | Às vezes | Só se comportamento variar ou fake for necessário |
| ORM do próprio módulo | Não, por padrão | É o modelo interno; porta só com múltiplos stores |
| View/UI | Não | Detalhe de entrega |
| Config | Não | Injete o valor, não o serviço |
| Telemetria/audit | Sim, interface pequena | Saída e teste determinístico |
| Permissão | Não, salvo política variável | Geralmente concern de plataforma |

**Importante (delimitação):** a tabela acima é **nossa política**, não uma recomendação de
Cockburn. Ele declara custos, não um limite numérico de portas.

## 6. Quando escolher

| Cenário | Escolha (síntese) | Justificativa na fonte |
|---|---|---|
| Testes exigem substituir banco/serviço | Hexagonal pleno | "developed and tested in isolation from its eventual run-time devices and databases" (2005) |
| Tecnologia de UI, storage ou mensageria deve ser trocada ao longo de anos | Hexagonal pleno + configurador explícito | Benefício 1 e 3 de 2023 |
| Vários acionadores para a mesma lógica (humano, batch, app, teste) | Hexagonal pleno | "equally be driven by users, programs, automated test or batch scripts" (2005) |
| CRUD estável, uma única UI, nenhum fake necessário | Hexagonal-lite ou sem portas | Custos de 2023 não se pagam |
| Muitos agentes em paralelo | Portas só em costuras reais + contrato público | Síntese: orçamento de portas reduz decisões |
| Sistema distribuído | Portas + contratos versionados; aceitar custo maior de contexto | Síntese; ver `04-…` |

## 7. Tabela de fontes

| Fonte | URL | Autor | Ano | Licença / nota | Acesso |
|---|---|---|---|---|---|
| *Hexagonal Architecture (Ports & Adapters) — The 2023 version J* — `downloads/hexagonal-architecture-2023-cockburn.pdf` | https://alistaircockburn.com/Hexagonal%20Budapest%2023-05-18.pdf | Alistair Cockburn | 2023 (slide 1: "©Alistair Cockburn 2023"; nome de arquivo 2023-05-18) | Direitos reservados pelo autor, declarados nos slides ("©Alistair Cockburn 2023"); citação curta e atribuída | 2026-12-11 |
| *The Original Hexagonal Architecture paper* — `downloads/hexagonal-architecture-alistair-cockburn-2005.html` | https://alistair.cockburn.us/hexagonal-architecture/ (espelho: https://alistaircockburn.com/Articles/Hexagonal-Architecture) | Alistair Cockburn | 2005 (relatório "2005.02", datado de 2005-09-04); o espelho HTML traz "Copyright ©Alistair Cockburn 2022 All Rights Reserved" | Direitos reservados, conforme rodapé; citação curta e atribuída | 2026-12-11 |
| *Demystifying software architecture patterns* (contraste Clean/Onion/Hexagonal) — `downloads/thoughtworks-demystifying-architecture-patterns.html` | https://www.thoughtworks.com/insights/blog/architecture/demystify-software-architecture-patterns | Rahul Garg (Thoughtworks) | 2022-10-04 | Artigo com disclaimer: opiniões dos autores, não da Thoughtworks | 2026-12-11 |

### Verificação rápida das afirmações

| Afirmação | Localizador no espelho |
|---|---|
| Intent (dirigido por usuários, programas, testes) | `hexagonal-architecture-alistair-cockburn-2005.html`, "Intent" |
| Assimetria dentro/fora; porta como API | ib., "Nature of the Solution" |
| Motivação: camada que promete não conter lógica e falha | ib., "Motivation" |
| Copyright 2022 no rodapé | ib., última linha |
| Objetivo: funcionar sem UI nem banco | `hexagonal-architecture-2023-cockburn.pdf`, slide 3 |
| Benefícios / custos | slides 4–5 e 27–28 |
| A aplicação possui a interface | slides 16–17 |
| Configurador / composition root | slides 14, 18–19, 24–26 |
| Código Java do calculador | slides 17–18 |
