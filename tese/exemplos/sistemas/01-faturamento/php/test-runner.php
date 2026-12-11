<?php

declare(strict_types=1);
require_once __DIR__ . "/bootstrap.php";
require_once __DIR__ . "/test-harness.php";
foreach (['issue_invoice', 'add_discount', 'cancel_invoice'] as $caseFile) {
    require_once __DIR__ . '/' . $caseFile . '.test.php';
}

$cases = ['issue_invoice', 'add_discount', 'cancel_invoice'];
$failed = 0;
foreach ($cases as $name) {
    try {
        call_user_func('test_' . $name);
        echo "ok $name\n";
    } catch (Throwable $e) {
        $failed++;
        echo "not ok $name: " . $e->getMessage() . "\n";
    }
}
echo 'test result: ' . (count($cases) - $failed) . ' passed; ' . $failed . " failed\n";
if ($failed > 0) exit(1);
