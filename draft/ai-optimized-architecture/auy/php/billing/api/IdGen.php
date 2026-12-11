<?php
declare(strict_types=1);

namespace Billing\Api;

interface IdGen
{
    public function next(): string;
}
