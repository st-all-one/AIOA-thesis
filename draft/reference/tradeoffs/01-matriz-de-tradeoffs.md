# Matriz de tradeoffs

Esta matriz compara abordagens pelo **custo que elas deslocam**, não por uma ordem de “melhor”.
Toda escolha paga em algum lugar: modelo, indireção, ceremony, latência, contexto ou verificação.

## Paradigmas e estilos de código

| Abordagem | Ganha | Paga | Melhor quando | Pior quando |
|---|---|---|---|---|
| Procedural | Fluxo explícito, baixa indireção, simplicidade | Estado compartilhado e regras espalhadas crescem mal | Scripts, pipelines lineares, transformações curtas | Domínio com invariantes que precisam sobreviver a muitos pontos de chamada |
| Orientação a objetos | Identidade, encapsulamento, invariantes perto do estado | Hierarquias e mutação oculta podem aumentar raio de explosão | Entidades com ciclo de vida e regras ricas | DTOs, operações puras, modelos anêmicos por hábito |
| Funcional | Composição, teste determinístico, paralelismo | Curva de aprendizado, custo de modelar estado e efeitos | Transformações, regras puras, streams, concorrência | Sistema dominado por I/O imperativo sem abstração de efeitos |
| DDD tático | Linguagem ubíqua, invariantes explícitas, modelo rico | Exige modelagem real e conhecimento do domínio | Domínio complexo e de longo prazo | CRUD simples ou domínio instável |
| Data-driven | Regras como dados, mudança sem recompilar, metadados legíveis | DSL mal limitada vira linguagem acidental; erro em runtime | Tabelas de decisão, catálogos, roteamento, configuração declarativa | Regras que exigem depuração rica ou dependências complexas |

## Arquiteturas

| Arquitetura | Ganha | Paga | Melhor quando | Pior quando |
|---|---|---|---|---|
| Camadas clássicas | Separação familiar de apresentação, domínio e dados | Setas podem apontar para detalhes; domínio acoplado a infra | Sistemas pequenos e equipe iniciante | Domínio rico que precisa de testes rápidos e troca de adaptadores |
| Hexagonal | Núcleo isolado, portas testáveis, troca de tecnologia | Explosão de interfaces e fakes se não houver orçamento de portas | Costuras reais: relógio, id, pagamento, storage externo | CRUD estável sem troca nem fake |
| Clean | Dependency rule explícita, camadas concêntricas, casos de uso nomeados | Muitos arquivos e camadas; localidade prejudicada | Sistemas de longa duração com equipe disciplinada | Mudanças frequentes e pequenas, agentes com janela limitada |
| Onion | Domínio no centro, infra fora, testes do núcleo | Sobreposição com Clean/Hexagonal sem ganho adicional claro | Aplicações de negócio com domínio predominante | Projetos onde o termo vira cerimônia de pastas |
| CQRS | Modelos de leitura otimizados, escala e evolução separadas | Duplicação, consistência eventual, mais código | Leitura e escrita com necessidades muito distintas | CRUD simples e consistência forte obrigatória |
| Event sourcing | Histórico completo, replay, auditoria, projeções | Versionamento de eventos, complexidade de consulta e reconstrução | Domínio com histórico valioso e regras temporais | Estado mutável simples sem necessidade de auditoria |
| Event-driven | Desacoplamento temporal entre produtores e consumidores | Rastreabilidade e depuração distribuídas; duplicação de eventos | Integração entre contextos e reações a fatos | Transações síncronas curtas com exigência de causalidade imediata |
| Monólito modular | Transação única, deploy único, fronteiras internas, verificação rápida | Disciplina de fronteira precisa ser ativamente fiscalizada | Padrão recomendado para a tese AI-first | Necessidade real de escala/propriedade/isolamento de falha por serviço |
| Microsserviços | Propriedade independente, escala e isolamento de falha | Rede, versão de contrato, observabilidade, contexto distribuído | Organizações com domínios grandes e fronteiras estáveis | Times pequenos, domínio instável, baixa automação |

## Eixo decisório da tese AI-first

A tese local não pergunta apenas “qual arquitetura é correta?”, mas **qual torna o próximo passo
correto mais barato de descobrir, executar e provar**.

| Custos da tese | O que reduz | O que aumenta se mal aplicado |
|---|---|---|
| Descoberta | Localidade, nome canônico, índice, manifesto, contrato | Muitas camadas, muitas pastas,Many interfaces sem dono |
| Decisão | Caminho de ouro, exemplos, ADR curto, regras negativas claras | Múltiplas arquiteturas convivendo sem critério de escolha |
| Verificação | Teste por módulo, gate de fronteira, fake determinístico, snapshot | Event sourcing e CQRS sem projeção testável; portas sem fake nomeado |

## Regra de conversão

Uma prática só entra na tese como invariante quando passa por quatro passos:

1. **Sinal observável** — o problema aparece em diff, teste, manifesto ou saída de comando.
2. **Gate barato** — a checagem roda em segundos no módulo afetado.
3. **Erro acionável** — a falha diz arquivo, linha, código e próxima ação.
4. **Medida antes/depois** — sem medição, o gate pode ficar verde sem melhorar o agente.

Se remover o gate não muda o resultado do agente, ele é cerimônia.
