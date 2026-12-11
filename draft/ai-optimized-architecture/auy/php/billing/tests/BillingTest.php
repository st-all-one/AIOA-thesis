<?php
declare(strict_types=1);

namespace Billing\Tests;

use Billing\Api\AppError;
use Billing\Api\DomainEvent;
use Billing\Api\InvoiceDoc;
use function Billing\Api\doc;
use function Billing\Api\event;
use function Billing\Api\project;
use function Billing\Api\replay;
use function Billing\Adapters\recordingTelemetry;
use function Billing\root;
use function Repo\Api\dispatch;
use function Repo\Api\gateSecretsAbsent;


require_once dirname(__DIR__, 2) . '/tools/autoload.php';

/** @return array{module:string,assertions:int,passed:int,failed:int,details:list<string>} */
function run(): array
{
    $details = [];
    $passed = 0;
    $failed = 0;
    $check = static function (string $name, bool $ok) use (&$passed, &$failed, &$details): void {
        if ($ok) {
            $passed++;
        } else {
            $failed++;
            $details[] = $name;
        }
    };

    $telemetry = recordingTelemetry();
    $ports = root(null, $telemetry);
    $issue = static fn (array $input) => \Billing\UseCases\issue_invoice(
        $ports['invoices'], $ports['clock'], $ports['ids'], $ports['events'], $telemetry, $input,
    );

    $doc = $issue(['sku' => 'A', 'amountMinor' => 1000]);
    $check('issue returns a document', $doc instanceof InvoiceDoc);
    $check('deterministic number', $doc->node()['number'] === 'INV/0001');
    $check('line description mirrors sku', $doc->node()['lines'][0]['description'] === 'A');
    $check('line amount', $doc->node()['lines'][0]['amountMinor'] === 1000);

    $events = $ports['events']->events();
    $check('one event published', count($events) === 1);
    $check('InvoiceIssued event', $events[0]->name === 'InvoiceIssued');
    $check('fixed clock', $events[0]->at === '2026-01-02T03:04:05Z');
    $check('actor hashed, no PII', $events[0]->actorHash === hash('sha256', 'cli:repo'));
    $check('span name', $telemetry->spans() === ['billing.issue_invoice']);
    $check('logEvent uses the same name', $telemetry->logEvents()[0]['name'] === 'billing.issue_invoice');

    $second = $issue(['sku' => 'B', 'amountMinor' => 500]);
    $check('sequential id', $second->node()['number'] === 'INV/0002');
    $check('events keep explicit order', array_map(static fn (DomainEvent $e): string => $e->name, $ports['events']->events()) === ['InvoiceIssued', 'InvoiceIssued']);

    $nodes = [];
    foreach ($doc->walk() as $node) {
        $nodes[] = $node['kind'];
    }
    $check('walk order is root then lines', $nodes === ['invoice', 'line']);
    $check('seal is byte-stable', $doc->seal() === $doc->seal());
    $json = project('json', $doc);
    $check('json projection', is_array($json) && $json['invoice']['kind'] === 'invoice' && strlen($json['seal']) === 64);
    $summary = project('summary', $doc);
    $check('summary projection', is_array($summary) && $summary['totalMinor'] === 1000);
    $trace = project('trace', $doc);
    $check('trace has policy and hash', is_array($trace) && $trace['policy'] === 'redacted:v1' && $trace['actorHash'] === hash('sha256', 'cli:repo'));
    $semantic = project('semantic', $doc);
    $semanticBytes = json_encode($semantic, JSON_THROW_ON_ERROR);
    $check('semantic projection fields', is_array($semantic) && $semantic['projection'] === 'semantic'
        && count($semantic['nodes']) === 2
        && array_keys($semantic['nodes'][0]) === ['id', 'name', 'nature', 'value', 'lang']
        && $semantic['nodes'][0]['id'] === 'invoice:0' && $semantic['nodes'][0]['nature'] === 'invoice'
        && $semantic['nodes'][0]['value'] === 'INV/0001' && $semantic['nodes'][0]['lang'] === 'pt-BR'
        && $semantic['nodes'][1]['id'] === 'line:1' && $semantic['nodes'][1]['nature'] === 'line'
        && $semantic['nodes'][1]['value'] === 'A');
    $check('semantic projection is deterministic and PII-free',
        $semanticBytes === json_encode(project('semantic', $doc), JSON_THROW_ON_ERROR)
        && !str_contains($semanticBytes, 'cli:repo')
        && !str_contains($semanticBytes, '@'));
    $unknown = project('nope', $doc);
    $check('unknown projection fails loud', $unknown instanceof AppError && $unknown->code === 'E_UNMATCHED'
        && str_contains((string) $unknown->hint, 'json,summary,trace,semantic'));

    $replay = replay($doc, 'full:v1');
    $check('replay uses sealed policy', is_array($replay) && $replay['usedPolicy'] === 'redacted:v1'
        && $replay['currentPolicy'] === 'full:v1' && isset($replay['result']['totalMinor']));

    $fullEvent = event('InvoiceIssued', 'INV-0001', '2026-01-02T03:04:05Z', [], 'cli:repo', 'full:v1');
    $fullDoc = doc($ports['invoices']->load('INV-0001'), $fullEvent);
    $fullReplay = replay($fullDoc, 'redacted:v1');
    $check('full policy replay is the sealed one', is_array($fullReplay)
        && $fullReplay['usedPolicy'] === 'full:v1' && isset($fullReplay['result']['seal']));

    $discount = \Billing\UseCases\add_discount(
        $ports['invoices'], $ports['clock'], $ports['events'], $telemetry,
        ['id' => 'INV-0001', 'percent' => 10],
    );
    $check('discount total', $discount instanceof InvoiceDoc && $ports['invoices']->load('INV-0001')->totalMinor === 900);
    $check('DiscountAdded event', $ports['events']->events()[2]->name === 'DiscountAdded');
    $check('discount telemetry', in_array('billing.add_discount', $telemetry->spans(), true));

    $cancelled = \Billing\UseCases\cancel_invoice(
        $ports['invoices'], $ports['clock'], $ports['events'], $telemetry, ['id' => 'INV-0001'],
    );
    $check('cancel status', $cancelled instanceof InvoiceDoc && $ports['invoices']->load('INV-0001')->status === 'cancelled');
    $check('InvoiceCancelled event', $ports['events']->events()[3]->name === 'InvoiceCancelled');

    $missing = \Billing\UseCases\add_discount(
        $ports['invoices'], $ports['clock'], $ports['events'], $telemetry,
        ['id' => 'INV-9999', 'percent' => 10],
    );
    $check('not found error', $missing instanceof AppError && $missing->code === 'E_NOT_FOUND');
    $conflict = \Billing\UseCases\cancel_invoice(
        $ports['invoices'], $ports['clock'], $ports['events'], $telemetry, ['id' => 'INV-0001'],
    );
    $check('conflict error', $conflict instanceof AppError && $conflict->code === 'E_CONFLICT');
    $invalid = $issue(['sku' => '', 'amountMinor' => -1]);
    $check('invalid error carries reproduce', $invalid instanceof AppError && $invalid->code === 'E_INVALID'
        && isset($invalid->toArray()['reproduce']));

    $unknownOp = dispatch([], '__unknown__', []);
    $check('dispatch unknown op', $unknownOp instanceof AppError && $unknownOp->code === 'E_UNMATCHED'
        && str_contains((string) $unknownOp->hint, implode(',', \Repo\Api\validOps())));

    // Gate condicional: a sonda é isolada pelo helper da camada de ferramenta.
    $clean = gateSecretsAbsent();
    $check('secrets gate green before injection', $clean['ok'] === true);
    $probe = \Repo\Api\goldenProbe([
        'actor' => 'probe@example.invalid',
        'credential' => 'sk-' . 'probe0123456789abcdef',
    ]);
    try {
        $dirty = gateSecretsAbsent();
        $check('fake email/token in golden fails secrets gate', $dirty['ok'] === false
            && $dirty['file'] === $probe['file'] && $dirty['hint'] === \Repo\Api\SECRETS_HINT);
        $check('failure hint does not echo the secret', !str_contains(json_encode($dirty, JSON_THROW_ON_ERROR), 'probe@example.invalid')
            && !str_contains(json_encode($dirty, JSON_THROW_ON_ERROR), 'sk-' . 'probe0123456789abcdef'));
        $conditionalSkipped = array_values(array_filter(
            \Repo\Api\gateDefinitions(),
            static fn (array $definition): bool => ($definition['conditional'] ?? false) !== true,
        ));
        $baseline = ['failed' => 0, 'passed' => 0];
        foreach ($conditionalSkipped as $definition) {
            $result = ($definition['check'])();
            $result['ok'] ? $baseline['passed']++ : $baseline['failed']++;
        }
        $check('baseline stays green with conditional gate skipped', $baseline['failed'] === 0
            && $baseline['passed'] === 14);
    } finally {
        ($probe['cleanup'])();
    }
    $check('removal restores secrets gate', gateSecretsAbsent()['ok'] === true);


    return [
        'module' => 'billing',
        'assertions' => $passed + $failed,
        'passed' => $passed,
        'failed' => $failed,
        'details' => $details,
    ];
}
