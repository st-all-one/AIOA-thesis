<?php
declare(strict_types=1);

namespace Repo\Api;

use Billing\Api\AppError;
use function Billing\Api\project_many;
use function Billing\Api\valid_projections;

const VERBS = ['index', 'ctx', 'test', 'verify', 'run', 'gen'];
const FLAGS = ['all', 'full', 'check'];

/** @return array{verb:string,params:array<string,list<string>>,flags:array<string,bool>,inputs:list<string>}|AppError */
function parseArgs(array $args): array|AppError
{
    $verb = null;
    $params = [];
    $flags = [];
    $inputs = [];
    $count = count($args);
    for ($i = 0; $i < $count; $i++) {
        $token = $args[$i];
        if (str_starts_with($token, '--')) {
            $flag = substr($token, 2);
            if ($flag === 'input') {
                if (!isset($args[$i + 1])) {
                    return err('E_INVALID', '--input needs a JSON object', ['flag' => $flag], 'ex: --input \'{"sku":"A","amountMinor":1000}\'');
                }
                $inputs[] = $args[++$i];
                continue;
            }
            if (!in_array($flag, FLAGS, true)) {
                return err('E_INVALID', "invalid flag '{$flag}'", ['flag' => $flag],
                    'valid: --all,--full,--check,--input <json>');
            }
            $flags[$flag] = true;
            continue;
        }
        if (str_contains($token, '=')) {
            [$key, $value] = explode('=', $token, 2);
            if ($key === '' || $value === '') {
                return err('E_INVALID', "empty key/value in '{$token}'", ['arg' => $token]);
            }
            foreach (explode(',', $value) as $part) {
                if ($part === '') {
                    return err('E_INVALID', "empty list item in '{$token}'", ['arg' => $token],
                        'use comma or repeated key=value, never spaces');
                }
                $params[$key][] = $part;
            }
            continue;
        }
        if ($verb === null) {
            $verb = $token;
            continue;
        }
        return err('E_INVALID', "unexpected positional argument '{$token}'", ['arg' => $token],
            'space-separated lists do not exist; use comma or repeated key=value');
    }
    if ($verb === null) {
        return err('E_INVALID', 'missing command', [], 'valid: ' . implode(',', VERBS));
    }
    $command = choose('command', $verb, VERBS);
    if ($command instanceof AppError) {
        return $command;
    }
    foreach (array_keys($params) as $key) {
        if (!in_array($key, ['module', 'op', 'projection'], true)) {
            return err('E_INVALID', "unknown key '{$key}'", ['key' => $key], 'valid: module,op,projection');
        }
    }

    return ['verb' => $command, 'params' => $params, 'flags' => $flags, 'inputs' => $inputs];
}

/** @return list<string>|AppError */
function resolveModules(array $params, array $flags, bool $allowAll): array|AppError
{
    $raw = $params['module'] ?? [];
    if ($raw === []) {
        if ($allowAll && isset($flags['all'])) {
            return MODULES;
        }

        return err('E_INVALID', 'module is required', [],
            $allowAll ? 'use --all or module=billing,payments' : 'use module=billing or module=payments');
    }
    $modules = [];
    foreach ($raw as $value) {
        $module = choose('module', $value, MODULES);
        if ($module instanceof AppError) {
            return $module;
        }
        $modules[] = $module;
    }

    return array_values(array_unique($modules));
}

/** @return array<string,mixed>|AppError */
function ctxData(string $module, bool $full): array|AppError
{
    $manifest = parseManifest($module);
    if ($manifest instanceof AppError) {
        return $manifest;
    }
    $readFirst = $manifest['read_first'];
    $limit = $full ? count($readFirst) : min(3, count($readFirst));
    $prefix = static fn (string $path): string => $module . '/' . $path;

    return [
        'module' => $module,
        'token' => $manifest['token'],
        'contracts' => $manifest['public.contracts'],
        'events' => $manifest['public.events'],
        'invariants' => $manifest['invariants'],
        'read_first' => array_map($prefix, array_slice($readFirst, 0, $limit)),
        'dropped' => array_map($prefix, array_slice($readFirst, $limit)),
        'reason' => $full ? '--full: all read_first files' : 'default limit 3; use --full to get all',
        'verify' => 'repo verify module=' . $module,
    ];
}

/** @return array<string,mixed>|AppError */
function verifyCommand(array $modules): array|AppError
{
    // Qualquer módulo roda a mesma ordem fixa de gates; falhas são acumuladas.
    $report = runGates();
    if ($report['failed'] > 0) {
        return err('E_SCHEMA', "{$report['failed']} gate(s) failed", ['report' => $report],
            'fix the reported file/line, then rerun verify');
    }

    return $report + ['modules' => $modules];
}

/** @return array<string,mixed>|AppError */
function runCommand(array $params, array $inputs): array|AppError
{
    $ops = $params['op'] ?? [];
    if ($ops === []) {
        return err('E_INVALID', 'op is required', [], 'valid: ' . implode(',', validOps()));
    }
    $decoded = [];
    foreach ($inputs as $index => $raw) {
        try {
            $value = json_decode($raw, true, 512, JSON_THROW_ON_ERROR);
        } catch (\JsonException $exception) {
            return err('E_SCHEMA', '--input must be a JSON object',
                ['input' => $raw, 'detail' => $exception->getMessage()],
                'ex: --input \'{"sku":"A","amountMinor":1000}\'');
        }
        if (!is_array($value) || array_is_list($value)) {
            return err('E_SCHEMA', '--input must decode to a JSON object', ['input' => $raw]);
        }
        $decoded[$index] = $value;
    }

    $projections = [];
    foreach ($params['projection'] ?? valid_projections() as $value) {
        $projection = choose('projection', $value, valid_projections());
        if ($projection instanceof AppError) {
            return $projection;
        }
        $projections[] = $projection;
    }
    $projections = array_values(array_unique($projections));

    $ports = \Billing\root();
    $payments = \Payments\root($ports['events']);
    $results = [];
    // Despacho decide: op sem casamento devolve E_UNMATCHED com opções.
    foreach ($ops as $index => $op) {
        $document = dispatch($ports, $op, $decoded[$index] ?? []);
        if ($document instanceof AppError) {
            return $document;
        }
        $projected = project_many($document, $projections);
        if ($projected instanceof AppError) {
            return $projected;
        }
        $events = $ports['events']->events();
        $last = $events === [] ? null : $events[array_key_last($events)];
        $invoice = $last === null ? null : $ports['invoices']->load($last->invoiceId)?->toArray();
        $results[] = [
            'op' => $op,
            'invoice' => $invoice,
            'event' => $last?->toArray(),
            'projections' => $projected,
        ];
    }

    return [
        'ops' => $results,
        'events' => array_map(static fn (\Billing\Api\DomainEvent $event): array => $event->toArray(), $ports['events']->events()),
        'received' => array_map(static fn (\Payments\Api\Received $item): array => $item->toArray(), $payments->received()),
    ];
}

/** @return list<array{name:string,argv:list<string>,keys:list<string>}> */
function goldenCases(): array
{
    // Um snapshot por módulo/verbo/invariante: caminhos e relógios são estáveis neste exemplo.
    return [
        [
            'name' => 'billing.ctx', 'argv' => ['--json', 'ctx', 'module=billing'],
            'keys' => ['module', 'token', 'contracts', 'events', 'invariants', 'read_first', 'dropped', 'reason', 'verify'],
        ],
        [
            'name' => 'billing.run.issue_invoice', 'argv' => ['--json', 'run', 'op=issue_invoice', '--input', '{"sku":"A","amountMinor":1000}'],
            'keys' => ['success', 'command', 'data', 'warnings'],
        ],
        [
            'name' => 'billing.run.add_discount', 'argv' => [
                '--json', 'run', 'op=issue_invoice', '--input', '{"sku":"A","amountMinor":1000}',
                'op=add_discount', '--input', '{"id":"INV-0001","percent":10}', 'projection=trace',
            ],
            'keys' => ['success', 'command', 'data', 'warnings'],
        ],
        [
            'name' => 'billing.run.unmatched', 'argv' => ['--json', 'run', 'op=nope'],
            'keys' => ['success', 'command', 'error', 'warnings'],
        ],
        [
            'name' => 'billing.verify.missing-module', 'argv' => ['--json', 'verify'],
            'keys' => ['success', 'command', 'error', 'warnings'],
        ],
    ];
}

/**
 * Golden por módulo/verbo/invariante, não um arquivo global de CLI: cada caso guarda só as chaves
 * que decidem o contrato. Saídas grandes são representadas por sha256 + seed mínima; o golden é
 * gerado, versionado e nunca carregado em ctx.
 *
 * @param array<string,mixed>|AppError $result
 * @return array<string,mixed>
 */
function goldenCaseSnapshot(array|AppError $envelope, array $keys): array
{
    if ($envelope instanceof AppError) {
        $envelope = envelopeFor('cli', $envelope);
    }
    $snapshot = [];
    foreach ($keys as $key) {
        if (!array_key_exists($key, $envelope)) {
            continue;
        }
        $value = $envelope[$key];
        if ($key === 'error' && is_array($value)) {
            $value = array_intersect_key($value, array_flip(['code', 'message', 'reproduce', 'hint', 'retryable']));
        }
        $encoded = json_encode($value, JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
        $snapshot[$key] = strlen($encoded) > 512
            ? ['sha256' => hash('sha256', $encoded), 'bytes' => strlen($encoded)]
            : $value;
    }

    return $snapshot;
}

/** @return list<array{path:string,content:string}> */
function goldenFiles(): array
{
    $files = [];
    foreach (goldenCases() as $case) {
        $parsed = parseArgs(array_slice($case['argv'], 1));
        $result = $parsed instanceof AppError
            ? $parsed
            : execute($parsed['verb'], $parsed['params'], $parsed['flags'], $parsed['inputs']);
        $golden = [
            '@generated by repo gen' => true,
            'schema' => 1,
            'command' => implode(' ', $case['argv']),
            'stdout' => goldenCaseSnapshot($result, $case['keys']),
        ];
        [$module, $verb] = explode('.', $case['name'], 2);
        $files[] = [
            'path' => "golden/{$module}/{$verb}.json",
            'content' => json_encode(
                $golden,
                JSON_PRETTY_PRINT | JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
            ) . "\n",
        ];
    }

    return $files;
}




/** @return array<string,mixed>|AppError */
function genCommand(bool $check): array|AppError
{
    $manifests = allManifests(MODULES);
    if ($manifests instanceof AppError) {
        return $manifests;
    }
    $targets = [
        'billing/api/EVENTS.php' => eventsSource(),
        'index.json' => indexBytes($manifests),
    ];
    foreach (goldenFiles() as $file) {
        $targets[$file['path']] = $file['content'];
    }
    foreach ($targets as $relative => $expected) {
        $path = rootDir() . '/' . $relative;
        if ($check && (is_file($path) === false || (string) file_get_contents($path) !== $expected)) {
            return err('E_SCHEMA', "generated artifact is stale: {$relative}", ['path' => $relative],
                'run `php bin/repo --json gen`');
        }
        if (!$check) {
            $directory = dirname($path);
            if (!is_dir($directory) && !mkdir($directory, 0775, true) && !is_dir($directory)) {
                return err('E_IO', "cannot create directory for artifact: {$relative}", ['path' => $directory]);
            }
            if (file_put_contents($path, $expected) === false) {
                return err('E_IO', "cannot write artifact: {$relative}", ['path' => $relative]);
            }
        }
    }

    return $check
        ? ['checked' => array_keys($targets), 'manifestsHash' => manifestsHash($manifests)]
        : ['written' => array_keys($targets), 'manifestsHash' => manifestsHash($manifests)];
}

/** @return array<string,mixed>|AppError */
function execute(string $verb, array $params, array $flags, array $inputs): array|AppError
{
    switch ($verb) {
        case 'index':
            $modules = resolveModules($params, $flags, true);
            if ($modules instanceof AppError) {
                return $modules;
            }
            $manifests = allManifests($modules);
            if ($manifests instanceof AppError) {
                return $manifests;
            }
            $bytes = indexBytes($manifests);
            if (file_put_contents(rootDir() . '/index.json', $bytes) === false) {
                return err('E_IO', 'cannot write index.json', ['path' => 'index.json']);
            }

            return ['path' => 'index.json', 'manifestsHash' => manifestsHash($manifests), 'modules' => $modules];

        case 'ctx':
            $modules = resolveModules($params, $flags, false);
            if ($modules instanceof AppError) {
                return $modules;
            }
            if (count($modules) !== 1) {
                return err('E_INVALID', 'ctx accepts exactly one module', ['modules' => $modules],
                    'ex: ctx module=billing');
            }

            return ctxData($modules[0], isset($flags['full']));

        case 'test':
            $modules = resolveModules($params, $flags, false);
            if ($modules instanceof AppError) {
                return $modules;
            }
            $reports = [];
            foreach ($modules as $module) {
                $file = moduleDir($module) . '/tests/' . ucfirst($module) . 'Test.php';
                if (!is_file($file)) {
                    return err('E_NOT_FOUND', "test file not found: {$module}", ['path' => $file]);
                }
                require_once $file;
                $report = $module === 'billing' ? \Billing\Tests\run() : \Payments\Tests\run();
                if ($report['failed'] > 0) {
                    return err('E_SCHEMA', "{$module} tests failed", ['report' => $report]);
                }
                $reports[$module] = $report;
            }

            return ['modules' => $reports];

        case 'verify':
            $modules = resolveModules($params, $flags, true);
            if ($modules instanceof AppError) {
                return $modules;
            }

            return verifyCommand($modules);

        case 'run':
            return runCommand($params, $inputs);

        case 'gen':
            return genCommand(isset($flags['check']));
    }

    return err('E_INTERNAL', 'unreachable verb', ['verb' => $verb]);
}

/** @param array<string,mixed>|AppError $result */
function envelopeFor(string $command, array|AppError $result): array
{
    if ($result instanceof AppError) {
        return [
            'success' => false,
            'command' => $command,
            'error' => $result->toArray(),
            'warnings' => [],
        ];
    }

    return ['success' => true, 'command' => $command, 'data' => $result, 'warnings' => []];
}

/** stdout is only the envelope; EPIPE is a successful exit. */
function emit(string $command, array $envelope): int
{
    $json = json_encode(
        $envelope,
        JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE,
    );
    set_error_handler(static function (int $errno, string $message): bool {
        return str_contains($message, 'Broken pipe');
    });
    $written = fwrite(STDOUT, $json . "\n");
    restore_error_handler();
    if ($written === false) {
        return 0;
    }

    return $envelope['success'] ? 0 : exitCode((string) $envelope['error']['code']);
}

function main(array $argv): int
{
    $rest = [];
    foreach (array_slice($argv, 1) as $argument) {
        if ($argument !== '--json') {
            $rest[] = $argument;
        }
    }
    $parsed = parseArgs($rest);
    if ($parsed instanceof AppError) {
        return emit('cli', envelopeFor('cli', $parsed));
    }

    return emit($parsed['verb'], envelopeFor(
        $parsed['verb'],
        execute($parsed['verb'], $parsed['params'], $parsed['flags'], $parsed['inputs']),
    ));
}
