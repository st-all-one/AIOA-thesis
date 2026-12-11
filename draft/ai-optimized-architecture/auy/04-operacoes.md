# 04 — Operações

Receitas curtas. Cada passo é um comando ou arquivo que existe; se algum não existir, a receita
está errada e deve ser corrigida antes de ser seguida.

## 0. Antes de começar

Abra `MODULE.md`, o papel de contrato, o caso de uso envolvido e o teste correspondente — na raiz
do módulo ou nas pastas que o volume justificar. Confira `owner`, `token` e as invariantes
estruturadas. Rode:

```sh
repo --json ctx module=billing --brief
repo --json verify module=billing
```

Escreva antes do primeiro comando: qual camada esta mudança toca (código-fonte, implementação,
infraestrutura, produto) e quem fica de fora se ela for feita como previsto.

Se o `verify` não está verde, corrija a base antes de mudar o comportamento.

## 1. Adicionar campo

1. Declare o campo no papel de contrato, com `id`/`name`/`nature`/`value`/`lang` no `SemanticNode`
   — e `alternative` se for mídia.
2. Escreva o teste do caso de uso com o campo vazio e preenchido, incluindo o golden da árvore
   semântica.
3. Ajuste o caso de uso; nunca o adaptador.
4. Se o campo participa de invariante, registre-a estruturada (`id`, `rule`, `test`) no manifesto.
5. Migration/adapter novo só se o módulo for dono do dado; pergunte quem fica de fora por idioma,
   formato ou jurisdição.
6. Rode `repo --json test module=billing` e `repo --json verify module=billing`; as superfícies
   `visual`, `voice` e `cli` regeneram sozinhas a partir de `semantic`.
7. Não toque em entrypoints nem escreva handler de acessibilidade paralelo: o contrato já propaga.

## 2. Adicionar caso de uso

1. Novo arquivo de caso de uso, nomeado pelo mesmo token canônico do manifesto: `cancel_invoice`.
2. Contrato novo no papel de contrato; costuras existentes, se bastarem.
3. Teste colocalizado com o mesmo nome.
4. Registre a operação na tabela `operations` com `run`, `error` e `terminal: true`; teclado,
   ponteiro, voz e CLI são projeções dessa mesma entrada, não handlers paralelos.
5. Rode `repo --json run op=cancel_invoice --input '...'` e depois `verify`.
6. Se uma costura nova for necessária, escreva ADR ligada ao diff antes — nunca quarta costura por
   padrão.

## 3. Adicionar evento

1. Nomeie o evento com passado: `InvoiceIssued`; `event_id` é `trace.signature`.
2. Publique do caso de uso com payload mínimo, sem PII e com `lang` quando houver texto.
3. Declare em `public.events` com `schema: event/1`, `listeners`, `operation` e `order`; o arquivo
   gerado é derivado, não fonte.
4. O listener vive no módulo interessado e importa só o contrato publicado.
5. Declare ordem; nunca dependa da ordem de descoberta de arquivos.
6. Teste o recebimento no módulo consumidor e pergunte qual população perderia o evento se ele
   existisse só como saída visual.

## 4. Mudar invariante

1. Escreva o teste novo primeiro, com o comportamento proibido.
2. Mude a regra no caso de uso/regra pura e no `SemanticNode` correspondente.
3. Atualize a invariante estruturada no manifesto: `id`, `rule`, `test`.
4. Rode `verify`: `test.located` e `manifest.valid` devem continuar verdes.
5. Se a mudança altera contrato público ou remove um meio de uso, registre ADR com a população
   afetada e alternativas descartadas.

## 5. Teste vermelho → verde

```sh
repo --json test module=billing     # vermelho: nome do teste + reproduce
# editar o menor arquivo possível
repo --json test module=billing     # verde
repo --json verify module=billing   # único sinal de pronto
```

Teste que passa fora de `verify` é informação, não pronto.

## 6. Verificar pronto

- [ ] Agente sem memória responde as sete perguntas do módulo em poucos arquivos.
- [ ] `repo --json verify module=billing` verde **duas vezes seguidas**.
- [ ] Cada gate, desligado por um run, muda diff ou custo. Se não muda, remova o gate.
- [ ] `index.json` foi gerado por `repo index`, nunca editado à mão; `owner` e par `(id, token)`
      presentes.
- [ ] Nenhum PII em erro, evento, projeção, log ou URL.
- [ ] Todo nó com significado tem `SemanticNode`; nenhuma saída "normal" depende de um único meio.
- [ ] Para cada camada tocada, a pergunta "quem fica de fora?" tem resposta escrita no diff ou na
      ADR.

## 7. Medir e podar

Três métricas, coletadas em execução real:

| Métrica | Como medir | Pergunta de exclusão | Ação se piorar |
|---|---|---|---|
| Tokens por decisão correta | Tamanho do pacote `ctx` × voltas até o verde | Quem não encontra o token por outro dialeto? | Reduza `read_first`; corte derivado que virou verdade |
| Latência de `verify` | `ms` total no relatório | Quem opera em rede lenta ou hardware antigo? | Simplique gate caro ou torne-o condicional |
| Drift | `index.fresh` e gates desligados | Qual jurisdição ou população some do índice? | Regere índice; remova gate cerimonial |

Nada de métrica autorrelatada. "Adaptações necessárias por funcionalidade" entra como evidência
observada em teste com pessoas diversas, não como quarta métrica nem como opinião do agente.

## 8. Handoff ao final do turno

```sh
repo --json ctx module=billing --brief
```

Guarde o envelope. Na retomada, use os mesmos bytes: não re-busque, não re-leia o corpus. Se o
orçamento cortar informação, `dropped` e `reason` dizem o que ficou de fora — nunca corte
silencioso. Registre `lang`, meio preferido e preferências de contexto (movimento, contraste,
tamanho de texto) como dados da composição, não como estilo aplicado depois.

## 9. Operar a CLI

- Use `--json`; se um campo falhar, o erro diz `code`, `message` e `reproduce`, com `lang` quando
  for texto para humano.
- Para comando global, passe `--all`. Sem escopo, exit `2`.
- Para lista, use repetição ou vírgula; nunca espaço separando valores.
- Para valor inválido, leia a sugestão e corrija em uma edição.
- Comece com `--brief`; peça `--full-content` só no hit que decide.
- Verifique que alertas, logs e runbooks são legíveis sem cor, com fuso e idioma explícitos.

## 10. Publicar uma exceção

Microserviço, DSL, costura nova, padrão novo ou renúncia a meio/idioma/contexto padrão: uma página
com contexto, população afetada, alternativas descartadas, escolha, consequência e gatilho, anexada
ao diff. Sem isso, a exceção não existe — o código volta ao monólito modular e ao caminho universal.

## 11. Por que as receitas são curtas

Uma receita longa vira mais um documento a ser lido — e, pior, a ser desatualizado. Cada receita
aqui tem a mesma forma: quando usar, arquivos em ordem, contrato que muda, teste primeiro, comando
que prova, o que não mudar. Se um passo não é comando ou arquivo existente, ele não entra.

Justificativa: o agente não precisa de explicação geral toda vez; precisa do **próximo passo**. A
explicação geral fica em `01-filosofia.md`, lida uma vez; a receita é executada muitas vezes.
Nenhuma receita tem "passo de acessibilidade": a semântica e os equivalentes de uso vêm com o
contrato, não com uma tarefa extra.

## 12. Exemplo comparativo: adicionar campo

| Sem receita | Com receita |
|---|---|
| "Vou procurar onde o total é calculado..." | Abrir `MODULE.md` → papel de contrato → caso de uso |
| Edita o adaptador porque foi o primeiro `grep` | Edita contrato e teste; adaptador só se mudar dado |
| Roda a suíte inteira | Roda `repo --json test module=billing` |
| Não sabe se pronto | `repo --json verify module=billing` é o sinal |
| Esquece de atualizar o manifesto | `manifest.valid` falha com a invariante ausente |

A diferença não é inteligência: é ordem. A ordem certa evita que o agente resolva o problema no
lugar errado — e o gate pega o esquecimento.

## 13. Exemplo comparativo: caso de uso novo

```text
Sem tabela de operações:
  adicionar if em três lugares (CLI, handler, teste) → 3 decisões, 3 divergências possíveis

Com tabela de operações:
  adicionar entrada em operations + arquivo de caso de uso + teste
  → 1 decisão, 1 lugar para descobrir, 1 gate (dispatch.fail_loud)
```

Por que importa: o custo de uma mudança não é o número de linhas, é o número de lugares que o
agente precisa **lembrar** de mudar. A tabela reduz memória à implementação — e dá à mesma operação
mais de um meio de uso sem handler paralelo.

## 14. Erros comuns e correção

| Erro | Sinal | Correção |
|---|---|---|
| Mudou o adaptador para satisfazer o teste | Regra de negócio aparece no papel de mundo adaptado | Volte o teste ao caso de uso; adaptador só traduz I/O |
| Comando do manifesto não existe | `commands.live` falha | Implemente o verbo ou retire a entrada |
| Índice editado à mão | `index.fresh` falha | `repo --json index --all` |
| Teste verde mas `verify` vermelho | Gate de fronteira/determinismo | Corrigir a estrutura, não o teste |
| Handoff estourou orçamento | `dropped` no envelope | Reduza `read_first`; nunca corte em silêncio |
| Handler de teclado/voz paralelo ao de ponteiro | Duas regras para a mesma operação | Registre uma entrada em `operations`; as saídas derivam de `semantic` |

## 15. Norte filosófico aplicado à rotina

> Antes de editar, pergunte: isto reduz descoberta, decisão ou verificação — e quem fica de fora nesta
> camada? Depois de editar, pergunte: o `verify` prova e a semântica regenerou todas as saídas? Ao
> final do turno, pergunte: o próximo agente ou a próxima pessoa precisa reler algo que eu já
> entreguei? Se sim, melhore o handoff, não crie um modo especial.
