# 06 — Universalidade

## 1. Quatro camadas com limites

Universal é sempre situado por camada. A pergunta é a mesma; a população e o limite observável mudam.

| Camada | População | Pergunta de exclusão | Limites numéricos observáveis |
|---|---|---|---|
| **Código-fonte** | Desenvolvedores e mantenedores | Nomes inclusivos, Unicode e ordem RTL, mensagens legíveis sob carga cognitiva, ferramentas navegáveis por teclado e leitor de tela? | ≤ 5 arquivos e 12.288 bytes de `ctx --brief`; ≤ 3 costuras declaradas; 100 % dos casos de uso com teste colocalizado |
| **Implementação** | Integradores, plataforma e, indiretamente, usuários finais | Multimodalidade de entrada e saída, idioma real, hardware antigo, rede lenta, offline, preferências do sistema, recuperação de erro, padrões abertos, performance? | Uma verdade projetada em ≥ 2 meios; latência de `ctx` < 1 s e `verify` < 60 s; nenhuma operação depende de canal único |
| **Infraestrutura** | Operadores, SREs, equipe de operação e sociedade | Jurisdição e residência do dado, custo mínimo, degradação em rede lenta, resiliência, sustentabilidade, alertas e painéis acessíveis, idioma e fusos de log, portabilidade? | Teto de custo e de ações por requisição declarado; todos os alertas com texto e destinatário nomeados; jurisdição registrada por tabela no índice |
| **Produto final** | Usuários em diversidade situacional, etária, econômica, cultural e interseccional | Mesmo fluxo por mais de um meio, sem versão para deficientes, com participação real da população afetada? | Alvo ≥ 24 × 24 px, contraste ≥ 4,5:1 para texto, foco visível com ≥ 3:1 contra adjacente; prefers-reduced-motion respeitado |

A resposta muda contrato e gerador em cada camada. Se a resposta só gera documento, a decisão ainda não virou arquitetura. Interseccionalidade é parte da pergunta, não apêndice: uma pessoa que usa leitor de tela, teclado alternativo e idioma minoritário ao mesmo tempo não é três populações separadas; excluí-la em uma interseção é excluí-la.

Decisão registrada. Os limites são piso de engenharia para a unidade de mudança e para o produto gerado, não selo de conformidade. A alternativa descartada é tratar cada camada como checklist independente, que permite "passar" em código e falhar para quem usa o produto.

## 2. Duas propriedades e contraexemplos

| Propriedade | Pergunta | Mecanismo | Contraexemplo concreto |
|---|---|---|---|
| **Invariância semântica** | A mesma verdade tem nome, natureza, valor, idioma, estado e alternativa? | `SemanticNode` no contrato; `semantic` como projeção-base; registro de projeções exaustivo | `aria-label="Total"` fixado em inglês enquanto o valor muda para "R$ 10,00" em pt-BR; leitor de tela anuncia nome obsoleto e estado `saving` nunca é anunciado |
| **Equivalência de meios** | A mesma operação pode ser percebida, operada e provada por mais de um meio, sem modo separado? | Teclado, ponteiro, voz e CLI projetam a mesma `operations`; `visual`, `voice` e `cli` derivam de `semantic` | Botão de confirmação existe só no ponteiro: handler por `mousedown`, alvo de 20 px e foco fora da ordem do documento; teclado e voz não executam a operação |

Invariância semântica impede que a informação necessária seja decidida tarde, no adaptador. Equivalência de meios impede que a operação exista só para quem tem um canal específico. Nas duas, a correção acontece no contrato e no gerador: nó com todos os campos, entrada em `operations` com o mesmo `id`, saída derivada da mesma árvore. `aria-label` aplicado depois é remédio que pode ficar obsoleto, não garantia.

## 3. `SemanticNode`

Todo nó com significado carrega a mesma forma; não é DTO de interface nem sinalizador de acessibilidade. A definição canônica deste capítulo é a origem do termo no glossário.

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

| Campo | Papel | Regra de falha |
|---|---|---|
| `id` | Token canônico compartilhado com AST, contrato, tabela, teste, CLI e rótulo; derivado de `(contexto, token, kind)`, nunca campo paralelo | Ausente: `semantic.contract` |
| `name` | Nome legível: o que é, não como se parece | Ausente ou vazio: `semantic.contract` |
| `nature` | Papel determinável por programa, do enum fechado abaixo | Fora do enum: `semantic.contract` com valor recebido |
| `value` | Equivalente textual do valor | Ausente: `semantic.contract` |
| `lang` | Idioma daquele texto, etiqueta BCP 47 | Ausente: `semantic.contract` |
| `status?` | Estado observável do enum fechado | Fora do enum ou transição não declarada: `semantic.contract` |
| `alternative?` | Lista de alternativas por mídia; cada entrada tem `media`, `kind`, `text` e `lang` | Mídia sem alternativa: `semantic.contract` com `media` e `kind` |

Enum fechado de `nature` (esta seção é a fonte única; [22 — Universalidade em produto](22-universalidade-em-produto.md) a aplica): `text`, `money`,
`date`, `time`, `duration`, `percentage`, `identifier`, `quantity`, `boolean`, `enum`, `status`,
`action`, `link`, `media`, `group`. `amount` não é valor de `nature`: grandeza monetária usa `money`.
Enum fechado de `status` de `SemanticNode`: `idle`, `saving`, `saved`, `disabled`, `error`,
`locked`, `expiring`, `expired`, `recovery-available`, `logged-out`. Transição declarada no contrato:
`idle → saving → saved`; `saving → error` com `hint`; `saved → locked` só por política de destino.
Estados de domínio (`issued`, `cancelled`, `discounted`) e estado de AST (`sealed`, `draft`) não são
`SemanticNode.status`: vivem em contrato de domínio ou na trilha selada, nunca nesse enum. Mídia com
mais de uma faixa registra uma alternativa por faixa: transcrição para áudio, descrição para imagem,
legenda para vídeo, cada uma com seu `lang`.

Estado nunca é representado apenas por cor, ícone ou posição; viaja no mesmo evento que atualiza a superfície. Erro de autenticação carrega `lang`, motivo, prazo, tentativas restantes e próxima ação no mesmo `SemanticNode`, não em texto solto.

## 4. `semantic` como projeção-base

Uma árvore imutável, possuída pela raiz, é selada antes de qualquer leitura. Um único walker percorre; as projeções são entradas registradas por `kind`.

```text
AST selada (com SemanticNode)
   ├── semantic   → nome, natureza, valor, idioma, estado e alternativas — base obrigatória
   ├── json       → contrato de dados derivado de semantic
   ├── summary    → resumo determinístico derivado de semantic
   ├── trace      → evidência com política selada
   ├── telemetry  → scalar|null derivado da trilha, sem PII
   └── visual / voice / cli → superfícies derivadas de semantic, nunca fontes de verdade
```

Registro de projeções é exaustivo: `kind` novo sem projetor semântico falha antes de existir superfície. Saída real:

```json
{"id":"semantic.exhaustive","status":"fail","file":"projectors.ts","line":28,
 "hint":"kind voice-override sem projetor em registro de funções; adicione projeção derivada de semantic","ms":3}
```

Telemetria e auditoria são projeções da trilha selada, com `scalar|null` e sem PII; nenhuma porta nova é criada apenas para observar. Redação ocorre **antes da primeira projeção**: texto recuperado, descritor externo e dado sensível são validados e redigidos na entrada, e nenhuma superfície deriva de texto recuperado não validado. Golden é da árvore semântica canônica, nunca dump de DOM. Replay lê a política selada na trilha, nunca a política corrente ([12 — Construção como AST](12-construcao-como-ast.md)).

## 5. O caminho gerado

Caminho padrão já nasce utilizável. A lista abaixo é contrato de produto, não opção de verbose:

| Propriedade | Forma gerada | Evidência |
|---|---|---|
| Diálogo de confirmação | `<dialog>` nativo aberto por `showModal()`; navegador fornece inert, top layer, `Esc` e devolução de foco; sem `role="dialog"`, `aria-modal`, focus trap manual ou handler de `Esc` próprio | Teste de teclado e inspeção do DOM |
| Validação | `:user-invalid` para a forma visual e `aria-invalid` sincronizado no mesmo momento; erro em `aria-describedby` e região viva única e polida; foco vai ao primeiro campo inválido após submissão | `axe` e leitor de tela no mesmo campo |
| Alvos | `min-block-size`/`min-inline-size` ≥ 24 px, ampliados em `@media (pointer: coarse)` | `sniff capture` |
| Foco | `:focus-visible` nunca obscurecido; se `outline: none`, substituto com ≥ 3:1 contra adjacente | `sniff check` |
| Contraste | Texto ≥ 4,5:1, incluindo ancestrais compostos | `axe` |
| Movimento | Animação só sob `@media (prefers-reduced-motion: no-preference)`; estado final preservado quando motion é desligado | `sniff check` com preferência de movimento reduzido |
| Idioma e preferências | `lang`/`hreflang` vêm da superfície; preferências resolvidas no composition root antes da primeira pintura, sem flashing | Inspeção do `<html>` no primeiro frame |

Contraexemplo clínico: botão "Salvar" com `aria-label` correto, porém fora da ordem do documento, alvo de 20 px, sem `:focus-visible` e com `aria-invalid` ausente enquanto a borda vermelha aparece. Quem usa teclado não sabe onde o foco está; quem usa leitor de tela não ouve o erro; quem usa ponteiro erra o alvo. Corrigir o `aria-label` não resolve nenhuma das três falhas.

## 6. Por que não existe projeção `a11y` nem selo

`aria-label` é remédio local: pode estar desatualizado, não traduzido ou mascarar `<label>` visível ausente. O defeito real é semântica decidida tarde. Criar projeção `a11y` ao lado das outras produziria "versão normal" e "versão acessível" divergentes, além de uma fila de trabalho que a tese rejeita. O mesmo raciocínio vale para campos `universal.*`, `a11y.capabilities`, seis camadas de maturidade ou selo de conformidade: medem disciplina ou forma, não resultado gerado.

Renúncia a um meio considerado padrão é exceção com população afetada, alternativas descartadas e decisão ligada ao diff — nunca opção silenciosa. Universal permanece horizonte: gate nenhum prova uso real por todas as populações.

## 7. Segurança utilizável e ônus da adaptação

Estado de acesso é estado no `SemanticNode`, não categoria à parte: `locked`, `expiring`, `expired`, `recovery-available` e `logged-out` dizem o que aconteceu e o que pode ser feito, em texto, no mesmo idioma da superfície. Erro carrega motivo, prazo e próxima ação. A mesma operação de autenticação é operável por teclado, voz, ponteiro e CLI, sem handler paralelo ([07 — Invariante de confiança](07-confianca.md)).

A pergunta de exclusão não usa metáfora: quem fica de fora quando o único meio é SMS, quando o código depende de visão, quando a biometria falha com luvas, quando o teclado pequeno impede a digitação ou quando a recuperação exige nove telas? Se a resposta não alterou `SemanticNode` nem `operations`, ainda não virou arquitetura.

**Ônus da adaptação é do sistema.** Quando a superfície precisa mudar para uma pessoa participar, a mudança é visível, inspecionável e reversível; a pessoa não é obrigada a justificar a adaptação nem a arcar com o custo de mantê-la. Acomodação razoável é direito individual com limite de ônus demonstrável, não favor concedido por meio de formulário. Decisão registrada: preferências de ambiente são dados determinísticos resolvidos no composition root; a alternativa descartada é modo acessível paralelo, que cria duas verdades e transfere o ônus para quem usa.

## 8. Gates condicionais e evidência

| Gate | Sinal observável | Erro acionável | Condição |
|---|---|---|---|
| `semantic.contract` | Nó sem campo obrigatório, `nature`/`status` fora do enum, mídia sem `alternative` | Campo, valor recebido, arquivo e linha | Contrato público com nó de significado |
| `semantic.exhaustive` | `kind` sem projetor `semantic` | `kind`, registro de funções e próximo comando | Árvore selada com projetores registrados |
| `evidence.semantic` | axe/sniff divergentes ou amostragem com leitor de tela ausente após mudança do contrato semântico | `reproduce` e golden semântico defasado | Superfície de produto derivada de `semantic` |

Entram quando há superfície de produto e saem pelo teste de remoção: se nenhum erro, custo ou uso muda, o gate sai. Não medem quantidade de `aria-*`, nem contam capacidades declaradas, nem provam uso real. Contraste é arbitrado por `axe`, que compõe ancestrais; `sniff` mede alvo, foco e movimento. Nenhuma das duas substitui amostragem com NVDA, VoiceOver e TalkBack, com participação de pessoas diversas e interseccionais; quando a amostragem encontra divergência, volta ao contrato como decisão ([25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)).

## 9. O que a tecnologia assistiva continua fazendo

Leitores de tela, saída Braille, comandos por voz e ampliadores permanecem necessários. A arquitetura remove a adaptação imposta por mau design, não a tecnologia que traduz e navega conteúdo. Nenhum gate, nenhum selo e nenhuma projeção elimina a necessidade de AT; nenhuma substitui participação de pessoas na decisão. O produto nasce utilizável pelo caminho padrão e continua aberto a tecnologia que a pessoa escolhe.

---

[03 — Modelo de módulo](03-modelo-de-modulo.md) · [05 — Ciclo de decisão](05-ciclo-de-decisao.md) · [07 — Invariante de confiança](07-confianca.md)
