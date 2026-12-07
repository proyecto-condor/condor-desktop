# `condor-resolver`

Escucha en `127.0.0.1:53` (y `::1`), consulta `check_domain` del núcleo y:

- si está bloqueado: responde con la IP de la página de bloqueo local;
- si no: reenvía al DNS que el sistema tenía antes y cachea según el TTL.

Meta: latencia agregada < 1 ms por consulta.
