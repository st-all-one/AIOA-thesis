# 05 — Ferramentas, métricas e adoção

Arquitetura para agentes precisa de instrumentação: comandos, índice, gates e feedback. Sem isso, o
agente volta à tentativa e erro. Essa instrumentação serve ao Pilar 1; o Pilar 2 é construído no
produto que esses comandos geram, não acrescentado por um gate de checklist.

## 1. Inventário mínimo de ferramentas

| Ferramenta | Função | Saída esperada |
|---|---|---|
| `repo index` | Gera índice de módulos, contratos, tabelas, rotas, eventos e comandos | Arquivo machine-readable, nunca editado à mão |
| `ctx` | Compila o pacote mínimo de contexto para uma tarefa | Lista ordenada de arquivos + comando de verificação |
| `repo test module=X` | Roda testes do módulo com fixtures determinísticas | Verde/vermelho rápido, erro estruturado |
| `repo verify module=X` | Tipos, lint, regras de arquitetura e testes do módulo; `--strict` falha com `failed > 0` | Único sinal de “pronto” |
| `repo gen` | Gera módulo, caso de uso, contrato, teste e receita | Estrutura canônica, sem variação criativa |
| AST/LSP search | Busca por símbolo, chamador, tipo, implementação | Resultado exato, não texto aproximado |
| AST codemod | Edita estruturalmente (rename, mover, injetar) | Mudança uniforme, revertível |
| Architecture guard | Prova fronteiras e propriedade de dados | Violação com arquivo e linha |
| Sandbox | Container/ambiente isolado com fixtures | Nenhum segredo real, nenhum efeito externo |

Nomes são ilustrativos. O contrato é que existam **caminho estável, saída determinística e erro
acionável**. Erro estruturado é simultaneamente legível por máquina e por humano: `code` estável,
`message` em linguagem direta com siglas expandidas, `hint` com o próximo passo.

## 2. Contrato dos comandos

| Comando | Entrada | Saída | Tempo-alvo |
|---|---|---|---|
| `ctx module=X task=Y --max-tokens N` | Módulo + tipo de tarefa | Arquivos em ordem fixa + comando sugerido | < 1 s |
| `repo test module=X` | Módulo | Resultado por teste, com nomes comportamentais | segundos |
| `repo verify module=X --strict` | Módulo | Tudo que precisa estar verde; lote com `failed > 0` é vermelho | < 1 min |
| `repo index` | Repositório | Índice regenerado | segundos |
| `repo gen use-case module=X name=Y` | Nome canônico | Arquivos gerados + teste gerado | < 1 s |

Se um comando demora, ele deixa de ser usado no loop e passa a ser só gate final. Isso aumenta o
custo de correção.

## 3. Especificação do compilador de contexto

`ctx` responde: “para esta tarefa, quais são os arquivos mínimos que importam?”.

```bash
ctx module=billing task=add-discount --max-tokens 4000
```

Saída determinística (layout plano por padrão; pastas só por volume):

```text
1. MODULE.md (front matter)
2. billing.contract
3. issue-invoice
4. issue-invoice.test
5. money
6. recipes/add-field.md   (só se a tarefa se repetir)
7. command: repo test module=billing --grep discount
```

Regras:

1. Ordem fixa: contrato → caso de uso → teste → regra pura → adaptador → receita → comando.
2. Respeitar `--max-tokens`.
3. Incluir sempre o comando de verificação.
4. Nunca incluir snapshots `golden/` no pacote: golden é derivado, normalizado e versionado; saídas
   grandes viram `sha256` + seed/fixture mínima.
5. Se o pacote não couber no orçamento, o erro diz o que foi cortado — e quais populações ou meios
   ficaram de fora, quando a tarefa tocar a superfície do produto.

Hierarquia de busca usada por `ctx`: manifesto/token → símbolo via AST/LSP → grep exato → busca
semântica → pergunta ao humano. A pergunta de exclusão não é etapa da busca: ela muda o que é
gerado no contrato e no gerador.

## 4. Erros que o agente consegue usar

Schema canônico: `{code,message,reproduce,hint?,retryable?}`.

```json
{
  "code": "BILLING_EMPTY_ITEMS",
  "message": "Nota fiscal exige ao menos um item.",
  "reproduce": "repo test module=billing --grep empty_items",
  "hint": "repo test module=billing --grep empty_items",
  "retryable": false
}
```

`message` usa o mesmo token do contrato por extenso e descreve o efeito para quem usa o produto;
`hint` aponta o próximo passo para o agente e para a pessoa que mantém. Para lote procedural, o
envelope é `{processed, failed, errors[]}`: `repo verify module=X --strict` falha quando
`failed > 0`, e nenhum `except` transforma trabalho parcial em sucesso.

## 5. Métricas

Três números, vindos de execução real:

| Métrica | Definição | Alvo ilustrativo |
|---|---|---|
| `tokens_to_first_correct_edit` | Contexto consumido até primeira edição correta | Minimizar |
| `discovery_time` | Tempo até localizar a unidade certa | Segundos |
| `verification_latency` | Tempo do loop editar→testar | Segundos |

A métrica principal é **tokens por decisão correta**. Se ela sobe, algo está custando contexto
demais. Demais números são derivados, não metas; `metrics.observed` é diferido até a primeira
execução real.

Universalidade não vira métrica de conformidade. Para cada número, pergunte quais populações o
pacote `ctx`, o comando `verify` e o índice deixam de servir. “Adaptações necessárias por
funcionalidade” é evidência observada em teste com pessoas diversas, não autorrelato do agente.

## 6. Maturidade

| Nível | Característica | O que o agente consegue |
|---|---|---|
| L0 | Código por camada técnica | Editar, mas com muita descoberta |
| L1 | Módulo local + token canônico | Achar a feature com uma busca |
| L2 | `MODULE.md` + comandos por módulo | Saber entrada, contrato e verificação |
| L3 | `ctx` + índice gerado | Receber pacote mínimo de contexto |
| L4 | Geradores + AST codemods + gates fortes | Múltiplos agentes em paralelo, com produto gerado universal por construção, sem auditoria final |

Não pule de L0 para L4. Cada nível reduz um custo específico.

## 7. Armadilhas

| Sintoma | Custo | Correção |
|---|---|---|
| Muitas pastas técnicas globais | Descoberta | Papéis no manifesto; layout plano por padrão |
| Dois nomes para o mesmo conceito | Decisão | Token canônico + rename via codemod |
| Porta para toda dependência | Decisão | Costuras reais + ADR ligada ao diff |
| Teste só na suíte completa | Verificação | Teste por módulo |
| README longo e desatualizado | Contexto | `MODULE.md` curto + receitas que se repetem |
| Documentação duplicada | Contexto | Uma verdade, índice gerado |
| SQL cru em schema alheio | Raio de explosão | Guard de propriedade de dados |
| Erro com stack trace longo | Correção | Erro estruturado com `reproduce` |
| Magic container resolution | Decisão | Composition root explícito |
| Busca semântica como primeira etapa | Contexto | Exato primeiro, semântico depois |
| Universal como checklist final | Exclusão de pessoas | Pergunta “quem é excluído?” no contrato e no gerador; tecnologia assistiva continua necessária |
| Ferramenta aberta ou prompt tratado como autoridade | Efeito não mediado | Registro de funções fechado; adaptador valida; destino autoriza |
| Segurança como checklist, dark pattern ou senha teatral | Exclusão e falsa proteção | `SemanticNode` com estado; senha longa sem composição/rotação; consentimento não condicional |

## 8. Plano de adoção

1. **Escolha um módulo piloto.** Prefira limites claros e testes existentes.
2. **Escreva o `MODULE.md` com front matter.** Inclua contrato, dados, comandos, invariantes.
3. **Declare o papel de contrato no manifesto.** Crie `api/` só se houver mais de um arquivo de
   contrato.
4. **Identifique quem é excluído em cada camada tocada.** Ajuste contrato e gerador antes de
   escrever código; não faça isso depois.
5. **Adicione `repo test module=X`.** Meça o tempo; se for lento, fragmente.
6. **Gere o índice.** Registre módulos, contratos, tabelas, eventos e comandos.
7. **Implemente `ctx` no piloto.** Compare tokens gastos antes/depois.
8. **Adicione guardas de arquitetura e dados.** Fronteira de import e de schema.
9. **Transforme em gerador.** O gerador deve produzir o piloto, não uma variação.
10. **Replique por afinidade.** Módulos novos nascem no padrão; antigos migram aos poucos.

Não reescreva o repositório inteiro de uma vez. A migração é um codemod sobre uma fronteira por vez.
ADR entra só com gatilho C: nova porta, export público ou extração de serviço.

## 9. Loop diário do agente

```text
1. ctx module=X task=Y
2. ler contrato + caso de uso + teste
3. escrever teste de comportamento novo
4. editar caso de uso/regra pura
5. repo test module=X
6. repo verify module=X
7. entregar diff + comando que provou
```

Toda pergunta respondida vira contrato gerado ou teste. Texto extra só entra se mudar o que o
produto faz.

## 10. Segurança, confiança e reversibilidade

Segurança é invariante de confiança, não etapa final. As três fronteiras são:

1. **Linguagem:** prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem
   de outro agente são dados; conjunto fechado e `unmatched.error` são a única autoridade.
2. **Efeito:** nenhuma ferramenta aberta; o modelo nunca nomeia caminho, shell, credencial ou
   destino; o adaptador valida antes do efeito; publicar, cobrar, enviar mensagem, alterar permissão,
   apagar e deploy exigem `dry-run` e confirmação quando consequentes.
3. **Proveniência:** dependências, prompts e descritores externos fixados por hash/commit; saída de
   run não é reingerida como verdade; `manifestsHash` prova freshness, não assinatura.

Agente roda em sandbox com banco descartável e fixtures determinísticas; segredos reais nunca entram
no ambiente de edição. Tetos de contexto, tempo, custo e número de ações são contrato: `--brief` é
default, `--full-content` é opt-in, varredura global exige `--all`, `dropped` e `reason` são
obrigatórios quando o orçamento corta.

Segurança utilizável é parte do produto: estado de autenticação viaja no `status` do
`SemanticNode`; erro carrega `lang`, motivo e próxima ação; entrada aceita `paste`/`autofill`, senha
longa com espaço e Unicode, sem regra de composição ou rotação arbitrária, com pelo menos dez
tentativas, prazo de throttling, dois meios de autenticação e logoff acessível. Consentimento não é
pedágio; cancelar é tão fácil quanto assinar. Efeito consequente é consequente para pessoas:
`dry-run` e confirmação não substituem decisão de produto que não exclui.

## 11. Módulo pronto

Módulo pronto = `repo verify module=X` verde com os gates de `18` §6 **e** produto gerado que
responde, em cada camada, quem é excluído. Não há checklist para marcar.

A pergunta de autoridade entra ao lado da de exclusão: quem pode agir, sobre qual dado, e o que
muda se este texto for malicioso? A resposta muda contrato e gerador, não um relatório de segurança.

## 12. Ferramenta que muda resultado × cerimônia

Fonte única: `06` §3–§4 e `18` §6. Remova o gate por um run: se o diff e o custo não mudam, apague
o gate. Não meça cobertura de disciplina — meça o custo do resultado gerado. `metrics.observed` é
diferido. `16` é background cortado do conjunto operacional; `17` é apêndice condicional, com
commit externo fixado, e não entra em `ctx` por padrão.

Critério de corte: `06` §4–§7. Invariantes de ferramenta: `18` §6 e condicionais. Não republicar
aqui.
