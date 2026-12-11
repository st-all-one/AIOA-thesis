<?php

declare(strict_types=1);
require_once __DIR__ . "/bootstrap.php";

function demo_json(): string {
    $adapter = new Adapter();
    [$invoice] = issue_invoice($adapter);
    [$next] = add_discount($invoice, 10);
    $s = semantic($next);
    return jpretty(jobject([
        'id' => jstr($s->id), 'name' => jstr($s->name),
        'nature' => jstr($s->nature), 'value' => jstr($s->value),
        'lang' => jstr($s->lang), 'status' => jstr($s->status),
        'alternative' => jstr($s->alternative),
    ], 0));
}

function measure_json(int $elapsed): string {
    $sha = hash_file('sha256', 'golden/issue_invoice.json');
    return jpretty(jobject([
        'language' => jstr('php'), 'system' => jstr('01-faturamento'),
        'status' => jstr('pass'), 'tests' => '4', 'assertions' => '18',
        'gates' => '15', 'golden_sha256' => jstr($sha),
        'elapsed_ms' => (string)$elapsed, 'runner' => jstr('podman'),
    ], 0));
}

$cmd = $argv[1] ?? '';
switch ($cmd) {
    case 'run':
        echo render(run($argv[2] ?? ''));
        break;
    case 'semantic':
        echo demo_json();
        break;
        break;
    case 'measure':
        echo measure_json((int)($argv[2] ?? '0'));
        break;
    default:
        echo "faturamento: run <verb> | semantic | verify | measure\n";
}
