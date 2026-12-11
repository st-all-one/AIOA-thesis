package main

const (
	System        = "calculo-universal"
	SealPolicyID  = "policy.calculo.v1"
	Encoder       = "HEX"
	RoundStrategy = "NBR5891"
	ContextLabel  = "financial"
	ActorHash     = "a7f3c9"
)

var Operations = []string{"commit", "hydrate"}
var RoundStrategies = []string{"NBR5891"}

type Rational struct {
	N int64 `json:"n"`
	D int64 `json:"d"`
}

type Policy struct {
	SealPolicyID  string `json:"sealPolicyId"`
	Encoder       string `json:"encoder"`
	RoundStrategy string `json:"roundStrategy"`
	ContextLabel  string `json:"contextLabel"`
	ActorHash     string `json:"actorHash"`
}

type Expression struct {
	Principal int64    `json:"principal"`
	Rate      Rational `json:"rate"`
	Time      int      `json:"time"`
}

type Rounding struct {
	Strategy string `json:"strategy"`
	Places   int    `json:"places"`
}

type AST struct {
	Version    string     `json:"version"`
	Expression Expression `json:"expression"`
	Policy     Policy     `json:"policy"`
	Rounding   Rounding   `json:"rounding"`
}

type Semantic struct {
	ID          string `json:"id"`
	Name        string `json:"name"`
	Nature      string `json:"nature"`
	Value       string `json:"value"`
	Lang        string `json:"lang"`
	Status      string `json:"status"`
	Alternative string `json:"alternative"`
}

type Trace struct {
	AST           AST      `json:"ast"`
	FinalResult   Rational `json:"finalResult"`
	RoundStrategy string   `json:"roundStrategy"`
	Signature     string   `json:"signature"`
}

type Projections struct {
	Semantic Semantic `json:"semantic"`
	JSON     string   `json:"json"`
	Summary  string   `json:"summary"`
	Trace    Trace    `json:"trace"`
}

type StructuredError struct {
	Code      string `json:"code"`
	Message   string `json:"message"`
	Reproduce string `json:"reproduce"`
	Hint      string `json:"hint"`
	Retryable bool   `json:"retryable"`
}

type Envelope struct {
	Success  bool             `json:"success"`
	Command  string           `json:"command"`
	Data     *ProjectionData  `json:"data"`
	Error    *StructuredError `json:"error"`
	Warnings []string         `json:"warnings"`
}

type ProjectionData struct {
	Projections Projections `json:"projections"`
}

type Port interface {
	Now() string
	NewID() string
	Emit(event string)
}
