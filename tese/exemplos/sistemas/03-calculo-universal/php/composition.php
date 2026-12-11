<?php
declare(strict_types=1);

function use_ports(): Port {
    return new InjectedPorts();
}
