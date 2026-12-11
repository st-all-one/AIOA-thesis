# 01 — Orientação a objetos

## 1. O que a fonte diz: objetivo e sintoma

**Fonte diz** (Martin, 2000, *Design Principles and Design Patterns*, p. 1-4; `downloads/solid-martin-2000.pdf`):
o projeto de software "apodrece" quando requisitos mudam de formas não antecipadas e as alterações
introduzem dependências novas e não planejadas. Os quatro sintomas nomeados são rigidez (*rigidity*),
fragilidade (*fragility*), imobilidade (*immobility*) e viscosidade (*viscosity*); o texto também descreve a pressão por um projeto de redesenho. A resposta do autor
é *gerenciar dependências* criando "firewalls" pelos quais as dependências não se propagam. A
seção sobre princípios de classes OO recomenda OCP, LSP, DIP e ISP como mecanismos para esse fim.

**Fonte diz** (Evans, 2015, *DDD Reference*, "Pattern Language Overview" e capítulo II;
`downloads/ddd-reference-eric-evans-2015.pdf`): DDD é uma abordagem para software complexo que (1)
foca no domínio central, (2) explora modelos em colaboração criativa entre especialistas de domínio
e de software e (3) fala uma linguagem ubíqua dentro de um contexto delimitado explicitamente. Os
"building blocks" — Entity, Value Object, Domain Event, Service, Module, Aggregate, Repository e
Factory — são padrões do modelo, não apenas convenientes técnicos.

**Fonte diz** (Fowler, 2003, *Anemic Domain Model*; `downloads/fowler-anemic-domain-model.html`): o
sintoma do modelo anênico é haver objetos nomeados como os substantivos do domínio, com relações
ricas, mas "quase nenhum comportamento" — "little more than bags of getters and setters". A lógica
fica em serviços que leem e atualizam esses objetos. Para Fowler isso é "procedural style design"
e incorre "todos os custos de um modelo de domínio sem obter nenhum de seus benefícios". Ele
reconhece, porém, que um *Service Layer* fino sobre um modelo rico é uma arquitetura legítima; o
problema é esvaziar o modelo de comportamento, não ter serviços.

**Síntese nossa**: OO, aqui, não é "usar classes". É uma forma de decidir **onde uma regra vive** e
**para onde apontam as setas de dependência**. A unidade de organização é a responsabilidade; a
unidade de risco é a dependência que atravessa uma fronteira.

## 2. Princípios operacionais

### 2.1 OCP — aberto para extensão, fechado para modificação

**Fonte diz** (Martin, 2000, p. 5-8): "A module should be open for extension but closed for
modification". O exemplo é um `LogOn` com corrente de `if/else` sobre um enum de modens: todo
novo modem exige editar a função e recompilar os modens. A versão depende apenas da interface
`Modem`; novos modens são adicionados sem tocar no código existente. O autor também mostra
polimorfismo estático por templates como alternativa e observa que mesmo conformidade parcial ao
OCP já melhora a estrutura, pois "se você não precisa mudar código que funciona, não vai quebrá-lo".

**Síntese nossa**: OCP é uma aposta sobre **qual eixo vai variar**. Aplicado a tudo, vira hierarquia
de interfaces para mudanças que nunca ocorrem; aplicado ao eixo real de variação, reduz diff.

```python
# Síntese nossa — eixo de variação: política de desconto
def total(pedido, desconto):            # fechado para modificação
    return sum(item.preco for item in pedido.itens) - desconto(pedido)

def desconto_regular(pedido):
    return 0

def desconto_fidelidade(pedido):        # extensão: nova função, mesmo chamador
    return 5 if pedido.cliente.pontos > 100 else 0
```

### 2.2 LSP — substituibilidade

**Fonte diz** (Martin, 2000, p. 9-12): "Subclasses should be substitutable for their base
classes". O exemplo canônico é Círculo/Elipse: embora matematicamente um círculo seja uma elipse
com focos coincidentes, `Circle::SetFoci` ignora o segundo foco e viola a pós-condição implícita
de `Ellipse`. O autor reformula via contrato: a subclasse não deve ter pré-condições mais fortes
nem pós-condições mais fracas — "expect no more and provide no less" — e mostra que a violação de
LSP é uma violação latente de OCP, porque o cliente passa a precisar de `if/else` com `typeid`.

**Síntese nossa**: LSP é o teste que impede que "é um" na linguagem natural vire "pode ser usado
como" no código. Quando a substituição exige `isinstance`/`switch` no chamador, a abstração está
errada — ou o chamador é o lugar errado para a decisão.

```python
# Síntese nossa — violação de LSP
class Retangulo:
    def area(self): return self.largura * self.altura

class Quadrado(Retangulo):
    def __init__(self, lado): self.largura = self.altura = lado
    @property
    def largura(self): return self._lado
    @largura.setter
    def largura(self, v): self._lado = v; self._altura = v   # muda altura também

def area_com_lados(r):
    r.largura, r.altura = 3, 4
    return r.area()        # 9 para Quadrado, 12 para Retangulo

# Correção: não herdar; usar tipo de valor imutável quando só importam os atributos
```

### 2.3 DIP — depender de abstrações

**Fonte diz** (Martin, 2000, p. 13-14): "Depend upon Abstractions. Do not depend upon
concretions". O autor descreve a arquitetura procedural como setas do módulo de alto nível para
detalhes concretos, e a OO como setas apontando para abstrações, com os detalhes também
dependendo delas. Justificativa: "concrete things change a lot, abstract things change much less
frequently". Registra ressalvas: a regra é "draconiana" e há exceções — bibliotecas concretas e
estáveis como `string.h` não injetam volatilidade —; além disso, a criação de instâncias
necessariamente toca uma classe concreta, daí o padrão *Abstract Factory*.

**Síntese nossa**: DIP não é "crie uma interface para toda dependência". É uma decisão sobre
**volatilidade e substituição**: abstraia o que muda, o que se troca ou o que precisa de um fake
determinístico. Dependência concreta estável e sem substituto é apenas uma dependência.

```python
# Síntese nossa — abstração apenas na costura que muda
class Relogio:
    def agora(self): ...

class RelogioSistema(Relogio):
    def agora(self): return datetime.now()

class RelogioFixo(Relogio):
    def __init__(self, t): self.t = t
    def agora(self): return self.t

def emitir(cobranca, relogio):          # não chama datetime.now() diretamente
    return {**cobranca, "emitida_em": relogio.agora()}
```

### 2.4 ISP — segregação de interfaces

**Fonte diz** (Martin, 2000, p. 15-16): "Many client specific interfaces are better than one
general purpose interface". Em vez de uma classe com todos os métodos que todos os clientes
precisam, criam-se interfaces específicas por **tipo de cliente**, implementadas pela classe.
A ressalva do autor: não é uma interface por cliente individual — isso criaria dependência
instável da classe em relação a cada cliente; clientes com necessidades iguais podem compartilhar
métodos em interfaces distintas.

**Síntese nossa**: ISP é DIP aplicado ao *tamanho* da abstração. Interface grande demais força o
cliente a conhecer responsabilidades que não usa e a reagir a mudanças alheias.

```python
# Síntese nossa — dois clientes, duas interfaces pequenas
class Leitura:
    def ler(self, chave): ...

class Escrita:
    def salvar(self, chave, valor): ...

class ConfigArquivo(Leitura, Escrita):
    def ler(self, chave): ...
    def salvar(self, chave, valor): ...
```

### 2.5 SRP — responsabilidade única

**Atenção à fonte**: o PDF `solid-martin-2000.pdf` consultado **não contém uma seção intitulada
_Single Responsibility Principle_**; o capítulo começa em OCP. O princípio é amplamente atribuído
a Martin, mas **não pode ser citado como dito por essa fonte**. A formulação clássica — "uma classe
deve ter apenas um motivo para mudar" — é registrada aqui como **síntese nossa / conhecimento
corrente**, não como citação do PDF.

**Síntese nossa**: na prática deste dossiê, SRP é uma heurística de coesão: se uma classe muda por
dois motivos distintos (regra de negócio e formatação de saída, por exemplo), divida-a. A
orientação de Evans sobre módulos reforça o mesmo ponto sem usar o nome SRP: "escolha módulos que
contenham um conjunto coeso de conceitos" e cuja nomes façam parte da linguagem ubíqua.

## 3. Modelo rico, modelo anênico e serviços

### 3.1 O que Evans diz sobre os building blocks

| Padrão | Definição atribuída à fonte (Evans, 2015) | Contrapartida prática |
|---|---|---|
| Entity | Objeto distinguido por **identidade**, não por atributos; a classe deve ser simples e focada em continuidade e ciclo de vida | ID explícito; não confundir com "tabela" |
| Value Object | Importam apenas atributos e lógica; tratá-lo como **imutável**, operações sem efeitos colaterais, sem identidade | Ideal para regras puras (moeda, intervalo, CEP) |
| Domain Event | Algo que aconteceu e interessa a especialistas; geralmente imutável, com timestamp e identidade das entidades envolvidas | Registro de fato do domínio, não log técnico |
| Service | Operação modelada como interface autônoma quando o processo não é responsabilidade natural de uma entity ou VO; contrato e nome na linguagem ubíqua | Casos de uso e processos que não "pertencem" a um objeto |
| Module | Parte do modelo, com nome que entra na linguagem ubíqua; alta coesão de conceitos e baixo acoplamento | Fronteira de contexto e de descoberta |
| Aggregate | Entidades e VOs agrupadas com fronteira; apenas a **raiz** é referenciada de fora; invariantes aplicadas pela raiz; mesma fronteira governa transação e distribuição | Unidade de consistência; não sinônimo de tabela |
| Repository | "A service that can provide the illusion of an in-memory collection" de agregados; só para raízes que precisam de acesso global; esconde tecnologia de consulta | Porta de persistência **quando há acesso global real** |
| Factory | Transfere a criação de agregado/VO complexo para objeto separado, preservando invariantes e encapsulamento | Construtor quando a montagem é simples; factory quando não é |

**Fonte diz** (Evans, 2015, "Layered Architecture", p. 10): isole a expressão do modelo de domínio
e a lógica de negócio, eliminando dependências de infraestrutura, UI e lógica de aplicação que não
seja negócio; o domínio fica concentrado em uma camada para poder evoluir rico e claro.

**Fonte diz** (Evans, 2015, "Side-Effect-Free Functions", p. 21): coloque tanta lógica quanto
possível em funções que retornam resultados sem efeitos colaterais observáveis; separe
rigorosamente comandos (que modificam estado observável) em operações simples que não retornam
informação de domínio; mova lógica complexa para VOs quando houver conceito que caiba nessa
responsabilidade.

### 3.2 O que Fowler diz sobre anemia

**Fonte diz** (Fowler, 2003): colocar comportamento nos objetos de domínio **não** contradiz o
separação em camadas; a lógica que pertence ao objeto é lógica de domínio — validação, cálculo,
regras de negócio —, enquanto persistência e apresentação ficam fora. "Quanto mais comportamento
você encontrar nos serviços, mais provável que esteja se roubando dos benefícios de um modelo de
domínio." Ele cita Evans sobre a camada de aplicação ser fina: coordena tarefas e delega aos
objetos de domínio; não contém regras de negócio nem estado da situação de negócio.

### 3.3 Exemplo: da forma anênica ao modelo rico

```python
# Síntese nossa — forma anênica: objeto só carrega dados, serviço faz tudo
class PedidoAnemico:
    def __init__(self, itens): self.itens = itens; self.status = "rascunho"

class PedidoService:
    def confirmar(self, pedido):
        if not pedido.itens:
            raise ValueError("pedido vazio")
        pedido.status = "confirmado"
```

```python
# Síntese nossa — modelo rico: invariante e transição vivem na raiz
@dataclass(frozen=True)
class Item:
    sku: str
    preco: int                      # Value Object imutável

class Pedido:                       # Entity / raiz de agregado
    def __init__(self, itens):
        if not itens:
            raise ValueError("pedido vazio")   # invariante na raiz
        self.itens = tuple(itens)
        self.status = "rascunho"

    def confirmar(self):            # comando simples; não retorna dado de domínio
        if self.status != "rascunho":
            raise ValueError("transição inválida")
        self.status = "confirmado"

    def total(self):                # função sem efeito colateral
        return sum(i.preco for i in self.itens)
```

**Síntese nossa — leitura do exemplo**: a versão rica não é "mais OO" por dogma; ela torna a
invariante impossível de burlar via `PedidoService`. Fowler diria que a versão anênica paga o custo
de mapear objetos sem colher a organização de lógica complexa. Evans diria que `total()` é uma
função sem efeitos colaterais e `confirmar()` é um comando simples — exatamente a separação que o
padrão recomenda.

## 4. Tradeoffs

| Dimensão | Ganho | Custo / risco |
|---|---|---|
| Encapsulamento (OO) | Invariante centralizada; chamador não precisa conhecer detalhe | Acesso controlado pode virar cerimônia (`getter`/`setter`) se não houver regra real |
| Polimorfismo (OCP/DIP) | Nova variante sem editar o chamador | Mais tipos, mais indireção; abstração prematura para mudança que nunca acontece |
| LSP | Contratos substituíveis; cliente sem `typeid` | Herança mal modelada só é detectada quando um cliente aparece (Martin, p. 12) |
| Modelo rico (Evans/Fowler) | Regras de domínio localizadas e testáveis | Exige modelagem; inadequado quando o domínio é CRUD simples (Fowler: "Domain Models aren't always the best tool") |
| Aggregate/Repository | Consistência e fronteira de transação explícitas | Agregado grande demais gera contenção; repository para tudo gera portas sem benefício |
| Service Layer fino | Coordenação legível, domínio preservado | Se engordar, vira modelo anênico com outro nome (Fowler, 2003) |

**Síntese nossa**: o erro característico não é escolher OO, é pagar o custo estrutural sem o
benefício correspondente — classes sem comportamento (anemia), interfaces sem variação (DIP
cerimonial), hierarquias sem substituibilidade (LSP quebrado).

## 5. Relação com FP e com procedural

- **Com FP**: Evans pede explicitamente funções sem efeitos colaterais e VOs imutáveis dentro de
  um modelo OO. OO e FP não são antípodas aqui: OO decide *onde* a regra mora; FP decide *como* a
  regra é computada. Ver [02-programacao-funcional-e-pureza.md](02-programacao-funcional-e-pureza.md).
- **Com procedural**: Fowler chama o modelo anênico de "procedural style design"; Martin descreve
  a arquitetura procedural como setas para detalhes concretos. Procedural não é "errado" — é a
  forma natural de um fluxo curto e estável —, mas perde as vantagens do modelo quando a lógica
  cresce. Ver [03-programacao-procedural.md](03-programacao-procedural.md).

## 6. Quando usar

| Cenário | Recomendação (síntese nossa, ancorada nas fontes) |
|---|---|
| Domínio complexo, regras e invariantes nomeadas por especialistas | Modelo rico + DDD tático (Entity/VO/Aggregate) — Evans; evitar anemia — Fowler |
| Regras mudam por eixo previsível (novo tipo de pagamento, novo canal) | OCP + DIP na costura que varia — Martin |
| Vários clientes com necessidades distintas do mesmo serviço | ISP por tipo de cliente, não por cliente individual — Martin |
| Polimorfismo tentador por semelhança conceitual ("círculo é elipse") | Aplicar LSP antes de herdar: pré-condições não mais fortes, pós-condições não mais fracas — Martin |
| CRUD simples e estável, sem invariantes ricas | Objeto de dados + procedimento direto; não pagar custo de agregado/repository — Fowler admite que modelos de domínio não são sempre a melhor ferramenta |
| Persistência trocável ou fake necessário | Repository/porta na raiz que realmente precisa de acesso global — Evans + DIP |
| Arquitetura para agentes | Preferir classes com comportamento e nomes estáveis: reduz decisões sobre onde colocar a regra (síntese nossa, em diálogo com a tese AI-first) |

## 7. Fontes citadas neste documento

| Fonte | URL | Autor | Ano | Licença / direitos | Acesso |
|---|---|---|---|---|---|
| *Design Principles and Design Patterns* | http://objectmentor.com/resources/articles/Principles_and_Patterns.pdf | Robert C. Martin | 2000 | © 2000 Robert C. Martin. Todos os direitos reservados | 2026-12-11 |
| *Domain-Driven Design Reference: Definitions and Pattern Summaries* | https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf | Eric Evans | 2015 | CC BY 4.0 International (declarado no PDF) | 2026-12-11 |
| *Anemic Domain Model* | https://martinfowler.com/bliki/AnemicDomainModel.html | Martin Fowler | 2003 (25 nov) | © Martin Fowler; sem licença de reuso declarada na página | 2026-12-11 |

Arquivos locais: `downloads/solid-martin-2000.pdf`, `downloads/ddd-reference-eric-evans-2015.pdf`,
`downloads/fowler-anemic-domain-model.html`. Extração: `pdftotext -layout` e `html2text` em
2026-12-11. Todos os exemplos de código são **síntese nossa**, não transcrição das fontes, exceto
as descrições de `LogOn`/modem e Círculo/Elipse, que são paráfrases explícitas de Martin.
