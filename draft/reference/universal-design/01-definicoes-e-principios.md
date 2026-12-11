# 01 — Definições e princípios: acessibilidade, design universal, design inclusivo, UDL, ability-based design

Este documento registra o que as fontes primárias dizem e onde elas divergem. A pergunta que o
organiza não é "qual quadro é melhor", mas **qual pergunta cada quadro responde** — e o que se perde
ao tratá-los como sinônimos. Convenção: **Fonte diz** (com link) versus **Síntese local**.

## 1. Seis termos que não são sinônimos

### 1.1 Acessibilidade — uma condição e uma obrigação jurídica

**Fonte diz** ([UN CRPD, Art. 9 — Accessibility](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-9-accessibility.html)):
os Estados Parte devem tomar medidas apropriadas para garantir às pessoas com deficiência acesso,
**em igualdade de condições com as demais pessoas**, ao ambiente físico, ao transporte, à
informação e à comunicação — incluindo tecnologias e sistemas de informação e comunicação — e a
**identificação e eliminação de obstáculos e barreiras de acessibilidade**. O Art. 9(2) acrescenta
deveres concretos: desenvolver e monitorar padrões mínimos; fazer com que entidades privadas
considerem todos os aspectos da acessibilidade; treinar stakeholders; prover sinalização em Braille
e em formas fáceis de ler e entender; prover assistência viva e intermediários (guias, leitores,
intérpretes de libras); promover o acesso a novas TICs, inclusive a Internet; e promover o
**design e o desenvolvimento de TICs acessíveis desde estágio inicial**, para que se tornem
acessíveis a custo mínimo.

**Síntese local**: a Convenção trata acessibilidade como **resultado exigível e dever de
argumentação jurídica**, não como uma técnica de projeto específica. O "design inicial" do Art. 9(2)(h)
é a semente normativa da ideia de prevenir barreiras em vez de remediá-las depois.

### 1.2 Design universal — projeto para todos "na maior extensão possível", sem excluir dispositivos assistivos

**Fonte diz** ([UN CRPD, Art. 2 — Definitions](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-2-definitions.html)):
> "Universal design" means the design of products, environments, programmes and services to be
> usable by all people, to the greatest extent possible, without the need for adaptation or
> specialized design. "Universal design" shall not exclude assistive devices for particular groups
> of persons with disabilities where this is needed.

Tradução livre: projeto de produtos, ambientes, programas e serviços para serem utilizáveis por
todas as pessoas, **na maior extensão possível**, sem necessidade de adaptação ou projeto
especializado; e a ressalva decisiva: **design universal não deve excluir dispositivos assistivos
para grupos particulares de pessoas com deficiência quando necessário**.

**Fonte diz** ([NC State, Center for Universal Design](https://design.ncsu.edu/research/center-for-universal-design/) e [PDF v2.0, 1997](https://design.ncsu.edu/wp-content/uploads/2022/11/principles-of-universal-design.pdf)):
a definição institucional é a de produtos e ambientes utilizáveis por todas as pessoas, na maior
extensão possível, sem adaptação ou projeto especializado; os sete princípios servem para avaliar
projetos existentes, guiar o processo e educar projetistas e consumidores. O centro observa que
**não está ativo atualmente por desafios de financiamento**; o material é de 1997 e a página o
mantém como referência histórica.

**Síntese local**: a cláusula de não exclusão do Art. 2 é o antídoto contra uma leitura ingênua de
"sem adaptação". Ela torna o design universal **compatível com tecnologia assistiva complementar**:
a meta é reduzir a necessidade de adaptações especiais, não proibê-las quando a variedade humana
as exigir.

### 1.3 Acomodação razoável — ajuste casos a casos, com limite de ônus

**Fonte diz** ([UN CRPD, Art. 2](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-2-definitions.html)):
> "Reasonable accommodation" means necessary and appropriate modification and adjustments not
> imposing a disproportionate or undue burden, where needed in a particular case, to ensure to
> persons with disabilities the enjoyment or exercise on an equal basis with others of all human
> rights and fundamental freedoms.

O Art. 2 também define **discriminação por deficiência** como qualquer distinção, exclusão ou
restrição com o propósito ou efeito de prejudicar ou anular o reconhecimento, o gozo ou o
exercício, em igualdade de condições, de direitos e liberdades fundamentais — e isso **inclui a
recusa de acomodação razoável**.

**Síntese local**: a oposição útil é de **eixo de intervenção**, não de nobreza. Design universal
age *ex ante*, sobre o artefato compartilhado; acomodação razoável age *ex post* ou em caso
particular, sobre a relação entre pessoa e contexto, com cláusula de ônus desproporcional. Na
prática, um sistema bem desenhado reduz a quantidade de acomodações necessárias, mas não as
elimina — e deve ser capaz de aceitá-las sem tratar quem as pede como exceção indesejada.

### 1.4 Design inclusivo — metodologia centrada na exclusão como problema de projeto

**Fonte diz** ([Microsoft Inclusive Design](https://www.microsoft.com/design/inclusive)): "Inclusive
Design is a methodology that enables and draws on the full range of human diversity"; a página
afirma que a **exclusão acontece quando resolvemos problemas com nossos próprios vieses**, e que a
abordagem **procura exclusions e as usa como oportunidade** de criar melhores experiências. O
meta-dado da página descreve a prática como algo que qualquer pessoa que cria e gerencia produtos
e serviços pode usar para construir experiências mais inclusivas.

**Síntese local**: onde o design universal nomeia um **atributo desejável do resultado**, o design
inclusivo da Microsoft nomeia um **método de descoberta**: começar pelas pessoas excluídas e
tratar o desencontro pessoa-experiência como sinal de projeto. É uma diferença de entrada
(processo), não necessariamente de saída (artefato).

### 1.5 Ability-based design — deslocar o foco de deficiência para habilidade

**Fonte diz** ([abstract](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.shtml);
[PDF](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf), Wobbrock, Kane, Gajos,
Harada e Froehlich, *ACM Transactions on Accessible Computing* 3(3), art. 9, 2011): abordagens
tradicionais de computação acessível compartilham o objetivo de tornar a tecnologia acessível a
usuários com deficiência e, "perhaps because of this goal", tendem a centralizar **dis-ability**
em vez de **ability**. Ability-based design é um refinamento que foca a habilidade ao longo de
**todo o processo de projeto**, para criar sistemas que aproveitam toda a gama do potencial humano.
A analogia explícita: assim como user-centered design deslocou o foco de sistemas para usuários,
ability-based design desloca o foco do design acessível da deficiência para a habilidade.

**Fonte diz** ([Google, NAI benefits](https://developers.google.com/natively-adaptive-interfaces/guides/benefits)):
a leitura atual resume o ponto: mudar o foco de deficiência para habilidade; reconhecer que
habilidades existem **num contínuo** (não em categorias binárias "deficiente/não deficiente");
projetar para público mais amplo, incluindo comprometimentos temporários e mudanças relacionadas à
idade; aproveitar pontos fortes; e considerar que habilidade varia com **contexto** — ambiente,
fadiga, tecnologia usada. A página observa que é produto **Pre-GA** e que documenta o chamado
*curb-cut effect*: recursos projetados para usuários de cadeira de rodas também ajudam carrinhos
de bebê, carrinhos de entrega e malas; no digital, texto para fala de alta qualidade também beneficia
quem está com as mãos ocupadas ou aprendendo um idioma. A página atribui a Rama Gheerawo a
formulação "If you design for the edges, you get the center for free".

**Síntese local**: o contínuo de habilidade é a ponte entre as duas tradições. Onde o CRPD fala em
"todas as pessoas", ABD pergunta por **o que esta pessoa consegue fazer, neste contexto, agora**.

### 1.6 UDL — quadro educacional com três princípios

**Fonte diz** ([CAST — About Universal Design for Learning](https://www.cast.org/resources/about-universal-design-for-learning)):
UDL é um **quadro educacional** para melhorar e otimizar ensino e aprendizagem para todas as
pessoas, com base em descobertas científicas sobre como os humanos aprendem. Seu objetivo é
construir **agência do aprendiz** — intencional e reflexiva, recursiva e autêntica, estratégica e
orientada à ação. As diretrizes CAST organizam-se em três princípios — **Engagement**,
**Representation** e **Action & Expression** — e oferecem opções para reduzir barreiras e aumentar
o acesso a cada princípio.

**Síntese local**: UDL é design universal **aplicado ao domínio da aprendizagem**, com vocabulário
próprio e foco em agência, não um quarto sinônimo genérico de acessibilidade de interface.

### 1.7 Quadro comparativo (síntese local)

| Termo | Unidade típica | Pergunta que responde | Momento | Status normativo |
| Acessibilidade (CRPD Art. 9) | Ambiente, serviço, TIC | Todas as pessoas conseguem acessar e participar em igualdade? | Contínuo; inclui remoção de barreiras | Obrigação de Estados Parte |
| Design universal (CRPD Art. 2; NC State) | Produto, ambiente, programa, serviço | Como projetar para o maior número sem adaptação especial? | *Ex ante*, no artefato | Definição convencional; não substitui dispositivos assistivos |
| Acomodação razoável (CRPD Art. 2) | Caso particular | Que modificação necessária e apropriada remove a barreira aqui? | *Ex post* ou pontual | Direito individual; limite de ônus desproporcional |
| Design inclusivo (Microsoft) | Processo de design | Quem ficou de fora e por quê? | Durante o processo | Metodologia, não padrão de conformidade |
| Ability-based design (Wobbrock et al.) | Sistema interativo | O que esta pessoa pode fazer, e como o sistema se ajusta? | Processo **e** runtime | Refinamento conceitual; 2 princípios obrigatórios |
| UDL (CAST) | Ensino e aprendizagem | Como oferecer múltiplas opções para engajar, representar e expressar? | Projeto instrucional | Quadro educacional |

## 2. Os 7 princípios do design universal (NC State, v2.0, 1997)

**Fonte diz** ([PDF](https://design.ncsu.edu/wp-content/uploads/2022/11/principles-of-universal-design.pdf);
mesmo texto na [página do centro](https://design.ncsu.edu/research/center-for-universal-design/)).
Os nomes e as definições abaixo são do original; as diretrizes são resumidas, com os números
originais preservados. O próprio documento adverte que os princípios **não constituem todos os
critérios de bom design** — apenas de design universalmente utilizável — e que estética, custo,
segurança, gênero e adequação cultural também devem ser considerados.

| # | Princípio | Definição da fonte | Diretrizes (resumo) |
|---|---|---|---|
| 1 | **Equitable Use** / Uso equitativo | O design é útil e comercializável para pessoas com habilidades diversas | 1a. Mesmos meios de uso para todos: idênticos quando possível, equivalentes quando não; 1b. evitar segregar ou estigmatizar; 1c. privacidade, segurança e proteção igualmente disponíveis; 1d. tornar o design atraente a todos |
| 2 | **Flexibility in Use** / Flexibilidade de uso | O design acomoda ampla gama de preferências e habilidades individuais | 2a. escolha de métodos de uso; 2b. acesso para destros e canhotos; 2c. facilitar exatidão e precisão; 2d. adaptar-se ao ritmo do usuário |
| 3 | **Simple and Intuitive Use** / Uso simples e intuitivo | Fácil de entender independentemente de experiência, conhecimento, habilidades linguísticas ou concentração | 3a. eliminar complexidade desnecessária; 3b. coerência com expectativas e intuição; 3c. ampla gama de letramento e idiomas; 3d. ordenar informações por importância; 3e. prompts e feedback efetivos durante e após a tarefa |
| 4 | **Perceptible Information** / Informação perceptível | Comunica a informação necessária com eficácia, independentemente das condições ambientais ou das habilidades sensoriais | 4a. modos diferentes (pictórico, verbal, tátil) para apresentação redundante; 4b. contraste adequado; 4c. maximizar legibilidade; 4d. diferenciar elementos de forma descritível; 4e. compatibilidade com técnicas ou dispositivos usados por pessoas com limitações sensoriais |
| 5 | **Tolerance for Error** / Tolerância a erro | Minimiza perigos e consequências adversas de ações acidentais ou não intencionais | 5a. dispor elementos para minimizar riscos: mais usados, mais acessíveis; perigosos eliminados, isolados ou protegidos; 5b. avisos; 5c. recursos *fail-safe*; 5d. desencorajar ações automáticas em tarefas que exigem vigilância |
| 6 | **Low Physical Effort** / Baixo esforço físico | Utilizável com eficiência, conforto e fadiga mínima | 6a. postura neutra; 6b. forças de operação razoáveis; 6c. minimizar ações repetitivas; 6d. minimizar esforço físico sustentado |
| 7 | **Size and Space for Approach and Use** / Tamanho e espaço para aproximação e uso | Tamanho e espaço adequados para aproximação, alcance, manipulação e uso, independentemente do tamanho corporal, postura ou mobilidade | 7a. linha de visão livre sentado ou em pé; 7b. alcance confortável sentado ou em pé; 7c. variações de tamanho de mão e pegada; 7d. **espaço adequado para o uso de dispositivos assistivos ou assistência pessoal** |

**Síntese local**: a diretriz 7d é prova interna de que o quadro NC State não proíbe tecnologia
assistiva — ele reserva espaço para ela. O mesmo vale para 4e. A "ausência de adaptação" da
definição deve ser lida como propriedade do projeto básico, não como proscrição de complementos.

## 3. Os 3 princípios do design inclusivo (Microsoft)

**Fonte diz** ([Microsoft Inclusive Design](https://www.microsoft.com/design/inclusive)). A página
introduz o conjunto dizendo que a exclusão ocorre quando resolvemos problemas com nossos vieses,
e que exclusions são oportunidades de experiências melhores:

1. **Recognize exclusion** — "We acknowledge bias and recognize exclusions that happen because of
   mismatches between people and experience." Reconhecer vieses e desencontros entre pessoas e
   experiências.
2. **Learn from diversity** — "Inclusive Design puts people in the center throughout the process
   because their fresh, diverse perspectives are the key to true insight." Pessoas no centro do
   processo, com perspectivas diversas como fonte de insight.
3. **Solve for one, extend to many** — "Everyone has abilities and limits. Creating products for
   people with permanent disabilities creates results that benefit everyone." Projetar para uma
   pessoa com deficiência permanente produz resultados que beneficiam a todos.

**Síntese local**: o terceiro princípio é a formulação industrial do *curb-cut effect*. Note a
diferença em relação ao design universal: ele **parte de um caso marginal para generalizar**; o
design universal **parte da generalidade e tenta cobrir a margem**.

## 4. Os 3 princípios do UDL (CAST)

**Fonte diz** ([CAST](https://www.cast.org/resources/about-universal-design-for-learning)): as
diretrizes são organizadas em três princípios; quando há variedade de opções para oferecer múltiplos
meios de abordar cada princípio, barreiras são reduzidas e o acesso àquele princípio aumenta.

| Princípio | Opções que a fonte descreve |
|---|---|
| **Engagement** / Engajamento | Interesses e identidades; esforço e persistência; capacidade emocional |
| **Representation** / Representação | Percepção; linguagem e símbolos; construção de conhecimento |
| **Action & Expression** / Ação e expressão | Interação; expressão e comunicação; desenvolvimento de estratégias |

**Síntese local**: os três funcionam como **eixos de variação instrucional**, não como uma lista de
tecnologias assistivas. A unidade de projeto é a opção oferecida ao aprendiz — o que torna UDL
naturalmente próximo de arquiteturas que precisam expor múltiplas representações de um mesmo
conteúdo.

## 5. Os 7 princípios de Ability-Based Design (Wobbrock et al., 2011)

**Fonte diz** ([PDF, Table 1](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)).
A tabela original divide os princípios em **STANCE** (postura), **INTERFACE** e **SYSTEM**, e
atribui a cada um um status explícito. As descrições abaixo são tradução livre das entradas da
Tabela 1; os status entre parênteses são os da fonte.

| # | Categoria | Princípio | Descrição (tradução livre da Tabela 1) | Status |
|---|---|---|---|---|
| 1 | STANCE | **Ability** / Habilidade | Designers voltam o foco para a habilidade, não para a *dis-ability*, esforçando-se por aproveitar tudo o que os usuários conseguem fazer | **Required** (obrigatório) |
| 2 | STANCE | **Accountability** / Responsabilização | Designers respondem ao desempenho insuficiente mudando **sistemas, não usuários**, deixando os usuários como são | **Required** (obrigatório) |
| 3 | INTERFACE | **Adaptation** / Adaptação | Interfaces podem ser autoadaptáveis ou adaptáveis pelo usuário, para proporcionar o melhor ajuste possível às habilidades | **Recommended** (recomendado) |
| 4 | INTERFACE | **Transparency** / Transparência | Interfaces podem dar ao usuário consciência das adaptações e meios de inspecionar, sobrescrever, descartar, reverter, armazenar, recuperar, pré-visualizar e testar essas adaptações | **Recommended** (recomendado) |
| 5 | SYSTEM | **Performance** / Desempenho | Sistemas podem considerar o desempenho do usuário e monitorar, medir, modelar ou prever esse desempenho | **Recommended** (recomendado) |
| 6 | SYSTEM | **Context** / Contexto | Sistemas podem sensoriar o contexto proativamente e antecipar seus efeitos sobre as habilidades dos usuários | **Recommended** (recomendado) |
| 7 | SYSTEM | **Commodity** / Commodity | Sistemas podem ser compostos por hardware e software baratos, acessíveis e disponíveis prontamente (*commodity*) | **Encouraged** (encorajado) |

**Fonte diz** (PDF, texto que acompanha a Tabela 1): todos os designs ability-based devem observar
os princípios 1–2; os princípios 3–6 são recomendados e não exigidos em todo design; o sétimo é
encorajado, com o entendimento de que soluções **customizadas e especializadas são frequentemente
justificadas, sobretudo para usuários com deficiências severas**. Ainda segundo o texto, o
princípio de responsabilização coloca o ônus da mudança no sistema, não no usuário: exigir que a
pessoa se retreine ou compre adaptações especiais a torna responsável por problemas que deveriam
ser resolvidos pelo projetista, erguendo barreiras de custo, complexidade, configuração e
manutenção. Quanto à transparência, o autor a estende a sistemas adaptáveis pelo usuário, para que
adaptações passadas ou feitas sem seu conhecimento continuem visíveis e alteráveis. Quanto ao
princípio 7, o texto observa que componentes *commodity* reduzem barreiras de custo, complexidade,
configuração e manutenção e facilitam a distribuição via Web — mas reconhece que sistemas
especializados, adaptados a usuários específicos, podem ser plenamente ability-based.

**Síntese local**: os status hierárquicos são a parte mais explorável para debate arquitetural.
"Obrigatório" define a **postura de projeto** (olhar para habilidade; assumir a mudança no sistema);
"recomendado" define **mecanismos** (adaptação, transparência, modelo de desempenho,
sensoriamento de contexto); "encorajado" define uma **preferência econômica** que admite exceções.
Confundir os três níveis gera a falsa obrigação de tornar todo sistema auto-adaptativo.

## 6. Nota crítica: design universal não é "one size fits all"

**Fonte diz** ([Wobbrock et al., PDF, §3.3](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)):
o design universal nasceu da arquitetura, em parte como resposta às limitações de abordagens
adicionais (*add-on*) como tecnologia assistiva e engenharia de reabilitação. Seus fundadores
ocuparam-se principalmente de espaços e ferramentas físicas, embora tenham formulado princípios
gerais aplicáveis a muitos campos. A crítica literal: "Universal design inescapably has a 'one size
fits all' ring, which suits door handles, knives, and building entrances, but may be more difficult
to employ with interactive computer systems, which deeply and for prolonged periods engage users'
motor, sensory, cognitive, and affective faculties."

Ainda segundo a fonte (§3.5), o questionamento atribuído a Harper (2007) é que abordagens
"universais" perguntam **"what can everyone do?"**, enquanto ability-based design pergunta
**"what can you do?"** — mais dirigido e menos dependente de um usuário médio hipotético. A
própria noção de habilidade é dinâmica: o artigo cita Newell (1995) para observar que a habilidade
não é estática e é influenciada pelo contexto.

**Fonte diz** ([Google, NAI benefits](https://developers.google.com/natively-adaptive-interfaces/guides/benefits)):
na leitura atual, a habilidade varia com ambiente, fadiga e tecnologia, e usuários não caem em
categorias binárias. O mesmo texto descreve o design universal como uma filosofia mais ampla de
acessibilidade inerente, exemplificada pelo *curb-cut effect*.

**Síntese local**: a tensão não é entre "acessível" e "universal", mas entre duas heurísticas de
partida. A heurística "todos" tende a produzir um artefato único robusto; a heurística "você, neste
contexto" tende a produzir um sistema que observa e se ajusta. A ressalva normativa do CRPD
(dispositivos assistivos não excluídos) e a diretriz 7d da NC State (espaço para dispositivos
assistivos) mostram que, mesmo na tradição universal, "todos" nunca significou "um único meio de
uso para toda e qualquer condição". Para sistemas interativos de longa duração, o risco apontado
por ABD é tratar variabilidade como caso limite em vez de condição normal.

## 7. Síntese para a tese

1. **Acessibilidade é o resultado; os outros são estratégias para obtê-lo.** O CRPD fornece o
   vocabulário normativo (acesso em igualdade de condições, eliminação de barreiras, padrões
   mínimos, acomodação razoável). NC State, Microsoft, CAST e Wobbrock fornecem heurísticas de
   projeto. Misturar os níveis produce afirmações como "o sistema é universalmente acessível",
   que só são auditáveis se dissermos **segundo qual critério**.
2. **Nunca usar "sem adaptação" como proscrição de tecnologia assistiva.** A frase completa da
   Convenção inclui a ressalva; omiti-la é alterar o sentido da definição. Em arquitetura, isso
   significa tratar pontos de extensão e dispositivos externos como parte legítima do desenho.
3. **Prevenir e acomodar são complementares.** O Art. 9(2)(h) pede TICs acessíveis desde o início;
   o Art. 2 garante acomodação razoável caso a caso. Um desenho que só oferece um caminho fixo
   empurra o custo da variação para o usuário e transforma exceção em barreira.
4. **Granularidade importa na conversão para software.** NC State fala em produtos e ambientes
   físicos (postura, força, alcance); Microsoft, em processo de descoberta de exclusão; CAST, em
   opções instrucionais; ABD, em sistema interativo que pode sensoriar contexto e adaptar-se.
   A tradução para uma proposta arquitetural deve escolher **quais dessas camadas estão em jogo**,
   em vez de colar os sete princípios de 1997 diretamente em componentes de software.
5. **O critério de responsabilidade é o mais discriminante.** "Mudar sistemas, não usuários"
   (ABD, *required*) é uma lente afiada para decidir onde vai a variabilidade: no contrato do
   sistema ou no treinamento e no equipamento extra da pessoa. Transparência (*recommended*) impede
   que essa adaptação se torne autoridade invisível sobre a experiência.
6. **Cuidado com a retórica do "caminho único".** O *curb-cut effect* e "solve for one, extend to
   many" são argumentos poderosos de difusão de benefícios, mas não substituem a verificação de que
   o caso marginal de fato foi atendido. O contínuo de habilidades e a variação situacional são
   contra-argumentos diretos à ideia de usuário médio.

A leitura cruzada com os artefatos da proposta, incluindo a verificação de que cada princípio
sobrevive à tradução para decisões de arquitetura, fica reservada a [04](04-integracao-na-arquitetura-ai-first.md).

## 8. Tabela de fontes

| ID | Fonte | URL | Natureza | Acesso |
|---|---|---|---|---|
| S1 | UN CRPD, Article 2 — Definitions | https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-2-definitions.html | Definições normativas de *reasonable accommodation*, *universal design* e discriminação | 2026-12-11 |
| S2 | UN CRPD, Article 9 — Accessibility | https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-9-accessibility.html | Obrigações de acessibilidade; padrões mínimos; TICs acessíveis desde o início | 2026-12-11 |
| S3 | NC State University, *The Principles of Universal Design*, v2.0 (4/1/1997) | https://design.ncsu.edu/wp-content/uploads/2022/11/principles-of-universal-design.pdf | Cartaz PDF; 10 autores listados em ordem alfabética; © 1997 NC State University | 2026-12-11 |
| S3b | NC State College of Design, Center for Universal Design | https://design.ncsu.edu/research/center-for-universal-design/ | Página institucional; texto dos princípios e histórico do centro (inativo por financiamento) | 2026-12-11 |
| S4 | Microsoft Inclusive Design | https://www.microsoft.com/design/inclusive | Metodologia industrial; três princípios | 2026-12-11 |
| S5 | CAST, About Universal Design for Learning | https://www.cast.org/resources/about-universal-design-for-learning | Quadro educacional; três princípios UDL | 2026-12-11 |
| S6 | J. O. Wobbrock, S. K. Kane, K. Z. Gajos, S. Harada, J. Froehlich, *Ability-Based Design: Concept, Principles and Examples*, ACM TACCESS 3(3), 2011 | https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.shtml | Abstract e metadados de citação | 2026-12-11 |
| S6b | Mesmo artigo, versão PDF do autor | https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf | Tabela 1 (7 princípios e status), §3.3, §3.5, §4 | 2026-12-11 |
| S7 | Google, Natively Adaptive Interfaces — accessibility benefits | https://developers.google.com/natively-adaptive-interfaces/guides/benefits | Documentação Pre-GA; habilidade como contínuo, *curb-cut effect*; conteúdo CC BY 4.0, código Apache 2.0 conforme declarado na página | 2026-12-11 |

**Verificação**: afirmações atribuídas foram conferidas contra as páginas e contra os PDFs nos
URLs acima em 2026-12-11, com extração de texto (`pdftotext`). Trechos entre aspas são literais
no original em inglês; o restante é paráfrase em PT-BR. Onde a fonte não declara licença, nada
foi inferido. Nenhuma ferramenta de auditoria automática de acessibilidade foi executada para
produzir este documento. Guia local `modern-web-guidance/accessibility` não foi necessário aqui:
o documento trata de definições e princípios, não de implementação de interface.
