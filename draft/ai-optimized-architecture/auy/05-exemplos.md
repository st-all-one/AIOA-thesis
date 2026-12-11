# 05 — Exemplos

Três implementações do **mesmo sistema**. Mesmo domínio, mesmos contratos, mesmo comportamento
observável; linguagem diferente. Isso permite ver o que é arquitetura e o que é sintaxe.
Portabilidade não é universalidade: ela mostra que o mecanismo não é convenção de linguagem, mas
não prova que código, implementação, infraestrutura e produto servem populações diversas. As
seções abaixo fazem essa pergunta por camada.

| Pasta | Linguagem | Entrada |
|---|---|---|
| [`ts/`](ts/) | TypeScript em Node 22, sem dependências | `node --experimental-strip-types tools/repo.ts --json verify module=billing` |
| [`rust/`](rust/) | Rust 1.100, std-only, sem crates | `cargo run --bin repo -- --json verify module=billing` |
| [`php/`](php/) | PHP 8.5, sem dependências | `php bin/repo --json verify module=billing` |

Cada pasta tem um `README.md` só com a receita de execução; a verdade de cada módulo é o
`MODULE.md`. Nenhuma lê os documentos acima, e nenhuma implementa um "modo acessível" separado:
a semântica é a projeção-base de todas as saídas.

## 1. Domínio

Dois módulos: `billing` (dono dos dados) e `payments` (consumidor de evento).

| Operação | Input | Resultado |
|---|---|---|
| `issue_invoice` | `{"sku":"A","amountMinor":1000}` | `INV-0001`, status `issued`, total `1000`, evento `InvoiceIssued` |
| `add_discount` | `{"id":"INV-0001","percent":10}` | total `900`, evento `DiscountAdded` |
| `cancel_invoice` | `{"id":"INV-0001"}` | status `cancelled`, evento `InvoiceCancelled` |

Invariantes: nota emitida não é alterada fora de cancelamento/desconto; total é derivado das linhas;
desconto não passa de 100%; ator nunca aparece em projeção, log ou URL — só `actorHash`.
O id `issue_invoice` é o mesmo em contrato, AST, tabela `operations`, evento `InvoiceIssued`,
teste, comando da CLI, golden e rótulo renderizado; ninguém precisa aprender um dialecto por camada.

Relógio e id são determinísticos: `2026-01-02T03:04:05Z` e `INV-0001`, `INV-0002`, ...

## 2. O que procurar no código

| Aspecto | Onde olhar |
|---|---|
| Contrato público | Papel de contrato no manifesto/índice e nas portas publicadas |
| Caso de uso puro | Papel de caso de uso: uma operação por unidade, nomeada por verbo |
| Portas e adaptadores | Papel de mundo adaptado: memória, relógio fixo, id sequencial, barramento, telemetria |
| Composição explícita | Root de composição — único lugar com construtor/escolha de implementação |
| Despacho por dado | Tabela `operations` + `unmatched.error` |
| AST e projeções | `InvoiceDoc` com `seal()`/`walk()` e registro exaustivo de projeções |
| Semântica canônica | `SemanticNode` no contrato, `projection semantic` no registro e golden da árvore semântica |
| Universalidade por camada | Código: nomes/erros/docs; implementação: meios, i18n, degradação; infraestrutura: operador/custo/jurisdição; produto: mesmo fluxo, vários caminhos |
| Exceções universais | Renúncia a meio/idioma/contexto padrão documentada com ADR ligada ao diff |
| Trilha | projeção `trace` com política selada e `actorHash` |
| CLI | `tools/repo` (TS/Rust) ou `bin/repo` (PHP) |
| Gates | `verify` dentro da CLI, na ordem de `03-contratos.md` |
| Índice e golden | `index.json` gerado; golden por `golden/<module>/<verb>.json` com snapshots normalizados, `sha256` + seed para saídas grandes, nunca em `ctx` |

Os exemplos abaixo usam pastas (`api/`, `use-cases/`, `adapters/`, `tests/`) porque têm volume
que justifica; os papéis vêm do manifesto/índice, não dos nomes de pasta. O layout padrão é plano.
Os gates leem papéis, nunca diretórios.

## 3. Cobertura dos mecanismos

| Mecanismo | TS | Rust | PHP |
|---|---|---|---|
| Manifesto + dono + token único por par | ✅ | ✅ | ✅ |
| Papel de contrato como única fronteira | ✅ | ✅ | ✅ |
| Um caso de uso por arquivo + teste | ✅ | ✅ | ✅ |
| Portas injetadas, sem construtor no caso de uso | ✅ | ✅ | ✅ |
| Dados com dono (`billing.invoices`) | ✅ | ✅ | ✅ |
| Despacho por dado + fail-loud | ✅ | ✅ | ✅ |
| AST imutável + walker + registro de funções exaustivo | ✅ | ✅ | ✅ |
| `SemanticNode` + projeção `semantic` como base | ✅ | ✅ | ✅ |
| Superfícies `visual`/`voice`/`cli` derivadas, sem handler paralelo | ✅ | ✅ | ✅ |
| Erro com texto equivalente e sem cor única | ✅ | ✅ | ✅ |
| Pergunta de exclusão registrada por camada | ✅ | ✅ | ✅ |
| Trilha versionada sem PII | ✅ | ✅ | ✅ |
| Evento entre módulos sem import de implementação | ✅ | ✅ | ✅ |
| CLI com envelope, exits, conjuntos fechados, escopo | ✅ | ✅ | ✅ |
| Gates executados em ordem fixa | ✅ | ✅ | ✅ |
| `ctx` orçado que termina em `verify` | ✅ | ✅ | ✅ |
| `index.fresh` (FNV-1a 32 bits) | ✅ | ✅ | ✅ |
| Marcador de arquivo gerado | ✅ | ✅ | ✅ |
| `secrets.absent` (CONDICIONAL, quando há golden/ctx exposto) | ✅* | ✅* | ✅* |
\* `secrets.absent` é gate condicional, não um dos 14 de base: examina `golden/<module>/<verb>.json` e payloads limitados de `ctx` por e-mail/PII, literal com forma de credencial, caminho absoluto proibido e timestamp, falha com dica redigida e se prova pelo teste de remoção com segredo falso injetado. Quando não há artefato exposto, ele não entra em `verify`.

Os ✓ desta tabela cobrem o que está implementado nas fatias: a forma e a semântica na raiz. A
pergunta de exclusão por camada é registrada como decisão/ação de produto, não como campo novo no
manifesto nem como saída `a11y`. As superfícies `visual`/`voice`/`cli` derivam da projeção
`semantic` para o consumidor final e não são implementadas nestes exemplos de domínio — o que as
fatias garantem é que `semantic` contém o necessário para derivá-las.

## 4. Como comparar

Rode em cada pasta:

```sh
# 1. veja o contrato da CLI
repo --json ctx module=billing --brief
# 2. prove o comportamento
repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
# 3. prove a arquitetura
repo --json verify module=billing
# 4. veja o que é gerado
repo --json index --all
```

A saída deve ser estruturalmente igual nas três linguagens: mesmos códigos de erro, mesmos nomes de
gate, mesma ordem, mesmo envelope e a **mesma árvore semântica canônica**. Se divergir, a divergência
é bug do exemplo, não da linguagem — inclusive se a divergência estiver só no rótulo renderizado.

## 5. Limites do exemplo

São exemplos de arquitetura, não bibliotecas: persistência em memória, telemetria de gravação e
event bus em processo. O que está demonstrado é a **forma** — troque os adaptadores por reais sem
tocar no contrato ou no caso de uso. Estes exemplos **não** provam universalidade de infraestrutura
(custo, jurisdição, resiliência, operação acessível) nem de produto (fluxos, participação,
interseccionalidade); isso exige decisão registrada e teste com pessoas reais.

## 6. Justificativas e comparações entre linguagens

| Aspecto | TypeScript | Rust | PHP | Por que a diferença é só sintaxe |
|---|---|---|---|---|
| Contrato | `interface` | `trait` + `struct` | `interface` | Todas dizem "o que é público", não "como implementar" |
| Valor imutável | `readonly` | `struct` + `Clone` | `readonly class` | A propriedade observável é a mesma: `seal()` congela |
| Porta | tipo injetado | `Box<dyn Trait>` | interface injetada | Nenhuma permite construtor dentro do caso de uso |
| Despacho | objeto `operations` | tabela de funções | `match` sobre enum | Mesma tabela, mesma chave, mesmo `E_UNMATCHED` |
| Erro | classe `AppError` | enum/struct `AppError` | classe final `AppError` | Mesmos campos: `code`, `message`, `reproduce` |
| CLI | `process.stdout` | `println!` | `echo json_encode` | Mesmo envelope, mesmos exits, mesmos conjuntos |

O que muda é como cada linguagem expressa uma ideia; o que não muda é a **forma observável**. Se a
saída de `verify` divergir entre as três, o bug está no exemplo — não na linguagem.

## 7. Exemplo comparativo: a mesma prova

```text
TS:   ./repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
Rust: cargo run --bin repo -- --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
PHP:  php bin/repo --json run op=issue_invoice --input '{"sku":"A","amountMinor":1000}'
```

As três devolvem o mesmo **contrato externo**: envelope com `success`, `command`, `data`,
`warnings`; exit `0`; id `INV-0001`; total `1000`; evento `InvoiceIssued`; projeção `semantic` como
base de `json`, `summary` e `trace`; nenhum PII, relógio real ou UUID aleatório.

O payload dentro de `data` não é idêntico byte a byte — cada linguagem nomeia o campo do evento
(`type`, `kind` ou `name`) e formata `number` (`0001` ou `INV/0001`) à sua maneira. Isso é
**escolha de implementação**, não divergência arquitetural: o que os três exemplos compartilham é
o envelope, os códigos de erro, os **14 gates de linha de base** na mesma ordem, os gates
condicionais — `semantic.contract`, `semantic.exhaustive` e `evidence.semantic` quando há superfície
de produto, e `secrets.absent` quando golden/pacote `ctx` recebe conteúdo externo — e o
determinismo. A verificação cobre também a fronteira de confiança: entrada externa não muda
conjunto fechado nem autoriza efeito, e nenhum golden, envelope ou erro repete segredo/PII.

```json
{
  "success": true,
  "command": "run",
  "data": {"invoice": {"id":"INV-0001","status":"issued","totalMinor":1000}},
  "warnings": []
}
```

Repare no que **não** aparece: relógio real, UUID aleatório, e-mail do ator, ordem de descoberta de
arquivos. Tudo isso foi excluído de propósito, porque qualquer um deles tornaria a prova
instável ou vazaria PII.

## 8. Por que três linguagens

Para mostrar que a arquitetura não é um framework. Os nomes, a árvore, o envelope, os gates e a
ordem são os mesmos; apenas a sintaxe muda. Se a proposta só funcionasse em uma linguagem, ela
seria uma convenção de linguagem — não arquitetura. Ainda assim, pergunte em cada camada: este
exemplo serve quem lê código em outro idioma, quem integra sem o framework, quem opera com
orçamento menor e quem usa o produto com outro meio?

## 9. Norte filosófico dos exemplos

> Cada arquivo existe para responder uma pergunta do agente sem memória. Se um arquivo não ajuda a
> encontrar, decidir ou provar, ele é peso morto — mesmo que esteja bonito.

A orientação explícita sobre as três consolidações que originaram estes exemplos — despacho por
dado, composite de dados possuído pela raiz e construção possuída pela raiz — está em
[06-rastreabilidade-e-orientacao.md](06-rastreabilidade-e-orientacao.md).

O caminho universal nestas fatias é o mesmo caminho: `SemanticNode` na raiz, `semantic` como
projeção-base, superfícies derivadas e gates condicionais — não uma projeção `a11y` acrescentada
nem uma fila de seis gates. A discussão está em [07-acessibilidade.md](07-acessibilidade.md).
