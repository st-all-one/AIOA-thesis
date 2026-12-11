package main

type Outcome struct {
	Snapshot string
	Error    *StructuredError
}

func run(operation string) Outcome {
	a := NewAdapter()
	inv, event := issueInvoice(a)

	switch operation {
	case "issue_invoice":
	case "add_discount":
		next, ev, err := addDiscount(inv, 10)
		if err != nil {
			return Outcome{Error: err}
		}
		inv, event = next, ev
	case "cancel_invoice":
		discounted, _, err := addDiscount(inv, 10)
		if err != nil {
			return Outcome{Error: err}
		}
		next, ev, err := cancelInvoice(a, discounted)
		if err != nil {
			return Outcome{Error: err}
		}
		inv, event = next, ev
	default:
		e := unmatched(operation)
		return Outcome{Error: &e}
	}
	return Outcome{Snapshot: snapshot(inv, event, operation)}
}

func render(out Outcome) string {
	if out.Error != nil {
		return errorJSON(*out.Error)
	}
	return out.Snapshot
}
