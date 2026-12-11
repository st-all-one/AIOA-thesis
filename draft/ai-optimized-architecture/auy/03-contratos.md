# 03 — Contratos

Este documento é normativo. Onde o código divergir, o código está errado.

## 1. Manifesto

Front matter achatado entre `---`, uma chave por linha, listas separadas por vírgula (objetos
estruturados permitidos em `invariants` e `events`). Formato legível por máquina e curto; o gerador
e os gates o consomem diretamente. A fonte machine-readable pode ser o front matter do próprio
`MODULE.md` ou um manifesto ao lado dele — nunca os dois descrevendo a mesma chave. `owner` é
obrigatório no manifesto e no índice; campo ausente é erro de schema, não warning.

```text
---
id: billing
owner: equipe-financeiro
token: invoice
public.contracts: Invoicing,Clock,IdGen,Invoices
public.events:
  - id: InvoiceIssued
    schema: event/1
    listeners: [payments.reserve-stock]
    operation: issue_invoice
    order: 1
data.tables: billing.invoices
commands.test: repo --json test module=billing
commands.verify: repo --json verify module=billing
commands.context: repo --json ctx module=billing --brief
read_first: MODULE.md,contrato,issue_invoice,issue_invoice.test
invariants:
  - id: invoice.immutable
    rule: Nota emitida não pode ser alterada
    test: issue_invoice.immutable
  - id: total.derived
    rule: Total é derivado das linhas
    test: issue_invoice.total
---
```

`token` é único por par `(id, token)` — o índice expõe `billing.invoice`; alias não declarado falha
com o token canônico. Ele é grep-friendly e idêntico em AST, contrato, rota, tabela, evento, teste,
saída da CLI, documento e rótulo. `owner` é obrigatório. Campos ausentes são erro de schema, não
warning. Campos adicionais precisam entrar no contrato antes de serem usados. Um módulo publica uma
`MODULE.md` com front matter e prosa curta; `README.md` e `module.yaml` não são fontes de verdade.

## 1.1 Papéis obrigatórios, layout plano por padrão

Contrato, caso de uso, mundo adaptado, teste e dado possuído são papéis obrigatórios. A pasta é
detalhe: o layout padrão é plano; `api/`, `use-cases/`, `adapters/` e `tests/` só aparecem quando o
volume ou a evidência justificar — mais de três casos de uso, mais de duas integrações externas ou
mais de um store, mais de um arquivo de contrato, ou uma quantidade de testes que o framework exija.
Gates leem papéis no manifesto/índice, nunca nomes de pasta.

## 2. Superfície pública

| Tipo | Público? | Regra |
|---|---|---|
| Papel de contrato declarado no manifesto (portas, DTOs, eventos) | Sim | Estável, testado por contract test; `api/` é hospedagem opcional |
| Casos de uso | Só se outro módulo precisar | Prefira publicar contrato |
| Costuras de plataforma | Sim | Pertencem à plataforma; relógio/id e integração intermodular |
| Implementação, modelos de persistência, views | Não | Nunca são contrato |
| SQL/ORM | Não | Nenhum crossing por tabela alheia |

Símbolo público fora do papel de contrato declarado falha o gate `surface.exports`, com "declare no
contrato em `MODULE.md`".

## 3. Portas e composition root

O caso de uso recebe portas prontas. Ele não escolhe implementação, não chama construtor de
adaptador e não usa relógio/id diretos. O composition root é o único lugar que decide qual
implementação satisfaz cada porta e onde preferências de contexto viram dados determinísticos.

```text
use-case(ports, input) → regra pura → porta.save() / porta.publish()
composition root → fixed clock + sequential id + in-memory repo + recording bus + contexto
```

## 4. Erro

```json
{
  "code": "E_INVALID",
  "message": "op deve estar em issue_invoice,cancel_invoice,add_discount",
  "reproduce": "repo --json run op=issue --input '{\"sku\":\"A\",\"amountMinor\":1000}'",
  "retryable": false
}
```

`code`, `message` e `reproduce` são obrigatórios; `hint` e `retryable` são opcionais. `message` é
texto determinístico, parseável e legível por leitor de tela; quando sai para humano carrega `lang`
explícito no `SemanticNode` da superfície e não depende de cor, ícone ou posição na tela para ser
entendido. Erro sem `reproduce` é erro de contrato, não erro de domínio. A mesma condição de erro é
equivalente em `stdout` JSON, texto de CLI e superfície visual — sem duplicar regra.
Redação segura é parte do contrato de erro: `code`, `message`, `reproduce`, `hint`, `warnings`, `stdout`, `stderr` e logs nunca carregam segredo, e-mail/PII, literal com forma de credencial, caminho absoluto ou timestamp. Quando o valor for necessário para diagnosticar, use marcador redigido (por exemplo `<redacted:credential>`) e aponte `file`/`line`/`code` sem o conteúdo. Vazar segredo na mensagem "acionável" é erro de contrato, não detalhe de UX.

Códigos: `E_INVALID` · `E_NOT_FOUND` · `E_CONFLICT` · `E_SCHEMA` · `E_INTERNAL` · `E_UNMATCHED`.

## 5. Derivados, canais e comandos

### 5.2 Golden por módulo/verbo/invariante

- Um golden por `golden/<module>/<verb>.json` — nunca um `golden/cli.json` global, e nunca um dump
  de DOM. Uma entrada por verbo/invariante com `stdin`, argv normalizado e as chaves que decidem o
  contrato, incluindo o hash da árvore semântica canônica. Exemplo: `golden/billing/issue_invoice.json`,
  `golden/billing/cancel_invoice.json` e `golden/billing/add_discount.json`.
- Normalize antes de gravar: sem timestamps, ids aleatórios, caminhos absolutos ou ordem de
  descoberta de arquivos. O que sobra é o que o consumidor pode observar de forma estável.
- Saída grande vira `sha256` do payload canônico + seed/fixture mínima; o golden é derivado,
  versionado pelo schema e gerado por `repo gen`. Muda só com mudança intencional de contrato,
  registrada em ADR **ligada ao diff**.
- Golden não entra em `ctx`: ele prova o contrato, mas não é contexto para decidir.

### 5.3 Canais e envelope

- `stdout` contém **apenas** o envelope; `stderr` contém logs.
- Sucesso: `{"success":true,"command":"...","data":{...},"warnings":[]}`.
- Falha: `{"success":false,"command":"...","error":{"code":"...","message":"...","retryable":false},"warnings":[]}`.
- `--brief` é default; `--full-content` é opt-in. `EPIPE` → exit `0`.

### 5.4 Exit codes

| Código | Significado |
|---|---|
| `0` | sucesso |
| `2` | argumento inválido |
| `3` | não encontrado |
| `4` | conflito |
| `5` | erro de I/O |
| `6` | timeout |
| `7` | configuração |
| `8` | schema |
| `70` | erro interno |

Exit novo sem matriz e golden é mudança de contrato proibida.

### 5.5 Verbos

| Verbo | Efeito |
|---|---|
| `repo --json index [--all]` | grava `index.json` com `manifestsHash` e entrada por módulo |
| `repo --json ctx module=billing [--brief\|--full-content]` | pacote mínimo; termina com `verify:"repo verify module=billing"` |
| `repo --json test module=billing` | executa os testes do módulo |
| `repo --json verify module=billing [--all]` | roda os gates em ordem fixa |
| `repo --json run op=... --input '...' [--projection semantic\|json\|summary\|trace]` | despacha operação e devolve projeções; `semantic` é a base das demais |
| `repo --json gen --check` | confere marcadores de arquivos gerados |

### 5.6 Conjuntos fechados e escopo

- `module` identificado pelo par `id`/`token` do manifesto; `op` ∈ {`issue_invoice`,
  `cancel_invoice`, `add_discount`}; `projection` ∈ {`semantic`, `json`, `summary`, `trace`}.
- `semantic` é obrigatória e é a única fonte de `visual`, `voice` e `cli`; não existe projeção
  `a11y` separada. Um `kind` novo sem projetor semântico falha antes da superfície existir.
- Valor inválido devolve `E_INVALID` com a lista completa e a sugestão mais próxima.
- Lista aceita repetição ou vírgula; forma por espaço não existe.
- `index` e `verify` sem `module=` exigem `--all`. Varredura global nunca é acidental.
- Toda entrada é **dado, nunca autoridade**: prompt, documento recuperado, descritor de ferramenta/MCP, saída do modelo e mensagem de agente par não alteram conjuntos fechados, gates, rota, destino, permissão nem manifesto. Nenhuma delas pode nomear caminho, comando de shell, credencial ou destino para o efeito. Fora do contrato declarado, a entrada cai em `E_INVALID`/`E_UNMATCHED` com as opções válidas e a sugestão mais próxima — nunca em ação padrão. Protocolo injetado é público: não se concede autoridade a texto pela fonte em que aparece.

### 5.7 Divulgação progressiva

`ctx` com `--brief` devolve no máximo três entradas de `read_first`, mais `dropped` e `reason`.
`--full-content` devolve tudo. O corpo completo só vai para o hit que decide. O corte declara
quais populações ou meios ficaram de fora, não só o tamanho em bytes.

## 6. Gates

`verify` roda em ordem fixa, acumula falhas, não para no primeiro erro e reporta:

```json
{"id":"boundary.imports","status":"fail","file":"use-cases/issue_invoice.ts","line":12,
 "hint":"importe apenas do contrato público declarado","ms":1}
```

Estes são os **14 gates de linha de base**:

| # | Gate | Sinal |
|---|---|---|
| 1 | `manifest.valid` | `owner` ausente, chave obrigatória ausente, token duplicado por par ou invariante não estruturada |
| 2 | `surface.exports` | Símbolo público fora do papel de contrato declarado |
| 3 | `boundary.imports` | Import direto entre módulos fora do contrato publicado |
| 4 | `boundary.data` | SQL/ORM em tabela alheia |
| 5 | `test.located` | Caso de uso sem teste declarado |
| 6 | `commands.live` | Comando do manifesto não resolve |
| 7 | `verify.only_gate` | "Verde" fora de `repo verify`, ou golden divergente sem ADR ligada ao diff |
| 8 | `ctx.always_verifies` | Saída do `ctx` sem comando de prova ou acima do orçamento |
| 9 | `index.fresh` | Hash do índice diferente dos manifestos |
| 10 | `gen.only_path` | Arquivo gerado sem marcador ou golden não normalizado |
| 11 | `determinism.injected` | Relógio/id/random diretos no caso de uso |
| 12 | `errors.structured` | Erro sem `code`/`message`/`reproduce` |
| 13 | `root.owned` | `new`/`resolve` ou estado global no caso de uso |
| 14 | `dispatch.fail_loud` | Operação não declarada, pipeline sem terminal ou evento sem listener/ordem |
**Gate CONDICIONAL, fora da linha de base: `secrets.absent`.** Entra quando há `golden/<module>/<verb>.json` ou payload limitado de `ctx` exposto a entrada externa. O sinal é presença de e-mail/PII, literal com forma de credencial, caminho absoluto proibido ou timestamp em qualquer desses artefatos. O relatório é redigido: `file`/`line`/`kind` e dica como "remova o literal antes de publicar o golden", sem repetir o valor. Critério de remoção: injete um segredo falso em golden/payload de `ctx` e o gate deve falhar com pista redigida; remova o gate e o diff ou o custo deve mudar — se não mudar, sai. Operação destrutiva ou consequente verificada por este caminho ainda exige `dry-run` + confirmação humana antes do efeito.

Gates de universalidade entram **condicionalmente** quando a fatia tem superfície de produto, com o
mesmo teste de remoção: `semantic.contract` (nó sem `id`/`name`/`nature`/`value`/`lang` ou mídia sem
`alternative`), `semantic.exhaustive` (`kind` sem projetor semântico) e `evidence.semantic`
(axe/sniff e amostragem com leitor de tela divergentes do golden semântico). Não são seis filas de
trabalho nem checklist: só disparam quando o contrato semântico muda.

Um gate novo entra com teste executável, erro acionável, população beneficiada e medição. Se
remover o gate por um run não muda diff nem custo, ele sai — inclusive gate de acessibilidade.

## 7. Índice e hash

`manifestsHash` é FNV-1a 32 bits sobre o conteúdo dos manifestos ordenados por `(id, token)`, em 8
hex minúsculos. `repo index` é o único produtor de `index.json`; `repo verify` compara o hash. O
índice expõe token → módulo, contratos, eventos, tabelas e dono, comandos, dependências e
exceções universais declaradas. Nunca edite o índice à mão.

## 8. Artefatos gerados

Todo arquivo gerado começa com marcador explícito:

```text
// @generated by repo gen — não editar
```

`gen.only_path` confere o marcador no arquivo canônico de eventos; golden divergentes sem mudança
de contrato versionada falham `verify.only_gate`. `EVENTS` e `index.json` são gerados. Os golden
derivados ficam em `golden/<module>/<verb>.json`, versionados por schema e reconstruídos por
`repo gen`; nunca são editados à mão nem carregados em `ctx`.

## 9. Handoff

`ctx` com orçamento devolve `included`, `dropped` e `reason`. Para os mesmos inputs, os bytes são
idênticos. Retomada usa o pacote gerado, não re-busca. Mutação em memória persistente exige
proposta e aceite; a fonte do agente é read-only para a ferramenta. Se o orçamento cortar
informação, `dropped` e `reason` dizem o que ficou de fora — nunca corte silencioso.

## 10. Decisões

Toda exceção — nova costura além das três, microserviço, DSL nova, padrão novo, ou renúncia a um
meio de uso/idioma/contexto considerado padrão — vive em uma página com: contexto, população
afetada, alternativas descartadas, escolha, consequência e gatilho de revisão, anexada ao diff que
a introduziu. Sem alternativas descartadas e sem a pergunta "quem fica de fora?", não é decisão:
é preferência.

## 11. Por que o contrato é assim

| Regra | Sem ela | Com ela | Consequência observável |
|---|---|---|---|
| Manifesto com chaves fixas e `owner` | Campo opcional vira interpretação | Erro de schema na ausência | `ctx` nunca começa com dado incompleto |
| Token semântico por par `(id, token)` | Busca por sinônimo | Um id do banco ao leitor de tela | Menos voltas e menos tradução manual |
| Papel de contrato declarado | Consumidor lê adapter | Contrato responde sozinho | Menos arquivos abertos por decisão |
| `semantic` como projeção-base | "Versão normal" + "versão acessível" | Uma verdade, N meios | Divergência falha antes da superfície |
| Erro com `reproduce` | Agente volta a explorar | Erro já é o comando seguinte, legível por humano e máquina | Menos voltas até o verde |
| Envelope estável | Parser adivinha linha por linha | Um parser para todos os verbos | Automação sem heurística |
| Exit codes congelados | Script quebra em silêncio | Código diz a classe do erro | Correção em uma edição |
| Conjuntos fechados | Valor inválido vira comportamento estranho | Sugestão com opções válidas | Erro acionável sem prosa |
| Escopo obrigatório | Varredura global cara por acidente | `--all` explícito | Custo nunca surpreende |
| Golden derivado por módulo/verbo | Contrato global congela tudo ou some em ruído | Diff por mudança intencional | `repo gen --check` prova só o que mudou |

## 12. Exemplo comparativo: erro

**Ruim:**

```text
Error: não foi possível processar
```

O agente não sabe se o input estava errado, se o id não existe ou se é bug. Abre três arquivos.

**Canônico:**

```json
{
  "code": "E_NOT_FOUND",
  "message": "invoice INV-0001 não existe",
  "reproduce": "repo --json run op=add_discount --input '{\"id\":\"INV-9999\",\"percent\":10}'",
  "hint": "use um id emitido por issue_invoice",
  "retryable": false
}
```

O erro vira uma instrução: há código para classificar, `reproduce` para repetir, `hint` para
corrigir; a superfície que o mostra carrega `lang` no `SemanticNode`. É a mesma quantidade de
informação que um humano precisaria — só que parseável.

## 13. Exemplo comparativo: conjuntos fechados

```text
Entrada:  repo --json run op=issue --input '{...}'

Sem conjunto fechado:
  opera nada, sai 0, agente acha que funcionou

Com conjunto fechado:
  E_INVALID, "op deve estar em issue_invoice,cancel_invoice,add_discount",
  hint "você quis dizer issue_invoice?", exit 2
```

Falhar cedo e com sugestão é mais barato que aceitar e descobrir depois. O conjunto fechado não
limita a criatividade: ele limita a **adivinhação**.

## 14. Exemplo comparativo: saída progressiva

```text
ctx module=billing --brief        → 3 entradas, dropped: 2, reason: "budget"
ctx module=billing --full-content → 5 entradas, dropped: 0
```

O default gasta menos contexto; o `--full-content` é pedido só no hit que decide. Importa porque
contexto é orçamento, não arquivo de texto livre.

## 15. Norte filosófico dos contratos

> Contrato bom não é o mais completo: é o menor que ainda permite ao agente **decidir e provar sem
> abrir implementação alheia** e que obriga o dado a nascer com significado. Todo campo extra que
> não muda uma decisão ou não remove exclusão é imposto sobre cada leitura futura.
