# 22 — Universalidade em produto

Universal, nesta tese, é sempre situado por camada. Não é selo, não é projeção paralela, não é plano
de comunicação: é a resposta executada à pergunta "quem fica de fora por esta decisão, nesta camada,
para esta população?". A resposta muda contrato e gerador; quando só gera documento, a decisão ainda
não virou arquitetura ([06 — Universalidade](06-universalidade.md),
[05 — Ciclo de decisão](05-ciclo-de-decisao.md)).

## 1. Quatro camadas e limites

| Camada | População | Limite da decisão | Pergunta de exclusão | Onde a resposta vira código |
|---|---|---|---|---|
| Código-fonte | Desenvolvedores e mantenedores | Token canônico, ordem de leitura, mensagens de erro, idioma, ferramentas | Nomes inclusivos, Unicode e ordem RTL, mensagens legíveis sob carga cognitiva, ferramentas navegáveis por teclado e leitor de tela? | `MODULE.md`, papel de contrato, nome de caso de uso, `hint` do erro |
| Implementação | Integradores, plataforma e, indiretamente, usuários finais | Portas, contratos publicados, serialização, degradação | Multimodalidade de entrada e saída, idioma real, hardware antigo, rede lenta, offline, preferências do sistema, recuperação de erro, padrões abertos? | `SemanticNode`, tabelas `operations` e `policies`, adaptadores escolhidos no root |
| Infraestrutura | Operadores, equipe de operação e sociedade | Custo, jurisdição, residência, observabilidade, resiliência, sustentabilidade | Jurisdição e residência do dado, custo mínimo, degradação em rede lenta, alertas e painéis acessíveis, idioma e fuso de log, portabilidade? | Índice tabela→dono com jurisdição, contrato de comando, saída da CLI sem cor e sem terminal moderno |
| Produto final | Usuários em diversidade situacional, etária, econômica e cultural | Meio de percepção, operação e verificação; recuperação; consentimento | Mesmo fluxo por mais de um meio, sem versão para deficientes, com participação real da população afetada? | `SemanticNode`, `operations`, projeções `visual`, `voice`, `cli`, golden da árvore semântica |

O limite importa porque a pergunta não é respondida uma vez para o sistema inteiro. Uma decisão pode
ser correta no código-fonte e excludente no produto final; nesse caso, o produto não está pronto.
Resiliência e sustentabilidade pertencem à camada de infraestrutura: custo de operação e degradação
também são forma de exclusão quando tornam o serviço inalcançável
([18 — Decisões registradas](18-decisoes-registradas.md) §1).

## 2. As duas propriedades e seus contraexemplos

| Propriedade | Contraexemplo | Mecanismo | Consequência no contrato |
|---|---|---|---|
| Invariância semântica | `aria-label="Salvar"` desatualizado, não traduzido ou escondendo `<label>` visível ausente; estado indicado apenas por cor | `SemanticNode` no contrato; `semantic` como projeção-base; registro exaustivo de projeções | `id`, `name`, `nature`, `value` e `lang` são obrigatórios; `status` e `alternative?` viajam no mesmo evento da superfície |
| Equivalência de meios | Operação só por ponteiro; handlers de teclado e voz paralelos ao de ponteiro; "modo acessível" com segundo caminho | Teclado, voz, ponteiro e CLI projetam a mesma `operations`; `visual`, `voice` e `cli` derivam de `semantic` | Nenhum handler paralelo; `--brief` nunca remove informação necessária a um meio; renúncia é exceção com ADR |

Invariância semântica impede que a informação necessária seja decidida tarde, no adaptador.
Equivalência de meios impede que a operação exista só para quem tem canal específico. As duas
juntas eliminam a fila de adaptação posterior que surge quando a semântica nasce no componente
visual e o leitor de tela recebe um remendo.

## 3. `SemanticNode` com enums

Todo nó com significado tem a mesma forma; não é DTO de interface nem sinalizador de acessibilidade.

```json
{
  "id": "issue_invoice.total",
  "name": "Valor total",
  "nature": "money",
  "value": "R$ 10,00",
  "lang": "pt-BR",
  "status": "saved",
  "alternative": null
}
```

| Campo | Papel | Erro quando ausente |
|---|---|---|
| `id` | Token canônico compartilhado com AST, contrato, tabela, teste, CLI e rótulo | `semantic.contract`: nó sem identificador verificável |
| `name` | Nome legível: o que é, não como se parece | `semantic.contract`: leitor recebe rótulo visual ou vazio |
| `nature` | Papel determinável por programa | `semantic.contract`: projeção não sabe como vocalizar ou formatar |
| `value` | Equivalente textual do valor | `semantic.contract`: valor existe só como cor, imagem ou estado interno |
| `lang` | Idioma daquele texto | `semantic.contract`: pronúncia e formatação ficam a cargo do ambiente |
| `status?` | Estado observável, do conjunto fechado abaixo | `semantic.contract`: estado de acesso, erro ou recuperação some do evento |
| `alternative?` | Texto, transcrição ou descrição para mídia; lista quando há múltiplas faixas | `semantic.contract`: mídia sem alternativa não passa |

O enum fechado de `nature` tem fonte única em [06 — Universalidade](06-universalidade.md): `text`,
`money`, `date`, `time`, `duration`, `percentage`, `identifier`, `quantity`, `boolean`, `enum`,
`status`, `action`, `link`, `media`, `group`. Valor fora do conjunto — inclusive `amount` — é erro de
contrato, não extensão informal: novo valor exige projetor em cada saída e decisão ligada ao diff.
Este capítulo aplica o enum ao produto; não o redefine.

**`status` (conjunto fechado):** `idle`, `saving`, `saved`, `disabled`, `error`, `locked`,
`expiring`, `expired`, `recovery-available`, `logged-out`. Transições são comandos nomeados em
`operations`, com validação no limite; estado nunca é representado apenas por cor, cadeado ou
posição. Estados de domínio (`issued`, `cancelled`, `discounted`) e estado de AST (`sealed`, `draft`)
não são `SemanticNode.status`: pertencem ao contrato de domínio e à trilha selada, respectivamente.
Estados de segurança são estado no `SemanticNode`, não categoria à parte
([07 — Invariante de confiança](07-confianca.md), [23 — Segurança operacional](23-seguranca-operacional.md)).

## 4. Projeções derivadas

As regras de derivação, o diagrama da árvore selada e o erro de exaustividade são definidos em
[06 — Universalidade](06-universalidade.md) §4; aqui elas se aplicam à superfície de produto.

| Projeção | Origem | Uso | Regra |
|---|---|---|---|
| `semantic` | Árvore selada | Base obrigatória: nome, natureza, valor, idioma, estado e alternativas | Nenhuma outra projeção reconstrói a regra |
| `json` | `semantic` | Contrato de dados estável para integradores | Allowlist de campos; PII fora |
| `summary` | `semantic` | Resumo determinístico para `ctx` e operador | Ordem fixa; corte declara `dropped` e `reason` |
| `trace` | `semantic` + resultado + política + assinatura | Evidência reidratável; auditoria e telemetria são projeções dela | Política selada na trilha; `scalar` ou `null`; sem PII |
| `visual` | `semantic` | Superfície visual | HTML nativo antes de ARIA; preferências resolvidas no root, sem flashing |
| `voice` | `semantic` | Superfície por voz | Mesmo `id` e a mesma operação; nome e estado vocalizáveis |
| `cli` | `semantic` | Superfície de operador | Mesmo `id`; saída legível sem cor e sem terminal moderno |

`kind` novo sem projetor falha `semantic.exhaustive` antes de existir superfície
([12 — Construção como AST](12-construcao-como-ast.md), [19 — Catálogo de gates](19-catalogo-de-gates.md)).
`./run.sh demo` imprime a projeção `semantic`; golden é da árvore semântica canônica, nunca dump de
DOM nem envelope da CLI.

## 5. Contrato de interface

| Regra | Forma canônica | Contraexemplo |
|---|---|---|
| Foco | Ordem de foco segue a ordem do documento; `:focus-visible` nunca obscurecido; retorno ao opener | Modal com foco preso atrás do diálogo |
| Diálogo | `<dialog>` nativo com `showModal()`: o navegador torna o exterior inerte; nenhuma armadilha manual | `role="dialog"` em `<div>` com tab trap improvável e foco perdido no fechamento |
| Popover | Popover não-modal nativo quando não há bloqueio; `aria-expanded` e retorno de foco quando aplicável | Overlay que intercepta leitura sem contexto |
| Live region | Declarada antes da mudança, começa vazia; `polite` por padrão; `assertive` raro; nunca `aria-live="assertive"` em `role="alert"` | Status anunciado duas vezes ou não anunciado |
| Contraste | Texto ≥ 4,5:1; texto grande ≥ 3:1; componentes e indicadores de estado ≥ 3:1; cor nunca é único sinal | Erro indicado só por borda vermelha |
| Alvos | ≥ 24 px; 44–48 px em entrada grosseira; espaçamento que evita ativação acidental | Alvo de 20 px em barra de ferramentas |
| Reduced motion | `@media (prefers-reduced-motion: no-preference)` liga animação; MotionPath e transições têm fallback estático | Parallax obrigatório com nausea |
| Formulários | `<label for>`, `aria-describedby`, `aria-invalid` + `aria-errormessage`, resumo de erro com foco após envio, `autocomplete`, `paste` e `autofill` permitidos | `placeholder` como único rótulo e colagem bloqueada |
| Escala e reflow | Texto escala sem perda de conteúdo ou função; 200% sem rolagem horizontal em formulário longo | Layout que corta botão ao ampliar |
| Idioma | `lang` da superfície; datas, números e moeda formatados por política injetada no root | Valor monetário com ponto decimal errado |

O contrato de interface é propriedade do produto gerado, não campo extra de metadado. Quando a
superfície muda, `verify` checa propriedades do produto — nome legível, erro acionável, saída
utilizável — e não presença de checklist
([04 — Contrato e CLI](04-contrato-e-cli.md), [19](19-catalogo-de-gates.md)).

## 6. Ônus da adaptação e reversibilidade

| Regra | Mecanismo | Consequência |
|---|---|---|
| Ônus do sistema | Preferência de idioma, meio, movimento, contraste e escala é dado resolvido no composition root; a pessoa não configura cada funcionalidade | Acomodação não vira trabalho repetido do usuário |
| Transparência | Mudança induzida pela preferência é visível e inspecionável no `SemanticNode` e na saída da CLI | A pessoa sabe o que mudou e por quê |
| Reversibilidade | Toda adaptação pode ser desfeita sem perder dado nem efeito; comando de reversão está em `operations` | Erro de adaptação não prende a pessoa em modo separado |
| Acomodação razoável | Direito individual quando o default não serve; limite de ônus é decisão registrada, não desculpa genérica | Renúncia a meio padrão exige ADR com população afetada e alternativas descartadas |
| Não one-size-fits-all | Universal é horizonte: o default serve mais gente, mas não elimina variação individual | Tecnologia assistiva e interfaces adaptativas continuam necessárias |

Adaptação imposta por mau design — modo separado, segunda senha, passo extra para quem usa leitor de
tela — é recusada. Adaptação legítima é transparente, reversível e nasce do contrato
([18](18-decisoes-registradas.md) §5).

## 7. Amostragem e evidência

Leitores de tela, saída Braille, comandos por voz e ampliadores permanecem necessários. A arquitetura
remove a adaptação imposta por mau design, não a tecnologia que traduz e navega conteúdo.
Contraste é arbitrado por ferramenta de medição; amostragem com NVDA, VoiceOver e TalkBack verifica
uso real. Nenhuma substitui a outra, e nenhuma substitui participação de pessoas diversas na
decisão.

| Etapa | Evidência | Destino |
|---|---|---|
| Medição automatizada | Contraste, alvos, ordem de foco, presença de `SemanticNode`, exaustividade de projeções | `repo verify`, gates `semantic.contract` e `semantic.exhaustive` |
| Teste manual com tecnologia assistiva | Tarefa, participantes, NVDA/VoiceOver/TalkBack, divergência observada | Registro ligado ao diff da mudança que a provocou |
| Julgamento com pessoas | Quem não consegue ler, ouvir, navegar, pagar ou recuperar; o que mudou na operação | ADR com população afetada e alternativas descartadas |
| Retorno ao contrato | `SemanticNode`, `operations`, gerador e golden atualizados | `evidence.semantic` passa; nenhum relatório separado é tratado como pronto |

`evidence.semantic` não prova uso real por todas as populações; ele exige que o achado não seja
perdido entre a descoberta e o código. Gate verde sem amostragem é forma, não resultado
([25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)).

---

[06 — Universalidade](06-universalidade.md) · [19 — Catálogo de gates](19-catalogo-de-gates.md) · [25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)
