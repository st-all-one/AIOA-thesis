<?php
declare(strict_types=1);

namespace Repo\Api;

use Billing\Api\AppError;

const MODULES = ['billing', 'payments'];
const LIST_KEYS = ['public.contracts', 'public.events', 'read_first', 'invariants'];

function rootDir(): string
{
    return dirname(__DIR__);
}

function moduleDir(string $module): string
{
    return rootDir() . '/' . $module;
}

function manifestPath(string $module): string
{
    return moduleDir($module) . '/MANIFEST.md';
}

/** @return list<string> */
function requiredKeys(string $module): array
{
    $keys = [
        'id', 'token', 'public.contracts', 'public.events',
        'commands.test', 'commands.verify', 'commands.context',
        'read_first', 'invariants',
    ];
    if ($module === 'billing') {
        array_splice($keys, 4, 0, ['data.tables']);
    }

    return $keys;
}

/** @return array<string,mixed>|AppError */
function parseManifest(string $module): array|AppError
{
    $path = manifestPath($module);
    if (!is_file($path)) {
        return err('E_NOT_FOUND', "manifest not found: {$module}", ['path' => $path]);
    }
    $raw = file_get_contents($path);
    if ($raw === false) {
        return err('E_IO', "cannot read manifest: {$module}", ['path' => $path]);
    }

    $lines = explode("\n", $raw);
    if (($lines[0] ?? '') !== '---') {
        return err('E_SCHEMA', "manifest must start with '---'", ['path' => $path], 'front matter chato: uma chave por linha');
    }

    $data = [];
    $front = [];
    $closed = false;
    $count = count($lines);
    for ($i = 1; $i < $count; $i++) {
        $line = trim($lines[$i]);
        if ($line === '---') {
            $closed = true;
            break;
        }
        $front[] = $line;
        if ($line === '') {
            continue;
        }
        if (!str_contains($line, ':')) {
            return err('E_SCHEMA', "manifest line {$i} has no ':'", ['path' => $path, 'line' => $i]);
        }
        [$key, $value] = explode(':', $line, 2);
        $key = trim($key);
        $value = trim($value);
        if ($key === '' || array_key_exists($key, $data)) {
            return err('E_SCHEMA', "invalid or duplicate key '{$key}'", ['path' => $path, 'line' => $i]);
        }
        $data[$key] = in_array($key, LIST_KEYS, true) && $value !== ''
            ? array_values(array_filter(array_map('trim', explode(',', $value)), static fn (string $part): bool => $part !== ''))
            : $value;
    }
    if (!$closed) {
        return err('E_SCHEMA', "manifest front matter not closed: {$module}", ['path' => $path]);
    }

    $data['_raw'] = implode("\n", $front);
    $data['_path'] = $path;

    return $data;
}

/** @param list<string> $modules @return array<string,array<string,mixed>>|AppError */
function allManifests(array $modules): array|AppError
{
    $out = [];
    foreach ($modules as $module) {
        $manifest = parseManifest($module);
        if ($manifest instanceof AppError) {
            return $manifest;
        }
        $out[$module] = $manifest;
    }

    return $out;
}

/** @param array<string,array<string,mixed>> $manifests */
function manifestsHash(array $manifests): string
{
    $sorted = $manifests;
    uasort($sorted, static fn (array $a, array $b): int => strcmp((string) $a['token'], (string) $b['token']));
    $payload = '';
    foreach ($sorted as $manifest) {
        $payload .= $manifest['token'] . "\n" . $manifest['_raw'] . "\n";
    }

    $hash = 0x811c9dc5;
    $length = strlen($payload);
    for ($i = 0; $i < $length; $i++) {
        $hash ^= ord($payload[$i]);
        $hash = ($hash * 0x01000193) & 0xffffffff;
    }

    return str_pad(dechex($hash), 8, '0', STR_PAD_LEFT);
}

function manifestLine(string $module, string $key): int
{
    $lines = file(manifestPath($module), FILE_IGNORE_NEW_LINES);
    if ($lines === false) {
        return 1;
    }
    foreach ($lines as $i => $line) {
        if (str_starts_with(trim($line), $key . ':')) {
            return $i + 1;
        }
    }

    return 1;
}
