# 02 — Arquitetura

## 1. Forma

**Monólito modular com fronteiras físicas e contratos explícitos.** A fronteira é paga uma vez, em
código, dentro de um único repositório: sem taxa de rede, sem versionamento entre serviços, sem
consistência eventual, sem deploy coordenado. Microserviço é exceção que exige evidência de escala,
propriedade de time ou isolamento de falha — e uma página de decisão ligada ao diff.

## 2. O módulo

O módulo é ao mesmo tempo unidade de contexto, trabalho, verificação, paralelismo e propriedade.
Um dono, um token, uma fronteira. Todo crossing passa pelo **papel de contrato público declarado
no manifesto**; `api/` é apenas uma forma opcional de hospedá-lo.

```text
<module>/
├── MODULE.md            # único documento do módulo: frontmatter curto + prosa curta
├── <contrato>           # papel de contrato público: portas, DTOs, eventos
├── <verbo>              # papel de caso de uso: uma operação por arquivo, nomeada por verbo
├── <adaptador>          # papel de mundo: entrypoints, persistência, relógio/id reais
└── <verbo>.test         # papel de prova: colocalizado com o caso de uso
```

Os **papéis** são obrigatórios; as pastas não. Comece plano, na raiz do módulo. Abra `api/`,
`use-cases/`, `adapters/` e `tests/` só quando volume ou evidência justificar: mais de três casos
de uso, mais de duas integrações externas ou mais de um store, mais de um arquivo de contrato, ou
quantidade de testes/framework que exija separação. Gates leem os papéis declarados no manifesto
e no índice gerado, nunca nomes de pasta. Código não tem frontmatter nem cabeçalho de papel.

Não existem pastas técnicas globais (`src/controllers/`, `src/models/`, `src/tests/`) reunindo
pedaços de várias features. `domain/`, `ui/` e `recipes/` entram só quando há necessidade real.

## 3. Camadas e dependências

| Papel | Pode depender de | Não pode |
|---|---|---|
| Contrato público | Tipos primitivos, contratos de plataforma, contratos de outros módulos | Implementação, framework, I/O |
| Caso de uso | Contrato publicado, portas injetadas, regras puras | Adaptador, `new`/`resolve`, relógio/id diretos |
| Mundo adaptado | Contrato publicado, libs concretas, infraestrutura | Regra de negócio |
| Composition root | Tudo, para escolher implementações e resolver preferências de contexto | Ser chamado por caso de uso |
| Outro módulo | Apenas o contrato publicado deste módulo | Implementação, tabela, evento não publicado |

A interface mora do lado de quem define o significado, não de quem implementa o I/O. Orçamento:
**três costuras declaradas** — relógio/id, integração intermodular e no máximo uma `seam` nomeada
com ADR. Persistência e telemetria não são portas por padrão; `ports.budget` é condicional, com
gatilho na segunda costura ou em porta sem `seam`.

## 4. Dados com dono

- Cada módulo declara `owner` e suas tabelas no manifesto.
- Nenhum outro módulo escreve diretamente nesse schema — nem por SQL cru, nem por ORM.
- Leitura entre módulos passa por contrato ou por view explícita publicada.
- O índice registra tabela → módulo dono; um guard verifica o SQL/ORM, não só os imports.
- Pergunta de exclusão nesta camada: quem não consegue ler, corrigir ou transportar este dado —
  por idioma, formato, residência ou custo de acesso? O índice expõe o par `(id, token)` e o dono
  de cada tabela, incluindo a jurisdição aplicável quando o dado tiver residência fixada.

Sem isso a fronteira é só de código: o agente "resolve" uma integração com `SELECT` e cria
acoplamento invisível ao AST.

## 5. Despacho por dado

Quando há variação real, o comportamento é tabela, não `if`:

| Tabela | Conteúdo |
|---|---|
| `operations` | `id → {run, error, terminal}` |
| `adapters` | `porta → implementação`, escolhida no composition root |
| `policies` | regras puras por operação, sem I/O |
| `events` | `schema: event/1`, `listeners`, `operation.id`, `order`; todo listener referencia operação declarada |

Um registry executa; pedido sem casamento cai em `unmatched.error` com as opções válidas; pipeline
sem passo terminal é erro de manifesto. Evento sem emissor, listener ou posição declarados cai em
erro estruturado; `event_id` é `trace.signature` e reemissão não produz segundo efeito. Para CRUD
trivial, uma tabela e um `run()` bastam — o kernel é opt-in, não taxa fixa. O nome unificado é
**registro de funções**; não use Bridge, Strategy, projeção e `strategies` como quatro conceitos
para a mesma coisa.

## 6. AST, projeções e trilha

Quando o conteúdo é estruturado, ele é uma árvore de dados imutável possuída pela raiz:

- nó é dado puro, sem `add`/`remove`; `seal()` congela a árvore;
- todo nó com significado carrega `SemanticNode = {id, name, nature, value, lang, status?, alternative?}`:
  nome legível, natureza programaticamente determinável, valor textual equivalente, idioma, estado
  quando muda e alternativa para mídia — não é flag de UI;
- um **walker único** percorre; projeções são funções registradas por `kind` no registro de funções;
- `semantic` é a projeção obrigatória e é a base da qual `json`, `summary`, `trace`, `visual`,
  `voice` e `cli` derivam; registro de projeções é **exaustivo**: `kind` novo sem projetor
  semântico falha antes de existir superfície;
- política de renderização é versionada e selada na trilha; replay usa a política selada;
- PII não entra em projeção pública, telemetria, log ou URL — ator é representado por hash.

Uma verdade, N meios. A projeção nunca reconstrói a regra nem cria uma "versão acessível": lê a
AST. Acessibilidade deixa de ser uma das saídas e passa a ser condição de possibilidade de todas.
### 6.1 Três fronteiras de confiança

A árvore é dado; a confiança não é um quarto ramo dela. As três fronteiras abaixo atravessam o mesmo AST, as mesmas projeções e os mesmos gates; nenhuma vira módulo `security`, projeção `security` ou campo `security.*` no manifesto.

| Fronteira | Regra na forma canônica | Onde falha |
|---|---|---|
| **Linguagem** | Prompt, documento recuperado, descritor de ferramenta/MCP, saída do modelo e mensagem de agente par são dados. Só contrato declarado + registro fechado autorizam operação; o que não casa falha com `unmatched.error` e opções válidas. | Texto de entrada que escolhe verbo, destino, gate ou permissão por conta própria — inclusive dentro de `SemanticNode.value`. |
| **Efeito** | O caso de uso não nomeia caminho, comando de shell, credencial ou destino; o adaptador valida com o contrato antes de agir. Efeito destrutivo/consequente passa por `dry-run` + confirmação humana; bordas ficam no composition root. | Adaptador que aceita destino livre do modelo ou executa sem confirmação quando o contrato exige. |
| **Proveniência** | Prompt, ferramenta e dependência externa são fixados por hash/commit e registrados na trilha. Saída do próprio run não é promovida a verdade; protocolo injetado é público, não segredo. | Trecho de run realimentado como manifesto, ou prompt externo sem versão fixada. |

A pergunta de exclusão destas fronteiras é a mesma das outras: um default inseguro ou uma barreira de segurança evitável exclui quem tem menos tempo, menos memória, outro idioma, outro meio de entrada ou nenhum canal de recuperação. Detalhe normativo em [segurança por construção](../20-seguranca-por-construcao.md).

## 7. CLI como superfície

Uma CLI (`repo`) é o único caminho para gerar, contextar, testar e verificar. `stdout` é dado,
`stderr` é log; envelope `--json`; exit codes congelados; conjuntos fechados com sugestão; varredura
global exige escopo; saída longa é orçada e declara o que foi descartado. `--brief` é default e
`--full-content` é opt-in. Para operadores, a mesma saída precisa ser legível sem cor, sem depender
de terminal moderno e com idioma/fuso explicitados; alertas e runbooks seguem a mesma regra.

`ctx` devolve o pacote mínimo e **termina com o comando de prova**. `verify` é o único sinal de
pronto: ordem fixa dos gates, relatório acumulado, tempo por gate, erro com arquivo/linha/hint.
Os tetos de efeito e consumo são parte desta superfície: `ctx` é orçado e declara `included`/`dropped`/`reason`; `verify` e toda operação têm limite de tempo e custo explícitos, não surpresa. `run` responde a operações do registro fechado, nunca a caminho, URL, comando de shell, credencial ou destino nomeados pelo modelo — adapters validam antes de qualquer escrita, envio ou chamada externa. Efeito destrutivo ou consequente só sai de `dry-run` com confirmação humana, e o envelope reporta o que foi validado e o que ficou pendente. Erro de efeito usa o mesmo envelope estruturado, com dica redigida, sem repetir segredo ou PII.

## 8. Handoff e memória

Handoff é derivado, orçado e byte-estável para os mesmos inputs; retomada não refaz a busca.
Mutação em memória persistente passa por proposta → aceite. A fonte do agente é read-only para a
ferramenta; confiança, papel e expiração são projeções, nunca campos gravados. Nada disso entra sem
um produto real que precise. Registre `lang`, meio preferido e preferências de contexto (movimento,
contraste, tamanho de texto) como dados da composição, não como estilo aplicado depois.

## 9. Como as peças se ligam

```mermaid
flowchart LR
  A["CLI repo"] --> B["Despacho por dado"]
  B --> C["Caso de uso"]
  C --> D["Portas injetadas"]
  D --> E["Adaptadores"]
  C --> F["AST selada + SemanticNode"]
  F --> S["Projeção semantic (base)"]
  S --> G["json / summary / trace / visual / voice / cli"]
  F --> S2["Pergunta de exclusão por camada"]
  S2 --> J
  C --> H["Eventos ordenados"]
  H --> I["Outro módulo"]
  A --> J["Gates + índice"]
  J --> K["verde = pronto + menos adaptações impostas"]
```

## 10. Limites

A arquitetura não promete consistência distribuída, não elimina complexidade de domínio, não
substitui revisão de efeito consequente, não garante que uma decisão seja universal para todas as
populações nem substitui teste com pessoas reais. Ela só garante que o próximo passo correto é
barato de encontrar, executar e provar — e que a pergunta "quem fica de fora?" foi feita em cada
camada. Universal é horizonte, não selo.

## 11. Justificativas e exemplos comparativos

### 11.1 Fronteira: importar implementação × importar contrato

```ts
// Ruim: payments conhece o adapter de billing
import { InvoiceRows } from '../../billing/adapters/in-memory-invoices';

// Canônico: payments conhece só o evento publicado
import { InvoiceIssued } from '../../billing/api/events';
```

O primeiro cria acoplamento com a forma de persistir; trocar o adapter quebra outro módulo. O
segundo congela só o significado. Por isso `surface.exports` e `boundary.imports` existem: a
fronteira é paga uma vez e verificada por gate, não lembrada por disciplina. `api/` aqui é
hospedagem opcional escolhida pelo volume do exemplo, não pasta obrigatória.

### 11.2 Despacho: corrente de `if` × tabela

```text
Ruim:
  if (op === 'issue') ... else if (op === 'cancel') ... else ...

Canônico:
  operations = {
    issue_invoice:  { run: issue,  error: 'E_ISSUE',  terminal: true },
    cancel_invoice: { run: cancel, error: 'E_NOT_FOUND', terminal: true }
  }
  dispatch(op, input) → operação ou E_UNMATCHED com as opções válidas
```

A corrente de `if` esconde o comportamento no controle de fluxo: novo verbo exige editar o centro e
o agente precisa ler tudo. A tabela — o registro de funções — é descoberta, testável e exaustiva.
Gerou um `kind` novo sem projetor semântico? `dispatch.fail_loud` e `semantic.exhaustive` falham
antes do runtime.

### 11.3 Dados: `SELECT` direto × porta

```sql
-- Ruim: outro módulo resolve a integração por SQL
SELECT * FROM billing.invoices WHERE id = $1;
```

```text
Canônico: Invoices.get(id) — porta pertencente ao dono do dado
```

O `SELECT` invisível ao AST é acoplamento que o gate de imports não pega. `boundary.data` existe
para tornar esse ato falhável com tabela, arquivo e linha — não para discutir propriedade em
reunião.

### 11.4 AST: mutável × selada

```text
Ruim:  doc.lines.push(line)  →  duas projeções veem árvores diferentes
Canônico: build → seal() → walk() → semantic(doc) → demais projeções
```

A árvore mutável permite que o estado mude entre leituras; replay com política diferente muda o
resultado sem erro. `seal()`, política versionada e projeções exaustivas transformam "uma verdade,
N meios" em propriedade verificável, não promessa.

### 11.5 CLI: stdout misto × envelope

```text
Ruim:
  console.log("iniciando...")
  console.log(JSON.stringify(invoice))

Canônico:
  stdout = {"success":true,"command":"run","data":{"invoice":...},"warnings":[]}
  stderr = "iniciando..."
```

Uma máquina que consume a saída não deve adivinhar qual linha é dado. Como o envelope é igual em
todos os verbos, o agente aprende o contrato uma vez e reusa em todos — e o operador lê a mesma
saída sem cor e com idioma explícito.

### 11.6 Forma de deployment

| Forma | Descoberta | Decisão | Verificação | Quem fica de fora | Quando usar |
|---|---|---|---|---|---|
| Monólito clássico | Alto: pastas técnicas | Ambígua | Suíte completa | Quem não conhece a taxonomia local | MVP descartável, transitório |
| **Monólito modular** | Baixo: token + manifesto | Um caminho gerado | `verify module=X` | Quem não pode ler o contrato publicado | **Linha de base** |
| Microserviços | Alto: vários repos/versões | Contrato congelado, integração cara | Teste + contract + e2e distribuído | Organizações pequenas, jurisdições sem provedor regional, operadores sobrecarga | Escala, dono ou falha isolada com evidência |

O monólito clássico paga a taxa da descoberta; o microserviço paga a fronteira multiplicada; o
monólito modular paga a fronteira uma vez. Daí a escolha — não por gosto, mas pelos três custos.
Para qualquer forma, registre: custo mínimo de operação, residência de dados e jurisdição,
degradação em rede lenta/hardware antigo, acessibilidade dos dashboards/alertas e consumo
energético. A fronteira é paga uma vez; a exclusão também precisa ser paga uma vez, na decisão,
não transferida para quem opera ou usa.

## 12. Norte filosófico aplicado à forma

Cada seta do diagrama §9 existe para responder uma das sete perguntas do agente sem memória e à
pergunta de exclusão da camada correspondente. Se uma seta não responde nenhuma, é cerimônia e deve
sair. Fronteira boa é fronteira que o agente e o operador enxergam sem abrir o módulo vizinho — e
que o gate defende sem conversa.

O caminho gerado já produz semântica, equivalentes de uso e erro acionável; não existe uma etapa
"tornar universal" nem uma projeção `a11y` ao lado das outras. O que
[07-acessibilidade.md](07-acessibilidade.md) descreve são as propriedades do caminho padrão e as
exceções com ADR, não uma fila de trabalho.
