---
title: ARGVUS TODO
description: Un gestor de tareas local para el escritorio Linux, en una ventana o en la terminal.
---

# ARGVUS TODO

ARGVUS TODO guarda tus proyectos, secciones y tareas en tu equipo. Tiene una ventana (GTK 4) y una interfaz de terminal (Ratatui), y ambas muestran los mismos datos. No se envía nada a ningún servidor.

ARGVUS TODO es un proyecto independiente. Funciona sin el escritorio ARGVUS. Cuando el paquete `argvus` está instalado, `argvus todo` también lo ejecuta.

```bash
argvus-todo                 # ventana, o la interfaz de terminal cuando no hay pantalla disponible
argvus-todo --gui           # ventana
argvus-todo --tui           # interfaz de terminal
argvus-todo quick-add       # superposición pequeña para añadir una tarea
```

## Organización

Tu trabajo se organiza en tres niveles:

- **Proyecto**: el grupo más grande, por ejemplo "Casa" o "Web".
- **Sección**: una lista dentro de un proyecto, por ejemplo "Siguientes" o "En espera".
- **Tarea**: un elemento con título (hasta 500 caracteres) y descripción opcional (hasta 10000 caracteres, con saltos de línea permitidos).

Los nombres de proyectos y secciones tienen hasta 120 caracteres. Los títulos y nombres se recortan, no pueden estar vacíos y no pueden contener caracteres de control. Las descripciones también se recortan, y una descripción vacía se elimina.

## Completar y eliminar

**Completar** una tarea es reversible. Una tarea completada pasa al área **Completadas (n)** al final de su sección. Conserva su posición original, así que al restaurarla vuelve a su lugar. Pulsa **Espacio** (o usa el menú de la tarea) para completarla o restaurarla. El área de completadas se puede expandir o contraer. Los Ajustes deciden si empieza expandida.

**Eliminar** es permanente y es distinto de completar. ARGVUS TODO siempre pide confirmación y deja **Cancelar** con el foco. Eliminar un proyecto elimina también sus secciones y tareas. Eliminar una sección elimina también sus tareas. La confirmación muestra cuántas secciones y tareas se van a quitar.

## Buscar

Pulsa **/** en la ventana o en la interfaz de terminal para ir a la barra de búsqueda sobre las secciones. Filtra las secciones y tareas del proyecto abierto mientras escribes; no busca en otros proyectos.

- No importan las mayúsculas ni los acentos: `secao` encuentra «Seção». Basta con una parte de la palabra. Con varias palabras, todas deben encontrarse, en cualquier orden, cada una en el nombre de la sección, el título de la tarea o la descripción de la tarea.
- Una sección encontrada por su nombre muestra todas sus tareas. Si no, solo se muestran las tareas que coinciden, bajo su sección. Las tareas completadas y las de secciones contraídas también se encuentran; el estado de contraído guardado no cambia. Los contadores y el progreso siguen mostrando los totales del proyecto.
- **Intro** o **Abajo** lleva a los resultados, y **Esc** borra la búsqueda. Pulsar **/** de nuevo selecciona el texto, así que al escribir se reemplaza.
- Durante una búsqueda, completar, editar y eliminar funcionan como siempre; contraer secciones y mover elementos están desactivados. Crear un proyecto, una sección o una tarea termina la búsqueda. Cambiar de proyecto conserva el texto y busca en el nuevo proyecto.
- La barra de búsqueda no se muestra si el proyecto no tiene secciones.

## Ventana

La ventana se abre a `1380 × 840`, el tamaño del Centro de Control de ARGVUS; en ARGVUS flota, centrada en la pantalla. La ventana tiene una barra lateral con la lista **Proyectos**, que muestra el número de tareas pendientes de cada proyecto, y las entradas **Nuevo proyecto** (p), **Copias de seguridad y exportación** (b) y **Ajustes** (,). El tablero de la derecha empieza con el nombre y el resumen (tareas pendientes, completadas y totales) del proyecto seleccionado. Cada sección muestra su nombre con sus contadores de pendientes y completadas. El **+** de la cabecera de una sección añade una tarea a esa sección (**n** hace lo mismo en la sección actual). El lápiz junto al **+** renombra la sección (igual que **e** o **F2**). El tablero también muestra las áreas de completadas y **Añadir sección**.

Haz clic en cualquier parte de una cabecera de sección, o pulsa Intro sobre la cabecera seleccionada, para contraer o expandir la sección. La flecha del inicio solo muestra el estado: apunta hacia abajo cuando la sección está expandida y hacia el lado cuando está contraída, y gira brevemente al cambiar. El menú de acciones de la sección sigue ofreciendo **Contraer sección** o **Expandir sección**. Una sección contraída muestra solo su cabecera; sus tareas, su fila **Añadir tarea** y su área de completadas quedan ocultas. El botón **Contraer todo** o **Expandir todo** de la cabecera del proyecto hace lo mismo con todas las secciones del proyecto (Mayús+C): si alguna sección está expandida, se contraen todas; si todas están contraídas, se expanden todas. El estado se guarda en la base de datos, así que la interfaz de terminal y la ventana muestran el mismo estado.

Atajos de teclado en la ventana, cuando ningún campo de texto tiene el foco:

| Tecla | Acción |
|---|---|
| Izquierda / Derecha | Moverse entre la barra lateral y el tablero |
| Arriba / Abajo | Mover la selección |
| / | Ir a la barra de búsqueda |
| Espacio | Completar o restaurar la tarea seleccionada |
| n | Nueva tarea (en el tablero) o nuevo proyecto (en la barra lateral) |
| s | Nueva sección |
| p | Nuevo proyecto |
| e, E o F2 | Editar el elemento seleccionado |
| d o Supr | Eliminar el elemento seleccionado (tras confirmar) |
| Alt + Arriba / Abajo | Mover el elemento seleccionado hacia arriba o hacia abajo |
| b | Copias de seguridad y exportación |
| Coma | Ajustes |
| c | Contraer o expandir la sección de la fila seleccionada |
| Mayús + C | Contraer o expandir todas las secciones del proyecto (decide la tecla Mayús, no Bloq Mayús) |
| Esc | Primero borra una búsqueda activa; si no, volver, o cerrar la ventana desde la barra lateral |

En el editor, Tab pasa al siguiente campo, **Ctrl+S** o **Ctrl+Intro** guarda, y Esc cancela. **Ctrl+P** alterna entre las pestañas **Escribir** y **Vista previa** de la descripción de una tarea. En la página de copias de seguridad, **c** crea una copia y **x** exporta JSON.

ARGVUS TODO comprueba la base de datos cada segundo. Cuando una tarea cambia en la interfaz de terminal o en la línea de órdenes, la ventana se actualiza sola.

Bajo el título de cada tarea, el tablero muestra la descripción con formato Markdown, hasta cuatro líneas; el texto completo está en la sugerencia. La descripción tiene dos pestañas, **Escribir** y **Vista previa**, junto a la etiqueta Descripción; se muestran una a una a todo el ancho. El editor se abre en **Escribir**, que contiene el campo de texto con una línea que lista la sintaxis de Markdown debajo. **Vista previa** muestra el texto con formato. Admite: encabezados, **negrita**, *cursiva*, ~~tachado~~, `código en línea`, bloques de código, listas con viñetas, numeradas y anidadas, listas de tareas `[x]`, citas, reglas horizontales y enlaces. Solo los enlaces `http`, `https` y `mailto` son clicables; el HTML sin procesar se muestra como texto. La descripción se guarda tal como la escribiste.

Las teclas muertas y la tecla Compose crean letras acentuadas en los campos de texto de la ventana y en la superposición de añadir rápido (por ejemplo, ´ seguida de a da á), incluso sin método de entrada. La interfaz de terminal también las acepta, incluso al abrirla desde el lanzador (requiere el paquete `argvus` actualizado).

## Añadir rápido

`argvus-todo quick-add` abre una superposición pequeña para añadir una tarea. Escribe el título, elige la sección en la lista filtrable (mostrada como "Proyecto › Sección") y pulsa Intro. La superposición se cierra tras añadir. Arriba y Abajo eligen una sección, Tab pasa al siguiente campo, y Esc cierra la superposición. La entrada de escritorio también tiene la acción **Añadir rápido**. En un compositor Wayland con soporte de layer-shell aparece como superposición; si no, es una ventana normal pequeña.

## Interfaz de terminal

Ábrela con `argvus-todo --tui`. El tamaño mínimo es de 60 columnas por 18 filas.

Las secciones muestran ▾ cuando están expandidas y ▸ cuando están contraídas. `c` contrae o expande la sección de la fila seleccionada, `Shift+C` hace lo mismo con todas las secciones del proyecto, y Intro sobre la cabecera de una sección también la contrae o expande; una sección contraída muestra solo su cabecera. `e` o F2 sobre la cabecera de una sección le cambia el nombre. El tablero muestra en cada sección los recuentos de tareas pendientes y completadas, y bajo el título de cada tarea la primera línea de su descripción, sin marcas de Markdown. Fuera del editor de tareas, la interfaz de terminal no captura el ratón: en todas las demás páginas el terminal conserva su puntero, su selección, su copia y el pegado con el botón derecho, y la interfaz no tiene controles con ratón en ellas.

`v` sobre una tarea abre su descripción con formato en una ventana emergente de solo lectura; si la tarea no tiene descripción, aparece el aviso «Esta tarea no tiene descripción.». En la ventana, ↑↓ / j k, RePág / AvPág e Inicio / Fin desplazan el contenido, Intro abre el editor de la tarea, y Esc, q o v la cierran.

Intro sobre una tarea abre el editor de tareas, una página con el campo Título y el campo Descripción. La descripción tiene dos pestañas, **Escribir** (el texto) y **Vista previa** (el Markdown con formato), y debajo se muestra la línea con la sintaxis de Markdown. `n` en el tablero y la fila de añadir tarea abren la misma página vacía. Tab pasa del título a la descripción, Ctrl+P alterna entre Escribir y Vista previa, y en la vista previa ↑↓ / j k, RePág / AvPág e Inicio / Fin desplazan. Ctrl+S guarda, Intro en el título también guarda, y Esc cancela. El título es obligatorio: guardar sin él muestra un error y la página sigue abierta.

El editor de tareas ocupa todo el ancho y sus campos no tienen bordes laterales, así que una selección copia solo el texto, sin bordes, márgenes ni espacios finales. En el editor de tareas, arrastrar con el botón izquierdo selecciona solo dentro del título o de la descripción (Escribir o Vista previa), nunca el resto de la página, e incluye los dos caracteres de los extremos. Al soltar el botón se copia la selección una vez y la línea de estado muestra «Copiado al portapapeles»; un clic solo coloca el teclado y el cursor allí y no copia nada. En Escribir y en el título, la selección con ratón es la misma que Mayús con las flechas: escribir la reemplaza, Retroceso o Supr la borran, y Ctrl+C la copia. Un párrafo largo que se parte en pantalla se copia sin saltos de línea adicionales. En Vista previa, la selección se copia tal como se ve, una línea por fila de pantalla y sin marcas de Markdown. Mantener el arrastre en la primera o la última fila de la descripción, o fuera de la caja, desplaza el texto una fila cada vez y amplía la selección, hasta el inicio o el final del texto. La rueda del ratón desplaza la descripción tres filas cada vez y, durante un arrastre, también amplía la selección; el cursor se queda donde estaba, y la siguiente tecla devuelve la vista hasta él. El botón derecho pega el portapapeles en el campo en uso, como Ctrl+V. Mantener Mayús mientras se usa el ratón devuelve el ratón al terminal: su propia selección toma filas enteras de la pantalla (doble clic selecciona una palabra, y el botón central también funciona), y el texto copiado así recibe un salto de línea al final de cada fila partida; para copiarlo exacto, selecciona con Mayús y las flechas (o Ctrl+A) y pulsa Ctrl+C. En el campo de descripción (pestaña **Escribir**), ↑ y ↓ se mueven por las filas tal como se ven en pantalla, incluidas las filas de un párrafo largo que se parte al ancho de la caja, y mantienen la columna; en la primera fila ↑ va al inicio del texto y en la última ↓ va al final. Inicio y Fin van al inicio y al final de la línea, y **Ctrl+Inicio** y **Ctrl+Fin** al inicio y al final del texto. Mayús con las flechas, Inicio o Fin selecciona texto en el título y en la descripción, y **Ctrl+A** selecciona todo el campo. Escribir o pegar reemplaza la selección, y Retroceso o Supr la borra. **Ctrl+Z** deshace el último cambio en el título o la descripción, una palabra o una serie de borrados a la vez (hasta 100 pasos por campo), y **Ctrl+Y** lo rehace. **Ctrl+C** copia la selección, o todo el campo si no hay selección (en Vista previa, la descripción tal como está escrita, con su Markdown), y la línea de estado muestra «Copiado al portapapeles». **Ctrl+V** pega el portapapeles en el título, la descripción y las ventanas de renombrar; en Wayland se lee con `wl-paste` (paquete `wl-clipboard`), y si no se puede leer, la línea de estado indica pegar con **Ctrl+Mayús+V**, el pegado del propio terminal. En Wayland se copia con `wl-copy` (mismo paquete); si no, con la secuencia de escape del portapapeles del terminal (OSC 52). En el terminal de ARGVUS (kitty), el texto que el terminal selecciona con el ratón se copia automáticamente, y **Ctrl+Mayús+C** también copia.

| Tecla | Acción |
|---|---|
| Arriba / Abajo, j / k | Mover la selección |
| / | Ir a la barra de búsqueda |
| Inicio / Fin | Ir a la primera o a la última fila |
| Tab, Izquierda / Derecha | Cambiar entre la lista de proyectos y el tablero |
| Intro | Abrir un proyecto; sobre la cabecera de una sección, contraerla o expandirla; sobre una tarea, abrir el editor de tareas |
| Espacio | Completar o restaurar la tarea seleccionada |
| n | Nueva tarea (en el tablero) o nuevo proyecto (en la lista de proyectos) |
| s | Nueva sección |
| p | Nuevo proyecto |
| e o F2 | Renombrar el proyecto o la sección |
| v | Ver la descripción con formato (ventana: ↑↓ / j k desplazan, RePág / AvPág, Inicio / Fin; Intro edita, Esc, q o v cierra) |
| c | Contraer o expandir la sección de la fila seleccionada |
| Shift+C | Contraer o expandir todas las secciones del proyecto |
| d o Supr | Eliminar el elemento seleccionado (tras confirmar) |
| K / J o Alt + Arriba / Abajo | Mover el elemento seleccionado hacia arriba o hacia abajo |
| b | Copias de seguridad (c crea una copia, x exporta JSON) |
| Coma | Ajustes |
| ? | Ayuda |
| Esc | Primero borra una búsqueda activa; si no, volver, o salir desde la lista de proyectos |
| q | Salir (Ctrl+C también sale) |

Caps Lock no cambia estas teclas en terminales que admiten el protocolo de teclado de kitty (kitty lo admite); la interfaz lo activa mientras ningún campo de texto tiene el teclado. En otros terminales, Caps Lock envía letras mayúsculas que actúan como Shift: con Caps Lock activado, `c` actúa como `Shift+C`.

## Elegir la interfaz

`argvus-todo` sin parámetros elige la interfaz en este orden:

1. El parámetro `--gui` o `--tui`.
2. Con ARGVUS instalado, vale la elección del Centro de control de ARGVUS (véase abajo).
3. Sin ARGVUS, el ajuste `interface` en `config.toml`.
4. La ventana, cuando hay una pantalla disponible (`WAYLAND_DISPLAY` o `DISPLAY`); si no, la interfaz de terminal.

Con ARGVUS instalado vale la elección del Centro de control de ARGVUS: Apariencia → Estilo de aplicación → Interfaces de aplicaciones → ARGVUS TODO (o `argvus control-center appearance todo`). El ajuste **Interfaz que se abre por defecto** cambia el mismo valor y muestra «Compartido con el Centro de control de ARGVUS». Si ARGVUS rechaza el valor, la app muestra un error y mantiene la elección anterior.

Cuando la interfaz de terminal se inicia fuera de una terminal, por ejemplo desde el menú de aplicaciones, ARGVUS TODO abre para ella una ventana de terminal mediante `argvus tui-terminal`. Eso requiere el paquete `argvus`.

## Una sola instancia

Cada ventana e interfaz de terminal se mantiene en una sola copia. Al iniciarla de nuevo se enfoca la que ya está abierta, en lugar de abrir otra.

- `argvus-todo --gui` enfoca la ventana abierta y, con Hyprland, cambia también al espacio de trabajo de esa ventana.
- `argvus-todo --tui` ejecutado dentro de una terminal se ejecuta en esa terminal y no se comprueba. Iniciado fuera de una terminal (por ejemplo, desde el menú de aplicaciones), enfoca la ventana de terminal ya abierta si existe; esto solo funciona con Hyprland.
- Fuera de Hyprland, el inicio de la interfaz de terminal no se compara con una ventana abierta. El archivo de bloqueo `argvus-todo-tui.lock` en `$XDG_RUNTIME_DIR` solo evita dos inicios en el mismo instante.
- Sin opciones, cuando se elige la ventana, `argvus-todo` se comporta como `--gui`: trae la ventana abierta al frente y, en Hyprland, cambia al workspace de esa ventana.
- La adición rápida (`argvus-todo quick-add`) es independiente y no se ve afectada.

## Ajustes

Abre los Ajustes con la coma o desde la barra lateral. Los ajustes se guardan en `config.toml` solo cuando los guardas:

- **Interfaz**: `gui` o `tui`, usada cuando no se indica ningún parámetro.
- **Mostrar completadas**: si las áreas de completadas empiezan expandidas.

La página de ajustes también muestra la carpeta de datos, con un botón para abrirla.

## Dónde están tus datos

Todo está en una carpeta:

```text
~/.config/argvus/todo/        (o $XDG_CONFIG_HOME/argvus/todo/)
├── config.toml               ajustes, se escriben solo al guardarlos
├── data/argvus-todo.db       tus proyectos, secciones y tareas
├── backups/sqlite/           copias de seguridad SQLite
├── backups/json/             exportaciones JSON hechas por defecto
└── exports/                  carpeta sugerida para exportaciones
```

Las carpetas solo son legibles por ti, y los archivos son privados de tu usuario. Los datos no guardan rutas de tu equipo, así que la carpeta se puede copiar tal cual.

## Copias de seguridad

Las copias se hacen en la ventana (**Copias de seguridad y exportación**, luego **Crear copia de seguridad**), en la interfaz de terminal (**b**, luego **c**) o desde la línea de órdenes:

```bash
argvus-todo backup                 # crea una copia ahora
argvus-todo backups                # lista las copias, la más reciente primero
argvus-todo backups --json         # la misma lista en JSON
argvus-todo verify FILE            # comprueba una copia y cuenta su contenido
```

Una copia es un archivo SQLite completo, con un nombre como `argvus-todo-2026-12-15_22-30-00.db`. Es coherente incluso mientras la aplicación se usa. Las copias nunca se borran automáticamente: elimina tú los archivos antiguos cuando ya no los necesites.

### Restaurar

```bash
argvus-todo restore FILE
```

Restaurar comprueba primero el archivo. Después guarda los datos actuales como una copia de seguridad previa llamada `argvus-todo-before-restore-….db` en `backups/sqlite/`, actualiza las copias antiguas al formato actual y reemplaza los datos. Las ventanas y las interfaces de terminal abiertas muestran los datos restaurados. Sin `--yes`, el comando pide confirmación en una terminal y no se ejecuta sin una terminal.

La misma restauración está disponible en las interfaces. En la ventana, abre **Copias de seguridad y exportación** (`b`): la lista muestra todas las copias, y al elegir una se pide confirmación antes de restaurarla. **Restaurar desde un archivo…** abre un diálogo de archivos. En la interfaz de terminal, pulsa `b`, elige una copia con Intro o elige **Restaurar desde un archivo…** para escribir una ruta. La confirmación tiene **Cancelar** con el foco primero.

## Exportación e importación JSON

La exportación escribe todos los proyectos, secciones y tareas, con su orden, su estado de completado y sus fechas, en un archivo JSON que puedes leer sin ARGVUS TODO:

```bash
argvus-todo export-json                 # en backups/json/
argvus-todo export-json ~/todo.json     # en una ruta que elijas
```

También puedes elegir **Exportar JSON** en la página de copias de seguridad de la ventana (x en la interfaz de terminal).

```bash
argvus-todo import-json FILE            # pide confirmación
argvus-todo import-json FILE --yes      # importa sin preguntar
```

La importación **reemplaza todos los datos** por el contenido del archivo. El archivo se comprueba por completo antes; si no es válido, no cambia nada. Cada sección tiene un campo `"collapsed"` (`true` o `false`). La versión del formato sigue siendo 1: un archivo sin el campo se importa con todas las secciones expandidas, y las versiones anteriores ignoran el campo. Si es válido, los datos actuales se guardan primero como copia de seguridad previa llamada `argvus-todo-before-import-….db` en `backups/sqlite/`.

La ventana y la interfaz de terminal también exportan e importan. En la página **Copias de seguridad y exportación**, **Exportar JSON** guarda el archivo en la carpeta predeterminada, **Exportar JSON a…** pide un destino (un diálogo de archivos en la ventana, una ruta en la interfaz de terminal), e **Importar JSON…** reemplaza todos los datos por el archivo elegido tras confirmar, con **Cancelar** con el foco primero.

## Llevarlo a otro equipo

Copia la carpeta `~/.config/argvus/todo/` al mismo lugar en el otro equipo, o copia solo `backups/json/` o un archivo de exportación y usa `import-json` allí. La copia funciona en otra instalación de Linux, y un repositorio de dotfiles puede llevarla junto con el resto de tu configuración.

## Base de datos dañada

Si `data/argvus-todo.db` está dañada, o no es una base de datos de ARGVUS TODO, las interfaces muestran una sugerencia. Para recuperarla, ejecuta:

```bash
argvus-todo restore FILE
```

El archivo dañado no se borra. Se renombra a `argvus-todo.db.damaged.<time>` junto a la base de datos, y la copia se restaura en una base de datos nueva.

## Referencia de la línea de órdenes

| Orden | Finalidad |
|---|---|
| `argvus-todo` | Abre la interfaz elegida por parámetro o ajustes |
| `argvus-todo --gui`, `--tui` | Abre la ventana o la interfaz de terminal |
| `argvus-todo quick-add` | Abre la superposición de añadir rápido |
| `argvus-todo backup` | Crea una copia SQLite |
| `argvus-todo backups [--json]` | Lista las copias |
| `argvus-todo verify FILE` | Comprueba una copia SQLite |
| `argvus-todo restore FILE [--yes]` | Reemplaza los datos por una copia |
| `argvus-todo export-json [PATH]` | Exporta a JSON |
| `argvus-todo import-json FILE [--yes]` | Reemplaza los datos por una exportación JSON |
| `argvus-todo --help`, `--version` | Ayuda y versión |

`argvus todo` ejecuta las mismas órdenes cuando el paquete `argvus` está instalado.
