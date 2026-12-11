# 06 — Reflexão final: benefício real, disciplina, invariantes e universalidade

## 1. A pergunta

Ao revisar o corpus, aparecem duas distinções. A primeira: nem toda prática que melhora um time
melhora um agente. A segunda, co-igual: nem toda prática que melhora o agente melhora o produto
entregue a pessoas. Algumas reduzem os três custos; outras são disciplina mecanizável; outras ainda
são julgamento legítimo. A universalidade não é nenhuma das três — é construção do resultado.

## 2. Resposta curta

> Só beneficia IA o que reduz contexto, decisão ou verificação **e pode ser provado sem conversa**.
> O que beneficia pessoas no produto gerado não é “o restante”: é propriedade construída no
> contrato, no gerador e no produto final. Universal é horizonte, não disciplina a mecanizar.

## 3. As três classes

| Classe | Definição | Exemplos | Efeito no agente |
|---|---|---|---|
| **A — benefício direto** | O mecanismo reduz um dos três custos por si | `ctx` ordenado, contrato público separado por papel, teste por módulo, erro estruturado | Decide e prova sem explorar |
| **B — disciplina mecanizável** | Boa prática que só vira vantagem com gate | nome canônico, `MODULE.md`, receitas, gerador, orçamento de portas | Deixa de ser texto e passa a ser sinal |
| **C — julgamento legítimo** | Decisão com evidência, não forma fixa | modelar domínio rico, desenhar limite, extrair serviço, negociar conflitos entre universalidades | Vira ADR com gatilho, não regra rígida |

A confusão mais comum é tratar **B como se fosse A**: escrever a convenção e acreditar que o agente
a segue. Convenção escrita é contexto consumido; convenção checada é contexto economizado.

A segunda confusão é tratar **C como se fosse B**: criar gate para “usar agregado” ou “sempre
isolar” e produzir arquitetura de faz-de-conta. Julgamento vira registro, não moldura.

A terceira confusão é tratar o design universal como classe B: ele não ganha valor ao virar gate, e
sim ao ser construído. Também não é classe C, porque não é opinião opcional. Renúncia a meio,
idioma ou contexto padrão é exceção com população afetada e ADR ligada ao diff.

Segurança não é A, B ou C: é invariante de confiança transversal. Não ganha valor ao virar
checklist, projeção `security` ou campo `security.*`; entra nas três fronteiras — linguagem como
dado, efeito declarado e limitado, proveniência verificável — construídas no contrato, no gerador
e no produto. Renúncia a default seguro é decisão C com dono e ADR ligada ao diff.

## 4. Como disciplina vira garantia

**Invariante**, aqui, é uma propriedade observável, checada de forma barata e automática, cuja
violação muda o comportamento do agente de modo previsível.

```text
sinal observável        → gate barato             → erro acionável              → medição
token duplicado no       checagem no manifesto      "token X em A e B;             tokens/decisões
manifesto e na pasta      (milissegundos)            use o dono A"                 antes/depois
```

Os quatro passos são obrigatórios:

1. **Sinal** — sem algo observável, não há gate; há só opinião.
2. **Gate** — se for caro, sai do loop e vira cerimônia de fim de dia.
3. **Erro** — se não aponta o próximo passo, o agente volta a explorar.
4. **Medição** — sem antes/depois, não se sabe se o gate ajudou ou só encheu o relatório.

> Regra de ouro: **se remover o gate o resultado do agente não muda, o gate é cerimônia**. Se muda
> para pior, ele era invariante. Se muda só para humanos, é disciplina e deve ficar fora do `ctx`.

**Exceção:** “muda só para humanos” é exatamente o caso do produto final. Essa mudança não sai nem
fica fora do `ctx` por ser “disciplina”: ela entra no contrato e no gerador. O que sai é o texto que
descreve a mudança sem alterá-la.

## 5. Catálogo histórico de invariantes

Registro completo dos 64 IDs. **Não é linha de base**: use `18` §6 para decidir o que entra no
`ctx`. INV-20 (`layout.guard`) foi removido e não é gate; INV-21 (`module.layout`) é o mesmo
mecanismo de `gen.only_path` e não entra como ID separado. INV-45/46/47/62 são políticas de
golden/CLI, não gates independentes.

| ID | Invariante | Sinal observável | Gate | Melhoria garantida | Origem |
|---|---|---|---|---|---|
| INV-01 | `manifest.valid` | Front matter incompleto | Schema do manifesto | `ctx` não começa com dado errado | 01/02 |
| INV-02 | `token.unique` | Mesmo `(id, token)` em dois donos ou alias não declarado | Checagem de aliases; índice expõe `context.token`, falha com token canônico | Uma busca desambiguada, uma decisão | 01/02 |
| INV-03 | `surface.exports` | Símbolo público fora do papel de contrato declarado | Gate de superfície por papel | Consumidor não lê implementação | 02 |
| INV-04 | `boundary.imports` | Import direto entre módulos | AST/arch gate | Paralelismo sem coordenação prévia | 02/04 |
| INV-05 | `boundary.data` | SQL/ORM em tabela alheia | Guard de propriedade | Acoplamento invisível detectado | 02 |
| INV-06 | `test.located` | Caso de uso sem teste mapeado | Manifesto + `repo test` | Verificação por unidade | 01/02/03 |
| INV-07 | `commands.live` | Comando do manifesto não resolve | Snapshot do comando | Autonomia não quebra com deriva | 01/05 |
| INV-08 | `ctx.always_verifies` | Saída do `ctx` sem comando final | Checagem da saída | Agente sempre sabe como provar | 03/05 |
| INV-09 | `ctx.bounded` | Pacote acima de `--max-tokens` | Orçamento + corte explícito | Contexto não estoura silenciosamente | 05 |
| INV-10 | `index.fresh` | Hash do índice ≠ hash dos manifestos | Freshness gate | Mapa estrutural confiável | 02/05 |
| INV-11 | `recipes.executable` | Comando ou arquivo citado não existe | Lint de receita | Prompt eficiente não apodrece | 02/05 |
| INV-12 | `ports.budget` (condicional) | Portas declaradas acima do limite; segunda costura ou porta sem justificativa | Contagem + `adr.linked` | Decisão de costura não se repete | 02/04 |
| INV-13 | `adr.linked` (condicional ativo) | Nova porta/serviço ou diff sem ADR referenciado | Gatilho no diff, ADR ligado ao diff | Julgamento vira registro recuperável | 04/05 |
| INV-14 | `determinism.injected` | Relógio/id/random soltos no caso de uso | AST gate | Gate comparável, sem flake | 01/03 |
| INV-15 | `errors.structured` | Erro fora do schema acordado | Schema de erro | Correção sem abrir o repositório | 01/03/05 |
| INV-16 | `sandbox.clean` | Segredo real ou efeito externo no teste | Sandbox guard | Reversibilidade e sem vazamento | 01/05 |
| INV-17 | `gen.only_path` | Arquivo gerado sem checksum reconhecível | Gate do gerador | Caminho de ouro de fato único | 01/05 |
| INV-18 | `metrics.observed` | Métrica autorrelatada pelo agente | Coleta em execução real | Melhoria mensurável, não narrada | 05 |
| INV-19 | `verify.only_gate` | “Verde” vindo de fora de `repo verify` | Gate único de pronto | Fim de tarefa inequívoco | 05 |
| INV-22 | `root.owned` | Acesso global/estático a instância mutável | AST gate no composition root | Testes e agentes isolados | 08 |
| INV-23 | `build.validates` | Builder sem validação no `build()` | Contract test + schema | Erro antes de qualquer I/O | 08 |
| INV-24 | `factory.as.port` | Herança de criador dentro de casos de uso | Gate de arquitetura | Variação sem hierarquia oculta | 08 |
| INV-25 | `trace.replayable` | Trilha sem `hydrate` verificável; `trace.policy` ausente no replay | Replay em sandbox lendo `trace.policy` | Evidência reproduzível | 10 |
| INV-26 | `exact.numeric` | `float` em valor monetário ou taxa | Gate de tipo | Determinismo entre linguagens | 10 |
| INV-27 | `projection.single_source` | Projeção reconstrói regra em vez de ler a AST | AST diff | Uma verdade, muitas saídas | 10 |
| INV-28 | `ast.versioned` | AST sem `schema` versionado; replay sem `trace.policy` selado | Schema check + política selada na trilha | Replay sobrevive à evolução | 10 |
| INV-29 | `trace.pii_boundary` | Ator/token em projeção pública ou telemetria | Gate de saída | Auditoria rica, saída limpa | 10 |
| INV-30 | `composite.immutable` | Nó com `add`/`remove` ou mutação após `seal()` | AST gate + freeze check | Replay idêntico, paralelismo seguro | 11/12 |
| INV-31 | `projection.exhaustive` | `kind`/`type` novo sem projetor correspondente | Cobertura do registro de projeções | Uma verdade, N saídas sem divergência | 11/12 |
| INV-32 | `adapter.generated` | Adapter manual onde o manifesto declara porta | Diff do gerador | Fronteira previsível, fake garantido | 11/12 |
| INV-33 | `edge.declared` | Guard/cache/audit aplicado fora do entrypoint | AST gate no root | Efeito visível no diff, sem magia | 11/12 |
| INV-34 | `flyweight.immutable` | Objeto compartilhado mutável entre módulos | Freeze check no root | Isolamento preservado | 11/12 |
| INV-35 | `dispatch.declared` | Operação executada sem entrada no manifesto | Registry + AST gate | Comportamento descoberível | 13/14/15 |
| INV-36 | `pipeline.terminal` | Pipeline sem passo terminal ou que engole o pedido | Checagem da cadeia | Fail-loud preservado | 13/14/15 |
| INV-37 | `event.declared` | Evento/listener fora do manifesto; listener sem `operation.id` declarado | Diff do manifesto: `schema: event/1` e `order` no evento | Ordem e autoria visíveis | 13/14/15 |
| INV-38 | `state.as_data` | Objeto de estado com backreference ao contexto | AST gate | Mudança visível no `diff` | 13/14/15 |
| INV-39 | `no.template.inheritance` | Herança de esqueleto de algoritmo em casos de uso | Gate de arquitetura | Sem hierarquia oculta | 13/14/15 |
| INV-40 | `strategy.budget` | Registro de strategies acima do limite sem ADR | Contagem + `adr.linked` | Variação com evidência | 13/14/15 |
| INV-41 | `unmatched.error` | Regra/pedido sem casamento cai em ação padrão silenciosa | Cobertura de `default.error` | Fail-loud na borda | 16 |
| INV-42 | `ast.closed` | Operador, laço, estado mutável ou I/O fora da allowlist da DSL | AST gate | Poder limitado, decisão barata | 16 |
| INV-43 | `ctx.hot_first` | Entrada fria antes da quente ou ordem sem política de frequência | Ordem do `ctx` + medição | Contexto quente primeiro | 16 |
| INV-44 | `manifest.linted` | Manifesto fora do schema/lint da casa | Schema lint no CI | Contrato consistente antes do código | 16 |
| INV-45 | `derived.generated` | Doc/fake/fixture/golden escrito à mão onde o schema pode gerar | Diff do gerador | Uma fonte, N derivados | — |
| INV-46 | `stdio.contract` | Log em stdout ou envelope divergente entre verbos | `--json 2>/dev/null` + golden por módulo/verbo/invariante | Uma máquina lê a saída sem adivinhar | — |
| INV-47 | `exit.frozen` | Código novo/mudado sem matriz e golden derivado | Matriz por verbo + `golden/<module>/<verb>.json` versionado por schema | Erro acionável sem prosa | — |
| INV-48 | `closed.sets` | Enum/flag de lista aceita valor fora do conjunto sem sugestão | Validação fechada com sugestão | Correção em uma edição | 17 |
| INV-49 | `list.unambiguous` | Forma por espaço, alias duplo ou posicional usado como metadado | Parser gate | Nenhum valor descartado em silêncio | 17 |
| INV-50 | `scope.required` | Varredura global sem filtro nem opt-in explícito | Exit 2 no comando | Custo e ruído nunca acidentais | 17 |
| INV-51 | `disclosure.gradual` | Saída default entrega corpo completo de todos os hits | Custo de contexto medido | Contexto gasto no hit que decide | 17 |
| INV-52 | `handoff.budgeted` | Handoff sem orçamento, `dropped` ou retomada 1:1 | Teste de bytes idênticos | Retomada sem re-busca e sem estouro | 17 |
| INV-53 | `propose.accept` | Escrita/merge/forget sem fase de proposta e aceite | Diff de propostas | Nenhuma mutação silenciosa | 17 |
| INV-54 | `close.evidence` | Tarefa fechada sem `outcome` inferido de validator | Gate de evidência | “Pronto” com lastro | 17 |
| INV-55 | `derived.not_stored` | Confiança, papel, progresso, impacto ou expiração gravados como campo | AST/schema gate | Uma verdade, N projeções sem mentira | 17 |
| INV-56 | `degrade.warned` | Canal opcional falha sem `warnings[]` ou muda exit | Envelope + `strict` config | Degradação visível sem falso verde | 17 |
| INV-57 | `commit.staged` | Escrita multiarquivo sem ordem segura ou rebuild parcial | Crash-injection + stress | Leitor nunca vê estado pela metade | 17 |
| INV-58 | `determinism.linted` | Relógio/FS/RNG/HashMap/panic diretos no núcleo | Lint de proibição | Determinismo checado pelo compilador | 17 |
| INV-59 | `edges.explicit` | Extração textual virada aresta canônica | Diff do grafo | Sugestão não contamina a verdade | 17 |
| INV-60 | `edge.catalog` | Borda ou verbo novo sem teste que o trava | Matriz + catálogo | Mapa de impacto legível por IA | 17 |
| INV-61 | `agent.source.readonly` | Ferramenta escreve na fonte de memória do agente | Permissão de escrita no adaptador | Posse clara, sem migração de schema alheio | 17 |
| INV-62 | `protocol.static` | Protocolo injetado muda com estado ou versão sem golden derivado | Golden por módulo/verbo/invariante, `sha256` + seed/fixture mínima para saídas grandes | Cache e retomada estáveis | — |
| INV-63 | `why.closed` | Motivo livre ou contribuição de canal ausente no `--json` | Enum + envelope | Explicação parseável e diagnóstico sem LLM | 17 |
| INV-64 | `id.derived` | Id inventado, reescrito na reclassificação ou `body_hash` divergente | Recálculo determinístico | Linhagem estável sob retry e movimento | 17 |

A **linha de base operacional** — 14 invariantes, condicionais e diferidos — está em
[18-global-review-and-minimal-core.md](18-global-review-and-minimal-core.md) §6; use-a para decidir
o que entra no `ctx`. Nenhum INV vira gate operacional sem constar em `18` §6.

Nota sobre golden: **golden é snapshot derivado do contrato, não verdade**. É gerado por
módulo/verbo/invariante em `golden/<module>/<verb>.json` (normalizado, sem timestamps/ids/paths),
versionado por schema, nunca carregado em `ctx`, e muda só com mudança intencional de contrato/ADR.
INV-45/46/47 valem essa política; metadados vivem no manifesto/índice, não em cabeçalhos de código.

Invariantes devem ser **negativos e baratos**: “não existe alias”, “não existe import cruzado”,
“não existe comando ausente”. Regras positivas (“use bons nomes”, “modele bem”) não são checáveis
sem virar comitê. Invariantes negativos provam ausência de erro; não provam que ninguém ficou de
fora. Essa pergunta é respondida na construção do contrato, do gerador e do produto.

## 6. O que não deve virar invariant

| Prática | Por que não vira gate rígido | Tratamento correto |
|---|---|---|
| Modelar domínio rico | Forçar agregado cria cerimônia onde não há invariante | INV-06: se há invariante, nomeie-a como `{id, rule, test, aggregate?}` e teste-a |
| Desenhar limite de domínio | Um gate congela o limite errado | INV-13: novo módulo exige ADR com alternativas |
| Extrair microsserviço | Custo organizacional não é forma de código | INV-13 + evidência de escala/propriedade |
| Decidir se uma porta é “real” | Às vezes o fake é útil antes da troca existir | INV-12 com orçamento e ADR, não proibição absoluta |
| Revisão de efeito consequente | É freio de segurança, não gargalo a eliminar | Sandbox, `dry-run` e confirmação humana |
| Redação matizada de erro | Nuance não cabe em schema rígido | Schema garante campos; texto humano fica no `cause` |
| Universalidade do produto | Gate de checklist mede processo, não resultado; tecnologia assistiva não é dispensável | Construída no contrato, no gerador e no produto; pergunta “quem é excluído?” em cada camada |
| Segurança como checklist, `security.*` ou firewall de IA | Mede processo ou adiciona dependência não confiável, não muda a superfície de efeito | Invariante de confiança nas três fronteiras; gate condicional `secrets.absent` quando houver golden/CLI; evidência adversarial na ADR de fronteira |

O invariante de processo é: **toda decisão C deve deixar rastro ligado ao diff**. O conteúdo da
decisão continua humano (ou revisado); o que é automatizado é a obrigatoriedade do rastro.

## 7. Critério de corte para qualquer regra nova

Ao propor uma nova prática, responda em cinco linhas:

1. Qual sinal observável muda quando ela é violada?
2. Quem paga a violação — o agente (tokens/voltas), quem mantém/integra/opera, ou pessoas que usam
   o produto com tecnologia assistiva?
3. O erro resultante diz o próximo passo?
4. Se o gate for removido por um run, o diff ou o custo muda?
5. Qual população deixa de ser excluída com este gate, nesta camada?
6. Quem ganha poder com esta decisão, e o texto lido é dado ou autoridade?

Se a resposta 1 ou 3 for "não", é opinião. Se a 4 for "não", é cerimônia. Se a 5 for "ninguém",
o gate é cosmético: prova forma, não universalidade. Se a 6 não mudar contrato nem permissão, é
texto de segurança, não arquitetura. Se a violação é paga só pelo time, é disciplina legítima e fica
fora do `ctx`; se envolve poder ou dado de pessoa, a resposta muda a construção.

## 8. Tese revisada

**Versão original:**

> A arquitetura ótima para agentes não é a mais “limpa” nem a mais “orientada a domínio”; é a que
> torna o próximo passo correto o mais barato de descobrir, executar e provar.

**Versão com os dois pilares:**

> A arquitetura ótima torna o próximo passo correto o mais barato de descobrir, executar e provar —
> **e converte disciplina em invariantes que falham antes do agente errar**. Co-igualmente, constrói
> o produto gerado para quem o usa: pergunta, em cada camada, quem é excluído. O que não pode ser
> observado é contexto; o que não pode ser checado é esperança; o que exclui pessoas não está pronto.
> Texto é dado, efeito é declarado e proveniência é verificável: confiança também é construção, não
> vigilância.

## 9. Como usar este documento

Em revisão de arquitetura ou de PR, classifique cada regra nova:

- **A:** implemente o mecanismo e meça o custo que ele reduz.
- **B:** escreva o invariante (sinal, gate, erro, medição) antes de escrever a prosa.
- **C:** escreva o gatilho do ADR; não escreva o gate de forma.
- **Universal:** não classifique como A/B/C; garanta que a pergunta de exclusão mudou contrato e
  gerador.
- **Sem sinal:** descarte a regra. Ela só aumenta o que o agente precisa ler.

Checklist final da revisão:

- [ ] Cada princípio foi classificado como A, B ou C.
- [ ] Todo B possui ID de invariante e gate barato.
- [ ] Todo C possui gatilho de ADR, não regra de layout.
- [ ] Todo gate tem erro acionável e medição antes/depois.
- [ ] Nenhum gate sobreviveu ao teste de teatro sem mudar o resultado do agente.
- [ ] Toda decisão de produto respondeu quem é excluído em cada camada, e a resposta mudou o
  contrato ou o gerador — não um relatório.
- [ ] Toda decisão de segurança respondeu quem pode agir, com que autoridade e se o texto vira ação?
- [ ] Nenhum pilar, projeção, campo ou checklist de segurança foi criado; a resposta mudou contrato
  e gerador.

Quando esse checklist fecha, a disciplina deixa de ser confiança na equipe e passa a ser
propriedade do sistema: o agente erra menos porque o caminho errado é detectado cedo, barato e com
instrução de correção — e o produto gerado deixa de exigir adaptação que deveria ter sido evitada
na construção.

## 10. Forma de deployment preferencial

O monólito modular é o caminho mais adequado: paga a fronteira uma vez, em código, sem rede, sem
versionamento entre serviços e sem consistência eventual — e ainda reduz descoberta, decisão e
verificação. Monólito clássico é diagnóstico, não meta. Microserviço é exceção condicionada a
evidência de escala, propriedade ou falha. Qualquer saída do monólito modular deve vir com ADR
ligado ao diff (`adr.linked`); a entrada nele é o padrão. Registro completo em
[07-modular-monolith-path.md](07-modular-monolith-path.md).

A camada de infraestrutura é julgada por operadores/SREs (custo, jurisdição, alertas, fusos,
sustentabilidade); a camada final, por pessoas em diversidade. Nenhuma das duas é coberta só pelo
fato de o monólito ser modular.
