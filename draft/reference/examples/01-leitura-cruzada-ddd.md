# Leitura cruzada: DDD no exemplo completo

Esta nota mostra onde cada conceito do DDD aparece no exemplo, sem transformar a implementação em
dogma. O objetivo é ligar a teoria ao código executável.

| Conceito | Fonte | Onde no exemplo | O que está demonstrado |
|---|---|---|---|
| Linguagem ubíqua | Evans, *DDD Reference* (2015) | `domain.py`: `Order`, `OrderLine`, `ShippingAddress`, `OrderStatus`, `OrderConfirmed`, `OrderPaid`, `OrderShipped` | O mesmo vocabulário aparece em regras, eventos, projeção e testes. |
| Value object | Evans, *DDD Reference* (2015) | `Money`, `Quantity`, `ShippingAddress` com `@dataclass(frozen=True)` | Igualdade por valor, imutabilidade, invariantes no `__post_init__`. |
| Entidade e identidade | Evans, *DDD Reference* (2015) | `Order.id: OrderId` | Identidade distingue pedidos com conteúdo igual; repositório usa `OrderId`. |
| Agregado e raiz | Evans, *DDD Reference* (2015) | `Order` com `lines` e transições `confirm`, `mark_paid`, `reject`, `ship` | Raiz protege as transições; nenhum adaptador altera `status` diretamente. |
| Invariante | Evans, *DDD Reference* (2015) | `_require(...)` em `domain.py`; `tests/test_pipeline.py` | Regras nomeadas e testadas, inclusive transição inválida. |
| Serviço de aplicação / caso de uso | Evans (2015); Vernon, preview cap. 4 | `application.py`: `PlaceOrder`, `ConfirmOrder`, `RejectOrder`, `ShipOrder` | Orquestração sem regra de domínio escondida e sem adaptador concreto. |
| Repositório | Evans, *DDD Reference* (2015) | `ports.OrderRepository`, `adapters.InMemoryOrderRepository` | Contrato na porta, implementação na borda, sem ORM no núcleo. |
| Evento de domínio | Evans (2015); Fowler (2005) | `DomainEvent`, `pull_events`, `PrintEventSink` | Fato imutável com tempo injetado, publicado após a mudança. |
| Bounded context | Evans, *DDD Reference* (2015) | Pacote `order_pipeline` como um contexto de pedidos | Fronteira explícita do pacote; o exemplo não mistura catálogo, estoque ou faturação. |
| Anti-corruption layer / tradução | Evans, *DDD Reference* (2015) | `application.PlaceOrder.__call__` converte entradas externas em `OrderLine` | Dados da chamada não viram conceitos do domínio sem conversão. |
| Domain model anêmico (anti-padrão) | Fowler, *Anemic Domain Model* (2003) | Regras em `Order`, não em `ConfirmOrder` | Caso de uso orquestra; entidade decide. |

## Limites deliberados do exemplo

- Não implementa Event Sourcing completo: eventos alimentam uma projeção em memória, mas a fonte
  de verdade do estado é o repositório de agregados.
- Não separa bancos de leitura/escrita: CQRS aqui é separação de **modelos**, não de infraestrutura.
- Não cria portas para tudo: não há porta para `ShippingAddress`, para configuracao simples nem
  para a projeção em memória.
- Não usa microsserviços: tudo roda em um único processo, com fronteiras internas.

Esses limites são decisões de projeto, não esquecimento. Eles mantêm o exemplo pequeno o bastante
para caber em uma janela de contexto e verificável em milissegundos.
