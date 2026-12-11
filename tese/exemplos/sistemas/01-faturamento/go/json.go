package main

import (
	"fmt"
	"strings"
)

func jstr(s string) string {
	var b strings.Builder
	b.WriteByte('"')
	for _, r := range s {
		switch r {
		case '"':
			b.WriteString(`\"`)
		case '\\':
			b.WriteString(`\\`)
		case '\n':
			b.WriteString(`\n`)
		default:
			if r < ' ' {
				b.WriteString(fmt.Sprintf(`\u%04x`, r))
			} else {
				b.WriteRune(r)
			}
		}
	}
	b.WriteByte('"')
	return b.String()
}

func jopt(s string) string {
	if s == "" {
		return "null"
	}
	return jstr(s)
}

func jnum(n int64) string { return fmt.Sprintf("%d", n) }

func jarray(items []string, indent int) string {
	if len(items) == 0 {
		return "[]"
	}
	pad := strings.Repeat(" ", indent+4)
	closePad := strings.Repeat(" ", indent+2)
	body := make([]string, 0, len(items))
	for _, it := range items {
		body = append(body, pad+it)
	}
	return "[\n" + strings.Join(body, ",\n") + "\n" + closePad + "]"
}

type field struct {
	key   string
	value string
}

func f(key, value string) field { return field{key, value} }

func jobject(fields []field, indent int) string {
	if len(fields) == 0 {
		return "{}"
	}
	pad := strings.Repeat(" ", indent+2)
	closePad := strings.Repeat(" ", indent)
	body := make([]string, 0, len(fields))
	for _, x := range fields {
		body = append(body, pad+jstr(x.key)+": "+x.value)
	}
	return "{\n" + strings.Join(body, ",\n") + "\n" + closePad + "}"
}

func jpretty(value string) string { return value + "\n" }
