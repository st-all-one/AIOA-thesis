---
id: decision_00ku0p3v
type: decision
statement: "Simplificação real: MODULE.md único, papéis flat-first e golden de contrato pequeno"
created_at: 2026-12-11T12:20:36.314Z
body_hash: 545d9c8c
schema_version: 3
tags: [simplification, draft]
anchors: [draft/ai-optimized-architecture/02-module-contract.md, draft/ai-optimized-architecture/18-global-review-and-minimal-core.md, draft/ai-optimized-architecture/auy/php/tools/Cli.php]
---
Why: O draft ainda cobrava cerimônia de documentação, pastas e golden global que não reduziam tokens por decisão correta. Evidence: 02/06/18/README e exemplos auy alinhados; TS gen --check e Rust gen --check passaram com golden por módulo/verbo; PHP indisponível neste shell para lint. Consequence: Um módulo passa a ter um único MODULE.md, papéis obrigatórios em layout plano por padrão, nenhum metadado em código e golden como snapshot derivado normalizado; pastas só por volume. Alternativas: manter README/module.yaml, exigir as quatro pastas, aceitar frontmatter em código e manter golden global — todas aumentam contexto ou risco de deriva sem ganho observável.