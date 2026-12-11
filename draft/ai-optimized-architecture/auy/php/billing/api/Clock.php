<?php
declare(strict_types=1);

namespace Billing\Api;

// Relógio injetado: o mesmo comando produz o mesmo `at`.
interface Clock
{
    public function now(): string;
}
