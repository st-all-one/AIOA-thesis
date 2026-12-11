# Arquitetura AI-Otimizada e Universal por Construção

Proposta **independente de linguagem e de framework** para organizar repositórios nos quais agentes
de IA trabalham com autonomia, mínimo de contexto e máximo de resultado — e nos quais o resultado
gerado é utilizável por pessoas em diversidade, desde o código-fonte até o produto final.

> Este diretório é autônomo. Não depende de PHP, Laravel, TypeScript, Go, Python ou de qualquer
> projeto específico. Os exemplos são ilustrativos; os princípios são a proposta.
> **Os dois pilares são co-iguais: otimizar o agente não autoriza excluir pessoas.**

## Os dois pilares

### 1. Otimizado para IA/LLM

A métrica não é o tamanho bruto do prompt, mas **tokens por decisão correta**. Contexto pequeno e
ambíguo é falso barato: o agente economiza na leitura e gasta mais voltando, corrigindo e pedindo
confirmação. A arquitetura ótima torna o próximo passo correto o mais barato de **descobrir,
executar e provar**.

| Princípio norteador | Pergunta | Falha que evita |
|---|---|---|
| **Descoberta** | Onde está? | Agente varre o repositório para achar uma feature |
| **Decisão** | Qual é o jeito certo? | Duas formas corretas; o agente escolhe a errada |
| **Verificação** | Como sei que ficou certo? | Gate fraco; humano precisa revisar o que deveria ser automático |

Regra de ouro: **se remover o gate por um run não muda o diff nem o custo, o gate é cerimônia.**
Disciplina só vira vantagem quando é observável, executável e cobrada por um erro que ensina.

### 2. Produto universal por construção

O mesmo resultado é julgado por uma segunda pergunta, situada por camada: **quem é excluído por
esta decisão, nesta camada, para esta população?**

| Camada | População | Decisão que precisa ser julgada |
|---|---|---|
| Código-fonte | Desenvolvedores e mantenedores | Nomes, erros, logs, docs, idioma, ferramentas |
| Implementação | Integradores, times de plataforma e, indiretamente, pessoas usuárias | Meios de entrada/saída, i18n, degradação, performance |
| Infraestrutura | Operadores, SREs e sociedade | Custo, jurisdição, resiliência, operação acessível, sustentabilidade |
| Produto final | Usuários finais em diversidade | Mesmo fluxo, vários caminhos, sem “modo para deficientes” |

Universal é **horizonte construído, não selo nem etapa final**. Tecnologia assistiva continua
necessária; o que a arquitetura remove é a necessidade de adaptação imposta por mau design. A
universalidade não entra como checklist, campo extra no manifesto, projeção `a11y` paralela nem
fila de tarefas: entra no contrato, no gerador e no produto gerado.

### Invariante transversal: confiança

Segurança não é terceiro pilar: é condição dos dois. Entra em toda camada como três fronteiras —
**linguagem** (prompt, documento recuperado, descritor de ferramenta e saída de modelo são dados,
não autoridade), **efeito** (nenhuma ferramenta aberta; validação no adaptador; `dry-run` e
confirmação para consequência) e **proveniência** (dependências e prompts fixados por hash/commit;
saída de um run nunca vira memória confiável automaticamente). O protocolo injetado é público, não
é segredo nem controle de autorização.

Regra canônica: [20-seguranca-por-construcao.md](20-seguranca-por-construcao.md). Pesquisa:
[reference/seguranca/](../../reference/seguranca/README.md).

Referencial: [`src-universal.md`](../../reference/universal-design/src-universal.md) e
[integração crítica](../../reference/universal-design/04-integracao-na-arquitetura-ai-first.md).

## O que é proposto

Uma **Arquitetura Local-First para Agentes e para quem os usa**:

- cada módulo tem um único `MODULE.md` (front matter curto + prosa curta); papéis obrigatórios são
  contrato, caso de uso, mundo e prova, com layout plano por padrão;
- o papel de contrato público é a única superfície exportada; metadados não vivem em cabeçalho de
  arquivo de código;
- o dado com significado carrega semântica mínima (`id`, nome, natureza, valor, idioma, estado e
  alternativa quando houver mídia); a projeção `semantic` é a base das demais;
- toda operação relevante tem comando determinístico e feedback rápido;
- a superfície de cada módulo cabe em uma janela de contexto;
- a verificação é automática, determinística e barata;
- a pergunta de exclusão é respondida na construção, não em relatório final.

Não é uma nova linguagem, nem um framework. É uma forma de construir: localidade, nome único,
contrato, comando, prova — e, no mesmo gesto, um produto que não depende de adaptação posterior
para ser usado.

## Síntese operacional

[18-global-review-and-minimal-core.md](18-global-review-and-minimal-core.md) é a **síntese
canônica**: seis propriedades observáveis, implementação de referência, 14 invariantes de linha de
base e corte explícito de overengineering. Um `MODULE.md` por módulo, papéis obrigatórios em layout
plano, nenhum metadado em arquivo de código; `golden/<module>/<verb>.json` é snapshot derivado,
normalizado e versionado do contrato — nunca verdade, nunca carregado em `ctx`.

Os gates provam falha antes do erro do agente. **Nenhum gate prova universalidade**: ela é
construída no contrato, no gerador e no produto; validação com pessoas diversas é contínua, manual
e não vira selo. Classificação A/B/C e catálogo histórico de invariantes têm fonte única em
[06-reflection-invariants.md](06-reflection-invariants.md).

## Mapa canônico

| Arquivo | Papel |
|---|---|
| [01-thesis-and-principles.md](01-thesis-and-principles.md) | Os dois pilares, os três custos, o teste do agente e os 12 princípios de forma |
| [02-module-contract.md](02-module-contract.md) | Anatomia do módulo, `MODULE.md`, papéis, fronteiras e índice |
| [05-tooling-and-adoption.md](05-tooling-and-adoption.md) | CLI, métricas de custo, armadilhas e adoção |
| [06-reflection-invariants.md](06-reflection-invariants.md) | Fonte única da taxonomia A/B/C e do catálogo histórico |
| [18-global-review-and-minimal-core.md](18-global-review-and-minimal-core.md) | Síntese operacional e linha de base |
| [auy/](auy/README.md) | Conhecimento digerido, caminho universal e uma referência executável por linguagem |
| [19-two-pillars-corrections.md](19-two-pillars-corrections.md) | Registro auditoriável da revisão ponto a ponto e do que foi corrigido |
| [20-seguranca-por-construcao.md](20-seguranca-por-construcao.md) | Invariante de confiança: linguagem, efeito e proveniência; gate condicional `secrets.absent` |

Comece por `18` §2–§6. Leia `01` e `02` quando precisar do porquê e do contrato. Documentos
`03`, `04`, `08`–`17` são exploração/background: entram no pacote de contexto só por referência
explícita de uma decisão.

## Estado do corpus

As correções de contrato registradas em
[`09-sintese-de-incorporacao.md`](../../reference/analise-por-referencia/09-sintese-de-incorporacao.md)
foram aplicadas. A revisão dos dois pilares está registrada em
[19-two-pillars-corrections.md](19-two-pillars-corrections.md); pendências de exemplo seguem
marcadas como tal, não como verdade de gate. Monólito modular é a linha de base; clássico é MVP
transitório; microserviço é exceção com ADR ligada ao diff.
A incorporação da segurança como invariante de confiança está registrada em
[20-seguranca-por-construcao.md](20-seguranca-por-construcao.md) e na pesquisa em
[reference/seguranca/](../../reference/seguranca/README.md): nenhum pilar novo, nenhuma projeção
`security` e nenhum checklist — três fronteiras no contrato, no gerador e no produto.

## Definições de trabalho

| Termo | Sentido aqui |
|---|---|
| **Módulo** | Unidade de trabalho, contexto e paralelismo. Um diretório com contrato. |
| **Contrato** | Superfície pública do módulo: o que outros podem usar e o que o módulo promete. |
| **Papel** | Responsabilidade declarada no manifesto/índice; a pasta é hospedagem opcional. |
| **Pacote de contexto** | Conjunto mínimo de arquivos, docs e comandos necessários para uma tarefa. |
| **Caminho de ouro** | Única forma canônica de fazer cada tipo de mudança, preferencialmente gerada. |
| **Porta** | Interface na borda, moldada na linguagem do módulo, para algo externo ou variável. |
| **Adaptador** | Implementação concreta que traduz o mundo externo para a porta. |
| **Índice** | Mapa gerado de módulos, contratos, símbolos, tabelas, rotas e comandos. |
| **SemanticNode** | Contrato mínimo de um nó com significado: `id`, `name`, `nature`, `value`, `lang`, `status?`, `alternative?`. |
| **Exclusão** | Quem não consegue usar o resultado por causa de uma decisão; pergunta obrigatória em toda decisão de forma. |
| **Universal por construção** | Propriedade do contrato, do gerador e do produto gerado; não é auditoria, checklist ou tecnologia assistiva dispensável. |
| **Invariante de confiança** | Propriedade transversal: linguagem é dado, efeito é declarado e limitado, proveniência é verificável |
| **Fronteira de linguagem** | Texto rico nunca define operação nem autoridade; apenas contrato declarado e registro de funções |
| **Fronteira de efeito** | Nenhuma ferramenta aberta; adaptador valida; `dry-run` e confirmação para efeito consequente |
| **Fronteira de proveniência** | Hash/commit fixado; saída de run não promovida a memória; protocolo público |
| **Verificação** | Checagem executável: teste, tipo, lint, regra de arquitetura ou golden derivado do contrato. |
| **Raio de explosão** | Quantos arquivos/sistemas uma mudança pode afetar. |

## Frase-síntese

> A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar —
> **e converte disciplina em invariantes que falham antes do agente errar**. Co-igualmente, constrói
> o produto gerado para quem o usa: pergunta, em cada camada, quem é excluído. O que não pode ser
> observado é contexto; o que não pode ser checado é esperança; o que exclui pessoas não está pronto.
> Texto é dado, efeito é declarado e proveniência é verificável: confiança também é construção, não
> vigilância. Universal é horizonte, nunca selo; tecnologia assistiva continua necessária.
