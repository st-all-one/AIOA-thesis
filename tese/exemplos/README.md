# Exemplos oficiais

Exemplo aqui não é ilustração nem apêndice. É a prova de que uma decisão da tese sobrevive à
troca de linguagem, de domínio e de meio de uso. Nenhuma ideia é apresentada em uma única linguagem:
todo exemplo aparece em **Rust, TypeScript, Go, PHP e Java**, sempre na mesma ordem, com o mesmo
comportamento observável e o mesmo contrato.

A norma completa está em [`00-contrato-exemplos.md`](../00-contrato-exemplos.md). A medição é
executada por [`medir.sh`](medir.sh) e registrada em [`medicoes.jsonl`](medicoes.jsonl), gerado por
execução real — nunca estimado.

## Exemplos comparativos

| Arquivo | Mecanismo provado |
|---|---|
| [01-contrato-minimo.md](comparativos/01-contrato-minimo.md) | Conjunto fechado, erro estruturado, operação nomeada |
| [02-builder-raiz.md](comparativos/02-builder-raiz.md) | Construção owned pela raiz, total derivado |
| [03-composite-de-dados.md](comparativos/03-composite-de-dados.md) | `SemanticNode` com alternativa, uma verdade estruturada |
| [04-despacho-por-dado.md](comparativos/04-despacho-por-dado.md) | Registro de funções e `unmatched.error` |
| [05-evento-e-projecao.md](comparativos/05-evento-e-projecao.md) | Evento declarado e projeção derivada |
| [06-segredos-e-golden.md](comparativos/06-segredos-e-golden.md) | Golden normalizado e gate de conteúdo |

## Sistemas completos

| Sistema | Domínio | O que prova |
|---|---|---|
| [01-faturamento](sistemas/01-faturamento/README.md) | Emissão, desconto e cancelamento de nota fiscal | Módulo completo, evento publicado, 14 gates + `secrets.absent` |
| [02-pagamentos](sistemas/02-pagamentos/README.md) | Recebimento originado por evento de outro módulo | Fronteira intermodular, idempotência, ausência de PII |
| [03-calculo-universal](sistemas/03-calculo-universal/README.md) | Juros compostos com AST selada | Aritmética exata, quatro projeções, política selada e replay |

Cada sistema contém cinco implementações executáveis, cada uma com `MODULE.md`, contrato público,
casos de uso nomeados por verbo, testes colocalizados, adaptador de mundo, composition root,
golden normalizado e `run.sh`. Cada `golden/<verb>.json` tem um sidecar
`golden/<verb>.meta.json`, derivado do mesmo `repo gen`; ferramentas de repo descobrem a origem do
golden pelo sidecar sem tocar no payload, ler o sidecar como verdade ou incluí-lo em `ctx`.
O contrato de `run.sh` é fixo:

```text
./run.sh all       # testes + verificação + demonstração
./run.sh test      # testes do módulo
./run.sh verify    # envelope JSON com status e gates
./run.sh demo      # projeção semantic canônica
./run.sh golden    # imprime só o payload normalizado, nunca o sidecar
./run.sh measure   # envelope de medição
```

Para reproduzir todas as medições:

```bash
cd tese/exemplos
./medir.sh
```

O agregador acrescenta `source_lines` e `module_bytes` ao JSON de cada `run.sh measure` e grava
`medicoes.jsonl`. Linguagens nativas (Rust, TypeScript) e linguagens executadas em contêiner com
imagem fixada (Go, PHP, Java) são distinguidas pelo campo `runner`. Nenhuma comparação ignora essa
diferença.

## Regra de leitura

Compare o **contrato**, não a sintaxe. A sintaxe é o custo que cada linguagem cobra; o contrato é o
que a tese exige. Quando uma linguagem torna uma fronteira grátis no tipo e outra exige disciplina,
a tabela comparativa diz isso explicitamente — sem transformar preferência estética em verdade
arquitetural.
