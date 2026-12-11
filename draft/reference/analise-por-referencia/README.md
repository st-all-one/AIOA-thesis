# Análises: cada referência contra a tese

Oito leituras individualizadas, uma por referência teórica, confrontando o material de `reference/`
com a proposta em [`draft/ai-optimized-architecture/`](../../draft/ai-optimized-architecture/README.md).
Cada documento segue o mesmo contrato: o que a referência afirma, o que a tese afirma, **Prós**,
**Contras**, **Ideias incorporáveis** (gatilho, localização, gate e evidência) e **Veredito**.

| Documento | Referência | Veredito | Crítica central |
|---|---|---|---|
| [01 — OO](01-orientacao-a-objetos-vs-tese.md) | [OO](../fundamentals/01-orientacao-a-objetos.md) | Adaptar | OO decide onde a regra mora; herança, DIP cerimonial e modelo anêmico custam contexto. |
| [02 — Funcional e pureza](02-funcional-e-pureza-vs-tese.md) | [Funcional](../fundamentals/02-programacao-funcional-e-pureza.md) | Adaptar | Pureza vira vantagem quando vira gate; não estriteza, mônadas e currying não entram por prestígio. |
| [03 — Procedural](03-procedural-vs-tese.md) | [Procedural](../fundamentals/03-programacao-procedural.md) | Adaptar | Fluxo explícito serve ao caso de uso, mas dependência direta para detalhe destrói testabilidade. |
| [04 — DDD](04-ddd-vs-tese.md) | [DDD](../architectural-styles/01-ddd.md) | Adaptar | Linguagem ubíqua e bounded context são fortes; agregado e repositório por dogma não. |
| [05 — Hexagonal](05-hexagonal-vs-tese.md) | [Hexagonal](../architectural-styles/02-hexagonal.md) | Adaptar | A direção das setas é útil; portas só entram com troca real, fake ou política externa. |
| [06 — Clean e Onion](06-clean-e-onion-vs-tese.md) | [Clean/Onion](../architectural-styles/03-clean-e-onion.md) | Adaptar | Dependency rule sobrevive como gate local; círculos globais e IoC mágico quebram localidade. |
| [07 — CQRS/ES/EDA](07-cqrs-es-event-driven-vs-tese.md) | [CQRS/ES/EDA](../architectural-styles/04-cqrs-event-sourcing-event-driven.md) | Adaptar | Separar modelos pode ajudar; CQRS+ES+EDA como pacote padrão multiplica contexto e verificação. |
| [08 — Monólito modular](08-monolito-modular-vs-tese.md) | [Monólito modular](../architectural-styles/05-monolito-modular-e-outras.md) | Adaptar | Confirma a forma preferencial; disciplina só vira vantagem quando compilada em gate e ADR ligado ao diff. |


## Síntese final

[`09-sintese-de-incorporacao.md`](09-sintese-de-incorporacao.md) consolida as oito leituras em uma
proposta priorizada: 12 incorporações de baixo custo, 7 pilotos condicionados a medição e uma lista
de rejeições. O critério é corrigir contradições e tornar gates existentes acionáveis antes de
adicionar conceitos.

## Síntese transversal

1. **Nenhuma referência é adotada integralmente.** Todas passam pelo filtro A/B/C de
   [`06-reflection-invariants.md`](../../draft/ai-optimized-architecture/06-reflection-invariants.md):
   benefício direto, disciplina mecanizável ou julgamento legítimo com ADR.
2. **O que sobrevive com mais força:** linguagem ubíqua/nome canônico, funções puras e imutáveis,
   separação comando/efeito, dependency rule dentro do módulo, portas em costuras reais, fatias
   verticais e monólito modular.
3. **O que é rejeitado como importação:** círculos globais, agregado por convenção, repositório por
   entidade, portas “para o futuro”, CQRS/ES/EDA por padrão, não estriteza, mônadas e hierarquias
   por semelhança conceitual.
4. **Critério comum de incorporação:** sinal observável → gate barato → erro acionável → medição
   antes/depois. Sem os quatro passos, a ideia vira cerimônia de contexto.

As ideias incorporáveis listadas nos oito documentos são candidatas a evolução da tese, não
alterações aplicadas a `draft/`. A integração deve passar por decisão explícita e evidência de que o
gate muda o resultado do agente.
