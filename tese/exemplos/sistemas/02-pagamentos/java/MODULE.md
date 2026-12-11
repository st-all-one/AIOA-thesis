---
id: pagamentos
language: java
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
read_first: [MODULE.md, src/main/pagamentos/Contract.java, src/main/pagamentos/RecordReceived.java, src/test/pagamentos/RecordReceivedTest.java]
invariants:
  - id: receipt.idempotent
    rule: "Reemitir o mesmo event_id não cria segundo recibo; replay reproduz o mesmo estado."
    test: check
  - id: receipt.source-boundary
    rule: "Pagamentos consome o contrato publicado de faturamento, sem importar implementação nem tabela alheia."
    test: check
  - id: receipt.unmatched-error
    rule: "Schema desconhecido ou listener não declarado falha unmatched.error sem gravar recibo."
    test: check
  - id: receipt.no-pii
    rule: "Nenhum dado de pagador entra em semantic, golden ou trace; ator aparece só como actor_hash sob política selada."
    test: check
---

# Pagamentos / Java

O módulo consome o fato publicado `InvoiceIssued` com `event/1` e grava no máximo um
recibo por `event_id`. `Contract.java` publica records e interfaces, `RecordReceived.java` é o
caso de uso, `Adapter.java` e `Composition.java` fornecem relógio, id, hash e listener. Java 25
com `javac` direto, sem build system; `run.sh` encapsula o contêiner.

Relógio, id e hash são portas injetadas. O caso de uso não lê relógio do sistema, não gera
aleatoriedade, não executa SQL e não acessa rede. Records e interfaces tornam explícitas as
fronteiras que as outras linguagens expressam com menos código. `semantic` é a base; as demais
projeções derivam dela. `Decision` com valor ou erro mantém o resultado verificável sem lançar
exceção de controle de fluxo.

## Como mudar
- Nova regra de recibo: editar `RecordReceived.java` e rodar `./run.sh test`; o replay deve continuar com `receipt_count: 1`.
- Novo evento consumido: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de aceitar a entrada.
- Mudança no contrato publicado de faturamento: atualizar apenas `Contract.java`, sem importar implementação alheia.
- Nova porta: injetar em `Composition.java`; manter o caso de uso livre de relógio, id, hash e rede diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; ator é `actor_hash` curto sob política selada.
- Não criar modo acessível paralelo nem projeção `a11y`: `name`, `alternative` e `status` já são campos de `semantic`.
- Não colocar PII em golden: sem e-mail, nome, token, UUID ou dado de pagador.
- Não importar implementação de faturamento, não ler tabela de faturamento e não duplicar recibo no replay.
- Não depender de locale implícito: `nature` e `lang` são dados explícitos no contrato.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
