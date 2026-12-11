package main

import (
	"encoding/json"
	"fmt"
	"strconv"
	"strings"
)

func failure(code, message, reproduce, hint string) Envelope {
	return Envelope{
		Success: false, Command: "hydrate", Data: nil,
		Error: &StructuredError{
			Code: code, Message: message, Reproduce: reproduce,
			Hint: hint, Retryable: false,
		},
		Warnings: []string{},
	}
}

func PolicyMismatch() Envelope {
	return failure("policy.mismatch", "Politica selada divergente.",
		"repo run hydrate --json", "Use a politica selada do traco.")
}

func field(jsonText, name string) string {
	needle := fmt.Sprintf("\"%s\":", name)
	from := 0
	for {
		index := strings.Index(jsonText[from:], needle)
		if index < 0 {
			return ""
		}
		rest := jsonText[from+index+len(needle):]
		start := strings.Index(rest, "\"")
		if start < 0 {
			from += index + len(needle)
			continue
		}
		value := rest[start+1:]
		end := strings.Index(value, "\"")
		if end >= 0 {
			return value[:end]
		}
		from += index + len(needle)
	}
}

func integerField(jsonText, name string) (int64, bool) {
	needle := fmt.Sprintf("\"%s\":", name)
	index := strings.Index(jsonText, needle)
	if index < 0 {
		return 0, false
	}
	rest := strings.TrimLeft(jsonText[index+len(needle):], " \t\n")
	end := 0
	for end < len(rest) && (rest[end] == '-' || (rest[end] >= '0' && rest[end] <= '9')) {
		end++
	}
	if end == 0 {
		return 0, false
	}
	value, err := strconv.ParseInt(rest[:end], 10, 64)
	return value, err == nil
}

func tracePolicy(jsonText string) (Policy, bool) {
	p := Policy{
		SealPolicyID:  field(jsonText, "sealPolicyId"),
		Encoder:       field(jsonText, "encoder"),
		RoundStrategy: field(jsonText, "roundStrategy"),
		ContextLabel:  field(jsonText, "contextLabel"),
		ActorHash:     field(jsonText, "actorHash"),
	}
	return p, p.SealPolicyID != "" && p.Encoder != "" && p.RoundStrategy != "" &&
		p.ContextLabel != "" && p.ActorHash != ""
}

func policiesEqual(a, b Policy) bool {
	return a.SealPolicyID == b.SealPolicyID && a.Encoder == b.Encoder &&
		a.RoundStrategy == b.RoundStrategy && a.ContextLabel == b.ContextLabel &&
		a.ActorHash == b.ActorHash
}

func traceAST(jsonText string, policy Policy) (AST, bool) {
	principal, okP := integerField(jsonText, "principal")
	n, okN := integerField(jsonText, "n")
	d, okD := integerField(jsonText, "d")
	t, okT := integerField(jsonText, "time")
	strategy := field(jsonText, "strategy")
	places, okPlaces := integerField(jsonText, "places")
	version := field(jsonText, "version")
	if !okP || !okN || !okD || !okT || !okPlaces || d == 0 || t < 0 {
		return AST{}, false
	}
	if version != SealedAST.Version || strategy != policy.RoundStrategy {
		return AST{}, false
	}
	return AST{
		Version: SealedAST.Version,
		Expression: Expression{Principal: principal, Rate: Rational{N: n, D: d}, Time: int(t)},
		Policy:   policy,
		Rounding: Rounding{Strategy: strategy, Places: int(places)},
	}, true
}

func Hydrate(jsonText string, ctx Policy) Envelope {
	strategy := field(jsonText, "roundStrategy")
	if strategy == "" {
		return failure("schema.invalid", "Traco sem estrategia de arredondamento.",
			"repo run hydrate --json", "Reemita o traco com roundStrategy explicito.")
	}
	if !StrategyAllowed(strategy) {
		return failure("schema.invalid", "Estrategia de arredondamento nao reconhecida.",
			"repo run hydrate --json", "Use NBR5891.")
	}
	if field(jsonText, "version") != SealedAST.Version ||
		field(jsonText, "strategy") != SealedAST.Rounding.Strategy ||
		field(jsonText, "places") == "" {
		return failure("ast.version", "Schema da AST desconhecido.",
			"repo run hydrate --json", "Use o schema calc.v1.")
	}
	tracePolicyValue, valid := tracePolicy(jsonText)
	if !valid {
		return failure("schema.invalid", "Politica selada ausente do traco.",
			"repo run hydrate --json", "Reemita o traco com a politica selada completa.")
	}
	if !policiesEqual(tracePolicyValue, SealedPolicy) {
		return PolicyMismatch()
	}
	signature := field(jsonText, "signature")
	if signature == "" {
		return failure("schema.invalid", "Traco sem assinatura.",
			"repo run hydrate --json", "Reemita o traco com assinatura.")
	}
	expectedAST := SealedAST
	expectedAST.Policy = tracePolicyValue
	expected := FNV1a(CanonicalForm(expectedAST, Evaluate(SealedAST.Expression)))
	if signature != expected {
		return failure("ast.signature", "Assinatura da AST divergente.",
			"repo run hydrate --json", "Reemita o traco com a assinatura da politica selada.")
	}
	if !policiesEqual(ctx, tracePolicyValue) {
		return PolicyMismatch()
	}
	ast, valid := traceAST(jsonText, tracePolicyValue)
	if !valid {
		return failure("schema.invalid", "AST do traco invalida.",
			"repo run hydrate --json", "Reemita o traco com AST completa.")
	}
	replay, valid := ProjectionsFor(ast)
	if !valid {
		return PolicyMismatch()
	}
	return OK("hydrate", *replay)
}

func envelopeJSON(envelope Envelope) (string, error) {
	data, err := json.Marshal(envelope)
	if err != nil {
		return "", err
	}
	return string(data), nil
}
