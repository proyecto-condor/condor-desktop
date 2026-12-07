# 0002 · Usar el núcleo Rust de `condor-apps`

- **Estado:** Propuesta
- **Fecha:** 2026-12-07

## Decisión

`condor-desktop` consume `condor-domain`, `condor-engine`, `condor-dns` y `condor-adapters` desde `condor-apps` como dependencia git fijada a un tag `core-vX.Y.Z`. Aquí solo vive lo propio del computador. Ver la [ADR 0002 de condor-apps](https://github.com/proyecto-condor/condor-apps/blob/main/docs/adr/0002-nucleo-rust-compartido.md).

## Consecuencias

- Un teléfono y un computador deciden exactamente igual.
- Actualizar el núcleo es subir el tag en `Cargo.toml`, con su PR y CI.
