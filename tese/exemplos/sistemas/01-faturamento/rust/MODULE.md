---
id: billing
language: rust
token: invoice
name: Faturamento
owner: equipe-financeiro
summary: Emite nota com duas linhas, aplica desconto limitado e registra cancelamento com total preservado.
public:
  contracts: [Invoice, Line, Event, Semantic, Error]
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
read_first: [MODULE.md, src/contract.rs, src/issue_invoice.rs, src/issue_invoice.test.rs]
invariants:
  - id: invoice.discount-bounded
    rule: "Desconto é inteiro entre 0 e 100; fora desse intervalo a operação falha com erro estruturado."
    test: out_of_range_discount_fails_loud
  - id: invoice.cancellation-preserves-total
    rule: "Cancelamento preserva o total e emite InvoiceCancelled; cancelamento duplicado falha."
    test: cancellation_preserves_total_and_emits_event
  - id: invoice.semantic-base
    rule: "semantic é a projeção-base; json, summary e trace derivam dela e não duplicam verdade."
    test: semantic_is_canonical
  - id: invoice.dispatch-fails-loud
    rule: "Verbo fora do conjunto fechado retorna unmatched.operation com hint das três operações, nunca ação padrão."
    test: issues_fixed_invoice_with_two_lines
---

# Faturamento / Rust

`Result` e tipos imutáveis tornam o erro parte da assinatura: nenhuma transição devolve estado
sem dizer se houve falha. `contract.rs` fixa os tipos públicos; `adapter.rs` é a única porta para o
relógio e o id; `composition.rs` escolhe adaptadores e despacha; nenhum verbo importa outro verbo.
O custo é volume de código para o mesmo efeito que as outras quatro implementações produzem com
menos cerimônia.

`issue_invoice` emite a nota com `INV-0001`, `add_discount` limita o percentual e
`cancel_invoice` preserva o total. A projeção `semantic` leva `name`, `nature`, `value`, `lang`,
`status` e `alternative`; `json`, `summary` e `trace` derivam dela. Golden são comparados byte a
byte por `./run.sh test`.

## Como mudar
- Regra de total ou desconto: editar o verbo correspondente e rodar `./run.sh test`.
- Novo campo da nota: declarar em `contract.rs` antes de usar; atualizar a projeção e o golden com decisão ligada ao diff, nunca no golden sozinho.
- Novo evento: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de emitir; `unmatched.error` protege o listener não declarado.
- Alternativa de implementação: trocar apenas o adaptador em `composition.rs`; o caso de uso continua sem relógio, id ou aleatoriedade diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; `actorHash` é rótulo curto sob política, não dado de autenticação.
- Não criar modo acessível paralelo nem projeção `a11y`: a informação de acessibilidade nasce em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não importar implementação de pagamentos nem escrever em tabela alheia; a fronteira é o evento publicado.
- Não usar relógio ou id diretos no caso de uso; injete as portas do dono.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
