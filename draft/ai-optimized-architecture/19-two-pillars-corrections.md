# 19 — Revisão dos dois pilares: mapa de correção aplicado

Este é o registro auditoriável da revisão disparada por
[`src-universal.md`](../../reference/universal-design/src-universal.md) e pela crítica em
[`04-integracao-na-arquitetura-ai-first.md`](../../reference/universal-design/04-integracao-na-arquitetura-ai-first.md).
Ele é **background**: a síntese operacional continua em `18`; este documento só responde “o que
mudou, por quê e o que ficou de fora”.

## Veredito

A tese estava **correta no mecanismo e errada na fundação**. Otimizava muito bem descoberta,
decisão e verificação para o agente, mas tratava acessibilidade como subsistema separado — seis
camadas, `a11y.capabilities`, projeção paralela, gates e receitas. Isso é disciplina de
acessibilidade, não desenho universal por construção.

A revisão consolidou duas fundações co-iguais:

1. **Otimizado para IA/LLM.** Três princípios norteadores — Descoberta, Decisão, Verificação —
   melhoram o **resultado gerado pelo agente**. Disciplina só vale quando vira sinal observável,
   gate barato, erro acionável e medição antes/depois.
2. **Produto universal por construção.** A base, o caminho, as decisões e o produto gerado buscam
   o desenho universal por construção, nunca por exercício. Em cada camada pergunta-se: *quem é
   excluído por esta decisão, nesta camada, para esta população?*

Universal é horizonte, não selo. Tecnologia assistiva continua necessária; o que se remove é
adaptação imposta por mau design. Nenhum campo `universal.*`, nenhuma projeção `a11y`, nenhuma
fila de seis gates foi criada — isso seria cerimônia.

## Correções aplicadas

| # | Arquivo | Antes | Depois | Severidade |
|---|---|---|---|---|
| C01 | `README.md` | Tese definida só para agentes; “disciplina de forma”; índice de 19 passos | Dois pilares no título e na tese; mapa canônico curto; pergunta de exclusão por camada; `SemanticNode` no glossário | Bloqueador |
| C02 | `01-thesis-and-principles.md` | Métrica mede só custo do agente; “resumo no topo do arquivo”; localidade por diretório | Seção 0 com os dois pilares; teste do agente com sexta pergunta; resumo no `MODULE.md`; papéis declarados, pastas opcionais; universal fora da taxonomia A/B/C | Bloqueador |
| C03 | `02-module-contract.md` | `contracts.* ou api.*` como duas grafias; pastas obrigatórias em trechos; UI como detalhe; nove invariantes locais | Um papel de contrato; flat-first reforçado; UI como produto com semântica no contrato; catálogo operacional unificado em `18` §6; exceção do Pilar 2 | Bloqueador |
| C04 | `04-comparison.md` | Três perguntas; UI detalhe de entrega; `seam` como token extra | Quarta pergunta (exclusão) co-igual; Design Universal na matriz; portas com ADR ligada ao diff; renúncia a meio/idioma/contexto como exceção | Alto |
| C05 | `05-tooling-and-adoption.md` | Nove métricas; `ctx` com pastas; checklist cerimonial; `discipline_coverage` | Três métricas de custo; `ctx` plano por padrão; pergunta de exclusão muda o gerado; módulo pronto sem checklist; fonte única em `06`/`18` | Alto |
| C06 | `06-reflection-invariants.md` | “O restante é disciplina”; catálogo de 64 como se fosse linha de base; INV-20/21 duplicados | Segunda distinção co-igual; catálogo marcado como histórico; INV-20/21 removidos do catálogo; quinta pergunta no corte; tese com os dois pilares | Bloqueador |
| C07 | `18-global-review-and-minimal-core.md` | Cinco propriedades; contrato não julgava o produto gerado; parágrafo duplicado; ponteiro errado para `MODULE.md §4` | Seis propriedades; duas perguntas para todo artefato; `semantic` como base; 14 gates explicitamente insuficientes para provar universalidade; validação humana contínua | Bloqueador |
| C08 | `auy/README.md` | `07` como apêndice; norte só de custo; cinco documentos | Dois pilares; sete documentos; “caminho universal” na ordem de leitura; coluna de exclusão nas tabelas | Alto |
| C09 | `auy/01-filosofia.md` | Métrica como critério único; teste com cinco perguntas | Dois pilares; teste com sete perguntas; A/B/C com exceção do Pilar 2; limites com horizonte e AT necessária | Alto |
| C10 | `auy/02-arquitetura.md` | `api/`, `use-cases/`, `adapters/`, `tests/` obrigatórios; crossing por `api/`; `a11y` ausente; três portas fixas | Papéis obrigatórios e pastas opcionais; crossing pelo papel declarado; `SemanticNode` + `semantic` na AST; três costuras declaradas; CLI para operadores | Bloqueador |
| C11 | `auy/03-contratos.md` | `a11y` não despachada; manifesto sem `owner` estruturado; erro só legível por máquina; 15 gates | `projection ∈ {semantic, json, summary, trace}`; manifesto com `owner`, eventos e invariantes estruturadas; erro textual equivalente; 14 gates + três condicionais | Bloqueador |
| C12 | `auy/04-operacoes.md` | Receitas com passo explícito de acessibilidade | `SemanticNode` nasce com o campo; operação registrada uma vez; teclado/voz/ponteiro/CLI são projeções; pergunta de exclusão no diff | Alto |
| C13 | `auy/05-exemplos.md` | Portabilidade insinuada como universalidade; `a11y` como saída opcional | Portabilidade ≠ universalidade; árvore semântica canônica comparada nas três linguagens; limites explícitos do que a fatia não prova | Alto |
| C14 | `auy/06-rastreabilidade-e-orientacao.md` | “Três projeções” congeladas; verificação só de forma | Quatro projeções com `semantic` como base; verificação das quatro camadas; “semântica na raiz” entre as consolidações | Médio |
| C15 | `auy/07-acessibilidade.md` | Acessibilidade como família de invariantes + projeção `a11y`; seis camadas L0–L5; `a11y.capabilities` | “Caminho universal”; duas propriedades (invariância semântica + equivalência de meios); quatro populações; `SemanticNode`; três gates condicionais; nativo primeiro mantido como propriedade do default | Bloqueador |
| C16 | `auy/{ts,rust,php}/` | `projection ∈ {json, summary, trace}`; nenhuma semântica canônica nos exemplos | `semantic` obrigatória, derivada da AST selada; `json/summary/trace` inalteradas; testes de determinismo e ausência de PII; golden/registros atualizados | Alto |

## O que foi rejeitado como cerimônia

| Ideia sugerida na revisão | Por que não entrou |
|---|---|
| Campos `universal.*`, `audiences`, `plain`/`spoken` no erro | Criariam novo schema e nova checklist; a pergunta de exclusão muda o contrato e o gerador, não o manifesto |
| `discipline_coverage` como métrica | Mede disciplina, não resultado gerado |
| `seam` como token separado | Duplica `adr.linked`; ADR ligada ao diff já prova a costura |
| `module.layout` como novo INV | Duplica `gen.only_path` |
| Seis gates `a11y.*` e `a11y.capabilities` | Transformam universalidade em orçamento declarado e fila de trabalho |
| ADR a cada iteração | Só entra com gatilho C: nova porta, export público ou extração de serviço |
| Seis receitas fixas por módulo | Receita nasce de tarefa repetida e morre quando o gerador a cobre |

## O que ficou sem alteração de fundo

- Os três custos e `tokens por decisão correta`, agora explicitamente a serviço do resultado
  gerado.
- Teste do agente sem memória, ampliado com a pergunta de exclusão.
- Flat-first, papéis obrigatórios e pastas opcionais; nenhum front matter/cabeçalho de papel em
  arquivo de código.
- Papel de contrato público como única superfície exportada; dados com dono; guard de SQL cru.
- `{code,message,reproduce,hint?,retryable?}`, `stdout` = dados, `stderr` = logs, exit codes
  congelados, `EPIPE` → `0`, `failed > 0` nunca verde.
- Golden como snapshot derivado, normalizado e versionado; nunca verdade, nunca em `ctx`.
- `verify.only_gate`, `ctx.always_verifies`, `ctx.bounded`, busca exata antes de semântica,
  `gen.only_path`, fail-loud, `unmatched.error`, passo terminal, nome unificado “registro de
  funções”.
- Monólito modular como linha de base; clássico transitório; microserviço com ADR ligada ao diff.
- Condicionalidade de portas, AST, handoff e memória.
- Teste de remoção de gate e critério de corte, agora com a quinta pergunta sobre exclusão.
- Tecnologia assistiva continua necessária; universalidade é horizonte, não conformidade provada
  uma vez.

## Verificação

Documentação: todos os links internos do repositório resolvem, fences Markdown estão balanceados e
os blocos JSON analisam. Os documentos canônicos e os `auy/*.md` passaram em checagem escopo-local
de links, fences e contagem dos 14 gates de base + 1 condicional; menções a `a11y` restam apenas como
anti-padrão explícito, e não há campo `security.*` nem projeção `security`.

Exemplos executáveis, depois de `semantic` e do gate condicional `secrets.absent`:

| Exemplo | Comandos | Resultado |
|---|---|---|
| TypeScript | `./repo test --all`; `./repo verify module=billing`; `./repo verify --all`; `./repo gen --check` | 15 testes, 15 gates (14 base + `secrets.absent`), 0 falhas; `gen --check` verde |
| Rust | `cargo test`; `cargo run --bin repo -- --json verify module=billing`; `... verify --all`; `... gen --check` | 20 testes, 15 gates (14 base + `secrets.absent`), 0 falhas; `gen --check` verde |
| PHP (Podman) | `bin/repo --json test module=billing module=payments`; `... verify module=billing`; `... gen --check` | 36+5 asserções, 15 gates (14 base + `secrets.absent`), 0 falhas; `gen --check` verde |

Cada exemplo cobre o teste de remoção: com e-mail/token falso injetado em golden, o gate falha com
dica redigida; com ele desligado, os 14 gates de base permanecem verdes.

## Fronteiras honestas

Os exemplos provam a **forma**: uma verdade, `semantic` como base, saídas derivadas, determinismo e
PII barrado. Eles **não** provam universalidade de infraestrutura (custo, jurisdição, resiliência,
operação acessível) nem de produto (fluxos, participação real, interseccionalidade). Isso exige
decisão registrada com população afetada e teste contínuo com pessoas diversas. Nenhum gate e
nenhum selo substitui essa evidência.

## Incorporação da segurança como invariante de confiança

A pesquisa em [`reference/seguranca/`](../../reference/seguranca/README.md) e a norma em
[20-seguranca-por-construcao.md](20-seguranca-por-construcao.md) foram aplicadas sem criar terceiro
pilar. Segurança entrou como condição dos dois existentes: decisão insegura não é decisão correta
para o agente; produto inseguro não é universal, porque exclui quem não pode arcar com erro, fraude,
bloqueio ou recuperação opaca.

| Correção | Antes | Depois |
|---|---|---|
| Fronteira de linguagem | Implícita em `closed.sets` e `unmatched.error` | Explicitada em `README`, `01`, `02`, `auy/01`, `auy/02`, `auy/03`: prompt, documento, descritor, saída e mensagem de par são dados, nunca autoridade |
| Fronteira de efeito | Sandbox, `dry-run` e confirmação existiam como boas práticas | Passaram a ser contrato: nenhuma ferramenta aberta, adaptação valida, destino autoriza, tetos de custo/tempo/ação |
| Fronteira de proveniência | Gerador e golden provavam derivação | Acrescido de hash/commit para artefatos externos, não auto-promoção de saída a memória e protocolo público |
| Segurança utilizável | Fora do contrato de produto | `status` do `SemanticNode` ganha estados de segurança; erro com motivo, `lang`, prazo e `reproduce`; paste/autofill, senha longa e recuperação acessível no default |
| Gate de conteúdo | `gen.only_path` provava origem, não conteúdo | `secrets.absent` entra como condicional com dica redigida e teste de remoção |

Rejeitados: terceiro pilar, `security.*`, projeção `security`, firewall de IA, red-team obrigatório
por módulo, SBOM como planilha, senha com composição/rotação, paste bloqueado e consentimento como
pedágio. Nenhum campo novo foi criado no manifesto; a única adição executável é o gate condicional.

O exemplo `CalcAUY` trazido na sequência foi julgado pelo mesmo critério: é forte em universalidade
(uma AST, quatro projeções, replay com política selada), mas não estava seguro como escrito — salto
literal no código, `calc_token`/`username`/`id` no rastro e `toVerbalA11y()` como projeção paralela.
A leitura canônica está em
[`reference/seguranca/05-exemplo-calc-auy.md`](../../reference/seguranca/05-exemplo-calc-auy.md) e o
recorte em [`20-seguranca-por-construcao.md`](20-seguranca-por-construcao.md) §6.1.
