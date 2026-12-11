# Modelo de datos

Fuente: `initial_prompt.md`. Implementación actual: `src-tauri/migrations/`.

> Las marcas **[P-n]** señalan puntos pendientes de confirmar (ver el final del documento).

## Fuente de verdad

**GitHub es la fuente de verdad principal.** Lo que existe en GitHub (ramas e issues de los repositorios de cada proyecto) manda; la base de datos de Avalon lo **complementa** con lo que GitHub no tiene: estados propios, épicas, fechas límite, etiquetas y notas. La app se conecta a GitHub y actualiza la información (ver *Sincronización con GitHub*).

## Convenciones

- Tablas, campos y valores guardados en la base de datos: siempre **en inglés**, aunque el ítem se nombre en castellano.
- Base de datos: **SQLite** local.
- Todos los `id` son `INTEGER` autoincrementales.
- Las fechas son `INTEGER` (timestamp Unix en segundos).
- Rutas por defecto, relativas al ejecutable:
  - `bbdd/`: base de datos.
  - `notes/`: notas en Markdown.
  - `docs/`: **reservada** para futuros documentos adjuntos externos. No usar ese nombre para nada más.
- Todos los documentos que genera la app son **Markdown (`.md`)**, salvo que se especifique lo contrario.
- Los ítems **no se borran**, solo se cierran (*Done*, *Published* o *Canceled*). Más adelante se valorará un purgador según la carga de la app. Única excepción: una macro fusionada con otra (ver *Vincular rama e issue a una macro*).

## Configuración

Hay dos lugares de almacenamiento, y **cada ajuste debe especificar en cuál se guarda**:

- **`settings.json`**, junto al ejecutable. Sirve para los ajustes de la app, y se puede editar a mano sin entrar en la pantalla de Ajustes. Ejemplos: la carpeta de notas y el idioma de la interfaz.
- **Base de datos:** los datos que se gestionan desde Ajustes. Ejemplo: la creación de proyectos.

`settings.json` se crea con los valores por defecto si no existe. Al arrancar, se completan las claves que falten y se respetan las desconocidas. Si no es un JSON válido, se renombra a `settings.invalid.json` y se crea uno nuevo por defecto.

Claves actuales:

| Clave | Descripción | Por defecto |
|---|---|---|
| `theme` | Tema de la interfaz (`light`, `dark`). Si está vacío, se usa el de por defecto. | `light` |
| `general.hide_main_branches` | Oculta `main`, `develop` y `master` en el desplegable de ramas del popup de ítems. | `true` |
| `layout.sidebar.width` | Ancho actual del sidebar (px). | 240 |
| `layout.sidebar.default_width` | Ancho al que vuelve con doble clic en el separador. | 240 |
| `layout.sidebar.min_width` / `max_width` | Límites del arrastre. | 180 / 480 |
| `layout.main_view.todo_visible` | Si la columna ToDo de la vista de proyecto está visible. Común a todos los proyectos. | `true` |
| `layout.main_view.explorer_visible` | Si el explorador de archivos de la vista de proyecto está visible. Común a todos los proyectos. | `true` |
| `github.sync_interval_minutes` | Minutos entre dos sincronizaciones automáticas con GitHub. `0`: solo al arrancar. De momento solo se edita en el fichero. | 15 |

## Jerarquía de ítems

```
projects ─┬─ epics ── macros ── tasks
          └─────────── macros ── tasks
```

Aunque los ítems son muy parecidos, cada tipo tiene **su propia tabla** para facilitar el mantenimiento y los evolutivos futuros.

### Campos comunes ("clon de projects")

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `name` | TEXT | Nombre o título del ítem. Editable desde el popup. Base del `slug`. En las tareas, es el texto de la línea en `tasks.md` |
| `slug` | TEXT UNIQUE | Id público. Si se repite, se añade `_N`, donde N es el contador de repeticiones (`_2`, `_3`…) |
| `status_id` | INTEGER FK → `statuses.id` | |
| `created_at` | INTEGER | |
| `updated_at` | INTEGER | |
| `closed_at` | INTEGER | |
| `deadline` | INTEGER | |

Ninguna de estas tablas tiene rutas en disco: las rutas locales pertenecen a los repositorios (ver `repos`).

### `projects`

Solo los campos comunes. Un proyecto puede tener varios repositorios (ver `repos`), y cada repositorio tiene su propia ruta local.

### `epics`

Campos comunes más:

| Campo | Tipo | Notas |
|---|---|---|
| `project_id` | INTEGER FK → `projects.id` | Obligatorio: una épica siempre pertenece a un proyecto |

Una épica **agrupa cambios** (macros) que tocan varios repositorios del proyecto, como en ClickUp. No tiene repositorio, rama, issue ni terminal propios: cada macro tiene los suyos. La migración `006_faro_statuses.sql` elimina el antiguo `epics.repo_id`.

### `macros`

Campos comunes más:

| Campo | Tipo | Notas |
|---|---|---|
| `project_id` | INTEGER FK → `projects.id` | Null si la macro depende de una épica |
| `epic_id` | INTEGER FK → `epics.id` | Null si la macro depende directamente de un proyecto |
| `branch` | TEXT | Rama del repositorio |
| `issue` | TEXT | Issue del cambio en el repositorio (`#N`). Ese issue es la propia macro, no una tarea (ver *Sincronización con GitHub*) |
| `repo_id` | INTEGER FK → `repos.id` | Repo al que pertenecen la rama y el issue. Solo repos de su proyecto |
| `branch_on_github` | INTEGER (0/1) | 1 cuando la rama se ha visto en GitHub. Solo estas macros se cierran si la rama desaparece de GitHub |
| `issue_assignees` | TEXT | Logins asignados a su issue en GitHub, separados por comas. NULL: nadie. Migración `007_macro_github_details.sql` |
| `pr_assignees` | TEXT | Logins asignados al pull request abierto de su rama, separados por comas. NULL: sin PR abierto o sin asignados |
| `spec_pending` | INTEGER (0/1) | 1 mientras el cambio de Faro de su rama está en `borrador`: la spec espera aprobación |
| `github_issues` | INTEGER (0/1) | Obsoleto: marcaba la macro *Issues* de versiones anteriores, que agrupaba los issues sin rama. Ya no se crea; la sincronización ignora esas macros |

Debe rellenarse exactamente uno de los dos campos, `project_id` o `epic_id`.

Una macro es **un cambio en un único repositorio** (en Faro, un cambio con su issue y su rama `<tipo>/<N>-<slug>`). Un cambio que toca varios repositorios se reparte en una macro por repositorio, agrupadas en una épica.

### `tasks`

Campos comunes más:

| Campo | Tipo | Notas |
|---|---|---|
| `macro_id` | INTEGER FK → `macros.id` | Obligatorio: una tarea solo depende de una macro |
| `github_issue` | INTEGER | Obsoleto: issue del que salía la tarea en versiones anteriores. Los issues ya no son tareas (un issue es una macro), así que la sincronización no lo rellena |

Es el desglose más pequeño del trabajo. Su proyecto se obtiene a través de la jerarquía (macro → épica → proyecto, o macro → proyecto).

Las tareas no tienen rama ni issue propios: los heredan de su macro.

**Fuente de verdad:** las tareas salen de `tasks.md`, nunca de un issue (un issue es una macro, ver *Sincronización con GitHub*): salen del fichero `tasks.md` del repositorio, en la rama de la macro (ver *Fichero tasks.md*). La tabla `tasks` es un espejo sincronizado que guarda lo que el fichero no tiene: `id`, `slug`, `status_id`, fechas, etiquetas y notas `task_<id>`.

## Tablas auxiliares

### `repos`

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `url` | TEXT UNIQUE | URL del repositorio remoto |
| `path` | TEXT | Carpeta local donde está clonado el repositorio. Admite null si aún no se ha clonado |
| `project_id` | INTEGER FK → `projects.id` | Proyecto principal. Obligatorio (impuesto con triggers, porque se añadió con `ALTER TABLE`) |
| `github_account_id` | INTEGER FK → `github_accounts.id` | Cuenta de GitHub con la que se sincroniza. Null: regla de organización o cuenta por defecto. Al borrar la cuenta pasa a null |
| `role` | TEXT | Qué es el repositorio en un workspace: `frontend`, `api`, `docs`, `architecture`, `ui-lib`, `tests` u `other` (validado en `db/repos.rs`). Null: sin indicar |
| `description` | TEXT | Qué buscar en el repositorio, escrito por el usuario (no se traduce). Null: sin indicar |

Las rutas en disco local van **siempre** asociadas al repositorio, nunca a `projects`, `epics`, `macros` ni `tasks`.

Un repositorio tiene un **proyecto principal** (`project_id`): el proyecto desde el que se crea y al que van las macros importadas de sus ramas e issues de GitHub. Otros proyectos pueden **usarlo** (`project_repos`), de modo que un repositorio puede estar en el workspace de varios proyectos. Las épicas y macros solo pueden usar repositorios de su proyecto, sean propios o añadidos. Sincronizar un proyecto sincroniza también los repositorios que usa, siempre hacia su proyecto principal. Historia: la migración `003_repos_belong_to_project.sql` dejó cada repositorio en un único proyecto; `008_workspace.sql` añade `role`, `description` y la nueva `project_repos`.

### `project_repos`

Proyectos que usan un repositorio además de su proyecto principal (el **workspace** del proyecto: sus repositorios propios y los añadidos). Migración `008_workspace.sql`.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `project_id` | INTEGER FK → `projects.id` | Proyecto que usa el repositorio. Al borrarlo se borra la fila |
| `repo_id` | INTEGER FK → `repos.id` | Repositorio usado. Al borrarlo se borra la fila |

- `UNIQUE (project_id, repo_id)`. Un trigger impide añadir un repositorio a su proyecto principal.
- No se puede quitar un repositorio de un proyecto si alguna macro de ese proyecto lo usa (`repo_in_use`), ni de su proyecto principal (`repo_primary_project`).
- Los proyectos no se borran desde la app; como mucho terminan (todos sus elementos en *Done*). Qué hacer con ellos se decidirá más adelante.

#### Lanzar Claude con el workspace

La opción *claude* del menú de la terminal (ver `spec/views.md`) pide a Avalon la línea de arranque (`claude_launch_command`, `claude_launch.rs`). Avalon escribe en `workspaces/<proyecto>-<repositorio>/`, junto al ejecutable:

- `WORKSPACE.md`: mapa del workspace, en castellano. Las reglas (solo el repositorio actual se edita; los demás son de consulta, también con comandos; los cambios en otros repositorios se piden) y, por cada repositorio, su ruta, rol, descripción y carpetas de Faro. Los que no tienen carpeta local se marcan como no clonados.
- `settings.json`: `permissions.additionalDirectories` con las carpetas de los demás repositorios y la del mapa, y `permissions.deny` con un `Edit(//c/…/**)` por cada otro repositorio. Si el servidor MCP escucha, `permissions.allow` con sus herramientas de solo lectura.
- `mcp.json`: el servidor MCP de Avalon (`type: http`, su URL y `Authorization: Bearer <token>`). Si el servidor no arrancó, no se escribe (y se borra el de un lanzamiento anterior).

La línea es `claude --settings '<settings.json>' [--mcp-config '<mcp.json>'] --append-system-prompt '<aviso que apunta a WORKSPACE.md>'`, en una sola línea y con comillas simples de PowerShell. Errores: `claude_repo_not_in_project` (el repositorio no es del proyecto) y `claude_repo_no_path` (sin carpeta local). Limitación: los comandos de shell de Claude no se bloquean en los otros repositorios; solo lo impide la regla del mapa.

#### Servidor MCP de Avalon

Con él, el Claude Code lanzado desde una terminal planifica trabajo en los otros repositorios sin tocarlos: crea macros en *Triage* con el borrador de sus specs en las notas. Una persona las revisa y decide cuándo y dónde hacer el cambio con *Create change from specs*. Código en `src-tauri/src/mcp/`.

- **Transporte**: HTTP en `127.0.0.1`, puerto libre elegido al arrancar Avalon, endpoint `POST /mcp` con JSON-RPC y una respuesta JSON por petición (sin SSE ni sesiones). Solo `std`, sin crates nuevos.
- **Seguridad**: cada lanzamiento lleva un token (el mismo para un proyecto y repositorio mientras Avalon sigue abierto) que fija su ámbito. Sin token válido, 401; con una cabecera `Origin` que no sea local, 403.
- **Herramientas** (solo dentro del proyecto del token):

| Herramienta | Qué hace | Permiso |
|---|---|---|
| `list_workspace` | Repositorios del proyecto: id, nombre, URL, rol, descripción, ruta, si está clonado y cuál es el actual | Sin preguntar |
| `list_epics` | Épicas del proyecto con su estado | Sin preguntar |
| `get_macro_notes` | Notas de una macro del proyecto | Sin preguntar |
| `create_epic` | Épica en *Triage* bajo el proyecto, con notas opcionales | Pregunta |
| `create_macro` | Macro en *Triage* de un repositorio del workspace, bajo el proyecto o una de sus épicas, con las notas | Pregunta |
| `update_macro_notes` | Reemplaza o amplía (`mode: append`) las notas de una macro, solo si sigue en *Triage* | Pregunta |

Tras crear o cambiar elementos, el backend emite `items-changed` y las vistas recargan.

### `github_accounts`

Cuentas de GitHub (solo `github.com`) con las que se sincronizan los repositorios. Solo se guarda el login: el token se pide a GitHub CLI en cada sincronización (`gh auth token -u <login>`) y se pasa a `gh` como `GH_TOKEN`. Migración `005_github_accounts.sql`.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `label` | TEXT | Nombre visible. Si se deja vacío, el login |
| `login` | TEXT UNIQUE (sin distinguir mayúsculas) | Login de GitHub, con sesión en `gh` |
| `is_default` | INTEGER (0/1) | Cuenta por defecto. Como mucho una (índice único parcial). La primera cuenta añadida lo es |

### `github_owner_rules`

Cuenta que usan todos los repos de un usuario u organización.

| Campo | Tipo | Notas |
|---|---|---|
| `owner` | TEXT PK (sin distinguir mayúsculas) | Usuario u organización, como en la URL (`github.com/<owner>/repo`) |
| `account_id` | INTEGER FK → `github_accounts.id` | Se borra la regla al borrar la cuenta |

### `statuses`

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `name` | TEXT | |
| `description` | TEXT | |
| `priority` | INTEGER | Peso en la propagación hacia arriba (ver *Propagación de estados*) |
| `position` | INTEGER | Orden en desplegables y leyendas: el ciclo de vida de un cambio. Migración `006_faro_statuses.sql` |

El nombre y la descripción se guardan en inglés en la base de datos y **no se traducen**: no pasan por i18n y se muestran tal cual en cualquier idioma. La columna *Significado* de esta tabla es solo una referencia en castellano.

Los estados siguen el flujo SDD con Faro (ver *Integración con Faro*). La columna *Origen* indica qué lo provoca en un repositorio con Faro.

| position | name | priority | Significado | Origen |
|---|---|---|---|---|
| 1 | Triage | 70 | Petición o idea que se perfila en las notas. No se ha decidido iniciarla | Avalon (estado inicial) |
| 2 | Backlog | 79 | Se hará: el issue existe y la spec se está redactando o espera aprobación | Avalon crea el issue con el harness (`asignar-tarea`) / proposal en `borrador` |
| 3 | In Progress | 99 | Un revisor humano ha aprobado la spec y el cambio se está implementando | proposal `aprobada` |
| 4 | Testing | 95 | Implementación terminada (todas las tareas `[x]`), en pruebas, sin PR | todas las tareas `[x]` o proposal `implementada` |
| 5 | Deploy Requested | 90 | PR abierto contra `develop`, pendiente de revisión y merge | PR abierto de la rama |
| 6 | Done | 10 | Integrado en `develop`. El issue se cierra. Cierra el ítem | rama fusionada / issue completado |
| 7 | Published | 5 | Ha llegado a `main` (`/faro:publicar`) y el cambio está archivado. Cierra el ítem | cambio en `changes/archive/` |
| 8 | Paused | 80 | Pausado por decisión | Manual |
| 9 | Blocked | 89 | Otro desarrollo o la respuesta de terceros impide avanzar | Manual |
| 10 | Canceled | 0 | Cancelado: no se desarrollará, al menos con los requisitos actuales. Cierra el ítem | Manual / issue *not planned* / rama borrada sin merge |

Criterios de la prioridad: el trabajo activo pesa más que el que espera (*In Progress* > *Testing* > *Deploy Requested*); bloqueos y pausas quedan por encima de lo no iniciado, para que se vean en el superior; y los estados cerrados pesan lo mínimo (*Done* > *Published* > *Canceled*), así que un superior solo se cierra cuando se cierran todos sus hijos.

### `command_types`

Tipos de comando del ajuste *Commands*. Lista fija creada en la migración `009_commands.sql`.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `name` | TEXT UNIQUE | `consola` o `agente`. Excepción pedida a la convención de guardar en inglés. **Sin traducir** |

### `commands`

Comandos guardados desde *Ajustes > Commands*. Migración `009_commands.sql`. La migración crea, de tipo `agente`, los comandos de Claude Code que antes estaban fijos en el menú de la terminal: `/usage`, `/context`, `/compact` y `/status`.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `command_type_id` | INTEGER FK → `command_types.id` | Tipo del comando |
| `command` | TEXT | Texto del comando, obligatorio. Dato del usuario: no se traduce |
| `immediately_send` | INTEGER (bool) | Por defecto 0. Si es 1, al elegirlo en el menú de la terminal se envía (Enter); si es 0, solo se escribe y espera al usuario. Migración `010_commands_immediately_send.sql` |

### `labels`

| Campo | Tipo |
|---|---|
| `id` | INTEGER PK autoincremental |
| `name` | TEXT |
| `color` | TEXT |

### `items_labels`

Relación entre etiquetas y cualquier tipo de ítem.

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `label_id` | INTEGER FK → `labels.id` | Etiqueta asignada |
| `item_id` | INTEGER | Id del ítem en su tabla |
| `item_type` | TEXT | `project`, `epic`, `macro` o `task` |

## Reglas de negocio

### Propagación de estados

Se aplica igual tanto si el cambio se hace en la app como si llega desde `tasks.md`.

#### Hacia abajo

Cuando un ítem cambia de estado, **todos sus ítems inferiores pasan al mismo estado**, sea cual sea su prioridad. Ejemplo: si una épica pasa a *Paused*, todas sus macros y las tareas de esas macros pasan a *Paused*.

- Antes de aplicar el cambio se muestra un mensaje que informa de que los ítems inferiores también cambiarán, y se pide confirmación. Si se cancela, no cambia nada.
- Si el ítem no tiene ítems inferiores, no se muestra el mensaje.

#### Hacia arriba

Después, el cambio sube por la jerarquía. En cada nivel, el ítem superior se recalcula así:

1. **Todos sus hijos directos tienen el mismo estado:** el superior adopta ese estado, aunque tenga menos prioridad que el suyo. Ejemplo: si todas las tareas de una macro pasan a *Done*, la macro pasa a *Done*.
2. **Si no:** el superior adopta el nuevo estado **solo si su estado actual tiene una `priority` menor**. Ejemplo: si una tarea pasa a *In Progress* (99), su macro, su épica y su proyecto pasan a *In Progress* siempre que su estado tenga una prioridad inferior a 99.
3. **Si no se cumple ninguna de las dos:** el superior no cambia y la propagación se detiene.

Los hijos directos de un proyecto son sus épicas y sus macros sin épica.

Un ítem nuevo también aplica estas reglas, así que puede reabrir el superior. Ejemplo: una tarea nueva en *Triage* (70) dentro de una macro en *Done* (10) reabre la macro y lo que tiene por encima.

#### Fechas de cierre

- `closed_at` se rellena al pasar a *Done*, *Published* o *Canceled*.
- Se vacía al pasar a cualquier otro estado (reapertura).
- Se aplica a todos los ítems que cambian por la propagación.

#### Reflejo en `tasks.md`

- Las tareas que cambian, de forma directa o por propagación, se actualizan en su `tasks.md`: *Done* se escribe como `[x]` y cualquier otro estado como `[ ]`.
- Un mismo cambio de estado genera **un solo commit** por repositorio y rama, aunque afecte a varias tareas.

### Ficheros de notas

- Cada ítem tiene un fichero Markdown en la carpeta de notas, llamado `<item_type>_<id>.md`; por ejemplo, `project_12.md`. Si no existe, se crea la primera vez que se abre.
- La carpeta de notas se configura en `settings.json`. Por defecto es `notes/`, junto al ejecutable.
- Si se renombra un ítem, su fichero de notas se mantiene asociado a él: el nombre del fichero usa el `id`, que no cambia.
- Como los ítems no se borran, sus notas tampoco. Al fusionar una macro con otra, sus notas se añaden al final de las de la otra (tras una línea en blanco) y su fichero se borra.

#### Cambio de carpeta de notas

Si se cambia la carpeta y la antigua tiene notas, un mensaje ofrece tres opciones:

1. Importar todas las notas de la carpeta antigua.
2. Importar solo las notas de los ítems no cerrados (`closed_at` null).
3. No importar nada.

Las notas importadas se **mueven** (no se copian). Si en la carpeta nueva ya existe un fichero con el mismo nombre, se pregunta qué hacer con él.

### Fichero `tasks.md`

En los repositorios **con Faro**, `tasks.md` es de Faro y Avalon solo lo lee (ver *Integración con Faro*). Lo que sigue se aplica a los repositorios **sin Faro**.

- Va **en el repositorio**: un `tasks.md` por rama, es decir, por macro (`macros.repo_id` → `repos.path`, en la rama `macros.branch`).
- Ruta dentro del repositorio: `openspec/changes/<nombre_de_la_rama>/tasks.md`. Si la carpeta no existe, se crea junto con el fichero. En el nombre de la rama, cada `/` se sustituye por `_` (`feature/login` → `openspec/changes/feature_login/tasks.md`).
- Macro sin rama: por ahora no se hace nada (ni checkout ni `tasks.md`).
- La rama no se escribe a mano: se elige entre las ramas del repositorio asociado. Por eso una macro con rama siempre tiene `repo_id`.
- Repositorio sin `path`: la terminal se deshabilita y, como no hay carpeta local, tampoco hay checkout ni sincronización de `tasks.md`. Sus tareas existen solo en la base de datos.
- **Cambio de rama:** al entrar en una macro, la app ejecuta `git checkout <branch>` en `repos.path`, salvo que el repositorio esté bloqueado por otra macro (ver *Bloqueo de repositorio*). Si el checkout falla (p. ej. por cambios sin commit), no se fuerza: se avisa y el fichero no se toca.
- Si en la rama no hay `tasks.md`, Avalon lo crea y hace commit para guardarlo.
- Formato: checklist Markdown.

  ```markdown
  # Tasks

  - [ ] Crear endpoint <!-- slug:crear-endpoint -->
  - [x] Revisar modelo <!-- slug:revisar-modelo -->
  ```

  Cada línea lleva el `slug` de la tarea en un comentario HTML, que no se ve al renderizar el Markdown.

- Sincronización:
  - Crear una tarea a mano en la app la añade al fichero y **cada tarea hace su propio commit**.
  - Un cambio de estado hace un solo commit para todas las tareas afectadas (ver *Propagación de estados*).
  - Cada tarea se identifica por el `slug` del comentario, no por su texto.
  - **Renombrar en el fichero:** si cambia el texto y el slug sigue igual, se actualiza `name` de la tarea, que conserva su `id` y su nota.
  - **Línea sin slug** (añadida a mano o por Faro): es una tarea nueva. La app le asigna un slug, lo escribe en la línea y hace commit.
  - **Tarea que desaparece del fichero** (borrada desde fuera de la app): se marca como *Canceled* y se aplica la propagación de estados.
  - `[x]` corresponde a *Done* en los dos sentidos: marcar `[x]` en el fichero pone la tarea en *Done* y propaga, y poner una tarea en *Done* desde la app escribe `[x]`. Si una tarea pasa a `[ ]` desde el fichero y estaba en *Done*, vuelve a *Triage*. Los demás estados solo existen en la base de datos y en el fichero se ven como `[ ]`.


### Integración con Faro

Faro es el harness SDD (plugin de Claude Code) con el que se trabajan los cambios, asistido por un FDE. **Avalon no genera specs ni decide las fases de Faro:** lanza sus comandos y refleja lo que Faro escribe en el repositorio y en GitHub.

- **Detección:** un repositorio usa Faro si su `path` tiene `faro/ESTADO.md` (layout actual: cambios en `faro/gestion/cambios/changes/<slug>/`, registro en `faro/gestion/tareas/<N>.json`) o `ESTADO.md` y `gestion/` en la raíz (layout heredado: `gestion/cambios/changes/<slug>/`). Los cambios archivados están en `changes/archive/<slug>/`.
- **Macro ↔ cambio:** la macro es el cambio cuyo `proposal.md` tiene en su frontmatter `issue: <N>`, con `N` el issue de la macro (`macros.issue`). Si la macro no tiene issue, se usa el número de su rama (`<tipo>/<N>-<slug>`).
- **Specs de una macro** (pestaña *Specs* del minion, `faro_specs.rs`): se leen de GitHub con `gh` y la cuenta del repositorio, de la rama de la macro si está en GitHub (`branch_on_github`) o, si no, de la rama por defecto. La carpeta de gestión es `faro/gestion` o, en el layout heredado, `gestion` (la que tenga `cambios/`). Los cambios de la macro salen, por este orden (gana el primero que encuentra alguno): de `<gestion>/tareas/<N>.json` (`cambios[].slug`); del slug de la rama (`<tipo>/<N>-<slug>`); de los `changes/*/proposal.md` activos con `issue: <N>` en el frontmatter. De cada cambio (`changes/<slug>/` o `changes/archive/<slug>/`) se leen sus `.md` y el ADR que indica `decision:` en el `proposal.md` (`<gestion>/decisions/<fichero>`). Códigos de error: `specs_no_github`, `specs_no_faro`, `github_no_account`.
- **Harness sin IA:** Avalon ejecuta `node <installPath>/hooks/harness.js <comando>` en `repos.path`. `installPath` sale de `~/.claude/plugins/installed_plugins.json` (`faro@…`): la entrada `project` cuyo `projectPath` es el del repositorio o, si no hay, la `user`. Así se respeta la versión de Faro de cada repositorio.
  - **Iniciar el cambio** (de *Triage* a *Backlog*): `asignar-tarea --tipo <tipo> --hito backlog …` crea el issue y Avalon guarda `#N` en `macros.issue`. Después, `rama <tipo> "<descripción>" --issue <N>` crea y publica la rama `<tipo>/<N>-<slug>` desde `develop`, y Avalon la guarda en `macros.branch`.
  - Tras cada llamada se sincroniza el repositorio.
- **Specs desde las notas:** los requisitos se toman en las notas de la macro (`macro_<id>.md`). Avalon se las pasa a Faro escribiendo en la terminal del repositorio `/faro:cambio <slug> Specs: @"<ruta absoluta de la nota>"` (opción *Crear cambio desde specs* del menú contextual de la macro en el ToDo), solo si el repositorio tiene una terminal abierta (de cualquier macro) y Claude Code espera órdenes (estado *idle* o *done*). Más adelante se podrán pasar varios ficheros. Faro crea el `proposal.md`, las specs y los ADR.
- **Vincular rama e issue a una macro** (`macro_link.rs`, `db/macro_merge.rs`): Faro elige su propio slug y crea la rama `<tipo>/<N>-<slug>`, así que la sincronización no sabría a qué macro pertenece y crearía otra. Para evitarlo:
  - Cada terminal sabe su macro: la que la abrió y, después, la última que le envía una orden (acciones de Faro, *Crear cambio desde specs*). Si la macro se fusiona, la terminal pasa a la superviviente.
  - El hook de Claude Code (`PostToolUse`, solo `Bash`) avisa a Avalon de cada comando que puede crear una rama o un issue (`harness.js rama|branch|asignar-tarea|asignar`, `git switch|checkout`, `gh issue create`), con su salida y la rama activa después.
  - Crean rama: `harness.js rama|branch`, `git switch -c|-C|--create` y `git checkout -b|-B`. La rama es la activa tras el comando, salvo que esté separada o sea `main`, `develop` o `master`. Crean issue: `harness.js asignar-tarea|asignar` y `gh issue create`; el número sale de la URL `…/issues/<N>` de su salida o, si no, del número de la rama.
  - Solo se rellena lo que la macro no tiene (nunca se cambia una rama o un issue ya puestos). La macro *Issues* obsoleta (`github_issues`) nunca se vincula ni se fusiona.
  - **Fusión:** si otra macro del mismo repositorio ya tiene esa rama o ese issue (la sincronización la creó antes), las dos son el mismo cambio: la macro de la terminal se fusiona en ella y se borra. Sus tareas pasan a la superviviente; la superviviente toma su épica, rama, issue y fecha límite si no los tiene; conserva su nombre y slug; las notas se juntan (ver *Ficheros de notas*) y los estados se recalculan como al mover. Como mucho una fusión por comando.
  - **A mano:** en el popup de la macro se puede seguir eligiendo la rama. Si la rama elegida ya es de otra macro del mismo repositorio, se guarda el resto de la edición, se fusiona en esa macro como arriba y queda seleccionada la superviviente.
  - El hook se añade a `~/.claude/settings.json` al arrancar Avalon; Claude Code lo usa a partir de su siguiente arranque.
- **Acciones de Faro en la terminal** (pestaña *Specs*, por cambio activo): Avalon escribe la orden en la terminal del repositorio de la macro y pulsa Enter (con una pequeña pausa para que Claude Code no lo tome como parte de un pegado). Solo en la terminal que abrió esa macro y si Claude Code espera órdenes (*idle* o *done*); al enviar, Avalon la muestra y da a Claude por ocupado. El estado del cambio sale del `estado` del `proposal.md` leído de GitHub (sin `estado` = `borrador`). Las órdenes (en castellano, el idioma de Faro; no son texto de interfaz) están en `src/lib/faro.ts`:
  - **Revisar spec:** `/faro:revisar-spec <slug>` (veredicto APTA / NO APTA, solo lectura).
  - **Aprobar** (solo `borrador`): Faro no tiene comando de aprobación; aprobar es poner `estado: aprobada` y `aprobada_por: <usuario git>` en el `proposal.md`. Avalon le pide a Claude que compruebe el rol (`harness.js role`) y que no queden `[CLARIFICAR]`, que lo apruebe con el usuario git de la persona (`harness.js identity`, nunca Claude), actualice el registro de `tareas`, valide (`harness.js specs validar`) y haga commit y push a la rama. Si algo falla, no aprueba.
  - **Aplicar** (solo `aprobada`): `/faro:aplicar <slug>` (genera `tasks.md` si falta e implementa).
- **Estado derivado** de cada macro: se calcula en cada sincronización a partir de Faro y GitHub, en este orden (gana el primero que se cumple):
  1. Cambio archivado → *Published*.
  2. Rama fusionada o issue completado → *Done*.
  3. PR abierto de la rama → *Deploy Requested*.
  4. `proposal.md` en `implementada` o todas las tareas `[x]` → *Testing*.
  5. `proposal.md` en `aprobada` → *In Progress*.
  6. Issue creado o `proposal.md` en `borrador` → *Backlog*.
- El estado derivado se guarda aparte (`macros.derived_status_id`) y solo se aplica cuando cambia. Así, *Paused* y *Blocked*, que son manuales, no se pisan en cada sincronización: se mantienen hasta que Faro avanza de fase.
- **`tasks.md` de Faro:** solo lectura. No existe hasta que se aprueba la spec. Cada `- [ ] T001 …` es una tarea, identificada por su `T###` (no por slug); `[P]` y `[US-n]` se quitan del nombre y los checkpoints no son tareas. `[x]` → *Done*; el resto conserva su estado. Avalon nunca escribe ni hace commit en un `tasks.md` de Faro.

### Bloqueo de repositorio

Para no mezclar cambios, **un repositorio solo puede tener una terminal**, y esa terminal es de la macro desde la que se abrió.

- También se puede abrir desde el menú contextual del proyecto (una opción por repositorio). Esa terminal no es de ninguna macro: bloquea el repositorio igual (ninguna macro puede abrir otra), pero cualquier macro puede mandarle comandos, y Avalon no vincula a ninguna macro las ramas ni issues que se creen en ella.

- Mientras la terminal está abierta, el repositorio queda bloqueado para esa macro. Otra macro del mismo repositorio no puede abrir terminal (el tooltip dice qué macro lo tiene) ni hace `git checkout` al seleccionarla.
- El bloqueo se libera al cerrar la terminal (al terminar su shell).
- Más adelante se podrán usar *worktrees* para trabajar en paralelo en el mismo repositorio.

### Sincronización con GitHub

GitHub es la fuente de verdad principal (ver *Fuente de verdad*). La app lee GitHub y actualiza la base de datos.

- **Conexión:** con GitHub CLI (`gh api`) y las sesiones del usuario (`gh auth login`). La app no guarda tokens. Sin `gh`, la sincronización falla con el código `github_gh_not_found`.
- **Cuenta de cada repo:** la del repo (`repos.github_account_id`); si no tiene, la regla de su owner (`github_owner_rules`); si no, la cuenta por defecto. Sin ninguna, ese repo no se sincroniza y da el error `github_no_account`. El token de cada cuenta se pide una vez por sincronización (`gh auth token -u <login>`); si la cuenta no tiene sesión en `gh`, el error es `github_account_not_logged_in`. Las variables `GITHUB_TOKEN`/`GH_ENTERPRISE_TOKEN` del entorno se ignoran.
- **Errores:** cada línea es `owner/repo (login): mensaje`, así que se sabe qué cuenta falló. Si GitHub exige SAML SSO, el mensaje empieza por `github_saml_required`.
- **Repos:** solo los de `github.com` (`https://github.com/o/r(.git)`, `git@github.com:o/r.git`, `ssh://git@github.com/o/r.git`). El resto se ignora.
- **Cuándo** (en los dos sentidos: lo que se hace en Faro o en GitHub llega a Avalon sin refrescar a mano):
  - Al arrancar la app y cada `github.sync_interval_minutes` minutos (`settings.json`), como red de seguridad.
  - Al pulsar el icono de GitHub de un proyecto en el sidebar o *Refresh* en su menú contextual (solo ese proyecto).
    - *Refresh* además actualiza el clon local de cada repo que tenga carpeta (`repos.path`): `git fetch --all --prune` y avance rápido (`merge --ff-only`) de la rama activa hacia su upstream. Nunca hace merge ni toca cambios locales: si la rama ha divergido o los cambios locales se sobrescribirían, git lo rechaza y el error sale como `owner/repo (carpeta): mensaje`. Sin upstream o con HEAD desacoplado solo hace fetch. Se autentica con el token de la cuenta del repo (solo hacia github.com por HTTPS, por variables de entorno); sin cuenta usa las credenciales de git, sin pedir nada interactivo.
  - Al añadir un repositorio a un proyecto (solo ese proyecto, en segundo plano).
  - Cuando Claude Code termina un turno en una terminal de Avalon (hook `Stop`): solo el repositorio de esa terminal.
  - Cuando cambia la carpeta de gestión de Faro del repositorio (`faro/gestion/` o `gestion/`): solo ese repositorio.
  - Después de cada llamada de Avalon al harness de Faro.
  - Solo corre una sincronización a la vez; las demás esperan.
- **Cómo:** cada repo se lee de GitHub sin bloquear la base de datos y luego se aplica en una sola transacción. Si falla la lectura de un repo, ese repo no cambia y se sigue con los demás.
Modelo de Faro: **un cambio = un issue = una rama = una macro**. Los issues nunca son tareas; las tareas de un cambio salen de su `tasks.md`.

- **Orden:** primero los issues y luego las ramas, para que la rama nueva de un issue vaya a la macro del issue y no cree otra.
- **Issues → macros:** cada issue abierto es una macro del repo:
  - La que ya lo tiene: su número está en `macros.issue` (`#N`, `N` o la URL del issue).
  - Si no, la macro sin issue cuya rama lleva su número (`<número>-…` o `<prefijo>/<número>-…`, `feat/109-registro-url` → #109; si encajan varias, la primera en orden alfabético).
  - Si no, la macro sin issue de su rama: la rama vinculada en GitHub (*linked branch* o rama de un pull request que lo cierra) o, sin vínculo, la que lleva su número.
  - Si no hay ninguna, se crea una macro del proyecto, sin épica, en *Backlog* (el cambio se hará), con el título del issue como nombre (o `#N` si está vacío), `issue = '#N'` y la rama del issue si la tiene.
  - A la macro encontrada se le guarda `#N` si no tenía issue y, si no tenía rama, la rama del issue (si ninguna otra macro la tiene).
  - Los pull requests no son issues: no se importan. Los issues ya cerrados que Avalon no conoce tampoco.
- **Ramas → macros:** cada rama de GitHub que siga sin macro (mismo `repo_id` y `branch`) se convierte en una macro del proyecto, sin épica, en *Triage*, con la rama como nombre. No se convierten la rama por defecto del repo ni `main`, `develop` y `master`.
- **Cambios en GitHub** (se aplica la propagación de estados). Cada macro se cierra por su cuenta:
  - Rama que desaparece: su macro pasa a *Done* si se fusionó un pull request suyo, o a *Canceled* si no. Solo afecta a macros cuya rama se vio en GitHub (`branch_on_github`), así que una rama solo local nunca cierra su macro.
  - Issue cerrado: su macro pasa a *Done* si se completó, o a *Canceled* si es *not planned*, duplicado o ya no existe.
  - Issue reabierto: si su macro estaba cerrada, vuelve a *Backlog*, salvo que se cerrase porque su rama desapareció (fusionada o borrada): entonces manda la rama.
- **Datos para la lista ToDo** (se reescriben en cada sincronización, por macro del repositorio):
  - `issue_assignees`: assignees de su issue mientras está abierto (si se cierra, se conservan los últimos).
  - `pr_assignees`: assignees del pull request abierto de su rama (solo PR del propio repositorio, no de forks).
  - `spec_pending`: si el repositorio usa Faro (`faro/gestion/cambios` o `gestion/cambios` en la rama por defecto), para cada rama `<tipo>/<N>-<slug>` se lee en esa rama `<gestion>/tareas/<N>.json`: pendiente si algún cambio está en `borrador`. Si el registro no existe o no lista cambios, se lee el `estado` del frontmatter de `<gestion>/cambios/changes/<slug>/proposal.md` (sin `estado`, Faro lo toma como `borrador`). Sin registro ni proposal, no está pendiente. Coste: una o dos llamadas por rama con número en cada sincronización.
- **Macros *Issues* de versiones anteriores** (`github_issues = 1`): la sincronización las ignora y no crea más.
- **Lo que no se toca:** los estados abiertos, épicas, fechas límite, etiquetas y notas son de Avalon. Una macro ya existente no cambia de nombre (tampoco si cambia el título de su issue).
- Al terminar, el backend envía el evento `github-sync-finished` (con los errores por proyecto) y las vistas recargan sus ítems.

### Mover una macro

Una macro se puede mover a una épica de su mismo proyecto (arrastrándola en el ToDo, o creando una épica desde el popup de una macro sin épica). Se mueve con sus tareas.

- La macro pasa a tener `epic_id` y `project_id` a null. Moverla a una épica de otro proyecto da error (`item_move_other_project`).
- **Nuevo superior:** se recalcula hacia arriba como si la macro se acabase de crear allí. Una épica cuyo único hijo es la macro toma su estado.
- **Antiguo superior** (épica o proyecto): si todos los hijos que le quedan comparten estado, toma ese estado y lo propaga hacia arriba. Si no, o si se queda sin hijos, conserva su estado.
- Crear una épica para una macro es una sola transacción: se crea la épica en el proyecto de la macro y se mueve la macro dentro.

### Mover una tarea

Una tarea se puede mover a otra macro de su mismo proyecto, arrastrándola en el ToDo.

- Cambia `tasks.macro_id`. Moverla a una macro de otro proyecto da error (`item_move_other_project`).
- Una tarea con `github_issue` (de versiones anteriores) solo se mueve a una macro del mismo repositorio. Si no, da error (`item_move_other_repo`).
- Los estados se recalculan igual que al mover una macro: la macro nueva como si la tarea se acabase de crear allí y la antigua como si hubiese perdido un hijo.

---



## Puntos pendientes de confirmar

Ninguno.

## Puntos resueltos

- **[P-1]** Una macro que depende directamente de un proyecto tiene `epic_id` a null (antes ponía "el campo macro").
- **[P-2]** `items_labels` incluye `label_id`, FK de `labels`.
- **[P-3]** Las rutas locales van en `repos.path` (migración `002_repos_path_epics_repo.sql`, nullable), no en `projects`: un proyecto puede tener varios repositorios.
- **[P-4]** Las tareas no tienen rama ni issue: los heredan de su macro. Salen del `tasks.md` de la rama, y la tabla `tasks` es un espejo sincronizado.
- **[P-5]** El nombre o título de todos los ítems es el campo `name` (ya en la migración 001).
- **[P-6]** Propagación de estados en los dos sentidos, con confirmación, recálculo por hermanos, reapertura, `closed_at`, cambios llegados desde `tasks.md` y un commit por cambio (ver *Propagación de estados*).
- **[P-7]** Los nombres y descripciones de los estados se guardan en inglés y no se traducen (no pasan por i18n).
- **[P-8]** El estado se llama `Deploy Requested` (en el texto original el nombre estaba partido entre dos columnas).
- **[P-9]** Notas en `.md` con nombre `<item_type>_<id>.md`. Configuración en `settings.json` (o en la base de datos, según el ajuste). Al cambiar de carpeta, las notas se mueven y se pregunta en caso de conflicto. En `tasks.md`, las tareas se identifican por un slug en un comentario HTML.
- **[P-10]** Regla de i18n unificada en un solo párrafo (ver `spec/views.md`). Se elimina la sección `statuses` de `i18n.json`, porque los estados no se traducen. El idioma elegido se guarda en `settings.json`.
- **[P-11]** La terminal solo se abre desde macros, en la ruta de su repositorio (`macros.repo_id` → `repos.path`). Las épicas ya no tienen repositorio: agrupan macros de varios repositorios (`epics.repo_id`, añadido en la migración 002, se elimina en la 006). Sin repositorio con `path`, no se abre la terminal.
- **[P-12]** Checkout y carpeta compartida: un checkout que falla no se fuerza (se avisa y no se toca `tasks.md`). La carpeta compartida se resuelve con el *Bloqueo de repositorio*: una sola terminal por repositorio, de una sola macro, y sin checkout desde otras macros mientras esté abierta. Avalon puede escribir en la terminal (`/faro:cambio @nota`) porque la PTY es suya.
- **[P-13]** Estados adaptados al flujo SDD con Faro: nuevo estado *Published*, columna `position` y nuevas prioridades y descripciones (migración `006_faro_statuses.sql`).
