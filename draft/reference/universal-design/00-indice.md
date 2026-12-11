# 00 — Índice do corpus de design universal / inclusivo

Este dossiê é uma leitura **auditable** das definições e dos conjuntos de princípios que a tese
usa para argumentar sobre acessibilidade em arquitetura de software. Ele separa, em cada ponto,
**afirmação da fonte** (com link para a fonte primária) de **síntese local**. Não substitui a leitura
das fontes. Idioma: PT-BR; termos técnicos são mantidos quando a tradução obscurece o conceito.

## 1. Documentos

| Documento | Pergunta central | O que entrega |
|---|---|---|
| [01-definicoes-e-principios.md](01-definicoes-e-principios.md) | O que significam, afinal, acessibilidade, design universal, acomodação razoável, design inclusivo, ability-based design e UDL — e quais princípios cada quadro propõe? | Distinções conceituais, 7 princípios NC State, 3 de Inclusive Design (Microsoft), 3 de UDL (CAST), 7 de Ability-Based Design com estados *required/recommended/encouraged*, nota crítica e síntese para a tese |
| [02-padroes-e-avaliacao.md](02-padroes-e-avaliacao.md) | Como o piso normativo se distingue do norte de design, e o que a evidência de avaliação consegue provar? | POUR como modelo de capacidade; POUR/WCAG; guia local `modern-web-guidance/accessibility`; limites de auditoria automatizada |
| [03-exemplos-reais-e-digitais.md](03-exemplos-reais-e-digitais.md) | Onde o efeito *curb-cut* aparece em exemplos físicos e digitais? | Rampas, OXO, legendas, teclado, voz, reflow, contraste, movimento reduzido, diálogo nativo, live regions, SUPPLE e Angle Mouse |
| [04-integracao-na-arquitetura-ai-first.md](04-integracao-na-arquitetura-ai-first.md) | Como a acessibilidade se torna caminho padrão sem criar outro subsistema? | Veredito, ações de integração M1–M7, remoções, golden path, riscos |
| [05-questoes-para-debate.md](05-questoes-para-debate.md) | Quais decisões ainda precisam ser tomadas antes de mexer no rascunho? | Dez perguntas com recomendações e risco de overengineering |


## 2. Como ler

1. Comece por [01](01-definicoes-e-principios.md) §1 para fixar a **distinção terminológica**; é aqui
   que mora o risco de usar "acessível", "universal" e "inclusivo" como sinônimos.
2. Vá a §2–§5 para os **conjuntos de princípios**. Eles não são versões concorrentes de uma mesma
   lista: respondem a perguntas diferentes e têm granularidades diferentes (produto físico,
   processo de design, aprendizagem, sistema computacional interativo).
3. Leia §6 antes de generalizar: a crítica de ability-based design ao "one size fits all" limita o
   uso de design universal como metáfora arquitetural.
4. Use §7 ("Síntese para a tese") como material de debate, não como citação. Para citar, vá à
   tabela de fontes e ao link primário.
5. Siga para [02](02-padroes-e-avaliacao.md) (piso e avaliação), [03](03-exemplos-reais-e-digitais.md) (exemplos), [04](04-integracao-na-arquitetura-ai-first.md) (integração) e [05](05-questoes-para-debate.md) (decisões em aberto).

Convenção de marcação em [01](01-definicoes-e-principios.md):

- **Fonte diz** — paráfrase ou trecho curto atribuído à fonte, seguido de link. Citações literais
  aparecem entre aspas, no original em inglês, com tradução livre em PT-BR quando útil.
- **Síntese local** — inferência ou recomendação produzida neste dossiê; não é atribuída a nenhuma
  fonte externa.
- Nenhum documento aqui afirma algo sobre o rascunho da tese além do encaminhamento para [04](04-integracao-na-arquitetura-ai-first.md).

## 3. Fontes primárias
| ID | Fonte | Tipo | Uso principal |
|---|---|---|---|
| S1 | [UN CRPD, Article 2 — Definitions](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-2-definitions.html) | Tratado internacional, definições normativas | Definições de *universal design* e *reasonable accommodation*; ressalva sobre dispositivos assistivos |
| S2 | [UN CRPD, Article 9 — Accessibility](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-9-accessibility.html) | Tratado internacional, obrigação de acessibilidade | Acessibilidade como dever dos Estados; padrões mínimos; TIC e design inicial |
| S3 | [NC State — Principles of Universal Design (PDF, v2.0, 1997)](https://design.ncsu.edu/wp-content/uploads/2022/11/principles-of-universal-design.pdf) e [página do Center for Universal Design](https://design.ncsu.edu/research/center-for-universal-design/) | Cartaz/página institucional | Os 7 princípios de design universal e suas diretrizes |
| S4 | [Microsoft Inclusive Design](https://www.microsoft.com/design/inclusive) | Prática industrial, metodologia | Definição de inclusive design e os 3 princípios |
| S5 | [CAST — About Universal Design for Learning](https://www.cast.org/resources/about-universal-design-for-learning) | Quadro educacional | Os 3 princípios de UDL |
| S6 | [Wobbrock et al., *Ability-Based Design: Concept, Principles and Examples* — abstract](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.shtml) e [PDF](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf) | Artigo acadêmico, ACM TACCESS 3(3), 2011 | Os 7 princípios de ABD, status de cada um e crítica ao "one size fits all" |
| S7 | [Google — NAI accessibility benefits](https://developers.google.com/natively-adaptive-interfaces/guides/benefits) | Documentação de produto (Pre-GA) | Leitura atual de ABD, contínuo de habilidades e efeito curb-cut |

Todas as fontes foram acessadas em **2026-12-11**. URLs transcritas conforme fornecidas; quando
uma página redireciona (ex.: Article 9 passa a ser servida em `social.desa.un.org`), a URL original
é mantida como referência estável. Licenças não foram inferidas onde a página não as declara;
a exceção explícita é a página do Google, que declara CC BY 4.0 para o conteúdo e Apache 2.0 para
amostras de código.

## 4. Escopo e limites

- O corpus cobre **definições e princípios**, não conformidade normativa detalhada (WCAG, EN 301
 549, seções 508). Para critérios técnicos de verificação, consulte os documentos de padrões e
  a avaliação de UI em outras pastas do referencial.
- A tabela de fontes em [01](01-definicoes-e-principios.md) §8 repete as URLs para uso isolado do
  documento; este índice é o mapa do conjunto.
- Nada aqui é um atestado de conformidade: nenhuma ferramenta automatizada foi executada para
  produzir estes textos.
