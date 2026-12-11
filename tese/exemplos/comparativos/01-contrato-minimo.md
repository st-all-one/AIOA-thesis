# 01 — Contrato mínimo e erro acionável

## Cenário

`echo` aceita apenas `sim` ou `nao`. O "antes" devolve `invalid.input` sem `options` e sem `reproduce`: o chamador chuta `nao` e só acerta na segunda volta. O "depois" devolve o mesmo código com `options`, `reproduce` e `hint`: o chamador lê a lista e executa o comando uma vez. Nenhum valor fora do conjunto entra na resposta.

Saída impressa, idêntica nos cinco: `{"cases":[{"ok":true,"value":"sim"},{"error":{"code":"invalid.input","message":"Entrada inválida.","reproduce":"echo --input <opcao>","hint":"Opções válidas: sim, nao","options":["sim","nao"],"retryable":false}}],"erro_antes":{"code":"invalid.input","message":"Entrada inválida.","retryable":false},"voltas":{"antes":2,"depois":1}}`.

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `echo("sim")` | texto fechado `sim` | `{"ok":true,"value":"sim"}` | nenhum | A validação precede a resposta; o chamador nunca recebe valor fora do conjunto. |
| `echo("talvez")` | texto fora do conjunto | nenhuma | `invalid.input` com `code`, `message`, `reproduce`, `hint`, `options` e `retryable:false` | O erro nomeia as opções e o comando de prova; nenhuma exceção cruza a fronteira. |
| `voltas(opcoes)` | lista de candidatos | número de chamadas até sucesso | nenhum | Sem `options`, a lista é chute; com `options`, é a lista publicada pelo erro. |

O erro canônico tem envelopes distintos apenas pelos campos opcionais: o "antes" traz `code`, `message`, `retryable`; o "depois" acrescenta `reproduce`, `hint` e `options`. A ordem das chaves é fixada pelo contrato, não pelo ordenador de mapas da linguagem.

Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `linhas` na tabela final conta o bloco como escrito, incluindo linhas em branco. `bytes de contrato` conta os bytes UTF-8 da linha JSON impressa, sem a quebra final; é igual nas cinco por definição de contrato observável.

### Rust

Arquivo: `main.rs`.

```rust
const OPTIONS: [&str; 2] = ["sim", "nao"];

enum Resultado<'a> { Valido(&'a str), Invalido }

fn echo(input: &str) -> Resultado<'_> {
    if OPTIONS.contains(&input) { Resultado::Valido(input) } else { Resultado::Invalido }
}

fn q(s: &str) -> String { format!("\"{}\"", s) }

fn erro(sem_dica: bool) -> String {
    let head = "{\"code\":\"invalid.input\",\"message\":\"Entrada inválida.\"";
    if sem_dica {
        return format!("{},\"retryable\":false}}", head);
    }
    let opts = OPTIONS.iter().map(|o| q(o)).collect::<Vec<_>>().join(",");
    format!("{},\"reproduce\":\"echo --input <opcao>\",\"hint\":\"Opções válidas: sim, nao\",\"options\":[{}],\"retryable\":false}}", head, opts)
}

fn voltas(candidatos: &[&str]) -> usize {
    let mut n = 0;
    for c in candidatos {
        n += 1;
        if usado(&echo(c)) { break; }
    }
    n
}

fn usado(r: &Resultado) -> bool { matches!(r, Resultado::Valido(_)) }

fn main() {
    let casos = format!("{{\"ok\":true,\"value\":\"sim\"}},{{\"error\":{}}}", erro(false));
    println!("{{\"cases\":[{}],\"erro_antes\":{},\"voltas\":{{\"antes\":{},\"depois\":{}}}}}",
        casos, erro(true), voltas(&["talvez", "sim"]), voltas(&OPTIONS));
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
type Erro = {
  code: string;
  message: string;
  reproduce?: string;
  hint?: string;
  options?: string[];
  retryable: boolean;
};
type Resultado = { ok: true; value: string } | { error: Erro };

const OPTIONS = ["sim", "nao"] as const;

function echo(input: string): Resultado {
  return (OPTIONS as readonly string[]).includes(input)
    ? { ok: true, value: input }
    : { error: erro(false) };
}

function erro(semDica: boolean): Erro {
  const base = { code: "invalid.input", message: "Entrada inválida." };
  if (semDica) return { ...base, retryable: false };
  return {
    ...base,
    reproduce: "echo --input <opcao>",
    hint: "Opções válidas: sim, nao",
    options: [...OPTIONS],
    retryable: false,
  };
}

function voltas(candidatos: readonly string[]): number {
  let n = 0;
  for (const c of candidatos) {
    n++;
    const r = echo(c);
    if ("ok" in r) break;
  }
  return n;
}

const casos = [{ ok: true as const, value: "sim" }, { error: erro(false) }];
const antes = voltas(["talvez", "sim"]);
const depois = voltas(OPTIONS);
console.log(
  `{"cases":${JSON.stringify(casos)},"erro_antes":${JSON.stringify(erro(true))},"voltas":{"antes":${antes},"depois":${depois}}}`,
);
```

Os campos opcionais do envelope são preenchidos no "depois" e ausentes no "antes". A comparação usa a linha JSON exata, sem reordenação de chaves.

### Go

Arquivo: `main.go` com `go.mod`.

```go
package main

import (
	"bytes"
	"encoding/json"
	"fmt"
)

var options = []string{"sim", "nao"}

type structuredError struct {
	Code      string   `json:"code"`
	Message   string   `json:"message"`
	Reproduce string   `json:"reproduce,omitempty"`
	Hint      string   `json:"hint,omitempty"`
	Options   []string `json:"options,omitempty"`
	Retryable bool     `json:"retryable"`
}

type caso struct {
	Ok      bool            `json:"ok,omitempty"`
	Value   string          `json:"value,omitempty"`
	Error   *structuredError `json:"error,omitempty"`
}

type voltas struct {
	Antes  int `json:"antes"`
	Depois int `json:"depois"`
}

type saida struct {
	Cases     []caso         `json:"cases"`
	ErroAntes structuredError `json:"erro_antes"`
	Voltas    voltas         `json:"voltas"`
}

func valido(input string) bool {
	for _, o := range options {
		if o == input {
			return true
		}
	}
	return false
}

func erro(semDica bool) structuredError {
	e := structuredError{Code: "invalid.input", Message: "Entrada inválida.", Retryable: false}
	if semDica {
		return e
	}
	e.Reproduce = "echo --input <opcao>"
	e.Hint = "Opções válidas: sim, nao"
	e.Options = options
	return e
}

func voltasAteSucesso(candidatos []string) int {
	n := 0
	for _, c := range candidatos {
		n++
		if valido(c) {
			break
		}
	}
	return n
}

func main() {
	casos := []caso{{Ok: true, Value: "sim"}, {Error: ptrErro(erro(false))}}
	out := saida{
		Cases:     casos,
		ErroAntes: erro(true),
		Voltas:    voltas{Antes: voltasAteSucesso([]string{"talvez", "sim"}), Depois: voltasAteSucesso(options)},
	}
	b := new(bytes.Buffer)
	enc := json.NewEncoder(b)
	enc.SetEscapeHTML(false)
	_ = enc.Encode(out)
	fmt.Print(b.String())
}

func ptrErro(e structuredError) *structuredError { return &e }
```

### PHP

Arquivo: `main.php`.

```php
<?php
const OPTIONS = ["sim", "nao"];
const FLAGS = JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES;

function erro(bool $semDica): array {
    $base = ["code" => "invalid.input", "message" => "Entrada inválida."];
    if ($semDica) {
        return $base + ["retryable" => false];
    }
    return $base + [
        "reproduce" => "echo --input <opcao>",
        "hint" => "Opções válidas: sim, nao",
        "options" => OPTIONS,
        "retryable" => false,
    ];
}

function voltas(array $candidatos): int {
    $n = 0;
    foreach ($candidatos as $c) {
        $n++;
        if (in_array($c, OPTIONS, true)) {
            break;
        }
    }
    return $n;
}

$cases = [["ok" => true, "value" => "sim"], ["error" => erro(false)]];
$out = [
    "cases" => $cases,
    "erro_antes" => erro(true),
    "voltas" => ["antes" => voltas(["talvez", "sim"]), "depois" => voltas(OPTIONS)],
];
echo json_encode($out, FLAGS), PHP_EOL;
```

### Java

Arquivo: `Main.java`.

```java
import java.util.List;

public class Main {
    static final List<String> OPTIONS = List.of("sim", "nao");

    static String q(String s) { return "\"" + s + "\""; }

    static String erro(boolean semDica) {
        String head = "{\"code\":\"invalid.input\",\"message\":\"Entrada inválida.\"";
        if (semDica) return head + ",\"retryable\":false}";
        String opts = String.join(",", OPTIONS.stream().map(Main::q).toList());
        return head + ",\"reproduce\":\"echo --input <opcao>\",\"hint\":\"Opções válidas: sim, nao\",\"options\":[" + opts + "],\"retryable\":false}";
    }

    static int voltas(List<String> candidatos) {
        int n = 0;
        for (String c : candidatos) {
            n++;
            if (OPTIONS.contains(c)) break;
        }
        return n;
    }

    public static void main(String[] args) {
        System.out.println("{\"cases\":[{\"ok\":true,\"value\":\"sim\"},{\"error\":" + erro(false)
            + "}],\"erro_antes\":" + erro(true) + ",\"voltas\":{\"antes\":"
            + voltas(List.of("talvez", "sim")) + ",\"depois\":" + voltas(OPTIONS) + "}}");
    }
}
```

## Consequência observável

`voltas` não é opinião: é o número de chamadas feitas pelo laço até `echo` aceitar o valor. Sem `options`, o laço percorre a lista cega `["talvez", "sim"]` e gasta duas voltas. Com `options`, percorre `["sim", "nao"]` — a lista publicada pelo erro — e gasta uma; `reproduce` dá o comando que reproduz a tentativa, e `hint` nomeia a próxima ação sem exigir interpretação de exceção. O envelope `invalid.input` continua estruturado nos dois casos; a diferença é a presença dos campos que permitem agir.

## Comparação

| Linguagem | Linhas | bytes de contrato | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 35 | 336 | enum `Resultado<'_>` com `match` implícito em `matches!` | variante `Invalido` com opções, dica e comando | comparação da linha JSON | imutabilidade por padrão e exaustividade | escapar aspas na saída na mão e manter `OPTIONS` como fonte única |
| TypeScript | 46 | 336 | união discriminada `Resultado` | ramo `error` tipado | comparação da linha JSON | contrato estruturado no tipo de retorno | usar `as const` e construir o envelope sem coerção |
| Go | 82 | 336 | `valido()` antes de qualquer resposta | struct `structuredError` com `omitempty` | comparação da linha JSON | `encoding/json` na biblioteca padrão | desligar a escapagem HTML de `<` e manter a tabela fechada |
| PHP | 35 | 336 | função `erro()` com `in_array` estrito | array `error` com chaves na ordem do contrato | comparação da linha JSON | arrays e `json_encode` sem framework | garantir comparação estrita e ordem de chaves |
| Java | 29 | 336 | lista imutável `OPTIONS` | erro escrito como JSON na ordem fixa | comparação da linha JSON | `List.of` e contrato explícito na assinatura | escapar aspas e repetir a lista na dica |

**Leitura:** o mecanismo se justifica quando o domínio é finito e a fronteira precisa aparecer antes de qualquer efeito; para uma única operação, ele prova o contrato do erro, não uma arquitetura.
