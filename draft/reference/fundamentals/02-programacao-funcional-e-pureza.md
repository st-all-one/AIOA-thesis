# 02 — Programação funcional e pureza

## 1. O que as fontes dizem

**Fonte diz** (HaskellWiki, *Functional programming*, revisão de 2025-07-14,
`downloads/haskell-functional-programming-wiki.html`): programação funcional é um estilo que modela
computações como **avaliação de expressões**, em contraste com programação imperativa, composta de
*statements* que alteram **estado global**. Programas funcionais "tipicamente evitam usar estado
mutável". A fonte define ainda:

- funções de **primeira classe** — tratadas como valores, passadas como argumento, retornadas como
  resultado; funções que capturam variáveis locais são *closures*, cujos recursos exigem gestão
  automática de memória;
- **funções de ordem superior** — exemplo literal: `subtractTwoFromList l = map (\x -> x - 2) l`;
  a fonte observa que a maioria dos laços `for` pode ser expressa com `map` ou `fold` e que em OO
  o efeito é simulado com *function objects*, "muito verboso";
- **semântica não estrita** — em Haskell, efeitos colaterais não têm ordem pré-determinada, ficando
  confinados a *actions* ordenadas por interfaces monádicas; a recomendação é escrever parte
  significativa do programa de forma pura e manter código com estado e I/O no mínimo, porque
  código impuro "é mais propenso a erros";
- **dados imutáveis** — em vez de alterar valores existentes, criam-se cópias alteradas; partes
  não alteradas podem ser compartilhadas entre a cópia antiga e a nova, economizando memória;
- **transparência referencial** — computações puras produzem o mesmo valor cada vez que são
  invocadas; isso permite **raciocínio equacional**: se `y = f x` e `g = h y y`, substituir por
  `g = h (f x) (f x)` preserva o resultado, mudando apenas eficiência;
- **paralelismo** — subcomputações de uma computação pura também são transparentes, o que facilita
  executá-las em paralelo;
- **recursão** — forma canônica de iteração, com otimização de chamada de cauda em implementações
  comuns.

**Fonte diz** (Hudak, Peterson e Fasel, *A Gentle Introduction to Haskell: Functions*, 1998,
`downloads/haskell-functions-tutorial.html`): um exemplo literal de função *curried*:

```haskell
add                     :: Integer -> Integer -> Integer
add x y                 =  x + y
```

A aplicação associa à esquerda e a seta de tipo à direita: `add 1` retorna uma nova função
(`inc = add 1`), o que é **aplicação parcial**. O tutorial define `map` por equações:

```haskell
map                     :: (a->b) -> [a] -> [b]
map f  []               =  []
map f (x:xs)            =  f x : map f xs
```

e mostra composição `(.) :: (b->c) -> (a->b) -> (a->c)`, `f . g = \x -> f (g x)`, lambdas,
seções de operadores infixos e não estriteza: `const1 x = 1` dá `1` mesmo para `bot` (expressão
não terminante) ou `1/0`; por isso funções não estritas também são chamadas *lazy*. Isso permite
estruturas infinitas como `ones = 1 : ones` e `numsFrom n = n : numsFrom (n+1)`, das quais se
extrai uma porção finita com `take`.

**Fonte diz** (Hudak, Peterson e Fasel, *Introduction*, 1998,
`downloads/haskell-introduction-tutorial.html`): o objetivo do tutorial é ser um suplemento ao
Haskell Report para quem já conhece outra linguagem; Haskell é uma linguagem "typeful" — tipos são
pervasivos e não podem ser evitados na experiência com a linguagem.

**Fonte diz** (Evans, 2015, *DDD Reference*, "Side-Effect-Free Functions" e "Value Objects",
p. 12 e 21; `downloads/ddd-reference-eric-evans-2015.pdf`): trate Value Objects como imutáveis,
com operações sem efeitos colaterais que não dependem de estado mutável; coloque tanta lógica
quanto possível em funções que retornam resultados sem efeitos observáveis e isole comandos em
operações simples.

**Fonte diz** (Martin, 2012, *Functional Programming for the Object Oriented Programmer*;
`downloads/martin-functional-programming-for-oo-programmer.html`): é uma **resenha** do livro de
Brian Marick, não um tratado de FP. O autor diz que o livro preenche a lacuna entre programadores
OO e a "necessidade crescente de programadores funcionais" e elogia a abordagem didática de
construir um sistema de objetos em Clojure — o que ensina tanto FP "em termos fáceis de entender"
quanto OO. Registramos apenas isso; atribuir a essa fonte uma definição técnica de pureza seria
inventar uma citação.

**Síntese nossa**: o núcleo reivindicado pelas fontes não é "evitar `for`", é **tornar o resultado
de uma computação uma função apenas de suas entradas explícitas**. Isso troca estado implícito por
argumentos e retornos, e é o que viabiliza teste determinístico, recomputação segura e paralelismo
sem coordenação.

## 2. Princípios operacionais

### 2.1 Pureza e transparência referencial

**Fonte diz** (HaskellWiki): pureza significa que a mesma chamada produz o mesmo valor; isso habilita
raciocínio equacional. **Fonte diz** (Evans): funções sem efeitos observáveis tornam composições
previsíveis; sem elas, o chamador precisa entender a implementação e todas as delegações para
antecipar o resultado.

```python
# Síntese nossa — impuro: resultado depende de estado fora dos argumentos
total = 0
def somar_impuro(valor):
    global total
    total += valor
    return total

somar_impuro(10)   # 10
somar_impuro(10)   # 20 — mesma entrada, saída diferente
```

```python
# Síntese nossa — puro: resultados e acumulador explícitos
def somar(total, valor):
    return total + valor

somar(0, 10)       # 10
somar(0, 10)       # 10 — substituível pelo valor, em qualquer contexto
```

**Síntese nossa**: a fronteira de pureza é sempre uma escolha de desenho. O sistema precisa de I/O,
relógio e aleatoriedade; o que as fontes recomendam é **mantê-los fora do cálculo**, não fingir
que não existem.

### 2.2 Imutabilidade

**Fonte diz** (HaskellWiki): estruturas imutáveis permitem compartilhar as partes não alteradas
entre versões antigas e novas. **Fonte diz** (Evans): VOs devem ser imutáveis e sem identidade,
porque atribuir identidade a eles "pode prejudicar o desempenho, acrescentar trabalho analítico e
embaralhar o modelo".

```python
# Síntese nossa — cópia com mudança em vez de mutação
from dataclasses import dataclass, replace

@dataclass(frozen=True)
class Dinheiro:
    valor: int
    moeda: str

def aplicar_desconto(d: Dinheiro, percentual: int) -> Dinheiro:
    return replace(d, valor=d.valor - d.valor * percentual // 100)

original = Dinheiro(1000, "BRL")
descontado = aplicar_desconto(original, 10)
# original continua 1000; descontado é 900
```

**Síntese nossa**: não é necessária uma linguagem funcional para isso — `frozen=True` em Python ou
`record` em Java produzem o mesmo contrato. O que muda é o hábito: **novo valor em vez de alterar
um existente**.

### 2.3 Funções de primeira classe, ordem superior, currying e composição

**Fonte diz** (Haskell tutorial): `add x y = x + y` é curried; `inc = add 1` é aplicação parcial;
`map :: (a->b) -> [a] -> [b]` toma uma função; `(.)` compõe funções. **Fonte diz** (HaskellWiki):
HOFs reduzem repetição e permitem esquemas de iteração personalizados; em OO a simulação é verbosa.

```python
# Síntese nossa — HOF, closure e composição em Python
def mapa(f, itens):
    return [f(x) for x in itens]

def compor(f, g):
    return lambda x: f(g(x))

def desconto_de(percentual):        # closure: captura percentual
    return lambda preco: preco - preco * percentual // 100

dez = desconto_de(10)
precos = mapa(dez, [1000, 2000])                     # [900, 1800]
com_imposto = compor(lambda p: p + p * 10 // 100, dez)
```

**Síntese nossa**: currying não é essencial ao argumento de pureza — é um mecanismo de reutilização.
O que importa para a tese é que funções são **valores transportáveis**, permitindo injetar
política (desconto, validação, formatação) sem criar uma hierarquia de classes.

### 2.4 Não estriteza (lazy evaluation)

**Fonte diz** (Haskell tutorial): funções não estritas não avaliam argumentos de que não precisam;
`const1 bot = 1`. Isso libera o programador de preocupações com ordem de avaliação e permite
estruturas potencialmente infinitas, das quais se extrai uma parte finita com `take`. **Fonte diz**
(HaskellWiki): a semântica não estrita de Haskell promove o subconjunto puro e confina efeitos a
*actions* com ordem especificada por mônadas.

```haskell
-- Transcrição literal do tutorial (Hudak, Peterson e Fasel, 1998, §3.4)
ones                    = 1 : ones
numsFrom n              = n : numsFrom (n+1)
take 5 squares          => [0,1,4,9,16]
```

**Síntese nossa**: em linguagens estritas como Python, a analogia é um iterador/generator — a
construção de valores é adiada até o consumo. Não é a mesma semântica (não há raciocínio equacional
com `bot`), mas captura o benefício prático: **não calcular o que não se usa**. Lazy evaluation
também tem custo: espaço de memória de thunks e dificuldade de prever quando um erro ocorre.

### 2.5 Efeitos na fronteira: funções e comandos

**Fonte diz** (Evans, p. 21): separe rigorosamente *commands* — métodos que modificam estado
observável — em operações simples que não retornam informação de domínio. **Fonte diz**
(HaskellWiki): em Haskell, efeitos ficam confinados a *actions* cuja ordem é especificada por
interfaces monádicas.

```python
# Síntese nossa — núcleo puro, efeito na borda
def calcular_total(itens, desconto):       # puro
    return sum(item.preco for item in itens) - desconto

def confirmar_pedido(repo, relogio, pedido):   # impuro por desenho
    confirmado = pedido.confirmar_em(relogio.agora())  # retorna novo valor
    repo.salvar(confirmado)                            # efeito isolado aqui
```

**Síntese nossa**: a regra prática é "**decida e depois aplique**": calcule com funções puras; no
limite do sistema, aplique o resultado ao mundo (banco, fila, relógio). Isso torna o teste do
cálculo independente de infraestrutura.

## 3. Tradeoffs

| Dimensão | Ganho | Custo / risco |
|---|---|---|
| Pureza | Mesma entrada, mesma saída; substituição por valor (transparência referencial); teste determinístico | Exige passar entrada explícita (relógio, ID, config); efeitos precisam de uma borda desenhada |
| Imutabilidade | Compartilhamento estrutural; ausência de aliasing surpreendente; histórico de valores barato | Cópias e alocação; em linguagens sem compartilhamento, custo de memória |
| HOFs e composição | Menos repetição; política injetável; abstrações declarativas (HaskellWiki) | Indireção pode obscurecer o fluxo; closures capturam recursos e exigem gestão de memória |
| Não estriteza | Não calcular o não usado; estruturas infinitas; menos sensibilidade à ordem | Thunks e espaço; ordem de erro menos previsível; exige disciplina de fronteira para efeitos |
| Recursão | Iteração canônica; cauda otimizada em implementações comuns | Em linguagens sem otimização, risco de estouro de pilha; laços podem ser mais claros |
| Estilo funcional em OO | VOs imutáveis e regras puras dentro do modelo (Evans) | Não elimina a necessidade de modelar identidade, agregados e transações |

**Fonte diz** (HaskellWiki, "Benefits"): programas funcionais costumam ser mais curtos e fáceis de
entender e, como a produtividade em linhas de código é similar entre linguagens, isso se traduz em
mais produtividade. **Síntese nossa**: essa é uma afirmação da fonte sobre linguagens funcionais,
não uma garantia de que rewrite para FP sempre reduz esforço; o custo de migrar uma equipe e uma
base de código não é medido por essa métrica.

## 4. Relação com OO e com procedural

- **Com OO**: Evans usa funções sem efeito colateral *dentro* do modelo de domínio e pede VOs
  imutáveis. Não é substituição da OO: é uma disciplina para as operações. Ver
  [01-orientacao-a-objetos.md](01-orientacao-a-objetos.md).
- **Com procedural**: FP e procedural discordam sobre **estado e ordem**. O procedural usa
  atribuições e sequência; a fonte de Haskell opõe *statements* que mudam estado global à
  avaliação de expressões. Mas os três paradigmas coexistem em sistemas reais: uma pipeline
  procedural chama funções puras para calcular e comandos para persistir. Ver
  [03-programacao-procedural.md](03-programacao-procedural.md).
- **Com a tese AI-first** (síntese nossa): pureza reduz o custo de verificação — um teste de
  função pura não precisa de banco, relógio ou fake de rede. É o mesmo argumento de "contexto e
  verificação" de `04-comparison.md`, aplicado ao nível do código.

## 5. Quando usar

| Cenário | Recomendação (síntese nossa) |
|---|---|
| Regras de cálculo, validação, conversão, precificação | Funções puras + VOs imutáveis — Evans; transparência referencial — HaskellWiki |
| Lógica com muitos casos combináveis | Composição e HOFs para evitar explosão de estados implícitos — HaskellWiki |
| Testes determinísticos e paralelismo | Núcleo puro; I/O, relógio e random na borda — HaskellWiki + Evans |
| Processamento de coleções grandes/infinitas | Iteração preguiçosa/streaming quando aplicável — tutorial Haskell; atenção a thunks |
| Domínio com identidade e ciclo de vida | Manter Entity/Aggregate; usar pureza nas operações, não para negar identidade — Evans |
| Sistema majoritariamente CRUD e orientado a efeitos | Pureza local é suficiente; não impor monadas ou linguagem funcional por dogma |
| Equipe sem experiência funcional | Começar por funções puras e imutabilidade local; HOFs e lazy evaluation depois — inferência nossa a partir da resenha de Martin (2012) sobre a ponte OO→FP |

## 6. Fontes citadas neste documento

| Fonte | URL | Autor | Ano | Licença / direitos | Acesso |
|---|---|---|---|---|---|
| *Functional programming* (HaskellWiki, `oldid=67436`) | https://wiki.haskell.org/index.php?title=Functional_programming&oldid=67436 | HaskellWiki (autoria coletiva) | Revisão 2025-07-14 | "simple permissive license" no rodapé da página | 2026-12-11 |
| *A Gentle Introduction to Haskell: Functions* | https://www.haskell.org/tutorial/functions.html | Paul Hudak, John Peterson, Joseph Fasel | 1998 (Haskell 98) | Sem aviso de licença no HTML consultado | 2026-12-11 |
| *A Gentle Introduction to Haskell: Introduction* | https://www.haskell.org/tutorial/intro.html | Paul Hudak, John Peterson, Joseph Fasel | 1998 (Haskell 98) | Sem aviso de licença no HTML consultado | 2026-12-11 |
| *Domain-Driven Design Reference* | https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf | Eric Evans | 2015 | CC BY 4.0 International (declarado no PDF) | 2026-12-11 |
| *Functional Programming for the Object Oriented Programmer* | http://blog.cleancoder.com/uncle-bob/2012/08/24/functional-programming-for-the-object-oriented-programmer.html | Robert C. Martin | 2012 | Sem aviso de licença no HTML consultado | 2026-12-11 |

Arquivos locais: `downloads/haskell-functional-programming-wiki.html`,
`downloads/haskell-functions-tutorial.html`, `downloads/haskell-introduction-tutorial.html`,
`downloads/ddd-reference-eric-evans-2015.pdf`,
`downloads/martin-functional-programming-for-oo-programmer.html`. Os blocos Haskell marcados como
"transcrição literal" são do tutorial; todo o código Python é **síntese nossa**.
