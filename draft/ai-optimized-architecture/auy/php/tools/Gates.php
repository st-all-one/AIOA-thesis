<?php
declare(strict_types=1);

namespace Repo\Api;

use Billing\Api\AppError;

/** @return array{ok:bool,file:string,line:int,hint:string} */
function gateOk(string $file, string $hint): array
{
    return ['ok' => true, 'file' => $file, 'line' => 1, 'hint' => $hint];
}

/** @return array{ok:bool,file:string,line:int,hint:string} */
function gateFail(string $file, int $line, string $hint): array
{
    return ['ok' => false, 'file' => $file, 'line' => $line, 'hint' => $hint];
}

/** @return list<string> */
function phpFiles(string $directory): array
{
    if (!is_dir($directory)) {
        return [];
    }
    $files = [];
    $iterator = new \RecursiveIteratorIterator(
        new \RecursiveDirectoryIterator($directory, \FilesystemIterator::SKIP_DOTS),
    );
    foreach ($iterator as $entry) {
        if ($entry->isFile() && str_ends_with($entry->getFilename(), '.php')) {
            $files[] = $entry->getPathname();
        }
    }
    sort($files);

    return $files;
}

function relative(string $path): string
{
    $prefix = rootDir() . '/';

    return str_starts_with($path, $prefix) ? substr($path, strlen($prefix)) : $path;
}

function lineOf(string $source, string $needle): int
{
    $position = strpos($source, $needle);

    return $position === false ? 1 : substr_count($source, "\n", 0, $position) + 1;
}

function gateManifestValid(): array
{
    foreach (MODULES as $module) {
        $manifest = parseManifest($module);
        if ($manifest instanceof AppError) {
            return gateFail(relative(manifestPath($module)), 1, $manifest->message);
        }
        $file = relative((string) $manifest['_path']);
        foreach (requiredKeys($module) as $key) {
            if (!array_key_exists($key, $manifest) || (is_string($manifest[$key]) && trim($manifest[$key]) === '')) {
                return gateFail($file, manifestLine($module, $key), "missing or empty key '{$key}'");
            }
        }
        foreach (LIST_KEYS as $key) {
            if (!is_array($manifest[$key]) || $manifest[$key] === []) {
                return gateFail($file, manifestLine($module, $key), "key '{$key}' must be a comma-separated list");
            }
        }
        if ($manifest['id'] !== $module || $manifest['token'] !== $module) {
            return gateFail($file, manifestLine($module, 'id'), 'id/token must equal the module directory');
        }
    }

    return gateOk('billing/MANIFEST.md', 'front matter chato, chaves obrigatórias e listas por vírgula');
}

function gateTokenUnique(): array
{
    $tokens = [];
    foreach (MODULES as $module) {
        $manifest = parseManifest($module);
        if ($manifest instanceof AppError) {
            return gateFail(relative(manifestPath($module)), 1, $manifest->message);
        }
        $token = (string) $manifest['token'];
        if (isset($tokens[$token])) {
            return gateFail(relative(manifestPath($module)), manifestLine($module, 'token'), "duplicate token '{$token}'");
        }
        $tokens[$token] = $module;
    }

    return gateOk('payments/MANIFEST.md', 'tokens únicos: billing, payments');
}

function gateSurfaceExports(): array
{
    $files = array_merge(
        phpFiles(rootDir() . '/billing'),
        phpFiles(rootDir() . '/payments'),
        phpFiles(rootDir() . '/tools'),
        [rootDir() . '/bin/repo'],
    );
    foreach ($files as $file) {
        $source = (string) file_get_contents($file);
        preg_match('/^namespace\s+([A-Za-z0-9_\\\\]+)\s*;/m', $source, $namespace);
        preg_match_all(
            '/^\s*(?:(?:final|abstract|readonly)\s+)*(class|interface|enum)\s+([A-Za-z_]\w*)/m',
            $source,
            $matches,
            PREG_OFFSET_CAPTURE,
        );
        foreach ($matches[0] as $index => $match) {
            $isApi = isset($namespace[1]) && str_ends_with($namespace[1], 'Api');
            if (!$isApi) {
                return gateFail(
                    relative($file),
                    lineOf($source, $match[0][0]),
                    "public type '{$matches[2][$index][0]}' must live in a namespace ending with Api",
                );
            }
        }
    }

    return gateOk('billing/api/Invoicing.php', 'nenhum tipo público fora do namespace Api');
}

function gateBoundaryImports(): array
{
    foreach (MODULES as $module) {
        foreach (phpFiles(moduleDir($module)) as $file) {
            $source = (string) file_get_contents($file);
            preg_match_all('/^use\s+(?:function\s+)?([A-Za-z0-9_\\\\]+)\s*;/m', $source, $matches);
            foreach ($matches[1] as $import) {
                if ($module === 'billing' && str_starts_with($import, 'Payments\\')) {
                    return gateFail(relative($file), lineOf($source, $import), 'billing cannot import payments');
                }
                if ($module === 'payments'
                    && str_starts_with($import, 'Billing\\')
                    && !str_starts_with($import, 'Billing\\Api\\')) {
                    return gateFail(relative($file), lineOf($source, $import), 'payments may import only Billing\\Api');
                }
            }
            if ($module === 'payments' && preg_match('/\\\\Billing\\\\(?!Api\\\\)/', $source) === 1) {
                return gateFail(relative($file), 1, 'payments references a billing implementation, not just its API');
            }
        }
    }

    return gateOk('payments/listeners/on_invoice_issued.php', 'fronteira: payments conhece só Billing\\Api');
}

function gateBoundaryData(): array
{
    $forbidden = ['PDO', 'mysqli_', 'file_get_contents', 'file_put_contents', 'fopen(', 'curl_', 'shell_exec', 'exec(', "__DIR__ . '/../"];
    foreach (MODULES as $module) {
        foreach (phpFiles(moduleDir($module)) as $file) {
            $source = (string) file_get_contents($file);
            foreach ($forbidden as $needle) {
                if (str_contains($source, $needle)) {
                    return gateFail(relative($file), lineOf($source, $needle), "module code cannot use '{$needle}'");
                }
            }
        }
    }
    $adapter = rootDir() . '/billing/adapters/InMemoryInvoices.php';
    if (!str_contains((string) file_get_contents($adapter), "'billing.invoices'")) {
        return gateFail('billing/adapters/InMemoryInvoices.php', 1, "adapter must declare table 'billing.invoices'");
    }

    return gateOk('billing/adapters/InMemoryInvoices.php', 'dados em memória, tabela lógica billing.invoices');
}

function gateTestLocated(): array
{
    foreach (MODULES as $module) {
        $tests = glob(moduleDir($module) . '/tests/*Test.php');
        if ($tests === false || $tests === []) {
            return gateFail($module . '/tests', 1, 'no *Test.php in module tests/');
        }
        foreach (phpFiles(moduleDir($module)) as $file) {
            if (str_ends_with($file, 'Test.php') && !str_starts_with($file, moduleDir($module) . '/tests/')) {
                return gateFail(relative($file), 1, 'test file outside module tests/');
            }
        }
    }

    return gateOk('billing/tests/BillingTest.php', 'testes colocalizados por módulo');
}

function gateCommandsLive(): array
{
    foreach (MODULES as $module) {
        $manifest = parseManifest($module);
        if ($manifest instanceof AppError) {
            return gateFail(relative(manifestPath($module)), 1, $manifest->message);
        }
        foreach (['test', 'verify', 'context'] as $verb) {
            $key = 'commands.' . $verb;
            $command = (string) $manifest[$key];
            if (!preg_match('/^php\s+(\S+)/', $command, $match)) {
                return gateFail(relative(manifestPath($module)), manifestLine($module, $key), "{$key} must start with 'php <path>'");
            }
            $path = $match[1];
            if (!is_file(moduleDir($module) . '/' . $path) && !is_file(rootDir() . '/' . $path)) {
                return gateFail(relative(manifestPath($module)), manifestLine($module, $key), "path '{$path}' does not exist");
            }
            $cliVerb = $verb === 'context' ? 'ctx' : $verb;
            if (!str_contains($command, ' ' . $cliVerb . ' ') || !str_contains($command, 'module=' . $module)) {
                return gateFail(relative(manifestPath($module)), manifestLine($module, $key), "command must exercise '{$cliVerb} module={$module}'");
            }
        }
    }

    return gateOk('billing/MANIFEST.md', 'comandos do manifesto apontam para arquivos e verbos reais');
}

function gateVerifyOnlyGate(): array
{
    $cliFile = rootDir() . '/tools/Cli.php';
    $gatesFile = rootDir() . '/tools/Gates.php';
    $cli = (string) file_get_contents($cliFile);
    $gates = (string) file_get_contents($gatesFile);
    if (substr_count($cli, 'runGates(') !== 1) {
        return gateFail('tools/Cli.php', lineOf($cli, 'runGates('), 'runGates() must be called once, only from verify');
    }
    if (preg_match('/function\s+verifyCommand\b[\s\S]*?runGates\(/', $cli) !== 1) {
        return gateFail('tools/Cli.php', 1, 'the only runGates() call must be inside verifyCommand()');
    }
    if (preg_match('/^function\s+runGates\s*\(/m', $gates) !== 1
        || preg_match('/^function\s+gateDefinitions\s*\(/m', $gates) !== 1) {
        return gateFail('tools/Gates.php', 1, 'gate table and runner must be declared exactly once');
    }
    return gateOk('tools/Cli.php', 'gates só rodam em verify');
}

function gateCtxAlwaysVerifies(): array
{
    foreach (MODULES as $module) {
        $context = ctxData($module, false);
        if ($context instanceof AppError) {
            return gateFail('tools/Cli.php', 1, $context->message);
        }
        $keys = array_keys($context);
        if (end($keys) !== 'verify' || $context['verify'] !== 'repo verify module=' . $module) {
            return gateFail('tools/Cli.php', 1, "ctx {$module} must end with the verify handoff");
        }
        $full = ctxData($module, true);
        if ($full instanceof AppError || !array_key_exists('dropped', $full) || !array_key_exists('reason', $full)) {
            return gateFail('tools/Cli.php', 1, "ctx {$module} --full must report dropped and reason");
        }
    }

    return gateOk('tools/Cli.php', 'ctx termina com verify; --full explica o que foi dropado');
}

function gateIndexFresh(): array
{
    $path = rootDir() . '/index.json';
    if (!is_file($path)) {
        return gateFail('index.json', 1, 'index.json is missing; run `php bin/repo --json index --all`');
    }
    $decoded = json_decode((string) file_get_contents($path), true);
    if (!is_array($decoded) || !isset($decoded['manifestsHash'])) {
        return gateFail('index.json', 1, 'index.json has no manifestsHash');
    }
    $manifests = allManifests(MODULES);
    if ($manifests instanceof AppError) {
        return gateFail('index.json', 1, $manifests->message);
    }
    if (preg_match('/^[0-9a-f]{8}$/', (string) $decoded['manifestsHash']) !== 1) {
        return gateFail('index.json', 1, 'manifestsHash must be 8 lowercase hex digits (FNV-1a 32)');
    }
    if ($decoded['manifestsHash'] !== manifestsHash($manifests)) {
        return gateFail('index.json', 1, 'manifestsHash is stale; run `php bin/repo --json index --all`');
    }

    return gateOk('index.json', 'FNV-1a 32 sobre manifestos ordenados por token');
}

function gateGenOnlyPath(): array
{
    $marker = '@generated by ' . 'repo gen';
    $allowed = [realpath(rootDir() . '/billing/api/EVENTS.php')];
    foreach (goldenCases() as $case) {
        [$module, $verb] = explode('.', $case['name'], 2);
        $allowed[] = realpath(rootDir() . '/golden/' . $module . '/' . $verb . '.json');
    }
    $iterator = new \RecursiveIteratorIterator(
        new \RecursiveDirectoryIterator(rootDir(), \FilesystemIterator::SKIP_DOTS),
    );
    foreach ($iterator as $entry) {
        if (!$entry->isFile()) {
            continue;
        }
        $path = $entry->getPathname();
        if (str_contains($path, '/.git/') || str_contains($path, '/tools/')) {
            continue;
        }
        $source = (string) file_get_contents($path);
        if (str_contains($source, $marker) && !in_array(realpath($path), $allowed, true)) {
            return gateFail(relative($path), 1, 'generated marker outside a declared generated path');
        }
    }
    $events = rootDir() . '/billing/api/EVENTS.php';
    if ((string) file_get_contents($events) !== eventsSource()) {
        return gateFail('billing/api/EVENTS.php', 1, 'generated file diverged; run `php bin/repo --json gen`');
    }
    foreach (array_slice($allowed, 1) as $goldenPath) {
        if (!is_file((string) $goldenPath)
            || !str_contains((string) file_get_contents((string) $goldenPath), $marker)) {
            return gateFail(relative((string) $goldenPath), 1, 'golden artifact is missing; run `php bin/repo --json gen`');
        }
    }

    return gateOk('billing/api/EVENTS.php', 'marcador gerado apenas em caminhos declarados');
}

function gateDeterminismInjected(): array
{
    $patterns = [
        '/\bdate\s*\(/' => 'wall-clock date()',
        '/\brandom_int\b/' => 'random_int()',
        '/\brandom_bytes\b/' => 'random_bytes()',
        '/\bmicrotime\s*\(/' => 'microtime()',
        '/\buniqid\s*\(/' => 'uniqid()',
        '/\bnew\s+/' => 'constructor call',
        '/\bresolve\s*\(/' => 'service location',
        '/\bcontainer\b/' => 'container access',
    ];
    $directory = rootDir() . '/billing/use-cases';
    foreach (phpFiles($directory) as $file) {
        $source = (string) file_get_contents($file);
        foreach ($patterns as $pattern => $label) {
            if (preg_match($pattern, $source) === 1) {
                return gateFail(relative($file), lineOf($source, $label), "use cases cannot use {$label}");
            }
        }
        if (preg_match('/^function\s+(issue_invoice|cancel_invoice|add_discount)\s*\(/m', $source) !== 1) {
            return gateFail(relative($file), 1, 'use case must expose one named function receiving injected ports');
        }
        if (str_contains($source, 'Billing\\Adapters')) {
            return gateFail(relative($file), 1, 'use case cannot know an adapter');
        }
    }
    $root = (string) file_get_contents(rootDir() . '/billing/bootstrap.php');
    if (!str_contains($root, 'inMemoryInvoices()') || !str_contains($root, 'fixedClock()')) {
        return gateFail('billing/bootstrap.php', 1, 'composition root must own adapter construction');
    }

    return gateOk('billing/use-cases/issue_invoice.php', 'relógio/id injetados; nenhum new ou resolve nos casos de uso');
}

function gateErrorsStructured(): array
{
    $source = (string) file_get_contents(rootDir() . '/billing/api/AppError.php');
    foreach (['public string $code', 'public string $message', 'public array $reproduce', 'public ?string $hint', 'public bool $retryable', 'function toArray'] as $needle) {
        if (!str_contains($source, $needle)) {
            return gateFail('billing/api/AppError.php', lineOf($source, $needle), "AppError must expose '{$needle}'");
        }
    }
    $closed = ['E_UNMATCHED', 'E_INVALID', 'E_NOT_FOUND', 'E_CONFLICT', 'E_SCHEMA', 'E_INTERNAL'];
    foreach (MODULES as $module) {
        foreach (phpFiles(moduleDir($module)) as $file) {
            $code = (string) file_get_contents($file);
            if (preg_match('/\bthrow\s+new\b|\bdie\s*\(|\bexit\s*\(/', $code) === 1) {
                return gateFail(relative($file), 1, 'module errors must be structured values, not prose/exceptions');
            }
            preg_match_all("/'E_[A-Z_]+'/", $code, $matches);
            foreach ($matches[0] as $found) {
                if (!in_array(trim($found, "'"), $closed, true)) {
                    return gateFail(relative($file), 1, "unknown error code {$found}");
                }
            }
        }
    }

    return gateOk('billing/api/AppError.php', 'code/message/reproduce/hint?/retryable em todo erro');
}

function gateDispatchFailLoud(): array
{
    $ops = operations();
    if (array_keys($ops) !== ['issue_invoice', 'cancel_invoice', 'add_discount']) {
        return gateFail('tools/Dispatch.php', 1, 'operations table must contain exactly the three terminal ops');
    }
    foreach ($ops as $op => $entry) {
        if ($entry['terminal'] !== true || !($entry['error'] instanceof AppError) || !is_callable($entry['run'])) {
            return gateFail('tools/Dispatch.php', 1, "operation '{$op}' needs terminal, error and run");
        }
    }
    $unknown = dispatch([], '__unknown__', []);
    if (!($unknown instanceof AppError) || $unknown->code !== 'E_UNMATCHED'
        || !str_contains((string) $unknown->hint, 'issue_invoice')) {
        return gateFail('tools/Dispatch.php', 1, 'unknown op must fail loud with the valid options');
    }

    return gateOk('tools/Dispatch.php', 'despacho por dado; op desconhecido devolve E_UNMATCHED + opções');
}

const SECRETS_HINT = 'remova ator/token do golden/ctx; saídas grandes viram sha256 + seed/fixture';

/**
 * Superfície financeira: só o golden normalizado e o ctx renderizado. `ctx` é montado
 * pelo mesmo ctxData() do gate baseline; não há segredo na implementação destes módulos.
 *
 * @return iterable<array{file:string,value:string|array<string,mixed>}>
 */
function secretSurfaces(): iterable
{
    $iterator = new \RecursiveIteratorIterator(
        new \RecursiveDirectoryIterator(rootDir() . '/golden', \FilesystemIterator::SKIP_DOTS),
    );
    $files = [];
    foreach ($iterator as $entry) {
        if ($entry->isFile() && str_ends_with($entry->getFilename(), '.json')) {
            $files[] = $entry->getPathname();
        }
    }
    sort($files);
    foreach ($files as $path) {
        $source = (string) file_get_contents($path);
        $decoded = json_decode($source, true);
        yield [
            'file' => relative($path),
            'value' => is_array($decoded) ? goldenCaseSnapshot($decoded, array_keys($decoded)) : $source,
        ];
    }
    foreach (MODULES as $module) {
        foreach ([false, true] as $full) {
            $context = ctxData($module, $full);
            if ($context instanceof AppError) {
                yield ['file' => 'tools/Cli.php', 'value' => $context->message];
                continue;
            }
            yield ['file' => 'tools/Cli.php', 'value' => $context];
        }
    }
}

/** @param mixed $value @param list<string> $path @return list<string> */
function secretMatches(mixed $value, array $path = []): array
{
    if (is_string($value)) {
        $patterns = [
            'email' => '/[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}/',
            'private-key' => '/-----BEGIN [A-Z ]*PRIVATE KEY-----/',
            'bearer' => '/\bBearer\s+[A-Za-z0-9._~\+\/=-]{8,}/i',
            'api-token' => '/\b(?:sk-[A-Za-z0-9]{16,}|gh[pousr]_[A-Za-z0-9]{16,}|AKIA[A-Z0-9]{16})\b/',
            'assignment' => '/\b(?:password|passwd|secret|api[_-]?key|access[_-]?token|auth[_-]?token)\s*[:=]\s*(?!\[REDACTED\]|redacted\b)["\']?[^\s"\',}]{4,}/i',
            'absolute-path' => '~(?:^|[\s"=:(])/(?:home|root|usr|var|tmp|etc|app)/[A-Za-z0-9._/\-]+~',
            'uuid' => '/\b[0-9a-f]{8}-[0-9a-f]{4}-[1-5][0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}\b/i',
            'timestamp' => '/\b20\d{2}-\d{2}-\d{2}[T ]\d{2}:\d{2}:\d{2}(?:\.\d+)?(?:Z|[+-]\d{2}:\d{2})?\b/',
        ];
        $found = [];
        foreach ($patterns as $kind => $pattern) {
            if (preg_match($pattern, $value) === 1) {
                $found[] = implode('.', $path) . ':' . $kind;
            }
        }

        return $found;
    }
    if (is_array($value)) {
        $found = [];
        foreach ($value as $key => $item) {
            $found = array_merge($found, secretMatches($item, [...$path, (string) $key]));
        }

        return $found;
    }

    return [];
}

function gateSecretsAbsent(): array
{
    foreach (secretSurfaces() as $surface) {
        if (secretMatches($surface['value']) !== []) {
            return gateFail($surface['file'], 1, SECRETS_HINT);
        }
    }

    return gateOk('golden/billing/ctx.json', 'golden e ctx sem ator, token, caminho absoluto ou timestamp');
}

/**
 * Escreve um golden de sonda isolado para o teste do gate condicional; devolve
 * uma função de limpeza para remover o arquivo mesmo se uma checagem falhar.
 *
 * @return array{file:string,cleanup:callable():void}
 */
function goldenProbe(array $stdout): array
{
    $file = 'golden/billing/secrets.probe.json';
    $path = rootDir() . '/' . $file;
    file_put_contents($path, json_encode(
        ['schema' => 1, 'command' => '--json probe', 'stdout' => $stdout],
        JSON_THROW_ON_ERROR | JSON_UNESCAPED_SLASHES,
    ) . "\n");

    return ['file' => $file, 'cleanup' => static function () use ($path): void {
        if (is_file($path)) {
            unlink($path);
        }
    }];
}

/** @return list<array{id:string,check:callable,conditional?:bool}> */
function gateDefinitions(): array
{
    return [
        ['id' => 'manifest.valid', 'check' => static fn (): array => gateManifestValid()],
        ['id' => 'token.unique', 'check' => static fn (): array => gateTokenUnique()],
        ['id' => 'surface.exports', 'check' => static fn (): array => gateSurfaceExports()],
        ['id' => 'boundary.imports', 'check' => static fn (): array => gateBoundaryImports()],
        ['id' => 'boundary.data', 'check' => static fn (): array => gateBoundaryData()],
        ['id' => 'test.located', 'check' => static fn (): array => gateTestLocated()],
        ['id' => 'commands.live', 'check' => static fn (): array => gateCommandsLive()],
        ['id' => 'verify.only_gate', 'check' => static fn (): array => gateVerifyOnlyGate()],
        ['id' => 'ctx.always_verifies', 'check' => static fn (): array => gateCtxAlwaysVerifies()],
        ['id' => 'index.fresh', 'check' => static fn (): array => gateIndexFresh()],
        ['id' => 'gen.only_path', 'check' => static fn (): array => gateGenOnlyPath()],
        ['id' => 'determinism.injected', 'check' => static fn (): array => gateDeterminismInjected()],
        ['id' => 'errors.structured', 'check' => static fn (): array => gateErrorsStructured()],
        ['id' => 'dispatch.fail_loud', 'check' => static fn (): array => gateDispatchFailLoud()],
        ['id' => 'secrets.absent', 'check' => static fn (): array => gateSecretsAbsent(), 'conditional' => true],
    ];
}

/** @return array{gates:list<array<string,mixed>>,failed:int,passed:int,ms:float} */
function runGates(): array
{
    $started = microtime(true);
    $reports = [];
    $failed = 0;
    foreach (gateDefinitions() as $definition) {
        $gateStarted = microtime(true);
        $result = ($definition['check'])();
        $reports[] = [
            'id' => $definition['id'],
            'status' => $result['ok'] ? 'pass' : 'fail',
            'file' => $result['file'],
            'line' => $result['line'],
            'hint' => $result['hint'],
            'ms' => round((microtime(true) - $gateStarted) * 1000, 3),
        ];
        if (!$result['ok']) {
            $failed++;
        }
    }

    return [
        'gates' => $reports,
        'failed' => $failed,
        'passed' => count($reports) - $failed,
        'ms' => round((microtime(true) - $started) * 1000, 3),
    ];
}
