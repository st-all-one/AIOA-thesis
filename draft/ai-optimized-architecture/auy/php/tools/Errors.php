<?php
declare(strict_types=1);

namespace Repo\Api;

use Billing\Api\AppError;

// Erro éValor com código e reprodução; nunca `throw new Exception("deu ruim")`.
function err(string $code, string $message, array $reproduce, ?string $hint = null, bool $retryable = false): AppError
{
    return new AppError($code, $message, $reproduce, $hint, $retryable);
}

function isErr(mixed $value): bool
{
    return $value instanceof AppError;
}

function exitCode(string $code): int
{
    return match ($code) {
        'E_INVALID', 'E_UNMATCHED' => 2,
        'E_NOT_FOUND' => 3,
        'E_CONFLICT' => 4,
        'E_IO' => 5,
        'E_TIMEOUT' => 6,
        'E_CONFIG' => 7,
        'E_SCHEMA' => 8,
        'E_INTERNAL' => 70,
        default => 70,
    };
}

/** @param list<string> $options */
function suggest(string $value, array $options): string
{
    if ($options === []) {
        return '';
    }
    $best = $options[0];
    $distance = levenshtein(strtolower($value), strtolower($best));
    foreach ($options as $option) {
        $candidate = levenshtein(strtolower($value), strtolower($option));
        if ($candidate < $distance) {
            $best = $option;
            $distance = $candidate;
        }
    }

    return $best;
}

/** @param list<string> $options */
function choose(string $name, mixed $value, array $options): string|AppError
{
    if (!is_string($value) || !in_array($value, $options, true)) {
        $shown = is_scalar($value) ? (string) $value : gettype($value);

        return err(
            'E_INVALID',
            "invalid {$name} '{$shown}'",
            ['name' => $name, 'value' => $shown],
            'valid: ' . implode(',', $options) . '; did you mean ' . suggest($shown, $options) . '?',
        );
    }

    return $value;
}
