---
name: aioa-sistema
description: Aplicar a tese AIOA a um sistema real — módulos local-first, MODULE.md, CLI repo, gates executáveis, SemanticNode, confiança por construção, ADR ligada ao diff e medição. Use quando for implementar, migrar ou auditar um sistema segundo a tese em tese/.
---

# SKILL — implementação efetiva da tese AIOA

Fonte única: `tese/`. Não usar `draft/`. A tese é a forma final; tudo abaixo é procedimento derivado dela.

## 0. Contrato da skill

**Entrada**: domínio, operações nomeadas, populações afetadas, meios de uso e restrição de efeito.
**Saída**: módulos com `MODULE.md`, contrato, casos de uso, provas, mundo, composition root, golden/sidecar, gates verdes, ADRs ligadas ao diff e medição de execução real.
**Critério de pronto**: agente sem memória responde as oito perguntas em ≤ 5 arquivos e `repo verify module=X --strict` fica verde duas vezes seguidas, com o mesmo golden.
**Não prometer**: correção de domínio, uso real por todas as populações, resistência a ataque real ou conformidade. A tese prova forma; humanos verificam resultado.

## 1. Três perguntas antes da primeira edição

Responda no diff, nunca em relatório final:

1. **Custo** — este mecanismo reduz descoberta, decisão ou verificação? Medição antes/depois; se não muda, sai.
2. **Exclusão** — quem é excluído por esta decisão, nesta camada, para esta população? A resposta altera `SemanticNode`, `operations` e gerador.
3. **Autoridade** — quem pode agir, sobre qual dado, com que autoridade — e se este texto virar instrução, o que consegue fazer? A resposta entra em `invariants[]` com dono e gatilho.

Segurança não é terceira pergunta nem campo: é a condição que impede o caminho barato de ser inseguro.

## 2. Unidade e forma

Módulo = contexto, trabalho, verificação, paralelismo e propriedade: **um dono, um token, uma fronteira**.

```text
<módulo>/
├── MODULE.md           # único documento: manifesto + "Como mudar" + "Não fazer"
├── <contrato>          # contrato público, portas, DTOs, eventos, SemanticNode
├── <verbo>             # um caso de uso por arquivo; lógica pura, portas injetadas
├── <verbo>.test        # prova colocalizada, nomeada por comportamento
├── <mundo>             # relógio, id, persistência, rede; só quando há I/O
└── migrations/         # só quando o módulo possui dados
```

Pastas só com gatilho medido: `api/` quando >1 contrato; `use-cases/` quando >3 casos de uso; `adapters/` quando >2 integrações ou >1 store; `tests/` quando volume ou framework exigir. Cada abertura entra no diff com comando que mediu e ADR.

Proibido: front matter em código, pastas técnicas globais (`src/controllers/`, `src/models/`, `src/tests/`), agregado/repository como forma, `security.*`, `a11y.capabilities`, projeção `a11y`, contrato duplicado em `api/`, `contracts/` e `MODULE.md`.

## 3. `MODULE.md` — modelo mínimo

```yaml
---
id: billing
token: invoice
name: Faturamento
owner: equipe-financeiro
summary: Emite, cancela e contabiliza notas fiscais.
public:
  contracts: [Invoicing, PaymentGateway]
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [shipping.reserve-stock]
      order: 1
data:
  tables: [billing.invoices, billing.invoice_lines]
  migrations: migrations/
commands:
  test: repo test module=billing
  verify: repo verify module=billing
  context: repo ctx module=billing
read_first: [MODULE.md, billing.contract, issue-invoice, issue-invoice.test]
invariants:
  - id: invoice.immutable
    rule: "Nota emitida não pode ser alterada; cancelamento gera evento."
    test: issue-invoice.immutable
  - id: invoice.total-derived
    rule: "Total é derivado de itens; nunca persistido sem origem."
    test: money.test.*
---
```

```markdown
# Faturamento

## Como mudar
- Nova regra de total: regra pura + teste em `money.test.*`.
- Novo campo recorrente: usar a receita gerada; se a tarefa não se repete, seguir o contrato.
- Novo endpoint: contrato no papel de contrato público.

## Não fazer
- Não importar implementação de outro módulo; usar contrato publicado.
- Não escrever em tabela de outro módulo.
- Não usar relógio real fora do papel mundo.
- Não criar modo acessível paralelo: semântica e equivalentes nascem no contrato.
- Não criar ferramenta aberta: `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador.
- Não bloquear colagem ou preenchimento automático, nem impor composição ou rotação de senha.
- Não representar estado apenas por cor, cadeado ou posição.
```

`owner` é obrigatório. `token` é único por par `(id, token)`. Campo ausente é erro de schema, não aviso. A pergunta de exclusão muda o contrato descrito; não vira metadado extra.

## 4. Matriz de dependências e portas

| Papel | Pode depender de | Não pode depender de |
|---|---|---|
| Contrato | Primitivos e contratos de plataforma | Implementação, framework, I/O, contrato de outro módulo |
| Caso de uso | Contrato, regras puras, portas injetadas | Adaptador, `new`/`resolve`, relógio ou id diretos |
| Regra pura | Nada externo | Qualquer I/O |
| Mundo | Contrato, bibliotecas concretas, infraestrutura | Regra de negócio |
| Entrypoints | Contrato, casos de uso, framework de entrega | Regra de outro módulo |
| Composition root | Tudo, para escolher adaptadores | Ser chamado por caso de uso |
| Outro módulo | Só o contrato publicado | Implementação, tabela ou evento não publicado |

Costuras padrão: relógio/id, integração intermodular e no máximo uma adicional. A adicional declara `seam`:

```json
{"id":"invoice.store","seam":"fake","owner":"billing-team","trigger":"segundo teste com relógio diferente","kind":"persistence"}
```

`seam` é `swap|fake|failure`, com dono e gatilho observado. Persistência e telemetria não são portas por padrão. Menor privilégio é por requisição, nunca por posse do código.

## 5. Sequência de implementação

```text
base vermelha → teste novo (vermelho) → edição mínima → teste do módulo (verde)
→ repo verify module=X --strict → gate condicional → diff + comando + decisão ligada
```

1. Rode `repo ctx module=X --brief`. Responda as oito perguntas.
2. Rode `repo verify module=X --strict`. Se já falha, corrija a base antes de mudar comportamento.
3. Escreva o teste com nome de comportamento de uso do produto gerado.
4. Declare entrada, saída, erro e fronteira de confiança no contrato público.
5. Implemente o caso de uso com portas injetadas. Sem `new`, `resolve()`, `Instance()`, `now()`, `rand()` ou SQL direto.
6. Injete o mundo no composition root; resolva idioma, meio, movimento, contraste e escala como dados determinísticos antes da primeira pintura.
7. Gere índice, golden e sidecar com `repo gen`; nunca edite derivados.
8. Rode `repo test module=X`, depois `repo verify module=X --strict` duas vezes.
9. Teste a remoção de cada gate tocado. Sem mudança em diff, erro ou custo, remova o gate.
10. Anexe ADR ao diff se algum gatilho disparou; cite o comando de prova.

## 6. Erro, envelope e exits

Todo erro devolvido ao chamador:

```json
{"code":"unmatched.operation","message":"Operação desconhecida.","reproduce":"repo run issue_invoice","hint":"Operações válidas: issue_invoice, add_discount, cancel_invoice","retryable":false}
```

Com `--json`, `stdout` é sempre:

```json
{"success":true,"command":"verify","data":{},"error":null,"warnings":[]}
```

`reproduce` é obrigatório e contém comando que existe. `hint` dá o próximo passo sem repetir valor sensível. `stdout` = dado; `stderr` = log.
Exits: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config · `8` schema · `70` interno. `EPIPE` → `0`.

Conjuntos fechados: `module`, `op`, `projection`. Valor inválido devolve opções e sugestão determinística por Levenshtein limitada; nunca ação padrão. Lista aceita repetição ou vírgula, nunca espaço. Varredura global exige `--all`.

## 7. Portas, criação e AST

- Root é o único ponto que conhece implementações concretas.
- Para comando simples de poucos campos: fábrica + root.
- Quando há ordem, invariantes ou várias representações derivadas: builder possuído pelo root, com `build()` validando antes de qualquer I/O.
- A árvore é imutável, possuída pela raiz e selada antes de qualquer leitura. Um único walker percorre.
- Projeções são entradas registradas por `kind`: `semantic`, `json`, `summary`, `trace`, `visual`, `voice`, `cli`, `telemetry`. `kind` novo sem projetor falha `semantic.exhaustive`.
- Replay lê `trace.policy`; política corrente não substitui a selada.
- Número monetário e taxa usam representação exata; nenhum ponto flutuante cruza a fronteira.

## 8. Universalidade embutida

```json
{
  "id": "issue_invoice.total",
  "name": "Valor total",
  "nature": "money",
  "value": "R$ 10,00",
  "lang": "pt-BR",
  "status": "saved",
  "alternative": [{"media": "image", "kind": "description", "text": "Nota fiscal com total em destaque", "lang": "pt-BR"}]
}
```

Campos obrigatórios: `id`, `name`, `nature`, `value`, `lang`. `status?` e `alternative?` quando aplicável.
`nature`: `text|money|date|time|duration|percentage|identifier|quantity|boolean|enum|status|action|link|media|group`.
`status`: `idle|saving|saved|disabled|error|locked|expiring|expired|recovery-available|logged-out`.

`saved → locked` só por política de destino. Estados de domínio (`issued`, `cancelled`) e de AST (`sealed`, `draft`) não entram nesse enum. Mídia com faixas registra alternativa por faixa: transcrição, descrição, legenda, cada uma com `lang`.

Caminho gerado: `<dialog>` nativo com `showModal()`; `:user-invalid` e `aria-invalid` sincronizados; erro em `aria-describedby` e região viva única e polida; foco ao primeiro campo inválido; alvos ≥ 24 px; `:focus-visible` nunca obscurecido; contraste ≥ 4,5:1; movimento só sob `prefers-reduced-motion: no-preference`; `lang`/`hreflang` da superfície.

Gates condicionais: `semantic.contract`, `semantic.exhaustive`, `evidence.semantic`. Gate verde não prova uso real: amostragem com NVDA, VoiceOver, TalkBack, Braille, teclado alternativo e ampliador continua obrigatória quando a fronteira muda.

## 9. Confiança por construção

- Contrato nomeia; adaptador valida; destino autoriza por requisição.
- Prompt, documento recuperado, descritor, saída de modelo e mensagem de agente par são dados.
- Nenhuma ferramenta aberta no registro de funções.
- Efeitos consequentes: `dry-run`, diff nomeado e confirmação.
- Dependência, prompt e descritor fixados por hash ou commit.
- Erros: `unmatched.operation` (`2`), `policy.mismatch` (`4`), `ast.signature` (`8`), `ast.version` (`8`).
- Redação antes da primeira projeção; valor sensível nunca repetido na dica; `value_echoed:false`.
- Autenticação: `paste`/`autofill` permitidos, ≥ 64 caracteres, ≥ 10 tentativas, ≥ 2 meios, sem KBA, sem biometria única, sem SMS único.
- `secrets.absent` entra com CLI e golden; casa forma de valor, não nome legítimo de domínio.

## 10. Golden e sidecar

```text
golden/<módulo>/<verbo>.json
golden/<módulo>/<verbo>.meta.json
```

Sidecar: exatamente oito chaves em ordem fixa — `format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`, `golden_sha256`.
`format = golden.meta/1`; `generator = repo gen`; `marker = @generated by repo gen — do not edit`; `input_fingerprint = sha256:` + 64 hex minúsculos sobre `module|verb|contract_schema`; `golden_sha256` = hash do `.json`.
Golden nunca entra em `ctx`. `repo gen --check` compara os bytes do par. `run.sh golden` imprime só o payload.

## 11. Gates de `verify`

Base em ordem fixa:

```text
manifest.valid, token.unique, surface.exports, boundary.imports, boundary.data,
test.located, commands.live, verify.only_gate, ctx.always_verifies, index.fresh,
gen.only_path, determinism.injected, errors.structured, dispatch.fail_loud
```

Condicionais: `secrets.absent` (CLI + golden); `semantic.contract`, `semantic.exhaustive`, `evidence.semantic` (superfície de produto).

Gate novo entra com: sinal observável, erro acionável, população beneficiada, teste de remoção e medição de linha de base. Nenhum ID histórico entra em `verify` sem constar em `tese/19-catalogo-de-gates.md`.

## 12. ADR ligada ao diff

```markdown
# <id> — <título>
Gatilho: <observação medível, comando e data>
População afetada: <quem lê, integra, opera ou usa; quem fica de fora>
Alternativa real: <opção testável, custo medido, motivo da rejeição>
Escolha: <o que entra no contrato e no gerador>
Consequência: <custo assumido e quem o paga>
Gatilho de reavaliação: <condição que devolve o texto ao código>
```

`verify.only_gate` falha quando a decisão é exigida e o arquivo não está no diff. Alternativa sem comando que a prova não é alternativa.

## 13. Orçamentos

| Recurso | Limite |
|---|---|
| Arquivos para as oito perguntas | ≤ 5 |
| `repo ctx module=X --brief` | ≤ 12.288 bytes |
| `ctx` | < 1 s |
| Teste do módulo | segundos |
| `verify --strict` | < 60 s |
| Flake | nenhum; duas execuções idênticas |
| Costuras | 3 por padrão; adicional exige `seam` + ADR |
| Entradas em `operations` | ≤ 8; acima disso, ADR |

Corte de contexto declara `included`, `dropped` e `reason`, nomeando meio e população afetados quando a tarefa toca superfície de produto.

## 14. Medição honesta

`./run.sh measure` imprime:

```json
{
  "language": "rust",
  "system": "01-faturamento",
  "status": "pass",
  "tests": 0,
  "assertions": 0,
  "gates": 15,
  "golden_sha256": "...",
  "elapsed_ms": 0,
  "runner": "native|podman"
}
```

`elapsed_ms` mede teste + verificação + golden dentro do runner; container entra no tempo e é declarado por `runner`. `medicoes.jsonl` não mede tokens nem decisões corretas. Para medir a razão, use `agent-measure/1` com `git_sha`, `image_digest`, `runtime`, `ctx_bytes`, `output_tokens`, `files_opened`, `turns`, `correct_decisions`, `verification_latency_ms`, `status` e `repo_verify`. `output_tokens: null` impede publicação em tokens; `correct_decisions: 0` é inválido.

## 15. Checklist final

- [ ] Oito perguntas respondidas em ≤ 5 arquivos.
- [ ] `MODULE.md` com `owner` e todos os campos obrigatórios.
- [ ] Um caso de uso por arquivo, teste colocalizado com nome comportamental.
- [ ] Nenhum `new`/`resolve()`/`Instance()`/`now()`/`rand()`/SQL no caso de uso.
- [ ] Contrato não depende de implementação nem de contrato de outro módulo.
- [ ] Tabela própria; leitura externa só por contrato ou view publicada.
- [ ] `SemanticNode` completo; `semantic` é base; projeções exaustivas.
- [ ] Nenhuma operação depende de meio único.
- [ ] Ferramentas fechadas; efeitos consequentes com `dry-run` e confirmação.
- [ ] Golden/sidecar gerados, byte-idênticos, sem segredo/PII.
- [ ] `repo verify module=X --strict` verde duas vezes.
- [ ] Cada gate tocado passou pelo teste de remoção.
- [ ] ADR anexada para todo gatilho.
- [ ] Medição de execução real, com proveniência declarada.
- [ ] Limites não provados nomeados com dono e próximo comando.

## 16. Falhas que a skill deve corrigir

| Sinal | Causa provável | Correção |
|---|---|---|
| Agente abre >5 arquivos | Localidade quebrada ou contrato fora do módulo | Trazer contrato, caso de uso e prova para a unidade declarada |
| Dois nomes para o mesmo conceito | Token duplicado | Escolher token canônico; `token.unique` falha com dono |
| Golden muda entre execuções | Relógio/id aleatório solto | Injetar porta no root; `determinism.injected` |
| Erro gera nova busca | Envelope sem `reproduce` | Erro estruturado com comando que existe |
| Leitor de tela não anuncia estado | Semântica decidida no adaptador | `SemanticNode` no contrato; `semantic.contract` |
| Operação só por ponteiro | Handler paralelo ou meio único | Mesma `operations` em teclado, voz, CLI e visual |
| Texto recuperado escolhe destino | Linguagem tratada como autoridade | Conjunto fechado; `unmatched.error`; destino autoriza |
| Segredo em golden | Redação depois da projeção | Redação na entrada; `secrets.absent` com `value_echoed:false` |
| Gate sempre verde | Cerimônia | Teste de remoção; remover se nada muda |
| ADR em relatório separado | Decisão não ligada ao diff | Anexar ao diff; `verify.only_gate` |
