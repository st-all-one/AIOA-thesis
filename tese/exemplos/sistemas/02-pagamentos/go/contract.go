package main

const (
	Schema    = "event/1"
	EventName = "InvoiceIssued"
	Operation = "record_received"
	ErrorCode = "unmatched.error"
)

type InvoiceIssued struct {
	InvoiceID  string `json:"invoice_id"`
	AmountMinor int64 `json:"amountMinor"`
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

type Receipt struct {
	ID          string `json:"id"`
	EventID     string `json:"event_id"`
	InvoiceID   string `json:"invoice_id"`
	AmountMinor int64  `json:"amountMinor"`
}

type Receipts interface {
	Save(receipt Receipt) bool
	Count() int
	First() (Receipt, bool)
}

type Clock interface {
	Now() string
}

type IDGen interface {
	Next() string
}

type Listener interface {
	Accept(schema, event, operation string) bool
}

type Hasher interface {
	Digest(canonical string) string
}

type AppError struct {
	Code      string `json:"code"`
	Message   string `json:"message"`
	Reproduce string `json:"reproduce"`
	Hint      string `json:"hint"`
	Retryable bool   `json:"retryable"`
}

func Unmatched() AppError {
	return AppError{
		Code:      ErrorCode,
		Message:   "Evento sem correspondência.",
		Reproduce: "pagamentos run record_received --json",
		Hint:      "Opções: schema event/1, evento InvoiceIssued, listener record_received",
		Retryable: false,
	}
}

func SemanticOf(invoice InvoiceIssued) Semantic {
	reais := invoice.AmountMinor / 100
	cents := invoice.AmountMinor % 100
	return Semantic{
		ID:          "payments.receipt",
		Name:        "Recebimento REC-0001",
		Nature:      "money",
		Value:       formatMoney(reais, cents),
		Lang:        "pt-BR",
		Status:      "saved",
		Alternative: "recebimento da nota " + invoice.InvoiceID + ", sem dados de pagador",
	}
}
