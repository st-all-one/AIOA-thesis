# 15 — Medição

Medição existe para responder se a arquitetura tornou o próximo passo correto mais barato de
descobrir, executar e provar. Nenhum número publicado nesta tese é estimado ou autorrelatado: cada
valor em [`medicoes.jsonl`](exemplos/medicoes.jsonl) vem de uma execução registrada por
[`medir.sh`](exemplos/medir.sh) sobre as implementações em [`exemplos/README.md`](exemplos/README.md).
O agregador falha se um `measure` devolver `status` diferente de `pass`, `tests` igual a zero,
`gates` abaixo de 14 ou um literal detectável em `tests`, `assertions` ou `gates`.

## 1. Métricas de custo

| Custo | Pergunta | Sinal observável | Como medir |
|---|---|---|---|
| Descoberta | Onde está a resposta? | Número de arquivos abertos antes de responder entrada, operação, prova, comando e dono | Teste do agente sem memória com `ctx` limitado; contagem de arquivos do pacote de contexto |
| Decisão | Qual é o jeito certo aqui? | Voltas após erro, opções conflitantes escolhidas, tempo até o comando correto | Execuções controladas da mesma tarefa com e sem o contrato; erros com `reproduce` que reduzem voltas |
| Verificação | Como sei que ficou certo? | Tempo até o gate, número de execuções até verde estável, diffs de golden intencionais | `run.sh test`, `run.sh verify` e `run.sh golden` dentro do runner; duas execuções seguidas sem flake |

A razão completa é **tokens por decisão correta**: custo de contexto dividido por decisões corretas
no mesmo conjunto de tarefas. `medicoes.jsonl` mede apenas sinais componentes — bytes de contrato,
tempo de verificação e contagens derivadas do runner — e não contém tokens nem taxa de acerto;
por isso não sustenta sozinho a razão. A métrica-modelo exige instrumento de agente separado, com
custo de contexto e decisões corretas registrados no mesmo conjunto de tarefas
([21 — Medição do agente](21-medicao-do-agente.md)). Um pacote maior com o contrato certo pode ser
mais barato que um pacote curto ambíguo que exige três correções. O resultado gerado continua sendo
julgado por quem lê, integra, opera e usa o produto com tecnologia assistiva.

## 2. O que medir

| Dimensão | Unidade | Origem |
|---|---|---|
| Linhas de código | `source_lines`: linhas não vazias de `.rs`, `.ts`, `.go`, `.php` e `.java`, exceto diretórios de build e golden | Agregador sobre a implementação real |
| Bytes de contrato | `module_bytes`: `wc -c` de `MODULE.md` | Agregador |
| Tempo | `elapsed_ms`: teste + verificação + golden dentro do runner | `run.sh measure` de cada implementação |
| Runner | `runner`: `native` ou `podman`; quando há contêiner, o custo de iniciá-lo entra em `elapsed_ms` | `run.sh measure` |
| Gates | `gates`: quantidade de entradas com `status` no envelope de `verify` — 14 de linha de base e `secrets.absent` quando há CLI e golden | `run.sh measure` conta as entradas de `verify` |
| Testes e asserções | `tests` derivado da saída do runner de testes; `assertions` derivado de saída estruturada ou de contagem determinística de chamadas de asserção nas fontes de teste | `run.sh measure` |
| Golden | `golden_sha256`: hash do snapshot normalizado | `run.sh measure` |
| Semântica | Igualdade da projeção `semantic` entre as cinco linguagens para o mesmo contrato | `run.sh demo` comparado entre implementações |
| Estado | `status`: `pass` ou `fail` | `run.sh measure` |

Toda linha publicada traz `system`, `language`, `status`, `tests`, `assertions`, `gates`,
`golden_sha256`, `elapsed_ms`, `runner`, `source_lines` e `module_bytes`. `tests` vem de `cargo test`,
`node --test`, `go test -json|-v` ou do runner de PHP/Java; `assertions` vem da saída estruturada
quando o runner a expõe e, nos demais casos, de `grep` determinístico sobre as fontes de teste.
`gates` é contado no envelope de `verify`, não fixado por literais em `run.sh`. `golden_sha256` vem
do snapshot canônico e `elapsed_ms` mede teste, verificação e golden na mesma execução. Comparações
entre linguagens nativas e em contêiner declaram o runner; nenhuma diferença de inicialização é
atribuída à linguagem.

## 3. O que não medir

| Não medir | Razão |
|---|---|
| Tamanho bruto de prompt como proxy de qualidade | Um prompt curto e ambíguo exige mais rodadas que um prompt longo com contrato e teste certos. |
| Número escrito à mão em `run.sh` | Não é evidência de execução; o agregador o rejeita e a tese o descarta. |
| Cobertura como prova de universalidade | Cobertura não pergunta quem é excluído nem substitui uso com tecnologia assistiva. |
| Gate verde sem teste de remoção | Gate que não muda diff ou custo é cerimônia. |
| Autorrelato de ganho de produtividade | Não é observável, não reproduz e não entra na tese. |
| Benchmark isolado fora do runner | Não reflete teste, verificação e golden juntos; muda a base de comparação. |
| Números de uma execução anterior reutilizados em outro capítulo | A tese exige execução real registrada pelo agregador. |

A medição não concede selo de universalidade nem de segurança. Ela informa decisão; a pergunta de
exclusão e as fronteiras de confiança são respondidas no contrato.

## 4. Reprodução

```bash
cd tese/exemplos
./medir.sh
```

O agregador limpa `medicoes.jsonl`, executa `./run.sh measure` em cada uma das cinco linguagens de
cada sistema, valida JSON, `status=pass`, `tests>0`, `gates>=14` e a ausência de literais nas
contagens, acrescenta `source_lines` e `module_bytes` e imprime uma tabela. A tabela abaixo é a
última execução registrada no momento da redação; ela não é estimativa nem substitui reproduzir
`./medir.sh` quando as implementações mudam.

| Sistema | Linguagem | Status | Testes | Asserções | Gates | Linhas | Bytes de módulo | Tempo (ms) | Runner |
|---|---|---|---|---|---|---|---|---|---|
| [01-faturamento](exemplos/sistemas/01-faturamento/README.md) | rust | pass | 9 | 30 | 15 | 532 | 4073 | 690 | native |
| [01-faturamento](exemplos/sistemas/01-faturamento/README.md) | typescript | pass | 3 | 35 | 15 | 385 | 3826 | 735 | native |
| [01-faturamento](exemplos/sistemas/01-faturamento/README.md) | go | pass | 4 | 23 | 15 | 465 | 3911 | 21469 | podman |
| [01-faturamento](exemplos/sistemas/01-faturamento/README.md) | php | pass | 3 | 30 | 15 | 383 | 4015 | 1372 | podman |
| [01-faturamento](exemplos/sistemas/01-faturamento/README.md) | java | pass | 3 | 31 | 15 | 376 | 3971 | 5868 | podman |
| [02-pagamentos](exemplos/sistemas/02-pagamentos/README.md) | rust | pass | 6 | 8 | 15 | 574 | 3920 | 272 | native |
| [02-pagamentos](exemplos/sistemas/02-pagamentos/README.md) | typescript | pass | 5 | 12 | 15 | 305 | 3907 | 469 | native |
| [02-pagamentos](exemplos/sistemas/02-pagamentos/README.md) | go | pass | 5 | 9 | 15 | 322 | 3896 | 11808 | podman |
| [02-pagamentos](exemplos/sistemas/02-pagamentos/README.md) | php | pass | 5 | 9 | 15 | 369 | 3839 | 872 | podman |
| [02-pagamentos](exemplos/sistemas/02-pagamentos/README.md) | java | pass | 5 | 9 | 15 | 363 | 3856 | 2790 | podman |
| [03-calculo-universal](exemplos/sistemas/03-calculo-universal/README.md) | rust | pass | 8 | 20 | 15 | 776 | 4410 | 277 | native |
| [03-calculo-universal](exemplos/sistemas/03-calculo-universal/README.md) | typescript | pass | 8 | 23 | 15 | 385 | 4198 | 343 | native |
| [03-calculo-universal](exemplos/sistemas/03-calculo-universal/README.md) | go | pass | 6 | 23 | 15 | 572 | 4211 | 6839 | podman |
| [03-calculo-universal](exemplos/sistemas/03-calculo-universal/README.md) | php | pass | 8 | 26 | 15 | 530 | 4137 | 499 | podman |
| [03-calculo-universal](exemplos/sistemas/03-calculo-universal/README.md) | java | pass | 8 | 28 | 15 | 629 | 4540 | 1449 | podman |

Fonte dos resultados: [`medicoes.jsonl`](exemplos/medicoes.jsonl), gerado por
[`medir.sh`](exemplos/medir.sh). A leitura dos exemplos comparativos e dos sistemas completos está
em [`exemplos/README.md`](exemplos/README.md).

---

[14 — Implementação](14-implementacao.md) · [16 — Adoção e limites](16-adocao-e-limites.md) · [21 — Medição do agente](21-medicao-do-agente.md)
