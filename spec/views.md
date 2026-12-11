# Vistas y componentes

Fuente: `initial_prompt.md`. Modelo de datos: `spec/data-model.md`.

> Las marcas **[P-n]** señalan puntos pendientes de confirmar (ver `spec/data-model.md`).

## Reglas generales de la interfaz

- Stack: **Tauri** (ejecución), **TanStack Start** (vistas), **Tailwind** (estilos).
- Cada elemento tiene su propio componente.
- **i18n:** un único `src/i18n/i18n.json` organizado por componente.
  - Componente es cualquier elemento visible, por básico que sea: un botón, un label…
  - Cada componente tiene una sección `languages`, primero `en` y luego `es`, en variantes genéricas sin región.
  - `i18n.json` solo contiene los textos de la arquitectura de la aplicación (etiquetas, botones, menús, mensajes). Nada de lo que se trae de GitHub ni de lo que el usuario añade a mano va a `i18n.json`: nombres de ítems, estados, notas, ramas, issues y repos se guardan y se muestran tal como se importan o como los escribe el usuario, sin traducir.
  - El idioma por defecto es el inglés. Si falta un texto en el idioma activo, se muestra en inglés.
  - El idioma elegido se guarda en `settings.json`.
- **Estilos:** una única hoja global. Colores y fuentes siempre mediante variables de tema.
- **Espaciado:** todos los divs y secciones de estructura (columnas, paneles, barras, cabeceras, pies y contenedores de vistas) tienen `margin` y `padding` 0. Solo se añade espaciado donde se pida expresamente.
  - Excepciones pedidas: el panel de *Ajustes* (`settings-view__panel`) tiene un margen ligero en todos los lados, común a todos los ajustes; el menú de *Ajustes* (`settings-menu`), solo arriba.
- **Checkbox:** siempre con el componente reutilizable `CheckboxField`, nunca con `<input type="checkbox">` nativo. Se dibuja con los iconos Lucide `square` (sin marcar) y `square-check-big` (marcado); es un botón con `role="checkbox"` que se activa con clic, Espacio o Enter.
- **Temas:**
  - `_template.css` contiene todas las variables sin valores y nunca se carga en una vista.
  - Temas base: `Light` y `Dark`, con todas las variables de la plantilla y sus valores.
- **Separadores arrastrables:** solo se pueden arrastrar los separadores que se especifiquen expresamente. El resto son fijos (por ejemplo, el menú de Ajustes). Ver *Separador arrastrable* en el layout principal.

## Objetivo de la aplicación

Gestor de tareas que unifica proyectos, GitHub y un "ToDo" personal. También permite abrir sesiones de consola para lanzar asistentes de IA.

## Layout principal (`AppLayout`)

Un contenedor principal para los ajustes visuales globales, sin márgenes ni espacios. Arriba, la barra de título; debajo, dos columnas redimensionables:

1. **Sidebar** (izquierda): los menús.
2. **Contenedor de la vista principal** (derecha).

### Iconos

Se usan dos sets, importados icono a icono con `unplugin-icons` (`~icons/<set>/<icono>`), así que solo entran en el bundle los que se usan:

- **Codicons** (`codicon`): para el "chrome" de la app (barra de título, controles de ventana).
- **Lucide** (`lucide`): para el contenido. Su trazo se afina a 1.5 (por defecto es 2).

Los iconos toman el color del texto (`currentColor`), que sale de las variables del tema.

### Barra de título (`TitleBar`)

La ventana no usa el marco nativo (`decorations: false` en `tauri.conf.json`). En su lugar hay una barra fina (30 px) a todo el ancho, al estilo de VS Code:

- Izquierda: el logo de la app. Sin texto.
- Centro, solo en la vista de un proyecto: la **ubicación actual**, tipo `proyecto / épica / macro / tarea` con los nombres reales (el ítem seleccionado en el ToDo y sus superiores; sin selección, solo el proyecto). Las épicas, macros y tareas llevan su icono. Pulsar una parte selecciona ese nivel (el proyecto quita la selección). Si no cabe, cada nombre se corta con "…".
- Derecha, solo en la vista de un proyecto: dos botones (Codicons) que muestran u ocultan las columnas laterales de `main_view`. ToDo: `layout-sidebar-left` si está visible, `layout-sidebar-left-off` si está oculto. Explorador de archivos: `layout-sidebar-right` / `layout-sidebar-right-off`. El estado es el mismo para todos los proyectos y se guarda en `settings.json` (`layout.main_view`).
- Derecha: botones de minimizar, maximizar/restaurar y cerrar. Maximizar cambia a "restaurar" (icono y tooltip) cuando la ventana está maximizada. El hover de cerrar es rojo.
- Toda la barra arrastra la ventana, y el doble clic la maximiza o la restaura.
- Colores mediante variables de tema (`--theme-color-titlebar-*`). Tooltips en i18n.
- Permisos de ventana en `src-tauri/capabilities/default.json`.

### Separador arrastrable (`ResizeHandle`)

El borde entre el sidebar y la vista principal se arrastra con el ratón para cambiar el ancho del sidebar.

- Zona de agarre invisible de unos 6 px sobre el borde de 1 px. Al pasar por encima, el cursor cambia a `↔` y el borde se resalta con el color de acento.
- Mientras se arrastra se desactiva la selección de texto. El ancho se limita entre un mínimo y un máximo.
- Doble clic: vuelve al ancho por defecto. Con el foco en el separador, las flechas lo ajustan.
- El componente admite una variante vertical (cursor `↕`) para separar paneles apilados, pero solo se usará donde se especifique.
- **Se guarda en `settings.json`** (`layout.sidebar`): ancho actual (`width`), ancho por defecto (`default_width`), mínimo (`min_width`) y máximo (`max_width`). Valores iniciales: 240, 240, 180 y 480 px. El ancho se guarda al soltar el ratón.

## Sidebar

De arriba abajo:

El logo de la aplicación no va en el sidebar, sino en la barra de título.

1. **Menú "Home"**: con el icono `house-arrow-left` (Lucide) delante del texto. Abre la vista Home (`/`) y queda marcado mientras está abierta.
2. **Menú "Agenda"**: con el icono `coffee` (codicons) delante del texto. Abre la vista *Agenda* (ruta `/personal`). Se marca mientras está abierta.
3. **Listado de proyectos**: título *Projects* con el icono `pickaxe` (Lucide) delante. Cada proyecto es una entrada del menú, sin icono propio (solo los de GitHub/GitLab de la segunda línea si tiene repos), con un pequeño padding a la izquierda que la tabula respecto al título. El proyecto llamado "Personal" (sin distinguir mayúsculas ni espacios alrededor) sale siempre el primero; el resto, en su orden.
   - Va dentro de un div con scroll vertical si el contenido supera el alto.
   - El texto que no cabe en horizontal se corta con "…".
   - Cada proyecto ocupa dos líneas, alineadas a la izquierda y sin espaciado propio:
     1. El nombre del proyecto.
     2. Un icono por cada servicio en el que están sus repositorios (propios o usados), por URL: GitHub si alguno es de `github.com`; GitLab si alguno es de `gitlab.com` o de un host que empieza por `gitlab.` (servidor propio). Sin repositorios de esos servicios, la línea queda vacía.
     - **GitHub:** icono `github-alt` (codicons), en el color del texto.
        - Es un botón: al pulsarlo sincroniza ese proyecto con GitHub (ver *Sincronización con GitHub* en `spec/data-model.md`), sin abrir el proyecto.
        - Mientras sincroniza, parpadea. El tooltip dice si está sincronizando o por qué falló la última sincronización.
        - Su color indica el resultado de la última sincronización desde que se abrió la app: amarillento (`--theme-color-warning`) si aún no se ha sincronizado, verde (`--theme-color-success`) si fue bien y rojo (`--theme-color-danger`) si falló.
        - Si la última sincronización falló, El tooltip traduce los códigos de error: repo sin cuenta (`github_no_account`, indica dónde asignarla), cuenta sin sesión en `gh` (`github_account_not_logged_in`) y organización con SAML SSO (`github_saml_required`, explica cómo autorizar GitHub CLI).
     - **GitLab:** el logo de GitLab (`sources/gitlab-logo-600-rgb.svg`, componente `GitlabIcon`, en `currentColor`), detrás del de GitHub. Aún no hay sincronización con GitLab: no es un botón, va en `--theme-color-text-muted` y el tooltip lo dice.
   - **Menú contextual propio:** en el sidebar nunca sale el menú nativo del botón derecho. Cada entrada que lo necesite abre el suyo (`ContextMenu`), con el botón derecho o la tecla de menú contextual; se cierra con Escape, con un clic fuera, al hacer scroll o al cambiar el tamaño de la ventana.
     - Cada opción puede llevar un icono (Lucide) a la izquierda del texto.
     - Proyecto: **Refresh** (*Actualizar desde remoto*, icono `refresh-cw`) sincroniza el proyecto desde GitHub y actualiza el clon local de cada repo (fetch y avance rápido de la rama activa; ver data-model.md). Deshabilitado si no tiene repos o mientras sincroniza.
       Debajo, tras una línea separadora, una opción por cada repositorio del proyecto: *Abrir terminal en {repo}* (nombre del repo sin traducir), con el icono `terminal` de Codicons delante. Abre una terminal en la carpeta del repo, sin macro (ver *Bloqueo de repositorio* en data-model.md), y muestra la vista del proyecto. El color del icono dice si se puede:
       - **Verde** (`success`): activa, se puede abrir.
       - **Gris** (`text-muted`): deshabilitada, el repo ya tiene una terminal abierta.
       - **Rojo** (`danger`): deshabilitada, el repo no tiene carpeta local.
   - **Repositorios del proyecto abierto** (`ProjectRepoMenu`): al pulsar un proyecto se abre su vista, el ToDo muestra todos sus ítems, se selecciona el proyecto y, debajo de su entrada, se despliega la lista de sus repositorios (los mismos que en su menú contextual, propios y añadidos de otros proyectos). La lista se ve mientras el proyecto está abierto.
     - Cada repositorio (`ProjectRepoMenuItem`) es una línea con su nombre (sin traducir), sangrada bajo el proyecto, y delante el icono `terminal` de codicons con los mismos colores que en el menú contextual: verde si se puede abrir una terminal, gris si ya tiene una y rojo si no tiene carpeta local. A la derecha, el botón `add` de codicons (`RepoTerminalButton`) abre una terminal en su carpeta, sin macro, como la opción del menú contextual; pulsarlo no selecciona el repositorio. Deshabilitado si ya tiene terminal o no tiene carpeta local (el tooltip dice por qué).
     - Al pulsar un repositorio, el ToDo muestra solo sus ítems: sus macros con sus tareas, dentro de las épicas que las contienen (las épicas sin macros de ese repositorio no aparecen). Se selecciona la macro cuya rama es la activa en la carpeta del repositorio (la de su terminal); si ninguna la tiene, no se selecciona nada. Si el repositorio tiene terminal, se muestra en el minion. Sin ítems de ese repositorio, el ToDo muestra un aviso.
     - Mientras el ToDo muestra solo los ítems de un repositorio, se marca ese repositorio en lugar del proyecto. Pulsar de nuevo el proyecto vuelve a mostrar todos los ítems.
   - Al terminar una sincronización con GitHub, la vista del proyecto recarga sus ítems.
   - El backend guarda el resultado de la última sincronización de cada proyecto; al arrancar, el frontend se lo pide, porque la sincronización de arranque puede acabar antes de que la vista escuche sus eventos.
   - Al añadir o quitar repositorios de un proyecto, el listado se recarga.
4. **Terminales**: lista de las terminales en ejecución, para ver de un vistazo cuántas hay.
   - Título "Terminales" con el icono `terminal` de codicons delante y, a la derecha, un botón `add` (codicons) que abre una terminal en la carpeta del repositorio del ítem seleccionado en la vista de proyecto activa (ver *Panel inferior: terminal*). Las terminales de repositorios distintos se acumulan en la lista. Deshabilitado si ese repositorio ya tiene una terminal abierta (de esa macro o de otra: el tooltip dice cuál la tiene, ver *Bloqueo de repositorio* en `spec/data-model.md`), fuera de una vista de proyecto, sin macro seleccionada, sin repositorio o sin `path` (el tooltip dice por qué).
   - Cada terminal se llama como el final de la URL de su repositorio, sin `.git` (`https://github.com/org/avalon.git` → `avalon`). Si no se puede leer la URL, se usa el nombre de la carpeta.
   - Cada terminal ocupa dos líneas, alineadas a la izquierda y sin espacios propios:
     1. Su nombre, seguido del nombre de la macro que la abrió (la que tiene bloqueado el repositorio).
     2. El estado de Claude Code, si se está ejecutando en esa terminal, seguido de la rama activa (checked out) en la carpeta de la terminal. Si HEAD está separado, el aviso "HEAD separado". Sin texto de rama fuera de un repositorio git. La rama se relee cada pocos segundos y al volver el foco a la ventana, para reflejar los `checkout` hechos en la terminal.
   - **Estado de Claude Code** (icono de codicons en el color del texto; el tooltip lo dice con palabras):
     - `sparkle`: listo, sesión abierta sin petición todavía.
     - `loading`, girando: trabajando.
     - `bell-dot`: te espera (un permiso o una pregunta). Al escribir en la terminal vuelve a *trabajando*.
     - `check`: ha terminado la petición.
     - Sin icono: Claude Code no se está ejecutando (o ha salido).
   - **Cómo se sabe** (hooks de Claude Code):
     - Al arrancar, Avalon escribe `hooks/avalon-agent-state.ps1` en la carpeta de configuración de Claude Code (`CLAUDE_CONFIG_DIR` o `~/.claude`) y añade a su `settings.json`, una sola vez, los hooks `SessionStart`, `UserPromptSubmit`, `Notification`, `Stop` y `SessionEnd` que lo ejecutan. El resto del fichero no cambia; antes del primer cambio guarda una copia en `settings.json.avalon-backup`. Si `settings.json` no es JSON válido, no lo toca.
     - Cada terminal de Avalon arranca con `AVALON_TERMINAL_ID` (id de la sesión) y `AVALON_AGENT_DIR` (carpeta `agents`, junto al ejecutable). Fuera de las terminales de Avalon el script no hace nada.
     - El script escribe un fichero por evento en `agents`; Avalon lo lee, lo borra y pasa el estado a su terminal. Los eventos de subagentes se ignoran.
     - Limitación: si se interrumpe a Claude (Esc) no salta ningún hook, así que el estado sigue en *trabajando* hasta la siguiente petición.
   - Al pulsar una terminal se hace lo mismo que al pulsar su repositorio bajo su proyecto: se abre el proyecto, el ToDo muestra solo los ítems del repositorio, se selecciona la macro de la rama activa en la carpeta de la terminal y la terminal se muestra en el panel inferior del minion. Se marca la terminal que está en pantalla.
   - Ocupa como máximo el 40 % del alto del sidebar; si no cabe, hace scroll. Sin terminales, muestra un aviso. Si una terminal no se puede abrir, aparece un error bajo el título.
5. **Menú "Ajustes"**: fijo en la parte inferior, con el icono `settings-gear` (codicons) delante del texto y un padding vertical pedido en su contenedor (`sidebar__footer`). Abre la vista *Ajustes* (ruta `/settings`). Cada ajuste indica dónde se guarda: en `settings.json` o en la base de datos (ver `spec/data-model.md`).

El listado de proyectos se recarga cuando se crea o actualiza un proyecto (evento de ventana `avalon:projects-changed`).

## Ajustes (`SettingsView`)

Dos columnas:

- **Izquierda:** menú vertical, un `<ul>` con una entrada (`<li>`) por ajuste. Los diseños se aplicarán más adelante.
- **Derecha:** el ajuste seleccionado.

Orden del menú: *General*, *Commands*, *Theme*, *Accounts*, *Projects* y *Statuses*. Al abrir *Ajustes* se selecciona *General*.

Pulsar una entrada del menú, aunque ya esté activa, vuelve a montar su panel: se recargan los datos y se pierden los cambios sin guardar.

### Ajuste "Theme"

Tercera entrada del menú. Se guarda en `settings.json` (`theme`).

- Una miniatura por tema disponible (`Light` y `Dark`): un pequeño esquema de la app (sidebar, menú, texto, input y botón) pintado con los colores de ese tema. Al pulsarla se selecciona el tema; la seleccionada se marca con el color de acento. Los nombres de los temas se traducen con i18n.
- El tema elegido se aplica en el momento (atributo `data-theme` de `<html>`) y se guarda al cambiarlo.
- Si `settings.json` tiene un tema que no existe, se usa el tema por defecto, `Light`.

### Ajuste "General"

Primera entrada del menú y ajuste seleccionado al abrir *Ajustes*. Se guarda en `settings.json` (`general`). Cada opción se guarda al cambiarla.

- Check "Ocultar ramas principales (main, develop, master)" (`general.hide_main_branches`), marcado por defecto. Marcado, el desplegable de ramas del popup de macros no muestra `main`, `develop` ni `master` (sin distinguir mayúsculas), así que no se pueden elegir. Si el ítem ya tenía una de ellas, se conserva como opción para no perderla.

### Ajuste "Commands"

Segunda entrada del menú (*Comandos*). Se guarda en la base de datos (`commands`, `command_types`). Como en *Projects*: formulario arriba y catálogo debajo.

- **Formulario** (`CommandForm`): **tipo** (`CommandTypeSelect`, desplegable con los tipos de `command_types`; por defecto, el primero) **comando** (texto, obligatorio; se guarda sin espacios al principio ni al final) y **"Enviar inmediatamente"** (`CheckboxField`, sin marcar por defecto). Vacío, el botón es **"Crear"**; al crear, el formulario pasa a edición del comando guardado. En edición, **"Actualizar"**, **"Borrar"** (lo borra en el momento y vuelve al formulario vacío) y **"Nuevo comando"** (vuelve al formulario vacío).
- **Catálogo** (`CommandCatalog`): tabla con tipo y comando. El comando va en una línea, cortado con puntos suspensivos (tooltip con el texto completo). Sin comandos, un aviso. Pulsar un comando lo carga en el formulario.
- Tipos y comandos son datos de la base de datos: no se traducen.
- Se usan en el menú contextual de la terminal (ver *Panel inferior: terminal*): los de `consola` sin Claude Code en ejecución y los de `agente` con Claude Code en ejecución.

### Ajuste "Projects"

Quinta entrada del menú. Se guarda en la base de datos (`projects`, `repos`).

**Formulario** (arriba):

- **Nombre:** obligatorio. El botón de guardar está deshabilitado mientras esté vacío.
- **Slug:** se genera a partir del nombre mientras no se edite a mano. Es editable. Al guardar, el backend lo normaliza y lo hace único con `_2`, `_3`… Si se deja vacío, se genera del nombre.
- **Estado:** desplegable con todos los estados. Por defecto, `Triage`. Si el proyecto tiene épicas o macros, el desplegable está bloqueado y muestra un aviso: su estado solo cambia por propagación. El backend también lo impone e ignora el estado recibido. Al pasar a `Done`, `Published` o `Canceled` se rellena `closed_at`; con cualquier otro estado se vacía. La propagación a ítems inferiores se aplicará cuando existan épicas y macros.
- **Fecha límite:** opcional, vacía por defecto. Se guarda como Unix segundos a las 00:00 locales.
- **Repositorios:** el workspace del proyecto: sus repositorios propios (los creados desde él, su proyecto principal) y los añadidos desde otros proyectos (ver `project_repos` en `spec/data-model.md`).
  - Un proyecto nuevo no tiene repositorios: la sección muestra un aviso hasta que se pulsa "Crear".
  - Orden de la sección: formulario de repositorio (nuevo o edición), formulario de repositorio existente y, debajo, la **tabla de repositorios** (`ProjectRepoCatalog`). La tabla (o su aviso si está vacía) tiene encima el mismo margen que los formularios de repositorio (`mt-4`, pedido expresamente).
  - **Tabla de repositorios:** URL, ruta local, rol, cuenta de GitHub (solo repos de `github.com`: el login o "Automática") y origen (*Propio* u *Otro proyecto*). La URL y la ruta van en una línea, cortadas con puntos suspensivos (tooltip con el texto completo). Sin repositorios, un aviso. Al pulsar una fila, el formulario de repositorio pasa a **edición** (`EditRepoForm`) con sus datos.
  - **Edición de un repositorio** (`EditRepoForm`): la URL se muestra sin poder cambiarla; son editables la ruta, el **rol**, la **descripción** y la cuenta. "Actualizar repositorio" lo guarda en el momento, sin pulsar "Actualizar" del proyecto; Enter en sus campos hace lo mismo y nunca guarda el proyecto. "Nuevo repositorio" vuelve al formulario de repositorio nuevo. Los añadidos desde otro proyecto llevan un aviso atenuado: la ruta, el rol, la descripción y la cuenta se comparten con todos los proyectos que lo usan.
  - **Rol** (`RepoRoleSelect`): desplegable con *Sin indicar*, Frontend, API, Documentación, Arquitectura, Componentes UI, Tests y Otro.
  - **Descripción** (`TextAreaField`): texto libre de varias líneas; qué debe buscar Claude en ese repositorio cuando trabaje en otro del proyecto. Rol y descripción aparecen en el mapa del workspace (`WORKSPACE.md`).
  - Formulario de repositorio nuevo (URL + ruta). "Añadir repositorio" lo guarda en el momento, ya asociado al proyecto; no hace falta pulsar "Actualizar". Pulsar Enter en sus campos solo añade el repositorio, nunca guarda el proyecto. Una URL repetida (en cualquier proyecto) da error.
  - Formulario de **repositorio existente** (`AddExistingRepoForm`): desplegable con los repositorios de otros proyectos que este aún no usa, como `URL (proyecto)`. "Añadir repositorio existente" lo añade en el momento. Sin repositorios por añadir, el desplegable se deshabilita con un aviso. El repositorio se sigue sincronizando con GitHub en su proyecto principal.
  - **Ruta (`PathField`):** input de texto editable más el botón "Examinar…", que abre el selector de carpetas nativo y escribe el resultado en el input. Si se edita a mano, al perder el foco se comprueba que la carpeta existe. Si no existe, el borde se pone rojo, pero no se bloquea el guardado.
  - **Cuenta de GitHub** (solo repos de `github.com`): desplegable con las cuentas del ajuste *Accounts* más la opción "Automática" (regla de organización o cuenta por defecto). Al lado, el botón "Detectar": prueba las cuentas (primero la de por defecto) y elige la primera con acceso al repositorio; si ninguna tiene acceso, lo dice. La cuenta se guarda con "Actualizar repositorio", como las rutas.
  - En edición, los repositorios añadidos desde otro proyecto tienen el botón "Quitar del proyecto" (`UnlinkRepoButton`), que lo quita en el momento y vuelve al formulario de repositorio nuevo. Da error si alguna macro del proyecto usa el repositorio. Los repositorios propios no se pueden quitar.

Vacío, el botón es **"Crear"**. Al guardar, el formulario pasa a modo edición del proyecto guardado.

**Catálogo** (debajo): tabla con nombre, slug, estado, fecha límite y número de repositorios. Al pulsar una fila, el formulario se rellena con los datos actuales y el botón pasa a ser **"Actualizar"**.

### Ajuste "Statuses"

Sexta entrada del menú (*Estados*). Se guarda en la base de datos (`statuses`). Como en *Projects*: formulario arriba y catálogo debajo.

- **Formulario** (`StatusForm`): nombre, orden (`position`) y prioridad, que se ven pero no se pueden editar, y la descripción (`statuses.description`), el único campo editable. Sin estado elegido, todo está deshabilitado con un aviso. El botón **Update** (*Actualizar*) guarda la descripción (sin espacios al principio ni al final; puede quedar vacía) y solo se activa si ha cambiado.
- **Catálogo** (`StatusCatalog`): tabla con orden, nombre, prioridad y descripción, en el orden del ciclo de vida. Pulsar un estado lo carga en el formulario.
- Nombres y descripciones son datos de la base de datos: no se traducen.

### Ajuste "Accounts"

Cuarta entrada del menú (*Cuentas*). Cuentas de GitHub con las que se sincronizan los repositorios (solo `github.com`). Se guarda en la base de datos (`github_accounts`, `github_owner_rules`); cada cambio se guarda en el momento. Avalon solo guarda el login: los tokens se quedan en GitHub CLI (`gh`).

- **Lista de cuentas:** cada una muestra avatar, nombre, login, la marca "Por defecto" y su estado, que se comprueba al abrir el ajuste: funciona, token rechazado (401), sin el permiso `repo`, sin sesión en `gh` o error. Si la última sincronización con esa cuenta falló, el borde se pone rojo y se muestra el error.
  - Acciones: "Comprobar", "Usar por defecto" (si no lo es) y "Quitar". Al quitar una cuenta, sus repos pasan a "Automática" y se borran sus reglas.
- **Añadir cuenta:** desplegable con las cuentas con sesión en `gh` que aún no se han añadido (marca la activa y las de token no válido) y un nombre opcional (por defecto, el login).
  - "Iniciar sesión con gh…" abre una consola con `gh auth login --web` (solo Windows); al terminar, "Actualizar" recarga el desplegable.
  - La primera cuenta añadida pasa a ser la de por defecto.
- **Reglas por organización:** usuario u organización (como en la URL) → cuenta. Se puede cambiar la cuenta de una regla o quitarla, y añadir reglas nuevas.

## `main_view`

Se muestra en el contenedor derecho al pulsar un proyecto del menú. Tiene tres columnas, separadas por separadores arrastrables:

- Izquierda: componente **ToDo**. Se puede ocultar desde la barra de título.
- Centro: componente **minion**. Ocupa el espacio libre.
- Derecha: **explorador de archivos**. Se puede ocultar desde la barra de título.

Los anchos de las columnas laterales no se guardan (ToDo: 480 px, entre 240 y 960; explorador: 280 px, entre 180 y 600). Ocultar una columna no la destruye: conserva su estado.

**Persistencia:** la vista de cada proyecto no se destruye al cambiar de proyecto. Se queda en memoria para no cerrar su terminal.

## ToDo

Listado de las épicas, macros y tareas del proyecto.

- Cada ítem lleva anidados los ítems inferiores que tiene asociados.
- Cada ítem va en un marco ligeramente redondeado (`--theme-color-todo-item-border`). Entre ítems solo hay un ligero espacio vertical (`gap`), sin márgenes ni paddings añadidos.
- La sangría depende del **tipo**, no del anidamiento: épicas sin sangría, macros un nivel y tareas dos, tengan ítem superior o no (una macro sin épica va igual de sangrada que una dentro de una épica). Así, aun con todo plegado, la sangría muestra de un vistazo el alcance de cada ítem: cuanto más alto en la jerarquía, mayor alcance.
- Cada ítem ocupa dos líneas (tres las macros): en la primera, el botón de plegar/expandir, el tipo y el nombre. El tipo se muestra con su icono (`ItemTypeIcon`), sin texto, en el color del tipo: épicas en azul, macros en naranja y tareas en verde (`--theme-color-item-*`); el nombre traducido del tipo queda como tooltip (en las tareas, seguido del estado). Las tareas muestran su estado en el icono (`TaskStatusIcon`): en *Done*, *Published*, *Deploy Requested* y *Canceled* conservan `square-check-big` en verde; en *Blocked*, `square-dashed-x-corner` en rojo (`danger`); en *Paused*, `pause` en naranja (`--theme-color-item-paused`); en cualquier otro estado, `square` en gris (`text-muted`). Igual en el árbol y el calendario de la vista personal; en la segunda, a la izquierda el nombre de su repositorio si tiene uno (el mismo que muestra su terminal: final de la URL sin `.git` o, si no, el nombre de la carpeta; las tareas usan el de su macro; las épicas no tienen repositorio) y el estado alineado a la derecha.
- Tercera línea, solo en macros que tengan rama, issue o spec pendiente (las tareas comparten las de su macro y no la repiten), en texto atenuado y pequeño:
  - La rama, con el icono `git-branch` de codicons, y a su lado los assignees de su pull request abierto en GitHub (`@login`, en el color de acento).
  - El issue como `#N`, con el icono `issues` de codicons, y a su lado sus assignees en GitHub.
  - Si la spec de Faro del cambio está en `borrador` (pendiente de aprobar), el icono `report-question` de codicons a la derecha, en `--theme-color-warning`, con el tooltip *Spec pending approval*.
  - Tooltips: *Branch: <rama>*, *Issue #N*, *Assigned to: @a, @b*. Ramas, issues y logins son datos de GitHub: no se traducen. Si la rama es larga, se recorta con puntos suspensivos.
- Los ítems con hijos se pueden plegar y expandir.
- Al pulsar un ítem, queda seleccionado (también con Enter o Espacio). La selección es el **ítem en curso**: decide qué muestra el explorador de archivos, qué aparece en el centro de la barra de título y dónde se agregan los ítems nuevos. Sin selección, el ítem en curso es el proyecto. Plegar o expandir no selecciona.
- Pulsar el proyecto en el menú lateral o en la barra de título lo deja como ítem en curso (quita la selección del ToDo).
- Doble clic en un ítem (o F2 con el foco en él) abre su popup de edición.
- Botón derecho en un ítem (o la tecla de menú contextual) lo selecciona y abre su **menú contextual** (`TodoItemContextMenu`). Opciones:
  - **Abrir terminal** (`TodoItemTerminalItem`, solo en macros; icono `terminal` de codicons, `RepoTerminalIcon`): abre una terminal de la macro en la carpeta local de su repositorio y abre su proyecto para mostrarla (también desde *Personal*). Deshabilitada si el repositorio ya tiene una terminal abierta (bloqueo de repositorio, `spec/data-model.md`), icono en gris; si la macro no tiene repositorio o este no tiene carpeta local, icono en rojo. Habilitada, icono en verde.
  - **Crear cambio desde specs** (icono `lighthouse` de lucide): escribe en la terminal del repositorio de la macro `/faro:cambio <slug>` con su fichero de notas como specs (ver *Specs desde las notas* en `spec/data-model.md`) y muestra esa terminal (abre el proyecto de la terminal si no está en pantalla, p. ej. desde *Personal*). Solo habilitada en macros cuyo repositorio tenga una terminal abierta (la haya abierto cualquier macro) con Claude Code esperando órdenes (*idle* o *done*).

**Arrastrar elementos:** un elemento se arrastra con el ratón y se suelta sobre su nuevo superior del mismo proyecto:
- Una macro sobre una épica (se mueve con sus tareas).
- Una tarea sobre una macro.
- Las épicas no se arrastran (solo pueden colgar del proyecto). Las tareas no reciben elementos: son el final de la jerarquía.
- Solo se suelta sobre la fila de un superior válido en el que aún no esté. El elemento arrastrado se ve semitransparente y el destino se marca con el color de acento.
- Al soltar se guarda en el momento y el ToDo se recarga con el elemento seleccionado. Si falla, el error se muestra bajo la barra del ToDo.
- Los estados se recalculan como en `spec/data-model.md` (*Mover una macro* y *Mover una tarea*).
- Usa el drag and drop de HTML5, por lo que la ventana de Tauri tiene `dragDropEnabled: false` (si no, en Windows Tauri intercepta el arrastre). Esto desactiva soltar archivos del sistema en la ventana.

### Barra superior

Fija arriba mientras la lista hace scroll. Título a la izquierda y, a la derecha, tres botones solo con icono (Lucide; el texto va en el tooltip):

| Botón | Icono | Habilitado si el ítem en curso es |
| --- | --- | --- |
| Agregar épica | `gem` | el proyecto |
| Agregar macro | `boxes` | el proyecto o una épica |
| Agregar tarea | `square-check-big` | una macro |

Cada botón abre el popup en modo creación; el ítem nuevo se asocia al ítem en curso. Las tareas no admiten ítems inferiores, así que con una tarea seleccionada los tres están deshabilitados.

## Explorador de archivos

Columna derecha de `main_view`. Muestra los archivos de la carpeta local del repositorio del ítem seleccionado en el ToDo (`repos.path`). Una tarea usa el repositorio de su macro.

- Sin ítem seleccionado, con una épica (no tiene repositorio: agrupa macros de varios), sin repositorio o con un repositorio sin `path`, muestra un aviso.
- Carpetas primero y después archivos, ordenados por nombre sin distinguir mayúsculas. `.git` no se muestra.
- Las carpetas se pliegan y expanden. Su contenido se lee al expandirlas, un nivel cada vez.
- **Iconos:** set completo de *Catppuccin Icons* (`@iconify-json/catppuccin`, MIT), con las mismas asociaciones que su tema de VS Code: por nombre de archivo (`package.json`), por extensión (la más larga primero: `d.ts` antes que `ts`) y por nombre de carpeta (`src`, `docs`…, abierta o cerrada). Sin coincidencia, icono genérico de archivo o carpeta. El mapa se genera con `scripts/generate-file-icon-map.mjs` desde el repositorio oficial; su licencia está en `src/lib/file-icons/LICENSE`.
- **Refresco automático:** la carpeta del repositorio se vigila de forma recursiva (crate `notify`). Al crear, borrar o renombrar entradas, también desde fuera de la app, las carpetas abiertas afectadas vuelven a leer su contenido. Los cambios se agrupan por ráfagas y se ignoran las ediciones de contenido y lo que pasa dentro de `.git`.
- Pulsar un archivo no hace nada de momento.


### Popup de edición

Popup modal para crear o editar épicas, macros y tareas (los proyectos se editan en *Ajustes*). Se abre con **doble clic** o F2 en un ítem del ToDo (edición) y con los botones de la barra superior del ToDo (creación). Escape o "Cancelar" lo cierran sin guardar; pulsar fuera no lo cierra. Permite editar:

- El nombre y el slug (el slug sigue al nombre hasta que se edita a mano).
- El estado, con un desplegable de la tabla `statuses`. Al crear, "Triage".
- La fecha límite.
- **Solo macros:** el repositorio, elegido solo entre los del proyecto (`repos.project_id`, en *Ajustes > Projects*). El backend rechaza un repositorio de otro proyecto. Al crear, si el proyecto tiene uno solo, se propone ese. Las épicas no tienen repositorio: agrupan macros de varios repositorios.
- **Solo macros:** la rama, elegida en un desplegable con las ramas locales y remotas del repositorio (se listan con git en su carpeta local; las solo remotas se marcan). Si está activo *Ajustes > General > Ocultar ramas principales*, no aparecen `main`, `develop` ni `master`. Sin repositorio o sin carpeta local, el desplegable está deshabilitado. Cambiar de repositorio vacía la rama. El issue es texto libre. Si al guardar la rama elegida ya pertenece a otra macro del mismo repositorio (p. ej. creada por la sincronización), la macro editada se fusiona en esa otra (tareas y notas incluidas), se borra y queda seleccionada la otra (ver *Vincular rama e issue a una macro* en data-model.md).
- Las tareas no tienen repositorio, rama ni issue propios: usan los de su macro.
- **Épica de una macro** (al editar una macro): se muestra su épica, de solo lectura. Si no tiene, aparece "Sin épica" y el botón "Crear épica", que abre un segundo popup encima para crear la épica:
  - La épica nueva parte del estado de la macro.
  - Al crearla, la macro queda dentro de ella en el momento (una sola transacción), sin pulsar "Actualizar". El popup de la macro sigue abierto con sus cambios sin guardar, y ya muestra la épica. El ToDo se recarga.

**Pendiente:** crear una tarea a mano la añadirá también al `tasks.md` de la rama de su macro (ver `spec/data-model.md`). De momento no se sincroniza.

Al cambiar el estado se aplica la propagación descrita en `spec/data-model.md`: hacia abajo a todos los ítems inferiores, y hacia arriba por estado común de los hermanos o por `priority`. Si el ítem tiene ítems inferiores, antes de guardar se muestra un mensaje de confirmación, que será su propio componente con los textos en i18n.

## Agenda (`PersonalView`)

Se abre con el menú *Agenda* del sidebar (ruta `/personal`). Es un clon de la vista de proyecto con los ítems de **todos** los proyectos, en tres columnas separadas por separadores arrastrables (anchos no guardados: árbol 360 px, entre 240 y 960; calendario 560 px, entre 360 y 1200):

- **Izquierda: árbol** (`PersonalTree`). Proyecto → épica → macro → tarea, en el orden del sidebar. Cada nivel se sangra bajo su superior. Una sola línea por ítem, sin marco: botón de plegar/expandir, icono del tipo, nombre y, a la derecha, la fecha límite (fecha corta en el idioma de la interfaz; tooltip *Deadline: <fecha>*). Los proyectos son solo raíces: un clic los pliega o expande; no se seleccionan ni se editan aquí.
- **Centro: minion** (`PersonalMinion`). Solo la pestaña "Notes" del ítem seleccionado (el mismo fichero que en su proyecto). Sin selección, vacío. No hay terminal.
- **Derecha: calendario** (`PersonalCalendar`). Un mes, en semanas completas de lunes a domingo; abre en el mes actual. Barra superior con el mes y tres botones de icono (Lucide `chevron-left`, `calendar-check`, `chevron-right`: mes anterior, actual y siguiente). Cada día muestra una tarjeta por épica, macro o tarea cuya fecha límite cae ese día (icono del tipo y nombre; tooltip *proyecto · nombre*). Los días de otros meses van atenuados y el de hoy, marcado con el color de acento.

En el árbol y en el calendario, igual que en el ToDo:

- Clic (o Enter/Espacio) selecciona el ítem en las dos columnas y muestra sus notas.
- Doble clic (o F2) abre su popup de edición. Al guardar, la vista se recarga.
- Botón derecho (o la tecla de menú contextual) lo selecciona y abre `TodoItemContextMenu`, con las mismas opciones y restricciones: *Abrir terminal* en macros, *Crear cambio desde specs* solo en macros con repositorio cuya terminal esté abierta y con Claude Code esperando órdenes. Al usarlo se abre el proyecto de esa terminal para mostrarla.

Los ítems se recargan al abrir la vista, al guardar un ítem y cuando cambian ítems o proyectos fuera de ella (`avalon:items-changed`, `avalon:projects-changed`).

## minion

Dos paneles apilados en vertical, separados por una barra que se arrastra para cambiar la altura.

### Panel superior: pestañas

- La primera pestaña, **"Notes"**, existe siempre.
- Al entrar por primera vez, busca en la carpeta de notas configurada (por defecto, `notes/` junto al ejecutable) el fichero `<item_type>_<id>.md`. Si no existe, lo crea.
- Al pulsar un proyecto, se abre el fichero `project_<id>`.
- **Implementado de momento para épicas, macros y tareas:** al seleccionar una aparecen las pestañas, con "Notes" (`epic_<id>.md`, `macro_<id>.md` o `task_<id>.md`). "Specs" solo aparece en macros; las notas de épicas y tareas nunca se pasan a Faro como specs. Sin selección (proyecto), el minion está vacío.
- "Notes" es un editor de texto plano (Markdown sin vista previa). Se guarda solo al dejar de escribir, al perder el foco y al cambiar de ítem.
- La segunda pestaña, **"Specs"**, muestra (solo lectura) las specs de Faro de la macro, leídas de GitHub (ver *Integración con Faro* en `data-model.md`):
  - Arriba, la rama de la que se han leído (`Read from <rama>`).
  - Un bloque por cambio de Faro: su slug y, si está archivado, la etiqueta *Archived*. Si no está archivado, debajo del título van sus acciones de Faro (ver *Acciones de Faro en la terminal* en `data-model.md`): **Review spec** (*Revisar spec*), **Approve** (*Aprobar*, solo con la proposal en `borrador`) y **Apply** (*Aplicar*, solo `aprobada`). Se deshabilitan si la macro no tiene repositorio, si su repositorio no tiene terminal o la tiene otra macro, si no hay Claude Code en ella o si está ocupado; una línea atenuada dice por qué. Dentro, sus ficheros `.md` en este orden: `proposal.md`, `design.md`, las specs delta (`specs/<capacidad>/spec.md`, alfabético), `tasks.md`, el resto y, al final, el ADR del `proposal.md` (`decisions/<fichero>`).
  - Cada fichero muestra su ruta, su frontmatter como texto plano atenuado y el cuerpo renderizado como Markdown (GFM: tablas, listas de tareas). El HTML que traiga el fichero no se renderiza.
  - Se lee al abrir la pestaña o cambiar de macro, sin caché. Mientras, *Loading specs from GitHub…*. Errores traducidos: macro sin repositorio de GitHub, repositorio sin Faro, sin cuenta de GitHub, `gh` no instalado; cualquier otro error se muestra tal cual. Sin cambios de Faro para la macro: *This macro has no Faro specs yet*.
  - Al cambiar de macro se mantiene la pestaña elegida. Al pasar a una épica o tarea se muestra "Notes", y al volver a una macro se recupera "Specs" si era la elegida.
  - Los bloques de código, el código en línea y el frontmatter usan `--theme-color-code-bg`. Los márgenes del Markdown son de texto (párrafos, listas, títulos); los contenedores no tienen margin ni padding.
- Las terminales no se abren desde el minion, sino desde la lista *Terminales* del sidebar.

### Panel inferior: terminal

- Emulador de consola.
- **Solo se abre desde macros.** Los proyectos, las épicas y las tareas nunca abren terminal.
- Se abre en la ruta local del repositorio de la macro (`macros.repo_id` → `repos.path`).
- Si la macro no tiene repositorio, no se abre la terminal. Si su repositorio no tiene `path`, la terminal aparece deshabilitada.
- Sigue viva mientras la vista del proyecto esté en memoria (ver *Persistencia*).
- Shell: PowerShell (`powershell.exe`). Emulador: xterm.js, con los colores del tema (`--theme-color-terminal-*`).
- Se abre con el botón `add` de *Terminales* en el sidebar y pertenece al proyecto desde el que se abrió: se muestra en el minion de ese proyecto.
- **Una terminal por repositorio, de una macro:** cada terminal está asociada a un repositorio y a la macro que la abrió, que bloquea el repositorio hasta que se cierra (ver *Bloqueo de repositorio* en `spec/data-model.md`). Con varios repositorios se puede abrir una terminal en cada uno. Al seleccionar una macro, se muestra la terminal de su repositorio si existe; si no, el panel sigue mostrando la última. Las demás siguen vivas, ocultas.
- Si el shell termina (p. ej. `exit`), la terminal se cierra, desaparece de la lista del sidebar y el botón `add` vuelve a abrir una nueva.
- El alto se ajusta con el separador y no se guarda (280 px, entre 100 y 900).
- **Menú contextual** (`TerminalContextMenu`): el botón derecho (o la tecla de menú contextual) sobre la terminal abre el menú propio en lugar del nativo. Tres secciones separadas por una línea (`ContextMenuSeparator`):
  1. **claude** (icono `sparkles` de lucide, en el naranja de Claude, `--theme-color-claude`): escribe en la terminal la línea que arranca Claude Code con el workspace del proyecto (ver *Lanzar Claude con el workspace* en `spec/data-model.md`): los demás repositorios del proyecto, solo de consulta. Solo habilitada si Claude Code no se está ejecutando en esa terminal. Si no se puede preparar (el repositorio no es del proyecto o no tiene carpeta local), el motivo aparece en la terminal, en amarillo, sin enviarse al shell.
  2. Comandos guardados en *Ajustes > Commands* (icono `square-slash`), escritos tal cual (sin traducir) y leídos al abrir el menú. Si Claude Code no se está ejecutando en esa terminal, los de tipo `consola`; si se está ejecutando, los de tipo `agente`, habilitados solo con Claude Code esperando órdenes (*idle* o *done*). Sin comandos de ese tipo, la sección y su separador no aparecen. Si el comando tiene marcado *Enviar inmediatamente*, se escribe y se pulsa Enter; si no, solo se escribe en la terminal y espera a que el usuario lo complete o lo envíe.
  3. **Copiar** (icono `copy`): copia el texto seleccionado al abrir el menú; deshabilitada sin selección. **Pegar** (icono `clipboard-paste`): pega el portapapeles como si se escribiera.
  Al cerrarse el menú, el foco vuelve a la terminal.
- **Barra superior** (`TerminalHeader`), a todo el ancho del panel, de la terminal mostrada: el icono `terminal` (codicons), el icono `github-alt` y el nombre del repositorio (el mismo que en el sidebar), y el icono `git-branch` con la rama activa en su carpeta ("HEAD separado" si está separado; nada fuera de un repositorio git). La rama se relee cada pocos segundos y al volver el foco, como en el sidebar. Texto pequeño y atenuado; los nombres que no caben se cortan con "…". Sin margin ni padding.
  - Al final de la barra, a la derecha, dos botones (codicons):
    - **Maximizar** (`screen-full`): oculta la columna ToDo y da a la terminal el alto máximo que le daría el separador arrastrándolo a mano (todo el alto de la columna, hasta el máximo del separador). Maximizada, el icono pasa a `screen-normal` y al pulsarlo vuelven el ToDo y el alto que tenía. No se guarda; si el panel se cierra, se restaura sola.
    - **Cerrar** (`close`): pide confirmación en un popup modal (`TerminalCloseConfirm`). Si se confirma, se termina la sesión de la terminal (su shell y lo que corre en ella, también Claude Code) y se libera el bloqueo del repositorio. Cancelar o Escape no cambian nada.

## Vista Home

Dashboard (`HomeView`, ruta `/`). De momento, una línea (`CardRow`: tarjetas en horizontal, una al lado de otra) con tres tarjetas `CardCount`: total de proyectos (icono `pickaxe`), de épicas (`gem`, color de épica) y de macros (`boxes`, color de macro), cerradas incluidas. Se leen al abrir la vista.

`CardCount` es una tarjeta con borde fino y un ligero padding interior, sin márgenes exteriores. Recibe icono, nombre, color del icono y el nombre, valor y color del valor. Primera línea: icono y nombre, del mismo tamaño; segunda línea: el valor alineado a la derecha, más grande y en negrita. Todos los tamaños y colores son variables CSS (`--card-count-*`, `--card-row-gap`) en la hoja global.
