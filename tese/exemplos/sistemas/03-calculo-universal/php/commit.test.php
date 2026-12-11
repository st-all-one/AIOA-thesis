<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';
require_once __DIR__ . '/commit.php';
require_once __DIR__ . '/hydrate.php';
require_once __DIR__ . '/cli.php';

$assertions = 0;
function check(bool $condition, string $message): void {
    global $assertions;
    $assertions++;
    if (!$condition) {
        fwrite(STDERR, "FAIL: $message\n");
        exit(1);
    }
}
function golden(string $name): string {
    return (string) file_get_contents(__DIR__ . '/golden/' . $name);
}
function canonical(string $text): string {
    $value = json_decode($text, true, 512, JSON_THROW_ON_ERROR);
    ksort($value);
    return (string) json_encode($value, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
}

$result = evaluate(sealed_ast()->expression);
check($result->n === '96702579' && $result->d === '6400', 'racional exato');
check(round_nbr5891($result, 2) === '15.109,78', 'arredondamento NBR5891');

$data = projections_for(sealed_ast());
check($data !== null, 'projecoes');
$commit = json_encode(envelope_array(ok_envelope('commit', $data)), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
check(canonical((string) $commit) === canonical(golden('commit.json')), 'golden commit');

$trace = json_encode(['data' => ['projections' => ['trace' => [
    'ast' => [
        'expression' => [
            'principal' => 10000,
            'rate' => ['n' => 1475, 'd' => 10000],
            'time' => 3,
        ],
        'policy' => [
            'sealPolicyId' => SEAL_POLICY_ID,
            'encoder' => ENCODER,
            'roundStrategy' => ROUND_STRATEGY,
            'contextLabel' => CONTEXT_LABEL,
            'actorHash' => ACTOR_HASH,
        ],
        'rounding' => ['strategy' => ROUND_STRATEGY, 'places' => 2],
        'version' => 'calc.v1',
    ],
    'finalResult' => ['n' => 96702579, 'd' => 6400],
    'roundStrategy' => ROUND_STRATEGY,
    'signature' => $data->trace->signature,
]]]], JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES);
$replay = hydrate((string) $trace, sealed_policy());
$replayAgain = hydrate((string) $trace, sealed_policy());
check($replay->success && $replayAgain->success, 'replay');
check(canonical((string) json_encode(envelope_array($replay))) === canonical((string) json_encode(envelope_array($replayAgain))), 'dupla hidratacao');
check($replay->data?->trace?->signature === $data->trace->signature, 'assinatura preservada');
check(canonical((string) json_encode(envelope_array($replay), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)) === canonical(golden('replay.json')), 'golden replay');

$foreignCtx = new Policy('policy.outra.v1', ENCODER, ROUND_STRATEGY, CONTEXT_LABEL, ACTOR_HASH);
$mismatch = hydrate((string) $trace, $foreignCtx);
check($mismatch->error?->code === 'policy.mismatch', 'policy mismatch');
check(canonical((string) json_encode(envelope_array($mismatch), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES)) === canonical(golden('policy_mismatch.json')), 'golden mismatch');

$rendered = strtolower((string) json_encode(envelope_projections($data), JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES));
foreach (['@', 'uuid', 'token', 'username', '/home/', '2026-'] as $needle) {
    check(!str_contains($rendered, $needle), 'PII: ' . $needle);
}
check(ACTOR_HASH === 'a7f3c9', 'ator curto');
check(strategy_allowed(ROUND_STRATEGY) && !strategy_allowed('HALF_UP'), 'conjunto fechado');
check(fnv1a('calc.v1|A=a7f3c9') === fnv1a('calc.v1|A=a7f3c9'), 'determinismo da assinatura');
check(fnv1a('calc.v1|A=a7f3c9') !== fnv1a('calc.v1|A=a7f3ca'), 'assinatura distinta');
check(unmatched_envelope()->error?->code === 'unmatched.operation', 'erro nao casado');
check(policy_mismatch_envelope()->error?->code === 'policy.mismatch', 'erro de politica');
check(SYSTEM === 'calculo-universal' && OPERATIONS === ['commit', 'hydrate'], 'metadados');
check(hydrate('{"roundStrategy":"HALF_UP"}', sealed_policy())->error?->code === 'schema.invalid', 'estrategia validada antes de recomputar');
check(hydrate(str_replace('calc.v1', 'calc.v2', (string) $trace), sealed_policy())->error?->code === 'ast.version', 'schema desconhecido');
check(hydrate(str_replace($data->trace->signature, 'deadbeef', (string) $trace), sealed_policy())->error?->code === 'ast.signature', 'assinatura invalida');

fwrite(STDOUT, "8 tests passed, $assertions assertions\n");
