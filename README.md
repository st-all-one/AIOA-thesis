<div align="center">

# AIOA

**Arquitetura local-first para agentes e produtos universais**

[![License](https://img.shields.io/badge/license-Apache--2.0-009739?style=for-the-badge)](./LICENSE)
[![Tese](https://img.shields.io/badge/tese-00--26-2b3a42?style=for-the-badge)](tese/README.md)
[![Gates](https://img.shields.io/badge/gates-14%2B1-6E56CF?style=for-the-badge)](tese/19-catalogo-de-gates.md)
[![Linguagens](https://img.shields.io/badge/langs-Rust%20%7C%20TS%20%7C%20Go%20%7C%20PHP%20%7C%20Java-DEA584?style=for-the-badge)](tese/exemplos/README.md)
[![LLM](https://img.shields.io/badge/LLM-llms.txt-4B5563?style=for-the-badge)](llms.txt)

</div>

Este repositório contém a tese oficial de uma arquitetura independente de linguagem e framework para
repositórios nos quais agentes de IA trabalham com autonomia e cujo produto precisa nascer utilizável
por quem difere de quem o escreveu. A unidade é o módulo; a verificação é executável; a disciplina é
convertida em invariantes que falham antes do erro.

> A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar —
> **e converte disciplina em invariantes que falham antes do agente errar**. Co-igualmente, constrói
> o produto gerado para quem o usa: pergunta, em cada camada, quem é excluído. O que não pode ser
> observado é contexto; o que não pode ser checado é esperança; o que exclui pessoas não está pronto.

A tese não é um framework nem uma coleção de recomendações. É um contrato de forma: módulo com dono,
token canônico, contrato público, caso de uso com prova colocalizada, derivados gerados, gates em
ordem fixa e uma resposta executada para a pergunta de exclusão em cada camada.

## Os dois pilares

| Pilar | Pergunta central | Mecanismo | Prova |
|---|---|---|---|
| **Otimizado para IA/LLM** | Qual é o custo de contexto por decisão correta? | Token canônico, contrato público, teste colocalizado, `ctx` orçado e erro com `reproduce` | `repo ctx module=X --brief` e `repo verify module=X --strict` |
| **Produto universal por construção** | Quem é excluído por esta decisão, nesta camada, para esta população? | `SemanticNode` no contrato, `semantic` como projeção-base, equivalência entre teclado, ponteiro, voz e CLI | `semantic.contract`, `semantic.exhaustive`, `evidence.semantic` e amostragem com pessoas |

Segurança não é terceiro pilar: é a condição dos dois. A frase normativa é exata — **contrato nomeia
a operação; adaptador valida; sistema de destino autoriza por requisição**. Prompt, documento
recuperado, descritor de ferramenta e saída de modelo são dados; nenhum deles escolhe verbo, destino
ou permissão.

## Propriedades observáveis

Se alguma falta, o resto é prosa:

1. **Módulo autocontido** — um agente sem memória responde entrada, operação, prova, comando e dono.
2. **Um único caminho** — `repo gen|index|ctx|test|verify` cria, lê e prova; derivados nunca são editados à mão.
3. **Verdade mínima** — manifesto, contrato público e teste são a verdade; índice, golden e handoff são derivados com hash.
4. **Falha antes do erro** — invariante observável, gate barato, erro acionável e medição real.
5. **Erro que ensina** — `{code, message, reproduce, hint?, retryable?}`; `stdout` é dado, `stderr` é log.
6. **Universalidade construída** — a resposta sobre exclusão está no contrato e no gerador, não em checklist final.
7. **Confiança construída** — linguagem é dado, efeito é limitado e proveniência é verificável.

Critério de pronto: o agente responde as oito perguntas em no máximo cinco arquivos; `repo verify
module=X --strict` fica verde duas vezes seguidas, com o mesmo golden; cada camada tocada respondeu
quem fica de fora; nenhuma ferramenta aberta existe no registro de funções.

## Comece aqui

```bash
# validar a tese, links, golden e sidecars
bash tese/validar.sh

# reproduzir as medições dos exemplos
cd tese/exemplos && ./medir.sh
```

Não há instalação: este é um repositório de tese, contratos e exemplos executáveis. Para implementar
um sistema sob a tese, comece por [`AGENTS.md`](AGENTS.md) e [`SKILL.md`](SKILL.md). Para entregar o
corpus a um modelo, use [`llms.txt`](llms.txt) ou [`llms-full.txt`](llms-full.txt).

## Mapa do repositório

| Caminho | Papel |
|---|---|
| [`tese/`](tese/README.md) | Tese oficial: capítulos 00–26, contrato dos exemplos, exemplos e validador. |
| [`draft/`](draft/) | Material de trabalho e rascunho. Não é fonte normativa. |
| [`AGENTS.md`](AGENTS.md) | Instruções operacionais para agentes que implementam a tese. |
| [`SKILL.md`](SKILL.md) | Sequência densa de implementação de um sistema sob a tese. |
| [`llms.txt`](llms.txt) | Índice compacto para LLMs. |
| [`llms-full.txt`](llms-full.txt) | Corpus canônico expandido, concatenado a partir de `tese/`. |
| [`LICENSE`](LICENSE) | Apache License 2.0. |

## Leitura recomendada

| Tema | Referência |
|---|---|
| Visão geral e mapa canônico | [`tese/README.md`](tese/README.md) |
| A tese em uma página | [`00-resumo-executivo.md`](tese/00-resumo-executivo.md) |
| Métrica, três custos e teste do agente | [`01-tese.md`](tese/01-tese.md) |
| Doze princípios de forma | [`02-principios.md`](tese/02-principios.md) |
| Módulo, papéis e propriedade | [`03-modelo-de-modulo.md`](tese/03-modelo-de-modulo.md) |
| `MODULE.md`, CLI, golden e gates | [`04-contrato-e-cli.md`](tese/04-contrato-e-cli.md) · [`20-cli-e-operacao.md`](tese/20-cli-e-operacao.md) |
| Ciclo de decisão e ADR ligada ao diff | [`05-ciclo-de-decisao.md`](tese/05-ciclo-de-decisao.md) · [`18-decisoes-registradas.md`](tese/18-decisoes-registradas.md) |
| Universalidade em código, produto e infraestrutura | [`06-universalidade.md`](tese/06-universalidade.md) · [`22-universalidade-em-produto.md`](tese/22-universalidade-em-produto.md) |
| Invariante de confiança e segurança operacional | [`07-confianca.md`](tese/07-confianca.md) · [`23-seguranca-operacional.md`](tese/23-seguranca-operacional.md) |
| Padrões de implementação | [`09`](tese/09-padroes-criacionais.md) · [`10`](tese/10-padroes-estruturais.md) · [`11`](tese/11-padroes-comportamentais.md) · [`12`](tese/12-construcao-como-ast.md) · [`13`](tese/13-despacho-por-dado.md) · [`14`](tese/14-implementacao.md) |
| Catálogo fechado de gates | [`19-catalogo-de-gates.md`](tese/19-catalogo-de-gates.md) |
| Medição de runner e do agente | [`15-medicao.md`](tese/15-medicao.md) · [`21-medicao-do-agente.md`](tese/21-medicao-do-agente.md) |
| O que a tese não prova | [`25-limites-e-verificacao-humana.md`](tese/25-limites-e-verificacao-humana.md) |

## Exemplos

Os exemplos não são apêndice: provam que a decisão sobrevive à troca de linguagem, domínio e meio de
uso. Toda ideia aparece em **Rust, TypeScript, Go, PHP e Java**, sempre na mesma ordem, com o mesmo
comportamento observável.

| Sistema | Domínio | O que prova |
|---|---|---|
| [`01-faturamento`](tese/exemplos/sistemas/01-faturamento/README.md) | Emissão, desconto e cancelamento de nota fiscal | Módulo completo, evento publicado e 14 gates + `secrets.absent`. |
| [`02-pagamentos`](tese/exemplos/sistemas/02-pagamentos/README.md) | Recebimento originado por evento de outro módulo | Fronteira intermodular, idempotência e ausência de PII. |
| [`03-calculo-universal`](tese/exemplos/sistemas/03-calculo-universal/README.md) | Juros compostos com AST selada | Aritmética exata, projeções derivadas, política selada e replay. |

Os exemplos comparativos isolam mecanismos: contrato mínimo, builder root-owned, composite de dados,
despacho por dado, evento e projeção, segredos e golden. A norma está em
[`00-contrato-exemplos.md`](tese/00-contrato-exemplos.md); os resultados brutos em
[`medicoes.jsonl`](tese/exemplos/medicoes.jsonl).

## Limites honestos

A tese reduz custo de encontrar, decidir e provar. Não elimina complexidade de domínio, não autoriza
efeito, não substitui pessoas, não concede selo de universalidade nem prova resistência a ataque real.
Gate verde é forma observada; incorreção de regra de negócio, uso real por populações diversas,
conformidade regulatória e engenharia social continuam sob responsabilidade humana. Quando um achado
muda fronteira, ele volta ao contrato e ao gerador — não para um relatório separado.

## Licença

Licenciado sob **Apache License 2.0**. Uso livre nos termos do arquivo [`LICENSE`](./LICENSE).
