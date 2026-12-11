<?php

declare(strict_types=1);

function jstr(string $s): string {
    return '"' . str_replace(
        ['\\', '"', "\n"],
        ['\\\\', '\\"', '\\n'],
        $s
    ) . '"';
}

function jopt(string $s): string { return $s === '' ? 'null' : jstr($s); }

function jarray(array $items, int $indent): string {
    if ($items === []) return '[]';
    $pad = str_repeat(' ', $indent + 4);
    $close = str_repeat(' ', $indent + 2);
    return "[\n" . implode(",\n", array_map(fn($s) => $pad . $s, $items)) . "\n" . $close . "]";
}

function jobject(array $fields, int $indent): string {
    if ($fields === []) return '{}';
    $pad = str_repeat(' ', $indent + 2);
    $close = str_repeat(' ', $indent);
    $body = [];
    foreach ($fields as $key => $value) {
        $body[] = $pad . jstr((string)$key) . ': ' . $value;
    }
    return "{\n" . implode(",\n", $body) . "\n" . $close . "}";
}

function jpretty(string $value): string { return $value . "\n"; }
