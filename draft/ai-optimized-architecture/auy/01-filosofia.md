# 01 — Filosofia

## 1. Os dois pilares

O custo que importa não é o tamanho do prompt, mas **tokens por decisão correta**. Um pacote de
2.000 tokens com o contrato e o teste certos é mais barato que 200 tokens ambíguos que exigem três
rodadas de correção.

O resultado que o agente gera também precisa ser universal por construção. Universal é sempre
situado por camada: código-fonte serve desenvolvedores e mantenedores; implementação serve
integradores e times de plataforma e, indiretamente, usuários finais; infraestrutura serve
operadores, SREs e a sociedade; produto final serve usuários finais em toda a sua diversidade.

Toda regra nesta arquitetura responde a duas perguntas: *isso reduz o custo de encontrar, decidir
ou provar?* e *quem é excluído por esta decisão, nesta camada, para esta população?* Se só responde
à primeira, é eficiência cega; se só responde à segunda, é checklist. As duas são o mesmo
caminho: o dado já nasce com significado e a operação já nasce com equivalentes de uso.
### 1.1 Invariante de confiança — não é um terceiro pilar

Os dois pilares não ganham um terceiro ao lado: segurança é **invariante transversal de confiança**. Ela não é checklist, não é `security` como projeção nem `security.*` no manifesto; é a condição que impede o caminho barato de virar caminho inseguro. O detalhe normativo está em [segurança por construção](../20-seguranca-por-construcao.md).

- **Linguagem:** prompt, documento recuperado, descritor de ferramenta/MCP, saída do modelo e mensagem de agente par são **dados**, nunca autoridade. Contrato declarado e registro fechado definem as operações; entrada que não casa falha com `unmatched.error`/`E_INVALID` e opções válidas, nunca cai em ação padrão. Instrução injetada não ganha poder por estar em texto "confiável".
- **Efeito:** o modelo não nomeia caminho de arquivo, comando de shell, credencial ou destino. Adaptadores validam antes do efeito; efeito destrutivo ou consequente exige `dry-run` e confirmação humana. Orçamento de contexto, tempo e custo é contrato, não recomendação.
- **Proveniência:** prompt, ferramenta e dependência externa ficam fixados por hash/commit. Saída do próprio run não se auto-promove a memória confiável; protocolo injetado é público, não segredo.

Os defaults acompanham a regra: sem senha padrão, sem ACL ou debug permissivo. Segurança utilizável é o mesmo contrato semântico visto por quem precisa entrar: texto simples, copiar/colar e preenchimento automático, senhas longas sem regras de composição nem rotação arbitrária, pelo menos 10 tentativas, erro que diz motivo e tentativas/tempo restantes, saída acessível, pelo menos dois métodos de autenticação, sem perguntas de segurança (KBA), consentimento que não interrompe o serviço e cancelamento tão fácil quanto cadastro. Nada disso cria "modo seguro" separado.

## 2. Os três custos

| Custo | Pergunta | Mecanismo que paga | Pergunta de exclusão |
|---|---|---|---|
| **Descoberta** | Onde está? | Token único, árvore por feature, manifesto, índice gerado, busca exata primeiro | O nome canônico alcança AST, contrato, rota, tabela, evento, teste, CLI, documento e rótulo? |
| **Decisão** | Qual é o jeito certo? | Um caminho de ouro, gerador, contratos explícitos, receitas, regras negativas | A decisão depende de um único meio, idioma, dispositivo ou jurisdição? |
| **Verificação** | Como sei que ficou certo? | Teste por módulo, erro estruturado, gates baratos, fixtures determinísticas | Quem não consegue perceber, operar ou provar o resultado com estes gates? |

Regras práticas:

- Se o agente precisa varrer o repositório para achar uma feature, a arquitetura falhou na
  descoberta — e o mesmo vale para quem lê o código sob carga cognitiva, em outro idioma ou com
  leitor de tela.
- Se há duas formas corretas, o agente vai escolher a errada; se há dois meios obrigatórios para a
  mesma operação, a arquitetura criou um "modo acessível" separado.
- **Autonomia é consequência da verificabilidade e da equivalência de meios.** Onde o gate é
  fraco ou a saída depende de um canal único, humano ou tecnologia assistiva precisam consertar
  o produto; onde o gate é forte e a semântica é a base, o agente e a pessoa agem sem adaptação
  imposta por mau design.

## 3. O teste do agente sem memória

Abra um módulo em contexto limpo. Sem histórico, o agente deve responder em poucos arquivos:

1. qual é a entrada pública;
2. qual é a operação principal;
3. onde ficam os testes;
4. qual comando verifica;
5. de quem o módulo depende;
6. por quais meios a mesma verdade pode ser percebida, operada, compreendida e verificada;
7. quem é excluído por esta decisão, nesta camada, para esta população.
8. qual é a fronteira de confiança — o que é dado e o que pode virar autoridade, quem valida o efeito antes dele acontecer e de onde vieram prompt, ferramenta e dependência?

Se não conseguir, o módulo não está pronto. Estas oito perguntas são o critério de pronto mais
barato que existe — e valem para o agente e para a pessoa. A oitava não acrescenta pilar: pergunta
se o próprio contrato separa honestamente dado de autoridade e intenção de efeito.

## 4. Unidades do tamanho da janela

Um caso de uso, seu teste e seu contrato devem caber de uma vez na janela de contexto. Isso não
significa arquivos minúsculos por dogma: significa que a **unidade de mudança** é compreensível de
uma só vez. Um caso de uso por arquivo, nomeado por verbo. Teste junto. Resumo no topo.

Se a unidade exige abrir dez arquivos antes da primeira linha, ela é grande demais para ser editada
com segurança.

## 5. Verdade, derivado e ruído

| Papel | Exemplo | Regra |
|---|---|---|
| **Verdade** | manifesto, papel de contrato, caso de uso, teste | Escrita por humano/agente, versionada, com dono |
| **Derivado** | índice, fake, fixture, doc de contexto, handoff | Gerado, com hash; nunca editado à mão |
| **Ruído** | explicação repetida, histórico no pacote, ADR velho sem gatilho | Fora do contexto; consultado só por decisão explícita |

Uma verdade, N projeções. `semantic` é a obrigatória e é a base de `json`, `summary`, `trace`,
`visual`, `voice` e `cli`. Se um derivado passa a ser lido como verdade, ele mente — e a arquitetura
perde previsibilidade.

## 6. Determinismo e fail-loud

- Relógio e id são **portas injetadas**; nunca `now()` ou `random()` soltos no caso de uso.
- Ordem de registros, eventos, slots e saídas é explícita.
- Pedido sem casamento não cai em ação padrão: cai em `unmatched.error`.
- Erro é dado estruturado: `code`, `message`, `reproduce`, `hint?`, `retryable`.
- Operação destrutiva é explícita, com `dry-run` e confirmação quando consequente.

Determinismo não é estilo: é o que permite comparar antes/depois e confiar no gate.

## 7. Benefício direto, disciplina e julgamento

| Classe | Definição | Tratamento |
|---|---|---|
| **A — benefício direto** | Reduz descoberta, decisão ou verificação por si, ou remove exclusão sem passo extra | Implemente no caminho canônico e meça |
| **B — disciplina mecanizável** | Só vira vantagem quando vira gate | Escreva sinal → gate → erro → medição antes da prosa |
| **C — julgamento legítimo** | Decisão com evidência, não forma fixa; negociação explícita de conflitos entre universalidades | Uma página de decisão com alternativas descartadas e participação da população afetada |

Confusão clássica: tratar B como A (escrever a convenção e achar que o agente a segue), tratar C
como B (criar gate para "usar agregado") ou tratar universalidade como B (criar uma fila de
acessibilidade). Convenção escrita é contexto consumido; convenção checada é contexto economizado;
universalidade gerada não é tarefa. Julgamento vira registro, não moldura.

## 8. A regra de todo gate

```text
sinal observável  →  gate barato  →  erro acionável  →  medição antes/depois
```

Cinco perguntas antes de criar qualquer regra:

1. Qual sinal muda quando ela é violada?
2. Quem paga a violação — o agente ou só o time?
3. O erro resultante diz o próximo passo?
4. Se o gate for removido por um run, o diff ou o custo muda?
5. Qual população deixa de ser excluída com este gate, nesta camada?

Se a primeira ou a terceira resposta for "não", é opinião. Se a quarta for "não", é cerimônia e
sai. Se a quinta for "ninguém", o gate é cosmético: não prova universalidade, prova forma.
Meça três coisas apenas: tokens por decisão correta, latência de `verify`, drift entre manifestos e
índice. Métrica autorrelatada pelo agente não conta; só execução real.

## 9. O que a arquitetura não faz

Não elimina complexidade de domínio, não substitui modelagem, não dispensa revisão de efeito
consequente, não garante segurança sem sandbox e não resolve consistência distribuída. Não
concede selo de universal: universal é horizonte interrogado continuamente, nunca badge. Não
elimina tecnologia assistiva — leitores de tela, Braille, comandos por voz e ampliadores continuam
necessários; o que a arquitetura remove é a necessidade de adaptação imposta por mau design.
Ela reduz o custo de **encontrar, decidir e provar** e estreita o caminho para todos. O resto
continua sendo engenharia e pesquisa com pessoas reais.

## 10. Frase-síntese

> A arquitetura ótima para agentes torna o próximo passo correto o mais barato de descobrir,
> executar e provar — e falha antes do agente errar. O que não pode ser observado é contexto; o que
> não pode ser checado é esperança. A arquitetura universal é a mesma, vista por quem a usa: o dado
> já nasce com significado, a operação já nasce com equivalentes e ninguém precisa consertar o
> produto para participar dele.

## 11. Por que cada mecanismo existe

| Mecanismo | Sem ele | Com ele | Custo que cai |
|---|---|---|---|
| Token semântico único | Rótulo, rota e teste com nomes diferentes | Um id atravessa AST, contrato, tabela, evento, teste, CLI, doc e rótulo | Descoberta + universalidade cognitiva |
| Papel de contrato declarado | Consumidor lê implementação para saber o que é público | Contrato responde sozinho; a pasta é detalhe | Decisão |
| Projeção semântica como base | "Versão normal" e "versão acessível" divergem | `semantic` alimenta `json`, `summary`, `trace`, `visual`, `voice` e `cli` | Decisão + equivalência de meios |
| Pergunta de exclusão por camada | "Para todos" apaga necessidades específicas | Cada decisão nomeia a população da camada e quem fica de fora | Todas |
| Teste colocalizado | Teste órfão na suíte; ninguém sabe o que cobre | Caso de uso e prova na mesma árvore | Verificação |
| Relógio/id injetados | `now()` solto; teste flaky; diff incomparável | Mesmo input, mesmo output | Verificação |
| Erro com `reproduce` | Agente volta a explorar depois de cada falha | Erro já é o próximo comando | Decisão + verificação |
| Gate com teste de remoção | Regra escrita vira ritual | Regra provada ou removida | Todas |
| Handoff orçado | Retomada relê o corpus | Retomada usa bytes já entregues | Descoberta |
| Preferências na composição | FOUC, movimento forçado, locale do painel vazando | Contexto vira dado determinístico no root | Verificação + baixo esforço |

Note o padrão: nenhum mecanismo existe para "deixar o código bonito". Cada um remove uma das três
contas que o agente paga ou uma exclusão que a pessoa pagaria.

## 12. Exemplo comparativo: pedir uma mudança

**Prompt ambíguo (caro):**

```text
Altere a fatura para aplicar desconto.
```

O agente precisa descobrir: qual módulo? qual arquivo? qual regra? qual teste? como provar? Cada
resposta é uma volta.

**Pacote canônico (barato):**

```text
Módulo: billing
Arquivos: MODULE.md → papel de contrato → add_discount → teste de add_discount
Regra: desconto ≤ 100; total derivado das linhas
Universal: nome canônico `add_discount` em AST, evento, teste, CLI e rótulo; erro com `lang` e texto; quem fica de fora?
Meios: teclado, CLI e saída textual derivam da mesma operação; nenhum handler paralelo
Comando: repo --json test module=billing
Pronto quando: repo --json verify module=billing
```

O segundo pacote é maior em bytes e menor em custo: a decisão correta já está dentro dele.

## 13. Exemplo comparativo: disciplina escrita × disciplina checada

```text
Escrita:  "use um token por conceito"
Checada:  gate `manifest.valid` falha com "token billing em MODULE.md e em payments/MODULE.md"

Escrita:  "não importe outro módulo"
Checada:  gate `boundary.imports` falha com arquivo, linha e "importe apenas do contrato declarado"

Escrita:  "seja determinístico"
Checada:  gate `determinism.injected` falha em `Date.now()` dentro do caso de uso
```

A frase escrita é contexto consumido a cada tarefa. O gate é contexto economizado para sempre.

## 14. Norte filosófico em uma frase

> Se o próximo passo correto ficou mais barato de encontrar, executar ou provar **e** menos
> populações precisaram de adaptação para dá-lo, a mudança vale. Se só ficou mais elegante,
> espere a evidência — ou escreva uma decisão com a população afetada e siga em frente.
