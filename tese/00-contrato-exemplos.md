# Contrato dos exemplos oficiais

Este documento é a norma interna da pasta `exemplos/`. Ele não é lido como parte da tese; é o
contrato que torna cada exemplo comparável. Nenhum exemplo depende de documentação de contexto:
o que está em `tese/` é a forma final.

## 1. Linguagens e papéis

Toda ideia apresentada como exemplo aparece nas cinco linguagens abaixo, sempre na mesma ordem:

| Ordem | Linguagem | Papel na tese | Execução |
|---|---|---|---|
| 1 | **Rust** | primária; referência de tipagem, imutabilidade e erro explícito | `cargo test`/`cargo run` |
| 2 | **TypeScript** | referência de contrato estruturado e produto universal em Node | `node --experimental-strip-types` |
| 3 | **Go** | referência de simplicidade procedural com fronteiras explícitas | imagem fixa `docker.io/library/golang:1.25` |
| 4 | **PHP** | referência de legado domesticado sem framework | imagem fixa `docker.io/concordia/php-fpm:local` |
| 5 | **Java** | referência de verbosidade explícita e contratos formais | imagem fixa `docker.io/library/eclipse-temurin:25-jdk` |

Nenhuma linguagem é "a implementação oficial" das outras. A referência oficial é o contrato; as
cinco são projeções dele. Rust é a primeira porque torna as fronteiras visíveis no tipo.

## 2. Forma dos exemplos comparativos

Cada arquivo em `exemplos/comparativos/` contém:

1. **Cenário único** — um caso curto, com entrada e saída determinísticas.
2. **Contrato** — uma tabela com operação, entrada, saída, erro e fronteira de confiança.
3. **Cinco blocos de código**, um por linguagem, com o mesmo comportamento observável.
4. **Tabela comparativa** — linhas por linguagem; colunas: bytes de contrato, linhas de código,
   mecanismo de fronteira, mecanismo de erro, mecanismo de teste, o que a linguagem torna grátis e
   o que exige disciplina.
5. **Leitura final** — uma frase sobre quando a forma justifica a complexidade e quando não.
Não há trecho "ilustrativo" que não compile. Se um trecho não foi executado, ele não entra.

## 3. Forma dos sistemas completos

Cada sistema em `exemplos/sistemas/<numero>-<nome>/` tem:

```text
README.md              # especificação, comparação e medição
rust/                  # projeto Cargo, std apenas
typescript/            # Node 24+, type stripping, sem dependências externas
go/                    # go.mod sem dependências externas
php/                   # PHP puro, autoload próprio
java/                  # javac direto, sem build system
```

Cada implementação contém, na raiz da linguagem:

```text
MODULE.md              # front matter + prosa curta; único documento de módulo
contract.<ext>         # papel de contrato público
<verbo>.<ext>          # um caso de uso por arquivo, nomeado por verbo
<verbo>.test.<ext>     # papel de prova, colocalizado
adapter.<ext>          # papel de mundo: relógio, id, memória, eventos
composition.<ext>      # único ponto que escolhe adaptadores
golden/<verb>.json     # snapshot derivado, normalizado, versionado
golden/<verb>.meta.json # sidecar derivado do mesmo repo gen; descreve a origem do par
run.sh                 # superfície de máquina
```

Pastas adicionais só quando o volume justificar. Nenhum arquivo de código tem front matter nem
cabeçalho de papel: metadado vive em `MODULE.md`.

## 4. Superfície `run.sh`

Todo `run.sh` aceita exatamente estes subcomandos:

| Comando | Contrato |
|---|---|
| `./run.sh all` | roda testes, verificação e demonstração; falha com exit não zero se qualquer um falhar |
| `./run.sh test` | roda os testes do módulo; stdout é o resumo; logs vão para stderr |
| `./run.sh verify` | imprime um envelope JSON com `status` e a lista de gates |
| `./run.sh demo` | imprime a projeção `semantic` canônica do caso principal |
| `./run.sh golden` | imprime só o payload normalizado, sem timestamp, id gerado, caminho local ou sidecar |
| `./run.sh measure` | imprime o envelope de medição definido na seção 6 |

`stdout` é dado; `stderr` é log. Nenhum comando aceita `shell`, URL livre, caminho livre ou
credencial escolhida pelo chamador.

## 5. Gates

Todo sistema usa os **14 gates de linha de base**, nesta ordem:

```text
manifest.valid, token.unique, surface.exports, boundary.imports, boundary.data,
test.located, commands.live, verify.only_gate, ctx.always_verifies, index.fresh,
gen.only_path, determinism.injected, errors.structured, dispatch.fail_loud
```

Quando há CLI e golden, entra o gate condicional `secrets.absent`, totalizando 15. Ele cobre o par
`golden/<verb>.json` e `golden/<verb>.meta.json`: falha com e-mail, ator, credencial, caminho
absoluto, timestamp gerado ou UUID, ou com sidecar fora das oito chaves prescritas; a dica nunca
repete o valor. `run.sh golden` continua imprimindo só o payload. Cada sistema registra o teste de
remoção: com o gate desligado, os 14 de base permanecem verdes.

Erro estruturado canônico:

```json
{"code":"unmatched.operation","message":"Operação desconhecida.","reproduce":"repo run <verb> --json","hint":"Operações válidas: issue_invoice, add_discount, cancel_invoice","retryable":false}
```

Saída de CLI com `--json`:

```json
{"success":true,"command":"run","data":{},"error":null,"warnings":[]}
```

Exit codes congelados: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout ·
`7` config · `8` schema · `70` interno. Varredura global exige `--all`.

## 6. Medição

`./run.sh measure` imprime obrigatoriamente:

```json
{
  "language": "rust",
  "system": "01-faturamento",
  "status": "pass",
  "tests": 0,
  "assertions": 0,
  "gates": 15,
  "golden_sha256": "...",
  "elapsed_ms": 0,
  "runner": "native|podman"
}
```

`elapsed_ms` mede teste + verificação + golden dentro do runner; quando há podman, inclui o custo de
iniciar o contêiner e isso é declarado em `runner`. O agregador `exemplos/medir.sh` acrescenta
`source_lines` (linhas não vazias de `.rs|.ts|.go|.php|.java`, exceto `target`, `node_modules`,
`bin`, `obj`, `build`, `out`, `golden`) e `module_bytes` (`wc -c` de `MODULE.md`).

Toda medição publicada na tese vem de execução real registrada pelo agregador. Nenhum número é
estimado ou copiado de execução anterior.

## 7. Regras de conteúdo

- Um módulo responde: entrada pública, operação principal, prova, comando de verificação e dono.
- `semantic` é a projeção-base; `json`, `summary`, `trace` e a forma verbal derivam dela.
- Nenhum cabeçalho de papel ou comentário de propósito em arquivo de código. Contrato e descrição vivem em `MODULE.md` e no papel de contrato; comentário só registra restrição de runtime não representável no contrato, e é curto e raro.
- Relógio, id, aleatoriedade e costura intermodular são portas injetadas; persistência e telemetria
  só com justificativa.
- Nenhuma operação consequente acontece sem nome explícito e confirmação quando aplicável.
- Nenhum segredo literal, PII, timestamp gerado ou caminho absoluto entra em golden.
- A pergunta de exclusão é respondida no contrato: quem não consegue ler, ouvir, navegar, pagar ou
  recuperar por causa desta decisão? A resposta muda a saída, não vira relatório.

---

[04 — Contrato e CLI](04-contrato-e-cli.md) · [14 — Implementação](14-implementacao.md) · [20 — CLI e operação](20-cli-e-operacao.md)
