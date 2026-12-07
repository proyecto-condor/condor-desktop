# Reglas del proyecto

Gracias por sumarte a **Proyecto Cóndor**. Somos un grupo de personas construyendo algo que va a correr en el teléfono de personas que confían en nosotros sin saber siquiera que existimos. Estas reglas existen para merecer esa confianza.

> Si una regla te estorba o no tiene sentido, abre un issue y discutámosla. Lo que no se vale es saltársela.

---

## 🧭 Las reglas de oro

1. **La navegación del usuario es sagrada.** Ningún cambio puede enviar el historial, las URLs visitadas, la ubicación ni datos personales fuera del dispositivo. Solo se puede reportar, de forma anónima, el dominio que fue bloqueado.
2. **Invisible primero.** Cóndor se instala y se olvida. Toda pantalla, botón, notificación o permiso nuevo tiene que justificar por qué el usuario no puede vivir sin él.
3. **Foco: phishing y malware.** Nada de desinformación, control parental, bloqueo de anuncios ni "ya que estamos". Si no protege a alguien de que le roben, no entra (por ahora).
4. **Datos abiertos y con evidencia.** Cada dominio que bloqueamos tiene fuente, fecha y evidencia públicas. Bloquear a un negocio legítimo por error es grave: los falsos positivos se atienden primero.
5. **Liviano.** Pensamos en un Android de gama baja con poca batería y datos prepago. Cada MB de RAM, cada ciclo de CPU y cada dependencia cuentan.

---

## 🛠️ Cómo trabajamos

### 1. Todo empieza en un issue

- Antes de escribir código, **busca o abre un issue** y pide que te lo asignen.
- Un issue = una tarea concreta, con criterio de "terminado".
- Si llevas más de una semana sin avance, comenta: liberar una tarea también es ayudar.

### 2. Ramas

- `main` está protegida: **nadie hace push directo**. Única excepción: el mantenedor del proyecto ([@judare](https://github.com/judare)).
- Crea tu rama desde `main` con un prefijo claro:

| Prefijo | Para qué |
|---|---|
| `feat/` | Funcionalidad nueva |
| `fix/` | Corrección de un error |
| `docs/` | Documentación |
| `refactor/` | Cambios internos sin cambiar comportamiento |
| `chore/` | Dependencias, CI, configuración |

Ejemplo: `feat/12-android-dns-filter`

### 3. Commits

Formato [Conventional Commits](https://www.conventionalcommits.org/es/), en inglés y en imperativo:

```
feat: add local DNS filter on Android
fix: stop blocking legitimate subdomains
docs: explain the reporting flow
```

Commits pequeños y con sentido propio. Nada de `wip`, `cambios` o `arreglos varios` en `main`.

### 4. Pull requests

- **Pequeños.** Un PR que se revisa en 15 minutos se aprueba hoy; uno de 2.000 líneas, nunca.
- Enlaza el issue en la descripción: `Cierra #12`.
- Explica **qué** cambia, **por qué** y **cómo lo probaste**.
- Se necesita **al menos 1 aprobación** de [`@proyecto-condor/aprobadores`](https://github.com/orgs/proyecto-condor/teams/aprobadores) (ver `CODEOWNERS`). El autor no cuenta. Única excepción: [@judare](https://github.com/judare), como mantenedor, puede integrar sin aprobación.
- La CI debe estar en verde. Sin excepciones.
- Se integra con **squash merge**; el título del PR queda como mensaje del commit, así que escríbelo en inglés y en formato Conventional Commits.
- Revisar es tan valioso como programar: si tienes tiempo, revisa el PR de alguien más.

### 5. Idioma

| Qué | Idioma |
|---|---|
| Issues, descripción de PRs, documentación | Español |
| Código, identificadores, comentarios, commits, ramas y títulos de PR | Inglés |

Las reglas completas para escribir código (diseño, errores, pruebas, comentarios) están en [`CLAUDE.md`](CLAUDE.md). Aplican igual a personas y a agentes de IA.

---

## 🦀 Estándares técnicos

### Rust (apps y escritorio)

- `cargo fmt` sin diferencias y `cargo clippy -- -D warnings` limpio.
- Pruebas para toda lógica nueva (`cargo test`).
- `unsafe` solo con un comentario `// SAFETY:` que explique por qué es correcto, y con aprobación explícita en la revisión.
- Dependencias mínimas. Cada crate nueva se justifica en el PR y pasa `cargo audit` / `cargo deny`.

### Backend (arquitectura hexagonal)

- **El dominio no conoce la infraestructura.** Nada de bases de datos, HTTP ni proveedores externos dentro del núcleo.
- Todo lo externo entra por un **puerto** (interfaz) y se implementa en un **adaptador**.
- Cada caso de uso se puede probar sin red ni base de datos.

### Siempre

- **Cero secretos en el repositorio**: llaves, tokens, contraseñas, IPs de servidores. Usa variables de entorno. Si subiste uno por error, avisa de inmediato: se rota, no basta con borrarlo.
- Sin SDKs de analítica, publicidad ni rastreo de terceros. Nunca.
- Todo proceso de servidor arranca con un nombre propio (`condor-api`, `condor-worker`…), nunca un genérico.

---

## 🧪 Datos de amenazas

Cómo manejamos URLs y archivos maliciosos, en issues, PRs, pruebas y la base de datos:

- **Desactiva las URLs** al escribirlas para que nadie haga clic por error:
  `hxxps://pagos-acueducto-bogota[.]com/login`
- **Nunca subas binarios de malware** al repositorio ni como adjunto. Solo su hash `SHA-256`.
- Cada entrada de la base lleva: dominio o URL, tipo (`phishing` / `malware`), marca suplantada, fuente, fecha de detección y evidencia (captura, hash o registro).
- ¿Un sitio legítimo quedó bloqueado? Abre un issue con la etiqueta `falso-positivo`. Tiene prioridad sobre todo lo demás.
- La base de amenazas vive en [`condor-datos`](https://github.com/proyecto-condor/condor-datos): esquema, casos y cómo aportar uno nuevo.

---

## 🚫 Lo que no aceptamos

- Funcionalidades fuera del alcance (ver el README).
- Telemetría, analítica o cualquier envío de datos del usuario que no sea el reporte anónimo de un dominio bloqueado.
- Interfaces, ajustes o notificaciones "por si acaso".
- Código copiado sin licencia compatible con MIT.
- Cambios grandes sin un issue discutido antes.

---

## 🤝 Convivencia

- Respeto siempre. Critica el código, no a la persona.
- Cero tolerancia con el acoso, la discriminación o los ataques personales.
- Aquí hay gente con muchos niveles de experiencia: las preguntas "básicas" son bienvenidas.
- Los mantenedores pueden editar, cerrar o bloquear lo que rompa estas reglas.

---

## 🔐 ¿Encontraste una vulnerabilidad?

No abras un issue público. Sigue [SECURITY.md](SECURITY.md).

Al contribuir, aceptas que tu aporte se publique bajo la [licencia MIT](LICENSE).
