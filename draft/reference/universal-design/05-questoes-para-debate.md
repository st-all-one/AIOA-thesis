# 05 — Perguntas para debate antes de tocar no draft

Este documento não decide; ele separa o que é **piso obrigatório**, o que é **norte de desenho** e o
que ainda depende de evidência. As recomendações abaixo são ponto de partida, não consenso.

## 1. Design universal é princípio da tese ou atributo de qualidade?

| Opção | Ganho | Risco |
|---|---|---|
| Atributo de qualidade, como performance | Fácil de aceitar; não muda a estrutura | Continua sendo checklist e trabalho extra |
| **Princípio do caminho dourado (recomendado)** | O default já produz acessibilidade; sem passo extra | Exige mexer no formato do dado e nas projeções |

Recomendação: princípio, mas com **núcleo operacional mínimo** — semântica mínima no dado,
projeção semântica exaustiva, equivalentes de uso e evidência derivada. O resto fica em background.

## 2. Manter `a11y.capabilities` no manifesto?

Argumento a favor: explicita superfícies e evita que o agente esqueça um meio de uso.
Argumento contra: cria um orçamento de acessibilidade e transforma universalidade em declaração
opcional.

**Recomendação:** remover do default. Manter apenas `surfaces`, `lang_source` e uma cláusula de
exceção para superfícies que não conseguem semântica nativa (canvas, realidade imersiva), com ADR
ligado ao diff.

## 3. A projeção `a11y` deve continuar nomeada assim?

Se continuar ao lado de `json/summary/trace`, reforça a ideia de uma saída acessível paralela à
saída normal.

**Recomendação:** renomear para **projeção semântica** e torná-la a raiz das demais. `json`,
`summary`, `trace`, `visual`, `voice` e `cli` derivam dela. O nome `a11y` sobrevive apenas como
alias em documentação antiga, não como conceito operacional.

## 4. Onde vivem as preferências da pessoa?

Se viram CSS espalhado ou estado global, voltam a ser adaptação tardia.

**Recomendação:** entram no `BuildContext`, são resolvidas no composition root e produzem saída
determinística. É o mesmo mecanismo de `determinism.injected`: movimento reduzido, contraste,
idioma, escala de texto e modalidade de entrada são dados de contexto, não efeito colateral.

## 5. Como medir sem cair em teatro?

| Métrica ruim | Por que falha | Métrica melhor |
|---|---|---|
| axe score 100 | Piso técnico, não usabilidade | Mudanças no contrato semântico por feature |
| Contagem de `aria-*` | Incentiva remendo | Adaptações manuais necessárias por funcionalidade |
| Checklist L0–L5 | Vira disciplina | `tokens por decisão correta` para tarefas com leitor de tela/teclado |

**Recomendação:** nenhuma métrica entra na linha de base sem medição antes/depois. O primeiro run
deve comparar uma tarefa com o caminho atual e outra com o caminho semântico proposto.

## 6. Qual é o papel de pessoas com deficiência no processo?

O guia `modern-web-guidance/accessibility` é direto: nenhuma ferramenta sozinha determina se um
site é acessível; é necessária avaliação humana informada. Isso não é detalhe operacional — é a
diferença entre desenhar *para* alguém e desenhar *com* alguém.

**Recomendação:** manter amostragem manual com NVDA/Chrome, VoiceOver/Safari e TalkBack/Android
como parte da evidência, mas fora do `ctx`. Ela corrige o contrato; não vira tarefa recorrente por
feature.

## 7. Como conectar isso à ADR-004 sem forçar metáfora?

A ADR-004 não é sobre acessibilidade; é sobre **rastreabilidade por identidade única**. A conexão
legítima é estrutural:

- um token canônico deriva todas as formas de nome;
- um id semântico canônico deve derivar todas as formas de uso;
- uma busca única deve alcançar contrato, dado, rota, teste, evento, documento e rótulo acessível.

**Pergunta aberta:** o manifesto deve exigir `semantic_id` explícito ou pode derivar de
`(id, token, kind)`? Derivar é mais barato; exigir campo é mais explícito. Decisão pendente.

## 8. O que é piso e o que é norte?

| Camada | Papel | Exemplo |
|---|---|---|
| **Piso legal/técnico** | Não negociável, mas insuficiente | WCAG 2.2, EN 301 549, contraste mínimo, keyboard, status messages |
| **Norte de desenho** | Meta que muda o default | Sem necessidade de modo especial; uma verdade, todos os meios |
| **Evidência** | Prova, não projeto | axe, sniff, golden semântico, teste manual com AT |

**Recomendação:** nunca apresentar conformidade como “pronto”. A tese deve dizer explicitamente:
“passar no gate é condição mínima; universalidade é propriedade do desenho”.

## 9. Risco de overengineering

Este dossiê pode ser lido como convite para criar mais seis camadas, nove gates e um novo subsistema.
A regra de corte da própria tese vale aqui:

1. qual sinal observável muda?
2. quem paga a violação — agente/pessoa ou só o time?
3. o erro diz o próximo passo?
4. remover o mecanismo muda o diff ou o custo?

Se a resposta 4 for “não”, a ideia vira cerimônia e fica de fora.

## 10. Decisão mínima que precisamos tomar

Antes de qualquer edição no draft, decidir apenas isto:

> A acessibilidade deixa de ser uma projeção especial e passa a ser a **condição de existência**
> de qualquer nó semântico e de qualquer operação?

Sim: o próximo passo é redesenhar `auy/07` em dois invariantes (invariância semântica e
equivalência de meios) e mover o resto para evidência/background.
Não: mantemos `auy/07` como está e seguimos com disciplina explícita — com o custo honesto de que
universalidade continuará sendo esforço extra.
