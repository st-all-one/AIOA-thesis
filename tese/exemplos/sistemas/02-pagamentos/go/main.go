package main

import (
	"encoding/json"
	"fmt"
	"os"
)


func envelope(command string, data any, err any, success bool) string {
	value := map[string]any{
		"success": success,
		"command": command,
		"data":    data,
		"error":   err,
		"warnings": []any{},
	}
	encoded, _ := json.Marshal(value)
	return string(encoded)
}

func emit(value string) {
	fmt.Println(value)
}

func main() {
	args := os.Args[1:]
	command := ""
	if len(args) > 0 {
		command = args[0]
	}
	runtime := NewRuntime()
	invoice := InvoiceIssued{InvoiceID: "INV-0001", AmountMinor: 22500}

	switch command {
	case "run":
		verb := ""
		if len(args) > 1 {
			verb = args[1]
		}
		if verb == "replay" {
			for range 3 {
				_, _ = runtime.Dispatch(Schema, EventName, Operation, invoice)
			}
		}
		value, appErr := runtime.Dispatch(Schema, EventName, Operation, invoice)
		if verb == "unmatched" {
			value, appErr = runtime.Dispatch("event/unknown", EventName, Operation, invoice)
		}
		if appErr != nil {
			emit(envelope("run", map[string]any{}, appErr, false))
			return
		}
		data := map[string]any{"semantic": value}
		if verb == "replay" {
			data["receipt_count"] = runtime.Receipts.Count()
		}
		emit(envelope("run", data, nil, true))
	case "golden":
		canonical := `{"amountMinor":22500,"emitter":"faturamento","event":"InvoiceIssued","invoice_id":"INV-0001","operation":{"id":"record_received"},"schema":"event/1"}`
		hasher := SHA256Hasher{}
		eventID := hasher.Digest(canonical)
		emit(envelope("golden", map[string]any{
			"input": map[string]any{
				"schema": Schema,
				"operation": map[string]string{"id": Operation},
				"event": EventName,
				"emitter": "faturamento",
				"invoice_id": "INV-0001",
				"amountMinor": 22500,
				"event_id": eventID,
			},
			"receipt": Receipt{ID: "REC-0001", EventID: eventID, InvoiceID: "INV-0001", AmountMinor: 22500},
			"actor_hash": "94bcaaa4",
		}, nil, true))
	default:
		fmt.Fprintf(os.Stderr, "pagamentos: unsupported command: %s\n", command)
		os.Exit(2)
	}
}

