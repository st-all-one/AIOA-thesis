# 14 — Implementação

A implementação é a parte da tese que o agente executa e o gate verifica. Nenhum item deste capítulo
depende de disciplina oral: cada um vira schema, comando, erro estruturado ou arquivo gerado.
A norma dos exemplos, incluindo a superfície `run.sh` e os gates, está em
[00-contrato-exemplos.md](00-contrato-exemplos.md); a superfície viva está em
[exemplos/README.md](exemplos/README.md).

## 1. Erro estruturado e códigos de saída

Todo erro devolvido ao chamador tem o mesmo envelope: `code`, `message`, `reproduce`, `hint?` e
`retryable?`. `reproduce` é obrigatório e contém um comando que existe; `hint` dá a próxima ação sem
repetir o valor sensível; `retryable` é explícito. Com `--json`, `stdout` contém apenas
`{success, command, data?, error, warnings?}`; `stderr` é log.

| Código | Significado |
|---|---|
| `2` | Entrada inválida |
| `3` | Recurso não encontrado |
| `4` | Conflito de estado |
| `5` | Falha de I/O |
| `6` | Timeout |
| `7` | Configuração inválida |
| `8` | Schema inválido |
| `70` | Erro interno |

Enum e flag de lista são conjuntos fechados: valor inválido devolve as opções válidas e uma sugestão. Lista
aceita repetição ou vírgula; forma por espaço não existe. Varredura global exige `--all`. `EPIPE`
termina com `0`. A saída longa é orçada e declara `included`, `dropped` e `reason`; `--brief` é o
padrão e reduz custo de contexto sem remover informação necessária para teclado, leitor de tela ou
escala de texto. A prova comparativa está em
[01-contrato-minimo.md](exemplos/comparativos/01-contrato-minimo.md).

## 2. Tipos, schemas e fronteiras de dados

| Elemento | Regra |
|---|---|
| Contrato público | Papel declarado no manifesto; define entrada, saída, erro e fronteira de confiança. |
| Tipos e schemas | Toda entrada externa é validada antes do caso de uso; erro de schema usa código `8`. |
| Número exato | Valor monetário e taxa usam representação exata; nenhum ponto flutuante cruza a fronteira. |
| Nomes canônicos | Um token por conceito, único por par `(módulo, token)`; alias não declarado falha com o nome correto. |
| Fronteira de dados | `boundary.data` proíbe dado de um módulo dentro do papel de outro; `boundary.imports` restringe importações ao contrato público. |
| PII | Ator, credencial e identificador pessoal ficam fora de golden, `ctx`, telemetria e projeções públicas. |

O contrato responde quem é excluído naquela camada antes de fechar o diff. A resposta muda o
contrato e o gerador; não vira relatório nem campo extra de metadado.

## 3. Composition root e portas injetadas

O composition root é o único ponto que conhece implementações concretas. Nenhum `new`, `resolve` ou
`Instance()` aparece em caso de uso. O root escolhe adaptadores a partir de configuração declarada e
injeta colaboradores prontos.

Relógio, id e aleatoriedade são portas obrigatórias: sem elas, golden e trilha mudam entre execuções.
A costura intermodular é porta pela mesma razão — troca, fake ou falha controlada. Persistência e
telemetria **não** são portas por padrão; entram com costura nomeada, ADR ligada ao diff e fake
testável. A frase canônica é: relógio/id e costura intermodular são portas; persistência e
telemetria só com justificativa. A configuração fornece valores, não serviços com estado oculto.

## 4. Persistência, migrações e efeito consequente

Persistência é detalhe interno até que exista troca real de store, necessidade de fake ou falha que
o caso de uso precise simular. Quando entra, a ADR registra o gatilho, as alternativas descartadas,
o dono da costura e a consequência para integração e operação. A mesma regra vale para telemetria e
para a adoção de fila, cache ou broker.

Migrações são operações nomeadas, versionadas e reversíveis por declaração: esquema antigo é lido
pelo adaptador até que a migração seja concluída; nenhuma migração acontece como efeito colateral de
leitura. Toda operação consequente tem nome explícito e `dry-run` com diff antes da confirmação. O
destino autoriza; a descrição de ferramenta, o prompt e a saída de modelo são dados.

## 5. Golden, derivação e determinismo

Golden é snapshot **derivado**, não verdade. Cada arquivo é pequeno, normalizado e versionado pelo
schema do contrato: nenhum timestamp gerado, id gerado, caminho absoluto, ator, e-mail ou segredo.
Ator em golden aparece só como rótulo curto fixo sob política selada (`actorHash`), nunca como
identidade, e-mail ou identificador pessoal; `event_id` é hash canônico determinístico, não dado de
pessoa. Saída grande vira `sha256` mais seed e fixture mínima, sem corpo integral. Golden nunca
entra no `ctx`; diverge só com mudança intencional de contrato, acompanhada de ADR ligada ao diff.
A prova está em [06-segredos-e-golden.md](exemplos/comparativos/06-segredos-e-golden.md).

Cada `golden/<módulo>/<verbo>.json` tem um sidecar `golden/<módulo>/<verbo>.meta.json`, gerado pelo
mesmo `repo gen`, com exatamente oito chaves nesta ordem: `format`, `generator`, `module`, `verb`,
`contract_schema`, `input_fingerprint`, `marker` e `golden_sha256`. Para eventos, `contract_schema`
é `event/1`; para cálculo e contratos de caso de uso, `contract/1`. `format` é `golden.meta/1`.
`generator` e `marker` são literais fixos (`repo gen` e `@generated by repo gen — do not edit`).
`input_fingerprint` é `sha256:` mais 64 hex minúsculos calculados sobre `module|verb|contract_schema`;
não contém valor cru de input, argv, caminho, ator, timestamp ou segredo. `golden_sha256` é o hash
real do `.json` correspondente. O sidecar não é conteúdo do golden, não entra em `ctx`, nunca é lido
como verdade, é excluído de `source_lines` e de diff de golden. `repo gen --check` compara os bytes
dos dois arquivos e `gen.only_path` falha se o sidecar estiver ausente, divergente ou editado à mão.

| Gate | Função |
|---|---|
| `gen.only_path` | Fiscaliza arquivos gerados e exige o par `.json` + `.meta.json` íntegro; nenhum derivado é editado à mão e nenhum gerado fica fora do caminho canônico. |
| `index.fresh` | Compara índice gerado com manifestos, contratos e comandos; índice desatualizado falha o gate. |
| `determinism.injected` | Falha quando `now()`, id aleatório ou aleatoriedade aparecem no caso de uso. |
| `secrets.absent` | Condicional quando há CLI e golden; cobre o par `.json` + `.meta.json` e falha com conteúdo sensível sem repetir o valor na dica. |

Determinismo é propriedade observável: duas execuções com os mesmos inputs e as mesmas portas
produzem o mesmo golden e a mesma assinatura de trilha. O `run.sh` de cada implementação expõe
`all`, `test`, `verify`, `demo`, `golden` e `measure`, com `stdout` como dado e `stderr` como log.

## 6. Gates, verificação e remoção

`repo verify module=X` é o único sinal de pronto. A verificação acumula falhas em vez de parar na
primeira, registra tempo por gate e devolve arquivo, linha, código e hint acionável. Um teste que
passa fora dele é informação, não pronto. Comando citado no manifesto que não resolve falha o gate.

| Momento | Ação |
|---|---|
| Implementação | Escrever o caso de uso e o teste colocalizado antes de tocar no adaptador. |
| Verificação | Rodar `repo verify module=X` duas vezes seguidas; nenhuma flake é aceita. |
| Crítica do gate | Desligar um gate em um run isolado e comparar diff, erro e custo de contexto. |
| Decisão | Se a remoção não muda nada, o gate sai; se muda, o gate entra no contrato com ADR quando necessário. |

O teste de remoção é o que impede cerimônia. A especificação do ciclo está em
[05-ciclo-de-decisao.md](05-ciclo-de-decisao.md); a consequência para a adoção, em
[16-adocao-e-limites.md](16-adocao-e-limites.md).

---

[13 — Despacho por dado](13-despacho-por-dado.md) · [15 — Medição](15-medicao.md) · [16 — Adoção e limites](16-adocao-e-limites.md)
