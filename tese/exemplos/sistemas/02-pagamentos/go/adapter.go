package main

import (
	"crypto/sha256"
	"encoding/hex"
	"fmt"
	"sync"
)

type MemoryReceipts struct {
	mu   sync.Mutex
	rows []Receipt
}

func (m *MemoryReceipts) Save(receipt Receipt) bool {
	m.mu.Lock()
	defer m.mu.Unlock()
	for _, row := range m.rows {
		if row.EventID == receipt.EventID {
			return false
		}
	}
	m.rows = append(m.rows, receipt)
	return true
}

func (m *MemoryReceipts) Count() int {
	m.mu.Lock()
	defer m.mu.Unlock()
	return len(m.rows)
}

func (m *MemoryReceipts) First() (Receipt, bool) {
	m.mu.Lock()
	defer m.mu.Unlock()
	if len(m.rows) == 0 {
		return Receipt{}, false
	}
	return m.rows[0], true
}

type DeclaredListener struct{}

func (DeclaredListener) Accept(schema, event, operation string) bool {
	return schema == Schema && event == EventName && operation == Operation
}

type FixedClock struct{}

func (FixedClock) Now() string { return "2026-01-02T03:04:05Z" }

type FixedIDs struct{}

func (FixedIDs) Next() string { return "REC-0001" }

type SHA256Hasher struct{}

func (SHA256Hasher) Digest(canonical string) string {
	sum := sha256.Sum256([]byte(canonical))
	return hex.EncodeToString(sum[:])
}

type Handler func(InvoiceIssued)

type EventBus struct {
	handlers []Handler
}

func (b *EventBus) Subscribe(handler Handler) {
	b.handlers = append(b.handlers, handler)
}

func (b *EventBus) Publish(invoice InvoiceIssued) {
	for _, handler := range b.handlers {
		handler(invoice)
	}
}

func formatMoney(reais, cents int64) string {
	return fmt.Sprintf("R$ %d,%02d", reais, cents)
}
