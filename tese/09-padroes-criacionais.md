# 09 — Padrões criacionais

A criação entra na tese quando aparece no diff, tem dono, valida antes do efeito e não esconde
relógio, identidade ou aleatoriedade. Nenhum padrão entra por elegância. A forma canônica é o
**builder possuído pelo composition root** quando há ordem, invariantes ou várias representações
derivadas; para comando simples de poucos campos, uma **fábrica + root** basta e o dono continua
sendo o composition root.

A decisão é medível por cinco critérios aplicados a cada mecanismo abaixo:

| Critério | Sinal observável | Como se mede |
|---|---|---|
| Explicitidade | Quem cria o quê aparece no diff | `git diff` mostra construtor, parâmetros e ponto de validação |
| Determinismo | Relógio, id e random vêm de portas injetadas | Duas execuções com a mesma entrada produzem golden idêntico |
| Isolamento | Teste de um agente não interfere em outro | Suite paralela roda sem estado global compartilhado |
| Descoberta | Tipos que o agente abre para entender a variação | Contagem de arquivos/tipos no caminho até a escolha |
| Verificação | Ponto nomeado de validação antes do efeito | `build()`/`seal()` emite erro estruturado antes de I/O |

## 1. Matriz dos padrões

Cada linha traz gatilho medido, custo pago, mecanismo no contrato, contraexemplo, consequência,
comando de prova e condição de saída. "Quando paga" é gatilho; "quando sai" é a remoção com teste.

| Padrão | Intenção | Gatilho medido | Custo pago | Mecanismo canônico | Contraexemplo | Consequência sem o mecanismo | Comando de prova | Quando sai |
|---|---|---|---|---|---|---|---|---|
| Factory Method | Pedir um produto sem conhecer a classe concreta | Duas implementações reais da mesma porta, escolha única no root | Um tipo de função e um teste de troca | Função injetada no root: config → implementação da porta; hooks de framework confinados ao entrypoint | Hierarquia de criadores para um único produto | Cada variante adiciona tipo e override para descobrir; escolha some do diff | `repo test module=X --grep troca` troca a implementação e falha se o caso de uso a importa | Variante única estável: a função vira chamada direta no root |
| Fábrica + root (caso simples) | Construir valor de poucos campos sem cerimônia de builder | Objeto com 2–4 campos, sem ordem e sem invariante de construção | Nenhum estado de builder; validação no construtor puro | Função de construção no composition root que valida e devolve valor imutável | Builder encadeável para quatro campos | Cerimônia de passos nomeados sem informação nova no diff | `repo test module=X --grep construct` e golden do valor construído | Surge ordem, invariante ou segunda representação: migrar para builder |
| Builder root-owned | Acumular passos nomeados e produzir objeto válido em um ponto de verificação | Ordem, invariante entre campos ou várias representações derivadas | Builder criado no root; `build()` valida schema e congela o resultado | Passos nomeados, relógio/id/random injetados, `build()` com erro estruturado, resultado imutável | Validação apenas na última linha deixa combinação impossível passar até o I/O | Estado inválido cruza a fronteira; efeito externo acontece antes do erro | `repo test module=X --grep build` prova `BILLING_EMPTY_ITEMS` antes de I/O e `Object.isFrozen` no resultado | Objeto volta a ser registro simples: substituir por fábrica + root |
| Singleton como porta única | Garantir uma instância compartilhada sem acesso global | Registro, adaptador ou política que deve ser o mesmo em todas as operações do módulo | Uma instância no root e um teste de isolamento | Instância possuída pelo root, injetada por porta; nenhum `Instance()`, `getInstance()` ou registro global | `ClockSingleton.instance()` chamado pelo cliente | Ordem de inicialização implícita e testes que interferem entre si | `repo test --parallel` com fakes distintos; nenhum estado global aparece no golden | Unicidade não é requisito: cada operação recebe a dependência |
| Prototype como dado | Reutilizar configuração montada sem herdar estado mutável | Template estável do qual várias construções partem com id e relógio próprios | Template gerado e imutável; provenição em metadado | Dado imutável copiado explicitamente na construção; nenhum `clone()` de objeto com estado oculto | `clone()` raso compartilha lista mutável entre duas operações | Estado de uma operação vaza para outra; diff não mostra a origem do template | `repo verify module=X` confere `gen.only_path` e hash do template no golden | Template vira regra com referência normativa: vira AST em [12-construcao-como-ast.md](12-construcao-como-ast.md) |
| Abstract Factory como perfil | Manter família de adaptadores coerente trocada de uma vez | Família real e estável com contrato testado e troca conjunta observada | Perfil de dados + teste de contrato; interface só com ADR | Perfil de dados no root; nenhuma árvore de classes no caso de uso | Família especulativa de dois adaptadores que mudam em ritmos diferentes | Interface nova sem troca real consome descoberta e orçamento de costuras | `repo test module=X --grep profile` troca o perfil inteiro e falha se um adaptador ficar de fora | Troca conjunta desaparece: perfis viram duas funções injetadas |

## 2. Regras de composição

| Regra | Mecanismo | Contraexemplo | Consequência | Comando de prova |
|---|---|---|---|---|
| O root é o único ponto que conhece implementações concretas | `resolve`/`new` restritos ao composition root | Handler chama `new Clock()` internamente | Relógio real entra no teste; golden muda entre execuções | `repo verify module=X` aponta arquivo e linha do construtor |
| `build()` é o limite de validação | Schema validado antes de I/O, erro `{code,message,reproduce,hint?,retryable?}` | Lista vazia aceita e cobrança emitida antes do erro | Efeito consequente sem volta; erro sem `reproduce` custa voltas | `repo test module=X --grep build` com fake que falha se chamado |
| Determinismo é injetado | Relógio, id e aleatoriedade são portas com `seam` de troca/fake/falha | `now()` no construtor | Replay diverge e golden fica instável | Duas execuções com `repo replay` produzem a mesma assinatura |
| Gerador produz a forma derivada | `gen.only_path` fiscaliza builders, fakes e índice | Builder escrito à mão divergente do manifesto | Segunda convenção a ser descoberta | `repo verify module=X` falha em `gen.only_path` |
| Contrato separa público e interno | Caso de uso recebe colaboradores prontos | Objeto interno exportado vira autoridade por estar no repositório | Investidor de implementação vira contrato sem ADR | `repo verify module=X` confere papel de contrato no manifesto |

A composição canônica para casos com regra é: template de dados imutável → builder possuído pelo
root → `build()` validado → instância injetada no caso de uso → AST ou valor. Para casos simples, a
sequência reduz a fábrica + root → validação → valor. Quando o produto da construção precisa de
explicação, auditoria ou várias saídas, o valor vira dado estruturado em
[12-construcao-como-ast.md](12-construcao-como-ast.md).

## 3. O que não entra

| Forma recusada | Falha observada | Substituto | Como se prova |
|---|---|---|---|
| `getInstance()` e registro global mutável | Estado oculto, ordem de init implícita, testes que interferem | Instância única possuída pelo root e injetada | Suite paralela com fakes distintos |
| Hierarquia de criadores em caso de uso | Cada variante adiciona tipo e ponto de override | Função injetada e registro de funções | `repo verify` conta tipos no caminho da escolha |
| `clone()` de objeto mutável | Cópia com estado compartilhado e sem proveniência | Template de dados imutável gerado | Golden do template inclui hash e origem |
| Builder sem validação no `build()` | Estado inválido avança até o I/O | Schema validado no limite de construção | Fake de I/O falha se chamado com entrada inválida |
| Fábrica por adaptador | Interface sem troca real consome contexto | Perfil de dados no root com orçamento de costuras | Teste de remoção: remover a interface não muda o resultado |
| Builder para comando simples | Cerimônia sem informação nova no diff | Fábrica + root | Contagem de tipos e voltas antes/depois |

A forma estrutural que preserva o produto dessa construção está em
[10-padroes-estruturais.md](10-padroes-estruturais.md); os detalhes de erro, portas e golden, em
[14-implementacao.md](14-implementacao.md).

---

[08 — Comparação](08-comparacao.md) · [10 — Padrões estruturais](10-padroes-estruturais.md) · [14 — Implementação](14-implementacao.md)
