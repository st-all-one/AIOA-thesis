---
id: decision_018uqsrb
type: decision
statement: CalcAUY demonstra universalidade mas exige corrigir segredo e PII no rastro
created_at: 2026-12-11T13:32:54.103Z
body_hash: 867ff712
schema_version: 3
tags: [calc-auy, security]
anchors: [reference/seguranca/05-exemplo-calc-auy.md, draft/ai-optimized-architecture/20-seguranca-por-construcao.md]
---
Why: AST selada com quatro projeções realiza a tese, mas SALT literal, token no rastro e toVerbalA11y() reintroduzem anti-padrões. Evidence: analise em reference/seguranca/05-exemplo-calc-auy.md; correcoes em 20-seguranca-por-construcao.md §6.1. Consequence: politica injetada, ator hash, toSemantic() e roundStrategy validado por conjunto fechado.