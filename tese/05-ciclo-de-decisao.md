# 05 — Ciclo de decisão

## 1. Estados do ciclo

```text
base vermelha → teste novo (vermelho) → edição mínima → teste do módulo (verde)
→ repo verify module=X --strict → gate condicional → diff + comando + decisão ligada
```

| Estado | Entrada | Saída | Comando de prova |
|---|---|---|---|
| Base vermelha | `verify` falha antes de qualquer edição | Corrigir a base: constante errada, dependência ausente, fixture divergente | `repo verify module=X --strict` |
| Teste novo | Comportamento novo ou fronteira nova | Teste nomeado por comportamento, com `reproduce` | `repo test module=X --grep <comportamento>` |
| Edição mínima | Teste vermelho pelo motivo certo | Menor arquivo alterado no papel declarado | `repo gen --check` |
| Verificação | Teste do módulo verde | Gates em ordem fixa, relatório acumulado, tempo por gate | `repo verify module=X --strict` |
| Exceção | Gatilho de decisão | Página de ADR anexada ao diff | Diff contém `decisions/<id>.md` |
| Entrega | Verificação verde e decisões ligadas | Diff mais o comando que provou | `repo verify module=X --strict` duas vezes |

Se `verify` começa vermelho, corrija a base antes de mudar comportamento: edição sobre base vermelha produz diff que ninguém consegue atribuir. Teste que passa fora de `verify` é informação, não pronto. Handoff é o envelope de `ctx` guardado no fim do turno, byte-estável para os mesmos inputs; a retomada usa os mesmos bytes e não refaz a busca ([24 — Memória e handoff](24-memoria-e-handoff.md)).

Exame de efeito consequente é freio, não gargalo a eliminar: `dry-run` e confirmação existem para publicar, cobrar, enviar, alterar permissão, apagar e deploy. O que se remove é repetição de exame sobre artefato já verificado, não o freio.

## 2. As três perguntas em cada decisão

| Pergunta | Forma | Dono da resposta | Gatilho de reavaliação | Se falhar |
|---|---|---|---|---|
| Custo | Este mecanismo reduz descoberta, decisão ou verificação? | Autor do diff, com medição antes/depois | Medição mostra custo igual ou maior em dois lotes | É opinião ou cerimônia; sai do caminho canônico |
| Exclusão | Quem é excluído por esta decisão, nesta camada, para esta população? | Dono do módulo, com população nomeada | Nova população, novo meio, mudança de jurisdição ou quebra de meio considerado padrão | A resposta muda contrato e gerador, não vira relatório |
| Autoridade | Quem pode agir, sobre qual dado, com que autoridade — e se este texto virar instrução, o que consegue fazer? | Dono da fronteira e sistema de destino | Nova porta, novo destino, nova capacidade ou afrouxamento de default | A fronteira entra em `invariants[]` ou ADR ligada ao diff |

As três são feitas antes da primeira edição e respondidas no próprio diff. Nenhuma vira etapa final, checklist separado ou campo novo no manifesto. A resposta de exclusão aparece em `SemanticNode` e `operations`; a resposta de autoridade aparece em `invariants[]` com dono e gatilho. Quando a resposta muda, o diff mostra antes e depois — nó semântico atualizado, golden regenerado, comando que prova — e não apenas um parágrafo novo.

## 3. Decisão ligada ao diff

Uma página de ADR é obrigatória quando a mudança:

- abre costura além das três declaradas;
- cria porta de persistência ou telemetria, com `seam` nomeado;
- muda contrato público, adiciona export ou altera evento publicado (`schema: event/1`, `listeners` → `operation.id`, `order`);
- extrai serviço ou troca monólito modular por microserviço;
- introduz DSL, gerador, padrão ou gate novo;
- renuncia a meio de uso, idioma, ordem de foco ou contexto considerado padrão;
- afrouxa default seguro;
- cria camada global — resposta: não; fronteira é por módulo.

Modelo de página única:

```markdown
# <id> — <título>
Gatilho: <observação medível, comando e data>
População afetada: <quem lê, integra, opera ou usa; quem fica de fora>
Alternativa real: <opção testável, custo medido, motivo da rejeição>
Escolha: <o que entra no contrato e no gerador>
Consequência: <custo assumido e quem o paga>
Gatilho de reavaliação: <condição que devolve o texto ao código>
```

Alternativa real é testável, tem custo estimado e motivo de rejeição registrado. "Não fizemos por ser complicado" não é alternativa; "monólito modular com `boundary.data` e custo de verificação de X s, rejeitado porque a residência de dados exigida pelo contrato não é atendida" é. Sem alternativa real e sem pergunta de exclusão, é preferência, não decisão. A page viaja anexada ao diff que a introduziu; quando o gatilho dispara, o texto volta ao código como nova edição.

**Receitas** não são lista fixa. Receita nasce de gatilho observado e morre quando o gerador a cobre; contém seis campos obrigatórios: quando usar, arquivos em ordem, contratos que mudam, teste primeiro, comando que prova e o que não mudar. Exemplo mínimo:

| Campo | Valor |
|---|---|
| Quando usar | Nova operação consequente com efeito externo |
| Arquivos em ordem | `MODULE.md` → contrato → `<verbo>.test` → `<verbo>` → mundo |
| Contratos que mudam | `operations`, `invariants[]`, golden do verbo |
| Teste primeiro | `reemissao_nao_cobra_segunda_vez` |
| Comando | `repo test module=billing --grep reemissao` |
| O que não mudar | `event_id`, envelope, ordem dos gates |

Documento que não ajuda a decidir, verificar ou entender quem é afetado é ruído de contexto.

## 4. Fases com artefato e comando

| Fase | Artefato observável | Comando de verificação | Critério de saída |
|---|---|---|---|
| 1 | Schema + CLI + envelope, exits e erro estruturado | Golden por verbo; `--json 2>/dev/null` parseia | Envelope com `success`, `command`, `data?`, `error`, `warnings?`; lote com `{processed, failed, errors[]}` e `failed>0` falha em `--strict` |
| 2 | Papéis + layout plano + gerador + índice com `roles` e `dependencies` | `repo gen --check` | Árvore reproduzida byte-idêntica; `index.fresh` verde |
| 3 | Gates de fronteira, dados, teste e comando | `repo verify module=X --strict` | Falha com arquivo, linha, código e dica; nenhum `except` transforma trabalho parcial em sucesso |
| 4 | Um caso vertical real | `repo ctx module=X --brief` | Teste do agente sem memória passa em cinco arquivos |
| 5 | Despacho por dado e fail-loud, quando há variação | Caso de operação não declarada | `unmatched.error` com código observável `unmatched.operation`, opções válidas e passo terminal cobertos |
| 6 | AST, handoff e memória, quando há gatilho | `repo run replay --json` | Nenhum gate órfão entra; trilha lê política selada |

Nenhuma fase é criada para "tornar universal" ou "adicionar segurança": ambas são construídas nas fases 1 a 4. Fase 6 é condicional, nunca taxa fixa. Gates vêm antes de aumentar autonomia: onde o gate é fraco, humano revisa e tecnologia assistiva conserta o produto ([25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)).

## 5. Contrato de receita e critério de aceite

Receita é derivado, não verdade. Nasce de gatilho observado, morre quando o gerador cobre, tem os seis campos acima e nenhuma lista fixa de seis receitas é canonical. `gen.only_path` fiscaliza sua forma; `index.fresh` confere o marcador.

1. Agente em contexto limpo responde as oito perguntas em no máximo cinco arquivos.
2. `repo verify module=X --strict` fica verde duas vezes seguidas, sem flake e com o mesmo golden.
3. Cada gate, desligado por um run, muda diff, erro, custo ou uso; se não muda, sai.
4. Índice e golden são gerados, nunca editados à mão.
5. Todo nó com significado tem `SemanticNode`; nenhuma operação depende de meio único.
6. Cada camada tocada respondeu quem fica de fora, e a resposta alterou o contrato e o gerador.
7. Default seguro está no gerador; a fronteira de confiança de toda porta, evento, tabela e comando consequente está em `invariants[]` ou ADR; nenhuma ferramenta aberta aparece no registro de funções; `secrets.absent` passa quando há golden e CLI.
8. Métricas vêm de execução real e declaram instrumento, commit e população; autorrelato não entra.

## 6. Regra de gate novo

Um gate entra com template preenchido:

```markdown
id: <gate>
sinal observável: <o que muda quando a regra é violada>
erro acionável: <code, message, reproduce, hint, retryable?>
população beneficiada: <quem deixa de pagar o custo, por camada>
comando: <como provar, incluindo caso negativo>
medição: <antes, depois, instrumento e amostra>
dono e gatilho de reavaliação: <quem responde, quando volta ao código>
```

Sequência: sinal → gate barato → erro com próximo passo → medição antes e depois. Nenhum ID de catálogo histórico entra em `verify` sem constar na matriz de gates de [19 — Catálogo de gates](19-catalogo-de-gates.md).

| Verificação | Resultado | Ação |
|---|---|---|
| O sinal muda quando a regra é violada? | Não | É opinião |
| O erro diz o próximo passo com arquivo, linha e comando? | Não | É ruído de contexto |
| Com o gate desligado, diff, custo ou uso mudam? | Não | É cerimônia; remova |
| Alguém deixa de ser excluído nesta camada? | Não | É cosmético |
| Quem ganha poder, e o texto lido é dado ou autoridade? | Não muda contrato nem permissão | É texto de segurança, não mecanismo |

Gates de universalidade e de conteúdo seguem a mesma regra, com a exceção do Pilar 2: recursos de uso não são disciplina opcional. `semantic.contract`, `semantic.exhaustive`, `evidence.semantic` e `secrets.absent` entram condicionalmente conforme a superfície, golden e CLI existam, e provam forma e conteúdo — nunca uso real por todas as populações. Amostragem com pessoas e tecnologia assistiva continua necessária; quando muda a fronteira, volta ao diff como decisão.

Armadilhas de custo com sintoma verificável: pastas técnicas globais (quatro arquivos abertos para uma feature), dois nomes para o mesmo token (`token.unique` falha), porta para toda dependência (`ports.budget` estoura), teste só na suíte (`test.located` falha). Correção é sempre no contrato e no gerador.

---

[01 — Tese](01-tese.md) · [04 — Contrato e CLI](04-contrato-e-cli.md) · [06 — Universalidade](06-universalidade.md)
