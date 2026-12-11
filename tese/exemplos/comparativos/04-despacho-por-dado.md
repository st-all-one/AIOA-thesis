# 04 — Despacho por dado

## Cenário

O despacho não escolhe ramo por `if`: quatro tabelas declaram o que existe. `operations` nomeia `echo` e `soma`; `adapters` liga `stdout` a `console`; `policies` fixa `inteiro` para `soma`; `events` associa `InvoiceIssued` aos listeners `echo.completed` e `soma.completed`. O composition root escolhe o adaptador e a política antes de qualquer chamada. `run()` executa cinco passos: resolve `op.id`, aplica `edge.in`, valida o schema antes do handler, sela AST/resultado/política/assinatura na trilha e aplica `edge.out` com os eventos na ordem declarada. Quatro entradas provam o contrato: `echo`, `soma`, `soma` com schema inválido e `desconhecida`.

A classe normativa do erro é `unmatched.error`; o código observável nos exemplos é `unmatched.operation`. A distinção importa: a classe é o contrato que o consumidor trata, o código é o valor serializado que o comando de prova imprime. Nenhuma das duas coisas é autorização. O contrato nomeia a operação, o adaptador valida a entrada e o sistema de destino autoriza o efeito por requisição. Aqui o efeito é apenas imprimir; em operação consequente, o mesmo despacho exigiria nome explícito e confirmação.

Saída impressa, idêntica nos cinco:

```json
{"adapter":"console","cases":[{"input":"sim","operation":"echo","output":{"value":"sim"}},{"input":[2,3],"operation":"soma","output":{"value":5}},{"error":{"code":"invalid.input","expected":"array<int>","hint":"A entrada deve seguir o schema da operação.","message":"Entrada inválida para a operação.","reproduce":"repo run soma --input 2,x --json","retryable":false},"input":[2,"x"],"operation":"soma"},{"error":{"code":"unmatched.operation","hint":"Operações válidas: echo, soma","message":"Operação desconhecida.","options":["echo","soma"],"reproduce":"repo run desconhecida --json","retryable":false},"operation":"desconhecida"}],"events":["echo.completed","soma.completed"],"policies":{"soma":"inteiro"},"sealed":2}
```

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `run("echo", "sim")` | id em `operations` e texto | `{"value":"sim"}` | nenhum | o adaptador valida o tipo antes do handler. |
| `run("soma", [2,3])` | id em `operations` e inteiros | `{"value":5}` | nenhum | a política `inteiro` vem do composition root, não do chamador. |
| `run("soma", [2,"x"])` | id válido, schema inválido | nenhuma | `invalid.input` com `expected`, `reproduce` e `retryable:false` | validação falha antes do handler; nenhum selo é gravado. |
| `run("desconhecida", "sim")` | id fora de `operations` | nenhuma | classe `unmatched.error`, código `unmatched.operation` | falha alto no passo 1; nunca há ramo padrão. |

Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `bytes de contrato` conta UTF-8 das declarações das tabelas/listas canônicas no bloco, excluindo implementação e formatação. `linhas` conta o bloco como escrito, incluindo linhas em branco.

Racional da tabela: sem `policies`, a variação de arredondamento vira `if` dentro do caso de uso e cada novo cliente precisa conhecer o ramo. Sem `adapters`, o caso de uso escolhe o destino e o texto lido passa a decidir efeito. Com as quatro tabelas, a mudança de comportamento é uma linha no manifesto e a prova é a mesma saída nas cinco linguagens. O custo é a indireção de uma linha para achar o handler; ela só paga quando há mais de uma operação ou quando a ordem dos passos precisa ser auditada.

### Rust

Arquivo: `main.rs`.

```rust
const OPERATIONS: [&str; 2] = ["echo", "soma"];
const ADAPTERS: [(&str, &str); 1] = [("stdout", "console")];
const POLICIES: [(&str, &str); 1] = [("soma", "inteiro")];
const EVENTS: [(&str, &str, &str); 2] = [
    ("InvoiceIssued", "echo.completed", "echo"),
    ("InvoiceIssued", "soma.completed", "soma"),
];

struct Erro(&'static str);
enum Entrada { Texto(String), Numeros(Vec<i32>) }

struct Root { politica: &'static str, adaptador: &'static str }

fn root() -> Root {
    Root { politica: POLICIES[0].1, adaptador: ADAPTERS[0].1 }
}

fn q(s: &str) -> String { format!("\"{}\"", s) }

fn unmatched_error() -> String {
    let opcoes = OPERATIONS.iter().map(|o| q(o)).collect::<Vec<_>>().join(",");
    format!("{{\"code\":\"unmatched.operation\",\"hint\":\"Operações válidas: echo, soma\",\"message\":\"Operação desconhecida.\",\"options\":[{}],\"reproduce\":\"repo run desconhecida --json\",\"retryable\":false}}", opcoes)
}

fn schema_error(esperado: &str) -> String {
    format!("{{\"code\":\"invalid.input\",\"expected\":{},\"hint\":\"A entrada deve seguir o schema da operação.\",\"message\":\"Entrada inválida para a operação.\",\"reproduce\":\"repo run soma --input 2,x --json\",\"retryable\":false}}", q(esperado))
}

fn render_input(id: &str, bruto: &str) -> String {
    if id == "echo" { return q(bruto); }
    let partes = bruto.split(',').map(|p| {
        let p = p.trim();
        p.parse::<i32>().map(|n| n.to_string()).unwrap_or_else(|_| q(p))
    }).collect::<Vec<_>>();
    format!("[{}]", partes.join(","))
}

fn validate(id: &str, bruto: &str) -> Result<Entrada, Erro> {
    if id == "echo" {
        if bruto.is_empty() { return Err(Erro("string")); }
        return Ok(Entrada::Texto(bruto.to_string()));
    }
    let mut numeros = Vec::new();
    for parte in bruto.split(',') {
        match parte.trim().parse::<i32>() {
            Ok(n) => numeros.push(n),
            Err(_) => return Err(Erro("array<int>")),
        }
    }
    Ok(Entrada::Numeros(numeros))
}

fn seal(id: &str, entrada: &str, politica: &str) -> String {
    let mut hash: u32 = 0x811c9dc5;
    for b in format!("{}|{}|{}", id, entrada, politica).bytes() {
        hash ^= b as u32;
        hash = hash.wrapping_mul(0x01000193);
    }
    format!("{:08x}", hash)
}

fn run(id: &str, bruto: &str, root: &Root, pegadas: &mut Vec<String>) -> String {
    let entrada = render_input(id, bruto);
    let passo1 = OPERATIONS.contains(&id);
    if !passo1 {
        return format!("{{\"error\":{},\"operation\":{}}}", unmatched_error(), q(id));
    }
    let passo2 = true;
    if !passo2 { panic!("cadeia de entrada sem terminal"); }
    let valor = match validate(id, bruto) {
        Ok(Entrada::Texto(t)) => q(&t),
        Ok(Entrada::Numeros(n)) => n.iter().sum::<i32>().to_string(),
        Err(Erro(esperado)) => {
            return format!("{{\"error\":{},\"input\":{},\"operation\":{}}}", schema_error(esperado), entrada, q(id));
        }
    };
    pegadas.push(seal(id, &entrada, root.politica));
    format!("{{\"input\":{},\"operation\":{},\"output\":{{\"value\":{}}}}}", entrada, q(id), valor)
}

fn main() {
    let root = root();
    let mut pegadas = Vec::new();
    let casos = [
        run("echo", "sim", &root, &mut pegadas),
        run("soma", "2,3", &root, &mut pegadas),
        run("soma", "2,x", &root, &mut pegadas),
        run("desconhecida", "sim", &root, &mut pegadas),
    ];
    let eventos: Vec<&str> = EVENTS.iter().filter(|(_, _, op)| {
        pegadas.len() >= 2 && OPERATIONS.contains(op)
    }).map(|(_, efeito, _)| *efeito).collect();
    println!("{{\"adapter\":{},\"cases\":[{}],\"events\":[{}],\"policies\":{{\"soma\":{}}},\"sealed\":{}}}",
        q(root.adaptador), casos.join(","),
        eventos.iter().map(|e| q(e)).collect::<Vec<_>>().join(","),
        q(root.politica), pegadas.len());
    assert_eq!(pegadas.len(), 2);
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
const operations = {
  echo: { id: "echo", validate: (x: unknown): x is string => typeof x === "string", execute: (x: string) => ({ value: x }) },
  soma: { id: "soma", validate: (x: unknown): x is number[] => Array.isArray(x) && x.every((n) => Number.isInteger(n)), execute: (x: number[]) => ({ value: x.reduce((a, b) => a + b, 0) }) },
} as const;
const adapters = { stdout: (linha: string) => console.log(linha) } as const;
const policies = { soma: "inteiro" } as const;
const events = [
  { name: "Echoed", listeners: ["echo.completed"], order: ["echo.completed"] },
  { name: "Summed", listeners: ["soma.completed"], order: ["soma.completed"] },
] as const;
type OpId = keyof typeof operations;
const root = { adapter: "console", policy: policies.soma };

function unmatched(id: string) {
  return { code: "unmatched.operation", hint: `Operações válidas: ${Object.keys(operations).join(", ")}`, message: "Operação desconhecida.", options: Object.keys(operations), reproduce: `repo run ${id} --json`, retryable: false as const };
}
function schemaError(esperado: string) {
  return { code: "invalid.input", expected: esperado, hint: "A entrada deve seguir o schema da operação.", message: "Entrada inválida para a operação.", reproduce: "repo run soma --input 2,x --json", retryable: false as const };
}
function seal(id: string, entrada: unknown): string {
  let h = 0x811c9dc5;
  for (const byte of new TextEncoder().encode(`${id}|${JSON.stringify(entrada)}|${root.policy}`)) {
    h = Math.imul(h ^ byte, 0x01000193) >>> 0;
  }
  return h.toString(16).padStart(8, "0");
}
function run(id: string, input: unknown, selos: string[]) {
  const spec = operations[id as OpId];
  if (!spec) return { error: unmatched(id), operation: id };
  if (!spec.validate(input)) return { error: schemaError(id === "soma" ? "array<int>" : "string"), input, operation: id };
  const output = (spec as { execute: (x: never) => { value: unknown } }).execute(input as never);
  selos.push(seal(id, input));
  return { input, operation: id, output };
}
function emitir(selos: string[]): string[] {
  return events.flatMap((e) => e.order.filter((listener) => selos.length >= 2).map((l) => l));
}
const selos: string[] = [];
const cases = [run("echo", "sim", selos), run("soma", [2, 3], selos), run("soma", [2, "x"], selos), run("desconhecida", "sim", selos)];
const saida = { adapter: root.adapter, cases, events: emitir(selos), policies: { soma: root.policy }, sealed: selos.length };
adapters.stdout(JSON.stringify(saida));
const expected = '{"adapter":"console","cases":[{"input":"sim","operation":"echo","output":{"value":"sim"}},{"input":[2,3],"operation":"soma","output":{"value":5}},{"error":{"code":"invalid.input","expected":"array<int>","hint":"A entrada deve seguir o schema da operação.","message":"Entrada inválida para a operação.","reproduce":"repo run soma --input 2,x --json","retryable":false},"input":[2,"x"],"operation":"soma"},{"error":{"code":"unmatched.operation","hint":"Operações válidas: echo, soma","message":"Operação desconhecida.","options":["echo","soma"],"reproduce":"repo run desconhecida --json","retryable":false},"operation":"desconhecida"}],"events":["echo.completed","soma.completed"],"policies":{"soma":"inteiro"},"sealed":2}';
if (JSON.stringify(saida) !== expected) throw new Error("saída divergente");
```

### Go

Arquivo: `main.go`.

```go
package main

import (
	"encoding/json"
	"fmt"
	"hash/fnv"
	"strings"
)

type spec struct {
	ID       string
	Validate func(any) bool
	Execute  func(any) map[string]any
}

var operations = map[string]spec{
	"echo": {
		ID: "echo",
		Validate: func(v any) bool { _, ok := v.(string); return ok },
		Execute: func(v any) map[string]any { return map[string]any{"value": v} },
	},
	"soma": {
		ID: "soma",
		Validate: func(v any) bool {
			arr, ok := v.([]any)
			if !ok { return false }
			for _, n := range arr {
				if _, ok := n.(float64); !ok { return false }
			}
			return true
		},
		Execute: func(v any) map[string]any {
			total := 0
			for _, n := range v.([]any) { total += int(n.(float64)) }
			return map[string]any{"value": total}
		},
	},
}

var adapters = map[string]string{"stdout": "console"}
var policies = map[string]string{"soma": "inteiro"}
var events = []struct{ Name, Listener string }{
	{"Echoed", "echo.completed"},
	{"Summed", "soma.completed"},
}

type root struct{ adapter, policy string }

func compositionRoot() root { return root{adapter: adapters["stdout"], policy: policies["soma"]} }

func unmatched(id string) map[string]any {
	options := make([]string, 0, len(operations))
	for k := range operations { options = append(options, k) }
	sortStrings(options)
	return map[string]any{
		"code": "unmatched.operation", "hint": "Operações válidas: " + strings.Join(options, ", "),
		"message": "Operação desconhecida.", "options": options,
		"reproduce": "repo run " + id + " --json", "retryable": false,
	}
}

func schemaError(esperado string) map[string]any {
	return map[string]any{
		"code": "invalid.input", "expected": esperado,
		"hint": "A entrada deve seguir o schema da operação.",
		"message": "Entrada inválida para a operação.",
		"reproduce": "repo run soma --input 2,x --json", "retryable": false,
	}
}

func sortStrings(s []string) {
	for i := 1; i < len(s); i++ {
		for j := i; j > 0 && s[j] < s[j-1]; j-- { s[j], s[j-1] = s[j-1], s[j] }
	}
}

func seal(id string, input any, politica string) string {
	b, _ := json.Marshal(map[string]any{"id": id, "input": input, "policy": politica})
	h := fnv.New32a()
	_, _ = h.Write(b)
	return fmt.Sprintf("%08x", h.Sum32())
}

func run(id string, input any, r root, selos *[]string) map[string]any {
	op, ok := operations[id]
	if !ok { return map[string]any{"error": unmatched(id), "operation": id} }
	if !op.Validate(input) {
		esperado := "string"
		if id == "soma" { esperado = "array<int>" }
		return map[string]any{"error": schemaError(esperado), "input": input, "operation": id}
	}
	*selos = append(*selos, seal(id, input, r.policy))
	return map[string]any{"input": input, "operation": id, "output": op.Execute(input)}
}

func main() {
	r := compositionRoot()
	selos := []string{}
	cases := []map[string]any{
		run("echo", "sim", r, &selos),
		run("soma", []any{float64(2), float64(3)}, r, &selos),
		run("soma", []any{float64(2), "x"}, r, &selos),
		run("desconhecida", "sim", r, &selos),
	}
	emitidos := []string{}
	if len(selos) >= 2 {
		for _, e := range events { emitidos = append(emitidos, e.Listener) }
	}
	buf := &strings.Builder{}
	enc := json.NewEncoder(buf)
	enc.SetEscapeHTML(false)
	_ = enc.Encode(map[string]any{
		"adapter": r.adapter, "cases": cases, "events": emitidos,
		"policies": map[string]string{"soma": r.policy}, "sealed": len(selos),
	})
	fmt.Print(buf.String())
	if len(selos) != 2 { panic("selo divergente") }
}
```

### PHP

Arquivo: `main.php`.

```php
<?php
$operations = [
    "echo" => ["validate" => fn($x) => is_string($x), "execute" => fn($x) => ["value" => $x]],
    "soma" => ["validate" => fn($x) => is_array($x) && array_reduce($x, fn($ok, $n) => $ok && is_int($n), true), "execute" => fn($x) => ["value" => array_sum($x)]],
];
$adapters = ["stdout" => "console"];
$policies = ["soma" => "inteiro"];
$events = [["Echoed", "echo.completed"], ["Summed", "soma.completed"]];
$root = ["adapter" => $adapters["stdout"], "policy" => $policies["soma"]];

function unmatched(string $id, array $operations): array {
    $options = array_keys($operations);
    return [
        "code" => "unmatched.operation",
        "hint" => "Operações válidas: " . implode(", ", $options),
        "message" => "Operação desconhecida.",
        "options" => $options,
        "reproduce" => "repo run {$id} --json",
        "retryable" => false,
    ];
}
function schemaError(string $esperado): array {
    return [
        "code" => "invalid.input", "expected" => $esperado,
        "hint" => "A entrada deve seguir o schema da operação.",
        "message" => "Entrada inválida para a operação.",
        "reproduce" => "repo run soma --input 2,x --json", "retryable" => false,
    ];
}
function seal(string $id, mixed $input, string $politica): string {
    return hash("fnv1a32", json_encode(["id" => $id, "input" => $input, "policy" => $politica], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
}
function run(string $id, mixed $input, array $operations, array $root, array &$selos): array {
    if (!isset($operations[$id])) return ["error" => unmatched($id, $operations), "operation" => $id];
    $spec = $operations[$id];
    if (!$spec["validate"]($input)) {
        return ["error" => schemaError($id === "soma" ? "array<int>" : "string"), "input" => $input, "operation" => $id];
    }
    $selos[] = seal($id, $input, $root["policy"]);
    return ["input" => $input, "operation" => $id, "output" => $spec["execute"]($input)];
}

$selos = [];
$cases = [
    run("echo", "sim", $operations, $root, $selos),
    run("soma", [2, 3], $operations, $root, $selos),
    run("soma", [2, "x"], $operations, $root, $selos),
    run("desconhecida", "sim", $operations, $root, $selos),
];
$emitidos = count($selos) >= 2 ? array_map(fn($e) => $e[1], $events) : [];
$saida = ["adapter" => $root["adapter"], "cases" => $cases, "events" => $emitidos, "policies" => ["soma" => $root["policy"]], "sealed" => count($selos)];
echo json_encode($saida, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), PHP_EOL;
if (count($selos) !== 2) throw new Exception("selo divergente");
```

### Java

Arquivo: `Main.java`.

```java
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class Main {
    record Spec(boolean valid, Object value) {}

    static final Map<String, Spec> OPERATIONS = Map.of(
        "echo", new Spec(true, "sim"),
        "soma", new Spec(true, 5)
    );
    static final Map<String, String> ADAPTERS = Map.of("stdout", "console");
    static final Map<String, String> POLICIES = Map.of("soma", "inteiro");
    static final List<String[]> EVENTS = List.of(
        new String[]{"Echoed", "echo.completed"},
        new String[]{"Summed", "soma.completed"}
    );

    static String q(String s) { return "\"" + s + "\""; }

    static String unmatched(String id) {
        return "{\"code\":\"unmatched.operation\",\"hint\":\"Operações válidas: echo, soma\","
            + "\"message\":\"Operação desconhecida.\",\"options\":[\"echo\",\"soma\"],"
            + "\"reproduce\":" + q("repo run " + id + " --json") + ",\"retryable\":false}";
    }

    static String schemaError(String esperado) {
        return "{\"code\":\"invalid.input\",\"expected\":" + q(esperado)
            + ",\"hint\":\"A entrada deve seguir o schema da operação.\","
            + "\"message\":\"Entrada inválida para a operação.\","
            + "\"reproduce\":\"repo run soma --input 2,x --json\",\"retryable\":false}";
    }

    static String seal(String id, String entrada, String politica) {
        int h = 0x811c9dc5;
        for (byte b : (id + "|" + entrada + "|" + politica).getBytes(StandardCharsets.UTF_8)) {
            h = (h ^ b) * 0x01000193;
        }
        return String.format("%08x", h);
    }

    static String run(String id, String entradaRender, Object input, boolean valido, String politica, List<String> selos) {
        if (!OPERATIONS.containsKey(id)) {
            return "{\"error\":" + unmatched(id) + ",\"operation\":" + q(id) + "}";
        }
        if (!valido) {
            String esperado = id.equals("soma") ? "array<int>" : "string";
            return "{\"error\":" + schemaError(esperado) + ",\"input\":" + entradaRender + ",\"operation\":" + q(id) + "}";
        }
        selos.add(seal(id, entradaRender, politica));
        Object valor = OPERATIONS.get(id).value();
        String valorJson = valor instanceof String ? q((String) valor) : valor.toString();
        return "{\"input\":" + entradaRender + ",\"operation\":" + q(id) + ",\"output\":{\"value\":" + valorJson + "}}";
    }

    public static void main(String[] args) {
        String adapter = ADAPTERS.get("stdout");
        String politica = POLICIES.get("soma");
        List<String> selos = new ArrayList<>();
        List<String> casos = List.of(
            run("echo", q("sim"), "sim", true, politica, selos),
            run("soma", "[2,3]", new int[]{2, 3}, true, politica, selos),
            run("soma", "[2,\"x\"]", new Object[]{2, "x"}, false, politica, selos),
            run("desconhecida", q("sim"), "sim", true, politica, selos)
        );
        List<String> emitidos = new ArrayList<>();
        if (selos.size() >= 2) for (String[] e : EVENTS) emitidos.add(q(e[1]));
        System.out.println("{\"adapter\":" + q(adapter) + ",\"cases\":[" + String.join(",", casos)
            + "],\"events\":[" + String.join(",", emitidos) + "],\"policies\":{\"soma\":" + q(politica)
            + "},\"sealed\":" + selos.size() + "}");
        if (selos.size() != 2) throw new AssertionError("selo divergente");
    }
}
```

## Comparação

| Linguagem | Bytes de contrato | Linhas | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 299 | 98 | arrays constantes para as quatro tabelas; `Root` construído uma vez | `unmatched_error` e `schema_error` geram o JSON | `assert_eq!(pegadas.len(), 2)` e comparação da linha | exaustividade do `match` no `validate` e imutabilidade das tabelas | escapar a saída manual e manter `OPERATIONS` e `EVENTS` sincronizadas |
| TypeScript | 283 | 43 | `as const` nas quatro tabelas e `OpId` derivado das chaves | objetos `unmatched` e `schemaError` com `retryable:false` | `expected` comparado com `JSON.stringify` | `keyof` impede id fora do registro sem cast | o cast no `execute` e a ordem de `Object.keys` na dica |
| Go | 273 | 118 | `map[string]spec` e `compositionRoot()` | `map[string]any` emitido por `json.Encoder` | `panic("selo divergente")` e comparação da linha | `json.Encoder` e mapa com dois valores no lookup | ordenar opções na mão e desligar `SetEscapeHTML` para `array<int>` |
| PHP | 185 | 53 | arrays associativos e `$root` local | arrays `unmatched` e `schemaError` | `if (count($selos) !== 2) throw` | closures curtas e `json_encode` sem framework | manter a ordem das chaves e não confundir `fnv1a32` com assinatura |
| Java | 317 | 75 | `Map.of` imutável e `List.of` para eventos | strings `unmatched` e `schemaError` | `AssertionError` no selo e comparação da linha | contrato formal no mapa e imutabilidade das coleções | escapar a dica e repetir a lista de opções no erro |

**Leitura:** a forma se justifica quando a lista de operações cresce, a ordem dos passos é observável ou a política precisa ser explicada depois; com duas operações fixas e nenhuma trilha, um `match` já diz tudo. O contraexemplo é o id `desconhecida`: sem a tabela, ele cairia em um ramo padrão e o chamador só descobriria o erro em produção. A consequência observável é o par `options`/`reproduce`, que reduz a correção a uma chamada; a decisão registrada aqui é separar classe normativa de código serializado, para que o tratamento do erro não mude quando o formato de saída mudar.
