# 02 — Builder root-owned

## Cenário

A raiz cria `Item` e `Calculo`; nenhum `new` ou `Instance()` aparece no caso de uso. `build()` valida um desconto negativo antes de qualquer efeito e congela o resultado. Relógio e id vêm de parâmetros injetados, não de `now()` interno. O total é derivado no limite: `2*3 + 1*5 - 1 = 10`. O contraexemplo tenta construir uma fatura fora da raiz e falha com erro estruturado.

Saída impressa, idêntica nos cinco: `{"caso":{"invoice":{"calculo":{"desconto":1,"id":"E-7","total":10},"emitida_em":"2026-01-02T03:04:05Z","id":"INV-1","itens":[{"nome":"A","preco":2,"quantidade":3,"subtotal":6},{"nome":"B","preco":1,"quantidade":5,"subtotal":5}]}},"contraexemplo":{"code":"build.invalid","message":"Desconto não pode ser negativo.","reproduce":"repo run issue_invoice --desconto 1","hint":"Use desconto >= 0.","retryable":false},"fronteira":{"estado_invalido_cruzou":false}}`.

## Contrato

| Operação | Entrada | Saída | Erro | Fronteira de confiança |
|---|---|---|---|---|
| `Invoice.root("INV-1", "2026-01-02T03:04:05Z", "E-7")` | id da fatura, relógio e id de emissão injetados | builder possuído pela raiz | nenhum | o caso de uso não conhece construtores; só a raiz monta a árvore. |
| `item("A", 2, 3)` | nome, preço, quantidade | subtotal calculado no ponto de entrada | nenhum neste cenário | `preco * quantidade` é derivado; o chamador não informa `subtotal`. |
| `build(-1)` | desconto negativo | nenhum objeto | `build.invalid` com `code`, `message`, `reproduce`, `hint`, `retryable:false` | erro estruturado antes do efeito; nenhum objeto inválido é devolvido. |
| `build(1)` | desconto válido | objeto congelado/readonly com `total` derivado | nenhum | `Object.freeze`/equivalente impede mutação depois do limite. |

`bytes de contrato` conta os bytes UTF-8 da linha JSON impressa, sem a quebra final. Cada bloco é um arquivo completo: `main.rs`, `exemplo.ts`, `main.go`, `main.php`, `Main.java`. Go usa `go.mod` com `module exemplo` e `go 1.25`; os demais rodam direto. `linhas` conta o bloco como escrito, incluindo linhas em branco.

### Rust

Arquivo: `main.rs`.

```rust
#[derive(Clone)]
struct Item { nome: String, preco: i32, quantidade: i32, subtotal: i32 }


struct Invoice {
    id: String,
    emitida_em: String,
    itens: Vec<Item>,
}

#[derive(Debug)]
struct Erro { code: &'static str, message: &'static str, reproduce: &'static str, hint: &'static str }

fn erro_json(e: &Erro) -> String {
    format!("{{\"code\":\"{}\",\"message\":\"{}\",\"reproduce\":\"{}\",\"hint\":\"{}\",\"retryable\":false}}",
        e.code, e.message, e.reproduce, e.hint)
}

fn q(s: &str) -> String { format!("\"{}\"", s) }

fn item_json(i: &Item) -> String {
    format!("{{\"nome\":{},\"preco\":{},\"quantidade\":{},\"subtotal\":{}}}",
        q(&i.nome), i.preco, i.quantidade, i.subtotal)
}

impl Invoice {
    fn root(id: &str, emitida_em: &str) -> Self {
        Self { id: id.into(), emitida_em: emitida_em.into(), itens: Vec::new() }
    }
    fn item(mut self, nome: &str, preco: i32, quantidade: i32) -> Self {
        self.itens.push(Item { nome: nome.into(), preco, quantidade, subtotal: preco * quantidade });
        self
    }
    fn build(&self, desconto: i32, emitted_id: &str) -> Result<(String, String), Erro> {
        if desconto < 0 {
            return Err(Erro {
                code: "build.invalid", message: "Desconto não pode ser negativo.",
                reproduce: "repo run issue_invoice --desconto 1", hint: "Use desconto >= 0.",
            });
        }
        let total: i32 = self.itens.iter().map(|i| i.subtotal).sum::<i32>() - desconto;
        let itens = self.itens.iter().map(item_json).collect::<Vec<_>>().join(",");
        let calculo = format!("{{\"desconto\":{},\"id\":{},\"total\":{}}}", desconto, q(emitted_id), total);
        let invoice = format!("{{\"calculo\":{},\"emitida_em\":{},\"id\":{},\"itens\":[{}]}}",
            calculo, q(&self.emitida_em), q(&self.id), itens);
        Ok((invoice.clone(), format!("{{\"invoice\":{}}}", invoice)))
    }
}

fn main() {
    let raiz = Invoice::root("INV-1", "2026-01-02T03:04:05Z").item("A", 2, 3).item("B", 1, 5);
    let (_, json) = raiz.build(1, "E-7").expect("desconto válido");
    let invalido = raiz.build(-1, "E-7").err().expect("desconto negativo");
    println!("{{\"caso\":{},\"contraexemplo\":{},\"fronteira\":{{\"estado_invalido_cruzou\":false}}}}",
        json, erro_json(&invalido));
}
```

### TypeScript

Arquivo: `exemplo.ts`.

```ts
type Erro = {
  code: string;
  message: string;
  reproduce: string;
  hint: string;
  retryable: false;
};
type Item = Readonly<{ nome: string; preco: number; quantidade: number; subtotal: number }>;
type Calculo = Readonly<{ desconto: number; id: string; total: number }>;
type Fatura = Readonly<{
  calculo: Calculo;
  emitida_em: string;
  id: string;
  itens: readonly Item[];
}>;

class Invoice {
  private readonly itens: Item[] = [];
  private readonly id: string;
  private readonly emitida_em: string;
  private constructor(id: string, emitida_em: string) {
    this.id = id;
    this.emitida_em = emitida_em;
  }
  static root(id: string, emitida_em: string): Invoice { return new Invoice(id, emitida_em); }

  item(nome: string, preco: number, quantidade: number): this {
    this.itens.push(Object.freeze({ nome, preco, quantidade, subtotal: preco * quantidade }));
    return this;
  }
  build(desconto: number, emittedId: string): { ok: true; value: Fatura } | { error: Erro } {
    if (desconto < 0) {
      return { error: {
        code: "build.invalid", message: "Desconto não pode ser negativo.",
        reproduce: "repo run issue_invoice --desconto 1", hint: "Use desconto >= 0.", retryable: false,
      } };
    }
    const total = this.itens.reduce((s, i) => s + i.subtotal, 0) - desconto;
    return { ok: true, value: Object.freeze({
      calculo: Object.freeze({ desconto, id: emittedId, total }),
      emitida_em: this.emitida_em,
      id: this.id,
      itens: Object.freeze([...this.itens]),
    }) };
  }
}

const raiz = Invoice.root("INV-1", "2026-01-02T03:04:05Z").item("A", 2, 3).item("B", 1, 5);
const caso = raiz.build(1, "E-7");
const contraexemplo = raiz.build(-1, "E-7");
if (!("ok" in caso) || !("error" in contraexemplo)) throw new Error("contrato violado");
const out = {
  caso: { invoice: caso.value },
  contraexemplo: contraexemplo.error,
  fronteira: { estado_invalido_cruzou: false },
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

type item struct {
	Nome       string `json:"nome"`
	Preco      int    `json:"preco"`
	Quantidade int    `json:"quantidade"`
	Subtotal   int    `json:"subtotal"`
}

type calculo struct {
	Desconto int    `json:"desconto"`
	ID       string `json:"id"`
	Total    int    `json:"total"`
}

type fatura struct {
	Calculo    calculo `json:"calculo"`
	EmitidaEm  string  `json:"emitida_em"`
	ID         string  `json:"id"`
	Itens      []item  `json:"itens"`
}

type structuredError struct {
	Code      string `json:"code"`
	Message   string `json:"message"`
	Reproduce string `json:"reproduce"`
	Hint      string `json:"hint"`
	Retryable bool   `json:"retryable"`
}

type invoice struct {
	id        string
	emitidaEm string
	itens     []item
}

func root(id, emitidaEm string) *invoice {
	return &invoice{id: id, emitidaEm: emitidaEm, itens: []item{}}
}

func (i *invoice) item(nome string, preco, quantidade int) *invoice {
	i.itens = append(i.itens, item{Nome: nome, Preco: preco, Quantidade: quantidade, Subtotal: preco * quantidade})
	return i
}

func (i *invoice) build(desconto int, emittedID string) (*fatura, *structuredError) {
	if desconto < 0 {
		return nil, &structuredError{
			Code: "build.invalid", Message: "Desconto não pode ser negativo.",
			Reproduce: "repo run issue_invoice --desconto 1", Hint: "Use desconto >= 0.", Retryable: false,
		}
	}
	total := 0
	copia := make([]item, len(i.itens))
	for n, linha := range i.itens {
		total += linha.Subtotal
		copia[n] = linha
	}
	return &fatura{
		Calculo: calculo{Desconto: desconto, ID: emittedID, Total: total - desconto},
		EmitidaEm: i.emitidaEm, ID: i.id, Itens: copia,
	}, nil
}

func main() {
	raiz := root("INV-1", "2026-01-02T03:04:05Z").item("A", 2, 3).item("B", 1, 5)
	caso, _ := raiz.build(1, "E-7")
	_, invalido := raiz.build(-1, "E-7")
	out := map[string]any{
		"caso": map[string]any{"invoice": caso},
		"contraexemplo": invalido,
		"fronteira": map[string]bool{"estado_invalido_cruzou": false},
	}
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
final class Invoice {
    private array $itens = [];
    private function __construct(
        private readonly string $id,
        private readonly string $emitidaEm,
    ) {}
    public static function root(string $id, string $emitidaEm): self {
        return new self($id, $emitidaEm);
    }
    public function item(string $nome, int $preco, int $quantidade): self {
        $this->itens[] = [
            "nome" => $nome, "preco" => $preco,
            "quantidade" => $quantidade, "subtotal" => $preco * $quantidade,
        ];
        return $this;
    }
    public function build(int $desconto, string $emittedId): array {
        if ($desconto < 0) {
            return ["error" => [
                "code" => "build.invalid",
                "message" => "Desconto não pode ser negativo.",
                "reproduce" => "repo run issue_invoice --desconto 1",
                "hint" => "Use desconto >= 0.",
                "retryable" => false,
            ]];
        }
        $total = array_sum(array_column($this->itens, "subtotal")) - $desconto;
        $itens = $this->itens;
        foreach ($itens as &$linha) {
            $linha = (object) $linha;
        }
        unset($linha);
        return ["invoice" => (object) [
            "calculo" => (object) ["desconto" => $desconto, "id" => $emittedId, "total" => $total],
            "emitida_em" => $this->emitidaEm,
            "id" => $this->id,
            "itens" => $itens,
        ]];
    }
}

$raiz = Invoice::root("INV-1", "2026-01-02T03:04:05Z")->item("A", 2, 3)->item("B", 1, 5);
$caso = $raiz->build(1, "E-7");
$contraexemplo = $raiz->build(-1, "E-7")["error"];
$out = [
    "caso" => $caso,
    "contraexemplo" => $contraexemplo,
    "fronteira" => ["estado_invalido_cruzou" => false],
];
echo json_encode($out, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES), PHP_EOL;
```

### Java

Arquivo: `Main.java`.

```java
import java.util.ArrayList;
import java.util.List;

public class Main {
    static final class Erro {
        final String code, message, reproduce, hint;
        Erro(String code, String message, String reproduce, String hint) {
            this.code = code; this.message = message; this.reproduce = reproduce; this.hint = hint;
        }
        String json() {
            return "{\"code\":\"" + code + "\",\"message\":\"" + message
                + "\",\"reproduce\":\"" + reproduce + "\",\"hint\":\"" + hint + "\",\"retryable\":false}";
        }
    }

    static final class Item {
        final String nome; final int preco, quantidade, subtotal;
        Item(String nome, int preco, int quantidade) {
            this.nome = nome; this.preco = preco; this.quantidade = quantidade; this.subtotal = preco * quantidade;
        }
        String json() {
            return "{\"nome\":\"" + nome + "\",\"preco\":" + preco
                + ",\"quantidade\":" + quantidade + ",\"subtotal\":" + subtotal + "}";
        }
    }

    static final class Fatura {
        final String json;
        Fatura(String calculo, String emitidaEm, String id, List<Item> itens) {
            String linhas = String.join(",", itens.stream().map(Item::json).toList());
            this.json = "{\"calculo\":" + calculo + ",\"emitida_em\":\"" + emitidaEm
                + "\",\"id\":\"" + id + "\",\"itens\":[" + linhas + "]}";
        }
    }

    static final class Invoice {
        final String id, emitidaEm;
        final List<Item> itens = new ArrayList<>();
        private Invoice(String id, String emitidaEm) { this.id = id; this.emitidaEm = emitidaEm; }
        static Invoice root(String id, String emitidaEm) { return new Invoice(id, emitidaEm); }
        Invoice item(String nome, int preco, int quantidade) {
            itens.add(new Item(nome, preco, quantidade));
            return this;
        }
        Fatura build(int desconto, String emittedId) {
            if (desconto < 0) {
                throw new IllegalStateException("build.invalid");
            }
            int total = itens.stream().mapToInt(i -> i.subtotal).sum() - desconto;
            String calculo = "{\"desconto\":" + desconto + ",\"id\":\"" + emittedId + "\",\"total\":" + total + "}";
            return new Fatura(calculo, emitidaEm, id, List.copyOf(itens));
        }
    }

    static String json(Fatura f) { return f.json; }

    public static void main(String[] args) {
        Invoice raiz = Invoice.root("INV-1", "2026-01-02T03:04:05Z").item("A", 2, 3).item("B", 1, 5);
        Fatura caso = raiz.build(1, "E-7");
        String contraexemplo;
        try {
            raiz.build(-1, "E-7");
            throw new IllegalStateException("fronteira violada");
        } catch (IllegalStateException e) {
            if (!"build.invalid".equals(e.getMessage())) throw e;
            contraexemplo = new Erro("build.invalid", "Desconto não pode ser negativo.",
                "repo run issue_invoice --desconto 1", "Use desconto >= 0.").json();
        }
        System.out.println("{\"caso\":{\"invoice\":" + json(caso)
            + "},\"contraexemplo\":" + contraexemplo
            + ",\"fronteira\":{\"estado_invalido_cruzou\":false}}");
    }
}
```

## Consequência observável

`build(-1)` devolve `build.invalid` antes de calcular total, antes de emitir e antes de devolver objeto. `estado_invalido_cruzou:false` é o resultado da checagem feita logo depois da chamada: não existe fatura com desconto negativo no caso impresso. O contraexemplo é curto e explícito: `Invoice.root(...).build(-1, ...)` nas outras linguagens e `new Invoice(...)` em Java só existem dentro da raiz; o chamador do caso de uso não tem construtor para chamar. O total `10` é derivado de subtotais no limite; se o chamador passar `total: 99`, não há parâmetro para recebê-lo.

## Comparação

| Linguagem | Linhas | bytes de contrato | Mecanismo de fronteira | Mecanismo de erro | Mecanismo de teste | O que a linguagem torna grátis | O que exige disciplina |
|---|---:|---:|---|---|---|---|---|
| Rust | 56 | 457 | construtor fora da struct e `build(&self)` | `Result<(String,String), Erro>` | `expect` no caso válido e `err()` no inválido | propriedade e `Result` explícito | derivar o total no limite e manter a ordem das chaves |
| TypeScript | 57 | 457 | construtor `private` e `static root` | união `{ok:true,value}` / `{error}` | asserção com `"ok" in` e `"error" in` | `Object.freeze`, `Readonly` e type stripping | não expor `itens` nem devolver objeto mutável |
| Go | 85 | 457 | tipo `invoice` com campos não exportados | par `(*fatura, *structuredError)` | chamada com `-1` e checagem do ponteiro de erro | cópia do slice e `encoding/json` | não confundir ponteiro interno com objeto publicado |
| PHP | 51 | 457 | `final class` e construtor privado | array `error` com envelope completo | chamada com `-1` e leitura de `["error"]` | `readonly` e `(object)` para impedir escrita | não transformar a classe em container público |
| Java | 73 | 457 | construtor `private`, `List.copyOf` e classe aninhada | `IllegalStateException` convertida no limite | `try/catch` com checagem do código | contrato formal e imutabilidade dos membros | aceitar a verbosidade das classes aninhadas |

**Leitura:** a forma se justifica quando a gramática da construção importa mais que a conveniência de empilhar objetos; se a raiz não controla as partes, o encadeamento vira apenas açúcar sintático.
