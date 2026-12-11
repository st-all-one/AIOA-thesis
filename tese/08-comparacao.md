# 08 — Comparação detalhada com abordagens estabelecidas

A tese julga cada abordagem por uma pergunta: ela reduz descoberta, decisão e verificação sem
transferir o custo para quem lê, integra, opera ou usa o produto? O veredito é normativo.
**Incorpora** significa que o mecanismo entra no contrato; **condiciona** significa que entra só com
gatilho observável e ADR ligada ao diff; **rejeita** significa que não entra na linha de base.
Um veredito sem gatilho, custo, mecanismo verificável e contraexemplo é opinião; cada linha abaixo
carrega esses quatro elementos.

As quatro perguntas que separam as abordagens respondem a coisas diferentes e não são hierárquicas:

| Pergunta | Unidade de resposta | O que acontece se ficar sem resposta |
|---|---|---|
| Qual é o modelo do domínio e onde ele acaba? | Contexto delimitado, agregado, invariante nomeada | Regra duplicada em segundo caso de uso e ninguém sabe quem a dona |
| Como o núcleo fala com o mundo sem depender dele? | Porta, adaptador, composition root | Teste depende de relógio, rede ou banco reais; diff não mostra a troca |
| Como minimizar descoberta, decisão e verificação? | Unidade de trabalho autocontida, manifesto, `ctx` orçado | Agente abre muitos arquivos e decide por convenção oral |
| Quem é excluído nesta decisão, nesta camada? | Produto gerado com pergunta de exclusão respondida no contrato | Operação existe só por ponteiro, cor ou idioma único; a falha aparece só em relatório final |

DDD tradicional responde à primeira, Hexagonal à segunda, a tese à terceira, e Design Universal à
quarta. DDD sem fronteira física vira modelo rico espalhado; Hexagonal sem DDD vira portas ao redor
de um CRUD anêmico; a tese sem contrato vira pasta organizada; a tese sem a quarta pergunta vira um
produto correto que ninguém consegue usar plenamente.

## 1. Matriz de abordagens

Cada coluna é um custo deslocado. A coluna "Erro" nomeia o envelope estruturado
`{code, message, reproduce, hint?, retryable?}` quando a abordagem tem um limite nomeado; nenhuma
abordagem é creditada com autoridade por declarar um contrato. A coluna "Prova" exige comando que
falha com arquivo, linha e ação corretiva.

| Abordagem | Unidade | Linguagem de modelagem | Estado | Fronteira | Erro | Prova | Custo de contexto | Universalidade | Segurança | Veredito da tese |
|---|---|---|---|---|---|---|---|---|---|---|
| DDD tradicional | Contexto delimitado e agregado | Linguagem ubíqua, entidade, valor, invariante | Agregado consistente por transação | Mapa de contextos; ACL só quando upstream coage vocabulário | Violação de invariante no domínio | Teste do domínio e contract test entre contextos | Alto: modelo rico exige história compartilhada | Linguagem ubíqua inclui quem usa o produto só se for estendida | Fronteira de contexto não é autorização por requisição | **Condiciona** |
| DDD-lite | Módulo com dono e contrato | Nome canônico, invariante nomeada quando real | Transação + constraint no caso de uso | Contrato público do módulo | Erro estruturado no limite do módulo | `repo verify module=X` e teste colocalizado | Baixo: uma unidade cabe na janela | Pergunta de exclusão no contrato e no gerador | Menor privilégio é do destino, não do módulo | **Incorpora** |
| Hexagonal | Porta e adaptador | Interface definida pelo núcleo | Núcleo com estado próprio; config injetada | Porta na borda do núcleo | Adaptador traduz falha externa para o envelope | Núcleo testado com fake gerado da porta | Médio-alto: explosão de portas e fakes | Porta legível ajuda integrador; não cobre o produto | **Porta declara a capacidade mínima; autorização permanece no sistema de destino e é verificada a cada requisição** | **Incorpora na forma lite** |
| Hexagonal-lite | Caso de uso + costura real | Função injetada; config como valor | Núcleo com estado mínimo | Só costuras com troca, fake ou falha | Envelope estruturado no limite | Teste de troca e de falha da costura | Baixo: orçamento de três costuras | Nome da porta legível sem contexto oculto | Descritor e mensagem de par são dados, não autoridade | **Incorpora** |
| Orientação a objetos | Objeto e classe | Classe, herança, polimorfismo | Encapsulado, comumente mutável | Visibilidade e interface | Exceção lançada pelo objeto | Teste com colaboradores simulados e contract test do substituto | Médio-alto: hierarquias e mutação oculta | Encapsulamento não responde por quem usa tecnologia assistiva | Encapsulamento não substitui permissão mínima | **Condiciona** |
| Programação funcional | Função e expressão | Tipos algébricos, composição, imutabilidade | Valores imutáveis; efeitos explicitados | Assinatura e fronteira de efeitos | **Erro como valor no envelope estruturado `{code,message,reproduce,hint?,retryable?}`; nenhum `Result`/`Either` obrigatório** | Teste determinístico e propriedades | Médio: curva de leitura e modelagem de efeitos | Não trata da saída entregue a pessoas | Pureza estreita reduz efeito, mas não autoriza ação | **Incorpora** |
| Procedural | Procedimento e fluxo | Sequência de passos e registros | Compartilhado em estruturas | Arquivo ou chamada de função | Código de retorno; lote agregado em `{processed, failed, errors[]}` | Teste do fluxo com fixtures fixas | Baixo: pouca indireção | Não trata de exclusão na interface | Sem fronteira declarada, não limita efeito | **Condiciona** |
| Programação pura | Expressão referencialmente transparente | Função total, sem efeito observável | Nenhum estado mutável | Tipo da função | Erro como valor no retorno | Igualdade de expressões e testes exatos | Alto quando o sistema tem I/O real | Não trata da experiência de uso | Ausência de efeito é garantia estreita; não define autoridade | **Condiciona** |
| Camadas | Camada horizontal | Apresentação, domínio e dados | Estado na camada de dados | Chamada entre camadas | Erro propagado no fluxo | Teste por camada | Baixo-médio; setas podem apontar para detalhe | Apresentação lida com uso, mas sem contrato de exclusão | Não declara fronteira de confiança | **Condiciona** |
| Clean | Caso de uso e regra de dependência | Interactor, limite, entidade | Estado no núcleo; adaptadores na borda | Porta e interactor | Erro traduzido na fronteira | Teste do caso de uso com fake | Alto: círculos e dependências globais | Não cobre o produto final por si | Não define autoridade por requisição | **Condiciona na forma local** |
| Onion | Domínio no centro | Anéis concêntricos de dependência | Domínio no centro; infra fora | Anel externo depende do interno | Erro propagado para dentro | Teste do domínio | Alto e redundante frente a Clean e Hexagonal | Não trata da saída para pessoas | Não declara autoridade por operação | **Rejeita** |
| CQRS | Modelo de escrita e modelo de leitura | Comando, consulta, projeção | Estado duplicado por modelo | Canal de escrita separado do de leitura | Divergência entre modelos | Contrato da projeção e do comando | Alto: dois modelos, duas provas | Projeção pode servir outro meio se contratada | Dois canais exigem duas autorizações no destino | **Condiciona** |
| Event-driven | Evento, tópico e listener | Fato passado, contrato de evento | Estado eventual entre consumidores | Emissor e consumidor | Duplicação, perda e ordem imprópria | Contrato do evento e teste de idempotência | Alto: rastreabilidade distribuída | Não garante meio de uso alternativo | Mensagem é dado; destino autoriza o efeito | **Condiciona** |
| Monólito modular | Módulo com dono e contrato público | Manifesto, contrato, caso de uso por verbo | Transação única, deploy único | Contrato verificável no mesmo deploy | Erro estruturado com `reproduce` | Teste colocalizado e `repo verify` em segundos | Baixo: unidade cabe na janela | Pergunta de exclusão respondida no contrato e no gerador | Costuras declaradas; menor privilégio por requisição | **Incorpora** |
| Microsserviços | Serviço com deploy independente | Contrato de rede, API versionada | Estado privado por serviço | Rede | Falha parcial e timeout | Teste ponta a ponta e contract test de consumo | Muito alto: runbooks e jurisdições | Cada serviço responde por quem opera e consome | Perímetro por serviço; exige identidade e autorização no destino | **Condiciona** |
| SOA | Serviço orientado a contrato formal | Contrato centralizado, barramento | Estado nos serviços participantes | Barramento e contrato publicado | Falha de contrato ou do barramento | Teste de integração com o barramento | Muito alto: contrato central e governança | Não pergunta por meios de uso | Governança central não é autorização por operação | **Rejeita** |

### 1.1 Vereditos com mecanismo e contraexemplo

| Abordagem | Mecanismo que entra | Contraexemplo que o mecanismo impede | Custo do mecanismo | Sinal de saída |
|---|---|---|---|---|
| DDD-lite | Nome canônico no manifesto, invariante nomeada com dono e teste | Dois casos de uso reimplementam a mesma regra; nenhum teste falha | Um campo de manifesto e um teste por invariante | Invariante sem dono ou sem teste falha `repo verify` |
| Hexagonal-lite | Função injetada no root; config como valor, não serviço | Relógio lido com `now()` dentro do caso de uso; golden muda entre execuções | Uma costura por não-determinismo, orçada | Teste troca a costura e falha se o handler a importa diretamente |
| Funcional | Regra pura, efeito no adaptador, envelope estruturado | Exceção sem `reproduce` força o agente a abrir três arquivos para refazer | Curva de leitura de funções puras | Erro sem `code` e `reproduce` falha o golden do envelope |
| Procedural | Fluxo explícito no caso de uso; lote com `processed`, `failed`, `errors[]` | Lote termina "verde" com trabalho parcial porque uma exceção foi engolida | Um campo de resultado por lote | `--strict` falha quando `failed > 0`; nenhum `except` vira sucesso |
| Monólito modular | Manifesto, fronteira fiscalizada, índice gerado | `use-cases/` importa tabela de outro módulo; contrato some do diff | `repo verify` em segundos e disciplina de dono | `boundary.imports` e `boundary.data` apontam arquivo e linha |
| Microsserviço | ADR ligada ao diff, contrato versionado, runbook nomeado | Extração por estética multiplica jurisdições sem incidente medido | Deploy, e2e distribuído, propósito de dados por serviço | Sem gatilho medido, a extração é rejeitada no gate de decisão |


## 2. Sínteses

### 2.1 O que a tese toma de cada uma

Toda incorporação é condicionada: o mecanismo entra quando um sinal observável o exige, e a ADR
registra gatilho, alternativa descartada, custo e consequência para quem integra, opera e usa.
Linha alguma cria gate de **forma**; várias criam obrigação de **decisão registrada** quando o
gatilho aparece. A decisão sem arquivo no diff falha com código, caminho esperado e gatilho que a
tornou obrigatória.

| Abordagem | O que entra no contrato da tese | Gatilho medível | Custo e quem paga | Alternativa descartada |
|---|---|---|---|---|
| DDD tradicional | Linguagem compartilhada e fronteira explícita convertidas em nome canônico e contrato de módulo | Mesmo termo com dois significados em casos de uso diferentes | Reunião de nomeação e contrato testado; paga o dono do módulo | Modelo rico por dogma: custo de descoberta sem regra nova |
| DDD-lite | Agregado só com invariante nomeada; persistência direta quando não há troca | Invariante que muda em dois casos de uso | Um teste e um dono; paga quem edita a regra | Repositório por agregado: interface sem troca real |
| Hexagonal | Porta moldada pela necessidade do caso de uso, injetada no root, contada no orçamento de costuras; **autorização fica no destino** | Relógio, id, random ou integração com troca/fake/falha | Uma costura, um fake e um teste de troca; paga o dono do módulo | "A aplicação possui a interface" como autoridade: descritor não autoriza efeito |
| ACL | Tradução na fronteira com o mundo | Upstream coage vocabulário local; termo estrangeiro aparece em caso de uso | Um tipo de tradução e teste de contract; paga o integrador | ACL preventiva: custo de tradução sem coerção |
| Orientação a objetos | Identidade e invariante junto ao estado; substituição só com contract test | `isinstance`/`switch` no chamador para escolher comportamento | Um contract test por substituto; paga quem troca a implementação | Hierarquia criada só para abrigar variação |
| Programação funcional | Regra pura, dado imutável, erro no envelope estruturado | Diferença de resultado entre duas execuções com a mesma entrada | Disciplina de pureza no núcleo; paga o autor da regra | `Result`/`Either` obrigatório: outro tipo a ser descoberto sem novo comportamento |
| Procedural | Fluxo explícito no caso de uso, sem acumulador mutável escondido | Lote com falha parcial reportada como sucesso | Campo agregado de erro no contrato; paga o operador do lote | `try/except` amplo que transforma falha em verde |
| Camadas | Separação entre contrato, regra e mundo com setas verificadas | Regra de negócio importa infraestrutura | Gate de fronteira; paga quem edita a regra | Camada prometida sem lógica que falha sem detecção |
| Clean | Caso de uso nomeado por verbo e regra de dependência local ao módulo | Dois casos de uso precisam da mesma regra | Extração local; paga o dono do módulo | Círculos globais e DTO em toda travessia |
| CQRS | Projeção derivada da verdade única; **`ReportingDatabase` ou projeção do dono do dado antes de duplicar modelos** | Leitura com custo ou forma incompatível com a escrita, medida | Projeção derivada primeiro; só com evidência, dois modelos e duas provas | Dois modelos para CRUD: divergência sem benefício observado |
| Event-driven | Evento como contrato declarado, ordem explícita, idempotência por assinatura da trilha | Consumidor real em outro módulo | Emissor, `listeners`, `order`, `event_id`; paga o dono do evento | Coreografia de listeners: fluxo invisível no diff |
| Microsserviços | Contrato versionado, propriedade nomeada, responsabilidade operacional | Escala autônoma, incidente isolado ou residência de dados medida | Runbook, e2e, jurisdição; paga quem extrai e opera | Extração como pré-condição de "arquitetura boa" |
| Monólito modular | Módulo com dono, transação única, fronteira fiscalizada, verificação em segundos | Linha de base: nenhum gatilho necessário | Gate de fronteira e índice gerado; paga o time do módulo | Monólito sem fronteira: dívida que some do diff |
| SOA | Contrato formal e responsabilidade declarada | Contrato publicado com dono e versão | Governança; paga o integrador | Barramento central: decisão distante do módulo |

### 2.2 O que a tese recusa e por quê

Cada recusa nomeia o custo evitado, o contraexemplo que apareceria sem a recusa e a condição de
saída. "Recusa" não significa proibição de discussão: significa que a forma não entra na linha de
base sem evidência nova ligada ao diff.

| Abordagem | Recusa | Mecanismo recusado | Contraexemplo | Custo evitado | Condição de saída da recusa |
|---|---|---|---|---|---|
| DDD | Agregado e repositório por dogma; hierarquia preventiva de objetos de valor | Tática sem regra nomeada | Agente abre vários arquivos para encontrar regra inexistente | Descoberta e tipos sem comportamento | Invariante nomeada, testada e com dono |
| Orientação a objetos | Herança de implementação, `setStrategy()`, estado mutável escondido | Override invisível | Troca de comportamento não aparece no diff nem na trilha; raio de explosão cresce | Voltas de depuração e contrato instável | Substituição com contract test sobre o contrato publicado |
| Programação funcional | Mônada, currying, combinação de alto escalão por forma | Abstração extra sem novo comportamento | Erro deslocado para tempo de execução com mais conceitos a decifrar | Decisão e leitura | Nenhuma: forma não é critério; só entra com sinal medido |
| Programação pura | Pureza total aplicada a I/O, relógio e persistência | Negação das costuras | Teste não determinístico empurrado para fora do contrato | Reprodutibilidade | Costura com troca, fake ou falha real |
| Hexagonal | Porta por adaptador, fake sem dono, telemetria por omissão | Interface sem seam | Porta nova consome descoberta e ninguém sabe quem a troca | Orçamento de costuras | `seam` nomeado: troca, fake determinístico ou falha real; sem seam é erro de schema |
| Clean | Círculos globais, árvore de pastas, injeção por container mágico | Indireção sem ganho | Mudança pequena exige percorrer camadas alheias | Localidade e `ctx` orçado | Extração local com teste colocalizado |
| Onion | Anéis como arquitetura separada | Sobreposição com Clean e Hexagonal | Termo vira cerimônia de layout | Uma convenção a menos | Nenhuma: conceito já coberto por regra de dependência local |
| Camadas | Dependência da regra para infraestrutura | Setas para detalhe | Teste rápido e troca de adaptador impossíveis | Troca testável | Gate de fronteira aponta arquivo e linha |
| CQRS | Dois modelos para CRUD, consistência eventual por padrão | Duplicação de prova | Duas verdades divergem sem benefício observado | Uma verdade, uma prova | `ReportingDatabase` ou projeção derivada insuficiente, com medição e ADR |
| Event-driven | Event store global, coreografia, outbox por padrão | Rastreabilidade distribuída | Listener órfão e evento sem emissor não aparecem no diff | Trilha estreita e ordem declarada | Consumidor real e ordem auditável com ADR |
| Microsserviços | Extração como pré-condição de qualidade | Runbooks e jurisdições | Falha parcial e e2e distribuído sem incidente que justifique | Deploy único, transação única | Gatilho medido e ADR anexada ao diff |
| Monólito modular | Monólito sem fronteira fiscalizada | Convenção oral | Acoplamento cresce sem `boundary.imports`/`boundary.data` | Localidade e verificação em segundos | Gate de fronteira verde |
| SOA | Barramento central e contrato governado de fora | Governança distante | Descoberta local trocada por dependência de comitê | Decisão no diff da mudança | Contrato versionado com dono no módulo |

A regra de recusa é operacional: se remover o mecanismo não muda diff, erro ou custo de contexto,
ele não pertence à linha de base. O teste de remoção está definido em
[05-ciclo-de-decisao.md](05-ciclo-de-decisao.md).

### 2.3 Clássico, modular, microsserviço: custo de descoberta, decisão e verificação

| Dimensão | Monólito clássico (transitório) | Monólito modular (linha de base) | Microsserviço (exceção) |
|---|---|---|---|
| Descoberta | Nenhum dono de contrato: o agente lê o repositório inteiro para achar a regra | Manifesto, nome canônico, `ctx` orçado e índice gerado apontam a unidade | Contrato versionado e catálogo de serviços; cada serviço é outra descoberta |
| Decisão | Implícita, no código e na conversa | Nome canônico, ADR ligada ao diff, root decide a implementação | Decisão distribuída: propriedade, residência e contrato entre times |
| Verificação | Suíte longa, falha sem arquivo e linha acionáveis | `repo verify module=X` em segundos, erro com `reproduce` | Teste ponta a ponta, contrato de consumo e runbook por serviço |
| Quem paga o custo | Quem entra depois no repositório | O dono do módulo, dentro do deploy | Quem extrai e opera, em cada jurisdição |
| Quando sai | Quando a fronteira fiscalizada entra | Quando um gatilho medido de escala, incidente ou residência aparece | Quando o gatilho desaparece ou o custo medido supera o benefício |

O monólito clássico é forma **transitória**: serve como ponto de partida, não como meta. O
monólito modular é a linha de base porque mantém transação única e deploy único com fronteira
fiscalizada. O microsserviço é exceção com ADR ligada ao diff: o gatilho é evidência de escala
independente, propriedade organizacional distinta, isolamento de falha ou exigência de residência
de dados. A ADR registra o gatilho, as alternativas descartadas, o contrato versionado, o custo
operacional assumido e a consequência para quem integra e opera. Sem essa evidência, a extração
aumenta os três custos e transfere para outras pessoas o custo da decisão. Critérios completos em
[16-adocao-e-limites.md](16-adocao-e-limites.md).

| Decisão | Forma canônica | Prova exigida |
|---|---|---|
| Novo módulo | Manifesto, contrato, caso de uso, teste colocalizado, comando de verificação | `repo verify module=X` verde e agente sem memória responde entrada, operação, prova, comando e dono |
| Nova porta | Costura declarada no composition root com `seam` | Troca, fake ou falha real; ADR ligada ao diff |
| Nova camada global | Não existe | Gerador produz a árvore; `gen.only_path` fiscaliza o derivado |
| Extrair serviço | Exceção | ADR com escala, propriedade ou isolamento medidos e contrato versionado |
| Renúncia a meio, idioma ou contexto padrão | Exceção | ADR com população afetada e alternativas descartadas |

A combinação que a tese adota é: DDD-lite dá o vocabulário e a fronteira, Hexagonal-lite dá a
direção das setas e o orçamento de costuras, procedural e funcional dão o corpo do caso de uso,
monólito modular dá a unidade de trabalho, e os dois pilares dão o critério de aceite. O resto é
contexto de decisão, não mecanismo de execução.

---

[07 — Invariante de confiança](07-confianca.md) · [09 — Padrões criacionais](09-padroes-criacionais.md) · [16 — Adoção e limites](16-adocao-e-limites.md)
