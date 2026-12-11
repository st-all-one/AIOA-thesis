<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';
require_once __DIR__ . '/commit.php';

function failure_envelope(string $code, string $message, string $reproduce, string $hint): Envelope {
    return new Envelope(false, 'hydrate', null, new StructuredError($code, $message, $reproduce, $hint, false), []);
}

function policy_mismatch_envelope(): Envelope {
    return failure_envelope('policy.mismatch', 'Politica selada divergente.', 'repo run hydrate --json', 'Use a politica selada do traco.');
}

function trace_field(string $json, string $name): ?string {
    $needle = '"' . $name . '":';
    $from = 0;
    while (true) {
        $index = strpos($json, $needle, $from);
        if ($index === false) {
            return null;
        }
        $rest = substr($json, $index + strlen($needle));
        $start = strpos($rest, '"');
        if ($start === false) {
            $from = $index + strlen($needle);
            continue;
        }
        $value = substr($rest, $start + 1);
        $end = strpos($value, '"');
        if ($end !== false) {
            return substr($value, 0, $end);
        }
        $from = $index + strlen($needle);
    }
}

function trace_integer(string $json, string $name): ?string {
    $needle = '"' . $name . '":';
    $index = strpos($json, $needle);
    if ($index === false) {
        return null;
    }
    $rest = ltrim(substr($json, $index + strlen($needle)));
    if (!preg_match('/^-?\d+/', $rest, $matches)) {
        return null;
    }
    return $matches[0];
}

function trace_policy(string $json): ?Policy {
    $sealPolicyId = trace_field($json, 'sealPolicyId');
    $encoder = trace_field($json, 'encoder');
    $roundStrategy = trace_field($json, 'roundStrategy');
    $contextLabel = trace_field($json, 'contextLabel');
    $actorHash = trace_field($json, 'actorHash');
    if ($sealPolicyId === null || $encoder === null || $roundStrategy === null
        || $contextLabel === null || $actorHash === null) {
        return null;
    }
    return new Policy($sealPolicyId, $encoder, $roundStrategy, $contextLabel, $actorHash);
}

function policies_equal(Policy $a, Policy $b): bool {
    return $a->sealPolicyId === $b->sealPolicyId && $a->encoder === $b->encoder
        && $a->roundStrategy === $b->roundStrategy && $a->contextLabel === $b->contextLabel
        && $a->actorHash === $b->actorHash;
}

function trace_ast(string $json, Policy $policy): ?Ast {
    $principal = trace_integer($json, 'principal');
    $n = trace_integer($json, 'n');
    $d = trace_integer($json, 'd');
    $time = trace_integer($json, 'time');
    $strategy = trace_field($json, 'strategy');
    $places = trace_integer($json, 'places');
    $version = trace_field($json, 'version');
    if ($principal === null || $n === null || $d === null || $time === null
        || $strategy === null || $places === null || $d === '0' || (int) $time < 0) {
        return null;
    }
    if ($version !== 'calc.v1' || $strategy !== $policy->roundStrategy) {
        return null;
    }
    return new Ast(
        'calc.v1',
        new Expression($principal, new Rational($n, $d), (int) $time),
        $policy,
        new Rounding($strategy, (int) $places),
    );
}

function hydrate(string $json, Policy $ctx): Envelope {
    $strategy = trace_field($json, 'roundStrategy');
    if ($strategy === null) {
        return failure_envelope('schema.invalid', 'Traco sem estrategia de arredondamento.', 'repo run hydrate --json', 'Reemita o traco com roundStrategy explicito.');
    }
    if (!strategy_allowed($strategy)) {
        return failure_envelope('schema.invalid', 'Estrategia de arredondamento nao reconhecida.', 'repo run hydrate --json', 'Use NBR5891.');
    }
    if (trace_field($json, 'version') !== 'calc.v1'
        || trace_field($json, 'strategy') !== ROUND_STRATEGY
        || trace_integer($json, 'places') === null) {
        return failure_envelope('ast.version', 'Schema da AST desconhecido.', 'repo run hydrate --json', 'Use o schema calc.v1.');
    }
    $tracePolicy = trace_policy($json);
    if ($tracePolicy === null) {
        return failure_envelope('schema.invalid', 'Politica selada ausente do traco.', 'repo run hydrate --json', 'Reemita o traco com a politica selada completa.');
    }
    if (!policies_equal($tracePolicy, sealed_policy())) {
        return policy_mismatch_envelope();
    }
    $signature = trace_field($json, 'signature');
    if ($signature === null) {
        return failure_envelope('schema.invalid', 'Traco sem assinatura.', 'repo run hydrate --json', 'Reemita o traco com assinatura.');
    }
    $sealed = sealed_ast();
    $sealed = new Ast($sealed->version, $sealed->expression, $tracePolicy, $sealed->rounding);
    $expected = fnv1a(canonical_form($sealed, evaluate($sealed->expression)));
    if ($signature !== $expected) {
        return failure_envelope('ast.signature', 'Assinatura da AST divergente.', 'repo run hydrate --json', 'Reemita o traco com a assinatura da politica selada.');
    }
    if (!policies_equal($ctx, $tracePolicy)) {
        return policy_mismatch_envelope();
    }
    $ast = trace_ast($json, $tracePolicy);
    if ($ast === null) {
        return failure_envelope('schema.invalid', 'AST do traco invalida.', 'repo run hydrate --json', 'Reemita o traco com AST completa.');
    }
    $replay = projections_for($ast);
    return $replay === null ? policy_mismatch_envelope() : ok_envelope('hydrate', $replay);
}
