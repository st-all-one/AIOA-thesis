<?php
declare(strict_types=1);

const SYSTEM = 'calculo-universal';
const OPERATIONS = ['commit', 'hydrate'];
const ROUND_STRATEGIES = ['NBR5891'];
const SEAL_POLICY_ID = 'policy.calculo.v1';
const ENCODER = 'HEX';
const ROUND_STRATEGY = 'NBR5891';
const CONTEXT_LABEL = 'financial';
const ACTOR_HASH = 'a7f3c9';

final class Rational {
    public function __construct(public readonly string $n, public readonly string $d) {}
}

final class Policy {
    public function __construct(
        public readonly string $sealPolicyId,
        public readonly string $encoder,
        public readonly string $roundStrategy,
        public readonly string $contextLabel,
        public readonly string $actorHash,
    ) {}
}

final class Expression {
    public function __construct(
        public readonly string $principal,
        public readonly Rational $rate,
        public readonly int $time,
    ) {}
}

final class Rounding {
    public function __construct(public readonly string $strategy, public readonly int $places) {}
}

final class Ast {
    public function __construct(
        public readonly string $version,
        public readonly Expression $expression,
        public readonly Policy $policy,
        public readonly Rounding $rounding,
    ) {}
}

final class Semantic {
    public function __construct(
        public readonly string $id,
        public readonly string $name,
        public readonly string $nature,
        public readonly string $value,
        public readonly string $lang,
        public readonly string $status,
        public readonly string $alternative,
    ) {}
}

final class Trace {
    public function __construct(
        public readonly Ast $ast,
        public readonly Rational $finalResult,
        public readonly string $roundStrategy,
        public readonly string $signature,
    ) {}
}

final class Projections {
    public function __construct(
        public readonly Semantic $semantic,
        public readonly string $json,
        public readonly string $summary,
        public readonly Trace $trace,
    ) {}
}

final class StructuredError {
    public function __construct(
        public readonly string $code,
        public readonly string $message,
        public readonly string $reproduce,
        public readonly string $hint,
        public readonly bool $retryable,
    ) {}
}

final class Envelope {
    public function __construct(
        public readonly bool $success,
        public readonly string $command,
        public readonly ?Projections $data,
        public readonly ?StructuredError $error,
        public readonly array $warnings,
    ) {}
}

interface Port {
    public function now(): string;
    public function newId(): string;
    public function emit(string $event): void;
}
