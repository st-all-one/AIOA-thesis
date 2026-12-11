# payments

Escuta `InvoiceIssued` no `EventBus` e expõe `received()` com `{invoiceId, at}`. Não importa implementação de `billing` — apenas `billing/api` (o contrato `DomainEvent`/`EventBus`).

## Ordem de leitura

1. `MANIFEST.md` — contratos e invariantes.
2. `api/mod.rs` — superfície pública: `Payments`, `Receipt`.
3. `adapters/handler.rs` — assinante: ignora qualquer evento que não seja `InvoiceIssued`.
4. `composition.rs` — liga o handler ao bus compartilhado.
5. `tests/` — isolamento e ordem dos eventos.

## Regras

- Nenhum `use crate::billing::` fora de `billing::api`.
- Nenhuma escrita em estado de `billing`; apenas leitura do fato publicado.
- Eventos publicados antes da inscrição não são entregues (teste dedicado).
- Sem relógio próprio: `at` vem do evento.
