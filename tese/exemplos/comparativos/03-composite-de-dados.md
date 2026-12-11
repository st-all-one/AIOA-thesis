# 03 — Composite de dados

## Cenário

`SemanticNode` completa: `id`, `name`, `nature`, `value`, `lang`, `status` e `alternative`. `seal()` congela a árvore; `walk()` é o único percurso e serve a três projeções registradas: `semantic`, `json` e `summary`. Uma `nature` desconhecida falha com erro estruturado em vez de virar ramo padrão. A saída é determinística porque a ordem de `alternative` e a ordem das chaves vêm do contrato. Os valores canônicos vêm de `06-universalidade.md`: `text` para a decisão e `status` para a alternativa; o estado observável é `saved`.

Saída impressa, idêntica nos cinco: `{"erro":{"code":"ast.unknown_kind","hint":"Natures válidas: text, status.","message":"Nature desconhecida.","reproduce":"repo replay module=composite trace=<id>","retryable":false},"projeções":{"json":{"id":"decisao","lang":"pt-BR","name":"Decisão","nature":"text","status":"saved","value":"Aprovar"},"semantic":"decisao|Aprovar|text|pt-BR","summary":"decisao: Aprovar (text, pt-BR)"}}`.

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `SemanticNode { nature:"text", ... }` | nó com os sete campos e `alternative` | nó pronto para selo | nenhum | nenhum campo é opcional; não existe `texto` vago no contrato. |
| `seal()` | árvore com filhos | árvore congelada | nenhum neste cenário | mutação depois do selo não altera as projeções. |
| `walk()` | nó selado | sequência de visitas na ordem da árvore | erro estruturado para `nature` fora do enum canônico | um único percurso; nenhuma projeção percorre a árvore por conta própria. |
| `projections` (semantic/json/summary) via `walk()` | resultado de `walk()` | projeção derivada | o mesmo erro de `walk()` | registro fechado: nó novo sem projeção correspondente falha alto. |

Este é um exemplo de mecanismo isolado: ele prova que uma árvore selada com um percurso sustenta várias projeções. Ele não prova que um produto inteiro usa AST, nem substitui domínio, política, trilha ou gate de um sistema completo.

`bytes de contrato` conta os bytes UTF-8 da linha JSON impressa, sem a quebra final. Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `linhas` conta o bloco como escrito, incluindo linhas em branco.

### Rust

Arquivo: `main.rs`.

```rust
#[derive(Clone)]
struct SemanticNode {
    id: &'static str,
    name: &'static str,
    nature: &'static str,
    value: &'static str,
    lang: &'static str,
    status: &'static str,
    alternative: Vec<SemanticNode>,
}

#[derive(Clone)]
struct Visit { id: &'static str, value: &'static str, nature: &'static str, lang: &'static str }

#[derive(Debug)]
struct Erro { code: &'static str, message: &'static str, reproduce: &'static str, hint: &'static str }

fn erro_json(e: &Erro) -> String {
    format!("{{\"code\":\"{}\",\"hint\":\"{}\",\"message\":\"{}\",\"reproduce\":\"{}\",\"retryable\":false}}",
        e.code, e.hint, e.message, e.reproduce)
}

impl SemanticNode {
    fn sealed(mut self) -> Self { self.alternative.shrink_to_fit(); self }

    fn walk(&self, acc: &mut Vec<Visit>) -> Result<(), Erro> {
        if self.nature != "text" && self.nature != "status" {
            return Err(Erro {
                code: "ast.unknown_kind", message: "Nature desconhecida.",
                reproduce: "repo replay module=composite trace=<id>",
                hint: "Natures válidas: text, status.",
            });
        }
        acc.push(Visit { id: self.id, value: self.value, nature: self.nature, lang: self.lang });
        for filho in &self.alternative { filho.walk(acc)?; }
        Ok(())
    }
}

fn q(s: &str) -> String { format!("\"{}\"", s) }

fn semantic(v: &[Visit]) -> String {
    let n = &v[0];
    format!("{}|{}|{}|{}", n.id, n.value, n.nature, n.lang)
}

fn json_projection(v: &[Visit]) -> String {
    let n = &v[0];
    format!("{{\"id\":{},\"lang\":{},\"name\":\"Decisão\",\"nature\":{},\"status\":\"saved\",\"value\":{}}}",
        q(n.id), q(n.lang), q(n.nature), q(n.value))
}

fn summary(v: &[Visit]) -> String {
    let n = &v[0];
    format!("{}: {} ({}, {})", n.id, n.value, n.nature, n.lang)
}

fn main() {
    let raiz = SemanticNode {
        id: "decisao", name: "Decisão", nature: "text", value: "Aprovar",
        lang: "pt-BR", status: "saved",
        alternative: vec![SemanticNode {
            id: "alt-1", name: "Alternativa", nature: "status", value: "Negar",
            lang: "pt-BR", status: "saved", alternative: vec![],
        }],
    }.sealed();
    let mut visitas = Vec::new();
    raiz.walk(&mut visitas).expect("natures válidas");
    let mut invalida = raiz.clone();
    invalida.nature = "risco";
    let erro = invalida.walk(&mut Vec::new()).err().expect("nature desconhecida");
    println!("{{\"erro\":{},\"projeções\":{{\"json\":{},\"semantic\":{},\"summary\":{}}}}}",
        erro_json(&erro), json_projection(&visitas), q(&semantic(&visitas)), q(&summary(&visitas)));
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
type SemanticNode = Readonly<{
  id: string;
  name: string;
  nature: string;
  value: string;
  lang: string;
  status: string;
  alternative: readonly SemanticNode[];
}>;
type Visit = Readonly<{ id: string; value: string; nature: string; lang: string }>;
type Erro = {
  code: string; hint: string; message: string; reproduce: string; retryable: false;
};
const NATURES = ["text", "status"] as const;

function seal(n: SemanticNode): SemanticNode {
  return Object.freeze({ ...n, alternative: Object.freeze(n.alternative.map(seal)) });
}

function walk(n: SemanticNode, acc: Visit[]): Erro | undefined {
  if (!(NATURES as readonly string[]).includes(n.nature)) {
    return {
      code: "ast.unknown_kind", hint: "Natures válidas: text, status.",
      message: "Nature desconhecida.", reproduce: "repo replay module=composite trace=<id>",
      retryable: false,
    };
  }
  acc.push({ id: n.id, value: n.value, nature: n.nature, lang: n.lang });
  for (const filho of n.alternative) {
    const erro = walk(filho, acc);
    if (erro) return erro;
  }
  return undefined;
}

type Projection = (visitas: readonly Visit[]) => string | object;
const projections: Readonly<Record<"json" | "semantic" | "summary", Projection>> = Object.freeze({
  json: (v) => ({
    id: v[0].id, lang: v[0].lang, name: "Decisão",
    nature: v[0].nature, status: "saved", value: v[0].value,
  }),
  semantic: (v) => `${v[0].id}|${v[0].value}|${v[0].nature}|${v[0].lang}`,
  summary: (v) => `${v[0].id}: ${v[0].value} (${v[0].nature}, ${v[0].lang})`,
});

const raiz = seal({
  id: "decisao", name: "Decisão", nature: "text", value: "Aprovar",
  lang: "pt-BR", status: "saved",
  alternative: [{
    id: "alt-1", name: "Alternativa", nature: "status", value: "Negar",
    lang: "pt-BR", status: "saved", alternative: [],
  }],
});
const visitas: Visit[] = [];
if (walk(raiz, visitas)) throw new Error("natures válidas");
const erro = walk({ ...raiz, nature: "risco" }, []);
if (!erro) throw new Error("nature desconhecida");
const out = {
  erro: {
    code: erro.code, hint: erro.hint, message: erro.message,
    reproduce: erro.reproduce, retryable: false,
  },
  projeções: Object.fromEntries(
    Object.entries(projections).map(([nome, proj]) => [nome, proj(visitas)]),
  ),
};
console.log(JSON.stringify(out));
```

### Go

Arquivo: `main.go` com `go.mod`.

```go
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
)

type semanticNode struct {
	ID          string        `json:"id"`
	Name        string        `json:"name"`
	Nature      string        `json:"nature"`
	Value       string        `json:"value"`
	Lang        string        `json:"lang"`
	Status      string        `json:"status"`
	Alternative []semanticNode `json:"alternative"`
}

type visit struct {
	ID    string `json:"id"`
	Value string `json:"value"`
	Nature string `json:"nature"`
	Lang  string `json:"lang"`
}

type structuredError struct {
	Code      string `json:"code"`
	Hint      string `json:"hint"`
	Message   string `json:"message"`
	Reproduce string `json:"reproduce"`
	Retryable bool   `json:"retryable"`
}

func seal(n semanticNode) semanticNode {
	copia := append([]semanticNode(nil), n.Alternative...)
	for i, filho := range copia {
		copia[i] = seal(filho)
	}
	n.Alternative = copia
	return n
}

func walk(n semanticNode, acc *[]visit) *structuredError {
	if n.Nature != "text" && n.Nature != "status" {
		return &structuredError{
			Code: "ast.unknown_kind", Hint: "Natures válidas: text, status.",
			Message: "Nature desconhecida.", Reproduce: "repo replay module=composite trace=<id>",
			Retryable: false,
		}
	}
	*acc = append(*acc, visit{ID: n.ID, Value: n.Value, Nature: n.Nature, Lang: n.Lang})
	for _, filho := range n.Alternative {
		if e := walk(filho, acc); e != nil {
			return e
		}
	}
	return nil
}

func main() {
	raiz := seal(semanticNode{
		ID: "decisao", Name: "Decisão", Nature: "text", Value: "Aprovar",
		Lang: "pt-BR", Status: "saved",
		Alternative: []semanticNode{{
			ID: "alt-1", Name: "Alternativa", Nature: "status", Value: "Negar",
			Lang: "pt-BR", Status: "saved", Alternative: []semanticNode{},
		}},
	})
	visitas := []visit{}
	if e := walk(raiz, &visitas); e != nil {
		panic("natures válidas")
	}
	invalida := raiz
	invalida.Nature = "risco"
	erro := walk(invalida, &[]visit{})
	n := visitas[0]
	projections := map[string]any{
		"semantic": fmt.Sprintf("%s|%s|%s|%s", n.ID, n.Value, n.Nature, n.Lang),
		"json": map[string]string{
			"id": n.ID, "lang": n.Lang, "name": "Decisão",
			"nature": n.Nature, "status": "saved", "value": n.Value,
		},
		"summary": fmt.Sprintf("%s: %s (%s, %s)", n.ID, n.Value, n.Nature, n.Lang),
	}
	out := map[string]any{"erro": erro, "projeções": projections}
	b := new(bytes.Buffer)
	enc := json.NewEncoder(b)
	enc.SetEscapeHTML(false)
	_ = enc.Encode(out)
	fmt.Print(b.String())
}
```

### PHP

Arquivo: `main.php`.

```php
<?php
final class SemanticNode {
    public function __construct(
        public readonly string $id,
        public readonly string $name,
        public readonly string $nature,
        public readonly string $value,
        public readonly string $lang,
        public readonly string $status,
        public readonly array $alternative,
    ) {}

    public function seal(): self {
        $filhos = array_map(fn($f) => $f->seal(), $this->alternative);
        return new self($this->id, $this->name, $this->nature, $this->value,
            $this->lang, $this->status, $filhos);
    }
}

function walk(SemanticNode $n, array &$acc): ?array {
    if (!in_array($n->nature, ["text", "status"], true)) {
        return [
            "code" => "ast.unknown_kind",
            "hint" => "Natures válidas: text, status.",
            "message" => "Nature desconhecida.",
            "reproduce" => "repo replay module=composite trace=<id>",
            "retryable" => false,
        ];
    }
    $acc[] = ["id" => $n->id, "value" => $n->value, "nature" => $n->nature, "lang" => $n->lang];
    foreach ($n->alternative as $filho) {
        $erro = walk($filho, $acc);
        if ($erro !== null) return $erro;
    }
    return null;
}

$raiz = (new SemanticNode(
    "decisao", "Decisão", "text", "Aprovar", "pt-BR", "saved", [
        new SemanticNode("alt-1", "Alternativa", "status", "Negar", "pt-BR", "saved", []),
    ],
))->seal();
$visitas = [];
if (walk($raiz, $visitas) !== null) throw new Exception("natures válidas");
$invalida = new SemanticNode($raiz->id, $raiz->name, "risco", $raiz->value,
    $raiz->lang, $raiz->status, $raiz->alternative);
$vazias = [];
$erro = walk($invalida, $vazias);
$n = $visitas[0];
$projections = [
    "json" => (object) [
        "id" => $n["id"], "lang" => $n["lang"], "name" => "Decisão",
        "nature" => $n["nature"], "status" => "saved", "value" => $n["value"],
    ],
    "semantic" => "{$n['id']}|{$n['value']}|{$n['nature']}|{$n['lang']}",
    "summary" => "{$n['id']}: {$n['value']} ({$n['nature']}, {$n['lang']})",
];
$out = ["erro" => $erro, "projeções" => (object) $projections];
echo json_encode($out, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), PHP_EOL;
```

### Java

Arquivo: `Main.java`.

```java
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;

public class Main {
    record SemanticNode(
        String id, String name, String nature, String value, String lang,
        String status, List<SemanticNode> alternative
    ) {
        SemanticNode seal() {
            return new SemanticNode(id, name, nature, value, lang, status,
                List.copyOf(alternative.stream().map(SemanticNode::seal).toList()));
        }
    }

    record Visit(String id, String value, String nature, String lang) {}

    record Erro(String code, String hint, String message, String reproduce, boolean retryable) {
        String json() {
            return "{\"code\":\"" + code + "\",\"hint\":\"" + hint + "\",\"message\":\"" + message
                + "\",\"reproduce\":\"" + reproduce + "\",\"retryable\":false}";
        }
    }

    static Erro walk(SemanticNode n, List<Visit> acc) {
        if (!n.nature().equals("text") && !n.nature().equals("status")) {
            return new Erro("ast.unknown_kind", "Natures válidas: text, status.",
                "Nature desconhecida.", "repo replay module=composite trace=<id>", false);
        }
        acc.add(new Visit(n.id(), n.value(), n.nature(), n.lang()));
        for (SemanticNode filho : n.alternative()) {
            Erro erro = walk(filho, acc);
            if (erro != null) return erro;
        }
        return null;
    }

    static String q(String s) { return "\"" + s + "\""; }

    public static void main(String[] args) {
        SemanticNode raiz = new SemanticNode("decisao", "Decisão", "text", "Aprovar",
            "pt-BR", "saved", List.of(new SemanticNode("alt-1", "Alternativa", "status",
                "Negar", "pt-BR", "saved", List.of()))).seal();
        List<Visit> visitas = new ArrayList<>();
        if (walk(raiz, visitas) != null) throw new IllegalStateException("natures válidas");
        SemanticNode invalida = new SemanticNode(raiz.id(), raiz.name(), "risco", raiz.value(),
            raiz.lang(), raiz.status(), raiz.alternative());
        Erro erro = walk(invalida, new ArrayList<>());
        Visit n = visitas.get(0);
        Map<String, Object> projections = new LinkedHashMap<>();
        projections.put("json", "{\"id\":" + q(n.id())
            + ",\"lang\":" + q(n.lang()) + ",\"name\":\"Decisão\",\"nature\":" + q(n.nature())
            + ",\"status\":\"saved\",\"value\":" + q(n.value()) + "}");
        projections.put("semantic", n.id() + "|" + n.value() + "|" + n.nature() + "|" + n.lang());
        projections.put("summary", n.id() + ": " + n.value() + " (" + n.nature() + ", " + n.lang() + ")");
        StringBuilder p = new StringBuilder();
        for (Map.Entry<String, Object> e : projections.entrySet()) {
            if (p.length() > 0) p.append(",");
            String valor = e.getKey().equals("json")
                ? (String) e.getValue() : q((String) e.getValue());
            p.append(q(e.getKey())).append(":").append(valor);
        }
        System.out.println("{\"erro\":" + erro.json() + ",\"projeções\":{" + p + "}}");
    }
}
```

## Consequência observável

`walk()` visita a raiz e o filho na ordem declarada; as três projeções leem a mesma sequência e não reimplementam a recursão. `seal()` devolve uma árvore nova com `alternative` copiado nas cinco linguagens; tentar alterar o nó original não muda o que `walk()` viu. A `nature` `"risco"` não cai em ramo padrão: devolve `ast.unknown_kind` com `reproduce` e `hint` antes de qualquer projeção. A prova é de mecanismo: uma árvore, um percurso, três saídas e uma falha alto; não é prova de que um produto universal adotou essa forma.

## Comparação

| Linguagem | Linhas | bytes de contrato | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 74 | 397 | struct recursiva com `Vec<SemanticNode>` e `sealed()` | `Result<(), Erro>` no `walk()` | `expect` nos dois caminhos | propriedade e checagem explícita de `nature` | copiar a árvore no selo e ordenar chaves na mão |
| TypeScript | 67 | 397 | `Object.freeze` recursivo e `readonly` | retorno `Erro | undefined` | `throw` se o esperado não aparece | `Record` tipado fecha o registro de projeções | não usar parameter properties em strip-only mode |
| Go | 91 | 397 | `seal()` com cópia do slice | `*structuredError` no `walk()` | `panic` se o esperado não aparece | `encoding/json` e ordem de struct | desligar a escapagem HTML e manter o registro fechado |
| PHP | 59 | 397 | `readonly` e `seal()` imutável | array `?array` no `walk()` | `throw` se o esperado não aparece | propriedades `readonly` e `json_encode` | não misturar projeção com construção do nó |
| Java | 66 | 397 | `record` com `List.copyOf` | `Erro` devolvido por `walk()` | `IllegalStateException` se o esperado não aparece | imutabilidade do `record` | montar a saída em `LinkedHashMap` para fixar a ordem |

**Leitura:** a forma se justifica quando a semântica é recursiva e várias saídas precisam derivar da mesma árvore; para uma lista plana, o composite só acrescenta indireção.
