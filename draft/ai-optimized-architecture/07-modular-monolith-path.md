# 07 — Registro: monólito modular como caminho preferencial

> **Status:** decisão de forma registrada nesta proposta.
> **Escopo:** repositórios onde agentes de IA trabalham com autonomia, mínimo de contexto e
> verificação barata.
> **Decisão:** adotar **monólito modular com fronteiras físicas e contratos explícitos** como forma
> padrão de organização e deployment. Monólito clássico é ponto de partida a corrigir.
> Microserviços são exceção condicionada a evidência de escala, propriedade ou isolamento de falha.

## 1. A decisão, sem rodeios

Esta proposta **não é neutra** quanto à forma de deployment. O caminho mais adequado é o
**monólito modular**.

Não é preferência estética nem moda arquitetural. É consequência direta dos três custos que a tese
mede — descoberta, decisão e verificação — e daquilo que a reflexão sobre invariantes mostrou:
fronteira boa é fronteira paga uma vez, observável e checada barato.

| Forma | Papel nesta proposta |
|---|---|
| Monólito clássico | Diagnóstico: alta descoberta, decisão ambígua, verificação só na suíte completa |
| **Monólito modular** | **Forma preferencial: fronteira por módulo, contrato sem rede, transação única** |
| Microserviços | Exceção: isolamento real de deploy/falha/time, pago com contexto e coordenação |

## 2. Por que o monólito modular vence para agentes

Um agente paga três contas. O monólito modular é o único cenário em que as três são baixas ao mesmo
tempo:

| Custo | Monólito clássico | Monólito modular | Microserviços |
|---|---|---|---|
| Descoberta | Repositório inteiro, pastas técnicas | Token, manifesto, `ctx`, módulo único | Vários repos, contratos e versões |
| Decisão | Convenção invisível, duas formas corretas | Caminho de ouro gerado, `api/` explícito | Contrato congelado, mas decisão de integração cara |
| Verificação | Suíte completa e lenta | `repo test module=X`, segundos | Teste do serviço + contract test + e2e distribuído |

O monólito modular paga a fronteira **em código**, dentro de um único repositório. Não paga taxa de
rede, não paga versionamento entre serviços, não paga consistência eventual e não paga deploy
coordenado. Ainda assim, o agente enxerga apenas o módulo relevante, porque o pacote de contexto é
compilado por `ctx` e as fronteiras são invariantes executáveis.

> O monólito clássico paga a taxa da descoberta. O microserviço paga a taxa da fronteira multiplicada.
> O monólito modular paga a fronteira uma vez e colhe o contexto.

## 3. Onde cada abordagem ganha e onde falha

### Monólito clássico

**Ganha:** simplicidade operacional, transação única, baixo custo inicial, zero coordenação entre
serviços. Serve bem para validar uma ideia quando ainda não há paralelismo de agentes/humanos.

**Falha:** a feature não tem dono nem lugar. `controllers/`, `services/` e `models/` reúnem pedaços
de várias features. O agente precisa abrir muitos arquivos para responder “onde está?”, e a prova
só existe na suíte completa. É o cenário com maior ganho marginal quando se aplica esta proposta —
mas é ganho corretivo, não forma desejável.

### Monólito modular

**Ganha:** localidade, paralelismo por módulo, raio de explosão pequeno, verificação rápida,
contrato público sem chamada de rede, schema com dono, uma única transação para invariantes que
cruzam módulos. É o ponto em que a arquitetura é simultaneamente causa e consequência do ganho.

**Falha:** exige disciplina real de fronteira. Se `api/`, manifesto, gates e gerador não existirem,
o “monólito modular” é só um monólito clássico com pastas diferentes. Por isso os invariantes do
catálogo ([06-reflection-invariants.md](06-reflection-invariants.md)) não são opcionais: são o que
mantém a forma honesta.

### Microserviços

**Ganha:** isolamento de deploy, de falha e de propriedade. Faz sentido quando times distintos
publicam em ritmos distintos, quando um domínio exige escala própria ou quando uma falha não pode
derrubar o resto.

**Falha para agentes:** multiplica descoberta, decisão e verificação. Cada serviço é um repositório,
um contrato versionado, uma superfície de falha e um loop de teste separado. A proposta AI-first
ajuda dentro de cada serviço, mas não elimina a taxa estrutural da distribuição.

## 4. Critério de decisão

```mermaid
flowchart TD
  A["Há deploy, falha ou dono de time isolado?"] -->|"sim"| B["Microserviços + AI-first como disciplina de contrato"]
  A -->|"não"| C["Há paralelismo alto de agentes/humanos?"]
  C -->|"sim"| D["Monólito modular + AI-first — caminho preferencial"]
  C -->|"não"| E["Monólito clássico simples; migrar para modular quando a descoberta doer"]
```

Regra de ouro: **não extraia serviço para satisfazer arquitetura**. Extraia quando houver evidência.
Na ausência de evidência, o monólito modular é a escolha mais barata e mais produtiva.

## 5. Consequências para esta proposta

Ao adotar monólito modular como forma padrão, os mecanismos da arquitetura encontram seu lugar
natural:

- **Módulo é a unidade** de contexto, trabalho, verificação, paralelismo e propriedade
  ([02-module-contract.md](02-module-contract.md)).
- **Contrato público sem rede:** `api/` separado, gate de `surface.exports` e `boundary.imports`.
- **Dados com dono:** um módulo não escreve em tabela de outro; isso é `boundary.data`, não
  disciplina escrita.
- **Verificação por módulo:** `repo test module=X` e `repo verify module=X` são o loop diário.
- **Índice e `ctx`:** o agente recebe o pacote mínimo sem precisar varrer o repositório.
- **Gerador e receitas:** o caminho de ouro é o único caminho (`gen.only_path`).
- **Transação única:** invariantes que cruzam módulos não precisam de saga, compensação ou
  consistência eventual.

Invariantes mais diretamente ligados a esta decisão: `INV-03`, `INV-04`, `INV-05`, `INV-06`,
`INV-10`, `INV-12`, `INV-13`, `INV-20` e `INV-21` no catálogo da
[reflexão](06-reflection-invariants.md).

## 6. Exceções registradas

| Exceção | Condição | O que muda |
|---|---|---|
| Extrair um microserviço | Escala própria, propriedade organizacional ou isolamento de falha com evidência | `adr.linked` + contrato versionado + índice federado + e2e distribuído |
| Manter monólito clássico | MVP descartável, domínio ainda instável, sem paralelismo de agentes | Aceitável como estágio transitório; migrar por módulo quando a descoberta começar a custar |
| Microserviço já existente | Legado ou requisito externo | Aplicar a disciplina AI-first dentro de cada serviço; não tentar “voltar” ao monólito por dogma |

Mesmo nas exceções, a conclusão permanece: **o monólito modular é a linha de base**. Toda saída
dele precisa ser justificada; toda entrada nele é o padrão.

`adr.linked` é condição executável para nova porta, export público ou extração de serviço: o ADR
fica em `decisions/<id>.md`, entra no diff e registra gatilho, evidência, alternativas descartadas e
consequência. Não é pendência posterior.

## 7. Armadilhas

| Armadilha | Por que falha |
|---|---|
| Microserviços “para arquitetura bonita” | Paga taxa de fronteira e taxa de contexto ao mesmo tempo |
| Pastas por domínio sem contrato, manifesto e gate | É monólito clássico com outro nome |
| Modularidade só em documentação | Vira cerimônia; o agente continua explorando |
| ADR escrito depois da extração | `adr.linked` falha: nova porta, export público ou extração de serviço exigem `decisions/<id>.md` no diff, com gatilho, evidência, alternativas descartadas e consequência |
| Separar banco por módulo sem necessidade | Troca transação única por consistência eventual sem ganho |

## 8. Frase-síntese

> O monólito clássico é MVP transitório; o microserviço é a exceção com evidência;
> **o monólito modular é a linha de base** — é onde a fronteira custa pouco, o contexto é
> pequeno e a prova é rápida.
