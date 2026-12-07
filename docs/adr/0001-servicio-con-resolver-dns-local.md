# 0001 · Servicio en Rust con resolver DNS local

- **Estado:** Propuesta
- **Fecha:** 2026-12-07

## Contexto

Hay que bloquear en todos los navegadores y apps del computador, sin ventanas y sin ver el contenido de lo que el usuario navega.

## Decisión

Un servicio Rust que se configura como DNS del sistema (`127.0.0.1`), consulta el núcleo compartido y reenvía lo permitido al DNS original.

## Alternativas descartadas

- **Extensión de navegador**: hay que instalarla en cada navegador y el usuario puede quitarla sin darse cuenta.
- **Archivo `hosts`**: no escala, no se actualiza bien y lo tocan otros programas.
- **Filtro de red del sistema (WFP en Windows)**: más poderoso, más complejo; se puede evaluar después.

## Consecuencias

- Mismo modelo que el móvil: solo dominios, no rutas.
- Hay que manejar con cuidado los cambios de red y la restauración del DNS.
