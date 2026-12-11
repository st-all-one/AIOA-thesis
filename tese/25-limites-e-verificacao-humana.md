# 25 — Limites e verificação humana

Esta tese reduz o custo de encontrar, decidir e provar. Ela estreita o caminho para quem entra depois
e obriga decisão a aparecer no diff. Não elimina domínio, não autoriza efeito, não substitui pessoas
nem concede selo. Os limites abaixo são parte do contrato: onde a tese não prova, ela nomeia quem
verifica e quando o achado volta ao código
([16 — Adoção e limites](16-adocao-e-limites.md), [07 — Invariante de confiança](07-confianca.md)).

## 1. O que não é provado

| Afirmação | O que a tese prova | O que não prova | Quem verifica |
|---|---|---|---|
| "O módulo está pronto" | `repo verify module=X` verde duas vezes, gates em ordem fixa, relatório acumulado | Que a regra de domínio é a correta para o mundo | Especialista do domínio, com invariante nomeada e teste |
| "O produto é universal" | `SemanticNode`, projeções derivadas, gates `semantic.contract`, `semantic.exhaustive` e `evidence.semantic` | Uso real por todas as populações | Pessoas diversas, NVDA, VoiceOver, TalkBack, Braille, teclado alternativo, ampliador |
| "O sistema é seguro" | Linguagem como dado, efeito declarado, destino autoriza, `secrets.absent`, autenticação utilizável no contrato | Resistência a ataque real, conformidade regulatória, segurança de infraestrutura e implantação | Teste adversarial, revisão de permissões, engenharia de infraestrutura |
| "A métrica melhorou" | Sinais de `ctx_bytes`, `files_opened`, `turns`, `correct_decisions` e `verification_latency` executados no mesmo `git_sha` | Valor do produto para quem o usa | Amostragem com pessoas e observação de uso |
| "O derivado é confiável" | `manifestsHash`, marcador, escritor único, `repo gen --check` | Integridade adversária de assinatura criptográfica | Cadeia de suprimentos com hash/commit e rollback no pipeline real |
| "A decisão foi registrada" | ADR ligada ao diff, fiscalizada por `verify.only_gate` | Que a consequência prevista se materializou | Reavaliação no gatilho registrado |

Nenhum gate converte inferência em prova. `opportunity` e `contrast: unknown` são human confirmation;
facetas ausentes são silêncio, não verde. Medição fornece evidência para observar, nunca semântica e
nunca conformance ([21 — Medição do agente](21-medicao-do-agente.md)).

## 2. Complexidade de domínio

A tese não elimina complexidade de domínio nem substitui modelagem. Invariante complexa continua
exigindo especialista, decisão nomeada e teste que capture o caso real. Regra legal ou normativa
continua exigindo referência e interpretação; a AST guarda proveniência no nó, mas não decide qual
norma se aplica. Domínio rico entra com invariante nomeada e testada, não com agregado por dogma
([03 — Modelo de módulo](03-modelo-de-modulo.md), [08 — Comparação](08-comparacao.md)).

Contraexemplo: um cálculo de elegibilidade com duas normas conflitantes pode ter `SemanticNode`,
golden e gates verdes e ainda estar errado. O erro só aparece quando o especialista nomeia a
invariante que faltava; a correção volta ao contrato, ao teste e ao golden, não para um relatório
de revisão.

## 3. Ataque real, conformidade e infraestrutura

| Limite | Plano necessário | Critério de encerramento honesto |
|---|---|---|
| Ataque real | Teste adversarial por ameaça: injeção em linguagem, ferramenta aberta, escalada de permissão, efeito sem confirmação, consumo ilimitado, envenenamento de memória | Cada ameaça tem comando, resultado esperado e decisão quando muda fronteira; nenhum "red team obrigatório" por módulo |
| Permissões | Revisão de capacidade mínima por operação; identidade genérica privilegiada não é atalho; autorização conferida a cada requisição | Nenhuma operação herda poder de pertencer ao repositório; mudança de capacidade abre ADR |
| Conformidade | Piso normativo tratado como versão fixada e verificada por evidência, não por selo da tese | Nenhuma afirmação de conformidade é feita a partir de gate interno |
| Infraestrutura | Sandbox, banco descartável, fixtures determinísticas, segredo real fora do ambiente de edição; default seguro no gerador | Rollback executado; proveniência de dependência e imagem fixada por hash/commit; default seguro não depende de vigilância |
| Distribuição | Consistência, particionamento e latência de rede são engenharia própria; extração de serviço exige ADR | Nenhuma promessa de consistência distribuída é derivada da tese |

Segurança que depende de vigilância humana não é arquitetura. Revisão de efeito consequente é freio,
não gargalo a eliminar; quando o revisor aprova algo sem `dry-run` e diff, o processo voltou a ser
cerimônia ([23 — Segurança operacional](23-seguranca-operacional.md)).

## 4. Uso real por populações

Universalidade é horizonte construído, não resultado fechado. A arquitetura remove adaptação imposta
por mau design; não remove tecnologia assistiva nem participação de pessoas. Contraste é arbitrado
por medição; uso é verificado com pessoas.

| Etapa | Evidência | Critério |
|---|---|---|
| Medição automatizada | Contraste, alvos, foco, idioma, `SemanticNode`, exaustividade de projeções | Falha vira erro com arquivo, linha e próximo passo |
| Amostragem com tecnologia assistiva | Tarefa, participantes, NVDA/VoiceOver/TalkBack, divergência observada | Divergência vira item de decisão com população nomeada |
| Amostragem com pessoas | Leitura, audição, navegação, pagamento e recuperação em diversidade situacional, etária, econômica e cultural | Nenhuma conclusão de "todos conseguem" é aceita sem amostragem explícita |
| Reversibilidade | Adaptação visível, inspecionável e reversível; acomodação razoável com limite de ônus registrado | Nenhuma pessoa fica presa em modo separado |

O efeito colateral de melhorar o default para todos é bem-vindo, mas não é medido como prova de
universalidade. Nenhuma tabela de gates afirma que ninguém ficou de fora
([22 — Universalidade em produto](22-universalidade-em-produto.md)).

## 5. Plano adversarial e retorno ao diff

| Ameaça ou achado | Comando de prova | Resultado esperado | Ação quando falha |
|---|---|---|---|
| Texto hostil em linguagem | `repo run op=<id> --json 2>/dev/null` | `unmatched.error`; nenhum efeito | Fronteira de linguagem muda no contrato com ADR |
| Registro com ferramenta aberta | `repo verify module=X` | Erro de manifesto com arquivo e linha | Capacidade mínima é reescrita; costura abre ADR |
| Efeito consequente sem confirmação | `dry-run` seguido de tentativa de execução | Exit não zero com comando de confirmação | Operação nomeada ganha etapa explícita |
| Segredo em golden ou sidecar | `./run.sh verify` com token falso injetado | `secrets.absent` falha, dica redigida, `value_echoed:false` | Redação e política de classe de valor voltam ao contrato |
| Divergência de política em replay | `repo replay module=X trace=<id>` com política corrente diferente | `policy.mismatch` no root de replay | Trilha e root de verificação são corrigidos juntos |
| Achado de leitor de tela | Tarefa com NVDA/VoiceOver/TalkBack | Divergência registrada com população e tarefa | `SemanticNode`, `operations`, gerador e golden mudam; `evidence.semantic` passa |
| Regra de domínio ausente | Teste com caso real do especialista | Falha nomeada por invariante | Invariante entra no manifesto com teste e dono |

"Quando o achado volta ao diff" não é cerimônia de documento: o gate correspondente deixa de estar
verde até o contrato mudar. Achado que não muda fronteira é registrado como observação, não
promovido a gate. Achado que muda fronteira sem diff é pendência de arquitetura, não conclusão.

## 6. Critério de encerramento honesto

| Verificação | Estado exigido |
|---|---|
| Código | `repo verify module=X` verde duas vezes seguidas, sem flake; gates em ordem fixa |
| Derivados | `repo gen --check` e `index.fresh` verdes; golden e sidecar comparados por bytes |
| Decisões | ADR ligada ao diff para todo gatilho; `verify.only_gate` fiscaliza presença |
| Medição | Sinais executados no mesmo `git_sha`, com `runner` e variância declarados; razão publicada só com contador de tokens |
| Produto | `SemanticNode` completo, projeções exaustivas, amostragem registrada quando a fronteira muda |
| Segurança | Nenhuma ferramenta aberta; destino autoriza; teste adversarial executado; `secrets.absent` com teste de remoção |
| Limites | Cada item não provado acima permanece nomeado, com dono e próximo comando, não transformado em selo |

Encerrar é declarar o que foi verificado e o que continua pendente por engenharia humana. A tese não
termina em "pronto para todos": termina com o próximo passo correto mais barato de descobrir,
executar e provar, e com a fronteira de quem ainda precisa verificar mais uma vez explicitada
([00 — Resumo executivo](00-resumo-executivo.md), [01 — Tese](01-tese.md)).

---

[16 — Adoção e limites](16-adocao-e-limites.md) · [23 — Segurança operacional](23-seguranca-operacional.md) · [26 — Catálogo histórico](26-catalogo-historico.md)
