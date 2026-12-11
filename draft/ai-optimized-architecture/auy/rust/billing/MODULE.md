# billing

Emite, cancela e desconta faturas. Tudo que é público está em `api/`; casos de uso recebem portas e não constroem nada.

## Ordem de leitura

1. `MANIFEST.md` — contratos, eventos, tabela, comandos, invariantes.
2. `api/mod.rs` — a única porta pública.
3. `use-cases/mod.rs` — tabela `operations`: dados, não if-chain.
4. `use-cases/issue_invoice.rs` — o caso canônico (ports injetadas, span + log_event).
5. `adapters/` — implementações determinísticas: relógio fixo, ids sequenciais, memória, bus, telemetry.
6. `composition.rs` — o único construtor do grafo.
7. `tests/` — invariantes executáveis.

## Regras

- Relógio e id vêm de `Clock`/`IdGen`: `2026-01-02T03:04:05Z`, `INV-0001`, `INV-0002`.
- Erros são `AppError` com `code`, `message`, `reproduce`, `hint?` e `retryable`.
- `InvoiceDoc` tem campos privados, `seal()` e `walk()`; a política de `trace` é congelada em `new()`.
- `billing.invoices` é citado apenas em `adapters/memory.rs`.
- `EVENTS` é gerado: `cargo run --bin repo -- --json gen`.
