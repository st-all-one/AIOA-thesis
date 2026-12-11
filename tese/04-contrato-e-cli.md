# 04 — Contrato e CLI

## 1. `MODULE.md`

`MODULE.md` é o único documento do módulo: front matter machine-readable e duas seções curtas, `Como mudar` e `Não fazer`. `owner` é obrigatório. Sigla é expandida na primeira menção. Nenhuma instrução depende de conversa.

```yaml
---
id: billing
token: invoice
name: Faturamento
owner: equipe-financeiro
summary: Emite, cancela e contabiliza notas fiscais.
public:
  contracts: [Invoicing, PaymentGateway]
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [shipping.reserve-stock]
      order: 1
data:
  tables: [billing.invoices, billing.invoice_lines]
  migrations: migrations/
commands:
  test: repo test module=billing
  verify: repo verify module=billing
  context: repo ctx module=billing
read_first: [MODULE.md, billing.contract, issue-invoice, issue-invoice.test]
invariants:
  - id: invoice.immutable
    rule: "Nota emitida não pode ser alterada; cancelamento gera evento."
    test: issue-invoice.immutable
  - id: invoice.total-derived
    rule: "Total é derivado de itens; nunca persistido sem origem."
    test: money.test.*
---
```

```markdown
# Faturamento

## Como mudar
- Nova regra de total: regra pura + teste em `money.test.*`.
- Novo campo recorrente: usar a receita gerada; se a tarefa não se repete, seguir o contrato.
- Novo endpoint: contrato no papel de contrato público.

## Não fazer
- Não importar implementação de outro módulo; usar contrato publicado.
- Não escrever em tabela de outro módulo.
- Não usar relógio real fora do papel mundo.
- Não criar modo acessível paralelo: semântica e equivalentes nascem no contrato.
- Não criar ferramenta aberta: `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador.
- Não bloquear colagem ou preenchimento automático, nem impor composição ou rotação de senha.
- Não representar estado apenas por cor, cadeado ou posição.
```

`token` é único por par `(id, token)`: `billing.invoice` e `shipping.invoice` coexistem. O índice expõe `context.token`; alias não declarado falha com o token canônico. Campo obrigatório ausente é erro de schema, não aviso. A pergunta de exclusão muda o contrato descrito; não vira campo extra de metadado.

## 2. Superfície da CLI

`repo` é o único caminho para gerar, indexar, contextar, testar e verificar.

| Comando | Contrato |
|---|---|
| `repo gen [--check]` | Produz a árvore canônica, os golden e os sidecars; `--check` compara os bytes do par e falha se um dos dois estiver ausente ou divergente |
| `repo index [--all]` | Único produtor do índice, com `manifestsHash` |
| `repo ctx module=X [--brief\|--full-content]` | Pacote mínimo ordenado, orçado, terminando com `repo verify module=X` |
| `repo test module=X` | Testes do módulo com nomes comportamentais |
| `repo verify module=X [--all]` | Único sinal de pronto; gates em ordem fixa e relatório acumulado |

`stdout` contém apenas dado; `stderr` contém log. Com `--json`, `stdout` é sempre o mesmo envelope:

```json
{"success":true,"command":"verify","data":{},"error":null,"warnings":[]}
```

Erro estruturado canônico:

```json
{"code":"unmatched.operation","message":"Operação desconhecida.","reproduce":"repo run issue_invoice","hint":"Operações válidas: issue_invoice, add_discount, cancel_invoice","retryable":false}
```

Exit codes congelados: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config · `8` schema · `70` interno. `EPIPE` encerra com `0`. Exit novo exige matriz de aceite e golden.

Conjuntos fechados: `module`, `op` e `projection` vêm de listas declaradas. Valor inválido devolve as opções e a sugestão mais próxima; nunca cai em ação padrão. Lista aceita repetição ou vírgula, nunca espaço. Varredura global exige `--all`; sem escopo, exit `2`. `--brief` é default e `--full-content` é opt-in. Corte de orçamento declara `included`, `dropped` e `reason`, incluindo meios ou populações afetados quando a tarefa toca a superfície de produto.

Toda entrada é dado, nunca autoridade. Nenhuma ferramenta aberta aparece no registro de funções: sem `shell`, URL livre, caminho livre, credencial ou destino escolhidos pelo modelo. Operação consequente exige `dry-run` com diff e confirmação humana antes do efeito.

## 3. Derivados e golden

| Artefato | Regra |
|---|---|
| `index.json` | Gerado por `repo index`; nunca editado à mão; `index.fresh` compara hash dos manifestos |
| `golden/<módulo>/<verbo>.json` | Snapshot derivado, normalizado e versionado pelo schema do contrato |
| `golden/<módulo>/<verbo>.meta.json` | Sidecar derivado do mesmo `repo gen`: versão do formato, gerador, módulo, verbo, schema, `input_fingerprint`, marcador e `golden_sha256`; não é golden, não entra em `ctx` |
| Fakes, fixtures e handoff | Gerados, byte-estáveis para os mesmos inputs; não são verdade |

Cada sidecar acompanha seu payload: as oito chaves aparecem nesta ordem fixa
(`format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`,
`golden_sha256`). `format` e `contract_schema` versionam cabeçalho e contrato. `input_fingerprint`
é `sha256:` mais 64 hex minúsculos da forma canônica `module|verb|contract_schema`, sem valor
cru de input, argv, caminho, ator, timestamp ou segredo. `golden_sha256` é o hash real do `.json`
correspondente, sem o sidecar. `repo gen --check` compara os bytes dos dois arquivos; ausência,
divergência ou edição manual do sidecar falha `gen.only_path`.

Golden não contém timestamp gerado, id aleatório, caminho absoluto, ator ou segredo. Saída grande
vira `sha256` mais seed ou fixture mínima. Golden nunca entra em `ctx` e muda só com mudança
intencional de contrato registrada em decisão ligada ao diff.

## 4. Os gates

`verify` roda os gates em ordem fixa, acumula falhas, não para no primeiro erro e reporta arquivo, linha, tempo e dica.

```json
{"id":"boundary.imports","status":"fail","file":"issue-invoice.ts","line":12,"hint":"importe apenas do contrato público declarado; veja MODULE.md","ms":1}
```

Ordem dos 14 gates de base:

| # | Gate | Sinal |
|---|---|---|
| 1 | `manifest.valid` | `owner` ausente, chave obrigatória ausente, token duplicado por par, invariante não estruturada |
| 2 | `token.unique` | Mesmo `(id, token)` em dois donos ou alias não declarado |
| 3 | `surface.exports` | Símbolo público fora do papel de contrato declarado |
| 4 | `boundary.imports` | Import direto entre módulos fora do contrato publicado |
| 5 | `boundary.data` | SQL ou ORM em tabela alheia |
| 6 | `test.located` | Caso de uso sem teste declarado |
| 7 | `commands.live` | Comando do manifesto não resolve |
| 8 | `verify.only_gate` | Verde fora de `repo verify`, ou golden divergente sem decisão ligada ao diff |
| 9 | `ctx.always_verifies` | Saída de `ctx` sem comando de prova ou acima do orçamento |
| 10 | `index.fresh` | Hash do índice diferente dos manifestos |
| 11 | `gen.only_path` | Arquivo gerado sem marcador, golden não normalizado ou sidecar ausente/divergente |
| 12 | `determinism.injected` | Relógio, id ou aleatoriedade diretos no caso de uso |
| 13 | `errors.structured` | Erro sem `code`, `message` ou `reproduce` |
| 14 | `dispatch.fail_loud` | Operação não declarada, pipeline sem terminal ou evento sem listener e ordem |

`secrets.absent` é condicional: entra quando há CLI e golden, completa os 14 com 15 gates, e falha com e-mail, ator, credencial, caminho absoluto, timestamp gerado ou UUID dentro de golden, sidecar ou `ctx`. A dica nunca repete o valor; casa padrões de valor, não o token legítimo do domínio.

**Teste de remoção.** Injete e-mail e token falsos em cópia do par `golden/<verbo>.json` e `golden/<verbo>.meta.json`: com o gate ativo, `verify` falha. Desligue-o: os 14 de base permanecem verdes. O gate só fica se a diferença aparecer.

---

[01 — Tese](01-tese.md) · [05 — Ciclo de decisão](05-ciclo-de-decisao.md) · [07 — Invariante de confiança](07-confianca.md)
