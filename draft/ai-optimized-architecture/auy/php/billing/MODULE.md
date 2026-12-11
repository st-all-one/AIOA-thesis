# billing

Donos: `billing/`. Nenhuma porta é construída dentro de `use-cases/`; o root
`billing/bootstrap.php` injeta `Invoices`, `Clock`, `IdGen`, `EventBus` e
`Telemetry`. Todo tipo público (inclusive adaptadores anônimos) implementa uma
interface declarada em `api/`; nenhuma classe/interface nomeada existe fora do
namespace `Billing\Api`.

Fluxo: `issue_invoice` → `InvoiceIssued` → `InvoiceDoc` (AST imutável) →
projeções `semantic|json|summary|trace`. `add_discount` e `cancel_invoice` leem o
agregado e publicam `DiscountAdded` / `InvoiceCancelled`.

A tabela lógica é `billing.invoices`, materializada por um adaptador em memória
em `adapters/InMemoryInvoices.php`. Não há SQL, I/O de arquivo, rede ou
segredo. Relógio e ids são fixos/injetados: `2026-01-02T03:04:05Z`,
`INV-0001`, `INV-0002`, ...

A política de projeção é selada na construção do `InvoiceDoc` e viaja na
trilha; `Billing\Api\replay()` lê `trace()['policy']`, nunca o estado atual.
`actorHash` é `sha256` do ator — e-mail/PII nunca entra no documento.

Erros são valores `AppError` (`code`, `message`, `reproduce`, `hint?`,
`retryable`), nunca prosa. Casos de uso e CLI usam o mesmo par
`telemetry.span()` / `telemetry.logEvent()` (`billing.<acao>`).
