<?php

declare(strict_types=1);

final class FailedAssertion extends Exception {}

function check(bool $condition, string $message): void {
    if (!$condition) throw new FailedAssertion($message);
}

function equal(mixed $expected, mixed $actual, string $message): void {
    if ($expected !== $actual) {
        throw new FailedAssertion($message . ': expected ' . var_export($expected, true)
            . ', got ' . var_export($actual, true));
    }
}
