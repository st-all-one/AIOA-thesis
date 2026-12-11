# 09 — Root-owned Builder: exemplos

Este arquivo contém **somente exemplos** da alternativa proposta em
[08-creational-patterns.md](08-creational-patterns.md). A avaliação dos cinco padrões está lá.
Cada exemplo termina com uma anotação `GANHO` explícita, ligada aos três custos e aos invariantes
`INV-22`, `INV-23`, `INV-24`.

## 1. Exemplo mínimo, agnóstico

### 1.1 Builder tradicional — anti-exemplo

```text
# o cliente cria e o global aparece
cmd   = InvoiceBuilder().with_items(items).build()   # new escondido no cliente
clock = ClockSingleton.instance()                    # acesso global
use_case.execute(cmd)
```

Sinais observáveis: `new` dentro do cliente, validação só no fim, objeto mutável vazado, relógio
global. Quatro decisões escondidas antes da primeira linha de lógica.

### 1.2 Root-owned Builder — exemplo canônico

```text
# composition root — único lugar que conhece implementações concretas
clock = RealClock()
ids   = Uuid7Gen()
build = InvoiceCmdBuilder(clock, ids)          # dependências injetadas

cmd = (build.with_customer("c1")
            .with_items(items)
            .with_currency("BRL")
            .build())                          # valida aqui, antes de qualquer I/O

use_case = IssueInvoice(make_store(cfg), events, audit)   # sem new
use_case.execute(cmd)
```

> **GANHO — descoberta:** o agente vê quatro passos nomeados e um `build()`; não precisa procurar
> `getInstance()` nem subclasses de criador.
> **GANHO — decisão:** existe uma única forma de construir `InvoiceCmd`.
> **GANHO — verificação (`INV-23`):** o `build()` é o ponto onde a regra falha, antes do I/O.
> **GANHO — paralelismo (`INV-22`):** não há estado global; cada agente injeta seus fakes.

## 2. Exemplo TypeScript completo

### 2.1 Tipo público e portas

```ts
// api/InvoiceCmd.ts
export type Currency = 'BRL' | 'USD'

export interface Item {
  readonly sku: string
  readonly qty: number
}

export interface InvoiceCmd {
  readonly id: string
  readonly customerId: string
  readonly items: readonly Item[]
  readonly currency: Currency
  readonly issuedAt: Date
}
```

```ts
// api/Ports.ts
export interface Clock { now(): Date }
export interface IdGen { next(): string }
export interface InvoiceWriter { save(cmd: InvoiceCmd): Promise<void> }
export interface EventBus { emit(event: object): Promise<void> }
export interface Audit { record(event: string, data: object): Promise<void> }
```

```ts
// api/DomainError.ts
export class DomainError extends Error {
  constructor(
    readonly code: string,
    readonly meta: { module: string; where: string; retryable: boolean },
  ) {
    super(code)
  }
}
```

> **GANHO — decisão:** o contrato público mora em `api/`. O agente que consome o módulo não abre o
> builder para saber o que é `InvoiceCmd`.

### 2.2 Builder com `build()` como gate

```ts
// use-cases/build-invoice-cmd.ts
import { DomainError } from '../api/DomainError'
import type { Clock, IdGen } from '../api/Ports'
import type { Currency, InvoiceCmd, Item } from '../api/InvoiceCmd'

export class InvoiceCmdBuilder {
  private customerId?: string
  private items: Item[] = []
  private currency?: Currency

  constructor(
    private readonly clock: Clock,
    private readonly ids: IdGen,
  ) {}

  withCustomer(customerId: string): this {
    this.customerId = customerId
    return this
  }

  withItems(items: readonly Item[]): this {
    this.items = [...items]
    return this
  }

  withCurrency(currency: Currency): this {
    this.currency = currency
    return this
  }

  build(): InvoiceCmd {
    if (!this.customerId) {
      throw new DomainError('BILLING_CUSTOMER_REQUIRED', {
        module: 'billing', where: 'build-invoice-cmd:24', retryable: false,
      })
    }
    if (this.items.length === 0) {
      throw new DomainError('BILLING_EMPTY_ITEMS', {
        module: 'billing', where: 'build-invoice-cmd:29', retryable: false,
      })
    }
    if (this.currency === undefined) {
      throw new DomainError('BILLING_CURRENCY_REQUIRED', {
        module: 'billing', where: 'build-invoice-cmd:34', retryable: false,
      })
    }

    return Object.freeze({
      id: this.ids.next(),
      customerId: this.customerId,
      items: Object.freeze([...this.items]),
      currency: this.currency,
      issuedAt: this.clock.now(),
    })
  }
}
```

> **GANHO — verificação (`INV-23`):** `build()` valida três invariantes e congela o resultado.
> **GANHO — determinismo (`INV-14`):** `id` e `issuedAt` vêm de portas injetadas, não de `Date.now()`
> ou `uuid()`.
> **GANHO — raio de explosão:** a regra de construção está em um arquivo do módulo, não espalhada
> pelo caso de uso.

### 2.3 Composition root — o único lugar com `new`

```ts
// composition-root.ts
import { InvoiceCmdBuilder } from './use-cases/build-invoice-cmd'
import { RealClock } from './adapters/real-clock'
import { Uuid7Gen } from './adapters/uuid7'
import { PgInvoices } from './adapters/pg-invoices'
import { MemoryInvoices } from './adapters/memory-invoices'
import { IssueInvoice } from './use-cases/issue-invoice'

type StoreFactory = (cfg: Config) => InvoiceWriter

const makeStore: StoreFactory = (cfg) =>
  cfg.env === 'test' ? new MemoryInvoices() : new PgInvoices(cfg.dsn)

const clock = new RealClock()
const ids = new Uuid7Gen()

const cmd = new InvoiceCmdBuilder(clock, ids)
  .withCustomer('c1')
  .withItems([{ sku: 'x', qty: 1 }])
  .withCurrency('BRL')
  .build()

// event bus e audit também são instalados aqui
const useCase = new IssueInvoice(makeStore(cfg), events, audit)
useCase.execute(cmd)
```

> **GANHO — paralelismo (`INV-22`):** a instância é possuída pelo root, nunca acessada por
> `Instance()` global. Outro agente pode montar um root com fakes sem interferir.
> **GANHO — decisão (`INV-24`):** a variação de store é uma função injetada, não uma hierarquia de
> criadores.

### 2.4 Caso de uso sem `new`, sem relógio, sem factory

```ts
// use-cases/issue-invoice.ts
import type { Audit, EventBus, InvoiceWriter } from '../api/Ports'
import type { InvoiceCmd } from '../api/InvoiceCmd'
import { totalOf } from '../domain/money'

export class IssueInvoice {
  constructor(
    private readonly invoices: InvoiceWriter,
    private readonly events: EventBus,
    private readonly audit: Audit,
  ) {}

  async execute(cmd: InvoiceCmd): Promise<void> {
    await this.invoices.save(cmd)
    await this.events.emit({
      type: 'InvoiceIssued',
      id: cmd.id,
      total: totalOf(cmd.items),
    })
    await this.audit.record('billing.issue', { id: cmd.id })
  }
}
```

> **GANHO — descoberta:** o caso de uso tem seis linhas de lógica. Não há construção, nem escolha de
> implementação, nem acesso global para ler antes de entendê-lo.

### 2.5 Teste determinístico

```ts
// tests/build-invoice-cmd.spec.ts
test('build valida antes de I/O e congela o cmd', () => {
  const builder = new InvoiceCmdBuilder(
    fakeClock('2026-12-10T12:00:00Z'),
    fixedIds(['inv_1']),
  )

  expect(() =>
    builder.withCustomer('c1').withItems([]).withCurrency('BRL').build(),
  ).toThrow(expect.objectContaining({ code: 'BILLING_EMPTY_ITEMS' }))

  const cmd = builder.withItems([{ sku: 'x', qty: 1 }]).build()

  expect(cmd.id).toBe('inv_1')
  expect(cmd.issuedAt).toEqual(new Date('2026-12-10T12:00:00Z'))
  expect(Object.isFrozen(cmd)).toBe(true)
})
```

> **GANHO — verificação:** `repo test module=billing --grep build` prova a regra em segundos, sem
> banco, sem rede e sem relógio real.

## 3. Exemplo Python — mesma forma, outra linguagem

```python
from dataclasses import dataclass
from datetime import datetime
from typing import Protocol

class DomainError(Exception):
    def __init__(self, code: str) -> None:
        super().__init__(code)
        self.code = code


@dataclass(frozen=True)
class Item:
    sku: str
    qty: int


@dataclass(frozen=True)
class InvoiceCmd:
    id: str
    customer_id: str
    items: tuple[Item, ...]
    currency: str
    issued_at: datetime


class Clock(Protocol):
    def now(self) -> datetime: ...


class IdGen(Protocol):
    def next(self) -> str: ...


class InvoiceCmdBuilder:
    def __init__(self, clock: Clock, ids: IdGen) -> None:
        self._clock = clock
        self._ids = ids
        self._customer_id: str | None = None
        self._items: list[Item] = []
        self._currency: str | None = None

    def with_customer(self, value: str) -> 'InvoiceCmdBuilder':
        self._customer_id = value
        return self

    def with_items(self, values: tuple[Item, ...]) -> 'InvoiceCmdBuilder':
        self._items = list(values)
        return self

    def with_currency(self, value: str) -> 'InvoiceCmdBuilder':
        self._currency = value
        return self

    def build(self) -> InvoiceCmd:
        if self._customer_id is None:
            raise DomainError('BILLING_CUSTOMER_REQUIRED')
        if not self._items:
            raise DomainError('BILLING_EMPTY_ITEMS')
        if self._currency is None:
            raise DomainError('BILLING_CURRENCY_REQUIRED')

        return InvoiceCmd(
            id=self._ids.next(),
            customer_id=self._customer_id,
            items=tuple(self._items),
            currency=self._currency,
            issued_at=self._clock.now(),
        )


# composition root
clock = RealClock()
ids = Uuid7Gen()
cmd = (
    InvoiceCmdBuilder(clock, ids)
    .with_customer('c1')
    .with_items((Item('x', 1),))
    .with_currency('BRL')
    .build()
)
use_case = IssueInvoice(make_store(cfg), events, audit)
use_case.execute(cmd)
```

> **GANHO — agnosticismo:** a forma sobrevive sem herança, sem metaclasses e sem container mágico.
> O que muda é a sintaxe; o que permanece é `build()` validando, dependências injetadas e instância
> possuída pelo root.

## 4. Comparativo lado a lado

| Aspecto | Builder tradicional | Root-owned Builder | Ganho explícito |
|---|---|---|---|
| Quem chama `new` | Cliente/caso de uso | Composition root | `INV-22`: raio de explosão menor |
| Estado intermediário | Objeto mutável vazado | Spec acumulada, resultado congelado | Determinismo; sem efeito colateral |
| Validação | Opcional, só no fim | Obrigatória em `build()` | `INV-23`: erro antes do I/O |
| Relógio/id/random | `Date.now()`, `uuid()` ou `Singleton` | Injetados no construtor | `INV-14`: golden estável |
| Variação de tipo | Subclasses do criador | Factory function injetada | `INV-24`: sem hierarquia oculta |
| Reuso | Herança do builder | Template gerado + `repo gen` | `INV-17`: um caminho canônico |
| Leitura do agente | Builder + subclasses + singleton | Quatro passos + `build()` | Descoberta em uma janela |
| Teste | Estado global interfere entre testes | Fake por teste, paralelo | Paralelismo de agentes |

## 5. Exemplo de Factory Method sem hierarquia

```ts
// ruim: exige superclasse e subclasses
abstract class WriterFactory {
  abstract make(cfg: Config): InvoiceWriter
}
class PgWriterFactory extends WriterFactory { /* ... */ }
class MemoryWriterFactory extends WriterFactory { /* ... */ }
```

```ts
// bom: uma função injetada, decidida no root
type StoreFactory = (cfg: Config) => InvoiceWriter

const makeStore: StoreFactory = (cfg) =>
  cfg.env === 'test' ? new MemoryInvoices() : new PgInvoices(cfg.dsn)
```

> **GANHO (`INV-24`):** uma decisão, um token, zero subclasses para descobrir. O agente lê a função e
> sabe onde a variação vive.

## 6. Exemplo de erro estruturado do `build()`

```json
{
  "code": "BILLING_EMPTY_ITEMS",
  "module": "billing",
  "where": "build-invoice-cmd:29",
  "cause": "withItems([]); nenhum I/O foi feito",
  "reproduce": "repo test module=billing --grep empty_items",
  "retryable": false
}
```

> **GANHO — verificação:** o erro aponta arquivo, linha e comando de reprodução. O agente corrige
> sem abrir o repositório inteiro.

## 7. Exemplo de pacote `ctx`

```text
$ ctx module=billing task=build-invoice

1. MODULE.md (front matter)
2. api/InvoiceCmd
3. api/Ports (Clock, IdGen, InvoiceWriter)
4. use-cases/build-invoice-cmd
5. tests/build-invoice-cmd
6. composition-root (somente leitura)
7. command: repo test module=billing --grep build
```

> **GANHO — descoberta:** o pacote contém contrato, builder, teste e comando. Não inclui adapters,
> não inclui subclasses e não inclui singleton.

## 8. Exemplo de gates

```text
INV-22  nenhum getInstance()/instance()/registro global em use-cases/     → 0 ocorrências
INV-23  todo *-builder.* possui build() com validação de schema           → gate obrigatório
INV-24  nenhum "extends *Factory" ou "extends *Builder" em use-cases/     → 0 ocorrências
```

> **GANHO — verificação:** as três propriedades que tornam a alternativa melhor que o builder
> tradicional são checadas automaticamente, não confiadas à disciplina.

## 9. Exemplo de diff típico

```text
billing/use-cases/build-invoice-cmd.ts          (builder)
billing/tests/build-invoice-cmd.spec.ts         (teste novo)
billing/composition-root.ts                     (leitura; mudança serializada)
```

> **GANHO — raio de explosão:** uma tarefa de construção toca dois arquivos do módulo. O root é
> lido, raramente alterado, e sua alteração é serializada por ser ponto de coordenação.

## 10. Pontos de ganho consolidados

| Ganho | Onde aparece no exemplo | Invariante | Custo reduzido |
|---|---|---|---|
| Construção explícita | `InvoiceCmdBuilder(clock, ids)` no root | `INV-22` | Decisão |
| Validação antes do I/O | `build()` com três `DomainError` | `INV-23` | Verificação |
| Determinismo | `fakeClock` + `fixedIds` no teste | `INV-14` | Verificação |
| Sem hierarquia | `StoreFactory` como função | `INV-24` | Descoberta |
| Sem global | instância possuída pelo root | `INV-22` | Paralelismo |
| Um caminho só | builder gerado por `repo gen` | `INV-17` | Decisão |
| Contrato separado | `api/InvoiceCmd` e `api/Ports` | `INV-03` | Descoberta |
| Diff pequeno | dois arquivos do módulo | `INV-20` | Raio de explosão |
| Erro acionável | JSON com `where` e `reproduce` | `INV-15` | Verificação |
| Pacote mínimo | `ctx` com sete entradas ordenadas | `INV-08`/`INV-09` | Descoberta |

Fim dos exemplos. A decisão que os fundamenta está em
[08-creational-patterns.md](08-creational-patterns.md); os invariantes estão em
[06-reflection-invariants.md](06-reflection-invariants.md).

Para construções com regra explicável, auditoria ou múltiplas saídas, o próximo passo é
[10-construction-as-ast.md](10-construction-as-ast.md): o builder passa a produzir uma AST, e o
`build()` vira selo com projeções e replay.

