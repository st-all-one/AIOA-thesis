<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';
require_once __DIR__ . '/commit.php';
require_once __DIR__ . '/hydrate.php';

function envelope_array(Envelope $envelope): array {
    return [
        'success' => $envelope->success,
        'command' => $envelope->command,
        'data' => $envelope->data === null ? null : envelope_projections($envelope->data),
        'error' => $envelope->error === null ? null : [
            'code' => $envelope->error->code,
            'hint' => $envelope->error->hint,
            'message' => $envelope->error->message,
            'reproduce' => $envelope->error->reproduce,
            'retryable' => $envelope->error->retryable,
        ],
        'warnings' => $envelope->warnings,
    ];
}

function envelope_projections(Projections $data): array {
    return ['projections' => [
        'json' => $data->json,
        'semantic' => [
            'id' => $data->semantic->id,
            'name' => $data->semantic->name,
            'nature' => $data->semantic->nature,
            'value' => $data->semantic->value,
            'lang' => $data->semantic->lang,
            'status' => $data->semantic->status,
            'alternative' => $data->semantic->alternative,
        ],
        'summary' => $data->summary,
        'trace' => [
            'ast' => [
                'expression' => [
                    'principal' => (int) $data->trace->ast->expression->principal,
                    'rate' => [
                        'n' => (int) $data->trace->ast->expression->rate->n,
                        'd' => (int) $data->trace->ast->expression->rate->d,
                    ],
                    'time' => $data->trace->ast->expression->time,
                ],
                'policy' => [
                    'actorHash' => $data->trace->ast->policy->actorHash,
                    'contextLabel' => $data->trace->ast->policy->contextLabel,
                    'encoder' => $data->trace->ast->policy->encoder,
                    'roundStrategy' => $data->trace->ast->policy->roundStrategy,
                    'sealPolicyId' => $data->trace->ast->policy->sealPolicyId,
                ],
                'rounding' => [
                    'places' => $data->trace->ast->rounding->places,
                    'strategy' => $data->trace->ast->rounding->strategy,
                ],
                'version' => $data->trace->ast->version,
            ],
            'finalResult' => [
                'n' => (int) $data->trace->finalResult->n,
                'd' => (int) $data->trace->finalResult->d,
            ],
            'roundStrategy' => $data->trace->roundStrategy,
            'signature' => $data->trace->signature,
        ],
    ]];
}

function dispatch(string $verb, string $input): Envelope {
    if ($verb === 'commit') {
        $data = projections_for(sealed_ast());
        return $data === null ? unmatched_envelope() : ok_envelope('commit', $data);
    }
    if ($verb === 'hydrate') {
        return hydrate($input, sealed_policy());
    }
    return unmatched_envelope();
}

if (realpath($_SERVER['argv'][0] ?? '') === realpath(__FILE__)) {
    $verb = $argv[1] ?? '';
    $input = $verb === 'hydrate' ? (stream_get_contents(STDIN) ?: '{}') : '';
    $envelope = dispatch($verb, $input);
    echo json_encode(envelope_array($envelope), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES | JSON_PRETTY_PRINT) . "\n";
    exit($envelope->success ? 0 : 2);
}
