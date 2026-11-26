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
- Los ítems **no se borran**, solo se cierran (*Done* o *Canceled*). Más adelante se valorará un purgador según la carga de la app.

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
| `repo_id` | INTEGER FK → `repos.id` | Repo de la épica. Su `path` es la ruta de la terminal. Null si no tiene repo |

### `macros`

Campos comunes más:

| Campo | Tipo | Notas |
|---|---|---|
| `project_id` | INTEGER FK → `projects.id` | Null si la macro depende de una épica |
| `epic_id` | INTEGER FK → `epics.id` | Null si la macro depende directamente de un proyecto |
| `branch` | TEXT | Rama del repositorio |
| `issue` | TEXT | Issue del repositorio |
| `repo_id` | INTEGER FK → `repos.id` | Repo al que pertenecen la rama y el issue |
| `branch_on_github` | INTEGER (0/1) | 1 cuando la rama se ha visto en GitHub. Solo estas macros se cierran si la rama desaparece de GitHub |
| `github_issues` | INTEGER (0/1) | 1 en la macro *Issues* del repo, que agrupa los issues sin rama |

Debe rellenarse exactamente uno de los dos campos, `project_id` o `epic_id`.

### `tasks`

Campos comunes más:

| Campo | Tipo | Notas |
|---|---|---|
| `macro_id` | INTEGER FK → `macros.id` | Obligatorio: una tarea solo depende de una macro |
| `github_issue` | INTEGER | Número del issue de GitHub del que sale la tarea, en el repo de su macro. Null si no sale de un issue |

Es el desglose más pequeño del trabajo. Su proyecto se obtiene a través de la jerarquía (macro → épica → proyecto, o macro → proyecto).

Las tareas no tienen rama ni issue propios: los heredan de su macro.

**Fuente de verdad:** las tareas que salen de un issue (`github_issue`) siguen a GitHub (ver *Sincronización con GitHub*). El resto sale de `tasks.md`: las tareas salen del fichero `tasks.md` del repositorio, en la rama de la macro (ver *Fichero tasks.md*). La tabla `tasks` es un espejo sincronizado que guarda lo que el fichero no tiene: `id`, `slug`, `status_id`, fechas, etiquetas y notas `task_<id>`.

## Tablas auxiliares

### `repos`

| Campo | Tipo | Notas |
|---|---|---|
| `id` | INTEGER PK autoincremental | |
| `url` | TEXT UNIQUE | URL del repositorio remoto |
| `path` | TEXT | Carpeta local donde está clonado el repositorio. Admite null si aún no se ha clonado |
| `project_id` | INTEGER FK → `projects.id` | Proyecto al que pertenece. Obligatorio (impuesto con triggers, porque se añadió con `ALTER TABLE`) |
| `github_account_id` | INTEGER FK → `github_accounts.id` | Cuenta de GitHub con la que se sincroniza. Null: regla de organización o cuenta por defecto. Al borrar la cuenta pasa a null |

Las rutas en disco local van **siempre** asociadas al repositorio, nunca a `projects`, `epics`, `macros` ni `tasks`.

Un repositorio pertenece a **un único proyecto**: se crea desde ese proyecto y no se comparte. Las épicas y macros solo pueden usar repositorios de su proyecto. La migración `003_repos_belong_to_project.sql` añade `project_id` y elimina la antigua tabla de cruce `project_repos`.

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

| Campo | Tipo |
|---|---|
| `id` | INTEGER PK autoincremental |
| `name` | TEXT |
| `description` | TEXT |
| `priority` | INTEGER |

Valores iniciales. El nombre y la descripción se guardan en inglés en la base de datos y **no se traducen**: no pasan por i18n y se muestran tal cual en cualquier idioma. La columna *Significado* de esta tabla es solo una referencia en castellano.

| name | priority | Significado |
|---|---|---|
| Canceled | 0 | El trabajo o la propuesta se ha cancelado y no se desarrollará, al menos con los requisitos actuales |
| Done | 10 | Desplegado, entregado y validado. Se cierra como terminado |
| Testing | 12 | Desplegado y entregado al peticionario, pendiente de que confirme que hace lo pedido |
| Deploy Requested | 15 | Trabajo hecho. PR solicitado y pendiente del aprobador |
| Triage | 70 | Es una petición. No se ha iniciado ni se ha validado que se vaya a iniciar |
| Backlog | 79 | Se hará, pero faltan requisitos, estimar horas o proponer fecha |
| Paused | 80 | Pausado por decisión |
| Blocked | 89 | Otro desarrollo o la respuesta de terceros impide avanzar |
| In Progress | 99 | En curso |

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

- `closed_at` se rellena al pasar a *Done* o *Canceled*.
- Se vacía al pasar a cualquier otro estado (reapertura).
- Se aplica a todos los ítems que cambian por la propagación.

#### Reflejo en `tasks.md`

- Las tareas que cambian, de forma directa o por propagación, se actualizan en su `tasks.md`: *Done* se escribe como `[x]` y cualquier otro estado como `[ ]`.
- Un mismo cambio de estado genera **un solo commit** por repositorio y rama, aunque afecte a varias tareas.

### Ficheros de notas

- Cada ítem tiene un fichero Markdown en la carpeta de notas, llamado `<item_type>_<id>.md`; por ejemplo, `project_12.md`. Si no existe, se crea la primera vez que se abre.
- La carpeta de notas se configura en `settings.json`. Por defecto es `notes/`, junto al ejecutable.
- Si se renombra un ítem, su fichero de notas se mantiene asociado a él: el nombre del fichero usa el `id`, que no cambia.
- Como los ítems no se borran, sus notas tampoco.

#### Cambio de carpeta de notas

Si se cambia la carpeta y la antigua tiene notas, un mensaje ofrece tres opciones:

1. Importar todas las notas de la carpeta antigua.
2. Importar solo las notas de los ítems no cerrados (`closed_at` null).
3. No importar nada.

Las notas importadas se **mueven** (no se copian). Si en la carpeta nueva ya existe un fichero con el mismo nombre, se pregunta qué hacer con él.

### Fichero `tasks.md`

- Va **en el repositorio**: un `tasks.md` por rama, es decir, por macro (`macros.repo_id` → `repos.path`, en la rama `macros.branch`). **[P-12]**
- Ruta dentro del repositorio: `openspec/changes/<nombre_de_la_rama>/tasks.md`. Si la carpeta no existe, se crea junto con el fichero. En el nombre de la rama, cada `/` se sustituye por `_` (`feature/login` → `openspec/changes/feature_login/tasks.md`).
- Macro sin rama: por ahora no se hace nada (ni checkout ni `tasks.md`).
- La rama no se escribe a mano: se elige entre las ramas del repositorio asociado. Por eso una macro con rama siempre tiene `repo_id`.
- Repositorio sin `path`: la terminal se deshabilita y, como no hay carpeta local, tampoco hay checkout ni sincronización de `tasks.md`. Sus tareas existen solo en la base de datos.
- **Cambio de rama:** al entrar en una macro (o en cualquier ítem asociado a una rama), la app ejecuta `git checkout <branch>` en `repos.path`. Así el fichero se lee y se escribe siempre en la rama activa.
- Lo genera Faro al crear la rama. Esta aplicación no usa Faro, pero se asegura de que exista: si en la rama no hay `tasks.md`, lo crea y hace commit para guardarlo.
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


### Sincronización con GitHub

GitHub es la fuente de verdad principal (ver *Fuente de verdad*). La app lee GitHub y actualiza la base de datos.

- **Conexión:** con GitHub CLI (`gh api`) y las sesiones del usuario (`gh auth login`). La app no guarda tokens. Sin `gh`, la sincronización falla con el código `github_gh_not_found`.
- **Cuenta de cada repo:** la del repo (`repos.github_account_id`); si no tiene, la regla de su owner (`github_owner_rules`); si no, la cuenta por defecto. Sin ninguna, ese repo no se sincroniza y da el error `github_no_account`. El token de cada cuenta se pide una vez por sincronización (`gh auth token -u <login>`); si la cuenta no tiene sesión en `gh`, el error es `github_account_not_logged_in`. Las variables `GITHUB_TOKEN`/`GH_ENTERPRISE_TOKEN` del entorno se ignoran.
- **Errores:** cada línea es `owner/repo (login): mensaje`, así que se sabe qué cuenta falló. Si GitHub exige SAML SSO, el mensaje empieza por `github_saml_required`.
- **Repos:** solo los de `github.com` (`https://github.com/o/r(.git)`, `git@github.com:o/r.git`, `ssh://git@github.com/o/r.git`). El resto se ignora.
- **Cuándo:** al arrancar la app, cada `github.sync_interval_minutes` minutos (`settings.json`) y al pulsar el icono de GitHub de un proyecto en el sidebar (solo ese proyecto). Solo corre una sincronización a la vez; las demás esperan.
- **Cómo:** cada repo se lee de GitHub sin bloquear la base de datos y luego se aplica en una sola transacción. Si falla la lectura de un repo, ese repo no cambia y se sigue con los demás.
- **Ramas → macros:** cada rama de GitHub que no tenga macro (mismo `repo_id` y `branch`) se convierte en una macro del proyecto, sin épica, en *Triage*, con la rama como nombre. No se convierten la rama por defecto del repo ni `main`, `develop` y `master`.
- **Issues → tareas:** cada issue abierto que no tenga tarea se convierte en una tarea en *Triage*, con el título del issue como nombre:
  - Va a la macro de su rama: la rama vinculada al issue (*linked branch*) o la rama de un pull request que lo cierra, si esa rama tiene macro.
  - Si no hay vínculo en GitHub, va a la rama que lleva su número en el nombre: `<número>-…` o `<prefijo>/<número>-…` (`feat/109-registro-url` → issue #109). Si encajan varias, la primera en orden alfabético. El vínculo de GitHub tiene prioridad.
  - Si no tiene rama, va a la macro *Issues* del repo (`github_issues = 1`, sin rama), que se crea la primera vez que hace falta.
  - Los pull requests no son issues: no se importan. Los issues ya cerrados que Avalon no conoce tampoco.
- **Cambios en GitHub** (se aplica la propagación de estados):
  - Rama que desaparece: su macro pasa a *Done* si se fusionó un pull request suyo, o a *Canceled* si no. Solo afecta a macros cuya rama se vio en GitHub (`branch_on_github`), así que una rama solo local nunca cierra su macro.
  - Issue cerrado: su tarea pasa a *Done* si se completó, o a *Canceled* si es *not planned*, duplicado o ya no existe.
  - Issue reabierto: si su tarea estaba cerrada, vuelve a *Triage*.
  - Título cambiado: se actualiza el nombre de la tarea.
  - Issue que gana rama: si su tarea sigue en la macro *Issues*, se mueve a la macro de esa rama. Una tarea que está en otra macro (porque el usuario la movió o porque ya tenía rama) no se mueve: la ubicación manual se respeta.
- **Lo que no se toca:** los estados abiertos, épicas, fechas límite, etiquetas y notas son de Avalon. Una macro ya existente no cambia de nombre.
- Al terminar, el backend envía el evento `github-sync-finished` (con los errores por proyecto) y las vistas recargan sus ítems.

### Mover una macro

Una macro se puede mover a una épica de su mismo proyecto (arrastrándola en el ToDo, o creando una épica desde el popup de una macro sin épica). Se mueve con sus tareas.

- La macro pasa a tener `epic_id` y `project_id` a null. Moverla a una épica de otro proyecto da error (`item_move_other_project`).
- **Nuevo superior:** se recalcula hacia arriba como si la macro se acabase de crear allí. Una épica cuyo único hijo es la macro toma su estado.
- **Antiguo superior** (épica o proyecto): si todos los hijos que le quedan comparten estado, toma ese estado y lo propaga hacia arriba. Si no, o si se queda sin hijos, conserva su estado.
- Crear una épica para una macro es una sola transacción: se crea la épica en el proyecto de la macro y se mueve la macro dentro.

### Mover una tarea

Una tarea se puede mover a otra macro de su mismo proyecto, arrastrándola en el ToDo. Así se asocia un issue a una macro.

- Cambia `tasks.macro_id`. Moverla a una macro de otro proyecto da error (`item_move_other_project`).
- Una tarea que viene de un issue (`github_issue`) solo se mueve a una macro del mismo repositorio, porque la sincronización la busca por repositorio y número de issue. Si no, da error (`item_move_other_repo`).
- Los estados se recalculan igual que al mover una macro: la macro nueva como si la tarea se acabase de crear allí y la antigua como si hubiese perdido un hijo.

---



## Puntos pendientes de confirmar

- **[P-12]** Detalles de `tasks.md` sin definir:
  - Qué hacer si el checkout falla, por ejemplo porque hay cambios sin commit en la rama actual.
  - Dos macros del mismo repositorio comparten la carpeta: al cambiar de rama por una, cambia también lo que ve la terminal abierta de la otra.
  - Los dos primeros puntos (checkout fallido y carpeta compartida) dependen de cuánto se pueda interactuar con la consola (pendiente de investigar).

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
- **[P-11]** La terminal solo se abre desde épicas y macros, en la ruta de su repositorio (`epics.repo_id` / `macros.repo_id` → `repos.path`). `epics.repo_id` se añade en la migración 002. Sin repositorio con `path`, no se abre la terminal.
