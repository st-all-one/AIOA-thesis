package main

import (
	"encoding/json"
	"os"
	"reflect"
	"strings"
	"testing"
)

func golden(t *testing.T, name string) string {
	t.Helper()
	data, err := os.ReadFile("golden/" + name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func normalized(t *testing.T, text string) any {
	t.Helper()
	var value any
	if err := json.Unmarshal([]byte(text), &value); err != nil {
		t.Fatal(err)
	}
	return value
}

func TestExactRationalAndNBR5891(t *testing.T) {
	result := Evaluate(SealedAST.Expression)
	if result != (Rational{N: 96702579, D: 6400}) {
		t.Fatalf("rational: %+v", result)
	}
	if got := RoundNBR5891(result, 2); got != "15.109,78" {
		t.Fatalf("rounding: %s", got)
	}
}

func TestDeterministicProjections(t *testing.T) {
	data, valid := ProjectionsFor(SealedAST)
	if !valid {
		t.Fatal("projections")
	}
	actual, _ := json.Marshal(OK("commit", *data))
	if !reflect.DeepEqual(normalized(t, string(actual)), normalized(t, golden(t, "commit.json"))) {
		t.Fatal("commit golden diverged")
	}
}

func TestReplay(t *testing.T) {
	data, _ := ProjectionsFor(SealedAST)
	trace := fmtTrace(t, data.Trace)
	replay := Hydrate(trace, SealedPolicy)
	second := Hydrate(trace, SealedPolicy)
	if !replay.Success || !second.Success {
		t.Fatal("replay failed")
	}
	if !reflect.DeepEqual(replay.Data, second.Data) {
		t.Fatal("double hydration diverged")
	}
	if replay.Data.Projections.Trace.Signature != data.Trace.Signature {
		t.Fatal("signature changed")
	}
	actual, _ := json.Marshal(replay)
	if !reflect.DeepEqual(normalized(t, string(actual)), normalized(t, golden(t, "replay.json"))) {
		t.Fatal("replay golden diverged")
	}
}

func fmtTrace(t *testing.T, trace Trace) string {
	t.Helper()
	data, err := json.Marshal(map[string]any{"data": map[string]any{"projections": map[string]any{"trace": trace}}})
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func TestPolicyMismatch(t *testing.T) {
	data, _ := ProjectionsFor(SealedAST)
	foreignCtx := SealedPolicy
	foreignCtx.SealPolicyID = "policy.outra.v1"
	replay := Hydrate(fmtTrace(t, data.Trace), foreignCtx)
	if replay.Error == nil || replay.Error.Code != "policy.mismatch" {
		t.Fatal("expected policy.mismatch")
	}
	actual, _ := json.Marshal(replay)
	if !reflect.DeepEqual(normalized(t, string(actual)), normalized(t, golden(t, "policy_mismatch.json"))) {
		t.Fatal("mismatch golden diverged")
	}
}

func TestPIIAbsent(t *testing.T) {
	data, _ := ProjectionsFor(SealedAST)
	rendered, _ := json.Marshal(ProjectionData{Projections: *data})
	lower := strings.ToLower(string(rendered))
	for _, needle := range []string{"@", "uuid", "token", "username", "/home/", "2026-"} {
		if strings.Contains(lower, needle) {
			t.Fatalf("PII: %s", needle)
		}
	}
	if SealedPolicy.ActorHash != "a7f3c9" {
		t.Fatal("actorHash")
	}
}

func TestClosedStrategyAndErrors(t *testing.T) {
	if !StrategyAllowed("NBR5891") || StrategyAllowed("HALF_UP") {
		t.Fatal("strategy set")
	}
	if FNV1a("calc.v1|A=a7f3c9") != FNV1a("calc.v1|A=a7f3c9") {
		t.Fatal("signature")
	}
	if FNV1a("calc.v1|A=a7f3c9") == FNV1a("calc.v1|A=a7f3ca") {
		t.Fatal("signature collision")
	}
	if Unmatched().Error.Code != "unmatched.operation" || PolicyMismatch().Error.Code != "policy.mismatch" {
		t.Fatal("errors")
	}
	if System != "calculo-universal" || !reflect.DeepEqual(Operations, []string{"commit", "hydrate"}) {
		t.Fatal("metadata")
	}
	if Hydrate(`{"roundStrategy":"HALF_UP"}`, SealedPolicy).Error.Code != "schema.invalid" {
		t.Fatal("strategy not validated before recompute")
	}
	data, _ := ProjectionsFor(SealedAST)
	trace := fmtTrace(t, data.Trace)
	if Hydrate(strings.Replace(trace, `"calc.v1"`, `"calc.v2"`, 1), SealedPolicy).Error.Code != "ast.version" {
		t.Fatal("unknown schema not rejected")
	}
	if Hydrate(strings.Replace(trace, data.Trace.Signature, "deadbeef", 1), SealedPolicy).Error.Code != "ast.signature" {
		t.Fatal("invalid signature not rejected")
	}
}
