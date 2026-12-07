# Spec 0001 · `condor-desktop` · Primer alcance

> **Estado:** borrador · **Arquitectura:** [architecture.md](../architecture.md) · **Núcleo:** [condor-apps](https://github.com/proyecto-condor/condor-apps/blob/main/docs/architecture.md)

## 1. Objetivo

Que un computador con Cóndor instalado no pueda abrir sitios de phishing ni descargar desde URLs maliciosas listadas, sin que el usuario haga nada después de instalar.

## 2. Fuera de alcance

Antivirus de archivos, inspección de HTTPS, extensiones de navegador, ventanas de configuración.

## 3. Requisitos

| ID | Requisito |
|---|---|
| DE-1 | Servicio que arranca con el sistema (Windows Service en el primer alcance). |
| DE-2 | Resolver local en `127.0.0.1:53` y `::1`; bloquea con el núcleo y reenvía lo permitido al DNS original con caché por TTL. |
| DE-3 | Configura el DNS de todos los adaptadores de red y lo vuelve a aplicar si la red cambia (Wi-Fi nuevo, VPN corporativa). |
| DE-4 | Guarda el DNS original y lo restaura al detenerse, al fallar o al desinstalar. |
| DE-5 | Página de bloqueo local en HTTP; en HTTPS se acepta el error del navegador (sin certificados raíz). |
| DE-6 | Responde `use-application-dns.net` con `NXDOMAIN` para que Firefox no use su DoH automático. |
| DE-7 | Sincroniza la lista firmada al arrancar y cada 6 h; envía señales en lote. |
| DE-8 | Instalador MSI firmado. Sin ventanas después de instalar. |
| DE-9 | Consumo: < 20 MB de RAM, < 1 % de CPU en reposo, < 1 ms de latencia agregada por consulta. |

## 4. Criterios de aceptación

1. Tras instalar, un dominio de prueba listado no abre en Edge, Chrome y Firefox.
2. Desinstalar deja el DNS exactamente como estaba.
3. Matar el proceso no deja al equipo sin internet (el servicio se recupera o el DNS se restaura).
4. Cambiar de red Wi-Fi mantiene la protección.

## 5. Hitos

| Hito | Entregable |
|---|---|
| M1 · Resolver | `condor-resolver` + e2e con lista de prueba, usando el núcleo de `condor-apps`. |
| M2 · Windows | `condor-platform::windows` + servicio + página de bloqueo. |
| M3 · Instalador | MSI firmado + prueba de instalar/desinstalar. |
| M4 · macOS y Linux | Después del primer alcance. |

## 6. Riesgos y preguntas abiertas

1. Navegadores con DoH configurado manualmente se saltan el filtro.
2. Antivirus que marquen el cambio de DNS como sospechoso: firmar el binario y documentar.
3. Costo del certificado de firma de código para Windows.
4. VPN corporativas que fuerzan su propio DNS.
