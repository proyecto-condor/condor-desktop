<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/banner-dark.png">
    <img src=".github/assets/banner.png" width="830" alt="Proyecto Cóndor · condor-desktop: El escudo en tu computador">
  </picture>
</p>

<p align="center">
  <b>Un mundo sin fraude.</b><br>
  Protección invisible y gratuita contra el phishing y el malware,<br>
  para quienes nadie más protege.
</p>

<p align="center">
  <img alt="Licencia MIT" src="https://img.shields.io/badge/licencia-MIT-E4484A?style=flat-square">
  <img alt="Estado: en diseño" src="https://img.shields.io/badge/estado-en%20dise%C3%B1o-2B2B2E?style=flat-square">
  <img alt="Colombia y Ecuador" src="https://img.shields.io/badge/inicio-Colombia%20%C2%B7%20Ecuador-F59792?style=flat-square">
  <img alt="Hecho en Rust" src="https://img.shields.io/badge/hecho%20en-Rust-18181A?style=flat-square&logo=rust">
  <img alt="PRs bienvenidos" src="https://img.shields.io/badge/PRs-bienvenidos-2EA043?style=flat-square">
</p>

<p align="center">
  <a href="#por-que">Por qué</a> ·
  <a href="#como-funciona">Cómo funciona</a> ·
  <a href="#ecosistema">Ecosistema</a> ·
  <a href="#hoja-de-ruta">Hoja de ruta</a> ·
  <a href="#sumate">Súmate</a>
</p>

---

> [!NOTE]
> **Estamos en la etapa de diseño.** Todavía no hay código: estamos escribiendo la especificación y organizando el trabajo. Es el mejor momento para llegar.

## 💻 Este repositorio: `condor-desktop`

La app de Cóndor para **computadores**: Windows, macOS y Linux.

| | |
|---|---|
| **Qué hace** | Corre como servicio en segundo plano y bloquea sitios de phishing y descargas de virus, troyanos e instaladores falsos en cualquier navegador. |
| **Cómo** | Escrita en **Rust**, con un filtro DNS local y verificación de URLs de descarga. El detalle por sistema operativo se define en la especificación. |
| **Privacidad** | La lista de amenazas vive en el equipo y la verificación es local. El historial nunca sale del computador. |
| **Experiencia** | Se instala una vez y arranca con el sistema. Sin ventanas, sin cuentas, sin avisos innecesarios. |
| **Meta** | Consumo mínimo de memoria y CPU, también en equipos viejos. |

📚 **Documentación:** [arquitectura](docs/architecture.md) · [spec del primer alcance](docs/specs/) · [decisiones (ADR)](docs/adr/) · [reglas de código](CLAUDE.md)

<a id="por-que"></a>

## 🦅 Por qué existe

Atacar nunca había sido tan barato.

Hoy, una herramienta de código abierto con un modelo de lenguaje recibe una URL y encuentra sola cómo vulnerarla. Clonar la página de un banco toma minutos. Registrar un dominio falso del acueducto, de la empresa de energía o de una billetera digital cuesta menos que un almuerzo, y ese mismo día ya está llegando por WhatsApp.

Antes, el tiempo, el esfuerzo y el dinero que exigía un ataque no compensaban. **Con la IA, la cuenta siempre le da al delincuente.**

Las empresas tienen equipos de seguridad, firewalls y pólizas. Tu mamá no. Tu abuelo, el tendero de la esquina y el joven que compra su primer celular tampoco. Ellos son el blanco más fácil, y son a quienes queremos proteger.

**Proyecto Cóndor es eso: un grupo de personas que quiere reducir el fraude.**

<p align="center">
  <i>El cóndor andino es el ave nacional de Colombia y Ecuador.<br>Vuela alto, ve lejos y cuida su territorio.</i>
</p>

<a id="como-funciona"></a>

## ✨ Cómo funciona

Cóndor actúa en dos frentes al mismo tiempo.

```mermaid
flowchart LR
    A["🌐 Dominios nuevos<br/>y reportes"] --> B["📥 Ingesta"]
    B --> C["🧠 Analizador IA"]
    C --> D[("🗂️ Base abierta<br/>de amenazas")]
    D --> E["📱💻 Apps Cóndor<br/>Android · iOS · PC"]
    D --> F["📣 Denuncias automáticas<br/>marcas · Cloudflare · Google · Fiscalía"]
    E -. "dominio bloqueado<br/>(anónimo)" .-> B
```

| 🛡️ **Escudo directo** | 📣 **Efecto indirecto** |
|---|---|
| Una app gratuita para Android, iOS y computador que corre en segundo plano. | Cada amenaza detectada se denuncia sola. |
| Bloquea páginas de phishing antes de que carguen. | Se avisa a la marca suplantada. |
| Bloquea descargas de virus, troyanos e instaladores falsos. | Se reporta a proveedores como Cloudflare y Google para que la bloqueen a nivel de DNS y navegador. |
| No pide nada. No muestra nada. Solo funciona. | Se envía una denuncia formal a la Fiscalía. |

**No necesitamos millones de usuarios.** Con que unos pocos tengan Cóndor instalado, cada sitio que les bloqueamos se denuncia y termina cayendo para todos, tengan o no la app.

## 💎 Principios

<table>
  <tr>
    <td width="50%" valign="top">
      <h3>👻 Invisible</h3>
      Se instala y se olvida. Sin botones, sin paneles, sin alertas que asusten. La mejor protección es la que no tienes que entender.
    </td>
    <td width="50%" valign="top">
      <h3>🎁 Gratis, para siempre</h3>
      Sin suscripciones, sin versión "premium", sin anuncios. Nadie gana dinero con esto.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🔒 Tu navegación es tuya</h3>
      La verificación ocurre en tu dispositivo. Tu historial nunca sale de él; solo se reporta, de forma anónima, el dominio malicioso que se bloqueó.
    </td>
    <td valign="top">
      <h3>📖 Datos abiertos</h3>
      Cada dominio bloqueado tiene fuente y evidencia públicas. Cualquier proveedor de internet, banco o empresa puede usar la base para proteger a los suyos.
    </td>
  </tr>
  <tr>
    <td valign="top">
      <h3>🪶 Liviano</h3>
      Hecho en Rust para cuidar la batería, la memoria y los datos. Pensado para el celular de gama baja, no para el último modelo.
    </td>
    <td valign="top">
      <h3>🎯 Enfocado</h3>
      Phishing y malware. Nada más. Hacer una cosa y hacerla muy bien.
    </td>
  </tr>
</table>

## 🎯 Alcance

| ✅ Sí hacemos | ❌ No hacemos (por ahora) |
|---|---|
| Bloquear sitios de phishing | Verificar noticias o combatir desinformación |
| Bloquear URLs que descargan virus, troyanos o APKs falsas | Ser un antivirus completo |
| Denunciar automáticamente cada amenaza | Control parental o bloqueo de anuncios |
| Publicar la base de amenazas, abierta y con evidencia | Vender datos, suscripciones o publicidad |
| Empezar por 🇨🇴 Colombia y 🇪🇨 Ecuador | Pedirle al usuario que haga algo |

<a id="ecosistema"></a>

## 🧩 El ecosistema

| Repositorio | Qué contiene | |
|---|---|---|
| [`condor-apps`](https://github.com/proyecto-condor/condor-apps) | Apps móviles para Android e iOS |  |
| [`condor-desktop`](https://github.com/proyecto-condor/condor-desktop) | App de escritorio para Windows, macOS y Linux | 📍 **estás aquí** |
| [`condor-web`](https://github.com/proyecto-condor/condor-web) | Sitio web: descargas, buscador de sitios fraudulentos, reportes y empresas |  |
| [`condor-backend`](https://github.com/proyecto-condor/condor-backend) | Ingesta, analizador IA, API y sistema de denuncias |  |
| [`condor-datos`](https://github.com/proyecto-condor/condor-datos) | La base abierta de amenazas: cada sitio con empresa, fecha y fuente |  |

<a id="hoja-de-ruta"></a>

## 🗺️ Hoja de ruta

- [ ] **Etapa 0 · Cimientos.** Especificación técnica, organización en GitHub, repositorios, reglas e issues asignados.
- [ ] **Etapa 1 · Ingesta.** Detectar dominios recién registrados que suplantan marcas y guardarlos en un repositorio central.
- [ ] **Etapa 2 · Analizador IA.** Visitar cada sitio sospechoso y decidir, con evidencia, si es fraude o malware.
- [ ] **Etapa 3 · Escudo.** Apps para Android, iOS y computador que bloquean en segundo plano, y un sitio para descargarlas y consultar enlaces.
- [ ] **Etapa 4 · Denuncias.** Reportes automáticos a marcas, proveedores y autoridades, y una suscripción pública para que cualquier empresa reciba las alertas de su marca.
- [ ] **Etapa 5 · Aliados.** Empresas, proveedores de internet y entidades que integran la base abierta.

<a id="sumate"></a>

## 🙌 Súmate

- **🧑‍💻 Programa.** Toma un issue con la etiqueta `bienvenida` y lee las [reglas del proyecto](CONTRIBUTING.md).
- **🔎 Reporta un sitio falso.** Abre un issue en [`condor-datos`](https://github.com/proyecto-condor/condor-datos/issues/new/choose) con la URL desactivada: `hxxps://sitio-falso[.]com`.
- **🏢 ¿Tu empresa es suplantada?** Pronto podrás suscribirte para recibir las alertas de tu marca. Mientras tanto, abre un issue y te contactamos.
- **📢 Difunde.** Cuéntale a alguien. La próxima víctima puede ser de tu familia.

## 🔐 Seguridad

¿Encontraste una vulnerabilidad? No abras un issue público: sigue nuestra [política de seguridad](SECURITY.md).

## 📄 Licencia

[MIT](LICENSE). Úsalo, mejóralo y compártelo.

---

<p align="center">
  <img src=".github/assets/logo.svg" width="96" alt="Cóndor"><br>
  <sub>Hecho en los Andes por personas que creen en <b>un mundo sin fraude</b>.</sub>
</p>
