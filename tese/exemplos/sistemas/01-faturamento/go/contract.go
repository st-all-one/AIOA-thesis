package main

type Line struct {
	SKU       string `json:"sku"`
	Qty       int64  `json:"qty"`
	UnitMinor int64  `json:"unitMinor"`
}

type Invoice struct {
	ID             string `json:"id"`
	Lines          []Line `json:"lines"`
	SubtotalMinor  int64  `json:"subtotalMinor"`
	DiscountPercent int64 `json:"discountPercent"`
	TotalMinor     int64  `json:"totalMinor"`
	Status         string `json:"status"`
}

type Event struct {
	Name      string   `json:"name"`
	Schema    string   `json:"schema"`
	Listeners []string `json:"listeners"`
	Order     int64    `json:"order"`
}

type StructuredError struct {
	Code      string `json:"code"`
	Message   string `json:"message"`
	Reproduce string `json:"reproduce"`
	Hint      string `json:"hint"`
	Retryable bool   `json:"retryable"`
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

const FixedID = "INV-0001"
const FixedClock = "2026-01-01T00:00:00Z"

var Operations = []string{"issue_invoice", "add_discount", "cancel_invoice"}
