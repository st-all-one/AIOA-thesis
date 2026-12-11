# 03 — Programação procedural

## 1. O que as fontes dizem

**Fonte diz** (HaskellWiki, *Functional programming*,
`downloads/haskell-functional-programming-wiki.html`): programação imperativa — da qual o estilo
procedural é uma forma corrente — é aquela em que programas são compostos de *statements* que
alteram **estado global** quando executados; a programação funcional, em contraste, avalia
expressões e tipicamente evita estado mutável. A mesma página observa que muitos laços `for` podem
ser reescritos com `map`/`fold`, ou seja, que a iteração explícita é um dos marcadores do estilo.

**Fonte diz** (Martin, 2000, *Design Principles and Design Patterns*, p. 13-14, Figuras 2-17 e
2-18; `downloads/solid-martin-2000.pdf`): projetos procedurais exibem uma estrutura de
dependência que "começa no topo e aponta para baixo, em direção aos detalhes": módulos de alto
nível dependem de módulos de nível inferior, que dependem de outros ainda mais baixos. O autor
chama essa estrutura de "intrinsecamente fraca" (*intrinsically weak*), porque as políticas de alto
nível não deveriam depender dos detalhes que as implementam. A alternativa OO inverte as setas
para abstrações — o DIP.

**Fonte diz** (Fowler, 2003, *Anemic Domain Model*; `downloads/fowler-anemic-domain-model.html`):
quando toda a lógica é extraída dos objetos de domínio para serviços, "você basicamente acaba com
*Transaction Scripts* e perde as vantagens que um modelo de domínio pode trazer". Fowler também
afirma, na mesma página, que modelos de domínio "nem sempre são a melhor ferramenta" — portanto o
termo *Transaction Script* é usado por ele como descrição de uma forma de organizar lógica, não
apenas como insulto.

**Fonte diz** (Evans, 2015, *DDD Reference*, "Declarative Design", p. 24;
`downloads/ddd-reference-eric-evans-2015.pdf`): "não pode haver garantias reais em software
procedural" — como exemplo, código pode produzir efeitos colaterais adicionais não explicitamente
excluídos por uma asserção. Mesmo um projeto bem orientado a modelo ainda escreve procedimentos
para produzir o efeito das interações conceituais, e boa parte do tempo vai para *boilerplate*.
Evans acrescenta que os padrões *Intention-Revealing Interfaces*, *Side-Effect-Free Functions* e
*Assertions* melhoram a situação, mas não dão rigor formal a programas OO convencionais.

**Fonte diz** (Evans, 2015, "Side-Effect-Free Functions", p. 21): comandos — métodos que resultam em
modificação de estado observável — devem ser separados rigorosamente em operações simples que não
retornam informação de domínio. É uma forma de **limitar** o procedural, não de eliminá-lo.

**Síntese nossa**: procedural é o paradigma de **fluxo explícito**: o programa é descrito como
"faça A, depois B, depois C", com variáveis que guardam o estado intermediário. Isso é bom quando o
fluxo é curto, a ordem é informação relevante e não há várias regras concorrentes disputando o mesmo
estado. Quando a lógica cresce, os dois problemas nomeados pelas fontes aparecem juntos:
efeitos implícitos (Evans) e dependências de alto nível para detalhes (Martin).

## 2. Princípios operacionais

### 2.1 Sequenciamento e estado explícito

```python
# Síntese nossa — script transacional: ordem e estado são o algoritmo
def confirmar_pedido(pedido_id, repo, relogio, mail):
    pedido = repo.buscar(pedido_id)
    if not pedido.itens:
        raise ValueError("pedido vazio")
    if pedido.status != "rascunho":
        raise ValueError("transição inválida")
    pedido.status = "confirmado"
    pedido.confirmado_em = relogio.agora()
    repo.salvar(pedido)
    mail.enviar(pedido.cliente.email, "Pedido confirmado")
```

**Síntese nossa**: a vantagem é a legibilidade linear — um leitor vê o fluxo inteiro sem perseguir
delegações. O custo aparece quando um segundo caso de uso (estorno, reenvio, cancelamento) precisa
das mesmas regras: ou duplica as condições, ou extrai funções que passam a operar sobre o mesmo
objeto mutável, recriando o modelo anênico descrito por Fowler.

### 2.2 Procedimentos como decomposição

```python
# Síntese nossa — decomposição procedural: passos nomeados, estado compartilhado
def processar_lote(linhas, repo):
    erros = []
    for linha in linhas:                       # iteração explícita
        try:
            pedido = parsear(linha)
            validar(pedido)
            repo.salvar(pedido)
        except ValueError as exc:
            erros.append((linha, str(exc)))    # estado acumulado
    return erros
```

**Síntese nossa**: aqui a decomposição reduz repetição, mas `erros` é estado mutável compartilhado
pelas iterações. A alternativa funcional seria retornar `(sucessos, erros)` de cada passo e
compor; a alternativa OO faria de `processar_lote` um serviço sobre um objeto de domínio com
invariantes. Procedural é a opção razoável enquanto o lote é simples e a ordem dos efeitos é o
próprio requisito.

### 2.3 Acoplamento de dependências

**Fonte diz** (Martin, p. 13): "todo módulo de alto nível depende de módulos de nível inferior" é a
estrutura procedural típica. **Síntese nossa**: isso aparece quando a regra de negócio chama
diretamente `datetime.now()`, `requests.post()` ou `conn.execute()`. O fluxo fica curto para
escrever, mas caro para testar: o teste precisa do mundo real ou de um monkeypatch.

```python
# Síntese nossa — dependência direta (acoplamento para baixo)
def emitir(cobranca):
    agora = datetime.now()                     # detalhe concreto na política
    gravar_no_banco(cobranca, agora)           # detalhe concreto na política
```

```python
# Síntese nossa — mesma sequência, com as costuras injetadas
def emitir(cobranca, relogio, repo):
    agora = relogio.agora()
    repo.salvar(cobranca.com_emissao(agora))
```

**Síntese nossa**: note que a segunda versão ainda é procedural — a sequência continua explícita —;
mudou apenas a direção das dependências, o que é o ponto de Martin (DIP) aplicado sem adotar OO.

### 2.4 Efeitos e asserções

**Fonte diz** (Evans, p. 24): asserções não protegem contra efeitos colaterais não declarados; o
autor recomenda tornar efeitos conhecidos e manter operações com efeito simples (p. 21).

**Síntese nossa**: em código procedural, a maneira barata de tornar efeitos verificáveis é
**nomeá-los e limitá-los**: uma função que salva não calcula; uma função que calcula não salva.
Quando isso é respeitado, um script transacional vira uma camada de coordenação fina sobre funções
puras — exatamente a separação que Evans pede entre funções e comandos.

```python
# Síntese nossa — coordenação procedural sobre núcleo puro
class Pedido:
    def __init__(self, itens):
        if not itens:
            raise ValueError("pedido vazio")    # invariante verificável
        self.itens = tuple(itens)
        self.status = "rascunho"

    def total(self):
        return sum(i.preco for i in self.itens) # sem efeito

def registrar_total(repo, pedido):              # comando simples
    repo.salvar_total(pedido.total())
```

## 3. Tradeoffs

| Dimensão | Ganho | Custo / risco |
|---|---|---|
| Fluxo linear | Fácil de ler de cima para baixo; bom para scripts e pipelines curtos | Espalha regras quando vários casos de uso repetem as mesmas condições (Fowler: deriva para Transaction Script) |
| Estado mutável | Natural para acumuladores, iterative updates e adaptadores de I/O | Efeitos não declarados; verificação exige rastrear execução (Evans, p. 24) |
| Procedimentos | Decomposição simples, sem hierarquias ou interfaces | Parâmetros e estado compartilhado crescem; "argument hopping" |
| Dependências diretas | Menos indireção, menos arquivos | Política depende de detalhe; teste fica lento e não determinístico (Martin, DIP) |
| Baixo custo inicial | Rápido de escrever e de entender para CRUD | Migration tardia para modelo rico é caro quando a lógica já está em vários scripts |
| Boilerplate | Nenhuma cerimônia de modelo | Repetição de validação e persistência em cada caso de uso (Evans, "Declarative Design") |

## 4. Relação com OO e com FP

| Eixo | Procedural | OO | FP |
|---|---|---|---|
| Unidade | Passo/procedimento | Objeto com responsabilidade e identidade | Expressão/função |
| Estado | Variáveis e estruturas mutáveis pelo fluxo | Encapsulado no objeto; invariantes na raiz | Imutável por padrão; estado explícito em argumentos |
| Ordem | Explícita e central | Distribuída entre colaboradores | Ilimitada onde a computação é pura; *actions* ordenam efeitos |
| dependências | Política → detalhes (Martin) | Setas para abstrações (DIP) | Entradas e saídas explícitas |
| Melhor uso | Fluxo curto, efeitos na borda | Identidade, regras e fronteiras ricas | Cálculo determinístico e composável |

**Síntese nossa**: os três não se excluem. Um caso de uso procedural pode chamar `pedido.total()`
(puro, estilo FP) sobre um `Pedido` (OO) e terminar em `repo.salvar()` (efeito). A tese AI-first
explora exatamente essa mistura: contrato e localidade para descoberta, funções puras para
verificação, procedimento curto para execução.

## 5. Quando usar

| Cenário | Recomendação (síntese nossa) |
|---|---|
| Script de migração, CLI de um comando, pipeline linear e estável | Procedural direto: ordem é o requisito; não há modelo a manter |
| CRUD simples, sem invariantes que cruzam casos de uso | Script transacional com validação explícita; Fowler admite que modelo de domínio não é sempre a melhor ferramenta |
| Casos de uso que repetem as mesmas regras | Extrair funções puras e, se houver identidade/invariante, migrar para modelo rico (OO) antes que a duplicação se espalhe |
| Código com efeitos externos (banco, rede, relógio) | Manter o fluxo procedural, mas injetar as costuras para teste determinístico (DIP) |
| Necessidade de paralelismo ou raciocínio equacional | Mover cálculo para funções puras (FP); deixar o procedimento só coordenar |
| Domínio complexo com linguagem ubíqua e agregados | Procedural apenas como camada de aplicação fina; regras no domínio (Evans/Fowler) |
| Sistema com muitos agentes editando | Contrato e comandos nomeados por comportamento; evitar estado global implícito (síntese nossa, em diálogo com a tese AI-first) |

## 6. Fontes citadas neste documento

| Fonte | URL | Autor | Ano | Licença / direitos | Acesso |
|---|---|---|---|---|---|
| *Functional programming* (HaskellWiki, `oldid=67436`) | https://wiki.haskell.org/index.php?title=Functional_programming&oldid=67436 | HaskellWiki (autoria coletiva) | Revisão 2025-07-14 | "simple permissive license" no rodapé da página | 2026-12-11 |
| *Design Principles and Design Patterns* | http://objectmentor.com/resources/articles/Principles_and_Patterns.pdf | Robert C. Martin | 2000 | © 2000 Robert C. Martin. Todos os direitos reservados | 2026-12-11 |
| *Anemic Domain Model* | https://martinfowler.com/bliki/AnemicDomainModel.html | Martin Fowler | 2003 (25 nov) | © Martin Fowler; sem licença de reuso declarada na página | 2026-12-11 |
| *Domain-Driven Design Reference* | https://www.domainlanguage.com/wp-content/uploads/2016/05/DDD_Reference_2015-03.pdf | Eric Evans | 2015 | CC BY 4.0 International (declarado no PDF) | 2026-12-11 |

Arquivos locais: `downloads/haskell-functional-programming-wiki.html`,
`downloads/solid-martin-2000.pdf`, `downloads/fowler-anemic-domain-model.html`,
`downloads/ddd-reference-eric-evans-2015.pdf`. Todo o código é **síntese nossa**; nenhum trecho
foi transcrito das fontes. As expressões entre aspas atribuídas são paráfrases ou citações curtas
das páginas e seções indicadas.
