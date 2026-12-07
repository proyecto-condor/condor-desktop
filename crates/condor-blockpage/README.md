# `condor-blockpage`

Servidor HTTP local, solo en `127.0.0.1`, que muestra: "Cóndor bloqueó este sitio porque suplanta a {marca}". Sin JavaScript de terceros ni recursos externos.

En HTTPS el navegador mostrará un error de certificado antes que la página: es esperado y no se intenta saltar (no instalamos certificados raíz).
