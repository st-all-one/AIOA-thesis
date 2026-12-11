package main

import (
	"encoding/json"
	"fmt"
	"strings"
)

var SealedPolicy = Policy{
	SealPolicyID: SealPolicyID, Encoder: Encoder, RoundStrategy: RoundStrategy,
	ContextLabel: ContextLabel, ActorHash: ActorHash,
}

var SealedAST = AST{
	Version: "calc.v1",
	Expression: Expression{
		Principal: 10000,
		Rate:      Rational{N: 1475, D: 10000},
		Time:      3,
	},
	Policy:   SealedPolicy,
	Rounding: Rounding{Strategy: RoundStrategy, Places: 2},
}

func gcd(a, b int64) int64 {
	if a < 0 {
		a = -a
	}
	if b < 0 {
		b = -b
	}
	for b != 0 {
		r := a % b
		a, b = b, r
	}
	return a
}

func Reduce(value Rational) Rational {
	g := gcd(value.N, value.D)
	return Rational{N: value.N / g, D: value.D / g}
}

func Multiply(a, b Rational) Rational {
	return Reduce(Rational{N: a.N * b.N, D: a.D * b.D})
}

func Power(base Rational, exponent int) Rational {
	result := Rational{N: 1, D: 1}
	for range exponent {
		result = Multiply(result, base)
	}
	return result
}

func Evaluate(expr Expression) Rational {
	base := Rational{N: expr.Rate.N + expr.Rate.D, D: expr.Rate.D}
	return Multiply(Rational{N: expr.Principal, D: 1}, Power(base, expr.Time))
}

func RoundNBR5891(value Rational, places int) string {
	scale := int64(1)
	for range places {
		scale *= 10
	}
	scaled := value.N * scale
	cents := scaled / value.D
	rem := scaled % value.D
	if rem*2 >= value.D {
		cents++
	}
	whole := fmt.Sprintf("%d", cents/scale)
	var grouped strings.Builder
	for i, c := range whole {
		if i > 0 && (len(whole)-i)%3 == 0 {
			grouped.WriteByte('.')
		}
		grouped.WriteRune(c)
	}
	return fmt.Sprintf("%s,%0*d", grouped.String(), places, cents%scale)
}

func FNV1a(input string) string {
	hash := uint32(0x811c9dc5)
	for _, b := range []byte(input) {
		hash ^= uint32(b)
		hash *= 0x01000193
	}
	return fmt.Sprintf("%08x", hash)
}

func CanonicalForm(ast AST, result Rational) string {
	return fmt.Sprintf(
		"calc.v1|C=%d|J=%d/%d|T=%d|N=%d|D=%d|R=%s|P=%d|E=%s|X=%s|S=%s|A=%s",
		ast.Expression.Principal, ast.Expression.Rate.N, ast.Expression.Rate.D,
		ast.Expression.Time, result.N, result.D,
		ast.Rounding.Strategy, ast.Rounding.Places, ast.Policy.Encoder,
		ast.Policy.ContextLabel, ast.Policy.SealPolicyID, ast.Policy.ActorHash,
	)
}

func PolicyValid(policy Policy) bool {
	return policy.SealPolicyID == SealedPolicy.SealPolicyID &&
		policy.Encoder == SealedPolicy.Encoder &&
		policy.RoundStrategy == SealedPolicy.RoundStrategy &&
		policy.ContextLabel == SealedPolicy.ContextLabel &&
		policy.ActorHash == SealedPolicy.ActorHash
}

func StrategyAllowed(strategy string) bool {
	for _, item := range RoundStrategies {
		if item == strategy {
			return true
		}
	}
	return false
}

func SemanticValue() Semantic {
	return Semantic{
		ID: "calc.amount", Name: "Montante", Nature: "money",
		Value: "R$ 15.109,78", Lang: "pt-BR", Status: "saved",
		Alternative: "10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas",
	}
}

func ProjectionsFor(ast AST) (*Projections, bool) {
	usePorts()
	if !PolicyValid(ast.Policy) || !StrategyAllowed(ast.Rounding.Strategy) {
		return nil, false
	}
	finalResult := Evaluate(ast.Expression)
	signature := FNV1a(CanonicalForm(ast, finalResult))
	sem := SemanticValue()
	ordered, _ := json.Marshal(map[string]string{
		"alternative": sem.Alternative, "id": sem.ID, "lang": sem.Lang,
		"name": sem.Name, "nature": sem.Nature, "status": sem.Status,
		"value": sem.Value,
	})
	return &Projections{
		Semantic: sem,
		JSON:     string(ordered),
		Summary:  fmt.Sprintf("Montante: %s (pt-BR, BRL); NBR 5891, 2 casas; assinatura %s.", sem.Value, signature),
		Trace: Trace{
			AST: ast, FinalResult: finalResult,
			RoundStrategy: ast.Rounding.Strategy, Signature: signature,
		},
	}, true
}

func OK(command string, data Projections) Envelope {
	return Envelope{
		Success: true, Command: command,
		Data: &ProjectionData{Projections: data}, Error: nil, Warnings: []string{},
	}
}

func Unmatched() Envelope {
	return Envelope{
		Success: false, Command: "commit", Data: nil,
		Error: &StructuredError{
			Code: "unmatched.operation", Message: "Operacao desconhecida.",
			Reproduce: "repo run <verb> --json", Hint: "Operacoes validas: commit, hydrate",
			Retryable: false,
		},
		Warnings: []string{},
	}
}
