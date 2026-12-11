<?php

declare(strict_types=1);

final class Adapter {
    public string $clock = FIXED_CLOCK;
    private array $events = [];

    public function newId(): string { return FIXED_ID; }

    public function publish(Event $event): void { $this->events[] = $event; }

    public function recorded(): array { return $this->events; }
}
