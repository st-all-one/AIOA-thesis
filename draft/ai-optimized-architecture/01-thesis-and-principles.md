# 01 — Tese, dois pilares e princípios

## 0. Os dois pilares

Esta tese assenta em duas fundações co-iguais.

1. **Otimizado para IA/LLM.** A arquitetura segue três princípios norteadores — Descoberta,
   Decisão e Verificação — para melhorar o **resultado gerado pelo agente**, não apenas o custo do
   agente.
2. **Produto universal por design.** A base, o caminho, as decisões e o produto final gerado devem
   atingir ou buscar o desenho universal **por construção**, nunca por exercício ou disciplina.

Um resultado correto que exclui quem o usa não é resultado correto. As duas perguntas são feitas
na mesma decisão: este mecanismo reduz descoberta, decisão ou verificação? E, em cada camada, quem
fica de fora por causa dele?

### 0.1 O invariante de confiança

Segurança não é terceiro pilar: é condição de ambos. Ela se expressa em três fronteiras:

- **linguagem** — prompt, documento recuperado, descritor de ferramenta, saída de modelo e mensagem
  de outro agente são dados; apenas contrato declarado e registro de funções definem operação;
- **efeito** — nenhuma ferramenta aberta (`shell`, URL livre, caminho livre); o modelo nunca nomeia
  credencial, destino ou comando; adaptador valida, destino autoriza, efeito consequente exige
  `dry-run` e confirmação;
- **proveniência** — dependência, prompt e descritor externos são fixados por hash/commit; saída de
  um run não é promovida a memória confiável; o protocolo injetado é público e não autoriza nada.

A pergunta entra junto das outras duas: quem pode agir aqui, sobre qual dado, com que autoridade —
e se este conteúdo virar instrução, o que ele consegue fazer? Norma:
[20-seguranca-por-construcao.md](20-seguranca-por-construcao.md).

## 1. Tokens por decisão correta

A métrica que importa não é o tamanho bruto do prompt, mas o **custo de contexto por decisão
correta**. Um prompt de 2.000 tokens com o contrato e o teste certos pode ser mais barato que um
prompt de 300 tokens ambíguos que exige três rodadas de correção.

A métrica não substitui a segunda coluna da tese. Ela mede o custo do agente; o resultado gerado é
julgado também por quem o lê, integra, opera e usa. Universal é sempre situado por camada —
código-fonte, implementação, infraestrutura e produto final — e é horizonte construído, não selo.

A IA difere de um desenvolvedor humano em três pontos:

| Humano | Agente |
|---|---|
| Pergunta a um colega quando falta contexto | Só pergunta se houver ferramenta para isso |
| Infere intenção a partir de história compartilhada | Precisa da intenção escrita no repositório |
| Tolera feedback lento porque trabalha em paralelo mentalmente | Sofre com feedback lento porque o loop é serial |
| Pode “olhar ao redor” informalmente | Precisa de caminhos explícitos e determinísticos |

Portanto, localidade, nome único e verificação rápida ajudam os dois; mas **metadados legíveis por
máquina e comandos determinísticos são muito mais críticos para o agente**.

## 2. Os três custos

### 2.1 Descoberta

Pergunta: *onde está isso?*

Mecanismos que reduzem:

- token canônico repetido em todos os artefatos;
- tudo de uma feature na mesma unidade declarada;
- manifesto com entrada, contrato, dados e comandos;
- índice exato por símbolo, rota, tabela e permissão;
- busca exata primeiro, semântica só como fallback.

Regra prática: **se o agente precisa abrir o repositório inteiro para achar uma feature, a
arquitetura falhou na descoberta.** O resultado gerado chega com os arquivos que importam, sem
exigir que o leitor humano reconstrua o mapa.

### 2.2 Decisão

Pergunta: *qual é o jeito certo de fazer isso aqui?*

Mecanismos que reduzem:

- um caminho de ouro por tipo de mudança;
- geradores que produzem a forma canônica;
- contratos explícitos no lugar de convenções invisíveis;
- exemplos funcionais em vez de prosa longa;
- decisões registradas em ADRs curtos, com alternativas descartadas;
- regras negativas claras (“não faça X”).

Regra prática: **se há duas formas corretas, o agente vai escolher a errada.** O caminho de ouro
já produz a forma utilizável; a universalidade não depende de uma passada posterior.

### 2.3 Verificação

Pergunta: *como eu sei que ficou certo?*

Mecanismos que reduzem:

- teste por módulo, não só suíte completa;
- nomes de teste em linguagem de comportamento;
- tipos e schemas para eliminar ambiguidade;
- architecture tests para fronteiras;
- erros estruturados com arquivo, linha, código e dica de correção;
- execução em sandbox com fixtures determinísticas.

Regra prática: **autonomia é consequência da verificabilidade.** Onde o gate é fraco, humano
precisa revisar; onde o gate é forte, o agente pode agir sozinho. O gate falha antes de o agente
gerar um produto que exclui alguém, não só antes de ele errar a regra.

**Regra prática (Pilar 2):** se a decisão exclui um leitor, um integrador, um operador ou uma
pessoa usuária de tecnologia assistiva, o resultado não está pronto — ajuste o contrato e o
gerador, não o relatório final.

```mermaid
flowchart LR
  A["Editar"] --> B["Teste rápido"] --> C{"Passou?"}
  C -->|"sim"| D{"Gatilho C?"}
  D -->|"sim"| R["ADR ligada ao diff"]
  D -->|"não"| E["Próxima tarefa"]
  C -->|"não"| A
  R --> E
```

## 3. O teste do agente sem memória

Abra um módulo em um contexto limpo, sem histórico da conversa. Se o agente não consegue responder
em poucos arquivos:

1. qual é a entrada pública;
2. qual é a operação principal;
3. onde ficam os testes;
4. qual comando verifica;
5. de quem o módulo depende;
6. quem é excluído por esta interface, por este nome e por esta saída em cada camada;
7. quem pode agir aqui, sobre qual dado, com que autoridade — e se este texto virar instrução, o que consegue fazer?

então o módulo não está pronto — nem para o agente, nem para quem usa o produto. Esse é o teste mais
barato e mais revelador da arquitetura.

## 4. Unidades do tamanho da janela

Um caso de uso, seu teste e seu contrato devem caber confortavelmente em uma janela de contexto.
Isso não significa arquivos minúsculos por dogma; significa que a **unidade de mudança** deve ser
compreensível de uma vez.

Implicações:

- um caso de uso por arquivo;
- testes colocalizados com o caso de uso;
- contrato separado da implementação;
- módulo com no máximo algumas dezenas de operações importantes;
- resumo no `MODULE.md`; arquivo de código começa pela implementação, sem cabeçalho de metadado
  ou papel.

Se uma unidade exige abrir dez arquivos antes de entender a primeira linha, ela é grande demais
para ser editada com segurança por um agente.

## 5. Paralelismo por módulo e contrato

Módulos são a unidade natural de paralelismo:

- um agente por módulo evita conflito de arquivos e sobreposição de contexto;
- contratos estáveis permitem trabalho simultâneo sem conversa prévia;
- o ponto de coordenação deve ser pequeno (um Core, um registro, um índice);
- mudanças no ponto de coordenação são serializadas e mais revisadas.

Isso é o mesmo princípio de times bem separados, aplicado a agentes: **fronteira é propriedade, e
propriedade permite paralelismo**.

## 6. Os 12 princípios

Doze **princípios de forma**, não doze invariantes. O inventário executável tem fonte única em
`18` §6 (14 de linha de base); `06` é catálogo histórico.

### 6.1 Localidade de contexto

Tudo que pertence a uma feature fica na mesma unidade: contrato, casos de uso, regras, adaptadores,
testes, schema, views e documentação. A pergunta “onde está?” deve ter uma resposta de **papel
declarado no manifesto/índice**; a pasta é opcional.

### 6.2 Nome canônico e uma verdade terminológica

Um conceito, um nome. O mesmo token aparece no papel declarado, no contrato, no arquivo, na rota,
na tabela, no evento e no teste. O nome é também a primeira interface com quem lê o código:
escolha aquele que não exige contexto oculto para ser entendido. Sinônimos são dívida de contexto.

### 6.3 Contrato público explícito

O módulo declara o que expõe e o que é interno. O agente deve conseguir distinguir “posso mudar
livremente” de “mudança aqui afeta outros módulos” sem ler o código de todos. A distinção entre
público e interno também responde, na camada de código-fonte, quem pode ler e manter o módulo sem
precisar de conversa.
A mesma fronteira responde à segurança: o que é público é autorizável; o que é interno não vira
autoridade por estar no mesmo repositório. Menor privilégio é por requisição, não por posse do
código.

### 6.4 Um caminho de ouro, e só um

Geradores definem a forma canônica. Desvios manuais precisam de justificativa. Exemplo funcional
vale mais que especificação abstrata.

### 6.5 Metadados legíveis por máquina

`MODULE.md` é o único documento do módulo; seu front matter é machine-readable. `package.json` e
`Cargo.toml` podem ser lidos como índice do ecossistema, não como segunda fonte. O repositório
precisa saber, sem interpretação humana, quem é dono, onde está a entrada, quais são os contratos e
como verificar. A prosa do `MODULE.md` é escrita para quem vai manter o módulo: sigla é expandida
na primeira menção e nenhuma instrução depende de conversa. A pergunta de exclusão muda o contrato
descrito; não vira campo extra de metadado.

### 6.6 Comandos determinísticos

Nome estável, entrada estável, saída estável. `repo test module=billing` deve significar a mesma
coisa hoje e daqui a seis meses.

### 6.7 Feedback rápido e incremental

Loop curto: editar, testar o módulo, corrigir. A suíte completa é o gate final, não o mecanismo de
aprendizado diário.

### 6.8 Verificação como especificação

Testes bem nomeados e determinísticos são a especificação executável. O agente lê o teste para
entender o comportamento e roda o teste para provar a mudança. Quando a operação entrega algo a uma
pessoa, o teste nomeia também o comportamento de uso esperado do produto gerado — isso é
especificação, não checklist.

### 6.9 Baixo raio de explosão e reversibilidade

Uma tarefa típica deve tocar poucos arquivos de um módulo só. Banco de teste descartável, fixtures
fixas, operações destrutivas explícitas, sandbox por padrão.

### 6.10 Documentação como contexto executável

ADRs curtos, receitas só para tarefas repetidas e `MODULE.md` com prosa direta. Documento que não
ajuda a decidir, verificar nem a entender quem é afetado é ruído de contexto.

### 6.11 Sem magia

Injeção explícita, composition root único, rotas em arquivo, efeitos nomeados, erro estruturado.
Convenção é boa quando é descoberta e documentada; mágica é convenção que o agente precisa adivinhar.

### 6.12 Ordem e previsibilidade

Ordem explícita de registros, slots, eventos e saídas. Nada de `now()` ou aleatoriedade soltos.
Determinismo não é detalhe de estilo: é o que permite comparar antes/depois e confiar no gate.

## 7. Revisão: benefício direto, disciplina e invariantes

Fonte única da taxonomia A/B/C: `06-reflection-invariants.md` §3; linha de base operacional:
`18-global-review-and-minimal-core.md` §6. **Design universal não é classe A, B ou C**: não vira
vantagem ao ganhar gate, nem opinião a registrar. É propriedade construída no contrato, no gerador
e no produto gerado. O que muda só para pessoas é justamente o produto — não merece ser descartado
por “disciplina”.

Segurança recebe o mesmo tratamento: não é classe A, B ou C, nem ganha valor ao virar checklist.
É invariante de confiança construído no contrato, no gerador e no produto. Renúncia a um default
seguro é exceção com dono, população afetada e ADR ligada ao diff.

| # | Princípio | Classe | Por quê | Invariante que o torna garantia | Se ficar só texto |
|---|---|---|---|---|---|
| 6.1 | Localidade | A | Uma unidade responde “onde está?” | Gate de fronteira + `ctx` limitado ao módulo | Agente varre o repositório |
| 6.2 | Nome canônico | B | Reduz decisão só se houver uma busca exata | Um token por conceito; aliases proibidos | Sinônimos viram dívida de contexto |
| 6.3 | Contrato explícito | A | Separa “posso mudar” de “afeta outros” | Papel de contrato + gate de crossing | Agente lê implementação alheia |
| 6.4 | Caminho de ouro | B | Gerador elimina variação criativa | `repo gen` é o único produtor; arquivo não gerado falha | Duas formas corretas |
| 6.5 | Metadados legíveis | B | Só importa se algo os consome | Schema validado; `ctx` falha se ausente | YAML vira decoração |
| 6.6 | Comandos determinísticos | A | Saída estável permite automação | Snapshot do contrato do comando | Deriva silenciosa |
| 6.7 | Feedback rápido | A | Loop serial paga cada segundo | Orçamento de latência no `verify` | Agente para de testar |
| 6.8 | Verificação como spec | A/B | Teste é entrada e prova | Nome de teste mapeado ao comportamento | Teste cerimonial |
| 6.9 | Raio/reversibilidade | B | Sandbox reduz consequência | Registry de destrutivos + `dry-run` obrigatório | Efeito colateral |
| 6.10 | Documentação executável | B | Documento só ajuda se for usado | Hash de staleness; receita referencia comandos reais | Doc desatualizada |
| 6.11 | Sem magia | B | Convenção escondida custa descoberta | Gate: `resolve`/`new` fora do composition root | Dependência invisível |
| 6.12 | Ordem/previsibilidade | A | Diff comparável, gate confiável | Clock/id injetados; saída em golden | Flake e ruído |

**Fórmula de conversão (B → garantia):** sinal observável → gate barato → erro com próxima ação →
medida antes/depois. Sem o quarto passo, o gate pode ficar verde sem melhorar nada.

**O que não converter (C):** riqueza do domínio, escolha de bounded context, decisão de extrair
serviço. São decisões com evidência; o invariante é de processo: “nova porta ou serviço exige ADR
com custo de mudança medido”, não “todo módulo deve ter agregado”.

## 8. O que a arquitetura não faz

Não promete:

- eliminar complexidade de domínio;
- substituir modelagem;
- substituir revisão humana para efeitos consequentes;
- garantir segurança sem sandbox, permissões mínimas e fronteiras declaradas;
- resolver distribuição e consistência de sistemas distribuídos;
- dispensar tecnologia assistiva nem substituir verificação com pessoas diversas;
- tratar universalidade como selo obtido no fim do pipeline;
- garantir acessibilidade sem que ela esteja no contrato e no gerador.
- tratar o protocolo injetado, prompt ou descritor de ferramenta como controle de autorização;

Ela reduz o custo de **encontrar, decidir e provar** e estreita o caminho para todos. O resto
continua sendo engenharia.
