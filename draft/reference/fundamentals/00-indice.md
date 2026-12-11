# 00 — Índice do corpus de fundamentos

Este dossiê registra os fundamentos de programação que a tese usa para comparar paradigmas e
decidir quando aplicar cada um. Ele é **descritivo e auditável**: separa o que cada fonte afirma
do que é síntese nossa, para a tese. Não substitui a leitura das fontes.

## 1. Documentos

| Documento | Pergunta central | O que entrega |
|---|---|---|
| [01-orientacao-a-objetos.md](01-orientacao-a-objetos.md) | Como estruturar estado e comportamento em objetos com fronteiras? | Encapsulamento, SOLID, modelo de domínio rico, modelo anênico, Entity/VO/Aggregate/Service |
| [02-programacao-funcional-e-pureza.md](02-programacao-funcional-e-pureza.md) | Como computar sem estado mutável observável? | Pureza, imutabilidade, funções de primeira classe, funções de ordem superior, transparência referencial, lazy evaluation |
| [03-programacao-procedural.md](03-programacao-procedural.md) | Como expressar uma sequência explícita de passos sobre dados? | Sequenciamento, procedimentos, estado compartilhado, acoplamento de dependências, Transaction Script |

## 2. Convenção de leitura

Em todos os documentos:

- **Fonte diz** — paráfrase ou citação literal atribuída a uma fonte local. Citações literais
  aparecem entre aspas e com a fonte imediatamente após o trecho.
- **Síntese nossa** — inferência, relação ou recomendação produzida para esta tese. Não é atribuída
  a nenhuma fonte.
- **Código** — exemplos curtos escritos por nós para tornar o contraste verificável. Não são
  transcrições das fontes, salvo quando o trecho é identificado como tal (ex.: `map` em Haskell).
- **`downloads/`** — cópia local da fonte; quando citamos página ou seção, indicamos o arquivo e,
  quando possível, o número da página ou o título da seção.
- **Acesso**: todas as fontes foram acessadas em **2026-12-11**.

## 3. Escopo e relações com o resto da tese

Os três fundamentos não são "três arquiteturas concorrentes". São três conjuntos de mecanismos:

- OO responde pela **organização de estado e responsabilidade**;
- FP responde pela **previsibilidade da computação**;
- procedural responde pelo **fluxo explícito de controle e efeitos**.

A tese combina os três: modelo rico e contratos (OO), funções puras para regras e invariantes
(FP), e casos de uso/transaction scripts onde o domínio é simples (procedural). O recorte contra os
artefatos da proposta AI-first está em `draft/ai-optimized-architecture/`; este dossiê apenas
fundamenta os termos.

## 4. Fontes locais

| Arquivo em `downloads/` | Tipo | Uso principal |
|---|---|---|
| `solid-martin-2000.pdf` | PDF, capítulo de livro | OCP, LSP, DIP, ISP, dependências e sintomas de apodrecimento |
| `ddd-reference-eric-evans-2015.pdf` | PDF, resumo de padrões | DDD estratégico e tático, linguagem ubíqua, agregado, VO, serviços |
| `fowler-anemic-domain-model.html` | Artigo web | Crítica ao modelo anênico e defesa do modelo de domínio com comportamento |
| `haskell-functional-programming-wiki.html` | Wiki | Definição de FP, imutabilidade, transparência referencial, paralelismo |
| `haskell-functions-tutorial.html` | Tutorial | Currying, funções de ordem superior, não estriteza, estruturas infinitas |
| `haskell-introduction-tutorial.html` | Tutorial | Natureza "typeful" de Haskell e objetivo do tutorial |
| `martin-functional-programming-for-oo-programmer.html` | Resenha | Ponte histórica entre OO e FP; uso didático de construir OO em linguagem funcional |

A tabela completa com URL, autor, ano, licença e data de acesso está em cada documento; a tabela
consolidada está na [seção 5](#5-tabela-consolidada-de-fontes).

## 5. Tabela consolidada de fontes

| Fonte | URL | Autor | Ano | Licença / direitos | Acesso |
|---|---|---|---|---|---|
| *Design Principles and Design Patterns* | http://objectmentor.com/resources/articles/Principles_and_Patterns.pdf | Robert C. Martin | 2000 | © 2000 Robert C. Martin. Todos os direitos reservados | 2026-12-11 |
| *Domain-Driven Design Reference: Definitions and Pattern Summaries* | https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf | Eric Evans | 2015 | CC BY 4.0 International (afirmado no próprio PDF) | 2026-12-11 |
| *Anemic Domain Model* | https://martinfowler.com/bliki/AnemicDomainModel.html | Martin Fowler | 2003 | © Martin Fowler; sem licença de reuso declarada na página | 2026-12-11 |
| *Functional programming* (HaskellWiki, revisão `oldid=67436`) | https://wiki.haskell.org/index.php?title=Functional_programming&oldid=67436 | HaskellWiki (autoria coletiva) | Revisão de 2025-07-14 | "simple permissive license" declarada no rodapé da página | 2026-12-11 |
| *A Gentle Introduction to Haskell: Functions* | https://www.haskell.org/tutorial/functions.html | Paul Hudak, John Peterson, Joseph Fasel | 1998 (Haskell 98) | Sem aviso de licença no HTML consultado; atribuição aos autores no índice do tutorial | 2026-12-11 |
| *A Gentle Introduction to Haskell: Introduction* | https://www.haskell.org/tutorial/intro.html | Paul Hudak, John Peterson, Joseph Fasel | 1998 (Haskell 98) | Sem aviso de licença no HTML consultado; atribuição aos autores no índice do tutorial | 2026-12-11 |
| *Functional Programming for the Object Oriented Programmer* | http://blog.cleancoder.com/uncle-bob/2012/08/24/functional-programming-for-the-object-oriented-programmer.html | Robert C. Martin | 2012 | Sem aviso de licença no HTML consultado; © implícito do autor do blog | 2026-12-11 |

## 6. Verificação e limites

- As afirmações atribuídas foram conferidas contra os arquivos em `downloads/`, extraídos com
  `pdftotext -layout` (PDF) e `html2text` (HTML) em 2026-12-11.
- Não há tradução literal de trechos longos: as citações em PT-BR são paráfrases marcadas como
  "Fonte diz", salvo citações curtas entre aspas com o original em inglês.
- Onde a fonte não declara licença, dizemos isso explicitamente; licença ausente não é sinônimo de
  domínio público.
- Este índice e os três documentos não alteram `draft/`.
