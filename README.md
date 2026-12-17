# goose-cuentas

La administración local de las cuentas de la casa: Rotor Físico,
fisicobuenfisico, PMMO y El extraño arte de computar. Corre en tu máquina,
lee los repos de las cuentas (en `~/code`) y guarda lo tuyo en tu vault personal.

| Capa | Dónde | Qué pone |
|---|---|---|
| Núcleo | guion-video-creator | Hace los videos y lee los posts (`guion-tablero`). Aquí se consume, no se copia. |
| Las cuentas | el repo de cada una | Su contenido, su marca y su `guion-cuentas.toml`. **El contenido se queda ahí.** |
| La administración | este repo y tu vault | El registro de las cuentas, las estadísticas que copias de Instagram, los pedidos. |

Nada de aquí publica en Instagram ni lee su API (la decisión OQ-4 sigue abierta).
Los números son los que copias tú, con la fecha en que los copiaste.

## Instalar

```bash
cd ~/projects                    # o ~/code: donde tengas tus repos
git clone https://github.com/westerngazoo/goose-cuentas
cd goose-cuentas
cargo install --path .           # deja `cuentas` en ~/.cargo/bin
cuentas iniciar
```

`iniciar` busca tu vault personal: en `~/vaults`, en la lista de vaults de
Obsidian y en cualquier carpeta con `.obsidian/`. Si encuentra varios, te los
lista y eliges uno con su número; la elección se guarda en
`~/.config/goose-cuentas/config.toml`. También puedes nombrarlo directo:
`cuentas iniciar --vault "<ruta>"`. En zsh no pongas comentarios con `#` en la
misma línea; si lo haces, `cuentas` los ignora.

Las cuatro cuentas viven en un solo repo, `rotorf-sico` (fbf en `rotorf-sico/fbf/`).
Se busca donde dice `cuentas/cuentas.toml`; si no está ahí, en `~/code`,
`~/projects` y carpetas parecidas, con el mismo nombre. Si una cuenta
se muda de repo (como fbf el 2026-10-21), el registro se corrige solo la
siguiente vez que se lee: una cuenta cuyo repo ya no existe se apunta al repo
del registro que la declare, y se reescribe esa línea en `cuentas.toml`.

`iniciar` crea, dentro del vault, `cuentas/` con su README, el registro
(`cuentas.toml`) y los dos CSV. Nunca pisa un archivo que ya existe. La ruta
queda en `~/.config/goose-cuentas/config.toml`. Si tu segundo cerebro ordena
las notas en otra carpeta (por ejemplo `Areas/Cuentas`), escribe ahí
`carpeta = "Areas/Cuentas"` antes de `iniciar`.

## La interfaz

```bash
cuentas ui                 # abre http://127.0.0.1:7171 en tu navegador
```

Solo se abre en tu propia máquina (127.0.0.1). Cada cuenta se ve con su avatar y
su color, los que declara su repo en `guion-cuentas.toml` (`avatar`, `color`).
Las pestañas Publicar y Pedir reel llevan la cuenta de lo pendiente. Tiene cinco pestañas:

- **Publicar** (la que abre): lo que dice `publicar/ORDEN.md`. Arriba, el siguiente de cada cuenta, desplegado; abajo, lo demás en filas que se abren. Cada reel trae su video para verlo ahí mismo, su caption y su texto alternativo con un botón para copiarlos, la ruta local del video y de la portada (con «Copiar ruta», para pegarla en el diálogo de subir, y «Mostrar en Finder»), los botones para bajarlos, y «Ya lo subí» con el enlace. Ese botón marca la entrada en `ORDEN.md` y el README del post. El siguiente de cada cuenta va resaltado. «Ya lo subí» anota también la **hora** (24 h, la de esta máquina): la de ahora si la fecha es hoy, o la que escribas (`--hora HH:MM` en `cuentas publicado`); con otra fecha y sin hora no se anota ninguna. En `ORDEN.md` queda como `fecha: 2026-12-16 · hora: 14:05` y en el README del post como `publicado (2026-12-16 14:05, …)`; el día de la semana se calcula de la fecha. Las entradas viejas sin hora se leen igual. Para corregirla, edita el `hora:` a mano (es texto).

**Estadísticas diarias:** `tareas/estadisticas-fbf-diarias.md` es el prompt de la tarea programada que lee los números de los reels recientes de fbf en Instagram (solo lectura) y los anota con `cuentas stats post`.
- **Tablero:** cada cuenta con sus seguidores, vistas, likes e interacción; una gráfica de seguidores en el tiempo y otra de vistas por post.
- **Capturar:** las cifras de un post (vistas, alcance, likes, comentarios, guardados, compartidos, seguidores ganados y la retención: salto, tiempo medio y vistas de no seguidores) y los seguidores de una cuenta.
- **Pedir reel:** la cuenta y la pregunta, y si quieres el formato, la prioridad, para cuándo, el nivel (o la parada de la serie, o la articulación en fbf), lo que compara (de 2 a 4 variantes) y notas. «Remake» te deja elegir el post viejo que se rehace, de la lista de los que capturaste, ordenados de más a menos likes; marca los que ya pediste. A la derecha, los pedidos abiertos (o todos) con su estado real: cuando el agente toma uno, se enlaza a su post y desde ahí el pedido sigue al README de ese post (en curso, listo con «Ver en Publicar», publicado), sin que nadie lo vuelva a escribir.
- **Posts:** el estado de cada post y el botón «Ya lo subí».

Escribe los mismos archivos que la línea de comandos. Se cierra con Ctrl-C.

## Uso (las cifras son de ejemplo)

```bash
cuentas tablero                                  # cada cuenta: estados, seguidores, sus posts con más vistas
cuentas stats seguidores rotor 390               # los seguidores de hoy
cuentas stats post rotor deriva --vistas 1500 --likes 90 --guardados 12 --compartidos 4
cuentas stats post rotor deriva --salto 45.5 --medio 8 --nosegu 62   # la retención, de Insights
cuentas stats post fbf 04-press --likes 2523     # un post viejo, sin carpeta
cuentas stats ver rotor
cuentas pedir pmmo "¿Por qué los cuaterniones son planos?"   # un pedido de reel
cuentas pedir fbf "¿Press plano o inclinado?" --remake 12-press --variante plano --variante inclinado --prioridad alta
cuentas pedidos
cuentas publicado rotor rueda --enlace https://www.instagram.com/reel/…
cuentas nota                                     # reescribe cuentas/resumen.md
```

- `<cuenta>` es el `slug` del registro: `rotor`, `fbf`, `pmmo`, `computar`.
- `<post>` es el nombre de la carpeta del post en su repo. Para un post viejo
  sin carpeta, inventa un slug estable (`04-press`) y úsalo siempre igual.
- Una celda que no copiaste queda vacía: es «no se copió», no cero.
- La retención viene de Insights: `--salto` es el % de quienes se van antes de
  3 s y `--nosegu` el % de las vistas de no seguidores (los dos de 0 a 100);
  `--medio` es el tiempo medio de reproducción, en segundos (≥ 0). El punto es
  el separador decimal; un valor fuera de rango falla sin escribir nada.
- Cada medición es una fila nueva. La historia es el dato: el tablero usa la
  más reciente de cada post.
- `pedir` agrega un encargo al `encargos.toml` del repo de la cuenta, el mismo
  que lee `guion tablero`. El agente de la cuenta lo toma con `guion encargo
  tomar <id> <post>`, y desde ahí `cuentas pedidos` y la interfaz muestran el
  estado del post que lo atiende.
- `publicado` reescribe la línea `estado:` del README del post. El commit en el
  repo de la cuenta lo haces tú o el agente.

## En el vault

```text
cuentas/
  README.md                    qué es cada archivo y de dónde salen los números
  cuentas.toml                 el registro de las cuentas
  estadisticas/posts.csv       fecha,cuenta,post,vistas,alcance,likes,comentarios,guardados,compartidos,seguidores_ganados,nota,salto_pct,medio_s,no_seguidores_pct
  estadisticas/seguidores.csv  fecha,cuenta,seguidores,nota
  resumen.md                   generado después de cada medición
```

Todo es texto: lo abres en Obsidian o en cualquier editor, y lo puedes
corregir a mano. El encabezado de cada CSV se compara letra por letra, así que
una columna movida falla con su nombre en vez de leerse mal. Las columnas nuevas
van siempre al final: un `posts.csv` con el encabezado de antes (sin las tres de
retención) se sigue leyendo, y su encabezado se sube al nuevo la siguiente vez
que agregas una medición, sin tocar las filas que ya tenía.

## Lo que sigue

`docs/plan.md`.
