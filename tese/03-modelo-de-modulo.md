# 03 — Modelo de módulo

## 1. A unidade

O módulo é simultaneamente unidade de contexto, trabalho, verificação, paralelismo e propriedade: **um dono, um token, uma fronteira**. Todo crossing passa pelo papel de contrato público declarado no manifesto; a pasta é detalhe de hospedagem, não fronteira. Um teste de arquitetura prova o crossing por papel declarado, não por diretório.

| Papel | Conteúdo | Regra verificável |
|---|---|---|
| **Contrato** | Tipos, portas, DTOs, eventos, `SemanticNode` | Responde sozinho ao consumidor; estável e versionado |
| **Caso de uso** | Uma operação por arquivo, nomeada por verbo | Lógica pura com portas injetadas; sem I/O direto |
| **Mundo** | Relógio, id, persistência, rede, entrypoints | Traduz I/O; não contém regra de negócio |
| **Prova** | Teste colocalizado com o caso de uso | Nome de comportamento; verifica também o uso do produto gerado |

Quando o módulo entrega interface, o contrato carrega como propriedade do produto — não como checklist separado — o uso por teclado, leitor de tela, contraste verificado e escala de texto, com `lang` e `operations` derivadas do mesmo nó semântico. Nomes antigos (`contracts/`, `use_cases/`, `adapters/`, `tests/`) sobrevivem apenas como aliases de índice em repositórios migrados; não são papéis novos.

Módulo sem I/O não cria arquivo de mundo vazio: não declara o papel. Código não tem front matter nem cabeçalho de papel: metadado vive em `MODULE.md`.

## 2. Layout plano e índice

Comece com arquivos na raiz do módulo. Papéis são obrigatórios; pastas não. A grafia é prova executável no diff do gerador: `repo gen --check` reproduz a árvore byte-idêntica e `gen.only_path` fiscaliza arquivos gerados. Não existe `layout.guard` separado; gates leem os papéis do manifesto e do índice.

```text
<módulo>/
├── MODULE.md          # único documento: manifesto + "Como mudar" + "Não fazer"
├── <contrato>         # contrato público, portas e eventos
├── <verbo>            # caso de uso
├── <verbo>.test       # prova colocalizada
├── <mundo>            # adaptador, quando há I/O
└── migrations/        # somente quando o módulo possui dados
```

O índice gerado registra papéis por papel, não por caminho:

```json
{
  "modules": [{
    "id": "billing",
    "token": "invoice.total",
    "context": {"token": "billing.invoice.total"},
    "owner": "billing-team",
    "roles": {
      "contract": "billing/contract.ts",
      "use_case": "billing/calc-total.ts",
      "world": "billing/clock.ts",
      "proof": "billing/calc-total.test.ts"
    },
    "public_contracts": ["invoice.total"],
    "published_events": ["invoice.total.saved"],
    "tables": ["invoice"],
    "entrypoints": ["billing/http.ts"],
    "commands": {"test": "repo test module=billing", "verify": "repo verify module=billing"}
  }],
  "dependencies": [{"from": "checkout", "to": "billing", "via": "contract"}]
}
```

`owner`, `context.token` e `roles` são obrigatórios; alias não declarado falha. O índice é derivado do front matter de `MODULE.md`, nunca editado à mão, e `index.fresh` compara hashes.

**Limiares de volume.** Pastas abrem por evidência observável, com comando que conta e decisão ligada ao diff quando o limiar é cruzado:

| Pasta | Gatilho | Comando que conta | Erro se violado sem ADR |
|---|---|---|---|
| `api/` | Mais de um arquivo de contrato | `find . -path '*/<módulo>/*' -name '*contract*' | wc -l` | `surface.exports` aponta papel de contrato fora do declarado |
| `use-cases/` | Mais de três casos de uso | `ls <módulo>/*.* | grep -v -E '\.(test|spec)\.' | wc -l` | `test.located` sem par nomeado |
| `adapters/` | Mais de duas integrações externas ou mais de um store | `grep -rl 'implements .*Port' <módulo> | wc -l` | Porta adicional sem `seam` em `manifest.valid` |
| `tests/` | Volume de testes ou framework que exige separação | `find <módulo> -name '*.test.*' | wc -l` | `test.located` com prova fora da unidade declarada |

Contraexemplo. Módulo com quatro casos de uso permanece plano "por estilo": o comando conta quatro, `ctx --brief` estoura 12.288 bytes e a quarta pergunta do agente demora três arquivos extras. A consequência é custo pago por todo consumidor; a decisão de abrir `use-cases/` entra no diff com o comando que mediu.

## 3. Matriz de dependências

| Origem | Pode depender de | Não pode depender de | Falha concreta | Gate | Erro emitido |
|---|---|---|---|---|---|
| Contrato | Tipos primitivos e contratos de plataforma | Implementação, framework, I/O, contrato de outro módulo | Contrato importa implementação alheia e congela versão errada | `boundary.imports` | Arquivo, linha e "declare a porta aqui; dependa só de primitivos" |
| Caso de uso | Contrato, regras puras, portas injetadas | Adaptador, `new`/`resolve`, relógio ou id diretos | `now()` solto torna o golden instável | `determinism.injected` | `now()/rand()/SQL em <verbo> (papel caso de uso); injete a porta do dono` |
| Regra pura | Nada externo | Qualquer forma de I/O | Reusabilidade prometida com efeito escondido | `determinism.injected` | Expressão, arquivo e linha |
| Mundo | Contrato, bibliotecas concretas, infraestrutura | Regra de negócio | Regra duplicada no adaptador diverge do caso de uso | `boundary.imports` | Token e dono da regra |
| Entrypoints | Contrato, casos de uso, framework de entrega | Regra de outro módulo | Rota chama caso de uso alheio sem contrato | `boundary.imports` | Rota, módulo de destino e contrato publicado |
| Composition root | Tudo, para escolher adaptadores e resolver preferências | Ser chamado por caso de uso | Caso de uso resolve dependência e perde determinismo | `determinism.injected` | Ponto de composição e porta |
| Outro módulo | Apenas o contrato publicado | Implementação, tabela ou evento não publicado | Leitura direta de tabela alheia | `boundary.data` | Tabela, arquivo, linha e dono |

Decisão registrada. O contrato depende somente de primitivos e contratos de plataforma; a alternativa de permitir contrato que depende de contrato de outro módulo foi descartada porque transforma superfície pública em grafo de versões e destrói o paralelismo. A interface mora do lado de quem define o significado, não de quem implementa o I/O.

**Orçamento de costuras e `seam`.** Orçamento padrão: três costuras declaradas — relógio/id, integração intermodular e no máximo uma adicional nomeada com decisão ligada ao diff. `ports.budget` conta portas declaradas nos papéis de contrato e mundo, lidas do índice; não conta biblioteca estável. Persistência e telemetria são adaptadores internos do papel mundo, não portas públicas: viram porta com ADR quando há evidência de troca real, fake determinístico exigido ou falha que precisa ser simulada. Nessa condição a entrada declara `seam` com um dos valores fechados `swap`, `fake`, `failure`, mais dono e gatilho observado; sem `seam` é erro de schema, não porta.

```json
{"id":"invoice.store","seam":"fake","owner":"billing-team","trigger":"segundo teste com relógio diferente","kind":"persistence"}
```

`ports.budget` é condicional: entra quando a segunda costura é declarada e falha quando uma terceira aparece sem ADR. Não existe token `seam` separado no índice de papéis; `seam` é campo da porta.

## 4. Dono das portas

| Porta | Dono | Contraexemplo de dono errado |
|---|---|---|
| Contrato público | Módulo que o publica | Consumidor redefine o DTO e a troca quebra sem aviso |
| Relógio e id | Plataforma ou núcleo que define o significado | Adaptador possui o relógio: teste não determinístico e contrato instável |
| Integração entre módulos | Módulo dono do dado ou da capacidade | Consumidor importa implementação e herda esquema alheio |

Menor privilégio é por requisição, nunca por posse do código. A operação declara a capacidade mínima, o adaptador valida e o sistema de destino autoriza. `config` não é porta: injete o valor. ORM do próprio módulo não é costura; segundo store exige `seam` e ADR. O nome da porta é superfície pública e precisa ser entendido por quem integra sem contexto oculto.

## 5. Propriedade de dados

Cada módulo declara `owner` e suas tabelas no manifesto. Migrações ficam no módulo dono. Nenhum outro módulo escreve diretamente nesse schema, por SQL cru ou ORM. Leitura entre módulos passa por contrato ou por view explícita publicada. O índice registra tabela → dono, incluindo jurisdição quando há residência fixada; um guard verifica SQL e ORM, não apenas imports.

Saída real do guard:

```json
{"id":"boundary.data","status":"fail","file":"checkout/charge.ts","line":37,
 "hint":"tabela invoice pertence a billing; leia por contrato ou view publicada; veja MODULE.md -> Não fazer","ms":2}
```

Duas perguntas acompanham a propriedade, e nenhuma vira campo de metadado:

- **Exclusão:** quem não consegue ler, corrigir ou transportar o dado por idioma, formato, jurisdição ou custo de acesso?
- **Autoridade:** quem consegue ler, corrigir, transportar e agir sobre este dado, e quem fica de fora por medo de errar?

A resposta altera contrato, view e índice, não relatório. Modelo de leitura reutilizado é derivado da verdade única: o índice registra `read_model → fonte` e `derived.generated` proíbe edição manual; `boundary.data` continua proibindo leitura direta.

## 6. Composition root

O ponto de composição fica fora dos casos de uso. Escolhe qual adaptador implementa cada porta e resolve como **dados determinísticos** as preferências de ambiente — idioma, meio de entrada, movimento, contraste, escala de texto — refletidas na superfície antes da primeira pintura. Movimento só entra sob `@media (prefers-reduced-motion: no-preference)`; `lang` vem da superfície, não do locale do painel. O caso de uso recebe dependências prontas e não sabe de onde vieram.

Erro acionável de determinismo: `now()/rand()/SQL em <verbo> (papel caso de uso); injete a porta do dono; veja MODULE.md → "Não fazer"`.

## 7. Extração e o que não existe

Microserviço é exceção com evidência de escala, propriedade de time, isolamento de falha ou residência de dados. A ADR de extração ligada ao diff contém: gatilho medido (número de deploys independentes, incidentes, latência, requisito de jurisdição), alternativa real testável (monólito modular com fronteira fiscalizada), custo operacional medido (runbooks, alertas, verificações ponta a ponta, fusos e jurisdições), contrato versionado e dono. Sem alternativa testável e custo medido, é preferência, não decisão.

| Não existe | Motivo |
|---|---|
| Front matter ou cabeçalho de papel em arquivo de código | Metadado duplicado vira verdade concorrente |
| Pastas técnicas globais (`src/controllers/`, `src/models/`, `src/tests/`) | Reúnem pedaços de várias features e destruem localidade |
| Agregado ou repository como gate de forma | Domínio rico entra só com invariante nomeada e testada |
| `security.*` no manifesto ou projeção `security` | Confiança é propriedade de todas as projeções |
| `a11y.capabilities`, projeção `a11y` ou modo acessível paralelo | Semântica e equivalentes já nascem no contrato |
| Contrato duplicado em `api/`, `contracts/` e `MODULE.md` | Uma verdade, N derivados |
Monólito modular é a linha de base: transação única, deploy único, contrato sem rede e verificação em segundos. Monólito clássico é estágio transitório de diagnóstico, não meta. Microserviço aumenta descoberta, superfície de falha e custo de observação; o dono desse custo é nomeado na ADR.

---

[02 — Princípios de forma](02-principios.md) · [04 — Contrato e CLI](04-contrato-e-cli.md) · [06 — Universalidade](06-universalidade.md)
