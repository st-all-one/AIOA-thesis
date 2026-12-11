---
id: pagamentos
language: typescript
token: receipt
name: Pagamentos
owner: equipe-pagamentos
summary: Consome InvoiceIssued e grava no máximo um recibo por event_id, com replay idempotente.
public:
  contracts: [InvoiceIssued, Event, Receipt, Semantic, AppError]
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [pagamentos.record_received]
      order: 1
data:
  tables: [payments.receipts]
commands:
  test: ./run.sh test
  verify: ./run.sh verify
  context: ./run.sh ctx
read_first: [MODULE.md, contract.ts, record_received.ts, record_received.test.ts]
invariants:
  - id: receipt.idempotent
    rule: "Reemitir o mesmo event_id não cria segundo recibo; replay reproduz o mesmo estado."
    test: "replay does not create a second receipt"
  - id: receipt.source-boundary
    rule: "Pagamentos consome o contrato publicado de faturamento, sem importar implementação nem tabela alheia."
    test: "bus delivers a matching event and fixes provenance"
  - id: receipt.unmatched-error
    rule: "Schema desconhecido ou listener não declarado falha unmatched.error sem gravar recibo."
    test: "unknown schema fails loud"
  - id: receipt.no-pii
    rule: "Nenhum dado de pagador entra em semantic, golden ou trace; ator aparece só como actor_hash sob política selada."
    test: "one receipt from matching event"
---

# Pagamentos / TypeScript

O módulo consome o fato publicado `InvoiceIssued` com `event/1` e grava no máximo um
recibo por `event_id`. `contract.ts` publica os tipos, `record_received.ts` é o caso de uso,
`adapter.ts` e `composition.ts` fornecem relógio, id, hash e listener. Faturamento publica o
contrato; a implementação de faturamento não é importada.

Relógio, id e hash são portas injetadas. O caso de uso não chama relógio do sistema, não gera
aleatoriedade, não executa SQL e não acessa rede. `semantic` é a base para `json`, `summary`,
`trace` e a forma verbal. `event_id` é o hash canônico do emissor mais a entrada; replay não
duplica o recibo. A união discriminada por `code` torna o erro explícito sem suppressão de tipo.

## Como mudar
- Nova regra de recibo: editar `record_received.ts` e rodar `./run.sh test`; o replay deve continuar com `receipt_count: 1`.
- Novo evento consumido: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de aceitar a entrada.
- Mudança no contrato publicado de faturamento: atualizar apenas `contract.ts`, sem importar implementação alheia.
- Nova porta: injetar em `composition.ts`; manter o caso de uso livre de relógio, id, hash e rede diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; ator é `actor_hash` curto sob política selada.
- Não criar modo acessível paralelo nem projeção `a11y`: `name`, `alternative` e `status` já são campos de `semantic`.
- Não colocar PII em golden: sem e-mail, nome, token, UUID ou dado de pagador.
- Não importar implementação de faturamento, não ler tabela de faturamento e não duplicar recibo no replay.
- Não suprimir erro de tipo nem depender de formatação implícita de moeda: `nature` e `lang` são dados.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
