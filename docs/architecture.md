# Arquitectura de `condor-desktop`

Un servicio en Rust, sin ventanas, que se vuelve el DNS del computador: consulta al núcleo compartido de `condor-apps` y bloquea antes de que el navegador cargue nada ([ADR 0001](adr/0001-servicio-con-resolver-dns-local.md)).

## Vista general

```mermaid
flowchart LR
    BROWSER[Navegadores y apps] -->|consulta DNS| RES[condor-resolver<br/>127.0.0.1:53]
    RES --> CORE[Núcleo compartido<br/>condor-engine · condor-domain]
    RES -->|permitido| UP[DNS original]
    RES -->|bloqueado| BP[condor-blockpage<br/>127.0.0.1:80]
    SVC[condor-service] --> RES
    SVC --> PLAT[condor-platform<br/>Windows · macOS · Linux]
    SVC -->|delta firmado / señales| BE[condor-backend]
```

## Crates

| Crate | Responsabilidad |
|---|---|
| `condor-service` | *Composition root*: arranca, arma dependencias, programa sincronización, restaura el DNS si algo falla. |
| `condor-resolver` | Resolver DNS local con caché por TTL. |
| `condor-platform` | Trait `Platform` + un módulo por sistema operativo (DNS del sistema, servicio, cambios de red). |
| `condor-blockpage` | Página de bloqueo local. |
| Núcleo (de `condor-apps`) | Reglas, casos de uso, protocolo DNS y adaptadores ([ADR 0002](adr/0002-nucleo-compartido-con-condor-apps.md)). |

## Reglas de oro

- **Nunca dejar al usuario sin internet.** Si el resolver falla, `condor-service` restaura el DNS original.
- **Nunca interceptar HTTPS** ni instalar certificados raíz ([ADR 0004](adr/0004-sin-certificados-raiz.md)).
- **Privacidad:** igual que en móvil, solo salen señales `{ hash, hour }`.

## Navegadores con DNS propio

Algunos navegadores pueden usar DNS cifrado (DoH) y saltarse el DNS del sistema. Mitigación del primer alcance: responder el dominio canario `use-application-dns.net` (Firefox desactiva su DoH automático) y documentar la configuración de Chrome/Edge. Ver la spec.

Las reglas para escribir código están en [`CLAUDE.md`](../CLAUDE.md).
