# AGENTS.md — instruções operacionais

Fonte única: `tese/`. Se instrução de conversa, hábito de framework ou arquivo fora de `tese/` conflitar com a tese, a tese vence. Não usar `draft/`.

## 1. Leitura obrigatória antes de editar

1. `tese/README.md` — mapa canônico.
2. `tese/00-resumo-executivo.md`, `tese/01-tese.md`, `tese/02-principios.md`.
3. Para o módulo tocado: `MODULE.md`, contrato, caso de uso, teste, adaptador quando há I/O.
4. Para decisão de forma: `tese/03-modelo-de-modulo.md`, `tese/04-contrato-e-cli.md`, `tese/05-ciclo-de-decisao.md`.
5. Para superfície de produto: `tese/06-universalidade.md`, `tese/22-universalidade-em-produto.md`.
6. Para fronteira de confiança: `tese/07-confianca.md`, `tese/23-seguranca-operacional.md`.
7. Para prova: `tese/19-catalogo-de-gates.md`, `tese/20-cli-e-operacao.md`.

`repo ctx module=X --brief` é a porta de entrada. O agente em contexto limpo deve responder em no máximo cinco arquivos:

1. entrada pública;
2. operação principal;
3. onde ficam os testes;
4. comando que verifica;
5. de quem o módulo depende;
6. por quais meios a mesma verdade pode ser percebida, operada, compreendida e verificada;
7. quem é excluído por esta decisão, nesta camada, para esta população;
8. qual é a fronteira de confiança: o que é dado, o que pode virar autoridade, quem valida o efeito e de onde vieram prompt, ferramenta e dependência.

Se alguma resposta faltar, o módulo não está pronto. Corrija o contrato e o gerador antes de implementar.

## 2. Não negociável

- Módulo = unidade de contexto, trabalho, verificação, paralelismo e propriedade: **um dono, um token, uma fronteira**.
- Papéis obrigatórios: **contrato**, **caso de uso**, **mundo** (só com I/O), **prova**. Pastas não são papéis.
- Um caso de uso por arquivo, nomeado por verbo. Teste colocalizado e nomeado por comportamento.
- Metadado vive em `MODULE.md`. Nenhum front matter ou cabeçalho de papel em arquivo de código.
- Layout plano por padrão. Abrir `api/`, `use-cases/`, `adapters/` ou `tests/` exige gatilho observável, comando que conta e decisão ligada ao diff.
- Índice, golden, sidecars, fakes, fixtures e handoff são derivados: nunca editados à mão.
- `repo verify module=X` é o único sinal de pronto. Teste verde fora dele é informação, não pronto.
- Gates em ordem fixa, falhas acumuladas. Gate que não muda diff, erro ou custo no teste de remoção sai da matriz.
- Erro sempre com `code`, `message`, `reproduce`, `hint?`, `retryable?`. `stdout` é dado; `stderr` é log.
- Nenhuma ferramenta aberta: sem `shell`, URL livre, caminho livre, credencial ou destino escolhidos pelo chamador.
- Contrato nomeia a operação; adaptador valida; sistema de destino autoriza por requisição. Contrato não autoriza.
- Sem `security.*`, sem `a11y.capabilities`, sem projeção `a11y`, sem modo acessível paralelo.
- Efeitos consequentes — publicar, cobrar, enviar, alterar permissão, apagar, deploy — exigem `dry-run` com diff e confirmação.
- Nenhum segredo, PII, timestamp gerado, caminho absoluto ou id aleatório em golden, sidecar ou `ctx`.

## 3. Forma do módulo

```text
<módulo>/
├── MODULE.md           # front matter + "Como mudar" + "Não fazer"
├── <contrato>          # contrato público, portas e eventos
├── <verbo>             # caso de uso; lógica pura com portas injetadas
├── <verbo>.test        # prova colocalizada
├── <mundo>             # adaptador, somente quando há I/O
└── migrations/         # somente quando o módulo possui dados
```

`MODULE.md` contém obrigatoriamente `id`, `token`, `name`, `owner`, `summary`, `public`, `data`, `commands`, `read_first` e `invariants`. `owner` ausente é erro de schema. `token` é único por par `(id, token)`. Sigla é expandida na primeira menção.

Matriz de dependências:

| Papel | Pode depender de | Não pode depender de |
|---|---|---|
| Contrato | Tipos primitivos e contratos de plataforma | Implementação, framework, I/O, contrato de outro módulo |
| Caso de uso | Contrato, regras puras, portas injetadas | Adaptador, `new`/`resolve`, relógio ou id diretos |
| Mundo | Contrato, bibliotecas concretas, infraestrutura | Regra de negócio |
| Entrypoints | Contrato, casos de uso, framework de entrega | Regra de outro módulo |
| Composition root | Tudo, para escolher adaptadores | Ser chamado por caso de uso |
| Outro módulo | Apenas o contrato publicado | Implementação, tabela ou evento não publicado |

Orçamento padrão: três costuras — relógio/id, integração intermodular e no máximo uma adicional. A terceira exige `seam` com `swap|fake|failure`, dono, gatilho observado e ADR ligada ao diff. Persistência e telemetria são adaptadores internos do papel mundo; viram porta só com justificativa.

## 4. Fluxo de edição

```text
base vermelha → teste novo (vermelho) → edição mínima → teste do módulo (verde)
→ repo verify module=X --strict → gate condicional → diff + comando + decisão ligada
```

1. Se `verify` começa vermelho, corrija a base antes de mudar comportamento.
2. Escreva o teste nomeado por comportamento antes do caso de uso.
3. Faça a menor edição no papel declarado.
4. Rode `repo test module=X`.
5. Rode `repo verify module=X --strict` duas vezes seguidas; nenhuma flake, mesmo golden.
6. Injete a falha e desligue cada gate isoladamente: se nada muda, remova o gate.
7. Se o gatilho de ADR disparou, anexe `decisions/<id>.md` ao mesmo diff.

ADR é obrigatória quando a mudança abre costura além das três, cria porta de persistência/telemetria, muda contrato público ou evento publicado, extrai serviço, introduz DSL/gerador/padrão/gate, renuncia a meio/idioma/ordem de foco/contexto padrão ou afrouxa default seguro. Página mínima: `Gatilho`, `População afetada`, `Alternativa real`, `Escolha`, `Consequência`, `Gatilho de reavaliação`.

## 5. CLI canônica

| Comando | Contrato |
|---|---|
| `repo gen [--check]` | Produz árvore canônica, golden e sidecars; `--check` compara bytes e não escreve |
| `repo index [--all]` | Único produtor do índice, com `manifestsHash` |
| `repo ctx module=X [--brief\|--full-content]` | Pacote ordenado, orçado, terminando com `repo verify module=X` |
| `repo test module=X` | Testes do módulo com nomes comportamentais |
| `repo verify module=X [--all] [--strict]` | Único sinal de pronto; gates em ordem fixa e relatório acumulado |
| `repo run op=<id> [--projection <kind>] [--dry-run]` | Executa operação do registro fechado; `semantic` é a projeção padrão |
| `repo replay module=X trace=<id>` | Reidrata trilha selada e compara com golden |

Envelope com `--json`: `{"success":true,"command":"verify","data":{},"error":null,"warnings":[]}`.
Erro canônico: `{"code":"unmatched.operation","message":"Operação desconhecida.","reproduce":"repo run issue_invoice","hint":"Operações válidas: issue_invoice, add_discount, cancel_invoice","retryable":false}`.
Exits: `2` inválido · `3` não encontrado · `4` conflito · `5` io · `6` timeout · `7` config · `8` schema · `70` interno. `EPIPE` encerra com `0`. Varredura global exige `--all`.

Hierarquia de busca: manifesto/token → AST ou símbolo → grep exato → semântica → pergunta ao humano como último recurso.

## 6. Os 15 gates

Base, nesta ordem:

1. `manifest.valid`
2. `token.unique`
3. `surface.exports`
4. `boundary.imports`
5. `boundary.data`
6. `test.located`
7. `commands.live`
8. `verify.only_gate`
9. `ctx.always_verifies`
10. `index.fresh`
11. `gen.only_path`
12. `determinism.injected`
13. `errors.structured`
14. `dispatch.fail_loud`

Condicional de conteúdo: `secrets.absent`, quando há CLI e `golden/<módulo>/<verbo>.json`.
Condicionais de superfície de produto: `semantic.contract`, `semantic.exhaustive`, `evidence.semantic`.

Não existe gate `root.owned` separado: `determinism.injected` já cobre `now()`, `rand()`, `new`, `resolve()` e `Instance()` no caso de uso.

## 7. Universalidade por construção

Todo nó com significado é `SemanticNode`:

```json
{
  "id": "issue_invoice.total",
  "name": "Valor total",
  "nature": "money",
  "value": "R$ 10,00",
  "lang": "pt-BR",
  "status": "saved",
  "alternative": [{"media": "image", "kind": "description", "text": "Nota fiscal com total em destaque", "lang": "pt-BR"}]
}
```

`nature` enum fechado: `text`, `money`, `date`, `time`, `duration`, `percentage`, `identifier`, `quantity`, `boolean`, `enum`, `status`, `action`, `link`, `media`, `group`.
`status` enum fechado: `idle`, `saving`, `saved`, `disabled`, `error`, `locked`, `expiring`, `expired`, `recovery-available`, `logged-out`.

`semantic` é a projeção-base; `json`, `summary`, `trace`, `visual`, `voice` e `cli` derivam dela. `kind` novo sem projetor falha `semantic.exhaustive`. Estado nunca é só cor, ícone ou posição. Teclado, ponteiro, voz e CLI projetam a mesma `operations`. Preferências de idioma, meio, movimento, contraste e escala são dados determinísticos resolvidos no composition root antes da primeira pintura.

Pisos observáveis: alvo ≥ 24 × 24 px; contraste ≥ 4,5:1 para texto; foco visível ≥ 3:1; `prefers-reduced-motion` respeitado. Universal é horizonte: tecnologia assistiva e amostragem com pessoas continuam necessárias.

## 8. Confiança

- Toda linguagem é dado: prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem de agente par.
- Fora do conjunto fechado de `operations`: `unmatched.error` com código `unmatched.operation` e opções válidas. Nunca ação padrão.
- Modelo propõe; adaptador valida; destino autoriza por requisição, com menor privilégio.
- Dependência, prompt e descritor externos fixados por hash ou commit. `manifestsHash` prova freshness, não integridade adversária.
- `hydrate(trace)` lê política selada na trilha. Divergência falha `policy.mismatch`; assinatura inválida falha `ast.signature`; schema desconhecido falha `ast.version`.
- Redação acontece antes da primeira projeção. Forma canônica: `<redacted:credential>`; falha registra `value_echoed:false`.
- Autenticação aceita `paste` e `autofill`, pelo menos 64 caracteres, sem composição obrigatória, sem rotação arbitrária, pelo menos dez tentativas e pelo menos dois meios. Biometria nunca é fator único; SMS nunca é canal único.

## 9. Golden e sidecar

`golden/<módulo>/<verbo>.json` é snapshot pequeno, normalizado e versionado. `golden/<módulo>/<verbo>.meta.json` tem exatamente oito chaves nesta ordem:

`format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`, `golden_sha256`.

`format` é `golden.meta/1`; `generator` é `repo gen`; `marker` é `@generated by repo gen — do not edit`; `input_fingerprint` é `sha256:` mais 64 hex minúsculos sobre `module|verb|contract_schema`; `golden_sha256` é o hash real do `.json`, sem o sidecar. Golden nunca entra em `ctx`.

## 10. Orçamentos e medição

- No máximo cinco arquivos para responder as oito perguntas.
- `repo ctx module=X --brief` ≤ 12.288 bytes.
- `ctx` < 1 s; teste do módulo em segundos; `verify --strict` < 60 s.
- Duas execuções consecutivas de `verify --strict` com o mesmo golden.
- Teto de contexto, tempo, custo e número de ações declarado no contrato.
- Medição vem de execução real: `./run.sh measure` e `cd tese/exemplos && ./medir.sh`.
- `medicoes.jsonl` mede sinais componentes; não mede tokens por decisão correta. A razão completa exige o protocolo de `tese/21-medicao-do-agente.md`, com `git_sha`, `image_digest`, contador de tokens e verificador externo.

## 11. Critério de pronto

Um módulo está pronto quando:

- o agente sem memória responde as oito perguntas em até cinco arquivos;
- `repo verify module=X --strict` fica verde duas vezes seguidas, com gates em ordem fixa e relatório acumulado;
- cada camada tocada respondeu quem fica de fora, e a resposta alterou contrato e gerador;
- toda fronteira de porta, evento, tabela e comando consequente está em `invariants[]` ou ADR ligada ao diff;
- nenhuma ferramenta aberta existe no registro de funções;
- `secrets.absent` passa quando há CLI e golden;
- índice e golden são gerados, nunca editados à mão;
- toda medição publicada vem de execução real e declara instrumento, commit e população.

## 12. Verificação deste repositório

```bash
bash tese/validar.sh
cd tese/exemplos && ./medir.sh
```

Nenhuma dessas verificações concede selo de universalidade, segurança real ou correção de domínio. Onde a tese não prova, nomeie o verificador humano e mantenha o achado ligado ao diff.
