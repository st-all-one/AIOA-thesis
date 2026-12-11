# Referencial teórico da tese

Corpus de apoio para a tese de arquitetura em construção neste repositório. Ele é **separado** de
`draft/ai-optimized-architecture/`: lá está a proposta; aqui estão as fontes, as sínteses e um
exemplo executável que conecta teoria e prática.

## Estrutura

| Pasta | Conteúdo |
| [`analise-por-referencia/`](analise-por-referencia/README.md) | Oito leituras individualizadas e [síntese priorizada de incorporação](analise-por-referencia/09-sintese-de-incorporacao.md): prós, contras e o que entra na tese |
| [`fundamentals/`](fundamentals/00-indice.md) | OO, programação funcional, pureza e procedural: princípios, exemplos e tradeoffs |
| [`architectural-styles/`](architectural-styles/00-indice.md) | DDD, Hexagonal, Clean, Onion, CQRS, Event Sourcing, event-driven, monólito modular e variantes |
| [`universal-design/`](universal-design/00-indice.md) | Design universal, inclusivo e baseado em habilidade: definições, padrões, exemplos e [integração crítica](universal-design/04-integracao-na-arquitetura-ai-first.md) com a tese |
| [`tradeoffs/`](tradeoffs/00-glossario.md) | Glossário e matriz comparativa de custos, com critérios de escolha |
| [`examples/`](examples/01-leitura-cruzada-ddd.md) | Leitura cruzada e implementação completa comentada |
| [`examples/complete-order-pipeline/`](examples/complete-order-pipeline/README.md) | Exemplo executável em Python puro (somente stdlib) |
| [`fontes.md`](fontes.md) | Proveniência, URL, autor, ano, licença observada e SHA-256 de cada fonte baixada |

## Como usar na tese

1. Comece pela matriz de tradeoffs para decidir **que pergunta a abordagem responde**.
2. Vá à síntese da abordagem para princípios e limites.
3. Use o glossário para fixar terminologia e evitar sinônimos acidentais.
4. Cite a fonte primária via `fontes.md`; nunca substitua a citação pelo resumo local.
5. Para transformar escolha em invariante, aplique os quatro passos em
   `tradeoffs/01-matriz-de-tradeoffs.md` § "Regra de conversão".

## Recomendação já consolidada no repositório

A tese local propõe **DDD-lite para o mapa, Hexagonal-lite para a direção das setas e AI-first para
o pacote de contexto e o loop de prova**. O exemplo completo demonstra essa combinação com um
único bounded context e nenhuma dependência externa:

```bash
cd examples/complete-order-pipeline
PYTHONPATH=src python3 -m order_pipeline.main
PYTHONPATH=src python3 -m unittest discover -s tests -v
```

## Convenções editoriais

- Idioma: português, com termos técnicos mantidos quando a tradução obscurece o conceito.
- Toda síntese distingue **afirmação da fonte** de **interpretação deste corpus**.
- Nenhum documento aqui substitui a leitura da fonte primária.
- Exemplos de código são intencionalmente pequenos, determinísticos e verificáveis.
