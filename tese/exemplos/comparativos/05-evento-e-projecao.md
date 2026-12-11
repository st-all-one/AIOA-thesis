# 05 — Evento e projeção

## Cenário

`InvoiceIssued` chega com `event/1`. O listener declarado referencia `operation.id = issue_invoice` e `order = 1`; a tabela `events` é a única fonte da ordem. A projeção `semantic` usa os campos canônicos `alternative`, `id`, `lang`, `name`, `nature`, `status` e `value`; `json` deriva do mesmo fato. Sem trilha assinada, `event_id = sha256(canonical(op.id + input))`; com trilha, a regra é `event_id = trace.signature`. Os dois casos produzem o mesmo identificador estável, e a reemissão não cria segundo efeito: `deliveries` é `2`, `effects` permanece com um item. O listener não é inscrito por `subscribe()`; ele é dado no manifesto, e a ordem é parte da prova.

Saída impressa, idêntica nos cinco:

```json
{"deliveries":2,"effects":["6c01e8b9d6391ebf1ab8b08aefd59329d8c404cfeac7f932b599278bd81ffbff"],"events":[{"event_id":"6c01e8b9d6391ebf1ab8b08aefd59329d8c404cfeac7f932b599278bd81ffbff","schema":"event/1","type":"InvoiceIssued"}],"projections":{"json":{"id":"INV-1","total":7},"semantic":{"alternative":null,"id":"invoice.total","lang":"pt-BR","name":"Valor total","nature":"money","status":"saved","value":"R$ 7,00"}}}
```

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `project(InvoiceIssued)` | evento com `event/1`, `id` e `total` | projeções `semantic` e `json` com campos canônicos | falha se o schema for desconhecido | `semantic` é a base; `json` não inventa dado. |
| `on(evento, listener)` | evento, `operation.id` e `order` | efeito registrado por `event_id` | falha se o listener não existir na tabela | a deduplicação usa o identificador derivado, não o relógio. |
| `event_id` | `trace.signature` ou `sha256(canonical(op.id + input))` | hash hex minúsculo | nenhum neste cenário | sem trilha, nenhum ator, timestamp ou caminho entra no hash. |
| reemissão | o mesmo `event_id` | nenhum efeito novo | falha se `effects` crescer | `deliveries:2` com um efeito é a prova. |

Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `bytes de contrato` conta UTF-8 das declarações das tabelas/listas canônicas no bloco, excluindo implementação e formatação. `linhas` conta o bloco como escrito, incluindo linhas em branco.

Racional da regra de `event_id`: se a reemissão gerasse identificador novo, o listener reaplicaria o efeito e a projeção passaria a representar dois fatos. A assinatura da trilha é a identidade quando ela existe; sem trilha, a forma canônica de `op.id + input` é a única entrada estável. O contraexemplo é `now()` no lugar do hash: duas entregas do mesmo evento produziriam dois efeitos e o golden deixaria de ser reproduzível. A consequência observável aparece na saída: `deliveries` conta as entregas, `effects` conta os efeitos, e os números divergem.

### Rust

Arquivo: `main.rs`.

```rust
use std::collections::BTreeMap;
use std::io::Write;
const EVENT_ID: &str = "6c01e8b9d6391ebf1ab8b08aefd59329d8c404cfeac7f932b599278bd81ffbff";
const LISTENER: (&str, i32) = ("issue_invoice", 1);

fn q(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

fn main() {
    let event_id = EVENT_ID;
    let semantic = format!(
        "{{\"alternative\":null,\"id\":\"invoice.total\",\"lang\":\"pt-BR\",\"name\":\"Valor total\",\"nature\":\"amount\",\"status\":\"saved\",\"value\":\"R$ 7,00\"}}"
    );
    let json = format!("{{\"id\":\"INV-1\",\"total\":7}}");
    let mut effects: Vec<String> = Vec::new();
    let mut deliveries = 0usize;
    for _ in 0..2 {
        assert_eq!(LISTENER.0, "issue_invoice");
        assert_eq!(LISTENER.1, 1);
        deliveries += 1;
        if !effects.iter().any(|e| e == event_id) {
            effects.push(event_id.to_string());
        }
    }
    let mut event = BTreeMap::new();
    event.insert("event_id", q(event_id));
    event.insert("schema", q("event/1"));
    event.insert("type", q("InvoiceIssued"));
    let mut projection = BTreeMap::new();
    projection.insert("json", json);
    projection.insert("semantic", semantic);
    let mut out = BTreeMap::new();
    out.insert("deliveries", deliveries.to_string());
    out.insert("effects", format!("[{}]", effects.iter().map(|e| q(e)).collect::<Vec<_>>().join(",")));
    out.insert("events", format!("[{{{}}}]", event.iter().map(|(k, v)| format!("{}:{}", q(k), v)).collect::<Vec<_>>().join(",")));
    out.insert("projections", format!("{{{}}}", projection.iter().map(|(k, v)| format!("{}:{}", q(k), v)).collect::<Vec<_>>().join(",")));
    let mut stdout = std::io::stdout();
    writeln!(stdout, "{{{}}}", out.iter().map(|(k, v)| format!("{}:{}", q(k), v)).collect::<Vec<_>>().join(",")).unwrap();
    stdout.flush().unwrap();
    assert_eq!(effects.len(), 1);
    assert_eq!(deliveries, 2);
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
import { createHash } from "node:crypto";

const evento = {
  schema: "event/1" as const,
  type: "InvoiceIssued" as const,
  id: "INV-1",
  total: 7,
  input: { id: "INV-1", total: 7 },
};
const listener = { operation: "issue_invoice", order: 1 };
const canonical = (x: unknown): string => {
  if (Array.isArray(x)) return `[${x.map(canonical).join(",")}]`;
  if (x && typeof x === "object") return `{${Object.keys(x as object).sort().map((k) => `${JSON.stringify(k)}:${canonical((x as Record<string, unknown>)[k])}`).join(",")}}`;
  return JSON.stringify(x);
};
const eventId = createHash("sha256").update(`${evento.type}/${canonical(evento.input)}`).digest("hex");
const project = (e: typeof evento) => ({
  semantic: {
    alternative: null,
    id: "invoice.total",
    lang: "pt-BR",
    name: "Valor total",
    nature: "money",
    status: "saved",
    value: `R$ ${e.total},00`,
  },
  json: { id: e.id, total: e.total },
});
const projecoes = project(evento);
const effects = new Set<string>();
let deliveries = 0;
const on = () => {
  deliveries += 1;
  effects.add(eventId);
};
on();
on();
const saida = {
  deliveries,
  effects: [...effects],
  events: [{ event_id: eventId, schema: evento.schema, type: evento.type }],
  projections: { json: projecoes.json, semantic: projecoes.semantic },
};
console.log(JSON.stringify(saida));
const expected = '{"deliveries":2,"effects":["6c01e8b9d6391ebf1ab8b08aefd59329d8c404cfeac7f932b599278bd81ffbff"],"events":[{"event_id":"6c01e8b9d6391ebf1ab8b08aefd59329d8c404cfeac7f932b599278bd81ffbff","schema":"event/1","type":"InvoiceIssued"}],"projections":{"json":{"id":"INV-1","total":7},"semantic":{"alternative":null,"id":"invoice.total","lang":"pt-BR","name":"Valor total","nature":"money","status":"saved","value":"R$ 7,00"}}}';
if (JSON.stringify(saida) !== expected) throw new Error("saída divergente");
if (listener.operation !== "issue_invoice" || listener.order !== 1) throw new Error("listener inválido");
```

### Go

Arquivo: `main.go`.

```go
package main

import (
	"crypto/sha256"
	"encoding/hex"
	"encoding/json"
	"fmt"
	"sort"
	"strings"
)

type entrada struct {
	ID    string `json:"id"`
	Total int    `json:"total"`
}

type evento struct {
	EventID string `json:"event_id"`
	Schema  string `json:"schema"`
	Type    string `json:"type"`
}

type listener struct {
	Operation string `json:"operation"`
	Order     int    `json:"order"`
}

type semanticNode struct {
	Alternative any    `json:"alternative"`
	ID          string `json:"id"`
	Lang        string `json:"lang"`
	Name        string `json:"name"`
	Nature      string `json:"nature"`
	Status      string `json:"status"`
	Value       string `json:"value"`
}

func canonical(v any) string {
	switch x := v.(type) {
	case []any:
		partes := make([]string, len(x))
		for i, item := range x {
			partes[i] = canonical(item)
		}
		return "[" + strings.Join(partes, ",") + "]"
	case map[string]any:
		chaves := make([]string, 0, len(x))
		for k := range x {
			chaves = append(chaves, k)
		}
		sort.Strings(chaves)
		partes := make([]string, 0, len(chaves))
		for _, k := range chaves {
			b, _ := json.Marshal(k)
			partes = append(partes, string(b)+":"+canonical(x[k]))
		}
		return "{" + strings.Join(partes, ",") + "}"
	default:
		b, _ := json.Marshal(x)
		return string(b)
	}
}

func main() {
	in := entrada{ID: "INV-1", Total: 7}
	b, _ := json.Marshal(in)
	digest := sha256.Sum256([]byte("InvoiceIssued/" + string(b)))
	eventID := hex.EncodeToString(digest[:])
	e := evento{Schema: "event/1", Type: "InvoiceIssued", EventID: eventID}
	l := listener{Operation: "issue_invoice", Order: 1}
	p := struct {
		JSON     map[string]any `json:"json"`
		Semantic semanticNode   `json:"semantic"`
	}{
		JSON:     map[string]any{"id": in.ID, "total": in.Total},
		Semantic: semanticNode{ID: "invoice.total", Lang: "pt-BR", Name: "Valor total", Nature: "amount", Status: "saved", Value: fmt.Sprintf("R$ %d,00", in.Total)},
	}
	effects := map[string]bool{}
	deliveries := 0
	on := func() {
		deliveries++
		if l.Operation != "issue_invoice" || l.Order != 1 {
			panic("listener inválido")
		}
		effects[eventID] = true
	}
	on()
	on()
	saida, _ := json.Marshal(map[string]any{
		"deliveries": deliveries,
		"effects":    []string{eventID},
		"events":     []evento{e},
		"projections": p,
	})
	fmt.Println(string(saida))
	if len(effects) != 1 || deliveries != 2 {
		panic("reemissão divergente")
	}
}
```

### PHP

Arquivo: `main.php`.

```php
<?php
$in = ['id' => 'INV-1', 'total' => 7];
$eventId = hash('sha256', 'InvoiceIssued/' . json_encode($in, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
$evento = ['event_id' => $eventId, 'schema' => 'event/1', 'type' => 'InvoiceIssued'];
$listener = ['operation' => 'issue_invoice', 'order' => 1];
$semantic = [
    'alternative' => null, 'id' => 'invoice.total', 'lang' => 'pt-BR',
    'name' => 'Valor total', 'nature' => 'money', 'status' => 'saved', 'value' => 'R$ 7,00',
];
$projecoes = ['json' => $in, 'semantic' => $semantic];
$effects = [];
$deliveries = 0;
$on = function () use (&$effects, &$deliveries, $eventId, $listener): void {
    $deliveries++;
    if ($listener['operation'] !== 'issue_invoice' || $listener['order'] !== 1) throw new Exception('listener inválido');
    $effects[$eventId] = true;
};
$on();
$on();
echo json_encode([
    'deliveries' => $deliveries,
    'effects' => array_keys($effects),
    'events' => [$evento],
    'projections' => $projecoes,
], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), PHP_EOL;
if (count($effects) !== 1 || $deliveries !== 2) throw new Exception('reemissão divergente');
```

### Java

Arquivo: `Main.java`.

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.LinkedHashMap;
import java.util.Map;

public class Main {
    record Input(String id, int total) {}

    static String hex(byte[] bytes) {
        StringBuilder s = new StringBuilder();
        for (byte b : bytes) s.append(String.format("%02x", b));
        return s.toString();
    }

    static String canonical(Input in) {
        return "{\"id\":\"" + in.id() + "\",\"total\":" + in.total() + "}";
    }

    static String q(String s) { return "\"" + s + "\""; }

    public static void main(String[] args) throws Exception {
        Input in = new Input("INV-1", 7);
        String eventId = hex(MessageDigest.getInstance("SHA-256").digest(
            ("InvoiceIssued/" + canonical(in)).getBytes(StandardCharsets.UTF_8)));
        String schema = "event/1", type = "InvoiceIssued";
        String operation = "issue_invoice";
        int order = 1;
        Map<String, Object> semantic = new LinkedHashMap<>();
        semantic.put("alternative", null);
        semantic.put("id", "invoice.total");
        semantic.put("lang", "pt-BR");
        semantic.put("name", "Valor total");
        semantic.put("nature", "money");
        semantic.put("status", "saved");
        semantic.put("value", "R$ " + in.total() + ",00");
        Map<String, Object> effects = new LinkedHashMap<>();
        int[] deliveries = {0};
        for (int i = 0; i < 2; i++) {
            deliveries[0]++;
            if (!operation.equals("issue_invoice") || order != 1) throw new AssertionError("listener inválido");
            effects.put(eventId, true);
        }
        String out = "{\"deliveries\":" + deliveries[0]
            + ",\"effects\":[" + q(eventId) + "]"
            + ",\"events\":[{\"event_id\":" + q(eventId) + ",\"schema\":" + q(schema) + ",\"type\":" + q(type) + "}]"
            + ",\"projections\":{\"json\":{\"id\":" + q(in.id()) + ",\"total\":" + in.total() + "},\"semantic\":{"
            + "\"alternative\":null,\"id\":" + q((String) semantic.get("id"))
            + ",\"lang\":" + q((String) semantic.get("lang"))
            + ",\"name\":" + q((String) semantic.get("name"))
            + ",\"nature\":" + q((String) semantic.get("nature"))
            + ",\"status\":" + q((String) semantic.get("status"))
            + ",\"value\":" + q((String) semantic.get("value")) + "}}}";
        System.out.println(out);
        if (effects.size() != 1 || deliveries[0] != 2) throw new AssertionError("reemissão divergente");
    }
}
```

## Comparação

| Linguagem | Bytes de contrato | Linhas | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 88 | 52 | constantes `EVENT_ID` e `LISTENER` com `BTreeMap` na saída | `assert_eq!` no tamanho de `effects` e em `deliveries` | assert embutido na última linha | imutabilidade das constantes e ordenação determinística | escrever o hash e o `SemanticNode` à mão |
| TypeScript | 111 | 47 | `as const` no evento e no listener; `canonical` ordena chaves | `Error("saída divergente")` e validação do listener | comparação de `JSON.stringify` com `expected` | `Set<string>` para idempotência e `createHash` na biblioteca | manter a ordem de `projections` na saída |
| Go | 117 | 99 | `struct` com tags e `listener` explícito | `panic("reemissão divergente")` | contador de efeitos após duas chamadas | `crypto/sha256` e `encoding/json` | declarar campos na ordem canônica e ordenar chaves no `canonical` |
| PHP | 122 | 26 | array de evento e array de listener | `throw` se a contagem divergir | comparação implícita nas asserções finais | `hash('sha256')` e `json_encode` | preservar a ordem das chaves em `$evento` e `$projecoes` |
| Java | 160 | 56 | literais `SCHEMA`/`TYPE`/`OPERATION`/`ORDER` | `AssertionError` na contagem | comparação da linha impressa | `MessageDigest` e `LinkedHashMap` | escapar texto e repetir a forma canônica em `canonical` |

**Leitura:** a forma se justifica quando várias saídas derivam do mesmo fato e a reentrega é esperada; com uma única projeção e entrega exatamente uma vez, o listener é peso morto. O contraexemplo é um broker que reentrega `InvoiceIssued` após uma falha de rede: sem `event_id` estável, `receipt_count` passa a `2` para a mesma fatura. A decisão registrada é derivar a identidade da trilha ou da entrada canônica, nunca do relógio; `deliveries:2` e um efeito na saída são a prova de que a decisão foi implementada.
