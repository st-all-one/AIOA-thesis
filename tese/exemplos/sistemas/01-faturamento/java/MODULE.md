---
id: billing
language: java
token: invoice
name: Faturamento
owner: equipe-financeiro
summary: Emite nota com duas linhas, aplica desconto limitado e registra cancelamento com total preservado.
public:
  contracts: [Invoice, Line, Event, Semantic, StructuredError]
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [payments.record_received]
      order: 1
    - id: InvoiceCancelled
      schema: event/1
      listeners: []
      order: 2
data:
  tables: [billing.invoices, billing.invoice_lines]
commands:
  test: ./run.sh test
  verify: ./run.sh verify
  context: ./run.sh ctx
read_first: [MODULE.md, Contract.java, IssueInvoice.java, IssueInvoiceTest.java]
invariants:
  - id: invoice.immutable-state
    rule: "Estado imutável por record; cada verbo devolve novo valor por Result, sem alterar a nota recebida."
    test: check
  - id: invoice.discount-bounded
    rule: "Desconto é inteiro entre 0 e 100; fora desse intervalo a operação falha com erro estruturado."
    test: check
  - id: invoice.semantic-base
    rule: "semantic é a projeção-base; json, summary e trace derivam dela e não duplicam verdade."
    test: check
  - id: invoice.dispatch-fails-loud
    rule: "Verbo fora do conjunto fechado retorna unmatched.operation com hint das três operações, nunca ação padrão."
    test: check
---

# Faturamento / Java

Java 25 com `javac` direto, sem build system e sem dependências externas; `run.sh` encapsula o
contêiner. `Contract.java` centraliza constantes e tipos públicos, `Adapter.java` é a única porta
para o mundo, `Composition.java` escolhe adaptadores e despacha e `Projection.java` deriva `json`,
`summary` e `trace` de `semantic`. Cada verbo vive em arquivo próprio, com `record` imutável e
`Result` explícito para sucesso ou erro.

`issue_invoice` emite a nota com `INV-0001`, `add_discount` limita o percentual e `cancel_invoice`
preserva o total. `StructuredError` é checado por `failed()` em cada transição; verbo desconhecido
retorna `unmatched.operation` com `hint`. Três testes colocalizados, um por verbo, comparam golden
byte a byte. O custo é a verbosidade da declaração de contratos em troca denome, tipo e efeito
sem ambiguidade.

## Como mudar
- Regra de total ou desconto: editar o verbo e rodar `./run.sh test`; o golden é comparado byte a byte.
- Novo campo da nota: declarar em `Contract.java`, atualizar `Projection.java` e o golden com decisão ligada ao diff.
- Novo evento: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de emitir.
- Nova porta: injetar em `Composition.java`; manter o caso de uso livre de relógio, id e aleatoriedade.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; nenhum token de autenticação no manifesto.
- Não criar modo acessível paralelo nem projeção `a11y`: a informação de acessibilidade nasce em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não importar implementação de pagamentos nem escrever em tabela alheia; a fronteira é o evento publicado.
- Não usar relógio, id ou aleatoriedade diretos no caso de uso; injete as portas do dono.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
