# 03 — Exemplos agnósticos de linguagem

Os exemplos abaixo são **ilustrativos**. Troque a sintaxe pela idiomática da sua linguagem; o que
deve permanecer é a forma: módulo local, contrato explícito, caso de uso nomeado, portas nas bordas,
teste colocalizado e comando determinístico.

## 1. Estrutura: espalhado x local

### Ruim: contribuição só por camada técnica

```text
src/controllers/InvoiceController.ts
src/services/InvoiceService.ts
src/models/Invoice.ts
db/migrations/2026_12_10_add_discount.sql
tests/invoice.test.ts
docs/old/faturamento.md
```

Uma mudança simples exige cinco buscas e três convenções diferentes.

### Bom: contribuição por módulo

```text
modules/billing/
  MODULE.md
  api/contracts.ts
  use-cases/issue-invoice.ts
  use-cases/add-discount.ts
  domain/money.ts
  adapters/persistence.ts
  entrypoints/http.ts
  migrations/2026_12_10_add_discount.sql
  tests/issue-invoice.spec.ts
  recipes/add-field.md
```

Uma busca (`billing`) retorna a árvore inteira; um comando (`repo test module=billing`) verifica.

## 2. Manifesto do módulo

```yaml
---
id: billing
token: billing
name: Faturamento
owner: equipe-financeiro
summary: Emite e cancela notas fiscais.
public:
  contracts: [Invoicing, PaymentGateway]
  events: [InvoiceIssued]
  entrypoints: ["POST /invoices"]
data:
  tables: [billing.invoices, billing.invoice_lines]
commands:
  test: repo test module=billing
  verify: repo verify module=billing
context:
  read_first: [MODULE.md, api/contracts, use-cases/issue-invoice]
invariants:
  - "Nota emitida é imutável; cancelamento gera evento."
---
```

## 3. Caso de uso: pseudo-código

```text
use case IssueInvoice(cmd) -> InvoiceId:
    require cmd.items is not empty else raise BILLING_EMPTY_ITEMS
    issued_at = clock.now()                 # injetado
    id        = ids.next()                  # injetado
    total     = pricing.quote(cmd.items, cmd.currency)

    transaction:
        invoices.save(Invoice(id, cmd.customer, total, issued_at))
        events.emit(InvoiceIssued(id, total, issued_at))

    audit.record("billing.issue", { id, total })
    return id
```

Repare no que **não** aparece: `new`, `resolve`, `fetch`, `Date.now()`, `uuid()`, nome de tabela,
nome de tabela de outro módulo, detalhe de HTTP.

## 4. O mesmo caso de uso em três linguagens

### TypeScript

```ts
export interface Clock { now(): Date }
export interface IdGen { next(): string }
export interface InvoiceWriter { save(invoice: Invoice): Promise<void> }
export interface EventBus { emit(event: InvoiceIssued): Promise<void> }
export interface Pricing { quote(items: Item[], currency: Currency): Money }

export class IssueInvoice {
  constructor(
    private readonly clock: Clock,
    private readonly ids: IdGen,
    private readonly invoices: InvoiceWriter,
    private readonly events: EventBus,
    private readonly pricing: Pricing,
  ) {}

  async execute(cmd: IssueInvoiceCmd): Promise<InvoiceId> {
    if (cmd.items.length === 0) {
      throw new DomainError("BILLING_EMPTY_ITEMS")
    }

    const issuedAt = this.clock.now()
    const id = this.ids.next()
    const total = this.pricing.quote(cmd.items, cmd.currency)

    await this.invoices.save(new Invoice(id, cmd.customerId, total, issuedAt))
    await this.events.emit(new InvoiceIssued(id, total, issuedAt))

    return id
  }
}
```

### Python

```python
from dataclasses import dataclass
from datetime import datetime
from typing import Protocol


class Clock(Protocol):
    def now(self) -> datetime: ...


class IdGen(Protocol):
    def next(self) -> str: ...


class InvoiceWriter(Protocol):
    def save(self, invoice: Invoice) -> None: ...


@dataclass(frozen=True)
class IssueInvoice:
    clock: Clock
    ids: IdGen
    invoices: InvoiceWriter
    events: EventBus
    pricing: Pricing

    def execute(self, cmd: IssueInvoiceCmd) -> InvoiceId:
        if not cmd.items:
            raise DomainError("BILLING_EMPTY_ITEMS")

        issued_at = self.clock.now()
        total = self.pricing.quote(cmd.items, cmd.currency)
        invoice = Invoice(self.ids.next(), cmd.customer_id, total, issued_at)

        self.invoices.save(invoice)
        self.events.emit(InvoiceIssued(invoice.id, total, issued_at))
        return invoice.id
```

### Go

```go
type Clock interface { Now() time.Time }
type IdGen interface { Next() string }
type InvoiceWriter interface { Save(context.Context, Invoice) error }
type EventBus interface { Emit(context.Context, InvoiceIssued) error }

type IssueInvoice struct {
    Clock    Clock
    Ids      IdGen
    Invoices InvoiceWriter
    Events   EventBus
    Pricing  Pricing
}

func (u IssueInvoice) Execute(ctx context.Context, cmd IssueInvoiceCmd) (InvoiceID, error) {
    if len(cmd.Items) == 0 {
        return "", DomainError("BILLING_EMPTY_ITEMS")
    }

    issuedAt := u.Clock.Now()
    total := u.Pricing.Quote(cmd.Items, cmd.Currency)
    invoice := Invoice{ID: u.Ids.Next(), IssuedAt: issuedAt, Total: total}

    if err := u.Invoices.Save(ctx, invoice); err != nil {
        return "", err
    }
    if err := u.Events.Emit(ctx, InvoiceIssued{ID: invoice.ID, Total: total}); err != nil {
        return "", err
    }
    return invoice.ID, nil
}
```

As três versões têm o mesmo formato. Isso é o que é agnóstico: **dependências injetadas, regra
antes de I/O, efeitos explícitos, retorno simples**.

## 5. Porta e adaptador

A porta é moldada na linguagem do módulo. O adaptador traduz a biblioteca concreta.

```ts
// api/ObjectStore.ts — pertence ao módulo/plataforma, não ao SDK
export interface ObjectStore {
  put(key: string, bytes: Uint8Array): Promise<void>
  get(key: string): Promise<Uint8Array | null>
}

// adapters/S3ObjectStore.ts — o único lugar que conhece o SDK
export class S3ObjectStore implements ObjectStore {
  constructor(private readonly client: S3Client, private readonly bucket: string) {}

  async put(key: string, bytes: Uint8Array): Promise<void> {
    await this.client.putObject({ Bucket: this.bucket, Key: key, Body: bytes })
  }

  async get(key: string): Promise<Uint8Array | null> {
    // tradução S3 -> Uint8Array
  }
}
```

O que **não** fazer:

```ts
// Ruim: o caso de uso conhece o SDK e o formato de erro da biblioteca
await this.s3.putObject({ Bucket: "billing", Key: key, Body: bytes })
```

## 6. Testes como especificação

```ts
test("issue_invoice_uses_injected_clock_for_issued_at", async () => {
  const clock = fakeClock("2026-12-10T12:00:00Z")
  const useCase = new IssueInvoice(
    clock,
    fixedIds(["inv_1"]),
    memoryInvoices(),
    recordingEvents(),
    fixedPricing(100),
  )

  const id = await useCase.execute({ customerId: "c1", items: [item("x", 1)] })

  expect(memoryInvoices.byId(id).issuedAt).toEqual("2026-12-10T12:00:00Z")
})

test("issue_invoice_rejects_empty_items_without_io", async () => {
  await expect(
    useCase.execute({ customerId: "c1", items: [] }),
  ).rejects.toMatchObject({ code: "BILLING_EMPTY_ITEMS" })
})
```

O segundo teste prova que a validação acontece **antes** de qualquer I/O — uma regra que vale para
qualquer linguagem.

## 7. Compilador de contexto

```bash
$ ctx module=billing task=add-discount --max-tokens 4000

→ MODULE.md (front matter)
→ api/contracts (Invoicing, Pricing)
→ use-cases/issue-invoice + tests/issue-invoice
→ domain/money + tests/money
→ recipes/add-field.md
→ command sugerido: repo test module=billing --grep discount
```

O agente recebe o mínimo necessário, em ordem determinística, com o comando de verificação já
incluído. Isso é mais eficiente do que “rodar grep e torcer”.

## 8. Erro estruturado

Schema canônico: `{code,message,reproduce,hint?,retryable?}`.

```json
{
  "code": "BILLING_EMPTY_ITEMS",
  "message": "Nota fiscal exige ao menos um item.",
  "reproduce": "repo test module=billing --grep empty_items",
  "hint": "repo test module=billing --grep empty_items",
  "retryable": false
}
```

Para lote procedural, o resultado é `{processed, failed, errors[]}`; `repo verify module=X --strict`
falha quando `failed > 0`. Nenhum `except` transforma trabalho parcial em sucesso.

Erro bom é erro que o agente consegue usar para se corrigir sem abrir o repositório inteiro.

## 9. Ordem de leitura recomendada no topo do arquivo

```ts
/**
 * @intent Emite uma nota fiscal; valida antes de qualquer I/O.
 * @contract api/Invoicing
 * @invariants Nota emitida é imutável.
 * @see recipes/add-field.md
 * @see tests/issue-invoice.spec.ts
 */
```

Cabeçalho curto e estável é contexto de alto valor: responde “para que serve, o que promete, onde
testar” antes da primeira linha de código.

## 10. Exemplo de heap de dependências

Use uma hierarquia de busca explícita:

1. **Token/manifesto** — `ctx module=billing`.
2. **Símbolo/AST/LSP** — “onde `IssueInvoice` é chamado?”.
3. **Grep exato** — `billing`, `InvoiceIssued`.
4. **Busca semântica** — só quando o nome é desconhecido.
5. **Pergunta ao humano** — último recurso, com o que já foi tentado.

Busca semântica como primeira etapa é cara e imprecisa. Busca exata primeiro, semântica como
fallback.

## 11. Exemplos: ilustrativos × executáveis

Exemplo que não é executado é disciplina: ele envelhece e passa a custar contexto. Separe em duas
classes:

- **canonical** — compilado ou rodado por `repo verify`; produzido por `repo gen`; entra no `ctx`.
- **illustrative** — mostra a forma, pode usar pseudo-código; marcado como tal e fora do `ctx` default.

| Exemplo desta seção | Situação hoje | Invariante executável | O que melhora |
|---|---|---|---|
| Estrutura espalhada × local | illustrative | `module.layout` compara a árvore com o gerador | Descoberta |
| Manifesto YAML | canonical | Schema + snapshot canônico do contrato (`golden/<módulo>/<verbo>.json`) | Decisão |
| Pseudo-código do caso de uso | illustrative | Snapshot canônico pequeno por verbo (`golden/<módulo>/<verbo>.json`) | Verificação |
| TS/Python/Go | canonical | Compilados/rodados por `repo verify examples` | A forma sobrevive ao tempo |
| Porta e adaptador | canonical | Contract test com fake; SDK só em `adapters/` | Costura falha antes do agente |
| Testes como especificação | canonical | `repo test module=billing --grep issue_invoice` | Prova em segundos |
| Saída do `ctx` | canonical | Snapshot com ordem fixa e comando final | Contexto determinístico |
| Erro estruturado | canonical | Schema `{code,message,reproduce,hint?,retryable?}` | Correção sem exploração |
| Cabeçalho do arquivo | illustrative | Metadado no manifesto/índice, não no código | Intenção antes da primeira linha |
| Heap de busca | disciplina | Ordem vira política do `ctx`, com teste da ordem | Exato antes de semântico |

**Regra:** todo snippet que ensina um padrão deve ter um dono executável. Se não puder ser
executado, rotule `illustrative` e não o inclua no pacote de contexto padrão.

