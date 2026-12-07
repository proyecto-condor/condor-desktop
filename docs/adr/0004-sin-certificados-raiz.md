# 0004 · No interceptar HTTPS ni instalar certificados raíz

- **Estado:** Aceptada
- **Fecha:** 2026-12-07

## Contexto

Mostrar una página de bloqueo bonita en sitios HTTPS exigiría instalar un certificado raíz propio e interceptar el tráfico cifrado.

## Decisión

No lo hacemos. En HTTPS el usuario verá un error del navegador en vez de la página de Cóndor.

## Alternativas descartadas

- **Certificado raíz propio**: si la llave se filtra, cualquiera podría espiar a todos los usuarios de Cóndor. Inaceptable.

## Consecuencias

- La página de bloqueo solo se ve en HTTP. El bloqueo funciona igual en ambos casos.
