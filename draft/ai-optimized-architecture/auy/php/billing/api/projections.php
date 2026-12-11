<?php
declare(strict_types=1);

namespace Billing\Api;
// Nó semântico canônico: toda projeção com significado deriva desta forma.
// Campos opcionais ficam ausentes (não null) quando não se aplicam.
final readonly class SemanticNode
{
    /** @param array<string,mixed>|null $alternative */
    public function __construct(
        public string $id,
        public string $name,
        public string $nature,
        public string $value,
        public string $lang,
        public ?string $status = null,
        public ?array $alternative = null,
    ) {
    }

    /** @return array<string,mixed> */
    public function toArray(): array
    {
        $out = [
            'id' => $this->id,
            'name' => $this->name,
            'nature' => $this->nature,
            'value' => $this->value,
            'lang' => $this->lang,
        ];
        if ($this->status !== null) {
            $out['status'] = $this->status;
        }
        if ($this->alternative !== null) {
            $out['alternative'] = $this->alternative;
        }

        return $out;
    }
}

/** @return list<SemanticNode> */
function semantic_nodes(InvoiceDoc $doc): array
{
    $nodes = [];
    $index = 0;
    foreach ($doc->walk() as $node) {
        if ($node['kind'] === 'invoice') {
            $nodes[] = new SemanticNode(
                'invoice:' . $index,
                'Fatura',
                $node['kind'],
                (string) $node['number'],
                'pt-BR',
            );
        } elseif ($node['kind'] === 'line') {
            $nodes[] = new SemanticNode(
                'line:' . $index,
                'Item',
                $node['kind'],
                (string) $node['sku'],
                'pt-BR',
            );
        }
        $index++;
    }

    return $nodes;
}



// Tabela fechada: id desconhecido é E_UNMATCHED com as opções válidas, nunca
// um `if` que esconde o caso novo.
/** @return array<string,callable(InvoiceDoc):mixed> */
function projection_table(): array
{
    return [
        'json' => static function (InvoiceDoc $doc): array {
            return [
                'invoice' => $doc->node(),
                'seal' => $doc->seal(),
            ];
        },
        'summary' => static function (InvoiceDoc $doc): array {
            $total = 0;
            $skus = [];
            foreach ($doc->walk() as $node) {
                if ($node['kind'] === 'line') {
                    $total += $node['amountMinor'];
                    $skus[] = $node['sku'];
                }
            }

            return [
                'number' => $doc->node()['number'],
                'lines' => count($skus),
                'skus' => $skus,
                'totalMinor' => $total,
            ];
        },
        'trace' => static function (InvoiceDoc $doc): array {
            return [
                'event' => $doc->trace()['event'],
                'at' => $doc->trace()['at'],
                'actorHash' => $doc->trace()['actorHash'],
                'policy' => $doc->trace()['policy'],
            ];
        },
        'semantic' => static function (InvoiceDoc $doc): array {
            return [
                'projection' => 'semantic',
                'nodes' => array_map(
                    static fn (SemanticNode $node): array => $node->toArray(),
                    semantic_nodes($doc),
                ),
            ];
        },
    ];
}

/** @return list<string> */
function valid_projections(): array
{
    return array_keys(projection_table());
}

function project(string $id, InvoiceDoc $doc): mixed
{
    $table = projection_table();
    if (!isset($table[$id])) {
        return error(
            'E_UNMATCHED',
            "unknown projection '{$id}'",
            ['projection' => $id],
            'valid: ' . implode(',', valid_projections()),
        );
    }

    return $table[$id]($doc);
}

/** @return array<string,mixed>|AppError */
function project_many(InvoiceDoc $doc, array $ids): array|AppError
{
    $out = [];
    foreach ($ids as $id) {
        $result = project($id, $doc);
        if ($result instanceof AppError) {
            return $result;
        }
        $out[$id] = $result;
    }

    return $out;
}

/** Replay usa a política selada na trilha — nunca a política "atual". */
/** @return array<string,mixed>|AppError */
function replay(InvoiceDoc $doc, string $policyNow): array|AppError
{
    $sealed = $doc->trace()['policy'];
    $projection = $sealed === 'full:v1' ? 'json' : 'summary';
    $result = project($projection, $doc);
    if ($result instanceof AppError) {
        return $result;
    }

    return [
        'usedPolicy' => $sealed,
        'currentPolicy' => $policyNow,
        'result' => $result,
    ];
}
