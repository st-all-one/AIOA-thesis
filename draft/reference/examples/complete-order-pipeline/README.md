# Exemplo completo: pipeline de pedidos

Implementação executável que integra, em um único domínio pequeno, as ideias sintetizadas nas
pastas `fundamentals/`, `architectural-styles/` e `tradeoffs/`:

- **DDD tático**: value objects, entidade, agregado, invariantes, eventos de domínio, repositório;
- **Hexagonal**: portas (`Protocol`), adaptadores concretos e composition root;
- **CQRS**: casos de uso de escrita e um modelo de leitura separado (`OrderReadModel`);
- **Programação funcional/pura**: regras sem efeito, valores imutáveis, tempo e id injetados;
- **AI-first**: módulo autocontido, comando de verificação curto e falhas determinísticas.

## Árvore

```
complete-order-pipeline/
├── README.md
├── src/order_pipeline/
│   ├── __init__.py
│   ├── domain.py         # regras puras, sem I/O
│   ├── ports.py          # contratos das costuras reais
│   ├── application.py    # casos de uso + modelo de leitura
│   ├── adapters.py       # implementações concretas e fakes
│   ├── bootstrap.py      # composition root
│   └── main.py           # demonstração executável
└── tests/test_pipeline.py
```

## Execução

Da raiz deste diretório:

```bash
PYTHONPATH=src python3 -m order_pipeline.main
PYTHONPATH=src python3 -m unittest discover -s tests -v
```

Saída esperada da demonstração (determinística):

```text
seed=ORD-0001 total=28.50 BRL
placed=ORD-0002 status=draft events=0
confirmed=ORD-0002 status=paid txn=txn-ORD-0002-001 events=2
shipped=ORD-0002 events=1
read_model={'id': 'ORD-0002', 'status': 'shipped', 'total': '12.00', 'tracking_code': 'TRK-998877'}
paid_rows=0
payment_failure=pagamento recusado pelo provedor
status_after_failure=draft
```

## Fluxo

```mermaid
flowchart LR
  CMD["PlaceOrder / ConfirmOrder<br/>casos de uso"] --> DOM["Order<br/>agregado puro"]
  DOM --> EVT["DomainEvent<br/>dado imutável"]
  EVT --> SINK["PrintEventSink<br/>adaptador de saída"]
  SINK --> READ["OrderReadModel<br/>modelo de leitura"]
  CMD --> PORTS["Portas: repositório, clock, id, pagamento"]
  PORTS --> ADAPTERS["Adaptadores concretos"]
  BOOT["bootstrap.build_app()"] --> CMD
  BOOT --> ADAPTERS
```

## Contratos das portas

| Porta | Por que existe | Implementação no exemplo |
|---|---|---|
| `IdGenerator` | Elimina aleatoriedade e permite golden files | `DeterministicIds` |
| `Clock` | Nenhum `now()` escondido no domínio | `FixedClock` |
| `OrderRepository` | I/O e troca de persistência | `InMemoryOrderRepository` |
| `PaymentGateway` | Política/provedor externo e caminho de falha | `FakePaymentGateway` |
| `EventSink` | Entrega de eventos ao modelo de leitura | `PrintEventSink` |

## O que os testes provam

1. `Money` é value object: igualdade por valor e rejeição de valor negativo.
2. `Order` rejeita `ship` antes de `paid` (invariante do agregado).
3. `place → confirm → ship` atualiza o `OrderReadModel` com `status`, `total` e `tracking_code`.
4. Falha de pagamento não deixa pedido confirmado e não emite evento.
5. `Clock` injetado produce os mesmos `occurred_at` em todos os eventos.

## Tradeoffs aceitos

- Persistência em memória: mantém o exemplo sem dependências externas; trocá-la exige apenas um
  novo adaptador de `OrderRepository`.
- `PrintEventSink` não imprime de fato: ele entrega eventos ao assinante inscrito; o nome enfatiza
  que a saída é uma costura explícita, não lógica de domínio.
- Um único bounded context: não há tradução entre contextos nem consistência eventual entre
  serviços; isso está fora do escopo do exemplo.

A leitura conceitual dos mapeamentos está em [`../01-leitura-cruzada-ddd.md`](../01-leitura-cruzada-ddd.md).
