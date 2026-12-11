---
id: pagamentos
language: rust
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
read_first: [MODULE.md, src/api/contract.rs, src/usecase/mod.rs, src/tests.rs]
invariants:
  - id: receipt.idempotent
    rule: "Reemitir o mesmo event_id não cria segundo recibo; replay reproduz o mesmo estado."
    test: replay_does_not_create_second_receipt
  - id: receipt.source-boundary
    rule: "Pagamentos importa apenas o contrato publicado de faturamento, nunca a implementação nem tabela alheia."
    test: bus_subscription_delivers_matching_event
  - id: receipt.unmatched-error
    rule: "Schema desconhecido ou listener não declarado falha unmatched.error sem gravar recibo."
    test: unknown_schema_fails_loud
  - id: receipt.no-pii
    rule: "Nenhum dado de pagador entra em semantic, golden ou trace; ator aparece só como actor_hash sob política selada."
    test: one_receipt_from_matching_event
---

# Pagamentos / Rust

Recebe o fato publicado `InvoiceIssued` com `event/1`, grava no máximo um recibo por
`event_id` e projeta `payments.receipt`. `src/api/contract.rs` publica os tipos; `src/usecase/mod.rs`
reexporta `record_received`; `adapters/` e `composition.rs` fornecem relógio, id, hash e listener;
`src/tests.rs` cobre os cinco comportamentos. Faturamento publica o contrato; pagamentos não
importa a implementação de faturamento.

Relógio, id e hash são portas injetadas. O caso de uso não lê relógio do sistema, não gera
aleatoriedade, não executa SQL e não acessa rede. `semantic` é a base; `json` e a forma verbal
derivam dela. `event_id` é o hash canônico do emissor mais a entrada, não um id sorteado. Nenhuma
operação consequente acontece sem nome explícito.

## Como mudar
- Nova regra de recibo: editar `src/api/contract.rs` e rodar `./run.sh test`; o replay deve continuar com `receipt_count: 1`.
- Novo evento consumido: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de aceitar a entrada.
- Mudança no contrato publicado de faturamento: atualizar apenas a declaração de contrato, não a importação da implementação.
- Nova porta: injetar em `composition.rs`; manter o caso de uso livre de relógio, id, hash e rede diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; ator é `actor_hash` curto sob política selada.
- Não criar modo acessível paralelo nem projeção `a11y`: `name`, `alternative` e `status` já são campos de `semantic`.
- Não colocar PII em golden: sem e-mail, nome, token, UUID ou dado de pagador.
- Não importar implementação de faturamento, não ler tabela de faturamento e não duplicar recibo no replay.
- Não depender de formatação de moeda ou locale: `nature` e `lang` são dados explícitos.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
