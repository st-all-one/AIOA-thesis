package main

import (
	"encoding/json"
	"fmt"
	"io"
	"os"
)

func main() {
	verb := ""
	if len(os.Args) > 1 {
		verb = os.Args[1]
	}
	envelope := Dispatch(verb, readStdin())
	text, err := envelopeJSON(envelope)
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(70)
	}
	var pretty json.RawMessage
	_ = json.Unmarshal([]byte(text), &pretty)
	formatted, _ := json.MarshalIndent(envelope, "", "  ")
	fmt.Println(string(formatted))
	if !envelope.Success {
		os.Exit(2)
	}
}

func Dispatch(verb, input string) Envelope {
	switch verb {
	case "commit":
		data, valid := ProjectionsFor(SealedAST)
		if !valid {
			return Unmatched()
		}
		return OK("commit", *data)
	case "hydrate":
		return Hydrate(input, SealedPolicy)
	default:
		return Unmatched()
	}
}

func readStdin() string {
	if _, err := os.Stdin.Stat(); err != nil {
		return "{}"
	}
	data, err := io.ReadAll(os.Stdin)
	if err != nil {
		return "{}"
	}
	if len(data) == 0 {
		return "{}"
	}
	return string(data)
}
