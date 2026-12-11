# Exemplos comparativos

Exemplo comparativo não é anexo: é a forma de provar que a ideia sobrevive à mudança de linguagem. Um contrato que só se sustenta em Rust é preferência de sintaxe; um contrato que imprime o mesmo JSON em Rust, TypeScript, Go, PHP e Java é decisão de projeto.

## Índice

| # | Cenário | Prova |
|---|---|---|
| 01 | [Contrato mínimo](01-contrato-minimo.md) | Erro estruturado com `options`, `reproduce` e `hint` reduz as voltas de dois para um. |
| 02 | [Builder root-owned](02-builder-raiz.md) | `build()` valida, deriva o total, congela o objeto e bloqueia o construtor solto. |
| 03 | [Composite de dados](03-composite-de-dados.md) | `SemanticNode` selado, `walk()` único e registro `semantic|json|summary` com erro para `kind` desconhecido. |
| 04 | [Despacho por dado](04-despacho-por-dado.md) | A tabela de operações decide o ramo; id desconhecido falha alto. |
| 05 | [Evento e projeção](05-evento-e-projecao.md) | Um evento com `event/1` alimenta duas projeções sem duplicar efeito. |
| 06 | [Segredos e golden](06-segredos-e-golden.md) | O golden fica limpo e a dica do gate não repete o valor injetado. |

## Mecanismo e custo

| mecanismo | erro evitado | voltas evitadas | comando de prova |
|---|---|---:|---|
| erro estruturado com `options`, `reproduce` e `hint` em [01](01-contrato-minimo.md) | chute de opção e exceção sem próxima ação | 1 | `cmp` das cinco linhas JSON com a linha canônica de 01 |
| builder possuído pela raiz com `build()` validado em [02](02-builder-raiz.md) | estado inválido cruza a fronteira e total confiado ao chamador | 1 | `cmp` das cinco linhas JSON com a linha canônica de 02 |
| composite selado com `walk()` único e projeções registradas em [03](03-composite-de-dados.md) | projeção que reconstrói a regra e nó desconhecido aceito silenciosamente | 1 | `cmp` das cinco linhas JSON com a linha canônica de 03 |

`voltas evitadas` é a diferença observável entre a forma ingênua e a forma contratada no mesmo cenário, não uma medição de produto. Cada linha compara execuções do exemplo isolado.

## Execução

Rust: `rustc --edition 2021 main.rs -o prog && ./prog`. TypeScript: `node --experimental-strip-types exemplo.ts`. Go: `podman run --rm -v "$PWD:/work:Z" -w /work docker.io/library/golang:1.25 go run .`, com `go.mod` no diretório. PHP: `podman run --rm -v "$PWD:/work:Z" -w /work --entrypoint php docker.io/concordia/php-fpm:local main.php`. Java: `podman run --rm -v "$PWD:/work:Z" -w /work docker.io/library/eclipse-temurin:25-jdk sh -c 'javac Main.java && java Main'`. O sufixo `:Z` relabela o volume para SELinux; sem ele, o contêiner não lê o diretório montado.

Cada cenário imprime uma única linha JSON. A comparação usa a saída exata, sem reordenação de chaves: quando duas linguagens divergem, o contrato ainda não está provado.

## Limite

Comparativo prova mecanismo isolado, não produto universal. Nenhum dos exemplos desta pasta estabelece sozinho adoção, ganho de desempenho, segurança de fronteira em produção ou correção de um sistema completo. Para isso valem o sistema completo, os gates, o golden e a medição com o mesmo contrato; aqui a pergunta é apenas se a mesma decisão imprime a mesma linha nas cinco linguagens.
