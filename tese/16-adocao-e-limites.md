# 16 — Adoção, decisões condicionais e limites honestos

A adoção é incremental por decisão, não por reforma. Cada fase entrega um artefato verificável,
estabelece a condição de saída antes da próxima e nomeia quem paga o custo. Nenhuma fase introduz
gate órfão, camada global ou mecanismo que não mude diff, erro ou custo de contexto.

## 1. Fases de adoção

| Fase | Dono | Artefato | Comando | Evidência de saída |
|---|---|---|---|---|
| 1. Contrato mínimo | Dono do módulo | `MODULE.md`, manifesto, papel de contrato, CLI com envelope único e códigos de saída congelados | `repo --json 2>/dev/null` | Saída parseia; `reproduce` existe; golden por verbo estável |
| 2. Caso de uso | Dono do caso de uso | Caso de uso por verbo, teste colocalizado, composition root, relógio/id injetados | `repo test module=X` | Agente sem memória responde entrada, operação, prova, comando, dono e fronteira de confiança em poucos arquivos |
| 3. Derivação e fronteira | Dono da ferramenta | Gerador, índice derivado, gates de fronteira, comando, dado e teste | `repo verify module=X` | `gen.only_path` e `index.fresh` verdes; falha aponta arquivo, linha e hint |
| 4. Vertical real | Time do produto | Um caso vertical com a pergunta de exclusão respondida no contrato e no gerador | `repo verify module=X` e amostragem com pessoas | Duas execuções seguidas sem flake; teclado, leitor de tela e escala de texto verificados |
| 5. Despacho por dado | Dono do módulo, se houver variação | Quatro tabelas, `edge.in/out` como sequência, `unmatched.error`, cadeia terminal, listeners declarados | `repo run op=<id>` e `repo verify module=X` | `unmatched.operation` é o único código de operação ausente; dupla emissão não gera segundo efeito |
| 6. AST e trilha | Dono da decisão, se houver gatilho | Schema `domain-ast/1`, política selada, projeções exaustivas, `hydrate` e `checkPolicy` | `repo replay module=X trace=<id>` | `policy.mismatch`, `ast.signature`, `ast.version` e PII barrado são testados |

Critério de aceite de toda adoção: `repo verify module=X` verde duas vezes, teste de remoção
executado para cada gate nova, medição vinda de execução real e produto gerado que responde em cada
camada quem ficaria de fora. Universalidade não ganha fase própria: é construída nas fases 1 a 4.
A oitava pergunta do agente sem memória — dado versus autoridade, quem valida o efeito e qual a
proveniência do texto lido — é parte do critério da fase 2, não apêndice.

## 2. Decisões condicionais

Cada linha registra gatilho medido, decisão permitida, custo, quem paga e alternativa descartada.
Uma decisão condicional sem gatilho observável não entra. Regra de conversão: sinal observável →
gate barato → erro acionável → medição antes e depois. Sem a última etapa, o gate pode ficar verde
sem mudar o resultado.

| Gatilho medido | Decisão permitida | Custo e quem paga | Alternativa descartada | Evidência exigida |
|---|---|---|---|---|
| Nova porta ou export público | Sim | Uma costura, um fake, um teste; paga o dono do módulo | Interface por adaptador sem troca | Troca, fake determinístico ou falha real; `seam` nomeado; ADR ligada ao diff |
| Persistência, telemetria, fila ou cache | Sim | Costura nomeada, ADR e fake; paga o dono da integração | Telemetria por omissão | Comportamento muda com troca/fake/falha; projeção `scalar\|null` sem PII para observar |
| Domínio rico com agregado | Sim | Teste e dono da invariante; paga o time do domínio | Agregado por dogma | Invariante nomeada, testada e com dono |
| Regra repetida em segundo caso de uso | Condicional | `rules` com `id`, `owner`, `test` e gate que aponta o dono; paga quem move a regra | Segunda implementação silenciosa | Mutação intencional mostra voltas antes/depois; entra só então |
| Modelo de leitura reutilizado | Condicional | `read_models` derivados com `read_model → fonte` no índice; paga o dono da fonte | Leitura direta de tabela alheia | `derived.generated` proíbe edição manual; `boundary.data` continua proibindo leitura direta |
| Kernel de despacho | Sim, se houver variação | Tabelas, `ctx`, exaustividade; paga o dono do módulo | `if` de opção no caso de uso | Mais de uma operação, política auditável ou integração entre módulos; orçamento por tabela |
| AST com projeções e trilha | Sim | Schema, walker, matriz de projeções, replay; paga o dono da decisão | Builder simples com `build()` | Explicação, auditoria, replay ou múltiplas saídas do mesmo dado |
| Handoff e memória persistente | Sim | Contexto orçado e retomada 1:1; paga quem retoma | Reabsorbir verdade em cada sessão | Produto real que precise retomar trabalho entre sessões |
| Extração de microsserviço | Exceção | Runbook, e2e, jurisdição; paga quem extrai e opera | Monólito modular | Escala autônoma, propriedade organizacional, isolamento de falha ou residência de dados, com ADR e contrato versionado |
| Renúncia a meio, idioma ou contexto padrão | Exceção | Perda de população medida; paga quem renuncia | Acomodação razoável | ADR com população afetada, alternativas descartadas e consequência no contrato |

Toda ADR é uma página anexada ao diff: gatilho, evidência, alternativa testável com custo estimado,
consequência para integrador, operador e pessoa usuária, e quem paga. Decisão exigida sem arquivo no
diff falha com código, caminho esperado e gatilho que a tornou obrigatória.

## 3. Maturidade L0–L4 e o monólito transitório

| Nível | Estado observável | Comando de evidência | O que ainda não promete |
|---|---|---|---|
| L0 | Código sem contrato verificável; descoberta depende de memória oral | Nenhum gates verde | Reprodutibilidade e localidade |
| L1 | `MODULE.md`, manifesto, envelope, exits congelados | `repo --json 2>/dev/null` parseia | Testes determinísticos e fronteira fiscalizada |
| L2 | Caso de uso por verbo, root, relógio/id injetados, teste colocalizado | `repo test module=X` verde duas vezes | Derivação e verificação de fronteira |
| L3 | Gerador, índice, gates de fronteira, `ctx` orçado | `repo verify module=X` aponta arquivo e linha | Variação declarada e trilha reidratável |
| L4 | Despacho por dado e AST com projeções exaustivas quando há gatilho | `repo run`, `repo replay` e matriz de projeções | Auditoria humana dispensável: nunca prometida |

O monólito clássico é forma transitória de L0 para L1: sem dono de contrato e sem fronteira
fiscalizada, serve como ponto de partida, não como meta. A meta é o monólito modular: deploy único,
transação única, módulos com dono e verificação em segundos. A maturidade é ferramenta de leitura
do estado atual, não escala de prestígio: subir de nível sem ganho medido em voltas, arquivos ou
erros acionáveis é cerimônia.

O monólito modular deixa de bastar quando a evidência mostra um destes quatro gatilhos: escala
autônoma de uma parte do sistema, propriedade organizacional distinta com contrato estável,
isolamento de falha impossível dentro do mesmo deploy, ou exigência de residência e jurisdição de
dados que separa responsabilidades. A extração é consequência medida, não pré-condição de
qualidade.

| Sinal medido | Interpretação | Ação |
|---|---|---|
| Um módulo com dono e contrato estável, sem pressão externa | O monólito ainda paga | Manter fronteira interna e gate de fronteira |
| Dois times precisam fazer deploy em ritmos incompatíveis | Propriedade separada com evidência | ADR de extração com contrato versionado e runbook |
| Falha em uma área derruba operação alheia com frequência medida | Isolamento real necessário | ADR com medição de incidentes e custo operacional |
| Região exige dado local e jurisdição própria | Residência de dados | ADR com fronteira e consequência para integradores |
| "Microsserviço é a arquitetura correta" sem evidência | Preferência estética | Rejeitar; registrar decisão apenas se houver gatilho |

Cada extração acrescenta descoberta de contrato, superfície de falha, verificação ponta a ponta e
jurisdições operacionais. A ADR torna esse custo explícito e nomeia quem o paga; vai anexada ao
diff que cria o serviço, não a um relatório posterior.

## 4. Riscos e limites honestos

| Limite | O que a tese não faz | Plano de verificação | Consequência prática |
|---|---|---|---|
| Complexidade de domínio | Não a elimina nem substitui modelagem | Invariante nomeada, testada e revisada por especialista | Decisão e teste continuam exigindo dono |
| Efeito consequente | Não substitui apreciação humana | Plano adversarial: ameaça, comando, resultado esperado, ADR quando muda fronteira; análise de permissões por requisição | Publicar, cobrar, apagar, alterar permissão e deploy exigem nome, `dry-run`, diff e confirmação; destino autoriza |
| Universalidade | Não concede selo nem dispensa tecnologia assistiva | Amostragem com pessoas usando NVDA/Chrome, VoiceOver/Safari e TalkBack; divergência volta ao contrato e ao golden semântico | Leitor de tela, Braille, voz, teclado e escala de texto continuam verificados com pessoas |
| Segurança | Não garante proteção sem sandbox, permissões mínimas e fronteiras declaradas | Teste de remoção de gate, varredura de template e dica com `value_echoed:false` | Linguagem é dado; nenhum prompt, descritor ou saída de modelo autoriza ação |
| Sistemas distribuídos | Não resolve consistência, particionamento e latência de rede | Contrato versionado, testes de consumidor, runbook de rollback | Extração adiciona problemas que exigem engenharia própria |
| Portas e abstrações | Não remove custo de indireção | Teste de remoção por costura | Porta sem troca, fake ou falha real é cerimônia e sai |
| Medição | Não transforma número em verdade sobre valor do produto | Contagens geradas pelo runner, não literais escritos à mão | Métrica informa custo de agente; resultado gerado é julgado por uso real |
| Golden e índice | Não são verdade | `index.fresh` e `gen.only_path`; mudança intencional atualiza os dois com ADR | Derivados não viram segunda fonte de verdade |
| Humanos e automação | Não substitui julgamento por cobertura automática | Amostragem registrada com participante, tarefa, tecnologia, divergência e decisão | Gate verde prova forma; resultado de uso precisa de pessoas |

## 5. O que não copiar

| Item | Por que não copiar | Critério para reconsiderar |
|---|---|---|
| Quinze verbos de CLI sem os testes que os sustentam | Superfície sem golden, matriz de aceite e exits congelados vira promessa não cumprida | Cada verbo entra com matriz verbo × canal × envelope × erro × exit × estado |
| `strict` global por projeto | Aviso vira ruído e desliga gates úteis | Modo estrito por comando com população e erro nomeados |
| Doc-comentários e contrato duplicado em código | Duas fontes divergem; contrato vivo é `MODULE.md` | Gerador deriva documentação; nenhuma edição manual de derivado |
| Nomes históricos como gate oficial | `dispatch.declared`, `strategies` e `edge` como tabela criam duplo vocabulário | Mapear para `dispatch.fail_loud`, `policies` e `edge.in/out`; nomes antigos só como legenda |
| Aparelho de padrões por elegância | Mônada, hierarquia preventiva, cache mutável e Interpretador com laço acrescenta custo sem novo comportamento | Gatilho medido, contraexemplo e teste de remoção |
| Auditoria humana dispensável por selo automático | Assinatura prova integridade de forma, não uso real nem autorização de efeito | Evidência de amostragem com pessoas e análise de permissões |

A tese reduz o custo de encontrar, decidir e provar. Ela estreita o caminho para quem entra depois e
obriga a decisão a aparecer no diff. O que continua fora dela continua sendo engenharia: modelar o
domínio, autorizar efeito, verificar com pessoas e operar sistema distribuído.

Os detalhes executáveis estão em [14-implementacao.md](14-implementacao.md); a base de medição, em
[15-medicao.md](15-medicao.md); o vocabulário, em [17-glossario.md](17-glossario.md).

---

[15 — Medição](15-medicao.md) · [17 — Glossário](17-glossario.md) · [25 — Limites e verificação humana](25-limites-e-verificacao-humana.md)
