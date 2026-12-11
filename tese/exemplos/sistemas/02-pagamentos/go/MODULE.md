---
id: pagamentos
language: go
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
read_first: [MODULE.md, contract.go, record_received.go, record_received_test.go]
invariants:
  - id: receipt.idempotent
    rule: "Reemitir o mesmo event_id não cria segundo recibo; replay reproduz o mesmo estado."
    test: TestReplayDoesNotDuplicate
  - id: receipt.source-boundary
    rule: "Pagamentos consome o contrato publicado de faturamento, sem importar implementação nem tabela alheia."
    test: TestBusDeliversMatchingEvent
  - id: receipt.unmatched-error
    rule: "Schema desconhecido ou listener não declarado falha unmatched.error sem gravar recibo."
    test: TestUnknownSchemaFailsLoud
  - id: receipt.no-pii
    rule: "Nenhum dado de pagador entra em semantic, golden ou trace; ator aparece só como actor_hash sob política selada."
    test: TestOneReceipt
---

# Pagamentos / Go

Consome o fato publicado `InvoiceIssued` com `event/1` e grava no máximo um recibo por
`event_id`. `contract.go` publica os tipos, `record_received.go` é o caso de uso, `adapter.go` e
`composition.go` fornecem relógio, id, hash e listener. Go 1.25 em imagem fixa, sem dependências
externas; `run.sh` encapsula o contêiner e aceita apenas o subcomando.

Relógio, id e hash são portas injetadas. O caso de uso não lê relógio do sistema, não gera
aleatoriedade, não executa SQL e não acessa rede. Interfaces implícitas mantêm a fronteira por
convenção de import: pagamentos não importa a implementação de faturamento. `semantic` é a base;
as demais projeções derivam dela. Cinco testes em `record_received_test.go` cobrem emissão,
replay, erros e entrega pelo barramento.

## Como mudar
- Nova regra de recibo: editar `record_received.go` e rodar `./run.sh test`; o replay deve continuar com `receipt_count: 1`.
- Novo evento consumido: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de aceitar a entrada.
- Mudança no contrato publicado de faturamento: atualizar apenas `contract.go`, sem importar implementação alheia.
- Nova porta: injetar em `composition.go`; manter o caso de uso livre de relógio, id, hash e rede diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; ator é `actor_hash` curto sob política selada.
- Não criar modo acessível paralelo nem projeção `a11y`: `name`, `alternative` e `status` já são campos de `semantic`.
- Não colocar PII em golden: sem e-mail, nome, token, UUID, caminho absoluto ou dado de pagador.
- Não importar implementação de faturamento, não ler tabela de faturamento e não duplicar recibo no replay.
- Não usar relógio, id ou aleatoriedade diretos no caso de uso; injete as portas do dono.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
