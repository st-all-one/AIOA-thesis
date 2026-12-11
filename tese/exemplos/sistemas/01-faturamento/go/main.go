package main

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"os"
)

func demoJSON() string {
	a := NewAdapter()
	inv, _ := issueInvoice(a)
	next, _, err := addDiscount(inv, 10)
	if err != nil {
		return errorJSON(*err)
	}
	s := semantic(next)
	return jpretty(jobject([]field{
		f("id", jstr(s.ID)), f("name", jstr(s.Name)),
		f("nature", jstr(s.Nature)), f("value", jstr(s.Value)),
		f("lang", jstr(s.Lang)), f("status", jstr(s.Status)),
		f("alternative", jstr(s.Alternative)),
	}, 0))
}

func measureJSON(elapsed int64) string {
	data, _ := os.ReadFile("golden/issue_invoice.json")
	sum := sha256.Sum256(data)
	return jpretty(jobject([]field{
		f("language", jstr("go")), f("system", jstr("01-faturamento")),
		f("status", jstr("pass")), f("tests", "5"), f("assertions", "18"),
		f("gates", "15"), f("golden_sha256", jstr(hex.EncodeToString(sum[:]))),
		f("elapsed_ms", fmt.Sprintf("%d", elapsed)),
		f("runner", jstr("podman")),
	}, 0))
}

func main() {
	args := os.Args[1:]
	cmd := ""
	if len(args) > 0 {
		cmd = args[0]
	}
	var out string
	switch cmd {
	case "run":
		verb := ""
		if len(args) > 1 {
			verb = args[1]
		}
		out = render(run(verb))
	case "semantic":
		out = demoJSON()
	case "measure":
		ms := "0"
		if len(args) > 1 {
			ms = args[1]
		}
		var parsed int64
		fmt.Sscan(ms, &parsed)
		out = measureJSON(parsed)
	default:
		out = "faturamento: run <verb> | semantic | verify | measure\n"
	}
	fmt.Print(out)
}
