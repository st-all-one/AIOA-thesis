# 04 — Integração crítica: de acessibilidade como disciplina a desenho universal como caminho padrão

Este documento confronta [`auy/07-acessibilidade.md`](../../draft/ai-optimized-architecture/auy/07-acessibilidade.md)
com o referencial de [design universal](01-definicoes-e-principios.md),
[padrões e avaliação](02-padroes-e-avaliacao.md) e
[exemplos reais e digitais](03-exemplos-reais-e-digitais.md). É proposta para debate: nada foi
aplicado ao `draft/`.

## 1. Veredito

[`auy/07`](../../draft/ai-optimized-architecture/auy/07-acessibilidade.md) está **certo no mecanismo
e ainda baixo na altitude**. Ele já evita o pior nível — `aria-label` como remédio local — e coloca
semântica no contrato, projeção da AST, runtime nativo e evidência. Isso é bom engenharia de
acessibilidade.

Ainda assim, ele continua tratando acessibilidade como **um subsistema com seis camadas, gates,
receitas e anti-padrões**. O resultado é uma disciplina bem desenhada: o agente deve *lembrar* de
declarar `a11y.capabilities`, *lembrar* de adicionar a projeção, *lembrar* de rodar axe/sniff. O
próximo passo correto ainda é um passo extra.

Design universal exige outra posição: **o caminho padrão já deve produzir o resultado universal**.
Não “adicionar acessibilidade à fatia”; fazer com que a fatia, ao ser gerada, já seja utilizável
pelos meios disponíveis — teclado, voz, leitor de tela, contraste, movimento reduzido, ampliação,
texto, e também pelo agente que procura um token.

A definição da [CRPD, Artigo 2](https://www.un.org/development/desa/disabilities/convention-on-the-rights-of-persons-with-disabilities/article-2-definitions.html)
é o norte: produtos, ambientes, programas e serviços usáveis por todas as pessoas, **sem necessidade
de adaptação ou desenho especializado**. Ela acrescenta a ressalva essencial: universal design
**não exclui** dispositivos de assistência quando necessários. Portanto, “universal por design” não
significa proibir tecnologia assistiva; significa **não exigir que a pessoa ou o agente consertem um
produto mal desenhado**.

## 2. O que a tese já tem de universal — e por quê

A tese já contém várias formas de remover adaptação antes que ela seja necessária:

| Mecanismo local | Efeito universal |
|---|---|
| Nome canônico repetido em artefatos (`01 §6.2`) | Uma busca, uma decisão — para humano e agente |
| token grep-friendly da ADR-004 (fornecida no corpus local) | A mesma feature é encontrada do banco à interface sem aprender vários dialectos de nome |
| `MODULE.md` único com frontmatter + prosa curta | Um contrato, duas leituras: máquina e humana |
| AST imutável + walker único + projeções exaustivas ([`auy/02 §6`](../../draft/ai-optimized-architecture/auy/02-arquitetura.md)) | Uma verdade, N saídas; nenhuma saída reimplementa a regra |
| CLI com `stdout` dado, `stderr` log, erro estruturado | Um resultado legível por máquina, sem adivinhar prosa |
| Comandos determinísticos e golden pequeno | A prova não depende de interpretação nem de ambiente vivo |
| `determinism.injected` e composição na raiz | Preferências e relógio viram dados, não magia espalhada |

O ponto interessante é que a tese já pratica design universal **para informação e para agentes**. O
que falta é estender essa mesma postura à acessibilidade humana, em vez de tratá-la como uma
família separada de invariantes.

## 3. Por que `auy/07` ainda é exercício

Quatro sintomas mostram que a acessibilidade ainda está sendo *acrescentada*, não *constituinte*.

1. **`a11y.capabilities` como conjunto declarado.** O módulo precisa dizer quais capacidades
   suporta. Isso cria um orçamento de acessibilidade, do mesmo modo que `ports.budget` cria um
   orçamento de costuras. Útil como exceção; errado como default. O caminho padrão já deveria
   suportar semântica, teclado, contraste, movimento e idioma.

2. **Seis camadas viram seis filas de trabalho.** L0–L5 são boa diagnóstica, mas na prática viram
   seis lugares onde o agente precisa lembrar de agir. A tese já aprendeu que camada não é
   benefício direto quando vira cerimônia ([`18 §4.4`](../../draft/ai-optimized-architecture/18-global-review-and-minimal-core.md)).

3. **A projeção `a11y` ainda é especial.** Ela está ao lado de `json`, `summary` e `trace`, como
   uma saída entre outras. Em desenho universal, a **semântica acessível é a projeção-base**; as
   outras saídas derivam dela. Não deve existir uma saída “normal” e outra “acessível”.

4. **Evidência vira disciplina.** axe + sniffCSS + golden + E2E + leitor de tela são necessários,
   mas aparecem como lista de obrigações. O resultado é "provar que não falhei", não "construir de
   um modo que não possa falhar".

A crítica de
[Ability-Based Design](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf)
é precisa aqui: o sistema deve mudar, não a pessoa. Em vez de perguntar “qual deficiência o usuário
tem?”, pergunta-se “o que o usuário consegue fazer, em qual contexto?”. O análogo para a tese é:
em vez de “quais capacidades este módulo declara?”, perguntar “por quais meios esta verdade pode
ser percebida, operada, compreendida e verificada?”.

## 4. Como integrar sem criar outro subsistema

### M1 — Semântica mínima como propriedade do dado, não flag de UI

Todo nó com significado na AST carrega, desde a criação:

- **nome** legível (o que é, não como se parece);
- **natureza** programaticamente determinável (o papel que o dado exerce);
- **valor** em forma textual equivalente;
- **idioma** daquele texto;
- **estado** quando mudar (salvo, salvando, erro, desabilitado — nunca só cor);
- **alternativa** para mídia (texto, transcrição, descrição).

Isso é o `AccessibleContent` de `auy/07`, mas promovido de DTO opcional a **contrato mínimo de
qualquer nó semântico**. Um nó sem nome legível é erro de manifesto, não `aria-label` posterior.

### M2 — Uma projeção semântica, N superfícies

Substituir “projeção `a11y`” por **projeção semântica canônica**, da qual derivam:

```text
AST selada
 ├── semantic view  → nome, papel, estado, idioma, equivalências
 ├── json           → contrato de dados
 ├── summary        → resumo determinístico
 ├── trace          → evidência com política selada
 ├── visual         → HTML/Imagem
 ├── voice          → fala/leitura
 └── cli            → texto para agente/humano
```

A regra de `projection.exhaustive` continua: novo `kind` sem projetor semântico falha antes de
existir superfície. A diferença é que a acessibilidade deixa de ser uma das saídas e passa a ser a
**condição de possibilidade de todas as saídas**.

### M3 — Múltiplos meios por padrão (UDL aplicado à arquitetura)

Os três princípios do
[CAST UDL](https://www.cast.org/resources/about-universal-design-for-learning) — engajamento,
representação, ação e expressão — traduzem-se bem:

| UDL | Tradução arquitetural |
|---|---|
| Múltiplos meios de representação | Texto, estrutura, cor+forma+ícone, voz, resumo, tabela; todos derivados da mesma AST |
| Múltiplos meios de ação e expressão | Mesma operação por teclado, ponteiro, voz, CLI e API — sem “modo acessível” separado |
| Múltiplos meios de engajamento | Erro acionável em texto, estado anunciado, baixa fricção, preferências previsíveis |

Não é preciso criar quatro interfaces. É preciso que a **mesma operação não dependa de um único
meio**.

### M4 — Nativo primeiro, ARIA como exceção documentada

O guia local `modern-web-guidance/accessibility` resume a regra: “Prefer HTML elements and
attributes to ARIA”. Na arquitetura isso significa:

- `<button>`, `<label>`, `<table>` com `th/scope`, `<dialog>` nativo, `popover` quando não modal;
- ordem de foco igual à ordem do DOM; nenhum `tabindex` positivo;
- `:focus-visible` com contraste ≥3:1 quando o foco for customizado;
- alvos ≥24 px, ampliados em ponteiro coarse;
- uma região `polite` e uma `assertive` por página, com debounce;
- `prefers-reduced-motion`, `forced-colors`, `prefers-contrast` e idioma tratados como entradas
  do sistema, não ajustes cosméticos depois.

Isso é exatamente o que `auy/07 §6` já diz. A mudança é de local: deixar de ser receita de runtime
e passar a ser **forma canônica de renderização gerada**.

### M5 — Preferências entram na composição, não no CSS de fim de linha

Reduzir movimento, aumentar texto, trocar contraste, escolher idioma e modo de entrada são dados de
contexto. Devem ser resolvidos no composition root e virar saída determinística (por exemplo,
atributos no `<html>`), sem FOUC e sem `style` inline. A tese já tem o mecanismo:
`determinism.injected` + `root.owned`. Não precisa de novo padrão.

### M6 — O token grep-friendly é a ponte corpo–tecnologia

A ADR-004 citada pelo usuário é o exemplo mais concreto de universalidade informacional: um token
canônico gera todas as formas derivadas, e uma busca alcança a árvore inteira. Aplica-se aqui sem
metáfora frouxa:

> Um **id semântico** deve atravessar AST, contrato, rota, tabela, evento, teste, saída CLI,
> documento e rótulo acessível.

Assim como o programador não precisa saber se o artefato está em Pascal, kebab ou snake, o leitor
de tela, o agente e a pessoa não deveriam precisar aprender um “dialeto de acessibilidade” para
encontrar o mesmo significado. Nome canônico é acessibilidade cognitiva e operacional ao mesmo
tempo.

### M7 — Evidência como golden de contrato, não checklist

Manter axe/sniff/manual AT, mas com papel diferente:

- golden pequeno da **árvore semântica canônica** por módulo/verbo — nunca dump de DOM;
- axe cobre piso técnico; sniff mede alvo/movimento; nenhum dos dois sozinho prova uso real;
- teste manual com NVDA/VoiceOver/TalkBack é amostragem de universalidade, não burocracia;
- `verify` continua o único sinal de pronto, mas o gate só dispara quando o contrato semântico
  muda. Se remover o gate não muda o resultado, ele sai.

## 5. O que remover de `auy/07` para evitar cerimônia

| Hoje | Proposta | Razão |
|---|---|---|
| `a11y.capabilities` obrigatório por módulo | Default universal; capacidades só para exceção com ADR | Remove orçamento de acessibilidade |
| Seis camadas L0–L5 como filas de trabalho | Duas propriedades: invariância semântica e equivalência de meios | Menos conceitos, mesma cobertura |
| Projeção `a11y` ao lado das outras | Projeção semântica como base das demais | Elimina “saída normal” vs “saída acessível” |
| Gate por capacidade | Gate por mudança do contrato semântico + piso axe/sniff | Gate congrua com sinal observável |
| Receitas com passo explícito de a11y | Receita herda o caminho canônico; sem passo extra | Acessibilidade invisível por design |

O que fica: nativo primeiro, ordem do DOM, foco visível, alvos medidos, movimento respeitado,
idioma da URL, mídia com equivalente textual, PII barrada, projeções exaustivas e evidência
determinística. O que muda é o **status**: deixam de ser checklist e viram propriedade do caminho
padrão.

## 6. Exemplo de golden path

**Hoje:** adicionar um campo exige contrato → teste → `AccessibleContent.label`/`lang` → projeção
`a11y` → gate.

**Depois:** adicionar um campo exige contrato → nó semântico com nome, natureza, valor, idioma e
estado → todas as projeções regeneram → `repo verify` compara a árvore semântica canônica. Não
existe tarefa “tornar acessível”, porque o campo não existe como dado sem semântica.

O mesmo vale para uma interação: a operação é registrada uma vez no `operations`/`registro de
funções`; teclado, voz, ponteiro e CLI são projeções do mesmo contrato, não handlers paralelos.

## 7. Riscos e tensões honestas

- **Universal design não é “tamanho único”.** A própria literatura
  ([Ability-Based Design](https://www.eecs.harvard.edu/~kgajos/papers/2011/wobbrock11abd.pdf))
  critica o “what can everyone do?” e propõe “what can you do?”. A resposta da tese não é negar
  adaptação, mas torná-la **transparente, barata e opcional**, nunca condição de entrada.
- **Tecnologia assistiva continua necessária.** CRPD Artigo 2 é explícito. O objetivo é eliminar
  adaptação *imposta por mau design*, não eliminar leitores de tela, Braille ou comandos por voz.
- **Padronizar cedo pode congelar erro semântico.** Por isso o caminho universal precisa de ADR de
  exceção e teste com pessoas reais; o guia local é claro que automação não prova usabilidade.
- **Métrica errada destrói a ideia.** Contar `aria-*` ou axe score repete o erro de contar linhas.
  A métrica coerente com a tese é `tokens por decisão correta` estendida a
  `adaptações necessárias por funcionalidade`.

## 8. Conclusão para debate

A tese não precisa “acrescentar acessibilidade”. Precisa **reconhecer que já tem os mecanismos de
design universal** — verdade única, nome canônico, projeções exaustivas, erro acionável, comando
determinístico — e aplicá-los ao acesso humano com a mesma seriedade com que já aplica ao acesso
das máquinas.

A frase-síntese proposta:

> O caminho dourado é aquele em que o dado já nasce com significado, a operação já nasce com
> equivalentes de uso, e a prova já nasce com o mesmo token que o agente usa para encontrar a
> feature. Acessibilidade deixa de ser um passo quando o produto não consegue existir sem ela.
