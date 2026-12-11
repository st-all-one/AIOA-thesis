# 00 — Índice: estilos arquiteturais

Este dossiê registra fontes primárias sobre estilos arquiteturais usados na tese
**AI-optimized architecture**. Ele é referência auditável, não substituto da tese: cada
documento responde uma pergunta de projeto, apresenta layout ou fluxo concreto, tradeoffs,
relação explícita com a tese e critérios de escolha.

## Convenção de leitura (contrato de citação)

- **`Fonte:`** afirmação textual do autor, com trecho curto e localizador. O trecho entre
  aspas é reprodução literal do material baixado; tradução para PT-BR, quando presente,
  está claramente marcada como tradução nossa.
- **`Síntese:`** inferência, consequência ou aplicação deste trabalho à tese AI-first.
  Não é atribuída ao autor da fonte.
- `downloads/<arquivo>` é o espelho local do material consultado. A tabela de fontes de
  cada documento registra URL canônica, autor, ano, licença e data de acesso (**2026-12-11**).
- Onde a licença não está declarada no corpo do material, dizemos explicitamente
  **"licença não declarada no espelho consultado"**; não inferimos permissão de uso.
- Não há citações inventadas. Se um trecho não foi lido, ele não aparece como citação.

## Documentos

| Arquivo | Pergunta central | Fontes primárias |
|---|---|---|
| [01-ddd.md](01-ddd.md) | Qual é o modelo do domínio e onde ele termina? | Evans (DDD Reference, 2015); Fowler (anemic domain model, 2003) |
| [02-hexagonal.md](02-hexagonal.md) | Como o núcleo conversa com o mundo sem depender dele? | Cockburn (2005; slides 2023) |
| [03-clean-e-onion.md](03-clean-e-onion.md) | Como manter as regras de negócio no centro e as setas apontando para dentro? | Martin (2012); Palermo (2008, partes 1–3); Garg/Thoughtworks (2022) |
| [04-cqrs-event-sourcing-event-driven.md](04-cqrs-event-sourcing-event-driven.md) | Quando separar leitura/escrita, persistir eventos ou reagir a eventos? | Fowler (CQRS 2011; Event Sourcing 2005; event-driven 2017) |
| [05-monolito-modular-e-outras.md](05-monolito-modular-e-outras.md) | Qual forma de deployment e modularização reduz custo sem perder fronteira? | Grzybek (2019; 2020); Brown (2016/2018); Fowler/Thoughtworks (2022) |

## Mapa de convergências

**Fonte (Garg, Thoughtworks, 2022):** os três estilos mais citados — Clean, Hexagonal e
Onion — "are trying to advocate similar ideas": sistema fracamente acoplado, testável,
sem dependências diretas de implementação (`downloads/thoughtworks-demystifying-architecture-patterns.html`).

**Síntese:** as diferenças que importam para esta tese não são as formas dos diagramas,
mas **qual decisão cada estilo força a escrever**:

| Estilo | Decisão que ele força | Risco se adotado por dogma |
|---|---|---|
| DDD | que modelo vale em que contexto | modelo rico espalhado, cerimônia sem complexidade |
| Hexagonal | quais portas existem e quem as implementa | explosão de interfaces |
| Clean/Onion | para onde apontam as dependências | camadas globais que quebram localidade |
| CQRS/ES/EDA | se leitura e escrita divergem e se o log é a verdade | consistência eventual e fluxo invisível |
| Monólito modular | onde fica a fronteira de propriedade | big ball of mud dentro de um deploy |

A relação com a tese é desenvolvida em
`draft/ai-optimized-architecture/04-comparison.md`, em especial as seções 3–6 e 9–10.
Este dossiê não altera o draft; ele fornece a base primária para suas afirmações.

## Fontes baixadas e não citadas diretamente

| Arquivo | Motivo |
|---|---|
| `downloads/fowler-anemic-domain-model.html` (em `reference/fundamentals/downloads/`) | Pertence à trilha de fundamentos; citado em `01-ddd.md` apenas como contraponto, com fonte própria. |
| `downloads/hexagonal-architecture-2023-cockburn.pdf` | Citado em `02-hexagonal.md` como versão atualizada do autor. |
| `downloads/onion-architecture-palermo-part{1,2,3}.html` | Citados em `03-clean-e-onion.md`. |

## Data de acesso

Todas as fontes locais foram consultadas em **2026-12-11**. Nenhuma fonte foi alterada;
os espelhos em `downloads/` são a evidência primária deste dossiê.
