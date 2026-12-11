# 04 — Comparação com DDD, Hexagonal e variantes

Este documento situa a proposta frente às arquiteturas com as quais ela mais conversa. A tese
central: **DDD, Hexagonal, AI-first e Design Universal não competem — respondem a perguntas
diferentes**. A quarta pergunta, “quem é excluído por esta decisão, nesta camada?”, não é
subordinada às outras três.

## 1. Quatro perguntas diferentes

| Arquitetura | Pergunta principal | Unidade central |
|---|---|---|
| DDD tradicional | Qual é o modelo do domínio e onde ele acaba? | Bounded context / agregado |
| Hexagonal | Como o núcleo fala com o mundo sem depender dele? | Porta e adaptador |
| DDD-lite | Como manter fronteiras físicas com menos cerimônia? | Módulo e contrato |
| Hexagonal-lite | Quais portas realmente valem o custo? | Orçamento de portas |
| **AI-first** | Como minimizar descoberta, decisão e verificação? | Unidade de trabalho autocontida |
| **Design Universal** | Quem é excluído em cada camada? | Produto gerado universal por construção |

DDD sem fronteira física pode virar modelo rico espalhado. Hexagonal sem DDD pode virar portas em
torno de um CRUD anêmico. AI-first sem contrato vira só “pasta organizada”. AI-first sem desenho
universal vira um produto correto que ninguém consegue usar plenamente. As quatro se completam.

## 2. Quadro comparativo

| Dimensão | DDD tradicional | Hexagonal | DDD-lite | Hexagonal-lite | AI-first | Universal por construção |
|---|---|---|---|---|---|---|
| Foco | Modelo de domínio | Inversão de dependência | Modularidade física | Costuras reais | Contexto e verificação | Quem fica de fora |
| Unidade | Agregado/contexto | Porta | Módulo | Caso de uso + porta | Pacote de contexto | Camada + população |
| Modelo | Entidades, VOs, agregados | Qualquer | ORM + DTOs | Qualquer | Tipos explícitos, invariantes quando necessário | `SemanticNode` no dado com significado |
| Repositório | Central | Porta de saída | Geralmente ausente | Só se houver troca real | Só se houver troca real | Sem impacto direto |
| Portas | Domínio/application | Todas as bordas | Cross-módulo + services | Só costuras com custo | Só costuras com custo + contrato público | Nome da porta legível sem contexto oculto |
| Integração | Context map, ACL | Portas registradas | Portas/registries no Core | Contrato do dono | Manifesto + contrato + índice | Mesmo token do banco ao rótulo |
| Documentação | Modelo ubíqua + ADRs | Contratos | `MODULE.md` + ADRs | Contratos curtos | Metadados + receitas + ADRs | Texto direto, multilíngue quando necessário |
| Teste | Domínio puro | Core com fakes | Integrado ao framework | Core com fakes | Nomeado por comportamento, rápido, por módulo | Comportamento de uso e meios equivalentes |
| Ferramenta chave | Modelagem | DI/container | AST gate | Contract test | `ctx` + índice + loop rápido | Pergunta de exclusão no contrato |
| Alcance do produto | Não trata | Não trata | Não trata | Não trata | Indireto | Universal em cada camada |
| Risco | Overengineering | Interface explosion | Erosão interna | Portas demais | Documentação virar ruído | Checklist em vez de construção |

## 3. AI-first frente a DDD tradicional

**Compatível:**

- bounded context vira módulo com dono e token;
- linguagem ubíqua vira nome canônico compreensível sem histórico compartilhado, incluindo quem usa
  o produto, não só o especialista de domínio;
- contratos de contexto viram o papel de contrato do módulo (`api/` é hospedagem opcional);
- eventos de domínio continuam úteis como sinais de integração;
- ADRs preservam decisões e evitam reabertura.

**Deliberadamente diferente:**

| DDD tradicional | AI-first |
|---|---|
| Agregado é a unidade de consistência | Transação + constraint + caso de uso; agregado só quando a invariante pede |
| Domínio livre de framework | Framework permitido no núcleo; portas apenas para o que muda |
| Repositório por agregado | Persistência direta quando não há costura real |
| Modelo rico é o centro | Contrato e contexto são o centro |
| Testes puros do domínio são o ideal | Testes rápidos e determinísticos são o contrato operacional |

O AI-first não nega DDD tático: ele o torna **opcional e local**.

## 4. AI-first frente a Hexagonal

Hexagonal é o complemento estrutural mais natural, mas com uma ressalva: **portas custam contexto**.

| Dependência | Porta? | Motivo |
|---|---|---|
| Relógio, id, random | Sim | Não determinismo, teste |
| Storage, mail, HTTP externo | Só com ADR ligada ao diff | Troca, fake ou falha reais |
| SSO, pagamento, assinatura | Só com ADR ligada ao diff | Política externa, segurança, troca/fake/falha |
| Fila/cache | Só com ADR ligada ao diff | Só se comportamento variar ou fake for necessário |
| ORM do próprio módulo | Não, por padrão | É o modelo interno; porta só com múltiplos stores |
| View/UI | Produto final, não detalhe de entrega | O que é entregue a pessoas carrega requisitos de uso no contrato |
| Config | Não | Injete o valor, não o serviço |
| Telemetria/audit | Só com ADR ligada ao diff | Saída com troca, fake ou falha reais |

Frase canônica: **relógio/id e costura intermodular são portas; persistência e telemetria só com
ADR ligada ao diff**. O nome da porta é parte da superfície pública e deve ser entendido por quem
integra sem contexto oculto.

## 5. AI-first frente a Clean Architecture

O AI-first prefere fronteira por **módulo**, não por camada global; camadas dentro do módulo apenas
onde reduzem ambiguidade; contrato público antes de pureza absoluta. Clean Architecture continua
útil como vocabulário para “dependency rule”, mas não como layout de repositório quando o objetivo
é minimização de contexto.

## 6. AI-first e microsserviços

Microsserviços aumentam descoberta, superfície de falha, custo de verificação ponta a ponta e
contexto necessário. Aumentam também o que operadores e SREs precisam observar: mais runbooks, mais
alertas, mais jurisdições — camada de infraestrutura do Pilar 2. A extração de um serviço deve ser
consequência de escala, domínio ou propriedade organizacional, nunca pré-condição para “arquitetura
boa”. Detalhes em [07-modular-monolith-path.md](07-modular-monolith-path.md).

## 7. Quando escolher cada um

| Cenário | Escolha |
|---|---|
| Domínio complexo, equipe experiente, longo prazo | DDD tradicional + Hexagonal |
| Bounded contexts ricos, mas seletivos | DDD-lite + portas em costuras reais |
| Muitos agentes/humanos trabalhando em paralelo | AI-first com módulos e contratos |
| CRUD simples e estável | Arquitetura modular simples; sem portas extras |
| Tarefa de IA com verificação fraca | Adicionar gates antes de aumentar autonomia |
| Sistema distribuído obrigatório | Contratos explícitos + índice, aceitando custo maior de contexto |
| Produto usado em diversidade / com tecnologia assistiva | AI-first + universal por construção; pergunta de exclusão no contrato, na CLI e na UI |

## 8. Síntese final

| Filosofia | Agrega | Não agrega |
|---|---|---|
| DDD | Modelo, linguagem, fronteira de domínio | Baixo custo de contexto |
| Hexagonal | Isolamento da borda, testabilidade | Mapa de descoberta |
| DDD-lite | Localidade e composição modulares | Pureza de domínio |
| Hexagonal-lite | Costuras escolhidas por custo | Receitas e verificação rápida |
| **AI-first** | Descoberta, decisão e verificação com pouco contexto | Substituto de modelagem ou de segurança |
| **Design Universal** | Pergunta sobre quem fica de fora, respondida na construção | Selo obtido no fim do pipeline |

A combinação recomendada:

> **DDD-lite dá o mapa; Hexagonal-lite dá a direção das setas; AI-first dá o pacote de contexto e o
> loop de prova; Design Universal dá a pergunta sobre quem fica de fora — respondida na construção,
> não no relatório.**

## 9. Da comparação à política executável

Fonte única da taxonomia A/B/C: `06` §3; da linha de base: `18` §6. Comparação é contexto de decisão
humana e fica fora do `ctx`. Nenhuma linha destas tabelas vira gate de forma. **Universal não é
“disciplina” desta coluna**: é propriedade do resultado gerado e entra no contrato e no gerador.

| Gatilho | Decisão permitida | Prova exigida |
|---|---|---|
| Nova porta ou export público | Sim, se troca ou fake for real | ADR ligado ao diff |
| Novo módulo | Sim | Manifesto + contrato + teste + comando |
| Nova camada global | Não | Árvore canônica gerada (`gen.only_path`) |
| Extrair serviço | Só com evidência | ADR ligado ao diff + escala, propriedade, contrato versionado |
| Domínio rico | Só com invariante | Invariante nomeada e testada |
| Renúncia a meio/idioma/contexto padrão | Só como exceção | ADR com população afetada e alternativas descartadas |

Frase revisada: **DDD decide o que é estável; Hexagonal decide onde fica a seta; AI-first exige que
a decisão seja detectável no diff; Design Universal exige que a decisão seja utilizável por quem
fica de fora — e pergunta quem é antes de fechar o diff.**

## 10. Recomendação de forma: monólito modular

O monólito modular mantém transação única e um único deploy, e entrega ao agente localidade,
contrato sem rede, fronteira checada e verificação em segundos. Também reduz o que operadores e SREs
precisam observar. Monólito clássico é MVP transitório; microserviço é exceção com evidência de
escala, propriedade ou isolamento de falha. Detalhes em
[07-modular-monolith-path.md](07-modular-monolith-path.md).
