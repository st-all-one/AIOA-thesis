---
id: decision_0064q3nr
type: decision
statement: "Segurança foi incorporada à tese AIOA como invariante de confiança transversal, não como terceiro pilar"
created_at: 2026-12-11T13:32:40.349Z
body_hash: 8af7fee1
schema_version: 3
tags: [ai-first, universal-design, security]
anchors: [draft/ai-optimized-architecture/20-seguranca-por-construcao.md, draft/ai-optimized-architecture/README.md, reference/seguranca/04-sintese-e-recorte.md]
---
Why: segurança e desenho universal resolvem o mesmo erro de decidir tarde; a tese já tinha mecanismos implícitos mas não declarava que linguagem é dado, efeito é limitado e proveniência é verificável. Evidence: CISA Secure by Design, NIST SSDF/800-207, OWASP LLM 2025/Agentic 2026, NIST 800-63B-4, GDPR/EDPB/FTC pesquisados; 20-seguranca-por-construcao.md e corpus reference/seguranca/ criados; gate condicional secrets.absent implementado e verificado em TS (15 testes/15 gates), Rust (20 testes/15 gates), PHP (36+5 asserções/15 gates); 92 Markdown e 763 links internos validados. Consequence: nenhum campo security.*, nenhuma projeção security, nenhum checklist; exceções de default seguro viram ADR ligada ao diff. Alternativas: terceiro pilar, firewall de IA, red-team obrigatório por módulo e SBOM como conformidade foram rejeitados por cerimônia.