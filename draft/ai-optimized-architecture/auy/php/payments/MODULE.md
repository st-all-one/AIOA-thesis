# payments

Donos: `payments/`. Este módulo **apenas escuta** `InvoiceIssued` através de
`Billing\Api\EventBus`: o único import de billing é `Billing\Api\*` (contratos).
Não há `require`, factory ou classe de `Billing\Adapters`, `Billing\UseCases` ou
do root de billing.

`payments/bootstrap.php` assina o evento e delega a
`listeners/on_invoice_issued.php`, que chama `use-cases/record_received.php`
e, por fim, `Payments::record()`.
`Payments::received()` devolve registros `{invoiceId, at}` em ordem de
chegada (`api/Received.php`). `InvoiceReceived` é registro local — payments
não publica no barramento.
