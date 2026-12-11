# 02 — Padrões e avaliação: o piso de conformidade e o norte de design universal

Este documento fixa a diferença entre **conformidade** (o que pode ser provado contra uma norma) e
**universalidade** (o que uma pessoa consegue usar sem adaptação prévia). Ele é leitura de apoio para
[`01-definicoes-e-principios.md`](01-definicoes-e-principios.md) e é usado por
[`04-integracao-na-arquitetura-ai-first.md`](04-integracao-na-arquitetura-ai-first.md). Convenção do
corpus: **Fonte diz** = paráfrase ou citação literal atribuída; **Síntese nossa** = inferência para
esta tese. Todas as fontes foram acessadas em **2026-12-11**; citações literais aparecem no idioma
original e com a fonte imediatamente após o trecho. Nenhuma citação foi traduzida e reatribuída.

## 1. Dois níveis que não se confundem

### 1.1 O piso: conformidade legal

**Fonte diz.**

- A [Introdução à Acessibilidade Web da W3C](https://www.w3.org/WAI/fundamentals/accessibility-intro/)
  afirma que padrões internacionais definem o que é necessário para acessibilidade e que a
  acessibilidade é exigida por lei em muitas situações. A mesma página recomenda incorporar
  acessibilidade desde o início do projeto, para não refazer trabalho depois.
- O [WCAG 2.2](https://www.w3.org/TR/WCAG22/) organiza 13 diretrizes sob quatro princípios e define
  critérios de sucesso testáveis nos níveis A, AA e AAA. É o modelo que determina "conformidade": o
  conteúdo precisa satisfazer os critérios aplicáveis. A especificação adverte, com todas as
  palavras, que seguir as diretrizes “will not address every user need for people with these
  disabilities” ([WCAG 2.2, Abstract](https://www.w3.org/TR/WCAG22/)), e que “even content that
  conforms at the highest level (AAA) will not be accessible to individuals with all types,
  degrees, or combinations of disability” ([WCAG 2.2](https://www.w3.org/TR/WCAG22/)).
- O [visão geral de WCAG da W3C](https://www.w3.org/WAI/standards-guidelines/wcag/) registra que
  WCAG 2.0, 2.1 e 2.2 são padrões coexistentes e backwards compatible; que WCAG 2.2 é idêntico a
  ISO/IEC 40500:2025; e que a versão 2026 de EN 301 549 usa WCAG 2.2.
- O [EN 301 549 V4.1.1 (2026-09)](https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf)
  é um *Harmonised European Standard* para requisitos de acessibilidade de produtos e serviços TIC.
  Seu foreword diz que os clauses 9, 10 e 11 foram atualizados para alinhar com WCAG 2.2, e que os
  anexos ZA e ZB mapeiam requisitos mínimos das Diretivas (EU) 2016/2102 e (EU) 2019/882. O texto
  condiciona a presunção de conformidade à citação do documento no *Official Journal of the
  European Union*.
- A [página da Comissão Europeia sobre a Diretiva e a harmonização](https://digital-strategy.ec.europa.eu/en/policies/web-accessibility-directive-standards-and-harmonisation)
  explica que um padrão harmonizado confere “presumption of conformity” sob a WAD, que nem todas
  as versões de EN 301 549 são harmonizadas, que EN 301 549 contém requisitos fora do WCAG e que
  satisfazer os critérios do WCAG não garante, por si só, essa presunção. A página lista v3.2.1 como
  última versão harmonizada; a visão geral da W3C, atualizada depois, já descreve a versão 2026 com
  WCAG 2.2.

**Síntese nossa.** O piso responde a uma pergunta jurídica e provável: *esta versão deste produto
pode ser declarada conforme sob a norma invocada?* Ele é necessário porque sem ele não há
fronteira auditável nem defesa contra regressão. Ele é insuficiente porque (a) o próprio WCAG
admite não cobrir todas as necessidades, (b) o status legal depende de versão e de citação no
diário oficial — não do título do PDF — e (c) conformidade é uma propriedade de um artefato
avaliado, não uma garantia de que o caminho usual de uso seja utilizável. Na tese, "passou no gate"
deve significar *não violou o mínimo*, nunca *está pronto para pessoas*.

### 1.2 O norte: design universal

**Fonte diz.**

- A [ISO 9241-210:2019](https://www.iso.org/standard/77520.html) fornece requisitos e
  recomendações para princípios e atividades de *human-centred design* ao longo do ciclo de vida de
  sistemas interativos; não detalha métodos e foi confirmada em 2025.
- A [ISO 9241-20:2021](https://www.iso.org/standard/80709.html) introduz a importância da
  acessibilidade na interação humano-sistema, discute a relação entre os princípios da série ISO
  9241 e acessibilidade, descreve atividades dos processos de ISO 9241-210 focadas em acessibilidade
  e aponta normas relevantes.
- A [ISO 9241-171:2025](https://www.iso.org/standard/86308.html) especifica requisitos e diretrizes
  para software acessível a “the widest range of physical, sensory and cognitive abilities”,
  incluindo incapacidades temporárias ou situacionais e pessoas idosas; complementa a usabilidade
  geral tratada por ISO 9241-11 e ISO 9241-210 e não trata do comportamento de tecnologias
  assistivas.
- A [Introdução da W3C](https://www.w3.org/WAI/fundamentals/accessibility-intro/) registra que
  acessibilidade também beneficia quem não tem deficiência: dispositivos pequenos, envelhecimento,
  incapacidade temporária, limitação situacional e conexão lenta.

**Síntese nossa.** O norte responde a uma pergunta diferente: *quantas pessoas conseguem perceber,
operar, compreender e verificar este sistema sem precisar pedir uma versão especial?* As três ISOs
dão o arcabouço: 210 é o processo (centrar o design nas pessoas e no contexto durante o ciclo), 20 é
a ponte (acessibilidade dentro da ergonomia da série), 171 é o alvo de software (a maior amplitude
de habilidades, incluindo as transitórias). Design universal incumbência sobre o **caminho
padrão**; conformidade incumbência sobre a **fronteira legal**. Uma não substitui a outra.

| Pergunta | Piso (WCAG / EN 301 549) | Norte (design universal) |
|---|---|---|
| O que pergunta | O critério aplicável foi satisfeito? | A pessoa consegue usar sem adaptação? |
| Unidade | critério de sucesso, cláusula, anexo | capacidade de interação em contexto |
| Tempo | auditoria em um ponto no tempo | propriedade do caminho gerado por default |
| Falha | não conformidade | necessidade de contorno, ajuda ou versão especial |
| Evidência | relatório de conformidade | uso real por diferentes meios e pessoas |

## 2. POUR como modelo de capacidade, não checklist

**Fonte diz.** Os [Princípios de Acessibilidade da W3C](https://www.w3.org/WAI/fundamentals/accessibility-principles/)
apresentam os requisitos fundamentais agrupados em percepção, operação, compreensão e robustez, e
insistem que conteúdo, agentes de usuário e ferramentas de autoria funcionam juntos. O
[WCAG 2.2](https://www.w3.org/TR/WCAG22/) descreve quatro camadas: os quatro **princípios** são a
fundação; as 13 **diretrizes** são metas e *não são testáveis*; os **critérios de sucesso** são
testáveis e servem a especificação, compras, regulação e contratos; as **técnicas** suficientes e
advisory são informativas e podem ir além do exigido pelo critério.

**Síntese nossa.** POUR não é um formulário de quatro caixas nem uma sequência de tarefas. É um
modelo de **capacidades que o sistema deve oferecer a qualquer meio de interação**:

| Capacidade | Pergunta que o projeto deve responder | Falha típica quando tratada como checklist |
|---|---|---|
| **Perceivable** — recebível | Por quais modalidades esta informação pode ser recebida? | `alt` preenchido só para passar no auditor, enquanto a estrutura visual continua irreversível |
| **Operable** — acionável | Quais entradas, tempo e movimentos bastam para agir? | Funciona com mouse; "teclado" vira item marcado sem teste de foco |
| **Understandable** — compreensível | A pessoa consegue prever, ler e corrigir? | Texto técnico e mensagem de erro por cor apenas |
| **Robust** — interpretável | Uma ferramenta diferente consegue obter nome, papel, valor e estado? | `<div role="button">` sem comportamento de botão |

A distinção importante é metodológica: diretrizes não são testáveis; critérios são. Para a tese,
POUR deve orientar a **geração** — "por quais meios esta verdade pode ser percebida, operada,
compreendida e verificada?" — e os critérios devem orientar a **verificação**. Quando POUR vira
lista de tarefas, o recomendado advisory (que é onde boa parte da qualidade mora) desaparece e o
projeto otimiza para o critério mais barato de automatizar.

## 3. O que o guia local `modern-web-guidance/accessibility` recomenda

Fonte: guia local `modern-web-guidance/accessibility`, em
`/tmp/mwg-guide-2061633-1796992193028.md` (retrieved localmente; não é URL externa). O guia começa
com a frase literal: “Accessibility is the minimum, not the ceiling. Conformance to standards is the
floor; aim for genuine usability.” ([guia local, abertura](/tmp/mwg-guide-2061633-1796992193028.md)).
O resumo abaixo cobre os pontos que a tese usa nas discussões de arquitetura.

- **HTML nativo antes de ARIA.** Elementos e atributos nativos já trazem papel, comportamento e
  suporte a teclado: use `<button>`, não `<div role="button">` ou `<a role="button">`.
  `required` já implica `aria-required`; não duplique ARIA redundante. ARIA é necessário quando
  HTML não oferece o widget — o próprio guia cita navegação por abas como exemplo. Aplicar papel
  interativo a um elemento estrutural pode destruir a semântica do contêiner.
- **Foco e teclado.** A ordem de `Tab` deve seguir a sequência de leitura; `tabindex="0"` apenas
  quando o elemento recebe papel interativo e não é focável por padrão; elementos estáticos e
  ocultos não entram na ordem. O guia marca como mandatório **não usar `tabindex` positivo**: ele
  cria uma ordem que não corresponde à intenção nem à expectativa. Ao abrir um diálogo, o foco vai
  para ele e, ao fechar, volta para o gatilho. Para widgets customizados sem equivalente nativo,
  `Enter` em `keydown` e `Espaço` em `keyup` replicam o `<button>`; não adicione esses handlers a
  elementos nativos.
- **Indicador de foco.** Estilize `:focus-visible`, não `:focus`, e prefira o indicador nativo do
  navegador. Se `outline: none` for usado, o substituto deve ter contraste mínimo de 3:1 contra o
  conteúdo adjacente; use `outline` (com fallback para `forced-colors` se precisar de `box-shadow`)
  e `outline-offset`.
- **Tamanho de alvo.** Alvos de ponteiro com pelo menos **24 × 24 px CSS** (WCAG 2.2, 2.5.8 AA),
  com exceções de espaçamento — círculo de 24 px centrado no alvo sem intersectar outros alvos —,
  controle equivalente, texto inline, controle do agente e essencialidade. O guia recomenda
  aumentar alvos em ponteiros grossos com `@media (pointer: coarse)`; o limite **44 × 44 px** é o
  critério 2.5.5 (AAA) do [WCAG 2.2](https://www.w3.org/TR/WCAG22/), não o mínimo do AA. Use
  `min-block-size`/`min-inline-size` ou padding, não `width`/`height` fixos. `touch-action: none`
  não deve desligar rolagem de gestos customizados.
- **Regiões vivas.** Centralize **uma região `polite` e uma `assertive` por página**; `assertive` só
  para atualizações críticas e sensíveis ao tempo. Debounce de atualizações frequentes, pequeno
  atraso quando há colisão com outras falas e coordenação com mudanças de `inert` — mensagens
  enfileiradas em DOM inerte não são anunciadas. Evite regiões vivas para estados de "carregando".
- **Diálogos.** Use `<dialog>` com `.showModal()`: o navegador torna o conteúdo externo `inert`,
  elimina a necessidade de *focus trap* manual e resolve sobreposição e escurecimento. Para overlays
  customizados, aplique `inert` ao conteúdo externo, `role="dialog"` ao contêiner e mova o foco para
  ele.
- **Verificação.** axe-core e Lighthouse detectam, por exemplo, `alt` ausente e contraste baixo; um
  score de 100% **não** garante usabilidade real. Teste navegação sequencial apenas com teclado
  (`Tab`/`Shift+Tab`, setas, `Enter`, `Espaço`, `Esc`) e em leitores de tela com combinações
  calibradas: JAWS/Chrome, NVDA/Firefox, Narrator/Edge, VoiceOver/Safari em macOS e iOS e
  TalkBack/Chrome no Android.

**Síntese nossa.** Esses pontos são piso operacional: são regras de implementação que impedem
defeitos comuns e dão evidência repetível. Eles ainda não são design universal porque continuam
sendo decisões tomadas pelo autor. O norte aparece quando o **próprio gerador/default** já entrega
semântica nativa, foco visível e coerente, alvos confortáveis, anúncio centralizado e diálogo
nativo — e a checagem passa a detectar desvio, não a produzir o resultado.

## 4. Avaliação: o que a evidência prova

**Fonte diz.** A [Introdução da W3C](https://www.w3.org/WAI/fundamentals/accessibility-intro/)
orienta avaliar acessibilidade cedo e ao longo do desenvolvimento e afirma que nenhuma ferramenta,
sozinha, determina se um site atende às diretrizes: é necessária avaliação humana conhecedora. O
guia local reforça que o guia é específico por caso de uso e que nenhum checklist substitui teste
real, inclusive com pessoas com deficiência ([guia local, abertura](/tmp/mwg-guide-2061633-1796992193028.md)).

**Síntese nossa.** Há três camadas de evidência, com forças diferentes e não substituíveis:

1. **Conformidade** — critérios aplicáveis e cláusulas normativas: responde pelo piso e pela
   defesa legal.
2. **Comportamento** — teclado, leitor de tela, foco, regiões vivas, ponteiro: responde se o
   mecanismo funciona de fato.
3. **Experiência** — pessoas reais em contextos reais: responde se o caminho é utilizável sem
   adaptação.

Automatizar a primeira camada é barato e útil; confundi-la com as outras é o erro que a tese deve
evitar. `axe` limpo mais teste de teclado ainda não diz se uma pessoa com deficiência cognitiva
consegue completar a tarefa — o próprio [WCAG 2.2](https://www.w3.org/TR/WCAG22/) nomeia essa
limitação.

## 5. Implicação para a tese

Gates de conformidade são **necessários mas insuficientes**. Sem WCAG/EN 301 549 não há linha de
base auditável nem modo de impedir regressão; com apenas eles, o produto pode ser conforme e ainda
assim exigir que a pessoa adapte o ambiente, decodifique uma semântica frágil ou abra uma versão
alternativa. O guia local já resume a assimetria na frase citada na §3: o piso é piso, não teto.

Design universal deve formatar o **caminho padrão antes dos gates**. Na prática da tese, isso
significa deslocar acessibilidade da lista de tarefas do agente para o contrato da projeção-base:

- a projeção padrão já sai com HTML semântico, nome/papel/valor/estado determináveis, ordem de foco
  derivada da estrutura, alvos confortáveis, uma região viva por urgência e diálogo nativo;
- capacidades declaradas viram **exceção documentada**, não orçamento que precisa ser lembrado a
  cada fatia;
- axe, sniff e leitor de tela entram depois, como verificação de que o default não foi furado — e
  não como lista de obrigação que cria a acessibilidade;
- a pergunta de arquitetura deixa de ser "quais capacidades este módulo declara?" e passa a ser
  "por quais meios esta verdade gerada pode ser percebida, operada, compreendida e verificada sem
  versão especial?".

É essa mudança de posição que separa a tese de um guia de acessibilidade bem aplicado. O piso
continua obrigatório; o norte decide o que é gerado quando ninguém se lembra de pedir nada. O
recorte crítico contra [`auy/07`](../../draft/ai-optimized-architecture/auy/07-acessibilidade.md)
está em [`04-integracao-na-arquitetura-ai-first.md`](04-integracao-na-arquitetura-ai-first.md);
este documento fornece apenas o critério de distinção.

## 6. Tabela de fontes

| Fonte | URL / local | Uso neste documento | Acesso |
|---|---|---|---|
| W3C — *Introduction to Web Accessibility* | https://www.w3.org/WAI/fundamentals/accessibility-intro/ | Definição, benefícios colaterais, incorporação desde o início, avaliação humana | 2026-12-11 |
| W3C — *Accessibility Principles* | https://www.w3.org/WAI/fundamentals/accessibility-principles/ | POUR, componentes (conteúdo/agente/ferramenta), requisitos por princípio | 2026-12-11 |
| W3C — *Web Content Accessibility Guidelines (WCAG) 2.2* | https://www.w3.org/TR/WCAG22/ | Camadas de orientação, níveis A/AA/AAA, 2.5.5 e 2.5.8, limites de cobertura | 2026-12-11 |
| W3C — *WCAG 2 Overview* | https://www.w3.org/WAI/standards-guidelines/wcag/ | Versões 2.0/2.1/2.2, compatibilidade, ISO/IEC 40500, EN 301 549 de 2026 | 2026-12-11 |
| ISO 9241-210:2019 | https://www.iso.org/standard/77520.html | *Human-centred design* ao longo do ciclo de vida; confirmação em 2025 | 2026-12-11 |
| ISO 9241-20:2021 | https://www.iso.org/standard/80709.html | Ponte entre princípios ISO 9241, acessibilidade e atividades de 9241-210 | 2026-12-11 |
| ISO 9241-171:2025 | https://www.iso.org/standard/86308.html | Requisitos/diretrizes para software acessível; complementaridade com usabilidade | 2026-12-11 |
| ETSI/CEN/CENELEC — EN 301 549 V4.1.1 (2026-09) | https://www.etsi.org/deliver/etsi_en/301500_301599/301549/04.01.01_60/en_301549v040101p.pdf | Alinhamento clauses 9–11 com WCAG 2.2, anexos ZA/ZB, condição de presunção | 2026-12-11 |
| Comissão Europeia — *Web Accessibility Directive — Standards and harmonisation* | https://digital-strategy.ec.europa.eu/en/policies/web-accessibility-directive-standards-and-harmonisation | WAD, presunção de conformidade, versões harmonizadas, requisitos além do WCAG | 2026-12-11 |
| `modern-web-guidance/accessibility` (guia local) | `/tmp/mwg-guide-2061633-1796992193028.md` | HTML nativo/ARIA, foco, alvos, regiões vivas, `<dialog>`, testes automatizados e manuais | 2026-12-11 |

## 7. Limites de auditoria

- Das ISOs, foram lidos os **abstracts e metadados** publicados nas páginas oficiais; não se afirma
  aqui conteúdo clausal pago ou não consultado.
- O PDF de EN 301 549 V4.1.1 foi lido no foreword, na introduction e no início da clause 9. A
  divergência de datas entre a página da Comissão (v3.2.1 como última harmonizada) e a visão geral
  da W3C (versão 2026 com WCAG 2.2) foi registrada em §1.1; **status legal de harmonização deve ser
  verificado no diário oficial no momento da decisão**, não presumido pela versão do PDF.
- Citações literais são apenas as marcadas nos §§1.1, 3 e 4, todas no idioma da fonte. Todo o resto
  é paráfrase atribuída ou síntese nossa.
