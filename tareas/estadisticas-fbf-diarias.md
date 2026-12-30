# Tarea diaria: estadísticas de @fisicobuenfisico

Prompt de la tarea programada que lee, **solo lectura**, los números de los reels
de fbf de los últimos 14 días y los anota con `cuentas stats post`. Se edita aquí;
el programador (scheduled-tasks) solo dice «lee y sigue `tareas/estadisticas-fbf-diarias.md`
de goose-cuentas».

Depende de Chrome: la Mac despierta, Chrome abierto y con la sesión de
@fisicobuenfisico iniciada. Si no, la tarea falla en voz alta (paso 2) y no anota nada.

---

## Reglas (no se negocian)

1. **Solo lectura en Instagram.** Nada de likes, seguir, comentar, guardar,
   compartir, publicar, editar ni borrar. Solo navegar y leer. Si una pantalla pide
   confirmar algo, no se confirma.
2. **Nunca inventar un número.** Lo que no se ve en pantalla se deja sin pasar
   (la bandera se omite) y la celda queda vacía; nunca cero, nunca estimado, nunca
   «más o menos». Un número se anota solo si se leyó tal cual.
3. **Nada que no sea `cuentas stats post`** se escribe: no se edita `estado.json`,
   ni el README de nada, ni se hace commit en rotorf-sico. Los repos se leen.
4. **Login wall = parar.** Si Instagram muestra inicio de sesión, «Log in»,
   «Sign up», verificación o cualquier pared antes de ver los números: no se anota
   **nada** (ni lo ya leído en la corrida), se termina con
   `FALLÓ: Instagram pide iniciar sesión; no se registró nada` como primera línea del
   resumen, y se avisa al dueño. No se intenta iniciar sesión ni se escribe una
   contraseña.
5. Sin credenciales, sin tokens, sin capturas guardadas. Lo leído va al vault solo
   por `cuentas`.

## Pasos

1. **Qué reels.** Lee (sin editar) `~/projects/rotorf-sico/fbf/estado.json`: las
   piezas con `estado: "subido"` y `fecha` en los últimos 14 días (hoy según
   `date +%F`, México). Para cada una, `fecha` es el día de publicación y `hora` su
   hora (puede ser null). El caption está en `~/projects/rotorf-sico/publicar/fbf/<tema>/caption.txt`
   (su primera línea sirve para reconocer el reel). Si no hay ninguna, resume
   «nada que medir» y termina bien.
2. **Chrome y cuenta.** Carga las herramientas `mcp__claude-in-chrome__*` y abre
   `https://www.instagram.com/fisicobuenfisico/reels/` en una pestaña nueva. Si hay
   login wall → regla 4. Si Chrome no responde → `FALLÓ: Chrome no está
   disponible`, nada anotado. La cuenta activa debe ser @fisicobuenfisico (su perfil
   muestra «Edit profile», no «Follow/Following»); si es otra, **no** cambies de
   cuenta: termina con `FALLÓ: la sesión activa no es @fisicobuenfisico`.
3. **Lectura por reel, en el panel web.** El panel de cada reel vive en
   `https://www.instagram.com/insights/media/<id>/`. El `<id>` sale del código del
   enlace del reel (`.../reel/<código>/`, está en la nota de la pieza):

   ```
   python3 -I -c 'import sys;A="ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";n=0
   for c in sys.argv[1]: n=n*64+A.index(c)
   print(n)' <código>
   ```

   Si la pieza no trae enlace, ábrelo desde la cuadrícula de reels del perfil
   (reconócelo por la portada y la primera línea del caption) y usa el código de la
   dirección. Navega al panel y léelo con `get_page_text` (sin clics). Si ves el video
   o el caption de otro reel, no lo anotes. Correspondencia de campos:

   | Panel | Bandera |
   |---|---|
   | Views | `--vistas` |
   | Viewers | `--alcance` |
   | Likes | `--likes` |
   | Comments | `--comentarios` |
   | Saves | `--guardados` |
   | Shares | `--compartidos` |
   | Follows | `--seguidores` |
   | Views → Non-followers (%) | `--nosegu` |

   El panel web **no** muestra el % que se va antes de 3 s ni el tiempo medio de
   reproducción: `--salto` y `--medio` se omiten. Si el panel de un reel no abre,
   anota solo lo que se vea en la página pública del reel y dilo en el resumen.
4. **Ya medido hoy.** Antes de anotar, corre `cuentas stats ver fbf --json` y, si ya
   hay una fila de ese post con la fecha de hoy, **no** agregues otra (una fila por
   reel por día; las filas son solo de agregar).
5. **Anotar.** Una llamada por reel, con las banderas de los números leídos:

   ```
   cuentas stats post fbf <tema> --vistas N --alcance N --likes N \
     --comentarios N --guardados N --compartidos N --seguidores N --nosegu N \
     --nota "edad ~Nh; ventana 72h: <sí|no>; leído por tarea diaria del panel web"
   ```

   `edad ~Nh` = horas desde `fecha` + `hora` de publicación (si falta la hora, di
   «edad ~Nd» en días). Cada fila diaria hace de lectura parcial: las de **menos de
   72 h** quedan como parciales y la comparación final usa la fila más cercana a las
   72 h. Marca `ventana 72h: sí` solo en la primera fila con edad ≥ 72 h (24 h de
   tolerancia). Esas filas, con su fecha, son el equivalente de `likes_parciales` de
   `estado.json`; la tarea no escribe ese archivo (regla 3).
6. **Resumen** (lo último que respondes, corto, en español):
   - Una línea por reel: tema, edad, vistas (y cambio contra la última fila del
     mismo reel), likes, comentarios, guardados, compartidos, seguidores ganados y % de no seguidores.
   - Qué reel se está moviendo hoy (el de más vistas ganadas desde su fila
     anterior) y si pasó las 72 h.
   - Del mejor reel del periodo (más vistas): su tendencia, con las filas que hay
     (por ejemplo «+1 200 vistas en 24 h, +310 en las 24 h previas»). Si solo hay una
     fila, di «sin tendencia todavía».
   - Qué quedó sin leer y por qué. Cualquier problema, arriba.

## Para programarla

- Cuándo: todos los días a las **21:43** (hora de México): cron `43 21 * * *`.
  Los reels salen alrededor de las 13:00; a esa hora llevan ~8 h y la cifra del día
  ya es estable. El minuto 43 evita la hora en punto.
- La Mac despierta y Chrome abierto con la sesión iniciada (si no, la tarea
  falla en voz alta, no a medias).
- Texto del programador: «Lee y sigue `~/projects/goose-cuentas/tareas/estadisticas-fbf-diarias.md`.»
