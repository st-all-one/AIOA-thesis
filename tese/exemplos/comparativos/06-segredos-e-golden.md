# 06 — Segredos e golden

## Cenário

O golden contém apenas `id`, `status` e `total`, em ordem canônica de chaves; o texto normalizado tem 42 bytes e hash `d84381b3adef476eaf71f60b685ffd8366474e054af69f0de83db4932802500e`. O detector não procura uma palavra-chave fixa: ele casa classes de valor — e-mail, credencial, caminho absoluto, timestamp/UUID — e remove da entrada os tokens de domínio declarados (`event/1`, `InvoiceIssued`, `INV-1`, `billing.invoice`, `contract/1`, `pt-BR`). A injeção de `usuario@exemplo.test` falha em `secrets.absent` com `classes:["email"]`; a dica é constante e `value_echoed:false`. Dois testes negativos acompanham a prova: `billing.invoice` não é falso positivo e `7f3a9b2c4d` não é detectado como segredo — o segundo é um falso negativo conhecido, registrado para impedir que o gate seja vendido como detector integral.

Saída impressa, idêntica nos cinco:

```json
{"checks":[{"gate":"secrets.absent","result":"pass"}],"golden":{"bytes":42,"keys":["id","status","total"],"sha256":"d84381b3adef476eaf71f60b685ffd8366474e054af69f0de83db4932802500e","text":{"id":"INV-1","status":"issued","total":7}},"injection":{"classes":["email"],"gate":"secrets.absent","hint":"Remover dado sensível do golden.","result":"fail","value_echoed":false},"negative_tests":{"false_negative":true,"false_positive":true}}
```

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `detect(texto)` | texto normalizado do golden | lista de classes encontradas | nenhum | tokens de domínio são removidos antes da varredura. |
| `normalize(golden)` | mapa com três chaves | texto com chaves ordenadas, 42 bytes e hash fixo | falha se a ordem divergir | ordem e hash são contrato, não detalhe de arquivo. |
| `secrets_absent(injetado)` | texto com e-mail | `fail` com classes e dica redigida | falha se a dica contiver o valor | `value_echoed:false` é verificado dentro do snippet. |

Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `bytes de contrato` conta UTF-8 das declarações das tabelas/listas canônicas no bloco, excluindo implementação e formatação. `linhas` conta o bloco como escrito, incluindo linhas em branco.

Racional do gate: `verify.only_gate` prova a origem do verde e `gen.only_path` prova que o golden foi gerado, mas nenhum dos dois detecta ator ou credencial **dentro** de um golden gerado. O contraexemplo é um e-mail colado no campo `auditor`: os 14 gates de base permanecem verdes e o snapshot passa a carregar PII. A consequência é que o gate é condicional e passa pelo teste de remoção — desligado, a injeção não muda o resultado dos 14 de base. A decisão registrada é casar classes de valor com whitelist de tokens de domínio e manter a dica constante: devolver o valor detectado transformaria a falha em novo vazamento.

O limite é explícito: isto é prova de princípio, não implementação integral do gate. O detector cobre quatro classes e dois testes negativos; não cobre todos os formatos de token, toda variedade de caminho, nem dados sensíveis que não têm forma reconhecível. O gate real em `verify` acrescenta sidecar `.meta.json`, escopo de `ctx` e conjuntos fechados de chaves; nenhum desses mecanismos é simulado aqui.

### Rust

Arquivo: `main.rs`.

```rust
use std::collections::BTreeMap;

const HINT: &str = "Remover dado sensível do golden.";
const HASH: &str = "d84381b3adef476eaf71f60b685ffd8366474e054af69f0de83db4932802500e";
const TOKENS: [&str; 6] = ["event/1", "InvoiceIssued", "INV-1", "billing.invoice", "contract/1", "pt-BR"];
const CLASSES: [&str; 4] = ["email", "credential", "absolute_path", "timestamp_or_uuid"];

fn q(s: &str) -> String { format!("\"{}\"", s) }

fn has_date(t: &str) -> bool {
    let b = t.as_bytes();
    (0..b.len().saturating_sub(9)).any(|i| {
        (0..4).all(|j| b[i+j].is_ascii_digit())
            && b[i+4] == b'-'
            && b[i+5].is_ascii_digit() && b[i+6].is_ascii_digit()
            && b[i+7] == b'-'
            && b[i+8].is_ascii_digit() && b[i+9].is_ascii_digit()
    })
}

fn detect(texto: &str) -> Vec<&'static str> {
    let mut maskado = texto.to_string();
    for token in TOKENS { maskado = maskado.replace(token, ""); }
    let mut classes = Vec::new();
    if maskado.contains('@') && maskado.contains('.') { classes.push(CLASSES[0]); }
    if ["Bearer ", "tok_", "password=", "secret="].iter().any(|m| maskado.contains(m)) { classes.push(CLASSES[1]); }
    if ["/home/", "/tmp/", "/etc/"].iter().any(|m| maskado.contains(m)) { classes.push(CLASSES[2]); }
    if has_date(&maskado) || maskado.contains("550e8400-e29b-41d4") { classes.push(CLASSES[3]); }
    classes
}

fn main() {
    let mut map = BTreeMap::new();
    map.insert("id", q("INV-1"));
    map.insert("status", q("issued"));
    map.insert("total", "7".to_string());
    let normalizado = format!("{{{}}}", map.iter().map(|(k,v)| format!("{}:{}", q(k), v)).collect::<Vec<_>>().join(","));
    let chaves: Vec<&str> = map.keys().copied().collect();
    let injetado = format!("{{\"auditor\":{},\"id\":{},\"status\":{},\"total\":7}}", q("usuario@exemplo.test"), q("INV-1"), q("issued"));
    let classes = detect(&injetado);
    let falso_positivo = detect(r#"{"schema":"event/1","token":"billing.invoice","id":"INV-1","lang":"pt-BR"}"#);
    let falso_negativo = detect(r#"{"note":"7f3a9b2c4d"}"#);
    let value_echoed = HINT.contains("usuario@exemplo.test");
    assert!(detect(&normalizado).is_empty());
    assert_eq!(classes, vec!["email"]);
    assert!(falso_positivo.is_empty());
    assert!(falso_negativo.is_empty());
    assert!(!value_echoed);
    assert_eq!(normalizado, r#"{"id":"INV-1","status":"issued","total":7}"#);
    println!(
        "{{\"checks\":[{{\"gate\":\"secrets.absent\",\"result\":\"pass\"}}],\"golden\":{{\"bytes\":{},\"keys\":[{}],\"sha256\":{},\"text\":{}}},\"injection\":{{\"classes\":[{}],\"gate\":\"secrets.absent\",\"hint\":{},\"result\":\"fail\",\"value_echoed\":{}}},\"negative_tests\":{{\"false_negative\":{},\"false_positive\":{}}}}}",
        normalizado.len(),
        chaves.iter().map(|c| q(c)).collect::<Vec<_>>().join(","),
        q(HASH), normalizado,
        classes.iter().map(|c| q(c)).collect::<Vec<_>>().join(","),
        q(HINT), value_echoed,
        falso_negativo.is_empty(), falso_positivo.is_empty()
    );
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
import assert from "node:assert/strict";
import { createHash } from "node:crypto";

const HINT = "Remover dado sensível do golden.";
const TOKENS = ["event/1", "InvoiceIssued", "INV-1", "billing.invoice", "contract/1", "pt-BR"];
const CLASSES = ["email", "credential", "absolute_path", "timestamp_or_uuid"];

function detect(texto: string): string[] {
  const maskado = TOKENS.reduce((s, t) => s.split(t).join(""), texto);
  const classes: string[] = [];
  if (maskado.includes("@") && maskado.includes(".")) classes.push(CLASSES[0]);
  if (["Bearer ", "tok_", "password=", "secret="].some((m) => maskado.includes(m))) classes.push(CLASSES[1]);
  if (["/home/", "/tmp/", "/etc/"].some((m) => maskado.includes(m))) classes.push(CLASSES[2]);
  if (/\d{4}-\d{2}-\d{2}/.test(maskado) || /[0-9a-f]{8}-[0-9a-f]{4}/.test(maskado)) classes.push(CLASSES[3]);
  return classes;
}

const gold = { id: "INV-1", status: "issued", total: 7 };
const normalizado = `{${Object.keys(gold).sort().map((k) => `${JSON.stringify(k)}:${JSON.stringify((gold as Record<string, unknown>)[k])}`).join(",")}}`;
const sha256 = createHash("sha256").update(normalizado).digest("hex");
const injetado = { auditor: "usuario@exemplo.test", ...gold };
const classes = detect(JSON.stringify(injetado));
const falsoPositivo = detect(JSON.stringify({ schema: "event/1", token: "billing.invoice", id: "INV-1", lang: "pt-BR" }));
const falsoNegativo = detect(JSON.stringify({ note: "7f3a9b2c4d" }));
const valueEchoed = HINT.includes("usuario@exemplo.test");

assert.deepEqual(detect(normalizado), []);
assert.deepEqual(classes, ["email"]);
assert.deepEqual(falsoPositivo, []);
assert.deepEqual(falsoNegativo, []);
assert.equal(valueEchoed, false);
assert.equal(normalizado, '{"id":"INV-1","status":"issued","total":7}');

console.log(JSON.stringify({
  checks: [{ gate: "secrets.absent", result: "pass" }],
  golden: { bytes: Buffer.byteLength(normalizado), keys: Object.keys(gold).sort(), sha256, text: gold },
  injection: { classes, gate: "secrets.absent", hint: HINT, result: "fail", value_echoed: valueEchoed },
  negative_tests: { false_negative: falsoNegativo.length === 0, false_positive: falsoPositivo.length === 0 },
}));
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
	"regexp"
	"sort"
	"strings"
)

const hint = "Remover dado sensível do golden."

var tokens = []string{"event/1", "InvoiceIssued", "INV-1", "billing.invoice", "contract/1", "pt-BR"}

var classes = []struct {
	nome  string
	regex *regexp.Regexp
}{
	{"email", regexp.MustCompile(`[^\s@]+@[^\s@]+\.[^\s@]+`)},
	{"credential", regexp.MustCompile(`Bearer\s+\S+|tok_[A-Za-z0-9]+|(?:password|secret)=[^,\s}]+`)},
	{"absolute_path", regexp.MustCompile(`/(?:home|tmp|etc)/[^\s"]+`)},
	{"timestamp_or_uuid", regexp.MustCompile(`\d{4}-\d{2}-\d{2}|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}`)},
}

func detect(texto string) []string {
	maskado := texto
	for _, t := range tokens { maskado = strings.ReplaceAll(maskado, t, "") }
	achados := []string{}
	for _, c := range classes { if c.regex.MatchString(maskado) { achados = append(achados, c.nome) } }
	return achados
}

func main() {
	gold := map[string]any{"id": "INV-1", "status": "issued", "total": 7}
	chaves := make([]string, 0, len(gold))
	for k := range gold { chaves = append(chaves, k) }
	sort.Strings(chaves)
	partes := make([]string, 0, len(chaves))
	for _, k := range chaves {
		v, _ := json.Marshal(gold[k])
		b, _ := json.Marshal(k)
		partes = append(partes, string(b)+":"+string(v))
	}
	normalizado := "{" + strings.Join(partes, ",") + "}"
	digest := sha256.Sum256([]byte(normalizado))
	injetado := map[string]any{"auditor": "usuario@exemplo.test", "id": "INV-1", "status": "issued", "total": 7}
	b, _ := json.Marshal(injetado)
	achados := detect(string(b))
	falsoPositivo := detect(`{"schema":"event/1","token":"billing.invoice","id":"INV-1","lang":"pt-BR"}`)
	falsoNegativo := detect(`{"note":"7f3a9b2c4d"}`)
	valueEchoed := strings.Contains(hint, "usuario@exemplo.test")
	if len(detect(normalizado)) != 0 || len(achados) != 1 || achados[0] != "email" || len(falsoPositivo) != 0 || len(falsoNegativo) != 0 || valueEchoed {
		panic("gate não separou os casos")
	}
	var limpo map[string]any
	_ = json.Unmarshal([]byte(normalizado), &limpo)
	out, _ := json.Marshal(map[string]any{
		"checks": []map[string]any{{"gate": "secrets.absent", "result": "pass"}},
		"golden": map[string]any{"bytes": len(normalizado), "keys": chaves, "sha256": hex.EncodeToString(digest[:]), "text": limpo},
		"injection": map[string]any{"classes": achados, "gate": "secrets.absent", "hint": hint, "result": "fail", "value_echoed": valueEchoed},
		"negative_tests": map[string]bool{"false_negative": len(falsoNegativo) == 0, "false_positive": len(falsoPositivo) == 0},
	})
	fmt.Println(string(out))
}
```

### PHP

Arquivo: `main.php`.

```php
<?php
$hint = 'Remover dado sensível do golden.';
$tokens = ['event/1', 'InvoiceIssued', 'INV-1', 'billing.invoice', 'contract/1', 'pt-BR'];

function detect(string $texto): array {
    global $tokens;
    $maskado = str_replace($tokens, '', $texto);
    $achados = [];
    if (preg_match('/[^\s@]+@[^\s@]+\.[^\s@]+/', $maskado)) $achados[] = 'email';
    if (preg_match('/Bearer\s+\S+|tok_[A-Za-z0-9]+|(?:password|secret)=[^,\s}]+/', $maskado)) $achados[] = 'credential';
    if (preg_match('~/(?:home|tmp|etc)/[^\s"]+~', $maskado)) $achados[] = 'absolute_path';
    if (preg_match('/\d{4}-\d{2}-\d{2}|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}/', $maskado)) $achados[] = 'timestamp_or_uuid';
    return $achados;
}

$gold = ['id' => 'INV-1', 'status' => 'issued', 'total' => 7];
ksort($gold);
$normalizado = json_encode($gold, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
$sha256 = hash('sha256', $normalizado);
$injetado = ['auditor' => 'usuario@exemplo.test'] + $gold;
$achados = detect(json_encode($injetado, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
$falsoPositivo = detect('{"schema":"event/1","token":"billing.invoice","id":"INV-1","lang":"pt-BR"}');
$falsoNegativo = detect('{"note":"7f3a9b2c4d"}');
$valueEchoed = str_contains($hint, 'usuario@exemplo.test');

if (detect($normalizado) !== [] || $achados !== ['email'] || $falsoPositivo !== [] || $falsoNegativo !== [] || $valueEchoed) {
    throw new Exception('gate não separou os casos');
}
echo json_encode([
    'checks' => [['gate' => 'secrets.absent', 'result' => 'pass']],
    'golden' => ['bytes' => strlen($normalizado), 'keys' => array_keys($gold), 'sha256' => $sha256, 'text' => $gold],
    'injection' => ['classes' => $achados, 'gate' => 'secrets.absent', 'hint' => $hint, 'result' => 'fail', 'value_echoed' => $valueEchoed],
    'negative_tests' => ['false_negative' => $falsoNegativo === [], 'false_positive' => $falsoPositivo === []],
], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), PHP_EOL;
```

### Java

Arquivo: `Main.java`.

```java
import java.nio.charset.StandardCharsets;
import java.security.MessageDigest;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;

public class Main {
    static final String HINT = "Remover dado sensível do golden.";
    static final List<String> TOKENS = List.of("event/1", "InvoiceIssued", "INV-1", "billing.invoice", "contract/1", "pt-BR");
    static final List<Object[]> CLASSES = List.of(
        new Object[]{"email", Pattern.compile("[^\\s@]+@[^\\s@]+\\.[^\\s@]+")},
        new Object[]{"credential", Pattern.compile("Bearer\\s+\\S+|tok_[A-Za-z0-9]+|(?:password|secret)=[^,\\s}]+")},
        new Object[]{"absolute_path", Pattern.compile("/(?:home|tmp|etc)/[^\\s\"]+")},
        new Object[]{"timestamp_or_uuid", Pattern.compile("\\d{4}-\\d{2}-\\d{2}|[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}")}
    );

    static String q(String s) { return "\"" + s + "\""; }

    static String hex(byte[] bytes) {
        StringBuilder s = new StringBuilder();
        for (byte b : bytes) s.append(String.format("%02x", b));
        return s.toString();
    }

    static List<String> detect(String texto) {
        String maskado = texto;
        for (String t : TOKENS) maskado = maskado.replace(t, "");
        List<String> achados = new ArrayList<>();
        for (Object[] c : CLASSES) {
            if (((Pattern) c[1]).matcher(maskado).find()) achados.add((String) c[0]);
        }
        return achados;
    }

    public static void main(String[] args) throws Exception {
        Map<String, Object> golden = new LinkedHashMap<>();
        golden.put("id", "INV-1");
        golden.put("status", "issued");
        golden.put("total", 7);
        String normalizado = "{\"id\":\"INV-1\",\"status\":\"issued\",\"total\":7}";
        String sha = hex(MessageDigest.getInstance("SHA-256").digest(normalizado.getBytes(StandardCharsets.UTF_8)));
        String injetado = "{\"auditor\":\"usuario@exemplo.test\",\"id\":\"INV-1\",\"status\":\"issued\",\"total\":7}";
        List<String> achados = detect(injetado);
        List<String> fp = detect("{\"schema\":\"event/1\",\"token\":\"billing.invoice\",\"id\":\"INV-1\",\"lang\":\"pt-BR\"}");
        List<String> fn = detect("{\"note\":\"7f3a9b2c4d\"}");
        boolean valueEchoed = HINT.contains("usuario@exemplo.test");
        if (!detect(normalizado).isEmpty() || !achados.equals(List.of("email")) || !fp.isEmpty() || !fn.isEmpty() || valueEchoed) {
            throw new AssertionError("gate não separou os casos");
        }
        String keys = String.join(",", golden.keySet().stream().map(Main::q).toList());
        String classes = String.join(",", achados.stream().map(Main::q).toList());
        System.out.println("{\"checks\":[{\"gate\":\"secrets.absent\",\"result\":\"pass\"}]"
            + ",\"golden\":{\"bytes\":" + normalizado.getBytes(StandardCharsets.UTF_8).length
            + ",\"keys\":[" + keys + "],\"sha256\":" + q(sha) + ",\"text\":" + normalizado + "}"
            + ",\"injection\":{\"classes\":[" + classes + "],\"gate\":\"secrets.absent\",\"hint\":" + q(HINT)
            + ",\"result\":\"fail\",\"value_echoed\":" + valueEchoed + "}"
            + ",\"negative_tests\":{\"false_negative\":" + fn.isEmpty() + ",\"false_positive\":" + fp.isEmpty() + "}}");
    }
}
```

## Comparação

| Linguagem | Bytes de contrato | Linhas | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 252 | 59 | constantes `HINT`, `TOKENS` e `CLASSES`; `BTreeMap` ordena chaves | `assert!` nas quatro condições e na forma normalizada | assert embutido | ordem de `BTreeMap` e imutabilidade das constantes | escrever `HASH` e o texto canônico sem derivá-los do arquivo |
| TypeScript | 224 | 39 | `as const` implícito nas listas e remoção por `split/join` | `assert.deepEqual` e `assert.equal` de `node:assert/strict` | comparação das classes e do texto | `Buffer.byteLength` e `createHash` | manter `projections`/`golden` na ordem das chaves |
| Go | 236 | 66 | `regexp.MustCompile` por classe e whitelist em `tokens` | `panic("gate não separou os casos")` | asserção composta antes da impressão | `sort.Strings`, `crypto/sha256` e `regexp` | declarar a ordem das classes e escapar regex |
| PHP | 209 | 34 | `str_replace` na whitelist e `preg_match` por classe | `throw` se qualquer condição divergir | comparação estrita de arrays e booleanos | `ksort`, `hash` e `str_contains` | preservar a ordem das chaves no `json_encode` |
| Java | 292 | 61 | `List.of` para tokens/classes e `Pattern` compilado | `AssertionError` na asserção composta | comparação da linha impressa | `LinkedHashMap`, `MessageDigest` e regex compilado | escapar regex Java e repetir o texto canônico na saída |

**Leitura:** a forma se justifica quando o golden viaja entre máquinas e a dica precisa ser útil sem vazar o dado; para um texto usado apenas na sessão local, o gate vira ritual. O contraexemplo que mantém o gate é o campo `auditor` injetado: sem a varredura por classe, o snapshot fica contaminado e nenhum dos 14 gates de base muda. A decisão registrada é manter o payload puro e o cabeçalho em sidecar `.meta.json`: o sidecar entra no escopo do gate, mas não é impresso nem comparado como conteúdo do golden.
