<?php
declare(strict_types=1);

final class InjectedPorts implements Port {
    public function now(): string { return 'fixed'; }
    public function newId(): string { return 'fixed'; }
    public function emit(string $event): void {}
}
