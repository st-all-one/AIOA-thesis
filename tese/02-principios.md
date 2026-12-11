# 02 — Princípios de forma

## 1. Os doze princípios

Princípios de forma são regras com efeito observável, não invariantes de linha de base e não catálogo de gates. Cada um exige uma propriedade, evita uma falha específica e aparece em um sinal que uma máquina consegue ler. Princípio sem sinal é texto. A fonte única do inventário executável é a matriz de gates de [04 — Contrato e CLI](04-contrato-e-cli.md) e [19 — Catálogo de gates](19-catalogo-de-gates.md); este capítulo não cria gate novo.

| # | Princípio | Classe | Exige (A/B/C) | Sinal observável | Gate | Erro emitido | Custo evitado |
|---|---|---|---|---|---|---|---|
| 1 | **Localidade de contexto** | A | Contrato, caso de uso, regra, mundo, prova, schema, views e documentação na mesma unidade declarada | Arquivos abertos antes de responder o teste do agente | `ctx.always_verifies`, `test.located` | Caso de uso sem teste; pacote acima do orçamento | Varredura do repo e reconstrução do mapa por leitor e leitor de tela |
| 2 | **Nome canônico** | A+B | Um conceito, um token em AST, contrato, arquivo, rota, tabela, evento, teste, CLI e rótulo; nome escolhido para ser lido por quem usa o produto | Mesmo conceito com segundo token | `token.unique` | `(id, token)` duplicado e dono do conflito | Sinônimo vira dívida de contexto e decisão divergente |
| 3 | **Contrato público explícito** | B | Separação verificável entre público e interno; público é autorizável, interno não vira autoridade | Símbolo exportado fora do papel declarado | `surface.exports`, `boundary.imports` | Símbolo público fora do contrato | Consumidor lê implementação alheia para saber o que pode usar |
| 4 | **Um caminho de ouro** | A+B | Gerador único, exemplo funcional, regra negativa; desvio manual exige justificativa ligada ao diff | Duas formas corretas para a mesma operação | `gen.only_path` | Arquivo gerado editado à mão | Escolha errada do agente e modo de uso paralelo |
| 5 | **Metadados legíveis por máquina** | B | `MODULE.md` com chaves fixas, `owner` obrigatório e índice gerado; `package.json`/`Cargo.toml` são índice do ecossistema, não segunda fonte | Chave ausente ou `owner` sem dono | `manifest.valid`, `index.fresh` | Campo obrigatório ausente | YAML decorativo e ninguém saber quem verifica |
| 6 | **Comandos determinísticos** | A | Nome, entrada e saída estáveis; envelope congelado | Deriva entre execuções e sessões | `commands.live`, `verify.only_gate` | Comando do manifesto não resolve | Reexecução imprevisível e verde fora de `verify` |
| 7 | **Feedback rápido** | A | `ctx` < 1 s, teste do módulo em segundos, `verify --strict` < 60 s; suíte completa é gate final | Tempo por gate no relatório | `ctx.always_verifies` | Orçamento estourado sem `dropped` e `reason` | Agente para de testar porque o loop é caro |
| 8 | **Verificação como especificação** | A+B | Teste nomeado por comportamento de uso do produto gerado, determinístico e colocalizado | Teste cerimonial que só confirma existência | `test.located`, `determinism.injected` | Nome que não descreve comportamento | Teste verde com produto inutilizável |
| 9 | **Erro que ensina** | A | Erro com `code`, `message`, `reproduce`, `hint?`, `retryable?`; arquivo, linha e próximo comando; sandbox com banco descartável e fixtures fixas | Volta à exploração depois da falha | `errors.structured` | Erro sem `code`, `message` ou `reproduce` | Nova busca após cada falha; efeito real usado como fixture |
| 10 | **Fronteira de propriedade** | B+C | Tabela e contrato com dono; nenhuma escrita em schema alheio; leitura por contrato ou view publicada | SQL cru ou ORM em tabela alheia | `boundary.data` | Tabela, arquivo, linha e dono | Integração resolvida por SQL invisível ao AST |
| 11 | **Derivado não é verdade** | B | Índice, golden, fakes, fixtures e handoff gerados, com hash e escritor único | Golden editado à mão | `index.fresh`, `gen.only_path` | Hash divergente ou marcador ausente | Saída gerada contradiz o contrato |
| 12 | **Horizonte universal** | Fora de A/B/C | Cada camada responde quem é excluído; semântica e equivalentes nascem no contrato | `SemanticNode` ausente; meio único | `semantic.contract`, `semantic.exhaustive`, `evidence.semantic` | Nó sem `id`/`name`/`nature`/`value`/`lang`; `kind` sem projetor | Modo acessível separado e adaptação imposta depois |

Classe A reduz custo diretamente e entra no caminho canônico. Classe B é disciplina que só vira garantia depois de sinal, gate, erro e medição. Classe C é julgamento com evidência e ADR ligada ao diff — nova porta, extração de serviço, domínio rico com invariante nomeada. Universalidade e confiança não são A, B ou C: entram no contrato e no gerador; renúncia a default seguro ou a meio considerado padrão é exceção com dono, população e decisão ligada ao diff.

**Exceção do Pilar 2.** O teste de remoção não se aplica a recursos de uso como se fossem disciplina opcional. Se um botão deixa de ser alcançável por teclado quando o gate é desligado, a remoção muda o produto, não apenas o custo do time. Gates condicionais de produto entram quando há superfície e saem quando a superfície desaparece ou o teste mostra que não mudam erro nem uso; não saem porque "ninguém reclamou".

**Relacionamento com a taxonomia histórica.** Os doze nomes acima são a lista normativa. Quatro
nomes usados antes — baixo raio de explosão/reversibilidade, documentação como contexto executável,
sem magia e ordem e previsibilidade — não são entradas adicionais: seus mecanismos sobrevivem em
derivado não é verdade, erro que ensina, fronteira de propriedade, metadados legíveis por máquina,
um caminho de ouro, verificação como especificação, contrato público explícito e
`determinism.injected`. O mapa completo está em
[26 — Catálogo histórico](26-catalogo-historico.md) §3; a decisão em
[18 — Decisões registradas](18-decisoes-registradas.md) §17.

## 2. Da forma à garantia

A conversão tem quatro passos obrigatórios: **sinal observável → gate barato → erro acionável → medição de linha de base e resultado**. Sem o primeiro e o terceiro há opinião; sem o quarto há cerimônia: o gate fica verde sem mudar diff, custo ou exclusão. A ordem importa. Gate escrito antes do sinal vira regra que todos cumprem e ninguém mede.

Conversão concreta. Sinal: dois tokens para o mesmo conceito em contrato e teste. Gate: `token.unique` falha com par `(id, token)` e dono. Erro: `{"code":"token.unique","message":"issue_invoice e invoice_id no mesmo par","reproduce":"repo verify module=billing","hint":"escolha um token no contrato e rode repo gen"}`. Medição: antes, três voltas até a edição correta; depois, uma; `tokens_to_first_correct_edit` cai e `verification_latency` não sobe. Se a medição não mostrar diferença, o gate sai.

**Falso positivo e falso negativo.** Gate que falha em código correto custa confiança e incentiva desligamento: `token.unique` que trata alias legítimo declarado como duplicata é falso positivo. Gate que passa em código errado custa mais: `errors.structured` que aceita `message` sem `reproduce` é falso negativo. Por isso o erro carrega arquivo, linha e dicas verificáveis, e o teste de remoção acompanha casos positivos e negativos.

Antes de criar um gate, responda **seis** perguntas; a sexta é bloqueante para qualquer gate de confiança:

1. Qual sinal muda quando a regra é violada?
2. Quem paga a violação — o agente, o operador ou a pessoa usuária?
3. O erro resultante diz o próximo passo?
4. Com o gate desligado por um run, o diff, o custo ou o uso mudam?
5. Qual população deixa de ser excluída nesta camada?
6. Quem ganha poder com este gate, e o texto lido é dado ou autoridade?

Se a sexta resposta não mudar contrato, permissão ou destino, o texto é segurança declarativa, não mecanismo. Se a quarta for "não", o gate sai. Se a quinta for "ninguém", é cosmético. Se a primeira ou a terceira for "não", é opinião ou ruído de contexto.

Gates condicionais de produto seguem a mesma disciplina, mas não provam uso real:

| Gate | Sinal observável | Erro acionável | Condição de entrada |
|---|---|---|---|
| `semantic.contract` | Nó com significado sem `id`, `name`, `nature`, `value` ou `lang`; mídia sem `alternative` | Campo ausente, arquivo, linha e "declare `SemanticNode` em `MODULE.md`" | Existe contrato público com nó de significado |
| `semantic.exhaustive` | `kind` novo sem projetor `semantic` | `kind`, registro de funções e próximo comando | Existe árvore selada com projetores registrados |
| `evidence.semantic` | axe/sniff divergentes ou amostragem com leitor de tela ausente após mudança do contrato semântico | `reproduce` e golden semântico defasado | Existe superfície de produto derivada de `semantic` |
| `secrets.absent` | E-mail, ator, credencial, caminho absoluto, timestamp gerado ou UUID em golden e `ctx` | Arquivo, chave e dica sem repetir valor | Existem CLI e golden do módulo |

Nenhum desses gates afirma que todas as populações usaram o produto. Contraste é arbitrado por ferramenta de medição; alvo, ordem de foco e movimento são observáveis; uso real exige amostragem com pessoas e tecnologia assistiva. Quando a amostragem muda a fronteira, volta ao diff como decisão.

A violação paga somente pelo time é disciplina fora do `ctx`: entra em processo, não em gate. A violação paga por quem lê, integra, opera ou usa entra no contrato e no gerador ([05 — Ciclo de decisão](05-ciclo-de-decisao.md)).

---

[01 — Tese](01-tese.md) · [03 — Modelo de módulo](03-modelo-de-modulo.md) · [04 — Contrato e CLI](04-contrato-e-cli.md)
