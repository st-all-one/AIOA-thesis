# Exemplos reais e digitais: o efeito curb-cut em prática

Este documento é o terceiro do dossiê sobre Universal Design, Inclusive Design e Ability-Based Design. Ele responde a uma pergunta estritamente prática: **quais mudanças concretas de projeto removem barreiras e quem mais se beneficia delas?** A tese defendida aqui é a de que a remoção da barreira e o benefício colateral não são acidentes — são o mecanismo pelo qual o desenho do caminho comum substitui modos especiais.

## Convenção de autoria

- **[FONTE]** — afirmação textualmente apoiada na fonte indicada, com URL primária. Citações entre aspas são verbatim; traduções são sinalizadas como "trad. livre".
- **[SÍNTESE LOCAL]** — interpretação deste corpus para a tese de arquitetura. Não é atribuída a nenhuma fonte.
- Nenhuma citação é inventada. Quando a fonte não diz algo, o documento diz que é síntese local. A tabela final lista todas as fontes com URL verbatim.
- Guia local `modern-web-guidance/accessibility` refere-se a `/tmp/mwg-guide-2061633-1796992193028.md` (id `accessibility`), não a uma URL externa.

---

## 1. O mecanismo: o que é o efeito curb-cut

**[FONTE — Google NAI]** A página oficial define o efeito a partir das rampas físicas: "a feature designed for wheelchair users also aids people with strollers, delivery carts, and luggage", e estende o princípio ao digital: "an accessibility feature like high-quality text-to-speech, for example, can also benefit users who are hands-free or learning a new language". A mesma página atribui a Rama Gheerawo a frase "If you design for the edges, you get the center for free." e define *universal design* como criar ambientes e produtos "accessible, understandable, and usable to the greatest extent possible by all people, regardless of age, size, ability, or disability", visando acessibilidade inerente, "without the need for adaptation or specialized design". (https://developers.google.com/natively-adaptive-interfaces/guides/benefits)

**[FONTE — SSIR]** Angela Glover Blackwell reconstrói a história: em 1972 a cidade de Berkeley instalou seu primeiro "curb cut" oficial na Telegraph Avenue; a ADA (1990) tornou essas rampas obrigatórias no ambiente construído. O efeito não-planejado vem depois: "When the wall of exclusion came down, everybody benefited—not only people in wheelchairs. Parents pushing strollers headed straight for curb cuts. So did workers pushing heavy carts, business travelers wheeling luggage, even runners and skateboarders." A autora cita um estudo em um shopping de Sarasota: "nine out of 10 'unencumbered pedestrians' go out of their way to use a curb cut." (https://ssir.org/articles/entry/the_curb_cut_effect)

**[SÍNTESE LOCAL]** Há uma distinção operacional importante entre as duas fontes. Google descreve um *princípio de projeto* (desenhar para as bordas gera o centro "de graça"); SSIR descreve um *acontecimento empírico* (a rampa não apenas ajudou cadeirantes, foi adotada massivamente por quem não precisava dela). Para a arquitetura de software, o que importa é a segunda leitura: o benefício colateral é observável no uso, não apenas declarado na intenção. Um recurso "acessível" que só o grupo-alvo usa não gerou efeito curb-cut; um caminho comum que todos preferem, sim.

---

## 2. Exemplos físicos

Cada exemplo segue a mesma tripla: **barreira → movimento universal → quem mais se beneficia**.

### 2.1 Rampas de calçada (curb cuts)

- **Barreira [FONTE — SSIR]:** atravessar a cidade em cadeira de rodas "resembled the running of an obstacle course": era preciso descer pela entrada de uma garagem, entrar na rua e torcer para que um caminhão não saísse de repente. (https://ssir.org/articles/entry/the_curb_cut_effect)
- **Movimento universal [FONTE — SSIR]:** o corte na calçada foi feito por ativistas e depois institucionalizado pela lei; a solução foi incorporada ao ambiente compartilhado, não entregue como dispositivo pessoal. (https://ssir.org/articles/entry/the_curb_cut_effect)
- **Quem mais se beneficia [FONTE — SSIR; Google NAI]:** pais com carrinhos, trabalhadores com carrinhos de carga, viajantes com malas, corredores e skatistas; "nine out of 10" pedestres sem carga preferem a rampa. Google acrescenta a generalização digital do mesmo padrão. (https://ssir.org/articles/entry/the_curb_cut_effect; https://developers.google.com/natively-adaptive-interfaces/guides/benefits)
- **[SÍNTESE LOCAL]** O ponto arquitetural é a *localização da mudança*: a rampa altera o ambiente, não o usuário. É exatamente o que a ability-based design chama de "deslocar o ônus da conformidade do humano para o sistema" (discutido em §4).

### 2.2 OXO Good Grips

- **Barreira [FONTE — Cooper Hewitt]:** Sam Farber observou a esposa Betsey, que tinha artrite nas mãos, lutando com um descascador antiquado. Os implementos de cozinha não haviam mudado sua forma fundamental durante o século XX; "rusted metal, cracked plastic, and uncomfortable grips created problems for aging or disabled users and caused great inconvenience to people across the spectrum". (https://www.cooperhewitt.org/2015/12/17/getting-a-grip-on-user-inspired-design)
- **Movimento universal [FONTE — Design Council; Cooper Hewitt]:** a linha Good Grips (1989) usou cabos grandes e ovais, plástico-borracha Santroprene antiderrapante e resistente ao calor, e formatos ergonômicos que deixam "a ferramenta fazer o trabalho, em vez do usuário". Colheres medidoras receberam cabos maiores, tipografia maior e codificação por cor. Houve pesquisa com consumidores, chefs e um grupo de artrite de Nova York, além de prototipação rigorosa. (https://www.design-council.org.uk/en/Case-Studies/All-Case-Studies/OXO-Good-Grips; https://www.cooperhewitt.org/2015/12/17/getting-a-grip-on-user-inspired-design)
- **Quem mais se beneficia [FONTE — Design Council]:** Farber recusou restringir o produto ao nicho: "We wanted to appeal to the broadest possible market, not just a very specific market of arthritics and the infirm". O resultado foi tratado como "financial masterstroke": a empresa passou de US$ 3 milhões em vendas em 1991 para crescimento de 50% ao ano; mais de 500 produtos. O Design Council resume: "design for all can be innovative, appealing and profitable". (https://www.design-council.org.uk/en/Case-Studies/All-Case-Studies/OXO-Good-Grips)
- **[SÍNTESE LOCAL]** OXO é o contraexemplo ao "modo especial": não se criou uma linha "para artríticos" paralela à linha comum. A restrição de dexteridade foi usada como *sonda de projeto*, e a solução foi vendida como produto normal. A tese arquitetural correspondente: tratar o caso extremo como requisito do caminho principal, não como feature flag de minoria.

### 2.3 Rampas, elevadores, legendas, audiodescrição e piso tátil

Estes exemplos são agrupados porque o W3C os trata como o mesmo fenômeno: barreiras do mundo físico que a Web pode remover mais facilmente. **[FONTE — W3C intro]** "the Web removes barriers to communication and interaction that many people face in the physical world. However, when websites, applications, technologies, or tools are badly designed, they can create barriers that exclude people from using the Web." (https://www.w3.org/WAI/fundamentals/accessibility-intro/)

| Exemplo | Barreira | Movimento universal | Quem mais se beneficia |
| :--- | :--- | :--- | :--- |
| Rampas e elevadores | Desnível e escadas impedem cadeirantes, pessoas com mobilidade reduzida e quem carrega peso **[SÍNTESE LOCAL]** | Acesso alternativo ao mesmo destino, construído no ambiente compartilhado **[SÍNTESE LOCAL]** | Pais com carrinho, malas, entregadores, idosos, bicicletas **[FONTE — SSIR]** (https://ssir.org/articles/entry/the_curb_cut_effect) |
| Legendas (*captions*) | Áudio inacessível para quem não ouve; salas barulhentas ou sem som **[FONTE — W3C intro]** | "Provide synchronous captions for videos" via faixa WebVTT; incluir falas e sons significativos **[FONTE — guia local `modern-web-guidance/accessibility`]** | Quem assiste sem som, em ambiente ruidoso, aprendendo o idioma; motores de busca **[FONTE — W3C intro; W3C principles]** (https://www.w3.org/WAI/fundamentals/accessibility-intro/; https://www.w3.org/WAI/fundamentals/accessibility-principles/) |
| Transcrição de áudio | "audio files aren't available to people who can't hear" **[FONTE — W3C intro]** | Texto verbatim com descrição de sons não-falados **[FONTE — guia local `modern-web-guidance/accessibility`]** | Surdos e com deficiência auditiva, buscadores, quem prefere ler, quem não pode reproduzir áudio **[FONTE — W3C intro]** (https://www.w3.org/WAI/fundamentals/accessibility-intro/) |
| Audiodescrição | Informação visual não está na faixa de áudio **[FONTE — W3C principles]** | "Audio descriptions, which are narrations to describe important visual details in a video" **[FONTE — W3C principles]** | Cegos, pessoas com baixa visão, quem dirige ou não pode olhar para a tela **[SÍNTESE LOCAL]** (https://www.w3.org/WAI/fundamentals/accessibility-principles/) |
| Piso tátil | Ausência de pista visual no percurso **[SÍNTESE LOCAL]** | Textura detectável por bastão ou pé integrada ao piso **[SÍNTESE LOCAL]** | Cegos; também qualquer pedestre em superfície escorregadia ou com pouca luz **[SÍNTESE LOCAL]** |

**[SÍNTESE LOCAL]** A coluna da direita é onde a tese se separa de um relato de boas intenções. Nos quatro exemplos com fonte externa, o benefício colateral é documentado ou pelo SSIR ou pelo W3C. No piso tátil, onde a fonte primária lista o exemplo físico sem detalhar o efeito colateral, a inferência está marcada como local — não se deve citá-la como afirmação do W3C.

---

## 3. Exemplos digitais

### 3.1 Legendas e transcrições

- **Barreira [FONTE — W3C intro; W3C principles]:** áudio e vídeo são inacessíveis a quem não pode ouvi-los ou vê-los. O W3C recomenda "text transcripts and captions for audio content" e "audio descriptions, which are narrations to describe important visual details in a video". (https://www.w3.org/WAI/fundamentals/accessibility-intro/; https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — guia local `modern-web-guidance/accessibility`]:** faixa `<track kind="captions">` sincronizada e verbatim, com sons não-falados significativos; transcrição verbatim para áudio; `<figure>`/`<figcaption>` ou `aria-describedby` para imagens e gráficos complexos; tabela semântica como alternativa a gráficos. (guia local `modern-web-guidance/accessibility`, seções 6 e 1)
- **Quem mais se beneficia [FONTE — W3C intro]:** pessoas surdas ou com deficiência auditiva, "as well as to search engines and other technologies that can't hear". **[SÍNTESE LOCAL]** Som desligado no transporte, ambiente ruidoso, aprendizagem de idioma e indexação são os casos colaterais citados por Google NAI para texto-para-fala de qualidade. (https://developers.google.com/natively-adaptive-interfaces/guides/benefits)

### 3.2 Acesso por teclado

- **Barreira [FONTE — W3C principles]:** "Many people do not use the mouse and rely on the keyboard to interact with the Web. This requires keyboard access to all functionality, including form controls, input, and other user interface components." O requisito inclui: "All functionality that is available by mouse is also available by keyboard" e "Keyboard focus does not get trapped in any part of the content". (https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — W3C intro; guia local `modern-web-guidance/accessibility`]:** "An accessible website does not rely on the mouse; it makes all functionality available from a keyboard". Na implementação: usar `<button>` em vez de `<div role="button">`, ordem de foco lógica, sem `tabindex` positivo, `Enter` em `keydown` e `Space` em `keyup` apenas para controles simulados. (https://www.w3.org/WAI/fundamentals/accessibility-intro/; guia local `modern-web-guidance/accessibility`, seção 5)
- **Quem mais se beneficia [FONTE — W3C principles]:** usuários de teclados alternativos — "keyboards with ergonomic layouts, on-screen keyboards, or switch devices" — e "people using voice recognition (speech input) to operate websites and to dictate text through the keyboard interface". **[SÍNTESE LOCAL]** É o exemplo mais limpo de curb-cut digital: o teclado foi pedido por quem não usa mouse e acabou sendo a infraestrutura que viabiliza comando por voz.

### 3.3 Reconhecimento de voz

- **Barreira [FONTE — W3C principles]:** nem todos podem usar cada modalidade de entrada "to the same degree"; gestos que exigem destreza fina precisam de alternativas, e componentes devem evitar ativação acidental. (https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — W3C principles]:** tratar voz como uma modalidade entre outras, com "labels presented to users match corresponding object names in the code, to support activation by voice" e alvos grandes o bastante para toque. O guia local reforça o rótulo explícito: alguns softwares de reconhecimento de voz exigem a relação `for`/`id` entre `<label>` e `<input>`, mesmo quando o campo está aninhado no rótulo. (https://www.w3.org/WAI/fundamentals/accessibility-principles/; guia local `modern-web-guidance/accessibility`, seção 3)
- **Quem mais se beneficia [FONTE — W3C principles; W3C intro]:** pessoas com limitações motorias, usuários de dispositivos móveis, tablets e quiosques; o W3C lista "speech input" entre as tecnologias que imitam o teclado. **[SÍNTESE LOCAL]** O benefício invertido também é real: tornar um produto controlável por voz força rótulos estáveis, o que melhora a navegação por leitor de tela e por teclado.

### 3.4 Redimensionamento e reflow de texto

- **Barreira [FONTE — W3C principles]:** sem marcação estrutural adequada, o conteúdo não pode ser lido em voz alta, ampliado ou adaptado; "When users resize text up to 400% or change text spacing, no information is lost" e "Text reflows in small windows ('viewports') and when users make the text larger" são requisitos. (https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — W3C principles; guia local `modern-web-guidance/accessibility`]:** cabeçalhos, listas, tabelas e campos marcados corretamente; sequências independentes de apresentação; configurações do navegador e das tecnologias assistivas; não desativar rolagem de `<iframe>` com `overflow: hidden`. (https://www.w3.org/WAI/fundamentals/accessibility-principles/; guia local `modern-web-guidance/accessibility`, seção 4)
- **Quem mais se beneficia [FONTE — W3C intro]:** "people using mobile phones, smart watches, smart TVs, and other devices with small screens, different input modes, etc." e "older people with changing abilities due to ageing". (https://www.w3.org/WAI/fundamentals/accessibility-intro/)

### 3.5 Contraste

- **Barreira [FONTE — W3C principles]:** "Default foreground and background color combinations provide sufficient contrast" e "Color is not used as the only way of conveying information or identifying content". O W3C observa que "many people with color blindness do not use any particular tools and rely on a proper design that provides sufficient color contrast between text and its surrounding background". (https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — W3C principles; guia local `modern-web-guidance/accessibility`]:** contraste ≥4,5:1 para texto, ≥3:1 para texto grande e componentes de UI; cor nunca é o único sinal (links sublinhados, erro com ícone + texto, gráficos com padrão). O guia local remete a temas claros/escuros, *Forced Colors Mode* e verificação por ferramenta — mas alerta que uma pontuação perfeita não garante usabilidade real. (guia local `modern-web-guidance/accessibility`, seções 9 e 13)
- **Quem mais se beneficia [FONTE — W3C intro; W3C principles]:** daltonistas sem ferramentas especiais, usuários em luz solar intensa, usuários com telas de baixa qualidade e qualquer pessoa lendo em condições adversas. **[SÍNTESE LOCAL]** Aqui o efeito curb-cut é quase involuntário: o mesmo par de cores que serve ao leitor de tela serve ao celular ao ar livre.

### 3.6 Movimento reduzido

- **Barreira [FONTE — W3C principles]:** animações e conteúdo em movimento podem causar desconforto e reações físicas; o W3C recomenda "Provide mechanisms to switch off animations, unless they are essential" e evitar flashes em determinadas taxas e padrões. (https://www.w3.org/WAI/fundamentals/accessibility-principles/)
- **Movimento universal [FONTE — guia local `modern-web-guidance/accessibility`]:** respeitar `prefers-reduced-motion` (assim como `prefers-color-scheme`, `prefers-contrast`, `forced-colors` e escala de texto); nenhum flash acima de 3 Hz. (guia local `modern-web-guidance/accessibility`, requisitos gerais da norma UI/UX e seção 11)
- **Quem mais se beneficia [SÍNTESE LOCAL]:** pessoas com sensibilidade vestibular ou enxaqueca; também usuários em dispositivos lentos ou com bateria limitada, e qualquer pessoa que prefere interfaces calmas. **[FONTE — W3C intro]** A categoria "situational limitations" do W3C — luz intensa, ambiente onde não se pode ouvir áudio — dá suporte direto à ideia de que o contexto modifica a habilidade. (https://www.w3.org/WAI/fundamentals/accessibility-intro/)

### 3.7 Diálogo nativo (*native dialog*)

- **Barreira [FONTE — guia local `modern-web-guidance/accessibility`]:** armadilhas de foco feitas à mão, gerenciamento da acessibilidade do conteúdo externo e controle de camada são "error prone and require heavy JavaScript event tracking to maintain". (guia local `modern-web-guidance/accessibility`, seção 12)
- **Movimento universal [FONTE — guia local `modern-web-guidance/accessibility`]:** usar `<dialog>` com `.showModal()`. O navegador torna o conteúdo externo `inert` — removido da árvore de acessibilidade, não interativo, não focável — e o guia recomenda **não** implementar armadilhas de foco em diálogos nativos. Quando `<dialog>` não é possível, usar `inert` no exterior, `role="dialog"` no contêiner e mover o foco para ele. (guia local `modern-web-guidance/accessibility`, seção 12)
- **Quem mais se beneficia [FONTE — guia local `modern-web-guidance/accessibility`; SÍNTESE LOCAL para a última parte]:** usuários de leitor de tela e de teclado; mas também o próprio time de desenvolvimento, que troca centenas de linhas de gerenciamento de foco por uma chamada do navegador. **[SÍNTESE LOCAL]** Este é o caso em que o "curb-cut" é arquitetural: o mesmo elemento que resolve a barreira do usuário reduz a complexidade do sistema.

### 3.8 Regiões dinâmicas (*live regions*)

- **Barreira [FONTE — guia local `modern-web-guidance/accessibility`]:** atualizações que não estão ligadas a navegação ou mudança de foco não são anunciadas por tecnologias assistivas; excesso de regiões ou regiões ruidosas viram spam. (guia local `modern-web-guidance/accessibility`, seção 8)
- **Movimento universal [FONTE — guia local `modern-web-guidance/accessibility`]:** uma região `polite` e uma `assertive` por página, declaradas antes da mudança e começando vazias; `assertive`/`role="alert"` só para updates críticos e sensíveis ao tempo; `role="status"` ou `aria-live="polite"` para confirmações como "Salvo"; depurar regiões que mudam muitas vezes por segundo; coordenar anúncios com `inert` e diálogos. (guia local `modern-web-guidance/accessibility`, seção 8)
- **Quem mais se beneficia [FONTE — W3C intro; SÍNTESE LOCAL]:** o W3C dedica uma perspectiva a "Notifications and Feedback" e pede que os usuários sejam informados sobre mudanças; **[FONTE — guia local `modern-web-guidance/accessibility`]** o mesmo canal serve a erro de formulário, resultado de busca e status de envio. **[SÍNTESE LOCAL]** Notificações claras e persistentes ajudam quem não usa leitor de tela a não perder o que aconteceu após uma ação.

### 3.9 SUPPLE e Angle Mouse — a linha de frente ability-based

Estes dois projetos aparecem na tabela de projetos do artigo de Wobbrock et al. e ilustram a fronteira entre o desenho universal e a adaptação.

| Projeto | Barreira | Movimento ability-based | Quem mais se beneficia |
| :--- | :--- | :--- | :--- |
| **SUPPLE** | Interfaces fabricantes assumem destreza "média"; usuários com impairment motor são mais lentos e menos precisos nos controles padrão **[FONTE — PDF ABD §5.8]** | Geração automática de interface por otimização: uma bateria curta de apontar/clicar/arrastar/selecionar alimenta um modelo de tempo de movimento; seleção, tamanho, posição e agrupamento de widgets entram na busca; o usuário pode inspecionar e sobrescrever as escolhas **[FONTE — PDF ABD §5.8]** | No estudo citado, usuários com impairment motor foram "28% faster, 73% more accurate, and significantly more satisfied" que com os padrões de fábrica; a técnica usa dispositivos *commodity* **[FONTE — PDF ABD §5.8]** |
| **Angle Mouse** | Na fase corretiva do apontamento, ruído neuromotor gera trajetórias divergentes e erros de clique **[FONTE — PDF ABD §5.7]** | Ajuste dinâmico do ganho controle-display a partir da "angular deviation" do movimento; ganho alto em trajetória coerente, baixo quando divergente — sem conhecer o alvo (*target-agnostic*) **[FONTE — PDF ABD §5.7]** | "throughput ... was more than 10% higher than the Windows default mouse", "about 18% more accurate"; "the performance of nondisabled users was not significantly affected ... because nondisabled users did not exhibit the motor-control difficulties that caused the Angle Mouse to adjust the mouse gain" **[FONTE — PDF ABD §5.7]** |

**Steady Clicks, TrueKeys e WebAnywhere (mesma fonte, corpo menor):**

- **[FONTE — PDF ABD §5.6]** *Steady Clicks* congela o cursor quando o botão do mouse é pressionado e suprime cliques acidentais durante o movimento; ganhos significativos de velocidade e precisão para participantes com impairment motor; a técnica foi depois explorada em computadores baseados em caneta, "with positive results for older users". (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
- **[FONTE — PDF ABD §5.4]** *TrueKeys* corrige erros de digitação online com léxico de 25.000 palavras, distância de Levenshtein e modelo da geometria do teclado; mostra uma lista *N*-best para inspeção e sobrescrita; no estudo, corrigiu mais erros que o corretor do Word 2004, `aspell` e `ispell`. (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
- **[FONTE — PDF ABD §5.14]** *WebAnywhere* era um leitor de tela baseado na Web que não exigia instalação de software, permitindo uso em terminais compartilhados de bibliotecas, salas de aula e agências; perfis pessoais, atalhos e comportamento de leitura configuráveis; versões posteriores acrescentaram múltiplos idiomas e reconhecimento de voz. O artigo classifica o projeto como forte em *commodity* por funcionar em navegador comum. (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
- **[SÍNTESE LOCAL]** O que torna esses exemplos úteis para a tese não é o mecanismo estatístico, mas a direção: o sistema muda, o usuário permanece como é. Angle Mouse é o que mais se aproxima de um curb-cut perfeito — a intervenção dispara apenas quando o padrão de movimento do usuário a exige, e os demais não são penalizados.

---

## 4. Seção crítica: o que o desenho universal **não** remove

**[FONTE — PDF ABD §1, §3.1]** O artigo de ability-based design é explícito quanto à tensão. Ele descreve a tecnologia assistiva como uma abordagem que "assumes that the environment is immutable, like a physical product or building, and cannot be easily changed", com foco em ajustar "non-standard users" à tecnologia padrão por meio de um componente inserido entre usuário e sistema. O exemplo dado é o usuário que digita com um *mouth stick*: "the user knows what action the keyboard requires, but the keyboard knows nothing of the user's abilities." A crítica registrada é que tais soluções podem resultar em arranjos "separate but equal" e estigmatizar quem prefere não ser visto usando tecnologia "especial". (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)

**[FONTE — PDF ABD §3.3]** O mesmo artigo reconhece o limite do próprio universal design: a abordagem "inescapably has a 'one size fits all' ring, which suits door handles, knives, and building entrances, but may be more difficult to employ with interactive computer systems, which deeply and for prolonged periods engage users' motor, sensory, cognitive, and affective faculties". E conclui a seção de princípios: *commodity* é apenas **encouraged**, "with the understanding that custom, specialized solutions are often warranted and may indeed be ability-based" — sobretudo para usuários com deficiências severas. A pergunta central da ability-based design não é "what can everyone do?", mas "what can **you** do?". (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)

**[FONTE — PDF ABD §3.4]** Barreiras documentadas para sistemas especializados: "the cost, complexity, configuration, and maintenance of specialized hardware and software are perpetual barriers to access", "abandonment rates are high for specialized systems", e "no more than 60% of people who indicate a need for access technologies actually use them". Ainda assim, o próprio artigo afirma que "for people who need or prefer to use specialized devices, the goal of ability-based design is to provide interfaces that optimally take advantage of the combination of these devices' strengths and the abilities of the people using them." (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)

**[SÍNTESE LOCAL — tese a sustentar na arquitetura]** Portanto:

1. **Dispositivos assistivos continuam necessários.** Leitores de tela, switch devices, teclados alternativos, próteses e amplificadores não são "falhas do Universal Design". São mediação tecnológica legítima quando a habilidade da pessoa não basta para o caminho comum. O artigo citado apoia explicitamente essa ressalva (princípio 7 como *encouraged*, não *required*).
2. **Interfaces adaptativas continuam necessárias.** SUPPLE e Angle Mouse são *adaptações*; o que as torna ability-based é o ônus recair sobre o sistema, a transparência das mudanças e o uso de hardware comum quando possível. Adaptar não é o oposto de desenhar para todos; adaptar é o oposto de exigir que a pessoa se adapte.
3. **O que o desenho universal remove é a *adaptação desnecessária*.** Se um `<div>` clicável exige JavaScript para virar botão, se um modal exige armadilha de foco artesanal, se um vídeo sem legenda obriga o usuário a pedir transcrição — essas são barreiras introduzidas pelo próprio sistema. Removê-las não elimina a necessidade de tecnologia assistiva; apenas deixa que ela seja usada pelo que é essencial.
4. **Cuidado com a falsa simetria.** "Todos se beneficiam" não pode virar desculpa para não atender o caso extremo. Google NAI enquadra o curb-cut como ponto de partida (*design for the edges* → *get the centre for free*), não como atalho que dispensa o grupo marginal. **[SÍNTESE LOCAL]**

---

## 5. Lições para arquitetura de software

O recorte abaixo é a síntese local que a tese deve carregar para a proposta arquitetural. Não é uma lista de conformidade; são decisões de estrutura.

1. **Desenhe o caminho comum para que modos especiais não sejam necessários.** Esta é a lição-mãe. O caso de borda entra no desenho do caminho principal — como a rampa entrou na calçada e o cabo oval entrou na linha normal da OXO. Modos especiais são admitidos quando a variação de habilidade é real e não pode ser absorvida pelo comum, nunca como remendo de uma interface rígida.
2. **O ônus da mudança é do sistema, não do usuário.** Corresponde aos princípios 1 (*ability*) e 2 (*accountability*) do artigo: ambos são **required**, todos os demais são recomendações. Na prática: se o desempenho é ruim, muda-se a interface; não se pede que a pessoa reaprenda o gesto. (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
3. **Prefira semântica nativa à reconstrução manual.** `<button>`, `<label for>`, `<dialog>.showModal()`, `<table>` com `scope`, `<track kind="captions">`: o navegador já contém a acessibilidade como parte do caminho comum. ARIA entra quando a plataforma não tem o widget — não para repintar o que já existe. (guia local `modern-web-guidance/accessibility`, seções 2, 5, 7, 12)
4. **Torne a adaptação transparente e reversível.** Os projetos SUPPLE, TrueKeys e WebAnywhere oferecem inspeção, sobrescrita e recuperação de escolhas; o princípio 4 do artigo exige "inspect, override, discard, revert, store, retrieve, preview, and test those adaptations". Uma interface que muda sem explicação troca uma barreira por outra. (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
5. **Modele habilidade como contínuo e dependente de contexto.** Google NAI lista motor, visão, audição e cognição como contínuos, e observa que a habilidade varia com ambiente, fadiga e tecnologia; o artigo ability-based cita *situational impairments* como luz, ruído, luvas, vibração e bagagem. A arquitetura deve aceitar variação temporária como caso normal, não como exceção de usuário. (https://developers.google.com/natively-adaptive-interfaces/guides/benefits; https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
6. **Meça a preferência pelo caminho comum.** O dado mais forte do SSIR não é o que ativistas disseram, mas o que pedestres fizeram: nove em dez desviaram para a rampa. Em software, o análogo é observar se o recurso universal é adotado por quem não "precisa" dele — e tratá-lo como sinal de que o caminho comum está bem desenhado. (https://ssir.org/articles/entry/the_curb_cut_effect)
7. **Conformidade é piso, não teto.** O guia local é explícito: "Accessibility is the minimum, not the ceiling", e nenhum checklist substitui teste real com usuários. A tese deve herdar essa postura: verificação automática é evidência, não veredito. (guia local `modern-web-guidance/accessibility`, introdução e seção 13)
8. **Não transforme a tese em "design-for-one" por padrão.** O artigo chama a ability-based design de "universal application of 'design-for-one'" como *horizonte de pesquisa*, não como requisito para todo sistema: detectar, medir e modelar habilidades "in the wild" é descrito como desafio em aberto. Arquitetura deve preferir o caminho comum robusto, com pontos explícitos de personalização e mediação — não personalizar tudo por inferência. (https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)

---

## 6. Tabela de fontes

| Ref. | Fonte | URL (verbatim) | Uso neste documento |
| :--- | :--- | :--- | :--- |
| [1] | Google — *Natively Adaptive Interfaces (NAI) accessibility benefits* (Pre-GA) | https://developers.google.com/natively-adaptive-interfaces/guides/benefits | Definição de curb-cut, universal design, contínuo de habilidades, citação de Rama Gheerawo, benefícios de TTS |
| [2] | Angela Glover Blackwell — *The Curb-Cut Effect*, Stanford Social Innovation Review, Winter 2017 | https://ssir.org/articles/entry/the_curb_cut_effect | História das rampas em Berkeley, ADA, dados de uso por pedestres, generalização do efeito |
| [3] | Design Council — *OXO Good Grips: Design for all* | https://www.design-council.org.uk/en/Case-Studies/All-Case-Studies/OXO-Good-Grips | Caso OXO, citação de Sam Farber, resultado comercial, universal design no mercado de massa |
| [4] | Rachel Hunnicutt, Cooper Hewitt — *Getting a Grip on User-Inspired Design*, 17 dez 2015 | https://www.cooperhewitt.org/2015/12/17/getting-a-grip-on-user-inspired-design | Detalhe do cabo Santroprene, pesquisa com grupo de artrite, conceito "tool does the work" |
| [5] | Wobbrock, Kane, Gajos, Harada & Froehlich — *Ability-Based Design: Concept, Principles and Examples* (PDF) | https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf | Sete princípios, projetos SUPPLE/Angle Mouse/Steady Clicks/TrueKeys/WebAnywhere, crítica à tecnologia assistiva e limites do universal design |
| [6] | W3C WAI — *Introduction to Web Accessibility* | https://www.w3.org/WAI/fundamentals/accessibility-intro/ | Benefícios para pessoas sem deficiência, exemplos de alt text/teclado/transcrição, limitações situacionais |
| [7] | W3C WAI — *Accessibility Principles* | https://www.w3.org/WAI/fundamentals/accessibility-principles/ | Quatro princípios WCAG, teclado, voz, reflow, contraste, movimento, modalidades de entrada, robustez |
| [8] | Guia local `modern-web-guidance/accessibility` (id `accessibility`) | `/tmp/mwg-guide-2061633-1796992193028.md` | Implementação concreta: `<track>`, `<dialog>`, live regions, `prefers-reduced-motion`, foco, contraste, teste |

**Nota de proveniência:** as fontes [1]–[7] são externas e foram lidas diretamente em 11/12/2026; a fonte [8] é um guia de skill instalado localmente e não deve ser citada como URL externa. Afirmações marcadas **[SÍNTESE LOCAL]** não possuem fonte externa e não devem ser reatribuídas na tese.
