# auy — arquitetura para uso efetivo

Este diretório é a versão **digerida** da proposta. Aqui não há histórico, comparação com outras
arquiteturas, polêmica nem referência a documentos anteriores. Há apenas o que se usa. A única
exceção é [06-rastreabilidade-e-orientacao.md](06-rastreabilidade-e-orientacao.md), que explica onde
os mecanismos consolidados vivem agora; ela é orientação, não pré-condição para operar.

## Ordem de leitura

1. [Filosofia](01-filosofia.md) — os dois pilares e o que a arquitetura não promete.
2. [Arquitetura](02-arquitetura.md) — a forma canônica e como as peças se ligam.
3. [Contratos](03-contratos.md) — manifesto, superfície pública, erro, CLI, gates, índice.
4. [Operações](04-operacoes.md) — receitas para mudar o sistema sem adivinhar.
5. [Exemplos](05-exemplos.md) — o mesmo sistema implementado em três linguagens.
6. [Rastreabilidade e orientação](06-rastreabilidade-e-orientacao.md) — de onde vieram os mecanismos.
7. [Caminho universal](07-acessibilidade.md) — semântica como base das saídas e pergunta de exclusão por camada.
8. [Segurança por construção](../20-seguranca-por-construcao.md) — invariante transversal de confiança, não terceiro pilar nem projeção separada.

A tese tem dois pilares co-equalmente: **otimizar o resultado do agente** (descoberta, decisão,
verificação) e **ser universal por construção** (código-fonte, implementação, infraestrutura e
produto final). O segundo não é checklist nem fase posterior: é a pergunta "quem é excluído por
esta decisão, nesta camada, para esta população?" aplicada à mesma forma canônica.
Segurança não é um terceiro pilar, uma projeção `security` nem um campo `security.*`: é um **invariante transversal de confiança**. Ele vale nas três fronteiras: na **linguagem**, prompt, documento recuperado, descritor de ferramenta/MCP, saída do modelo e mensagem de agente par são dados, nunca autoridade — só o contrato declarado e o registro fechado definem operações, e entrada sem casamento falha alto; no **efeito**, o modelo não nomeia caminho, comando de shell, credencial ou destino, adaptadores validam antes de agir, efeito destrutivo ou consequente exige `dry-run` e confirmação humana, e contexto/tempo/custo são tetos contratuais; na **proveniência**, prompts, ferramentas e dependências externas são fixados por hash/commit, saída do próprio run nunca é promovida a memória confiável e protocolo injetado é público, não segredo. Defaults seguros e segurança utilizável são parte do mesmo contrato semântico. O detalhe normativo e as fontes estão em [segurança por construção](../20-seguranca-por-construcao.md).

## Regra de ouro

> Um módulo pequeno, um comando previsível, um erro que aponta o próximo passo e **nenhum
> documento que o agente precise ler para saber o que já é verdade**.

## O que está aqui

- **Sete documentos curtos**: filosofia, forma, contrato, operação, exemplo, orientação e caminho
  universal.
- **Três sistemas completos e autônomos**, um em cada linguagem: [`ts/`](ts/), [`rust/`](rust/) e
  [`php/`](php/). Cada um implementa o mesmo domínio (`billing` + `payments`) com todos os
  mecanismos: contratos explícitos, portas injetadas, despacho por dado, AST imutável, projeções
  exaustivas com `semantic` como base, trilha versionada, CLI com envelope/exits congelados e gates
  executados.
- **Um doc por módulo** (`MODULE.md` com front matter e prosa curta): o manifesto machine-readable
  e os metadados vivem no módulo/índice, nunca em vários arquivos concorrentes. Papéis obrigatórios
  (contrato, caso de uso, mundo adaptado, teste, dado possuído) são lidos do manifesto/índice; o
  layout é plano por padrão e pastas só aparecem com volume/evidência que justifique.
- **Artefatos gerados** (`index.json`, `golden/<module>/<verb>.json`, eventos gerados) que não são
  verdade — são reconstruídos pelo comando dono. Golden são snapshots normalizados por
  módulo/verbo/invariante: saídas grandes viram `sha256` + seed mínima, nunca entram em `ctx` e só
  mudam com mudança intencional de contrato/ADR.

## O que não está aqui

- ADRs e decisões — vivem em `decisions/` quando existirem, uma página por decisão.
- Comparações com DDD, Hexagonal, microsserviços ou qualquer outra escolha.
- Explicação de por que cada regra existe. A justificativa curta está em `01-filosofia.md`; o resto
  é evidência de execução, não texto.
- Um selo de universalidade, seis camadas L0–L5, `a11y.capabilities` ou uma projeção `a11y`: o
  caminho padrão já gera o resultado utilizável; exceções vivem em `decisions/` com ADR ligada ao
  diff.
- Um terceiro pilar `segurança`, uma projeção `security` ou campo `security.*` no manifesto: segurança é invariante de confiança que atravessa as duas perguntas e as quatro camadas, tratada em [segurança por construção](../20-seguranca-por-construcao.md) e nas seções de cada documento.

Os exemplos são **autônomos**: não leem os documentos acima nem os documentos fora desta pasta.
Abra um deles, leia o `MODULE.md` de cada módulo e rode os comandos da CLI de cada linguagem para
ver a arquitetura funcionando. O `README.md` da pasta de exemplo é só a receita de execução; não é
fonte de verdade do módulo.

## Norte filosófico

> Otimize **tokens por decisão correta**, não tamanho de prompt, elegância de camadas ou pureza
> de modelo. Um módulo pequeno, um comando previsível, um erro que aponta o próximo passo — e
> nenhuma decisão que exclua uma população sem necessidade.

Toda regra neste diretório é cobrada por **duas** perguntas: ela reduz descoberta, decisão ou
verificação? E, em cada camada, quem fica de fora por causa dela? Se reduz e não exclui, vira
mecanismo e gate. Se só soa correta, vira página de decisão — ou sai. Disciplina extra não é
universalidade: o caminho padrão já deve gerar o resultado utilizável pelos meios disponíveis.

## Por que a forma é essa

| Documento | Pergunta que ele responde | Pergunta de exclusão | Erro que ele evita |
|---|---|---|---|
| Filosofia | O que estou otimizando, afinal? | Quem define "todos" aqui? | Escrever documentos bonitos que ninguém usa para decidir |
| Arquitetura | Onde a fronteira fica e quem é dono? | Quem não consegue operar esta fronteira? | `SELECT` em tabela alheia e `import` de implementação |
| Contratos | O que é verdade e como a máquina a lê? | Quem não lê este contrato? | Erro prosa, stdout sujo, exit code inventado |
| Operações | Qual é o próximo comando? | Quem fica de fora ao seguir a receita? | Receita virar README desatualizado |
| Exemplos | Como isso fica em código real? | A portabilidade prova universalidade? | Arquitetura existir só em diagrama |
| Caminho universal | Por quais meios a verdade pode ser percebida e operada? | Quem precisa de adaptação evitável? | Acessibilidade como passo extra |
| Segurança | O que é dado e o que pode virar efeito? | Quem fica de fora por um default inseguro ou por uma barreira evitável? | Prompt virar autoridade, modelo nomear destino e segredo vazar no erro |

## Comparação rápida

| Situação | Sem esta arquitetura | Com esta arquitetura |
|---|---|---|
| Achuar uma feature | Varrer `controllers/`, `services/`, `models/` | Abrir `MODULE.md` → papel de contrato → verbo |
| Decidir como mudar | Duas formas corretas, escolha por palpite | Gerador + receita com comandos existentes |
| Provar que ficou certo | Rodar a suíte inteira e torcer | `repo verify module=billing`, verde duas vezes |
| Erro do agente | "algo deu errado" + 3 voltas | `E_INVALID` + `reproduce` + `hint` |
| Retomar após compactação | Reler o corpus inteiro | `ctx --brief` com `included`/`dropped` |
| Quem fica de fora | "Para o usuário médio" sem pergunta por camada | "Quem é excluído por esta decisão, nesta camada?" em código, implementação, infraestrutura e produto |

## Como medir sem se enganar

Três números, vindos de execução real: tamanho do pacote `ctx` × voltas até o verde, `ms` total do
`verify`, e drift entre manifestos e `index.json`. Nada de "eu acho que melhorou". Se um gate
removido por um run não muda diff nem custo, ele era cerimônia — e sai.

Acrescente a leitura, não uma quarta métrica: para cada número, pergunte quais populações o
pacote `ctx`, o comando `verify` e o índice deixam de servir. "Adaptações necessárias por
funcionalidade" é evidência observada em teste com pessoas diversas, não autorrelato do agente.
