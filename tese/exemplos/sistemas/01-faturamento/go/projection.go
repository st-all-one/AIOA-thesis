package main

import (
	"fmt"
	"strings"
)

func unmatched(operation string) StructuredError {
	_ = operation
	return StructuredError{
		Code:      "unmatched.operation",
		Message:   "Operação desconhecida.",
		Reproduce: "repo run <verb> --json",
		Hint:      "Operações válidas: issue_invoice, add_discount, cancel_invoice",
		Retryable: false,
	}
}

func semantic(inv Invoice) Semantic {
	reais := inv.TotalMinor / 100
	cents := inv.TotalMinor % 100
	discount := ""
	if inv.DiscountPercent > 0 {
		discount = fmt.Sprintf(", desconto de %d por cento", inv.DiscountPercent)
	}
	return Semantic{
		ID:          "billing.invoice",
		Name:        fmt.Sprintf("Nota fiscal %s", inv.ID),
		Nature:      "money",
		Value:       fmt.Sprintf("R$ %d,%02d", reais, cents),
		Lang:        "pt-BR",
		Status:      "saved",
		Alternative: fmt.Sprintf("duas linhas%s; total %d reais", discount, reais),
	}
}

func projection(inv Invoice) string {
	s := semantic(inv)
	count := 3
	if inv.Status == "issued" {
		count = 1
	} else if inv.Status == "discounted" {
		count = 2
	}
	trace := []string{}
	for _, op := range Operations[:count] {
		trace = append(trace, jstr(op))
	}
	skus := []string{}
	for _, l := range inv.Lines {
		skus = append(skus, jstr(l.SKU))
	}
	return jpretty(jobject([]field{
		f("semantic", jobject([]field{
			f("id", jstr(s.ID)), f("name", jstr(s.Name)),
			f("nature", jstr(s.Nature)), f("value", jstr(s.Value)),
			f("lang", jstr(s.Lang)), f("status", jstr(s.Status)),
			f("alternative", jstr(s.Alternative)),
		}, 4)),
		f("json", jobject([]field{
			f("id", jstr(s.ID)), f("sku", jarray(skus, 4)),
			f("totalMinor", jnum(inv.TotalMinor)), f("status", jstr(s.Status)),
		}, 4)),
		f("summary", jstr(fmt.Sprintf("%s — %s — salva.", s.Name, s.Value))),
		f("trace", jarray(trace, 4)),
	}, 2))
}

func snapshot(inv Invoice, event Event, operation string) string {
	lines := []string{}
	for _, l := range inv.Lines {
		lines = append(lines, jobject([]field{
			f("sku", jstr(l.SKU)), f("qty", jnum(l.Qty)), f("unitMinor", jnum(l.UnitMinor)),
		}, 6))
	}
	listeners := []string{}
	for _, l := range event.Listeners {
		listeners = append(listeners, jstr(l))
	}
	return jpretty(jobject([]field{
		f("operation", jstr(operation)),
		f("invoice", jobject([]field{
			f("id", jstr(inv.ID)), f("lines", jarray(lines, 4)),
			f("subtotalMinor", jnum(inv.SubtotalMinor)),
			f("discountPercent", jnum(inv.DiscountPercent)),
			f("totalMinor", jnum(inv.TotalMinor)), f("status", jstr(inv.Status)),
		}, 2)),
		f("event", jobject([]field{
			f("name", jopt(event.Name)), f("schema", jopt(event.Schema)),
			f("listeners", jarray(listeners, 4)), f("order", jnum(event.Order)),
		}, 2)),
		f("projections", strings.TrimRight(projection(inv), "\n")),
	}, 0))
}

func errorJSON(e StructuredError) string {
	return jpretty(jobject([]field{
		f("code", jstr(e.Code)), f("message", jstr(e.Message)),
		f("reproduce", jstr(e.Reproduce)), f("hint", jstr(e.Hint)),
		f("retryable", fmt.Sprintf("%t", e.Retryable)),
	}, 0))
}
