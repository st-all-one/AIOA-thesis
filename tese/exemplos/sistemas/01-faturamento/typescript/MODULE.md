---
id: billing
language: typescript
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
read_first: [MODULE.md, contract.ts, issue_invoice.ts, issue_invoice.test.ts]
invariants:
  - id: invoice.immutable-state
    rule: "Estado é imutável por cópia; cada verbo devolve novo valor e nunca altera a nota recebida."
    test: test
  - id: invoice.discount-bounded
    rule: "Desconto é inteiro entre 0 e 100; fora desse intervalo a operação falha com erro estruturado."
    test: test
  - id: invoice.semantic-base
    rule: "semantic é a projeção-base; json, summary e trace derivam dela, sem duplicar verdade."
    test: test
  - id: invoice.dispatch-fails-loud
    rule: "Verbo desconhecido cai em unmatched com hint das três operações, nunca em ação padrão."
    test: test
---

# Faturamento / TypeScript

`contract.ts` define tipos e constantes; `adapter.ts` é a única porta para o mundo;
`composition.ts` escolhe adaptadores e despacha; cada verbo é um arquivo e não importa outro
verbo. Node 24 executa `.ts` com remoção de tipos e nenhuma dependência externa. A disciplina da
imutabilidade é manual: o estado é copiado em cada transição.

A união discriminada `[Invoice, Event] | StructuredError` é verificada por guards explícitos.
`issue_invoice`, `add_discount` e `cancel_invoice` operam sobre a nota com duas linhas; relógio e
id são injetados. `semantic` carrega nome, valor e alternativa verbal; `json`, `summary` e `trace`
derivam dela. Golden são comparados byte a byte pelo test-runner em `./run.sh test`.

## Como mudar
- Regra de total ou desconto: editar o verbo e rodar `./run.sh test`; o teste colocalizado é a prova.
- Novo campo da nota: declarar em `contract.ts`, atualizar guards, projeção e golden com decisão ligada ao diff.
- Novo evento: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de emitir.
- Nova porta: injetar em `composition.ts`; manter o caso de uso livre de relógio, id e aleatoriedade.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; nenhuma credencial nomeada pelo modelo.
- Não criar modo acessível paralelo nem projeção `a11y`: a informação de acessibilidade nasce em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não suprimir erro de tipo, não importar implementação de outro módulo e não escrever em tabela alheia.
- Não bloquear colagem ou preenchimento automático, nem representar estado apenas por cor ou posição.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
