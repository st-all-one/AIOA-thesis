# 02 — Contrato do módulo

A unidade central da arquitetura é o **módulo**. Ele é, ao mesmo tempo:

- unidade de contexto (o agente lê o módulo);
- unidade de trabalho (o agente edita o módulo);
- unidade de verificação (o agente testa o módulo);
- unidade de paralelismo (um agente por módulo);
- unidade de propriedade (um dono, um token, uma fronteira).

Os dois pilares da tese aplicam-se aqui sem exceção: o módulo reduz descoberta, decisão e
verificação **e** responde, em cada camada, quem é excluído por suas decisões. A resposta muda o
contrato e o gerador; não vira campo extra de metadado.

## 1. Árvore canônica

Esta é a árvore **canônica**: é produzida pelo gerador único (`gen.only_path`). O padrão é
**flat-first**: papéis são obrigatórios, pastas não. Gates leem os papéis no manifesto/índice, nunca
nomes de pasta. Não existe `layout.guard` separado e arquivos de código não têm front matter nem
cabeçalho de papel/metadado: metadados vivem em `MODULE.md` e no índice. A grafia é prova executável
no diff do gerador.

Os papéis canônicos são **contrato, caso de uso, mundo e prova**. `contracts`, `use_cases`,
`adapters` e `tests` sobrevivem apenas como aliases em índices antigos; não são uma taxonomia nova.

```text
<module>/
├── MODULE.md              # único doc: front matter + "Como mudar"/"Não fazer"
├── <contrato>             # papel de contrato público: portas, DTOs, eventos
├── <verbo>                # papel de caso de uso: uma operação por arquivo, nomeada por verbo
├── <adaptador>            # papel de mundo: entrypoints, persistência, clock/id reais
├── <verbo>.test           # papel de prova: colocalizado com o caso de uso
└── migrations/            # somente quando o módulo possui dados
```

Regras:

1. **Papéis obrigatórios, pastas opcionais.** Contrato, caso de uso, mundo e prova são papéis
   declarados no manifesto/índice; gates os leem por papel, não por caminho.
2. **Um caso de uso por arquivo.** Nome por intenção: `issue-invoice.*`, não `InvoiceService`.
3. **Contrato separado da implementação.** Quem consome o módulo lê o contrato público (papel
   `contrato`), nunca o adaptador.
4. **Teste junto do código.** `<verbo>.test.*` ao lado do caso de uso; `tests/` só no limiar de
   volume.
5. **Documentação única.** `MODULE.md` é o primeiro arquivo lido; nenhum front matter ou cabeçalho
   de papel/metadado dentro de arquivos de código.
6. **Pastas só por volume.** `api/`, `use-cases/`, `adapters/` e `tests/` existem quando o volume ou
   a evidência as justificar (limiares abaixo).
7. **O papel mundo existe quando há I/O.** Módulo sem I/O não cria arquivo vazio: simplesmente não
   declara esse papel.

Regra de confiança: nenhum texto linguisticamente rico — prompt, documento recuperado, descritor de
ferramenta, saída de modelo ou mensagem de outro agente — é autoridade. Apenas o papel de contrato
e o registro de funções definem operações; valor fora do conjunto fechado cai em `unmatched.error`,
nunca em ação padrão. A fronteira de confiança de toda porta, evento, tabela ou comando consequente
vive em `invariants[]` ou em ADR ligada ao diff. Não existe campo `security.*` nem projeção
`security`; segurança é propriedade de todas as projeções.

**Árvore expandida (opcional).** Só quando o volume/evidência justificar: mais de 3 casos de uso
(`use-cases/`), mais de 2 integrações externas ou mais de 1 store (`adapters/`), mais de 1 arquivo de
contrato (`api/`), ou volume de testes/framework que exija `tests/`. O gerador continua produzindo
uma única forma canônica por caso; os papéis não mudam.

```text
<module>/
├── MODULE.md
├── api/
│   ├── contracts.*
│   └── events.*
├── use-cases/
│   ├── issue-invoice.*
│   └── cancel-invoice.*
├── adapters/
│   ├── persistence.*
│   └── event-bus.*
├── migrations/            # quando há dados
├── tests/
│   ├── issue-invoice.test.*
│   └── money.test.*
```

## 2. `MODULE.md`

Um único documento por módulo: front matter curto e legível por máquina, seguido de prosa mínima com
`Como mudar` e `Não fazer`. `owner` é obrigatório no front matter e no índice: é o campo de verdade
para achar o dono do módulo. O gerador deriva manifesto e índice daí; nenhum outro arquivo de
metadado é necessário.

A prosa é escrita para quem vai manter o módulo: sigla é expandida na primeira menção e nenhuma
instrução depende de conversa. Antes de fechar o documento, pergunte quem é excluído por esta
descrição e pelo contrato que ela descreve; a resposta muda o contrato, não vira campo extra.

```yaml
---
id: billing
token: invoice
name: Faturamento
owner: equipe-financeiro
summary: Emite, cancela e contabiliza notas fiscais.
public:
  contracts:
    - Invoicing
    - PaymentGateway
  events:
    - id: InvoiceIssued
      schema: event/1
      listeners: [shipping.reserve-stock]
      order: 1
data:
  tables:
    - billing.invoices
    - billing.invoice_lines
  migrations: migrations/
commands:
  test: repo test module=billing
  verify: repo verify module=billing
  context: ctx module=billing
read_first:
  - MODULE.md
  - billing.contract
  - issue-invoice
  - issue-invoice.test
invariants:
  - id: invoice.immutable
    rule: "Nota emitida não pode ser alterada; cancelamento gera evento."
    test: issue-invoice.immutable
  - id: invoice.total-derived
    rule: "Total é derivado de itens; nunca persistido sem origem."
    test: money.test.*
---

# Faturamento

## Como mudar

- Novo campo recorrente: usar a receita gerada para esse tipo de mudança; se a tarefa não se
  repete, seguir o contrato diretamente.
- Nova regra de total: regra pura + teste em `money.test.*`.
- Novo endpoint: contrato no papel `contrato` (pode estar em `api.*` ou `api/`).

## Não fazer

- Não importar outro módulo diretamente; usar contrato publicado.
- Não escrever em tabela de outro módulo.
- Não usar relógio real fora do papel `mundo`.
- Não criar um "modo acessível" paralelo: semântica e equivalentes de uso nascem no contrato.
- Não criar ferramenta aberta: `shell`, URL livre, caminho livre ou credencial nomeada pelo chamador.
- Não impor regra de composição de senha, rotação arbitrária, bloqueio de `paste`/`autofill`, e-mail
  como canal out-of-band, pergunta secreta ou consentimento como condição do serviço.
- Não representar estado de segurança apenas por cor, cadeado ou posição; use `status` no `SemanticNode`.
```

O papel de domínio entra só quando há invariante nomeada; agregado/repository não é gate de forma.

`token` é único por par `(id, token)`, não global: `billing.invoice` e `shipping.invoice` coexistem.
O índice expõe `context.token`; alias não declarado falha com o token canônico.

O corpo em prosa deve ser **curto**. O valor está no front matter, nas receitas que realmente se
repetem e no contrato.

## 3. Superfície pública x interna

| Papel | Público? | Regra |
|---|---|---|
| Contrato (`<contrato>`; `api.*` ou `api/` é hospedagem opcional) | Sim | Estável, versionável, testado por contract test |
| Eventos publicados | Sim | Nome estável, `schema: event/1`, `listeners`/`order` declarados; listener referencia `operation.id` |
| Casos de uso | Às vezes | Só se outro módulo precisar; preferir contrato |
| Portas do contrato público | Sim, se outro módulo/chamador usar | Pertencem ao dono do contrato |
| Portas de mundo (`<adaptador>`) | Não | Ficam atrás de contrato interno, papel `mundo` |
| Models de persistência | Não | Nunca expostos como contrato público |
| Views/UI | Não como fragmento interno; sim como produto | Quando o módulo entrega interface, o contrato da interface já carrega uso por teclado, leitor de tela, contraste e escala de texto como propriedade do produto. Tecnologia assistiva continua necessária. |

Um teste de arquitetura deve provar: **todo crossing de fronteira passa pelo contrato público
declarado no manifesto/índice**, nunca por nome de pasta.

## 4. Matriz de dependências genérica

| Origem (papel) | Pode depender de (papel) |
|---|---|
| Contrato | Somente tipos primitivos e contratos de plataforma |
| Caso de uso (`<verbo>.*`) | Contrato, regras puras quando existir, portas injetadas; nunca entrypoints |
| Regra pura (opcional) | Nada externo; se precisar de I/O, está no lugar errado |
| Mundo (`<adaptador>`) | Contrato, libs concretas, infraestrutura externa |
| Entrypoints (quando expandido) | Contrato, casos de uso, framework de entrega |
| Outro módulo | Apenas o contrato publicado deste módulo |

Menor privilégio é por requisição. O caso de uso não herda autoridade de pertencer ao módulo, e
identidade genérica privilegiada não é atalho de integração: a operação declara a capacidade
mínima, o adaptador valida e o sistema de destino autoriza. Operações consequentes são explícitas,
com `dry-run` e confirmação; tetos de contexto, tempo, custo e ações são contrato.

O ponto de composição (composition root) fica fora dos casos de uso: ele decide qual adaptador
implementa cada porta e resolve preferências de contexto (idioma, movimento, contraste, escala de
texto) como dados determinísticos. O caso de uso recebe dependências prontas.

Erro acionável de determinismo: `now()/rand()/SQL em <verbo>.* (papel caso de uso); injete a porta do dono; veja MODULE.md → "Não fazer"`.

## 5. Quem é dono das portas

Essa pergunta gera ambiguidade e custo de contexto. Responda sempre:

- **Contrato público do módulo**: pertence ao módulo que o publica.
- **Porta de plataforma** (relógio, id): pertence à plataforma ou ao núcleo que a consome; nunca ao
  adaptador concreto.
- **Porta de integração entre módulos**: pertence ao módulo dono do dado/capacidade; o consumidor
  depende dela sem importar o módulo.

Frase-guia: **a interface mora do lado de quem define o significado, não de quem implementa o I/O.**

Regra canônica: **relógio/id e costura intermodular são portas; persistência e telemetria só com
ADR ligado ao diff.** `ports.budget` conta portas **declaradas** no papel de contrato ou de mundo,
lidas do índice. O nome da porta é superfície pública: deve ser entendido por quem integra sem
contexto oculto.

## 6. Propriedade de dados

Cada módulo declara suas tabelas/coleções no manifesto. Regras:

1. Migrações/schema vivem no módulo dono.
2. Nenhum outro módulo escreve diretamente nesse schema.
3. Leitura entre módulos passa por contrato (ou por view explícita de leitura publicada).
4. O índice do repositório registra tabela → módulo dono, incluindo a jurisdição aplicável quando
   houver residência fixada.
5. Um guard verifica SQL cru contra schema alheio, não apenas imports.
6. A pergunta de exclusão nesta camada: quem não consegue ler, corrigir ou transportar este dado —
   por idioma, formato, residência ou custo de acesso?

A pergunta de autoridade acompanha a de exclusão: quem consegue ler, corrigir, transportar e **agir**
sobre este dado, e quem fica de fora por idioma, formato, residência, custo ou medo de errar?

Sem isso, a fronteira é só de código: o agente pode “resolver” uma integração com `SELECT` direto e
criar acoplamento invisível ao AST.

## 7. Receitas de tarefa

`recipes/` existe **só para tarefas que se repetem de fato**. Cada receita nasce de um gatilho
observado e morre se o gerador passa a cobrir a tarefa. Não há lista fixa de seis receitas.

Cada receita deve conter:

1. quando usar;
2. quais arquivos abrir (em ordem);
3. quais contratos mudam;
4. qual teste escrever primeiro;
5. qual comando rodar;
6. o que não mudar.

Exemplo mínimo:

```markdown
# Recipe: adicionar campo

Use quando: um campo novo precisa entrar no payload de emissão e essa tarefa se repete.

1. Abrir `MODULE.md` → contrato → `issue-invoice`.
2. Adicionar o campo ao contrato com `id`, `name`, `nature`, `value` e `lang` (`alternative` se for mídia).
3. Escrever teste em `issue-invoice.test.*` com o campo vazio e preenchido.
4. Ajustar regra pura se o campo participar de invariante.
5. Migration em `migrations/`; nunca editar migration antiga.
6. Rodar `repo test module=billing --grep issue_invoice`.
7. Não tocar em entrypoints nem escrever handler paralelo: as projeções regeneram do contrato.
```

Uma receita bem escrita substitui centenas de tokens de explicação repetida.

## 8. Índice gerado

O repositório deve conseguir responder perguntas estruturais sem varrer tudo:

```json
{
  "modules": {
    "billing": {
      "token": "invoice",
      "context.token": "billing.invoice",
      "owner": "equipe-financeiro",
      "roles": {
        "contrato": ["billing.contract", "billing.events"],
        "caso_de_uso": ["issue-invoice", "cancel-invoice", "add-discount"],
        "mundo": ["persistence", "event-bus"],
        "prova": ["issue-invoice.test", "cancel-invoice.test"]
      },
      "public_contracts": ["Invoicing", "PaymentGateway"],
      "published_events": [{"id":"InvoiceIssued","schema":"event/1","listeners":["shipping.reserve-stock"],"order":1}],
      "tables": ["billing.invoices", "billing.invoice_lines"],
      "entrypoints": ["POST /invoices", "billing issue"],
      "commands": {
        "test": "repo test module=billing"
      }
    }
  },
  "dependencies": {
    "billing -> payments": ["contrato:PaymentGateway"]
  }
}
```

Esse índice é gerado a partir do front matter de `MODULE.md`, alimenta `ctx`, buscas, gates e
visualizações, e nunca deve ser editado à mão. `owner`, `context.token` e `roles` são obrigatórios no
índice, derivados do manifesto; `token` é único por par `(id, token)`. Alias não declarado falha com
o token canônico. `roles` expõe contrato, caso de uso, mundo e prova por nome de papel, sem exigir
pastas: gates e `ctx` leem essa lista, não a árvore de diretórios.

## 9. Módulo pronto para agentes e para quem o usa

Um módulo está pronto quando `repo verify module=X` passa com os gates de `18` §6 **e** quando o
contrato e o produto gerado respondem, em cada camada, quem é excluído. A resposta altera o contrato
e o gerador; não é um item marcado em checklist.

Critérios mínimos derivados desse princípio:

- token canônico único por par `(id, token)`, presente em todos os artefatos;
- `MODULE.md` com front matter machine-readable como único doc de metadados;
- papéis declarados no índice, não inferidos de pastas;
- contrato público separado da implementação;
- um caso de uso por arquivo, nomeado por verbo;
- portas apenas em costuras reais, com ADR ligada ao diff quando necessário;
- composition root explícito; nenhum `new`/`resolve` escondido no caso de uso;
- testes colocalizados e nomeados por comportamento;
- fronteira de confiança declarada em `invariants[]` ou ADR; nenhuma ferramenta aberta no registro
  de funções; default seguro no gerador; `secrets.absent` verde quando houver golden/CLI.
- comando de teste e verificação por módulo;
- dados declarados no manifesto; schema possuído pelo módulo;
- gerador canônico produz a estrutura plana inicial; pastas só nos limiares de volume.

Se qualquer um faltar, o agente pagará a diferença em tokens toda vez que trabalhar no módulo — e
alguém pagará a diferença em adaptação toda vez que usar o produto.

## 10. Revisão: o que beneficia IA e o que é só disciplina

A classificação A/B/C tem fonte única em `06-reflection-invariants.md` §3; a linha de base
operacional está em `18` §6. Não republicar taxonomia nem catálogo aqui.

Os gates do módulo são os de `18` §6. `recipes.executable` e `ports.budget` só entram quando há
receita ou porta real; os demais IDs de `06` são históricos e não viram gate operacional sem constar
em `18` §6.

**Exceção do Pilar 2:** universalidade não é julgamento opcional nem gate de processo. Ela é
construída no contrato, no gerador e no produto gerado; a pergunta “quem é excluído?” não sai do
escopo por não virar invariante. Renúncia a meio de uso, idioma ou contexto considerado padrão é
exceção documentada com população afetada e ADR ligada ao diff — não configuração silenciosa.

O manifesto como meio de design iterável e o fluxo schema-first que o torna contrato único estão em
[16-data-driven-philosophy.md](16-data-driven-philosophy.md) (background, não linha de base).
