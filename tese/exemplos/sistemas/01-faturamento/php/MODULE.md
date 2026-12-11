---
id: billing
language: php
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
read_first: [MODULE.md, contract.php, issue_invoice.php, issue_invoice.test.php]
invariants:
  - id: invoice.discount-bounded
    rule: "Desconto é inteiro entre 0 e 100; fora desse intervalo a operação falha com erro estruturado."
    test: test_add_discount
  - id: invoice.cancellation-preserves-total
    rule: "Cancelamento preserva o total e emite InvoiceCancelled; verbo desconhecido retorna unmatched.operation."
    test: test_cancel_invoice
  - id: invoice.semantic-base
    rule: "semantic é a projeção-base; json, summary e trace derivam dela e não duplicam verdade."
    test: test_issue_invoice
  - id: invoice.dispatch-fails-loud
    rule: "Verbo fora do conjunto fechado retorna unmatched.operation com hint das três operações, nunca ação padrão."
    test: test_unmatched
---

# Faturamento / PHP

PHP 8.4 em imagem fixa, sem framework; `declare(strict_types=1)` e `bootstrap.php` substituem
Composer em tempo de execução e mantêm o legado domesticado. `contract.php` define as classes
públicas, `composition.php` escolhe adaptadores e despacha, `projection.php` deriva todas as formas
de `semantic`. `composer.json` declara autoload PSR-4, mas nenhuma dependência externa é instalada.

O erro estruturado é convenção, não tipo: cada verbo devolve explicitamente um `StructuredError`.
`issue_invoice` emite a nota com `INV-0001`, `add_discount` limita o percentual e `cancel_invoice`
preserva o total. O harness mínimo em `test-runner.php` compara golden byte a byte em
`./run.sh test`. A tipagem estrita paga o custo de declarações curtas para manter saída
determinística sem esconder erro.

## Como mudar
- Regra de total ou desconto: editar o verbo e rodar `./run.sh test`; o golden é comparado byte a byte.
- Novo campo da nota: declarar em `contract.php`, atualizar `projection.php` e o golden com decisão ligada ao diff.
- Novo evento: declarar `id`, `event/1`, `listeners` e `order` no front matter antes de emitir.
- Nova porta: injetar em `composition.php`; manter o caso de uso sem global mutável, relógio, id ou SQL diretos.

## Não fazer
- Não abrir ferramenta: sem `shell`, URL livre, caminho livre ou credencial escolhida pelo chamador.
- Não escrever segredo literal em código nem em golden; nenhum token de autenticação no manifesto.
- Não criar modo acessível paralelo nem projeção `a11y`: a informação de acessibilidade nasce em `semantic`.
- Não colocar PII em golden: sem e-mail, usuário, token, UUID, caminho absoluto ou timestamp gerado.
- Não importar implementação de pagamentos nem escrever em tabela alheia; a fronteira é o evento publicado.
- Não usar globais ocultos, relógio, id ou aleatoriedade diretos no caso de uso; injete as portas do dono.

## Sinais de verificação

`./run.sh ctx` emite o pacote mínimo: `read_first` do manifesto seguido de
`./run.sh verify`, sem ler golden ou sidecar. `./verificar.sh . gen.only_path` confere
marcador e hash de cada par golden/sidecar; o verificador falha se o sidecar faltar
ou divergir. `index.fresh` agora é verificado por `index.json` com `manifestsHash` igual a `sha256:` do hash de `MODULE.md`; o verificador falha com diagnóstico quando o arquivo falta ou o hash diverge.

Os sinais estáticos provam presença e ausência de padrões em arquivos e comandos: não executam testes, não provam semântica de runtime e não substituem revisão humana ou AT.
