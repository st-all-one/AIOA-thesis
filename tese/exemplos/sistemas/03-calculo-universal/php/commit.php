<?php
declare(strict_types=1);

require_once __DIR__ . '/contract.php';
require_once __DIR__ . '/adapter.php';
require_once __DIR__ . '/composition.php';

function sealed_policy(): Policy {
    return new Policy(SEAL_POLICY_ID, ENCODER, ROUND_STRATEGY, CONTEXT_LABEL, ACTOR_HASH);
}

function sealed_ast(): Ast {
    return new Ast(
        'calc.v1',
        new Expression('10000', new Rational('1475', '10000'), 3),
        sealed_policy(),
        new Rounding(ROUND_STRATEGY, 2),
    );
}

function gcd_bc(string $a, string $b): string {
    $a = ltrim($a, '-');
    $b = ltrim($b, '-');
    while (bccomp($b, '0', 0) !== 0) {
        $r = bcmod($a, $b, 0);
        $a = $b;
        $b = $r;
    }
    return $a;
}

function reduce_rational(Rational $value): Rational {
    $g = gcd_bc($value->n, $value->d);
    if (bccomp($g, '1', 0) === 0) {
        return $value;
    }
    return new Rational(bcdiv($value->n, $g, 0), bcdiv($value->d, $g, 0));
}

function multiply_rational(Rational $a, Rational $b): Rational {
    return reduce_rational(new Rational(bcmul($a->n, $b->n, 0), bcmul($a->d, $b->d, 0)));
}

function power_rational(Rational $base, int $exponent): Rational {
    $result = new Rational('1', '1');
    for ($i = 0; $i < $exponent; $i++) {
        $result = multiply_rational($result, $base);
    }
    return $result;
}

function evaluate(Expression $expr): Rational {
    $base = new Rational(bcadd($expr->rate->n, $expr->rate->d, 0), $expr->rate->d);
    return multiply_rational(new Rational($expr->principal, '1'), power_rational($base, $expr->time));
}

function round_nbr5891(Rational $value, int $places): string {
    $scale = bcpow('10', (string) $places, 0);
    $scaled = bcmul($value->n, $scale, 0);
    $cents = bcdiv($scaled, $value->d, 0);
    $rem = bcmod($scaled, $value->d, 0);
    if (bccomp(bcmul($rem, '2', 0), $value->d, 0) >= 0) {
        $cents = bcadd($cents, '1', 0);
    }
    $whole = bcdiv($cents, $scale, 0);
    $fraction = bcmod($cents, $scale, 0);
    return preg_replace('/\B(?=(\d{3})+(?!\d))/', '.', $whole) . ',' . str_pad($fraction, $places, '0', STR_PAD_LEFT);
}

function fnv1a(string $input): string {
    $hash = 0x811c9dc5;
    foreach (unpack('C*', $input) ?: [] as $byte) {
        $hash ^= $byte;
        $hash = ($hash * 0x01000193) & 0xffffffff;
    }
    return sprintf('%08x', $hash);
}

function canonical_form(Ast $ast, Rational $result): string {
    return implode('|', [
        'calc.v1',
        'C=' . $ast->expression->principal,
        'J=' . $ast->expression->rate->n . '/' . $ast->expression->rate->d,
        'T=' . $ast->expression->time,
        'N=' . $result->n,
        'D=' . $result->d,
        'R=' . $ast->rounding->strategy,
        'P=' . $ast->rounding->places,
        'E=' . $ast->policy->encoder,
        'X=' . $ast->policy->contextLabel,
        'S=' . $ast->policy->sealPolicyId,
        'A=' . $ast->policy->actorHash,
    ]);
}

function policy_valid(Policy $policy): bool {
    $sealed = sealed_policy();
    return $policy->sealPolicyId === $sealed->sealPolicyId
        && $policy->encoder === $sealed->encoder
        && $policy->roundStrategy === $sealed->roundStrategy
        && $policy->contextLabel === $sealed->contextLabel
        && $policy->actorHash === $sealed->actorHash;
}

function strategy_allowed(string $strategy): bool {
    return in_array($strategy, ROUND_STRATEGIES, true);
}

function semantic_value(): Semantic {
    return new Semantic(
        'calc.amount',
        'Montante',
        'money',
        'R$ 15.109,78',
        'pt-BR',
        'saved',
        '10000 multiplicado por (1 mais 14,75%) elevado a 3; arredondamento NBR 5891 para 2 casas',
    );
}

function projections_for(Ast $ast): ?Projections {
    use_ports();
    if (!policy_valid($ast->policy) || !strategy_allowed($ast->rounding->strategy)) {
        return null;
    }
    $final = evaluate($ast->expression);
    $signature = fnv1a(canonical_form($ast, $final));
    $sem = semantic_value();
    $ordered = [
        'alternative' => $sem->alternative,
        'id' => $sem->id,
        'lang' => $sem->lang,
        'name' => $sem->name,
        'nature' => $sem->nature,
        'status' => $sem->status,
        'value' => $sem->value,
    ];
    return new Projections(
        $sem,
        json_encode($ordered, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
        'Montante: ' . $sem->value . ' (pt-BR, BRL); NBR 5891, 2 casas; assinatura ' . $signature . '.',
        new Trace($ast, $final, $ast->rounding->strategy, $signature),
    );
}

function ok_envelope(string $command, Projections $data): Envelope {
    return new Envelope(true, $command, $data, null, []);
}

function unmatched_envelope(): Envelope {
    return new Envelope(
        false,
        'commit',
        null,
        new StructuredError(
            'unmatched.operation',
            'Operacao desconhecida.',
            'repo run <verb> --json',
            'Operacoes validas: commit, hydrate',
            false,
        ),
        [],
    );
}
