package main

func addDiscount(inv Invoice, percent int64) (Invoice, Event, *StructuredError) {
	if percent < 0 || percent > 100 {
		return inv, Event{}, &StructuredError{
			Code: "invalid.discount", Message: "Desconto fora do intervalo.",
			Reproduce: "repo run add_discount --json",
			Hint:      "Informe um percentual entre 0 e 100", Retryable: false,
		}
	}
	inv.DiscountPercent = percent
	inv.TotalMinor = inv.SubtotalMinor * (100 - percent) / 100
	inv.Status = "discounted"
	return inv, Event{Name: "", Schema: "", Listeners: []string{}, Order: 0}, nil
}
