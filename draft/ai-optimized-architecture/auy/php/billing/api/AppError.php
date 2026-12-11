<?php
declare(strict_types=1);

namespace Billing\Api;

/** Erro estruturado: valor, nunca prosa solta e nunca exceção. */
final readonly class AppError
{
    /** @param array<string,mixed> $reproduce */
    public function __construct(
        public string $code,
        public string $message,
        public array $reproduce,
        public ?string $hint = null,
        public bool $retryable = false,
    ) {
    }

    /** @return array<string,mixed> */
    public function toArray(): array
    {
        $out = [
            'code' => $this->code,
            'message' => $this->message,
            'reproduce' => $this->reproduce,
        ];
        if ($this->hint !== null) {
            $out['hint'] = $this->hint;
        }
        $out['retryable'] = $this->retryable;

        return $out;
    }
}
