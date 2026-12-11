# Tese: Arquitetura Local-First para Agentes e Produtos Universais

Esta é a tese oficial: uma forma de construir software cuja unidade é o módulo, cuja verificação é
executável e cujo produto nasce utilizável por quem difere de quem o escreveu.

> A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar —
> **e converte disciplina em invariantes que falham antes do agente errar**. Co-igualmente, constrói
> o produto gerado para quem o usa: pergunta, em cada camada, quem é excluído. O que não pode ser
> observado é contexto; o que não pode ser checado é esperança; o que exclui pessoas não está pronto.
> Texto é dado, efeito é declarado e proveniência é verificável: confiança também é construção, não
> vigilância. Universal é horizonte, nunca selo; tecnologia assistiva continua necessária.

A tese assenta em dois pilares co-iguais. O primeiro otimiza o **resultado gerado pelo agente** por
meio de descoberta, decisão e verificação; a métrica é custo de contexto por decisão correta, não
tamanho bruto de prompt. O segundo exige **produto universal por construção**: em cada camada, a
decisão muda o contrato para quem lê, integra, opera ou usa com tecnologia assistiva. Segurança é a
condição de ambos — linguagem é dado, efeito é declarado e limitado, proveniência é verificável.

## Como ler

| Passada | Arquivos | Objetivo |
|---|---|---|
| Essencial | [00](00-resumo-executivo.md) · [01](01-tese.md) · [02](02-principios.md) | Entender a tese e os princípios de forma |
| Operacional | [03](03-modelo-de-modulo.md) · [04](04-contrato-e-cli.md) · [05](05-ciclo-de-decisao.md) · [06](06-universalidade.md) · [07](07-confianca.md) | Saber construir, provar e julgar um módulo |
| Detalhamento | [08](08-comparacao.md) · [09](09-padroes-criacionais.md) · [10](10-padroes-estruturais.md) · [11](11-padroes-comportamentais.md) · [12](12-construcao-como-ast.md) · [13](13-despacho-por-dado.md) · [14](14-implementacao.md) · [15](15-medicao.md) · [16](16-adocao-e-limites.md) · [17](17-glossario.md) | Comparar, implementar e medir |
| Aprofundamento | [18](18-decisoes-registradas.md) · [19](19-catalogo-de-gates.md) · [20](20-cli-e-operacao.md) · [21](21-medicao-do-agente.md) · [22](22-universalidade-em-produto.md) · [23](23-seguranca-operacional.md) · [24](24-memoria-e-handoff.md) · [25](25-limites-e-verificacao-humana.md) · [26](26-catalogo-historico.md) | Decisões, gates, operação, evidência, limites e rastreabilidade em profundidade |

[Exemplos](exemplos/README.md) não são apêndice: são a forma de provar que a ideia sobrevive à
mudança de linguagem, de domínio e de meio de uso. Todo exemplo aparece em Rust, TypeScript, Go, PHP
e Java; Rust é a referência primária, não a dona da verdade.

## Mapa canônico

| Arquivo | Papel |
|---|---|
| [00-resumo-executivo.md](00-resumo-executivo.md) | A tese em uma página e o critério de pronto |
| [01-tese.md](01-tese.md) | Os dois pilares, os três custos e o teste do agente sem memória |
| [02-principios.md](02-principios.md) | Doze princípios de forma, com a falha que cada um evita |
| [03-modelo-de-modulo.md](03-modelo-de-modulo.md) | Módulo, papéis obrigatórios, fronteiras e propriedade |
| [04-contrato-e-cli.md](04-contrato-e-cli.md) | `MODULE.md`, manifesto, CLI, golden e gates |
| [05-ciclo-de-decisao.md](05-ciclo-de-decisao.md) | Descoberta, decisão, verificação, ADR e teste de remoção |
| [06-universalidade.md](06-universalidade.md) | Desenho universal por construção nas quatro camadas |
| [07-confianca.md](07-confianca.md) | Invariante de confiança e segurança utilizável |
| [08-comparacao.md](08-comparacao.md) | Comparação detalhada com abordagens estabelecidas |
| [09-padroes-criacionais.md](09-padroes-criacionais.md) | Criação com dono, sem builder solto |
| [10-padroes-estruturais.md](10-padroes-estruturais.md) | Composição de dados e fronteiras de contrato |
| [11-padroes-comportamentais.md](11-padroes-comportamentais.md) | Comando, evento, política e percurso exaustivo |
| [12-construcao-como-ast.md](12-construcao-como-ast.md) | Uma verdade estruturada, várias projeções |
| [13-despacho-por-dado.md](13-despacho-por-dado.md) | Registro de funções, fail-loud e eventos declarados |
| [14-implementacao.md](14-implementacao.md) | Detalhes executáveis: erro, portas, dados, golden |
| [15-medicao.md](15-medicao.md) | O que medir, como medir e o que não medir |
| [16-adocao-e-limites.md](16-adocao-e-limites.md) | Fases, decisões condicionais e limites honestos |
| [17-glossario.md](17-glossario.md) | Vocabulário canônico |
| [18-decisoes-registradas.md](18-decisoes-registradas.md) | Decisões com gatilho, alternativas, custo, consequência e comando de prova |
| [19-catalogo-de-gates.md](19-catalogo-de-gates.md) | Catálogo completo dos gates de base e condicionais |
| [20-cli-e-operacao.md](20-cli-e-operacao.md) | Matriz de aceite por verbo, envelopes, lotes e operação |
| [21-medicao-do-agente.md](21-medicao-do-agente.md) | Instrumento para tokens por decisão correta e sinais componentes |
| [22-universalidade-em-produto.md](22-universalidade-em-produto.md) | Semântica, meios, adaptação reversível e amostragem com pessoas |
| [23-seguranca-operacional.md](23-seguranca-operacional.md) | Ameaça, efeito, autenticação, detecção e plano adversarial |
| [24-memoria-e-handoff.md](24-memoria-e-handoff.md) | Memória condicional, proposta→aceite e retomada byte-estável |
| [25-limites-e-verificacao-humana.md](25-limites-e-verificacao-humana.md) | O que a tese não prova e como a verificação humana volta ao diff |
| [26-catalogo-historico.md](26-catalogo-historico.md) | Catálogo histórico INV-01…INV-64 e reclassificações A/B/C como rastreabilidade |

## Propriedades observáveis

Se alguma falta, o resto é prosa:

1. **Módulo autocontido** — um agente sem memória responde entrada, operação, prova, comando e dono.
2. **Um único caminho** — `repo gen|index|ctx|test|verify` cria, lê e prova.
3. **Verdade mínima** — manifesto, contrato público e teste são a verdade; índice, golden e handoff
   são derivados com hash.
4. **Falha antes do erro** — invariante observável, gate barato, erro acionável, medição real.
5. **Erro que ensina** — `{code, message, reproduce, hint?, retryable?}`; `stdout` é dado, `stderr`
   é log.
6. **Produto universal por construção** — a resposta sobre exclusão está no contrato e no gerador.
7. **Confiança por construção** — linguagem é dado, efeito é limitado, proveniência é verificável.

Nenhuma propriedade é selo. A tese não elimina complexidade de domínio, não substitui revisão de
efeito consequente, não garante segurança sem permissões mínimas e não dispensa tecnologia
assistiva. Ela remove a necessidade de adaptar o que deveria ter nascido utilizável.

## Estado final

55 documentos Markdown (54 capítulos numerados e README), 6 exemplos comparativos, 3 sistemas completos em 5 linguagens e 15
implementações executáveis. Cada implementação roda `./run.sh all`, `./run.sh verify` e
`./run.sh measure` com 14 gates de linha de base mais `secrets.absent` quando há CLI e golden.

Verificação reproduzível:

```bash
bash tese/validar.sh
cd tese/exemplos && ./medir.sh
```

Os resultados brutos estão em [`exemplos/medicoes.jsonl`](exemplos/medicoes.jsonl) e a leitura
comparativa em [`15-medicao.md`](15-medicao.md). Nenhum número foi estimado; diferenças de tempo
entre Rust/TypeScript nativos e Go/PHP/Java em contêiner são declaradas pelo campo `runner`.

Cada golden tem um sidecar `golden/<nome>.meta.json` gerado pelo mesmo `repo gen`. Ele registra
`format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker` e
`golden_sha256` sem alterar o payload nem entrar em `ctx`; `validar.sh` confere o par completo.

O catálogo histórico em [26](26-catalogo-historico.md) é rastreabilidade: nenhum ID lá entra em
`verify` sem constar antes na matriz de [19](19-catalogo-de-gates.md).
