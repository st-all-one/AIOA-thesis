# 07 — Caminho universal: semântica na raiz, não acessibilidade acrescentada

> **Veredito:** a tese não acrescenta acessibilidade à fatia. O caminho padrão já gera o resultado
> utilizável pelos meios disponíveis — teclado, voz, leitor de tela, contraste, movimento reduzido,
> ampliação, texto e CLI — porque a semântica está no dado, não em um componente, `aria-label`,
> checklist ou projeção especial. Tecnologia assistiva continua necessária (CRPD, Art. 2); o que a
> arquitetura remove é a necessidade de adaptação imposta por mau design. Universal é horizonte,
> não selo.

Este documento descreve propriedades do caminho canônico e exceções com ADR. Não cria uma fila de
trabalho, seis camadas de obrigações nem um orçamento de acessibilidade. A pergunta que o orienta é
"quem é excluído por esta decisão, nesta camada, para esta população?", aplicada a código-fonte,
implementação, infraestrutura e produto final.

## 1. Por que `aria-label` é o nível errado

`aria-label` é remédio local. Pode estar errado, desatualizado, não traduzido ou mascarar um
`<label>` visível ausente. O problema real quase nunca é "faltou ARIA": é **semântica decidida
tarde**, no adapter, depois que o dado já perdeu a informação necessária.

Um botão "Salvar" com `aria-label="Salvar"` ainda pode estar:

- fora da ordem de foco;
- com alvo de 20 px;
- com status de salvamento que ninguém anuncia;
- desabilitado sem explicação;
- dependente de cor para indicar erro;
- animado mesmo sob `prefers-reduced-motion`;
- com idioma errado porque o locale veio da sessão.

Nada disso se resolve com mais ARIA, e também não se resolve com uma lista de capacidades
declaradas. Resolve-se com **contrato que já nasce com significado**, do qual as superfícies
derivam. Os sintomas acima são sinais de que o caminho padrão falhou — não categorias de trabalho.

## 2. Duas propriedades, quatro populações

| Propriedade | Pergunta | Mecanismo |
|---|---|---|
| **Invariância semântica** | A mesma verdade tem nome, natureza, valor, idioma, estado e alternativa? | `SemanticNode` no contrato; `semantic` como projeção-base; `semantic.exhaustive` |
| **Equivalência de meios** | A mesma operação pode ser percebida, operada e provada por mais de um meio, sem modo separado? | Teclado, ponteiro, voz e CLI projectam o mesmo `operations`; `visual`, `voice`, `cli` derivam de `semantic` |

As populações são situadas por camada:

| Camada | População | Pergunta de exclusão |
|---|---|---|
| Código-fonte | Desenvolvedores e mantenedores | Nomes inclusivos, Unicode/RTL, mensagens e logs legíveis às 3h, docs em mais de um formato e nível, ferramentas navegáveis por teclado/leitor de tela? |
| Implementação | Integradores, plataforma e, indiretamente, usuários finais | Multimodalidade de entrada/saída, i18n real, hardware antigo, rede lenta, offline, preferências do SO, recuperação de erro, padrões abertos e desempenho? |
| Infraestrutura | Operadores, SREs, sociedade | Jurisdição e residência, custo mínimo, degradação e edge, alertas/dashboards acessíveis, fusos e idiomas de log, sustentabilidade e portabilidade? |
| Produto final | Usuários finais em diversidade | Mesmo fluxo com vários caminhos, sem "versão para deficientes"; interseccionalidade, participação real, situacional, etária, econômica e cultural? |

As duas propriedades atravessam as quatro camadas. Se falham no contrato, `verify` falha; se falham
na operação, não existe meio alternativo; se falham na operação do sistema, um operador é excluído;
se falham no produto, a pessoa precisa consertar o produto.

## 3. Uma verdade, N meios

Reaproveita `seal()`, `walk()` e o registro de funções de
[02-arquitetura.md](02-arquitetura.md) §6:

```text
AST imutável (uma verdade, com SemanticNode)
   ├── projeção semantic  → nome, papel, estado, idioma, equivalências (base obrigatória)
   ├── projeção json      → contrato de dados derivado de semantic
   ├── projeção summary   → resumo determinístico derivado de semantic
   ├── projeção trace     → evidência com política selada
   └── superfícies visual / voice / cli → derivadas de semantic, não fontes de verdade
```

O walker é **o mesmo**. Nenhuma superfície reimplementa a regra nem escreve ARIA para compensar um
dado sem significado. Se um `kind` novo aparecer sem projetor `semantic`, `semantic.exhaustive` falha
antes de existir HTML, fala ou texto de CLI. Não existe saída "normal" e saída "acessível": existe
uma verdade e seus meios.

## 4. O contrato do nó semântico

`SemanticNode` é o contrato mínimo de **qualquer nó com significado**, não DTO de UI:

```text
SemanticNode = {
  id: string,             // token canônico compartilhado com AST, contrato, tabela, teste, CLI e rótulo
  name: string,           // nome legível: o que é, não como se parece
  nature: string,         // papel programaticamente determinável
  value: string,          // equivalente textual do valor
  lang: string,           // idioma daquele texto
  status?: "idle" | "saving" | "saved" | "disabled" | "error" | "locked" | "expiring" | "expired" | "recovery-available" | "logged-out",
  alternative?: string    // texto, transcrição ou descrição para mídia
}
```

Estados de segurança são estados de acesso no mesmo contrato, não categoria à parte: `locked`,
`expiring`, `expired`, `recovery-available` e `logged-out` dizem ao consumidor o que aconteceu e o
que pode ser feito, com `name`/`value`/`lang` e `alternative` quando necessário. Nunca dependem de
cor ou ícone isolado; `expiring` informa o prazo em texto legível, `expired` oferece a recuperação,
e `locked`/`logged-out` dizem como sair ou reentrar sem exigir que a pessoa adivinhe.

### 4.1 Segurança utilizável no mesmo contrato semântico

Segurança utilizável não é uma projeção `security` nem um campo de manifesto: é o mesmo
`SemanticNode` aplicado à autenticação, à recuperação e ao consentimento. Defaults seguros — sem
senha padrão, sem ACL aberta, sem debug ligado por omissão — evitam que o caminho mais barato seja
o inseguro.

| Regra | Como aparece no contrato semântico | Pergunta de exclusão |
|---|---|---|
| Texto simples; copiar/colar e preenchimento automático permitidos | `name` diz o que é pedido e por quê; `value`/`alternative` descrevem a ação; campos não bloqueiam colagem | Quem não consegue decorar ou digitar uma string complexa, com leitor de tela, teclado alternativo ou sob carga cognitiva? |
| Senha longa, sem regras de composição nem rotação arbitrária; ao menos 10 tentativas | `status: "locked"`/`"expiring"`/`"expired"` e `value` com motivo, tentativas restantes e prazo em texto | Quem é empurrado para senhas curtas previsíveis ou trancado por limite cego? |
| Erro acionável: motivo, tentativas restantes e timeout | `message` + `hint` no erro estruturado, `lang` da superfície, sem cor única e sem repetir segredo | Quem fica sem próximo passo quando o erro só diz "falhou"? |
| Pelo menos dois métodos de autenticação; sem KBA/perguntas de segurança | Cada método é uma entrada em `operations`, com o mesmo `id` em AST, CLI, voz e rótulo | Quem não tem o canal único, a memória da resposta secreta ou o dispositivo exigido? |
| Consentimento nunca interrompe o serviço; cancelar tão fácil quanto cadastrar | `status: "recovery-available"` e ações cancelar/sair em `operations`, com o mesmo custo de descoberta de entrar | Quem fica preso a um serviço por não conseguir sair, ou aceita por cansaço? |
| Saída acessível e recuperação sempre nomeada | `status: "logged-out"`/`"locked"` com `alternative` textual e foco enviado ao campo de recuperação | Quem não consegue perceber que sessão terminou ou como voltar? |

Os estados acima viajam no mesmo evento que atualiza a superfície e são verificados pelos gates
condicionais de contrato semântico; não viram `a11y.capabilities`, "modo seguro" separado nem
restrição silenciosa de meio.

Um nó sem `name`, `nature`, `value` ou `lang` é erro de manifesto, não `aria-label` posterior. Mídia
sem `alternative` não passa no contrato — o erro diz qual campo falta e como reproduzir, como
qualquer outro erro estruturado. Estado nunca é representado só por cor; `status` viaja no mesmo
evento que atualiza a superfície. Exemplo concreto:

```text
{ id: "issue_invoice.total", name: "Valor total", nature: "amount", value: "R$ 10,00",
  lang: "pt-BR", status: "saved", alternative: null }
```

O mesmo `id` aparece em AST, contrato, tabela, evento, teste, saída da CLI, documento e rótulo. O
adapter de HTML decide a tag; a decisão de **que informação precisa ser anunciada** já veio do
domínio. Por isso a projeção sobrevive a troca de framework, a outro idioma e a leitor de tela.

## 5. Exceções, não configuração

O caminho padrão já suporta semântica, teclado, contraste, movimento e idioma. `lang` vem da URL da
superfície, nunca do locale do painel do operador. Ordem de foco segue a ordem do DOM; não existe
`a11y.focus_order` configurável nem `tabindex` positivo. Um canvas com equivalente textual
customizado é exceção: entra como renúncia a um meio de uso considerado padrão, com contexto,
população afetada, alternativas descartadas, escolha, consequência e gatilho de revisão, ADR ligada
ao diff e referência no manifesto/índice — não como flag livre.

Preferências de ambiente (movimento reduzido, alto contraste, escala de texto, modo escuro, idioma
do SO, meio de entrada) entram na composição como dados determinísticos aplicados no root, sem FOUC
e sem `style` inline. Se um módulo não consegue seguir o padrão, a exceção é documentada com
população afetada e gatilho de revisão — nunca transformada em opção silenciosa.

## 6. Propriedades do caminho gerado

- **Nativo primeiro e forma canônica gerada:** `<button>`, `<label>`, `<table>` com `th/scope`,
  `<time datetime>`, `<dialog>` modal, popover para superfície não-modal, `:user-invalid`
  sincronizado com `aria-invalid`; `role="dialog"`/`aria-modal`/armadilha manual são anti-padrão.
- **Múltiplos meios de ação e expressão:** a mesma `operations` é operável por teclado, ponteiro,
  voz e CLI; nenhum handler paralelo e nenhum "modo acessível".
- **Múltiplos meios de representação:** texto, estrutura, cor+forma+ícone, voz, resumo e tabela,
  todos derivados de `semantic`.
- **Degradação e desempenho:** funciona em hardware antigo, memória baixa, rede lenta e offline;
  custo de dados é parte do baixo esforço; sem JS, conteúdo público continua utilizável.
- **Preferências do ambiente:** resolvidas no composition root e refletidas no `<html>` sem FOUC;
  movimento só sob `@media (prefers-reduced-motion: no-preference)`.
- **Visibilidade e foco:** validação em `aria-describedby` só enquanto visível; região viva única;
  foco de erro aponta o campo, não o topo da página; alvos ≥24 px, ampliados em ponteiro coarse;
  contraste ≥4,5:1 e `:focus-visible` nunca obscurecido.
- **Idioma:** `lang`/`hreflang` vêm da URL da superfície; o locale do painel pertence ao operador.

## 7. Gates condicionais e evidência

| Gate | Sinal observável | Erro acionável |
|---|---|---|
| `semantic.contract` | Nó com significado sem `id`/`name`/`nature`/`value`/`lang` ou mídia sem `alternative` | "declare `SemanticNode` em MODULE.md" |
| `semantic.exhaustive` | `kind` sem projetor `semantic` | "adicione em registro de funções / semantic" |
| `evidence.semantic` | axe/sniff divergentes ou amostragem com leitor de tela ausente quando o contrato semântico mudou | `reproduce` + golden semântico defasado |

Entram condicionalmente quando há superfície de produto e saem pelo mesmo teste de remoção dos
outros gates. Não medem quantidade de `aria-*`, nem contam capacidades declaradas. Formato do
relatório, igual aos outros gates:

```json
{"id":"semantic.contract","status":"fail","file":"billing/api/invoice-doc.ts","line":42,
 "hint":"nó amount sem name/nature/lang; declare SemanticNode em MODULE.md","ms":12}
```

**Contraste é arbitrado por axe**, que compõe ancestrais; sniff mede alvo, uniformidade e movimento.
Nenhuma das duas sozinha prova uso real: teste manual com NVDA/VoiceOver/TalkBack é amostragem de
universalidade, não burocracia. O golden é da **árvore semântica canônica**, nunca dump de DOM.
`verify` continua o único sinal de pronto; relatório fora dele é informação, não gate.

## 8. Do produto ao código e de volta

```mermaid
flowchart LR
  C["Código: nome inclusivo, erro legível, docs acessíveis"] --> S["SemanticNode"]
  I["Implementação: meios, i18n, degradação"] --> S
  N["Infraestrutura: operador, custo, jurisdição"] --> S
  S --> P["Projeção semantic (base)"]
  P --> J["json / summary / trace / visual / voice / cli"]
  J --> E["golden semântico + axe/sniff + amostragem AT"]
  E --> V["repo verify"]
  V --> Q["Pergunta de exclusão por camada"]
  Q --> C
```

A última seta é a que fecha o sistema: a evidência medida volta ao produto e corrige o contrato —
não vira relatório solto em diretório esquecido.

## 9. Receitas herdam o caminho canônico

**Adicionar campo:** contrato → `SemanticNode` com `id`/`name`/`nature`/`value`/`lang` → teste com
campo vazio/preenchido → todas as projeções regeneram → `repo verify` compara a árvore semântica.
Não existe tarefa "tornar acessível", porque o campo não existe como dado sem semântica.

**Adicionar interação:** registrar uma entrada em `operations` → teclado, voz, ponteiro e CLI são
projeções dessa entrada → `semantic.exhaustive` → amostragem com leitor de tela. Nenhum handler
paralelo, nenhuma capacidade declarada à parte.

**Adicionar mídia:** `alternative` obrigatório no `SemanticNode` → codec gera variantes →
superfícies derivam de `semantic` → gate de PII → amostragem com leitor de tela. Para cada receita,
responda também quem fica de fora na camada tocada.

Os pontos de inserção já presentes nas fatias usam o mesmo conjunto fechado:

```ts
// billing/api/projections.ts
export const PROJECTION_IDS = ["semantic", "json", "summary", "trace"] as const;
// registro de funções: semantic → semanticView(doc), usando o mesmo walk();
// visual/voice/cli derivam de semanticView, não entram no conjunto de verdade
```

```rust
// src/tooling/projections.rs
Projector { id: "semantic", run: semantic_view } // entrada obrigatória; json/summary/trace derivam dela
```

```php
// billing/api/projections.php
'semantic' => static fn (InvoiceDoc $doc): array => semantic_view($doc),
// visual/voice/cli: funções de semantic_view($doc), nunca outra verdade
```

## 10. Anti-padrões

| Anti-padrão | Correção |
|---|---|
| Componente `AccessibleButton` com `aria-label` embutido | `SemanticNode` no contrato; ARIA só exceção com ADR |
| `a11y.capabilities` obrigatório por módulo | Default universal; renúncia a meio padrão como exceção com ADR |
| Seis camadas L0–L5 como filas de trabalho | Duas propriedades: invariância semântica e equivalência de meios |
| Projeção `a11y` ao lado das outras | `semantic` como base das demais; sem "versão normal" e "versão acessível" |
| E2E só no fechamento da fase | Golden semântico em `verify` + axe/sniff + amostragem AT contínua |
| "Para todos" sem população nomeada | Pergunta de exclusão por camada, com participação real da população afetada |
| `role="dialog"` + trap manual | `<dialog>` nativo com `command`/`commandfor` |
| Telas de senha com requisitos de composição, rotação arbitrária ou contagem curta de tentativas | Senha longa permissiva a colagem/autofill, ≥10 tentativas, erro com motivo e tentativas restantes |
| "Tempo esgotado" sem sair, sem recuperação ou com cancelamento mais difícil que cadastro | `status: "expired"`/`"recovery-available"`, consentimento que não interrompe o serviço, cancelar tão fácil quanto entrar |
| Autenticação de canal único ou pergunta de segurança (KBA) | Pelo menos dois métodos em `operations`; `status: "logged-out"`/`"locked"` com próximo passo textual |
| Segredo ou PII no erro "para ajudar o usuário" | Erro redigido: `code`/`file`/`line` e marcador `<redacted:credential>`, com `lang` e dica acionável |

## 11. Norte filosófico

> Universal não é uma camada extra nem um selo: é a garantia de que a verdade já nasce com
> significado, a operação já nasce com equivalentes de uso e nenhuma população precisa consertar o
> produto para participar dele. Se o `SemanticNode` falta, a arquitetura mentiu sobre o que sabe —
> e o gate falha antes da pessoa precisar reclamar. Tecnologia assistiva permanece necessária;
> adaptação imposta por mau design, não.

[Voltar ao índice](README.md).
