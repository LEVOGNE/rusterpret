# Benchmarks

[English](../../BENCHMARKS.md) · [Deutsch](../de/BENCHMARKS.md) · **Español** · [Français](../fr/BENCHMARKS.md) · [Türkçe](../tr/BENCHMARKS.md) · [العربية](../ar/BENCHMARKS.md)

Aquí se registran todas las mediciones de Rusterpret, versión por versión, con el método y la máquina,
para poder comparar las versiones posteriores con las anteriores. La versión más reciente va primero.

Todas las cifras proceden de peticiones HTTP reales contra el servidor real en la interfaz de
loopback. No se estima nada.

## Cómo medir

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

El benchmark es la prueba ignorada `benchmark` de `tests/acceptance.rs`. Compila Rusterpret con el
perfil release, lo inicia como proceso aparte en un puerto libre y mide desde el lado del cliente. Un
cliente envía una petición tras otra, cada una en una conexión nueva, porque Rusterpret cierra la
conexión después de cada respuesta.

Reglas para que las ejecuciones sean comparables:

- perfil release, y sin que el conjunto de pruebas habitual se esté ejecutando al mismo tiempo
- anota la carga de la máquina (`uptime`). Una ejecución en una máquina ocupada se registra como tal
- ejecútalo varias veces e informa de la dispersión entre ejecuciones, no de una sola ejecución
- los tiempos son el tiempo real transcurrido en una petición completa: conectar, enviar, preparar si hace falta, interpretar, recibir
- el cliente deja que el servidor cierre primero la conexión, como hacen los navegadores y `curl`
- dentro de una ejecución, informa del mínimo, la mediana, el percentil 95 y el máximo, nunca solo de
  un promedio
- inicia una ejecución solo cuando la carga de la máquina sea baja, y anota la carga antes y después
  de ella
- compara dos versiones solo cuando ambas se hayan medido tras el mismo arranque de la máquina, y mide
  de nuevo la versión más antigua
- cronometra el código nativo solo después de que haya estado ejecutándose un rato, porque un
  procesador inactivo baja su frecuencia de reloj
- antes de comparar dos versiones, lleva las bibliotecas estándar preparadas de ambas al mismo estado
  de la caché de páginas, y di qué estado es
- anota cuánto tiempo de procesador usaron los demás procesos de la máquina durante una ejecución

Desde la 0.1.1, el script `measure.py` del repositorio se encarga de ello: ejecuta el benchmark por
turnos contra un programa más antiguo, fija el estado de la caché de páginas antes de cada ejecución,
cuenta lo que usan los demás procesos y hace las demás mediciones de una sección. `CONTRIBUTING.md`
describe sus fases.

## Lo que vale una diferencia de hasta un 2.5 por ciento en las secciones anteriores

Añadido el 2026-12-26, con la 0.1.41. Hasta la 0.1.39 la compilación release de Rusterpret se
dividía en 16 unidades, y la división dependía de la carpeta de la compilación: la misma fuente,
compilada en dos carpetas, ejecutaba el código que solo interpreta con hasta alrededor de un 2.5 por
ciento de diferencia (0.1.40, «Publicación» en el registro de cambios). Las secciones de abajo se
midieron todas con compilaciones así, la mayoría como la compilación de un checkout frente a un
programa instalado desde crates.io. Así que una diferencia de este tamaño entre dos versiones, en
una petición cuyo tiempo es el tiempo del intérprete, no queda mostrada por ninguna de ellas como
una diferencia de los programas. Los números antiguos quedan como se midieron; este párrafo dice
cómo leerlos.

Se leyeron todas las secciones y el inventario en busca de frases que nombran una ganancia, una
pérdida o un precio entre dos versiones o dos compilaciones: 140 pasajes
(`research/2026-12-26-0.1.41/retrospective.md`, con cada pasaje, sus números y la diferencia en por
ciento; las tablas se leyeron solo donde un pasaje remite a una, y los archivos en bruto no se
leyeron).

- **46 se sostienen:** la diferencia está muy por encima del 2.5 por ciento o no depende de la
  velocidad del intérprete. Entre ellos los 2.6 ms por preparación de la 0.1.23, alrededor de un 40
  por ciento, con su causa en el código y desaparecidos tras la corrección; la respuesta temprana
  de la 0.1.27, un 7 a 8 por ciento, también con ambos programas compilados de la misma manera y en
  el Mac; los 113 ms por preparación de las dependencias de la 0.1.39.
- **57 son del tamaño que da una compilación.** 30 de ellos lo dicen por sí mismos («sigue a la
  compilación», «ninguna ganancia»). 27 quedan sin decirlo o nombran una causa en el programa, y no
  están mostrados: ante todo `math.rs` en la 0.1.6, donde «la otra mitad» de una diferencia se
  atribuyó al código, un 2.7 por ciento entre dos compilaciones, junto a un 3.7 por ciento entre dos
  compilaciones de la misma fuente en la misma tabla; la petición tras un cambio de una página
  pequeña en la 0.1.17, un 1.1 a 1.9 por ciento, atribuida a «la comprobación de la página en cada
  preparación»; y el 2.3 por ciento de la 0.1.39, atribuido al código nuevo de la preparación en la
  sección de la 0.1.39 de abajo, en el inventario y en los errores de la 0.1.40, donde la corrección
  está junto a la frase. Sin causa y sin reserva quedan fib(27) y el límite de pasos de la 0.1.35, un
  3.3 y un 3.6 por ciento más bajos, ocho filas de la 0.1.24 que «eran más rápidas y no se
  investigaron», y fib(27) de la 0.1.30, un 2.6 por ciento más bajo.
- **37 están abiertos:** mayores de lo que explica una compilación y nunca explicados. El mayor
  entre dos versiones instaladas es el límite de pasos de la 0.1.23, que bajó de 517 a 524 ms a 489
  a 498 ms y se quedó ahí. La tarde en que la 0.1.36 instalada ejecutó fib(27) en 36.6 a 37.7 ms,
  donde por la mañana había tardado 31.5 a 31.7 ms, tampoco es cosa de una compilación: un binario,
  un 15 por ciento.

Desde la 0.1.40 la compilación es una sola unidad, y desde la 0.1.41 un release se mide con ambos
programas tal como se instalan.

## Lo que vale la longitud de un texto en el programa

Añadido el 2026-12-30, con el trabajo en la 0.1.47. Una página que imprime 1,000 líneas con
`println!` se ejecutó un 2.7 y un 2.8 por ciento más lenta con el estado de los hilos que con la
0.1.46, ambos programas instalados desde un crate empaquetado, en rondas por turnos. Una distancia
del mismo tipo, del 1.1 al 4.4 por ciento en cuatro ejecuciones, apareció en una página sin ningún
valor local de hilo, fib(24), y en una página que formatea 1,000 líneas y no imprime nada, con el
mismo número de pasos en ambos programas. Así que no se debía a las celdas de los valores locales de
hilo.

La búsqueda de una causa cambió un lugar del código nuevo por compilación, y ninguna de esas
compilaciones alcanzó a la 0.1.46 en las tres páginas. Después se hicieron compilaciones que no
cambian ningún código que se ejecute: el texto de un mensaje que ninguna de estas páginas imprime
nunca se hizo más largo o más corto, en la fuente de la 0.1.46 y en el estado de los hilos. Todas
las compilaciones son `cargo install --locked --path` desde una carpeta con una carpeta de destino;
15 rondas por turnos y 15 en orden inverso, cada ronda la mediana de 30 peticiones tras 3 de
calentamiento; la presión del disco durante 300 s estuvo por debajo del 3 por ciento y la carga en
1.2 (`research/2026-12-29-0.1.46/threads/cells-time/arms/`, `neutral-1.txt` y
`neutral-2-reversed.txt`). Las medianas de las rondas, en milisegundos, en orden directo y en orden
inverso:

| Compilación | `println!`, 1,000 líneas | fib(24) | `format!`, 1,000 líneas |
| --- | --- | --- | --- |
| 0.1.46 | 18.266 / 18.191 | 7.605 / 7.597 | 5.618 / 5.602 |
| 0.1.46, un texto 16 caracteres más largo | 18.588 / 18.642 | 7.690 / 7.826 | 5.666 / 5.699 |
| 0.1.46, el texto 25 caracteres más corto | 18.378 / 18.192 | 7.623 / 7.652 | 5.963 / 5.724 |
| hilos, `4715645b` | 18.636 / 18.754 | 7.739 / 7.689 | 5.965 / 5.789 |
| hilos, un texto 27 caracteres más largo | 17.889 / 17.779 | 7.668 / 7.683 | 5.521 / 5.482 |
| hilos, el texto 79 caracteres más largo | 18.967 / 18.748 | 8.027 / 7.959 | 6.115 / 6.059 |
| hilos, el texto 26 caracteres más corto | 17.801 / 17.884 | 7.631 / 7.642 | 5.313 / 5.318 |

Entre las tres compilaciones de la 0.1.46 las medianas distan un 1.8 y un 2.5 por ciento para
`println!`, un 1.1 y un 3.0 por ciento para fib(24) y un 6.1 y un 2.2 por ciento para `format!`.
Entre las cuatro compilaciones del estado de los hilos distan un 6.6 y un 5.5 por ciento, un 5.2 y
un 4.1 por ciento, y un 15.1 y un 13.9 por ciento. El estado de los hilos sin cambios frente a la
0.1.46 sin cambios es un 2.0 y un 3.1 por ciento más lento, un 1.8 y un 1.2 por ciento, y un 6.2 y
un 3.3 por ciento, cada uno dentro de la amplitud de las compilaciones de los hilos; dos de las tres
compilaciones cambiadas de los hilos son más rápidas que la 0.1.46 para `println!` y `format!`.
Dentro de cada uno de los dos estados, el orden de las compilaciones es el mismo en ambas
ejecuciones para fib(24) y `format!`; para `println!` las dos compilaciones más rápidas y las dos
más lentas de los hilos intercambian sus puestos. Así que esto es más que el ruido de una
ejecución: la longitud de un texto desplaza lo que le sigue en el programa, y el tiempo de una
petición se desplaza con ello. Por qué un lugar hace el código más rápido o más lento no se
investigó.

Lo que se sigue para leer las secciones: una distancia entre dos versiones dentro de esta amplitud
no queda mostrada como una diferencia de los
programas. No inicia ninguna búsqueda de una causa y se sigue
nombrando con sus números. El umbral del 4 por ciento frente a la 0.1.40 instalada se mantiene.
Según esto, el estado de los hilos cuenta como sin una pérdida mostrada.

Se probó un ajuste para una compilación cuyo tiempo no se mueva con un texto así, sin un cambio del
producto: la optimización en tiempo de enlace (`CARGO_PROFILE_RELEASE_LTO=fat`), sobre el estado de
los hilos con tres longitudes del texto (`lto-1.txt`). Las amplitudes se hicieron más pequeñas, un
2.0 por ciento para `println!`, un 3.1 para fib(24) y un 6.0 para `format!`, donde las mismas tres
compilaciones sin ella distaban un 5.5, un 3.8 y un 14.5 por ciento en esa ejecución, y las
compilaciones no coincidieron; con ella y sin ella la compilación con el texto más largo fue la más
lenta en cada página. `cargo install` tardó de 28.1 a 28.8 s con ella y de 25.2 a 26.0 s sin ella, y
el programa tenía 2,859,776 bytes frente a 2,871,520. La ejecución en orden inverso mostró el mismo
orden y se ejecutó mientras la comprobación del sistema ocupaba el disco, con un 28 a 33 por ciento
durante 60 s (`lto-2-reversed.txt`). El perfil del release no ha cambiado: una sola unidad, como
desde la 0.1.40.

## 0.1.49

La 0.1.49 cambia lo que el servidor guarda en su carpeta de caché, lo que elimina allí al arrancar y
cómo terminan sus procesos de análisis. Nada de ello está en el camino de una petición de una página
que está preparada. Medida el 2027-01-02 con el programa instalado desde el crate empaquetado,
2,909,872 bytes (sha256 `b2540bbd5b8d6f3c`), frente a la 0.1.48 tal como se instala desde crates.io,
2,894,168 bytes (sha256 `6df5fed7d1184598`). El programa es 15,704 bytes más grande.

**La máquina se arrancó de nuevo en medio de esta medición, con otro kernel, y ningún número de esta
sección se puede comparar con un número de una sección anterior a ella.** Hasta las 05:32 del
2027-01-02 la máquina ejecutó el kernel 7.0.0-48-generic bajo la carga constante de otro usuario,
como en las secciones de la 0.1.47 y la 0.1.48. A las 05:32 se arrancó de nuevo, no por este
proyecto, con el kernel 7.0.0-56-generic, y la carga constante había desaparecido: la carga fue de
1.1 a 9.0 hasta las 10:17, y hacia el final volvieron las compilaciones de otro agente y después la
carga del otro usuario, lo que las secciones de abajo nombran donde les afecta. Todo lo que esta
sección dice de la 0.1.48 frente a la 0.1.49 se apoya en ejecuciones posteriores a ese arranque, en
las que ambos programas se ejecutaron por turnos. Las ejecuciones anteriores se dan como filas
propias, con su kernel y su carga. Una comparación cuenta por el control en la propia medición, como
antes: los mismos bytes se ejecutan como dos archivos, y los dos distan como máximo un 2 por ciento
con intervalos que se solapan; y una diferencia que nombra un documento se mide en dos ejecuciones
con carpetas creadas de nuevo.

### Los programas instalados por turnos en la 0.1.49

|  |  |
| --- | --- |
| Fecha | 2027-01-02, de 05:39 a 05:47 y de 05:47 a 05:54, tras el arranque de la máquina |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir»; kernel 7.0.0-56-generic |
| Programas | la 0.1.40 y la 0.1.48 tal como se instalan desde crates.io; una copia del archivo de la 0.1.48; la 0.1.49 instalada desde su crate empaquetado fuera del checkout; una copia de su archivo; cada uno copiado a una ruta de la misma longitud |
| Carga | `fib(27)`, 30 peticiones; 5 peticiones que termina el límite de pasos; 300 peticiones de `/vorgaenge?status=offen` (`vorgaenge.rs` con `records.rs`); cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | dos ejecuciones con carpetas creadas de nuevo, cada una con una ronda que no cuenta y 15 rondas en un orden sorteado de nuevo en cada ronda (semillas 20270105 y 20270106); la mediana de las medianas de las rondas, para fib(27) con la ronda más baja y la más alta |
| La máquina | carga de 1.9 a 3.0 en la primera ejecución y de 2.7 a 5.6 en la segunda, leída en cada ronda; presión del disco del 2.4 al 8.2 y del 1.9 al 6.2 por ciento durante 300 s, bajando tras el arranque (`research/2027-01-01-0.1.49/measurement/`) |

Milisegundos, menos es mejor:

| Programa | fib(27), primera ejecución | segunda ejecución | límite de pasos, primera ejecución | segunda ejecución | `vorgaenge.rs`, primera ejecución | segunda ejecución |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 tal como se instala | 32.249 (31.812 a 32.535) | 32.534 (31.905 a 32.818) | 491.442 | 494.434 | 0.447 | 0.446 |
| 0.1.48 tal como se instala | 33.051 (32.477 a 33.879) | 33.598 (32.517 a 33.982) | 505.099 | 507.936 | 0.446 | 0.445 |
| 0.1.48, una copia del mismo archivo | 33.266 (32.500 a 33.670) | 33.495 (32.899 a 34.707) | 504.046 | 507.939 | 0.445 | 0.446 |
| 0.1.49 desde su crate empaquetado | 32.258 (31.657 a 33.551) | 32.304 (31.945 a 32.997) | 493.424 | 495.556 | 0.444 | 0.443 |
| 0.1.49, una copia del mismo archivo | 32.053 (31.331 a 33.038) | 32.388 (31.910 a 32.968) | 494.487 | 494.473 | 0.446 | 0.445 |

- **El control se cumple en ambas ejecuciones.** Los dos archivos de la 0.1.48 distan un 0.65 y un
  0.31 por ciento para fib(27) y un 0.21 y un 0.00 por ciento para el límite de pasos; los dos
  archivos de la 0.1.49 distan un 0.64 y un 0.26 por ciento para fib(27) y un 0.22 por ciento en
  ambas ejecuciones para el límite de pasos. Todos los intervalos se solapan.
- **fib(27):** la 0.1.49 queda un 2.40 y un 3.85 por ciento por debajo de la 0.1.48 tal como se
  instala, y entre un 0.03 por ciento por encima y un 0.71 por ciento por debajo de la versión fija
  0.1.40. Eso está por debajo del umbral del 4 por ciento, y no se llama una ganancia: `src` no
  cambia en este camino, no se buscó ninguna causa, y la sección «Lo que vale la longitud de un
  texto en el programa» muestra compilaciones de una misma fuente que distan un 1.6 por ciento. Los
  intervalos de las rondas de las dos versiones se solapan en sus bordes.
- **La petición detenida por el límite de pasos:** un 2.31 y un 2.44 por ciento por debajo de la
  0.1.48, un 0.40 y un 0.23 por ciento por encima de la 0.1.40.
- **`vorgaenge.rs`:** de 0.443 a 0.447 ms con cada programa, con los mismos 9957 pasos.

**Tres ejecuciones antes del arranque de la máquina, kernel 7.0.0-48-generic, bajo la carga ajena.**
Son filas propias y no sostienen ninguna afirmación de esta sección; la primera se topó con una
carga que subió hasta 44.6 y se repitió como la tercera (semillas 20270102, 20270103 y 20270104; de
04:15 a 04:24, de 04:24 a 04:33 y de 04:39 a 04:48). La mediana de las medianas de las rondas para
fib(27), milisegundos, menos es mejor:

| Ejecución | Carga | 0.1.40 | 0.1.48 | 0.1.48, copia | 0.1.49 | 0.1.49, copia | la copia de la 0.1.48 frente a ella, por ciento | 0.1.49 frente a 0.1.48, por ciento |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| primera, bajo una carga que subió | 21.1 a 44.6 | 35.643 | 39.281 | 40.463 | 36.016 | 36.513 | +3.01 | -8.31 |
| segunda | 15.6 a 20.9 | 35.402 | 36.078 | 36.400 | 35.290 | 35.690 | +0.89 | -2.18 |
| tercera | 15.7 a 27.0 | 34.984 | 36.240 | 35.642 | 35.679 | 35.708 | -1.65 | -1.55 |

### La petición tras una edición por turnos en la 0.1.49

|  |  |
| --- | --- |
| Fecha | 2027-01-02, de 05:54 a 06:28 y de 06:28 a 06:49, tras el arranque de la máquina |
| Programas | la 0.1.48 tal como se instala desde crates.io, una copia de su archivo, la 0.1.49 desde su crate empaquetado, una copia de su archivo; cada uno en una ruta de la misma longitud |
| Carga | como en la sección de la 0.1.47: 100 peticiones tras una edición de `doubled.rs` (7 líneas), de `scope.rs` (59 líneas) y de `abstractions.rs` (196 líneas); 100 tras una edición de `records.rs` junto a `vorgaenge.rs`; 20 tras una edición de la página del proyecto de `research/2026-12-04-first-crate/`; un servidor arrancado de nuevo para cada uno de los tres en cada ronda |
| Ejecuciones | dos ejecuciones con carpetas creadas de nuevo, cada una con una ronda que no cuenta y 30 rondas en un orden sorteado de nuevo en cada ronda (semillas 20270102 y 20270103); la mediana de las medianas de las rondas con la ronda más baja y la más alta |
| La máquina | carga de 2.7 a 7.7 en la primera ejecución y de 2.1 a 7.2 en la segunda; **el disco estuvo bajo presión en ambas:** la comprobación diaria del sistema (`aide`) se ejecutó tras el arranque de la máquina, y la presión durante 60 s fue del 13.3 al 63.3 por ciento en la primera ejecución y del 9.8 al 35.0 por ciento en la segunda (del 6.2 al 42.5 y del 18.9 al 37.6 por ciento durante 300 s). `aide` se vio en la lista de procesos a las 06:29. La primera ejecución tardó 34 minutos en sus rondas y la segunda 21 (`research/2027-01-01-0.1.49/measurement/`) |

Milisegundos, menos es mejor; primera ejecución:

| Petición tras una edición de | 0.1.48 | 0.1.48, copia | 0.1.49 | 0.1.49, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 6.093 (5.651 a 6.433) | 6.088 (5.657 a 6.505) | 6.109 (5.610 a 6.344) | 6.099 (5.638 a 6.677) |
| 59 líneas | 7.574 (7.112 a 7.771) | 7.566 (7.106 a 7.899) | 7.571 (7.112 a 7.843) | 7.561 (7.197 a 8.051) |
| 196 líneas | 33.203 (32.369 a 36.029) | 33.106 (32.063 a 34.164) | 33.213 (32.587 a 34.699) | 33.128 (32.381 a 35.039) |
| un módulo, página y módulo de 101 líneas | 21.920 (21.419 a 22.781) | 21.927 (21.576 a 22.635) | 21.925 (21.690 a 22.791) | 21.897 (21.527 a 22.927) |
| la página de un proyecto con un crate | 6.960 (6.443 a 7.333) | 6.927 (6.446 a 7.253) | 7.013 (6.506 a 7.405) | 6.881 (6.446 a 7.313) |

Segunda ejecución:

| Petición tras una edición de | 0.1.48 | 0.1.48, copia | 0.1.49 | 0.1.49, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 5.759 (5.670 a 6.262) | 5.796 (5.650 a 6.429) | 5.781 (5.624 a 6.475) | 5.754 (5.706 a 6.279) |
| 59 líneas | 7.273 (7.095 a 7.834) | 7.304 (7.112 a 7.916) | 7.264 (7.024 a 7.957) | 7.277 (7.007 a 8.172) |
| 196 líneas | 33.816 (33.102 a 36.065) | 33.822 (33.023 a 37.056) | 33.843 (32.701 a 36.636) | 33.618 (33.096 a 35.108) |
| un módulo, página y módulo de 101 líneas | 22.779 (22.280 a 23.341) | 22.883 (21.853 a 23.396) | 22.818 (22.267 a 23.654) | 22.740 (22.306 a 23.215) |
| la página de un proyecto con un crate | 6.621 (6.282 a 7.022) | 6.669 (6.379 a 7.269) | 6.688 (6.455 a 7.219) | 6.608 (6.435 a 8.418) |

Distancias de las medianas en por ciento, primera ejecución y segunda ejecución:

| Petición tras una edición de | 0.1.48, su copia frente a ella | 0.1.49, su copia frente a ella | 0.1.49 frente a la 0.1.48 | 0.1.49 frente a la copia de la 0.1.48 |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | -0.08 y +0.64 | -0.16 y -0.47 | +0.26 y +0.38 | +0.34 y -0.26 |
| 59 líneas | -0.11 y +0.43 | -0.13 y +0.18 | -0.04 y -0.12 | +0.07 y -0.55 |
| 196 líneas | -0.29 y +0.02 | -0.26 y -0.66 | +0.03 y +0.08 | +0.32 y +0.06 |
| un módulo, página y módulo de 101 líneas | +0.03 y +0.46 | -0.13 y -0.34 | +0.02 y +0.17 | -0.01 y -0.28 |
| la página de un proyecto con un crate | -0.47 y +0.72 | -1.88 y -1.20 | +0.76 y +1.01 | +1.24 y +0.28 |

- **El control se cumple para las cinco, en ambas ejecuciones.** Los dos archivos de cada versión
  distan como máximo un 1.88 por ciento (la página con un crate, 0.1.49), y como máximo un 0.72 por
  ciento para las otras cuatro; cada intervalo se solapa. En la sección de la 0.1.48 las mismas dos
  ejecuciones, bajo la carga de otro usuario, no se cumplieron.
- **No se muestra ninguna diferencia entre la 0.1.48 y la 0.1.49.** La 0.1.49 queda entre un 0.12
  por ciento por debajo y un 1.01 por ciento por encima de la 0.1.48, y entre un 0.55 por ciento por
  debajo y un 1.24 por ciento por encima de la copia de la 0.1.48: dentro de la distancia de un
  programa a sí mismo.
- **La presión del disco no movió las medianas de las peticiones,** hasta donde muestra el control.
  Alargó las rondas de la primera ejecución, que arrancan tres servidores cada una, y ambas
  ejecuciones se dan con ella.
- **Una ejecución antes del arranque de la máquina está incompleta:** la primera de esta forma
  empezó a las 04:48 bajo el kernel 7.0.0-48-generic y el arranque de la máquina la cortó tras 20 de
  sus 30 rondas, bajo una presión del disco del 25 al 40 por ciento durante 60 s. Aquí no aporta
  ningún número.

### La petición tras una edición, programas y carpetas cruzados, en la 0.1.49

La disposición cruzada de la sección de la 0.1.48, sin cambios: cuatro programas y cuatro puestos,
siendo un puesto una carpeta de caché y las carpetas de las páginas; ocho cuadrados latinos, de modo
que en 32 rondas cada programa se ejecutó 8 veces en cada puesto; el orden sorteado con la semilla
20270107, anotada antes; un cuadrado que no cuenta; un servidor arrancado de nuevo para cada página.
Para contar como evidencia: ambos pares de los mismos bytes como máximo a un 2 por ciento de
distancia con intervalos que se solapan, para 7 líneas, 196 líneas y el módulo. 2027-01-02, de 11:21
a 11:54, tras el arranque de la máquina. **Esta ejecución quedó bajo una carga ajena que había
vuelto, y su condición no se cumple:** la carga del otro usuario volvió a las 11:18, la carga fue de
5.0 a 21.3 en la ejecución, y desde alrededor de las 11:40 la comprobación diaria del sistema volvió
a ocupar el disco, con una presión del 4.5 al 47.7 por ciento durante 60 s
(`research/2027-01-01-0.1.49/measurement/crossed.txt`). No se repitió: las dos ejecuciones por
turnos de arriba cumplen su control, y la disposición cruzada se hizo para cuando no lo cumplían.

La mediana de 32 rondas con la más baja y la más alta, milisegundos, menos es mejor:

| Petición tras una edición de | 0.1.48 | 0.1.48, copia | 0.1.49 | 0.1.49, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 6.268 (5.412 a 6.840) | 6.209 (5.813 a 7.281) | 6.245 (5.443 a 9.804) | 6.258 (5.360 a 7.240) |
| 59 líneas | 7.764 (7.024 a 8.609) | 7.744 (6.962 a 8.842) | 7.744 (6.994 a 11.386) | 7.701 (6.947 a 8.903) |
| 196 líneas | 33.685 (32.472 a 46.813) | 33.819 (31.305 a 38.968) | 34.360 (32.411 a 44.448) | 33.653 (29.520 a 42.437) |
| un módulo, página y módulo de 101 líneas | 22.926 (21.781 a 27.502) | 22.538 (20.418 a 32.794) | 22.882 (21.845 a 30.910) | 22.557 (21.555 a 32.765) |
| la página de un proyecto con un crate | 7.142 (6.382 a 8.244) | 7.183 (6.183 a 8.993) | 7.154 (6.156 a 8.189) | 7.152 (6.366 a 10.030) |

Distancias de las medianas en por ciento:

| Petición tras una edición de | 0.1.48, su copia frente a ella | 0.1.49, su copia frente a ella | 0.1.49 frente a la 0.1.48 | 0.1.49, copia, frente a la 0.1.48, copia | 0.1.49, copia, frente a la 0.1.48 | 0.1.49 frente a la 0.1.48, copia |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 7 líneas | -0.94 | +0.21 | -0.37 | +0.79 | -0.16 | +0.58 |
| 59 líneas | -0.26 | -0.56 | -0.26 | -0.56 | -0.81 | +0.00 |
| 196 líneas | +0.40 | -2.06 | +2.00 | -0.49 | -0.09 | +1.60 |
| un módulo, página y módulo de 101 líneas | -1.69 | -1.42 | -0.19 | +0.08 | -1.61 | +1.53 |
| la página de un proyecto con un crate | +0.57 | -0.03 | +0.17 | -0.43 | +0.14 | -0.40 |

La mediana de las 32 rondas que vio cada puesto, sobre los cuatro programas:

| Petición tras una edición de | puesto 0 | puesto 1 | puesto 2 | puesto 3 | el más alto frente al más bajo, por ciento |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 líneas | 6.262 | 6.291 | 6.237 | 6.250 | 0.87 |
| 59 líneas | 7.725 | 7.726 | 7.771 | 7.764 | 0.60 |
| 196 líneas | 33.895 | 33.699 | 34.061 | 34.030 | 1.07 |
| un módulo, página y módulo de 101 líneas | 22.699 | 22.609 | 22.889 | 22.717 | 1.24 |
| la página de un proyecto con un crate | 7.170 | 7.142 | 7.056 | 7.217 | 2.28 |

- **El control no se cumple para 196 líneas:** los dos archivos de la 0.1.49 distan un 2.06 por
  ciento, 34.360 y 33.653 ms, donde los dos archivos de la 0.1.48 distan un 0.40 por ciento. Para 7
  líneas los pares distan un 0.94 y un 0.21 por ciento y para el módulo un 1.69 y un 1.42 por
  ciento. Por la condición fijada, la ejecución es una ejecución de búsqueda.
- **La 0.1.49 frente a la 0.1.48:** entre un 1.61 por ciento por debajo y un 2.00 por ciento por
  encima, sobre los cuatro emparejamientos de un archivo de una versión con un archivo de la otra:
  dentro de la distancia de la 0.1.49 a sí misma en esta ejecución. No muestra ninguna diferencia y
  no descarta ninguna por debajo de alrededor de un 2 por ciento.
- **Los puestos** difieren como máximo un 1.24 por ciento para las tres páginas de la condición y un
  2.28 por ciento para la página con un crate.

### La medición completa de la 0.1.49

Cada fase de `measure.py` se ejecutó dos veces, cada vez en un checkout creado de nuevo para ella
con una carpeta de caché propia, sobre `413cefbf`, cuyo `src` es el del candidato: un control de
06:51 a 07:25 y la medición de 07:32 a 09:00, después un control de 09:02 a 09:35 y la medición de
09:35 a 11:21 el 2027-01-02, todo tras el arranque de la máquina. Los programas son la 0.1.48 tal
como se instala desde crates.io y la 0.1.49 desde su crate empaquetado, en rutas de la misma
longitud; el control es la 0.1.48 frente a una copia de su archivo. Iniciada a través de
`research/2026-12-30-0.1.47/measurement/measure047.py` con `--load 24`, como para la 0.1.47 y la
0.1.48; ninguna ejecución tuvo que esperar a esa carga. El registro nombra lo que usaron otros
procesos en cada ejecución: de 0.09 a 3.11 procesadores en las 30 ejecuciones de la primera medición
y de 0.62 a 4.72 en las 12 ejecuciones de su control; de 0.09 a 4.01 en las 12 ejecuciones del
segundo control. **La segunda medición terminó bajo una carga ajena:** sus primeras 20 ejecuciones
vieron de 0.09 a 3.02 procesadores usados por otros, y sus últimas diez, de 11:18 a 11:21, de 4.76 a
19.25, con una carga de hasta 22.19. Esas diez son la tercera ejecución de la interfaz y las tres
ejecuciones de cada uno del playground, del proyecto con un crate y de las instancias; ninguna de
ellas está en las tablas de abajo, y donde entran en un intervalo más abajo, ese intervalo se da
solo para la primera medición.

Con tres ejecuciones el control se cumple para 10 de las 25 filas en la primera medición y para 12
en la segunda con las bibliotecas sacadas de la caché de páginas antes de cada ejecución, y para 19
y 18 con las bibliotecas escritas de nuevo. Una fila cuyo control no se cumple es una ejecución de
búsqueda, muestre lo que muestre; en una máquina casi sin carga ajena eso sigue siendo más de la
mitad de las filas con las bibliotecas sacadas, la mayoría de ellas las peticiones de 0.15 a 0.5 ms:
los mismos bytes distan allí hasta un 18.6 por ciento (`waiting.rs` en la primera medición). La
mediana de las medianas de tres ejecuciones por turnos con la más baja y la más alta, milisegundos,
menos es mejor, bibliotecas sacadas; la primera medición:

| Medición | Muestras | 0.1.48, mediana de tres ejecuciones | 0.1.49, mediana de tres ejecuciones | 0.1.49 frente a 0.1.48, por ciento | el mismo programa dos veces, por ciento | cuenta como |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.486 (7.064 a 7.548) | 7.138 (7.083 a 7.144) | -4.6 | -3.7 | ejecución de búsqueda |
| primera petición de un proceso nuevo | 20 | 41.294 (34.593 a 41.975) | 34.913 (34.591 a 36.191) | -15.5 | -2.0 | evidencia¹ |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.175 (0.167 a 0.190) | 0.190 (0.151 a 0.206) | +8.6 | -4.1 | ejecución de búsqueda |
| petición después de una edición, 7 líneas | 300 | 6.514 (6.496 a 6.627) | 6.558 (6.345 a 6.569) | +0.7 | -0.3 | evidencia |
| petición después de una edición, 59 líneas | 300 | 8.224 (8.126 a 8.283) | 8.245 (8.072 a 8.270) | +0.3 | -0.1 | evidencia |
| petición después de una edición, error de tipos | 300 | 10.653 (10.652 a 10.747) | 10.580 (10.138 a 10.640) | -0.7, intervalos separados | +0.7 | evidencia |
| petición fib(27) interpretada | 30 | 32.767 (32.539 a 33.026) | 31.471 (31.464 a 32.509) | -4.0, intervalos separados | +2.1 | ejecución de búsqueda |
| fib(27) Rust nativo, en el proceso | 300 | 0.548 (0.533 a 0.562) | 0.561 (0.550 a 0.565) | +2.4 | +0.0 | evidencia |
| petición detenida por el límite de pasos | 10 | 500.750 (498.888 a 502.737) | 490.051 (487.653 a 494.233) | -2.1, intervalos separados | -0.6 | evidencia |
| petición después de una edición, 196 líneas | 300 | 36.627 (36.046 a 37.035) | 36.317 (35.871 a 36.594) | -0.8 | +0.2 | evidencia |
| petición después de una edición de un módulo, 101 líneas | 300 | 25.338 (25.137 a 26.095) | 25.312 (24.576 a 25.317) | -0.1 | +0.7 | evidencia |
| formulario que guarda un expediente (`sync_all`) | 300 | 144.784 (133.569 a 155.947) | 155.921 (144.837 a 157.120) | +7.7 | -8.4 | ejecución de búsqueda |
| formulario para un expediente que ya está guardado | 300 | 0.440 (0.438 a 0.448) | 0.429 (0.418 a 0.436) | -2.5, intervalos separados | -2.2 | ejecución de búsqueda |
| lista leída del almacén | 300 | 0.416 (0.396 a 0.428) | 0.394 (0.393 a 0.394) | -5.3, intervalos separados | -9.1 | ejecución de búsqueda |
| `doubled.rs` | 2,000 | 0.166 (0.163 a 0.184) | 0.166 (0.159 a 0.185) | +0.0 | +14.0 | ejecución de búsqueda |
| `numbers.rs` | 2,000 | 0.461 (0.457 a 0.500) | 0.451 (0.450 a 0.495) | -2.2 | -6.7 | ejecución de búsqueda |
| `shapes.rs` | 2,000 | 0.378 (0.370 a 0.379) | 0.372 (0.370 a 0.410) | -1.6 | -8.6 | ejecución de búsqueda |
| `collections.rs` | 2,000 | 1.031 (1.019 a 1.036) | 1.021 (1.018 a 1.093) | -1.0 | -5.5 | ejecución de búsqueda |
| `abstractions.rs` | 2,000 | 0.387 (0.374 a 0.389) | 0.383 (0.378 a 0.390) | -1.0 | -3.8 | ejecución de búsqueda |
| `system.rs` | 2,000 | 0.483 (0.480 a 0.486) | 0.487 (0.484 a 0.493) | +0.8 | -8.1, intervalos separados | ejecución de búsqueda |
| `waiting.rs` | 2,000 | 0.250 (0.221 a 0.259) | 0.225 (0.224 a 0.233) | -10.0 | -18.6 | ejecución de búsqueda |
| `details.rs` | 2,000 | 0.826 (0.802 a 0.844) | 0.800 (0.798 a 0.815) | -3.1 | +2.8 | ejecución de búsqueda |
| `math.rs` | 2,000 | 3.264 (3.168 a 3.366) | 3.128 (3.110 a 3.159) | -4.2, intervalos separados | +0.6 | evidencia |
| `integers.rs` | 2,000 | 8.425 (8.307 a 8.471) | 8.443 (8.292 a 8.462) | +0.2 | +0.7 | evidencia |
| `vorgaenge.rs` con `records.rs` | 2,000 | 0.328 (0.320 a 0.343) | 0.337 (0.331 a 0.338) | +2.7 | -5.6 | ejecución de búsqueda |

¹ El control se cumple, pero la distancia no viene de la versión: la primera petición de un proceso
nuevo tiene dos niveles en estas tablas, de unos 34.6 a 36.2 ms y de unos 40.3 a 42.0 ms. Aquí dos
de las tres ejecuciones de la 0.1.48 quedaron en el más alto; en la segunda medición lo hicieron dos
de las tres ejecuciones de la 0.1.49.

La segunda medición:

| Medición | Muestras | 0.1.48, mediana de tres ejecuciones | 0.1.49, mediana de tres ejecuciones | 0.1.49 frente a 0.1.48, por ciento | el mismo programa dos veces, por ciento | cuenta como |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.114 (7.060 a 7.168) | 7.403 (7.054 a 7.698) | +4.1 | -1.7 | evidencia² |
| primera petición de un proceso nuevo | 20 | 35.223 (34.318 a 35.957) | 40.324 (35.489 a 40.542) | +14.5 | +2.5 | ejecución de búsqueda |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.194 (0.153 a 0.206) | 0.190 (0.189 a 0.210) | -2.1 | -15.5 | ejecución de búsqueda |
| petición después de una edición, 7 líneas | 300 | 6.556 (6.482 a 6.571) | 6.463 (6.461 a 6.601) | -1.4 | -2.2 | ejecución de búsqueda |
| petición después de una edición, 59 líneas | 300 | 8.264 (8.222 a 8.268) | 8.252 (8.233 a 8.290) | -0.1 | -0.1 | evidencia |
| petición después de una edición, error de tipos | 300 | 10.654 (10.643 a 10.803) | 10.623 (10.369 a 10.718) | -0.3 | -0.1 | evidencia |
| petición fib(27) interpretada | 30 | 32.810 (32.621 a 33.240) | 31.577 (31.152 a 31.767) | -3.8, intervalos separados | -2.6 | ejecución de búsqueda |
| fib(27) Rust nativo, en el proceso | 300 | 0.559 (0.544 a 0.575) | 0.553 (0.537 a 0.575) | -1.1 | +2.1 | ejecución de búsqueda |
| petición detenida por el límite de pasos | 10 | 507.737 (495.259 a 510.564) | 488.353 (488.145 a 488.655) | -3.8, intervalos separados | -1.4 | evidencia |
| petición después de una edición, 196 líneas | 300 | 36.503 (36.115 a 36.812) | 36.499 (36.224 a 36.788) | -0.0 | +1.1 | evidencia |
| petición después de una edición de un módulo, 101 líneas | 300 | 25.211 (25.194 a 25.275) | 25.223 (25.202 a 25.388) | +0.0 | +1.6 | evidencia |
| formulario que guarda un expediente (`sync_all`) | 300 | 166.850 (133.955 a 167.046) | 167.250 (155.888 a 168.582) | +0.2 | -0.0 | evidencia |
| formulario para un expediente que ya está guardado | 300 | 0.423 (0.421 a 0.424) | 0.431 (0.431 a 0.452) | +1.9, intervalos separados | +3.6 | ejecución de búsqueda |
| lista leída del almacén | 300 | 0.393 (0.391 a 0.436) | 0.388 (0.381 a 0.427) | -1.3 | +5.6 | ejecución de búsqueda |
| `doubled.rs` | 2,000 | 0.171 (0.170 a 0.172) | 0.191 (0.188 a 0.194) | +11.7, intervalos separados | +3.6 | ejecución de búsqueda |
| `numbers.rs` | 2,000 | 0.451 (0.446 a 0.500) | 0.454 (0.446 a 0.465) | +0.7 | +0.9, intervalos separados | ejecución de búsqueda |
| `shapes.rs` | 2,000 | 0.377 (0.371 a 0.416) | 0.364 (0.364 a 0.372) | -3.4 | -2.9 | ejecución de búsqueda |
| `collections.rs` | 2,000 | 1.077 (1.027 a 1.089) | 1.022 (1.016 a 1.097) | -5.1 | +0.6 | evidencia |
| `abstractions.rs` | 2,000 | 0.381 (0.378 a 0.383) | 0.382 (0.381 a 0.387) | +0.3 | -1.3 | evidencia |
| `system.rs` | 2,000 | 0.487 (0.482 a 0.529) | 0.484 (0.479 a 0.492) | -0.6 | -0.2 | evidencia |
| `waiting.rs` | 2,000 | 0.257 (0.229 a 0.264) | 0.228 (0.226 a 0.254) | -11.3 | -5.2 | ejecución de búsqueda |
| `details.rs` | 2,000 | 0.809 (0.801 a 0.824) | 0.824 (0.794 a 0.849) | +1.9 | -0.4 | evidencia |
| `math.rs` | 2,000 | 3.267 (3.240 a 3.271) | 3.224 (3.214 a 3.339) | -1.3 | -2.3 | ejecución de búsqueda |
| `integers.rs` | 2,000 | 8.479 (8.248 a 8.546) | 8.778 (8.588 a 8.993) | +3.5, intervalos separados | -0.5 | evidencia |
| `vorgaenge.rs` con `records.rs` | 2,000 | 0.379 (0.360 a 0.379) | 0.352 (0.348 a 0.353) | -7.1, intervalos separados | +8.7 | ejecución de búsqueda |

² El control se cumple, pero la fila no muestra ninguna dirección: la misma fila da -4.6 por ciento
en la primera medición, donde su control no se cumple, y +0.1 y -1.3 por ciento con las bibliotecas
escritas.

- **fib(27) queda por debajo de la 0.1.48 en las cuatro tablas,** de un 1.4 a un 4.0 por ciento, con
  intervalos separados, como en las rondas de arriba; el control de esta forma se cumple para ella
  en las dos tablas con las bibliotecas escritas (0.4 y 0.5 por ciento entre los mismos bytes) y no
  en las dos con las bibliotecas sacadas (2.1 y 2.6 por ciento). La petición detenida por el límite
  de pasos queda de un 1.6 a un 3.8 por ciento por debajo, y su control se cumple en las cuatro
  tablas (de 0.6 a 2.0 por ciento). Ninguna de las dos se llama una ganancia: `src` no cambia en
  este camino, y no se buscó ninguna causa.
- **La primera petición de un proceso nuevo tiene dos niveles y no muestra ninguna dirección.** Con
  las bibliotecas sacadas una ejecución queda en unos 35 ms o en unos 41 ms, y las filas dan -15.5 y
  +14.5 por ciento porque el nivel más alto le tocó a la 0.1.48 en la primera medición y a la 0.1.49
  en la segunda: no dicen nada sobre las versiones. Con las bibliotecas escritas dan +1.0 por ciento
  con intervalos separados, 33.099 junto a 32.770 ms, donde el control distó un 1.8 por ciento, y
  +0.6 por ciento, 34.238 junto a 34.039 ms, donde el control no se cumple. El 2.1 a 2.6 por ciento
  que la sección de la 0.1.48 encontró frente a la 0.1.47 no se confirma ni se refuta con esto. M20
  en `CONTRIBUTING.md` sigue abierto, y los dos niveles, cuya causa no se sabe, son su parte nueva.
- **Las peticiones tras una edición no muestran ninguna diferencia:** para 7 líneas +0.7, -0.5, -1.4
  y +0.8 por ciento en las cuatro tablas, para 196 líneas -0.8, -0.7, -0.0 y -0.1 por ciento, para
  el módulo -0.1, +0.7, +0.0 y -0.7 por ciento. El atasco del disco y los dos niveles que la sección
  de la 0.1.48 describe para estas filas no aparecieron.
- **El arranque del proceso hasta que el puerto está abierto:** -4.6 y +4.1 por ciento con las
  bibliotecas sacadas, +0.1 y -1.3 por ciento con ellas escritas, de 7.009 a 7.486 ms en cada
  mediana. Ninguna dirección.
- **Con las bibliotecas escritas de nuevo antes de cada ejecución** las tablas son
  `table-a-written.txt` y `table-b-written.txt` junto a la salida en bruto.

Las fases que miden un solo programa no tienen un segundo brazo y por tanto ningún control. La
primera medición se ejecutó casi sin carga ajena y el final de la segunda bajo ella, como se dijo
arriba:

- **`endurance`, seis ejecuciones:** una preparación de 196 líneas tarda de 35.7 a 36.4 ms de
  mediana con un cliente y de 36.0 a 38.4 ms con cuatro clientes en cuatro páginas, y de 99.3 a
  103.6 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un cliente el
  proceso de análisis retiene de 52.4 a 63.6 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas en ambas mediciones, el proceso de
  análisis 106.2 y 113.3 MiB con la 0.1.49 y 107.0 y 105.9 MiB con la 0.1.48.
- **La ejecución larga, cuatro clientes en cuatro páginas:** 100,000 preparaciones con la 0.1.49 y
  20,000 con la 0.1.48, como hace la fase. Tras 20,000 preparaciones el servidor y sus cuatro
  procesos de análisis retienen 227.5 y 238.0 MiB de memoria anónima con la 0.1.49 junto a 222.9 y
  220.2 MiB con la 0.1.48 en las mismas dos mediciones: un 2 y un 8 por ciento más, con los dos
  valores de la 0.1.49 a 10.5 MiB de distancia y los de la 0.1.48 a 2.7 MiB; el valor más alto de la
  0.1.48 en la primera medición fue de 239.1 MiB, a las 12,000 preparaciones. Dos ejecuciones de
  cada versión ni muestran una diferencia ni la descartan. Tras 100,000 preparaciones la 0.1.49
  retiene 246.2 y 252.3 MiB, con el valor más alto al final en la primera medición y 253.7 MiB a las
  96,000 en la segunda. La 0.1.48 no se ejecutó hasta ahí en esta medición; su sección da 235.0 y
  248.8 MiB, medidos bajo otro kernel y bajo la carga ajena, y los dos no se pueden poner uno junto
  a otro. Abierto como M21 en `CONTRIBUTING.md`.
- **La interfaz, tres ejecuciones de la primera medición:** la primera petición tras un cambio de la
  página de 8 líneas tarda de 6.072 a 7.050 ms de mediana en las cuatro vías, con una ejecución de
  la interfaz sobre HTTP en 12.468 ms; la de la página de 196 líneas de 33.446 a 35.639 ms, con una
  ejecución sobre MCP por la entrada estándar en 46.201 ms. En la segunda medición, cuya tercera
  ejecución quedó bajo la carga ajena, los intervalos son de 5.865 a 41.959 ms y de 34.241 a 44.562
  ms.
- **El playground, tres ejecuciones de 15 sesiones en la primera medición:** un guardado hasta que
  la vista previa lo muestra tarda de 21.49 a 21.69 ms de mediana; ambos procesos de una sesión
  retienen de 133.6 a 133.7 MiB tras su primera vista previa, donde la sección de la 0.1.48 da de
  133.4 a 133.6 MiB. Medido con la compilación de release del checkout, como hace la fase. Bajo la
  carga ajena de la segunda medición: de 20.60 a 22.92 ms.
- **Un proyecto con un crate, tres ejecuciones en la primera medición:** el primer arranque prepara
  las dependencias en 375 a 516 ms, los arranques posteriores tardan de 132.84 a 136.73 ms; la
  petición tras un cambio de la página tarda de 6.68 a 7.24 ms de mediana, tras un cambio de
  `Cargo.toml` de 133.08 a 137.00 ms. Con un paquete de otras comprobaciones de desbordamiento la
  primera preparación tarda de 696 a 707 ms, los arranques posteriores de 250.64 a 258.41 ms y la
  petición tras un cambio de `Cargo.toml` de 249.06 a 252.19 ms. Bajo la carga ajena de la segunda
  medición las mismas filas dan de 599 a 933 ms, de 150.76 a 395.29 ms, de 8.49 a 9.17 ms y de
  167.63 a 176.59 ms, y no dicen nada sobre la versión. **No medido por separado:** lo que cuestan
  la nueva comprobación de la carpeta de un proyecto y la eliminación de las ejecuciones de
  servidores terminados en la primera preparación de un servidor; están dentro de estas filas, que
  no tienen un segundo brazo.

### El arranque de la 0.1.49

La fase `pause`, 15 arranques por pausa antes de la primera petición, medianas en milisegundos,
menos es mejor, sin un control propio; en los dos controles los dos archivos de la 0.1.48 dieron
34.4 y 31.9 ms y 33.2 y 34.5 ms sin pausa y de 21.2 a 23.4 ms con una:

| Pausa antes de la primera petición, s | 0.1.48, primera medición | 0.1.49, primera medición | 0.1.48, segunda medición | 0.1.49, segunda medición |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 35.0 | 37.3 | 34.5 | 34.4 |
| 0.2 | 23.1 | 23.1 | 22.9 | 23.1 |
| 0.5 | 23.1 | 23.2 | 23.3 | 22.8 |
| 1.0 | 23.2 | 23.1 | 23.1 | 23.0 |

Sin pausa la 0.1.49 da 37.3 junto a 35.0 ms en la primera medición y 34.4 junto a 34.5 ms en la
segunda, y los dos archivos de la 0.1.48 distaron 2.5 ms en el primer control. No se muestra ninguna
diferencia entre las versiones.

## 0.1.48

La 0.1.48 permite que una página espere un tiempo en Linux (`thread::sleep`, `park_timeout`,
`Condvar::wait_timeout`, `recv_timeout`), responde `available_parallelism` y escribe la línea de
`cache prune` antes de eliminar una carpeta. Nada de ello está en el camino de una petición que no
espera. Medida el 2026-12-31 con el programa instalado desde el crate empaquetado, 2,894,088 bytes
(sha256 `e5591899024984dd`, los mismos bytes desde el checkout y desde `cargo install --path`),
frente a la 0.1.47 tal como se instala desde crates.io, 2,872,176 bytes (sha256 `4c8659e5772fe3b7`).

**La máquina no estaba en reposo, como para la 0.1.47, y ningún número de esta sección se puede
comparar con un número de una sección anterior a la 0.1.47.** Otro usuario de la máquina ejecutó
durante todo el día una carga constante de unos 16 en 32 procesadores lógicos; la carga fue de 17.6
a 25.7 durante las rondas por turnos de la tarde y la presión del disco del 4.4 al 16.4 por ciento
durante 300 s, más alta que el día anterior; la ejecución cruzada de la noche tuvo una carga de 16.1
a 17.8 y casi ninguna presión del disco, y la medición completa entre ambas se describe con sus
propios números. Una comparación cuenta por el control en la propia medición, como en la sección
de la 0.1.47: los mismos bytes se ejecutan como dos archivos, y los dos distan como máximo un 2 por
ciento con intervalos que se solapan. Y por la regla que esta versión es la primera en seguir
(`CONTRIBUTING.md`, «Profiles»): un control es un sorteo, así que una diferencia que nombra un
documento se mide en dos ejecuciones con carpetas creadas de nuevo.

### Los programas instalados por turnos en la 0.1.48

| | |
| --- | --- |
| Fecha | 2026-12-31, de 14:52 a 15:00 y de 15:00 a 15:08 |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir» |
| Programas | la 0.1.40 y la 0.1.47 tal como se instalan desde crates.io; una copia del archivo de la 0.1.47; la 0.1.48 instalada desde su crate empaquetado fuera del checkout; una copia de su archivo; cada uno copiado a una ruta de la misma longitud |
| Carga | `fib(27)`, 30 peticiones; 5 peticiones que termina el límite de pasos; 300 peticiones de `/vorgaenge?status=offen` (`vorgaenge.rs` con `records.rs`); cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | dos ejecuciones con carpetas creadas de nuevo, cada una con una ronda que no cuenta y 15 rondas en un orden sorteado de nuevo en cada ronda (semillas 20261231 y 20270101, anotadas antes); la mediana de las medianas de las rondas, para fib(27) con la ronda más baja y la más alta |
| La máquina | carga ajena constante: de 17.9 a 22.1 en la primera ejecución, de 17.9 a 22.6 en la segunda; presión del disco del 10.3 al 16.4 y del 9.0 al 10.7 por ciento durante 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Milisegundos, menos es mejor:

| Programa | fib(27), primera ejecución | segunda ejecución | límite de pasos, primera ejecución | segunda ejecución | `vorgaenge.rs`, primera ejecución | segunda ejecución |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 tal como se instala | 32.972 (32.700 a 36.607) | 32.858 (32.684 a 48.942) | 510.640 | 508.179 | 0.477 | 0.475 |
| 0.1.47 tal como se instala | 33.967 (33.445 a 42.267) | 33.960 (33.302 a 47.552) | 522.509 | 522.178 | 0.477 | 0.477 |
| 0.1.47, una copia del mismo archivo | 33.799 (33.467 a 47.634) | 33.829 (33.399 a 50.761) | 520.960 | 521.617 | 0.478 | 0.482 |
| 0.1.48 desde su crate empaquetado | 32.957 (32.650 a 44.840) | 32.871 (32.622 a 48.757) | 509.118 | 513.030 | 0.475 | 0.475 |
| 0.1.48, una copia del mismo archivo | 32.977 (32.616 a 46.204) | 32.927 (32.591 a 34.420) | 510.972 | 509.588 | 0.477 | 0.475 |

- **El control se cumple en ambas ejecuciones.** Los dos archivos de la 0.1.47 distan un 0.5 y un
  0.4 por ciento para fib(27) y un 0.3 y un 0.1 por ciento para el límite de pasos; los dos archivos
  de la 0.1.48 distan un 0.06 y un 0.17 por ciento para fib(27) y un 0.4 y un 0.7 por ciento para el
  límite de pasos. Todos los intervalos se solapan.
- **fib(27):** la 0.1.48 queda un 3.0 y un 3.2 por ciento por debajo de la 0.1.47 tal como se
  instala, en ambas ejecuciones, y a menos de un 0.05 por ciento de la versión fija 0.1.40 (un 0.05
  por debajo y un 0.04 por encima). Eso está por debajo del umbral del 4 por ciento, y no se llama
  una ganancia: nada en la 0.1.48 cambia este camino, y la sección «Lo que vale la longitud de un
  texto en el programa» muestra compilaciones de una misma fuente que distan un 1.6 por ciento.
- **La petición detenida por el límite de pasos:** un 2.6 y un 1.7 por ciento por debajo de la
  0.1.47, un 0.3 por ciento por debajo y un 1.0 por ciento por encima de la 0.1.40.
- **La 0.1.47 tal como se instala desde crates.io queda aquí un 3.0 y un 3.4 por ciento por encima
  de la 0.1.40 para fib(27).** La sección de la 0.1.47 midió el programa desde su crate empaquetado,
  2,872,096 bytes, y lo encontró un 0.2 y un 1.2 por ciento por encima de la 0.1.40; el programa que
  entrega crates.io tiene 2,872,176 bytes, y esta es su primera medición en rondas. Sigue por debajo
  del 4 por ciento, y se nombra porque es mayor que lo que dice la sección de la 0.1.47.
- **`vorgaenge.rs`:** de 0.475 a 0.482 ms con cada programa, con los mismos 9957 pasos.
- Rondas sueltas quedan altas en ambas ejecuciones, hasta 50.761 ms para fib(27) y 801.156 ms en el
  límite de pasos. No mueven las medianas de las rondas.

### La petición tras una edición por turnos en la 0.1.48

| | |
| --- | --- |
| Fecha | 2026-12-31, de 15:09 a 15:32 y de 15:33 a 16:11 |
| Programas | la 0.1.47 tal como se instala desde crates.io, una copia de su archivo, la 0.1.48 desde su crate empaquetado, una copia de su archivo; cada uno en una ruta de la misma longitud |
| Carga | como en la sección de la 0.1.47: 100 peticiones tras una edición de `doubled.rs` (7 líneas), de `scope.rs` (59 líneas) y de `abstractions.rs` (196 líneas); 100 tras una edición de `records.rs` junto a `vorgaenge.rs`; 20 tras una edición de la página del proyecto de `research/2026-12-04-first-crate/`; un servidor arrancado de nuevo para cada uno de los tres en cada ronda; una carpeta de la página para todos los programas, las carpetas de caché con nombres de la misma longitud |
| Ejecuciones | dos ejecuciones con carpetas creadas de nuevo, cada una con una ronda que no cuenta y 30 rondas en un orden sorteado de nuevo en cada ronda (semillas 20261231 y 20270101); la mediana de las medianas de las rondas con la ronda más baja y la más alta |
| La máquina | carga ajena constante de 17.6 a 25.7 en la primera ejecución y de 18.1 a 22.3 en la segunda; presión del disco del 4.4 al 9.0 y del 5.3 al 10.1 por ciento durante 300 s (`research/2026-12-30-0.1.48/measurement/`) |

Milisegundos, menos es mejor; primera ejecución:

| Petición tras una edición de | 0.1.47 | 0.1.47, copia | 0.1.48 | 0.1.48, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 6.238 (5.525 a 8.105) | 6.837 (5.706 a 8.378) | 6.626 (5.347 a 8.509) | 6.467 (5.703 a 7.918) |
| 59 líneas | 7.718 (6.685 a 10.099) | 8.105 (7.147 a 10.802) | 7.893 (6.907 a 10.800) | 7.912 (6.937 a 10.122) |
| 196 líneas | 34.393 (28.585 a 44.378) | 36.573 (30.346 a 48.359) | 35.478 (29.028 a 46.297) | 35.898 (29.569 a 45.470) |
| un módulo, página y módulo de 101 líneas | 23.852 (19.516 a 29.084) | 24.750 (21.150 a 30.453) | 24.598 (20.929 a 60.544) | 24.973 (20.631 a 30.468) |
| la página de un proyecto con un crate | 7.140 (6.271 a 9.705) | 7.271 (6.553 a 9.547) | 7.221 (6.302 a 9.170) | 7.206 (6.407 a 9.501) |

Segunda ejecución:

| Petición tras una edición de | 0.1.47 | 0.1.47, copia | 0.1.48 | 0.1.48, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 5.999 (5.549 a 6.422) | 6.016 (5.726 a 6.616) | 5.975 (5.647 a 7.086) | 6.014 (5.773 a 7.619) |
| 59 líneas | 7.325 (6.922 a 8.263) | 7.460 (7.117 a 8.863) | 7.489 (6.962 a 9.351) | 7.413 (7.013 a 9.528) |
| 196 líneas | 30.109 (28.351 a 38.982) | 32.194 (29.164 a 41.898) | 32.446 (28.884 a 43.643) | 32.048 (28.927 a 34.122) |
| un módulo, página y módulo de 101 líneas | 20.234 (19.420 a 28.833) | 21.309 (19.621 a 27.953) | 20.996 (19.801 a 28.452) | 21.658 (19.744 a 22.615) |
| la página de un proyecto con un crate | 6.701 (6.395 a 8.771) | 6.860 (6.445 a 7.529) | 6.860 (6.345 a 7.888) | 6.852 (6.619 a 7.476) |

Distancias de las medianas en por ciento, primera ejecución y segunda ejecución:

| Petición tras una edición de | 0.1.47, su copia frente a ella | 0.1.48, su copia frente a ella | 0.1.48 frente a la 0.1.47 | 0.1.48 frente a la copia de la 0.1.47 |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | +9.60 y +0.28 | -2.40 y +0.65 | +6.22 y -0.40 | -3.09 y -0.68 |
| 59 líneas | +5.01 y +1.84 | +0.24 y -1.01 | +2.27 y +2.24 | -2.62 y +0.39 |
| 196 líneas | +6.34 y +6.92 | +1.18 y -1.23 | +3.15 y +7.76 | -2.99 y +0.78 |
| un módulo, página y módulo de 101 líneas | +3.76 y +5.31 | +1.52 y +3.15 | +3.13 y +3.77 | -0.61 y -1.47 |
| la página de un proyecto con un crate | +1.83 y +2.37 | -0.21 y -0.12 | +1.13 y +2.37 | -0.69 y +0.00 |

- **El control no se cumple, en ninguna de las dos ejecuciones.** Los dos archivos de la 0.1.47
  distan hasta un 9.60 por ciento en la primera ejecución y hasta un 6.92 por ciento en la segunda,
  y para 196 líneas en ambas. Por la regla, ambas ejecuciones son ejecuciones de búsqueda.
- **No se muestra ninguna diferencia entre la 0.1.47 y la 0.1.48.** La 0.1.48 queda entre un 0.40
  por ciento por debajo y un 7.76 por ciento por encima de la 0.1.47, y entre un 3.09 por ciento por
  debajo y un 0.78 por ciento por encima de la copia de la 0.1.47: dentro de la distancia de la
  0.1.47 a sí misma. No se afirma ni una ganancia ni una pérdida.
- **Lo que estas dos ejecuciones no descartan:** una diferencia hasta el tamaño del control, de
  alrededor de un 10 por ciento para las páginas pequeñas y de alrededor de un 7 por ciento para 196
  líneas.
- **Un brazo queda bajo durante toda una ejecución, dos veces el mismo.** La 0.1.47 tal como se
  instala queda por debajo de su propia copia para cada página en ambas ejecuciones. Eso es lo que
  describe M19 en `CONTRIBUTING.md`: un brazo puede llevar varios por ciento a lo largo de una
  ejecución que no son ni sus bytes ni sus rutas.

### La petición tras una edición, programas y carpetas cruzados, en la 0.1.48

Como las dos ejecuciones de arriba no se cumplieron, se fijó un intento más antes de ejecutarlo, con
su lectura y lo que contaría: un brazo es un programa y sus carpetas, así que los dos se cruzaron.
Cuatro programas y cuatro puestos, siendo un puesto una carpeta de caché y las carpetas de las
páginas; ocho cuadrados latinos, de modo que en 32 rondas cada programa se ejecutó 8 veces en cada
puesto; el orden de las rondas, el orden dentro de una ronda y los cuadrados sorteados con la
semilla 20270102, anotada antes; un cuadrado que no cuenta, en el que cada programa preparó su
biblioteca en cada puesto; un servidor arrancado de nuevo para cada página como antes. Para contar
como evidencia: ambos pares de los mismos bytes como máximo a un 2 por ciento de distancia con
intervalos que se solapan, para 7 líneas, 196 líneas y el módulo. 2026-12-31, de 22:00 a 22:22,
carga ajena constante de 16.1 a 17.8, casi ninguna presión del disco (como máximo un 0.1 por ciento
durante 60 s), que las dos ejecuciones de arriba no tenían
(`research/2026-12-30-0.1.48/measurement/crossed.txt`).

La mediana de 32 rondas con la más baja y la más alta, milisegundos, menos es mejor:

| Petición tras una edición de | 0.1.47 | 0.1.47, copia | 0.1.48 | 0.1.48, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 5.793 (5.329 a 8.281) | 5.758 (5.427 a 7.336) | 5.814 (5.521 a 7.923) | 5.840 (5.568 a 7.867) |
| 59 líneas | 7.114 (6.704 a 9.817) | 7.099 (6.770 a 8.770) | 7.156 (6.765 a 9.520) | 7.193 (6.810 a 9.634) |
| 196 líneas | 30.271 (28.689 a 43.315) | 30.319 (28.663 a 40.974) | 30.319 (28.832 a 43.849) | 30.474 (28.943 a 44.068) |
| un módulo, página y módulo de 101 líneas | 21.097 (19.508 a 28.513) | 21.012 (19.696 a 28.693) | 21.144 (19.797 a 29.862) | 21.123 (19.738 a 29.335) |
| la página de un proyecto con un crate | 6.543 (6.192 a 8.091) | 6.518 (6.323 a 8.618) | 6.542 (6.353 a 8.000) | 6.546 (6.374 a 8.683) |

Distancias de las medianas en por ciento:

| Petición tras una edición de | 0.1.47, su copia frente a ella | 0.1.48, su copia frente a ella | 0.1.48 frente a la 0.1.47 | 0.1.48, copia, frente a la 0.1.47, copia |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | -0.60 | +0.45 | +0.36 | +1.42 |
| 59 líneas | -0.21 | +0.52 | +0.59 | +1.32 |
| 196 líneas | +0.16 | +0.51 | +0.16 | +0.51 |
| un módulo, página y módulo de 101 líneas | -0.40 | -0.10 | +0.22 | +0.53 |
| la página de un proyecto con un crate | -0.38 | +0.06 | -0.02 | +0.43 |

La mediana de las 32 rondas que vio cada puesto, sobre los cuatro programas:

| Petición tras una edición de | puesto 0 | puesto 1 | puesto 2 | puesto 3 | el más alto frente al más bajo, por ciento |
| --- | ---: | ---: | ---: | ---: | ---: |
| 7 líneas | 5.800 | 5.810 | 5.800 | 5.784 | 0.45 |
| 59 líneas | 7.127 | 7.143 | 7.106 | 7.119 | 0.52 |
| 196 líneas | 30.500 | 30.214 | 30.128 | 30.438 | 1.23 |
| un módulo, página y módulo de 101 líneas | 21.196 | 21.033 | 21.017 | 21.175 | 0.85 |
| la página de un proyecto con un crate | 6.544 | 6.555 | 6.528 | 6.520 | 0.54 |

- **El control se cumple para las cinco.** Ambos pares de los mismos bytes distan como máximo un
  0.60 por ciento, y cada intervalo se solapa.
- **La 0.1.48 frente a la 0.1.47:** entre un 0.02 por ciento por debajo y un 1.42 por ciento por
  encima, sobre los cuatro emparejamientos de un archivo de una versión con un archivo de la otra.
  Para la petición tras una edición no se muestra ninguna diferencia; el emparejamiento más alto
  queda por debajo del 2 por ciento fijado como condición.
- **Ningún puesto queda aparte:** los cuatro puestos difieren como máximo un 1.23 por ciento (196
  líneas). En esta ejecución el efecto de M19 no apareció, ni con un programa ni con una carpeta; se
  ejecutó sin presión sobre el disco, así que no dice qué llevó el 6 a 10 por ciento de un brazo en
  las dos ejecuciones de arriba.

### La medición completa de la 0.1.48

Cada fase de `measure.py` se ejecutó dos veces, cada vez en un checkout creado de nuevo para ella
con una carpeta de caché propia, sobre `eb81b35c`: un control de 17:05 a 17:39 y la medición de
17:43 a 19:16, después un control de 19:33 a 20:10 y la medición de 20:10 a 22:00 el 2026-12-31. Los
programas son la 0.1.47 tal como se instala desde crates.io y la 0.1.48 desde su crate empaquetado,
en rutas de la misma longitud; el control es la 0.1.47 frente a una copia de su archivo. Iniciada a
través de `research/2026-12-30-0.1.47/measurement/measure047.py` con `--load 24`, como para la
0.1.47. El registro nombra lo que usaron otros procesos en cada ejecución: de 13.2 a 15.1
procesadores en las 30 ejecuciones de la primera medición y de 13.2 a 16.2 en las de la segunda, de
14.5 a 15.2 y de 14.1 a 15.3 en las 12 ejecuciones de cada control.

Un primer control a las 16:14 terminó al cabo de 11 minutos sin una sola tabla: una salvaguarda
añadida en esta versión a las utilidades de las pruebas había roto las dos pruebas que inicia la
medición (véase «Errores» en el changelog). Se repararon en `eb81b35c`, en tres líneas de dos
pruebas; `src` es el de `a3d7b138`, y el programa medido es el del crate empaquetado.

Con tres ejecuciones el control se cumple para 10 de las 25 filas en la primera medición y para 13
en la segunda con las bibliotecas sacadas de la caché de páginas antes de cada ejecución, y para 13
y 11 con las bibliotecas escritas de nuevo. Una fila cuyo control no se cumple es una ejecución de
búsqueda, muestre lo que muestre. La mediana de las medianas de tres ejecuciones por turnos con la
más baja y la más alta, milisegundos, menos es mejor, bibliotecas sacadas; la primera medición:

| Medición | Muestras | 0.1.47, mediana de tres ejecuciones | 0.1.48, mediana de tres ejecuciones | 0.1.48 frente a 0.1.47, por ciento | el mismo programa dos veces, por ciento | cuenta como |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.368 (7.139 a 8.829) | 8.605 (7.253 a 8.649) | +16.8 | +0.4 | evidencia¹ |
| primera petición de un proceso nuevo | 20 | 34.675 (33.704 a 35.495) | 35.410 (34.716 a 35.776) | +2.1 | +0.8 | evidencia |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.165 (0.160 a 0.171) | 0.168 (0.167 a 0.175) | +1.8 | +7.0 | ejecución de búsqueda |
| petición después de una edición, 7 líneas | 300 | 6.351 (6.157 a 6.357) | 6.417 (6.295 a 6.743) | +1.0 | -1.6 | evidencia |
| petición después de una edición, 59 líneas | 300 | 7.988 (7.492 a 8.171) | 8.213 (8.042 a 8.642) | +2.8 | -0.7 | evidencia |
| petición después de una edición, error de tipos | 300 | 10.283 (10.085 a 10.805) | 10.293 (10.257 a 11.130) | +0.1 | -0.7 | evidencia |
| petición fib(27) interpretada | 30 | 34.406 (34.311 a 35.773) | 33.149 (32.995 a 33.297) | -3.7, intervalos separados | +3.4, intervalos separados | ejecución de búsqueda |
| fib(27) Rust nativo, en el proceso | 300 | 0.652 (0.605 a 0.665) | 0.609 (0.606 a 0.658) | -6.6 | -7.5 | ejecución de búsqueda |
| petición detenida por el límite de pasos | 10 | 533.482 (518.783 a 548.783) | 536.811 (511.464 a 561.557) | +0.6 | +1.1, intervalos separados | ejecución de búsqueda |
| petición después de una edición, 196 líneas | 300 | 37.054 (31.819 a 37.065) | 39.376 (36.508 a 39.474) | +6.3 | +0.7 | evidencia² |
| petición después de una edición de un módulo, 101 líneas | 300 | 25.570 (22.428 a 25.644) | 26.299 (25.401 a 26.413) | +2.9 | -6.8 | ejecución de búsqueda |
| formulario que guarda un expediente (`sync_all`) | 300 | 155.896 (144.906 a 166.846) | 167.013 (155.849 a 167.110) | +7.1 | +27.1 | ejecución de búsqueda |
| formulario para un expediente que ya está guardado | 300 | 0.423 (0.419 a 0.459) | 0.418 (0.409 a 0.439) | -1.2 | +10.0 | ejecución de búsqueda |
| lista leída del almacén | 300 | 0.402 (0.399 a 0.435) | 0.414 (0.382 a 0.418) | +3.0 | +2.8 | ejecución de búsqueda |
| `doubled.rs` | 2,000 | 0.169 (0.169 a 0.174) | 0.163 (0.153 a 0.186) | -3.6 | -10.6 | ejecución de búsqueda |
| `numbers.rs` | 2,000 | 0.464 (0.457 a 0.476) | 0.445 (0.440 a 0.466) | -4.1 | -3.0 | ejecución de búsqueda |
| `shapes.rs` | 2,000 | 0.376 (0.372 a 0.411) | 0.362 (0.361 a 0.370) | -3.7, intervalos separados | -0.5 | evidencia |
| `collections.rs` | 2,000 | 1.071 (1.071 a 1.077) | 1.046 (1.042 a 1.067) | -2.3, intervalos separados | -1.7 | evidencia |
| `abstractions.rs` | 2,000 | 0.390 (0.380 a 0.394) | 0.368 (0.364 a 0.406) | -5.6 | -2.2 | ejecución de búsqueda |
| `system.rs` | 2,000 | 0.502 (0.490 a 0.511) | 0.475 (0.468 a 0.516) | -5.4 | -2.5 | ejecución de búsqueda |
| `waiting.rs` | 2,000 | 0.222 (0.219 a 0.229) | 0.215 (0.211 a 0.252) | -3.2 | +4.9 | ejecución de búsqueda |
| `details.rs` | 2,000 | 0.835 (0.830 a 0.838) | 0.823 (0.811 a 0.841) | -1.4 | +2.6 | ejecución de búsqueda |
| `math.rs` | 2,000 | 3.287 (3.254 a 3.301) | 3.241 (3.170 a 3.287) | -1.4 | -1.0 | evidencia |
| `integers.rs` | 2,000 | 8.883 (8.705 a 9.552) | 8.786 (8.764 a 8.854) | -1.1 | -1.4, intervalos separados | ejecución de búsqueda |
| `vorgaenge.rs` con `records.rs` | 2,000 | 0.343 (0.342 a 0.345) | 0.347 (0.336 a 0.347) | +1.2 | +0.9 | evidencia |

¹ El control se cumple, pero la distancia no viene de la versión: el arranque tiene dos niveles
con ambos programas y en el control de la otra tabla, y la fila da -9.7 por ciento con las
bibliotecas escritas. Qué son los niveles no se sabe.

² El control se cumple, pero la distancia no viene de la versión: con las bibliotecas escritas la
misma fila da -16.5 por ciento. Son los dos niveles de M19, cuya causa no se sabe.

La segunda medición:

| Medición | Muestras | 0.1.47, mediana de tres ejecuciones | 0.1.48, mediana de tres ejecuciones | 0.1.48 frente a 0.1.47, por ciento | el mismo programa dos veces, por ciento | cuenta como |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.127 (7.121 a 7.248) | 7.338 (7.208 a 8.972) | +3.0 | +2.4 | ejecución de búsqueda |
| primera petición de un proceso nuevo | 20 | 34.273 (34.234 a 34.425) | 35.177 (34.582 a 37.028) | +2.6, intervalos separados | +1.4 | evidencia |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.153 (0.146 a 0.159) | 0.168 (0.165 a 0.170) | +9.8, intervalos separados | -10.2 | ejecución de búsqueda |
| petición después de una edición, 7 líneas | 300 | 42.363 (6.181 a 44.652) | 7.192 (6.446 a 7.917) | -83.0 | +0.4 | evidencia³ |
| petición después de una edición, 59 líneas | 300 | 23.040 (7.973 a 45.960) | 9.010 (8.154 a 9.982) | -60.9 | +0.2 | evidencia³ |
| petición después de una edición, error de tipos | 300 | 39.769 (9.969 a 47.383) | 12.697 (10.988 a 13.064) | -68.1 | +0.1 | evidencia³ |
| petición fib(27) interpretada | 30 | 33.568 (33.343 a 34.997) | 32.934 (32.744 a 46.048) | -1.9 | +5.0 | ejecución de búsqueda |
| fib(27) Rust nativo, en el proceso | 300 | 0.653 (0.614 a 0.660) | 0.662 (0.606 a 0.719) | +1.4 | +7.5 | ejecución de búsqueda |
| petición detenida por el límite de pasos | 10 | 539.596 (522.599 a 540.614) | 536.848 (515.232 a 621.084) | -0.5 | +3.1 | ejecución de búsqueda |
| petición después de una edición, 196 líneas | 300 | 38.371 (37.531 a 40.760) | 37.490 (36.032 a 37.645) | -2.3 | -0.6 | evidencia |
| petición después de una edición de un módulo, 101 líneas | 300 | 31.064 (25.739 a 33.798) | 27.075 (26.003 a 47.545) | -12.8 | +0.1 | evidencia |
| formulario que guarda un expediente (`sync_all`) | 300 | 178.389 (157.413 a 255.492) | 225.941 (155.729 a 245.551) | +26.7 | +15.2, intervalos separados | ejecución de búsqueda |
| formulario para un expediente que ya está guardado | 300 | 0.415 (0.408 a 0.423) | 0.420 (0.408 a 0.462) | +1.2 | -1.7 | evidencia |
| lista leída del almacén | 300 | 0.390 (0.384 a 0.394) | 0.384 (0.378 a 0.462) | -1.5 | -7.3 | ejecución de búsqueda |
| `doubled.rs` | 2,000 | 0.152 (0.150 a 0.165) | 0.152 (0.147 a 0.155) | +0.0 | -5.4 | ejecución de búsqueda |
| `numbers.rs` | 2,000 | 0.452 (0.447 a 0.466) | 0.450 (0.442 a 0.455) | -0.4 | +1.8 | evidencia |
| `shapes.rs` | 2,000 | 0.363 (0.362 a 0.383) | 0.366 (0.356 a 0.368) | +0.8 | +1.9, intervalos separados | ejecución de búsqueda |
| `collections.rs` | 2,000 | 1.066 (1.060 a 1.082) | 1.033 (1.020 a 1.047) | -3.1, intervalos separados | +2.5 | ejecución de búsqueda |
| `abstractions.rs` | 2,000 | 0.379 (0.372 a 0.393) | 0.371 (0.363 a 0.376) | -2.1 | +1.9 | evidencia |
| `system.rs` | 2,000 | 0.494 (0.491 a 0.508) | 0.473 (0.466 a 0.491) | -4.3 | +3.1 | ejecución de búsqueda |
| `waiting.rs` | 2,000 | 0.222 (0.212 a 0.230) | 0.212 (0.207 a 0.222) | -4.5 | +6.5, intervalos separados | ejecución de búsqueda |
| `details.rs` | 2,000 | 0.820 (0.819 a 0.862) | 0.807 (0.794 a 0.850) | -1.6 | +1.4 | evidencia |
| `math.rs` | 2,000 | 3.327 (3.273 a 3.377) | 3.225 (3.187 a 3.284) | -3.1 | -1.2 | evidencia |
| `integers.rs` | 2,000 | 8.883 (8.871 a 8.988) | 8.768 (8.719 a 8.836) | -1.3, intervalos separados | +0.0 | evidencia |
| `vorgaenge.rs` con `records.rs` | 2,000 | 0.345 (0.345 a 0.375) | 0.339 (0.326 a 0.341) | -1.7, intervalos separados | +0.0 | evidencia |

³ El control se cumple, pero la distancia no viene de la versión: en dos de las tres ejecuciones de
la 0.1.47 las peticiones tras una edición esperaron al disco (42.363 y 44.652 ms junto a 6.181 ms
para 7 líneas), y las ejecuciones de la 0.1.48 minutos después no. Por qué se atascó entonces el
disco no se sabe.

- **La primera petición de un proceso nuevo es más lenta en un 2.1 a 2.6 por ciento.** 35.410 junto
  a 34.675 ms y 35.177 junto a 34.273 ms con las bibliotecas sacadas, la segunda con intervalos
  separados, y 34.594 junto a 33.708 ms con las bibliotecas escritas en la segunda medición; el
  control distó un 0.8, un 1.4 y un 0.9 por ciento. En la cuarta tabla (primera medición,
  bibliotecas escritas) es 34.351 junto a 34.279 ms, un 0.2 por ciento, donde el control no se
  cumple. Por debajo del umbral del 4 por ciento, y tres veces en la misma dirección. No se buscó
  ninguna causa (M20 en `CONTRIBUTING.md`).
- **fib(27) queda por debajo de la 0.1.47 en las cuatro tablas,** de un 1.9 a un 3.7 por ciento,
  como en las rondas de arriba; el control de esta forma se cumple para ella en dos de las cuatro
  (1.6 y 0.1 por ciento) y no en las otras dos (3.4 y 5.0 por ciento entre los mismos bytes).
- **El arranque del proceso hasta que el puerto está abierto tiene dos niveles,** de unos 7.1 a 7.4
  ms y de unos 8.2 a 8.8 ms, con ambos programas y en el control (10.9 por ciento entre los mismos
  bytes en la primera medición con las bibliotecas escritas). Las filas dan +16.8 y +3.0 por ciento
  con las bibliotecas sacadas y -9.7 y +12.7 por ciento con ellas escritas: ninguna dirección. La
  fase `pause` de abajo tampoco muestra una diferencia.
- **La petición tras una edición de 7 líneas en la segunda medición es un atasco del disco, no una
  ganancia.** Con la 0.1.47 dos de las tres ejecuciones dieron 42.363 y 44.652 ms donde la tercera
  dio 6.181 ms, y el error de tipos 39.769 y 47.383 junto a 9.969 ms; con la 0.1.48, ejecutada
  minutos después, de 6.446 a 7.917 ms. Las filas dan -83.0, -60.9 y -68.1 por ciento y no dicen
  nada sobre las versiones.
- **La petición tras una edición de 196 líneas** da +6.3 y -2.3 por ciento con las bibliotecas
  sacadas y -16.5 y -5.3 por ciento con ellas escritas: los dos niveles de M19, en ambas
  direcciones.
- **`integers.rs`,** que la 0.1.47 había encontrado un 2.7 por ciento más lento que la 0.1.46, queda
  aquí un 1.1 y un 1.3 por ciento por debajo de la 0.1.47, el segundo con intervalos separados.
- **Con las bibliotecas escritas de nuevo antes de cada ejecución** las tablas son
  `table-a-written.txt` y `table-b-written.txt` junto a la salida en bruto.

Las fases que miden un solo programa no tienen un segundo brazo y por tanto ningún control. Ambas
mediciones juntas, bajo la carga nombrada arriba:

- **`endurance`, seis ejecuciones:** una preparación de 196 líneas tarda de 31.4 a 36.5 ms de
  mediana con un cliente y de 37.1 a 43.4 ms con cuatro clientes en cuatro páginas, y de 96.9 a
  105.6 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un cliente el
  proceso de análisis retiene de 47.4 a 67.1 MiB de memoria anónima, donde la 0.1.47 retenía de 47.5
  a 65.9 MiB.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas en ambas mediciones, el proceso de
  análisis 105.8 y 105.1 MiB con la 0.1.48 y 106.8 y 105.5 MiB con la 0.1.47.
- **La ejecución larga, cuatro clientes en cuatro páginas:** 100,000 preparaciones con la 0.1.48 y
  20,000 con la 0.1.47. Tras 100,000 el servidor y sus cuatro procesos de análisis retienen 235.0 y
  248.8 MiB de memoria anónima, con el valor más alto de 241.9 MiB a las 88,000 y de 251.7 MiB a las
  96,000 preparaciones; la 0.1.47 retenía 239.8 MiB al final y 244.9 MiB como máximo el 2026-12-30.
  Tras 20,000 son 221.4 y 224.0 MiB con la 0.1.48 junto a 245.3 y 206.4 MiB con la 0.1.47.
- **La interfaz, seis ejecuciones:** la primera petición tras un cambio de la página de 8 líneas
  tarda de 5.659 a 7.087 ms de mediana en las cuatro vías, la de la página de 196 líneas de 29.025 a
  34.697 ms.
- **El playground, seis ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda de 18.36 a 19.23 ms de mediana; ambos procesos de una sesión retienen de 133.4 a
  133.6 MiB tras su primera vista previa, como con la 0.1.47. Medido con la compilación de release
  del checkout de `eb81b35c`, cuyo `src` es el del candidato, como hace la fase.
- **Un proyecto con un crate, seis ejecuciones:** el primer arranque prepara las dependencias en 413
  a 663 ms, los arranques posteriores tardan de 135.88 a 159.51 ms; la petición tras un cambio de la
  página tarda de 7.02 a 7.08 ms de mediana, tras un cambio de `Cargo.toml` de 133.91 a 135.63 ms.
  Con un paquete de otras comprobaciones de desbordamiento la primera preparación tarda de 713 a
  1,268 ms, los arranques posteriores de 247.90 a 250.66 ms y la petición tras un cambio de
  `Cargo.toml` de 246.09 a 248.42 ms.

### El arranque de la 0.1.48

La fase `pause`, 15 arranques por pausa antes de la primera petición, medianas en milisegundos,
menos es mejor, sin un control propio; en los dos controles los dos archivos de la 0.1.47 dieron
34.6 y 34.7 ms y 33.3 y 34.2 ms sin pausa y de 22.9 a 24.8 ms con una:

| Pausa antes de la primera petición, s | 0.1.47, primera medición | 0.1.48, primera medición | 0.1.47, segunda medición | 0.1.48, segunda medición |
| ---: | ---: | ---: | ---: | ---: |
| 0.0 | 33.7 | 33.6 | 43.9 | 43.9 |
| 0.2 | 22.7 | 23.9 | 29.2 | 27.3 |
| 0.5 | 23.2 | 23.3 | 28.4 | 28.1 |
| 1.0 | 23.7 | 23.3 | 28.6 | 28.5 |

La segunda medición queda en un nivel más alto para ambos programas. No se muestra ninguna
diferencia entre las versiones.

### Una eliminación de `cache prune`, contada

Una ejecución, y se da con todos sus límites: `cache prune --all` de la compilación de depuración
sobre una carpeta de caché con cuatro carpetas de la 0.1.47, bajo `strace -c`, que ralentiza cada
llamada al sistema, con las carpetas calientes en la memoria del sistema, bajo una carga ajena de 16
y una presión del disco del 4.5 por ciento durante 60 s antes y del 7.1 por ciento después. Eliminó
488,461 entradas de 1,160 MB en 253.7 s: 148.6 s se fueron en sumar las carpetas y 105.1 s en
eliminarlas, unas 4,600 entradas por segundo (`research/2026-12-30-0.1.48/c27/counted-removal.txt`).
La línea `removing <folder>` que la 0.1.48 imprime antes de sumar una carpeta está ahí por el primer
número: sin ella el comando no decía nada durante 148.6 s. No medido: una eliminación de carpetas
que el disco no ha leído últimamente, con sus entradas contadas; una eliminación así tardó una vez
al menos 3,824 s (C27 en `CONTRIBUTING.md`).

## 0.1.47

La 0.1.47 ejecuta los hilos de una página en Linux e inicia el proceso de análisis con dos arenas
del asignador. Ninguna de las dos cosas está en el camino de una petición sin hilos; la segunda está
en el camino de cada preparación. Medida el 2026-12-30 y el 2026-12-31 con el programa instalado
desde el crate empaquetado, 2,872,096 bytes, los mismos bytes de los paquetes de `a24533e9`,
`63235edd` y `d8d96761` (sha256 `8e15968845bb440e`), como rondas por turnos de programas instalados,
como rondas por turnos de la petición tras una edición, con la variable de las arenas fijada y
dejada vacía, y con cada fase de `measure.py`.

**La máquina no estaba en reposo, y ningún número de esta sección se puede comparar con un número de
una sección anterior.** Durante toda la medición otro usuario de la máquina ejecutó 14 procesos de
un núcleo cada uno: una carga ajena constante de unos 16 en 32 procesadores lógicos. La regla de las
secciones anteriores, una carga por debajo de 0.9, no se pudo cumplir en un día de espera. Así que
lo que decide aquí si una comparación cuenta es un control en la propia medición: el mismo programa
se ejecuta dos veces, como dos archivos con los mismos bytes, por turnos con los demás, y una
medición cuenta como evidencia cuando los dos distan como máximo un 2 por ciento en la mediana y sus
intervalos se solapan. Donde el control no se cumple, la fila se llama ejecución de búsqueda y no se
concluye nada de ella. Solo cuenta la distancia a la 0.1.46 medida en la misma ejecución; los
tiempos absolutos quedan alrededor de un 5 por ciento por encima de los del 2026-12-29. La carga y
la presión sobre el disco se anotaron cada 10 s (`research/2026-12-30-0.1.47/measurement/load.log`).

### Los programas instalados por turnos en la 0.1.47

| | |
| --- | --- |
| Fecha | 2026-12-30, de 21:42 a 22:08 |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir» |
| Programas | la 0.1.40 y la 0.1.46 tal como se instalan desde crates.io; una copia del archivo de la 0.1.46; la 0.1.47 instalada desde su crate empaquetado fuera del checkout; y tres compilaciones de la 0.1.46 y tres de la 0.1.47 que solo difieren en la longitud de un texto (véase «Lo que vale la longitud de un texto en el programa»), la sin cambios de la 0.1.47 con los bytes de la empaquetada |
| Carga | `fib(27)`, 30 peticiones; 5 peticiones que termina el límite de pasos; 300 peticiones de `/vorgaenge?status=offen` (`vorgaenge.rs` con `records.rs`); cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | 15 rondas por turnos, dos veces, la segunda en orden inverso; la mediana de las medianas de las rondas, para fib(27) con la ronda más baja y la más alta |
| La máquina | carga ajena constante: de 16.1 a 21.5 en la primera pasada, de 15.9 a 16.3 en la inversa; presión del disco del 4.0 al 5.1 por ciento durante 300 s (`research/2026-12-30-0.1.47/measurement/`) |

| Programa | fib(27), primera pasada, ms | en orden inverso, ms | límite de pasos, primera pasada, ms | en orden inverso, ms | `vorgaenge.rs`, primera pasada, ms | en orden inverso, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 tal como se instala | 32.825 (32.456 a 33.647) | 32.651 (32.461 a 32.930) | 506.159 | 504.351 | 0.450 | 0.461 |
| 0.1.46 tal como se instala | 33.274 (32.929 a 37.881) | 33.149 (32.865 a 33.640) | 513.670 | 510.594 | 0.455 | 0.457 |
| 0.1.46, una copia del mismo archivo | 33.199 (32.955 a 35.259) | 33.071 (32.848 a 33.418) | 512.501 | 510.877 | 0.456 | 0.458 |
| 0.1.47 desde su crate empaquetado | 32.894 (32.663 a 40.491) | 33.032 (32.662 a 33.299) | 509.778 | 509.670 | 0.458 | 0.451 |
| 0.1.46 compilada, texto sin cambios | 32.784 (32.538 a 33.841) | 32.819 (32.568 a 33.421) | 506.340 | 507.230 | 0.451 | 0.459 |
| 0.1.46 compilada, texto más largo | 33.099 (32.780 a 38.345) | 33.035 (32.850 a 33.628) | 510.587 | 510.309 | 0.447 | 0.457 |
| 0.1.46 compilada, texto más corto | 32.698 (32.447 a 38.756) | 32.574 (32.301 a 32.957) | 504.659 | 502.528 | 0.457 | 0.459 |
| 0.1.47 compilada, texto sin cambios | 33.036 (32.730 a 40.125) | 32.889 (32.622 a 33.696) | 509.902 | 510.038 | 0.448 | 0.458 |
| 0.1.47 compilada, texto más largo | 32.945 (32.624 a 45.679) | 32.787 (32.423 a 33.338) | 510.322 | 505.641 | 0.455 | 0.459 |
| 0.1.47 compilada, texto más corto | 33.119 (32.596 a 42.052) | 32.906 (32.684 a 33.447) | 513.738 | 509.676 | 0.452 | 0.458 |

- **El control se cumple.** Los dos archivos de la 0.1.46 distan un 0.2 por ciento para fib(27) en
  ambas pasadas (33.274 y 33.199 ms, 33.149 y 33.071 ms) y un 0.2 y un 0.1 por ciento para el límite
  de pasos; los dos archivos de la 0.1.47 distan un 0.4 por ciento para fib(27) (32.894 y 33.036 ms,
  33.032 y 32.889 ms) y un 0.02 y un 0.07 por ciento para el límite de pasos. Todos los intervalos
  se solapan.
- **fib(27):** la 0.1.47 queda un 1.1 y un 0.4 por ciento por debajo de la 0.1.46 tal como se
  instala, y un 0.2 y un 1.2 por ciento por encima de la versión fija 0.1.40.
- **La petición detenida por el límite de pasos:** un 0.8 y un 0.2 por ciento por debajo de la
  0.1.46, un 0.7 y un 1.1 por ciento por encima de la 0.1.40.
- **La longitud de un texto mueve tanto como la versión.** Las tres compilaciones de la 0.1.46
  tardan de 32.574 a 33.099 ms para fib(27), un 1.6 por ciento entre la más baja y la más alta; las
  tres de la 0.1.47 tardan de 32.787 a 33.119 ms, un 1.0 por ciento, casi la misma amplitud. Ninguna
  diferencia que esta medición pueda distinguir, y todo muy por debajo del umbral del 4 por ciento.
- **`vorgaenge.rs`:** de 0.447 a 0.461 ms con cada programa, con los mismos 9957 pasos.
- Rondas sueltas de la primera pasada quedan altas, hasta 45.679 ms para fib(27) y 732.204 ms en el
  límite de pasos: la carga subió de 16 a 21.5 entre las 21:44 y las 21:47. No mueven las medianas
  de las rondas.

### La petición tras una edición por turnos en la 0.1.47

La medición completa de abajo no pudo distinguir la petición tras una edición de dos versiones bajo
esta carga: con tres ejecuciones el mismo programa distó un 2.0 por ciento de sí mismo para 196
líneas, con intervalos separados. Así que esta petición se midió como rondas por turnos, y eso llevó
dos intentos. Se dan ambos.

| | |
| --- | --- |
| Fecha | 2026-12-31, de 02:23 a 02:41 |
| Programas | la 0.1.46 tal como se instala, una copia de su archivo, la 0.1.47 desde su crate empaquetado y la compilación de la 0.1.47 con los mismos bytes; cada uno copiado a una ruta de la misma longitud (`bin/arm-a/rusterpret` a `bin/arm-d/rusterpret`) |
| Carga | 100 peticiones tras una edición de `doubled.rs` (7 líneas), de `scope.rs` (59 líneas) y de `abstractions.rs` (196 líneas); 100 tras una edición de `records.rs` junto a `vorgaenge.rs`; 20 tras una edición de la página del proyecto de `research/2026-12-04-first-crate/`; un servidor arrancado de nuevo para cada uno de los tres en cada ronda; una carpeta de la página para todos los programas, las carpetas de caché con nombres de la misma longitud |
| Ejecuciones | una ronda que no cuenta, después 30 rondas de una vez; el orden de los cuatro programas sorteado de nuevo en cada ronda, con la semilla 20261231 anotada antes de la ejecución; la mediana de las medianas de las rondas con la ronda más baja y la más alta |
| La máquina | carga ajena constante de 15.9 a 17.3; presión del disco del 3.5 al 4.6 por ciento durante 300 s (`research/2026-12-30-0.1.47/measurement/edits/`) |

| Petición tras una edición de | 0.1.46, ms | 0.1.46, copia, ms | 0.1.47, ms | 0.1.47, mismos bytes, ms |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 5.598 (5.506 a 6.040) | 5.583 (5.473 a 6.046) | 5.597 (5.365 a 6.066) | 5.566 (5.388 a 6.073) |
| 59 líneas | 6.846 (6.735 a 7.544) | 6.814 (6.708 a 7.590) | 6.834 (6.714 a 7.420) | 6.813 (6.704 a 7.548) |
| 196 líneas | 29.038 (28.654 a 35.237) | 28.907 (28.467 a 33.510) | 29.022 (28.634 a 33.839) | 28.952 (28.460 a 34.000) |
| un módulo, página y módulo de 101 líneas | 19.798 (19.518 a 23.189) | 19.680 (19.429 a 23.378) | 19.860 (19.441 a 23.300) | 19.809 (19.355 a 23.263) |
| la página de un proyecto con un crate | 6.400 (6.236 a 6.968) | 6.346 (6.238 a 6.903) | 6.368 (6.269 a 6.923) | 6.340 (6.275 a 6.933) |

Distancias de las medianas en por ciento:

| Petición tras una edición de | 0.1.46 frente a su copia | 0.1.47 frente a los mismos bytes | 0.1.47 frente a la 0.1.46 |
| --- | ---: | ---: | ---: |
| 7 líneas | -0.27 | -0.56 | -0.02 |
| 59 líneas | -0.46 | -0.30 | -0.17 |
| 196 líneas | -0.45 | -0.24 | -0.06 |
| un módulo, página y módulo de 101 líneas | -0.60 | -0.26 | +0.31 |
| la página de un proyecto con un crate | -0.84 | -0.44 | -0.50 |

- **El control se cumple para las cinco.** Ambos pares de los mismos bytes distan menos de un 1 por
  ciento, y cada intervalo se solapa.
- **La 0.1.47 frente a la 0.1.46:** entre un 0.50 por ciento por debajo y un 0.31 por ciento por
  encima, menos de lo que el mismo programa difiere de sí mismo. Por debajo del umbral del 2 por
  ciento para la petición tras una edición.
- **El primer intento no se cumplió, y el porqué no está mostrado.** De 00:47 a 01:07 los mismos
  cuatro programas se ejecutaron desde sus propias rutas de longitudes distintas, con brazos
  llamados `pub046`, `pub046-same`, `cand047` y `c47`, una carpeta de la página por brazo, 15 rondas
  en un orden fijo y 15 en orden inverso. Los mismos bytes distaron del 3 al 8 por ciento, y no por
  azar: en ambos órdenes y ronda tras ronda los mismos dos brazos quedaban altos y los mismos dos
  bajos, uno de cada versión (tabla de abajo). Con brazos de nombres de la misma longitud en otro
  orden, 8 rondas a las 01:08, los dos archivos de la 0.1.46 quedaron juntos (6.156 y 6.151 ms para
  7 líneas) y los dos de la 0.1.47 a un 4.6 por ciento de distancia (5.901 y 6.172 ms), todos en un
  tercer nivel, más alto, de 34.1 a 35.2 ms para 196 líneas. Con rutas de la misma longitud, una
  carpeta de la página y un orden sorteado la distancia desapareció. Eso encaja con la longitud de
  una ruta como una causa; no se varió por separado y no se afirma.
- **El nivel cambia también con el tiempo, para todos los programas a la vez.** En las 30 rondas la
  petición tras una edición de 196 líneas tardó de 31.9 a 35.2 ms en las rondas 1 a 5 con la 0.1.46
  tal como se instala, de 28.7 a 29.1 ms en las rondas 6 a 23, y de 33.6 a 34.0 ms en tres de las
  rondas 24 a 27; los otros tres programas se movieron en las mismas rondas. Visto, no examinado
  (M19 en `CONTRIBUTING.md`).

El primer intento, medianas de 15 rondas en milisegundos, primera pasada y en orden inverso, sin
evidencia:

| Petición tras una edición de | 0.1.46 | 0.1.46, copia | 0.1.47 | 0.1.47, mismos bytes |
| --- | ---: | ---: | ---: | ---: |
| 7 líneas | 5.899 y 6.026 | 5.622 y 5.679 | 5.640 y 5.684 | 5.910 y 6.007 |
| 59 líneas | 7.204 y 7.611 | 6.842 y 6.956 | 6.846 y 7.139 | 7.249 y 7.544 |
| 196 líneas | 30.651 y 34.687 | 29.194 y 32.231 | 29.241 y 32.291 | 30.901 y 33.350 |
| un módulo, página y módulo de 101 líneas | 21.531 y 23.691 | 19.975 y 21.999 | 20.101 y 20.591 | 21.576 y 23.149 |
| la página de un proyecto con un crate | 6.599 y 6.789 | 6.419 y 6.640 | 6.385 y 6.471 | 6.629 y 6.755 |

### La medición completa de la 0.1.47

Medida desde las 23:17 del 2026-12-30 hasta las 00:47 del 2026-12-31, tras un control de 22:42 a
23:16. Cada fase de `measure.py` corrió con ambos programas instalados, la 0.1.46 desde crates.io
mediante el instalador de una línea con 2,839,256 bytes y la 0.1.47 desde su crate empaquetado con
2,872,096 bytes. `measure.py` repite una ejecución durante la cual otros procesos usaron más de 0.25
procesadores, y espera una carga por debajo de 0.9; bajo una carga constante de 16 ninguna
repetición encuentra una ejecución más tranquila. Así que se inició a través de
`research/2026-12-30-0.1.47/measurement/measure047.py`, que fija ambos límites en 24 y no cambia
nada más, y con `--load 24`. Su registro nombra lo que usaron otros procesos en cada ejecución: de
13.1 a 14.2 procesadores en las 30 ejecuciones de la medición, de 14.1 a 14.9 en las 12 del control.
La carga fue de 16.1 a 20.5 fuera de la fase `endurance`, que carga ella misma cada procesador
(hasta 41.0), la presión del disco del 2.9 al 6.7 por ciento durante 300 s.

El control es la misma medición con la 0.1.46 tal como se instala frente a una copia de su archivo,
para las fases que comparan dos programas. Su columna dice cuánto distó el mismo programa de sí
mismo. Con tres ejecuciones se cumple para 13 de las 25 filas con las bibliotecas sacadas de la
caché de páginas antes de cada ejecución y para 7 de 25 con las bibliotecas escritas de nuevo antes
de cada ejecución: las filas de varios milisegundos de cálculo se cumplen; las filas por debajo de 1
ms, las filas del disco y las ediciones más grandes, no. Una fila cuyo control no se cumple es una
ejecución de búsqueda, muestre lo que muestre. La mediana de las medianas de tres ejecuciones por
turnos con la más baja y la más alta, milisegundos, bibliotecas sacadas:

| Medición | Muestras | 0.1.46, mediana de tres ejecuciones | 0.1.47, mediana de tres ejecuciones | 0.1.47 frente a 0.1.46, por ciento | el mismo programa dos veces, por ciento | cuenta como |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.157 (7.133 a 7.193) | 7.168 (7.120 a 7.241) | +0.2 | +0.5 | evidencia |
| primera petición de un proceso nuevo | 20 | 35.744 (35.663 a 35.826) | 34.370 (34.247 a 34.450) | -3.8, intervalos separados | +0.6 | evidencia |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.156 (0.148 a 0.170) | 0.162 (0.151 a 0.181) | +3.8 | +2.5 | ejecución de búsqueda |
| petición después de una edición, 7 líneas | 300 | 6.183 (6.018 a 6.209) | 6.188 (6.060 a 6.364) | +0.1 | -1.0 | evidencia |
| petición después de una edición, 59 líneas | 300 | 7.608 (7.604 a 7.848) | 7.833 (7.764 a 8.001) | +3.0 | +0.9 | evidencia |
| petición después de una edición, error de tipos | 300 | 10.234 (9.970 a 10.298) | 10.486 (9.888 a 10.646) | +2.5 | +1.6 | evidencia |
| petición fib(27) interpretada | 30 | 32.976 (32.878 a 33.139) | 32.780 (32.408 a 33.127) | -0.6 | +0.2 | evidencia |
| fib(27) Rust nativo, en el proceso | 300 | 0.655 (0.637 a 0.660) | 0.643 (0.630 a 0.643) | -1.8 | +2.9 | ejecución de búsqueda |
| petición detenida por el límite de pasos | 10 | 512.532 (509.059 a 521.020) | 512.989 (510.328 a 535.971) | +0.1 | +0.4 | evidencia |
| petición después de una edición, 196 líneas | 300 | 35.192 (32.301 a 35.926) | 35.263 (31.867 a 36.041) | +0.2 | +2.0, intervalos separados | ejecución de búsqueda |
| petición después de una edición de un módulo, 101 líneas | 300 | 22.601 (22.528 a 24.199) | 24.262 (22.299 a 24.668) | +7.3 | +2.1 | ejecución de búsqueda |
| formulario que guarda un expediente (`sync_all`) | 300 | 155.964 (133.894 a 167.208) | 156.031 (144.842 a 167.110) | +0.0 | +39.8 | ejecución de búsqueda |
| formulario para un expediente que ya está guardado | 300 | 0.433 (0.423 a 0.435) | 0.410 (0.403 a 0.425) | -5.3 | -2.7 | ejecución de búsqueda |
| lista leída del almacén | 300 | 0.399 (0.387 a 0.414) | 0.398 (0.396 a 0.487) | -0.3 | -3.3, intervalos separados | ejecución de búsqueda |
| `doubled.rs` | 2,000 | 0.172 (0.142 a 0.182) | 0.148 (0.145 a 0.166) | -14.0 | -5.7 | ejecución de búsqueda |
| `numbers.rs` | 2,000 | 0.468 (0.444 a 0.469) | 0.447 (0.445 a 0.451) | -4.5 | +2.0 | evidencia |
| `shapes.rs` | 2,000 | 0.381 (0.356 a 0.387) | 0.359 (0.358 a 0.362) | -5.8 | +1.7 | evidencia |
| `collections.rs` | 2,000 | 1.052 (1.041 a 1.065) | 1.061 (1.052 a 1.085) | +0.9 | -0.8 | evidencia |
| `abstractions.rs` | 2,000 | 0.387 (0.369 a 0.396) | 0.369 (0.366 a 0.370) | -4.7 | -2.1 | ejecución de búsqueda |
| `system.rs` | 2,000 | 0.495 (0.482 a 0.507) | 0.483 (0.478 a 0.486) | -2.4 | +1.0 | evidencia |
| `waiting.rs` | 2,000 | 0.224 (0.194 a 0.226) | 0.202 (0.191 a 0.210) | -9.8 | -10.3 | ejecución de búsqueda |
| `details.rs` | 2,000 | 0.823 (0.814 a 0.845) | 0.826 (0.820 a 0.842) | +0.4 | +0.0 | evidencia |
| `math.rs` | 2,000 | 3.267 (3.202 a 3.280) | 3.297 (3.243 a 3.352) | +0.9 | -2.1 | ejecución de búsqueda |
| `integers.rs` | 2,000 | 8.732 (8.728 a 8.827) | 8.972 (8.906 a 9.013) | +2.7, intervalos separados | -0.8 | evidencia |
| `vorgaenge.rs` con `records.rs` | 2,000 | 0.341 (0.324 a 0.352) | 0.331 (0.330 a 0.332) | -2.9 | -5.2 | ejecución de búsqueda |

- **La primera petición de un proceso nuevo es más rápida,** 34.370 ms junto a 35.744 ms con
  intervalos separados, un 3.8 por ciento, donde el mismo programa distó un 0.6 por ciento de sí
  mismo; con las bibliotecas escritas de nuevo 33.324 junto a 35.189 ms, un 5.3 por ciento, con un
  control del 1.0 por ciento. No se buscó ninguna causa; las dos arenas son el único cambio en este
  camino.
- **`integers.rs` es más lento,** 8.972 ms junto a 8.732 ms con intervalos separados, un 2.7 por
  ciento, y 9.005 junto a 8.805 ms, un 2.3 por ciento, con las bibliotecas escritas; el control
  quedó un 0.8 por ciento por debajo y un 1.9 por ciento por encima. Por debajo del umbral del 4 por
  ciento, y fib(27) y el límite de pasos, que ejecutan el mismo intérprete, quedan un 0.6 por ciento
  por debajo y un 0.1 por ciento por encima. No se afirma ninguna causa.
- **El formulario que guarda un expediente** muestra lo que valen tres ejecuciones bajo esta carga:
  el mismo programa tardó 111.557 y 155.910 ms en la mediana de tres ejecuciones, a un 39.8 por
  ciento de distancia, con ejecuciones sueltas entre 111.5 y 156.0 ms.
- **Las peticiones tras una edición** de 7 líneas y el error de tipos son evidencia aquí y quedan un
  0.1 y un 2.5 por ciento por encima; 59 líneas quedan un 3.0 por ciento por encima con intervalos
  que se solapan, y un 0.5 por ciento con las bibliotecas escritas. Las rondas por turnos de arriba
  se hicieron para esta pregunta y dan como máximo un 0.31 por ciento.
- **Con las bibliotecas escritas de nuevo antes de cada ejecución** el control se cumple para 7
  filas; la tabla es `main-pairs-written.txt` junto a la salida en bruto. De esas filas, la primera
  petición de un proceso nuevo queda separada por debajo, y `collections.rs` (3.6 por ciento) e
  `integers.rs` (2.3 por ciento) quedan separados por encima.

Las fases que miden un solo programa no tienen un segundo brazo y por tanto ningún control. Se
ejecutaron bajo la carga nombrada en cada una y están junto a los números de la 0.1.46 solo con esta
nota:

- **`endurance`, tres ejecuciones, sin control, carga de 16.2 a 41.0:** una preparación de 196
  líneas tarda de 31.2 a 34.7 ms de mediana con un cliente y de 40.3 a 41.6 ms con cuatro clientes
  en cuatro páginas, y de 98.0 a 101.3 ms mientras todos los procesadores están ocupados. Tras 5,001
  preparaciones de un cliente el proceso de análisis retiene de 47.5 a 65.9 MiB de memoria anónima,
  donde la 0.1.46 retenía de 63.2 a 63.8 MiB el 2026-12-29.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz, sin control, carga de
  19.3 a 19.9:** el servidor retiene 43.5 MiB de memoria anónima al final con ambos programas, el
  proceso de análisis 105.8 MiB con la 0.1.47 y 132.4 MiB con la 0.1.46.
- **La ejecución larga, cuatro clientes en cuatro páginas, sin control, carga de 19 a 21:** 100,000
  preparaciones con la 0.1.47 y 20,000 con la 0.1.46. Tras 20,000 los procesos de análisis juntos
  retienen 186.6 MiB de memoria anónima donde la 0.1.46 retiene 337.5 MiB, y 212.4 MiB tras 100,000;
  con el servidor, 212.4, 363.1 y 239.8 MiB. El valor más alto del servidor y sus cuatro procesos de
  análisis fue de 244.9 MiB a las 40,000 preparaciones. Esto es el programa de la 0.1.47 fijando él
  mismo las dos arenas, y coincide con las cuatro ejecuciones de abajo, donde la variable se fijó a
  mano.
- **La interfaz, tres ejecuciones, sin control, carga de 20.8:** la primera petición tras un cambio
  de la página de 8 líneas tarda de 6.029 a 7.107 ms de mediana en las cuatro vías y las tres
  ejecuciones, donde la 0.1.46 dio de 5.976 a 6.633 ms en una máquina en reposo.
- **El playground, tres ejecuciones de 15 sesiones, sin control, carga de 16.8:** un guardado hasta
  que la vista previa lo muestra tarda de 18.81 a 21.22 ms de mediana; ambos procesos de una sesión
  retienen de 133.4 a 133.6 MiB tras su primera vista previa, donde la 0.1.46 retenía de 131.1 a
  131.2 MiB. Medido con la compilación de release del checkout de `4cd32035`, cuyo `src` es el del
  candidato, como hace la fase.
- **Un proyecto con un crate, tres ejecuciones, sin control, carga de 16.5:** el primer arranque
  prepara las dependencias en 562 a 1,928 ms, los arranques posteriores tardan de 134.59 a 136.11
  ms; la petición tras un cambio de la página tarda de 7.06 a 7.08 ms de mediana, tras un cambio de
  `Cargo.toml` de 132.88 a 134.29 ms. Con un paquete de otras comprobaciones de desbordamiento la
  primera preparación tarda de 824 a 876 ms, los arranques posteriores de 248.82 a 249.96 ms y la
  petición tras un cambio de `Cargo.toml` de 246.46 a 248.14 ms. La primera preparación ejecuta
  cargo y sus compiladores junto a la carga ajena; la 0.1.46 tardó de 435 a 443 ms para ella en una
  máquina en reposo, y aquí las dos no se ejecutaron por turnos.

### El arranque de la 0.1.47

El arranque del proceso hasta que el puerto está abierto tarda 7.168 ms junto a 7.157 ms en la tabla
de arriba. La fase `pause`, 15 arranques por pausa antes de la primera petición, medianas en
milisegundos, sin control, carga de 16.2; en el control los dos archivos de la 0.1.46 dieron 34.9 y
35.5 ms sin pausa y de 24.9 a 25.6 ms con una:

| Pausa antes de la primera petición, s | 0.1.46 | 0.1.47 |
| ---: | ---: | ---: |
| 0.0 | 35.8 | 34.9 |
| 0.2 | 25.5 | 24.4 |
| 0.5 | 25.5 | 24.5 |
| 1.0 | 26.0 | 24.3 |

### Lo que cuestan en tiempo las dos arenas con la 0.1.47

La 0.1.46 midió el precio de un límite de las arenas con la variable fijada a mano. Aquí se midió el
propio candidato en tres ajustes por turnos: la variable no fijada en el entorno del servidor, de
modo que Rusterpret fija dos arenas (dos veces, A y B, el control), y la variable fijada vacía por
el operador, que llega sin cambios al proceso de análisis y no limita nada. El 2026-12-30, de 22:11
a 22:39, 15 rondas por turnos y 15 en orden inverso, con
`research/2026-12-30-0.1.47/measurement/arenas047.py`; carga de 18.6 a 20.8, de la que la propia
medición genera unos 4, presión del disco del 2.9 al 4.5 por ciento durante 300 s. La mediana de las
rondas con la más baja y la más alta:

| Medición | Orden | fijada por Rusterpret, A | vacía por el operador | fijada por Rusterpret, B | A frente a B, por ciento |
| --- | --- | ---: | ---: | ---: | ---: |
| petición tras una edición de una página de 196 líneas junto al programa más grande, ms | primero | 34.31 (29.94 a 35.13) | 34.36 (33.21 a 35.38) | 34.48 (30.51 a 35.11) | 0.5 |
| petición tras una edición de una página de 196 líneas junto al programa más grande, ms | inverso | 30.89 (29.63 a 34.90) | 31.16 (29.80 a 35.13) | 30.73 (30.13 a 35.20) | 0.5 |
| primera petición del programa más grande, ms | primero | 113.19 (103.62 a 118.03) | 116.48 (114.87 a 120.79) | 112.62 (103.83 a 120.05) | 0.5 |
| primera petición del programa más grande, ms | inverso | 109.28 (102.05 a 119.87) | 111.84 (104.81 a 131.08) | 105.12 (101.56 a 131.87) | 4.0 |
| petición tras una edición de la página de un proyecto con un crate, ms | primero | 6.62 (6.32 a 7.07) | 6.69 (6.47 a 7.27) | 6.96 (6.48 a 7.37) | 5.2 |
| petición tras una edición de la página de un proyecto con un crate, ms | inverso | 6.65 (6.43 a 7.17) | 6.71 (6.57 a 7.31) | 6.75 (6.52 a 7.19) | 1.5 |
| preparaciones por segundo, cuatro clientes en cuatro páginas | primero | 95.17 (89.25 a 97.17) | 94.98 (91.80 a 97.03) | 95.30 (88.71 a 99.19) | 0.1 |
| preparaciones por segundo, cuatro clientes en cuatro páginas | inverso | 92.33 (85.38 a 97.15) | 93.45 (89.89 a 96.62) | 92.19 (86.74 a 98.12) | 0.2 |
| preparaciones por segundo, ocho clientes en ocho páginas | primero | 94.41 (90.35 a 95.77) | 91.85 (89.59 a 94.87) | 93.94 (92.54 a 96.76) | 0.5 |
| preparaciones por segundo, ocho clientes en ocho páginas | inverso | 92.95 (90.95 a 95.18) | 90.74 (86.08 a 93.05) | 91.52 (90.22 a 97.16) | 1.6 |

- **El control se cumple en ambos órdenes para tres de las cinco:** la petición tras una edición y
  las dos con varios clientes. Para la primera petición del programa más grande se cumple en el
  primer orden (0.5 por ciento) y no en el inverso (4.0 por ciento), para el proyecto con un crate
  en el orden inverso (1.5 por ciento) y no en el primero (5.2 por ciento); esas dos mitades son
  ejecuciones de búsqueda.
- **La petición tras una edición:** 34.36 junto a 34.31 y 34.48 ms, y 31.16 junto a 30.89 y 30.73
  ms. Ninguna distancia.
- **La primera petición del programa más grande, primer orden:** con dos arenas 112.62 y 113.19 ms,
  sin límite 116.48 ms, de un 2.9 a un 3.4 por ciento más sin el límite; los intervalos se solapan.
- **Ocho clientes en ocho páginas:** con dos arenas 94.41 y 93.94 preparaciones por segundo, sin
  límite 91.85, y 92.95 y 91.52 junto a 90.74. Leído como preparaciones por segundo, el límite es
  aquí de un 0.9 a un 2.8 por ciento más rápido, no más lento; el control queda en un 0.5 y un 1.6
  por ciento.
- **Ningún precio claro.** Nada en esta medición muestra que las dos arenas cuesten tiempo. Lo que
  no puede descartar es una pequeña diferencia en cualquiera de las dos direcciones con ocho
  preparaciones a la vez.
- **La petición tras una edición tiene dos niveles.** Su mediana es de 34.3 a 34.5 ms en el primer
  orden y de 30.7 a 31.2 ms en el inverso, con la misma amplitud de unos 30 a 35 ms en ambos. Visto,
  no examinado (M19).

### Dos arenas para el proceso de análisis en Linux

La 0.1.46 midió lo que cuesta en tiempo limitar las arenas de glibc en el proceso de análisis, y
encontró que dos arenas no cuestan nada («Las arenas del proceso de análisis» bajo la 0.1.46). La
segunda parte de esa regla quedó abierta: la memoria tras 100,000 preparaciones con dos arenas
frente a ninguna. Medida el 2026-12-30 de 11:02 a 12:39 con la 0.1.46 tal como la instala el
instalador de una línea (2,839,256 bytes), la fase `long` de `measure.py`: cuatro clientes en cuatro
páginas, cada preparación una edición de una página de 196 líneas, 100,000 preparaciones por
ejecución, la memoria leída tras cada 4,000. `MALLOC_ARENA_MAX` se fijó para el servidor y la
heredaron así sus cuatro procesos de análisis. Cuatro ejecuciones en el orden ninguno, 2, 2, ninguno
(`research/2026-12-30-0.1.47/arenas/memory/`). Memoria anónima en MiB:

| Ejecución | un proceso de análisis, máximo | servidor y cuatro procesos de análisis, máximo | servidor y cuatro procesos de análisis, al final |
| --- | ---: | ---: | ---: |
| sin límite, primera | 124.0 | 469.2 | 355.7 |
| `MALLOC_ARENA_MAX=2`, primera | 56.7 | 247.9 | 200.8 |
| `MALLOC_ARENA_MAX=2`, segunda | 56.9 | 243.2 | 239.2 |
| sin límite, segunda | 110.0 | 431.6 | 430.5 |

Con dos arenas el servidor y sus cuatro procesos de análisis retuvieron como máximo 243.2 y 247.9
MiB, sin límite 431.6 y 469.2 MiB: del 43 al 48 por ciento menos, y ninguna ejecución con dos arenas
alcanzó a una ejecución sin límite. Un proceso de análisis retuvo como máximo 56.9 MiB frente a
110.0 y 124.0 MiB.

Los tiempos de estas cuatro ejecuciones no cuentan y no se dan: el trabajo de otro usuario
determinaba la carga de la máquina, de 17 a 28 al final de las ejecuciones. La presión del disco
durante 300 s fue del 5 al 22 por ciento. Una primera ejecución sin límite se detuvo y no está entre
las cuatro, porque a su lado se estaba borrando una carpeta con su caché.

Según la regla, dos es el número más pequeño de arenas sin precio en tiempo, y quita del 43 al 48
por ciento de la memoria. Así que desde la 0.1.47 el servidor inicia su proceso de análisis en Linux
con `MALLOC_ARENA_MAX=2` cuando la variable no está fijada en su propio entorno. Un valor que fija
el operador, también uno vacío, llega sin cambios al proceso de análisis. La memoria se midió con la
variable fijada a mano para la 0.1.46, no con el programa de la 0.1.47; lo que cuesta la primera
petición tras un cambio con el propio candidato está en las rondas de esta versión. En macOS no se
fija nada: allí no se midió nada con esta variable.

## 0.1.46

La 0.1.46 eleva el límite de archivos abiertos del servidor en su arranque, elimina lo que un
servidor terminado con el mismo número de proceso dejó en la carpeta de caché y deja que la shell
que arranca cargo fije el límite de `--analysis-memory`. Nada de ello está en el camino del
intérprete; lo último está en el camino de cada llamada de cargo. Medida sobre `a17d97c7`, cuyo
`src` es el del candidato `88d3e346`, como rondas por turnos de programas instalados, como el precio
del límite para cargo, con cada fase de `measure.py` y con las arenas del proceso de análisis que la
0.1.45 dejó abiertas.

### Los programas instalados por turnos en la 0.1.46

| | |
| --- | --- |
| Fecha | 2026-12-29, de 20:27 a 20:33 |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir» |
| Programas | la 0.1.40 y la 0.1.45 tal como se instalan desde crates.io, la 0.1.46 instalada desde su crate empaquetado de `a17d97c7` fuera del checkout, 2,839,176 bytes, los mismos bytes que una compilación de release del checkout |
| Carga | `fib(27)`, 30 peticiones; 5 peticiones que termina el límite de pasos; 300 peticiones de `/vorgaenge?status=offen` (`vorgaenge.rs` con `records.rs`); cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | 15 rondas por turnos, dos veces, la segunda en orden inverso; la mediana de las medianas de las rondas |
| La máquina | en reposo: carga de 0.93 a 1.96, presión del disco como máximo del 9.3 por ciento durante 300 s (`research/2026-12-29-0.1.46/rounds/`) |

| Programa | fib(27), primera pasada, ms | en orden inverso, ms | límite de pasos, primera pasada, ms | en orden inverso, ms | `vorgaenge.rs`, primera pasada, ms | en orden inverso, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.558 (31.088 a 32.078) | 31.407 (30.955 a 31.740) | 478.137 | 478.544 | 0.434 | 0.434 |
| 0.1.45 | 31.498 (31.095 a 34.898) | 31.545 (31.115 a 32.340) | 477.627 | 480.040 | 0.434 | 0.434 |
| 0.1.46 | 31.548 (31.129 a 32.026) | 31.633 (31.235 a 32.449) | 481.770 | 473.865 | 0.435 | 0.434 |

- **fib(27):** la 0.1.46 queda un 0.2 y un 0.3 por ciento por encima de la 0.1.45; junto a la
  versión fija 0.1.40 queda un 0.03 por ciento por debajo y un 0.7 por ciento por encima.
- **La petición detenida por el límite de pasos:** un 0.9 por ciento por encima y un 1.3 por ciento
  por debajo de la 0.1.45, un 0.8 por ciento por encima y un 1.0 por ciento por debajo de la 0.1.40.
  Todo por debajo del umbral del 4 por ciento: ninguna diferencia que esta medición pueda
  distinguir.
- **`vorgaenge.rs`:** las tres versiones tardan 0.434 a 0.435 ms con los mismos 9957 pasos. El 2.7 a
  6.0 por ciento en que la 0.1.45 quedaba por encima de la 0.1.44 en su medición completa no volvió
  a aparecer; con ello se cierra M18 en `CONTRIBUTING.md`.

### La medición completa de la 0.1.46

Medida de 20:46 a 22:25 del 2026-12-29 en una máquina en reposo, antes de la etiqueta. Cada fase de
`measure.py` corrió con ambos programas instalados, la 0.1.45 desde crates.io con 2,830,128 bytes y
la 0.1.46 desde su crate empaquetado con 2,839,176 bytes
(`research/2026-12-29-0.1.46/measurement/`). Las 30 esperas a una carga por debajo de 0.9 la
alcanzaron, la más larga tras 285 s, y otros procesos usaron hasta 0.10 procesadores durante una
ejecución. La presión de entrada y salida que informa el kernel se leyó a mano aproximadamente cada
cinco minutos: del 0.1 al 13.3 por ciento durante 300 s, y como máximo del 45.0 por ciento durante
10 s. La mediana y el p95 más bajos y más altos de tres ejecuciones por turnos, con las bibliotecas
sacadas de la caché de páginas antes de cada una, milisegundos.

| Medición | Muestras | 0.1.45 mediana | 0.1.45 p95 | 0.1.46 mediana | 0.1.46 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.997 a 7.311 | 8.180 a 11.377 | 7.068 a 7.201 | 7.848 a 8.171 |
| primera petición de un proceso nuevo | 20 | 35.705 a 37.110 | 44.177 a 59.278 | 36.459 a 37.914 | 49.530 a 57.041 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.148 a 0.168 | 0.183 a 0.229 | 0.150 a 0.162 | 0.188 a 0.225 |
| petición después de una edición, 7 líneas | 300 | 6.282 a 6.403 | 7.329 a 9.128 | 6.272 a 6.375 | 7.085 a 9.417 |
| petición después de una edición, 59 líneas | 300 | 7.936 a 8.070 | 8.894 a 11.032 | 7.917 a 8.168 | 8.571 a 11.116 |
| petición después de una edición, error de tipos | 300 | 10.476 a 10.597 | 11.764 a 15.763 | 10.401 a 10.448 | 11.093 a 14.923 |
| petición después de una edición, 196 líneas | 300 | 35.375 a 35.526 | 43.731 a 46.322 | 35.508 a 35.813 | 45.976 a 47.815 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.610 a 24.863 | 32.120 a 33.874 | 24.678 a 24.789 | 31.890 a 33.917 |
| petición fib(27) interpretada | 30 | 30.489 a 31.093 | 32.079 a 32.649 | 31.459 a 31.646 | 32.876 a 33.165 |
| petición detenida por el límite de pasos | 10 | 464.662 a 480.367 | 482.516 a 490.815 | 480.947 a 490.833 | 492.264 a 504.371 |
| formulario que guarda un expediente (`sync_all`) | 300 | 78.066 a 78.204 | 79.087 a 79.418 | 77.936 a 78.194 | 79.072 a 113.157 |
| formulario para un expediente que ya está guardado | 300 | 0.401 a 0.422 | 0.487 a 0.754 | 0.437 a 0.439 | 0.773 a 0.780 |
| lista leída del almacén | 300 | 0.375 a 0.398 | 0.400 a 0.458 | 0.374 a 0.403 | 0.430 a 0.458 |

- **Las peticiones después de una edición se solapan,** para 7, 59 y 196 líneas y el módulo; el
  error de tipos queda más bajo, 10.401 a 10.448 ms junto a 10.476 a 10.597 ms, un 0.7 a 1.4 por
  ciento menos. El 1.1 a 4.0 por ciento en que la 0.1.45 quedaba por encima de la 0.1.44 en estas
  filas (M18) se descompuso antes con programas construidos igual, 20 rondas por turnos y 20 en
  orden inverso: un 1.0 y un 1.2 por ciento para 7 líneas, por debajo del umbral del 2 por ciento
  (`CONTRIBUTING.md`).
- **Las filas del intérprete quedan separadas en esta medición:** fib(27) 31.459 a 31.646 ms junto a
  30.489 a 31.093 ms, un 1.8 a 3.2 por ciento más, y la petición detenida por el límite de pasos
  480.947 a 490.833 ms junto a 464.662 a 480.367 ms, un 2.2 a 3.5 por ciento más. Por debajo del
  umbral del 4 por ciento. Las rondas por turnos de arriba, hechas para esta pregunta, dan un 0.2 y
  un 0.3 por ciento para fib(27); y la 0.1.45 tardó 31.078 a 31.655 ms en su propia medición
  completa el día anterior. No se afirma ninguna causa.
- **Los once programas de ejemplo se solapan,** `vorgaenge.rs` con `records.rs` 0.323 a 0.369 ms con
  la 0.1.46 junto a 0.334 a 0.369 ms con la 0.1.45, con los mismos pasos.
- **El formulario para un expediente que ya está guardado** tarda 0.437 a 0.439 ms junto a 0.401 a
  0.422 ms, intervalos separados, de 0.017 a 0.036 ms más; la lista leída del mismo almacén se
  solapa. Esta medición no ejecutó los programas por turnos. En rondas por turnos de las 0.1.40,
  0.1.45 y 0.1.46 instaladas, las mismas 15 rondas y 15 en orden inverso que con `vorgaenge.rs` y
  con la misma página de `examples/ablage`, la mediana de 300 de esos formularios por ronda es de
  0.526 y 0.524 ms con la 0.1.46, 0.528 y 0.525 ms con la 0.1.45 y 0.526 y 0.525 ms con la 0.1.40, y
  la de la lista de 0.494 y 0.491 ms, 0.494 y 0.493 ms, 0.495 y 0.494 ms; ninguna diferencia
  (`research/2026-12-29-0.1.46/form/`). El cliente de esas rondas es un script en Python y no la
  prueba, así que sus tiempos no son los de la tabla.
- **El binario es 9,048 bytes más grande** que el de la 0.1.45 tal como se instala, 2,839,176 junto
  a 2,830,128 bytes; no se afirma ninguna causa.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.1 a 35.4 ms de mediana
  con un cliente y 35.6 a 35.8 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  100.1 a 100.9 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 63.2 a 63.8 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 134.2 MiB con la
  0.1.46 y 136.1 MiB con la 0.1.45.
- **La ejecución larga, cuatro clientes en cuatro páginas,** 100,000 preparaciones con la 0.1.46 y
  20,000 con la 0.1.45: tras 20,000 los procesos de análisis juntos retienen 290.7 MiB de memoria
  anónima donde la 0.1.45 retiene 292.5 MiB, y 314.1 MiB tras 100,000; con el servidor, 316.8, 318.2
  y 344.4 MiB. Un proceso de análisis retenía 73.5 MiB a las 44,000 preparaciones y 93.0 MiB a las
  52,000, y se quedó cerca de ese valor, un escalón del tipo descrito en la 0.1.44 (M1).
- **La interfaz:** la primera petición tras un cambio de la página de 8 líneas tarda 5.976 a 6.633
  ms de mediana en las cuatro vías y las tres ejecuciones, donde la 0.1.45 dio 5.985 a 6.776 ms.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 21.30 a 21.56 ms de mediana; ambos procesos de una sesión retienen 131.1 a 131.2 MiB
  tras su primera vista previa. Medido con la compilación de release del checkout de `a17d97c7`,
  como hace la fase.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 435
  a 443 ms, los arranques posteriores tardan 134.71 a 138.18 ms; la petición tras un cambio de la
  página tarda 6.87 a 7.02 ms de mediana, tras un cambio de `Cargo.toml` 133.35 a 134.08 ms. Con un
  paquete de otras comprobaciones de desbordamiento los arranques posteriores tardan 250.61 a 252.41
  ms y la petición tras un cambio de `Cargo.toml` 246.81 a 247.12 ms. La primera preparación de las
  dependencias tardó 396 a 423 ms con la 0.1.45 la tarde anterior, y esta medición no ejecutó las
  dos por turnos. En 15 rondas por turnos y 15 en orden inverso, cada arranque con una carpeta de
  caché nueva, un proyecto nuevo y un `CARGO_HOME` nuevo (la biblioteca estándar preparada enlazada
  en la carpeta nueva), la primera preparación de las dependencias tarda 412.0 y 400.0 ms en la
  mediana de las rondas con la 0.1.46 y 422.0 y 415.0 ms con la 0.1.45, un 2.4 y un 3.6 por ciento
  menos; un arranque tardó 2.2 s con la 0.1.46 en la primera ejecución y otro 2.6 s con la 0.1.45 en
  la ejecución inversa, ambos contados (`research/2026-12-29-0.1.46/crate-start/`).

### El arranque de la 0.1.46

El arranque eleva el límite de archivos abiertos con dos llamadas al sistema; la medición no muestra
ningún cambio: el arranque del proceso hasta que el puerto está abierto tarda 7.068 a 7.201 ms junto
a 6.997 a 7.311 ms, la primera petición de un proceso nuevo 36.459 a 37.914 ms junto a 35.705 a
37.110 ms. La fase `pause`, 15 arranques por pausa antes de la primera petición, medianas en
milisegundos:

| Pausa antes de la primera petición, s | 0.1.45 | 0.1.46 |
| ---: | ---: | ---: |
| 0.0 | 36.2 | 36.5 |
| 0.2 | 24.8 | 24.8 |
| 0.5 | 24.7 | 24.6 |
| 1.0 | 24.8 | 24.8 |

### El precio del límite de memoria para cargo (H8)

Cada llamada de cargo pasa ahora por una shell que fija el límite o, sin la opción, nada. La 0.1.45
instalada, la 0.1.46 instalada y la 0.1.46 con `--analysis-memory 4096`, sobre el proyecto con un
crate de `research/2026-12-04-first-crate/project`: 15 rondas por turnos tras una de calentamiento,
después 15 en orden inverso; por ronda, la primera petición tras el arranque de un servidor y la
mediana de 10 peticiones tras una edición de `Cargo.toml`, que vuelve a ejecutar cargo
(`research/2026-12-29-0.1.46/h8-price/`). Medianas de las rondas, milisegundos.

| Programa | tras una edición de `Cargo.toml`, primera pasada | en orden inverso | primera petición, primera pasada | en orden inverso |
| --- | ---: | ---: | ---: | ---: |
| 0.1.45 | 124.9 | 125.6 | 37.8 | 38.6 |
| 0.1.46 | 125.6 | 125.8 | 37.3 | 37.7 |
| 0.1.46 con `--analysis-memory 4096` | 126.4 | 125.9 | 38.0 | 38.5 |

La petición tras una edición de `Cargo.toml` tarda un 0.2 y un 0.6 por ciento más sin la opción y un
0.2 y un 1.2 por ciento más con ella. El primer arranque con una carpeta de caché vacía, que prepara
la biblioteca estándar a través de la misma shell, hasta la respuesta `42`, tres veces por turnos:
14.14, 15.06 y 15.07 s con la 0.1.45, 14.96, 14.95 y 14.79 s con la 0.1.46, 15.00, 14.73 y 14.82 s
con la opción; ninguna diferencia que la medición pueda mostrar, con tres ejecuciones.

### Las arenas del proceso de análisis

Medidas para la pregunta que dejó abierta la 0.1.45 (M1 en `CONTRIBUTING.md`): lo que cuesta en
tiempo limitar las arenas de glibc en el proceso de análisis con `MALLOC_ARENA_MAX`. En la 0.1.46 no
se cambió nada; son mediciones. La 0.1.45 instalada desde su crate empaquetado de `e27d2df0`, la
variable fijada para el servidor y heredada así por el proceso de análisis, cinco ajustes por ronda:
ninguno, 1, 2, 4 y de nuevo ninguno, los dos sin ajuste como control. 15 rondas y otras 15 en orden
inverso, el 2026-12-29 de 19:36 a 20:23, la presión del disco como máximo del 10.6 por ciento
durante 300 s (`research/2026-12-29-0.1.46/arenas/`). Por ronda: la primera petición de un proceso
nuevo que prepara `forms.rs`, el programa más grande de las pruebas, la mediana de 30 ediciones de
una página de 196 líneas, la mediana de 10 ediciones de la página del proyecto con un crate, y las
preparaciones por segundo de cuatro y de ocho clientes, cada uno en una página propia. Un ajuste
tiene un precio cuando es peor que la media de los dos controles en más de lo que estos distan entre
sí.

| Ajuste | edición, ms | primera petición, ms | edición con un crate, ms | cuatro clientes, por s | ocho clientes, por s |
| --- | ---: | ---: | ---: | ---: | ---: |
| ninguno (A), primera pasada / en orden inverso | 34.64 / 34.71 | 113.08 / 114.52 | 7.06 / 6.97 | 109.33 / 108.57 | 103.63 / 103.56 |
| ninguno (B) | 35.05 / 34.54 | 114.00 / 114.61 | 6.91 / 6.93 | 109.68 / 108.87 | 104.67 / 103.79 |
| 1 | 39.53 / 39.52 | 127.28 / 127.55 | 6.87 / 6.98 | 97.62 / 97.53 | 94.72 / 94.88 |
| 2 | 34.10 / 34.58 | 112.40 / 110.68 | 6.98 / 6.89 | 109.36 / 110.10 | 107.51 / 106.71 |
| 4 | 34.66 / 34.81 | 114.07 / 114.60 | 6.92 / 7.01 | 108.75 / 108.40 | 103.78 / 103.56 |

Los dos controles distan entre sí del 0.08 al 2.07 por ciento. Una arena cuesta del 8.5 al 14.1 por
ciento en cada medida salvo la edición con un crate. Dos arenas no cuestan nada en ninguna medida y
en ningún orden: del −3.4 al +0.1 por ciento, y ocho clientes preparan un 2.9 y un 3.2 por ciento
más por segundo. Cuatro arenas quedan dentro de la distancia de los controles. Según la regla, dos
es el número más pequeño sin precio. La segunda parte de la regla, la memoria tras 100,000
preparaciones con dos arenas frente a ninguna, no se midió; decide si la 0.1.47 fija la variable
para el proceso de análisis.

## 0.1.45

La 0.1.45 cambia qué valores leen del entorno una página y un crate, cómo se responden unos pocos
límites de un proyecto y lo que el intérprete escribe del búfer de la salida estándar después de
detener una página (W6). Ese rescate necesita las posiciones de los campos del búfer, que el análisis
encuentra en el layout de la biblioteca estándar, así que toca el camino de una preparación. Medida
sobre el código de la etiqueta, `e27d2df0`, como rondas por turnos de programas instalados y con
cada fase de `measure.py`; las arenas del proceso de análisis no se midieron para esta versión.

### Los programas instalados por turnos en la 0.1.45

| | |
| --- | --- |
| Fecha | 2026-12-28, de 22:53 a 22:59 |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir» |
| Programas | la 0.1.40 y la 0.1.44 tal como se instalan desde crates.io, la 0.1.45 instalada desde su crate empaquetado de `e27d2df0` fuera del checkout, 2,830,048 bytes, los mismos bytes que una compilación de release del checkout |
| Carga | `fib(27)`, 30 peticiones tras 3 de calentamiento, y 5 peticiones que termina el límite de pasos; cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | 15 rondas por turnos, dos veces, la segunda en orden inverso; la mediana de las medianas de las rondas |
| La máquina | en reposo: ningún otro proceso por encima del 1 por ciento de un procesador, carga de 0.95 a 0.97, presión del disco del 0.01 al 0.16 por ciento durante 60 s (`research/2026-12-28-0.1.45/measurement/`) |

| Programa | fib(27), primera pasada, ms | en orden inverso, ms | límite de pasos, primera pasada, ms | en orden inverso, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.501 (31.034 a 31.868) | 31.496 (31.368 a 31.692) | 466.291 | 478.431 |
| 0.1.44 | 31.955 (31.579 a 32.515) | 32.124 (31.727 a 32.879) | 483.788 | 485.420 |
| 0.1.45 | 31.788 (31.475 a 32.612) | 31.884 (31.668 a 32.328) | 482.883 | 483.691 |

- **fib(27):** la 0.1.45 queda un 0.5 y un 0.7 por ciento por debajo de la 0.1.44, y un 0.9 y un
  1.2 por ciento por encima de la versión fija 0.1.40.
- **La petición detenida por el límite de pasos:** un 0.2 y un 0.4 por ciento por debajo de la
  0.1.44; junto a la 0.1.40, 483.3 ms frente a 472.4 ms como mediana de las medianas, un 2.3 por
  ciento más alta (un 3.6 y un 1.1 por ciento en las dos pasadas). Todo por debajo del umbral del 4
  por ciento: ninguna diferencia que esta medición pueda distinguir.

### La medición completa de la 0.1.45

Medida de 23:00 del 2026-12-28 a 00:37 en una máquina en reposo, antes de la etiqueta. Cada fase de
`measure.py` corrió con ambos programas instalados, la 0.1.44 desde crates.io con 2,762,608 bytes y
la 0.1.45 desde su crate empaquetado con 2,830,048 bytes
(`research/2026-12-28-0.1.45/measurement/`). Las 37 esperas a una carga por debajo de 0.9 la
alcanzaron, la más larga tras 125 s, y otros procesos usaron hasta 0.11 procesadores durante una
ejecución. La presión de entrada y salida que informa el kernel, leída cada 30 s durante toda la
ejecución, fue del 0.1 por ciento de los últimos 10 s de mediana, del 28.4 por ciento en el p95 y
del 55.2 por ciento como máximo. La mediana y el p95 más bajos y más altos de tres ejecuciones por
turnos, con las bibliotecas sacadas de la caché de páginas antes de cada una, milisegundos.

| Medición | Muestras | 0.1.44 mediana | 0.1.44 p95 | 0.1.45 mediana | 0.1.45 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.974 a 7.784 | 9.999 a 11.043 | 7.028 a 7.173 | 7.685 a 11.003 |
| primera petición de un proceso nuevo | 20 | 35.262 a 37.382 | 49.304 a 58.307 | 36.252 a 36.917 | 50.879 a 59.642 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.167 a 0.200 | 0.197 a 0.252 | 0.148 a 0.176 | 0.181 a 0.231 |
| petición después de una edición, 7 líneas | 300 | 6.143 a 6.203 | 9.105 a 9.381 | 6.208 a 6.450 | 7.504 a 8.737 |
| petición después de una edición, 59 líneas | 300 | 7.769 a 7.912 | 8.497 a 8.912 | 7.876 a 8.159 | 9.009 a 11.254 |
| petición después de una edición, error de tipos | 300 | 10.445 a 10.482 | 11.168 a 11.411 | 10.469 a 10.522 | 13.318 a 15.243 |
| petición después de una edición, 196 líneas | 300 | 35.239 a 35.772 | 44.437 a 47.943 | 35.422 a 35.684 | 42.924 a 47.300 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.710 a 24.878 | 32.844 a 34.179 | 24.653 a 24.690 | 33.160 a 34.858 |
| petición fib(27) interpretada | 30 | 31.613 a 32.749 | 33.185 a 37.940 | 31.078 a 31.655 | 32.827 a 33.251 |
| petición detenida por el límite de pasos | 10 | 475.449 a 491.510 | 495.587 a 503.619 | 476.523 a 486.511 | 492.364 a 579.681 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.011 a 67.030 | 68.068 a 78.263 | 67.008 a 67.049 | 67.997 a 92.767 |
| formulario para un expediente que ya está guardado | 300 | 0.408 a 0.444 | 0.772 a 0.785 | 0.433 a 0.442 | 0.701 a 0.803 |
| lista leída del almacén | 300 | 0.378 a 0.398 | 0.424 a 0.671 | 0.376 a 0.436 | 0.432 a 0.477 |

- **La petición después de una edición de una página pequeña queda por encima de la 0.1.44,** la
  mediana más baja frente a la más baja y la más alta frente a la más alta: 6.208 a 6.450 ms junto a
  6.143 a 6.203 ms para 7 líneas, 7.876 a 8.159 ms junto a 7.769 a 7.912 ms para 59 líneas, de 0.065
  a 0.247 ms o un 1.1 a 4.0 por ciento más. Con las bibliotecas escritas en la caché de páginas
  justo antes, 5.496 a 5.643 ms junto a 5.461 a 5.566 ms y 7.266 a 7.369 ms junto a 7.181 a 7.269
  ms, de 0.035 a 0.100 ms o un 0.6 a 1.4 por ciento más. La búsqueda de la dirección de la salida
  estándar que queda en cada preparación explica unos 0.05 ms según la sonda de abajo; el resto no
  está explicado y queda abierto para la 0.1.46 (M18 en `CONTRIBUTING.md`). El precio de 4 a 5 ms
  que tenía el primer estado de W6 ha desaparecido; véase «Un precio encontrado antes de la
  etiqueta».
- **Las filas del intérprete se solapan o quedan más bajas:** fib(27) tarda 31.078 a 31.655 ms junto
  a 31.613 a 32.749 ms, la petición detenida por el límite de pasos 476.523 a 486.511 ms junto a
  475.449 a 491.510 ms. Coincide con las rondas por turnos de arriba.
- **De los once programas de ejemplo uno queda fuera,** `vorgaenge.rs` con `records.rs`: 0.335 a
  0.340 ms con la 0.1.45 junto a 0.316 a 0.331 ms con la 0.1.44, con los mismos pasos, un 2.7 a 6.0
  por ciento más. Los intervalos no se solapan. En la medición de `5fd440a0`, cuyo intérprete es el
  mismo código, quedaba por debajo de la 0.1.44 (0.327 a 0.342 ms junto a 0.341 a 0.373 ms); eso
  habla a favor de una dispersión entre ejecuciones y no la demuestra. Sin decidir; queda abierto
  para la 0.1.46 (M18 en `CONTRIBUTING.md`).
- **El primer arranque con una carpeta de caché vacía** tarda 14.25, 14.83 y 14.78 s con la 0.1.45 y
  14.91, 14.98 y 14.58 s con la 0.1.44, tres arranques de cada una por turnos.
- **El binario es 67,440 bytes más grande** que el de la 0.1.44 tal como se instala, 2,830,048 junto
  a 2,762,608 bytes; no se afirma ninguna causa.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.4 a 35.7 ms de mediana
  con un cliente y 35.5 a 35.7 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  100.3 a 102.5 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.5 a 63.6 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 133.8 MiB con la
  0.1.45 y 134.6 MiB con la 0.1.44.
- **La ejecución larga, cuatro clientes en cuatro páginas,** 100,000 preparaciones con la 0.1.45 y
  20,000 con la 0.1.44: tras 20,000 los procesos de análisis juntos retienen 292.7 MiB de memoria
  anónima donde la 0.1.44 retiene 277.7 MiB, y 353.5 MiB tras 100,000; con el servidor, 319.9, 306.1
  y 380.4 MiB. Ejecuciones sueltas de la dispersión descrita en la 0.1.44 (M1); no muestran ninguna
  diferencia entre las versiones.
- **La interfaz:** la primera petición tras un cambio de la página de 8 líneas tarda 5.985 a 6.776
  ms de mediana en las cuatro vías y las tres ejecuciones, donde la medición de `5fd440a0` dio 10.078
  a 11.129 ms en su primera ejecución.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 21.99 a 22.33 ms de mediana; ambos procesos de una sesión retienen 131.0 a 131.1 MiB
  tras su primera vista previa. Medido con la compilación de release del checkout de `e27d2df0`, como
  hace la fase.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 396
  a 423 ms, los arranques posteriores tardan 134.16 a 137.40 ms; la petición tras un cambio de la
  página tarda 6.86 a 7.14 ms de mediana, tras un cambio de `Cargo.toml` 132.59 a 133.25 ms. Con un
  paquete de otras comprobaciones de desbordamiento los arranques posteriores tardan 246.58 a 255.86
  ms y la petición tras un cambio de `Cargo.toml` 245.54 a 248.78 ms.

### El arranque de la 0.1.45

La 0.1.45 no cambia nada en el arranque del servidor, y la medición no muestra nada: el arranque del
proceso hasta que el puerto está abierto tarda 7.028 a 7.173 ms junto a 6.974 a 7.784 ms, la primera
petición de un proceso nuevo 36.252 a 36.917 ms junto a 35.262 a 37.382 ms, el primer arranque con
una carpeta de caché vacía 14.25 a 14.83 s junto a 14.58 a 14.98 s. La fase `pause`, 15 arranques
por pausa antes de la primera petición, medianas en milisegundos:

| Pausa antes de la primera petición, s | 0.1.44 | 0.1.45 |
| ---: | ---: | ---: |
| 0.0 | 35.1 | 35.3 |
| 0.2 | 24.5 | 24.2 |
| 0.5 | 24.7 | 24.4 |
| 1.0 | 24.3 | 24.5 |

### Un precio encontrado antes de la etiqueta

El primer candidato de la 0.1.45, `5fd440a0`, se midió de la misma manera la misma tarde, desde las
17:46 (`research/2026-12-28-0.1.45/measurement-5fd440a0/`), y su petición después de una edición
tardó 9.798 a 11.651 ms para 7 líneas y 11.480 a 13.283 ms para 59 líneas, donde la 0.1.44 tardó
5.457 a 6.189 ms y 7.235 a 8.022 ms. Las filas del intérprete, el arranque y el programa de 196
líneas no cambiaron. Estos números no son los de la 0.1.45; son la razón de la corrección. La causa
fue el primer estado del rescate W6, que buscaba en el layout de la salida estándar en cada
preparación y hacía que el compilador calculara las rutas visibles de cada crate para el nombre de
`flush_buf`. Programas construidos igual a partir de `164c2e36`, `ef90dc9e` y la corrección, 5
rondas por turnos de 100 ediciones cada una, mediana en milisegundos
(`research/2026-12-28-0.1.45/edit/`):

| Programa | antes del rescate | el primer estado del rescate | 0.1.45 |
| --- | ---: | ---: | ---: |
| 7 líneas | 5.435 | 9.588 | 5.505 |
| 59 líneas | 6.963 | 11.163 | 6.989 |
| 196 líneas | 32.768 | 33.240 | 32.773 |

Una sonda de cada parte de la búsqueda dio, para la página de 7 líneas, 2.97 ms para
`visible_parent_map` y 0.46 ms para el layout del bloqueo; para la página de 196 líneas, cuya
preparación ya había calculado esa tabla, 0.32 ms en total. La búsqueda de la dirección que queda en
cada preparación tardó allí 0.05 ms. Cómo llega el programa de 196 líneas a calcular la tabla antes
no se ejecutó por separado.

### Las arenas del proceso de análisis

No medidas para la 0.1.45. Existe una ejecución sobre `5fd440a0`
(`research/2026-12-28-0.1.45/measurement-5fd440a0/arenas/`) y no se lee como resultado para esta
versión; la medición sigue con la 0.1.46.

### La memoria de los procesos de análisis en macOS (la 0.1.44 tal como se instala, medida para la 0.1.45)

Ejecutado por el agente «Rusterpret Debugger» en un Mac17,6 (Apple M5 Max, 18 procesadores lógicos, 64 GiB), macOS 27.3, el 2026-12-28 desde las 02:30, con `rusterpret` 0.1.44 instalado por `cargo +nightly-2026-11-14 install rusterpret@0.1.44 --locked` (`research/2026-12-28-0.1.45/mac/memory/evidence/`). El procedimiento de la fase `long` de `measure.py`: cuatro clientes, cada uno guarda su propia copia de una página de 196 líneas y la pide, 100,000 preparaciones en total, una muestra tras cada 4,000. Dos series. Cada preparación se confirmó en el registro del servidor, ninguna respuesta distinta de 200 y ningún error de transporte. El Mac entero usó del 13.4 al 56.3 por ciento de sus procesadores en 10 s, mediana 19.1, la medición incluida.

macOS no tiene una memoria anónima que leer como la tiene Linux. Dos números ocupan su lugar: el footprint (`phys_footprint`, la memoria que el sistema imputa a un proceso) y el tamaño residente de `ps`. Ninguno es comparable con la memoria anónima de las filas de Linux de arriba, y ninguna suma de aquí incluye el servidor.

| | serie 1 | serie 2 |
| --- | ---: | ---: |
| preparaciones, tiempo | 100,000 en 1,237.3 s | 100,000 en 1,004.6 s |
| footprint de cada proceso de análisis desde 20,000 preparaciones, MiB | 24.8 a 31.8 | 28.4 a 33.1 |
| footprint de los cuatro juntos a 20,000 y a 100,000, MiB | 108.4 y 105.8 | 117.3 y 115.2 |
| tamaño residente de los cuatro juntos a 20,000 y a 100,000, MiB | 433.2 y 501.5 | 481.3 y 533.7 |
| tamaño residente del servidor a 100,000, MiB | 50.7 | 52.3 |

El footprint se queda entre 24.8 y 33.1 MiB por proceso y no muestra ningún escalón según la regla de la medición (una distancia de al menos 1 MiB entre dos pares de puntos cuya propia dispersión es como mucho 0.25 MiB); dos procesos de cada serie se dispersaron más de 3 MiB en puntos sueltos y volvieron, lo que la regla lee como abierto. El tamaño residente sube en ambas series, de 12.3 a 20.3 MiB por proceso de 20,000 a 100,000 preparaciones, y no se estabiliza dentro de la ejecución. De qué se compone no se investigó; está abierto.

### La 0.1.45 en un Mac, añadida el 2026-12-29

Ejecuciones sueltas de la 0.1.45 publicada en un Mac con Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), tomadas por el agente «Rusterpret Debugger» en la aceptación de la
etiqueta, no por `measure.py` y no en una máquina de la que se sepa que estaba en reposo
(`research/2026-12-28-0.1.45/mac/v0.1.45/`).

| Qué | Segundos | 0.1.44, dos días antes |
| --- | ---: | ---: |
| instalador de la etiqueta, en un lugar vacío | 25.205 | 25.90 |
| `cargo install --locked rusterpret --version 0.1.45` | 23.674 | 18.87 |
| la línea única del README | 25.068 | 19.10 |
| primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 12.143 | 7.872 |
| el mismo arranque, hasta que la primera respuesta está completa | 12.347 | 8.015 |
| un segundo arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 12.531 | no ejecutado |
| el mismo arranque, hasta que la primera respuesta está completa | 12.740 | no ejecutado |

El primer arranque tardó 4.3 segundos más que el de la 0.1.44 dos días antes, y las dos maneras de
instalar a través de cargo alrededor de 5 segundos más. Las dos versiones no se ejecutaron por
turnos, y la caché de archivos del sistema no se vació antes de ninguna de ellas; el revisor no lee
de ello ninguna pérdida de una versión. En Linux el primer arranque es el mismo con ambas versiones
(véase «La medición completa de la 0.1.45»).

Después ambas versiones se ejecutaron por turnos en ese Mac (Mac17,6, Apple M5 Max, 18 procesadores,
64 GiB de memoria), cada una instalada desde su etiqueta con `cargo install --locked --path`, por un
script del revisor y no por `measure.py` (`research/2026-12-28-0.1.45/mac/coldstart-ab/`). La página
es `pub fn run() -> i32 { 6 * 7 }`. Cada arranque tuvo una carpeta de caché vacía nueva, la caché de
archivos del sistema se dejó como estaba, el orden dentro de un par cambió de un par a otro, y dos
arranques por serie que sirvieron de calentamiento no se cuentan. Una serie usó la toolchain de
rustup y otra una copia de ella. Diez pares por serie, la mediana y el intervalo completo en
segundos; con diez ejecuciones no se da ningún p95, y el cambio se calcula con las medianas antes
de redondearlas. Cada arranque respondió 200 con `42`.

| Serie | Hasta que | 0.1.44 | Intervalo | 0.1.45 | Intervalo | Cambio |
| --- | --- | ---: | --- | ---: | --- | ---: |
| toolchain de rustup | se imprime la dirección | 9.132 | 8.805 a 9.793 | 9.081 | 8.839 a 9.400 | −0.55 % |
| toolchain de rustup | la primera respuesta está completa | 9.307 | 8.969 a 9.963 | 9.252 | 9.002 a 9.566 | −0.59 % |
| una copia de la toolchain | se imprime la dirección | 8.868 | 8.659 a 10.297 | 8.824 | 8.680 a 9.553 | −0.50 % |
| una copia de la toolchain | la primera respuesta está completa | 9.037 | 8.829 a 10.503 | 8.991 | 8.842 a 9.734 | −0.51 % |

En el Mac no se ve ninguna pérdida. La regla fijada antes de la ejecución lee una pérdida a partir
de más de un 5 por ciento en la mediana con intervalos separados, y «sin decidir» en cuanto se
reconoce carga ajena en un arranque contado. Máquinas virtuales y un navegador de otro trabajo se
ejecutaron durante cada uno de los 40 arranques contados, con una carga de 7.4 a 12.6 en un minuto,
así que el veredicto según la regla es «sin decidir». Los 12.1 y 12.5 segundos de la aceptación no
pertenecían a la versión; la causa de esos dos arranques no se conoce.

## 0.1.44

La 0.1.44 cambia lo que responde una página de un proyecto en unos pocos casos de una característica
inestable y nada del intérprete. Antes de la etiqueta se midió como rondas por turnos de programas
instalados y con la fase `crates` de `measure.py`; la ejecución completa de `measure.py` sigue y se
añade a esta sección.

### Los programas instalados por turnos en la 0.1.44

| | |
| --- | --- |
| Fecha | 2026-12-27, de 16:07 a 16:14 |
| Hardware | la máquina Linux de pruebas, véase «Cómo medir» |
| Programas | la 0.1.40 y la 0.1.43 tal como se instalan desde crates.io (0.1.43: 2,732,456 bytes), la 0.1.44 instalada desde su crate empaquetado de `751b8159` fuera del checkout, 2,762,512 bytes, los mismos bytes que una compilación instalada desde el checkout |
| Carga | `fib(27)`, 30 peticiones tras 3 de calentamiento, y 5 peticiones que termina el límite de pasos; cada programa arrancado de nuevo en cada ronda |
| Ejecuciones | 15 rondas por turnos, dos veces, la segunda en orden inverso; la mediana de las medianas de las rondas |
| La máquina | disco en reposo (presión del 0 al 3 por ciento); **por lo demás no en reposo:** una ejecución de Miri de otro usuario ocupó uno de los 32 procesadores todo el tiempo, carga de 2.0 a 2.1 |

| Programa | fib(27), primera pasada, ms | en orden inverso, ms | límite de pasos, primera pasada, ms | en orden inverso, ms |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 32.179 (31.981 a 32.681) | 32.084 (31.801 a 32.394) | 486.597 | 485.713 |
| 0.1.43 | 32.039 (31.595 a 32.323) | 31.978 (31.671 a 32.180) | 485.783 | 484.918 |
| 0.1.44 | 32.317 (32.061 a 32.749) | 32.331 (32.001 a 33.186) | 489.880 | 488.997 |

- **fib(27):** la 0.1.44 queda un 0.9 y un 1.1 por ciento por encima de la 0.1.43 y un 0.4 y un 0.8
  por ciento por encima de la versión fija 0.1.40; la petición detenida por el límite de pasos, un
  0.8 por ciento por encima de la 0.1.43 en ambas pasadas. Todo por debajo del umbral del 4 por
  ciento: ninguna diferencia que esta medición pueda distinguir.
- **Los tres programas** tardaron alrededor de un 1.6 por ciento más que en la máquina en reposo del
  día anterior (0.1.40: 31.619 y 31.647 ms entonces). Es el procesador que ocupaba otro usuario, o
  el día; no se buscó.
  Los números absolutos no pueden compararse con los del día anterior; las distancias dentro de las
  rondas sí, porque los programas se ejecutaron por turnos bajo la misma carga.
- **En las cuatro pasadas la 0.1.44 queda entre un 0.4 y un 1.1 por ciento por encima de las versiones
  con las que se compara.** Se nombra y no se lee como una pérdida: no cambió nada del intérprete, y
  es del tamaño que muestra M16 para el lugar donde acaba quedando el código.
- No se da ningún p95 para estas filas: una ronda es la mediana de 30 peticiones, y el intervalo de
  las 15 rondas está entre paréntesis.

### Un proyecto con un crate en la 0.1.44

Una sola medición del candidato, no rondas por turnos: la fase `crates` de `measure.py`, tres ejecuciones de la 0.1.44 sola, de 16:20 a 16:22 el mismo día,
el mismo programa, con una carga de 1.0 a 1.3 por la misma ejecución de otro usuario; ninguna de las
tres esperas a una carga por debajo de 0.9 la alcanzó.

| Medición | Muestras por ejecución | Mediana, tres ejecuciones, ms | p95, tres ejecuciones, ms |
| --- | ---: | ---: | ---: |
| primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 424.58 a 426.86 | lo mismo |
| su preparación de las dependencias, según el registro | 1 | 416 a 418 | lo mismo |
| arranques posteriores sobre el mismo proyecto | 4 | 132.63 a 135.04 | 134.53 a 136.31 |
| su preparación de las dependencias, según el registro | 4 | 124 a 125 | 124 a 127 |
| una petición sin cambios | 2,000 | 0.42 a 0.43 | 0.51 a 0.56 |
| la primera petición tras un cambio de la página | 200 | 6.50 a 6.66 | 7.27 a 9.76 |
| la primera petición tras un cambio de `Cargo.toml` | 20 | 132.14 a 133.81 | 134.51 a 136.13 |

La medición completa de la 0.1.43 dio de 392 a 412 ms para la primera preparación, de 125 a 129 ms
para las posteriores, de 6.82 a 6.92 ms tras un cambio de la página y de 131.7 a 133.4 ms tras un
cambio de `Cargo.toml`, otro día y en una máquina en reposo. Las dos no se midieron por turnos, así
que esto no es una comparación.

### La memoria de los procesos de análisis, medida de nuevo el 2026-12-27

Una corrección de lo que este archivo decía sobre la memoria de los procesos de análisis en la
ejecución larga. Nombraba ejecuciones sueltas: 319.7 MiB con la 0.1.42 y 338.9 MiB con la 0.1.43
tras 20,000 preparaciones, 353.3 MiB tras 100,000, y las llamaba la memoria de los procesos de
análisis, aunque el servidor estaba incluido. Eran puntos de una dispersión, y ninguna diferencia
entre versiones.

**Esto vale para cada suma de la ejecución larga de este archivo hasta la medición completa de la
0.1.43:** donde una frase dice que los procesos de análisis retienen un número de MiB tras 20,000 o
100,000 preparaciones, el número es la columna «anonymous sum» de `measure.py`, que desde la 0.1.1
suma la memoria anónima del servidor, de 19 a 29 MiB en las ejecuciones del 2026-12-27, a la de los
procesos de análisis. Cada una de esas frases remite aquí. Los números no se calcularon de nuevo;
las tablas de las ejecuciones bajo `research/` tienen el valor de cada proceso.

Hardware como en «Cómo medir»; cuatro clientes en cuatro páginas de 196 líneas, cada preparación una
edición; la memoria anónima del servidor y de sus cuatro procesos de análisis, leída tras cada 4,000
preparaciones (el servidor retiene de 19 a 29 MiB de las sumas de abajo); la 0.1.42, la 0.1.43 y la
0.1.44 tal como se instalan. 36 ejecuciones de 17:28 a 22:15 con la fase `long` de `measure.py`
(`research/2026-12-27-0.1.45/memory/`). La máquina no estaba en reposo, así que no se da ningún
tiempo de estas ejecuciones.

| Qué | Ejecuciones | El servidor y sus cuatro procesos de análisis, MiB | Un proceso de análisis, MiB |
| --- | ---: | --- | --- |
| 0.1.42 tras 20,000 | 8 | 303.6 a 344.1 | 65.8 a 101.1 |
| 0.1.43 tras 20,000 | 8 | 310.3 a 375.1 | 65.2 a 93.0 |
| 0.1.44 tras 20,000 | 8 | 301.2 a 387.1 | 53.8 a 105.2 |
| 0.1.42 tras 100,000 | 1 | 386.1 | 82.3 a 95.2 |
| 0.1.43 tras 100,000 | 1 | 358.6 | 73.6 a 93.5 |
| 0.1.44 tras 100,000 | 2 | 338.3 y 441.2 | 74.2 a 112.8 |
| 0.1.44 tras 500,000 | 1 | 405.3 | 93.6 a 94.9 |
| 0.1.44 tras 100,000 con `MALLOC_ARENA_MAX=1` | 2 | 169.5 y 169.6 | 37.5 a 37.6 |
| 0.1.44 tras 100,000 con `MALLOC_ARENA_MAX=2` | 1 | 226.4 | 38.3 a 56.5 |
| 0.1.44 tras 100,000 con `MALLOC_ARENA_MAX=4` | 1 | 333.8 | 75.8 a 78.4 |

- **Ninguna diferencia entre las versiones.** Tras 20,000 preparaciones cada versión se dispersa de
  una ejecución a otra tanto como distan las versiones entre sí. Cinco de las ejecuciones tenían al
  lado una compilación fija; los valores altos llegaron también sin ella.
- **La memoria está en escalones.** Un proceso está cerca de 73 MiB, cerca de 93 o cerca de 112, y
  cambia de escalón en algún momento de la ejecución, hacia arriba y también hacia abajo; el valor
  suelto más alto visto es 113.3 MiB. Así que el número tras 20,000 dice demasiado poco: en cada una
  de las cuatro ejecuciones de más de 100,000 sin ajuste la suma siguió subiendo, entre un 2 y un 27
  por ciento.
- **Los escalones son arenas del asignador de memoria de glibc.** Con una arena cada proceso retiene
  37.5 MiB durante 100,000 preparaciones, en ambas ejecuciones, sin escalón; con dos arenas los
  escalones son 38 y 56 MiB. Una arena más cuesta unos 18 a 19 MiB, y el asignador crea una cuando
  dos hilos del compilador piden en el mismo momento, por eso la altura es cuestión de tiempos.
- **No se vio ningún límite superior.** Durante 500,000 preparaciones ningún proceso pasó de 95.4
  MiB, pero uno cambió de escalón tan tarde como tras 400,000, y otra ejecución alcanzó 112 MiB en
  24,000. Rusterpret nunca renueva un proceso de análisis por su edad, y `--analysis-memory` limita
  el espacio de direcciones desde 1,024 MiB, así que no lo detiene.
- **Para quien opera el servidor:** sin la interfaz para programas el servidor pasa su entorno, y
  `MALLOC_ARENA_MAX` fijada para el servidor limita las arenas de los procesos de análisis. Lo que
  eso cuesta en tiempo no se midió: las ejecuciones con una arena tardaron alrededor de un 10 por ciento más que
  las demás y la ejecución con dos no, en una máquina que no estaba en reposo. Detrás de la interfaz
  la variable no llega al proceso de análisis.
- **Medido en Linux con glibc.** No medido en macOS, donde esa variable no tiene significado.

### La 0.1.44 en un Mac, añadida el 2026-12-27

Ejecuciones sueltas de la 0.1.44 publicada en un Mac con Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), tomadas por el agente «Rusterpret Debugger» en la aceptación de la etiqueta,
no por `measure.py` y no en una máquina de la que se sepa que estaba en reposo
(`research/2026-12-27-0.1.44/mac/v0.1.44/`).

| Qué | Segundos |
| --- | ---: |
| instalador de la etiqueta, en un lugar vacío | 25.90 |
| `cargo install rusterpret@0.1.44 --locked` | 18.87 |
| la línea única del README | 19.10 |
| primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 7.872 |
| el mismo arranque, hasta que la primera respuesta está completa | 8.015 |

### La alineación de los bucles (M16): encontrada en Linux, no adoptada

No es la medición de un release: una búsqueda de la causa de la dispersión que encontró la 0.1.43,
con programas compilados a partir de la fuente de la 0.1.42. Hardware y método como en «Una función
sin sentido» de la 0.1.43: la máquina Linux de pruebas, `fib(27)`, los programas preguntados por
turnos con `ab.py`, 15 rondas, cada ejecución repetida una vez en orden inverso; la salida en bruto en
`research/2026-12-27-0.1.44/alignment/`.

| Compilación de las once fuentes (una sin cambios, diez con una función sin sentido) | Dispersión de las medianas | Tamaño del programa |
| --- | ---: | ---: |
| tal como se publicó | 3.7 por ciento (0.1.43) | tal como se publicó |
| bucles alineados a 64 bytes (`-C llvm-args=-align-loops=64`) | 0.5 a 0.8 por ciento | 119 KB más |
| bucles alineados a 32 bytes, tres de las fuentes | 0.4 a 0.6 por ciento | 39 KB más |
| solo las funciones alineadas a 64 bytes, cinco de las fuentes | 0.8 a 1.0 por ciento | no anotado aquí, véanse los archivos |
| solo la función caliente alineada mediante un atributo, cinco de las fuentes | como sin él | tal como se publicó |

- **Lo que dice:** en esta máquina el tiempo del intérprete se mueve con el lugar donde queda el
  código máquina de sus bucles, y una función añadida en cualquier parte mueve ese lugar. Con 16
  bytes las compilaciones son byte a byte las habituales.
- **En qué condiciones:** las ejecuciones de las once fuentes con ambos flags, de funciones y bucles
  por separado y del atributo corrieron en una máquina en reposo entre las 02:48 y las 04:19 del
  2026-12-27. La ejecución de las once fuentes solo con los bucles y la de los pasos 32 y 64
  corrieron de 04:27 a 05:24 mientras la comprobación diaria del sistema cargaba el disco; son
  búsquedas, y las cifras de 32 bytes de arriba vienen de una ejecución así.
- **En un Mac el mismo flag lo empeora.** Cinco de las fuentes, compiladas en un Mac con Apple Silicon
  (`aarch64-apple-darwin`) por el agente «Rusterpret Debugger», 15 rondas, en orden directo e
  inverso, en una máquina que no estaba en reposo (carga mediana de 3.5 y 2.1):

| Bucles alineados a | Dispersión de las cinco medianas, en orden directo e inverso | Mediana, en orden directo e inverso |
| --- | ---: | ---: |
| nada | 0.983 y 1.108 ms (5.5 y 6.4 por ciento) | 18.240 y 17.471 ms |
| 32 bytes | 3.250 y 3.083 ms | 20.923 y 20.489 ms |
| 64 bytes | 3.030 y 2.697 ms | 18.719 y 18.125 ms |

- **Así que no se cambió ninguna compilación.** Un flag en un perfil vale para cada destino, y un
  manifiesto que lo lleva detiene cada proyecto debajo de un checkout de Rusterpret (véase el
  registro de cambios). Una compilación de release de la 0.1.44 se compila como la de la 0.1.43.

### El umbral vale solo para Linux sobre x86_64

El umbral del 4 por ciento se apoya en once compilaciones en la máquina Linux de pruebas. En el Mac
las cinco compilaciones sin flag quedaron a un 5.5 y un 6.4 por ciento de distancia, en una máquina
que no estaba en reposo. Hasta que un ensayo en un Mac en reposo dé su propia cifra, este archivo no
compara la velocidad del intérprete entre dos versiones en macOS en ninguna afirmación por debajo de
esa dispersión (M17 del inventario).

## 0.1.43

Medido el 2026-12-26 en la máquina Linux descrita en la 0.0.3, con la misma toolchain. **No es la
medición completa de un release:** la 0.1.43 corrige dos respuestas erróneas, y el coordinador
decidió que no espera a `measure.py`, cuyas fases siguen y se añaden abajo. Lo que hay aquí son
rondas por turnos de programas instalados, y el ensayo que hay detrás del umbral que el
procedimiento de release tiene a partir de esta versión.

### Los programas instalados por turnos en la 0.1.43

15 rondas, cada programa arrancado por turnos, la mediana de 30 peticiones fib(27) y de 5 peticiones
terminadas por el límite de pasos por ronda; la mediana de las rondas, milisegundos. Dos veces, la
segunda en orden inverso, de 21:18 a 21:27, con una carga de 1.1 a 1.2. De la 0.1.40 a la 0.1.42 tal
como se instalan desde crates.io, la 0.1.43 desde su crate empaquetado de `084df2e4`, instalado
fuera del checkout (2,732,376 bytes) (`research/2026-12-26-0.1.43/rounds/`).

| Programa | fib(27), primera pasada | fib(27), en orden inverso | límite de pasos, primera pasada | límite de pasos, en orden inverso |
| --- | ---: | ---: | ---: | ---: |
| 0.1.40 | 31.619 | 31.647 | 477.877 | 480.983 |
| 0.1.41 | 31.908 | 31.997 | 485.836 | 484.701 |
| 0.1.42 | 31.919 | 31.936 | 483.655 | 482.837 |
| 0.1.43 | 31.737 | 32.028 | 483.645 | 485.103 |

- **La 0.1.43 junto a la 0.1.42:** fib(27) un 0.6 por ciento más baja y un 0.3 por ciento más alta,
  el límite de pasos igual y un 0.5 por ciento más alto. Junto a la versión fija 0.1.40: fib(27) un
  0.4 y un 1.2 por ciento más alta, el límite de pasos un 1.2 y un 0.9 por ciento más alto. Todo por
  debajo del umbral del 4 por ciento: ninguna diferencia que esta medición pueda distinguir.
- **El 3 por ciento de la 0.1.42 no aparece aquí.** La medición completa de la 0.1.42 mostró fib(27)
  alrededor de un 3 por ciento por encima de la 0.1.41, y las rondas de aquella tarde entre un 1 y
  un 2.5 por ciento. En estas rondas las dos tardan 31.908 y 31.919 ms, luego 31.997 y 31.936 ms.
  Los programas son los mismos archivos que entonces.
- **Un estado del programa antes,** antes de la última corrección de la revisión, de 20:58 a 21:07:
  31.931, 31.986, 32.033 y 31.858 ms para las cuatro versiones, luego 31.625, 31.977, 31.991 y
  31.937 ms (`research/2026-12-26-0.1.43/rounds/before-f25/`).

### Una función sin sentido (M16)

La pregunta era cuánto se mueve la velocidad de un mismo intérprete cuando se añade código junto a
él. Se compilaron once programas a partir de la fuente de la 0.1.42 con
`cargo install --locked --path`, uno tras otro desde la misma carpeta: la fuente sin cambios, y diez
veces la fuente con una función añadida que nada necesita, una pequeña (una expresión) o una grande
(un bucle con cinco brazos que dan formato a texto), en uno de cinco lugares del archivo (delante
del intérprete, delante de los procesos del análisis, delante de la preparación de crates, delante
de la línea de comandos, al final), llamada una vez al inicio del programa. El programa sin cambios
tiene los bytes de la 0.1.42 instalada desde su crate empaquetado, y compilado dos veces tuvo los
mismos bytes. Corrió como dos de los doce programas de una ronda. 15 rondas por turnos, dos veces,
la segunda en orden inverso, de 19:52 a 20:21, con una carga de 1.1; fib(27), la mediana de las
rondas, milisegundos (`research/2026-12-26-0.1.43/one-function/`).

| Programa | primera pasada | en orden inverso |
| --- | ---: | ---: |
| sin cambios | 32.126 | 32.376 |
| sin cambios, el mismo archivo otra vez | 32.589 | 32.071 |
| pequeña, delante del intérprete | 31.426 | 31.464 |
| grande, delante del intérprete | 31.497 | 31.558 |
| pequeña, delante de los procesos del análisis | 31.835 | 31.757 |
| grande, delante de los procesos del análisis | 32.033 | 31.959 |
| pequeña, delante de la preparación de crates | 31.785 | 31.810 |
| grande, delante de la preparación de crates | 32.094 | 32.065 |
| pequeña, delante de la línea de comandos | 31.865 | 31.897 |
| grande, delante de la línea de comandos | 32.032 | 32.027 |
| pequeña, al final | 31.804 | 31.814 |
| grande, al final | 32.060 | 31.939 |

- **Un programa junto a sí mismo:** los dos arranques del mismo archivo quedan a un 1.4 por ciento
  de distancia en la primera pasada y a un 1.0 por ciento en la segunda, y uno de ellos se mueve un
  1.6 por ciento entre las pasadas.
- **Una función mueve el intérprete alrededor de un 2 por ciento:** con la función delante del
  intérprete, pequeña o grande, fib(27) tarda 31.4 a 31.6 ms en ambas pasadas, junto a 32.1 a 32.6
  ms del programa sin cambios. No lo causa el orden de los programas en una ronda: la pasada en
  orden inverso muestra lo mismo.
- **Toda la dispersión** de los once programas va de 31.426 a 32.589 ms, un 3.7 por ciento del más
  bajo.
- **El umbral.** A partir de la 0.1.43, para una fila cuyo tiempo es el tiempo del intérprete, una
  diferencia entre dos versiones cuenta como pérdida o ganancia solo por encima del 4 por ciento, en
  rondas por turnos de programas instalados, repetidas una vez en orden inverso. Las rondas corren
  también contra una versión fija, la 0.1.40 tal como se instala, con el mismo umbral para la
  distancia a ella. La regla dice lo que esta medición no puede distinguir; no dice que por debajo
  no haya nada.
- **No buscado:** qué propiedad del código máquina mueve el tiempo. Las vías para averiguarlo, la
  alineación del bucle y de las funciones y el orden de las funciones, siguen abiertas (M16).
  **Buscado en la 0.1.44:** en Linux es el lugar donde quedan los bucles, véase «La alineación de
  los bucles» en la 0.1.44, y el umbral se muestra solo para Linux sobre x86_64.

### La medición completa de la 0.1.43, añadida el 2026-12-27

Medida de 23:04 del 2026-12-26 a 00:39 en una máquina en reposo, después de la publicación. Cada fase
de `measure.py` corrió con ambos programas tal como se instalan desde crates.io, la 0.1.42 con
2,713,472 bytes y la 0.1.43 con 2,732,456 bytes; el registro dice «built alike»
(`research/2026-12-26-0.1.43/measurement-full/`). Las 37 esperas a una carga por debajo de 0.9 la
alcanzaron, la más larga tras 125 s, y otros procesos usaron 0.02 a 0.06 procesadores durante una
ejecución. La presión de entrada y salida que informa el kernel, leída cada 30 s durante toda la
ejecución, fue del 0.1 por ciento de los últimos 10 s de mediana, del 32.5 por ciento en el p95 y del
67.6 por ciento como máximo. La mediana y el p95 más bajos y más altos de tres ejecuciones por
turnos, milisegundos.

| Medición | Muestras | 0.1.42 mediana | 0.1.42 p95 | 0.1.43 mediana | 0.1.43 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.440 a 7.734 | 7.844 a 9.228 | 7.261 a 7.405 | 8.131 a 10.013 |
| primera petición de un proceso nuevo | 20 | 36.762 a 43.773 | 55.036 a 59.571 | 36.113 a 38.825 | 45.850 a 53.892 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.182 a 0.190 | 0.240 a 0.254 | 0.161 a 0.199 | 0.202 a 0.239 |
| petición después de una edición, 7 líneas | 300 | 6.239 a 6.281 | 8.779 a 9.139 | 6.167 a 6.279 | 7.710 a 9.616 |
| petición después de una edición, 59 líneas | 300 | 7.925 a 8.017 | 10.648 a 11.719 | 7.951 a 8.020 | 9.214 a 11.012 |
| petición después de una edición, error de tipos | 300 | 10.395 a 10.568 | 11.598 a 14.906 | 10.399 a 10.516 | 12.537 a 15.151 |
| petición después de una edición, 196 líneas | 300 | 35.620 a 36.155 | 45.862 a 48.930 | 35.727 a 36.115 | 45.803 a 50.111 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.802 a 24.908 | 33.791 a 34.264 | 24.771 a 24.868 | 32.709 a 33.838 |
| petición fib(27) interpretada | 30 | 31.549 a 32.250 | 33.128 a 34.580 | 31.696 a 31.764 | 32.655 a 33.166 |
| petición detenida por el límite de pasos | 10 | 484.081 a 491.646 | 496.290 a 505.831 | 477.198 a 486.877 | 486.261 a 507.262 |
| formulario que guarda un expediente (`sync_all`) | 300 | 66.984 a 67.043 | 78.158 a 78.186 | 66.993 a 67.096 | 78.152 a 100.675 |
| formulario para un expediente que ya está guardado | 300 | 0.424 a 0.460 | 0.528 a 0.769 | 0.414 a 0.422 | 0.705 a 0.735 |

- **Las medianas de diez filas se solapan con las de la 0.1.42, dos quedan más bajas y ninguna más
  alta:** el arranque del proceso, 7.261 a 7.405 ms junto a 7.440 a 7.734 ms, y el formulario para un
  expediente que ya está guardado, 0.414 a 0.422 ms junto a 0.424 a 0.460 ms. Nada en la 0.1.43 se
  cambió para ninguno de los dos, y ninguno se toma por una ganancia.
- **Las filas del intérprete se solapan:** fib(27) tarda 31.696 a 31.764 ms junto a 31.549 a 32.250
  ms, la petición detenida por el límite de pasos 477.198 a 486.877 ms junto a 484.081 a 491.646 ms.
  Coincide con las rondas por turnos de arriba.
- **De los once programas de ejemplo uno queda fuera,** `math.rs` con 3.267 a 3.315 ms junto a 3.215
  a 3.252 ms, un 1.6 por ciento más alto con los mismos pasos: por debajo del umbral del 4 por
  ciento, nombrado y no leído como una pérdida.
- **El primer arranque con una carpeta de caché vacía** tarda 14.29 a 14.96 s con la 0.1.43 y 14.61
  a 14.74 s con la 0.1.42, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.4 a 35.6 ms de mediana
  con un cliente y 35.5 a 35.7 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  100.9 a 101.6 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.2 a 62.7 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 132.2 MiB con la
  0.1.43 y 135.1 MiB con la 0.1.42.
- **La ejecución larga de `measure.py`, cuatro clientes en cuatro páginas,** 100,000 preparaciones
  con la 0.1.43 y 20,000 con la 0.1.42: tras 20,000 los procesos de análisis retienen 338.9 MiB de
  memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.42 retiene 319.7 MiB, y 353.3 MiB tras 100,000. Uno de los cuatro de
  la 0.1.43 estuvo en el escalón más alto de unos 93 MiB desde 20,000, los demás cerca de 73 MiB,
  como los cuatro de la 0.1.42 (M1 del inventario). **Corregido el 2026-12-27:** son ejecuciones
  sueltas de una dispersión y no muestran ninguna diferencia entre las versiones; véase «La memoria
  de los procesos de análisis, medida de nuevo» en la 0.1.44.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.9 a 21.1 ms de mediana; ambos procesos de una sesión retienen 147.3 a 147.9 MiB
  tras 200 guardados.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 392
  a 412 ms, los arranques posteriores tardan 125 a 129 ms; la petición tras un cambio de la página
  tarda 6.82 a 6.92 ms de mediana, tras un cambio de `Cargo.toml` 131.7 a 133.4 ms. Con un paquete de
  otras comprobaciones de desbordamiento los arranques posteriores tardan 248.48 a 248.94 ms y la
  petición tras un cambio de `Cargo.toml` 246.29 a 248.21 ms.

### La 0.1.43 en un Mac, añadida el 2026-12-26

Ejecuciones sueltas de la 0.1.43 publicada en un Mac con Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), tomadas por el agente «Rusterpret Debugger» en la aceptación de la etiqueta,
no por `measure.py` y no en una máquina de la que se sepa que estaba en reposo: las dos primeras
instalaciones corrieron en paralelo durante un rato (`research/2026-12-26-0.1.43/mac-v0.1.43/`).

| Qué | Segundos |
| --- | ---: |
| instalador de la etiqueta, en un lugar vacío | 18.62 |
| `cargo install rusterpret@0.1.43 --locked` | 18.62 |
| la línea única del README | 18.14 |
| actualización desde la 0.1.42 con `cargo install --locked` | 17.63 |
| primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 8.702 |
| el mismo arranque, hasta que la primera respuesta está completa | 8.864 |

## 0.1.42

Medido el 2026-12-26 en la máquina Linux descrita en la 0.0.3, con la misma toolchain, de 15:39 a
17:18, en una máquina en reposo: la comprobación diaria del sistema había terminado una hora antes,
las 37 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 120 s, y otros
procesos usaron 0.01 a 0.05 procesadores durante una ejecución. La presión de entrada y salida que
informa el kernel, leída cada 30 s, fue del 0.1 por ciento de los últimos 10 s de mediana, del 43.4
por ciento en el p95 y del 76.0 por ciento como máximo. Es la primera medición completa con ambos
programas tal como los instala un usuario: cada fase de `measure.py` corrió con la 0.1.41 desde
crates.io (2,712,784 bytes) y la 0.1.42 desde su crate empaquetado, instalado fuera del checkout
(2,713,392 bytes). Lo que cambió en el camino de una petición: nada; el programa difiere de la
0.1.41 en un campo de `about` y en lo que hace en macOS (`research/2026-12-26-0.1.42/measurement/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-25 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con `codegen-units = 1`, instalado desde el crate empaquetado de `55c3be90`, 2,713,392 bytes |
| Comparado con | `rusterpret` 0.1.41 tal como se instala desde crates.io, 2,712,784 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 37 esperas a una carga por debajo de 0.9 la alcanzaron todas; otros procesos usaron 0.01 a 0.05 procesadores durante una ejecución; no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.42

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.41 mediana | 0.1.41 p95 | 0.1.42 mediana | 0.1.42 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.063 a 7.211 | 8.012 a 11.171 | 7.008 a 7.579 | 10.160 a 10.706 |
| primera petición de un proceso nuevo | 20 | 36.958 a 43.299 | 58.220 a 61.837 | 34.421 a 36.118 | 46.112 a 49.371 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.147 a 0.197 | 0.177 a 0.257 | 0.147 a 0.211 | 0.180 a 0.277 |
| petición después de una edición, 7 líneas | 300 | 6.119 a 6.278 | 7.072 a 9.016 | 6.165 a 6.304 | 8.214 a 8.867 |
| petición después de una edición, 59 líneas | 300 | 7.862 a 7.965 | 10.226 a 11.810 | 7.748 a 7.936 | 8.565 a 10.705 |
| petición después de una edición, error de tipos | 300 | 10.369 a 10.468 | 12.930 a 14.543 | 10.408 a 10.444 | 11.381 a 14.196 |
| petición después de una edición, 196 líneas | 300 | 35.498 a 35.687 | 45.312 a 47.789 | 35.496 a 35.578 | 44.973 a 47.931 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.590 a 24.927 | 32.646 a 34.094 | 24.713 a 24.769 | 33.436 a 34.465 |
| petición fib(27) interpretada | 30 | 31.123 a 31.776 | 32.700 a 32.940 | 32.400 a 32.751 | 33.493 a 34.334 |
| petición detenida por el límite de pasos | 10 | 477.383 a 493.654 | 493.527 a 506.611 | 485.802 a 496.059 | 504.489 a 508.129 |
| formulario que guarda un expediente (`sync_all`) | 300 | 77.609 a 89.265 | 79.053 a 101.091 | 77.990 a 144.610 | 79.044 a 223.396 |
| formulario para un expediente que ya está guardado | 300 | 0.427 a 0.447 | 0.541 a 0.766 | 0.410 a 0.440 | 0.729 a 0.786 |

- **fib(27) queda más alta con la 0.1.42, y no cambió ninguna línea del intérprete:** 32.400 a
  32.751 ms junto a 31.123 a 31.776 ms, alrededor de un 3 por ciento. Mirado una vez más con los
  programas instalados por turnos, 15 rondas, la mediana de las rondas, dos veces: 31.563 ms con la
  0.1.40, 31.887 ms con la 0.1.41 y 32.679 ms con la 0.1.42, y en la segunda pasada 31.451, 31.773 y
  32.122 ms; la compilación del checkout de la 0.1.42 tardó 32.120 ms en esa pasada, lo mismo que la
  instalada. Así que el intérprete se volvió entre un 1 y un 2.5 por ciento más lento con cada una de
  las dos versiones cuyos cambios están en otra parte. Una sola unidad hizo la compilación igual en
  cada carpeta, como muestran las dos compilaciones de la 0.1.42; no mantuvo la velocidad del
  intérprete al margen del código añadido en otra parte, como la 0.1.40 dijo que haría. No se buscó
  la causa (M16 del inventario).
- **La petición detenida por el límite de pasos se solapa,** 485.802 a 496.059 ms junto a 477.383 a
  493.654 ms, y en las rondas por turnos tardó 478.736, 476.336 y 481.956 ms, luego 474.455, 477.209
  y 485.617 ms: se inclina en el mismo sentido, en menor medida.
- **La primera petición de un proceso nuevo queda más baja,** 34.421 a 36.118 ms junto a 36.958 a
  43.299 ms; no se toma por una ganancia. Las otras diez filas se solapan.
- **De los once programas de ejemplo dos quedan más bajos y uno más alto:** `doubled.rs` con 0.148
  a 0.162 ms junto a 0.167 a 0.199 ms, `abstractions.rs` con 0.375 a 0.386 ms junto a 0.414 a 0.433
  ms, y `details.rs` con 0.836 a 0.857 ms junto a 0.805 a 0.813 ms.
- **El primer arranque con una carpeta de caché vacía** tarda 14.57 a 14.86 s con la 0.1.42 y 14.73
  a 14.83 s con la 0.1.41, tres arranques cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.7 ms de mediana
  con un cliente y 35.4 a 35.7 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  98.6 a 100.9 ms mientras todos los procesadores están ocupados.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 133.2 MiB con la
  0.1.42 y 133.1 MiB con la 0.1.41.
- **La ejecución larga de `measure.py`, cuatro clientes en cuatro páginas,** 100,000 preparaciones
  con la 0.1.42 y 20,000 con la 0.1.41: tras 100,000 los cuatro procesos de análisis de la 0.1.42
  retienen 94.0, 75.4, 68.0 y 93.5 MiB de memoria anónima, 358.6 MiB con el servidor; tras 20,000
  los de la 0.1.41 retienen 72.3, 73.8, 73.4 y 72.4 MiB, 317.5 MiB con el servidor (M1 del
  inventario).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.7 a 21.0 ms de mediana; ambos procesos de una sesión retienen 148.3 a 148.4 MiB
  tras 200 guardados.

### Una página de un proyecto en la 0.1.42

- **Un proyecto cuyos paquetes comparten las comprobaciones de la página, tres ejecuciones:** el
  primer arranque prepara las dependencias en 436 a 458 ms, los arranques posteriores en 126 a 127
  ms; la petición tras un cambio de la página tarda 6.78 a 6.93 ms de mediana, tras un cambio de
  `Cargo.toml` 132.0 a 133.3 ms.
- **Un proyecto en el que un paquete tiene otras comprobaciones de desbordamiento, tres
  ejecuciones:** el primer arranque tarda 703.50 a 735.94 ms hasta que se imprime la dirección, los
  arranques posteriores 245.98 a 249.25 ms de mediana, la petición tras un cambio de `Cargo.toml`
  245.05 a 247.57 ms.

### La 0.1.42 en un Mac, añadida el 2026-12-26

Ejecuciones sueltas de la 0.1.42 publicada en un Mac con Apple Silicon (macOS 27.3,
`aarch64-apple-darwin`), tomadas por el agente «Rusterpret Debugger» en la aceptación de la etiqueta,
no por `measure.py` y no en una máquina de la que se sepa que estaba en reposo: algunas de las
instalaciones se solaparon con la compilación de una prueba
(`research/2026-12-26-0.1.42/mac-v0.1.42/`).

| Qué | Segundos |
| --- | ---: |
| instalador de la etiqueta, en un lugar vacío | 17.080 |
| `cargo install rusterpret@0.1.42 --locked` | 17.056 |
| la línea única del README | 18.650 |
| actualización desde la 0.1.41 con `cargo install --locked` | 15.540 |
| primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 7.455 |
| el mismo arranque, hasta que la primera respuesta está completa | 7.594 |

El primer arranque de la 0.1.41 con una carpeta de caché vacía tardó allí 7.484 s hasta que se
imprimió la dirección, también un solo arranque.

## 0.1.41

**No en una máquina en reposo, y no la medición completa del release.** La comprobación diaria del
sistema (`aide`) cargó el disco desde las 04:24 del 2026-12-26 hasta la tarde: ninguna de las 12
esperas a una carga por debajo de 0.9 la alcanzó, y la presión de entrada y salida que informa el
kernel, leída cada 30 s, fue del 67.6 por ciento de los últimos 10 s de mediana, del 91.5 por ciento
en el p95 y del 94.5 por ciento como máximo. La 0.1.41 corrige un fallo de seguridad, y el
coordinador decidió que no espera a un disco en reposo. Lo que figura aquí son las fases
`benchmarks`, `crates` e `instances` de `measure.py`, de 12:07 a 12:40; otros procesos usaron 0.02 a
0.08 procesadores durante una ejecución. La medición completa sigue en un disco en reposo y se añade
abajo.

Es la primera medición con ambos programas tal como los instala un usuario: la 0.1.40 desde
crates.io (2,705,784 bytes) y la 0.1.41 desde su crate empaquetado, instalado fuera del checkout
(2,712,704 bytes); el registro nombra ambos con las primeras cifras de sus hashes y dice «built
alike» (`research/2026-12-26-0.1.41/measurement-under-pressure/`). Lo que cambió en el camino de una
petición: el cierre de la biblioteca estándar corre después de que una página se detuviera en un
límite; el resto son rechazos antes de una preparación y una opción que está desactivada.

### Peticiones en la 0.1.41

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos, bajo la presión nombrada arriba.

| Medición | Muestras | 0.1.40 mediana | 0.1.40 p95 | 0.1.41 mediana | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.917 a 6.997 | 7.660 a 11.367 | 6.957 a 7.094 | 7.827 a 10.442 |
| primera petición de un proceso nuevo | 20 | 36.049 a 37.556 | 48.926 a 50.612 | 35.254 a 35.891 | 37.749 a 59.295 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.147 a 0.198 | 0.181 a 0.223 | 0.169 a 0.182 | 0.221 a 0.246 |
| petición después de una edición, 7 líneas | 300 | 6.229 a 6.305 | 8.925 a 9.374 | 6.146 a 6.223 | 7.192 a 9.218 |
| petición después de una edición, 59 líneas | 300 | 7.851 a 8.020 | 8.775 a 10.376 | 7.905 a 8.104 | 8.935 a 11.254 |
| petición después de una edición, error de tipos | 300 | 10.390 a 10.648 | 13.710 a 14.866 | 10.472 a 10.543 | 12.977 a 15.384 |
| petición después de una edición, 196 líneas | 300 | 35.588 a 35.919 | 46.752 a 48.629 | 35.513 a 35.815 | 47.568 a 49.943 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.710 a 25.016 | 32.897 a 81.562 | 24.758 a 24.919 | 34.300 a 34.659 |
| petición fib(27) interpretada | 30 | 31.258 a 31.627 | 32.412 a 33.679 | 31.302 a 31.817 | 33.108 a 34.488 |
| petición detenida por el límite de pasos | 10 | 482.519 a 491.702 | 494.629 a 534.813 | 472.963 a 491.730 | 492.743 a 500.573 |
| formulario que guarda un expediente (`sync_all`) | 300 | 167.165 a 211.928 | 199.733 a 268.426 | 133.283 a 233.704 | 156.012 a 437.192 |
| formulario para un expediente que ya está guardado | 300 | 0.402 a 0.441 | 0.762 a 0.806 | 0.413 a 0.446 | 0.545 a 0.771 |

- **Las medianas de diez filas se solapan con las de la 0.1.40, dos quedan más bajas y ninguna más
  alta:** la primera petición de un proceso nuevo, 35.254 a 35.891 ms junto a 36.049 a 37.556 ms, y
  la petición después de una edición de 7 líneas, 6.146 a 6.223 ms junto a 6.229 a 6.305 ms. Bajo
  esta presión ninguna de las dos se toma por una ganancia.
- **El formulario que guarda un expediente muestra el disco:** 133 a 234 ms con la 0.1.41 y 167 a
  212 ms con la 0.1.40, donde ambas tardan 78 ms en un disco en reposo. Espera a `sync_all`.
- **De los once programas de ejemplo uno queda más alto,** `collections.rs` con 1.036 a 1.080 ms
  junto a 1.021 a 1.028 ms, con los mismos pasos; no investigado.

### Una página de un proyecto en la 0.1.41

- **Un proyecto cuyos paquetes comparten las comprobaciones de la página, tres ejecuciones:** los
  arranques posteriores tardan 132.70 a 133.91 ms de mediana, la petición tras un cambio de la página
  6.76 a 6.94 ms, tras un cambio de `Cargo.toml` 132.18 a 137.93 ms; el primer arranque tardó 673 a
  1,485 ms hasta que se imprimió la dirección, en el disco cargado.
- **Un proyecto en el que un paquete tiene otras comprobaciones de desbordamiento, tres
  ejecuciones:** los arranques posteriores tardan 246.08 a 250.55 ms de mediana, la petición tras un
  cambio de `Cargo.toml` 244.83 a 246.76 ms: como con la 0.1.39 y la 0.1.40.
- **El límite de memoria de un análisis** (`--analysis-memory 4096`): el arranque del servidor hasta
  la primera respuesta de una página tardó 41.47 ms de mediana con él y 40.23 ms sin él, 20
  arranques por turnos sobre la compilación del checkout, mientras la revisión ejecutaba su suite en
  la máquina (una carga de 5 a 6). Repetido en una máquina en reposo en la medición completa de abajo
  (`research/2026-12-26-0.1.41/analysis-memory/`).

### La medición completa de la 0.1.41, añadida el 2026-12-26

Medida de 17:32 a 19:15 en la máquina en reposo, después de la medición de la 0.1.42. Cada fase de
`measure.py` corrió con ambos programas tal como se instalan desde crates.io, la 0.1.40 con
2,705,784 bytes y la 0.1.41 con 2,712,784 bytes; el registro dice «built alike»
(`research/2026-12-26-0.1.41/measurement-full/`). 34 de 37 esperas a una carga por debajo de 0.9 la
alcanzaron. Las tres que no lo hicieron siguieron cada una a una fase de la propia medición que había
mantenido ocupados todos los procesadores: la segunda y la tercera ejecución de `endurance`
empezaron con una carga de 1.16 y 1.81, la primera ejecución de `interface` con 2.02 tras la
ejecución larga. Otros procesos usaron 0.02 a 0.13 procesadores durante una ejecución. La presión de
entrada y salida que informa el kernel, leída cada 30 s durante toda la ejecución, fue del 0.2 por
ciento de los últimos 10 s de mediana, del 53.6 por ciento en el p95 y del 70.2 por ciento como
máximo. La mediana y el p95 más bajos y más altos de tres ejecuciones por turnos, milisegundos;
estas cifras sustituyen a las de arriba para una comparación, que se tomaron bajo presión.

| Medición | Muestras | 0.1.40 mediana | 0.1.40 p95 | 0.1.41 mediana | 0.1.41 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.969 a 7.285 | 7.711 a 11.144 | 6.867 a 7.103 | 7.636 a 9.402 |
| primera petición de un proceso nuevo | 20 | 36.399 a 38.035 | 53.353 a 61.046 | 35.968 a 37.815 | 52.196 a 53.458 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.148 a 0.159 | 0.183 a 0.224 | 0.171 a 0.209 | 0.225 a 0.250 |
| petición después de una edición, 7 líneas | 300 | 6.208 a 6.281 | 7.045 a 9.018 | 6.250 a 6.358 | 8.758 a 9.268 |
| petición después de una edición, 59 líneas | 300 | 7.816 a 8.042 | 8.941 a 11.622 | 7.932 a 8.034 | 8.963 a 11.137 |
| petición después de una edición, error de tipos | 300 | 10.401 a 10.522 | 14.464 a 16.102 | 10.415 a 10.555 | 11.620 a 15.281 |
| petición después de una edición, 196 líneas | 300 | 35.716 a 36.236 | 45.387 a 49.581 | 35.406 a 36.746 | 44.068 a 50.033 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.640 a 24.861 | 33.356 a 33.851 | 24.686 a 24.908 | 33.240 a 33.709 |
| petición fib(27) interpretada | 30 | 31.234 a 31.744 | 32.498 a 33.248 | 31.099 a 31.846 | 32.641 a 34.058 |
| petición detenida por el límite de pasos | 10 | 471.059 a 482.168 | 487.590 a 499.204 | 483.371 a 489.046 | 491.090 a 502.126 |
| formulario que guarda un expediente (`sync_all`) | 300 | 78.121 a 89.461 | 78.983 a 101.140 | 78.106 a 211.394 | 79.029 a 245.138 |
| formulario para un expediente que ya está guardado | 300 | 0.415 a 0.440 | 0.681 a 0.772 | 0.425 a 0.448 | 0.700 a 0.766 |

- **Las medianas de diez filas se solapan con las de la 0.1.40, dos quedan más altas.** La petición
  detenida por el límite de pasos tarda 483.371 a 489.046 ms junto a 471.059 a 482.168 ms, alrededor
  de un 1.5 por ciento más; fib(27) se solapa. Las rondas por turnos de la 0.1.42 muestran el
  intérprete de la 0.1.41 alrededor de un 1 por ciento más lento que el de la 0.1.40 (M16 del
  inventario), y esta fila se inclina en el mismo sentido.
- **La petición sobre una versión reutilizada no muestra ninguna diferencia entre los programas:**
  aquí queda más alta con la 0.1.41, 0.171 a 0.209 ms junto a 0.148 a 0.159 ms, y el mismo programa
  de 7 líneas, pedido en la tabla de los ejemplos de las mismas ejecuciones, queda al revés, 0.148 a
  0.172 ms con la 0.1.41 junto a 0.172 a 0.198 ms. En la medición de la 0.1.42 la misma 0.1.41
  instalada tardó 0.147 a 0.197 ms. La fila se mueve entre dos niveles de una ejecución a otra (M5
  del inventario).
- **El formulario que guarda un expediente muestra el disco en una ejecución de cada programa:** una
  mediana de 211.394 ms en la segunda ejecución de la 0.1.41 y de 89.461 ms en la tercera de la
  0.1.40, donde las demás ejecuciones tardan 78.1 ms. Espera a `sync_all`.
- **De los once programas de ejemplo tres quedan fuera:** `collections.rs` y `math.rs` más bajos con
  la 0.1.41, 1.030 a 1.037 ms junto a 1.043 a 1.075 ms y 3.234 a 3.246 ms junto a 3.279 a 3.300 ms,
  e `integers.rs` más alto, 8.624 a 9.245 ms junto a 8.499 a 8.542 ms, cada uno con los mismos pasos
  (M5 del inventario).
- **El primer arranque con una carpeta de caché vacía** tarda 14.70 a 14.81 s con la 0.1.41 y 14.30
  a 14.92 s con la 0.1.40, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.7 ms de mediana
  con un cliente y 35.6 a 35.7 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  99.1 a 101.7 ms mientras todos los procesadores están ocupados. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 61.9 a 63.9 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 134.9 MiB con la
  0.1.41 y 132.3 MiB con la 0.1.40.
- **La ejecución larga de `measure.py`, cuatro clientes en cuatro páginas,** 100,000 preparaciones
  con la 0.1.41 y 20,000 con la 0.1.40: tras 20,000 los procesos de análisis retienen 321.1 MiB de
  memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.40 retiene 331.9 MiB, y 364.1 MiB tras 100,000 (M1 del inventario).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 21.8 a 21.9 ms de mediana; ambos procesos de una sesión retienen 148.3 a 163.3 MiB
  tras 200 guardados.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 398
  a 431 ms, los arranques posteriores tardan 123 a 125 ms; la petición tras un cambio de la página
  tarda 6.80 a 6.91 ms de mediana, tras un cambio de `Cargo.toml` 132.6 a 133.6 ms. Con un paquete de
  otras comprobaciones de desbordamiento los arranques posteriores tardan 246.32 a 255.71 ms y la
  petición tras un cambio de `Cargo.toml` 244.51 a 246.90 ms.
- **El límite de memoria de un análisis en una máquina en reposo** (`--analysis-memory 4096`): el
  arranque del servidor hasta la primera respuesta de una página tardó 42.69 ms de mediana con él y
  41.42 ms sin él, 20 arranques por turnos con la 0.1.42 instalada, cuyo camino en Linux es el de la
  0.1.41 (`research/2026-12-26-0.1.41/analysis-memory/price-quiet.txt`). Alrededor de 1.3 ms por
  arranque de un servidor, como bajo carga.

## 0.1.40

**Corregido después de la publicación:** los números de esta sección comparan compilaciones de
checkouts. Los programas instalados, preguntados después en 15 rondas por turnos, tardaron 32.185 ms
(0.1.38), 31.485 ms (0.1.39) y 31.758 ms (0.1.40) para fib(27): con 16 unidades cada compilación cae
en algún punto dentro de alrededor de un 2.5 por ciento, y la pérdida nombrada abajo era una de la
compilación del checkout de la 0.1.39, no del programa que instalaron los usuarios (registro de
cambios, «Publicación de la 0.1.40»).

Medido el 2026-12-25 y el 2026-12-26 en la máquina Linux descrita en la 0.0.3, con la misma
toolchain que la 0.1.39, en una máquina en reposo. Lo que cambió: ninguna línea del programa; su
compilación release es una sola unidad (`codegen-units = 1`) donde estaba dividida en 16. Por
primera vez los dos programas de una medición están compilados de la misma manera: cada fase de
`measure.py` corrió sobre la compilación release de `c674ffa8`, cuyo programa es el de la etiqueta,
frente a la compilación release del checkout de la 0.1.38 (`e5876431`), de 21:04 a 22:38: las 37
esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 115 s, y otros procesos
usaron 0.01 a 0.04 procesadores durante una ejecución, contado ahora en cada fase (véase el registro
de cambios). La presión de entrada y salida que informa el kernel, leída cada 30 s, fue del 0.1 por
ciento de los últimos 10 s de mediana, del 38.9 por ciento en el p95 y del 71.9 por ciento como
máximo. Lo mismo frente a la compilación release de la 0.1.39 (`4dfd9470`, 3,081,352 bytes) corrió
de 00:25 a 02:05: las 38 esperas alcanzaron la carga, la más larga tras 185 s; una ejecución de la
fase `reread` se repitió, porque otros procesos habían usado 1.41 procesadores durante ella, y otros
procesos usaron 0.02 a 0.04 procesadores durante las ejecuciones que se conservaron; la presión fue
del 0.1 por ciento de mediana, del 40.7 por ciento en el p95 y del 68.9 por ciento como máximo
(`research/2026-12-25-0.1.40/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-25 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con `codegen-units = 1`, binario de 2,705,688 bytes, la compilación del commit `c674ffa8` |
| Comparado con | las compilaciones release de los checkouts de la 0.1.38 (`e5876431`, 3,036,104 bytes) y de la 0.1.39 (`4dfd9470`, 3,081,352 bytes), valores por defecto de cargo |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 37 y las 38 esperas a una carga por debajo de 0.9 la alcanzaron todas; otros procesos usaron 0.01 a 0.04 procesadores durante las ejecuciones que se conservaron; en la segunda medición se repitió una ejecución de `reread` |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.40

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.38 mediana | 0.1.38 p95 | 0.1.40 mediana | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.955 a 7.089 | 7.686 a 11.188 | 7.049 a 7.577 | 8.001 a 9.904 |
| primera petición de un proceso nuevo | 20 | 36.181 a 43.890 | 51.057 a 61.108 | 35.597 a 44.195 | 50.947 a 55.521 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.160 a 0.184 | 0.209 a 0.239 | 0.190 a 0.197 | 0.227 a 0.234 |
| petición después de una edición, 7 líneas | 300 | 6.171 a 6.234 | 6.761 a 9.340 | 6.080 a 6.322 | 7.052 a 9.504 |
| petición después de una edición, 59 líneas | 300 | 7.810 a 8.056 | 9.233 a 10.997 | 7.909 a 7.914 | 8.829 a 19.594 |
| petición después de una edición, error de tipos | 300 | 10.374 a 10.582 | 11.533 a 12.017 | 10.464 a 10.625 | 11.568 a 13.794 |
| petición después de una edición, 196 líneas | 300 | 35.543 a 36.896 | 45.275 a 50.656 | 35.370 a 35.937 | 43.212 a 48.640 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.566 a 25.006 | 32.645 a 34.363 | 24.746 a 24.852 | 26.301 a 34.802 |
| petición fib(27) interpretada | 30 | 31.138 a 32.143 | 32.538 a 42.855 | 31.251 a 31.602 | 32.593 a 32.647 |
| petición detenida por el límite de pasos | 10 | 476.649 a 487.668 | 489.447 a 519.144 | 476.515 a 482.145 | 484.635 a 494.499 |
| formulario que guarda un expediente (`sync_all`) | 300 | 78.093 a 78.177 | 78.975 a 89.184 | 78.085 a 78.101 | 79.206 a 89.947 |
| formulario para un expediente que ya está guardado | 300 | 0.408 a 0.438 | 0.640 a 0.777 | 0.415 a 0.436 | 0.659 a 0.716 |

- **Las medianas de once filas se solapan con las de la 0.1.38,** entre ellas fib(27), 31.251 a
  31.602 ms junto a 31.138 a 32.143 ms, y la petición detenida por el límite de pasos, 476.515 a
  482.145 ms junto a 476.649 a 487.668 ms: las dos filas en las que la 0.1.39 quedaba un 3.9 y un
  2.5 por ciento más alta, compilación contra compilación.
- **Una fila queda más alta: la petición sobre una versión reutilizada de 7 líneas,** 0.190 a 0.197
  ms junto a 0.160 a 0.184 ms. De los once programas de ejemplo dos quedan más altos, `shapes.rs`
  con 0.372 a 0.396 ms junto a 0.346 a 0.369 ms e `integers.rs` con 8.563 a 8.638 ms junto a 8.331 a
  8.476 ms, y la lista leída del almacén, 0.392 a 0.404 ms junto a 0.373 a 0.390 ms. Investigado con
  15 rondas por turnos por programa, las tres compilaciones una tras otra en cada ronda, la mediana
  de las rondas: la página de 7 líneas 0.345 ms con la 0.1.38, 0.344 ms con la 0.1.39 y 0.345 ms con
  la 0.1.40; `shapes.rs` 0.538, 0.539 y 0.540 ms; `math.rs` 3.406, 3.372 y 3.400 ms; `integers.rs`
  8.723, 8.772 y 8.857 ms. Así que tres de los cuatro son iguales, e `integers.rs` es un 1.5 por
  ciento más lento compilado como una sola unidad que la 0.1.38 y un 1.0 por ciento más lento que la
  0.1.39, dentro de la dispersión de sus rondas (8.648 a 9.116, 8.678 a 8.925 y 8.735 a 9.475 ms).
  Una sola unidad devuelve a fib(27) y al límite de pasos la velocidad de la 0.1.38 y no hace más
  rápido cada programa (`interpreter-speed/rounds-7-pages.txt`).

Frente a la compilación release de la 0.1.39:

| Medición | Muestras | 0.1.39 mediana | 0.1.39 p95 | 0.1.40 mediana | 0.1.40 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.019 a 7.049 | 7.827 a 7.840 | 7.042 a 7.219 | 7.967 a 8.006 |
| primera petición de un proceso nuevo | 20 | 37.140 a 39.416 | 47.076 a 59.883 | 36.040 a 46.635 | 49.816 a 59.186 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.163 a 0.183 | 0.215 a 0.227 | 0.159 a 0.207 | 0.209 a 0.262 |
| petición después de una edición, 7 líneas | 300 | 6.153 a 6.313 | 7.138 a 8.637 | 6.229 a 6.333 | 6.976 a 8.897 |
| petición después de una edición, 59 líneas | 300 | 7.936 a 8.083 | 9.190 a 11.022 | 7.912 a 8.060 | 9.032 a 11.495 |
| petición después de una edición, error de tipos | 300 | 10.352 a 10.613 | 11.123 a 15.514 | 10.316 a 10.501 | 11.000 a 11.784 |
| petición después de una edición, 196 líneas | 300 | 35.883 a 36.007 | 47.265 a 49.326 | 35.720 a 35.817 | 43.931 a 49.109 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.629 a 24.805 | 33.080 a 33.883 | 24.552 a 24.939 | 32.611 a 34.918 |
| petición fib(27) interpretada | 30 | 31.692 a 32.241 | 32.830 a 36.758 | 31.089 a 31.117 | 32.559 a 32.773 |
| petición detenida por el límite de pasos | 10 | 486.391 a 491.181 | 493.962 a 506.474 | 472.841 a 477.433 | 484.453 a 490.227 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.156 a 78.110 | 78.979 a 79.062 | 77.784 a 78.124 | 78.990 a 79.306 |
| formulario para un expediente que ya está guardado | 300 | 0.415 a 0.457 | 0.743 a 0.777 | 0.419 a 0.443 | 0.524 a 0.791 |

- **Tres filas quedan más bajas con la 0.1.40 y ninguna más alta:** fib(27), 31.089 a 31.117 ms
  junto a 31.692 a 32.241 ms, la petición detenida por el límite de pasos, 472.841 a 477.433 ms junto
  a 486.391 a 491.181 ms, y la petición después de una edición de 196 líneas, 35.720 a 35.817 ms
  junto a 35.883 a 36.007 ms. Es la pérdida de la 0.1.39, devuelta.
- **De los once programas de ejemplo dos quedan más altos que con la 0.1.39:** `system.rs`, cuyos
  pasos difieren de una ejecución a otra, con 0.495 a 0.519 ms junto a 0.480 a 0.487 ms, y `math.rs`
  con 3.232 a 3.250 ms junto a 3.115 a 3.219 ms; frente a la 0.1.38 `math.rs` se solapaba, y en las
  15 rondas por turnos tardó 3.400 ms junto a 3.372 ms de la 0.1.39, un 0.8 por ciento más.
- **El primer arranque con una carpeta de caché vacía** tarda 14.49 a 14.79 s con la 0.1.40 y 14.69
  a 14.85 s con la 0.1.38, tres arranques cada una por turnos; en la segunda medición 14.49 a 14.79
  s junto a 14.64 a 14.83 s con la 0.1.39.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.6 ms de mediana
  con un cliente y 35.5 a 35.7 ms con cuatro clientes en cuatro páginas en una máquina en reposo, y
  97.9 a 101.7 ms mientras todos los procesadores están ocupados.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  43.5 MiB de memoria anónima al final con ambos programas, el proceso de análisis 135.1 MiB con la
  0.1.40 y 135.7 MiB con la 0.1.38.
- **La ejecución larga de `measure.py`, cuatro clientes en cuatro páginas,** 100,000 preparaciones
  con la 0.1.40 y 20,000 con la 0.1.38: tras 100,000 los cuatro procesos de análisis de la 0.1.40
  retienen 75.0, 73.4, 73.5 y 93.2 MiB de memoria anónima, 343.5 MiB con el servidor; tras 20,000 los de la
  0.1.38 retienen 92.9, 73.9, 73.0 y 93.1 MiB, 361.0 MiB con el servidor. En la segunda medición los de la
  0.1.40 retienen 92.4, 93.4, 92.2 y 87.0 MiB tras 100,000, 393.4 MiB con el servidor, y los de la 0.1.39
  72.7, 65.3, 57.0 y 86.9 MiB tras 20,000: el mismo programa, a 50 MiB de distancia entre dos
  ejecuciones (M1 del inventario: los escalones de unos 19 MiB llegan en otro momento en cada
  ejecución).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.8 a 21.1 ms de mediana, y 21.5 a 21.7 ms en la segunda medición; ambos procesos
  de una sesión retienen 147.6 a 162.6 MiB tras 200 guardados.

### Una página de un proyecto en la 0.1.40

- **Un proyecto cuyos paquetes comparten las comprobaciones de la página, tres ejecuciones:** el
  primer arranque prepara las dependencias en 425 a 429 ms, los arranques posteriores en 125 a 128
  ms; la petición tras un cambio de la página tarda 6.86 a 6.96 ms de mediana, tras un cambio de
  `Cargo.toml` 131.8 a 132.2 ms.
- **Un proyecto en el que un paquete tiene otras comprobaciones de desbordamiento, tres
  ejecuciones:** el primer arranque tarda 707.99 a 805.61 ms hasta que se imprime la dirección, los
  arranques posteriores 243.77 a 249.33 ms de mediana, la petición tras un cambio de la página 6.82
  a 6.97 ms, tras un cambio de `Cargo.toml` 245.94 a 246.79 ms: como con la 0.1.39.

### La compilación y la instalación en la 0.1.40

- **La compilación del programa** tarda 23.5 s desde un directorio target vacío donde la compilación
  de la 0.1.39 tardaba 16.9 s, una ejecución cada una en la máquina en reposo.
- **Una instalación** con `cargo install --locked --path` en un directorio vacío, con un directorio
  target vacío, tres veces cada una por turnos: 24.2 a 24.4 s con la 0.1.40 y 17.1 a 17.5 s con la
  0.1.39, 7 s o un 41 por ciento más. El crate tal como se empaqueta se instala en 24.5 s fuera del
  checkout, y su primer arranque con una carpeta de caché vacía imprime la dirección tras 14.9 s
  (`research/2026-12-25-0.1.40/installation.txt`). El instalador de una línea descarga el crate
  antes de la misma compilación; su tiempo con la 0.1.40 está en el registro de cambios, en la
  publicación.
- **Añadido el 2026-12-26, en un Mac** (M5 Max, `aarch64-apple-darwin`, conectado a la red
  eléctrica, con otro trabajo en la máquina y sin una ejecución en reposo como referencia;
  `research/2026-12-25-0.1.40/mac-published/`): `cargo install --locked`, cuatro instalaciones
  emparejadas cada una, con las descargas en caliente, tardó 11.326 s con la 0.1.39 y 15.477 s con
  la 0.1.40 en la mediana, 4.157 s o un 36.7 por ciento más. fib(27), 120 peticiones a cada uno de
  los dos programas instalados, tardó 21.637 ms con la 0.1.39 y 20.668 ms con la 0.1.40 en la
  mediana, 22.945 y 21.909 ms en el p95: un 4.1 por ciento menos con una sola unidad.

## 0.1.39

Medido el 2026-12-25 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.38,
en una máquina en reposo, justo después de `testctl.py full`: las 12 esperas a una carga por debajo
de 0.9 la alcanzaron, la más larga tras 35 s, y otros procesos usaron 0.03 a 0.45 procesadores
durante una ejecución. La presión de entrada y salida que informa el kernel, leída cada 30 s, fue
del 0.9 por ciento de los últimos 10 s de mediana y del 55.6 por ciento como máximo, en momentos en
que una ejecución leía la biblioteca que había quitado de la caché de páginas. Lo que cambió en el
camino de una petición: nada para un proyecto cuyos paquetes comparten las comprobaciones de
desbordamiento de la página; para uno cuyos paquetes difieren, se pregunta a cargo una vez por cada
preparación de las dependencias por la identidad que da a cada crate en una compilación, y no
arranca ningún compilador para ello. Las fases `benchmarks`, `crates` e `instances` de
`measure.py` corrieron contra la 0.1.38 tal como se instala desde crates.io, de 15:50 a 16:07,
sobre la compilación release de `4dfd9470`, cuyo programa es el de la etiqueta. Las fases `crates`
e `instances` miden solo el programa nuevo, así que corrieron otra vez de 16:10 a 16:11 sobre la
compilación release de `e5876431`, el programa de la 0.1.38
(`research/2026-12-25-0.1.39/measurement/`, allí `older-0.1.38-build/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-25 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 3,081,352 bytes, la compilación del commit `4dfd9470` |
| Comparado con | `rusterpret` 0.1.38 tal como se instala desde crates.io, 3,036,296 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 12 esperas a una carga por debajo de 0.9 la alcanzaron; otros procesos usaron 0.03 a 0.45 procesadores durante una ejecución; no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.39

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.38 mediana | 0.1.38 p95 | 0.1.39 mediana | 0.1.39 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.127 a 7.586 | 7.726 a 10.107 | 7.029 a 7.614 | 7.871 a 10.873 |
| primera petición de un proceso nuevo | 20 | 37.561 a 38.710 | 40.800 a 60.001 | 37.694 a 39.608 | 51.813 a 62.215 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.160 a 0.163 | 0.194 a 0.223 | 0.149 a 0.181 | 0.177 a 0.230 |
| petición después de una edición, 7 líneas | 300 | 6.284 a 6.349 | 7.318 a 8.985 | 6.179 a 6.246 | 8.392 a 9.215 |
| petición después de una edición, 59 líneas | 300 | 7.790 a 8.033 | 8.583 a 9.089 | 7.934 a 7.973 | 9.000 a 10.945 |
| petición después de una edición, error de tipos | 300 | 10.397 a 10.475 | 11.384 a 14.649 | 10.381 a 10.471 | 11.826 a 15.251 |
| petición después de una edición, 196 líneas | 300 | 35.289 a 35.610 | 43.203 a 47.128 | 35.655 a 36.062 | 45.438 a 48.703 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.771 a 24.943 | 33.921 a 34.040 | 24.786 a 24.819 | 33.597 a 34.239 |
| petición fib(27) interpretada | 30 | 31.762 a 31.955 | 32.996 a 33.581 | 31.993 a 32.148 | 32.905 a 38.998 |
| petición detenida por el límite de pasos | 10 | 479.142 a 485.841 | 489.443 a 500.221 | 481.632 a 494.895 | 500.155 a 523.376 |
| formulario que guarda un expediente (`sync_all`) | 300 | 77.749 a 78.125 | 78.873 a 78.996 | 67.697 a 78.084 | 78.898 a 79.050 |
| formulario para un expediente que ya está guardado | 300 | 0.425 a 0.438 | 0.739 a 0.778 | 0.421 a 0.436 | 0.754 a 0.770 |

- **Las medianas de nueve filas se solapan con las de la 0.1.38, una queda más baja y dos quedan
  más altas con la 0.1.39.** Más baja: la petición tras una edición de 7 líneas, 6.179 a 6.246 ms
  junto a 6.284 a 6.349 ms. Más altas: la petición tras una edición de 196 líneas, 35.655 a 36.062
  ms junto a 35.289 a 35.610 ms, y fib(27), 31.993 a 32.148 ms junto a 31.762 a 31.955 ms, 0.04 a
  0.77 ms y 0.04 a 0.39 ms más, alrededor de un 1 y un 0.7 por ciento. Ninguna de las dos se
  investigó, y la causa está abierta (M13 del inventario). Solo para el tamaño, no como explicación,
  ya que ambos programas se ejecutaron en la misma ventana: la compilación de la 0.1.38 tardó 35.376
  a 35.884 ms y 30.232 a 31.088 ms en estas dos filas por la mañana. fib(27) nativo en el proceso de
  la prueba se solapa, 0.535 a 0.547 ms en las ejecuciones de la 0.1.39 junto a 0.523 a 0.556 ms en
  las de la 0.1.38.
- **Repetida de 18:08 a 18:22, solo la fase `benchmarks`,** las 6 esperas alcanzadas, otros
  procesos a 0.03 a 0.04 procesadores (`repeated/` en la carpeta de la medición): la petición tras
  una edición de 196 líneas se solapa, 35.483 a 35.874 ms junto a 35.446 a 35.643 ms, y fib(27) se
  solapa en 0.05 ms, 31.783 a 32.417 ms junto a 31.140 a 31.830 ms. Dos filas que se solapaban en
  la primera medición quedan más altas en esta: la petición detenida por el límite de pasos,
  486.584 a 486.645 ms junto a 472.075 a 484.745 ms, y el arranque del proceso, 7.282 a 7.464 ms
  junto a 6.969 a 7.071 ms. En ambas mediciones las dos peticiones que solo interpretan tienden a
  quedar más altas con la 0.1.39, como mucho un 1 por ciento; si eso se debe al programa está
  abierto y se acota en la próxima versión (M13).
- **Corregido el 2026-12-26, después de la publicación de la 0.1.40:** lo que sigue vale para las
  dos compilaciones de los checkouts. Tal como se instala desde crates.io, la 0.1.39 tardó 31.485 ms
  para fib(27) y la 0.1.38 32.185 ms, la mediana de 15 rondas por turnos: la 0.1.39 instalada no era
  más lenta (registro de cambios de la 0.1.40, «Publicación»).
- **Añadido el 2026-12-26, la causa:** con ambos programas compilados de la misma manera, como
  compilaciones release de sus checkouts, la 0.1.39 tardó 31.998 ms para fib(27) donde la 0.1.38
  tardó 31.279 ms, la mediana de 15 rondas por turnos, y 482.641 ms junto a 475.868 ms en el límite
  de pasos. Ninguna línea del intérprete difiere entre las dos; el código nuevo de la preparación
  había movido cómo el compilador divide el programa en las 16 unidades de una compilación release.
  Compiladas como una sola unidad, la 0.1.39 y la 0.1.38 tardaron 31.374 y 31.336 ms. La 0.1.40 se compila como
  una sola unidad (véase allí). Los números de la tabla de arriba comparan la compilación del
  checkout de la 0.1.39 con la 0.1.38 tal como se instala, dos compilaciones que difieren, y por eso
  mostraban menos (`research/2026-12-25-0.1.40/interpreter-speed/`).
- **De los once programas de ejemplo, dos quedan más bajos y ninguno más alto,** con los mismos
  pasos: `abstractions.rs`, 0.377 a 0.381 ms junto a 0.383 a 0.392 ms, y `math.rs`, 3.196 a 3.244
  ms junto a 3.259 a 3.310 ms.
- **El binario es 45,056 bytes más grande** que el de la 0.1.38 tal como se instala.

### Una página de un proyecto en la 0.1.39

Tres ejecuciones cada una, milisegundos; un arranque se mide hasta que se imprime la dirección, el
valor más bajo y el más alto de las tres ejecuciones. «0.1.38» es la compilación release de
`e5876431`, medida tres minutos después de la 0.1.39 con el mismo `measure.py`.

| Medición | Muestras | 0.1.38 | 0.1.39 |
| --- | ---: | ---: | ---: |
| los paquetes comparten las comprobaciones de la página (`crates`): primer arranque | 1 | 405.16 a 1,675.66 | 421.49 a 450.17 |
| arranques posteriores, mediana | 4 | 131.63 a 133.90 | 132.63 a 134.36 |
| una petición sin cambios, mediana | 2,000 | 0.42 a 0.44 | 0.42 a 0.51 |
| petición tras un cambio de la página, mediana | 200 | 6.83 a 6.99 | 6.77 a 6.92 |
| petición tras un cambio de `Cargo.toml`, mediana | 20 | 131.50 a 132.50 | 131.34 a 132.71 |
| un paquete con otras comprobaciones de desbordamiento (`instances`): primer arranque | 1 | 587.78 a 602.33 | 701.35 a 723.14 |
| arranques posteriores, mediana | 4 | 129.74 a 131.28 | 244.17 a 245.90 |
| una petición sin cambios, mediana | 2,000 | 0.43 a 0.44 | 0.42 a 0.55 |
| petición tras un cambio de la página, mediana | 200 | 6.86 a 6.92 | 6.75 a 6.96 |
| petición tras un cambio de `Cargo.toml`, mediana | 20 | 130.24 a 131.21 | 243.12 a 244.29 |

- **Un proyecto cuyos paquetes comparten las comprobaciones de la página no paga nada** por la
  elección del exportador: cada fila se solapa. El primero de los tres primeros arranques de la
  0.1.38 tardó 1,675.66 ms, los otros dos 405.16 y 429.34 ms; no se investigó.
- **Un proyecto en el que un paquete tiene otras comprobaciones de desbordamiento paga unos 113 ms
  por cada preparación de las dependencias** por la llamada que pregunta a cargo por las
  identidades: los arranques posteriores tardan 244.17 a 245.90 ms junto a 129.74 a 131.28 ms, la
  petición tras un cambio de `Cargo.toml` 243.12 a 244.29 ms junto a 130.24 a 131.21 ms, el primer
  arranque 701.35 a 723.14 ms junto a 587.78 a 602.33 ms. Una petición tras un cambio de la página
  y una petición sin cambios no pagan nada. Este es el número que pedía M12 del inventario: el
  programa es `examples/crates` con `[profile.dev.package.strsim] overflow-checks = false`, una
  dependencia; no se midió un proyecto con más paquetes.
- **Los dos programas no hacen el mismo trabajo en la segunda mitad de la tabla:** la 0.1.38
  elegía el exportador de una instancia compartida de otra manera que la 0.1.39 y respondía a una
  instancia así de forma distinta de un arranque a otro. La diferencia es el precio de la llamada,
  no una pérdida de velocidad en el mismo trabajo.

## 0.1.38

Medido el 2026-12-25 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.37,
en una máquina en reposo: un reinicio a las 05:31 había terminado la comprobación diaria del
sistema, las 9 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 30 s, y otros
procesos usaron 0.03 a 0.45 procesadores durante una ejecución. La presión de entrada y salida que
informa el kernel, leída cada 30 s, fue del 2.1 por ciento de los últimos 10 s de mediana y del 42.2
por ciento como máximo, en momentos en que una ejecución leía la biblioteca que había quitado de la
caché de páginas. Lo que cambió en el camino de una petición: nada para un proyecto cuyos paquetes
comparten las comprobaciones de desbordamiento de la página; para uno cuyos paquetes difieren, se
pregunta al compilador por las instancias que exporta cada crate. Las fases `benchmarks` y `crates`
de `measure.py` corrieron contra la 0.1.37 tal como se instala desde crates.io, de 08:40 a 08:54,
sobre la compilación release de `e5876431`, cuyo programa es el de la etiqueta
(`research/2026-12-24-0.1.38/measurement/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-25 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 3,036,104 bytes, la compilación del commit `e5876431` |
| Comparado con | `rusterpret` 0.1.37 tal como se instala desde crates.io, 2,952,240 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 9 esperas a una carga por debajo de 0.9 la alcanzaron; otros procesos usaron 0.03 a 0.45 procesadores durante una ejecución; no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.38

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.37 mediana | 0.1.37 p95 | 0.1.38 mediana | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.752 a 7.336 | 10.373 a 11.021 | 7.122 a 7.142 | 7.766 a 9.073 |
| primera petición de un proceso nuevo | 20 | 35.607 a 37.700 | 46.288 a 51.981 | 37.050 a 49.078 | 58.654 a 59.400 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.146 a 0.169 | 0.182 a 0.230 | 0.161 a 0.189 | 0.203 a 0.241 |
| petición después de una edición, 7 líneas | 300 | 6.129 a 6.334 | 7.866 a 20.316 | 6.134 a 6.300 | 8.635 a 9.441 |
| petición después de una edición, 59 líneas | 300 | 7.880 a 7.996 | 8.789 a 11.268 | 7.867 a 7.975 | 9.022 a 11.609 |
| petición después de una edición, error de tipos | 300 | 10.423 a 10.568 | 11.734 a 25.377 | 10.391 a 10.432 | 11.078 a 14.910 |
| petición después de una edición, 196 líneas | 300 | 35.474 a 35.578 | 45.376 a 46.983 | 35.376 a 35.884 | 44.233 a 49.116 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.765 a 24.943 | 33.476 a 34.668 | 24.664 a 24.818 | 31.752 a 33.239 |
| petición fib(27) interpretada | 30 | 31.199 a 31.603 | 32.820 a 37.698 | 30.232 a 31.088 | 31.599 a 32.729 |
| petición detenida por el límite de pasos | 10 | 468.910 a 487.772 | 494.761 a 498.330 | 475.254 a 480.590 | 482.513 a 487.034 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.107 a 67.132 | 78.274 a 78.911 | 67.122 a 67.154 | 78.471 a 78.576 |
| formulario para un expediente que ya está guardado | 300 | 0.398 a 0.442 | 0.758 a 0.809 | 0.438 a 0.441 | 0.759 a 0.795 |

- **Las medianas de once filas se solapan con las de la 0.1.37, y una queda más baja con la
  0.1.38:** fib(27), 30.232 a 31.088 ms junto a 31.199 a 31.603 ms. fib(27) nativo en el proceso de
  la prueba, que no ejecuta código de Rusterpret, queda más alto en las mismas ejecuciones, 0.662 a
  0.669 ms junto a 0.633 a 0.649 ms, así que esto no es una ganancia de la 0.1.38 (M5 del
  inventario). Ninguna fila queda más alta.
- **De los once programas de ejemplo, ninguno queda fuera,** con los mismos pasos.
- **El binario es 83,864 bytes más grande** que el de la 0.1.37; el análisis de las instancias que
  exporta cada crate es código nuevo, no se afirma ninguna otra causa.

### Una página de un proyecto en la 0.1.38

- **La fase `crates`, tres ejecuciones del programa nuevo,** un proyecto cuyos paquetes comparten
  los ajustes de la página: el primer arranque prepara las dependencias en 383 a 611 ms, los
  arranques posteriores en 121 a 124 ms; la petición tras un cambio de la página tarda 6.92 a 6.95
  ms de mediana, tras un cambio de `Cargo.toml` 127.8 a 128.7 ms, donde la 0.1.37 tardaba 132.1 a
  133.2 ms la tarde del 2026-12-24; una petición sin cambios 0.44 a 0.54 ms.
- **Un proyecto cuyos paquetes tienen otras comprobaciones de desbordamiento** no se midió: un
  proyecto así se rechazaba con 501 hasta la 0.1.37, así que no hay nada con qué comparar, y su
  precio, el compilador preguntado por las instancias que exporta cada crate en una carpeta de
  compilación propia, queda abierto (M12 del inventario).

### La medición completa de la 0.1.38, añadida el 2026-12-25

Medida de 16:30 a 18:06 en la máquina en reposo. Cada fase de `measure.py` corrió contra la 0.1.37
tal como se instala desde crates.io, sobre la compilación release de `e5876431`, cuyo programa es el
de la etiqueta, un binario de 3,036,104 bytes (`research/2026-12-24-0.1.38/measurement-full/`). Las
34 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 135 s. Otros procesos
usaron 0.03 a 0.46 procesadores durante una ejecución de las fases hasta `long` y de `crates`. En
las tres ejecuciones de `interface` y de `playground`, `measure.py` contó 0.95 a 1.02 procesadores
como usados por otros; ambas fases se repitieron de 18:23 a 18:27 con el mismo recuento, 0.96 a
1.01, mientras la lista de procesos no mostraba ningún otro trabajo, así que el recuento es de la
medición y no de otro programa. Por qué cuenta así no se investigó (`repeated/`). La presión de
entrada y salida que informa el kernel, leída cada 30 s durante toda la ejecución, fue del 0.1 por
ciento de los últimos 10 s en la mediana, del 43.5 por ciento en el p95 y del 77.5 por ciento como
máximo, en momentos en que una ejecución leía la biblioteca que había quitado de la caché de
páginas. La mediana y el p95 más bajos y más altos de tres ejecuciones por turnos, milisegundos;
estas cifras están junto a las de arriba, que también se tomaron en una máquina en reposo.

| Medición | Muestras | 0.1.37 mediana | 0.1.37 p95 | 0.1.38 mediana | 0.1.38 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.329 a 7.532 | 7.885 a 11.029 | 7.033 a 7.534 | 8.212 a 10.548 |
| primera petición de un proceso nuevo | 20 | 37.635 a 37.808 | 50.510 a 56.503 | 37.178 a 44.109 | 51.383 a 60.904 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.176 a 0.187 | 0.232 a 0.245 | 0.170 a 0.198 | 0.220 a 0.254 |
| petición después de una edición, 7 líneas | 300 | 6.171 a 6.256 | 7.843 a 9.345 | 6.227 a 6.358 | 9.396 a 9.657 |
| petición después de una edición, 59 líneas | 300 | 7.803 a 7.954 | 9.885 a 11.166 | 7.964 a 7.976 | 11.416 a 11.576 |
| petición después de una edición, error de tipos | 300 | 10.446 a 10.585 | 11.508 a 14.637 | 10.412 a 10.612 | 11.478 a 14.798 |
| petición después de una edición, 196 líneas | 300 | 35.674 a 35.928 | 45.602 a 47.815 | 35.700 a 35.996 | 46.077 a 48.457 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.748 a 25.040 | 33.849 a 34.213 | 24.873 a 25.100 | 32.985 a 35.054 |
| petición fib(27) interpretada | 30 | 30.852 a 33.396 | 32.373 a 38.930 | 31.188 a 31.475 | 32.391 a 33.357 |
| petición detenida por el límite de pasos | 10 | 479.547 a 510.676 | 488.802 a 532.450 | 478.779 a 479.909 | 486.494 a 495.580 |
| formulario que guarda un expediente (`sync_all`) | 300 | 77.940 a 78.142 | 78.890 a 79.084 | 78.014 a 78.185 | 78.903 a 79.126 |
| formulario para un expediente que ya está guardado | 300 | 0.433 a 0.439 | 0.756 a 0.781 | 0.408 a 0.435 | 0.616 a 0.754 |

- **Las medianas de once filas se solapan con las de la 0.1.37.** La petición tras una edición de 59
  líneas queda más alta con la 0.1.38, 7.964 a 7.976 ms junto a 7.803 a 7.954 ms; en la medición de
  la mañana las dos se solapaban, 7.867 a 7.975 ms junto a 7.880 a 7.996 ms, así que las dos juntas
  no muestran ninguna diferencia entre los programas. fib(27), que por la mañana quedaba más bajo
  con la 0.1.38, aquí se solapa.
- **De los once programas de ejemplo, dos quedan fuera,** ambos más altos con la 0.1.38:
  `abstractions.rs` con 0.380 a 0.384 ms junto a 0.373 a 0.379 ms, con los mismos pasos, y
  `system.rs` con 0.488 a 0.524 ms junto a 0.476 a 0.485 ms, cuyos pasos cambian de una ejecución a
  otra. Por la mañana ninguno quedaba fuera (M5 del inventario).
- **El primer arranque con una carpeta de caché vacía** tarda 14.12 a 14.63 s con la 0.1.38 y 14.37
  a 14.56 s con la 0.1.37, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.5 ms en la
  mediana con un cliente y 35.7 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 98.4 a 101.7 ms mientras cada procesador está ocupado. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.6 a 63.6 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas, el proceso de análisis 131.3 MiB con la
  0.1.38 y 130.7 MiB con la 0.1.37.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.38 y 20,000 con la 0.1.37: tras 20,000 los procesos de análisis retienen
  345.5 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.37 retiene 303.8 MiB, y 358.4 MiB tras 100,000, donde la
  0.1.37 retenía 383.2 MiB el 2026-12-24. La memoria anónima de un proceso de análisis se mueve en
  escalones de unos 19 MiB, la mayoría de las lecturas cerca de 53, 73 y 92 MiB y algunas sueltas entre dos escalones: tras 20,000 los cuatro de la 0.1.37 estaban en
  73.2, 72.8, 59.8 y 72.4 MiB y los cuatro de la 0.1.38 en 72.8, 83.2, 73.9 y 92.1 MiB, uno de ellos
  en 91.8 MiB desde la primera lectura; tras 100,000 los de la 0.1.38 estaban en 73.2, 92.5, 74.1 y
  92.5 MiB. Una ejecución de cada uno no muestra si la 0.1.38 alcanza antes un escalón: con la
  0.1.37 tres de cuatro estaban en el escalón más alto tras 100,000 el 2026-12-24 (M1 del
  inventario).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.8 a 20.9 ms en la mediana, donde la 0.1.37 tardaba 22.0 a 22.2 ms el 2026-12-24;
  los dos procesos de una sesión retienen 147.6 a 163.1 MiB tras 200 guardados. Repetido: 20.8 a
  20.9 ms y 148.0 a 162.3 MiB.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 422
  a 450 ms, los arranques posteriores en 124 a 125 ms, donde la 0.1.37 tardaba 123 a 124 ms; la
  petición tras un cambio de la página tarda 6.87 a 6.93 ms en la mediana, tras un cambio de
  `Cargo.toml` 131.0 a 132.1 ms, donde la 0.1.37 tardaba 132.1 a 133.2 ms.

## 0.1.37

Medido el 2026-12-24 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.36.
Lo que cambió en el camino de una petición: una petición tras un cambio del manifiesto o de una
configuración de cargo pregunta una vez más a `cargo config get --show-origin` y escribe la
instantánea; una petición tras un cambio de una página no. **Esta medición no corrió en una máquina
en reposo, y no es la medición completa de la versión.** La comprobación diaria que el sistema hace
de sus archivos (`aide`) corrió y cargó el disco (la presión de entrada y salida que informa el
kernel fue del 58 al 65 por ciento al final), y ninguna de las 9 esperas a una carga por debajo de
0.9 la alcanzó. Las fases `benchmarks` y `crates` de `measure.py` corrieron contra la 0.1.36 tal
como se instala desde crates.io, de 05:54 a 06:22, sobre la compilación release de `3760904c`, cuyo
programa es el de la etiqueta (`research/2026-12-24-0.1.37/measurement/`). Los dos programas
corrieron por turnos, así que el disco pesó sobre ambos por igual: **las medianas se pueden
comparar, el p95 y los valores más altos no.** Durante la primera ejecución del programa más antiguo
corrieron en la misma máquina, durante unos minutos, las pruebas de otra rama; otros procesos usaron
0.16 procesadores en esa ejecución. La medición completa, tomada esa misma tarde sin `aide`, es la
última parte de esta sección.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,951,976 bytes, la compilación del commit `3760904c` |
| Comparado con | `rusterpret` 0.1.36 tal como se instala desde crates.io, 2,875,848 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | ninguna de las 9 esperas a una carga por debajo de 0.9 la alcanzó, la carga era de 1.29 a 1.87 cuando empezaba una ejecución; otros procesos usaron 0.05 a 0.23 procesadores durante una ejecución; no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.37

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.36 mediana | 0.1.36 p95 | 0.1.37 mediana | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.554 a 7.817 | 8.394 a 10.052 | 7.212 a 7.435 | 7.981 a 11.035 |
| primera petición de un proceso nuevo | 20 | 36.120 a 45.146 | 48.248 a 60.048 | 36.451 a 44.995 | 49.482 a 60.851 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.168 a 0.199 | 0.199 a 0.243 | 0.149 a 0.164 | 0.183 a 0.228 |
| petición después de una edición, 7 líneas | 300 | 6.181 a 6.259 | 8.504 a 9.287 | 6.177 a 6.280 | 8.741 a 9.406 |
| petición después de una edición, 59 líneas | 300 | 7.812 a 7.928 | 8.576 a 10.919 | 7.821 a 8.056 | 8.799 a 9.943 |
| petición después de una edición, error de tipos | 300 | 10.492 a 10.553 | 14.803 a 16.040 | 10.336 a 10.534 | 13.489 a 15.456 |
| petición después de una edición, 196 líneas | 300 | 35.599 a 36.169 | 44.948 a 55.345 | 35.384 a 36.098 | 47.123 a 49.515 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.602 a 24.823 | 33.863 a 35.314 | 24.665 a 24.767 | 32.685 a 35.317 |
| petición fib(27) interpretada | 30 | 31.471 a 31.710 | 32.802 a 34.769 | 30.843 a 31.467 | 32.255 a 32.595 |
| petición detenida por el límite de pasos | 10 | 481.791 a 488.226 | 491.775 a 496.542 | 471.717 a 484.402 | 485.967 a 491.291 |
| formulario que guarda un expediente (`sync_all`) | 300 | 122.540 a 177.658 | 144.855 a 268.522 | 122.607 a 166.506 | 135.039 a 211.573 |
| formulario para un expediente que ya está guardado | 300 | 0.409 a 0.427 | 0.689 a 0.718 | 0.409 a 0.440 | 0.681 a 0.803 |

- **Las medianas de nueve filas se solapan con las de la 0.1.36, y tres quedan más bajas con la
  0.1.37:** el arranque del proceso, 7.212 a 7.435 ms junto a 7.554 a 7.817 ms, la petición sobre
  una versión reutilizada, 0.149 a 0.164 ms junto a 0.168 a 0.199 ms, y fib(27), 30.843 a 31.467 ms
  junto a 31.471 a 31.710 ms. Ninguna fila queda más alta. Las peticiones que solo interpretan se
  mueven unos pocos por ciento entre compilaciones (M5 del inventario), así que esto no es una
  ganancia de la 0.1.37.
- **El disco se nota en ambos programas por igual:** el formulario que guarda un expediente tarda
  122.540 a 177.658 ms y 122.607 a 166.506 ms de mediana, donde tardaba 77 a 78 ms en la máquina en
  reposo.
- **De los once programas de ejemplo, dos quedan fuera,** con los mismos pasos: `abstractions.rs` es
  más alto con la 0.1.37, 0.381 a 0.409 ms junto a 0.375 a 0.379 ms, y `math.rs` más bajo, 3.103 a
  3.183 ms junto a 3.192 a 3.224 ms. También fib(27) nativo en el proceso de la prueba, que no
  ejecuta código de Rusterpret, queda más alto, 0.547 a 0.552 ms junto a 0.521 a 0.545 ms.
- **El binario es 76,128 bytes más grande** que el de la 0.1.36; no se afirma ninguna causa.

### Una página de un proyecto en la 0.1.37

- **La fase `crates`, tres ejecuciones del programa nuevo:** la petición tras un cambio de
  `Cargo.toml` tarda 134.74 a 135.34 ms de mediana, donde la 0.1.36 tardaba 120.4 a 121.7 ms en la
  máquina en reposo; ese es el precio de la instantánea, una llamada más de cargo. Los arranques
  posteriores preparan las dependencias en 129 a 200 ms (en dos ejecuciones 129 ms, en una 200 ms),
  la petición tras un cambio de la página tarda 6.85 a 7.04 ms, una petición sin cambios 0.42 a 0.50
  ms.
- **Por el camino, antes de cualquier publicación,** la medición encontró que la primera versión de
  la instantánea volvía a iniciar el proceso de análisis en cada cambio de `Cargo.toml`, 170 ms en
  lugar de 120 ms; la causa y la corrección están en la 0.1.37 del registro de cambios y en
  `research/2026-12-24-snapshot/pwd-and-the-analysis.md`.

### La medición completa de la 0.1.37, añadida el 2026-12-24

Medida en la ventana de la tarde, de 20:55 a 22:43, después de que la comprobación diaria del
sistema hubiera cargado el disco desde la mañana hasta la tarde. Cada fase de `measure.py` corrió
contra la 0.1.36 tal como se instala desde crates.io, sobre la compilación release de `3760904c`,
cuyo programa es el de la etiqueta, un binario de 2,951,976 bytes
(`research/2026-12-24-0.1.37/measurement-full/`). 32 de las 35 esperas a una carga por debajo de 0.9
la alcanzaron; las tres que no la alcanzaron fueron antes de la segunda y la tercera ejecución de
`endurance` (carga 1.26 y 3.46) y antes de la primera ejecución de `interface` (carga 2.15), y otros
procesos usaron 0.02 a 0.40 procesadores durante una ejecución. La presión de entrada y salida que
informa el kernel, leída cada 30 s durante toda la ejecución, fue del 2.8 por ciento de los últimos
10 s en la mediana, del 65 por ciento en el p95 y del 81.6 por ciento como máximo; fue más alta
durante cinco minutos después de la primera ejecución de `endurance`, mientras la segunda esperaba.
La primera pasada terminó a las 21:14 en la fase `written`: el proceso de análisis de un servidor de
la 0.1.37 que acababa de terminarse con KILL escribió su semilla en la carpeta de caché que se
estaba eliminando. Sus tres ejecuciones del benchmark se conservaron y las demás fases se
repitieron; la causa es un hallazgo para la 0.1.38 (véase el registro de cambios). La mediana y el
p95 más bajos y más altos de tres ejecuciones por turnos, milisegundos; estas cifras sustituyen a
las de arriba, que se tomaron bajo la carga del disco.

| Medición | Muestras | 0.1.36 mediana | 0.1.36 p95 | 0.1.37 mediana | 0.1.37 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.928 a 7.174 | 8.019 a 10.885 | 7.410 a 7.529 | 10.661 a 11.400 |
| primera petición de un proceso nuevo | 20 | 36.594 a 38.299 | 47.690 a 56.919 | 37.163 a 48.687 | 54.498 a 60.175 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.149 a 0.192 | 0.188 a 0.244 | 0.148 a 0.179 | 0.193 a 0.249 |
| petición después de una edición, 7 líneas | 300 | 6.118 a 6.216 | 6.807 a 9.192 | 6.174 a 6.353 | 6.711 a 10.064 |
| petición después de una edición, 59 líneas | 300 | 7.803 a 7.942 | 8.471 a 9.156 | 7.713 a 7.969 | 8.237 a 22.775 |
| petición después de una edición, error de tipos | 300 | 10.449 a 10.528 | 11.339 a 14.120 | 10.244 a 10.587 | 14.156 a 26.989 |
| petición después de una edición, 196 líneas | 300 | 35.471 a 35.738 | 45.541 a 48.441 | 35.253 a 35.651 | 46.940 a 48.627 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.593 a 24.770 | 33.307 a 33.936 | 24.492 a 24.638 | 33.110 a 34.033 |
| petición fib(27) interpretada | 30 | 36.626 a 37.695 | 37.548 a 38.658 | 31.155 a 31.647 | 32.896 a 40.685 |
| petición detenida por el límite de pasos | 10 | 568.137 a 580.722 | 574.692 a 590.688 | 476.503 a 484.981 | 486.623 a 504.963 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.886 a 78.123 | 78.884 a 80.250 | 67.864 a 78.121 | 78.920 a 79.050 |
| formulario para un expediente que ya está guardado | 300 | 0.413 a 0.436 | 0.747 a 0.765 | 0.406 a 0.438 | 0.678 a 0.768 |

- **Las medianas de nueve filas se solapan con las de la 0.1.36.** El arranque del proceso queda más
  alto con la 0.1.37, 7.410 a 7.529 ms junto a 6.928 a 7.174 ms; en la medición de la mañana quedaba
  más bajo, 7.212 a 7.435 ms junto a 7.554 a 7.817 ms, así que las dos juntas no muestran ninguna
  diferencia entre los programas.
- **fib(27) y la petición detenida por el límite de pasos quedan más bajas con la 0.1.37,** 31.155 a
  31.647 ms junto a 36.626 a 37.695 ms y 476.503 a 484.981 ms junto a 568.137 a 580.722 ms. No es
  una ganancia de la 0.1.37: la misma 0.1.36 instalada tardó 31.471 a 31.710 ms y 481.791 a 488.226
  ms por la mañana, y su compilación de la etiqueta 31.609 a 32.701 ms y 477.603 a 489.563 ms el
  2026-12-23. Esa tarde las tres ejecuciones de la 0.1.36 instalada fueron más lentas en las
  peticiones que solo interpretan; no se afirma ninguna causa.
- **De los once programas de ejemplo, dos quedan fuera,** ambos más bajos con la 0.1.37 y con los
  mismos pasos: `doubled.rs` con 0.148 a 0.149 ms junto a 0.160 a 0.195 ms, y `numbers.rs` con 0.442
  a 0.449 ms junto a 0.452 a 0.490 ms (M5 del inventario).
- **El primer arranque con una carpeta de caché vacía** tarda 14.59 a 15.02 s con la 0.1.37 y 14.31
  a 15.22 s con la 0.1.36, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.0 a 35.5 ms en la
  mediana con un cliente y 35.6 a 35.7 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 97.8 a 99.9 ms mientras cada procesador está ocupado. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.6 a 81.8 MiB de memoria anónima; en una de las tres
  ejecuciones son unos 20 MiB más que en las otras (M1 del inventario).
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas, el proceso de análisis 127.8 MiB con la
  0.1.37 y 131.7 MiB con la 0.1.36.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.37 y 20,000 con la 0.1.36: tras 20,000 los procesos de análisis retienen
  304.6 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.36 retiene 315.5 MiB, y 383.2 MiB tras 100,000, donde la
  0.1.36 retenía 339.5 MiB el 2026-12-23. En esta ejecución tres de los cuatro procesos de análisis
  de la 0.1.37 retenían al final unos 20 MiB más que el cuarto, el escalón de M1 del inventario.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 22.0 a 22.2 ms en la mediana, donde la 0.1.36 tardaba 20.9 a 21.1 ms el 2026-12-23;
  los dos procesos de una sesión retienen 148.1 a 163.5 MiB tras 200 guardados.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 386
  a 430 ms, los arranques posteriores en 123 a 124 ms, donde la 0.1.36 tardaba 111 a 117 ms; la
  petición tras un cambio de la página tarda 6.73 a 6.97 ms en la mediana, tras un cambio de
  `Cargo.toml` 132.1 a 133.2 ms, donde la 0.1.36 tardaba 120.4 a 121.7 ms: el precio de la
  instantánea, como por la mañana.

## 0.1.36

Medido el 2026-12-23 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.35.
Lo que cambió en el camino de una petición: nada debería cambiar; las llamadas de cargo llevan más
anulaciones y los flags comprobados, la regla de los nombres ocultos lee una tabla, y las
comprobaciones de desbordamiento de la biblioteca estándar siguen a la página. **Esta medición no
corrió en una máquina en reposo, y no es la medición completa de la versión.** La comprobación
diaria que el sistema hace de sus archivos (`aide`) corrió desde las 03:34 y cargó el disco: la
presión de entrada y salida que informa el kernel (`/proc/pressure/io`) fue del 33 al 50 por ciento
y del 90 por ciento al final, y ninguna de las 16 esperas a una carga por debajo de 0.9 la alcanzó.
Las fases `benchmarks`, `starts` y `crates` de `measure.py` corrieron contra la 0.1.35 tal como se
instala desde crates.io, de 12:36 a 13:15, sobre la compilación de `bbd8773e`, cuyo programa es el
de la etiqueta (`research/2026-12-23-0.1.36/measurement/`). Los dos programas corrieron por turnos,
así que el disco pesó sobre ambos por igual: **las medianas se pueden comparar, el p95 y los valores
más altos no.** La medición completa, tomada la misma tarde sin `aide`, es la última parte de esta
sección.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,875,832 bytes, la compilación del commit `bbd8773e` |
| Comparado con | `rusterpret` 0.1.35 tal como se instala desde crates.io, 2,796,608 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | ninguna de las 16 esperas a una carga por debajo de 0.9 la alcanzó, la carga era de 1.55 a 6.95 cuando empezaba una ejecución; otros procesos usaron 0.13 a 0.90 procesadores durante una ejecución del benchmark y 0.70 a 2.27 durante una de `crates`; no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.36

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.35 mediana | 0.1.35 p95 | 0.1.36 mediana | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.202 a 7.444 | 7.980 a 8.381 | 7.043 a 7.573 | 8.112 a 10.036 |
| primera petición de un proceso nuevo | 20 | 37.002 a 39.542 | 48.318 a 52.061 | 35.817 a 38.213 | 51.747 a 61.092 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.147 a 0.209 | 0.180 a 0.253 | 0.148 a 0.165 | 0.187 a 0.226 |
| petición después de una edición, 7 líneas | 300 | 6.282 a 6.339 | 8.214 a 9.060 | 6.003 a 6.363 | 8.175 a 10.012 |
| petición después de una edición, 59 líneas | 300 | 7.941 a 7.974 | 8.961 a 11.712 | 7.938 a 8.062 | 9.030 a 34.231 |
| petición después de una edición, error de tipos | 300 | 10.484 a 10.710 | 13.714 a 14.785 | 9.962 a 10.636 | 11.056 a 44.530 |
| petición después de una edición, 196 líneas | 300 | 35.897 a 37.926 | 48.367 a 116.833 | 35.075 a 36.395 | 46.690 a 51.749 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.704 a 25.029 | 32.938 a 34.573 | 24.229 a 24.825 | 32.785 a 34.680 |
| petición fib(27) interpretada | 30 | 31.690 a 32.252 | 32.831 a 34.761 | 31.920 a 32.178 | 33.454 a 34.775 |
| petición detenida por el límite de pasos | 10 | 485.179 a 491.650 | 499.208 a 503.501 | 490.350 a 496.424 | 499.143 a 505.397 |
| formulario que guarda un expediente (`sync_all`) | 300 | 144.611 a 189.219 | 167.538 a 884.718 | 144.717 a 189.014 | 166.969 a 244.713 |
| formulario para un expediente que ya está guardado | 300 | 0.426 a 0.434 | 0.497 a 0.565 | 0.425 a 0.441 | 0.599 a 0.748 |

- **Las medianas de cada fila se solapan con las de la 0.1.35.** Ninguna fila queda más alta con la
  0.1.36.
- **El disco se nota en ambos programas por igual:** el formulario que guarda un expediente tarda
  144.611 a 189.219 ms y 144.717 a 189.014 ms de mediana, donde la 0.1.34 y la 0.1.33 tardaban 78 ms
  en la máquina en reposo, y el p95 de varias filas se extiende hasta un múltiplo de su mediana.
- **Los once programas de ejemplo** dan los mismos pasos con ambos programas. Las medianas de ocho
  se solapan, y tres quedan más bajas con la 0.1.36: `integers.rs` con 8.508 a 8.560 ms junto a
  8.611 a 8.937 ms, `collections.rs` con 1.024 a 1.029 ms junto a 1.033 a 1.075 ms, y `details.rs`
  con 0.809 a 0.810 ms junto a 0.824 a 0.864 ms. Las peticiones que solo interpretan se mueven unos
  pocos por ciento entre compilaciones (M5 del inventario), así que esto no es una ganancia de la
  0.1.36.
- **El primer arranque con una carpeta de caché vacía** tardó 15.12 a 17.80 s con la 0.1.35 y 15.12
  a 17.83 s con la 0.1.36, tres arranques de cada uno por turnos, 104,914,179 bytes en la carpeta de
  caché.

### Una página de un proyecto en la 0.1.36

- **La fase `crates`, una ejecución de tres:** la petición tras un cambio de la página tarda 7.15 ms
  de mediana, tras un cambio de `Cargo.toml` 120.20 ms; los arranques posteriores preparan las
  dependencias en 115 ms, una petición sin cambios tarda 0.48 ms. Otros procesos usaron 0.83
  procesadores durante esa ejecución. Las otras dos ejecuciones sufrieron más perturbaciones, con
  0.70 y 2.27 procesadores usados por otros y arranques posteriores de 336 ms y 1.5 s de mediana, y
  no se citan; las tres están en la carpeta de la medición.

### La medición completa de la 0.1.36, añadida el 2026-12-23

Medida en la ventana de la tarde, de 20:15 a 21:56, en la máquina en reposo: la comprobación diaria
del sistema había terminado a las 16:54, las 34 esperas a una carga por debajo de 0.9 la
alcanzaron, la más larga tras 195 s, y otros procesos usaron 0.02 a 0.06 procesadores durante una
ejecución. Cada fase de `measure.py` corrió contra la 0.1.35 tal como se instala desde crates.io,
sobre la compilación release de la etiqueta `5621704`, un binario de 2,875,832 bytes
(`research/2026-12-23-0.1.36/measurement-full/`). La mediana y el p95 más bajos y más altos de tres
ejecuciones por turnos, milisegundos; estas cifras sustituyen a las de arriba, que se tomaron bajo
la carga del disco.

| Medición | Muestras | 0.1.35 mediana | 0.1.35 p95 | 0.1.36 mediana | 0.1.36 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.044 a 7.331 | 8.138 a 10.242 | 7.227 a 7.709 | 7.833 a 10.245 |
| primera petición de un proceso nuevo | 20 | 37.063 a 39.879 | 52.815 a 61.550 | 37.534 a 44.512 | 56.206 a 60.976 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.170 a 0.207 | 0.219 a 0.274 | 0.165 a 0.188 | 0.213 a 0.244 |
| petición después de una edición, 7 líneas | 300 | 6.289 a 6.325 | 8.481 a 9.364 | 6.114 a 6.263 | 7.144 a 9.476 |
| petición después de una edición, 59 líneas | 300 | 7.975 a 8.097 | 10.086 a 11.552 | 7.920 a 7.980 | 11.005 a 11.623 |
| petición después de una edición, error de tipos | 300 | 10.448 a 10.558 | 14.825 a 15.614 | 10.408 a 10.542 | 11.649 a 15.565 |
| petición después de una edición, 196 líneas | 300 | 35.400 a 36.327 | 45.798 a 51.973 | 35.667 a 35.874 | 47.533 a 48.794 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.829 a 24.898 | 33.083 a 33.597 | 24.790 a 25.018 | 35.377 a 37.553 |
| petición fib(27) interpretada | 30 | 31.476 a 31.882 | 32.949 a 40.521 | 31.609 a 32.701 | 34.136 a 39.423 |
| petición detenida por el límite de pasos | 10 | 487.992 a 492.727 | 492.865 a 509.213 | 477.603 a 489.563 | 494.104 a 510.528 |
| formulario que guarda un expediente (`sync_all`) | 300 | 68.292 a 78.022 | 78.928 a 107.185 | 77.415 a 78.188 | 78.960 a 111.942 |
| formulario para un expediente que ya está guardado | 300 | 0.428 a 0.440 | 0.766 a 0.799 | 0.418 a 0.441 | 0.760 a 0.765 |

- **Las medianas de cada fila se solapan con las de la 0.1.35 salvo una,** que es más baja con la
  0.1.36: la petición después de una edición de 7 líneas, 6.114 a 6.263 ms junto a 6.289 a 6.325 ms.
  El formulario que guarda un expediente vuelve a estar en 77.415 a 78.188 ms.
- **De los once programas de ejemplo, dos quedan fuera,** con los mismos pasos: `collections.rs` es
  más alto con la 0.1.36, 1.062 a 1.080 ms junto a 1.034 a 1.040 ms, y `waiting.rs` más bajo, 0.226
  a 0.236 ms junto a 0.240 a 0.275 ms. Las peticiones que solo interpretan se mueven unos pocos por
  ciento entre compilaciones (M5 del inventario).
- **El primer arranque con una carpeta de caché vacía** tarda 14.87 a 14.91 s con la 0.1.36 y 14.87
  a 15.00 s con la 0.1.35, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.2 a 35.4 ms en la
  mediana con un cliente y 35.7 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 97.6 a 100.9 ms mientras cada procesador está ocupado. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.3 a 63.5 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas, el proceso de análisis 133.9 MiB con la
  0.1.36 y 134.2 MiB con la 0.1.35.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.36 y 20,000 con la 0.1.35: tras 20,000 los procesos de análisis retienen
  317.7 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.35 retiene 319.3 MiB, y 339.5 MiB tras 100,000.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.9 a 21.1 ms en la mediana; los dos procesos de una sesión retienen 147.4 a 147.9
  MiB tras 200 guardados.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 406
  a 422 ms, los arranques posteriores en 111 a 117 ms; la petición tras un cambio de la página tarda
  6.84 a 6.91 ms en la mediana, tras un cambio de `Cargo.toml` 120.4 a 121.7 ms.

## 0.1.35

Medido el 2026-12-23 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.34.
Lo que cambió: el comando `cache`, un bloqueo `in-use` que mantiene cada proceso de servidor y de
análisis, una línea sobre las bibliotecas de otras versiones después de la dirección, y un segundo
análisis cuando la biblioteca ya no está. **Esta no es la medición completa de la versión.** La
comprobación diaria que el sistema hace de sus archivos (`aide`) corrió desde las 03:33 durante
horas con carga sobre el disco, así que las fases de `measure.py` no se ejecutaron sobre el código
de la etiqueta. Lo que figura aquí, según decidió el coordinador:

- la fase `benchmarks` y `crates` de `measure.py` contra la 0.1.34 tal como se instala desde
  crates.io, de 02:57 a 03:23, antes de `aide`, sobre la compilación de `6dbfb71`; el camino de una
  petición no ha cambiado desde entonces, el arranque sí
  (`research/2026-12-23-0.1.35/measurement-6dbfb71/`);
- el arranque, medido por turnos con la 0.1.34 sobre el código de la etiqueta, 60 arranques cada
  uno, mientras corría `aide` (`research/2026-12-23-0.1.35/start/`).

La medición completa, tomada en la tarde del mismo día, es la última parte de esta sección.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo; binario de 2,795,872 bytes sobre el código de la etiqueta |
| Comparado con | `rusterpret` 0.1.34 tal como se instala desde crates.io, 2,718,136 bytes |
| Carga | en la fase `benchmarks` las 17 esperas a una carga por debajo de 0.9 la alcanzaron, otros procesos usaron 0.10 a 0.12 procesadores durante una ejecución; los arranques por turnos corrieron con una carga de 2.3 a 2.4 mientras corría `aide`, la misma para ambos programas |

### Peticiones en la 0.1.35

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, sobre `6dbfb71`; la mediana
y el p95 más bajos y más altos de las tres ejecuciones, milisegundos. La fila del arranque se omite
aquí, véase más abajo.

| Medición | Muestras | 0.1.34 mediana | 0.1.34 p95 | 0.1.35 mediana | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| primera petición de un proceso nuevo | 20 | 35.317 a 36.434 | 37.439 a 53.234 | 35.808 a 36.207 | 43.733 a 50.666 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.167 a 0.169 | 0.204 a 0.241 | 0.148 a 0.188 | 0.167 a 0.224 |
| petición después de una edición, 7 líneas | 300 | 6.183 a 6.185 | 8.484 a 9.045 | 6.153 a 6.192 | 6.838 a 8.687 |
| petición después de una edición, 59 líneas | 300 | 7.787 a 7.900 | 10.408 a 10.742 | 7.806 a 7.922 | 8.264 a 10.991 |
| petición después de una edición, error de tipos | 300 | 10.413 a 10.612 | 11.019 a 14.625 | 10.596 a 10.651 | 11.016 a 14.749 |
| petición después de una edición, 196 líneas | 300 | 35.316 a 35.776 | 44.566 a 49.141 | 35.805 a 37.762 | 49.237 a 50.450 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.507 a 24.934 | 33.022 a 34.286 | 24.543 a 24.754 | 32.877 a 34.390 |
| petición fib(27) interpretada | 30 | 31.895 a 32.140 | 33.120 a 33.788 | 31.094 a 31.774 | 32.634 a 42.595 |
| petición detenida por el límite de pasos | 10 | 469.032 a 486.033 | 495.650 a 502.575 | 477.896 a 485.999 | 486.603 a 497.005 |
| formulario que guarda un expediente (`sync_all`) | 300 | 77.869 a 78.055 | 78.989 a 79.093 | 77.629 a 78.074 | 78.998 a 79.034 |
| formulario para un expediente que ya está guardado | 300 | 0.436 a 0.456 | 0.759 a 0.778 | 0.407 a 0.432 | 0.587 a 0.766 |

- **Las medianas se solapan con la 0.1.34 en todas las filas menos tres.** Más alta con la 0.1.35 es
  la petición después de una edición del programa de 196 líneas: 35.805 a 37.762 ms frente a 35.316
  a 35.776 ms, la mediana más baja 0.03 ms por encima de la más alta de la 0.1.34, y su p95 con
  49.237 a 50.450 frente a 44.566 a 49.141 ms. Más bajas son la petición fib(27) interpretada,
  31.094 a 31.774 frente a 31.895 a 32.140 ms, y el formulario para un expediente que ya está
  guardado, 0.407 a 0.432 frente a 0.436 a 0.456 ms. En esos caminos no cambió nada; las filas no se
  delimitan más aquí.
- **Los once programas de ejemplo** dan los mismos pasos, y todas las medianas se solapan.
- **La fase `crates`:** la petición tras un cambio de la página tarda 6.86 a 6.97 ms de mediana,
  tras un cambio de `Cargo.toml` 115.5 a 116.9 ms, una petición sin cambios 0.43 a 0.51 ms.

### El arranque en la 0.1.35

El tiempo desde el arranque del proceso hasta que se imprime la dirección, 60 arranques de cada
programa por turnos sobre la misma página, milisegundos, sobre el código de la etiqueta:

| Carpeta de caché | 0.1.34 mediana / p95 / más bajo | 0.1.35 mediana / p95 / más bajo |
| --- | --- | --- |
| usada: esta versión y la 0.1.34 con las dependencias de muchos proyectos | 7.59 / 8.30 / 6.23 | 7.61 / 8.39 / 6.48 |
| una carpeta de otra versión | 7.63 / 8.27 / 6.41 | 7.61 / 8.17 / 6.76 |
| cada versión sola | 7.49 / 8.22 / 6.87 | 7.51 / 8.25 / 6.87 |

- **El arranque es tan rápido como con la 0.1.34.** Con la línea sobre otras versiones antes de la
  dirección no lo era: 8.68 / 9.20 / 7.77 ms en la carpeta de caché usada y 8.04 / 8.59 / 7.23 ms
  sola, y sumando las carpetas enteras de otras versiones, de 1,002 a 1,005 ms en la fase
  `benchmarks`. El puerto está abierto igual de pronto en todos los casos, 7.54 a 7.64 ms de
  mediana.

### La medición completa de la 0.1.35, añadida el 2026-12-23

Medida en la ventana de la tarde del 2026-12-23, de 21:57 a 23:52, en la máquina en reposo, después
de la medición de la 0.1.36: las 36 esperas a una carga por debajo de 0.9 la alcanzaron, la más
larga tras 110 s, y otros procesos usaron 0.02 a 0.45 procesadores durante una ejecución; por eso
se repitió una ejecución de `endurance`. Cada fase de `measure.py` corrió contra la 0.1.34 tal como
se instala desde crates.io, sobre la compilación release del código de la etiqueta, un binario de
2,795,872 bytes (`research/2026-12-23-0.1.35/measurement-full/`). La primera pasada terminó en la
fase `older_written`, cuando el proceso de análisis de la 0.1.34 dejó una carpeta en la carpeta de
caché que se estaba eliminando, cosa que la 0.1.35 ya no hace; sus tres ejecuciones del benchmark
y de `written` se conservaron y las demás fases se ejecutaron de nuevo. La mediana y el p95 más
bajos y más altos de tres ejecuciones por turnos, milisegundos.

| Medición | Muestras | 0.1.34 mediana | 0.1.34 p95 | 0.1.35 mediana | 0.1.35 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.057 a 7.277 | 8.249 a 10.807 | 7.061 a 7.172 | 8.096 a 10.197 |
| primera petición de un proceso nuevo | 20 | 35.558 a 36.049 | 47.246 a 48.381 | 35.965 a 43.713 | 49.696 a 58.220 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.150 a 0.198 | 0.196 a 0.233 | 0.168 a 0.200 | 0.224 a 0.246 |
| petición después de una edición, 7 líneas | 300 | 6.205 a 6.266 | 8.824 a 9.521 | 6.145 a 6.283 | 6.682 a 8.773 |
| petición después de una edición, 59 líneas | 300 | 7.791 a 7.998 | 9.936 a 11.646 | 7.785 a 7.955 | 8.665 a 10.726 |
| petición después de una edición, error de tipos | 300 | 10.299 a 10.606 | 11.571 a 15.582 | 10.260 a 10.438 | 10.986 a 12.047 |
| petición después de una edición, 196 líneas | 300 | 35.338 a 35.862 | 43.377 a 48.786 | 35.520 a 35.708 | 45.043 a 48.296 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.635 a 24.770 | 33.181 a 33.791 | 24.739 a 24.909 | 33.610 a 33.969 |
| petición fib(27) interpretada | 30 | 31.370 a 32.299 | 32.837 a 39.577 | 30.454 a 31.091 | 31.465 a 32.505 |
| petición detenida por el límite de pasos | 10 | 485.772 a 490.188 | 491.559 a 503.514 | 466.326 a 474.515 | 478.916 a 482.372 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.625 a 78.070 | 78.890 a 78.958 | 67.818 a 78.058 | 78.942 a 79.025 |
| formulario para un expediente que ya está guardado | 300 | 0.408 a 0.440 | 0.557 a 0.765 | 0.399 a 0.436 | 0.713 a 0.771 |

- **Las medianas de cada fila se solapan con las de la 0.1.34 salvo dos,** ambas más bajas con la
  0.1.35: fib(27) con 30.454 a 31.091 ms junto a 31.370 a 32.299 ms, y la petición detenida por el
  límite de pasos con 466.326 a 474.515 ms junto a 485.772 a 490.188 ms. La petición después de
  una edición de 196 líneas, que quedaba más alta en la medición anterior a la etiqueta, se solapa:
  35.520 a 35.708 ms junto a 35.338 a 35.862 ms.
- **De los once programas de ejemplo, dos quedan fuera,** ambos más bajos con la 0.1.35 y con los
  mismos pasos: `numbers.rs` con 0.441 a 0.449 ms junto a 0.451 a 0.459 ms, y `collections.rs` con
  0.998 a 1.006 ms junto a 1.030 a 1.064 ms (M5 del inventario).
- **El primer arranque con una carpeta de caché vacía** tarda 14.58 a 14.95 s con la 0.1.35 y 14.50
  a 14.74 s con la 0.1.34, tres arranques de cada una por turnos.
- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.6 ms en la
  mediana con un cliente y 35.6 a 35.7 ms con cuatro clientes sobre cuatro páginas en una máquina
  en reposo, y 98.0 a 101.3 ms mientras cada procesador está ocupado.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas, el proceso de análisis 136.0 MiB con la
  0.1.35 y 134.3 MiB con la 0.1.34.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.35 y 20,000 con la 0.1.34: tras 20,000 los procesos de análisis retienen
  327.5 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.34 retiene 317.1 MiB, y 361.8 MiB tras 100,000. En esta
  ejecución dos de los cuatro procesos de análisis de la 0.1.35 retenían unos 20 MiB más que los
  otros; en la ejecución de la 0.1.36 lo hacía uno, tras 88,000 preparaciones (M1 del inventario).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 20.8 a 21.0 ms en la mediana.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 411
  a 451 ms, los arranques posteriores en 109 a 110 ms; la petición tras un cambio de la página tarda
  6.80 a 6.96 ms en la mediana, tras un cambio de `Cargo.toml` 116.2 a 117.0 ms.

## 0.1.34

Medido el 2026-12-22 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.33.
Lo que cambió: detrás de la interfaz la sesión de una página asigna `/<placeholder>` a
`<placeholder>`, y un argumento que no es UTF-8 se rechaza al arrancar; ninguna de las dos cosas
está en el camino de una petición sin la interfaz. Las fases `benchmarks` y `crates` de `measure.py`
corrieron contra la 0.1.33 tal como se instala desde crates.io, de 23:02 a 23:19, sobre la
compilación de `5571a8c`, cuyo programa es el del candidato. Dos programas quedaron fuera; después
se compararon por turnos tres programas y luego seis, todos compilados de la misma manera
(`research/2026-12-22-0.1.34/three-arms/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,717,992 bytes, la compilación del commit `5571a8c` |
| Comparado con | `rusterpret` 0.1.33 tal como se instala desde crates.io, 2,713,144 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 9 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 75 s; otros procesos usaron 0.10 a 0.12 procesadores durante una ejecución del benchmark y 0.01 a 0.03 durante una de `crates`, y no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.34

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.33 mediana | 0.1.33 p95 | 0.1.34 mediana | 0.1.34 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.964 a 7.032 | 8.269 a 10.328 | 6.989 a 7.089 | 8.249 a 10.111 |
| primera petición de un proceso nuevo | 20 | 34.948 a 36.442 | 51.165 a 52.440 | 35.162 a 36.531 | 48.529 a 52.470 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.167 a 0.184 | 0.219 a 0.227 | 0.147 a 0.167 | 0.189 a 0.225 |
| petición después de una edición, 7 líneas | 300 | 6.205 a 6.310 | 7.075 a 7.913 | 6.196 a 6.218 | 6.802 a 9.026 |
| petición después de una edición, 59 líneas | 300 | 7.885 a 8.011 | 8.862 a 10.640 | 7.870 a 8.004 | 10.676 a 11.305 |
| petición después de una edición, error de tipos | 300 | 10.411 a 10.445 | 11.435 a 15.476 | 10.329 a 10.463 | 11.123 a 15.016 |
| petición después de una edición, 196 líneas | 300 | 35.219 a 35.470 | 44.595 a 46.087 | 35.244 a 35.757 | 40.631 a 48.344 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.460 a 24.876 | 33.341 a 35.091 | 24.607 a 24.947 | 28.556 a 34.323 |
| petición fib(27) interpretada | 30 | 30.618 a 30.803 | 31.885 a 34.906 | 30.758 a 32.084 | 32.114 a 36.194 |
| petición detenida por el límite de pasos | 10 | 470.065 a 480.351 | 485.464 a 506.744 | 475.533 a 499.927 | 481.583 a 511.830 |
| formulario que guarda un expediente (`sync_all`) | 300 | 77.321 a 78.069 | 78.875 a 79.026 | 77.950 a 78.060 | 78.940 a 79.205 |
| formulario para un expediente que ya está guardado | 300 | 0.410 a 0.438 | 0.511 a 0.771 | 0.417 a 0.429 | 0.743 a 0.761 |

- **Las medianas de cada fila se solapan con las de la 0.1.33,** y la petición sobre una versión
  reutilizada es más baja con la 0.1.34 salvo por el valor que comparten: 0.147 a 0.167 ms junto a
  0.167 a 0.184 ms. Un p95 queda fuera: la petición después de una edición de 59 líneas, 10.676 a
  11.305 ms junto a 8.862 a 10.640 ms, con la misma mediana.
- **De los once programas de ejemplo, dos quedan fuera,** ambos más altos con la 0.1.34:
  `collections.rs` con 1.043 a 1.052 ms junto a 0.997 a 1.027 ms, e `integers.rs` con 8.544 a 9.272
  ms junto a 8.425 a 8.452 ms de mediana. Los pasos son los mismos.
- **Eso sigue a la compilación, no al código.** Seis programas compilados de la misma manera, 300
  peticiones sin cambios por página y programa, seis rondas por turnos con una carga por debajo de
  0.9: `integers.rs` tarda 8.429 a 8.863 ms con la 0.1.33 tal como se instala, 8.325 a 9.113 ms con
  la 0.1.33 compilada desde su etiqueta, 8.532 a 9.122 ms con el código de la 0.1.33 y solo el
  número 0.1.34, 8.620 a 9.124 ms con la 0.1.34 sin el cambio de los argumentos, 8.337 a 8.437 ms
  con la 0.1.34 sin el cambio detrás de la interfaz, y 8.515 a 8.666 ms con la 0.1.34. El código de
  la 0.1.33 con otro número queda donde queda la 0.1.34, y la 0.1.34 sin su cambio detrás de la
  interfaz queda donde empieza la 0.1.33 compilada desde su etiqueta. Es el punto abierto M5 del
  inventario: las peticiones que solo interpretan se mueven unos pocos por ciento entre
  compilaciones.

### Una página de un proyecto en la 0.1.34

- **La fase `crates`, tres ejecuciones:** la petición tras un cambio de la página tarda 6.89 a 6.99
  ms de mediana, tras un cambio de `Cargo.toml` 115.8 a 117.8 ms; los arranques posteriores preparan
  las dependencias en 109 a 119 ms, una petición sin cambios tarda 0.43 a 0.49 ms.

## 0.1.33

Medido el 2026-12-22 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.32.
Lo que cambió: una página que es el archivo de un objetivo de su paquete se compila con el nombre
que cargo da a ese objetivo. Las fases `benchmarks` y `crates` de `measure.py` corrieron contra la
0.1.32 tal como se instala desde crates.io, de 20:36 a 20:53, sobre el programa que se publica; las
demás fases no corrieron, porque no cambió nada de lo que miden. Antes se midió el coste del nombre
en una página de un proyecto, por turnos con la 0.1.32 (`research/2026-12-22-0.1.33/cost/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,712,920 bytes, la compilación del commit `8c51c10`, el programa que se publica |
| Comparado con | `rusterpret` 0.1.32 tal como se instala desde crates.io, 2,694,128 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 9 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 130 s; otros procesos usaron 0.03 a 0.05 procesadores durante una ejecución conservada, y no se repitió ninguna ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

### Peticiones en la 0.1.33

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos. Estas páginas son archivos sueltos y conservan el nombre
`rusterpret_source`.

| Medición | Muestras | 0.1.32 mediana | 0.1.32 p95 | 0.1.33 mediana | 0.1.33 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.936 a 7.001 | 8.088 a 11.212 | 6.957 a 7.705 | 7.672 a 10.816 |
| primera petición de un proceso nuevo | 20 | 34.807 a 37.783 | 48.995 a 51.218 | 35.024 a 36.822 | 48.317 a 53.183 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.164 a 0.206 | 0.228 a 0.246 | 0.161 a 0.203 | 0.224 a 0.234 |
| petición después de una edición, 7 líneas | 300 | 6.194 a 6.257 | 7.999 a 9.430 | 6.160 a 6.319 | 8.585 a 8.933 |
| petición después de una edición, 59 líneas | 300 | 7.915 a 8.064 | 9.574 a 11.746 | 7.949 a 8.044 | 9.071 a 11.170 |
| petición después de una edición, error de tipos | 300 | 10.455 a 10.575 | 11.397 a 14.329 | 10.461 a 10.616 | 12.310 a 15.621 |
| petición después de una edición, 196 líneas | 300 | 35.547 a 35.754 | 44.571 a 47.546 | 35.334 a 35.797 | 44.283 a 45.227 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.892 a 25.008 | 34.189 a 35.367 | 24.890 a 25.070 | 33.218 a 34.461 |
| petición fib(27) interpretada | 30 | 31.060 a 33.169 | 32.533 a 34.644 | 31.532 a 31.918 | 32.353 a 33.194 |
| petición detenida por el límite de pasos | 10 | 476.036 a 501.862 | 489.463 a 511.486 | 482.320 a 490.384 | 489.696 a 495.885 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.744 a 78.030 | 78.995 a 79.045 | 67.700 a 77.731 | 79.007 a 79.081 |
| formulario para un expediente que ya está guardado | 300 | 0.412 a 0.434 | 0.701 a 0.762 | 0.404 a 0.436 | 0.568 a 0.766 |

- **Cada fila se solapa con la 0.1.32.** Los once programas de ejemplo dan el mismo número de pasos
  en ambas, salvo `system.rs`, cuyo número varía de una ejecución a otra con ambas.

### Una página de un proyecto con nombre propio en la 0.1.33

- **La fase `crates`, tres ejecuciones,** un proyecto con `strsim` cuya página es su biblioteca y
  tiene el nombre `crate_page` desde esta versión: la petición tras un cambio de la página tarda
  6.92 a 7.01 ms de mediana, tras un cambio de `Cargo.toml` 116.3 a 117.7 ms; los arranques
  posteriores preparan las dependencias en 109 ms.
- **El coste del nombre,** una página de un proyecto con tipos genéricos de la biblioteca, tres
  programas por turnos, seis rondas, con las carpetas de las páginas rotando entre ellos: la 0.1.32
  tal como se instala, la 0.1.32 compilada en esta máquina desde su etiqueta y la 0.1.33. La
  petición tras una edición tarda 24.812 a 25.510 ms, 24.660 a 25.827 ms y 24.645 a 26.068 ms de
  mediana, que se solapan. La primera petición tras un arranque tarda 59.189 a 61.587 ms, 58.173 a
  61.699 ms y 62.751 a 63.607 ms: 2 a 4 ms más, una vez, porque se traducen 104 en lugar de 61
  funciones de la biblioteca. Dos ejecuciones anteriores con una carpeta propia para cada programa
  dieron a la edición 1.5 ms menos y luego 1.2 ms más con la 0.1.33; eso seguía a la carpeta.

## 0.1.32

Medido el 2026-12-22 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.31.
Lo que cambió: cómo un arranque y una petición esperan la preparación de la biblioteca estándar; una
petición a un servidor cuya biblioteca está preparada ejecuta el mismo código, salvo una mirada más
al estado de la biblioteca. Las fases `benchmarks`, `starts` y `pause` de `measure.py` corrieron
contra la 0.1.31 tal como se instala desde crates.io, de 16:54 a 17:17, sobre el programa que se
publica; las demás fases no corrieron, porque no cambió nada de lo que miden. Después se midieron
por turnos con la 0.1.31 un arranque en frío y la primera petición, y la primera petición tras un
arranque sin la biblioteca (`research/2026-12-22-0.1.32/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,694,152 bytes, la compilación del commit `d2a08c3`, el programa que se publica |
| Comparado con | `rusterpret` 0.1.31 tal como se instala desde crates.io, 2,684,312 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 14 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 75 s; otros procesos usaron 0.11 a 0.19 procesadores durante una ejecución conservada (una ejecución que vio 1.44 se repitió) |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Una primera ejecución de estas fases desde las 16:14 se descartó: la revisión compiló y probó en la
máquina durante ella.

### Peticiones en la 0.1.32

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.31 mediana | 0.1.31 p95 | 0.1.32 mediana | 0.1.32 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.066 a 7.523 | 7.541 a 10.254 | 6.933 a 7.046 | 7.868 a 8.059 |
| primera petición de un proceso nuevo | 20 | 36.085 a 48.341 | 50.483 a 59.702 | 34.479 a 40.201 | 44.145 a 51.458 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.169 a 0.205 | 0.237 a 0.257 | 0.189 a 0.207 | 0.244 a 0.255 |
| petición después de una edición, 7 líneas | 300 | 6.154 a 6.252 | 8.403 a 9.638 | 6.192 a 6.276 | 8.466 a 9.327 |
| petición después de una edición, 59 líneas | 300 | 7.829 a 7.954 | 8.736 a 10.011 | 7.840 a 7.943 | 8.701 a 9.038 |
| petición después de una edición, error de tipos | 300 | 10.299 a 10.555 | 10.888 a 13.461 | 10.506 a 10.663 | 11.499 a 12.322 |
| petición después de una edición, 196 líneas | 300 | 35.271 a 35.917 | 46.475 a 49.359 | 35.940 a 36.650 | 48.490 a 49.994 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.822 a 25.034 | 33.782 a 35.144 | 24.504 a 24.817 | 28.492 a 35.079 |
| petición fib(27) interpretada | 30 | 30.900 a 31.813 | 32.257 a 33.051 | 30.687 a 30.931 | 31.791 a 41.035 |
| petición detenida por el límite de pasos | 10 | 473.261 a 490.688 | 485.665 a 500.624 | 470.691 a 481.656 | 487.708 a 491.964 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.111 a 77.522 | 79.033 a 100.813 | 67.188 a 68.250 | 78.952 a 112.097 |
| formulario para un expediente que ya está guardado | 300 | 0.428 a 0.444 | 0.730 a 0.769 | 0.414 a 0.437 | 0.500 a 0.765 |

- **Cada fila se solapa o queda más baja con la 0.1.32 salvo una:** la petición después de una
  edición de 196 líneas quedó 0.02 a 1.38 ms más alta, 35.940 a 36.650 ms junto a 35.271 a 35.917
  ms. Vuelto a mirar, tres programas por turnos solo en esa fila, cinco rondas de 300 ediciones cada
  una, con el orden cambiado en cada ronda (`research/2026-12-22-0.1.32/three-arms/`): la 0.1.31 tal
  como se instala, la 0.1.31 compilada en esta máquina desde su etiqueta y la 0.1.32 dieron medianas
  de 32.860 a 34.925 ms, 32.684 a 34.450 ms y 32.552 a 34.239 ms. Se solapan; es la dispersión entre
  ejecuciones.
- Los once programas de ejemplo dan el mismo número de pasos en ambas, salvo `system.rs`, cuyo
  número varía de una ejecución a otra con ambas.

### Arranques en la 0.1.32

- **El primer arranque con una carpeta de caché vacía,** con la preparación de la biblioteca
  estándar, tardó 14.58 a 14.95 s con la 0.1.32 y 14.32 a 14.81 s con la 0.1.31 en la fase `starts`,
  y 14.736 a 14.785 s junto a 14.923 a 15.054 s al medirlo después por turnos
  (`research/2026-12-22-0.1.32/cold/`). La primera petición tras él tardó 116.9 a 124.4 ms con la
  0.1.32 y 117.2 a 121.1 ms con la 0.1.31. El arranque antes de la dirección es el mismo código en
  ambas.
- **Una petición que prepara la biblioteca tras un arranque sin ella,** nueva en la 0.1.32: un
  arranque que encuentra el bloqueo tomado por otro proceso durante más de `--cargo-limit 30` abre
  su puerto tras 30.011 a 30.049 s; una vez devuelto el bloqueo, la primera petición inicia la
  preparación en segundo plano y recibe su respuesta tras 14.807 a 15.124 s, el tiempo de una
  preparación, y la siguiente petición tras 0.454 a 0.505 ms. Tres ejecuciones sueltas.
- **La pausa antes de la primera petición** es como con la 0.1.31: 34.6 ms en la mediana sin pausa y
  25.2 a 25.5 ms tras 0.2 a 1 segundo, junto a 35.4 y 25.3 a 26.0 ms.

## 0.1.31

Medido el 2026-12-22 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.30.
Lo que cambió: detrás de la interfaz ya no se busca ni se sustituye ningún texto de una respuesta;
no cambió ninguna línea del intérprete ni de la preparación de una página. Cada fase de `measure.py`
corrió, contra la 0.1.30 tal como se instala desde crates.io, de 12:44 a 14:27; `install` no corrió,
porque no cambiaron ni el instalador ni la toolchain.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,684,368 bytes, la compilación del commit `bdb1562`, el programa que se publica |
| Comparado con | `rusterpret` 0.1.30 tal como se instala desde crates.io, 2,686,800 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 35 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 130 s; otros procesos usaron 0.07 a 0.20 procesadores durante una ejecución conservada (tres ejecuciones se repitieron) |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Las fases corrieron sobre un árbol de trabajo propio en el que no se editó nada, y mientras corrían
el desarrollador no compiló ni probó nada. La salida en bruto y el informe están en
`research/2026-12-22-0.1.31/measurement/`.

### Peticiones en la 0.1.31

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.30 mediana | 0.1.30 p95 | 0.1.31 mediana | 0.1.31 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.764 a 7.097 | 8.405 a 10.537 | 7.118 a 7.405 | 8.010 a 11.079 |
| primera petición de un proceso nuevo | 20 | 34.671 a 37.335 | 41.169 a 58.245 | 36.426 a 42.127 | 50.427 a 51.618 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.159 a 0.197 | 0.189 a 0.230 | 0.171 a 0.207 | 0.219 a 0.233 |
| petición después de una edición, 7 líneas | 300 | 6.205 a 6.283 | 8.456 a 8.964 | 6.181 a 6.295 | 8.761 a 25.585 |
| petición después de una edición, 59 líneas | 300 | 7.824 a 8.057 | 11.215 a 11.939 | 7.892 a 7.958 | 9.014 a 11.991 |
| petición después de una edición, error de tipos | 300 | 10.434 a 10.583 | 14.819 a 27.453 | 10.399 a 10.595 | 12.804 a 16.100 |
| petición después de una edición, 196 líneas | 300 | 35.550 a 36.546 | 45.105 a 52.464 | 35.360 a 36.137 | 46.021 a 48.693 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.625 a 24.824 | 33.432 a 34.222 | 24.790 a 25.086 | 32.784 a 35.233 |
| petición fib(27) interpretada | 30 | 30.593 a 31.087 | 32.379 a 43.819 | 31.341 a 31.717 | 32.417 a 42.063 |
| petición detenida por el límite de pasos | 10 | 472.433 a 474.635 | 478.384 a 492.987 | 478.006 a 485.586 | 490.520 a 492.748 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.078 a 67.362 | 78.308 a 97.760 | 67.060 a 67.549 | 78.810 a 111.586 |
| formulario para un expediente que ya está guardado | 300 | 0.417 a 0.432 | 0.489 a 0.763 | 0.390 a 0.425 | 0.511 a 0.749 |

- **La petición después de una edición es tan rápida como con la 0.1.30:** los rangos de las tres
  ejecuciones se solapan en las cinco filas de una edición. Los once programas de ejemplo dan el
  mismo número de pasos en ambas, salvo `system.rs`, cuyo número varía de una ejecución a otra con
  ambas.
- **Tres filas quedan más altas con la 0.1.31 y fuera de los rangos:** el arranque del proceso en
  0.02 a 0.64 ms, fib(27) en 0.25 a 1.12 ms y la petición detenida por el límite de pasos en 3 a 13
  ms. La 0.1.31 no cambia ninguna línea que ejecute un arranque o el intérprete. Vuelto a mirar,
  tres programas por turnos, seis rondas, con el orden cambiado en cada ronda
  (`research/2026-12-22-0.1.31/three-arms/`): la 0.1.30 tal como se instala, la 0.1.30 compilada en
  esta máquina desde su etiqueta, y la 0.1.31. Las medianas del arranque están en 6.620 a 7.258 ms,
  6.619 a 7.281 ms y 6.636 a 7.315 ms, las de fib(27) en 30.578 a 31.560 ms, 31.327 a 32.088 ms y
  31.139 a 31.921 ms. Todas se solapan, y para fib(27) la 0.1.31 queda entre las dos compilaciones
  de la 0.1.30: la diferencia sigue a la compilación del programa, como en las mediciones de la
  0.1.28 y la 0.1.29, no al código. Una petición detenida por el límite de pasos, ejecutada después
  de la misma manera con una página propia, dio medianas de 423.000 a 439.708 ms, 423.369 a 437.587
  ms y 429.373 a 437.976 ms, que también se solapan.
- En cada ejecución de ambos programas una primera petición de un proceso nuevo tardó alrededor de
  un segundo (1,156 a 1,200 ms con la 0.1.31), como en las versiones anteriores.
- La biblioteca escrita de nuevo tardó 14.21 a 14.91 s con la 0.1.31 y 14.58 a 14.77 s con la
  0.1.30.

### Detrás de la interfaz, y una conjetura acertada junto a una equivocada en la 0.1.31

- **`interface`, tres ejecuciones:** una escritura y una ejecución de 8 líneas por la API HTTP
  tardan 6.520 a 6.575 ms en la mediana, de 196 líneas 34.398 a 34.538 ms (la 0.1.30 en su propia
  medición: 6.436 a 6.657 ms y 33.322 a 34.619 ms); una página sin cambios de 8 líneas 0.416 a 0.423
  ms. La búsqueda de rutas en cada respuesta ha desaparecido y no se nota en ninguno de estos
  números.
- **El tiempo de una conjetura acertada junto a una equivocada** (P9 del inventario, nunca medido
  antes; `research/2026-12-22-0.1.31/timing/`): por `evaluate` detrás de la interfaz, una página con
  la ruta conjeturada en un `compile_error!` y una página que nombra un archivo con ella, para la
  carpeta de caché, el cargo home y la toolchain, 1,000 pares de cada uno por turnos en una máquina
  en reposo. Las medianas están en 4.689 a 5.092 ms, y la mediana de la conjetura acertada difiere
  de la de la equivocada en -0.021 a +0.013 ms, tres veces por debajo de 0.005 ms, sin dirección:
  cinco de seis diferencias dicen que la conjetura acertada es más rápida, una dice que más lenta.
  Una primera ejecución de 300 pares bajo carga dio -0.024 a +0.059 ms. No aparece ninguna
  diferencia que un programa pudiera leer en unos pocos miles de peticiones; una más pequeña no
  queda excluida con esto.

### Resistencia, el playground y un proyecto con un crate en la 0.1.31

- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.2 a 35.5 ms en la
  mediana con un cliente y 35.6 a 35.8 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 97.9 a 100.8 ms mientras cada procesador está ocupado. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.2 a 63.5 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas, el proceso de análisis 134.6 MiB con la
  0.1.31 y 137.2 MiB con la 0.1.30.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.31 y 20,000 con la 0.1.30: tras 20,000 los procesos de análisis retienen
  311.3 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.30 retiene 337.6 MiB, y 343.5 MiB tras 100,000. Lo que
  los procesos retienen de más desde la 0.1.27 no ha cambiado y no está explicado (M1 del
  inventario).
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 21.7 a 22.2 ms en la mediana; los dos procesos de una sesión retienen 130.5 a 130.6
  MiB tras la primera vista previa.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 381
  a 417 ms, los arranques posteriores en 106 a 110 ms; la petición tras un cambio de la página tarda
  6.85 a 6.94 ms en la mediana, tras un cambio de `Cargo.toml` 116.2 a 116.6 ms.

## 0.1.30

Medido el 2026-12-22 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.29.
Lo que cambió: el lugar de una carga lanzada dentro de un crate se lee de la biblioteca, lo que
añade dos funciones de la biblioteca a la semilla, y un elemento en `.ctors` o `.dtors` se rechaza.
Cada fase de `measure.py` corrió, contra la 0.1.29 tal como se instala desde crates.io, de 02:44 a
04:26; `install` no corrió, porque no cambiaron ni el instalador ni la toolchain.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,687,080 bytes, la compilación del commit `9a0ad0c`; el programa publicado difiere de ella en el lugar de una carga lanzada donde se registra a quien llama, que ninguna petición medida recorre, y en una frase de la descripción del esquema de salida, 2,686,760 bytes |
| Comparado con | `rusterpret` 0.1.29 tal como se instala desde crates.io, 2,682,048 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 35 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 145 s; otros procesos usaron 0.02 a 0.08 procesadores durante una ejecución conservada (una ejecución que vio 0.65 se repitió) |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Las fases corrieron sobre un árbol de trabajo propio en el que no se editó nada, y mientras corrían
el desarrollador no compiló ni probó nada. La salida en bruto y el informe están en
`research/2026-12-22-0.1.30/measurement/`.

### Peticiones en la 0.1.30

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.29 mediana | 0.1.29 p95 | 0.1.30 mediana | 0.1.30 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.287 a 7.571 | 8.120 a 11.395 | 6.973 a 7.587 | 8.173 a 10.882 |
| primera petición de un proceso nuevo | 20 | 35.516 a 42.543 | 51.285 a 57.866 | 35.068 a 42.250 | 48.937 a 50.911 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.145 a 0.171 | 0.181 a 0.227 | 0.147 a 0.171 | 0.190 a 0.220 |
| petición después de una edición, 7 líneas | 300 | 6.187 a 6.284 | 7.074 a 8.829 | 6.151 a 6.162 | 6.625 a 8.792 |
| petición después de una edición, 59 líneas | 300 | 7.944 a 8.043 | 11.206 a 11.706 | 7.881 a 8.014 | 9.072 a 11.433 |
| petición después de una edición, error de tipos | 300 | 10.332 a 10.527 | 11.733 a 13.676 | 10.407 a 10.495 | 11.343 a 14.744 |
| petición después de una edición, 196 líneas | 300 | 35.294 a 35.997 | 43.898 a 48.903 | 35.295 a 36.017 | 45.284 a 48.325 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.789 a 24.997 | 32.481 a 33.119 | 24.587 a 24.785 | 32.456 a 33.759 |
| petición fib(27) interpretada | 30 | 31.585 a 32.115 | 33.054 a 33.608 | 31.843 a 33.747 | 32.679 a 51.376 |
| petición detenida por el límite de pasos | 10 | 479.079 a 494.404 | 493.574 a 500.550 | 487.900 a 493.148 | 491.964 a 499.315 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.075 a 67.392 | 78.366 a 104.258 | 67.038 a 67.184 | 78.059 a 78.598 |
| formulario para un expediente que ya está guardado | 300 | 0.409 a 0.450 | 0.645 a 0.749 | 0.410 a 0.441 | 0.584 a 0.784 |

- **Ninguna petición es más lenta que con la 0.1.29:** los rangos de las tres ejecuciones se solapan
  en cada fila salvo dos, la petición después de una edición de 7 líneas y de un módulo, donde la
  0.1.30 queda 0.03 y 0.004 ms más baja. Los once programas de ejemplo dan el mismo número de pasos
  en ambas, salvo `system.rs`, cuyo número varía de una ejecución a otra con ambas.
- En cada ejecución de ambos programas una primera petición de un proceso nuevo tardó alrededor de
  un segundo (1,163 a 1,204 ms con la 0.1.30), como en las versiones anteriores.
- La biblioteca escrita de nuevo tardó 14.64 a 14.90 s con la 0.1.30 y 14.47 a 14.79 s con la
  0.1.29.

### Las peticiones sobre el código final de la 0.1.30

La medición de arriba se hizo sobre `9a0ad0c`, antes de la corrección de F8, que cambió dos lugares
del intérprete que solo se ejecutan tras un panic; sus números absolutos siguen siendo los de la
tabla de arriba. La fase `benchmarks` se ejecutó dos veces más sobre el código final (`2415a1f`, el
programa de `dba962d`), por turnos con la 0.1.29 tal como se instala, tres ejecuciones cada una
(`research/2026-12-22-0.1.30/measurement-final/`, `measurement-quiet/`):

- **Bajo carga en el disco,** de 08:26 a 08:48, mientras la comprobación diaria del sistema (`aide`)
  leía el disco: la presión sobre él fue del 30 al 92 por ciento para al menos un proceso (mediana
  65), ninguna de las seis esperas a una carga por debajo de 0.9 la alcanzó (1.00 a 1.67), y otros
  procesos usaron 0.08 a 0.10 procesadores. Sus tiempos no son números para esta tabla. Los once
  programas de ejemplo dan el mismo número de pasos que con la 0.1.29; trece de catorce filas se
  solapan o quedan más bajas con la 0.1.30, y la petición después de una edición de 59 líneas quedó
  más alta, 7.988 a 8.028 ms en la mediana junto a 7.826 a 7.927 ms.
- **En una máquina en reposo,** de 10:22 a 10:37, las seis esperas alcanzaron su umbral: la misma
  fila quedó a 0.003 ms de distancia, 7.933 a 8.051 ms junto a 7.866 a 7.930 ms; todas las demás
  filas se solapan o quedan más bajas con la 0.1.30 (fib(27) 31.375 a 31.422 ms junto a 32.068 a
  32.426 ms). En la primera ejecución en reposo, sobre `9a0ad0c`, esa fila quedó al revés, 7.881 a
  8.014 ms junto a 7.944 a 8.043 ms.
- **Tres programas por turnos solo en esa fila,** de 10:38 a 10:40: la 0.1.29 tal como se instala,
  la compilación de `9a0ad0c` y la de `dba962d`, cinco rondas de 300 ediciones cada una, con el
  orden cambiado en cada ronda, una página servida como un solo archivo, con una carga de 1.94 a
  2.10 que es sobre todo la propia ejecución (`research/2026-12-22-0.1.30/three-arms/`). Las
  medianas de las rondas están en 6.823 a 6.945 ms, 6.856 a 6.894 ms y 6.845 a 6.968 ms, y se
  solapan. La petición después de una edición de 59 líneas es tan rápida como con la 0.1.29; lo que
  mostraron las ejecuciones anteriores es la dispersión entre ejecuciones, unos 0.1 ms.

### Resistencia, la interfaz, el playground y un proyecto con un crate en la 0.1.30

- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.7 ms en la
  mediana con un cliente y 35.6 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 97.9 a 102.0 ms mientras cada procesador está ocupado. Tras 5,001 preparaciones de un
  cliente el proceso de análisis retiene 62.3 a 63.6 MiB de memoria anónima.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.5 MiB de memoria anónima con ambos programas. El proceso de análisis retiene 140.5 MiB
  con la 0.1.30 y 170.9 MiB con la 0.1.29 en esta ejecución, donde la 0.1.29 retenía 134.8 MiB en
  su propia medición: ese número varía entre ejecuciones del mismo programa más de lo que difieren
  los dos programas.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.30 y 20,000 con la 0.1.29: tras 20,000 los procesos de análisis retienen
  339.5 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.29 retiene 308.3 MiB, y 361.6 MiB tras 100,000 (la
  0.1.29 en su propia medición: 335.9 y 379.1 MiB). Dos de los cuatro procesos están en unos 93 MiB
  y dos en 74 MiB; lo que los procesos retienen de más desde la 0.1.27 no ha cambiado y no está
  explicado (M1 del inventario).
- **`interface`, tres ejecuciones:** una escritura y una ejecución de 8 líneas por la API HTTP
  tardan 6.436 a 6.657 ms en la mediana, de 196 líneas 33.322 a 34.619 ms; una página sin cambios
  de 8 líneas 0.422 a 0.423 ms.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 22.0 a 22.3 ms en la mediana; los dos procesos de una sesión retienen 130.7 a 130.8
  MiB tras la primera vista previa.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 376
  a 423 ms, los arranques posteriores en 107 a 110 ms; la petición tras un cambio de la página tarda
  6.83 a 6.88 ms en la mediana, tras un cambio de `Cargo.toml` 115.3 a 116.7 ms.

### Una tabla hash como en el programa nativo, medida y no adoptada

La biblioteca estándar se prepara con `--cfg miri`, con lo que `hashbrown` toma su grupo genérico
de 8 bytes. Una variante que prepara `hashbrown` sin esa marca
(`research/2026-12-22-0.1.30/hashbrown/`) da la tabla del programa nativo: un conjunto de 1 a 7
elementos tiene una capacidad de 14 como en nativo donde ahora tiene 7, y un mapa con un hasher fijo
se recorre en el orden nativo también a partir de 100 entradas. La página de la variante, que llena
un `HashMap` y un `HashSet`, tardó con x = 1,000 17.9 ms con la variante y 12.3 a 12.6 ms sin ella,
un 42 a 45 por ciento más, porque el grupo SSE2 corre como operaciones vectoriales interpretadas.
No se adopta: Rust no promete ninguno de los dos valores.

## 0.1.29

Medido el 2026-12-21 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.28.
Lo que cambió: detrás de la interfaz el análisis usa una segunda biblioteca preparada cuyos archivos
nombran la toolchain por el marcador, y el cargador lleva ese marcador a las fuentes de la
biblioteca; sin la interfaz nada cambió. Cada fase de `measure.py` corrió, contra la 0.1.28 tal como
se instala desde crates.io, de 18:56 a 20:41; `install` no corrió, porque no cambiaron ni el
instalador ni la toolchain. Antes, los costes de la segunda biblioteca y la petición tras un
guardado detrás de la interfaz se midieron por turnos (`research/2026-12-21-0.1.29/arms/`).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,679,920 bytes, la compilación del commit `388afb0` |
| Comparado con | `rusterpret` 0.1.28 tal como se instala desde crates.io, 2,674,992 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 35 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 120 s; otros procesos usaron 0.02 a 0.13 procesadores durante una ejecución conservada (una ejecución que vio 0.87 se repitió) |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Las fases corrieron sobre un árbol de trabajo propio en el que no se editó nada, y mientras corrían
el desarrollador no compiló ni probó nada. La salida en bruto y el informe están en
`research/2026-12-21-0.1.29/measurement/`.

### Peticiones en la 0.1.29

Tres ejecuciones del benchmark por programa por turnos, sin la interfaz, con la biblioteca quitada
de la caché de páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las
tres ejecuciones, milisegundos.

| Medición | Muestras | 0.1.28 mediana | 0.1.28 p95 | 0.1.29 mediana | 0.1.29 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 7.095 a 7.104 | 8.254 a 11.053 | 6.949 a 7.511 | 7.780 a 11.301 |
| primera petición de un proceso nuevo | 20 | 35.507 a 36.591 | 51.382 a 55.106 | 35.776 a 48.184 | 46.919 a 57.695 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.176 a 0.208 | 0.233 a 0.253 | 0.163 a 0.189 | 0.219 a 0.260 |
| petición después de una edición, 7 líneas | 300 | 6.200 a 6.276 | 7.738 a 9.163 | 6.245 a 6.309 | 7.106 a 9.258 |
| petición después de una edición, 59 líneas | 300 | 7.945 a 8.016 | 9.402 a 11.289 | 7.802 a 7.975 | 9.181 a 9.533 |
| petición después de una edición, error de tipos | 300 | 10.459 a 10.604 | 11.294 a 14.736 | 10.417 a 10.532 | 12.316 a 21.480 |
| petición después de una edición, 196 líneas | 300 | 35.721 a 36.549 | 48.569 a 49.085 | 35.255 a 35.928 | 44.695 a 48.794 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.810 a 25.060 | 33.400 a 35.015 | 24.780 a 25.057 | 30.652 a 34.022 |
| petición fib(27) interpretada | 30 | 30.361 a 30.930 | 31.957 a 37.162 | 31.493 a 31.909 | 32.972 a 52.726 |
| petición detenida por el límite de pasos | 10 | 463.834 a 471.770 | 478.719 a 485.665 | 477.124 a 479.737 | 485.871 a 507.706 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.097 a 67.123 | 78.291 a 78.840 | 67.112 a 67.151 | 78.257 a 100.647 |
| formulario para un expediente que ya está guardado | 300 | 0.398 a 0.429 | 0.516 a 0.733 | 0.427 a 0.433 | 0.740 a 0.765 |

- **La petición después de una edición es tan rápida como con la 0.1.28;** sin la interfaz el
  programa toma la misma biblioteca y el mismo camino.
- **Dos peticiones que solo interpretan son más lentas en esta ejecución:** fib(27) en alrededor de
  1 ms (31.5 a 31.9 junto a 30.4 a 30.9 ms) y la petición detenida por el límite de pasos en
  alrededor de 10 ms (477.1 a 479.7 junto a 463.8 a 471.8 ms). La 0.1.29 no cambia ninguna línea del
  intérprete; en la medición de la 0.1.28 la petición detenida por el límite de pasos fue más lenta
  para la 0.1.28 junto a la 0.1.27 de la misma manera, tampoco con ningún cambio del intérprete, y
  fib(27) se solapó. Se examinó una vez más y no se siguió más allá: la diferencia sigue a la
  compilación del programa, no al código de una petición.
- En cada ejecución de ambos programas una primera petición de un proceso nuevo tardó alrededor de
  un segundo, como en las versiones anteriores.
- El primer arranque con una carpeta de caché vacía tardó 14.79 a 14.95 s con la 0.1.29 y 14.78 a
  15.09 s con la 0.1.28, tres arranques cada una por turnos sin la interfaz; 104,914,179 bytes en la
  carpeta de caché con ambas. Una compilación release desde una carpeta de destino limpia tardó
  14.78 s.

### Las dos bibliotecas preparadas en la 0.1.29

Tres rondas por turnos con la 0.1.28 tal como se instala (`arms/starts.txt`), cada arranque con una
página de 3 líneas, segundos hasta que se imprime la dirección, carga de 1.8 a 6.5:

| Caso | 0.1.28 | 0.1.29 |
| --- | ---: | ---: |
| primer arranque, sin la interfaz | 14.78 a 14.86 | 14.68 a 15.04 |
| primer arranque, con la interfaz | 14.57 a 14.88 | 14.69 a 14.97 |
| un arranque por el otro camino después del primero | 0.01 | 14.55 a 15.00 |
| un arranque posterior por cualquiera de los dos caminos | 0.01 | 0.01 |
| la carpeta de caché después de ambos caminos | 106,497,245 bytes | 211,147,114 bytes |
| un arranque tras una actualización desde la 0.1.28, sin la interfaz | | 14.19 a 14.84 |
| lo mismo, con la interfaz | | 14.29 a 14.90 |

Tras una actualización desde la 0.1.28 con ambos caminos usados, la carpeta de caché contiene
317,644,359 bytes: la carpeta de la 0.1.28 y las dos de la 0.1.29.

### Detrás de la interfaz en la 0.1.29

Por turnos con la 0.1.28, con la interfaz, milisegundos, mediana y p95 de todas las peticiones
juntas (`arms/`):

| Medición | Peticiones | 0.1.28 | 0.1.29 |
| --- | ---: | ---: | ---: |
| guardado y petición, 8 líneas | 1,800 | 6.070 / 7.080 | 6.079 / 6.808 |
| guardado y petición, 190 líneas | 1,800 | 10.236 / 11.197 | 10.268 / 11.173 |
| guardado y petición, un error de tipos que cita una línea de la biblioteca | 1,200 | 12.26 a 12.76 en la mediana por ronda | 12.25 a 12.43 en la mediana por ronda |
| 24 páginas guardadas por turnos, mediana de los bloques | 6,000 | 14.864 / 16.710 | 14.984 / 16.694 |

Los procesos de análisis retienen la misma memoria, 80.5 a 94.4 MiB junto a 80.9 a 94.7 MiB anónima
tras 1,000 preparaciones de 24 páginas. Las tres ejecuciones de `interface` dan 6.484 a 6.591 ms en
la mediana para una escritura y una ejecución por la API HTTP de 8 líneas.

### Resistencia, el playground y un proyecto con un crate en la 0.1.29

- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.4 a 35.6 ms en la
  mediana con un cliente y con cuatro clientes sobre cuatro páginas en una máquina en reposo, y 98.4
  a 100.8 ms mientras cada procesador está ocupado.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.4 MiB de memoria anónima, como la 0.1.28; el proceso de análisis 134.8 MiB junto a
  138.0 MiB.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** 100,000
  preparaciones con la 0.1.29 y 20,000 con la 0.1.28: tras 20,000 los procesos de análisis retienen
  335.9 MiB de memoria anónima (con el servidor incluido, véase la corrección del 2026-12-27 en la 0.1.44) donde la 0.1.28 retiene 319.1 MiB, y 379.1 MiB tras 100,000, con tres
  de los cuatro procesos en unos 93 MiB; la cuarta arena del asignador de memoria de la 0.1.27 sigue
  ahí.
- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 21.7 a 22.1 ms en la mediana; los dos procesos de una sesión retienen 130.6 MiB tras
  la primera vista previa.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 375
  a 410 ms, los arranques posteriores en 108 a 135 ms; la petición tras un cambio de la página tarda
  6.85 a 6.95 ms en la mediana, tras un cambio de `Cargo.toml` 115.8 a 117.8 ms.

### La cuarta arena del asignador de memoria, medida tras la publicación de la 0.1.29

Desde la 0.1.27 los procesos de análisis de cuatro clientes sobre cuatro páginas retienen más
memoria que con la 0.1.26. Medido el 2026-12-22 de 00:05 a 02:02 (`research/2026-12-22-0.1.30/`):

- **De dónde viene la cuarta arena.** Para cada análisis el proceso de análisis arranca tres hilos:
  un ayudante del jobserver, el hilo del compilador y un segundo hilo de su pool; el hilo del
  compilador envía la respuesta temprana, y la respuesta de cierre sigue cuando el análisis ha
  vuelto. En dos rondas de seis minutos, unas 39,000 preparaciones cada una, ningún proceso de
  análisis de la 0.1.26 tomó una cuarta arena de glibc, y cinco de ocho de la 0.1.29 sí, tras 4,676
  a 31,808 peticiones; en tres de los cinco vivían en ese momento tres hilos del compilador donde un
  análisis tiene dos. El hilo del pool del último análisis seguía vivo cuando el análisis siguiente
  arrancó sus hilos. Hasta la 0.1.26 el servidor recibía su respuesta solo después de que el
  programa se hubiera escrito, lo que dejaba a ese hilo el tiempo de terminar.
- **Una variante que espera a esos hilos,** como mucho 5 ms antes de cada análisis, medida por
  turnos con la 0.1.29 y la 0.1.26, 55,000 preparaciones cada una, dos rondas: ningún proceso de
  análisis tomó una cuarta arena, y los cuatro retenían al final 323.0 y 287.3 MiB de memoria
  anónima donde la 0.1.29 retenía 346.6 y 307.1 MiB y la 0.1.26 259.3 y 269.7 MiB. Una copia con un
  contador esperó antes de 211 de 55,000 análisis, 146 µs en la mediana y como mucho 1.8 ms. La
  petición tras un guardado fue igual de rápida; cuatro clientes sin pausa sobre una página tardaron
  0.4 ms más en la mediana y 1 ms más en el p95 en ambas rondas.
- **No adoptada:** con tres arenas un proceso de análisis sigue reteniendo 73 a 82 MiB donde la
  0.1.26 retenía 54 a 71 MiB, así que la cuarta arena es solo una parte de la diferencia, y la
  variante cuesta un poco donde cuatro clientes comparten una página. El resto de la diferencia no
  se explicó; no se publicó ninguna versión por ello.

## 0.1.28

Medido el 2026-12-21 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.27.
Lo que cambió en el camino de una petición: un proceso de análisis anota el hash de cada crate y
traduce de nuevo una página cuando un crate se compiló de nuevo, y el cargador lee el tipo de un
archivo en su descriptor y, cuando el archivo no se abre, en sus metadatos. Cada fase de `measure.py`
corrió, contra la 0.1.27 tal como se instala desde crates.io, de 15:47 a 17:25; `install` no corrió,
porque no cambiaron ni el instalador ni la toolchain. Las mediciones de la memoria a lo largo de
100,000 preparaciones y de la variante de dos arenas siguen a las tablas.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,674,800 bytes, la compilación del commit `3f7c208`, cuyo programa es el de `d3e909d` con el número 0.1.28 |
| Comparado con | `rusterpret` 0.1.27 tal como se instala desde crates.io, 2,652,520 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | las 34 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 115 s; otros procesos usaron 0.03 a 0.20 procesadores durante una ejecución |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Las fases corrieron sobre un árbol de trabajo propio en el que no se editó nada, y mientras corrían
el desarrollador no compiló ni probó nada. La salida en bruto y el informe están en
`research/2026-12-21-0.1.28/measurement/`.

### Peticiones en la 0.1.28

Tres ejecuciones del benchmark por programa por turnos, con la biblioteca quitada de la caché de
páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las tres ejecuciones,
milisegundos.

| Medición | Muestras | 0.1.27 mediana | 0.1.27 p95 | 0.1.28 mediana | 0.1.28 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.967 a 7.429 | 7.990 a 8.927 | 6.956 a 7.319 | 7.965 a 9.970 |
| primera petición de un proceso nuevo | 20 | 35.257 a 35.670 | 49.913 a 51.976 | 35.445 a 37.257 | 47.426 a 51.407 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.172 a 0.181 | 0.228 a 0.239 | 0.157 a 0.205 | 0.189 a 0.229 |
| petición después de una edición, 7 líneas | 300 | 6.109 a 6.205 | 7.167 a 9.090 | 6.110 a 6.256 | 6.903 a 8.486 |
| petición después de una edición, 59 líneas | 300 | 7.866 a 8.019 | 8.834 a 10.654 | 7.917 a 8.020 | 10.707 a 10.897 |
| petición después de una edición, error de tipos | 300 | 10.397 a 10.583 | 11.804 a 15.274 | 10.440 a 10.544 | 11.425 a 14.598 |
| petición después de una edición, 196 líneas | 300 | 35.719 a 35.914 | 46.193 a 48.754 | 35.573 a 35.818 | 45.520 a 48.097 |
| petición después de una edición de un módulo, 101 líneas | 300 | 24.509 a 24.773 | 29.116 a 33.654 | 24.687 a 24.871 | 32.534 a 33.756 |
| petición fib(27) interpretada | 30 | 30.909 a 31.215 | 32.128 a 32.516 | 30.979 a 31.710 | 32.614 a 32.695 |
| petición detenida por el límite de pasos | 10 | 468.167 a 477.335 | 475.801 a 517.916 | 477.806 a 484.861 | 490.605 a 493.063 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.064 a 67.088 | 78.125 a 78.167 | 67.050 a 67.079 | 78.030 a 78.300 |
| formulario para un expediente que ya está guardado | 300 | 0.393 a 0.431 | 0.492 a 0.756 | 0.399 a 0.435 | 0.730 a 0.762 |

- **La petición después de una edición es tan rápida como con la 0.1.27:** los rangos de las
  medianas se solapan en cada fila de una edición; para el módulo de 101 líneas la mediana es 0.1 a 0.2 ms más alta
  (24.687 a 24.871 junto a 24.509 a 24.773 ms), y para 59 líneas el p95 es más alto (10.707 a 10.897
  junto a 8.834 a 10.654 ms). La petición detenida por el límite de pasos tardó 477.8 a 484.9 ms en
  la mediana junto a 468.2 a 477.3 ms; nada de esta versión toca el intérprete.
- En cada ejecución de ambos programas una primera petición de un proceso nuevo tardó alrededor de
  un segundo, como en las versiones anteriores (el valor más alto, 1,023 a 1,087 ms con la 0.1.28).
- El primer arranque con una carpeta de caché vacía tardó 14.06 a 14.95 s con la 0.1.28 y 14.74 a
  14.98 s con la 0.1.27, tres arranques cada una por turnos, con una carga de 1.0 a 1.8; 104,914,179
  bytes en la carpeta de caché con ambas. Una compilación release desde una carpeta de destino
  limpia tardó 14.74 s con una carga de 1.0.

### Resistencia, muchas páginas y la ejecución larga en la 0.1.28

- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.6 ms en la
  mediana con un cliente y 35.5 a 35.8 ms con cuatro clientes sobre cuatro páginas en una máquina en
  reposo, y 97.9 a 101.0 ms mientras cada procesador está ocupado.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.4 MiB de memoria anónima, como la 0.1.27 en la misma ejecución; el proceso de análisis
  139.3 MiB junto a 134.7 MiB.
- **La ejecución larga de `measure.py`, cuatro clientes sobre cuatro páginas,** durante 100,000
  preparaciones con la 0.1.28 y 20,000 con la 0.1.27: tras 20,000 los procesos de análisis juntos
  retienen 342.9 MiB de memoria anónima donde la 0.1.27 retiene 355.8 MiB; a lo largo de 100,000 la
  suma se mueve entre 296.5 y 382.5 MiB, con tres de los cuatro procesos en unos 93 MiB al final.
- **La misma carga por turnos con la 0.1.26 y la 0.1.27, 100,000 preparaciones cada una, dos
  rondas** (`research/2026-12-21-0.1.28/long/hundred-thousand.txt`, una página de 196 líneas sobre
  cuatro páginas, la suma de la memoria anónima de los cuatro procesos de análisis, mediana de las
  últimas 50,000):

| Ronda | 0.1.26 | 0.1.27 |
| ---: | ---: | ---: |
| 1 | 301.4 MiB | 359.2 MiB |
| 2 | 287.9 MiB | 348.2 MiB |

  La 0.1.27 está un 19 a 21 por ciento más alta y en su punto más alto al final; la meseta es más
  alta, no solo se alcanza antes. En dos o tres de los cuatro procesos de la 0.1.27 el asignador de
  memoria de glibc mantiene una cuarta arena de hilos, que ningún proceso de la 0.1.26 tiene en
  ningún momento. La 0.1.28 no cambia esto.

### La misma llamada por cuatro vías en la 0.1.28

Tres ejecuciones de `interface` solo con la 0.1.28. La petición tras un guardado por la API HTTP
tarda 6.170 a 6.258 ms en la mediana para 8 líneas y 35.081 a 35.166 ms para 196 líneas; una
petición sin cambios por MCP sobre la entrada estándar 0.098 a 0.102 ms para 8 líneas. Las tres
ejecuciones y los tiempos de cada vía están en `research/2026-12-21-0.1.28/measurement/`.

### El playground y un proyecto con un crate en la 0.1.28

- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 22.8 a 23.0 ms en la mediana, junto a 22.7 a 22.9 ms para la misma página desde
  `serve`; los dos procesos de una sesión retienen 130.8 MiB tras la primera vista previa.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en 393
  a 422 ms, los arranques posteriores en 108 a 110 ms; la petición tras un cambio de la página tarda
  6.82 a 7.00 ms en la mediana, tras un cambio de `Cargo.toml` 116.2 a 117.1 ms.

### Un crate compilado de nuevo en la 0.1.28

El proyecto de `research/2026-12-21-0.1.28/recompiled/`, un crate de una fuente de directorio cuya
descripción y cuerpo cambian, cinco arranques por programa por turnos, la preparación de la página
tras el cambio tal como la registra el servidor (`research/2026-12-21-0.1.28/reset/prepared.txt`):

| Programa | Primera preparación | Después de que el crate se compilara de nuevo | Funciones de biblioteca traducidas de nuevo |
| --- | ---: | ---: | ---: |
| 0.1.27 | 135 a 143 ms | 18 a 23 ms, con el código antiguo | 0 |
| 0.1.28 | 133 a 141 ms | 93 a 120 ms | 1,006 |

El precio de la corrección son 75 a 100 ms una vez, después de que cargo haya compilado de nuevo un
crate: el proceso de análisis traduce de nuevo la semilla y la página. El tiempo que tarda el propio
cargo en el crate se suma, con ambos programas.

### La variante de dos arenas, medida y no adoptada

`MALLOC_ARENA_MAX=2` para el proceso de análisis, fijado por el servidor donde el operador no lo ha
fijado, medido por turnos contra el candidato `d3e909d` de 13:38 a 14:42
(`research/2026-12-21-0.1.28/arena/`). Milisegundos, mediana y p95, todas las peticiones de todas
las rondas juntas:

| Medición | Peticiones | Candidato | Variante |
| --- | ---: | ---: | ---: |
| guardado y petición, 8 líneas, sin pausa | 1,800 | 6.066 / 6.983 | 6.266 / 6.989 |
| guardado y petición, 190 líneas, sin pausa | 1,800 | 10.235 / 10.962 | 10.371 / 11.658 |
| guardado y petición, 8 líneas, pausa de 0.2 s | 600 | 7.711 / 9.055 | 7.876 / 8.965 |
| guardado y petición, 190 líneas, pausa de 0.2 s | 600 | 11.710 / 12.549 | 11.751 / 12.800 |
| 24 páginas guardadas por turnos, mediana de los bloques | 6,000 | 14.896 / 16.541 | 14.964 / 16.901 |

Con la variante cada proceso de análisis mantiene una arena de hilos, y cuatro clientes sobre cuatro
páginas retienen 182.1 y 194.1 MiB a lo largo de 50,000 preparaciones donde el candidato retiene
320.5 y 295.7 MiB y la 0.1.26 308.4 y 264.9 MiB. Una página nueva (13.2 a 14.6 junto a 14.0 a 15.3
ms) y la primera petición tras un arranque (33.0 junto a 34.5 a 35.2 ms) fueron más rápidas con la
variante, una petición sin cambios igual. La petición tras un guardado sin pausa fue más lenta en la
mediana en cada una de seis rondas, en 0.1 a 0.2 ms, y ese es el paso que repite un desarrollador;
la variante se dejó fuera.

## 0.1.27

Medido el 2026-12-21 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la
0.1.26. Lo que cambió: un proceso de análisis responde antes de que el compilador desmonte su
sesión, el servidor conserva las funciones de biblioteca de la semilla una vez por proceso de
análisis, y la espera al desmontaje del último análisis está acotada a un segundo. Cada fase de
`measure.py` corrió, contra la 0.1.26 tal como se instala desde crates.io, de 04:08 a 06:21;
`install` no corrió, porque no cambiaron ni el instalador ni la toolchain. Antes, cada cambio se
midió por turnos con la versión anterior con los scripts de `research/2026-12-21-0.1.27/`, y esas
cifras siguen a las tablas de `measure.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,652,456 bytes, la compilación del commit `786a9b9`, cuyo programa es el de `3da49fa` |
| Comparado con | `rusterpret` 0.1.26 tal como se instala desde crates.io, 2,610,768 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | de 35 esperas a una carga por debajo de 0.9, 7 la alcanzaron y 28 midieron tras 60 s (una tras 300 s) con una carga de 1.1 a 3.9; otros procesos usaron 0.05 a 0.38 procesadores durante una ejecución. De alrededor de las 04:05 a las 05:30 la comprobación diaria de AIDE leyó el disco |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Las fases corrieron sobre un árbol de trabajo propio en el que no se editó nada, y mientras
corrían el desarrollador no compiló ni probó nada. El límite de segundo plano de la sesión terminó
la ejecución en la segunda ejecución de `playground`; `playground` y `crates` corrieron después otra
vez por completo. La salida en bruto y el informe están en `research/2026-12-21-0.1.27/measurement/`.

### Peticiones en la 0.1.27

Tres ejecuciones del benchmark por programa por turnos, con la biblioteca quitada de la caché de
páginas antes de cada ejecución. La mediana y el p95 más bajos y más altos de las tres ejecuciones,
milisegundos.

| Medición | Muestras | 0.1.26 mediana | 0.1.26 p95 | 0.1.27 mediana | 0.1.27 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| arranque del proceso hasta que el puerto está abierto | 20 | 6.925 a 7.208 | 7.519 a 8.069 | 6.966 a 7.364 | 8.395 a 10.255 |
| primera petición de un proceso nuevo | 20 | 36.594 a 49.597 | 52.487 a 54.824 | 36.341 a 43.904 | 49.786 a 51.099 |
| petición sobre una versión reutilizada, 7 líneas | 5,000 | 0.172 a 0.198 | 0.215 a 0.239 | 0.145 a 0.172 | 0.180 a 0.231 |
| petición después de una edición, 7 líneas | 300 | 6.515 a 6.869 | 7.788 a 9.141 | 6.123 a 6.320 | 7.809 a 9.359 |
| petición después de una edición, 59 líneas | 300 | 8.260 a 8.534 | 9.269 a 11.615 | 7.840 a 8.038 | 10.693 a 11.474 |
| petición después de una edición, error de tipos | 300 | 10.481 a 10.551 | 11.343 a 16.096 | 10.406 a 10.570 | 11.456 a 12.423 |
| petición después de una edición, 196 líneas | 300 | 36.825 a 37.214 | 43.351 a 48.528 | 35.560 a 35.962 | 45.387 a 47.603 |
| petición después de una edición de un módulo, 101 líneas | 300 | 25.541 a 25.787 | 28.147 a 32.438 | 24.710 a 24.836 | 32.867 a 34.833 |
| petición fib(27) interpretada | 30 | 31.136 a 31.843 | 33.251 a 33.888 | 31.236 a 31.431 | 32.310 a 47.791 |
| petición detenida por el límite de pasos | 10 | 476.739 a 481.643 | 485.687 a 498.060 | 475.698 a 479.679 | 486.841 a 503.020 |
| formulario que guarda un expediente (`sync_all`) | 300 | 67.069 a 67.081 | 77.843 a 78.173 | 67.058 a 167.697 | 78.216 a 201.163 |
| formulario para un expediente que ya está guardado | 300 | 0.413 a 0.428 | 0.749 a 0.764 | 0.393 a 0.429 | 0.556 a 0.754 |

- **La petición después de una edición es 0.4 a 1.3 ms más rápida en la mediana,** el paso de la
  respuesta temprana: 6.515 a 6.869 ms pasaron a 6.123 a 6.320 ms para 7 líneas y 36.825 a 37.214
  ms pasaron a 35.560 a 35.962 ms para 196 líneas. El p95 es más o menos el mismo; para el módulo
  de 101 líneas es más alto (32.867 a 34.833 junto a 28.147 a 32.438 ms).
- **El formulario que guarda un expediente** tardó 167.7 ms en la mediana en una ejecución de la
  0.1.27 y 67 ms en las demás; espera a `sync_all` en el disco que gira, y la 0.1.26 tardó 111 a
  134 ms en la mediana en sus ejecuciones con la biblioteca escrita de nuevo (`older_written`),
  mientras AIDE leía ese disco. No se investigó más: nada de esta versión toca el guardado de un
  formulario.
- En cada ejecución de ambos programas una primera petición de un proceso nuevo tardó 964 a 1,034
  ms, como en las versiones anteriores.
- El primer arranque con una carpeta de caché vacía tardó 14.71 a 15.48 s con la 0.1.27 y 14.77 a
  15.26 s con la 0.1.26, tres arranques cada una por turnos, con una carga de 1.9 a 4.0;
  104,914,179 bytes en la carpeta de caché con ambas. Una compilación release desde una carpeta de
  destino limpia tardó 14.64 s con una carga de 2.7.

### Resistencia, muchas páginas y la ejecución larga en la 0.1.27

- **`endurance`, tres ejecuciones:** una preparación de 196 líneas tarda 35.3 a 35.7 ms en la
  mediana con un cliente y 35.6 a 35.8 ms con cuatro clientes sobre cuatro páginas en una máquina
  en reposo, y 98.3 a 100.7 ms mientras cada procesador está ocupado.
- **24 páginas, cada una pedida una vez y editada dos veces, con la interfaz:** el servidor retiene
  al final 43.4 MiB de memoria anónima donde la 0.1.26 retiene 82.7 MiB en la misma ejecución; el
  proceso de análisis 132.7 MiB junto a 136.3 MiB. Durante la primera pasada el servidor crece 1.3
  MiB por página donde la 0.1.26 crece 3.0 MiB.
- **La ejecución larga, cuatro clientes sobre cuatro páginas,** durante 100,000 preparaciones con
  la 0.1.27 y 20,000 con la 0.1.26: tras 20,000 los procesos de análisis juntos retienen 322.1 MiB
  de memoria anónima donde la 0.1.26 retiene 279.0 MiB, y el servidor 51.5 MiB junto a 45.9 MiB. A
  lo largo de 100,000 la suma se mueve entre 277.4 y 387.8 MiB, en escalones de unos 19 MiB en un
  proceso cada vez que en parte vuelven a bajar, y termina en 385.1 MiB; la 0.1.0 se movía entre
  312.7 y 360.0 MiB en su propia ejecución de este tipo. No se encontró por qué la 0.1.27 está más
  alta tras 20,000. Con un cliente y una página (`endurance`) el proceso de análisis retiene 61.6 a
  62.3 MiB de la preparación 1,000 a la 3,000, y en una de tres ejecuciones da después un escalón
  así de unos 20 MiB.

### La misma llamada por cuatro vías en la 0.1.27

Tres ejecuciones de `interface` solo con la 0.1.27. La primera petición tras un cambio por la API
HTTP tarda 6.810 ms en la mediana para 8 líneas en la primera ejecución y 37.131 ms para 196 líneas;
la pasada de la 0.1.26 tenía 7.237 a 7.622 ms y 37.044 a 37.541 ms, tres ejecuciones, medidas otro
día. Las tres ejecuciones y los tiempos de cada vía están en `research/2026-12-21-0.1.27/measurement/`.

### El playground y un proyecto con un crate en la 0.1.27

- **El playground, tres ejecuciones de 15 sesiones:** un guardado hasta que la vista previa lo
  muestra tarda 22.7 a 22.9 ms en la mediana, junto a 22.7 a 22.9 ms para la misma página desde
  `serve`; los dos procesos de una sesión retienen 130.6 a 130.7 MiB tras la primera vista previa.
- **Un proyecto con un crate, tres ejecuciones:** el primer arranque prepara las dependencias en
  459 a 530 ms, los arranques posteriores en 109 a 111 ms en la mediana; la petición tras un cambio
  de la página tarda 6.81 a 6.89 ms en la mediana, tras un cambio de `Cargo.toml` 115.7 a 116.6 ms.

### En un Mac en la 0.1.27

El agente «Rusterpret Debugger» midió en un MacBook con Apple M5 Max (macOS 27.3) por turnos contra
la 0.1.26 tal como se instala desde crates.io el candidato `6992aa6`, cuyo programa difiere del
publicado solo en las dos correcciones de la revisión, con los scripts de esta sección
(`research/2026-12-21-0.1.27/mac-6992aa6/`). Mediana y p95 en ms, 0.1.26 → 0.1.27:

| Medición | Peticiones | Mediana | p95 |
| --- | ---: | ---: | ---: |
| 8 líneas, sin pausa | 1,800 | 2.435 → 2.322 | 3.043 → 2.496 |
| 190 líneas, sin pausa | 1,800 | 4.930 → 4.799 | 5.232 → 5.589 |
| 8 líneas, pausa de 0.2 s | 600 | 13.446 → 12.835 | 15.330 → 14.610 |
| 190 líneas, pausa de 0.2 s | 600 | 19.334 → 18.527 | 21.223 → 20.260 |
| 8 líneas, pausa de 1 s | 240 | 14.582 → 13.912 | 15.803 → 15.232 |
| 190 líneas, pausa de 1 s | 240 | 20.329 → 19.420 | 21.880 → 20.812 |
| la primera petición de una página nueva | 240 | 8.055 → 6.676 | 9.437 → 7.903 |
| 24 páginas por turnos | 3,000 | 8.540 → 7.069 | 9.057 → 7.698 |

La mediana es más baja en todas partes; el p95 es más bajo en cada fila salvo una: 190 líneas sin
pausa, 5.232 → 5.589 ms. La memoria residente del servidor tras 1,000 cambios de 24 páginas fue de
86.0 a 87.2 MiB con la 0.1.26 y de 34.8 a 34.9 MiB con la 0.1.27, tres ejecuciones cada una; macOS
no da memoria anónima.

### La petición después de guardar por turnos, 0.1.26 y 0.1.27

No es una fase de `measure.py`: el script `turn27.py` de `research/2026-12-21-0.1.27/early/` inicia
un programa tras otro en el mismo puerto, en un orden que cambia con cada ronda, guarda una página
por la API HTTP y cronometra la petición posterior; cada respuesta se comprueba por su estado y por
`fresh`. Las páginas tienen 8 y 190 líneas. Una pausa antes de cada guardado deja que el procesador
baje su frecuencia de reloj, como lo hace mientras un desarrollador lee. Agrupado sobre todas las
rondas, milisegundos, la 0.1.26 tal como se compila desde su commit junto al programa de cada paso.

La respuesta antes del desmontaje (`fe70317` junto a la 0.1.26), 21 de diciembre de 01:00 a 01:29,
carga de 0.06 a 2.25:

| Pausa | Página | Peticiones | Mediana | p95 | p99 |
| --- | --- | ---: | ---: | ---: | ---: |
| ninguna | 8 líneas | 1,800 | 6.579 → 6.053 | 7.379 → 7.071 | 9.314 → 8.922 |
| ninguna | 190 líneas | 1,800 | 11.024 → 10.181 | 11.856 → 10.971 | 15.321 → 14.511 |
| 0.2 s | 8 líneas | 600 | 8.820 → 7.339 | 12.461 → 9.980 | 13.404 → 10.832 |
| 0.2 s | 190 líneas | 600 | 12.858 → 11.277 | 19.063 → 12.692 | 19.711 → 16.066 |
| 1 s | 8 líneas | 240 | 8.791 → 7.936 | 12.032 → 10.344 | 13.037 → 11.632 |
| 1 s | 190 líneas | 240 | 13.068 → 11.804 | 19.211 → 13.274 | 19.677 → 16.291 |

La semilla conservada una vez por proceso de análisis (`5ec3c32` junto a `6480c9c`, que tiene la
respuesta antes del desmontaje), 21 de diciembre de 02:13 a 02:27, carga de 0.05 a 2.3:

| Medición | Peticiones | Mediana | p95 | p99 |
| --- | ---: | ---: | ---: | ---: |
| una página de 8 líneas, sin pausa | 1,800 | 6.140 → 6.143 | 7.295 → 6.880 | 9.367 → 8.908 |
| una página de 190 líneas, sin pausa | 1,800 | 10.324 → 10.305 | 11.238 → 11.048 | 14.860 → 14.903 |
| una página de 8 líneas, pausa de 0.2 s | 600 | 7.929 → 7.794 | 10.714 → 9.753 | 11.703 → 11.461 |
| una página de 190 líneas, pausa de 0.2 s | 600 | 11.843 → 11.714 | 13.259 → 13.775 | 15.956 → 16.788 |
| la primera petición de una página nueva | 240 | 18.965 → 15.102 | 22.529 → 17.416 | 28.725 → 19.949 |

Con 24 páginas guardadas por turnos, tres ejecuciones de 1,000 preparaciones por programa, la
mediana de un bloque de 250 bajó de 16.9 a 17.9 ms a 13.3 a 15.3 ms y el p95 de 19.7 a 20.5 ms a
16.1 a 17.4 ms: hasta la 0.1.26 cada una de estas preparaciones enviaba otra vez la semilla, porque
un proceso de análisis conserva la reserva de 16 páginas.

Lo que se vio y no se explicó:

- Una petición del programa con la semilla tardó 315 ms y una 34 ms, para la página de 8 líneas
  sin pausa, 2 de 1,800; la más alta del otro programa allí fue de 10.7 ms. En 3,600 peticiones más
  de seis ejecuciones ninguna tardó más de 20 ms, y el registro del servidor no muestra ningún
  reinicio ni ninguna página pedida otra vez. Observado, no repetible.
- Una petición de la forma de laboratorio de la respuesta temprana tardó 110 ms, 1 de 1,800.
- Con la respuesta antes del desmontaje, el p95 de la página de 190 líneas sin pausa fue más alto
  que el de la 0.1.26 en 6 de 16 rondas de 300 guardados, hasta 14.9 ms junto a como mucho 12.7 ms,
  aunque más bajo sobre todas las rondas. Marcas en el proceso de análisis sitúan las peticiones
  lentas, de unos 4.5 ms cada una y a menudo muchas seguidas, en el propio análisis: su hilo corre
  ese tiempo más en el procesador, no espera más a uno, tiene tantos fallos de página y usa las
  mismas arenas del asignador de memoria. Su núcleo corre a 2.2 a 2.4 GHz desde el inicio hasta el
  final del análisis en lugar de 4.3 GHz (regulador `schedutil`). No se encontró por qué la
  respuesta temprana lo hace más frecuente.

### Tras un desmontaje que no termina en la 0.1.27

Una compuerta retiene el proceso de análisis tras su respuesta a una página, de modo que su
desmontaje nunca termina; después se pide otra página. Diez ejecuciones con la compilación release
de `6992aa6`, carga de 4.0 a 4.1: la otra página responde 200 con el resultado correcto tras 1,039 a
1,056 ms, mediana 1,045.7 ms, que es el límite de un segundo y un proceso de análisis nuevo, y la
salida del servidor nombra el desmontaje. La página pedida antes responde después en 0.6 a 1.0 ms.

### Memoria con muchas páginas en la 0.1.27

`memory27.py` de `research/2026-12-21-0.1.27/memory/` guarda y pide páginas por turnos por la API
HTTP y lee `/proc/<pid>/status` del servidor y del proceso de análisis tras cada bloque.

- **El proceso de análisis no crece.** Una página guardada 3,000 veces con la 0.1.26: 121.7 MiB
  residentes y 55.7 MiB anónimos de la preparación 250 a la 3,000. 24 páginas por turnos: 134.6 a
  135.3 MiB residentes, 73.7 a 74.3 MiB anónimos. Retiene unos 11 MiB más tras muchas
  preparaciones que tras la primera, y unos 1.7 MiB por cada página de la que conserva la reserva.
- **El servidor retenía unos 2.2 MiB por página hasta la 0.1.26,** la semilla copiada para cada
  página: 4.4 MiB anónimos antes de la primera página y 57.2 MiB tras 24 páginas pedidas una vez;
  con 24 páginas guardadas 1,000 veces, 60.4 a 110.0 MiB anónimos en seis ejecuciones (86 a 136 MiB
  residentes). Con la semilla conservada una vez por proceso de análisis: 9.8 a 13.0 MiB anónimos
  (35 a 39 MiB residentes) en seis ejecuciones.
- **El proceso de análisis con 24 páginas, seis ejecuciones por programa, anónimos:** 70.9 a 80.4
  MiB sin el cambio y 68.6 a 94.7 MiB con él. Los rangos se solapan, los valores más altos del
  programa nuevo llegaron en las tres primeras ejecuciones y los más bajos en las tres últimas; una
  dispersión entre ejecuciones cuya causa no se buscó.

### Lo que se midió y se dejó fuera en la 0.1.27

Cada uno de estos se midió antes de incorporar nada de él al programa, y ninguno está en la 0.1.27;
la salida en bruto está en `research/2026-12-21-0.1.27/`.

- **La 0.1.25 y la 0.1.26 por turnos** (`first/`): la petición después de guardar difiere en unos
  0.1 ms, dentro de la dispersión de las rondas. La sección de la 0.1.26 decía de tres
  preparaciones lentas tras un cambio de `Cargo.toml` que «la 0.1.25 no tiene ningún arranque así
  entre sus diez». Por turnos ambas versiones tienen arranques así; pertenecen a la máquina. Esa
  frase se equivocaba al concluir algo de diez arranques.
- **Una ruta canónica por análisis, y ninguna marca en el cargador de un crate** (`arms/`): ninguna
  ganancia que muestre una medición por turnos.
- **jemalloc en una copia de laboratorio** (`allocator/`): el compilador de un crate dentro de
  Rusterpret tan rápido como el real para `strsim` y a medio camino para `base64`, el primer
  arranque con un crate 6 a 9 ms más rápido, el proceso de análisis con un 47 por ciento menos de
  memoria anónima tras 24 páginas (72.6 junto a 136.3 MiB), y la petición después de guardar 1.5 a
  1.8 ms más lenta, una petición sin cambios 0.05 a 0.12 ms más lenta. No se tomó: la petición
  después de guardar es el paso que repite un desarrollador, y sería una dependencia con código en
  C.
- **El primer arranque con `base64` se queda 12 a 15 ms por encima de la 0.1.25,** el precio de
  compilar un crate en un proceso propio de Rusterpret, medido para la 0.1.26.
- **Las fases de una preparación** (`phases/`), a partir de marcas en una copia de laboratorio, 196
  preparaciones: para una página de 8 líneas 5.7 ms dentro del compilador, de los que la expansión
  y la resolución de nombres con la carga de los metadatos de la biblioteca estándar se llevan el 46
  por ciento, el análisis el 24 por ciento, el parser el 12 por ciento, el desmontaje el 10 por
  ciento y la traducción de Rusterpret el 6 por ciento; para 190 líneas 10.2 ms con el 28, el 37 y
  el 9 por ciento para la primera, la segunda y la cuarta de ellas y el 13 por ciento para la
  traducción. Unos 3.9 ms de una preparación no dependen de la página.
- **Los ajustes del asignador de memoria de glibc** (`memory/tunables.txt`), tres rondas por
  turnos: `arena_max=1` ahorra 15 MiB en el proceso de análisis y cuesta 3.5 a 4.5 ms después de
  guardar con 24 páginas, un `trim_threshold` de 128 KiB ahorra unos 10 MiB por 1 a 1.5 ms, ambos
  21 MiB por 6 ms.
- **Un proceso de análisis nuevo tras un número de análisis** no se construyó: no hay crecimiento
  que devolver, y la petición posterior sería una en frío, 33 a 36 ms en lugar de 6.5 ms.

## 0.1.26

Medido el 2026-12-20 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.25.
Lo que cambió concierne a un servidor con la interfaz para programas: un crate lo compila el propio
Rusterpret en un proceso propio, el cargador del análisis rechaza una ruta absoluta por su forma, y
el texto de una ejecución ya no se sustituye. Sin la interfaz una petición toma el camino de antes.
Se midieron las dos fases de `measure.py` que tocan el análisis detrás de la interfaz, `pages` por
turnos con la 0.1.25 tal como se instala desde crates.io e `interface` solo con la 0.1.26, y la
preparación de las dependencias detrás de la interfaz con ambos programas por turnos.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,610,600 bytes, la compilación del commit `611725d`, cuyo programa es el de `5d5ea17` |
| Comparado con | `rusterpret` 0.1.25 tal como se instala desde crates.io, 2,595,656 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada el 2026-12-20 de 21:32 a 21:45. La fase `pages` corrió con una carga de 2.9 a 3.5; cada ejecución de `interface` esperó una carga por debajo de 0.9, que alcanzaron las tres, la primera tras 95 s, y otros procesos usaron 0.06 a 0.10 procesadores durante ellas; los arranques con crates corrieron con una carga de 2.6 a 2.8 |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió sobre el commit `611725d`, desde un árbol de trabajo propio en el que no se editó
nada, y mientras corría el desarrollador no compiló ni probó nada. El benchmark y las fases
`written`, `older_written`, `reread`, `starts`, `pause`, `long`, `endurance`, `playground` e
`install` no se ejecutaron. La salida en bruto está en `research/2026-12-20-0.1.26/measurement/`.

### La misma llamada por cuatro vías en la 0.1.26

Tres ejecuciones de la fase `interface` solo con la 0.1.26: la misma página pedida 2,000 veces y
cambiada 200 veces por cada vía. La tabla de la 0.1.25 de abajo viene de su propia pasada, tres
horas y media antes, así que las dos no son una comparación por turnos.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.316 a 0.365 | 0.398 a 0.418 | 0.891 a 0.923 |
| API HTTP: run | `/small` | 8 | 2000 | 0.409 a 0.422 | 0.445 a 0.482 | 0.681 a 0.756 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.438 a 0.444 | 0.470 a 0.512 | 0.694 a 0.818 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.102 a 0.114 | 0.116 a 0.212 | 0.144 a 1.554 |
| Navegador: GET | `/large` | 196 | 2000 | 0.554 a 0.556 | 0.607 a 0.624 | 1.090 a 1.243 |
| API HTTP: run | `/large` | 196 | 2000 | 0.612 a 0.616 | 0.682 a 0.716 | 1.068 a 1.409 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.638 a 0.645 | 0.731 a 0.737 | 1.131 a 1.392 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.286 a 0.296 | 0.296 a 0.582 | 0.416 a 0.662 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.295 a 7.559 | 0.105 a 0.143 | 0.231 a 90.770 | 7.180 a 7.397 |
| API HTTP | `/small` | 7.758 a 9.047 | 0.500 a 0.670 | 0.675 a 1043.947 | 7.237 a 7.622 |
| MCP sobre HTTP | `/small` | 7.879 a 7.975 | 0.536 a 0.563 | 0.830 a 0.879 | 7.327 a 7.411 |
| MCP sobre la entrada estándar | `/small` | 7.030 a 7.106 | 0.114 a 0.130 | 23.166 a 37.976 | 6.905 a 6.973 |
| Navegador | `/large` | 37.405 a 37.878 | 0.221 a 0.227 | 0.291 a 0.955 | 37.172 a 37.662 |
| API HTTP | `/large` | 37.883 a 38.357 | 0.807 a 0.817 | 1.145 a 8.611 | 37.044 a 37.541 |
| MCP sobre HTTP | `/large` | 38.032 a 38.377 | 0.828 a 0.861 | 1.122 a 38.420 | 37.209 a 37.500 |
| MCP sobre la entrada estándar | `/large` | 37.151 a 37.576 | 0.238 a 0.240 | 0.356 a 83.018 | 36.861 a 37.308 |

Junto a la pasada de la 0.1.25, la petición después de guardar por la API HTTP tarda 7.237 a 7.622
ms para la página de 8 líneas donde esa pasada tenía 7.078 a 7.168 ms, y 37.044 a 37.541 ms para la
página de 196 líneas donde tenía 36.717 a 37.361 ms; la mediana más baja de cada vía es más alta en
0.16 a 0.65 ms. La página de la medición no incorpora ningún archivo, así que del código nuevo una
preparación no ejecuta nada más que lo que ejecutaba la 0.1.25; no se midió si la diferencia es el
programa o las horas entre las pasadas, y un guardado por la API HTTP tardó 1,044 ms en una
ejecución. Una comparación por turnos corresponde a la 0.1.27.

### Un proyecto con un crate detrás de la interfaz en la 0.1.26

La preparación de las dependencias tal como la registra el servidor, detrás de la interfaz, para un
proyecto que usa `strsim` 0.11.1 (1,311 líneas) y otro que usa `base64` 0.22.1 sin sus features por
defecto (6,967 líneas en 21 archivos, sus pruebas entre ellas), cada uno desde una fuente de
directorio, con `measurement/crates26.sh`: cinco arranques por programa y proyecto por turnos, cada
uno con la biblioteca estándar preparada y nada del proyecto compilado, y después del arranque tres
cambios de `Cargo.toml`, cada uno seguido de una petición. En la 0.1.25 el compilador real compila
el crate, en la 0.1.26 Rusterpret en un proceso propio. Milisegundos, el valor más bajo y el más
alto de cinco arranques y de quince cambios.

| Proyecto | Programa | Primer arranque | Después de un cambio de `Cargo.toml` |
| --- | --- | ---: | ---: |
| `strsim` | 0.1.25 | 237 a 266 | 98 a 103 |
| `strsim` | 0.1.26 | 246 a 257 | 98 a 432 |
| `base64` | 0.1.25 | 252 a 273 | 100 a 107 |
| `base64` | 0.1.26 | 264 a 288 | 100 a 163 |

Doce de los quince cambios con la 0.1.26 tardan 98 a 105 ms en cada proyecto; tres seguidos en un
arranque de cada proyecto tardan 135, 432 y 172 ms y 130, 163 y 133 ms. No se encontró qué perturbó
esos dos arranques; la 0.1.25 no tiene ningún arranque así entre sus diez. El primer arranque está
dentro de la dispersión de los cinco para `strsim` y 12 a 15 ms más alto en ambos extremos para
`base64`.

### Un crate que pregunta por `HOME` detrás de la interfaz en la 0.1.26

La medición de la 0.1.24, `research/2026-12-20-0.1.24/cascade.sh`: un crate de 1,311 líneas por
encima de uno que pregunta `option_env!("HOME")`, ocho arranques con la interfaz y ocho sin ella,
primero con la 0.1.25 tal como se instala y después con la 0.1.26. Una pasada.

| Programa | Modo | Primer arranque | Los siete arranques siguientes |
| --- | --- | ---: | ---: |
| 0.1.25 | con la interfaz | 273 | 195 a 416 |
| 0.1.25 | sin la interfaz, después de los arranques con ella | 268 | 99 a 103 |
| 0.1.26 | con la interfaz | 277 | 99 a 114 |
| 0.1.26 | sin la interfaz, después de los arranques con ella | 270 | 101 a 102 |

Con la 0.1.26 no se compila nada de nuevo después del primer arranque detrás de la interfaz.

### Memoria con 24 páginas en la 0.1.26

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión,
con la interfaz. La 0.1.25 acababa de preparar su biblioteca estándar en esa pasada, la biblioteca
de la 0.1.26 se había preparado antes, y por eso el proceso de análisis de la 0.1.25 empieza más
alto.

| Después de | 0.1.25, servidor | 0.1.26, servidor | 0.1.25, proceso de análisis | 0.1.26, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 51.2 MiB | 27.2 MiB |
| 24 páginas, primera preparación de cada una | 76.4 MiB | 76.4 MiB | 115.4 MiB | 127.0 MiB |
| la primera edición de cada página | 82.5 MiB | 82.5 MiB | 133.4 MiB | 133.0 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 137.4 MiB | 133.8 MiB |

## 0.1.25

Medido el 2026-12-20 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.24.
Lo que cambió concierne solo a un servidor con la interfaz para programas: el cargador del análisis
responde a un archivo rechazado con un texto fuente, el proceso de análisis trabaja en una carpeta
vacía de la caché, que comprueba antes de cada preparación, y el lugar de un diagnóstico se forma a
partir de su nombre. Sin la interfaz una petición toma el camino de antes. Por eso solo se
ejecutaron las dos fases de `measure.py` que tocan el análisis detrás de la interfaz: `pages`, por
turnos con la 0.1.24 tal como se instala desde crates.io, e `interface`, solo con la 0.1.25, como
para la 0.1.24.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,595,336 bytes, la compilación del commit `55f4e1f`, cuyo programa es el de `60769f1` |
| Comparado con | `rusterpret` 0.1.24 tal como se instala desde crates.io, 2,592,232 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-20 de 18:05 a 18:14. La fase `pages` no espera nada y corrió con una carga de 5.8 a 6.4, mientras otros agentes compilaban en la máquina; cada ejecución de `interface` esperó una carga por debajo de 0.9, que alcanzaron las tres, la primera tras 260 s, y otros procesos usaron 0.11 a 0.17 procesadores durante ellas |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `55f4e1f`, desde un árbol de
trabajo propio en el que no se editó nada, y mientras corría el desarrollador no compiló ni probó
nada. El benchmark y las fases `written`, `older_written`, `reread`, `starts`, `pause`, `long`,
`endurance`, `playground` e `install` no se ejecutaron: ninguna de ellas alcanza el código que
cambió salvo a través del análisis detrás de la interfaz, que mide `interface`. La salida en bruto
está en `research/2026-12-20-0.1.25/measurement/`.

### La misma llamada por cuatro vías en la 0.1.25

Tres ejecuciones de la fase `interface` solo con la 0.1.25: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino. La tabla de la 0.1.24 de abajo viene de su propia pasada, tres
horas antes, así que las dos no son una comparación por turnos.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.319 a 0.366 | 0.369 a 0.405 | 0.694 a 0.875 |
| API HTTP: run | `/small` | 8 | 2000 | 0.383 a 0.421 | 0.414 a 0.477 | 0.690 a 0.738 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.437 a 0.446 | 0.470 a 0.530 | 0.684 a 0.872 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.115 a 0.119 | 0.193 a 0.207 | 0.253 a 0.268 |
| Navegador: GET | `/large` | 196 | 2000 | 0.559 a 0.570 | 0.602 a 0.637 | 1.093 a 1.217 |
| API HTTP: run | `/large` | 196 | 2000 | 0.616 a 0.620 | 0.706 a 0.725 | 1.155 a 1.366 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.641 a 0.646 | 0.730 a 0.752 | 1.161 a 1.300 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.290 a 0.301 | 0.562 a 0.651 | 0.647 a 0.740 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.090 a 7.340 | 0.097 a 0.141 | 72.076 a 241.385 | 6.983 a 7.194 |
| API HTTP | `/small` | 7.563 a 7.711 | 0.477 a 0.543 | 0.701 a 120.320 | 7.078 a 7.168 |
| MCP sobre HTTP | `/small` | 7.711 a 7.767 | 0.532 a 0.574 | 83.293 a 141.677 | 7.147 a 7.196 |
| MCP sobre la entrada estándar | `/small` | 6.832 a 6.929 | 0.116 a 0.129 | 0.274 a 20.120 | 6.697 a 6.778 |
| Navegador | `/large` | 37.003 a 38.072 | 0.224 a 0.227 | 0.288 a 0.923 | 36.791 a 37.858 |
| API HTTP | `/large` | 37.564 a 38.215 | 0.810 a 0.821 | 1.090 a 1.105 | 36.717 a 37.361 |
| MCP sobre HTTP | `/large` | 37.390 a 37.953 | 0.852 a 0.861 | 1.154 a 288.413 | 36.555 a 37.157 |
| MCP sobre la entrada estándar | `/large` | 36.499 a 36.660 | 0.236 a 0.262 | 0.375 a 0.895 | 36.230 a 36.432 |

Junto a la pasada de la 0.1.24, la petición después de guardar la página de 8 líneas por la API HTTP
tarda 7.078 a 7.168 ms donde esa pasada tenía 7.005 a 7.103 ms, y la de la página de 196 líneas
36.717 a 37.361 ms donde tenía 36.090 a 36.628 ms; por la entrada estándar 36.230 a 36.432 ms donde
tenía 37.389 a 39.914 ms. El trabajo nuevo de una preparación es un cambio de carpeta y una mirada a
una carpeta vacía. No se midió si las diferencias vienen de ello o de las horas entre las pasadas;
una comparación por turnos corresponde a la 0.1.27.

### Memoria con 24 páginas en la 0.1.25

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión,
con la interfaz. La 0.1.24 acababa de preparar su biblioteca estándar en esa pasada, la biblioteca
de la 0.1.25 se había preparado antes, y por eso el proceso de análisis de la 0.1.24 empieza más
alto.

| Después de | 0.1.24, servidor | 0.1.25, servidor | 0.1.24, proceso de análisis | 0.1.25, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 51.0 MiB | 27.2 MiB |
| 24 páginas, primera preparación de cada una | 76.4 MiB | 76.4 MiB | 126.2 MiB | 125.1 MiB |
| la primera edición de cada página | 82.5 MiB | 82.5 MiB | 130.6 MiB | 130.2 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 134.4 MiB | 136.3 MiB |

## 0.1.24

Medido el 2026-12-20 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.23.
Lo que cambió concierne a un servidor con la interfaz para programas: allí el análisis escribe un
marcador para un lugar fuera de la carpeta servida, un crate se compila con otros argumentos y un
entorno vaciado en una carpeta de cargo propia, y el texto de un diagnóstico pasa por la sustitución
de rutas. Sin la interfaz una petición toma el camino de antes. La 0.1.24 se compara con la 0.1.23
tal como se instala desde crates.io, por turnos en el benchmark y en las fases `pause` y `pages`,
donde `measure.py` ejecuta ambos programas, y en el arranque de un proyecto cuyo crate se compila de
nuevo, con `cascade.sh`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,592,016 bytes, la compilación del commit `d25421b` |
| Comparado con | `rusterpret` 0.1.23 tal como se instala desde crates.io, 2,528,664 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-20 de 13:56 a 14:49, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario ocupó un procesador todo el tiempo. Las 30 esperas alcanzaron el umbral, la más larga tras 100 segundos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `d25421b`, desde un árbol de
trabajo propio en el que no se editó nada, y mientras corría el desarrollador no compiló ni probó
nada; los commits posteriores solo cambian documentos y registros. Cada tabla da el valor más bajo y
el más alto de tres ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la
tabla de la preparación única, con un valor por ejecución, la tabla de la fase `pause`, con 15
arranques por línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas
se sacaron de la caché de páginas antes de cada ejecución del benchmark. Las fases `written`,
`older_written`, `reread`, `starts`, `long` y `endurance` no se ejecutaron. Una primera pasada se
detuvo antes de su primera ejecución: el programa nuevo aún llevaba el número 0.1.23 y habría
compartido la carpeta de caché del anterior. La salida en bruto está en
`research/2026-12-20-0.1.24/measurement/`.

### Peticiones en la 0.1.24

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.23 y tres contra la 0.1.24,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, igual
para los dos programas. El benchmark sirve sin la interfaz. Donde los dos programas quedan separados
más allá de la dispersión de sus ejecuciones, el registro de cambios de la 0.1.24 nombra la línea.

| Medición | Muestras por ejecución | Mediana 0.1.23 | 0.1.23 p95 | Mediana 0.1.24 | 0.1.24 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 7.067 a 7.558 | 9.100 a 10.398 | 6.924 a 7.322 | 7.508 a 10.134 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 36.240 a 37.085 | 47.019 a 47.647 | 37.057 a 37.984 | 49.461 a 54.439 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.164 a 0.203 | 0.219 a 0.248 | 0.153 a 0.203 | 0.199 a 0.227 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.550 a 6.671 | 7.469 a 9.024 | 6.484 a 6.771 | 7.266 a 9.486 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.297 a 8.370 | 9.342 a 11.745 | 8.238 a 8.431 | 9.280 a 11.298 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.459 a 10.558 | 11.444 a 15.438 | 10.365 a 10.398 | 10.948 a 14.947 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.644 a 38.472 | 47.430 a 50.482 | 37.075 a 39.309 | 47.396 a 49.829 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.547 a 25.725 | 27.482 a 34.886 | 25.556 a 25.616 | 30.211 a 34.776 |
| Petición `fib(27)`, interpretada | 30 | 31.796 a 32.547 | 33.456 a 44.873 | 31.268 a 31.491 | 32.176 a 32.566 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.559 a 0.620 | 0.572 a 0.653 | 0.586 a 0.615 | 0.595 a 0.624 |
| Petición detenida por el límite de pasos | 10 | 490.649 a 497.616 | 501.025 a 504.651 | 483.336 a 484.534 | 489.046 a 494.029 |

| Medición | Muestras por ejecución | Mediana 0.1.23 | 0.1.23 p95 | Mediana 0.1.24 | 0.1.24 p95 | Más alto 0.1.24 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.987 a 67.096 | 68.051 a 89.322 | 66.954 a 67.092 | 67.544 a 77.927 | 89.441 a 111.697 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.390 a 0.422 | 0.484 a 0.646 | 0.402 a 0.417 | 0.492 a 0.751 | 0.928 a 1.023 |
| Lista leída del almacén | 300 | 0.366 a 0.391 | 0.390 a 0.668 | 0.365 a 0.389 | 0.419 a 0.459 | 0.680 a 1.781 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.23 | Más bajo y más alto 0.1.23 | Mediana 0.1.24 | Más bajo y más alto 0.1.24 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.3 | 35.0 a 863.1 | 36.3 | 35.0 a 53.2 |
| 0.2 segundos | 27.4 | 25.6 a 40.4 | 27.2 | 25.8 a 43.3 |
| 0.5 segundos | 27.2 | 25.5 a 39.7 | 27.2 | 25.9 a 30.1 |
| 1.0 segundos | 27.4 | 26.1 a 42.1 | 27.8 | 26.6 a 42.1 |

### Páginas normales en la 0.1.24

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.23 | Pasos por petición, 0.1.24 | Mediana 0.1.23 | Mediana 0.1.24 | 0.1.24 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.144 a 0.178 | 0.157 a 0.178 | 0.187 a 0.229 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.210 a 0.224 | 0.215 a 0.246 | 0.324 a 0.341 | 0.34 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.322 a 0.370 | 0.311 a 0.352 | 0.378 a 0.539 | 0.59 a 0.60 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.384 a 0.417 | 0.365 a 0.378 | 0.630 a 0.637 | 1.38 a 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 a 0.380 | 0.372 a 0.405 | 0.476 a 0.639 | 1.68 a 1.73 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.446 a 0.458 | 0.437 a 0.452 | 0.763 a 0.775 | 1.91 a 1.98 |
| `system.rs` | 101 | 39664 a 39887 | 39771 a 39911 | 0.479 a 0.491 | 0.472 a 0.518 | 0.515 a 0.838 | 1.31 a 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 a 0.839 | 0.788 a 0.817 | 0.861 a 0.947 | 4.75 a 4.78 |
| `collections.rs` | 127 | 130905 | 130905 | 1.024 a 1.040 | 0.987 a 1.007 | 1.052 a 1.141 | 5.52 a 5.95 |
| `math.rs` | 189 | 392548 | 392548 | 3.221 a 3.346 | 3.117 a 3.214 | 3.253 a 4.340 | 26.78 a 27.07 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.646 a 8.713 | 8.373 a 8.431 | 9.610 a 9.755 | 83.35 a 91.26 |

### La misma llamada por cuatro vías en la 0.1.24

Tres ejecuciones de la fase `interface` solo con la 0.1.24: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.309 a 0.362 | 0.378 a 0.403 | 0.660 a 0.805 |
| API HTTP: run | `/small` | 8 | 2000 | 0.383 a 0.411 | 0.415 a 0.437 | 0.583 a 0.737 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.404 a 0.432 | 0.434 a 0.462 | 0.742 a 1.054 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.101 a 0.116 | 0.109 a 0.123 | 0.156 a 0.247 |
| Navegador: GET | `/large` | 196 | 2000 | 0.556 a 0.629 | 0.584 a 0.667 | 1.083 a 1.141 |
| API HTTP: run | `/large` | 196 | 2000 | 0.608 a 0.630 | 0.649 a 0.689 | 1.030 a 1.682 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.560 a 0.634 | 0.621 a 0.708 | 1.110 a 1.284 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.286 a 0.295 | 0.306 a 0.556 | 0.371 a 0.705 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.035 a 7.218 | 0.089 a 0.134 | 0.213 a 24.511 | 6.919 a 7.082 |
| API HTTP | `/small` | 7.455 a 7.606 | 0.443 a 0.508 | 0.662 a 53.714 | 7.005 a 7.103 |
| MCP sobre HTTP | `/small` | 7.435 a 7.744 | 0.480 a 0.547 | 0.662 a 0.902 | 6.968 a 7.168 |
| MCP sobre la entrada estándar | `/small` | 6.774 a 6.889 | 0.118 a 0.134 | 18.439 a 23.521 | 6.641 a 6.768 |
| Navegador | `/large` | 36.349 a 37.457 | 0.165 a 0.184 | 0.311 a 0.549 | 36.154 a 37.225 |
| API HTTP | `/large` | 36.696 a 37.407 | 0.658 a 0.807 | 0.945 a 1.023 | 36.090 a 36.628 |
| MCP sobre HTTP | `/large` | 36.735 a 37.781 | 0.692 a 0.842 | 1.014 a 1.058 | 36.057 a 36.963 |
| MCP sobre la entrada estándar | `/large` | 37.645 a 40.130 | 0.229 a 0.236 | 0.351 a 0.462 | 37.389 a 39.914 |

### El playground en la 0.1.24

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.217 a 8.752 | 8.934 a 9.221 | 9.016 a 9.825 |
| La primera vista previa de una sesión, que prepara su página | 15 | 73.202 a 73.706 | 75.519 a 81.256 | 76.858 a 91.931 |
| Una vista previa sin cambios | 2000 | 0.411 a 0.510 | 0.484 a 0.527 | 0.939 a 1.077 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.811 a 25.771 | 26.663 a 32.535 | 35.236 a 36.987 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.590 a 11.265 | 11.335 a 11.821 | 11.577 a 16.007 |
| La primera vista previa tras un reinicio | 15 | 71.781 a 74.179 | 79.472 a 87.807 | 84.153 a 89.834 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.362 a 0.382 | 0.448 a 0.534 | 0.923 a 1.088 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.471 a 23.605 | 26.340 a 27.828 | 34.660 a 36.387 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.8 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 97.2 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.9 a 130.0 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.2 a 145.3 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.24

El proyecto del primer crate, `strsim` 0.11.1 desde una fuente de directorio: la fase `crates` de la
pasada, con la 0.1.24 sola y sin la interfaz. La misma tabla de la 0.1.23 se midió en su propia
pasada y está en su sección; las dos no corrieron por turnos.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 373.10 a 407.51 | 373.10 a 407.51 | 373.10 a 407.51 |
| De él, la preparación de las dependencias, según el registro | 1 | 363.00 a 398.00 | 363.00 a 398.00 | 363.00 a 398.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 117.86 a 128.58 | 125.05 a 128.71 | 125.05 a 128.71 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 108.00 a 112.00 | 110.00 a 113.00 | 110.00 a 113.00 |
| Una petición sin cambios | 2000 | 0.40 a 0.46 | 0.57 a 0.60 | 39.10 a 40.19 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.46 a 7.65 | 8.34 a 10.16 | 11.77 a 38.61 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 115.34 a 117.09 | 121.67 a 131.93 | 124.60 a 157.60 |

### Una instalación nueva en Linux en la 0.1.24

Una instalación nueva del checkout en `d25421b`, tres ejecuciones: rustup, la toolchain, `cargo
install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.6 s | 0.6 s | 0.7 s |
| La toolchain, descargada e instalada | 23.4 s | 18.4 s | 23.8 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 14.3 s | 14.2 s | 14.2 s |
| Tamaño del comando instalado | 2,596,632 bytes | 2,596,536 bytes | 2,596,584 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 18.55 s | 14.84 s | 18.34 s |
| De él, la preparación de la biblioteca estándar | 18.53 s | 14.83 s | 18.33 s |
| Tamaño de la carpeta de caché después | 105,976,707 bytes | 105,976,770 bytes | 105,976,871 bytes |
| Primera petición tras el primer arranque, `/calculator` | 113.22 ms | 124.06 ms | 125.68 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 31.19 a 31.87 | 32.75 a 40.54 | 50.11 a 52.09 | 52.00 a 56.88 |
| Petición sin cambios de la página preparada | 2000 | 0.289 a 0.294 | 0.357 a 0.360 | 0.449 a 0.504 | 0.506 a 0.641 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.042 a 6.154 | 7.038 a 7.698 | 22.502 a 22.710 | 23.299 a 24.002 |
| El guardado en sí | 200 | 0.076 a 0.078 | 5.201 a 15.590 | 0.077 a 0.081 | 0.157 a 0.246 |
| Desde antes del guardado hasta la respuesta | 200 | 6.168 a 6.256 | 11.935 a 22.185 | 22.623 a 22.827 | 23.405 a 24.278 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 93.2 a 93.3 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 160.6 a 162.4 MiB |  |

### Memoria con 24 páginas en la 0.1.24

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.23, servidor | 0.1.24, servidor | 0.1.23, proceso de análisis | 0.1.24, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.1 MiB | 27.0 MiB |
| 24 páginas, primera preparación de cada una | 76.4 MiB | 76.4 MiB | 123.4 MiB | 126.2 MiB |
| la primera edición de cada página | 82.5 MiB | 82.5 MiB | 133.8 MiB | 132.7 MiB |
| la segunda edición de cada página | 82.8 MiB | 82.7 MiB | 138.2 MiB | 135.4 MiB |

### Un crate compilado de nuevo detrás de la interfaz en la 0.1.24

Una página que usa un crate de 1,311 líneas, el código fuente de `strsim` 0.11.1 con una función
más, que depende de un crate de tres líneas que pregunta `option_env!("HOME")`, ambos en una fuente
de directorio debajo del cargo home, con `research/2026-12-20-0.1.24/cascade.sh`: ocho arranques del
servidor con la interfaz y después ocho sin ella, cada uno con la biblioteca estándar preparada,
primero con la 0.1.23 tal como se instala y después con la 0.1.24. El tiempo es el que el servidor
imprime para la preparación de las dependencias, en milisegundos. El primer arranque de un programa
compila los dos crates. Después, la 0.1.24 con la interfaz compila ambos de nuevo en cada arranque:
el compilador de un crate ya no recibe `HOME`, cargo lo tiene y da el crate por desactualizado, y
con él el crate de encima. Sin la interfaz, y con la 0.1.23 en ambos modos, no se compila nada de
nuevo. La 0.1.23 tiene una sola carpeta de cargo para ambos modos, así que su primer arranque sin la
interfaz no compila nada; la 0.1.24 tiene una por modo y allí compila los crates una vez más. Una
pasada, después de que terminara la pasada de `measure.py`; `cascade.txt` y `cascade-0.1.23.txt`
contienen cada arranque.

| Programa | Modo | Primer arranque | Los siete arranques siguientes |
| --- | --- | ---: | ---: |
| 0.1.23 | con la interfaz | 268 | 99 a 103 |
| 0.1.23 | sin la interfaz, después de los arranques con ella | 101 | 100 a 103 |
| 0.1.24 | con la interfaz | 267 | 197 a 213 |
| 0.1.24 | sin la interfaz, después de los arranques con ella | 279 | 100 a 108 |

## 0.1.23

Medido el 2026-12-19 en la máquina Linux descrita en la 0.0.3, con la misma toolchain que la 0.1.22.
Lo que cambió concierne a una petición que falla: cada función de una página y de una biblioteca
local lleva el lugar de cada una de sus instrucciones, cada llamada anota dónde se hizo, y una
petición que falla construye el miembro `error` con su cadena de llamadas. Una petición que responde
toma el camino de antes, con un almacenamiento más por llamada. La 0.1.23 se compara con la 0.1.22
tal como se instala desde crates.io, por turnos en el benchmark y en las fases `pause` y `pages`,
donde `measure.py` ejecuta ambos programas, y por turnos sobre páginas que fallan en cada petición,
con `errors.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,528,600 bytes, la compilación del commit `873a999` |
| Comparado con | `rusterpret` 0.1.22 tal como se instala desde crates.io, 2,471,544 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-19 de 14:25 a 15:19, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario ocupó un procesador todo el tiempo. Las 30 esperas alcanzaron el umbral, la más larga tras 125 segundos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `873a999`, desde un árbol de
trabajo propio en el que no se editó nada, y mientras corría el desarrollador no compiló ni probó
nada; los commits posteriores solo cambian documentos. Cada tabla da el valor más bajo y el más alto
de tres ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la
preparación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por
línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas se sacaron de
la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `older_written`,
`reread`, `starts`, `long` y `endurance` no se ejecutaron. Una primera pasada, empezada sobre
`a07c2e6`, se detuvo y se desechó, porque el desarrollador compiló y ejecutó pruebas mientras medía.
Dos pasadas sobre `c2b8dc0` mostraron que la primera petición después de un cambio de una página
tardaba 2.6 ms más que con la 0.1.22; la causa se corrigió en `873a999`
(`research/2026-12-19-0.1.23/regression/`), y esta pasada corrió después. La salida en bruto está en
`research/2026-12-19-0.1.23/measurement/`.

### Peticiones en la 0.1.23

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.22 y tres contra la 0.1.23,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, igual
para los dos programas. Donde los dos programas quedan separados más allá de la dispersión de sus
ejecuciones, el registro de cambios de la 0.1.23 nombra la línea. Una línea muestra dos niveles que
no siguen al programa: una petición sin cambios de la página de 7 líneas tardó 0.145 a 0.147 ms con
la 0.1.22 y 0.158 a 0.193 ms con la 0.1.23 en esta pasada, y 0.190 a 0.196 ms con la 0.1.22 y 0.153
a 0.184 ms con la compilación de `c2b8dc0` en la pasada anterior, cuyo camino de una petición es el
mismo código. De las doce ejecuciones, cinco están en 0.145 a 0.158 ms y siete en 0.168 a 0.196 ms,
tres y cuatro de cada programa. La causa no se determinó.

| Medición | Muestras por ejecución | Mediana 0.1.22 | 0.1.22 p95 | Mediana 0.1.23 | 0.1.23 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 7.175 a 7.690 | 10.560 a 11.276 | 6.810 a 7.408 | 7.296 a 8.456 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 37.014 a 37.836 | 50.316 a 53.452 | 35.768 a 37.626 | 50.954 a 51.810 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.145 a 0.147 | 0.169 a 0.191 | 0.158 a 0.193 | 0.224 a 0.240 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.443 a 6.688 | 7.274 a 8.781 | 6.520 a 6.650 | 7.609 a 9.921 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.123 a 8.329 | 9.396 a 11.698 | 8.164 a 8.415 | 9.431 a 10.041 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.235 a 10.362 | 11.800 a 14.935 | 10.303 a 10.418 | 11.618 a 15.177 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 37.486 a 39.033 | 47.536 a 49.130 | 36.375 a 36.724 | 42.316 a 46.191 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.403 a 25.825 | 28.685 a 34.692 | 25.561 a 25.768 | 29.618 a 37.383 |
| Petición `fib(27)`, interpretada | 30 | 33.129 a 34.294 | 34.379 a 35.507 | 31.855 a 32.231 | 32.933 a 45.046 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.535 a 0.559 | 0.544 a 0.566 | 0.542 a 0.552 | 0.549 a 0.560 |
| Petición detenida por el límite de pasos | 10 | 517.060 a 524.407 | 524.324 a 530.158 | 488.835 a 491.382 | 500.124 a 516.479 |

| Medición | Muestras por ejecución | Mediana 0.1.22 | 0.1.22 p95 | Mediana 0.1.23 | 0.1.23 p95 | Más alto 0.1.23 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.998 a 67.074 | 67.500 a 68.194 | 67.044 a 67.140 | 68.288 a 101.954 | 78.652 a 200.877 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.401 a 0.417 | 0.486 a 0.704 | 0.389 a 0.418 | 0.496 a 0.695 | 0.954 a 1.320 |
| Lista leída del almacén | 300 | 0.375 a 0.382 | 0.411 a 0.672 | 0.361 a 0.386 | 0.425 a 0.673 | 0.684 a 0.764 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.22 | Más bajo y más alto 0.1.22 | Mediana 0.1.23 | Más bajo y más alto 0.1.23 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.7 | 35.6 a 898.1 | 37.1 | 35.2 a 60.6 |
| 0.2 segundos | 31.4 | 25.8 a 43.7 | 27.5 | 25.8 a 42.0 |
| 0.5 segundos | 27.9 | 26.0 a 41.3 | 27.5 | 26.0 a 42.4 |
| 1.0 segundos | 28.3 | 26.2 a 42.3 | 27.5 | 26.4 a 43.4 |

### Páginas normales en la 0.1.23

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.22 | Pasos por petición, 0.1.23 | Mediana 0.1.22 | Mediana 0.1.23 | 0.1.23 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.176 a 0.196 | 0.146 a 0.197 | 0.176 a 0.257 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.214 a 0.253 | 0.240 a 0.258 | 0.289 a 0.336 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.329 a 0.340 | 0.335 a 0.355 | 0.359 a 0.564 | 0.51 a 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 a 0.382 | 0.369 a 0.403 | 0.478 a 0.633 | 1.29 a 1.34 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.365 a 0.415 | 0.354 a 0.417 | 0.534 a 0.627 | 1.63 a 1.68 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.458 a 0.493 | 0.437 a 0.441 | 0.529 a 0.763 | 1.86 a 1.93 |
| `system.rs` | 101 | 39664 a 39887 | 39664 a 39834 | 0.487 a 0.526 | 0.474 a 0.562 | 0.595 a 0.840 | 1.30 a 1.37 |
| `details.rs` | 212 | 83337 | 83337 | 0.819 a 0.859 | 0.795 a 0.840 | 0.820 a 0.939 | 4.56 a 4.67 |
| `collections.rs` | 127 | 130905 | 130905 | 1.054 a 1.101 | 1.012 a 1.026 | 1.063 a 1.201 | 5.34 a 5.53 |
| `math.rs` | 189 | 392548 | 392548 | 3.374 a 3.404 | 3.115 a 3.198 | 3.231 a 3.842 | 25.87 a 26.17 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.911 a 9.426 | 8.305 a 8.394 | 9.399 a 9.557 | 82.91 a 88.84 |

### La misma llamada por cuatro vías en la 0.1.23

Tres ejecuciones de la fase `interface` solo con la 0.1.23: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.363 a 0.400 | 0.389 a 0.504 | 0.668 a 0.869 |
| API HTTP: run | `/small` | 8 | 2000 | 0.375 a 0.414 | 0.438 a 0.448 | 0.617 a 0.951 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.390 a 0.435 | 0.449 a 0.492 | 0.598 a 0.656 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.116 a 0.119 | 0.124 a 0.214 | 0.193 a 0.279 |
| Navegador: GET | `/large` | 196 | 2000 | 0.554 a 0.619 | 0.589 a 0.899 | 1.014 a 1.219 |
| API HTTP: run | `/large` | 196 | 2000 | 0.569 a 0.609 | 0.660 a 0.684 | 1.039 a 1.122 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.631 a 0.638 | 0.701 a 0.781 | 1.212 a 1.378 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.285 a 0.302 | 0.541 a 0.548 | 0.635 a 0.654 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.124 a 7.288 | 0.121 a 0.136 | 0.218 a 37.779 | 6.992 a 7.149 |
| API HTTP | `/small` | 7.449 a 7.639 | 0.393 a 0.530 | 0.825 a 63.214 | 7.043 a 7.117 |
| MCP sobre HTTP | `/small` | 7.535 a 7.765 | 0.407 a 0.556 | 0.710 a 64.288 | 7.089 a 7.216 |
| MCP sobre la entrada estándar | `/small` | 6.825 a 6.987 | 0.117 a 0.137 | 18.174 a 35.742 | 6.686 a 6.841 |
| Navegador | `/large` | 36.882 a 37.354 | 0.187 a 0.212 | 0.430 a 0.443 | 36.685 a 37.137 |
| API HTTP | `/large` | 37.236 a 37.497 | 0.759 a 0.792 | 1.021 a 1.063 | 36.424 a 36.673 |
| MCP sobre HTTP | `/large` | 37.096 a 37.680 | 0.816 a 0.828 | 1.013 a 189.366 | 36.294 a 36.918 |
| MCP sobre la entrada estándar | `/large` | 40.460 a 40.955 | 0.237 a 0.313 | 0.384 a 4.601 | 40.213 a 40.735 |

### El playground en la 0.1.23

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.142 a 8.603 | 8.879 a 9.275 | 9.168 a 10.337 |
| La primera vista previa de una sesión, que prepara su página | 15 | 72.127 a 72.607 | 75.405 a 76.410 | 76.373 a 89.161 |
| Una vista previa sin cambios | 2000 | 0.511 a 0.590 | 0.530 a 0.773 | 1.083 a 1.243 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 24.302 a 24.485 | 27.815 a 33.815 | 35.303 a 43.314 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.815 a 11.189 | 11.826 a 11.966 | 11.979 a 12.518 |
| La primera vista previa tras un reinicio | 15 | 70.851 a 72.585 | 72.543 a 85.809 | 72.552 a 86.312 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.374 a 0.389 | 0.448 a 0.462 | 0.863 a 1.019 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.314 a 23.693 | 26.668 a 30.857 | 32.359 a 35.304 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.8 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 97.1 a 97.2 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.9 a 130.0 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.9 a 145.1 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 a 29.6 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.23

El proyecto del primer crate, `strsim` 0.11.1 desde una fuente de directorio: la fase `crates` de la
pasada, con la 0.1.23 sola. La misma tabla de la 0.1.22 se midió en su propia pasada y está más
arriba; esta vez las dos no corrieron por turnos.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 391.69 a 448.32 | 391.69 a 448.32 | 391.69 a 448.32 |
| De él, la preparación de las dependencias, según el registro | 1 | 383.00 a 439.00 | 383.00 a 439.00 | 383.00 a 439.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 114.85 a 125.31 | 116.30 a 127.26 | 116.30 a 127.26 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 106.00 a 108.00 | 107.00 a 108.00 | 107.00 a 108.00 |
| Una petición sin cambios | 2000 | 0.39 a 0.41 | 0.49 a 0.53 | 39.04 a 39.46 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.46 a 7.59 | 7.94 a 8.52 | 10.57 a 35.36 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 114.94 a 115.69 | 117.57 a 122.29 | 122.44 a 139.87 |

### Una instalación nueva en Linux en la 0.1.23

Una instalación nueva del checkout en `873a999`, tres ejecuciones: rustup, la toolchain, `cargo
install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.7 s | 0.8 s | 0.7 s |
| La toolchain, descargada e instalada | 22.1 s | 20.4 s | 23.6 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 14.4 s | 14.1 s | 14.5 s |
| Tamaño del comando instalado | 2,532,928 bytes | 2,532,880 bytes | 2,533,016 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 18.16 s | 14.84 s | 19.23 s |
| De él, la preparación de la biblioteca estándar | 18.15 s | 14.82 s | 19.21 s |
| Tamaño de la carpeta de caché después | 105,969,160 bytes | 105,969,209 bytes | 105,969,259 bytes |
| Primera petición tras el primer arranque, `/calculator` | 127.20 ms | 122.24 ms | 116.16 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 31.12 a 31.28 | 33.71 a 40.67 | 51.00 a 51.79 | 58.67 a 61.65 |
| Petición sin cambios de la página preparada | 2000 | 0.290 a 0.297 | 0.359 a 0.393 | 0.373 a 0.495 | 0.499 a 0.549 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 5.990 a 6.253 | 6.658 a 7.301 | 22.735 a 23.389 | 24.411 a 31.303 |
| El guardado en sí | 200 | 0.075 a 0.086 | 0.135 a 3.618 | 0.144 a 0.153 | 0.198 a 0.245 |
| Desde antes del guardado hasta la respuesta | 200 | 6.101 a 6.343 | 6.964 a 11.959 | 22.895 a 23.504 | 24.500 a 31.429 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 6 ms | 9 a 10 ms |
| Memoria residente del servidor tras la ejecución | 1 | 93.2 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 161.0 a 161.7 MiB |  |

### Memoria con 24 páginas en la 0.1.23

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.22, servidor | 0.1.23, servidor | 0.1.22, proceso de análisis | 0.1.23, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.4 MiB | 119.6 MiB | 126.1 MiB |
| la primera edición de cada página | 82.1 MiB | 82.5 MiB | 133.5 MiB | 134.9 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.8 MiB | 134.1 MiB | 135.0 MiB |

### Una petición que falla en la 0.1.23

Páginas que fallan en cada petición junto a una que responde, cada una pedida por la vía del
navegador y por la API HTTP, la 0.1.22 tal como se instala y la 0.1.23 por turnos, tres pasadas con
`research/2026-12-19-0.1.23/errors.py`: 2,000 llamadas de una página por pasada, 200 de la última.
`fine` responde. `short` se desborda en una función que `run` llama. `chained` se desborda bajo 100
llamadas anidadas. `deep` se llama a sí misma hasta el límite de 1,000 llamadas. La tabla da el
valor más bajo y el más alto de las tres pasadas; los bytes son los de la respuesta entera, que por
la API HTTP contiene el miembro `error` en la 0.1.23.

Estas tres pasadas corrieron mientras otro agente compilaba en la máquina, con una carga media de
10.5 a 12.9; corrieron una vez y no son una medición de una máquina tranquila.

| Página | Vía | Estado | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 mediana | 0.1.23 mediana | 0.1.23 p95 | Peticiones por segundo, 0.1.22 | Peticiones por segundo, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Navegador: GET | 200 | 1 | 1 | 0.293 a 0.343 | 0.340 a 0.342 | 0.358 a 0.360 | 2282 a 3251 | 2666 a 2862 |
| `fine` | API HTTP: run | 200 | 314 | 314 | 0.302 a 0.364 | 0.304 a 0.363 | 0.371 a 0.378 | 2686 a 3172 | 2682 a 3066 |
| `short` | Navegador: GET | 500 | 93 | 93 | 0.354 a 0.409 | 0.349 a 0.420 | 0.437 a 0.525 | 2397 a 2717 | 2340 a 2630 |
| `short` | API HTTP: run | 500 | 496 | 873 | 0.372 a 0.431 | 0.444 a 0.501 | 0.459 a 0.563 | 2262 a 2452 | 1617 a 2249 |
| `chained` | Navegador: GET | 500 | 94 | 94 | 0.409 a 0.486 | 0.390 a 0.503 | 0.468 a 0.565 | 1912 a 2393 | 1555 a 2401 |
| `chained` | API HTTP: run | 500 | 501 | 2697 | 0.434 a 0.503 | 0.435 a 0.552 | 0.502 a 0.612 | 1583 a 2321 | 1432 a 2182 |
| `deep` | Navegador: GET | 500 | 70 | 70 | 0.319 a 0.379 | 0.325 a 0.371 | 0.344 a 0.528 | 2588 a 3041 | 2471 a 2982 |
| `deep` | API HTTP: run | 500 | 388 | 2468 | 0.334 a 0.397 | 0.358 a 0.461 | 0.370 a 0.501 | 2003 a 2471 | 2154 a 2730 |

Las tres pasadas se repitieron el mismo día después de la publicación, con la 0.1.22 tal como se
instala y la compilación de release de la 0.1.23 del checkout, mientras no corría nada más de este
proyecto y un proceso de otro usuario ocupaba un núcleo, con una carga media de 1.9 a 2.3
(`research/2026-12-19-0.1.23/measurement/errors-quiet.tsv`). Esta es la medición de esta sección; la
tabla de arriba se queda como corrió.

| Página | Vía | Estado | Bytes, 0.1.22 | Bytes, 0.1.23 | 0.1.22 mediana | 0.1.23 mediana | 0.1.23 p95 | Peticiones por segundo, 0.1.22 | Peticiones por segundo, 0.1.23 |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fine` | Navegador: GET | 200 | 1 | 1 | 0.290 a 0.344 | 0.344 a 0.345 | 0.361 a 0.363 | 2836 a 3317 | 2823 a 2831 |
| `fine` | API HTTP: run | 200 | 314 | 314 | 0.304 a 0.366 | 0.366 a 0.367 | 0.377 a 0.393 | 2671 a 3095 | 2638 a 2667 |
| `short` | Navegador: GET | 500 | 93 | 93 | 0.410 a 0.442 | 0.417 a 0.422 | 0.437 a 0.444 | 2196 a 2392 | 2326 a 2335 |
| `short` | API HTTP: run | 500 | 496 | 873 | 0.432 a 0.439 | 0.446 a 0.447 | 0.458 a 0.468 | 2228 a 2273 | 2185 a 2195 |
| `chained` | Navegador: GET | 500 | 94 | 94 | 0.409 a 0.425 | 0.444 a 0.452 | 0.468 a 0.485 | 2315 a 2491 | 2173 a 2268 |
| `chained` | API HTTP: run | 500 | 501 | 2697 | 0.382 a 0.448 | 0.422 a 0.491 | 0.500 a 0.509 | 2184 a 2445 | 2046 a 2223 |
| `deep` | Navegador: GET | 500 | 70 | 70 | 0.318 a 0.389 | 0.330 a 0.413 | 0.362 a 0.430 | 2546 a 3079 | 2375 a 2928 |
| `deep` | API HTTP: run | 500 | 388 | 2468 | 0.334 a 0.408 | 0.364 a 0.454 | 0.397 a 0.580 | 2390 a 2920 | 2164 a 2653 |

## 0.1.22

Medido el 2026-12-19 en la máquina Linux descrita en 0.0.3, con la misma toolchain que la 0.1.21. Lo
que cambió afecta a la preparación de las dependencias de un proyecto y a lo que se vigila de ella:
un workspace puede tener miembros, el manifiesto de cada miembro se vigila por sus bytes y las
carpetas que lista un patrón por los nombres que contienen, y el manifiesto de una biblioteca local
se vigila sin seguir un enlace. El camino de una petición a una página no cambió. La 0.1.22 se
compara con la 0.1.21 tal como se instala desde crates.io, por turnos en el benchmark y en las fases
`pause` y `pages`, donde `measure.py` ejecuta ambos programas, por turnos otra vez en la fase
`crates`, con `side.py`, y por turnos en un proyecto de cinco bibliotecas locales, como dependencias
de ruta y como miembros de un workspace, con `members.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,471,544 bytes, la compilación del commit `8886800` |
| Comparado con | `rusterpret` 0.1.21 tal como se instala desde crates.io, 2,407,208 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-19 de 08:06 a 09:00, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario ocupó un procesador todo el tiempo. Las 30 esperas alcanzaron el umbral, la más larga tras 115 segundos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `8886800`, desde un árbol de
trabajo propio en el que no se editó nada; los commits posteriores cambian solo pruebas y
documentos. Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo
que una columna diga otra cosa, excepto la tabla de la preparación única, con un valor por
ejecución, la tabla de la fase `pause`, con 15 arranques por línea, la de 24 páginas, con una
ejecución por versión, y las tablas del workspace, con la mediana y el percentil 95 de 20 rondas.
Las bibliotecas preparadas se sacaron de la caché de páginas antes de cada ejecución del benchmark.
Las fases `written`, `older_written`, `reread`, `starts`, `long` y `endurance` no se ejecutaron. Dos
pasadas anteriores no se usan: una empezada sobre un estado anterior a la última corrección del
primer candidato, y una empezada sobre `2dc276b` y detenida a los diez minutos, cuando llegaron los
hallazgos de la revisión. La salida en bruto está en `research/2026-12-17-0.1.22/measurement/`.

### Peticiones en la 0.1.22

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.21 y tres contra la 0.1.22,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, igual
para ambos programas. Cada línea de las dos tablas se solapa con lo que mostró el otro programa.
Entre las páginas de las pruebas de abajo, dos quedan fuera: `system.rs` tardó 0.520 a 0.535 ms con
la 0.1.22 frente a 0.498 a 0.506 ms, y `doubled.rs` 0.146 a 0.159 ms frente a 0.161 a 0.194 ms. De
qué vienen no se investigó.

| Medición | Muestras por ejecución | Mediana 0.1.21 | 0.1.21 p95 | Mediana 0.1.22 | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.853 a 7.197 | 9.887 a 9.999 | 6.871 a 7.383 | 8.037 a 11.062 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.894 a 38.257 | 51.556 a 54.234 | 36.406 a 37.157 | 37.418 a 52.146 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.158 a 0.199 | 0.213 a 0.246 | 0.161 a 0.192 | 0.225 a 0.254 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.571 a 6.807 | 7.519 a 10.350 | 6.437 a 6.799 | 9.474 a 10.310 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.152 a 8.496 | 9.181 a 10.976 | 8.359 a 8.445 | 9.642 a 12.253 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.354 a 10.465 | 11.361 a 16.127 | 10.419 a 10.498 | 15.622 a 17.307 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.751 a 40.403 | 47.171 a 49.568 | 36.289 a 37.036 | 43.308 a 49.161 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.446 a 25.784 | 32.803 a 33.330 | 25.424 a 25.640 | 27.121 a 36.657 |
| Petición `fib(27)`, interpretada | 30 | 33.666 a 33.742 | 34.721 a 42.092 | 33.457 a 34.684 | 35.042 a 51.382 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.591 a 0.621 | 0.600 a 0.628 | 0.598 a 0.612 | 0.603 a 0.622 |
| Petición detenida por el límite de pasos | 10 | 518.002 a 525.340 | 529.269 a 546.284 | 524.937 a 528.720 | 528.977 a 549.008 |

| Medición | Muestras por ejecución | Mediana 0.1.21 | 0.1.21 p95 | Mediana 0.1.22 | 0.1.22 p95 | Más alto 0.1.22 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 57.044 a 66.915 | 67.049 a 78.260 | 56.255 a 66.617 | 67.256 a 67.349 | 78.352 a 89.813 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.422 a 0.425 | 0.502 a 0.717 | 0.394 a 0.431 | 0.502 a 0.738 | 0.939 a 1.390 |
| Lista leída del almacén | 300 | 0.383 a 0.424 | 0.435 a 0.679 | 0.381 a 0.433 | 0.408 a 0.774 | 0.428 a 0.825 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.21 | Más bajo y más alto 0.1.21 | Mediana 0.1.22 | Más bajo y más alto 0.1.22 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 37.1 | 35.3 a 977.4 | 36.8 | 35.3 a 52.6 |
| 0.2 segundos | 27.0 | 25.8 a 40.2 | 27.0 | 24.8 a 44.2 |
| 0.5 segundos | 27.5 | 26.0 a 39.7 | 27.3 | 25.9 a 37.3 |
| 1.0 segundos | 26.8 | 25.4 a 43.3 | 27.7 | 26.1 a 43.2 |

### Páginas normales en la 0.1.22

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.21 | Pasos por petición, 0.1.22 | Mediana 0.1.21 | Mediana 0.1.22 | 0.1.22 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.161 a 0.194 | 0.146 a 0.159 | 0.161 a 0.225 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.213 a 0.232 | 0.222 a 0.259 | 0.319 a 0.336 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.318 a 0.353 | 0.325 a 0.361 | 0.561 a 0.583 | 0.49 a 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.386 a 0.423 | 0.380 a 0.463 | 0.646 a 0.683 | 1.31 a 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.370 a 0.458 | 0.373 a 0.380 | 0.621 a 0.643 | 1.67 a 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.459 a 0.535 | 0.459 a 0.504 | 0.558 a 0.816 | 1.87 a 1.90 |
| `system.rs` | 101 | 39664 a 39976 | 39692 a 39949 | 0.498 a 0.506 | 0.520 a 0.535 | 0.569 a 0.606 | 1.31 a 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.840 a 0.853 | 0.828 a 0.880 | 0.922 a 1.014 | 4.56 a 4.58 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 a 1.116 | 1.060 a 1.107 | 1.157 a 1.222 | 5.38 a 5.52 |
| `math.rs` | 189 | 392548 | 392548 | 3.390 a 3.423 | 3.407 a 3.439 | 3.540 a 3.678 | 24.59 a 25.73 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 a 9.133 | 9.041 a 9.131 | 10.201 a 10.674 | 82.62 a 84.52 |

### La misma llamada por cuatro vías en la 0.1.22

Tres ejecuciones de la fase `interface` solo con la 0.1.22: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.309 a 0.402 | 0.374 a 0.472 | 0.624 a 0.865 |
| API HTTP: run | `/small` | 8 | 2000 | 0.383 a 0.438 | 0.433 a 0.492 | 0.684 a 0.868 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.391 a 0.434 | 0.439 a 0.470 | 0.665 a 0.698 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.115 a 0.124 | 0.123 a 0.208 | 0.145 a 0.259 |
| Navegador: GET | `/large` | 196 | 2000 | 0.567 a 0.645 | 0.606 a 0.717 | 1.032 a 1.230 |
| API HTTP: run | `/large` | 196 | 2000 | 0.621 a 0.623 | 0.684 a 0.704 | 1.363 a 1.437 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.643 a 0.645 | 0.685 a 0.731 | 1.105 a 1.442 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.303 a 0.315 | 0.562 a 0.612 | 0.674 a 0.726 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.058 a 7.358 | 0.093 a 0.137 | 0.219 a 19.331 | 6.946 a 7.222 |
| API HTTP | `/small` | 7.208 a 7.703 | 0.390 a 0.527 | 0.713 a 27.342 | 6.761 a 7.180 |
| MCP sobre HTTP | `/small` | 7.294 a 7.827 | 0.420 a 0.555 | 0.765 a 24.108 | 6.836 a 7.276 |
| MCP sobre la entrada estándar | `/small` | 6.877 a 6.943 | 0.113 a 0.141 | 0.216 a 21.485 | 6.731 a 6.808 |
| Navegador | `/large` | 37.109 a 40.163 | 0.169 a 0.218 | 0.274 a 13.112 | 36.902 a 40.003 |
| API HTTP | `/large` | 37.730 a 37.792 | 0.794 a 0.807 | 1.017 a 1.067 | 36.926 a 36.991 |
| MCP sobre HTTP | `/large` | 37.642 a 37.695 | 0.825 a 0.844 | 1.107 a 1.123 | 36.803 a 36.854 |
| MCP sobre la entrada estándar | `/large` | 39.999 a 40.883 | 0.233 a 0.248 | 0.367 a 0.393 | 39.752 a 40.604 |

### El playground en la 0.1.22

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 7.824 a 8.561 | 8.735 a 9.169 | 9.367 a 12.329 |
| La primera vista previa de una sesión, que prepara su página | 15 | 72.120 a 73.890 | 74.956 a 80.525 | 76.139 a 87.619 |
| Una vista previa sin cambios | 2000 | 0.501 a 0.562 | 0.536 a 0.783 | 0.974 a 1.185 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.928 a 24.410 | 27.844 a 32.735 | 35.027 a 35.133 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.745 a 11.183 | 11.599 a 11.682 | 11.796 a 12.248 |
| La primera vista previa tras un reinicio | 15 | 71.916 a 72.219 | 73.809 a 80.713 | 73.928 a 83.649 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.381 a 0.439 | 0.478 a 0.536 | 0.908 a 1.012 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.426 a 23.804 | 30.145 a 33.936 | 34.796 a 91.545 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.7 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.9 a 97.0 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.6 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.4 a 144.7 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.22

El proyecto del primer crate, `strsim` 0.11.1 desde una fuente de directorio. Ambos programas por
turnos sobre el mismo proyecto con `side.py`, tres ejecuciones cada uno sobre `8886800`. Un arranque
posterior tarda 118.69 a 130.03 ms con la 0.1.22 frente a 115.96 a 125.19 ms con la 0.1.21, la
primera petición tras un cambio de `Cargo.toml` 115.19 a 116.92 ms frente a 115.45 a 116.24 ms, una
petición sin cambios 0.42 a 0.52 ms frente a 0.42 a 0.50 ms, y la primera petición tras un cambio de
la página 7.39 a 7.54 ms frente a 7.49 a 7.63 ms. El primer arranque no se comparó: en las
ejecuciones de `side.py` las carpetas de la 0.1.21 ya se habían usado. La tabla de abajo es la fase
`crates` de la pasada, con la 0.1.22 sola.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 353.85 a 412.83 | 353.85 a 412.83 | 353.85 a 412.83 |
| De él, la preparación de las dependencias, según el registro | 1 | 344.00 a 403.00 | 344.00 a 403.00 | 344.00 a 403.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 117.32 a 124.30 | 124.83 a 126.77 | 124.83 a 126.77 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 107.00 a 109.00 | 108.00 a 118.00 | 108.00 a 118.00 |
| Una petición sin cambios | 2000 | 0.41 a 0.42 | 0.49 a 0.59 | 39.83 a 57.33 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.37 a 7.63 | 8.17 a 8.65 | 11.73 a 30.60 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 115.23 a 115.81 | 117.92 a 131.86 | 118.14 a 133.34 |

### Una instalación nueva en Linux en la 0.1.22

Una instalación nueva del checkout en `8886800`, tres ejecuciones: rustup, la toolchain,
`cargo install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.6 s | 0.6 s | 0.7 s |
| La toolchain, descargada e instalada | 39.5 s | 19.2 s | 21.6 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.8 s | 13.8 s | 13.9 s |
| Tamaño del comando instalado | 2,476,080 bytes | 2,476,256 bytes | 2,476,160 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 15.55 s | 15.65 s | 15.15 s |
| De él, la preparación de la biblioteca estándar | 15.54 s | 15.63 s | 15.14 s |
| Tamaño de la carpeta de caché después | 105,983,891 bytes | 105,983,721 bytes | 105,983,641 bytes |
| Primera petición tras el primer arranque, `/calculator` | 117.09 ms | 115.24 ms | 113.51 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 31.09 a 31.79 | 32.67 a 40.33 | 49.10 a 51.26 | 51.79 a 54.98 |
| Petición sin cambios de la página preparada | 2000 | 0.278 a 0.292 | 0.355 a 0.391 | 0.448 a 0.506 | 0.562 a 0.634 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.029 a 6.226 | 6.769 a 7.853 | 22.700 a 23.007 | 23.750 a 26.983 |
| El guardado en sí | 200 | 0.081 a 0.082 | 0.147 a 27.415 | 0.138 a 0.159 | 0.210 a 0.258 |
| Desde antes del guardado hasta la respuesta | 200 | 6.133 a 6.350 | 6.902 a 33.974 | 22.842 a 23.190 | 24.210 a 27.245 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 93.0 a 93.1 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 160.8 a 161.1 MiB |  |

### Memoria con 24 páginas en la 0.1.22

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.21, servidor | 0.1.22, servidor | 0.1.21, proceso de análisis | 0.1.22, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.2 MiB | 27.2 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 117.9 MiB | 126.5 MiB |
| la primera edición de cada página | 82.1 MiB | 82.1 MiB | 132.6 MiB | 130.6 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 133.8 MiB | 133.8 MiB |

### Un workspace con miembros en la 0.1.22

Una página y cinco bibliotecas locales en cadena, cada una usando la siguiente, con
`research/2026-12-17-0.1.22/members.py`: cuatro servidores por turnos durante 20 rondas, con el
orden invertido en cada ronda. Cada ronda arranca el servidor con la biblioteca estándar preparada,
pregunta una vez, pregunta 50 veces más, cambia la hoja de la cadena y pregunta de nuevo; se
comprueba cada respuesta. La primera tabla tiene las bibliotecas como dependencias de ruta sin un
`[workspace]`, con la 0.1.21 y con la 0.1.22. Una petición sin cambios tarda 0.02 ms más con la
0.1.22: por el manifiesto de cada biblioteca local, el servidor pregunta ahora si es un enlace antes
de leerlo. La segunda tabla es la 0.1.22 sola: las mismas cinco bibliotecas nombradas como miembros,
y después con 200 carpetas más, con un paquete cada una, bajo `m/`, recogidas por el patrón `m/*`.
En su última línea llega un miembro, en `members` en la primera forma y como carpeta nueva bajo el
patrón en la segunda. Con 205 miembros una petición sin cambios tarda 5.02 ms donde con cinco tarda
0.72 ms: antes de cada petición el servidor lee el manifiesto de cada miembro y los nombres de la
carpeta del patrón, unos 0.02 ms por miembro, para que un cambio se vea digan lo que digan su hora y
su longitud. Ese es el precio de la decisión de no fiarse de la hora de un archivo, y lo paga cada
petición de un proyecto así.

| Medida | 0.1.21 mediana | 0.1.21 p95 | 0.1.22 mediana | 0.1.22 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque con la biblioteca estándar preparada, hasta que se imprime la dirección | 313.30 | 678.10 | 312.62 | 320.45 |
| La primera petición después | 73.88 | 86.70 | 76.87 | 96.45 |
| Una petición sin cambios (mediana de 50 por ronda) | 0.61 | 0.65 | 0.63 | 0.67 |
| La primera petición tras un cambio en la hoja | 41.87 | 46.12 | 43.21 | 46.17 |

| Medida | cinco miembros, mediana | cinco miembros, p95 | 205 miembros por un patrón, mediana | 205 miembros por un patrón, p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque con la biblioteca estándar preparada, hasta que se imprime la dirección | 262.75 | 270.60 | 627.76 | 644.21 |
| La primera petición después | 75.02 | 89.94 | 80.41 | 92.30 |
| Una petición sin cambios (mediana de 50 por ronda) | 0.72 | 0.78 | 5.02 | 5.10 |
| La primera petición tras un cambio en la hoja | 45.39 | 51.06 | 51.99 | 66.47 |
| La primera petición después de que llegara un miembro | 387.24 | 422.26 | 932.80 | 979.90 |


## 0.1.21

Medido el 2026-12-17 en la máquina Linux descrita en 0.0.3, con la misma toolchain que la 0.1.20. Lo
que cambió afecta a la preparación de las dependencias de un proyecto: la copia del proyecto sobre
la que trabaja cargo contiene los manifiestos de las bibliotecas que no se compilan, y un lockfile
que nombra un paquete local que el plan de cargo no contiene se entrega a cargo una vez más. El
camino de una petición no cambió. La 0.1.21 se compara con la 0.1.20 tal como se instala desde
crates.io, por turnos en el benchmark y en las fases `pause` y `pages`, donde `measure.py` ejecuta
ambos programas, por turnos otra vez en la fase `crates`, con `side.py`, y por turnos en un proyecto
de cinco bibliotecas locales, con `five.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,406,480 bytes, la compilación del commit `1b94b9c` |
| Comparado con | `rusterpret` 0.1.20 tal como se instala desde crates.io, 2,395,712 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-17 de 14:38 a 15:34, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario ocupó un procesador todo el tiempo. Las 30 esperas alcanzaron el umbral, la más larga tras 235 segundos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `1b94b9c`, desde un árbol de
trabajo propio en el que no se editó nada; los commits posteriores cambian pruebas, documentos y una
comprobación para una biblioteca que no se compila, que solo corre con la interfaz activa y a la que
no llegan los proyectos medidos. Cada tabla da el valor más bajo y el más alto de tres ejecuciones,
en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la preparación única, con
un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por línea, la de 24 páginas,
con una ejecución por versión, y las tablas de las cinco bibliotecas, con la mediana y el percentil
95 de 20 rondas. Las bibliotecas preparadas se sacaron de la caché de páginas antes de cada
ejecución del benchmark. Las fases `written`, `older_written`, `reread`, `starts`, `long` y
`endurance` no se ejecutaron. Una pasada anterior sobre `057cfb3` y otra empezada sobre `52dc7f1` no
se usan: la primera midió una forma de la comprobación del lockfile que se cambió después, y el
programa se llamaba a sí mismo 0.1.20 en ambas. La salida en bruto está en
`research/2026-12-17-0.1.21/measurement/`.

### Peticiones en la 0.1.21

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.20 y tres contra la 0.1.21,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, igual
para ambos programas. Dos líneas quedan fuera de lo que mostró el otro programa: la petición
detenida por el límite de pasos, 525.09 a 529.08 ms con la 0.1.21 frente a 519.88 a 522.57 ms, en
torno a un uno por ciento, y una de las tres ejecuciones de la primera petición de un proceso nuevo,
47.60 ms frente a 36.53 a 37.70 ms, mientras las otras dos dieron 36.21 y 36.72 ms. Medido de nuevo
con cuatro programas por turnos, una compilación de la 0.1.20 en el checkout es tan lenta como la
0.1.21, y solo el programa que compila `cargo install` es más rápido: el mismo código fuente, otro
programa. Qué propiedad de esa compilación es no se determinó. Todas las demás líneas se solapan.

| Medición | Muestras por ejecución | Mediana 0.1.20 | 0.1.20 p95 | Mediana 0.1.21 | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.895 a 7.087 | 8.344 a 10.989 | 7.012 a 7.298 | 7.596 a 8.448 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 36.534 a 37.697 | 51.165 a 56.859 | 36.210 a 47.597 | 52.267 a 61.938 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.162 a 0.189 | 0.221 a 0.236 | 0.172 a 0.193 | 0.195 a 0.245 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.635 a 6.717 | 7.405 a 9.011 | 6.477 a 6.667 | 7.076 a 8.016 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.287 a 8.437 | 9.081 a 11.460 | 8.204 a 8.379 | 8.698 a 9.336 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.434 a 10.555 | 15.129 a 15.850 | 10.437 a 10.521 | 11.236 a 15.896 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.139 a 40.515 | 42.525 a 49.423 | 36.715 a 37.000 | 46.216 a 49.979 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.604 a 25.667 | 28.984 a 33.986 | 25.496 a 25.677 | 31.748 a 34.962 |
| Petición `fib(27)`, interpretada | 30 | 33.572 a 33.750 | 34.759 a 35.193 | 33.711 a 34.032 | 34.769 a 35.234 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.644 a 0.686 | 0.652 a 0.694 | 0.659 a 0.673 | 0.667 a 0.679 |
| Petición detenida por el límite de pasos | 10 | 519.882 a 522.571 | 525.387 a 531.588 | 525.086 a 529.079 | 532.792 a 538.764 |

| Medición | Muestras por ejecución | Mediana 0.1.20 | 0.1.20 p95 | Mediana 0.1.21 | 0.1.21 p95 | Más alto 0.1.21 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.654 a 67.048 | 67.400 a 67.469 | 66.963 a 67.052 | 67.260 a 67.575 | 68.775 a 85.237 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.392 a 0.409 | 0.515 a 0.709 | 0.390 a 0.435 | 0.694 a 0.717 | 0.932 a 1.132 |
| Lista leída del almacén | 300 | 0.383 a 0.391 | 0.669 a 0.683 | 0.390 a 0.437 | 0.678 a 0.705 | 0.725 a 0.794 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.20 | Más bajo y más alto 0.1.20 | Mediana 0.1.21 | Más bajo y más alto 0.1.21 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.7 | 35.1 a 1089.6 | 37.7 | 35.4 a 56.8 |
| 0.2 segundos | 26.6 | 25.7 a 40.4 | 27.0 | 25.9 a 43.5 |
| 0.5 segundos | 27.1 | 25.4 a 40.4 | 27.3 | 26.1 a 40.4 |
| 1.0 segundos | 27.7 | 26.1 a 41.0 | 27.0 | 26.0 a 37.3 |

### Páginas normales en la 0.1.21

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.20 | Pasos por petición, 0.1.21 | Mediana 0.1.20 | Mediana 0.1.21 | 0.1.21 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.147 a 0.176 | 0.147 a 0.172 | 0.208 a 0.221 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 a 0.226 | 0.236 a 0.254 | 0.300 a 0.343 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.316 a 0.374 | 0.332 a 0.353 | 0.411 a 0.581 | 0.52 a 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.377 a 0.389 | 0.391 a 0.432 | 0.475 a 0.653 | 1.37 a 1.41 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.368 a 0.383 | 0.378 a 0.425 | 0.490 a 0.644 | 1.65 a 1.69 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 a 0.463 | 0.449 a 0.480 | 0.519 a 0.809 | 1.94 a 1.97 |
| `system.rs` | 101 | 39824 a 39901 | 39755 a 39915 | 0.497 a 0.531 | 0.499 a 0.503 | 0.562 a 0.875 | 1.33 a 1.36 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 a 0.842 | 0.845 a 0.858 | 0.911 a 0.980 | 4.71 a 4.77 |
| `collections.rs` | 127 | 130905 | 130905 | 1.045 a 1.100 | 1.075 a 1.133 | 1.115 a 1.212 | 5.49 a 5.64 |
| `math.rs` | 189 | 392548 | 392548 | 3.281 a 3.412 | 3.439 a 3.497 | 3.554 a 4.435 | 26.40 a 27.10 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.937 a 9.375 | 9.100 a 9.211 | 10.414 a 10.669 | 86.05 a 87.35 |

### La misma llamada por cuatro vías en la 0.1.21

Tres ejecuciones de la fase `interface` solo con la 0.1.21: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.312 a 0.392 | 0.375 a 0.452 | 0.603 a 0.804 |
| API HTTP: run | `/small` | 8 | 2000 | 0.370 a 0.412 | 0.408 a 0.460 | 0.572 a 0.939 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.394 a 0.437 | 0.446 a 0.487 | 0.625 a 1.013 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.101 a 0.115 | 0.109 a 0.123 | 0.142 a 0.605 |
| Navegador: GET | `/large` | 196 | 2000 | 0.573 a 0.634 | 0.613 a 0.674 | 1.023 a 1.132 |
| API HTTP: run | `/large` | 196 | 2000 | 0.619 a 0.684 | 0.706 a 0.912 | 1.143 a 1.449 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.645 a 0.649 | 0.697 a 0.723 | 1.202 a 1.368 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.302 a 0.316 | 0.570 a 0.687 | 0.693 a 0.800 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.237 a 7.273 | 0.123 a 0.133 | 0.235 a 2.292 | 7.106 a 7.143 |
| API HTTP | `/small` | 7.401 a 7.632 | 0.382 a 0.512 | 0.705 a 75.808 | 6.893 a 7.130 |
| MCP sobre HTTP | `/small` | 7.356 a 7.758 | 0.405 a 0.543 | 0.598 a 0.795 | 6.949 a 7.198 |
| MCP sobre la entrada estándar | `/small` | 6.720 a 6.945 | 0.123 a 0.158 | 5.354 a 20.347 | 6.574 a 6.786 |
| Navegador | `/large` | 36.709 a 37.914 | 0.185 a 0.218 | 0.300 a 0.517 | 36.575 a 37.674 |
| API HTTP | `/large` | 37.050 a 37.529 | 0.744 a 0.817 | 1.024 a 1.060 | 36.310 a 36.714 |
| MCP sobre HTTP | `/large` | 37.022 a 37.529 | 0.799 a 0.850 | 1.106 a 1.134 | 36.185 a 36.643 |
| MCP sobre la entrada estándar | `/large` | 38.033 a 41.075 | 0.232 a 0.238 | 0.408 a 0.491 | 37.813 a 40.840 |

### El playground en la 0.1.21

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.385 a 8.601 | 8.898 a 8.989 | 8.996 a 11.163 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.702 a 72.650 | 73.097 a 82.297 | 73.230 a 85.603 |
| Una vista previa sin cambios | 2000 | 0.509 a 0.540 | 0.538 a 0.703 | 0.983 a 1.167 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 24.021 a 24.283 | 27.346 a 33.071 | 36.305 a 37.401 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.760 a 11.129 | 11.313 a 12.233 | 11.637 a 12.383 |
| La primera vista previa tras un reinicio | 15 | 72.202 a 73.132 | 83.564 a 89.548 | 86.590 a 90.358 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.364 a 0.438 | 0.461 a 0.513 | 0.894 a 0.946 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.257 a 23.578 | 26.620 a 29.721 | 34.987 a 36.276 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.6 a 32.7 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.9 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.5 a 129.6 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.5 a 144.7 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.21

El proyecto del primer crate, `strsim` 0.11.1 desde una fuente de directorio. Ambos programas por
turnos sobre el mismo proyecto con `side.py`, tres ejecuciones cada uno sobre `1b94b9c`. Un arranque
posterior tarda 117.75 a 127.34 ms con la 0.1.21 frente a 115.45 a 124.78 ms con la 0.1.20, el
primer arranque 372.03 ms frente a 384.66 ms, las medianas de 10 arranques por turnos con
`first.py`, cada uno con una carpeta de caché y un cargo home que no contienen nada del proyecto (en
las ejecuciones de `side.py` las carpetas de la 0.1.20 ya se habían usado, y su primer arranque no
es comparable allí), la primera petición tras un cambio de `Cargo.toml` 115.17 a 115.94 ms frente a
114.77 a 115.42 ms, una petición sin cambios 0.42 a 0.44 ms frente a 0.43 a 0.58 ms, y la primera
petición tras un cambio de la página 7.33 a 7.53 ms frente a 7.41 a 7.67 ms. La tabla de abajo es la
fase `crates` de la pasada, con la 0.1.21 sola.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 391.26 a 411.86 | 391.26 a 411.86 | 391.26 a 411.86 |
| De él, la preparación de las dependencias, según el registro | 1 | 382.00 a 403.00 | 382.00 a 403.00 | 382.00 a 403.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 115.42 a 125.31 | 123.43 a 130.52 | 123.43 a 130.52 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 106.00 a 109.00 | 107.00 a 111.00 | 107.00 a 111.00 |
| Una petición sin cambios | 2000 | 0.40 a 0.42 | 0.49 a 0.54 | 38.36 a 40.10 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.32 a 7.54 | 8.19 a 8.76 | 11.58 a 27.19 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 115.02 a 115.33 | 117.08 a 119.64 | 117.58 a 135.89 |

### Una instalación nueva en Linux en la 0.1.21

Una instalación nueva del checkout en `1b94b9c`, tres ejecuciones: rustup, la toolchain,
`cargo install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.9 s | 0.6 s | 0.6 s |
| La toolchain, descargada e instalada | 43.0 s | 19.6 s | 19.3 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.3 s | 13.3 s | 13.5 s |
| Tamaño del comando instalado | 2,410,840 bytes | 2,410,824 bytes | 2,410,904 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.79 s | 14.55 s | 15.97 s |
| De él, la preparación de la biblioteca estándar | 14.77 s | 14.53 s | 15.95 s |
| Tamaño de la carpeta de caché después | 105,980,121 bytes | 105,979,839 bytes | 105,979,937 bytes |
| Primera petición tras el primer arranque, `/calculator` | 115.24 ms | 114.18 ms | 121.45 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.69 a 31.08 | 31.79 a 33.77 | 48.70 a 49.99 | 54.58 a 57.53 |
| Petición sin cambios de la página preparada | 2000 | 0.286 a 0.290 | 0.354 a 0.393 | 0.389 a 0.506 | 0.509 a 0.576 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.124 a 6.350 | 6.920 a 8.835 | 22.472 a 22.824 | 24.160 a 31.382 |
| El guardado en sí | 200 | 0.086 a 0.164 | 0.145 a 488.640 | 0.081 a 0.149 | 0.229 a 0.251 |
| Desde antes del guardado hasta la respuesta | 200 | 6.269 a 6.557 | 7.126 a 498.553 | 22.658 a 22.947 | 24.418 a 31.544 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 93.1 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 152.1 a 162.2 MiB |  |

### Memoria con 24 páginas en la 0.1.21

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.20, servidor | 0.1.21, servidor | 0.1.20, proceso de análisis | 0.1.21, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.2 MiB | 26.9 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 121.2 MiB | 125.8 MiB |
| la primera edición de cada página | 82.1 MiB | 82.1 MiB | 124.3 MiB | 131.4 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 124.8 MiB | 133.8 MiB |

### Un proyecto de cinco bibliotecas locales en la 0.1.21

Una página y cinco bibliotecas locales en cadena, cada una usando la siguiente, con
`research/2026-12-17-0.1.21/measurement/five.py`: ambos programas por turnos durante 20 rondas, con
el orden invertido en cada ronda. Cada ronda arranca el servidor con la biblioteca estándar
preparada, pregunta una vez, pregunta 50 veces más, cambia la hoja de la cadena y pregunta de nuevo;
se comprueba cada respuesta. En la segunda tabla la página nombra además un crate de una fuente de
directorio bajo `cfg(windows)`, de modo que el lockfile nombra un paquete que este objetivo no
necesita. Una forma anterior de la 0.1.21 preguntaba a cargo una vez más por un lockfile así y
arrancaba allí en 344.11 ms frente a 317.11 ms con la 0.1.20, las medianas de 20 rondas con una
compilación de esa forma junto a ambas; la forma publicada solo pregunta por un paquete local. Tres
pasadas de la primera tabla dieron para la primera petición tras un cambio en la hoja una mediana de
41.88 a 45.29 ms con la 0.1.21 y de 42.03 a 45.05 ms con la 0.1.20; la tabla es la primera pasada.

| Medida | 0.1.20 mediana | 0.1.20 p95 | 0.1.21 mediana | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque con la biblioteca estándar preparada, hasta que se imprime la dirección | 310.08 | 318.08 | 310.19 | 316.73 |
| La primera petición después | 73.09 | 83.85 | 73.75 | 90.87 |
| Una petición sin cambios (mediana de 50 por ronda) | 0.61 | 0.62 | 0.61 | 0.62 |
| La primera petición tras un cambio en la hoja | 42.14 | 45.60 | 45.29 | 49.35 |

| Medida | 0.1.20 mediana | 0.1.20 p95 | 0.1.21 mediana | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque con la biblioteca estándar preparada, hasta que se imprime la dirección | 317.98 | 322.16 | 316.98 | 347.46 |
| La primera petición después | 72.96 | 88.95 | 73.10 | 88.05 |
| Una petición sin cambios (mediana de 50 por ronda) | 0.62 | 0.63 | 0.62 | 0.69 |
| La primera petición tras un cambio en la hoja | 42.55 | 46.49 | 42.32 | 45.89 |


### Cinco bibliotecas locales en un Mac en la 0.1.21

Medido por el agente «Rusterpret Debugger» en un MacBook con Apple M5 Max y macOS 27.3, con batería,
con una copia de `five.py` adaptada a macOS: la compilación del commit `0b3970f` junto a una
compilación de la 0.1.20, 20 pares por turnos, la mediana y el percentil 95 en milisegundos. El
arranque es el tiempo desde antes de arrancar el programa hasta la primera respuesta completa. Una
segunda serie con un proyecto que no se había preparado antes dio para el arranque 1076.69 y 1086.47
ms frente a 1078.42 y 1103.29 ms. El extracto del archivo está en
`research/2026-12-17-0.1.21/mac-0b3970f/`.

| Medida | 0.1.20 mediana | 0.1.20 p95 | 0.1.21 mediana | 0.1.21 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque, hasta la primera respuesta completa | 1068.33 | 1123.30 | 1068.28 | 1072.62 |
| Una petición sin cambios | 0.38 | 0.40 | 0.38 | 0.38 |
| La primera petición tras un cambio en la hoja | 20.71 | 21.80 | 20.21 | 21.40 |

## 0.1.20

Medido el 2026-12-17 en la máquina Linux descrita en 0.0.3, con la misma toolchain que la 0.1.19. Lo
que cambió: las llamadas de cargo al compilador pasan por Rusterpret como `RUSTC_WRAPPER`, así que
cada una de esas llamadas arranca primero Rusterpret, y los ajustes de una página y de una
biblioteca local salen de las llamadas registradas. Eso afecta a la preparación de las dependencias
de un proyecto, en un arranque y tras un cambio de `Cargo.toml` o de una configuración; el camino de
una petición no cambió. El primer arranque con la caché vacía, que prepara la biblioteca estándar,
tardó 15.11 s con la 0.1.20 y 14.83 s con la 0.1.19 (con el primer candidato `30814c8`), un arranque
de cada una. La 0.1.20 se compara con la 0.1.19 tal como se instala desde crates.io, por turnos en
el benchmark y en las fases `pause` y `pages`, donde `measure.py` ejecuta ambos programas, y de
nuevo por turnos en la fase `crates`, con `side.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,395,616 bytes, la compilación del commit `c094e85` |
| Comparado con | `rusterpret` 0.1.19 tal como se instala desde crates.io, 2,291,880 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | tres pasadas de `measure.py` el 2026-12-17, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario mantuvo un procesador todo el tiempo: el benchmark y las fases `pause` y `pages` de 07:25 a 08:08, las fases `interface`, `playground` e `install` de 08:31 a 08:40, y la fase `crates` a las 07:13, con una carga de 1.7 a 3.7 en las líneas de sus registros. Las 30 esperas alcanzaron el umbral, la más larga tras 90 segundos; cada ejecución del benchmark se repitió dos veces por ese proceso |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada fase se midió con `measure.py` del repositorio sobre el commit `c094e85`, desde un worktree
propio en el que no se editó nada; los commits posteriores solo cambian pruebas y documentos. Una
primera pasada sobre commits anteriores y una primera ejecución de las fases `interface`,
`playground` e `install` sobre este se encontraron con la carga de otros y no se usan. Cada tabla da
el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una columna diga otra
cosa, excepto la tabla de la preparación única, con un valor por ejecución, la tabla de la fase
`pause`, con 15 arranques por línea, y la de 24 páginas, con una ejecución por versión. Las
bibliotecas preparadas se quitaron de la caché de páginas antes de cada ejecución del benchmark. Las
fases `written`, `older_written`, `reread`, `starts`, `long` y `endurance` no se ejecutaron. La
salida en bruto está en `research/2026-12-17-0.1.20/measurement/`.

### Peticiones en la 0.1.20

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.19 y tres contra la 0.1.20,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, así que
cada ejecución conservada se encontró con 1.04 a 1.05 procesadores de otros procesos, igual para
ambos programas. Ninguna línea de Rusterpret difiere más de lo que difieren entre sí las ejecuciones
de un mismo programa.

| Medición | Muestras por ejecución | Mediana 0.1.19 | 0.1.19 p95 | Mediana 0.1.20 | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.930 a 7.422 | 7.985 a 11.009 | 6.980 a 7.720 | 8.245 a 10.755 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 36.390 a 47.601 | 50.385 a 52.014 | 35.791 a 36.774 | 47.182 a 50.703 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.168 a 0.204 | 0.224 a 0.245 | 0.155 a 0.207 | 0.191 a 0.251 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.545 a 6.655 | 7.309 a 8.349 | 6.501 a 6.733 | 7.884 a 8.613 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.193 a 8.686 | 9.242 a 11.676 | 8.095 a 8.359 | 8.988 a 11.241 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.354 a 10.584 | 11.058 a 14.306 | 10.244 a 10.501 | 11.103 a 14.767 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.400 a 37.454 | 46.918 a 48.926 | 36.580 a 39.982 | 43.848 a 49.651 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.410 a 25.759 | 28.537 a 33.909 | 25.044 a 25.692 | 26.933 a 34.186 |
| Petición `fib(27)`, interpretada | 30 | 33.634 a 33.802 | 34.749 a 34.949 | 33.984 a 35.082 | 35.895 a 52.312 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.527 a 0.543 | 0.533 a 0.552 | 0.523 a 0.551 | 0.530 a 0.559 |
| Petición detenida por el límite de pasos | 10 | 522.339 a 526.102 | 529.974 a 547.475 | 520.735 a 529.485 | 534.211 a 543.047 |

| Medición | Muestras por ejecución | Mediana 0.1.19 | 0.1.19 p95 | Mediana 0.1.20 | 0.1.20 p95 | Más alto 0.1.20 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 55.991 a 56.029 | 67.176 a 67.713 | 55.968 a 56.034 | 67.119 a 78.172 | 100.340 a 155.921 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.393 a 0.410 | 0.528 a 0.715 | 0.395 a 0.426 | 0.553 a 0.702 | 0.845 a 1.140 |
| Lista leída del almacén | 300 | 0.375 a 0.392 | 0.422 a 0.693 | 0.369 a 0.418 | 0.410 a 0.681 | 0.698 a 0.824 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.19 | Más bajo y más alto 0.1.19 | Mediana 0.1.20 | Más bajo y más alto 0.1.20 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.4 | 34.9 a 882.6 | 37.1 | 34.7 a 49.3 |
| 0.2 segundos | 26.6 | 25.7 a 41.7 | 26.9 | 25.6 a 39.1 |
| 0.5 segundos | 26.8 | 26.1 a 41.6 | 26.5 | 25.8 a 41.1 |
| 1.0 segundos | 27.7 | 26.8 a 42.5 | 27.4 | 25.3 a 39.9 |

### Páginas normales en la 0.1.20

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.19 | Pasos por petición, 0.1.20 | Mediana 0.1.19 | Mediana 0.1.20 | 0.1.20 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.164 a 0.189 | 0.144 a 0.148 | 0.162 a 0.169 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.216 a 0.231 | 0.218 a 0.260 | 0.263 a 0.359 | 0.34 a 0.36 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.339 a 0.347 | 0.331 a 0.369 | 0.555 a 0.587 | 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.391 a 0.423 | 0.378 a 0.394 | 0.637 a 0.668 | 1.32 a 1.39 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.379 a 0.387 | 0.378 a 0.417 | 0.638 a 0.652 | 1.64 a 1.71 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 a 0.490 | 0.459 a 0.495 | 0.574 a 0.753 | 1.93 a 2.00 |
| `system.rs` | 101 | 39664 a 39818 | 39692 a 39923 | 0.491 a 0.525 | 0.498 a 0.527 | 0.617 a 0.861 | 1.32 a 1.33 |
| `details.rs` | 212 | 83337 | 83337 | 0.839 a 0.861 | 0.826 a 0.859 | 0.957 a 0.975 | 4.74 a 4.81 |
| `collections.rs` | 127 | 130905 | 130905 | 1.063 a 1.093 | 1.070 a 1.074 | 1.145 a 1.229 | 5.58 a 5.66 |
| `math.rs` | 189 | 392548 | 392548 | 3.371 a 3.466 | 3.360 a 3.489 | 3.534 a 4.677 | 24.96 a 26.57 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.130 a 9.568 | 9.058 a 9.163 | 10.139 a 10.328 | 82.38 a 89.10 |

### La misma llamada por cuatro vías en la 0.1.20

Tres ejecuciones de la fase `interface` solo con la 0.1.20: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.298 a 0.451 | 0.366 a 0.502 | 0.727 a 0.774 |
| API HTTP: run | `/small` | 8 | 2000 | 0.385 a 0.414 | 0.414 a 0.491 | 0.719 a 0.942 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.425 a 0.437 | 0.458 a 0.495 | 0.610 a 0.799 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.103 a 0.122 | 0.110 a 0.135 | 0.186 a 0.255 |
| Navegador: GET | `/large` | 196 | 2000 | 0.569 a 0.582 | 0.601 a 0.687 | 1.127 a 1.347 |
| API HTTP: run | `/large` | 196 | 2000 | 0.613 a 0.623 | 0.655 a 0.696 | 1.095 a 1.212 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.647 a 0.686 | 0.722 a 0.955 | 1.158 a 1.686 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.312 a 0.314 | 0.485 a 0.612 | 0.626 a 0.751 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.102 a 7.340 | 0.084 a 0.132 | 0.221 a 451.392 | 7.004 a 7.207 |
| API HTTP | `/small` | 7.629 a 7.788 | 0.484 a 0.524 | 35.377 a 61.011 | 7.130 a 7.258 |
| MCP sobre HTTP | `/small` | 7.741 a 7.784 | 0.528 a 0.539 | 0.719 a 76.673 | 7.206 a 7.262 |
| MCP sobre la entrada estándar | `/small` | 6.908 a 6.969 | 0.125 a 0.130 | 30.747 a 141.930 | 6.782 a 6.825 |
| Navegador | `/large` | 37.307 a 39.044 | 0.208 a 0.219 | 0.311 a 23.811 | 37.149 a 38.481 |
| API HTTP | `/large` | 37.412 a 37.650 | 0.771 a 0.813 | 1.045 a 28.071 | 36.618 a 36.899 |
| MCP sobre HTTP | `/large` | 37.200 a 37.856 | 0.840 a 0.855 | 1.095 a 2.084 | 36.327 a 36.963 |
| MCP sobre la entrada estándar | `/large` | 40.295 a 40.709 | 0.234 a 0.245 | 0.371 a 291.039 | 40.051 a 40.443 |

### El playground en la 0.1.20

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.260 a 8.646 | 9.009 a 12.295 | 9.028 a 12.365 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.882 a 74.174 | 75.795 a 85.431 | 80.739 a 88.089 |
| Una vista previa sin cambios | 2000 | 0.518 a 0.602 | 0.552 a 0.669 | 1.137 a 1.253 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 24.240 a 24.338 | 27.221 a 34.111 | 35.615 a 69.782 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 11.144 a 11.819 | 11.890 a 12.260 | 12.079 a 14.380 |
| La primera vista previa tras un reinicio | 15 | 71.913 a 75.623 | 78.341 a 86.653 | 82.187 a 88.411 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.369 a 0.451 | 0.456 a 0.550 | 0.952 a 1.081 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.312 a 23.500 | 26.137 a 30.507 | 36.527 a 37.965 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.6 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.6 a 96.8 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.2 a 129.4 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 143.8 a 144.7 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.20

El proyecto de la primera crate, `strsim` 0.11.1 desde una fuente de directorio. Ambos programas por
turnos sobre el mismo proyecto con `side.py`, tres ejecuciones cada uno sobre `c094e85`, desde las
07:11, junto a 1.03 a 1.09 procesadores de otros procesos. Con la 0.1.20 la preparación de las
dependencias tarda alrededor de un tercio del tiempo: un arranque posterior 114.61 a 118.42 ms junto
a 310.23 a 314.66 ms con la 0.1.19, el primer arranque 357.90 a 375.04 ms junto a 473.41 a 513.20
ms, la primera petición tras un cambio de `Cargo.toml` 112.55 a 114.14 ms junto a 298.09 a 299.41
ms. Una petición sin cambios, 0.41 a 0.50 ms junto a 0.42 a 0.44 ms, y la primera petición tras un
cambio de la página, 6.83 a 7.22 ms junto a 7.26 a 7.34 ms, no cambiaron. La causa: desde la 0.1.15
Rusterpret ponía `RUSTC_WORKSPACE_WRAPPER` a un valor vacío en cada llamada de cargo, lo que apaga
la caché de cargo con lo que le dice el compilador, de modo que cargo arrancaba el compilador unas
27 veces para una preparación. La 0.1.20 vacía la variable solo donde una configuración o el entorno
nombran un wrapper así. Antes de esa corrección, el wrapper de la 0.1.20 hacía la misma preparación
unos 190 ms más lenta que la 0.1.19, 490.43 a 523.66 ms en un arranque posterior sobre `4ba1b91`,
porque cada una de esas llamadas arrancaba primero Rusterpret, que carga la biblioteca del
compilador: `rustc -vV` tardó 9.3 ms directamente y 16.3 ms a través del wrapper, medianas de 30
ejecuciones, y un programa vacío enlazado contra esa biblioteca 7.3 ms junto a 0.7 ms. La tabla
tiene las tres ejecuciones de la fase `crates` de `measure.py` solo con la 0.1.20, medidas justo
después.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 369.94 a 438.22 | 369.94 a 438.22 | 369.94 a 438.22 |
| De él, la preparación de las dependencias, según el registro | 1 | 361.00 a 429.00 | 361.00 a 429.00 | 361.00 a 429.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 115.48 a 128.99 | 118.71 a 144.19 | 118.71 a 144.19 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 104.00 a 120.00 | 107.00 a 125.00 | 107.00 a 125.00 |
| Una petición sin cambios | 2000 | 0.40 a 0.49 | 0.50 a 0.59 | 37.35 a 46.53 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 6.89 a 7.15 | 7.61 a 8.11 | 10.18 a 26.56 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 114.29 a 115.06 | 117.45 a 138.30 | 121.91 a 138.87 |

### Una instalación nueva en Linux en la 0.1.20

Una instalación nueva del checkout en `4ba1b91`, tres ejecuciones: rustup, la toolchain,
`cargo install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.8 s | 0.7 s |
| La toolchain, descargada e instalada | 19.5 s | 18.7 s | 18.7 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 13.2 s | 13.1 s | 13.2 s |
| Tamaño del comando instalado | 2,400,296 bytes | 2,400,088 bytes | 2,400,416 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.63 s | 15.01 s | 14.94 s |
| De él, la preparación de la biblioteca estándar | 14.61 s | 14.99 s | 14.92 s |
| Tamaño de la carpeta de caché después | 105,983,520 bytes | 105,983,679 bytes | 105,983,514 bytes |
| Primera petición tras el primer arranque, `/calculator` | 116.77 ms | 116.51 ms | 126.35 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 31.14 a 32.25 | 40.19 a 43.90 | 50.57 a 51.58 | 57.80 a 67.18 |
| Petición sin cambios de la página preparada | 2000 | 0.287 a 0.290 | 0.354 a 0.379 | 0.381 a 0.490 | 0.444 a 0.573 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.151 a 6.597 | 7.365 a 9.213 | 22.550 a 23.074 | 24.277 a 31.350 |
| El guardado en sí | 200 | 0.087 a 0.189 | 104.222 a 265.237 | 0.087 a 0.161 | 0.198 a 0.260 |
| Desde antes del guardado hasta la respuesta | 200 | 6.287 a 6.894 | 112.140 a 274.115 | 22.670 a 23.264 | 24.466 a 35.036 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 93.0 a 93.1 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 161.0 a 162.1 MiB |  |

### Memoria con 24 páginas en la 0.1.20

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.19, servidor | 0.1.20, servidor | 0.1.19, proceso de análisis | 0.1.20, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.8 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 120.4 MiB | 125.9 MiB |
| la primera edición de cada página | 82.1 MiB | 82.1 MiB | 131.9 MiB | 134.9 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 131.9 MiB | 134.9 MiB |

### El proyecto en un Mac en la 0.1.20

El agente «Rusterpret Debugger» midió el mismo proyecto en un Mac: un MacBook Pro con Apple M5 Max,
macOS 27.3 sobre arm64, compilaciones release, con batería al 16 a 20 por ciento, 20 ejecuciones por
línea con ambos programas por turnos, el tiempo hasta la respuesta en milisegundos. Antes de volver
a encender la caché de cargo, el candidato `ac2c7d2` era allí de 360 a 370 ms más lento que la
0.1.19 en un arranque posterior, 869 ms junto a 495 ms sin el proyecto en la caché y 814 ms junto a
455 ms con él. La tabla es el estado `a379021`; un extracto de la salida en bruto está en
`research/2026-12-17-0.1.20/mac-a379021/`.

| Medición | 0.1.19 mediana | 0.1.19 p95 | 0.1.20 mediana | 0.1.20 p95 |
| --- | ---: | ---: | ---: | ---: |
| Un arranque posterior, el proyecto aún no en la caché | 493.85 | 507.17 | 330.24 | 354.58 |
| Un arranque posterior, el proyecto en la caché | 452.88 | 470.04 | 152.63 | 154.05 |
| La primera petición tras un cambio de `Cargo.toml` | 294.58 | 297.82 | 113.68 | 119.10 |
| El primer arranque con la caché vacía, incluida la biblioteca estándar | 8193.15 | 8257.50 | 8033.04 | 8112.96 |

## 0.1.19

Medido el 2026-12-16 en la máquina Linux descrita en 0.0.3, con la misma toolchain que la 0.1.18. Lo
que cambió en el camino de una petición: para cada archivo vigilado de cargo el servidor pregunta
una vez qué hay en su lugar, una carpeta, un enlace o un archivo, y lee un archivo solo hasta 16
MiB. Lo que cambió al lado: la biblioteca estándar la prepara un cargo detrás del guardián, con un
entorno vaciado, después de leer su configuración y su plan, y `Cargo.lock` se escribe donde lo
escribe `cargo run`. El primer arranque con la caché vacía, que prepara la biblioteca estándar,
tardó 15.34 s y 15.18 s con la 0.1.19 y 15.09 s y 14.94 s con la 0.1.18, un arranque de cada una al
comienzo de las dos pasadas. La 0.1.19 se compara con la 0.1.18 tal como se instala desde crates.io,
por turnos en el benchmark y en las fases `pause` y `pages`, donde `measure.py` ejecuta ambos
programas.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,271,728 bytes para el commit `266200d`, de 2,287,280 bytes para `64273bf` y de 2,291,920 bytes para `e40c674` |
| Comparado con | `rusterpret` 0.1.18 tal como se instala desde crates.io, 2,211,616 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | dos pasadas de `measure.py` el 2026-12-16, con un umbral de 2.0 en lugar de 0.9, porque un proceso de otro usuario mantuvo un procesador todo el tiempo: de 21:31 a 22:18 sobre `266200d`, con una carga de 1.7 a 5.2 en las líneas de su registro, y de 22:43 a 22:51 sobre `64273bf` para las fases `crates` e `install`, con 1.3 a 6.6; y una tercera el 2026-12-17 de 00:24 a 00:26 sobre `e40c674` para la fase `crates`, con 2.0 a 3.1. Las 36 esperas alcanzaron el umbral, la más larga tras 105 segundos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

El benchmark y las fases `pause`, `pages`, `interface` y `playground` se midieron con `measure.py`
del repositorio sobre el commit `266200d`, desde un worktree propio en el que no se editó nada. Los
commits posteriores solo cambian el camino de cargo, así que la fase `install` se midió sobre
`64273bf` y la fase `crates` una vez más sobre `e40c674`, cuyo código es el final; la biblioteca
estándar preparada es la misma en ambos, comprobado por su hash. Cada tabla da el valor más bajo y
el más alto de tres ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la
tabla de la preparación única, con un valor por ejecución, la tabla de la fase `pause`, con 15
arranques por línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas
se quitaron de la caché de páginas antes de cada ejecución del benchmark. Las fases `written`,
`older_written`, `reread`, `starts`, `long` y `endurance` no se ejecutaron. La salida en bruto está
en `research/2026-12-16-0.1.19/measurement/`. Una configuración de cargo de 400 MiB se midió aparte,
véase el registro de cambios.

### Peticiones en la 0.1.19

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.18 y tres contra la 0.1.19,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, así que
cada ejecución conservada se encontró con 1.03 a 1.05 procesadores de otros procesos, igual para
ambos programas. Ninguna línea de Rusterpret difiere más de lo que difieren entre sí las ejecuciones
de un mismo programa, salvo el formulario de un caso ya guardado, 0.02 ms más bajo en la 0.1.19. La
línea de Rust nativo está 0.02 ms más alta; no ejecuta código de Rusterpret.

| Medición | Muestras por ejecución | Mediana 0.1.18 | 0.1.18 p95 | Mediana 0.1.19 | 0.1.19 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.868 a 7.553 | 7.698 a 10.727 | 6.836 a 7.154 | 9.835 a 11.049 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.929 a 37.304 | 50.232 a 51.398 | 36.201 a 44.118 | 47.360 a 51.601 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.162 a 0.174 | 0.187 a 0.241 | 0.145 a 0.172 | 0.173 a 0.236 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.623 a 6.699 | 7.449 a 8.515 | 6.571 a 6.719 | 7.415 a 8.530 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.053 a 8.445 | 8.973 a 10.890 | 8.200 a 8.316 | 8.881 a 9.620 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.262 a 10.313 | 11.068 a 14.730 | 10.246 a 10.512 | 11.418 a 14.889 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.729 a 39.308 | 46.619 a 50.404 | 36.356 a 38.986 | 45.457 a 48.193 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.626 a 25.791 | 35.181 a 35.337 | 25.379 a 25.781 | 27.090 a 35.673 |
| Petición `fib(27)`, interpretada | 30 | 33.873 a 35.039 | 36.236 a 58.966 | 33.807 a 34.144 | 35.342 a 38.500 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.607 a 0.627 | 0.615 a 0.636 | 0.630 a 0.641 | 0.638 a 0.650 |
| Petición detenida por el límite de pasos | 10 | 526.208 a 547.323 | 529.410 a 551.441 | 521.360 a 529.651 | 538.103 a 542.007 |

| Medición | Muestras por ejecución | Mediana 0.1.18 | 0.1.18 p95 | Mediana 0.1.19 | 0.1.19 p95 | Más alto 0.1.19 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 55.917 a 56.012 | 57.214 a 89.390 | 55.902 a 55.982 | 66.971 a 78.118 | 89.446 a 111.512 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.407 a 0.430 | 0.497 a 0.550 | 0.392 a 0.402 | 0.518 a 0.715 | 0.917 a 0.989 |
| Lista leída del almacén | 300 | 0.372 a 0.388 | 0.402 a 0.437 | 0.371 a 0.384 | 0.413 a 0.472 | 0.684 a 0.702 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.18 | Más bajo y más alto 0.1.18 | Mediana 0.1.19 | Más bajo y más alto 0.1.19 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.4 | 35.0 a 828.7 | 36.3 | 35.2 a 47.0 |
| 0.2 segundos | 27.8 | 26.6 a 41.6 | 27.5 | 25.5 a 41.4 |
| 0.5 segundos | 27.1 | 25.5 a 40.9 | 27.3 | 26.5 a 43.1 |
| 1.0 segundos | 27.2 | 26.3 a 41.4 | 27.8 | 26.6 a 41.3 |

### Páginas normales en la 0.1.19

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.18 | Pasos por petición, 0.1.19 | Mediana 0.1.18 | Mediana 0.1.19 | 0.1.19 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.146 a 0.183 | 0.161 a 0.197 | 0.187 a 0.242 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.218 a 0.262 | 0.215 a 0.227 | 0.263 a 0.329 | 0.34 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.320 a 0.353 | 0.314 a 0.336 | 0.410 a 0.566 | 0.52 a 0.54 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.378 a 0.385 | 0.384 a 0.387 | 0.456 a 0.668 | 1.37 a 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 a 0.423 | 0.373 a 0.377 | 0.629 a 0.642 | 1.66 a 1.74 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.461 a 0.513 | 0.468 a 0.482 | 0.545 a 0.811 | 1.95 a 1.99 |
| `system.rs` | 101 | 39775 a 39887 | 39692 a 39925 | 0.491 a 0.496 | 0.495 a 0.525 | 0.543 a 0.884 | 1.30 a 1.34 |
| `details.rs` | 212 | 83337 | 83337 | 0.849 a 0.906 | 0.856 a 0.906 | 0.950 a 1.006 | 4.73 a 4.83 |
| `collections.rs` | 127 | 130905 | 130905 | 1.069 a 1.114 | 1.072 a 1.116 | 1.194 a 1.258 | 5.48 a 5.56 |
| `math.rs` | 189 | 392548 | 392548 | 3.456 a 3.540 | 3.434 a 3.482 | 3.563 a 4.521 | 26.71 a 28.26 |
| `integers.rs` | 214 | 1148961 | 1148961 | 9.061 a 9.215 | 9.181 a 9.220 | 10.215 a 10.682 | 83.03 a 88.62 |

### La misma llamada por cuatro vías en la 0.1.19

Tres ejecuciones de la fase `interface` solo con la 0.1.19: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.306 a 0.364 | 0.391 a 0.422 | 0.757 a 0.814 |
| API HTTP: run | `/small` | 8 | 2000 | 0.382 a 0.411 | 0.437 a 0.483 | 0.597 a 0.709 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.390 a 0.433 | 0.423 a 0.468 | 0.590 a 0.925 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.102 a 0.117 | 0.109 a 0.196 | 0.169 a 0.275 |
| Navegador: GET | `/large` | 196 | 2000 | 0.566 a 0.568 | 0.596 a 0.606 | 1.208 a 1.316 |
| API HTTP: run | `/large` | 196 | 2000 | 0.620 a 0.625 | 0.695 a 0.700 | 1.200 a 1.265 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.644 a 0.649 | 0.703 a 0.740 | 1.119 a 1.355 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.311 a 0.313 | 0.537 a 0.609 | 0.644 a 0.721 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.045 a 7.291 | 0.096 a 0.135 | 0.248 a 38.358 | 6.938 a 7.144 |
| API HTTP | `/small` | 7.048 a 7.649 | 0.382 a 0.518 | 0.635 a 27.899 | 6.629 a 7.155 |
| MCP sobre HTTP | `/small` | 7.277 a 7.704 | 0.426 a 0.541 | 0.828 a 21.422 | 6.822 a 7.157 |
| MCP sobre la entrada estándar | `/small` | 6.740 a 6.954 | 0.119 a 0.126 | 0.241 a 1.838 | 6.608 a 6.822 |
| Navegador | `/large` | 37.144 a 37.455 | 0.163 a 0.212 | 0.292 a 16.293 | 36.941 a 37.177 |
| API HTTP | `/large` | 37.133 a 37.244 | 0.777 a 0.794 | 1.033 a 1.067 | 36.338 a 36.471 |
| MCP sobre HTTP | `/large` | 37.178 a 37.321 | 0.822 a 0.838 | 1.012 a 1.074 | 36.320 a 36.483 |
| MCP sobre la entrada estándar | `/large` | 37.459 a 40.386 | 0.225 a 0.237 | 0.357 a 3.641 | 37.085 a 40.156 |

### El playground en la 0.1.19

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.020 a 8.367 | 8.796 a 10.389 | 8.916 a 10.750 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.052 a 71.851 | 73.829 a 85.278 | 75.114 a 86.258 |
| Una vista previa sin cambios | 2000 | 0.457 a 0.557 | 0.623 a 0.782 | 1.026 a 1.236 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.868 a 24.162 | 26.551 a 32.457 | 34.931 a 37.042 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.681 a 11.402 | 11.477 a 13.871 | 12.237 a 16.918 |
| La primera vista previa tras un reinicio | 15 | 71.285 a 73.785 | 85.226 a 87.815 | 87.681 a 89.737 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.370 a 0.435 | 0.463 a 0.553 | 0.889 a 1.015 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.261 a 24.236 | 26.120 a 34.193 | 33.854 a 36.207 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.6 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.9 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.5 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.2 a 144.7 MiB |
| El propio playground con 15 sesiones | 1 | 29.5 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.19

El proyecto de la primera crate, `strsim` 0.11.1 desde una fuente de directorio: tres ejecuciones de
la fase `crates` sobre `e40c674`, solo con la 0.1.19, cada una junto a 1.02 a 1.04 procesadores de
otros procesos. Las medianas están donde las tiene la sección de la 0.1.18: un arranque posterior
295.76 a 308.68 ms junto a 301.00 a 308.59 ms, la primera petición tras un cambio de `Cargo.toml`
296.80 a 298.35 ms junto a 293.55 a 298.41 ms, una petición sin cambios 0.39 a 0.49 ms junto a 0.39
a 0.51 ms. Los dos programas no se ejecutaron por turnos en este proyecto.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 479.56 a 509.10 | 479.56 a 509.10 | 479.56 a 509.10 |
| De él, la preparación de las dependencias, según el registro | 1 | 470.00 a 501.00 | 470.00 a 501.00 | 470.00 a 501.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 295.76 a 308.68 | 297.48 a 309.51 | 297.48 a 309.51 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 288.00 a 294.00 | 290.00 a 299.00 | 290.00 a 299.00 |
| Una petición sin cambios | 2000 | 0.39 a 0.49 | 0.51 a 0.58 | 36.54 a 37.66 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.30 a 7.55 | 7.81 a 8.63 | 11.49 a 86.53 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 296.80 a 298.35 | 304.48 a 305.36 | 305.76 a 311.33 |

### Una instalación nueva en Linux en la 0.1.19

Una instalación nueva del checkout en `64273bf`, tres ejecuciones: rustup, la toolchain,
`cargo install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.7 s | 0.6 s |
| La toolchain, descargada e instalada | 18.3 s | 19.1 s | 18.1 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 12.7 s | 12.5 s | 12.8 s |
| Tamaño del comando instalado | 2,291,792 bytes | 2,291,712 bytes | 2,291,616 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.74 s | 15.07 s | 15.05 s |
| De él, la preparación de la biblioteca estándar | 14.72 s | 15.05 s | 15.04 s |
| Tamaño de la carpeta de caché después | 105,983,658 bytes | 105,983,699 bytes | 105,983,698 bytes |
| Primera petición tras el primer arranque, `/calculator` | 114.99 ms | 112.50 ms | 118.53 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.60 a 31.72 | 31.88 a 40.21 | 48.78 a 49.67 | 51.28 a 56.60 |
| Petición sin cambios de la página preparada | 2000 | 0.290 | 0.353 a 0.366 | 0.376 a 0.508 | 0.533 a 0.572 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.248 a 6.309 | 8.571 a 9.345 | 22.722 a 22.868 | 24.054 a 29.580 |
| El guardado en sí | 200 | 0.139 a 0.157 | 42.975 a 150.714 | 0.152 a 0.192 | 0.172 a 0.263 |
| Desde antes del guardado hasta la respuesta | 200 | 6.435 a 6.490 | 49.783 a 160.434 | 22.881 a 23.083 | 24.216 a 32.448 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.9 a 93.1 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 152.8 a 163.3 MiB |  |

### Memoria con 24 páginas en la 0.1.19

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.18, servidor | 0.1.19, servidor | 0.1.18, proceso de análisis | 0.1.19, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.0 MiB | 27.1 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 119.3 MiB | 121.5 MiB |
| la primera edición de cada página | 82.1 MiB | 82.1 MiB | 133.7 MiB | 132.9 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 135.7 MiB | 134.8 MiB |

## 0.1.18

Medido el 2026-12-16 en la máquina Linux descrita en 0.0.3, con la misma toolchain que la 0.1.17. Lo
que cambió en el camino de una petición: antes de cada llamada de cargo el servidor mira los
archivos que cargo lee, desde la carpeta servida hasta la raíz, y un `Cargo.toml` por encima de la
carpeta servida y `Cargo.lock` están en la marca de un proyecto, lo que cuesta unas pocas llamadas
de `stat` en cada petición a un proyecto; cada llamada de cargo la inicia un guardián, un shell; y
los ajustes de una configuración salen de una sola llamada `cargo config get`, donde la 0.1.17 hacía
una o dos. La 0.1.18 se compara con la 0.1.17 tal como se instala desde crates.io, por turnos en el
benchmark y en las fases `pause` y `pages`, donde `measure.py` ejecuta ambos programas, y de nuevo
por turnos en la fase `crates`, con `side.py`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-48, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-10 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,211,920 bytes, la compilación del commit `4f539ea` que se midió |
| Comparado con | `rusterpret` 0.1.17 tal como se instala desde crates.io, 2,146,520 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-16 de 17:58 a 18:47, con una carga de 1.9 a 3.0 en las líneas de su registro, con un umbral de 2.0 en lugar de 0.9: un proceso de otro usuario ocupó un procesador durante toda la pasada. Las 30 esperas alcanzaron el umbral, la más larga tras 30 s; cada ejecución del benchmark se repitió dos veces por ese proceso, y las ejecuciones conservadas se encontraron con 1.03 a 1.04 procesadores de otros procesos. Las ejecuciones de ambos programas por turnos en la fase `crates` siguieron desde las 19:05 |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo en esta sección se midió con `measure.py` del repositorio sobre el commit `4f539ea`, desde un
worktree propio en el que no se editó nada; de los commits posteriores uno cambia código, `058c277`,
que describe la parte sobre un proyecto. Cada tabla da el valor más bajo y el más alto de tres
ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la
preparación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por
línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas se sacaron de
la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `older_written`,
`reread`, `starts`, `long` y `endurance` no se ejecutaron, y la biblioteca local de la 0.1.17 no se
midió de nuevo. La salida sin procesar está en `research/2026-12-16-0.1.18/measurement/`. Una
primera pasada en la noche anterior corrió en parte sobre código que se estaba reescribiendo en el
mismo checkout y no se usa; el registro de cambios dice lo que enseñó.

### Peticiones en la 0.1.18

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.17 y tres contra la 0.1.18,
por turnos. El proceso de otro usuario mantuvo ocupado un procesador durante toda la pasada, así que
cada ejecución se encontró con 1.03 a 1.04 procesadores de otros procesos, ambos programas por
igual. Ninguna línea difiere en más de lo que difieren entre sí las ejecuciones de un programa,
salvo el formulario para un caso ya guardado, 0.03 ms más alto en las tres ejecuciones; no se buscó
su causa.

| Medición | Muestras por ejecución | Mediana 0.1.17 | 0.1.17 p95 | Mediana 0.1.18 | 0.1.18 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.859 a 7.319 | 7.756 a 10.048 | 6.977 a 7.391 | 9.929 a 10.335 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 36.309 a 36.555 | 50.040 a 55.198 | 35.360 a 36.956 | 50.124 a 51.753 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.158 a 0.189 | 0.223 a 0.243 | 0.159 a 0.187 | 0.186 a 0.232 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.492 a 6.697 | 8.897 a 9.081 | 6.393 a 6.574 | 7.461 a 7.741 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.121 a 8.346 | 8.925 a 9.358 | 8.179 a 8.222 | 9.210 a 9.642 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.279 a 10.340 | 11.061 a 15.410 | 10.233 a 10.402 | 13.178 a 15.788 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.049 a 37.330 | 44.071 a 50.190 | 36.579 a 37.181 | 45.463 a 48.805 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.077 a 25.823 | 27.177 a 34.847 | 25.171 a 25.700 | 27.168 a 34.926 |
| Petición `fib(27)`, interpretada | 30 | 33.427 a 33.624 | 34.812 a 40.551 | 34.271 a 34.769 | 35.487 a 47.169 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.584 a 0.632 | 0.593 a 0.638 | 0.580 a 0.596 | 0.584 a 0.602 |
| Petición detenida por el límite de pasos | 10 | 519.788 a 526.373 | 522.226 a 552.320 | 524.723 a 529.324 | 535.003 a 550.894 |

| Medición | Muestras por ejecución | Mediana 0.1.17 | 0.1.17 p95 | Mediana 0.1.18 | 0.1.18 p95 | Más alto 0.1.18 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 55.925 a 55.942 | 66.986 a 67.151 | 55.928 a 55.942 | 66.985 a 67.036 | 89.211 a 100.402 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.390 a 0.411 | 0.477 a 0.700 | 0.425 a 0.432 | 0.556 a 0.755 | 0.942 a 1.050 |
| Lista leída del almacén | 300 | 0.375 a 0.409 | 0.432 a 0.674 | 0.368 a 0.376 | 0.393 a 0.420 | 0.458 a 0.700 |

La primera petición tras una pausa, 15 arranques por línea.

| Pausa antes de la primera petición | Mediana 0.1.17 | Más bajo y más alto 0.1.17 | Mediana 0.1.18 | Más bajo y más alto 0.1.18 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.5 | 34.8 a 945.7 | 37.3 | 35.1 a 50.9 |
| 0.2 segundos | 28.6 | 26.1 a 43.1 | 26.8 | 25.4 a 41.0 |
| 0.5 segundos | 27.2 | 25.2 a 42.6 | 26.7 | 25.8 a 39.7 |
| 1.0 segundos | 27.9 | 25.9 a 44.5 | 27.1 | 25.1 a 41.5 |

### Páginas normales en la 0.1.18

Las páginas de las pruebas, cada una pedida 2,000 veces.

| Programa | Líneas | Pasos por petición, 0.1.17 | Pasos por petición, 0.1.18 | Mediana 0.1.17 | Mediana 0.1.18 | 0.1.18 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.168 a 0.194 | 0.165 a 0.170 | 0.187 a 0.227 | 0.04 |
| `waiting.rs` | 49 | 4980 | 4980 | 0.225 a 0.264 | 0.224 a 0.226 | 0.245 a 0.331 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9957 | 9957 | 0.313 a 0.375 | 0.332 a 0.338 | 0.569 a 0.588 | 0.50 a 0.53 |
| `abstractions.rs` | 196 | 25672 | 25672 | 0.379 a 0.427 | 0.414 a 0.423 | 0.434 a 0.643 | 1.34 a 1.38 |
| `shapes.rs` | 169 | 26525 | 26525 | 0.372 a 0.412 | 0.383 a 0.418 | 0.636 a 0.656 | 1.70 a 1.80 |
| `numbers.rs` | 72 | 35693 | 35693 | 0.465 a 0.489 | 0.468 a 0.469 | 0.600 a 0.817 | 1.85 a 1.88 |
| `system.rs` | 101 | 39664 a 39901 | 39745 a 39930 | 0.502 a 0.539 | 0.493 a 0.525 | 0.546 a 0.869 | 1.31 a 1.32 |
| `details.rs` | 212 | 83337 | 83337 | 0.827 a 0.870 | 0.849 a 0.859 | 0.925 a 0.978 | 4.63 a 4.74 |
| `collections.rs` | 127 | 130905 | 130905 | 1.055 a 1.095 | 1.062 a 1.067 | 1.169 a 1.216 | 5.44 a 5.50 |
| `math.rs` | 189 | 392548 | 392548 | 3.364 a 3.449 | 3.415 a 3.443 | 4.304 a 4.553 | 24.09 a 25.23 |
| `integers.rs` | 214 | 1148961 | 1148961 | 8.955 a 9.071 | 9.026 a 9.070 | 10.148 a 10.301 | 81.60 a 85.81 |

### La misma llamada por cuatro vías en la 0.1.18

Tres ejecuciones de la fase `interface` solo con la 0.1.18: la misma página pedida 2,000 veces y
cambiada 200 veces por cada camino.

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.303 a 0.316 | 0.379 a 0.400 | 0.657 a 0.794 |
| API HTTP: run | `/small` | 8 | 2000 | 0.375 a 0.419 | 0.409 a 0.457 | 0.580 a 0.845 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.399 a 0.439 | 0.456 a 0.499 | 0.596 a 0.681 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.100 a 0.115 | 0.110 a 0.212 | 0.171 a 0.294 |
| Navegador: GET | `/large` | 196 | 2000 | 0.571 a 0.621 | 0.603 a 0.972 | 1.100 a 1.307 |
| API HTTP: run | `/large` | 196 | 2000 | 0.623 a 0.717 | 0.687 a 0.848 | 1.276 a 2.103 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.649 a 0.740 | 0.721 a 0.811 | 1.147 a 1.371 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.306 a 0.315 | 0.566 a 0.689 | 0.697 a 0.783 |

La primera petición tras un cambio, con el guardado y la petición por separado.

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.023 a 7.158 | 0.125 a 0.135 | 0.226 a 5.683 | 6.889 a 7.027 |
| API HTTP | `/small` | 7.393 a 7.621 | 0.385 a 0.515 | 0.721 a 22.671 | 7.002 a 7.090 |
| MCP sobre HTTP | `/small` | 7.462 a 7.726 | 0.406 a 0.543 | 0.685 a 0.776 | 7.050 a 7.178 |
| MCP sobre la entrada estándar | `/small` | 6.749 a 6.842 | 0.113 a 0.128 | 0.281 a 25.414 | 6.613 a 6.699 |
| Navegador | `/large` | 36.852 a 37.663 | 0.166 a 0.203 | 0.272 a 0.326 | 36.629 a 37.409 |
| API HTTP | `/large` | 36.205 a 37.287 | 0.656 a 0.813 | 0.934 a 1.076 | 35.556 a 36.494 |
| MCP sobre HTTP | `/large` | 36.357 a 36.925 | 0.732 a 0.830 | 0.996 a 1.201 | 35.612 a 36.088 |
| MCP sobre la entrada estándar | `/large` | 38.173 a 39.302 | 0.242 a 0.250 | 0.379 a 0.397 | 37.951 a 39.052 |

### El playground en la 0.1.18

Tres ejecuciones de la fase `playground`, con 15 sesiones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.195 a 8.590 | 8.771 a 9.144 | 9.364 a 11.359 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.324 a 72.946 | 76.786 a 86.262 | 81.731 a 86.664 |
| Una vista previa sin cambios | 2000 | 0.435 a 0.573 | 0.530 a 0.770 | 0.928 a 1.263 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.837 a 23.898 | 26.762 a 27.780 | 35.158 a 37.870 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.431 a 11.495 | 11.672 a 12.274 | 11.881 a 12.275 |
| La primera vista previa tras un reinicio | 15 | 70.395 a 70.966 | 72.977 a 86.074 | 76.161 a 87.042 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.369 a 0.370 | 0.455 a 0.465 | 0.871 a 0.980 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 22.833 a 23.171 | 25.507 a 26.494 | 33.282 a 34.220 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.5 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.7 a 96.8 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.3 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 144.1 a 144.6 MiB |
| El propio playground con 15 sesiones | 1 | 29.4 MiB |

### Un proyecto con una biblioteca de crates.io en la 0.1.18

El proyecto de la primera crate, `strsim` 0.11.1 desde una fuente de directorio. Primero las tres
ejecuciones de la fase `crates` sobre `4f539ea`. Luego ambos programas por turnos sobre el mismo
proyecto, tres ejecuciones cada uno, a las 19:00, mientras ningún otro hilo del desarrollador
compilaba y las ejecuciones se encontraron con 1.05 a 1.23 procesadores de otros procesos. Un
arranque posterior y un cambio de `Cargo.toml` tardan de 10 a 20 ms más que en la 0.1.17: una
llamada más de cargo, que nombra las dependencias de ruta antes de resolver nada, y un shell
alrededor de cada llamada. Una petición sin cambios al proyecto tardó de 0.45 a 0.51 ms junto a 0.38
ms: por cada archivo vigilado que falta, el servidor preguntaba dos veces al sistema.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 468.00 a 497.83 | 468.00 a 497.83 | 468.00 a 497.83 |
| De él, la preparación de las dependencias, según el registro | 1 | 459.00 a 488.00 | 459.00 a 488.00 | 459.00 a 488.00 |
| Los arranques posteriores sobre el mismo proyecto | 4 | 301.00 a 308.59 | 307.02 a 316.80 | 307.02 a 316.80 |
| De ellos, la preparación de las dependencias, según el registro | 4 | 288.00 a 296.00 | 292.00 a 308.00 | 292.00 a 308.00 |
| Una petición sin cambios | 2000 | 0.39 a 0.51 | 0.50 a 0.59 | 37.76 a 38.96 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.38 a 7.79 | 8.06 a 8.54 | 11.28 a 29.69 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 293.55 a 298.41 | 301.37 a 309.17 | 301.89 a 311.02 |

| Medición, mediana | 0.1.17 | `4f539ea` |
| --- | ---: | ---: |
| El primer arranque sobre el proyecto | 396.05 a 799.81 | 459.86 a 531.92 |
| Los arranques posteriores sobre el mismo proyecto | 282.92 a 297.65 | 299.97 a 310.38 |
| De ellos, la preparación de las dependencias, según el registro | 276.00 a 279.00 | 288.00 a 291.00 |
| Una petición sin cambios | 0.38 | 0.45 a 0.51 |
| Guardar y `GET` tras un cambio de la página | 7.58 a 7.86 | 7.39 a 7.69 |
| Guardar y `GET` tras un cambio de `Cargo.toml` | 282.17 a 286.47 | 298.83 a 301.51 |

El commit `058c277` pregunta por eso una vez por archivo vigilado y no cambia nada más. Solo se
midió bajo la carga de otros: los tres programas por turnos de 19:05 a 19:26 se encontraron con la
compilación de otro agente, con 1.05 a 4.64 procesadores de otros procesos en una ejecución, y las
líneas de un programa se dispersan más de lo que difieren los programas. La tabla es una
observación, no una comparación, y no se repitió en una máquina tranquila.

| Medición, mediana | 0.1.17 | `4f539ea` | `058c277` |
| --- | ---: | ---: | ---: |
| El primer arranque sobre el proyecto | 452.45 a 558.24 | 465.36 a 511.70 | 463.11 a 549.16 |
| Los arranques posteriores sobre el mismo proyecto | 273.27 a 298.05 | 289.42 a 312.34 | 306.61 a 326.68 |
| De ellos, la preparación de las dependencias, según el registro | 259.00 a 281.00 | 281.00 a 295.00 | 289.00 a 304.00 |
| Una petición sin cambios | 0.39 a 0.49 | 0.43 a 0.55 | 0.39 a 0.42 |
| Guardar y `GET` tras un cambio de la página | 7.00 a 28.91 | 7.02 a 7.81 | 6.80 a 7.11 |
| Guardar y `GET` tras un cambio de `Cargo.toml` | 281.37 a 285.09 | 300.36 a 314.35 | 294.35 a 301.28 |

### Una instalación nueva en Linux en la 0.1.18

Una instalación nueva del checkout en `4f539ea`, tres ejecuciones: rustup, la toolchain,
`cargo install`, el primer arranque y después las peticiones de dos páginas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.8 s | 0.7 s |
| La toolchain, descargada e instalada | 47.1 s | 20.9 s | 19.5 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 12.3 s | 12.4 s | 12.3 s |
| Tamaño del comando instalado | 2,216,576 bytes | 2,216,432 bytes | 2,216,568 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.97 s | 14.51 s | 14.77 s |
| De él, la preparación de la biblioteca estándar | 14.96 s | 14.50 s | 14.77 s |
| Tamaño de la carpeta de caché después | 105,760,261 bytes | 105,760,423 bytes | 105,759,893 bytes |
| Primera petición tras el primer arranque, `/calculator` | 124.52 ms | 122.24 ms | 115.63 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.76 a 31.18 | 33.79 a 37.78 | 49.52 a 50.13 | 51.57 a 58.81 |
| Petición sin cambios de la página preparada | 2000 | 0.290 a 0.295 | 0.354 a 0.375 | 0.445 a 0.505 | 0.471 a 0.532 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.221 a 6.398 | 6.979 a 8.564 | 22.573 a 22.820 | 23.380 a 31.524 |
| El guardado en sí | 200 | 0.085 a 0.153 | 0.146 a 183.817 | 0.079 a 0.162 | 0.169 a 45.421 |
| Desde antes del guardado hasta la respuesta | 200 | 6.313 a 6.564 | 7.165 a 191.452 | 22.761 a 23.003 | 23.499 a 68.160 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.9 a 93.0 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 160.1 a 162.2 MiB |  |

### Memoria con 24 páginas en la 0.1.18

Una carpeta de 24 páginas, cada una pedida una vez y editada dos veces, una ejecución por versión.

| Después de | 0.1.17, servidor | 0.1.18, servidor | 0.1.17, proceso de análisis | 0.1.18, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 27.1 MiB | 26.9 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 127.7 MiB | 117.9 MiB |
| la primera edición de cada página | 82.0 MiB | 82.1 MiB | 133.9 MiB | 123.7 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 136.4 MiB | 135.0 MiB |

## 0.1.17

Medido el 2026-12-05 y el 2026-12-06 en la máquina Linux descrita en la 0.0.3, con la misma
toolchain y tras el mismo arranque de la máquina que la 0.1.16, el reinicio del 2026-12-05 a las
05:31. Lo que cambió en el camino de una petición: un proyecto puede nombrar sus propias bibliotecas
con un `path`, y el proceso de análisis las compila él mismo; cada preparación comprueba la página,
y cada crate fuera de la toolchain cuya comprobación el proceso de análisis aún no guarda, en busca
de lo que el intérprete no ejecutaría como lo hace el programa nativo: una función que ejecuta el
cargador, ensamblador, un nombre de símbolo fijo, una biblioteca nativa y un asignador global en
cualquier crate; y un servidor sin la interfaz pide a cargo la tabla `env` de su configuración en
cada preparación de las dependencias. La 0.1.17 se compara con la 0.1.16 tal como se instala desde
crates.io: por turnos en el benchmark y en las fases `starts`, `pause` y `pages`, donde `measure.py`
ejecuta los dos programas, otra vez por turnos en las fases `interface` y `crates`, con `side.py`
junto a la salida en bruto, y con la sección de la 0.1.16 para `playground` e `install`. La 0.1.16
no sirve ningún proyecto con una biblioteca local, así que esa parte se compara con `e8ab26d`, el
mismo código antes de las comprobaciones nombradas arriba.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-05 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 2,141,872 bytes, la compilación del commit `14eee82` que se midió; el código final da 2,146,264 bytes |
| Comparado con | `rusterpret` 0.1.16 tal como se instala desde crates.io, 1,945,224 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada de `measure.py` el 2026-12-05 de 21:27 a 22:11, con una carga de 0.12 a 1.96 en las líneas de su registro; las 25 esperas a una carga por debajo de 0.9 la alcanzaron, la más larga tras 55 s, y las ejecuciones conservadas encontraron de 0.02 a 0.04 procesadores de otros procesos. Las fases `interface` y `crates` con los dos programas por turnos de 22:46 a 23:11, con una carga de 0.00 a 1.31. El 2026-12-06 la fase `crates` junto a una compilación sin una llamada de 03:42 a 03:43 y con tres programas por turnos de 04:21 a 04:22, con una carga de 0.26 a 0.90, y la fase `install` otra vez de 03:43 a 03:54 y de 04:12 a 04:16; durante la pasada de las 03:43 otro proyecto de la máquina compilaba, con una carga de hasta 7.46 |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo en esta sección se midió con `measure.py` del repositorio sobre el commit `14eee82`, salvo que
una parte nombre otro programa. Después, el commit `1ab95cf` cambió cómo se lee la línea de órdenes,
una vez al arrancar el programa; no se repitió ninguna fase por eso, y la última pasada de la fase
`install` compila el código final. Cada tabla da el valor más bajo y el más alto de tres
ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la
instalación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por
línea, la de 24 páginas, con una ejecución por versión, y las tablas de la biblioteca local, que
dicen lo que contienen. Las bibliotecas preparadas se sacaron de la caché de páginas antes de cada
ejecución del benchmark. Las fases `written`, `older_written`, `reread`, `long` y `endurance` no se
ejecutaron, como en la 0.1.16. La salida en bruto está en `research/2026-12-05-0.1.17/measurement/`
y, para la biblioteca local, en `research/2026-12-05-local-library/results/`.

En la pasada y en las ejecuciones del 2026-12-05 posteriores la carpeta de resultados estaba dentro
del checkout, contra la regla de `CONTRIBUTING.md`. Para la fase `install` eso cambió lo que se
instaló, como dice su parte, y la fase se ejecutó otra vez fuera del checkout; también la fase
`crates`, cuyo proyecto está en esa carpeta, con tiempos que coinciden con las ejecuciones dentro de
ella. `measure.py` se detiene ahora cuando su carpeta de resultados está dentro del checkout.

### Peticiones en la 0.1.17

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.16 y tres contra la 0.1.17,
por turnos, cada una con 0.03 a 0.04 procesadores de otros procesos.

| Medición | Muestras por ejecución | Mediana 0.1.16 | 0.1.16 p95 | Mediana 0.1.17 | 0.1.17 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.596 a 6.736 | 7.836 a 10.871 | 6.647 a 7.210 | 8.263 a 10.576 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.930 a 37.199 | 48.677 a 53.470 | 35.930 a 36.800 | 49.664 a 57.332 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.168 a 0.184 | 0.230 a 0.243 | 0.144 a 0.185 | 0.171 a 0.260 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.382 a 6.529 | 7.248 a 9.520 | 6.503 a 6.554 | 7.808 a 9.151 |
| Petición tras una edición, programa de 59 líneas | 300 | 7.995 a 8.093 | 9.306 a 11.208 | 8.069 a 8.233 | 8.752 a 11.625 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.359 a 10.563 | 11.218 a 16.102 | 10.289 a 10.349 | 11.035 a 13.611 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.172 a 36.893 | 44.627 a 45.658 | 36.411 a 36.576 | 41.340 a 43.993 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.137 a 25.620 | 27.136 a 33.628 | 25.338 a 25.633 | 26.739 a 27.289 |
| Petición `fib(27)`, interpretada | 30 | 33.472 a 33.694 | 35.061 a 39.476 | 33.521 a 34.711 | 34.757 a 35.933 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.570 a 0.593 | 0.580 a 0.600 | 0.594 a 0.602 | 0.600 a 0.610 |
| Petición detenida por el límite de pasos | 10 | 514.370 a 520.456 | 522.161 a 529.299 | 514.971 a 517.280 | 525.097 a 530.594 |

- **Cada línea menos dos se solapó en la mediana con el rango de la 0.1.16.** La respuesta con un
  diagnóstico quedó justo por debajo, de 10.289 a 10.349 ms frente a 10.359 a 10.563 ms, y el
  `fib(27)` nativo, el mismo código del proceso de prueba en las dos, justo por encima, de 0.594 a
  0.602 ms frente a 0.570 a 0.593 ms.
- **Una petición tras una edición quedó en el extremo superior del rango:** de 6.503 a 6.554 ms
  frente a 6.382 a 6.529 ms para el programa de 7 líneas y de 8.069 a 8.233 ms frente a 7.995 a
  8.093 ms para el programa de 59 líneas. Cada preparación comprueba ahora la página en busca de lo
  que se ejecutaría fuera del intérprete; la fase `interface` de abajo pone los dos programas uno
  junto al otro para ello.

| Medición | Muestras por ejecución | Mediana 0.1.16 | 0.1.16 p95 | Mediana 0.1.17 | 0.1.17 p95 | Más alto 0.1.17 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 67.062 a 67.137 | 77.629 a 78.374 | 67.027 a 67.123 | 69.020 a 78.322 | 79.093 a 112.814 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.400 a 0.429 | 0.540 a 0.747 | 0.418 a 0.432 | 0.728 a 0.769 | 1.033 a 1.343 |
| Lista leída del almacén | 300 | 0.374 a 0.408 | 0.411 a 0.461 | 0.381 a 0.417 | 0.412 a 0.470 | 0.473 a 0.733 |

La primera petición, enviada un rato después de imprimir la dirección, medida por la fase `pause`:
15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.16 | Más bajo y más alto 0.1.16 | Mediana 0.1.17 | Más bajo y más alto 0.1.17 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.3 | 33.7 a 955.6 | 35.3 | 34.1 a 42.7 |
| 0.2 segundos | 26.7 | 25.5 a 39.5 | 26.6 | 24.1 a 39.1 |
| 0.5 segundos | 26.8 | 25.6 a 29.2 | 27.0 | 25.6 a 40.3 |
| 1.0 segundos | 27.6 | 25.8 a 40.3 | 26.8 | 26.0 a 41.5 |

- **La primera petición tarda lo mismo que en la 0.1.16,** con 0.8 ms de diferencia como máximo en
  la mediana. Una primera petición de la 0.1.16 sin pausa tardó 955.6 ms.

### Páginas normales en la 0.1.17

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de prueba, medidos 2,000
veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.16 | Pasos por petición, 0.1.17 | Mediana 0.1.16 | Mediana 0.1.17 | 0.1.17 p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.177 a 0.191 | 0.165 a 0.168 | 0.204 a 0.226 | 0.03 a 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.218 a 0.232 | 0.215 a 0.261 | 0.289 a 0.336 | 0.32 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.326 a 0.366 | 0.314 a 0.332 | 0.370 a 0.556 | 0.49 a 0.50 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 a 0.431 | 0.367 a 0.414 | 0.407 a 0.452 | 1.31 a 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.381 a 0.385 | 0.370 a 0.408 | 0.468 a 0.623 | 1.61 a 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.472 a 0.477 | 0.451 a 0.456 | 0.500 a 0.555 | 1.79 a 1.92 |
| `system.rs` | 101 | 39,785 a 39,915 | 39,743 a 39,915 | 0.497 a 0.538 | 0.485 a 0.532 | 0.554 a 0.574 | 1.26 a 1.28 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 a 0.871 | 0.823 a 0.852 | 0.920 a 1.006 | 4.37 a 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.080 a 1.089 | 1.044 a 1.061 | 1.193 a 1.253 | 5.13 a 5.44 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.457 a 3.498 | 3.359 a 3.399 | 3.772 a 4.472 | 24.76 a 26.60 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.125 a 9.247 | 8.687 a 9.048 | 10.021 a 10.326 | 77.77 a 82.37 |

- **Seis programas se solapan con el rango de la 0.1.16 y cinco responden por debajo:** `doubled.rs`
  con 0.165 a 0.168 ms frente a 0.177 a 0.191 ms, y `numbers.rs`, `collections.rs`, `math.rs` e
  `integers.rs`, cuyos rangos terminan por debajo de donde empiezan los de la 0.1.16. Cada programa
  da el mismo número de pasos; `system.rs` inicia su `HashMap` con bytes aleatorios en las dos
  versiones. No se investigó por qué estos cinco quedan más abajo.

### La misma llamada por cuatro vías en la 0.1.17

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` de 8 líneas y
`abstractions.rs` de 196 líneas, consultados por cuatro vías por un cliente en Python. La fase solo
mide el programa nuevo. En la pasada se ejecutó de 21:47 a 21:50, con 0.02 procesadores de otros
procesos.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.341 a 0.343 | 0.424 a 0.448 | 0.755 a 0.998 |
| API HTTP: run | `/small` | 8 | 2000 | 0.399 a 0.473 | 0.432 a 0.550 | 0.597 a 0.801 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.431 a 0.475 | 0.465 a 0.561 | 0.647 a 0.873 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.118 a 0.138 | 0.126 a 0.262 | 0.165 a 0.317 |
| Navegador: GET | `/large` | 196 | 2000 | 0.592 a 0.672 | 0.689 a 0.727 | 1.201 a 1.396 |
| API HTTP: run | `/large` | 196 | 2000 | 0.649 a 0.650 | 0.749 a 0.762 | 1.141 a 1.223 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.678 a 0.682 | 0.763 a 0.782 | 1.327 a 1.480 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.330 a 0.337 | 0.360 a 0.571 | 0.642 a 0.738 |

La primera petición tras un cambio, 200 cambios por ejecución, con el guardado y la petición medidos
por separado:

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 7.095 a 7.268 | 0.084 a 0.099 | 2.447 a 25.195 | 6.996 a 7.156 |
| API HTTP | `/small` | 7.373 a 7.425 | 0.392 a 0.414 | 0.851 a 21.805 | 6.984 a 7.019 |
| MCP sobre HTTP | `/small` | 7.437 a 7.798 | 0.413 a 0.558 | 0.737 a 0.799 | 7.001 a 7.242 |
| MCP sobre la entrada estándar | `/small` | 6.859 a 6.979 | 0.117 a 0.119 | 4.758 a 21.742 | 6.726 a 6.853 |
| Navegador | `/large` | 36.804 a 37.362 | 0.211 a 0.219 | 0.292 a 0.425 | 36.596 a 37.126 |
| API HTTP | `/large` | 37.460 a 37.661 | 0.789 a 0.799 | 1.063 a 1.083 | 36.699 a 36.866 |
| MCP sobre HTTP | `/large` | 37.327 a 37.763 | 0.822 a 0.834 | 1.082 a 1.136 | 36.553 a 36.930 |
| MCP sobre la entrada estándar | `/large` | 36.666 a 37.119 | 0.232 a 0.237 | 0.345 a 0.429 | 36.425 a 36.824 |

Los dos programas por turnos, tres ejecuciones cada uno, de 22:46 a 22:51, con 0.02 procesadores de
otros procesos: una página sin cambios, y la petición tras un guardado.

| Medición | Vía | Página | Mediana 0.1.16 | 0.1.16 p95 | Mediana 0.1.17 | 0.1.17 p95 |
| --- | --- | --- | ---: | ---: | ---: | ---: |
| Una página sin cambios | Navegador | `/small` | 0.339 a 0.424 | 0.436 a 0.506 | 0.358 a 0.453 | 0.410 a 0.513 |
| Una página sin cambios | API HTTP | `/small` | 0.458 a 0.500 | 0.491 a 0.580 | 0.436 a 0.463 | 0.503 a 0.538 |
| Una página sin cambios | MCP sobre HTTP | `/small` | 0.444 a 0.485 | 0.504 a 0.557 | 0.483 a 0.486 | 0.556 a 0.560 |
| Una página sin cambios | MCP sobre la entrada estándar | `/small` | 0.139 a 0.151 | 0.148 a 0.267 | 0.148 a 0.150 | 0.162 a 0.301 |
| Una página sin cambios | Navegador | `/large` | 0.615 a 0.674 | 0.683 a 0.734 | 0.610 a 0.612 | 0.688 a 0.702 |
| Una página sin cambios | API HTTP | `/large` | 0.681 a 0.737 | 0.913 a 0.938 | 0.671 a 0.672 | 0.839 a 0.916 |
| Una página sin cambios | MCP sobre HTTP | `/large` | 0.706 a 0.707 | 0.808 a 0.822 | 0.699 a 0.705 | 0.800 a 0.957 |
| Una página sin cambios | MCP sobre la entrada estándar | `/large` | 0.343 a 0.351 | 0.580 a 0.617 | 0.334 a 0.342 | 0.571 a 0.824 |
| La petición tras un guardado | Navegador | `/small` | 6.881 a 7.167 | 7.553 a 8.354 | 7.092 a 7.239 | 8.088 a 8.822 |
| La petición tras un guardado | API HTTP | `/small` | 7.059 a 7.166 | 7.467 a 8.002 | 7.223 a 7.275 | 7.986 a 8.076 |
| La petición tras un guardado | MCP sobre HTTP | `/small` | 6.979 a 7.231 | 7.481 a 8.155 | 7.269 a 7.335 | 8.148 a 8.257 |
| La petición tras un guardado | MCP sobre la entrada estándar | `/small` | 6.650 a 6.727 | 7.542 a 8.412 | 6.805 a 6.873 | 7.760 a 9.258 |
| La petición tras un guardado | Navegador | `/large` | 36.241 a 37.075 | 42.765 a 43.872 | 36.799 a 37.036 | 43.666 a 45.181 |
| La petición tras un guardado | API HTTP | `/large` | 36.505 a 36.871 | 48.155 a 49.829 | 36.638 a 36.842 | 43.825 a 50.150 |
| La petición tras un guardado | MCP sobre HTTP | `/large` | 36.646 a 37.034 | 45.499 a 46.630 | 36.492 a 37.210 | 44.016 a 49.794 |
| La petición tras un guardado | MCP sobre la entrada estándar | `/large` | 36.186 a 36.489 | 40.093 a 42.307 | 36.237 a 36.682 | 42.401 a 45.053 |

- **Tras un cambio de la página pequeña la petición tarda de 0.1 a 0.2 ms más que en la 0.1.16 por
  cada vía,** de 6.805 a 7.335 ms frente a 6.650 a 7.231 ms, y en tres de las cuatro vías los rangos
  de los dos programas no se solapan. Es la comprobación de la página en cada preparación.
- **La página grande tras un cambio se solapa con el rango de la 0.1.16 por cada vía,** y también
  una página pequeña sin cambios. Una página grande sin cambios quedó justo por debajo de la 0.1.16
  por cada vía, por 0.07 ms como máximo.
- **Un guardado tardó de 0.08 a 0.83 ms en la mediana en la pasada, y guardados sueltos de la página
  pequeña hasta 25.2 ms.** El guardado de unos 20 ms en la mediana que encontró la pasada de la
  0.1.16 no volvió.

### El playground en la 0.1.17

La fase `playground`, como en la sección de la 0.1.13, tres ejecuciones, cada una un playground para
15 sesiones sin frontera, con sus vistas previas en un segundo puerto. La página es
`examples/playground/index.rs`, de 124 líneas. Las ejecuciones encontraron de 0.02 a 0.03
procesadores de otros procesos.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 8.044 a 8.795 | 8.787 a 9.511 | 8.963 a 10.968 |
| La primera vista previa de una sesión, que prepara su página | 15 | 72.181 a 74.275 | 75.027 a 87.610 | 82.145 a 89.599 |
| Una vista previa sin cambios | 2000 | 0.434 a 0.539 | 0.534 a 0.741 | 1.088 a 1.362 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.632 a 24.174 | 26.953 a 29.178 | 35.045 a 106.459 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 11.059 a 11.641 | 12.158 a 12.257 | 12.328 a 12.989 |
| La primera vista previa tras un reinicio | 15 | 71.954 a 73.544 | 77.569 a 85.327 | 85.904 a 88.903 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.404 a 0.431 | 0.489 a 0.509 | 0.897 a 0.967 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.391 a 23.504 | 24.863 a 26.132 | 33.061 a 37.038 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.4 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.6 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 129.0 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 143.6 a 158.5 MiB |
| El propio playground con 15 sesiones | 1 | 29.1 a 29.3 MiB |

- **Una sesión arranca en 8.0 a 8.8 ms,** frente a 7.9 a 8.8 ms en la sección de la 0.1.16, y su
  primera vista previa tarda de 72.2 a 74.3 ms, frente a 71.5 a 73.7 ms. Un guardado hasta que la
  vista previa lo muestra tardó de 23.6 a 24.2 ms, frente a 24.2 a 25.2 ms, y la misma página desde
  `serve` de 23.4 a 23.5 ms en las mismas ejecuciones.
- **Una sesión ocupa 129.0 MiB en sus dos procesos tras su primera vista previa,** de 0.8 a 0.9 MiB
  más que en la 0.1.16: el servidor 32.4 MiB frente a 32.1 MiB y el proceso de análisis 96.6 MiB
  frente a 96.1 a 96.2 MiB. Tras 200 guardados una sesión ocupó 143.6 y 144.1 MiB en dos ejecuciones
  y 158.5 MiB en una, frente a 142.7 a 142.9 MiB en la 0.1.16.

### Un proyecto con una biblioteca de crates.io en la 0.1.17

La fase `crates`, como en la sección de la 0.1.15, tres ejecuciones en la pasada de 21:51 a 21:52,
con 0.02 a 0.03 procesadores de otros procesos.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 476.04 a 484.95 |  |  |
| De él, la preparación de las dependencias, según el registro | 1 | 467 a 476 |  |  |
| Los arranques posteriores sobre el mismo proyecto | 4 | 276.97 a 289.56 | 284.39 a 291.94 |  |
| De ellos, la preparación de las dependencias, según el registro | 4 | 265 a 274 | 269 a 281 |  |
| Una petición sin cambios | 2000 | 0.39 a 0.51 | 0.48 a 0.59 | 36.82 a 37.71 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.52 a 7.72 | 8.29 a 9.29 | 11.07 a 36.07 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 272.87 a 275.27 | 279.98 a 285.52 | 286.13 a 290.49 |

Las medianas de la misma fase con tres programas por turnos, tres ejecuciones cada uno, el
2026-12-06 de 04:21 a 04:22, con la carpeta de resultados fuera del checkout y 0.01 a 0.02
procesadores de otros procesos: la 0.1.16, la 0.1.17 y una compilación del código de la 0.1.17 sin
la llamada `cargo config get env`.

| Medición, mediana | 0.1.16 | 0.1.17 | 0.1.17 sin la llamada |
| --- | ---: | ---: | ---: |
| El primer arranque sobre el proyecto | 454.77 a 499.39 | 468.43 a 478.85 | 466.18 a 487.76 |
| Los arranques posteriores sobre el mismo proyecto | 267.21 a 272.82 | 273.82 a 285.10 | 263.32 a 271.56 |
| De ellos, la preparación de las dependencias, según el registro | 256 a 259 | 265 a 271 | 255 a 259 |
| Una petición sin cambios | 0.38 a 0.39 | 0.38 a 0.50 | 0.39 a 0.51 |
| Guardar y `GET` tras un cambio de la página | 7.13 a 7.21 | 7.24 a 7.77 | 7.30 a 7.52 |
| Guardar y `GET` tras un cambio de `Cargo.toml` | 263.63 a 264.40 | 273.18 a 276.23 | 262.06 a 265.42 |

- **Un arranque posterior y un cambio de `Cargo.toml` tardan unos 10 ms más que en la 0.1.16,** del
  3 al 4 por ciento: de 273.82 a 285.10 ms frente a 267.21 a 272.82 ms, y de 273.18 a 276.23 ms
  frente a 263.63 a 264.40 ms. Desde la 0.1.17 un servidor sin la interfaz pide a cargo la tabla
  `env` de su configuración en cada preparación de las dependencias, un proceso más de cargo, para
  que una página que pide un nombre de `[env]` sea rechazada y no reciba otro valor que con
  `cargo run`. La compilación sin esa llamada alcanza los tiempos de la 0.1.16, de 263.32 a 271.56
  ms y de 262.06 a 265.42 ms.
- **Un cambio de la página tarda de 7.24 a 7.77 ms,** frente a 7.13 a 7.21 ms para la 0.1.16. La
  compilación sin la llamada tardó de 7.30 a 7.52 ms, así que la llamada no es lo que paga un cambio
  de la página.
- **El primer arranque sobre el proyecto** tardó de 468 a 479 ms frente a 455 a 499 ms.
- **Dos pares medidos antes dieron la misma imagen,** con la carpeta de resultados dentro del
  checkout: la 0.1.16 y la 0.1.17 el 2026-12-05 a las 23:10 con 265.00 a 271.10 ms y 274.68 a 279.43
  ms para un arranque posterior, y la 0.1.17 y la compilación sin la llamada el 2026-12-06 a las
  03:42 con 275.34 a 283.36 ms y 267.07 a 273.95 ms (`side-by-side-22-50/` y `crates-without-env/`
  en la carpeta de la salida en bruto).

### Tus propias bibliotecas en la 0.1.17

`research/2026-12-05-local-library/probe.py` el 2026-12-05 de 21:14 a 21:16, con una carga de 0.7 a
1.2, compilaciones release, 40 peticiones de cada tipo, una tras otra, cada cambio escrito justo
antes de su petición, una ejecución por programa. El código de la 0.1.17 se pone junto a `e8ab26d`,
porque la 0.1.16 no sirve ningún proyecto con una biblioteca local. Cada respuesta se comparó con el
valor que imprime `cargo run`.

| Del cambio a la respuesta | Mediana 0.1.17 | 0.1.17 p95 | `e8ab26d` mediana | `e8ab26d` p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, petición sin cambios | 0.5 | 0.7 | 0.4 | 0.6 |
| `project/`, cambio de una función de la biblioteca | 16.3 | 18.3 | 16.4 | 20.2 |
| `project/`, cambio de la página | 10.0 | 10.3 | 9.8 | 10.3 |
| `project/`, cambio de `Cargo.toml`, con cargo | 202.0 | 210.6 | 202.2 | 208.0 |
| Una biblioteca de 400 funciones, la página llama a 200: cambio de una función | 100.6 | 112.5 | 100.1 | 111.1 |
| La misma, cambio de la página | 18.5 | 19.2 | 18.5 | 19.6 |
| Una página con `pxfm` 0.1.30 (3,715 KiB de Rust), cambio de la página | 9.0 | 12.7 | 8.9 | 9.9 |
| Una página con `linux-raw-sys` 0.12.1 (16,495 KiB), cambio de la página | 8.4 | 9.3 | 9.1 | 9.9 |

La primera petición tras un arranque del servidor, la mediana de 15 arranques, en dos rondas con los
dos programas por turnos, el 2026-12-06 a las 04:10, con una carga de 1.7 a 2.2:

| La primera petición tras un arranque | 0.1.17 | `e8ab26d` |
| --- | ---: | ---: |
| Una página con `pxfm` 0.1.30 | 315.8 y 317.3 | 276.9 y 277.4 |
| Una página con `linux-raw-sys` 0.12.1 | 265.7 y 265.9 | 260.6 y 260.0 |

- **Un cambio tarda lo mismo que antes de las comprobaciones.** Cada mediana de la primera tabla
  queda a 1 ms como máximo de `e8ab26d`; el p95 con `pxfm` queda 2.8 ms más arriba.
- **La primera petición tras un arranque paga una vez la comprobación de un crate:** de 39 a 40 ms
  con `pxfm` y de 5 a 6 ms con `linux-raw-sys`. La comprobación pide el MIR de cada función del
  crate, y el proceso de análisis guarda su resultado bajo el hash de crate.
- **Sin esa caché** un cambio de la página con `pxfm` tardó 39.6 ms y no 9.0 ms, y con
  `linux-raw-sys` 18.0 ms y no 8.9 ms (`results/check-without-cache.txt`), porque cada preparación
  comprobaba cada crate otra vez.
- **Lo que cuesta un cambio de una biblioteca depende de lo que la página usa de ella.** Entre
  preparaciones no se guarda nada de una biblioteca local, así que cada preparación traduce otra vez
  lo que la página usa: con una biblioteca de 400 funciones de las que la página llama a 200, 100.6
  ms para un cambio de la biblioteca y 18.5 ms para un cambio de la página.

| Memoria residente, una biblioteca de 400 funciones | Servidor | Proceso de análisis |
| --- | ---: | ---: |
| 0.1.17 tras la primera petición | 33,780 KiB | 105,348 KiB |
| 0.1.17 tras 100 cambios de una función | 34,560 KiB | 133,768 KiB |
| 0.1.17 tras 1,000 cambios | 34,756 KiB | 135,212 KiB |
| `e8ab26d`, tras la primera petición y tras 100 cambios | 33,688 y 34,468 KiB | 104,264 y 135,296 KiB |
| 0.1.17 en la misma ejecución, tras la primera petición y tras 100 cambios | 33,872 y 34,652 KiB | 98,492 y 134,236 KiB |

- **El proceso de análisis crece hasta 133,768 a 135,296 KiB en los primeros 100 cambios y apenas
  después,** en `e8ab26d` igual que en la 0.1.17, así que las comprobaciones y su caché no lo
  cambian. No se investigó la causa. Las funciones de biblioteca que guarda el proceso de análisis
  se quedaron en 980, y ninguna respuesta fue errónea.

### Una instalación nueva en Linux en la 0.1.17

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, el 2026-12-06 de 04:12 a 04:16,
desde el checkout en `e222cae`, cuyo código es el final, con una carga de 0.54 a 2.05; las tres
esperas de `measure.py` a una carga por debajo de 0.9 la alcanzaron. Cada respuesta se comprobó en
su estado, su versión, cómo se preparó y su cuerpo. Es la tercera pasada de esta fase; las dos
anteriores se nombran debajo de las tablas.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.6 s | 0.7 s |
| La toolchain, descargada e instalada | 21.0 s | 19.6 s | 19.4 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 11.8 s | 11.8 s | 11.3 s |
| Tamaño del comando instalado | 2,151,264 bytes | 2,151,264 bytes | 2,151,304 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.59 s | 14.51 s | 14.41 s |
| De él, la preparación de la biblioteca estándar | 14.59 s | 14.50 s | 14.40 s |
| Tamaño de la carpeta de caché después | 105,776,010 bytes | 105,776,401 bytes | 105,776,139 bytes |
| Primera petición tras el primer arranque, `/calculator` | 114.06 ms | 113.44 ms | 110.54 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.41 a 31.09 | 31.88 a 41.76 | 48.38 a 50.31 | 52.08 a 54.32 |
| Petición sin cambios de la página preparada | 2000 | 0.287 a 0.300 | 0.364 a 0.377 | 0.429 a 0.516 | 0.475 a 0.573 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.395 a 6.450 | 8.466 a 9.910 | 22.792 a 23.135 | 24.164 a 25.724 |
| El guardado en sí | 200 | 0.152 a 0.155 | 171.392 a 351.857 | 0.079 a 0.186 | 0.228 a 0.250 |
| Desde antes del guardado hasta la respuesta | 200 | 6.571 a 6.608 | 179.507 a 360.234 | 22.925 a 23.315 | 24.422 a 29.883 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.8 a 92.9 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 152.4 a 161.0 MiB |  |

- **La instalación única tardó de 45.8 a 48.2 segundos,** frente a 46.0 a 48.4 segundos en la
  0.1.16: la toolchain de 19.4 a 21.0 s frente a 20.6 a 22.6 s, la compilación de 11.3 a 11.8 s
  frente a 10.3 a 10.4 s, y el primer arranque de 14.4 a 14.6 s frente a 14.3 a 14.6 s. El comando
  instalado tiene de 2,151,264 a 2,151,304 bytes, de 201,456 a 201,656 bytes más que la 0.1.16.
- **La primera petición tras un cambio tardó de 6.40 a 6.45 ms para `examples/calculator.rs`,**
  frente a 6.2 a 6.8 ms, contando desde el final del guardado, y de 22.8 a 23.1 ms para
  `examples/vorgaenge` frente a 22.5 a 23.1 ms. El guardado del archivo pequeño, la primera página
  de cada ejecución, tardó 0.15 ms en la mediana y de 171 a 352 ms en el p95; en la sección de la
  0.1.16 su p95 tardó de 47 a 470 ms.
- **La primera pasada, el 2026-12-05 de 21:52 a 22:11,** con una carga de 0.12 a 1.39, encontró una
  descarga lenta: rustup tardó de 34.3 a 155.7 s y la toolchain de 81.0 a 558.1 s. Su carpeta de
  resultados estaba dentro del checkout, y su toolchain tenía 1,551,792,329 bytes, 24,708,217 más,
  que es el tamaño de los componentes rustfmt y clippy con una diferencia de 274 bytes;
  `rust-toolchain.toml` del checkout nombra los dos para el desarrollo. No se determinó qué paso los
  instaló. Con la carpeta fuera del checkout, como en cada sección anterior, la toolchain vuelve a
  tener 1,527,084,112 bytes. Sus peticiones coinciden con la tabla: la primera petición tras un
  cambio tardó de 6.4 a 6.7 ms y de 23.0 a 23.5 ms desde el final del guardado.
- **La segunda pasada, el 2026-12-06 de 03:43 a 03:54,** hizo su segunda y su tercera ejecución
  mientras otro proyecto de la máquina compilaba, con una carga de hasta 7.46, y no sirve de base:
  el primer arranque de su tercera ejecución tardó 20.34 s, y el guardado del archivo pequeño 18.5
  ms en la mediana allí. Su primera ejecución, con una carga de 0.86 a 2.11, tardó 0.6 s, 21.1 s,
  11.5 s y 14.26 s en los cuatro pasos de la instalación.

### El primer arranque y el tamaño en la 0.1.17

| Medición | 0.1.16 | 0.1.17 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.48 a 14.78 s | 14.39 a 14.75 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,945,224 bytes tal como se instala | 2,141,872 bytes |
| `cargo build --release` desde un directorio target limpio | 10.42 s en la sección de la 0.1.16 | 11.59 s, con una carga de 0.9 |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 34.3 a 34.4 MiB | 34.6 a 36.5 MiB |
| Memoria residente del servidor después de ellas | 34.3 a 34.4 MiB | 34.6 a 36.5 MiB |

Los primeros arranques de las dos versiones se solapan, y la biblioteca preparada es la misma. El
binario es un 10.1 por ciento mayor, 196,648 bytes más que la 0.1.16 tal como se instala, y el
código final, que además separa una opción de su valor, da 2,146,264 bytes, un 10.3 por ciento más;
la 0.1.17 añade el plan y la compilación de las bibliotecas locales, el entorno que cargo da a un
paquete y las comprobaciones nombradas al principio de esta sección. Durante las 2,000 preparaciones
del benchmark el servidor no creció en ninguna de las dos versiones. Ocupó de 34.6 a 36.5 MiB,
frente a 34.3 a 34.4 MiB para la 0.1.16 en estas ejecuciones y 34.2 a 36.2 MiB en la sección de la
0.1.16.

### Memoria con 24 páginas en la 0.1.17

La fase `pages`, como en la sección de la 0.1.4, una ejecución por versión, a las 21:47.

| Después de | 0.1.16, servidor | 0.1.17, servidor | 0.1.16, proceso de análisis | 0.1.17, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.8 MiB | 27.1 MiB |
| 24 páginas, primera preparación de cada una | 75.9 MiB | 76.0 MiB | 127.4 MiB | 121.7 MiB |
| la primera edición de cada página | 82.1 MiB | 82.1 MiB | 129.5 MiB | 125.0 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 133.7 MiB | 134.0 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.16.** El proceso de análisis termina en 134.0 MiB
  frente a 133.7 MiB tras la segunda edición; tras las 24 páginas quedó 5.7 MiB por debajo de la
  0.1.16 en esta ejecución. Una ejecución por versión no separa a las dos.

## 0.1.16

Medido el 2026-12-05 en la máquina Linux descrita en la 0.0.3, con la misma toolchain. Lo que cambió
en el camino de una petición: el análisis anota las advertencias y los diagnósticos del compilador
como datos junto a su texto, y las respuestas de la interfaz los llevan. La máquina se reinició el
2026-12-05 a las 05:31, después de medir las tablas de la 0.1.15. Por eso la 0.1.16 se compara con
la 0.1.15 por turnos donde `measure.py` ejecuta los dos programas, en el benchmark y en las fases
`starts`, `pause` y `pages`, con las ejecuciones de la 0.1.15 del mismo día para `interface` y
`playground`, y con la sección de la 0.1.15 para `crates` e `install`.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-12-05 a las 05:31 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,945,056 bytes |
| Comparado con | `rusterpret` 0.1.15 tal como se instala desde crates.io, 1,881,296 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada, de 16:42 a 17:34, con una carga de 1.17 a 4.47 en las líneas de su registro; ninguna de las 25 esperas de `measure.py` a una carga por debajo de 0.9 la alcanzó. Una ejecución de Miri de otro agente ocupó un procesador más o menos durante el benchmark: sus ejecuciones conservadas encontraron de 1.02 a 1.08 procesadores de otros procesos, las fases posteriores de 0.10 a 0.14; la fase `crates` otra vez a solas de 19:20 a 19:21, con una carga de 0.85 a 0.91, con `measure.py` de `2c629d6`, que solo cambió la fase `interface` |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo en esta sección se midió con `measure.py` del repositorio sobre el commit `a97e2db`, cuyo
programa es el publicado. Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en
milisegundos salvo que una columna diga otra cosa, excepto la tabla de la instalación única, con un
valor por ejecución, la tabla de la fase `pause`, con 15 arranques por línea, y la de 24 páginas, con
una ejecución por versión. Las bibliotecas preparadas se sacaron de la caché de páginas antes de cada
ejecución del benchmark. Las fases `written`, `older_written`, `reread`, `long` y `endurance` no se
ejecutaron, como en la 0.1.15. La salida en bruto de la pasada y de las ejecuciones posteriores está
en `research/2026-12-05-0.1.16/measurement/`.

### Peticiones en la 0.1.16

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.15 y tres contra la 0.1.16,
por turnos, cada una con un procesador más o menos de otros procesos.

| Medición | Muestras por ejecución | Mediana 0.1.15 | p95 0.1.15 | Mediana 0.1.16 | p95 0.1.16 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.529 a 7.338 | 7.566 a 10.901 | 6.507 a 7.015 | 10.617 a 11.100 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.191 a 37.377 | 50.419 a 51.073 | 35.823 a 36.272 | 50.349 a 53.149 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.156 a 0.205 | 0.194 a 0.246 | 0.146 a 0.199 | 0.187 a 0.236 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.349 a 6.622 | 7.412 a 8.525 | 6.462 a 6.525 | 8.189 a 9.051 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.059 a 8.308 | 9.738 a 11.266 | 8.262 a 8.337 | 9.706 a 12.083 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.335 a 10.466 | 11.600 a 22.417 | 10.454 a 10.640 | 12.465 a 15.906 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 37.122 a 40.669 | 47.149 a 50.271 | 37.627 a 39.133 | 47.413 a 49.686 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.496 a 25.659 | 33.707 a 36.199 | 25.471 a 25.541 | 27.134 a 33.381 |
| Petición `fib(27)`, interpretada | 30 | 33.721 a 34.148 | 34.965 a 35.206 | 33.926 a 34.404 | 35.578 a 41.065 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.601 a 0.615 | 0.611 a 0.630 | 0.607 a 0.633 | 0.615 a 0.643 |
| Petición detenida por el límite de pasos | 10 | 520.766 a 524.282 | 526.133 a 537.256 | 520.962 a 535.270 | 529.731 a 560.337 |

- **Cada línea se solapó con el rango de la 0.1.15.** Una petición de una página preparada de 7
  líneas tardó de 0.146 a 0.199 ms en la mediana frente a 0.156 a 0.205 ms, y la primera petición
  tras un cambio de ella de 6.46 a 6.53 ms frente a 6.35 a 6.62 ms.
- **La respuesta con un diagnóstico quedó en el extremo superior:** de 10.454 a 10.640 ms frente a
  10.335 a 10.466 ms. Es el camino en el que el análisis anota ahora los datos del diagnóstico.

| Medición | Muestras por ejecución | Mediana 0.1.15 | p95 0.1.15 | Mediana 0.1.16 | p95 0.1.16 | Más alto 0.1.16 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 67.063 a 67.082 | 78.150 a 89.571 | 67.054 a 67.057 | 68.307 a 78.387 | 91.014 a 133.961 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.394 a 0.421 | 0.481 a 0.675 | 0.416 a 0.427 | 0.506 a 0.709 | 0.905 a 1.124 |
| Lista leída del almacén | 300 | 0.373 a 0.386 | 0.395 a 0.671 | 0.365 a 0.391 | 0.384 a 0.679 | 0.473 a 0.728 |

La primera petición, enviada un rato después de imprimir la dirección, medida por la fase `pause`:
15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.15 | Más bajo y más alto 0.1.15 | Mediana 0.1.16 | Más bajo y más alto 0.1.16 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 41.3 | 33.5 a 1340.4 | 36.0 | 33.5 a 43.9 |
| 0.2 segundos | 27.0 | 24.9 a 41.8 | 26.5 | 25.5 a 42.3 |
| 0.5 segundos | 26.4 | 24.6 a 39.4 | 26.7 | 25.4 a 41.9 |
| 1.0 segundos | 26.5 | 25.5 a 43.6 | 26.3 | 25.1 a 41.9 |

- **La primera petición tarda lo mismo que en la 0.1.15,** con 0.5 ms de diferencia como máximo en la
  mediana, salvo la línea sin pausa, donde una primera petición de la 0.1.15 tardó 1340.4 ms y su
  mediana quedó en 41.3 ms.

### Páginas normales en la 0.1.16

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de prueba, medidos 2,000
veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.15 | Pasos por petición, 0.1.16 | Mediana 0.1.15 | Mediana 0.1.16 | p95 0.1.16 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.170 a 0.206 | 0.149 a 0.171 | 0.171 a 0.233 | 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.226 a 0.267 | 0.224 a 0.261 | 0.294 a 0.330 | 0.38 a 0.39 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.331 a 0.339 | 0.328 a 0.338 | 0.543 a 0.574 | 0.51 a 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.387 a 0.422 | 0.376 a 0.417 | 0.647 a 0.660 | 1.34 a 1.40 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.368 a 0.417 | 0.374 a 0.414 | 0.425 a 0.623 | 1.65 a 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.464 a 0.502 | 0.463 a 0.468 | 0.712 a 0.806 | 1.92 a 1.99 |
| `system.rs` | 101 | 39,775 a 39,959 | 39,775 a 39,915 | 0.505 a 0.528 | 0.496 a 0.505 | 0.669 a 0.871 | 1.33 a 1.36 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 a 0.867 | 0.857 a 0.868 | 0.951 a 0.952 | 4.64 a 4.79 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.042 a 1.096 | 1.050 a 1.098 | 1.153 a 1.248 | 5.29 a 5.60 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.422 a 3.481 | 3.317 a 3.437 | 3.945 a 4.247 | 26.51 a 27.24 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.945 a 9.015 | 8.887 a 9.213 | 10.125 a 10.424 | 88.89 a 90.29 |

- **Cada programa responde dentro de los rangos de la 0.1.15 o se solapa con ellos,** con el mismo
  número de pasos; `system.rs` inicia su `HashMap` con bytes aleatorios en las dos versiones.

### La misma llamada por cuatro vías en la 0.1.16

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultadas por cuatro vías por un cliente en Python. La fase solo
mide el programa nuevo. En la pasada se ejecutó de 17:15 a 17:20, con 0.10 a 0.12 procesadores de
otros procesos.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.295 a 0.374 | 0.351 a 0.401 | 0.794 a 0.915 |
| API HTTP: run | `/small` | 8 | 2000 | 0.384 a 0.389 | 0.397 a 0.414 | 0.715 a 0.816 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.408 a 0.410 | 0.423 a 0.450 | 0.738 a 0.853 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.114 a 0.123 | 0.198 a 0.239 | 0.276 a 0.323 |
| Navegador: GET | `/large` | 196 | 2000 | 0.553 a 0.554 | 0.582 a 0.595 | 1.141 a 1.374 |
| API HTTP: run | `/large` | 196 | 2000 | 0.587 a 0.588 | 0.611 a 0.629 | 1.227 a 1.389 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.617 a 0.619 | 0.645 a 0.675 | 1.130 a 1.220 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.295 a 0.313 | 0.329 a 0.570 | 0.401 a 0.849 |

La primera petición tras un cambio, en la pasada, tal como se midió:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 23.330 a 25.822 | 37.450 a 47.108 | 59.595 a 85.128 |
| API HTTP: write y run | `/small` | 8 | 200 | 24.287 a 25.771 | 41.891 a 45.544 | 58.460 a 98.668 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 23.159 a 24.930 | 38.417 a 48.548 | 66.236 a 375.909 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 20.314 a 23.596 | 33.916 a 36.992 | 51.522 a 56.091 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.076 a 37.229 | 43.454 a 49.564 | 51.542 a 258.187 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.472 a 37.740 | 47.529 a 50.064 | 54.724 a 299.986 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.672 a 37.876 | 46.853 a 49.948 | 52.416 a 202.844 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.439 a 36.632 | 42.009 a 43.638 | 46.528 a 269.204 |

- **Tras un cambio de la página pequeña la pasada tardó de 20.3 a 25.8 ms,** donde la 0.1.15 tardó
  de 6.13 a 6.78 ms el mismo día y de 6.76 a 7.58 ms en su sección. La página grande tardó de 36.4 a
  37.9 ms, frente a 34.0 a 34.7 ms y 36.6 a 37.7 ms. Una página sin cambios se solapó con los rangos
  de la 0.1.15.
- **El mismo programa no fue más lento en ninguna ejecución posterior a la pasada.** Los dos
  programas uno junto al otro en el mismo bucle de 100 cambios, a las 17:36: la página pequeña de
  6.84 a 7.14 ms para la 0.1.15 y de 6.84 a 7.07 ms para la 0.1.16, la página grande de 37.4 a 40.8
  ms y de 36.6 a 37.9 ms. La fase sola a las 17:40, las fases `pages` e `interface` a las 17:47, y
  `starts`, `pause`, `pages` e `interface` a las 17:57, cada vez con tres ejecuciones: la página
  pequeña de 6.66 a 7.69 ms por cada vía, la grande de 37.0 a 42.7 ms. Estas ejecuciones
  encontraron de 0.94 a 1.23 procesadores de otros procesos, más que la pasada.
- **La fase `interface` midió el guardado y la petición juntos.** La fase `install` de la misma
  pasada los mide por separado, también con `examples/calculator.rs`: en su primera ejecución, a las
  17:28, el guardado solo tardó 19.694 ms en la mediana y la petición posterior 6.801 ms; en sus
  ejecuciones de las 17:30 y las 17:32 el guardado tardó 0.159 y 0.152 ms. La fase `crates`, de
  17:25 a 17:27, tardó de 22.04 a 24.79 ms en un guardado y un `GET` de una página de 6 líneas,
  frente a 7.03 a 7.08 ms en la 0.1.15. Que el guardado marcara la diferencia en la propia fase
  `interface` es una conclusión de estas fases, no una medición de ella. Por qué un guardado de un
  archivo pequeño tardó unos 20 ms en esa ventana no está determinado.

Desde entonces la fase mide el guardado y la petición por separado, conserva los registros de los
dos servidores y anota la presión sobre el disco de `/proc/pressure/io`. `measure.py` guarda con
`Path.write_text`, que trunca, escribe y cierra sin sincronizar, y `write` de la interfaz abre con
`truncate` y escribe sin `sync_all`. Una ejecución solo de esta fase así, de 18:21 a 18:31, con 1.02
a 1.03 procesadores de otros procesos y de 12 a 17 ms por ejecución en los que algún proceso esperó
al disco:

| Vía | Página | Cambio hasta la respuesta, mediana | De ello el guardado, mediana | El guardado, máximo | De ello la petición, mediana |
| --- | --- | ---: | ---: | ---: | ---: |
| Navegador | `/small` | 6.854 a 7.186 | 0.109 a 0.137 | 0.217 a 25.263 | 6.741 a 7.051 |
| API HTTP | `/small` | 6.907 a 7.578 | 0.379 a 0.536 | 0.706 a 18.218 | 6.529 a 7.044 |
| MCP sobre HTTP | `/small` | 6.929 a 7.614 | 0.393 a 0.537 | 0.749 a 29.651 | 6.520 a 7.072 |
| MCP sobre la entrada estándar | `/small` | 6.665 a 6.748 | 0.125 a 0.131 | 0.229 a 26.334 | 6.504 a 6.606 |
| Navegador | `/large` | 37.205 a 40.264 | 0.162 a 0.217 | 0.300 a 1.264 | 36.965 a 40.033 |
| API HTTP | `/large` | 36.836 a 37.534 | 0.712 a 0.831 | 1.027 a 1.116 | 36.132 a 36.741 |
| MCP sobre HTTP | `/large` | 37.108 a 37.623 | 0.773 a 0.861 | 1.050 a 13.225 | 36.327 a 36.739 |
| MCP sobre la entrada estándar | `/large` | 40.112 a 40.811 | 0.239 a 0.247 | 0.389 a 0.718 | 39.836 a 40.588 |

- **En esta ejecución un guardado tardó en la mediana entre 0.1 y 0.9 ms, y guardados sueltos de la
  página pequeña hasta 18 a 29 ms.**

### El playground en la 0.1.16

La fase `playground`, como en la sección de la 0.1.13, tres ejecuciones, cada una un playground para
15 sesiones sin frontera, con sus vistas previas en un segundo puerto. La página es
`examples/playground/index.rs`, de 124 líneas. Las ejecuciones encontraron de 0.13 a 0.14
procesadores de otros procesos.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 7.861 a 8.802 | 8.408 a 10.652 | 8.430 a 12.145 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.541 a 73.710 | 82.742 a 87.227 | 87.631 a 89.821 |
| Una vista previa sin cambios | 2000 | 0.431 a 0.687 | 0.546 a 0.747 | 1.147 a 1.214 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 24.154 a 25.161 | 34.172 a 35.061 | 38.925 a 176.682 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.842 a 11.110 | 11.503 a 14.960 | 11.555 a 15.686 |
| La primera vista previa tras un reinicio | 15 | 70.600 a 72.150 | 75.046 a 85.504 | 84.888 a 89.920 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.388 a 0.463 | 0.472 a 0.502 | 0.968 a 1.084 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 24.076 a 24.228 | 34.132 a 35.489 | 45.083 a 295.380 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 32.1 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.1 a 96.2 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 128.1 a 128.2 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 142.7 a 142.9 MiB |
| El propio playground con 15 sesiones | 1 | 28.9 a 29.0 MiB |

- **Una sesión arranca en 7.9 a 8.8 ms,** frente a 8.37 a 8.42 ms para la 0.1.15 el mismo día, y su
  primera vista previa tarda de 71.5 a 73.7 ms, frente a 72.4 a 73.4 ms en su sección. Un guardado
  hasta que la vista previa lo muestra tardó de 24.2 a 25.2 ms, y la misma página desde `serve` de
  24.1 a 24.2 ms en las mismas ejecuciones.
- **Una sesión ocupa de 128.1 a 128.2 MiB en sus dos procesos tras su primera vista previa,** como en
  la 0.1.15 con 128.1 a 128.3 MiB.

### Un proyecto con una biblioteca de crates.io en la 0.1.16

La fase `crates`, como en la sección de la 0.1.15, tres ejecuciones a solas el 2026-12-05 de 19:20 a
19:21, con una carga de 0.85 a 0.91, con 0.03 a 0.04 procesadores de otros procesos. En la pasada se
ejecutó de 17:25 a 17:27, en la ventana en la que un guardado era lento, véase la fase `interface`
más arriba; los puntos de abajo dan también esas ejecuciones.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 465.90 a 493.00 |  |  |
| De él, la preparación de las dependencias, según el registro | 1 | 458 a 485 |  |  |
| Los arranques posteriores sobre el mismo proyecto | 4 | 259.05 a 265.04 | 260.11 a 268.00 |  |
| De ellos, la preparación de las dependencias, según el registro | 4 | 248 a 252 | 250 a 253 |  |
| Una petición sin cambios | 2000 | 0.36 a 0.48 | 0.51 a 0.53 | 35.16 a 35.30 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 6.88 a 7.23 | 8.19 a 8.50 | 11.09 a 41.62 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 260.19 a 263.49 | 265.82 a 268.54 | 270.21 a 275.04 |

- **Los arranques posteriores y un cambio de `Cargo.toml` tardaron lo mismo que en la 0.1.15:** de
  259 a 265 ms frente a 265 a 279 ms, y de 260 a 263 ms frente a 262 a 265 ms; en la pasada, de 267
  a 275 ms y de 258 a 261 ms.
- **Un cambio de la página tardó de 6.88 a 7.23 ms,** frente a 7.03 a 7.08 ms en la 0.1.15. En la
  pasada tardó de 22.04 a 24.79 ms en la mediana y de 34.86 a 43.69 ms en el p95.
- **El primer arranque sobre el proyecto tardó de 466 a 493 ms,** frente a 405 a 467 ms en la
  0.1.15 y 506 a 536 ms en la pasada, con una carpeta nueva del proyecto en la carpeta de caché en
  cada ejecución. No se investigó por qué.

### Una instalación nueva en Linux en la 0.1.16

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `a97e2db`,
de 17:28 a 17:34. Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.9 s | 0.7 s | 1.0 s |
| La toolchain, descargada e instalada | 22.6 s | 20.6 s | 21.3 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 10.3 s | 10.4 s | 10.4 s |
| Tamaño del comando instalado | 1,949,696 bytes | 1,949,808 bytes | 1,949,648 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.59 s | 14.31 s | 14.60 s |
| De él, la preparación de la biblioteca estándar | 14.58 s | 14.30 s | 14.60 s |
| Tamaño de la carpeta de caché después | 105,764,226 bytes | 105,764,337 bytes | 105,764,642 bytes |
| Primera petición tras el primer arranque, `/calculator` | 112.15 ms | 115.70 ms | 109.60 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.46 a 31.09 | 33.10 a 39.76 | 48.85 a 49.32 | 52.15 a 54.39 |
| Petición sin cambios de la página preparada | 2000 | 0.281 | 0.365 a 0.381 | 0.381 a 0.499 | 0.490 a 0.632 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.165 a 6.801 | 8.524 a 9.433 | 22.505 a 23.104 | 24.490 a 27.974 |
| El guardado en sí | 200 | 0.152 a 19.694 | 46.946 a 469.553 | 0.146 a 0.242 | 0.237 a 10.826 |
| Desde antes del guardado hasta la respuesta | 200 | 6.335 a 26.798 | 54.376 a 477.129 | 22.691 a 24.202 | 28.271 a 36.115 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.5 a 92.7 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 159.6 a 160.0 MiB |  |

- **La instalación única tardó de 46.0 a 48.4 segundos,** frente a 42.9 a 44.3 segundos en la 0.1.15:
  la toolchain de 20.6 a 22.6 s frente a 18.2 a 19.9 s, la compilación de 10.3 a 10.4 s frente a 9.3
  a 9.7 s, y el primer arranque de 14.3 a 14.6 s frente a 14.3 a 14.6 s. El comando instalado tiene
  de 1,949,648 a 1,949,808 bytes, de 80,792 a 81,056 bytes más que la 0.1.15.
- **La primera petición tras un cambio tardó de 6.2 a 6.8 ms para `examples/calculator.rs`,** frente
  a 6.1 a 6.3 ms, contando desde el final del guardado, y de 22.5 a 23.1 ms para
  `examples/vorgaenge` frente a 22.6 a 22.8 ms. El guardado mismo tardó 19.7 ms en la mediana en la
  primera ejecución y 0.15 ms en las otras dos.

### El primer arranque y el tamaño en la 0.1.16

| Medición | 0.1.15 | 0.1.16 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.94 a 15.37 s | 14.86 a 15.18 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,881,296 bytes tal como se instala | 1,945,056 bytes |
| `cargo build --release` desde un directorio target limpio | 9.50 s en la sección de la 0.1.15 | 10.42 s, con una carga de 2.5 |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 34.2 a 36.1 MiB | 34.2 a 36.2 MiB |
| Memoria residente del servidor después de ellas | 34.2 a 36.1 MiB | 34.2 a 36.2 MiB |

Los primeros arranques de las dos versiones se solapan, y la biblioteca preparada es la misma. El
binario es un 3.4 por ciento mayor, 63,760 bytes más que la 0.1.15 tal como se instala; la 0.1.16
añade el emisor de los diagnósticos, sus datos y las comprobaciones de un enlace duro. Durante las
2,000 preparaciones del benchmark el servidor no creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.16

La fase `pages`, como en la sección de la 0.1.4, una ejecución por versión, a las 17:14, y otra vez
en dos ejecuciones posteriores a las 17:47 y a las 18:11.

| Después de | 0.1.15, servidor | 0.1.16, servidor | 0.1.15, proceso de análisis | 0.1.16, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.7 MiB | 27.0 MiB |
| 24 páginas, primera preparación de cada una | 75.9 MiB | 75.9 MiB | 118.0 MiB | 126.2 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 120.7 MiB | 132.6 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 121.7 MiB | 133.2 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.15.** El proceso de análisis de la 0.1.16 quedó
  de 8.2 a 11.9 MiB por encima de la 0.1.15 en esta ejecución. En las dos ejecuciones posteriores
  quedó en 119.9 y 123.7 MiB tras las 24 páginas, frente a 125.0 y 119.3 MiB para la 0.1.15, y en
  135.1 y 133.6 MiB tras el segundo cambio, frente a 133.4 y 134.9 MiB; en su propia sección la
  0.1.15 quedó en 121.0 y 135.0 MiB. Una ejecución por versión no separa las dos.

## 0.1.15

Medido el 2026-12-04 en la máquina Linux descrita en la 0.0.3, con la misma toolchain y después del
mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.14. Lo que cambió en el camino
de una petición: una página de una carpeta con un `Cargo.toml` y un `Cargo.lock` puede llamar a las
bibliotecas de sus dependencias, que el servidor prepara con cargo antes de imprimir su dirección y
de nuevo después de un cambio de uno de esos archivos; eso lo mide la nueva fase `crates`. Para una
carpeta sin ellos, el benchmark y las fases `pause`, `pages`, `interface` y `playground` comparan el
programa nuevo con la 0.1.14 y la 0.1.13.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,864,200 bytes tal como se midió; el programa publicado, con la comprobación de arranque de `7d48808`, tiene 1,881,248 bytes |
| Comparado con | `rusterpret` 0.1.14 tal como se instala desde crates.io, 1,733,984 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada, de 21:49 a 22:30, con una carga de 0.07 a 3.26 en las líneas de su registro; las 28 esperas de `measure.py` a una carga por debajo de 0.9 la alcanzaron, y las ejecuciones conservadas encontraron de 0.02 a 0.09 procesadores de otros procesos. La comprobación del puerto detuvo la fase `crates` dos veces, a las 22:14 y a las 22:16; ver la última parte de esta sección |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con `measure.py` del repositorio en el commit `cf1472e`; cuando
empezó la medición, la copia de trabajo estaba en `1565303`, que solo se diferencia de él en
`README.md` y `CHANGELOG.md`. Su programa es el publicado, salvo la comprobación de arranque de la
carpeta de caché de `7d48808`, que llegó después de la medición y se ejecuta una vez cuando un
servidor arranca; las fases `interface` y `playground` se ejecutaron de nuevo con ella, ver más
abajo la parte sobre la comprobación de arranque. Cada tabla da el valor más bajo y el más alto de
tres ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la
instalación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por
línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas se sacaron de
la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `older_written`,
`reread`, `long` y `endurance` no se ejecutaron, como en la 0.1.14. Las fases `crates` e `install`
se ejecutaron a través de un envoltorio de `measure.py`, como describe la última parte de esta
sección. La salida sin procesar, el envoltorio y la reproducción del puerto están en
`research/2026-12-04-first-crate/measurement/`.

### Peticiones en la 0.1.15

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.14 y tres contra la 0.1.15,
alternadas. Las ejecuciones conservadas encontraron 0.09, 0.07 y 0.04 procesadores de otros procesos
en la 0.1.14 y 0.06, 0.04 y 0.04 en la 0.1.15.

| Medición | Muestras por ejecución | Mediana 0.1.14 | p95 0.1.14 | Mediana 0.1.15 | p95 0.1.15 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.754 a 6.932 | 7.313 a 8.205 | 6.781 a 6.971 | 7.776 a 8.780 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.092 a 35.898 | 50.587 a 52.257 | 35.793 a 36.656 | 38.412 a 52.291 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.145 a 0.190 | 0.175 a 0.234 | 0.155 a 0.187 | 0.198 a 0.246 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.500 a 6.637 | 7.726 a 9.202 | 6.439 a 6.592 | 7.994 a 9.168 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.262 a 8.301 | 9.285 a 11.075 | 8.063 a 8.338 | 9.601 a 11.126 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.276 a 10.522 | 11.311 a 14.395 | 10.142 a 10.420 | 11.443 a 15.607 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.246 a 36.816 | 41.964 a 43.889 | 36.030 a 36.590 | 43.061 a 45.561 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.315 a 25.553 | 27.816 a 33.991 | 25.417 a 25.465 | 26.919 a 27.835 |
| Petición `fib(27)`, interpretada | 30 | 33.239 a 33.537 | 34.643 a 41.899 | 33.423 a 38.567 | 34.617 a 42.918 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.601 a 0.620 | 0.622 a 0.631 | 0.589 a 0.599 | 0.597 a 0.618 |
| Petición detenida por el límite de pasos | 10 | 514.167 a 518.517 | 525.314 a 527.225 | 513.429 a 538.144 | 522.466 a 561.685 |

- **Todas las líneas se solaparon con el rango de la 0.1.14,** salvo `fib(27)` en Rust nativo, que
  se ejecuta en el proceso de pruebas y no en Rusterpret. Una petición de una página preparada de 7
  líneas tardó de 0.155 a 0.187 ms de mediana frente a 0.145 a 0.190 ms, y la primera petición
  después de un cambio en ella de 6.44 a 6.59 ms frente a 6.50 a 6.64 ms.
- **En la tercera ejecución de la 0.1.15 dos líneas quedaron más altas:** `fib(27)` tardó 38.57 ms y
  el límite de pasos 538.1 ms de mediana, donde las otras dos ejecuciones tardaron de 33.42 a 34.22
  ms y de 513.4 a 520.5 ms, como la 0.1.14 con 33.24 a 33.54 ms y 514.2 a 518.5 ms. La ejecución
  encontró 0.04 procesadores de otros procesos, y por qué quedó más alta no se investigó.
- **En cada ejecución, una primera petición de un proceso nuevo tardó de 918.7 a 947.6 ms,** frente
  a 979.3 a 983.7 ms en la 0.1.14; cuál no se investigó, como en la sección de la 0.1.14.

| Medición | Muestras por ejecución | Mediana 0.1.14 | p95 0.1.14 | Mediana 0.1.15 | p95 0.1.15 | Más alto 0.1.15 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.987 a 67.079 | 67.967 a 89.588 | 66.999 a 67.051 | 68.003 a 89.627 | 102.063 a 122.453 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.402 a 0.419 | 0.568 a 0.801 | 0.419 a 0.433 | 0.746 a 0.777 | 1.055 a 1.313 |
| Lista leída del almacén | 300 | 0.364 a 0.387 | 0.431 a 0.638 | 0.370 a 0.384 | 0.402 a 0.578 | 0.697 a 0.711 |

- **Guardar un caso tardó de 67.00 a 67.05 ms de mediana,** frente a 66.99 a 67.08 ms. Un caso ya
  guardado tardó de 0.419 a 0.433 ms frente a 0.402 a 0.419 ms, y la lista de 0.370 a 0.384 ms
  frente a 0.364 a 0.387 ms.

La primera petición, enviada un rato después de imprimirse la dirección, medida por la fase `pause`:
15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.14 | Más bajo y más alto 0.1.14 | Mediana 0.1.15 | Más bajo y más alto 0.1.15 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.3 | 34.1 a 960.1 | 35.7 | 34.6 a 52.5 |
| 0.2 segundos | 27.3 | 25.8 a 39.1 | 27.3 | 26.3 a 37.1 |
| 0.5 segundos | 27.4 | 25.8 a 37.7 | 26.9 | 26.1 a 42.0 |
| 1.0 segundos | 27.3 | 26.3 a 42.8 | 27.5 | 26.0 a 29.3 |

- **La primera petición tarda lo mismo que en la 0.1.14,** a menos de 0.6 ms de mediana en cada
  línea. Una de las 15 primeras peticiones de la 0.1.14 sin pausa tardó 960.1 ms.

### Páginas normales en la 0.1.15

Los programas de prueba del proyecto y el ejemplo de la aceptación, cada uno como página preparada
con `x=39` y como la misma función compilada de forma nativa en el proceso de pruebas, medidos 2,000
veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.14 | Pasos por petición, 0.1.15 | Mediana 0.1.14 | Mediana 0.1.15 | p95 0.1.15 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.148 a 0.185 | 0.146 a 0.184 | 0.169 a 0.237 | 0.03 a 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.219 a 0.259 | 0.219 a 0.252 | 0.268 a 0.329 | 0.32 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.328 a 0.370 | 0.311 a 0.340 | 0.353 a 0.557 | 0.51 a 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.380 a 0.419 | 0.381 a 0.427 | 0.443 a 0.494 | 1.26 a 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 a 0.376 | 0.370 a 0.417 | 0.469 a 0.626 | 1.54 a 1.62 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.460 a 0.498 | 0.456 a 0.496 | 0.499 a 0.545 | 1.77 a 1.87 |
| `system.rs` | 101 | 39,664 a 39,834 | 39,755 a 39,846 | 0.500 a 0.549 | 0.487 a 0.520 | 0.549 a 0.569 | 1.23 a 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.821 a 0.863 | 0.821 a 0.858 | 0.944 a 1.040 | 4.49 a 4.53 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.045 a 1.055 | 1.056 a 1.065 | 1.167 a 1.229 | 5.15 a 5.38 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.316 a 3.405 | 3.314 a 3.384 | 3.650 a 4.446 | 24.79 a 26.32 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.822 a 8.925 | 8.918 a 9.055 | 10.061 a 10.383 | 79.05 a 81.11 |

- **Diez de los once programas responden dentro de los rangos de la 0.1.14 o se solapan con ellos,**
  con el mismo número de pasos; `system.rs` inicia su `HashMap` con bytes aleatorios en ambas
  versiones.
- **`collections.rs` quedó más alto en cada ejecución,** de 1.056 a 1.065 ms frente a 1.045 a 1.055
  ms, con los mismos pasos. Por qué no se investigó.

### La misma llamada por cuatro vías en la 0.1.15

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python, con 0.02 a
0.04 procesadores de otros procesos. La fase mide solo el programa nuevo; los números de la 0.1.14
son los de su sección.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.291 a 0.354 | 0.367 a 0.370 | 0.836 a 0.912 |
| API HTTP: run | `/small` | 8 | 2000 | 0.321 a 0.383 | 0.397 a 0.405 | 0.558 a 0.688 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.406 a 0.453 | 0.423 a 0.511 | 0.582 a 0.700 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.099 a 0.113 | 0.105 a 0.206 | 0.261 a 0.613 |
| Navegador: GET | `/large` | 196 | 2000 | 0.555 a 0.621 | 0.587 a 0.667 | 1.115 a 1.181 |
| API HTTP: run | `/large` | 196 | 2000 | 0.585 a 0.587 | 0.611 a 0.617 | 1.117 a 1.144 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.615 a 0.616 | 0.643 a 0.656 | 1.114 a 1.219 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.300 a 0.305 | 0.308 a 0.562 | 0.377 a 0.682 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.924 a 7.217 | 7.985 a 10.424 | 10.129 a 46.791 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.250 a 7.498 | 7.817 a 10.360 | 9.165 a 44.615 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.388 a 7.584 | 8.119 a 8.490 | 10.655 a 26.348 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.761 a 6.813 | 7.873 a 9.209 | 14.169 a 30.865 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.161 a 37.264 | 43.632 a 44.164 | 50.409 a 56.220 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.350 a 37.529 | 47.669 a 50.923 | 52.140 a 53.581 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.455 a 37.648 | 47.613 a 48.356 | 52.676 a 53.935 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.640 a 36.959 | 42.516 a 43.665 | 46.382 a 54.109 |

- **Después de un cambio, todas las líneas se solaparon con el rango de la 0.1.14:** de 6.76 a 7.58
  ms para la página pequeña, frente a 6.66 a 7.49 ms, y de 36.64 a 37.65 ms para la grande, frente a
  36.46 a 37.78 ms.
- **Para una página sin cambios, dos líneas de la página grande quedaron más altas en cada
  ejecución:** la API HTTP tardó de 0.585 a 0.587 ms de mediana frente a 0.580 a 0.582 ms, y MCP
  sobre HTTP de 0.615 a 0.616 ms frente a 0.609 a 0.612 ms, de 0.003 a 0.007 ms más. Por qué no se
  investigó. Las demás líneas se solaparon con los rangos de la 0.1.14.

### El playground en la 0.1.15

La fase `playground`, como en la sección de la 0.1.13, tres ejecuciones, cada una un playground para
15 sesiones sin frontera, con sus vistas previas en un segundo puerto. La página es
`examples/playground/index.rs`, de 124 líneas. Las ejecuciones encontraron 0.03, 0.02 y 0.04
procesadores de otros procesos, con una carga de 0.95 a 1.01 al terminar. El playground no se midió
para la 0.1.14; los números de la 0.1.13 son los de su sección, que se midió en una máquina ocupada.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 7.718 a 8.351 | 8.440 a 10.546 | 8.588 a 10.577 |
| La primera vista previa de una sesión, que prepara su página | 15 | 72.355 a 73.354 | 74.635 a 86.284 | 79.814 a 86.892 |
| Una vista previa sin cambios | 2000 | 0.508 a 0.613 | 0.553 a 0.769 | 1.096 a 1.236 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 23.872 a 24.341 | 26.060 a 27.845 | 34.700 a 37.144 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.751 a 10.764 | 11.549 a 11.910 | 11.578 a 12.382 |
| La primera vista previa tras un reinicio | 15 | 70.922 a 73.701 | 75.168 a 77.169 | 76.299 a 85.191 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.373 a 0.441 | 0.454 a 0.581 | 0.910 a 1.096 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.346 a 23.503 | 25.584 a 26.725 | 32.971 a 34.827 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 31.9 a 32.0 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.2 a 96.3 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 128.1 a 128.3 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 142.6 a 142.8 MiB |
| El propio playground con 15 sesiones | 1 | 28.8 MiB |

- **Una sesión arranca en unos 8 ms, y su primera vista previa tarda de 72 a 73 ms,** como en la
  0.1.13 con 7.8 a 8.3 ms y 71 a 74 ms; un reinicio tarda 10.8 ms y la primera vista previa después
  de él de 71 a 74 ms.
- **Una vista previa sin cambios tardó de 0.508 a 0.613 ms de mediana,** de 0.08 a 0.23 ms más que
  la misma página desde `serve` en la misma ejecución; en la 0.1.13 tardó de 0.507 a 0.512 ms. **Un
  guardado hasta que la vista previa lo muestra tardó de 23.9 a 24.3 ms,** de 0.4 a 1.0 ms más que
  un guardado en el disco y un `GET` desde `serve` en la misma ejecución.
- **Una sesión ocupa de 128.1 a 128.3 MiB en sus dos procesos después de su primera vista previa,**
  frente a 127.8 a 127.9 MiB en la 0.1.13, y de 142.6 a 142.8 MiB después de 200 guardados, frente a
  142.4 a 142.5 MiB. El servidor de una sesión creció de 31.7 a 31.9 a 32.0 MiB.

### Un proyecto con una biblioteca de crates.io en la 0.1.15

La fase `crates`, nueva en esta versión, tres ejecuciones. Cada una copia el proyecto de la
aceptación, `research/2026-12-04-first-crate/project/`, cuya página de 6 líneas llama a `strsim`
0.11.1, a una carpeta propia, con una carpeta de cargo cuyo `config.toml` toma crates.io de la
fuente de directorio `tests/crates/`, para que no se descargue nada. Arranca el servidor cinco veces
sobre el proyecto y lee en su registro cuánto tardó la preparación de las dependencias; después pide
la página 2,000 veces, guarda la página 200 veces, cada vez con el otro de los valores `3` y `1`, y
guarda `Cargo.toml` 20 veces con un comentario añadido, cada guardado seguido de una petición. Cada
respuesta se comprueba por su valor, y cada respuesta después de un guardado por si la preparó esta
petición. Las ejecuciones encontraron 0.02, 0.02 y 0.04 procesadores de otros procesos. Un cliente
en Python, una conexión nueva para cada petición.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El primer arranque sobre el proyecto, hasta que se imprime la dirección | 1 | 405.27 a 466.72 |  |  |
| De él, la preparación de las dependencias, según el registro | 1 | 398 a 459 |  |  |
| Los arranques posteriores sobre el mismo proyecto | 4 | 265.31 a 279.32 | 265.71 a 279.72 |  |
| De ellos, la preparación de las dependencias, según el registro | 4 | 257 a 261 | 258 a 272 |  |
| Una petición sin cambios | 2000 | 0.37 a 0.49 | 0.46 a 0.56 | 35.80 a 36.19 |
| Guardar y `GET`, la primera petición después de un cambio de la página | 200 | 7.03 a 7.08 | 7.80 a 8.21 | 10.41 a 122.19 |
| Guardar y `GET`, la primera petición después de un cambio de `Cargo.toml` | 20 | 262.29 a 265.05 | 268.01 a 270.03 | 268.49 a 281.17 |

- **Un cambio de la página es tan rápido como en una carpeta sin `Cargo.toml`:** de 7.03 a 7.08 ms
  desde el guardado hasta la respuesta, donde la página pequeña de la fase `interface`, de 8 líneas
  y sin biblioteca, tardó de 6.92 a 7.22 ms guardada y pedida como lo hace un navegador. Una
  petición sin cambios tardó de 0.37 a 0.49 ms.
- **Un arranque sobre el proyecto, y la primera petición después de un cambio de `Cargo.toml`,
  tardan aproximadamente un cuarto de segundo más,** por cargo: un arranque posterior tardó de 265 a
  279 ms hasta la dirección, de ellos de 257 a 261 ms la preparación de las dependencias, y un
  cambio de `Cargo.toml` de 262 a 265 ms hasta la respuesta.
- **El primer arranque de una ejecución tardó 405.27, 466.72 y 461.73 ms,** de ellos 398, 459 y 454
  ms la preparación. La carpeta de caché guarda lo que cargo comprobó en una carpeta por proyecto;
  en la segunda y la tercera ejecución la carpeta del proyecto era nueva, mientras que la carpeta de
  la primera ejecución ya se había preparado antes, en los dos intentos que detuvo la comprobación
  del puerto y en la reproducción del puerto. Qué hizo el primer arranque de la primera ejecución
  además de lo que hacen los posteriores no se investigó.

### Una instalación nueva en Linux en la 0.1.15

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde la copia de trabajo en
`cf1472e`, de 22:25 a 22:30. Un primer arranque de la fase a las 22:23 registró la copia de trabajo
como cambiada, porque el envoltorio había dejado en ella una carpeta de Python compilado,
`__pycache__`; se detuvo después de su primera ejecución, la carpeta se eliminó y sus números no se
usan. Cada respuesta se comprobó por su estado, su versión, cómo se preparó y su cuerpo. Las
ejecuciones empezaron con una carga de 0.84 a 0.88.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.7 s | 0.7 s |
| La toolchain, descargada e instalada | 18.6 s | 18.2 s | 19.9 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 9.5 s | 9.7 s | 9.3 s |
| Tamaño del comando instalado | 1,868,856 bytes | 1,868,776 bytes | 1,868,752 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.57 s | 14.30 s | 14.44 s |
| De él, la preparación de la biblioteca estándar | 14.56 s | 14.30 s | 14.43 s |
| Tamaño de la carpeta de caché después | 105,764,329 bytes | 105,764,201 bytes | 105,764,605 bytes |
| Primera petición tras el primer arranque, `/calculator` | 109.58 ms | 124.84 ms | 113.06 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.11 a 30.77 | 31.28 a 32.90 | 47.52 a 48.64 | 49.37 a 50.64 |
| Petición sin cambios de la página preparada | 2000 | 0.279 a 0.292 | 0.355 a 0.390 | 0.370 a 0.504 | 0.480 a 0.534 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.111 a 6.317 | 8.627 a 9.428 | 22.556 a 22.759 | 24.346 a 27.285 |
| El guardado en sí | 200 | 0.146 a 0.151 | 172.888 a 348.331 | 0.078 a 0.121 | 0.219 a 0.230 |
| Desde antes del guardado hasta la respuesta | 200 | 6.271 a 6.490 | 182.588 a 355.903 | 22.743 a 22.866 | 24.620 a 27.369 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 6 a 8 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.5 a 92.6 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 156.3 a 160.4 MiB |  |

Lo que dicen los números, frente a la sección de la 0.1.14:

- **La instalación única tardó de 42.9 a 44.3 segundos,** frente a 43.9 a 44.7 segundos en la
  0.1.14: la toolchain de 18.2 a 19.9 s frente a 20.3 a 21.0 s, la compilación de 9.3 a 9.7 s frente
  a 8.8 a 8.9 s, y el primer arranque de 14.3 a 14.6 s frente a 13.9 a 14.4 s. El comando instalado
  tiene de 1,868,752 a 1,868,856 bytes, de 130,176 a 130,480 bytes más que la 0.1.14.
- **La primera petición después de un arranque del servidor tardó de 30.1 a 30.8 ms para
  `examples/calculator.rs`,** frente a 29.7 a 30.1 ms, y de 47.5 a 48.6 ms para `examples/vorgaenge`
  frente a 48.5 a 48.6 ms. La primera petición después de un cambio tardó de 6.1 a 6.3 ms frente a
  6.1 a 6.3 ms, contando desde el final del guardado, y una petición sin cambios de 0.279 a 0.292 ms
  frente a 0.278 a 0.377 ms.
- **El guardado en sí tardó 0.15 ms de mediana y de 173 a 348 ms en el p95** para la página pequeña;
  el disco es un disco duro.

### El primer arranque y el tamaño en la 0.1.15

| Medición | 0.1.14 | 0.1.15 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.03 a 14.71 s | 14.64 a 14.83 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,733,984 bytes tal como se instala | 1,864,200 bytes |
| `cargo build --release` desde un directorio target limpio | 8.80 s en la sección de la 0.1.14 | 9.50 s, con una carga de 0.87 |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 35.9 MiB | 34.1 a 36.1 MiB |
| Memoria residente del servidor después de ellas | 35.9 MiB | 34.1 a 36.1 MiB |

Los primeros arranques de las dos versiones se solapan. La biblioteca preparada es la misma. El
binario es un 7.5 por ciento mayor, 130,216 bytes más que la 0.1.14 tal como se instala; la 0.1.15
añade la preparación de las dependencias con cargo y sus comprobaciones. A lo largo de las 2,000
preparaciones del benchmark el servidor no creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.15

La fase `pages`, como en la sección de la 0.1.4, una ejecución por versión, a las 22:10, con una
carga de 0.6 a 0.7.

| Después de | 0.1.14, servidor | 0.1.15, servidor | 0.1.14, proceso de análisis | 0.1.15, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.3 MiB | 26.3 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 75.9 MiB | 126.2 MiB | 121.0 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 132.3 MiB | 133.9 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 133.7 MiB | 135.0 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.14.** El proceso de análisis quedó 5.2 MiB por
  debajo de la 0.1.14 después de la primera preparación de las 24 páginas y 1.6 y 1.3 MiB por encima
  después de los dos cambios, con una ejecución cada uno; en la 0.1.14 las mismas líneas habían
  quedado entre 2.7 MiB por debajo y 8.5 MiB por encima de la 0.1.13.

### La comprobación de arranque, medida de nuevo en la 0.1.15

La comprobación de arranque de la carpeta de caché cambió después de la medición, hasta `7d48808`:
cada arranque resuelve ahora una vez la ruta de la carpeta de caché, y un arranque con la interfaz
activa la recorre parte por parte. Las fases `interface` y `playground` arrancan servidores y
sesiones con la interfaz activa y se ejecutaron de nuevo en `7d48808` el 2026-12-05, de 13:27 a
13:31, tres ejecuciones cada una, con 0.02 a 0.04 procesadores de otros procesos. La máquina se
había reiniciado ese día a las 05:31, así que estas ejecuciones no comparten el arranque de la
máquina con las tablas de arriba y no las sustituyen. La salida sin procesar está en
`research/2026-12-04-first-crate/measurement/start-check/`.

- **Ninguna petición fue más lenta.** Todas las líneas de la fase `interface` se solaparon con su
  tabla o quedaron por debajo: la primera petición después de un cambio tardó de 6.13 a 6.78 ms para
  la página pequeña y de 34.00 a 34.74 ms para la grande, frente a 6.76 a 7.58 ms y 36.64 a 37.65
  ms. La misma página desde `serve`, sin la interfaz, también fue más rápida, de 21.15 a 21.40 ms
  para un guardado y un `GET` frente a 23.35 a 23.50 ms, así que la diferencia viene con el reinicio
  de la máquina y no con el código.
- **El arranque de una sesión tardó de 8.37 a 8.42 ms de mediana,** frente a 7.72 a 8.35 ms, y un
  reinicio de 10.87 a 10.90 ms frente a 10.75 a 10.76 ms. Una sesión arranca un servidor con la
  interfaz activa, que hace la comprobación. Si la diferencia se debe a la comprobación o al
  reinicio de la máquina no se midió por separado.

### La comprobación del puerto en la 0.1.15

Antes de cada servidor que arranca, `measure.py` comprueba que su puerto está libre. La fase
`crates` arranca el servidor cinco veces seguidas y termina cada arranque justo después de que
imprima su dirección. A las 22:14 y a las 22:16 la comprobación encontró el puerto ocupado alrededor
de un segundo después del inicio de la fase, y la medición se detuvo. La reproducción en
`research/2026-12-04-first-crate/measurement/port-release.py` arranca el servidor 50 veces de la
misma manera: en 5 arranques el socket que escucha seguía enlazado después de terminar el proceso y
esperarlo, sin que lo tuviera ningún proceso, y volvía a estar libre en menos de un milisegundo
(`port-release.txt`); una primera reproducción que no se conservó encontró 3 de 25. Muchas
conexiones en el estado `TIME-WAIT` no son la causa: después de 3,000 peticiones el puerto estaba
libre.

Después, las fases `crates` e `install` se ejecutaron a través de
`research/2026-12-04-first-crate/measurement/measure-retry.py`, que envuelve la comprobación del
puerto de `measure.py` para que espere hasta 2 segundos al puerto; esperó dos veces, 10 ms cada vez,
ambas en la fase `crates`. `measure.py` recibió el mismo cambio después de la medición, en
`e1536ad`, y la fase `crates` se ejecutó luego tres veces seguidas sin el envoltorio. Esto solo
afecta a la medición: ninguna prueba arranca un servidor dos veces en un puerto fijo, y una persona
no vuelve a arrancar uno en menos de un milisegundo.

## 0.1.14

Medido el 2026-12-04 en la máquina Linux descrita en la 0.0.3, con la misma toolchain y después del
mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.13. Lo que cambió en el camino
de una petición: un servidor con la interfaz para programas activa compara la cabecera `Host` de una
petición de la red con sus propios nombres antes de responder; sin la interfaz solo comprueba que la
interfaz está desactivada. El intérprete, la preparación y el playground no cambiaron.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,733,920 bytes |
| Comparado con | `rusterpret` 0.1.13 tal como se instala desde crates.io, 1,727,488 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | una pasada, de 18:27 a 18:55, con una carga de 0.40 a 2.30; las 19 esperas de `measure.py` a una carga por debajo de 0.9 la alcanzaron, y las ejecuciones conservadas encontraron de 0.02 a 0.06 procesadores de otros procesos |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo en esta sección se midió con `measure.py` del repositorio en el commit `9311720`, cuyo programa
es el publicado salvo el número de versión, que `Cargo.toml` todavía daba como 0.1.13; la versión
publicada cambia además una prueba. Cada tabla da el valor más bajo y el más alto de tres
ejecuciones, en milisegundos salvo que una columna diga otra cosa, excepto la tabla de la
instalación única, con un valor por ejecución, la tabla de la fase `pause`, con 15 arranques por
línea, y la de 24 páginas, con una ejecución por versión. Las bibliotecas preparadas se sacaron de
la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `long` y `endurance`
no se ejecutaron, porque el intérprete y la preparación no cambiaron, y `playground` no se ejecutó,
porque las sesiones de un playground no escuchan en ningún puerto y el playground responde a sus
propias peticiones. La salida sin procesar está en `research/2026-12-04-clients/measure/`.

### Peticiones en la 0.1.14

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.13 y tres contra la 0.1.14,
alternadas. Las ejecuciones conservadas encontraron 0.06, 0.04 y 0.04 procesadores de otros procesos
en la 0.1.13 y 0.04, 0.03 y 0.04 en la 0.1.14.

| Medición | Muestras por ejecución | Mediana 0.1.13 | p95 0.1.13 | Mediana 0.1.14 | p95 0.1.14 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.867 a 6.883 | 9.165 a 10.820 | 6.788 a 7.148 | 7.564 a 10.814 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.705 a 36.788 | 49.160 a 53.057 | 35.577 a 37.553 | 46.033 a 58.433 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.145 a 0.185 | 0.177 a 0.222 | 0.156 a 0.186 | 0.209 a 0.239 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.447 a 6.618 | 7.535 a 8.958 | 6.502 a 6.712 | 7.404 a 8.914 |
| Petición tras una edición, programa de 59 líneas | 300 | 7.998 a 8.352 | 8.895 a 12.225 | 8.189 a 8.329 | 9.321 a 9.567 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.286 a 10.407 | 11.099 a 15.307 | 10.330 a 10.393 | 11.079 a 16.363 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.403 a 36.738 | 43.328 a 46.736 | 36.591 a 36.785 | 43.066 a 43.514 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.248 a 25.423 | 27.169 a 27.758 | 25.323 a 25.428 | 26.698 a 27.121 |
| Petición `fib(27)`, interpretada | 30 | 33.606 a 33.696 | 34.949 a 36.848 | 33.414 a 33.585 | 34.417 a 34.909 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.550 a 0.597 | 0.558 a 0.606 | 0.565 a 0.586 | 0.577 a 0.592 |
| Petición detenida por el límite de pasos | 10 | 515.185 a 521.239 | 521.624 a 569.365 | 512.346 a 516.297 | 521.449 a 528.140 |

- **Todas las líneas se solaparon con el rango de la 0.1.13 menos una:** `fib(27)` tardó de 33.41 a
  33.59 ms de mediana frente a 33.61 a 33.70 ms, con el intérprete sin cambios; por qué quedó más
  bajo no se investigó. Una petición de una página preparada de 7 líneas tardó de 0.156 a 0.186 ms
  frente a 0.145 a 0.185 ms, y la primera petición después de un cambio en ella de 6.50 a 6.71 ms
  frente a 6.45 a 6.62 ms. En cada ejecución de ambas versiones, una primera petición de un proceso
  nuevo tardó de 869 a 942 ms; cuál no se investigó.

| Medición | Muestras por ejecución | Mediana 0.1.13 | p95 0.1.13 | Mediana 0.1.14 | p95 0.1.14 | Más alto 0.1.14 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.974 a 67.050 | 67.932 a 68.242 | 66.968 a 66.983 | 67.901 a 68.242 | 89.475 a 145.155 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.426 a 0.429 | 0.568 a 0.769 | 0.404 a 0.419 | 0.729 a 0.752 | 1.043 a 1.308 |
| Lista leída del almacén | 300 | 0.367 a 0.378 | 0.397 a 0.444 | 0.363 a 0.385 | 0.390 a 0.653 | 0.679 a 0.702 |

- **Guardar un caso tardó de 66.97 a 66.98 ms de mediana,** frente a 66.97 a 67.05 ms. Un caso ya
  guardado tardó de 0.404 a 0.419 ms frente a 0.426 a 0.429 ms, y la lista de 0.363 a 0.385 ms
  frente a 0.367 a 0.378 ms.

La primera petición, enviada un rato después de imprimirse la dirección, medida por la fase `pause`:
15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.13 | Más bajo y más alto 0.1.13 | Mediana 0.1.14 | Más bajo y más alto 0.1.14 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.9 | 34.1 a 48.2 | 37.4 | 34.4 a 50.9 |
| 0.2 segundos | 27.3 | 25.6 a 43.8 | 27.0 | 25.9 a 40.5 |
| 0.5 segundos | 27.3 | 26.2 a 27.8 | 27.2 | 25.9 a 38.1 |
| 1.0 segundos | 26.9 | 26.1 a 36.4 | 27.4 | 26.1 a 28.8 |

- **La primera petición tarda lo mismo que en la 0.1.13,** a menos de 0.5 ms de mediana en cada
  línea.

### Páginas normales en la 0.1.14

Los programas de prueba del proyecto y el ejemplo de la aceptación, cada uno como página preparada
con `x=39` y como la misma función compilada de forma nativa en el proceso de pruebas, medidos 2,000
veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.13 | Pasos por petición, 0.1.14 | Mediana 0.1.13 | Mediana 0.1.14 | p95 0.1.14 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.144 a 0.191 | 0.153 a 0.171 | 0.189 a 0.219 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.253 a 0.262 | 0.220 a 0.230 | 0.248 a 0.315 | 0.36 a 0.39 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.330 a 0.364 | 0.321 a 0.384 | 0.414 a 0.472 | 0.51 a 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.378 a 0.431 | 0.378 a 0.422 | 0.479 a 0.626 | 1.29 a 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 a 0.422 | 0.377 a 0.402 | 0.459 a 0.622 | 1.60 a 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.458 a 0.466 | 0.460 a 0.495 | 0.492 a 0.534 | 1.79 a 1.93 |
| `system.rs` | 101 | 39,775 a 39,852 | 39,775 a 39,785 | 0.485 a 0.529 | 0.507 a 0.524 | 0.540 a 0.582 | 1.20 a 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.858 a 0.879 | 0.829 a 0.845 | 0.985 a 1.012 | 4.48 a 4.77 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.047 a 1.076 | 1.041 a 1.049 | 1.111 a 1.197 | 5.13 a 5.47 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.378 a 3.451 | 3.369 a 3.395 | 3.995 a 4.490 | 26.80 a 27.17 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.025 a 9.068 | 8.922 a 9.069 | 9.937 a 10.400 | 85.10 a 91.10 |

- **Nueve de los once programas responden dentro de los rangos de la 0.1.13 o se solapan con
  ellos,** con el mismo número de pasos; `system.rs` inicia su `HashMap` con bytes aleatorios en
  ambas versiones.
- **`waiting.rs` y `details.rs` quedaron más bajos en cada ejecución,** de 0.220 a 0.230 ms frente a
  0.253 a 0.262 ms y de 0.829 a 0.845 ms frente a 0.858 a 0.879 ms, con los mismos pasos. El
  intérprete no cambió, y por qué quedaron más bajos no se investigó.

### La misma llamada por cuatro vías en la 0.1.14

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python, con de 0.02
a 0.04 procesadores de otros procesos. La fase mide solo el programa nuevo; los números de la 0.1.13
son los de su sección. Los dos servidores tienen la interfaz activa, así que cada petición de un
navegador y de la API HTTP pasa por la comparación de su cabecera `Host`.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.293 a 0.393 | 0.324 a 0.427 | 0.617 a 0.856 |
| API HTTP: run | `/small` | 8 | 2000 | 0.318 a 0.379 | 0.394 a 0.397 | 0.631 a 0.867 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.402 a 0.459 | 0.419 a 0.494 | 0.549 a 0.714 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.091 a 0.107 | 0.097 a 0.113 | 0.148 a 0.178 |
| Navegador: GET | `/large` | 196 | 2000 | 0.548 a 0.617 | 0.578 a 0.648 | 1.037 a 1.253 |
| API HTTP: run | `/large` | 196 | 2000 | 0.580 a 0.582 | 0.606 a 0.618 | 1.141 a 1.210 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.609 a 0.612 | 0.640 a 0.653 | 1.037 a 1.270 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.298 a 0.307 | 0.317 a 0.566 | 0.390 a 0.671 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.656 a 7.106 | 7.343 a 8.398 | 10.631 a 59.537 |
| API HTTP: write y run | `/small` | 8 | 200 | 6.858 a 7.442 | 7.393 a 7.969 | 8.831 a 30.426 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 6.836 a 7.492 | 7.638 a 8.293 | 9.793 a 69.949 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.754 a 6.786 | 7.748 a 8.392 | 12.054 a 45.564 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 36.405 a 37.408 | 43.195 a 45.344 | 52.074 a 58.543 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.331 a 37.528 | 47.112 a 51.229 | 53.127 a 55.620 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.589 a 37.780 | 47.378 a 51.004 | 52.468 a 55.564 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.460 a 36.686 | 42.825 a 43.798 | 50.379 a 52.657 |

- **Después de un cambio, cada línea se solapó con el rango de la 0.1.13 o quedó por debajo:** de
  6.66 a 7.49 ms para la página pequeña, frente a 6.82 a 7.59 ms, y de 36.46 a 37.78 ms para la
  grande, frente a 36.59 a 38.24 ms.
- **Para una página sin cambios, la primera ejecución quedó más alta en tres líneas:** un `GET`
  tardó de mediana 0.393 ms para la página pequeña y 0.617 ms para la grande, donde las otras dos
  ejecuciones tardaron de 0.293 a 0.350 ms y de 0.548 a 0.550 ms, como la 0.1.13 con 0.282 a 0.349
  ms y 0.489 a 0.551 ms, y MCP sobre HTTP tardó 0.459 ms frente a 0.402 a 0.403 ms; la API HTTP
  tardó 0.318 ms en la misma ejecución, menos que en la 0.1.13. Las demás líneas quedaron a menos de
  0.012 ms de los rangos de la 0.1.13. Si la comparación de la cabecera `Host` cuesta algo no se
  midió por separado.

### Una instalación nueva en Linux en la 0.1.14

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde la copia de trabajo en
`9311720`, cuyo programa es el publicado salvo el número de versión, que `Cargo.toml` todavía daba
como 0.1.13; por eso la salida sin procesar nombra la 0.1.13. Cada respuesta se comprobó en su
estado, su versión, cómo se preparó y su cuerpo. Las ejecuciones empezaron con una carga de 0.83 a
0.84.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.7 s | 0.7 s | 0.8 s |
| La toolchain, descargada e instalada | 21.0 s | 20.4 s | 20.3 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 8.9 s | 8.8 s | 8.9 s |
| Tamaño del comando instalado | 1,738,576 bytes | 1,738,376 bytes | 1,738,536 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.11 s | 14.36 s | 13.90 s |
| De él, la preparación de la biblioteca estándar | 14.10 s | 14.35 s | 13.90 s |
| Tamaño de la carpeta de caché después | 105,764,320 bytes | 105,764,447 bytes | 105,764,724 bytes |
| Primera petición tras el primer arranque, `/calculator` | 115.80 ms | 110.47 ms | 112.79 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 29.69 a 30.09 | 30.86 a 39.72 | 48.54 a 48.58 | 50.60 a 53.27 |
| Petición sin cambios de la página preparada | 2000 | 0.278 a 0.377 | 0.350 a 0.407 | 0.503 a 0.505 | 0.533 a 0.541 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.105 a 6.274 | 8.692 a 9.011 | 22.713 a 22.888 | 24.181 a 29.193 |
| El guardado en sí | 200 | 0.090 a 0.155 | 181.182 a 258.586 | 0.078 a 0.145 | 0.154 a 0.197 |
| Desde antes del guardado hasta la respuesta | 200 | 6.246 a 6.435 | 188.848 a 266.902 | 22.832 a 23.040 | 24.280 a 29.415 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 ms | 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.5 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 153.3 a 159.6 MiB |  |

Lo que dicen los números, frente a la sección de la 0.1.13, que se midió en una máquina ocupada:

- **La instalación única tardó de 43.9 a 44.7 segundos,** frente a 52.2 a 62.2 segundos en la
  0.1.13: la toolchain de 20.3 a 21.0 s frente a 25.0 a 30.1 s, la compilación de 8.8 a 8.9 s frente
  a 9.7 a 11.5 s, y el primer arranque de 13.9 a 14.4 s frente a 16.6 a 16.9 s, con menos carga. El
  comando instalado tiene de 1,738,376 a 1,738,576 bytes, de 6,208 a 6,448 bytes más que la 0.1.13.
- **La primera petición después de un arranque del servidor y la primera después de un cambio tardan
  lo mismo que en la 0.1.13 o menos:** de 29.7 a 30.1 ms frente a 30.1 a 30.4 ms, y de 6.1 a 6.3 ms
  frente a 6.3 a 8.0 ms para `examples/calculator.rs`, contando desde el final del guardado. Una
  petición sin cambios tardó 0.278 y 0.286 ms en dos ejecuciones, como antes, y 0.377 ms en la
  segunda.
- **El guardado mismo tardó de 0.09 a 0.16 ms de mediana y de 181 a 259 ms en el p95** para la
  página pequeña; el disco es un disco duro.

### El primer arranque y el tamaño en la 0.1.14

| Medición | 0.1.13 | 0.1.14 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.61 a 14.77 s | 14.32 a 14.89 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,727,488 bytes una vez instalado | 1,733,920 bytes |
| `cargo build --release` desde un directorio target limpio | 8.62 s en la sección de la 0.1.13 | 8.80 s, con una carga de 0.86 |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 34.0 a 35.9 MiB | 34.0 a 35.9 MiB |
| Memoria residente del servidor después de ellas | 34.0 a 35.9 MiB | 34.0 a 35.9 MiB |

Los primeros arranques de las dos versiones se solapan. La biblioteca preparada es la misma. El
binario es un 0.4 por ciento más grande, 6,432 bytes más que la 0.1.13 instalada. A lo largo de las
2,000 preparaciones del benchmark el servidor no creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.14

La fase `pages`, como en la sección de la 0.1.4, una ejecución por versión, a las 18:47, con una
carga de 0.6.

| Después de | 0.1.13, servidor | 0.1.14, servidor | 0.1.13, proceso de análisis | 0.1.14, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 75.9 MiB | 118.2 MiB | 126.7 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 134.2 MiB | 131.5 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 134.8 MiB | 132.6 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.13.** El proceso de análisis quedó 8.5 MiB por
  encima de la 0.1.13 tras la primera preparación de las 24 páginas y 2.7 y 2.2 MiB por debajo tras
  los dos cambios, con una ejecución cada una. El código del proceso de análisis no cambió; en la
  0.1.13 la misma línea había quedado entre 2.3 MiB por debajo y 2.7 MiB por encima de la 0.1.12.

## 0.1.13

Medido el 2026-12-04 en la máquina con Linux descrita en la 0.0.3, con la misma toolchain y tras
el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.12, en dos pasadas (véase
la carga más abajo). Lo que cambió en el camino de una petición: para `serve` y `mcp`, solo dónde se
guardan los bytes de la cabecera de una petición mientras se lee, para que la respuesta a una
petición que no se puede leer pueda recibir las cabeceras de la puerta a la que llegó; el servidor
transmite esa respuesta sin cambios. Lo nuevo es el playground, que tiene una fase propia.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,727,504 bytes |
| Comparado con | `rusterpret` 0.1.12 tal como se instala desde crates.io, 1,516,368 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | dos pasadas. La primera, de 14:08 a 15:27, ejecutó todas las fases mientras otro proyecto de la máquina ejecutaba sus pruebas y compilaciones, con una carga del último minuto de hasta 54 (`rustc` y `rust-lld` para sus crates); 2 de las 24 esperas de `measure.py` a una carga por debajo de 0.9 la alcanzaron. Sus fases `benchmarks` y `starts` no sostenían una comparación y se ejecutaron de nuevo, junto con `pause` e `interface`, en una segunda pasada de 15:40 a 16:15, con una carga de 0.4 a 3.5, en la que 10 de 17 esperas alcanzaron el umbral y las ejecuciones conservadas encontraron de 0.02 a 1.06 procesadores de otros procesos. Las tablas de estas cuatro fases son las de la segunda pasada; la primera pasada se describe al final de esta sección y se conserva en `research/2026-12-04-playground/measure/` |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con `measure.py` del repositorio en el commit `aa1e014`, cuyo
código es el código publicado salvo el número de versión, que `Cargo.toml` todavía daba como
0.1.12. Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que
una columna diga otra cosa, excepto la tabla de la instalación única, con un valor por ejecución, la
tabla de la fase `pause`, con 15 arranques por línea, y la de 24 páginas, con una ejecución por
versión. Las bibliotecas preparadas se quitaron de la caché de páginas antes de cada ejecución del
benchmark. Las fases `written`, `long` y `endurance` no se ejecutaron para la 0.1.13: el código del
intérprete y de la preparación no cambió.

### Peticiones en la 0.1.13

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.12 y tres contra la 0.1.13,
por turnos, en la segunda pasada. Las ejecuciones conservadas encontraron 1.04, 1.06 y 0.51
procesadores de otros procesos para la 0.1.12 y 0.75, 0.48 y 0.15 para la 0.1.13.

| Medición | Muestras por ejecución | Mediana 0.1.12 | p95 0.1.12 | Mediana 0.1.13 | p95 0.1.13 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.860 a 7.330 | 10.145 a 11.102 | 6.742 a 7.330 | 7.583 a 9.914 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 36.009 a 37.749 | 46.652 a 52.253 | 35.191 a 41.117 | 38.647 a 51.099 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.160 a 0.174 | 0.206 a 0.259 | 0.159 a 0.186 | 0.224 a 0.228 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.614 a 6.704 | 7.472 a 29.795 | 6.351 a 9.865 | 7.602 a 35.831 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.278 a 8.543 | 9.355 a 36.347 | 7.949 a 22.450 | 11.102 a 39.586 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.287 a 14.336 | 11.785 a 38.417 | 10.278 a 24.108 | 10.997 a 39.159 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.243 a 38.483 | 46.623 a 51.133 | 36.647 a 37.899 | 45.588 a 49.275 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.301 a 25.611 | 30.756 a 34.832 | 25.419 a 25.990 | 26.751 a 35.791 |
| Petición `fib(27)`, interpretada | 30 | 33.827 a 34.724 | 35.392 a 36.770 | 33.337 a 33.853 | 34.476 a 35.172 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.610 a 0.620 | 0.619 a 0.630 | 0.617 a 0.667 | 0.629 a 0.675 |
| Petición detenida por el límite de pasos | 10 | 525.397 a 532.090 | 545.978 a 552.805 | 516.398 a 527.815 | 524.712 a 555.037 |

- **Una petición de una página preparada de 7 líneas tardó de 0.159 a 0.186 ms de mediana,** frente
  a 0.160 a 0.174 ms, y cada línea se solapó con el rango de la 0.1.12. En la primera ejecución de
  la 0.1.13, con 0.75 procesadores de otros procesos, tres líneas quedaron más altas: la primera
  petición tras una edición tardó 9.87, 22.45 y 24.11 ms de mediana para el programa de 7 líneas,
  el de 59 líneas y el error de tipos, donde sus otras dos ejecuciones tardaron de 6.35 a 6.41, de
  7.95 a 8.12 y de 10.28 a 10.36 ms, como la 0.1.12 con 6.61 a 6.70, 8.28 a 8.54 y 10.29 a
  14.34 ms.

| Medición | Muestras por ejecución | Mediana 0.1.12 | p95 0.1.12 | Mediana 0.1.13 | p95 0.1.13 | Más alto 0.1.13 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 67.079 a 111.681 | 86.514 a 177.960 | 67.036 a 68.028 | 68.298 a 189.929 | 100.287 a 823.904 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.404 a 0.438 | 0.491 a 0.756 | 0.405 a 0.432 | 0.482 a 0.683 | 0.922 a 1.205 |
| Lista leída del almacén | 300 | 0.376 a 0.398 | 0.426 a 0.698 | 0.366 a 0.427 | 0.409 a 0.447 | 0.697 a 0.745 |

- **Guardar un caso, que espera dos veces al disco duro, tardó de 67.04 a 68.03 ms de mediana,**
  frente a 67.08 a 111.68 ms; el más alto, la tercera ejecución de la 0.1.12, encontró 0.51
  procesadores de otros procesos, y lo que la frenó no se investigó. Un caso que ya está guardado
  tardó de 0.405 a 0.432 ms frente a 0.404 a 0.438 ms, y la lista de 0.366 a 0.427 ms frente a
  0.376 a 0.398 ms.

La primera petición, enviada un rato después de que se imprima la dirección, medida por la fase
`pause` en la segunda pasada: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.12 | Más bajo y más alto 0.1.12 | Mediana 0.1.13 | Más bajo y más alto 0.1.13 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 37.8 | 34.6 a 44.5 | 35.5 | 34.2 a 50.1 |
| 0.2 segundos | 27.7 | 26.0 a 40.3 | 27.6 | 25.9 a 41.9 |
| 0.5 segundos | 27.9 | 26.6 a 43.0 | 27.6 | 26.8 a 38.4 |
| 1.0 segundos | 27.1 | 25.7 a 30.0 | 27.1 | 25.7 a 39.4 |

- **La primera petición tarda lo mismo que en la 0.1.12,** dentro de 0.3 ms tras una pausa, y 35.5
  ms frente a 37.8 ms sin ella, lo que cae dentro de la dispersión de ambas: en la primera pasada
  la misma línea fue de 37.4 ms frente a 35.2 ms.

### Páginas normales en la 0.1.13

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa en el proceso de prueba, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento, en la segunda pasada. Los tiempos nativos
están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.12 | Pasos por petición, 0.1.13 | Mediana 0.1.12 | Mediana 0.1.13 | p95 0.1.13 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.152 a 0.168 | 0.143 a 0.173 | 0.161 a 0.241 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.235 a 0.266 | 0.218 a 0.257 | 0.248 a 0.326 | 0.34 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.337 a 0.367 | 0.325 a 0.330 | 0.384 a 0.532 | 0.50 a 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.408 a 0.442 | 0.381 a 0.417 | 0.430 a 0.659 | 1.29 a 1.39 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.384 a 0.411 | 0.377 a 0.416 | 0.628 a 0.658 | 1.69 a 1.71 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 a 0.513 | 0.460 a 0.510 | 0.499 a 0.709 | 1.86 a 1.97 |
| `system.rs` | 101 | 39,743 a 39,908 | 39,775 a 39,915 | 0.500 a 0.516 | 0.494 a 0.535 | 0.535 a 0.875 | 1.31 a 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.843 a 0.899 | 0.844 a 0.869 | 0.947 a 0.997 | 4.46 a 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.095 a 1.109 | 1.058 a 1.084 | 1.135 a 1.206 | 5.36 a 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.418 a 3.493 | 3.347 a 3.497 | 3.907 a 4.679 | 26.45 a 27.43 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 9.136 a 9.167 | 8.714 a 8.907 | 9.844 a 10.115 | 81.68 a 85.60 |

- **Ocho de los once programas responden dentro de los rangos de la 0.1.12 o se solapan con ellos,**
  con el mismo número de pasos; `system.rs` inicia su `HashMap` a partir de bytes aleatorios en
  ambas versiones.
- **`examples/vorgaenge`, `collections.rs` e `integers.rs` quedaron más bajos en cada ejecución,**
  de 0.325 a 0.330 ms frente a 0.337 a 0.367 ms, de 1.058 a 1.084 ms frente a 1.095 a 1.109 ms y de
  8.71 a 8.91 ms frente a 9.14 a 9.17 ms, con los mismos pasos. El intérprete no cambió, y por qué
  quedaron más bajos no se investigó. En la primera pasada `examples/vorgaenge` también quedó más
  bajo, de 0.327 a 0.335 ms frente a 0.341 a 0.361 ms, mientras que `collections.rs`, de 1.054 a
  1.082 ms frente a 1.071 a 1.074 ms, e `integers.rs`, de 8.87 a 9.32 ms frente a 9.09 a 9.19 ms,
  se solaparon.

### La misma llamada por cuatro vías en la 0.1.13

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultadas por cuatro vías por un cliente en Python, en la segunda
pasada, con 0.02 a 0.04 procesadores de otros procesos. La fase mide solo el programa nuevo. Las
cifras de la 0.1.12 son las de su sección, que se midió en una máquina ocupada.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.282 a 0.349 | 0.334 a 0.387 | 0.780 a 0.911 |
| API HTTP: run | `/small` | 8 | 2000 | 0.377 a 0.390 | 0.391 a 0.403 | 0.594 a 0.945 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.399 a 0.402 | 0.416 a 0.425 | 0.587 a 0.798 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.091 a 0.095 | 0.097 a 0.107 | 0.140 a 0.168 |
| Navegador: GET | `/large` | 196 | 2000 | 0.489 a 0.551 | 0.566 a 0.597 | 1.137 a 1.225 |
| API HTTP: run | `/large` | 196 | 2000 | 0.579 | 0.603 a 0.608 | 1.193 a 1.318 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.608 a 0.609 | 0.634 a 0.638 | 1.186 a 1.368 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.289 a 0.299 | 0.298 a 0.594 | 0.458 a 0.696 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.995 a 7.100 | 7.579 a 8.058 | 11.921 a 56.627 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.408 a 7.520 | 7.915 a 8.043 | 9.135 a 11.068 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.505 a 7.591 | 8.101 a 8.137 | 10.904 a 39.652 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.824 a 6.871 | 7.708 a 9.456 | 33.949 a 65.633 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.231 a 37.476 | 43.457 a 44.519 | 51.933 a 58.017 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.460 a 37.586 | 48.844 a 49.779 | 52.096 a 54.555 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.437 a 38.238 | 44.398 a 51.118 | 51.490 a 56.676 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.587 a 37.077 | 41.088 a 43.207 | 49.751 a 50.772 |

- **Cada línea quedó dentro de los rangos de la sección de la 0.1.12 o por debajo de ellos,** para
  una página sin cambios y tras un cambio: de 6.82 a 7.59 ms para la página pequeña tras un cambio,
  frente a 6.70 a 11.64 ms, y de 36.59 a 38.24 ms para la grande, frente a 37.36 a 136.10 ms.

### El playground en la 0.1.13

La fase `playground`, nueva en esta versión, tres ejecuciones, cada una un playground para 15
sesiones sin frontera, con sus vistas previas en un segundo puerto y las carpetas de sus sesiones en
el disco duro. Cada ejecución inicia las 15 sesiones una tras otra y pide a cada una su primera
vista previa, lee la memoria residente de los dos procesos de cada sesión y del propio playground,
consulta una sesión 2,000 veces y guarda su página 200 veces, cada guardado con una etiqueta nueva
del botón, y reinicia cada sesión. Después sirve la misma página con `serve` y la consulta y la
guarda las mismas veces, como la medida con la que se compara el playground. Cada respuesta se
comprueba por la etiqueta que tiene que mostrar y por si esta petición la preparó. La página es
`examples/playground/index.rs`, 124 líneas. Las ejecuciones encontraron 0.04, 0.89 y 1.05
procesadores de otros procesos, con una carga de 3.3 a 4.0 al terminar. Un cliente en Python, una
conexión nueva para cada petición.

| Medición | Muestras por ejecución | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: |
| El inicio de una sesión: `POST /.rusterpret/playground/session` hasta su respuesta | 15 | 7.798 a 8.278 | 8.241 a 8.769 | 8.433 a 11.574 |
| La primera vista previa de una sesión, que prepara su página | 15 | 71.027 a 74.184 | 76.057 a 81.528 | 80.605 a 89.293 |
| Una vista previa sin cambios | 2000 | 0.507 a 0.512 | 0.544 a 0.683 | 1.122 a 4.606 |
| Un guardado a través de la interfaz hasta que la vista previa lo muestra | 200 | 24.211 a 29.481 | 33.028 a 49.072 | 65.665 a 224.742 |
| Un reinicio: la sesión termina y empieza una nueva | 15 | 10.734 a 11.067 | 11.336 a 14.659 | 12.168 a 191.696 |
| La primera vista previa tras un reinicio | 15 | 71.786 a 74.789 | 78.588 a 86.766 | 84.756 a 86.893 |
| La misma página desde `serve`: un `GET` sin cambios | 2000 | 0.379 a 0.393 | 0.449 a 0.502 | 0.859 a 4.205 |
| La misma página desde `serve`: un guardado en el disco y el `GET` | 200 | 23.633 a 27.146 | 28.110 a 91.019 | 60.187 a 383.226 |

| Memoria residente | Muestras por ejecución | Mediana |
| --- | ---: | ---: |
| El servidor de una sesión tras su primera vista previa | 15 | 31.7 MiB |
| El proceso de análisis de una sesión tras su primera vista previa | 15 | 96.1 a 96.3 MiB |
| Los dos procesos de una sesión tras su primera vista previa | 15 | 127.8 a 127.9 MiB |
| Los dos procesos de una sesión tras 200 guardados | 1 | 142.4 a 142.5 MiB |
| El propio playground con 15 sesiones | 1 | 28.8 MiB |

- **Una sesión arranca en unos 8 ms, y su primera vista previa tarda de 71 a 74 ms.** Una sesión es
  un proceso propio con un proceso de análisis propio, así que su primera vista previa prepara su
  página en un proceso de análisis nuevo; un reinicio es lo mismo otra vez, 11 ms y de 72 a
  75 ms.
- **Una vista previa sin cambios tarda 0.51 ms de mediana, de 0.12 a 0.13 ms más que la misma
  página desde `serve` en la misma ejecución.** La petición atraviesa el playground y la sesión, y
  la respuesta vuelve por una tubería como JSON.
- **Un guardado hasta que la vista previa lo muestra tarda de 24.2 a 29.5 ms de mediana, de 0.6 a
  2.3 ms más que un guardado en el disco y un `GET` desde `serve` en la misma ejecución.**
- **Una sesión ocupa 128 MiB en sus dos procesos tras su primera vista previa,** 31.7 MiB en su
  servidor y 96 MiB en su proceso de análisis, y 142 MiB tras 200 guardados. Las 15 sesiones de una
  ejecución ocuparon unos 1.9 GiB juntas, y las 8 sesiones que un playground mantiene por defecto
  ocupan unos 1.0 GiB. El propio playground ocupa 28.8 MiB con 15 sesiones.

### Una instalación nueva en Linux en la 0.1.13

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `aa1e014`,
cuyo código es el código publicado salvo el número de versión, que `Cargo.toml` todavía daba como
0.1.12; por eso la tabla nombra la 0.1.12. Cada respuesta se comprobó por su estado, su versión,
cómo se preparó y su cuerpo, y cada respuesta es una línea de un archivo en bruto. Las ejecuciones
empezaron con una carga de 3.5, 5.8 y 11.5, la última durante una compilación de otro proyecto de
la máquina.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.8 s | 0.7 s | 3.7 s |
| La toolchain, descargada e instalada | 28.1 s | 25.0 s | 30.1 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 11.4 s | 9.7 s | 11.5 s |
| Tamaño del comando instalado | 1,732,168 bytes | 1,732,128 bytes | 1,732,160 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 16.59 s | 16.78 s | 16.86 s |
| De él, la preparación de la biblioteca estándar | 16.58 s | 16.77 s | 16.86 s |
| Tamaño de la carpeta de caché después | 105,767,704 bytes | 105,768,205 bytes | 105,768,126 bytes |
| Primera petición tras el primer arranque, `/calculator` | 117.89 ms | 115.38 ms | 114.97 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.08 a 30.37 | 31.98 a 34.36 | 49.45 a 50.59 | 55.86 a 73.20 |
| Petición sin cambios de la página preparada | 2000 | 0.276 a 0.292 | 0.357 a 0.398 | 0.390 a 0.537 | 0.550 a 0.605 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.292 a 8.002 | 7.469 a 10.944 | 23.024 a 23.251 | 25.153 a 25.959 |
| El guardado en sí | 200 | 0.139 a 130.974 | 38.687 a 453.123 | 0.225 a 5.901 | 0.267 a 24.101 |
| Desde antes del guardado hasta la respuesta | 200 | 6.471 a 139.651 | 45.312 a 461.034 | 23.328 a 28.859 | 27.484 a 51.409 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.5 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 155.1 a 162.2 MiB |  |

Lo que dicen las cifras, frente a la sección de la 0.1.12, que también se midió en una máquina
ocupada:

- **La instalación única tardó de 52.2 a 62.2 segundos,** frente a 44.9 y 47.5 segundos en dos
  ejecuciones de la 0.1.12 y 102.5 en su tercera. La toolchain tardó de 25.0 a 30.1 s en
  descargarse e instalarse, frente a 20.5 a 23.1 s en las dos ejecuciones más tranquilas de la
  0.1.12, la compilación de 9.7 a 11.5 s frente a 8.5 a 9.2 s, y el primer arranque de 16.6 a
  16.9 s frente a 15.1 s. Qué parte de ello es la carga y qué parte el código nuevo no se midió por
  separado; los primeros arranques de la segunda pasada, por turnos con la 0.1.12 con una carga
  menor, se solapan (más abajo). El comando instalado tiene de 1,732,128 a 1,732,168 bytes, de
  207,568 a 207,688 bytes más que la 0.1.12; 58,721 bytes de ellos son los archivos de la página
  del playground y de su ejemplo, que se compilan en él.
- **La primera petición tras un arranque del servidor, una petición sin cambios y la primera
  petición tras un cambio tardan lo mismo que en la 0.1.12, dentro de los rangos de las
  ejecuciones:** de 30.1 a 30.4 ms frente a 30.1 a 31.6 ms, de 0.28 a 0.29 ms frente a 0.28 a
  0.30 ms, y de 6.3 a 8.0 ms frente a 6.5 a 7.4 ms para `examples/calculator.rs`, contando desde el
  final del guardado.
- **El guardado en sí tardó 79 y 131 ms de mediana en dos ejecuciones,** para la página pequeña, y
  0.14 ms en la tercera; el disco es un disco duro en el que otros proyectos de la máquina escribían
  al mismo tiempo. Un guardado de la 0.1.12 había tardado de 41 a 45 ms en una de sus ejecuciones
  de la misma manera.

### El primer arranque y el tamaño en la 0.1.13

| Medición | 0.1.12 | 0.1.13 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos, en la segunda pasada | 14.41 a 14.77 s | 13.85 a 14.62 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,516,368 bytes una vez instalado | 1,727,504 bytes |
| `cargo build --release` desde un directorio target limpio | 7.87 s en la sección de la 0.1.12 | 8.62 s, con una carga de 0.85 |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.8 a 35.7 MiB | 34.0 MiB |
| Memoria residente del servidor después de ellas | 33.8 a 35.7 MiB | 34.0 MiB |

Los primeros arranques de las dos versiones se solapan. La biblioteca preparada es la misma. El
binario es un 13.9 por ciento más grande, 211,136 bytes más que la 0.1.12 una vez instalada. Los
archivos de la página del playground y de su ejemplo, 58,721 bytes, se compilan en él; cómo se
reparte el resto no se midió. A lo largo de las 2,000 preparaciones del benchmark el servidor no
creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.13

La fase `pages`, como en la sección de la 0.1.4, una ejecución por versión, a las 15:08, con una
carga de 4.3.

| Después de | 0.1.12, servidor | 0.1.13, servidor | 0.1.12, proceso de análisis | 0.1.13, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.6 MiB | 27.1 MiB |
| 24 páginas, primera preparación de cada una | 75.9 MiB | 75.9 MiB | 112.2 MiB | 114.9 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 130.5 MiB | 130.3 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 132.8 MiB | 130.5 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.12,** y el proceso de análisis queda entre 2.3 MiB
  por debajo y 2.7 MiB por encima, con una ejecución cada uno, como entre versiones anteriores.

### La primera pasada de la medición de la 0.1.13

La primera pasada ejecutó las siete fases de 14:08 a 15:27, mientras otro proyecto de la máquina
ejecutaba sus pruebas y compilaciones. Sus cifras se conservan con el log y las esperas en
`research/2026-12-04-playground/measure/first-pass/`, la segunda pasada en `second-pass/`. Las
fases `pages`, `playground` e `install` de arriba son de la primera pasada: las ejecuciones del
playground encontraron de 0.04 a 1.05 procesadores de otros procesos y la comparación de `pages` es
de memoria. Las demás se midieron de nuevo, por estas razones:

- **`benchmarks`:** la tercera ejecución de la 0.1.13 empezó con una carga de 3.3, se topó con una
  compilación del otro proyecto con una carga de hasta 54 y tardó 9 minutos en lugar de 2.
  `measure.py` la repitió dos veces y conservó la ejecución con 1.55 procesadores de otros
  procesos, en la que la primera petición tras una edición del programa de 196 líneas tardó 121.8
  ms de mediana y un caso guardado 1085 ms. Ejecuciones de la 0.1.12 encontraron 0.75 y 1.48
  procesadores y quedaron más altas en líneas sueltas de la misma manera.
- **`starts`:** el primer arranque de la 0.1.12 con una carpeta de caché vacía tardó una vez
  150.34 s, con una carga de 7.4, frente a 15.1 a 18.0 s en sus otros dos arranques y 14.9 a
  15.9 s para la 0.1.13, y la compilación release desde un directorio target limpio tardó 46.26 s
  con una carga de 5.2. Son pruebas de la carga, no resultados.
- **`interface`:** en las tres ejecuciones y por las cuatro vías, la primera petición tras un
  cambio de la página pequeña tardó de 22.73 a 33.17 ms de mediana, y una vez 97.14 ms por MCP por
  HTTP, con 0.31 a 0.94 procesadores de otros procesos, donde la sección de la 0.1.12 tenía de 6.70
  a 11.64 ms; la página grande tardó de 36.52 a 39.06 ms, como antes. Lado a lado en la misma
  carpeta, con `serve --api`, un `rusterpret mcp` al lado y 2,000 peticiones antes de los cambios,
  ambos programas tardaron de 7.0 a 7.6 ms con una carga de 5 a 7, y en la segunda pasada la fase
  dio de 6.8 a 7.6 ms. Lo que hizo más lenta la primera pasada para la página pequeña no se
  encontró; no es una propiedad de la versión.
- **`pause`** se ejecutó de nuevo porque tarda un minuto: sin pausa dio 37.4 ms frente a 35.2 ms en
  la primera pasada y 35.5 ms frente a 37.8 ms en la segunda.

## 0.1.12

Medido el 2026-12-04 entre las 10:07 y las 10:56 en la máquina con Linux descrita en la 0.0.3, con
la misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la
0.1.11, en una máquina ocupada (véase la carga más abajo). Lo que cambió en el camino de una
petición: el servidor lee el código fuente de una página en cada petición, y cada archivo que
entrega, desde un descriptor abierto de la carpeta servida con `O_NOFOLLOW`, lo que supone un
`openat`, un `close` y un `lseek` más en cada petición de una página preparada (véase «Una carpeta
abierta más por petición en la 0.1.12»); las operaciones de la interfaz recorren sus rutas como lo
hacen las llamadas de una página; y mientras la interfaz está activa, el compilador lee los archivos
de una página mediante el mismo recorrido.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,520,104 bytes |
| Comparado con | `rusterpret` 0.1.11 tal como se instala desde crates.io, 1,487,272 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | ocupada. Las pruebas, el fuzzing y Miri de otros dos proyectos de la máquina se ejecutaron durante toda la mañana, en el mismo disco, y una espera de una máquina en reposo de las 08:00 a las 10:07 no encontró ninguna. Antes de cada ejecución, `measure.py` esperó una carga media del último minuto por debajo de 0.9 e imprimió la espera: de 19 esperas, 9 alcanzaron el umbral y 10 no, ocho tras 60 s y dos tras 300 s, con una carga de 1.80 a 11.06 al terminar, tras lo cual midió de todos modos. Otros procesos usaron de 0.34 a 1.33 procesadores durante las ejecuciones del benchmark contra la 0.1.11 y de 0.05 a 0.61 durante las de la 0.1.12, y 0.12, 1.67 y 2.08 procesadores durante las tres ejecuciones de la fase `interface`. La fase `install` no los cuenta; sus tres ejecuciones comenzaron con una carga de 4.75, 4.03 y 2.86 |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`starts`, `pause`, `pages`, `interface` e `install`, sobre el commit `3f7f65c`, cuyo código es el
código publicado. Las comparaciones con los programas uno junto a otro dicen cómo se midieron. Cada
tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos si una columna no
indica otra cosa, salvo la tabla de la puesta a punto única, con un valor por ejecución, la de la
fase `pause`, con 15 arranques por fila, la de las 24 páginas, con una ejecución por versión, y las
comparaciones con los programas uno junto a otro. Las bibliotecas preparadas se expulsaron de la
caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `long` y `endurance` no
se ejecutaron para la 0.1.12: los procesos de análisis leen los archivos de una página de otra
manera solo mientras la interfaz está activa, algo que estas fases no usan, y las cifras de
`endurance` de la 0.1.8 valen para ellas. Por la carga, las cifras de esta sección no son las de una
máquina en reposo. Donde las dos versiones se ejecutaron por turnos en la misma fase, encontraron el
mismo tipo de carga; donde una fila se compara con la sección de la 0.1.11, que se midió en una
máquina en reposo, el texto lo dice.

### Una instalación nueva en Linux en la 0.1.12

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `3f7f65c`.
Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo, y cada respuesta
es una línea de un archivo en bruto. Las tres ejecuciones encontraron la carga descrita arriba, la
primera la que más.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.9 s | 0.8 s | 0.8 s |
| La toolchain, descargada e instalada | 50.8 s | 20.5 s | 23.1 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 9.2 s | 8.5 s | 8.5 s |
| Tamaño del comando instalado | 1,524,480 bytes | 1,524,520 bytes | 1,524,560 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 41.58 s | 15.12 s | 15.12 s |
| De él, la preparación de la biblioteca estándar | 41.57 s | 15.11 s | 15.11 s |
| Tamaño de la carpeta de caché después | 105,752,850 bytes | 105,752,128 bytes | 105,752,064 bytes |
| Primera petición tras el primer arranque, `/calculator` | 113.48 ms | 114.08 ms | 117.44 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.10 a 31.56 | 34.06 a 42.06 | 49.49 a 50.74 | 57.56 a 64.69 |
| Petición sin cambios de la página preparada | 2000 | 0.277 a 0.302 | 0.371 a 0.388 | 0.381 a 0.458 | 0.554 a 0.601 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.486 a 7.358 | 9.258 a 12.039 | 23.344 a 24.294 | 26.730 a 34.536 |
| El guardado en sí | 200 | 0.162 a 45.167 | 30.310 a 400.027 | 0.193 a 41.014 | 0.268 a 276.456 |
| Desde antes del guardado hasta la respuesta | 200 | 6.774 a 53.834 | 39.210 a 410.190 | 23.550 a 66.202 | 27.200 a 301.836 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 81.1 a 92.3 MiB |  |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 156.6 a 160.8 MiB |  |

Qué dicen las cifras, frente a la sección de la 0.1.11, que se midió en una máquina en reposo:

- **La puesta a punto única tardó 44.9 y 47.5 segundos en la segunda y la tercera ejecución,**
  frente a 41.8 a 43.4 segundos de la 0.1.11, y 102.5 segundos en la primera, cuya toolchain tardó
  50.8 s en descargarse e instalarse y cuyo primer arranque tardó 41.6 s, con una carga de 4.75 al
  comenzar. La biblioteca estándar tardó 15.1 s en el primer arranque de las otras dos ejecuciones,
  frente a 14.2 a 14.5 s, y la compilación de 8.5 a 9.2 s, frente a 7.6 a 7.9 s. El comando
  instalado tiene de 1,524,480 a 1,524,560 bytes, frente a 1,491,808 a 1,491,880, y la carpeta de
  caché es de 11,246 a 12,392 bytes más pequeña, lo que no se investigó.

- **La primera petición tras el primer arranque tarda de 113 a 117 ms,** frente a 111 a 116 ms. Tras
  un arranque posterior del servidor, tarda de 30.1 a 31.6 ms para la página pequeña y de 49.5 a
  50.7 ms para la página con un módulo, frente a 29.5 a 30.1 ms y 47.9 a 49.6 ms.

- **Una petición sin cambios tarda de 0.28 a 0.30 ms** para la página pequeña, frente a 0.28 a 0.29
  ms, y de 0.38 a 0.46 ms para la página con un módulo, frente a 0.39 a 0.51 ms, con el cliente en
  Python.

- **La primera petición tras un cambio tarda de 6.5 a 7.4 ms** para la página pequeña y de 23.3 a
  24.3 ms para la página con un módulo, contados desde el final del guardado, frente a 6.2 a 6.3 ms
  y 22.4 a 22.7 ms. El guardado en sí tardó de 0.16 a 0.21 ms en la mediana en las dos primeras
  ejecuciones y de 41 a 45 ms en la tercera, cuya causa no se investigó.

### Peticiones en la 0.1.12

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.11 y tres contra la 0.1.12, por
turnos.

| Medición | Muestras por ejecución | Mediana 0.1.11 | p95 0.1.11 | Mediana 0.1.12 | p95 0.1.12 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.739 a 7.209 | 10.148 a 11.518 | 6.734 a 7.085 | 7.442 a 10.777 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.960 a 35.518 | 47.221 a 50.534 | 34.982 a 47.973 | 48.951 a 56.515 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.144 a 0.198 | 0.173 a 0.250 | 0.179 a 0.206 | 0.220 a 0.270 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.202 a 6.622 | 6.904 a 7.573 | 6.374 a 6.624 | 7.318 a 7.831 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.189 a 8.268 | 9.418 a 36.969 | 8.037 a 8.339 | 8.773 a 11.660 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.326 a 10.693 | 15.387 a 46.151 | 10.257 a 10.410 | 15.108 a 15.968 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 37.358 a 40.291 | 50.003 a 52.240 | 36.686 a 37.178 | 43.347 a 50.052 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.592 a 25.952 | 29.091 a 38.784 | 25.389 a 33.583 | 27.894 a 119.152 |
| Petición `fib(27)`, interpretada | 30 | 33.885 a 34.569 | 35.351 a 42.064 | 32.512 a 34.189 | 34.883 a 35.064 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.554 a 0.559 | 0.567 a 0.573 | 0.530 a 0.557 | 0.562 a 0.569 |
| Petición detenida por el límite de pasos | 10 | 518.741 a 524.226 | 524.431 a 537.178 | 506.139 a 525.614 | 524.977 a 544.513 |

- **Una petición de una página preparada de 7 líneas tardó de 0.179 a 0.206 ms en la mediana,**
  frente a 0.144 a 0.198 ms, y su petición más rápida quedó de 6 a 16 µs por encima de la de la
  0.1.11 en cada par de ejecuciones, de 0.140 a 0.151 ms frente a 0.134 a 0.135 ms. La razón es una
  carpeta abierta más por petición, más abajo.

- **Las demás filas tardan lo mismo que en la 0.1.11 o menos, dentro de los rangos de las
  ejecuciones,** por ejemplo de 6.37 a 6.62 ms frente a 6.20 a 6.62 ms tras una edición del programa
  de 7 líneas, de 36.69 a 37.18 ms frente a 37.36 a 40.29 ms tras una edición del programa de 196
  líneas, y de 32.51 a 34.19 ms frente a 33.89 a 34.57 ms para `fib(27)`. Dos filas quedaron más
  altas en algunas ejecuciones: la primera petición de un proceso nuevo tardó 34.98 y 36.30 ms en la
  mediana en dos ejecuciones y 47.97 ms en la tercera, cuya petición más rápida tardó 34.20 ms, y la
  primera petición tras una edición de un módulo tardó 25.39 ms en una ejecución y 30.23 y 33.58 ms
  en las otras dos, que encontraron 0.59 y 0.61 procesadores de otros procesos y un p95 de 49.4 y
  119.2 ms, frente a 25.59 a 25.95 ms de la 0.1.11.

| Medición | Muestras por ejecución | Mediana 0.1.11 | p95 0.1.11 | Mediana 0.1.12 | p95 0.1.12 | Más alto 0.1.12 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 78.128 a 78.525 | 134.608 a 301.749 | 67.220 a 137.792 | 78.817 a 226.415 | 100.593 a 1443.084 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.392 a 0.426 | 0.539 a 0.739 | 0.423 a 0.429 | 0.504 a 0.732 | 1.022 a 1.216 |
| Lista leída del almacén | 300 | 0.369 a 0.396 | 0.397 a 0.419 | 0.376 a 0.398 | 0.397 a 0.660 | 0.709 a 0.718 |

- **Guardar un expediente, que espera dos veces al disco duro, tardó de 67.22 a 137.79 ms en la
  mediana** frente a 78.13 a 78.53 ms, donde la 0.1.11 había tardado de 67.00 a 67.02 ms en su
  propia sección, en una máquina en reposo. Un expediente que ya está guardado tardó de 0.423 a
  0.429 ms frente a 0.392 a 0.426 ms, y la lista de 0.376 a 0.398 ms frente a 0.369 a 0.396 ms.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.11 | Más bajo y más alto 0.1.11 | Mediana 0.1.12 | Más bajo y más alto 0.1.12 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.1 | 34.1 a 1254.5 | 35.9 | 34.5 a 49.5 |
| 0.2 segundos | 27.3 | 25.7 a 35.0 | 27.2 | 25.9 a 30.2 |
| 0.5 segundos | 26.6 | 25.8 a 29.2 | 27.5 | 26.4 a 44.0 |
| 1.0 segundos | 27.3 | 25.8 a 40.8 | 27.6 | 26.6 a 28.3 |

- **La primera petición tarda lo mismo que en la 0.1.11 o hasta 0.9 ms más** en la mediana: 35.9 ms
  frente a 35.1 ms sin pausa, y de 27.2 a 27.6 ms frente a 26.6 a 27.3 ms tras una.

### Una carpeta abierta más por petición en la 0.1.12

La 0.1.11 leía el código fuente de una página en cada petición por su ruta. La 0.1.12 abre la
carpeta servida por su ruta canónica con `O_PATH` y `O_NOFOLLOW` y después el código fuente relativo
a ella, de modo que una carpeta sustituida entretanto por un enlace no lleva a ninguna otra parte.
Contado con `strace` sobre 100 peticiones sin cambios de `tests/programs/doubled.rs`, tras 3
peticiones de calentamiento, con las dos versiones compiladas con `cargo install --path` desde su
etiqueta y su commit, una petición de la 0.1.12 hace un `openat`, un `close` y un `lseek` más que
una de la 0.1.11, y cada una de las demás llamadas al sistema las mismas veces: 2 `openat` frente a
1, 3 `close` frente a 2, y el `lseek` que hace `read_to_string` sobre un archivo abierto.
Consultados por turnos por HTTP con un cliente en Python, en nueve rondas de 300 peticiones con una
carga de 5.5 a 9.1, la 0.1.11 instalada tardó de 0.269 a 0.295 ms en las medianas de las rondas, el
código de la 0.1.11 de 0.273 a 0.312 ms y el código de la 0.1.12 de 0.273 a 0.306 ms, compilados los
dos de la misma manera: una diferencia de unos pocos microsegundos es menor que la dispersión de ese
cliente. El benchmark, con su cliente en Rust, muestra una diferencia de 6 a 16 µs en las peticiones
más rápidas; cuánto de ella suponen las tres llamadas no se midió por separado. Mantener la carpeta
abierta entre peticiones las ahorraría, y es trabajo pendiente
(`research/2026-12-04-request-reads`).

### Páginas normales en la 0.1.12

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.11 | Pasos por petición, 0.1.12 | Mediana 0.1.11 | Mediana 0.1.12 | p95 0.1.12 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.143 a 0.192 | 0.177 a 0.193 | 0.220 a 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.204 a 0.247 | 0.229 a 0.271 | 0.329 a 0.372 | 0.34 a 0.36 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.323 a 0.357 | 0.335 a 0.349 | 0.399 a 0.545 | 0.54 a 0.55 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.389 a 0.395 | 0.390 a 0.427 | 0.450 a 0.692 | 1.26 a 1.35 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.379 a 0.389 | 0.372 a 0.388 | 0.430 a 0.652 | 1.67 a 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.461 a 0.483 | 0.469 a 0.478 | 0.507 a 0.740 | 1.87 a 1.90 |
| `system.rs` | 101 | 39,745 a 39,852 | 39,775 a 39,912 | 0.507 a 0.523 | 0.502 a 0.529 | 0.536 a 0.877 | 1.25 a 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.833 a 0.851 | 0.842 a 0.849 | 0.941 a 0.965 | 4.23 a 4.61 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.052 a 1.088 | 1.061 a 1.106 | 1.154 a 1.793 | 5.22 a 5.40 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.329 a 3.381 | 3.428 a 3.470 | 3.678 a 4.606 | 24.87 a 25.96 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.983 a 9.145 | 9.131 a 9.168 | 10.470 a 16.016 | 82.02 a 85.43 |

- **Diez de los once programas responden tan rápido como en la 0.1.11.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes; `system.rs` inicia su `HashMap` a
  partir de bytes aleatorios en las dos versiones.

- **`math.rs` quedó más alto en todas las ejecuciones,** con los mismos pasos: de 3.43 a 3.47 ms
  frente a 3.33 a 3.38 ms. Con los programas uno junto a otro, en siete rondas de 200 peticiones con
  un cliente en Python y una carga de 10.7 a 11.0, la 0.1.11 instalada, el código de la 0.1.11 y el
  código de la 0.1.12, compilados los dos con `cargo install --path`, tardaron de 3.618 a 3.760, de
  3.579 a 3.760 y de 3.568 a 3.723 ms en las medianas de las rondas, sin ningún orden que siga al
  código, como en la 0.1.11 (`research/2026-12-04-request-reads`).

### La misma llamada por cuatro vías en la 0.1.12

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.11 son las de su sección, medidas en una máquina en
reposo.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.298 a 0.353 | 0.377 a 0.411 | 0.757 a 0.898 |
| API HTTP: run | `/small` | 8 | 2000 | 0.385 a 0.402 | 0.400 a 0.462 | 0.654 a 0.831 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.408 a 0.428 | 0.426 a 0.491 | 0.552 a 0.932 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.091 a 0.097 | 0.097 a 0.103 | 0.167 a 0.200 |
| Navegador: GET | `/large` | 196 | 2000 | 0.561 a 0.589 | 0.626 a 0.916 | 1.240 a 2.524 |
| API HTTP: run | `/large` | 196 | 2000 | 0.591 a 0.638 | 0.623 a 1.072 | 1.204 a 4.480 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.622 a 0.676 | 0.659 a 1.329 | 1.188 a 3.763 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.293 a 0.315 | 0.560 a 0.564 | 0.692 a 0.717 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.111 a 7.904 | 7.808 a 9.005 | 9.055 a 50.419 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.408 a 8.554 | 8.164 a 154.014 | 59.912 a 521.879 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.268 a 11.637 | 8.138 a 230.837 | 11.242 a 1014.234 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.698 a 7.639 | 8.309 a 9.933 | 33.637 a 63.889 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.356 a 42.906 | 44.248 a 90.308 | 54.003 a 358.259 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.709 a 51.374 | 50.273 a 232.571 | 54.640 a 527.526 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 38.018 a 62.001 | 49.198 a 250.643 | 52.443 a 657.871 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 37.391 a 136.103 | 50.424 a 240.904 | 113.487 a 827.357 |

- **En la primera ejecución, con 0.12 procesadores de otros procesos, cada fila quedó dentro del
  rango de la 0.1.11 o como mucho 0.006 ms por encima para una página sin cambios:** 0.353, 0.385 y
  0.408 ms para la página pequeña a través del navegador, la API HTTP y MCP sobre HTTP, frente a
  como mucho 0.349, 0.380 y 0.404 ms, y 0.622 ms frente a 0.616 ms para la página grande a través de
  MCP sobre HTTP, unos pocos microsegundos como en el benchmark. **Tras un cambio quedó como mucho
  0.38 ms por encima,** 37.391 ms frente a como mucho 37.010 ms para la página grande a través de
  MCP sobre la entrada estándar.

- **Las otras dos ejecuciones encontraron 1.67 y 2.08 procesadores de otros procesos** y quedaron
  más altas, hasta 0.676 ms para una página sin cambios y hasta 136.1 ms en la mediana tras un
  cambio de la página grande.

### El primer arranque y el tamaño en la 0.1.12

| Medición | 0.1.11 | 0.1.12 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.07 a 14.80 s | 14.64 a 14.78 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,487,272 bytes una vez instalado | 1,520,104 bytes |
| `cargo build --release` desde un directorio target limpio | 7.75 s en la sección de la 0.1.11 | 7.87 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.7 a 35.6 MiB | 33.8 a 35.7 MiB |
| Memoria residente del servidor después de ellas | 33.7 a 35.6 MiB | 33.8 a 35.7 MiB |

Los primeros arranques de las dos versiones se solapan; cada uno esperó una carga por debajo de 0.9
y la alcanzó. La biblioteca preparada es la misma. El binario es un 2.2 por ciento más grande,
32,832 bytes más que la 0.1.11 una vez instalada. La 0.1.12 añade el recorrido para las operaciones
de la interfaz y para el compilador, las lecturas vinculadas del servidor y la regla para un archivo
sin extensión. A lo largo de las 2,000 preparaciones del benchmark, el servidor no creció en ninguna
de las dos versiones.

### Memoria con 24 páginas en la 0.1.12

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 10:47, con una
carga de 8.

| Después de | 0.1.11, servidor | 0.1.12, servidor | 0.1.11, proceso de análisis | 0.1.12, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.5 MiB |
| 24 páginas, primera preparación de cada una | 75.9 MiB | 75.9 MiB | 124.2 MiB | 124.0 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 130.5 MiB | 129.2 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 130.6 MiB | 135.4 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.11,** y el proceso de análisis queda entre 1.3
  MiB por debajo y 4.8 MiB por encima, con una ejecución por versión; en la 0.1.11 quedaba de 0.5 a
  3.9 MiB por encima de la 0.1.10 de la misma manera.

## 0.1.11

Medido el 2026-12-03 entre las 23:34 y las 00:02 del día siguiente en la máquina con Linux descrita
en la 0.0.3, con la misma toolchain y tras el mismo arranque de la máquina que las mediciones de la
0.1.1 a la 0.1.10. Lo que cambió en el camino de una petición: cada llamada de una página que recibe
una ruta la recorre desde un descriptor abierto de la carpeta servida, una petición abre ese
descriptor en su primera llamada de ese tipo, y el intérprete atiende `chdir`, `futimens` y
`fsetattrlist`. Una página que no llama a ninguna función de archivos ejecuta el mismo código que en
la 0.1.10. Un primer inicio de la medición a las 23:26 se detuvo, porque el candidato todavía llevaba
el número 0.1.10 y por eso compartía su biblioteca preparada con el programa más antiguo; una
detención que no llegó al proceso de medición lo dejó en marcha junto al segundo inicio durante seis
minutos. Los dos se detuvieron, la carpeta de resultados se vació, y todo lo de esta sección procede
del inicio de las 23:34.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,487,232 bytes |
| Comparado con | `rusterpret` 0.1.10 tal como se instala desde crates.io, 1,442,272 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. Antes de cada ejecución, `measure.py` esperó una carga media del último minuto inferior a 0.9, e imprimió la espera: 19 esperas, que alcanzaron todas el umbral, la más larga tras 60 s. Los demás procesos usaron de 0.04 a 0.09 procesadores durante cada ejecución del benchmark. La fase `install` no los cuenta. Otro proyecto de la máquina retuvo su trabajo pesado durante este intervalo |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`starts`, `pause`, `pages`, `interface` e `install`, sobre el commit `e5d4f0e`, cuyo código es el
código publicado; el árbol de trabajo solo contenía cambios de los documentos. Las comparaciones con
los programas uno junto a otro dicen cómo se midieron. Cada tabla da el valor más bajo y el más alto
de tres ejecuciones, en milisegundos si una columna no indica otra cosa, salvo la tabla de la puesta
a punto única, con un valor por ejecución, la de la fase `pause`, con 15 arranques por fila, la de
las 24 páginas, con una ejecución por versión, y las comparaciones con los programas uno junto a
otro. Las bibliotecas preparadas se expulsaron de la caché de páginas antes de cada ejecución del
benchmark. Las fases `written`, `long` y `endurance` no se ejecutaron para la 0.1.11: los procesos de
análisis no cambiaron, y las cifras de `endurance` de la 0.1.8 valen para ellas.

### Una instalación nueva en Linux en la 0.1.11

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `e5d4f0e`.
Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo, y cada respuesta
es una línea de un archivo en bruto.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.6 s | 0.7 s | 0.7 s |
| La toolchain, descargada e instalada | 20.6 s | 19.0 s | 20.5 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.6 s | 7.7 s | 7.9 s |
| Tamaño del comando instalado | 1,491,808 bytes | 1,491,880 bytes | 1,491,808 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.50 s | 14.42 s | 14.25 s |
| De él, la preparación de la biblioteca estándar | 14.50 s | 14.42 s | 14.24 s |
| Tamaño de la carpeta de caché después | 105,764,168 bytes | 105,764,096 bytes | 105,764,456 bytes |
| Primera petición tras el primer arranque, `/calculator` | 111.41 ms | 115.40 ms | 116.21 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 29.54 a 30.13 | 31.76 a 33.06 | 47.93 a 49.58 | 50.16 a 67.46 |
| Petición sin cambios de la página preparada | 2000 | 0.280 a 0.292 | 0.349 a 0.354 | 0.388 a 0.506 | 0.483 a 0.534 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.246 a 6.345 | 8.579 a 9.392 | 22.438 a 22.691 | 23.395 a 31.691 |
| El guardado en sí | 200 | 0.152 a 0.185 | 459.439 a 506.471 | 0.081 a 0.148 | 0.179 a 0.249 |
| Desde antes del guardado hasta la respuesta | 200 | 6.403 a 6.538 | 468.155 a 517.465 | 22.565 a 22.858 | 23.580 a 32.001 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 ms | 7 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.2 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 156.5 a 159.4 MiB | |

Qué dicen las cifras, frente a la sección de la 0.1.10:

- **La puesta a punto única tarda de 41.8 a 43.4 segundos en esta máquina,** frente a 42.2 a 42.6
  segundos de la 0.1.10: de 0.6 a 0.7 s para rustup, de 19.0 a 20.6 s para la toolchain de 1.5 GB,
  que depende de la red, de 7.6 a 7.9 s para la compilación, frente a 7.3 a 7.5 s, y de 14.2 a
  14.5 s para la biblioteca estándar en el primer arranque. El comando instalado tiene de 1,491,808
  a 1,491,880 bytes, frente a 1,446,672 a 1,446,824, y la carpeta de caché es de 11,097 a 12,231
  bytes más grande, lo que no se investigó.
- **La primera petición tras el primer arranque tarda de 111 a 116 ms,** frente a 112 a 118 ms. Tras
  un arranque posterior del servidor, tarda de 29.5 a 30.1 ms para la página pequeña y de 47.9 a
  49.6 ms para la página con un módulo, frente a 29.6 a 30.3 ms y 47.8 a 49.1 ms.
- **Una petición sin cambios tarda de 0.28 a 0.29 ms** para la página pequeña, frente a 0.28 ms, y
  de 0.39 a 0.51 ms para la página con un módulo, frente a 0.38 a 0.50 ms, con el cliente en Python.
- **La primera petición tras un cambio tarda de 6.2 a 6.3 ms** para la página pequeña y de 22.4 a
  22.7 ms para la página con un módulo, contados desde el final del guardado, frente a 6.4 a 6.5 ms
  y 22.4 a 22.9 ms. El guardado en sí tardó de 0.08 a 0.19 ms en la mediana, y su p95 para la página
  pequeña quedó entre 459 y 506 ms, en el disco duro de esta máquina, como en la 0.1.10.

### Peticiones en la 0.1.11

El benchmark de `tests/acceptance.rs`, tres ejecuciones contra la 0.1.10 y tres contra la 0.1.11, por
turnos.

| Medición | Muestras por ejecución | Mediana 0.1.10 | p95 0.1.10 | Mediana 0.1.11 | p95 0.1.11 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.813 a 7.016 | 7.727 a 10.241 | 6.955 a 7.148 | 8.153 a 10.149 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.422 a 35.751 | 51.149 a 53.446 | 35.092 a 35.971 | 50.187 a 52.572 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.174 a 0.194 | 0.233 a 0.257 | 0.144 a 0.165 | 0.181 a 0.223 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.441 a 6.659 | 7.567 a 9.787 | 6.388 a 6.506 | 7.433 a 8.066 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.260 a 8.370 | 10.478 a 12.398 | 8.091 a 8.170 | 10.952 a 11.779 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.149 a 10.582 | 15.641 a 16.663 | 10.275 a 10.316 | 14.278 a 16.299 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.412 a 37.202 | 42.812 a 47.380 | 36.304 a 36.663 | 43.179 a 43.964 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.303 a 25.844 | 26.812 a 33.023 | 25.265 a 25.507 | 27.747 a 28.831 |
| Petición `fib(27)`, interpretada | 30 | 32.361 a 33.369 | 34.425 a 45.572 | 33.471 a 33.782 | 34.959 a 36.104 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.602 a 0.624 | 0.610 a 0.631 | 0.608 a 0.650 | 0.617 a 0.661 |
| Petición detenida por el límite de pasos | 10 | 497.417 a 514.858 | 520.192 a 544.723 | 499.488 a 517.631 | 530.534 a 546.586 |

- **Las peticiones de esta tabla tardan lo mismo que en la 0.1.10 o menos, salvo `fib(27)`.** Una
  petición de una página preparada de 7 líneas tardó de 0.144 a 0.165 ms en la mediana frente a
  0.174 a 0.194 ms, y la primera petición tras una edición del programa de 59 líneas, de 8.09 a
  8.17 ms frente a 8.26 a 8.37 ms. Los rangos de las medianas se solapan en todas las demás filas,
  por ejemplo de 6.39 a 6.51 ms frente a 6.44 a 6.66 ms tras una edición del programa de 7 líneas,
  de 36.30 a 36.66 ms frente a 36.41 a 37.20 ms tras una edición del programa de 196 líneas, y de
  499.5 a 517.6 ms frente a 497.4 a 514.9 ms en el límite de pasos.
- **`fib(27)` quedó más alto en todas las ejecuciones,** de 33.47 a 33.78 ms frente a 32.36 a
  33.37 ms, entre un 1.2 y un 3.4 por ciento, el más bajo frente al más bajo y el más alto frente al
  más alto. Con los programas uno junto a otro, en dos series de siete rondas, cada programa
  respondió la misma página en un puerto propio, por turnos: la 0.1.10 tal como se instala desde
  crates.io, y el código de la 0.1.10 y el código de la 0.1.11, compilados cada uno con
  `cargo install --path` desde un checkout, en las dos series; en la segunda serie, además, el
  código de la 0.1.10 y el código de la 0.1.11, compilados cada uno a partir de un crate empaquetado
  de la manera en que lo compila crates.io, y en la primera, la compilación release del checkout que
  se midió, con 32.35 ms. Las medianas de las rondas fueron 31.55 y 31.38 ms
  para la 0.1.10 instalada, en la primera y en la segunda serie, así que fue más rápida que cada
  compilación de su propio código hecha aquí: 32.26 y 33.34 ms desde el checkout y 32.69 ms desde el
  crate empaquetado. El código de la 0.1.11 tardó 32.43 y 32.34 ms desde el checkout y 32.58 ms desde
  el crate empaquetado. Compilada de la misma manera, la 0.1.11 es tan rápida como la 0.1.10; la
  diferencia sigue a la compilación, como describe el trabajo pendiente para dos compilaciones de un
  mismo intérprete (`research/2026-12-04-side-by-side`).

| Medición | Muestras por ejecución | Mediana 0.1.10 | p95 0.1.10 | Mediana 0.1.11 | p95 0.1.11 | Más alto 0.1.11 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 67.016 a 67.326 | 100.594 a 129.209 | 66.996 a 67.020 | 68.313 a 100.326 | 111.753 a 156.160 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.477 a 0.507 | 0.841 a 0.910 | 0.415 a 0.420 | 0.553 a 0.768 | 1.151 a 1.274 |
| Lista leída del almacén | 300 | 0.385 a 0.413 | 0.436 a 0.469 | 0.388 a 0.390 | 0.458 a 0.666 | 0.716 a 0.728 |

- **Guardar tarda lo mismo que en la 0.1.10, y un expediente que ya está guardado, menos:** de 67.00
  a 67.02 ms frente a 67.02 a 67.33 ms para un expediente nuevo, de 0.415 a 0.420 ms frente a 0.477 a
  0.507 ms para un expediente que ya está guardado, y de 0.388 a 0.390 ms frente a 0.385 a 0.413 ms
  para la lista.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.10 | Más bajo y más alto 0.1.10 | Mediana 0.1.11 | Más bajo y más alto 0.1.11 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.7 | 33.6 a 1229.5 | 35.3 | 33.8 a 49.2 |
| 0.2 segundos | 27.3 | 25.0 a 40.1 | 27.1 | 25.4 a 41.8 |
| 0.5 segundos | 26.8 | 26.3 a 41.4 | 26.9 | 26.1 a 42.4 |
| 1.0 segundos | 27.2 | 26.4 a 40.0 | 27.2 | 26.4 a 29.2 |

- **La primera petición tarda lo mismo que en la 0.1.10** tras cada pausa: 35.3 ms frente a 35.7 ms
  en la mediana sin pausa, y de 26.9 a 27.2 ms frente a 26.8 a 27.3 ms tras una.

### Páginas normales en la 0.1.11

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.10 | Pasos por petición, 0.1.11 | Mediana 0.1.10 | Mediana 0.1.11 | p95 0.1.11 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.167 a 0.210 | 0.144 a 0.192 | 0.164 a 0.249 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.215 a 0.254 | 0.225 a 0.265 | 0.329 a 0.368 | 0.33 a 0.34 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.332 a 0.337 | 0.334 a 0.372 | 0.385 a 0.536 | 0.49 a 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.382 a 0.428 | 0.392 a 0.395 | 0.467 a 0.651 | 1.30 a 1.34 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.375 a 0.413 | 0.386 a 0.420 | 0.571 a 0.640 | 1.66 a 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 a 0.461 | 0.465 a 0.531 | 0.506 a 0.745 | 1.88 a 1.89 |
| `system.rs` | 101 | 39,745 a 39,863 | 39,745 a 39,940 | 0.509 a 0.539 | 0.503 a 0.540 | 0.573 a 0.604 | 1.24 a 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 a 0.874 | 0.842 a 0.885 | 0.942 a 1.026 | 4.30 a 4.60 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.051 a 1.095 | 1.073 a 1.161 | 1.241 a 1.302 | 5.39 a 5.54 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.326 a 3.349 | 3.406 a 3.463 | 4.076 a 4.617 | 24.56 a 26.42 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.798 a 9.088 | 9.004 a 9.131 | 10.201 a 10.552 | 76.63 a 84.95 |

- **Nueve de los once programas responden tan rápido como en la 0.1.10.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes; `system.rs` inicia su `HashMap` a
  partir de bytes aleatorios en las dos versiones.
- **`numbers.rs` y `math.rs` quedaron más altos en todas las ejecuciones,** con los mismos pasos: de
  0.465 a 0.531 ms frente a 0.454 a 0.461 ms, y de 3.41 a 3.46 ms frente a 3.33 a 3.35 ms. Con los
  programas uno junto a otro, como para `fib(27)`, `math.rs` tardó de 3.32 a 3.50 ms con la 0.1.10
  instalada, de 3.585 a 3.635 ms con el código de la 0.1.10 a partir de un crate empaquetado y de
  3.578 a 3.619 ms con el código de la 0.1.11 compilado de la misma manera. Compilada desde el
  checkout, la 0.1.11 quedó un 2.2 por ciento por encima de la 0.1.10 en la mediana de las rondas,
  3.600 frente a 3.522 ms. `integers.rs` tardó de 9.05 a 9.96 ms con los cinco programas, y
  `numbers.rs` de 0.570 a 0.761 ms, sin ningún orden que siga al código.

### La misma llamada por cuatro vías en la 0.1.11

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.10 son las de su sección.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.289 a 0.349 | 0.357 a 0.373 | 0.695 a 0.884 |
| API HTTP: run | `/small` | 8 | 2000 | 0.319 a 0.380 | 0.347 a 0.398 | 0.561 a 0.626 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.343 a 0.404 | 0.420 a 0.446 | 0.581 a 0.640 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.088 a 0.110 | 0.102 a 0.180 | 0.142 a 0.251 |
| Navegador: GET | `/large` | 196 | 2000 | 0.555 a 0.628 | 0.589 a 0.722 | 1.083 a 1.226 |
| API HTTP: run | `/large` | 196 | 2000 | 0.587 a 0.699 | 0.612 a 0.731 | 1.164 a 1.209 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.615 a 0.616 | 0.642 a 0.647 | 1.217 a 1.283 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.274 a 0.299 | 0.552 a 0.590 | 0.649 a 0.685 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.041 a 7.089 | 7.558 a 7.928 | 10.224 a 13.347 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.235 a 7.515 | 7.908 a 8.445 | 10.995 a 30.355 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.414 a 7.491 | 7.867 a 8.527 | 11.268 a 26.066 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.770 a 6.845 | 7.733 a 10.141 | 14.822 a 71.092 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 36.902 a 37.650 | 47.308 a 47.772 | 55.716 a 62.164 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.378 a 37.854 | 45.135 a 50.819 | 51.743 a 59.869 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.665 a 37.893 | 48.092 a 50.864 | 53.788 a 151.778 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.501 a 37.010 | 42.773 a 44.259 | 48.228 a 63.559 |

- **Cada vía tarda lo mismo que en la sección de la 0.1.10:** en las dieciséis filas se solapan los
  rangos de las medianas. La primera de las tres ejecuciones quedó más alta para la página grande a
  través del navegador y de la API HTTP, 0.628 y 0.699 ms frente a 0.552 a 0.555 y 0.584 a 0.588 ms;
  las otras dos ejecuciones tardaron de 0.555 a 0.556 y de 0.587 a 0.588 ms.

### El primer arranque y el tamaño en la 0.1.11

| Medición | 0.1.10 | 0.1.11 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.40 a 14.56 s | 14.34 a 14.70 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,442,272 bytes una vez instalado | 1,487,232 bytes |
| `cargo build --release` desde un directorio target limpio | 7.21 s en la sección de la 0.1.10 | 7.75 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 792,072 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.8 a 35.7 MiB | 33.8 a 35.8 MiB |
| Memoria residente del servidor después de ellas | 33.8 a 35.7 MiB | 33.8 a 35.8 MiB |

Los primeros arranques de las dos versiones se solapan. La biblioteca preparada es la misma. El
binario es un 3.1 por ciento más grande, 44,960 bytes más que la 0.1.10 una vez instalada. La 0.1.11
añade el recorrido, las reglas de cada sistema para una barra final y tres llamadas. A lo largo de
las 2,000 preparaciones del benchmark, el servidor no creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.11

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 23:54.

| Después de | 0.1.10, servidor | 0.1.11, servidor | 0.1.10, proceso de análisis | 0.1.11, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.5 MiB | 27.0 MiB |
| 24 páginas, primera preparación de cada una | 75.9 MiB | 75.9 MiB | 123.1 MiB | 124.8 MiB |
| la primera edición de cada página | 82.0 MiB | 82.0 MiB | 129.2 MiB | 131.2 MiB |
| la segunda edición de cada página | 82.3 MiB | 82.3 MiB | 130.7 MiB | 134.6 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.10,** y el proceso de análisis queda de 0.5 a
  3.9 MiB por encima, con una ejecución por versión; su código no cambió, y en la 0.1.10 quedaba de
  0.2 a 4.3 MiB por debajo de la 0.1.9 de la misma manera.

## 0.1.10

Medido el 2026-12-03 entre las 20:33 y las 21:05 en la máquina con Linux descrita en la 0.0.3, con
la misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.9.
Lo que cambió en el camino de una petición: una función de la biblioteca cuyo `#[track_caller]`
existe solo para Miri ya no recibe el lugar de quien la llama, el análisis lee la línea de un
atributo así en el código fuente de la toolchain, una escritura en la salida de error estándar se
compara con las dos notas del hook de pánico, y una carpeta se lista a través de `/.vol` donde falta
`/proc`. Una primera medición del candidato `38ea394` a las 15:47 mostró cada petición de una página
preparada más lenta que en la 0.1.9; su causa se encontró y se corrigió, y ninguna cifra de esa
medición se cita como cifra de la 0.1.10 (consulta «Una página preparada que leía la biblioteca en
cada petición» en el [registro de cambios](CHANGELOG.md)). Una segunda medición, de `664db9f` a las 19:44, se ejecutó en parte en una máquina
ocupada y tampoco se cita.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,442,416 bytes |
| Comparado con | `rusterpret` 0.1.9 tal como se instala desde crates.io, 1,422,912 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. Antes de cada ejecución, `measure.py` esperó una carga media del último minuto inferior a 0.9, e imprimió la espera: 19 esperas, que alcanzaron todas el umbral, la más larga tras 175 s. Los demás procesos usaron de 0.04 a 0.08 procesadores durante cada ejecución del benchmark. La fase `install` no los cuenta. Otro proyecto de la máquina retuvo su trabajo pesado durante este intervalo |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `pages` e `install`, sobre el commit `58ec278`, cuyo código es el
código publicado, excepto las comparaciones con los programas uno junto a otro, que dicen cómo se
midieron. Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos si una
columna no indica otra cosa, salvo la tabla de la puesta a punto única, con un valor por ejecución,
la de la fase `pause`, con 15 arranques por fila, la de las 24 páginas, con una ejecución por
versión, y las comparaciones con los programas uno junto a otro. Las bibliotecas preparadas se
expulsaron de la caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `long`
y `endurance` no se ejecutaron para la 0.1.10: los procesos de análisis no cambiaron de un modo que
retenga memoria, y las cifras de `endurance` de la 0.1.8 valen para ellas.

### Una instalación nueva en Linux en la 0.1.10

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `58ec278`.
Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo, y cada respuesta
es una línea de un archivo en bruto.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.7 s | 0.7 s | 0.9 s |
| La toolchain, descargada e instalada | 19.8 s | 20.1 s | 19.3 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.3 s | 7.3 s | 7.5 s |
| Tamaño del comando instalado | 1,446,824 bytes | 1,446,752 bytes | 1,446,672 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.41 s | 14.52 s | 14.48 s |
| De él, la preparación de la biblioteca estándar | 14.41 s | 14.51 s | 14.47 s |
| Tamaño de la carpeta de caché después | 105,752,416 bytes | 105,752,225 bytes | 105,752,999 bytes |
| Primera petición tras el primer arranque, `/calculator` | 112.12 ms | 117.88 ms | 113.58 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 29.63 a 30.33 | 31.03 a 35.49 | 47.82 a 49.06 | 50.38 a 50.73 |
| Petición sin cambios de la página preparada | 2000 | 0.277 a 0.281 | 0.355 a 0.372 | 0.382 a 0.504 | 0.485 a 0.543 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.381 a 6.510 | 9.541 a 9.943 | 22.358 a 22.874 | 23.610 a 26.861 |
| El guardado en sí | 200 | 0.168 a 0.184 | 518.539 a 580.035 | 0.080 a 0.103 | 0.199 a 0.249 |
| Desde antes del guardado hasta la respuesta | 200 | 6.596 a 6.778 | 526.273 a 591.186 | 22.476 a 23.005 | 23.762 a 30.038 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 a 6 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 91.2 a 92.2 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 151.8 a 159.9 MiB | |

Qué dicen las cifras, frente a la sección de la 0.1.9, medida antes ese mismo día:

- **La puesta a punto única tarda de 42 a 43 segundos en esta máquina,** frente a 42 a 45 segundos
  de la 0.1.9: de 0.7 a 0.9 s para rustup, de 19.3 a 20.1 s para la toolchain de 1.5 GB, que depende
  de la red, de 7.3 a 7.5 s para la compilación, y de 14.4 a 14.5 s para la biblioteca estándar en
  el primer arranque.
- **La primera petición tras el primer arranque tarda de 112 a 118 ms,** frente a 106 a 114 ms. Tras
  un arranque posterior del servidor, tarda de 29.6 a 30.3 ms para la página pequeña y de 47.8 a
  49.1 ms para la página con un módulo, frente a 30.0 a 30.4 ms y 47.3 a 48.4 ms.
- **Una petición sin cambios tarda 0.28 ms** para la página pequeña, como en la 0.1.9, y de 0.38 a
  0.50 ms para la página con un módulo, frente a 0.50 a 0.51 ms, con el cliente en Python.
- **La primera petición tras un cambio tarda de 6.4 a 6.5 ms** para la página pequeña y de 22.4 a
  22.9 ms para la página con un módulo, contados desde el final del guardado, frente a 6.2 a 6.4 ms
  y 22.2 a 22.4 ms. El guardado en sí tardó de 0.08 a 0.18 ms en la mediana, y su p95 para la página
  pequeña quedó entre 519 y 580 ms, en el disco duro de esta máquina.

### Peticiones en la 0.1.10

| Medición | Muestras por ejecución | Mediana 0.1.9 | p95 0.1.9 | Mediana 0.1.10 | p95 0.1.10 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.960 a 7.213 | 7.852 a 10.219 | 6.800 a 7.063 | 9.275 a 11.147 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 35.529 a 37.348 | 52.228 a 53.038 | 35.333 a 36.837 | 49.262 a 52.554 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.142 a 0.209 | 0.172 a 0.259 | 0.162 a 0.193 | 0.217 a 0.233 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.437 a 6.446 | 7.921 a 9.300 | 6.357 a 6.569 | 7.310 a 9.037 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.065 a 8.241 | 9.232 a 11.698 | 8.035 a 8.326 | 9.562 a 10.991 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.257 a 10.353 | 13.813 a 15.121 | 10.293 a 10.367 | 11.446 a 13.330 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.374 a 36.770 | 43.304 a 45.542 | 36.543 a 37.051 | 44.031 a 44.913 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.252 a 25.509 | 27.313 a 33.047 | 25.327 a 25.588 | 26.751 a 31.748 |
| Petición `fib(27)`, interpretada | 30 | 33.312 a 33.483 | 34.510 a 35.196 | 33.777 a 34.277 | 35.416 a 35.482 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.579 a 0.606 | 0.589 a 0.611 | 0.570 a 0.609 | 0.578 a 0.615 |
| Petición detenida por el límite de pasos | 10 | 509.183 a 532.577 | 539.932 a 562.619 | 521.000 a 523.128 | 527.237 a 555.438 |

- **Todas las peticiones de esta tabla tardan lo mismo que en la 0.1.9, salvo `fib(27)`.** Los
  rangos de las medianas se solapan en todas las demás filas, por ejemplo de 6.36 a 6.57 ms frente a
  6.44 a 6.45 ms tras una edición del programa de 7 líneas, de 36.54 a 37.05 ms frente a 36.37 a
  36.77 ms tras una edición del programa de 196 líneas, y de 521.0 a 523.1 ms frente a 509.2 a
  532.6 ms en el límite de pasos.
- **`fib(27)` quedó más alto en todas las ejecuciones,** de 33.78 a 34.28 ms frente a 33.31 a
  33.48 ms, entre un 1.4 y un 2.4 por ciento, el más bajo frente al más bajo y el más alto frente al
  más alto. Con los programas uno junto a otro, con el código de la 0.1.9 compilado como la 0.1.10 y
  tres commits de la 0.1.10 compilados de la misma manera, `fib(27)` tardó de 31.7 a 32.9 ms con el
  código de la 0.1.9, de 31.8 a 32.6 ms con `eebaa8f`, que contiene todos los cambios de la 0.1.10
  en el bucle del intérprete, de 32.4 a 33.4 ms con el commit anterior a él, y de 32.2 a 32.9 ms con
  el código de la publicación, que difiere de `eebaa8f` solo en la traducción
  (`fib-side-by-side.txt` en `research/2026-12-03-library-sources`). La diferencia se mueve de una
  compilación a otra y no con el código, como describe el trabajo pendiente para dos compilaciones de
  un mismo intérprete.

| Medición | Muestras por ejecución | Mediana 0.1.9 | p95 0.1.9 | Mediana 0.1.10 | p95 0.1.10 | Más alto 0.1.10 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 66.938 a 67.314 | 78.388 a 112.121 | 66.851 a 67.054 | 68.163 a 78.895 | 90.052 a 145.831 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.486 a 0.515 | 0.593 a 0.851 | 0.478 a 0.515 | 0.628 a 0.944 | 1.341 a 1.457 |
| Lista leída del almacén | 300 | 0.391 a 0.430 | 0.440 a 0.469 | 0.387 a 0.396 | 0.404 a 0.680 | 0.707 a 0.742 |

- **Guardar tarda lo mismo que en la 0.1.9,** en el mismo intervalo: de 66.9 a 67.1 ms frente a 66.9
  a 67.3 ms para un expediente nuevo, de 0.48 a 0.52 ms frente a 0.49 a 0.52 ms para un expediente
  que ya está guardado, y de 0.39 a 0.40 ms frente a 0.39 a 0.43 ms para la lista.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.9 | Más bajo y más alto 0.1.9 | Mediana 0.1.10 | Más bajo y más alto 0.1.10 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 37.2 | 33.4 a 1133.8 | 35.5 | 34.0 a 50.7 |
| 0.2 segundos | 26.8 | 26.0 a 41.9 | 26.7 | 26.3 a 36.6 |
| 0.5 segundos | 27.0 | 26.0 a 28.2 | 26.9 | 25.8 a 42.6 |
| 1.0 segundos | 27.1 | 26.2 a 43.6 | 26.9 | 25.5 a 39.1 |

- **La primera petición tarda lo mismo que en la 0.1.9 o menos** tras cada pausa: 35.5 ms frente a
  37.2 ms en la mediana sin pausa, y de 26.7 a 26.9 ms frente a 26.8 a 27.1 ms tras una.

### Páginas normales en la 0.1.10

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.9 | Pasos por petición, 0.1.10 | Mediana 0.1.9 | Mediana 0.1.10 | p95 0.1.10 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.162 a 0.195 | 0.144 a 0.187 | 0.164 a 0.242 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.224 a 0.264 | 0.222 a 0.254 | 0.273 a 0.333 | 0.34 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.333 a 0.353 | 0.331 a 0.346 | 0.546 a 0.556 | 0.50 a 0.53 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.384 a 0.427 | 0.391 a 0.434 | 0.472 a 0.489 | 1.30 a 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 a 0.376 | 0.378 a 0.428 | 0.613 a 0.645 | 1.62 a 1.72 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.465 a 0.487 | 0.474 a 0.513 | 0.544 a 0.566 | 1.79 a 1.94 |
| `system.rs` | 101 | 39,664 a 39,775 | 39,862 a 39,925 | 0.486 a 0.497 | 0.503 a 0.553 | 0.571 a 0.580 | 1.24 a 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 a 0.870 | 0.867 a 0.870 | 1.002 a 1.049 | 4.30 a 4.65 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.054 a 1.104 | 1.066 a 1.098 | 1.217 a 1.255 | 5.19 a 5.59 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.357 a 3.376 | 3.390 a 3.441 | 4.384 a 4.641 | 24.92 a 27.13 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.926 a 8.957 | 8.992 a 9.092 | 10.290 a 10.469 | 82.66 a 87.55 |

- **Siete de los once programas responden tan rápido como en la 0.1.9.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes.
- **`shapes.rs`, `math.rs` e `integers.rs` quedaron más altos en todas las ejecuciones,** con los
  mismos pasos: de 0.378 a 0.428 ms frente a 0.370 a 0.376 ms, de 3.39 a 3.44 ms frente a 3.36 a
  3.38 ms, y de 8.99 a 9.09 ms frente a 8.93 a 8.96 ms. Para `math.rs` e `integers.rs` eso es entre
  un 0.7 y un 1.9 por ciento, contado como para `fib(27)`, la misma dirección que `fib(27)` y dentro
  de la diferencia entre dos compilaciones descrita allí; `shapes.rs` quedó de 0.002 a 0.008 ms más
  alto en dos ejecuciones y 0.058 ms en una.
- **`system.rs` quedó más alto en todas las ejecuciones,** de 0.503 a 0.553 ms frente a 0.486 a
  0.497 ms. Su `HashMap` parte de bytes aleatorios en las dos versiones, y en cada ejecución de la
  0.1.10 ejecutó de 87 a 261 pasos más que en las ejecuciones de la 0.1.9.
- **El candidato `38ea394` tardó de 0.18 a 0.69 ms más** en nueve de estos programas, y la causa
  está corregida. Con los programas uno junto a otro, la página `numbers.rs` de 35,693 pasos:

| Programa | Mediana de una ronda, la más baja | Mediana de una ronda, la más alta |
| --- | ---: | ---: |
| `99000d0`, el código de la 0.1.9 | 0.568 | 0.718 |
| `6ee3bd3`, la corrección del lugar de un pánico | 1.019 | 1.087 |
| `662a14a`, un candidato posterior | 0.958 | 1.150 |
| `fa1d51d`, la primera corrección, por el lugar de un archivo | 0.555 | 0.736 |
| `9a3a1d5`, la corrección por origen | 0.573 | 0.791 |

Cada programa sirvió la página en un puerto propio y se le pidió 300 veces por ronda, por turnos, de
cinco a siete rondas, tras 20 peticiones de calentamiento, en una máquina en la que otros proyectos
mantenían una carga media de 11 a 17. `strace` mostró el motivo: cada petición de `6ee3bd3` abrió 13
archivos fuente de la biblioteca con 1,057,755 bytes, y cada petición de las correcciones no abrió
ninguno (`research/2026-12-03-library-sources`).

### La misma llamada por cuatro vías en la 0.1.10

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.9 son las de su sección, medidas antes ese mismo día.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.296 a 0.350 | 0.375 a 0.388 | 0.864 a 1.029 |
| API HTTP: run | `/small` | 8 | 2000 | 0.379 a 0.381 | 0.395 a 0.398 | 0.570 a 0.620 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.402 a 0.404 | 0.417 a 0.421 | 0.551 a 0.569 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.088 a 0.104 | 0.111 a 0.181 | 0.170 a 0.252 |
| Navegador: GET | `/large` | 196 | 2000 | 0.552 a 0.555 | 0.578 a 0.603 | 1.139 a 1.211 |
| API HTTP: run | `/large` | 196 | 2000 | 0.584 a 0.588 | 0.613 a 0.614 | 1.264 a 1.326 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.613 a 0.616 | 0.635 a 0.644 | 1.164 a 1.383 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.291 a 0.300 | 0.305 a 0.658 | 0.651 a 0.749 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.050 a 7.103 | 8.122 a 8.545 | 10.003 a 37.061 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.474 a 7.529 | 8.094 a 8.615 | 11.118 a 42.154 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.472 a 7.555 | 8.032 a 8.728 | 10.941 a 32.499 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.761 a 6.789 | 7.785 a 8.512 | 10.451 a 60.013 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.182 a 37.552 | 43.677 a 45.712 | 50.127 a 57.470 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.424 a 37.761 | 43.896 a 50.685 | 53.050 a 298.873 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.461 a 37.904 | 45.366 a 48.624 | 52.483 a 97.615 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.989 a 37.061 | 42.944 a 44.471 | 51.136 a 149.608 |

- **Una página sin cambios tarda lo mismo que en la sección de la 0.1.9 por todas las vías salvo
  una.** Las medianas se solapan en siete de las ocho filas, por ejemplo de 0.552 a 0.555 ms frente
  a 0.555 a 0.626 ms tal como un navegador pide la página grande. La API HTTP tardó de 0.379 a
  0.381 ms para la página pequeña frente a 0.307 a 0.325 ms, otra vez el valor de la sección de la
  0.1.8.
- **Tras un cambio, cuatro de las ocho filas quedan más arriba,** de 0.2 a 0.6 ms entre los puntos
  medios de sus rangos: la página pequeña a través del navegador, de 7.05 a 7.10 ms frente a 6.78 a
  6.90 ms, y a través de la API HTTP, y la página grande a través de la API HTTP, de 37.42 a 37.76 ms
  frente a 36.67 a 37.32 ms, y a través de MCP sobre la entrada estándar. La sección de la 0.1.9 se
  midió ocho horas antes. El benchmark, que ejecuta las dos versiones por turnos, encuentra la
  primera petición tras una edición del programa de 7 líneas y del programa de 196 líneas tan rápida
  como en la 0.1.9.

### El primer arranque y el tamaño en la 0.1.10

| Medición | 0.1.9 | 0.1.10 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.13 a 14.83 s | 14.51 a 14.76 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,422,912 bytes una vez instalado | 1,442,416 bytes |
| `cargo build --release` desde un directorio target limpio | 7.34 s en la sección de la 0.1.9 | 7.21 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 792,072 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.9 a 34.0 MiB | 33.8 a 35.7 MiB |
| Memoria residente del servidor después de ellas | 33.9 a 34.0 MiB | 33.8 a 35.7 MiB |

Los primeros arranques de las dos versiones se solapan. La biblioteca preparada es la misma. El
binario es un 1.4 por ciento más grande, 19,504 bytes más que la 0.1.9 una vez instalada. El archivo
de las funciones de biblioteca traducidas es 4,521 bytes más grande: guarda la respuesta de la
comprobación de `track_caller` para cada función de la biblioteca que contiene. A lo largo de las
2,000 preparaciones del benchmark, el servidor no creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.10

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 21:00.

| Después de | 0.1.9, servidor | 0.1.10, servidor | 0.1.9, proceso de análisis | 0.1.10, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.7 MiB | 26.5 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 75.9 MiB | 124.9 MiB | 120.6 MiB |
| la primera edición de cada página | 82.4 MiB | 82.0 MiB | 132.9 MiB | 130.3 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.3 MiB | 135.0 MiB | 134.1 MiB |

- **El servidor ocupa tanta memoria como en la 0.1.9, como mucho 0.4 MiB menos,** y el proceso de
  análisis queda de 0.2 a 4.3 MiB por debajo, con una ejecución por versión.

## 0.1.9

Medido el 2026-12-03 entre las 12:32 y las 13:01 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.8.
Lo que cambió en el camino de una petición: el intérprete atiende más llamadas de la biblioteca de C
para archivos, los archivos de una petición saben qué descriptores comparten un bloqueo y qué
listados están abiertos, y una espera a un bloqueo lo intenta de nuevo con pausas. La preparación y
los procesos de análisis no cambiaron. Una primera medición del candidato `703bb68` a mediodía mostró
el intérprete más lento que la 0.1.8; su causa se encontró y se corrigió, y ninguna cifra de esa
medición se cita como cifra de la 0.1.9 (consulta «Una instrucción más lenta por la disposición en
memoria de un error»).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,424,224 bytes |
| Comparado con | `rusterpret` 0.1.8 tal como se instala desde crates.io, 1,366,816 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. Antes de cada ejecución, `measure.py` esperó una carga media del último minuto inferior a 0.9, e imprimió la espera: 19 esperas, que alcanzaron todas el umbral, la más larga tras 55 s. Los demás procesos usaron de 0.03 a 0.17 procesadores durante cada ejecución en la que se cuentan, 0.17 en una ejecución de la 0.1.8 y como mucho 0.05 en todas las demás, así que no se repitió ninguna ejecución. La fase `install` no los cuenta. Otro proyecto de la máquina había acordado retener su trabajo pesado durante este intervalo |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `pages` e `install`, sobre el commit `1e71aea`, cuyo código es el
código publicado salvo por una comprobación que solo se ejecuta cuando se compila el programa,
excepto las comparaciones con los dos programas uno junto a otro, que dicen cómo se midieron. Cada
tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos si una columna no
indica otra cosa, salvo la tabla de la puesta a punto única, con un valor por ejecución, la de la
fase `pause`, con 15 arranques por fila, la de las 24 páginas, con una ejecución por versión, y las
comparaciones con los dos programas uno junto a otro. Las bibliotecas preparadas se expulsaron de la
caché de páginas antes de cada ejecución del benchmark. Las fases `written`, `long` y `endurance` no
se ejecutaron para la 0.1.9: la preparación y los procesos de análisis no cambiaron, y las cifras de
`endurance` de la 0.1.8 valen para ellas. `written` y `long` tampoco se ejecutaron para la 0.1.8.

### Una instalación nueva en Linux en la 0.1.9

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `1e71aea`.
Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo, y cada respuesta
es una línea de un archivo en bruto.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.7 s | 0.7 s | 0.6 s |
| La toolchain, descargada e instalada | 22.3 s | 20.8 s | 19.7 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 7.2 s | 7.3 s | 7.4 s |
| Tamaño del comando instalado | 1,428,488 bytes | 1,428,448 bytes | 1,428,496 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.42 s | 14.54 s | 14.47 s |
| De él, la preparación de la biblioteca estándar | 14.41 s | 14.54 s | 14.46 s |
| Tamaño de la carpeta de caché después | 105,752,958 bytes | 105,752,708 bytes | 105,752,446 bytes |
| Primera petición tras el primer arranque, `/calculator` | 105.98 ms | 114.45 ms | 112.17 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 30.04 a 30.37 | 31.90 a 36.16 | 47.31 a 48.42 | 48.94 a 51.93 |
| Petición sin cambios de la página preparada | 2000 | 0.280 a 0.292 | 0.350 a 0.371 | 0.496 a 0.506 | 0.527 a 0.537 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.217 a 6.377 | 9.406 a 10.720 | 22.180 a 22.419 | 23.364 a 23.857 |
| El guardado en sí | 200 | 0.156 a 0.165 | 433.291 a 570.521 | 0.079 a 0.145 | 0.172 a 0.193 |
| Desde antes del guardado hasta la respuesta | 200 | 6.414 a 6.566 | 441.128 a 579.393 | 22.297 a 22.570 | 23.587 a 24.018 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.2 a 92.3 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 158.2 a 162.5 MiB | |

Qué dicen las cifras, frente a la sección de la 0.1.8, medida dos días antes:

- **La puesta a punto única tarda de 42 a 45 segundos en esta máquina,** frente a 39 a 43 segundos
  de la 0.1.8: de 0.6 a 0.7 s para rustup, de 19.7 a 22.3 s para la toolchain de 1.5 GB, que depende
  de la red, de 7.2 a 7.4 s para la compilación, y de 14.4 a 14.5 s para la biblioteca estándar en
  el primer arranque.
- **La primera petición tras el primer arranque tarda de 106 a 114 ms,** frente a 109 a 123 ms. Tras
  un arranque posterior del servidor, tarda de 30.0 a 30.4 ms para la página pequeña y de 47.3 a
  48.4 ms para la página con un módulo, frente a 29.3 a 30.1 ms y 47.1 a 47.5 ms.
- **Una petición sin cambios tarda de 0.28 a 0.29 ms** para la página pequeña, como en la 0.1.8, y
  de 0.50 a 0.51 ms para la página con un módulo, frente a 0.39 a 0.51 ms, con el cliente en Python.
- **La primera petición tras un cambio tarda de 6.2 a 6.4 ms** para la página pequeña y de 22.2 a
  22.4 ms para la página con un módulo, contados desde el final del guardado, frente a 5.9 a 6.3 ms
  y 22.2 a 22.6 ms. El guardado en sí tardó de 0.08 a 0.17 ms en la mediana, y su p95 para la página
  pequeña quedó entre 433 y 571 ms, en el disco duro de esta máquina.

### Peticiones en la 0.1.9

| Medición | Muestras por ejecución | Mediana 0.1.8 | p95 0.1.8 | Mediana 0.1.9 | p95 0.1.9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.733 a 6.820 | 7.171 a 9.823 | 6.720 a 7.008 | 7.478 a 10.813 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.731 a 35.226 | 45.202 a 51.365 | 34.977 a 35.375 | 37.480 a 52.312 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.144 a 0.199 | 0.177 a 0.224 | 0.168 a 0.193 | 0.217 a 0.232 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.492 a 6.614 | 7.810 a 14.587 | 6.403 a 6.520 | 7.413 a 8.813 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.126 a 8.218 | 9.123 a 10.585 | 8.110 a 8.163 | 10.133 a 11.314 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.288 a 10.417 | 11.717 a 25.147 | 10.116 a 10.334 | 15.307 a 15.434 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.450 a 36.778 | 43.663 a 46.761 | 36.222 a 36.738 | 42.871 a 43.634 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.140 a 25.334 | 27.044 a 28.458 | 25.154 a 25.351 | 26.744 a 27.524 |
| Petición `fib(27)`, interpretada | 30 | 33.276 a 33.848 | 34.539 a 36.025 | 33.329 a 33.600 | 34.284 a 35.168 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.605 a 0.661 | 0.608 a 0.668 | 0.563 a 0.625 | 0.577 a 0.634 |
| Petición detenida por el límite de pasos | 10 | 517.379 a 520.444 | 527.925 a 548.396 | 513.697 a 521.112 | 523.942 a 537.269 |

- **Todas las peticiones de esta tabla tardan lo mismo que en la 0.1.8.** Los rangos de las
  medianas se solapan en todas las filas, por ejemplo de 6.40 a 6.52 ms frente a 6.49 a 6.61 ms tras
  una edición del programa de 7 líneas, de 33.33 a 33.60 ms frente a 33.28 a 33.85 ms para
  `fib(27)`, y de 513.7 a 521.1 ms frente a 517.4 a 520.4 ms en el límite de pasos. El benchmark
  indicó de 190.1 a 191.8 millones de pasos por segundo para la 0.1.9 y de 188.6 a 192.0 millones
  para la 0.1.8.

| Medición | Muestras por ejecución | Mediana 0.1.8 | p95 0.1.8 | Mediana 0.1.9 | p95 0.1.9 | Más alto 0.1.9 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 78.003 a 78.123 | 78.977 a 88.991 | 77.318 a 78.038 | 78.912 a 79.062 | 100.631 a 133.786 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.472 a 0.509 | 0.667 a 0.907 | 0.476 a 0.501 | 0.863 a 0.902 | 1.122 a 1.317 |
| Lista leída del almacén | 300 | 0.388 a 0.408 | 0.406 a 0.450 | 0.391 a 0.408 | 0.417 a 0.482 | 0.720 a 0.767 |

- **Guardar tarda lo mismo que en la 0.1.8,** en el mismo intervalo. Guardar un expediente tardó el
  2026-12-03 de 77 a 78 ms en las dos versiones, donde la sección de la 0.1.8 tenía de 56 a 67 ms
  dos días antes: el tiempo es el de `sync_all` en el disco duro de esta máquina.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.8 | Más bajo y más alto 0.1.8 | Mediana 0.1.9 | Más bajo y más alto 0.1.9 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 40.9 | 33.9 a 1109.5 | 35.9 | 33.8 a 52.1 |
| 0.2 segundos | 26.6 | 25.3 a 38.1 | 26.6 | 24.9 a 42.3 |
| 0.5 segundos | 27.4 | 26.0 a 42.8 | 27.2 | 25.8 a 41.3 |
| 1.0 segundos | 27.0 | 26.4 a 36.6 | 27.2 | 26.2 a 27.8 |

### Páginas normales en la 0.1.9

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.8 | Pasos por petición, 0.1.9 | Mediana 0.1.8 | Mediana 0.1.9 | p95 0.1.9 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.164 a 0.198 | 0.161 a 0.166 | 0.189 a 0.227 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.217 a 0.231 | 0.222 a 0.228 | 0.330 a 0.336 | 0.31 a 0.36 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.312 a 0.343 | 0.317 a 0.358 | 0.365 a 0.539 | 0.49 a 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.376 a 0.384 | 0.380 a 0.386 | 0.460 a 0.624 | 1.27 a 1.36 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.371 a 0.377 | 0.375 a 0.421 | 0.455 a 0.631 | 1.58 a 1.68 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.454 a 0.462 | 0.462 a 0.472 | 0.511 a 0.663 | 1.78 a 1.90 |
| `system.rs` | 101 | 39,664 a 39,925 | 39,755 a 39,937 | 0.484 a 0.525 | 0.485 a 0.531 | 0.553 a 0.575 | 1.23 a 1.29 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.817 a 0.840 | 0.824 a 0.864 | 0.966 a 1.012 | 4.41 a 4.59 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.036 a 1.051 | 1.062 a 1.105 | 1.178 a 1.234 | 5.37 a 5.66 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.235 a 3.362 | 3.316 a 3.433 | 3.992 a 4.609 | 25.63 a 26.47 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.719 a 9.211 | 8.723 a 9.092 | 10.052 a 10.360 | 74.86 a 86.94 |

- **Diez de los once programas responden tan rápido como en la 0.1.8.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes, salvo `system.rs`, cuyo `HashMap`
  parte de bytes aleatorios en las dos versiones.
- **`collections.rs` quedó más alto en todas las ejecuciones,** de 1.062 a 1.105 ms frente a 1.036 a
  1.051 ms, con los mismos pasos. Con los dos programas uno junto a otro, las dos versiones tardaron
  lo mismo: `research/2026-12-03-fault/page.py` sirvió la página con la 0.1.8 y la 0.1.9 en tres
  puertos, la 0.1.8 dos veces, y se la pidió a cada servidor 300 veces por ronda, por turnos, en
  siete rondas, con una carga media de alrededor de 1. Las medianas de las rondas quedaron de 1.17 a
  1.35 ms y de 1.25 a 1.32 ms para los dos servidores de la 0.1.8, y de 1.16 a 1.32 ms para la 0.1.9
  (allí, `collections-1.txt`).

### Una instrucción más lenta por la disposición en memoria de un error

La primera medición, del candidato `703bb68` a mediodía, encontró `fib(27)` en 35.0 a 35.5 ms frente
a 33.3 a 34.3 ms de la 0.1.8, y el límite de pasos en 539 a 545 ms frente a 508 a 525 ms, en todas
las ejecuciones. Después, `research/2026-12-03-fault/fib.py` sirvió `fib(27)` con seis programas uno
junto a otro en seis puertos y se lo pidió a cada uno 40 veces por ronda, por turnos, en siete
rondas, tras 20 peticiones de calentamiento, con una carga media de 0.4 a 1.1 (allí, `fib-1.txt`).
Las medianas de las rondas, en ms:

| Programa | Más bajo | Más alto |
| --- | ---: | ---: |
| 0.1.8 tal como se instala desde crates.io | 31.476 | 32.044 |
| 0.1.8 compilada con `cargo install --path` desde su código fuente | 31.435 | 32.303 |
| `703bb68`, compilado de la misma manera | 35.179 | 35.410 |
| `703bb68` con `#[inline(never)]` en la función que atiende las llamadas al sistema | 35.102 | 35.485 |
| `703bb68` con `Fault::Waited(String)` en lugar de `Fault::Waited(String, u64)` | 31.438 | 31.840 |
| `1e71aea`, la compilación release del checkout | 31.528 | 32.172 |

`Fault` es el error que puede devolver cada instrucción del intérprete, y cada instrucción comprueba
si recibió uno. Con la variante `Waited(String, u64)`, el tipo conservó su tamaño de 32 bytes, pero
el compilador guardaba la variante del error en un nicho de un campo de 8 bytes en lugar de en una
etiqueta propia de 4 bytes: `research/2026-12-03-fault/layout.rs` muestra el `i32` de la variante
`Exit` en el byte 8 con dos campos y en el byte 4 con uno (allí, `layout.txt`). Con un campo, la
instrucción es tan rápida como en la 0.1.8. `Fault::LAID_OUT` asegura ahora esa disposición cuando
se compila el programa.

### La misma llamada por cuatro vías en la 0.1.9

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.8 son las de su sección, medidas dos días antes.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.281 a 0.389 | 0.387 a 0.418 | 0.856 a 0.896 |
| API HTTP: run | `/small` | 8 | 2000 | 0.307 a 0.325 | 0.334 a 0.438 | 0.514 a 0.539 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.339 a 0.405 | 0.376 a 0.454 | 0.550 a 0.602 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.087 a 0.110 | 0.095 a 0.187 | 0.146 a 0.274 |
| Navegador: GET | `/large` | 196 | 2000 | 0.555 a 0.626 | 0.584 a 0.656 | 0.992 a 1.707 |
| API HTTP: run | `/large` | 196 | 2000 | 0.586 a 0.670 | 0.613 a 0.718 | 1.107 a 1.391 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.611 a 0.645 | 0.643 a 0.731 | 1.111 a 2.648 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.285 a 0.296 | 0.296 a 0.485 | 0.383 a 0.571 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.779 a 6.904 | 7.240 a 8.821 | 14.269 a 73.160 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.242 a 7.386 | 7.830 a 8.030 | 10.976 a 56.541 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.187 a 7.499 | 7.582 a 8.356 | 9.359 a 28.877 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.725 a 6.761 | 7.705 a 9.628 | 13.150 a 38.608 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 36.832 a 37.496 | 43.643 a 45.363 | 51.184 a 54.019 |
| API HTTP: write y run | `/large` | 196 | 200 | 36.674 a 37.315 | 44.156 a 44.984 | 51.456 a 56.933 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.289 a 37.640 | 45.228 a 49.579 | 51.434 a 52.103 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.668 a 36.741 | 42.043 a 43.184 | 45.564 a 55.410 |

- **Cada vía tarda lo mismo que en la sección de la 0.1.8, o menos.** Las medianas se solapan en 14
  de las 16 filas, por ejemplo de 0.087 a 0.110 ms frente a 0.102 a 0.107 ms a través de MCP sobre
  la entrada estándar para la página pequeña, y de 36.83 a 37.50 ms frente a 36.90 a 37.36 ms tal
  como un navegador pide la página grande tras un cambio. Dos filas quedan más abajo: la API HTTP
  para la página pequeña sin cambios, de 0.307 a 0.325 ms frente a 0.379 a 0.380 ms, y el navegador
  para la página pequeña tras un cambio, de 6.78 a 6.90 ms frente a 6.98 a 7.02 ms.

### El primer arranque y el tamaño en la 0.1.9

| Medición | 0.1.8 | 0.1.9 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.10 a 14.60 s | 13.98 a 14.73 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,366,728 bytes en el checkout, 1,366,816 bytes una vez instalado | 1,424,224 bytes |
| `cargo build --release` desde un directorio target limpio | 6.62 a 13.08 s en la sección de la 0.1.8 | 7.34 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.8 a 33.9 MiB | 33.9 a 35.7 MiB |
| Memoria residente del servidor después de ellas | 33.8 a 33.9 MiB | 33.9 a 35.7 MiB |

Los primeros arranques de las dos versiones se solapan, por pares 0.06 s más largo, 0.30 s más corto
y 0.13 s más largo. La biblioteca preparada es la misma. El binario es un 4.2 por ciento más
grande, 57,496 bytes más que la compilación de la 0.1.8 en su checkout. El código final añade
`Fault::LAID_OUT`, una comprobación que se ejecuta cuando se compila el programa, y su compilación
ocupa 1,424,248 bytes, 24 más. A lo largo de las 2,000 preparaciones del benchmark, el servidor no
creció en ninguna de las dos versiones.

### Memoria con 24 páginas en la 0.1.9

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 12:55.

| Después de | 0.1.8, servidor | 0.1.9, servidor | 0.1.8, proceso de análisis | 0.1.9, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.9 MiB | 26.1 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 112.8 MiB | 123.9 MiB |
| la primera edición de cada página | 82.4 MiB | 82.4 MiB | 127.5 MiB | 132.6 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 128.9 MiB | 133.2 MiB |

- **El servidor ocupa exactamente la misma memoria que en la 0.1.8.** El proceso de análisis, que no
  cambió, queda 0.8 MiB por debajo y hasta 11.1 MiB por encima, con una ejecución por versión; en la
  sección de la 0.1.8, el mismo programa tenía 116.9, 134.4 y 135.2 MiB en las tres últimas filas.

## 0.1.8

Medido el 2026-12-01 entre las 23:01 y las 23:58 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.7.
Lo que cambió en el camino de una petición: el servidor compara una dirección con la ruta canónica
del archivo que encontró y, fuera de macOS, pregunta por el nombre de cada parte con las mayúsculas y
las minúsculas intercambiadas; una petición a través de un enlace o con otra grafía lee las carpetas
de su camino. Y los archivos de una petición conocen la dirección y el log del servidor, para decir
cuándo una petición espera un bloqueo. El intérprete, la preparación y los procesos de análisis no
cambiaron.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,366,728 bytes |
| Comparado con | `rusterpret` 0.1.7 tal como se instala desde crates.io, 1,359,928 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. Antes de cada ejecución, `measure.py` esperó una carga media del último minuto inferior a 0.9, e imprimió la espera: 22 esperas, que alcanzaron todas el umbral, la más larga tras 105 s. Los demás procesos usaron de 0.03 a 0.06 procesadores durante cada ejecución en la que se cuentan, así que no se repitió ninguna ejecución. La fase `install` no los cuenta; sus ejecuciones empezaron con una carga media de 0.87 a 0.89. Otro proyecto de la máquina retuvo su propio trabajo durante este intervalo |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `endurance`, `pages` e `install`, sobre el commit `39cb19e`, cuyo
código es el código publicado, salvo la comparación que hay bajo «La grafía de una dirección, con
los dos programas uno junto a otro», que dice cómo se midió. Cada tabla da el valor más bajo y el
más alto de tres ejecuciones, en milisegundos si una columna no indica otra cosa, salvo la tabla de
la puesta a punto única, con un valor por ejecución, la de la fase `pause`, con 15 arranques por
fila, la de las 24 páginas, con una ejecución por versión, y las comparaciones con los dos programas
uno junto a otro. Las bibliotecas preparadas se expulsaron de la caché de páginas antes de cada
ejecución del benchmark y de `endurance`. Las fases `written` y `long` no se ejecutaron para la
0.1.8.

### Una instalación nueva en Linux en la 0.1.8

La fase `install`, tres ejecuciones, como se describe en la 0.1.7, desde el checkout en `39cb19e`.
Cada respuesta se comprobó en su estado, su versión, cómo se preparó y su cuerpo, y cada respuesta
es una línea de un archivo en bruto.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.6 s | 0.6 s | 0.6 s |
| La toolchain, descargada e instalada | 21.5 s | 17.7 s | 20.2 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 6.8 s | 6.6 s | 6.8 s |
| Tamaño del comando instalado | 1,371,008 bytes | 1,370,992 bytes | 1,371,064 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.36 s | 14.46 s | 14.29 s |
| De él, la preparación de la biblioteca estándar | 14.35 s | 14.45 s | 14.29 s |
| Tamaño de la carpeta de caché después | 105,749,054 bytes | 105,748,803 bytes | 105,749,222 bytes |
| Primera petición tras el primer arranque, `/calculator` | 122.66 ms | 109.12 ms | 111.34 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 29.30 a 30.12 | 31.44 a 41.79 | 47.05 a 47.54 | 50.78 a 54.33 |
| Petición sin cambios de la página preparada | 2000 | 0.282 a 0.291 | 0.350 a 0.383 | 0.387 a 0.505 | 0.466 a 0.541 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 5.903 a 6.338 | 7.136 a 10.132 | 22.206 a 22.633 | 23.379 a 30.779 |
| El guardado en sí | 200 | 0.075 a 0.176 | 0.138 a 488.434 | 0.081 a 0.165 | 0.183 a 201.361 |
| Desde antes del guardado hasta la respuesta | 200 | 6.012 a 6.560 | 7.554 a 499.004 | 22.312 a 22.839 | 23.594 a 224.896 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.1 a 92.2 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 156.4 a 161.7 MiB | |

Qué dicen las cifras:

- **La puesta a punto única tarda de 39 a 43 segundos en esta máquina,** frente a 41 a 44 segundos
  de la 0.1.7: 0.6 s para rustup, de 18 a 22 s para la toolchain de 1.5 GB, que depende de la red,
  de 6.6 a 6.8 s para la compilación, y de 14.3 a 14.5 s para la biblioteca estándar en el primer
  arranque.
- **La primera petición tras el primer arranque tarda de 109 a 123 ms,** frente a 106 a 111 ms de la
  0.1.7. Tras un arranque posterior del servidor, tarda de 29.3 a 30.1 ms para la página pequeña y
  de 47.1 a 47.5 ms para la página con un módulo, frente a 29.3 a 29.7 ms y 46.9 a 47.2 ms.
- **Una petición sin cambios tarda de 0.28 a 0.29 ms** para la página pequeña y de 0.39 a 0.51 ms
  para la página con un módulo, con el cliente en Python, como en la 0.1.7.
- **La primera petición tras un cambio tarda de 5.9 a 6.3 ms** para la página pequeña y de 22.2 a
  22.6 ms para la página con un módulo, contados desde el final del guardado, con un p95 de como
  mucho 10.1 ms y 30.8 ms, como en la 0.1.7. El guardado en sí tardó de 0.08 a 0.18 ms en la
  mediana. 131 de los 1,200 guardados tardaron más de 10 ms, el más largo 1,131 ms, en el disco duro
  de esta máquina, como en la 0.1.7.

### Peticiones en la 0.1.8

| Medición | Muestras por ejecución | Mediana 0.1.7 | p95 0.1.7 | Mediana 0.1.8 | p95 0.1.8 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.706 a 6.938 | 7.486 a 10.865 | 6.733 a 6.852 | 8.451 a 11.044 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.917 a 35.418 | 48.471 a 51.261 | 34.633 a 35.809 | 50.753 a 55.708 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.144 a 0.209 | 0.189 a 0.247 | 0.149 a 0.199 | 0.191 a 0.241 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.353 a 6.434 | 7.455 a 8.378 | 6.381 a 6.568 | 7.809 a 8.655 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.028 a 8.234 | 8.968 a 11.307 | 8.004 a 8.263 | 8.951 a 10.003 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.066 a 10.480 | 11.876 a 14.833 | 10.124 a 10.283 | 11.685 a 16.026 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.286 a 36.561 | 42.338 a 44.365 | 36.212 a 36.876 | 44.562 a 45.465 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 24.836 a 25.427 | 26.618 a 32.474 | 25.135 a 25.191 | 26.426 a 34.182 |
| Petición `fib(27)`, interpretada | 30 | 33.840 a 34.278 | 35.483 a 37.331 | 33.279 a 34.172 | 34.670 a 42.667 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.555 a 0.606 | 0.567 a 0.614 | 0.576 a 0.634 | 0.590 a 0.662 |
| Petición detenida por el límite de pasos | 10 | 511.731 a 525.237 | 524.219 a 537.549 | 511.148 a 514.921 | 526.856 a 536.564 |

Qué dicen las cifras:

- **Todas las peticiones de esta tabla tardan lo mismo que en la 0.1.7.** Los rangos de las
  medianas se solapan en todas las filas, por ejemplo de 6.38 a 6.57 ms frente a 6.35 a 6.43 ms tras
  una edición del programa de 7 líneas, de 36.21 a 36.88 ms frente a 36.29 a 36.56 ms para 196
  líneas, y de 0.149 a 0.199 ms frente a 0.144 a 0.209 ms sobre una versión reutilizada. El
  benchmark indicó de 187.1 a 190.8 millones de pasos por segundo para la 0.1.8 y de 186.4 a 191.9
  millones para la 0.1.7.

| Medición | Muestras por ejecución | Mediana 0.1.7 | p95 0.1.7 | Mediana 0.1.8 | p95 0.1.8 | Más alto 0.1.8 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 56.482 a 66.943 | 67.926 a 68.369 | 56.027 a 66.803 | 68.303 a 78.378 | 100.439 a 235.154 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.489 a 0.512 | 0.596 a 0.858 | 0.500 a 0.539 | 0.848 a 0.941 | 1.199 a 1.228 |
| Lista leída del almacén | 300 | 0.384 a 0.404 | 0.442 a 0.473 | 0.407 a 0.436 | 0.452 a 0.623 | 0.490 a 0.766 |

- **Una fila del almacén quedó más alta en todas las ejecuciones:** la lista leída del almacén, de
  0.407 a 0.436 ms frente a 0.384 a 0.404 ms. Con los dos programas uno junto a otro, la misma
  página respondió en el mismo tiempo en las dos versiones (consulta «La grafía de una dirección,
  con los dos programas uno junto a otro»). Guardar un expediente y un expediente que ya está
  guardado se solapan.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.7 | Más bajo y más alto 0.1.7 | Mediana 0.1.8 | Más bajo y más alto 0.1.8 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 36.4 | 33.4 a 1037.6 | 34.3 | 33.3 a 50.8 |
| 0.2 segundos | 27.1 | 26.0 a 36.7 | 27.0 | 25.2 a 42.8 |
| 0.5 segundos | 27.1 | 25.3 a 28.4 | 27.3 | 26.0 a 42.2 |
| 1.0 segundos | 26.9 | 25.3 a 42.2 | 26.6 | 25.4 a 43.9 |

### Páginas normales en la 0.1.8

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.7 | Pasos por petición, 0.1.8 | Mediana 0.1.7 | Mediana 0.1.8 | p95 0.1.8 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.141 a 0.163 | 0.142 a 0.180 | 0.164 a 0.215 | 0.03 a 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.225 a 0.231 | 0.221 a 0.229 | 0.248 a 0.335 | 0.34 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.322 a 0.332 | 0.310 a 0.357 | 0.359 a 0.554 | 0.49 a 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 a 0.387 | 0.366 a 0.387 | 0.446 a 0.628 | 1.29 a 1.38 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.370 a 0.381 | 0.371 a 0.373 | 0.421 a 0.617 | 1.67 a 1.73 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.466 a 0.469 | 0.463 a 0.469 | 0.505 a 0.532 | 1.82 a 1.95 |
| `system.rs` | 101 | 39,743 a 39,915 | 39,775 a 39,848 | 0.499 a 0.505 | 0.490 a 0.530 | 0.531 a 0.565 | 1.27 a 1.31 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.849 a 0.857 | 0.823 a 0.864 | 0.904 a 0.996 | 4.36 a 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.069 a 1.114 | 1.047 a 1.086 | 1.075 a 1.235 | 5.32 a 5.64 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.405 a 3.455 | 3.309 a 3.335 | 3.695 a 4.621 | 24.90 a 26.75 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.996 a 9.123 | 8.711 a 8.862 | 9.784 a 9.989 | 79.37 a 82.53 |

- **Nueve de los once programas responden tan rápido como en la 0.1.7.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes, salvo `system.rs`, cuyo `HashMap`
  parte de bytes aleatorios en las dos versiones.
- **Dos programas son más rápidos en todas las ejecuciones,** comparando los extremos de los rangos:
  `math.rs`, entre un 2.1 y un 4.2 por ciento, e `integers.rs`, entre un 1.5 y un 4.5 por ciento,
  con los mismos pasos. La 0.1.8 no cambió ninguna de las instrucciones que ejecutan; el trabajo
  pendiente recoge que dos compilaciones de un mismo intérprete difieren en un pequeño porcentaje.

### La grafía de una dirección, con los dos programas uno junto a otro

Lo que cuesta la comprobación de la grafía se midió con un programa propio,
`research/2026-12-01-spelling/cost.py`: la 0.1.7 y la 0.1.8 sirvieron la misma carpeta una junto a
otra, en dos puertos, y un cliente en Python pidió cada dirección de la tabla 2,000 veces por
programa, por turnos, cada vez en una conexión nueva, tras 50 peticiones de calentamiento. La
carpeta contiene una página, un archivo, un enlace al archivo, una página a tres carpetas de
profundidad, una página en una carpeta de 1,000 archivos, un enlace a esa carpeta y la lista del
ejemplo de guardado. Dos ejecuciones, a las 23:58, justo después de la medición, con una carga media
de 1.63 y 1.23 antes de ellas. Una primera ejecución a las 18:25 no tenía la lista del ejemplo de
guardado y no se cuenta. La salida en bruto de las tres, una línea por petición, se conserva con los
resultados de la medición.

| Dirección | A qué llega | Mediana 0.1.7, dos ejecuciones | Mediana 0.1.8, dos ejecuciones | p95 0.1.7 | p95 0.1.8 |
| --- | --- | ---: | ---: | ---: | ---: |
| `/` | una página, `index.rs` | 0.230 y 0.251 | 0.226 y 0.253 | 0.282 y 0.290 | 0.279 y 0.286 |
| `/style.css` | un archivo | 0.205 y 0.230 | 0.205 y 0.232 | 0.251 | 0.250 y 0.254 |
| `/linked.css` | un enlace a ese archivo | 0.208 y 0.231 | 0.221 y 0.246 | 0.246 y 0.253 | 0.267 y 0.273 |
| `/deep/er/still/page` | una página a tres carpetas de profundidad | 0.262 y 0.283 | 0.268 y 0.293 | 0.303 y 0.306 | 0.315 |
| `/big/page` | una página en una carpeta de 1,000 archivos | 0.249 y 0.266 | 0.250 y 0.272 | 0.289 y 0.292 | 0.293 y 0.297 |
| `/via/page` | la misma página a través de un enlace a esa carpeta | 0.256 y 0.273 | 0.583 y 0.595 | 0.298 | 0.625 y 0.637 |
| `/vorgaenge` | la lista del ejemplo de guardado | 0.375 y 0.388 | 0.370 y 0.389 | 0.418 y 0.423 | 0.420 y 0.428 |

- **Una página o un archivo cuesta como mucho 0.010 ms más,** y en algunas ejecuciones menos: las
  medianas quedan entre 0.005 ms por debajo y 0.010 ms por encima de las de la 0.1.7, lo más para la
  página a tres carpetas de profundidad, para cada una de cuyas carpetas se pregunta por el nombre
  con la otra grafía.
- **Un archivo a través de un enlace tarda de 0.013 a 0.014 ms más,** porque la ruta canónica
  difiere de la dirección y el servidor lee la carpeta del enlace.
- **Una página a través de un enlace a una carpeta de 1,000 archivos tarda de 0.32 a 0.33 ms más,**
  porque esa carpeta se lee por el camino. Una página de la misma carpeta, pedida sin el enlace,
  cuesta lo mismo que antes.
- **La lista del ejemplo de guardado tarda lo mismo que en la 0.1.7,** 0.370 y 0.389 ms frente a
  0.375 y 0.388 ms. La diferencia en el benchmark viene de las ejecuciones, no de la versión.

### La misma llamada por cuatro vías en la 0.1.8

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.7 son las de su sección, medidas a las 15:41 del mismo
día.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.280 a 0.348 | 0.351 a 0.379 | 0.758 a 0.850 |
| API HTTP: run | `/small` | 8 | 2000 | 0.379 a 0.380 | 0.395 a 0.396 | 0.588 a 0.688 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.402 a 0.403 | 0.418 a 0.420 | 0.569 a 0.577 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.102 a 0.107 | 0.108 a 0.174 | 0.138 a 0.260 |
| Navegador: GET | `/large` | 196 | 2000 | 0.551 a 0.555 | 0.584 a 0.598 | 1.144 a 1.231 |
| API HTTP: run | `/large` | 196 | 2000 | 0.585 a 0.587 | 0.610 a 0.617 | 1.151 a 1.287 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.614 a 0.618 | 0.640 a 0.656 | 1.154 a 1.350 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.288 a 0.298 | 0.306 a 0.541 | 0.339 a 0.662 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.980 a 7.017 | 7.611 a 7.941 | 10.614 a 49.060 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.362 a 7.401 | 7.832 a 8.299 | 11.370 a 33.875 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.399 a 7.432 | 7.849 a 8.111 | 11.156 a 37.705 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.606 a 6.760 | 8.352 a 8.938 | 10.282 a 30.944 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 36.896 a 37.355 | 42.847 a 44.418 | 52.761 a 59.341 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.197 a 37.488 | 45.631 a 47.079 | 51.200 a 52.049 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.316 a 37.412 | 48.004 a 50.639 | 54.648 a 56.465 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.554 a 36.796 | 42.362 a 43.520 | 53.773 a 54.971 |

- **A través de un navegador, la API HTTP y MCP sobre HTTP, cada llamada tarda lo mismo que en la
  0.1.7.** Las medianas se solapan o quedan como mucho a 0.006 ms de distancia, por ejemplo de 0.280
  a 0.348 ms frente a 0.278 a 0.346 ms tal como un navegador pide la página pequeña, y de 36.90 a
  37.36 ms frente a 37.03 a 37.21 ms para la primera petición tras un cambio de la grande.
- **MCP sobre la entrada estándar quedó más alto para una página sin cambios en todas las
  ejecuciones,** de 0.102 a 0.107 ms frente a 0.085 a 0.089 ms para la página pequeña y de 0.288 a
  0.298 ms frente a 0.265 a 0.286 ms para la grande. La primera petición tras un cambio se solapa.
  Con los dos programas uno junto a otro, la 0.1.7 y la 0.1.8 tardaron lo mismo:
  `research/2026-12-01-spelling/stdio.py` inició ambos con `rusterpret mcp` sobre las mismas dos
  páginas y llamó a `run` 2,000 veces por programa y página, en diez rondas de 200 por turnos, dos
  veces, a las 00:40, mientras otro proyecto de la máquina compilaba su código, con una carga media
  de 2.6 a 2.9.

| Ejecución | Página | Mediana 0.1.7 | Mediana 0.1.8 | p95 0.1.7 | p95 0.1.8 |
| ---: | --- | ---: | ---: | ---: | ---: |
| 1 | `/small` | 0.092 | 0.091 | 0.166 | 0.169 |
| 1 | `/large` | 0.293 | 0.286 | 0.493 | 0.482 |
| 2 | `/small` | 0.100 | 0.102 | 0.107 | 0.109 |
| 2 | `/large` | 0.295 | 0.296 | 0.303 | 0.304 |

Las medianas de los dos programas quedan como mucho a 0.007 ms de distancia, en las dos direcciones.
La diferencia en la fase viene de las horas entre las dos mediciones, no de la versión.

### El primer arranque y el tamaño en la 0.1.8

| Medición | 0.1.7 | 0.1.8 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.37 a 14.60 s | 14.60 a 14.80 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,359,824 bytes en el checkout, 1,359,928 bytes una vez instalado | 1,366,728 bytes |
| `cargo build --release` desde un directorio target limpio | 6.58 s | 13.08 s en la fase `starts`, 6.87 y 6.62 s dos veces después |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.8 a 35.7 MiB | 33.8 a 35.6 MiB |
| Memoria residente del servidor después de ellas | 33.8 a 35.7 MiB | 33.8 a 35.6 MiB |

El primer arranque tarda de 0.0 a 0.4 s más en cada par de arranques, y la biblioteca preparada es
la misma. El binario es un 0.5 por ciento más grande, 6,904 bytes más que la compilación de la 0.1.7
en su checkout. La compilación en la fase `starts` tardó 13.08 s; compilado dos veces más a las
23:58 desde un directorio target vacío, tardó 6.87 y 6.62 s, como para la 0.1.7. No se investigó
por qué la primera tardó más. A lo largo de las 2,000 preparaciones del benchmark, el servidor no
creció en ninguna de las dos versiones. El tiempo de compilación de la 0.1.7 es el que se midió para
su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada en la 0.1.8

La prueba ignorada `endurance`, como en la sección de la 0.1.0, tres ejecuciones, con la biblioteca
expulsada de la caché de páginas antes de cada ejecución. «Ocupada» significa que un proceso por
procesador, 32 en total, ejecutó un bucle sin fin durante la medición. Las cifras de la 0.1.7 son
las de su sección, medidas el mismo día entre las 15:44 y las 16:11.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 77.668 a 81.435 | 89.670 a 97.306 | 104.053 a 105.512 | 862.546 a 1042.920 |
| Preparación, un cliente, máquina en reposo | 300 | 33.882 a 34.646 | 36.384 a 36.460 | 43.052 a 45.210 | 50.354 a 56.867 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 30.668 a 31.205 | 36.174 a 36.430 | 42.858 a 45.111 | 53.272 a 54.665 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 61.111 a 74.844 | 103.816 a 103.891 | 113.859 a 116.029 | 123.369 a 137.866 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 49.704 a 55.574 | 102.715 a 102.915 | 114.684 a 115.151 | 130.272 a 136.015 |

- **Las preparaciones tardan lo mismo que en la 0.1.7, o hasta un 1.7 por ciento más:** de 36.4 a
  36.5 ms con un cliente en una máquina en reposo frente a 36.2 a 36.3 ms, de 36.2 a 36.4 ms con
  cuatro clientes frente a 36.0 a 36.3 ms, y de 103.8 a 103.9 ms con un cliente en una máquina
  ocupada frente a 102.1 a 103.2 ms. Se midieron con ocho horas de diferencia, no por turnos, y la
  preparación no cambió.
- **Un proceso de análisis recién iniciado necesita de 90 a 97 ms para su primera preparación de este
  programa,** frente a 94 a 98 ms.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.8

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 a 27.8 | 1 | 30.4 | 58.2 | 12.7 |
| 1 | 1 | 31.7 a 31.8 | 1 | 98.6 a 98.8 | 130.3 a 130.5 | 37.4 a 37.6 |
| 1,001 | 1 | 32.3 a 32.4 | 1 | 119.9 a 120.6 | 152.3 a 152.9 | 59.0 a 59.7 |
| 3,001 | 1 | 32.6 a 32.7 | 1 | 115.8 a 121.1 | 148.5 a 153.7 | 55.2 a 60.5 |
| 5,001 | 1 | 32.6 a 32.7 | 1 | 119.7 a 121.2 | 152.3 a 153.8 | 59.1 a 60.5 |
| 4 | 4 | 41.0 a 42.9 | 4 | 98.3 a 98.9 | 435.5 a 437.9 | 137.5 a 139.3 |
| 4,004 | 4 | 44.9 a 45.4 | 4 | 116.8 a 139.1 | 540.0 a 579.3 | 240.5 a 280.3 |
| 12,004 | 4 | 45.1 a 45.4 | 4 | 119.9 a 139.1 | 548.7 a 580.7 | 249.2 a 281.6 |
| 20,004 | 4 | 45.1 a 46.0 | 4 | 120.0 a 139.4 | 555.8 a 572.9 | 256.1 a 273.6 |

- **La memoria es la misma que en la 0.1.7.** Los rangos de todos los procesos juntos se solapan en
  todas las filas salvo las dos primeras, que quedan de 0.1 a 0.4 MiB más abajo. A partir de
  4,004 preparaciones, cada uno de los cuatro procesos de análisis queda entre 116.8 y 139.4 MiB, con
  variaciones de una ejecución a otra, como en la 0.1.7.

### Memoria con 24 páginas en la 0.1.8

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 23:51, justo
después de la medición `endurance`.

| Después de | 0.1.7, servidor | 0.1.8, servidor | 0.1.7, proceso de análisis | 0.1.8, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.4 MiB | 26.2 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 124.1 MiB | 116.9 MiB |
| la primera edición de cada página | 82.4 MiB | 82.4 MiB | 131.1 MiB | 134.4 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 131.7 MiB | 135.2 MiB |

- **El servidor ocupa exactamente la misma memoria que en la 0.1.7.** El proceso de análisis, que no
  cambió, queda 7.2 MiB por debajo y 3.5 MiB por encima; en la sección de la 0.1.7, el mismo
  programa tenía 124.8, 132.1 y 133.1 MiB.

### La 0.1.7 en un Mac

Medido por el agente «Rusterpret Debugger» el 2026-12-01 entre las 17:07 y las 17:57 con
`measure.py`, sobre el candidato `9396fd0`, cuyo código es el de la 0.1.7: primero la fase `install`
desde el checkout, después las fases `benchmarks`, `starts` y `pause` contra `rusterpret` 0.1.6
compilado desde la etiqueta `v0.1.6`. El Mac estaba en uso, así que estas cifras no son una
comparación con la máquina con Linux, y el benchmark no tiene comparación con la 0.1.6 (consulta más
abajo).

| Entorno | Valor |
| --- | --- |
| Máquina | MacBook con Apple M5 Max, 18 procesadores lógicos, 64 GiB de memoria, conectado a la corriente |
| Sistema | macOS 27.0.1 (26A434), `aarch64-apple-darwin`, APFS que no distingue mayúsculas de minúsculas |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5, rustup 1.29.3 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,238,528 bytes, compilado en 5.17 s desde una carpeta target limpia |
| Carga | compartida. En 49 lecturas, una por minuto de las 17:09 a las 17:57, la carga media del último minuto fue de 2.83 a 7.29. Antes de cada ejecución, `measure.py` esperó una carga inferior a 0.9, 5 minutos al principio y 1 minuto después de una espera que no la alcanzó, y midió de todos modos. Durante las tres ejecuciones del benchmark que se conservaron, los demás procesos usaron 1.12, 1.32 y 3.08 procesadores de media |
| Caché de páginas | macOS no puede expulsar de ella un archivo sin permisos especiales, así que las bibliotecas preparadas se quedaron en ella |

La fase `install`, tres ejecuciones, como se describe para Linux en la 0.1.7, con las mismas dos
páginas. Cada una de las 13,299 respuestas se comprobó y tenía el estado 200.

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 5.1 s | 4.4 s | 5.2 s |
| La toolchain, descargada e instalada | 114.9 s | 110.5 s | 96.6 s |
| Tamaño de la toolchain | 1,120,459,555 bytes | 1,120,459,555 bytes | 1,120,459,555 bytes |
| `cargo install` | 9.0 s | 6.9 s | 9.4 s |
| Tamaño del comando instalado | 1,238,528 bytes | 1,238,528 bytes | 1,238,528 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 7.69 s | 7.72 s | 8.31 s |
| De él, la preparación de la biblioteca estándar | 7.46 s | 7.48 s | 8.04 s |
| Tamaño de la carpeta de caché después | 99,568,908 bytes | 99,568,796 bytes | 99,569,070 bytes |
| Primera petición tras el primer arranque, `/calculator` | 146.93 ms | 147.42 ms | 152.29 ms |

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 25.24 a 27.38 | 26.24 a 28.29 | 32.34 a 35.97 | 33.09 a 39.56 |
| Petición sin cambios de la página preparada | 2000 | 0.137 a 0.147 | 0.198 a 0.201 | 0.189 a 0.195 | 0.233 a 0.256 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 2.393 a 3.321 | 2.614 a 4.176 | 10.631 a 12.167 | 11.371 a 13.023 |
| El guardado en sí | 200 | 0.068 a 0.135 | 0.090 a 0.216 | 0.158 a 0.188 | 0.177 a 0.228 |
| Desde antes del guardado hasta la respuesta | 200 | 2.470 a 3.471 | 2.687 a 4.332 | 10.799 a 12.375 | 11.536 a 13.242 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 17 a 19 ms | 18 a 20 ms |
| Memoria residente del servidor tras la ejecución | 1 | 34.0 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 93.6 a 95.7 MiB | |

El benchmark de la 0.1.7, tres ejecuciones. Cada una de las nueve ejecuciones contra la 0.1.6
terminó en `system.rs`, porque la 0.1.6 le responde con 501 en macOS (consulta el registro de
cambios de la 0.1.8), así que no hay columna de la 0.1.6. La primera fila incluye el tiempo que un
envoltorio del agente «Rusterpret Debugger» necesitó para elegir, con `lsof`, un puerto libre del
rango que su runner puede usar, y no es solo el arranque de Rusterpret.

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto, con la elección del puerto | 20 | 44.539 a 45.406 | 47.392 a 49.110 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 25.356 a 25.684 | 25.861 a 26.979 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.089 | 0.105 a 0.108 |
| Petición tras una edición, programa de 7 líneas | 300 | 2.280 a 2.310 | 2.585 a 2.686 |
| Petición tras una edición, programa de 59 líneas | 300 | 3.031 a 3.137 | 3.299 a 3.596 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 3.329 a 3.437 | 3.624 a 3.971 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 14.608 a 15.046 | 15.608 a 16.316 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 9.982 a 10.461 | 10.704 a 14.481 |
| Petición `fib(27)`, interpretada | 30 | 17.402 a 17.477 | 17.946 a 18.070 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.262 | 0.272 a 0.283 |
| Petición detenida por el límite de pasos | 10 | 271.083 a 274.630 | 272.984 a 279.399 |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 8.804 a 8.964 | 9.757 a 9.909 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.329 a 0.373 | 0.801 a 0.888 |
| Lista leída del almacén | 300 | 0.204 a 0.243 | 0.269 a 0.280 |

| Programa | Líneas | Pasos por petición | Mediana | p95 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 485 | 0.089 a 0.091 | 0.101 a 0.103 | 0.00 |
| `waiting.rs` | 49 | 5,018 | 0.107 a 0.113 | 0.120 a 0.123 | 0.12 |
| `examples/vorgaenge`, página y módulo | 101 | 9,995 | 0.155 a 0.164 | 0.169 a 0.185 | 0.25 a 0.29 |
| `abstractions.rs` | 196 | 25,710 | 0.194 a 0.196 | 0.205 a 0.211 | 0.54 a 0.58 |
| `shapes.rs` | 169 | 26,563 | 0.182 a 0.186 | 0.192 a 0.199 | 0.75 a 0.79 |
| `numbers.rs` | 72 | 35,731 | 0.217 a 0.221 | 0.228 a 0.243 | 0.75 a 0.79 |
| `system.rs` | 101 | 40,003 a 40,163 | 0.282 a 0.290 | 0.304 a 0.307 | 0.54 a 0.58 |
| `details.rs` | 212 | 83,540 | 0.430 a 0.436 | 0.456 a 0.466 | 2.00 |
| `collections.rs` | 127 | 131,076 | 0.527 a 0.531 | 0.557 a 0.565 | 2.33 a 2.46 |
| `math.rs` | 189 | 392,586 | 1.256 a 1.271 | 1.331 a 1.336 | 10.88 a 11.04 |
| `integers.rs` | 214 | 1,148,999 | 3.391 a 3.435 | 3.475 a 3.535 | 28.67 a 30.62 |

Los tiempos nativos en el Mac van en pasos de unos 0.042 µs, la resolución del reloj de allí, así
que la página más pequeña marca 0.00.

El primer arranque con una carpeta de caché vacía, tres veces por programa, por turnos: 7.65, 7.72 y
7.94 s para la 0.1.6, 7.47, 7.74 y 8.00 s para la 0.1.7, cada uno con 98,683,170 bytes en la carpeta
de caché.

Qué dicen las cifras:

- **La puesta a punto única tardó de 120 a 137 segundos:** rustup en 4.4 a 5.2 s, la toolchain de
  1.1 GB en 97 a 115 s, que depende de la red, `cargo install` en 6.9 a 9.4 s, y la biblioteca
  estándar en 7.5 a 8.0 s en el primer arranque. La primera petición después tardó de 147 a 152 ms.
- **Trabajar con el comando instalado:** tras un arranque del servidor, la primera petición tardó de
  25.2 a 27.4 ms para la página pequeña y de 32.3 a 36.0 ms para la página con un módulo. Una
  petición sin cambios tardó de 0.14 a 0.15 ms y de 0.19 a 0.20 ms con el cliente en Python,
  0.089 ms en el benchmark, que está escrito en Rust. La primera petición tras un cambio tardó de
  2.4 a 3.3 ms y de 10.6 a 12.2 ms desde el final del guardado, con un p95 de como mucho 4.2 ms y
  13.0 ms.
- **El intérprete ejecutó `fib(27)` en 17.4 a 17.5 ms,** 66 veces los 0.262 ms nativos, a unos 366
  millones de pasos por segundo.
- **No se midió en el Mac:** las fases `endurance`, `pages`, `long` e `interface`, y la comparación
  con una versión anterior.

## 0.1.7

Medido el 2026-12-01 entre las 15:22 y las 16:18 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.6.
La 0.1.7 atiende las llamadas que hace la biblioteca estándar de macOS y mide una instalación nueva
(consulta [`CHANGELOG.md`](CHANGELOG.md)). Lo que cambió en el camino de una petición en Linux: cada
petición lee la plataforma para la que interpreta de un valor que guarda el proceso, un error del
sistema pasa por una traducción que no cambia nada cuando el target es el host, y `Instant` lee un
reloj de la petición. La tabla nueva «Una instalación nueva en Linux» mide el camino por el que un
desarrollador instala Rusterpret y trabaja con él, desde rustup hasta la primera petición tras un
cambio. Nada de esta sección se midió en un Mac.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,359,824 bytes |
| Comparado con | `rusterpret` 0.1.6 tal como se instala desde crates.io, 1,343,264 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Los demás procesos usaron de 0.02 a 0.04 procesadores durante cada ejecución en la que se cuentan, así que no se repitió ninguna ejecución. La fase `install` no los cuenta; sus ejecuciones empezaron con una carga media de 0.85 a 0.90. La medición se detuvo una vez, a las 15:37, después de las fases `benchmarks` y `pause`, por un error en `measure.py` (consulta el registro de cambios). Las fases restantes se ejecutaron desde las 15:38 con el mismo programa |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `endurance`, `pages` e `install`, sobre el código que se publica,
salvo la comparación que hay bajo «Una fila examinada de nuevo», que dice cómo se midió. Cada tabla
da el valor más bajo y el más alto de tres ejecuciones, en milisegundos si una columna no indica
otra cosa, salvo la tabla de la puesta a punto única, con un valor por ejecución, la de la fase
`pause`, con 15 arranques por fila, la de las 24 páginas, con una ejecución por versión, y la de la
fila examinada de nuevo, con un valor por ronda. Las bibliotecas preparadas se expulsaron de la
caché de páginas antes de cada ejecución del benchmark y de `endurance`. Las fases `written` y
`long` no se ejecutaron para la 0.1.7.

### Una instalación nueva en Linux

La fase `install`, tres ejecuciones. Cada ejecución parte de una carpeta personal vacía: el
instalador oficial de rustup desde https://sh.rustup.rs, después la toolchain con los tres
componentes que nombra el README, y después `cargo install` del código que se publica, desde el
checkout, en un `CARGO_HOME` vacío y una carpeta target vacía. El entorno de cada paso y del servidor
no contiene ninguna variable de rustup, cargo, Rust o Rusterpret de la sesión. A continuación se
sirven dos páginas del repositorio desde una carpeta propia: `examples/calculator.rs`, 8 líneas, en
`/calculator`, y la página y el módulo de `examples/vorgaenge`, 101 líneas en dos archivos, en
`/vorgaenge?status=offen`. Cada petición abre una conexión nueva desde un cliente en Python y se
cronometra hasta el último byte de la respuesta. Cada respuesta se comprobó en su estado, su
versión, cómo se preparó y su cuerpo, y cada respuesta es una línea de un archivo en bruto.

La puesta a punto única, un valor por ejecución:

| Paso | Ejecución 1 | Ejecución 2 | Ejecución 3 |
| --- | ---: | ---: | ---: |
| rustup, descargado y configurado | 0.7 s | 0.7 s | 0.7 s |
| La toolchain, descargada e instalada | 22.0 s | 19.2 s | 21.1 s |
| Tamaño de la toolchain | 1,527,084,112 bytes | 1,527,084,112 bytes | 1,527,084,112 bytes |
| `cargo install` | 6.7 s | 6.6 s | 6.6 s |
| Tamaño del comando instalado | 1,364,200 bytes | 1,364,168 bytes | 1,364,168 bytes |
| Primer arranque con una carpeta de caché vacía, hasta que se imprime la dirección | 14.20 s | 14.32 s | 14.47 s |
| De él, la preparación de la biblioteca estándar | 14.20 s | 14.32 s | 14.46 s |
| Tamaño de la carpeta de caché después | 105,749,227 bytes | 105,748,665 bytes | 105,748,947 bytes |
| Primera petición tras el primer arranque, `/calculator` | 109.87 ms | 105.85 ms | 111.20 ms |

El trabajo con las dos páginas, por ejecución y página: 15 arranques del servidor con la biblioteca
preparada, cada uno seguido de una petición; después, en un mismo servidor, 2,000 peticiones sin
cambios y 200 cambios, cada uno un valor nuevo: `let x = 8;` con otro número, y A-103 en el módulo
alternado entre abierto y terminado.

| Medición | Muestras por ejecución | Mediana `/calculator` | p95 `/calculator` | Mediana `/vorgaenge` | p95 `/vorgaenge` |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición tras un arranque del servidor | 15 | 29.30 a 29.71 | 30.82 a 33.00 | 46.89 a 47.16 | 50.37 a 57.58 |
| Petición sin cambios de la página preparada | 2000 | 0.272 a 0.289 | 0.345 a 0.362 | 0.370 a 0.500 | 0.417 a 0.527 |
| Primera petición tras un cambio, desde el final del guardado | 200 | 6.028 a 6.168 | 7.782 a 9.289 | 21.994 a 22.728 | 23.220 a 29.330 |
| El guardado en sí | 200 | 0.080 a 0.155 | 62.059 a 275.191 | 0.078 a 0.145 | 0.159 a 79.169 |
| Desde antes del guardado hasta la respuesta | 200 | 6.132 a 6.351 | 69.034 a 283.352 | 22.116 a 22.883 | 23.339 a 102.564 |

| Medición | Muestras por ejecución | Mediana | p95 |
| --- | ---: | ---: | ---: |
| Arranque del servidor con la biblioteca preparada, hasta que se imprime la dirección | 30 | 5 ms | 8 a 9 ms |
| Memoria residente del servidor tras la ejecución | 1 | 92.1 a 92.2 MiB | |
| Memoria residente de sus procesos de análisis tras la ejecución | 1 | 157.9 a 159.4 MiB | |

Qué dicen las cifras:

- **La puesta a punto única tarda de 41 a 44 segundos en esta máquina:** 0.7 s para rustup, de 19 a
  22 s para la toolchain de 1.5 GB, que depende de la red, de 6.6 a 6.7 s para la compilación, y de
  14.2 a 14.5 s para la biblioteca estándar en el primer arranque. Del primer arranque, todo salvo
  como mucho 0.01 s es la preparación de la biblioteca estándar.
- **La primera petición tras el primer arranque tarda de 106 a 111 ms.** El primer proceso de
  análisis de una carpeta de caché nueva traduce las funciones de biblioteca con las que arranca y
  las escribe en la carpeta de caché, y uno posterior las lee de allí. Tras un arranque posterior
  del servidor, la primera petición tarda de 29.3 a 29.7 ms para la página pequeña y de 46.9 a
  47.2 ms para la página con un módulo.
- **Una petición sin cambios tarda de 0.27 a 0.29 ms** para la página pequeña y de 0.37 a 0.50 ms
  para la página con un módulo, con un p95 de como mucho 0.53 ms. El cliente en Python añade
  tiempo: el benchmark, que está escrito en Rust, necesita de 0.15 a 0.20 ms para una página de 7
  líneas.
- **La primera petición tras un cambio tarda de 6.0 a 6.2 ms** para la página pequeña y de 22.0 a
  22.7 ms para la página con un módulo, contados desde el final del guardado, con un p95 de como
  mucho 9.3 ms y 29.3 ms. El guardado en sí tardó de 0.08 a 0.16 ms en la mediana. De los 1,200
  guardados, 91 tardaron más de 10 ms, el más largo 946 ms. Un guardado es el cliente que escribe el
  archivo en este disco duro antes de consultar a Rusterpret, así que esos guardados están en el p95
  de la última fila y no en el tiempo de Rusterpret. No se investigó por qué algunos guardados
  esperaron tanto.

### Peticiones en la 0.1.7

| Medición | Muestras por ejecución | Mediana 0.1.6 | p95 0.1.6 | Mediana 0.1.7 | p95 0.1.7 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.799 a 7.384 | 7.851 a 9.763 | 6.774 a 6.846 | 8.004 a 10.904 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.841 a 36.287 | 49.800 a 51.375 | 34.747 a 35.657 | 42.199 a 53.308 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.142 a 0.160 | 0.174 a 0.205 | 0.161 a 0.204 | 0.188 a 0.270 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.355 a 6.600 | 7.428 a 8.942 | 6.376 a 6.590 | 8.365 a 9.906 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.126 a 8.215 | 9.433 a 11.670 | 8.098 a 8.281 | 8.708 a 11.029 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.272 a 10.469 | 15.160 a 16.180 | 10.260 a 10.402 | 10.791 a 14.834 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.592 a 36.628 | 43.626 a 45.963 | 36.146 a 36.656 | 43.079 a 43.867 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.320 a 25.401 | 26.859 a 27.142 | 25.343 a 25.588 | 26.935 a 29.456 |
| Petición `fib(27)`, interpretada | 30 | 33.460 a 33.858 | 34.892 a 36.451 | 33.704 a 33.898 | 34.388 a 35.778 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.601 a 0.619 | 0.606 a 0.633 | 0.571 a 0.601 | 0.581 a 0.631 |
| Petición detenida por el límite de pasos | 10 | 511.384 a 518.749 | 521.450 a 525.299 | 497.066 a 516.023 | 529.805 a 549.955 |
| Formulario que guarda un expediente (`examples/ablage`) | 300 | 55.997 a 57.613 | 67.824 a 68.331 | 56.031 a 56.123 | 67.723 a 68.240 |
| Formulario para un expediente que ya está guardado | 300 | 0.486 a 0.525 | 0.639 a 0.894 | 0.486 a 0.528 | 0.603 a 0.895 |
| Lista leída del almacén | 300 | 0.386 a 0.403 | 0.423 a 0.450 | 0.400 a 0.449 | 0.427 a 0.479 |

Qué dicen las cifras:

- **Una petición tras una edición tarda lo mismo que en la 0.1.6:** de 6.38 a 6.59 ms frente a 6.36 a
  6.60 ms para el programa de 7 líneas, de 36.15 a 36.66 ms frente a 36.59 a 36.63 ms para 196
  líneas, y de 25.34 a 25.59 ms frente a 25.32 a 25.40 ms para la página con un módulo. Los rangos se
  solapan.
- **`fib(27)`, el límite de pasos, el arranque y el almacén tardan lo mismo que en la 0.1.6.** Los
  rangos se solapan. El benchmark indicó de 188.7 a 189.5 millones de pasos por segundo para la
  0.1.7 y de 188.6 a 190.8 millones para la 0.1.6.
- **Una petición sobre una versión reutilizada quedó más alta en todas las ejecuciones,** de 0.161 a
  0.204 ms frente a 0.142 a 0.160 ms. La misma página de 7 líneas en la tabla de más abajo, pedida
  más tarde en las mismas ejecuciones, queda de 0.152 a 0.189 ms frente a 0.163 a 0.174 ms, y una
  comparación uno junto a otro no muestra ninguna diferencia (consulta más abajo).
- **Guardar un expediente tardó de 56.0 a 57.6 ms en la mediana en las dos versiones,** frente a
  66.4 a 67.1 ms para la 0.1.6 el día anterior. Las dos versiones se movieron igual, así que esta
  fila la decide el disco, no la versión.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.6 | Más bajo y más alto 0.1.6 | Mediana 0.1.7 | Más bajo y más alto 0.1.7 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.5 | 33.4 a 963.9 | 35.0 | 33.5 a 43.9 |
| 0.2 segundos | 27.2 | 25.6 a 31.5 | 26.8 | 25.5 a 28.3 |
| 0.5 segundos | 27.6 | 26.6 a 42.0 | 27.0 | 25.8 a 40.5 |
| 1.0 segundos | 27.4 | 25.9 a 42.4 | 27.0 | 25.6 a 28.6 |

### Páginas normales en la 0.1.7

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.6 | Pasos por petición, 0.1.7 | Mediana 0.1.6 | Mediana 0.1.7 | p95 0.1.7 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.163 a 0.174 | 0.152 a 0.189 | 0.193 a 0.236 | 0.03 a 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.193 a 0.231 | 0.219 a 0.259 | 0.246 a 0.359 | 0.32 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.319 a 0.335 | 0.314 a 0.361 | 0.457 a 0.532 | 0.50 a 0.54 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.415 a 0.428 | 0.376 a 0.414 | 0.430 a 0.492 | 1.27 a 1.29 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.372 a 0.381 | 0.367 a 0.400 | 0.413 a 0.464 | 1.59 a 1.70 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.463 a 0.498 | 0.455 a 0.486 | 0.499 a 0.571 | 1.80 a 1.91 |
| `system.rs` | 101 | 39,834 a 39,915 | 39,755 a 39,862 | 0.491 a 0.529 | 0.508 a 0.532 | 0.556 a 0.587 | 1.24 a 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.848 a 0.901 | 0.844 a 0.874 | 0.906 a 1.011 | 4.34 a 4.42 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.049 a 1.127 | 1.044 a 1.080 | 1.175 a 1.247 | 5.20 a 5.49 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.456 a 3.512 | 3.320 a 3.380 | 3.786 a 4.560 | 25.29 a 26.09 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.985 a 9.021 | 8.839 a 8.950 | 10.029 a 10.385 | 77.74 a 83.91 |

- **Ocho de los once programas responden tan rápido como en la 0.1.6.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes, salvo `system.rs`, cuyo `HashMap`
  parte de bytes aleatorios en las dos versiones.
- **Tres programas son más rápidos en todas las ejecuciones,** comparando los extremos de los rangos:
  `math.rs`, entre un 2.2 y un 5.5 por ciento, `integers.rs`, entre un 0.4 y un 2.0 por ciento, y
  `abstractions.rs`, entre un 0.2 y un 12.1 por ciento, con los mismos pasos: la 0.1.7 no cambió
  ninguna de las instrucciones que ejecutan. El trabajo pendiente recoge que dos compilaciones de un
  mismo intérprete difieren entre un 1 y un 3 por ciento, y las ejecuciones sueltas, en más. Esto no
  se investigó más.

### Una fila examinada de nuevo

La petición sobre una versión reutilizada quedó más alta en todas las ejecuciones del benchmark.
Después de la medición, a las 16:24, un cliente pequeño en Python (`ab_probe.py` en la carpeta de la
sesión, no en el repositorio) inició la 0.1.6 y la 0.1.7 una junto a otra con la misma página de 7
líneas y las consultó por turnos, cuatro rondas de 5,000 peticiones por programa, cada una en una
conexión nueva. La salida en bruto se conserva con los resultados.

| Ronda | Mediana 0.1.6 | p95 0.1.6 | Mediana 0.1.7 | p95 0.1.7 |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 0.157 | 0.202 | 0.169 | 0.206 |
| 2 | 0.154 | 0.211 | 0.179 | 0.235 |
| 3 | 0.182 | 0.232 | 0.178 | 0.227 |
| 4 | 0.192 | 0.226 | 0.179 | 0.225 |

La 0.1.7 fue más lenta en las dos primeras rondas y más rápida en las dos últimas. No se ve ninguna
diferencia mayor que la diferencia entre dos rondas del mismo programa.

### La misma llamada por cuatro vías

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.6 son las de su sección, medidas el día anterior.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.278 a 0.346 | 0.307 a 0.383 | 0.813 a 0.866 |
| API HTTP: run | `/small` | 8 | 2000 | 0.374 a 0.377 | 0.391 | 0.513 a 0.591 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.400 a 0.402 | 0.417 a 0.420 | 0.569 a 0.641 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.085 a 0.089 | 0.095 a 0.107 | 0.134 a 0.166 |
| Navegador: GET | `/large` | 196 | 2000 | 0.548 a 0.551 | 0.570 a 0.599 | 0.998 a 1.108 |
| API HTTP: run | `/large` | 196 | 2000 | 0.582 a 0.585 | 0.609 a 0.616 | 1.170 a 1.276 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.612 a 0.614 | 0.643 a 0.649 | 0.993 a 1.324 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.265 a 0.286 | 0.274 a 0.589 | 0.335 a 0.692 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 6.919 a 7.012 | 7.458 a 7.912 | 10.333 a 33.665 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.370 a 7.377 | 7.797 a 8.296 | 10.993 a 11.216 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.396 a 7.443 | 7.977 a 8.269 | 22.361 a 41.685 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.617 a 6.717 | 7.537 a 8.279 | 9.776 a 15.173 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.029 a 37.207 | 43.208 a 44.909 | 51.707 a 55.368 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.268 a 37.578 | 44.492 a 50.647 | 51.400 a 53.681 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.418 a 37.460 | 46.951 a 50.271 | 52.153 a 54.541 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.614 a 36.906 | 42.760 a 43.468 | 47.968 a 50.301 |

- **Todas las vías tardan lo mismo que en la 0.1.6.** Las medianas de la primera petición tras un
  cambio se solapan con las de la 0.1.6 o quedan como mucho a 0.1 ms de distancia por todas las vías
  y para las dos páginas, por ejemplo de 6.92 a 7.01 ms frente a 7.02 a 7.10 ms tal como un navegador
  pide la página pequeña, y de 37.03 a 37.21 ms frente a 36.97 a 37.53 ms para la grande. Las
  medianas de una llamada sin cambios se solapan o quedan como mucho a 0.002 ms de distancia. Se
  midieron con un día de diferencia, no por turnos.

### El primer arranque y el tamaño en la 0.1.7

| Medición | 0.1.6 | 0.1.7 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.48 a 14.72 s | 14.57 a 14.74 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,338,992 bytes en el checkout, 1,343,264 bytes una vez instalado | 1,359,824 bytes |
| `cargo build --release` desde un directorio target limpio | 6.46 s | 6.58 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 32.9 a 33.8 MiB | 33.8 a 33.9 MiB |
| Memoria residente del servidor después de ellas | 32.9 a 33.8 MiB | 33.8 a 33.9 MiB |

El primer arranque tarda lo mismo que antes, y la biblioteca preparada es la misma. El binario es un
1.6 por ciento más grande, 20,832 bytes. A lo largo de las 2,000 preparaciones del benchmark, el
servidor no creció en ninguna de las dos versiones. El tiempo de compilación de la 0.1.6 es el que se
midió para su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada»
significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.
Las cifras de la 0.1.6 son las de su sección, medidas el día anterior.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 78.037 a 81.070 | 93.647 a 98.362 | 102.719 a 108.819 | 893.007 a 913.645 |
| Preparación, un cliente, máquina en reposo | 300 | 32.806 a 34.423 | 36.170 a 36.271 | 42.679 a 43.479 | 50.024 a 51.309 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 30.527 a 30.611 | 35.996 a 36.254 | 42.079 a 42.322 | 51.742 a 56.056 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 56.016 a 75.208 | 102.132 a 103.190 | 113.818 a 113.947 | 124.071 a 130.847 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 52.991 a 67.873 | 102.259 a 103.029 | 114.864 a 116.040 | 128.966 a 136.941 |

- **Las preparaciones tardan lo mismo que en la 0.1.6 o algo menos:** de 36.2 a 36.3 ms con un
  cliente en una máquina en reposo frente a 36.4 a 36.6 ms, de 36.0 a 36.3 ms con cuatro clientes
  frente a 36.2 ms, y de 102.1 a 103.2 ms con un cliente en una máquina ocupada frente a 103.8 a
  104.5 ms. Se midieron con un día de diferencia, no por turnos.
- **Un proceso de análisis recién iniciado necesita de 94 a 98 ms para su primera preparación de este
  programa,** frente a 88 a 98 ms.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.7

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 a 28.0 | 1 | 30.5 | 58.3 a 58.4 | 12.7 |
| 1 | 1 | 31.7 a 31.8 | 1 | 98.8 a 99.0 | 130.6 a 130.7 | 37.5 a 37.6 |
| 1,001 | 1 | 32.4 a 32.5 | 1 | 120.1 a 120.7 | 152.5 a 153.1 | 59.1 a 59.8 |
| 3,001 | 1 | 32.7 a 32.8 | 1 | 120.4 a 120.8 | 153.1 a 153.5 | 59.7 a 60.1 |
| 5,001 | 1 | 32.7 a 32.8 | 1 | 120.3 a 120.8 | 153.1 a 153.5 | 59.6 a 60.1 |
| 4 | 4 | 42.9 a 43.0 | 4 | 97.4 a 99.3 | 436.0 a 438.8 | 139.5 a 139.7 |
| 4,004 | 4 | 45.3 a 45.8 | 4 | 118.2 a 139.0 | 538.8 a 560.9 | 241.2 a 261.1 |
| 12,004 | 4 | 45.3 a 45.9 | 4 | 118.3 a 139.4 | 564.6 a 569.4 | 265.1 a 269.3 |
| 20,004 | 4 | 45.5 a 46.2 | 4 | 116.3 a 139.6 | 551.6 a 572.1 | 253.7 a 271.9 |

- **El servidor ocupa la misma memoria que en la 0.1.6:** de 32.7 a 32.8 MiB tras 5,001 preparaciones
  con un cliente, frente a 32.6 MiB, y de 45.3 a 46.2 MiB con cuatro clientes, frente a 45.2 a
  46.0 MiB.
- **Todos los procesos juntos con cuatro clientes ocupan de 533 a 572 MiB, frente a 536 a 593 MiB,**
  en todas las lecturas a partir de las 4,004 preparaciones, también las de después de 8,004 y
  16,004, que la tabla deja fuera. En esas mismas lecturas, un solo proceso de análisis ocupó de 116
  a 140 MiB, frente a 112 a 140 MiB.

### Memoria con 24 páginas

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 16:11, justo
después de la medición `endurance`.

| Después de | 0.1.6, servidor | 0.1.7, servidor | 0.1.6, proceso de análisis | 0.1.7, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.2 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 125.9 MiB | 124.8 MiB |
| la primera edición de cada página | 82.4 MiB | 82.4 MiB | 132.3 MiB | 132.1 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 132.6 MiB | 133.1 MiB |

- **24 páginas ocupan la misma memoria que en la 0.1.6:** en el servidor exactamente la misma, y en el
  proceso de análisis, con una diferencia de como mucho 1.1 MiB en una u otra dirección.

## 0.1.6

Medido el 2026-11-30 entre las 19:57 y las 21:01 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.5. La
0.1.6 permite que una página guarde datos en archivos (consulta [`CHANGELOG.md`](CHANGELOG.md)). Lo
que cambió en el camino de una petición: el intérprete atiende las llamadas de la biblioteca para los
archivos, cada petición recibe una tabla de archivos abiertos, que está vacía hasta que una página
abre uno, y una petición que esperó a una preparación comprueba los archivos con los que esta se
construyó. Ninguna de las páginas de las tablas que ya existían abre un archivo. La tabla nueva
«Guardar un expediente» mide las páginas que sí lo hacen.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Disco de las carpetas medidas | WDC WD30EFRX, un disco duro de 3 TB que gira, con ext4 (`noatime`) |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,338,992 bytes |
| Comparado con | `rusterpret` 0.1.5 tal como se instala desde crates.io, 1,321,192 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Los demás procesos usaron de 0.02 a 0.07 procesadores durante cada ejecución, así que no se repitió ninguna ejecución. Dos arranques anteriores de la medición se detuvieron a mano porque se cambió el código (consulta el registro de cambios): el de las 19:39, antes de su primera ejecución, y el de las 19:43, tras cinco ejecuciones del benchmark. Nada de ellos está en esta sección |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `endurance` y `pages`, sobre el código que se publica, salvo la
columna nativa de «Guardar un expediente» y la comparación que hay bajo «Dos filas examinadas de
nuevo», que dicen cómo se midieron. Cada tabla, salvo la de la fase `pause`, con 15 arranques por
fila, y la de las 24 páginas, con una ejecución por versión, da el valor más bajo y el más alto de
tres ejecuciones, en milisegundos salvo que una columna indique otra cosa. Las bibliotecas
preparadas se expulsaron de la caché de páginas antes de cada ejecución del benchmark y de
`endurance`. Las fases `written` y `long` no se ejecutaron para la 0.1.6: el estado de la caché de
páginas está en la sección de la 0.1.1, y la memoria a lo largo de 100,000 preparaciones, en la
sección de la 0.1.0.

### Peticiones en la 0.1.6

| Medición | Muestras por ejecución | Mediana 0.1.5 | p95 0.1.5 | Mediana 0.1.6 | p95 0.1.6 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.788 a 6.929 | 7.527 a 8.521 | 7.244 a 7.394 | 10.119 a 10.764 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.870 a 36.194 | 50.800 a 52.333 | 34.694 a 42.349 | 52.793 a 56.168 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.183 a 0.200 | 0.223 a 0.251 | 0.185 a 0.198 | 0.231 a 0.251 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.429 a 6.535 | 9.234 a 9.963 | 6.372 a 6.613 | 7.447 a 8.932 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.038 a 8.232 | 11.190 a 12.150 | 8.034 a 8.221 | 10.916 a 11.388 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.255 a 10.388 | 10.927 a 16.214 | 10.274 a 10.416 | 15.485 a 15.627 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.291 a 36.837 | 44.062 a 46.018 | 36.646 a 37.181 | 43.787 a 49.558 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.532 a 25.897 | 27.691 a 34.233 | 25.204 a 25.606 | 27.435 a 34.948 |
| Petición `fib(27)`, interpretada | 30 | 33.498 a 34.496 | 35.551 a 52.767 | 32.705 a 33.863 | 34.954 a 35.812 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.520 a 0.554 | 0.526 a 0.555 | 0.519 a 0.539 | 0.528 a 0.543 |
| Petición detenida por el límite de pasos | 10 | 517.698 a 529.204 | 531.618 a 545.230 | 501.927 a 519.015 | 526.720 a 543.577 |

Qué dicen las cifras:

- **Una petición tras una edición tarda lo mismo que en la 0.1.5:** de 6.37 a 6.61 ms frente a 6.43 a
  6.54 ms para el programa de 7 líneas, de 36.65 a 37.18 ms frente a 36.29 a 36.84 ms para 196
  líneas, y de 25.20 a 25.61 ms frente a 25.53 a 25.90 ms para la página con un módulo. Los rangos se
  solapan.
- **`fib(27)` y el límite de pasos tardan lo mismo que en la 0.1.5:** `fib(27)` tarda de 32.71 a
  33.86 ms frente a 33.50 a 34.50 ms, y el límite de pasos se alcanza tras 501.9 a 519.0 ms frente a
  517.7 a 529.2 ms. Los rangos se solapan. El benchmark indicó de 188.8 a 195.5 millones de pasos por
  segundo para la 0.1.6 y de 185.3 a 190.8 millones para la 0.1.5.
- **El arranque del proceso queda unos 0.46 ms más alto en el benchmark,** de 7.24 a 7.39 ms frente
  a 6.79 a 6.93 ms, en todas las ejecuciones. Una comparación posterior solo de los arranques no
  muestra ninguna diferencia (consulta más abajo).
- **La primera petición de un proceso recién iniciado** tiene la misma mediana más baja, 34.69 ms
  frente a 34.87 ms. Una ejecución de la 0.1.6 tuvo una mediana de 42.35 ms; sus 20 muestras fueron
  de 34.6 a 900.5 ms, como ocurre con la primera petición de un proceso recién iniciado en todas las
  versiones.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.5 | Más bajo y más alto 0.1.5 | Mediana 0.1.6 | Más bajo y más alto 0.1.6 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.6 | 34.4 a 898.1 | 34.5 | 33.7 a 52.3 |
| 0.2 segundos | 26.7 | 25.7 a 36.2 | 27.8 | 26.5 a 42.1 |
| 0.5 segundos | 27.3 | 26.4 a 38.5 | 27.5 | 26.2 a 33.8 |
| 1.0 segundos | 27.1 | 25.8 a 27.9 | 27.4 | 26.2 a 43.7 |

### Guardar un expediente

Tres filas nuevas del benchmark, sobre `examples/ablage` con sus dos archivos. Antes de cada muestra
de la primera fila, la prueba elimina la lista guardada, para que cada formulario guarde de nuevo su
expediente. La segunda fila envía otra vez el mismo expediente, que se encuentra en la lista y no
guarda nada. La tercera pide la lista. La 0.1.5 no puede guardar, así que el benchmark omite estas
filas para ella, y la columna nativa procede de un programa propio: el mismo `speicher.rs`, compilado
con `rustc -C opt-level=3` y llamado 300 veces por fila en una carpeta del mismo disco, tres
ejecuciones de las 21:00 a las 21:01, después de la medición. Llama a las funciones de `speicher.rs`
sin HTTP y no construye ninguna página.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto | Mediana nativa |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Formulario que guarda un expediente: bloqueo, archivo nuevo, `sync_all`, `rename`, `sync_all` de la carpeta | 300 | 43.913 a 55.485 | 66.403 a 67.111 | 78.138 a 78.344 | 79.481 a 122.846 | 67.057 a 67.092 |
| Formulario para un expediente que ya está guardado: bloqueo y lectura | 300 | 0.442 a 0.446 | 0.466 a 0.501 | 0.800 a 0.893 | 1.056 a 1.294 | 0.029 |
| Lista leída del almacén | 300 | 0.362 a 0.379 | 0.401 a 0.427 | 0.429 a 0.470 | 0.717 a 0.794 | 0.012 a 0.013 |

Qué dicen las cifras:

- **Guardar un expediente tarda lo que necesita el disco:** de 66.4 a 67.1 ms por HTTP, interpretado,
  frente a 67.1 ms para la misma función en Rust nativo, sin HTTP. Los dos `sync_all` esperan a un
  disco duro que gira. En un disco sin partes móviles la fila sería mucho más corta; eso no se midió.
- **Un formulario cuyo expediente ya está guardado** tarda de 0.47 a 0.50 ms, y la lista, de 0.40 a
  0.43 ms. Una petición de la página preparada más pequeña tarda de 0.19 a 0.20 ms en la tabla de más
  arriba, así que leer el almacén y construir la página tardan unos 0.2 a 0.3 ms de forma
  interpretada. El programa nativo necesita de 0.01 a 0.03 ms solo para las llamadas de
  `speicher.rs`.

### Páginas normales en la 0.1.6

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.5 | Pasos por petición, 0.1.6 | Mediana 0.1.5 | Mediana 0.1.6 | p95 0.1.6 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.141 a 0.167 | 0.157 a 0.172 | 0.188 a 0.238 | 0.03 a 0.04 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.248 a 0.263 | 0.209 a 0.256 | 0.273 a 0.347 | 0.33 a 0.34 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.316 a 0.361 | 0.324 a 0.358 | 0.509 a 0.541 | 0.50 a 0.52 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.370 a 0.418 | 0.376 a 0.384 | 0.436 a 0.634 | 1.29 a 1.31 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.363 a 0.395 | 0.369 a 0.372 | 0.406 a 0.625 | 1.54 a 1.57 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 a 0.492 | 0.459 a 0.503 | 0.570 a 0.745 | 1.75 a 1.89 |
| `system.rs` | 101 | 39,745 a 39,852 | 39,745 a 39,808 | 0.472 a 0.481 | 0.485 a 0.487 | 0.557 a 0.569 | 1.23 a 1.26 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.792 a 0.841 | 0.830 a 0.834 | 0.981 a 0.994 | 4.51 a 4.66 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.012 a 1.057 | 1.027 a 1.036 | 1.141 a 1.208 | 5.16 a 5.30 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.142 a 3.193 | 3.325 a 3.364 | 4.463 a 4.665 | 24.47 a 25.88 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.546 a 8.611 | 8.704 a 8.847 | 9.803 a 10.253 | 77.48 a 83.74 |

- **Ocho de los once programas responden tan rápido como en la 0.1.5.** Sus rangos se solapan, y
  cada uno de ellos ejecuta el mismo número de pasos que antes.
- **Tres programas son más lentos en todas las ejecuciones,** comparando los extremos de los rangos:
  `math.rs`, entre un 4.1 y un 7.1 por ciento, de 3.325 a 3.364 ms frente a 3.142 a 3.193 ms,
  `integers.rs`, entre un 1.1 y un 3.5 por ciento, de 8.704 a 8.847 ms frente a 8.546 a 8.611 ms, y
  `system.rs`, entre un 0.8 y un 3.2 por ciento, de 0.485 a 0.487 ms frente a 0.472 a 0.481 ms.
  Ninguno de ellos abre un archivo. `math.rs` e `integers.rs` ejecutan los mismos pasos que antes.
  `system.rs` llena un `HashMap` cuyos hashes parten de bytes aleatorios, así que su número de pasos
  cambia de una petición a otra en las dos versiones. `math.rs` se midió de nuevo; consulta más
  abajo.

### Dos filas examinadas de nuevo

Cuatro filas del benchmark quedaron más altas en todas las ejecuciones: el arranque del proceso,
`math.rs`, `integers.rs` y `system.rs`. Después de la medición, dos de ellas, `math.rs`, la mayor
diferencia de los tres programas, y el arranque, se midieron una vez más con un cliente pequeño en
Python (`tools/ab.py` en la carpeta de la sesión, no en el repositorio), con cuatro servidores
iniciados uno junto a otro y consultados por turnos, tres series seguidas, de las 20:58 a las 21:00,
con la carga media entre 0.4 y 1.0:

- la 0.1.5 tal como se instala desde crates.io con `cargo install`, que la compiló en esta máquina,
- el código fuente de la 0.1.5 (`e74bcb5`) compilado en un checkout con `cargo build --release`,
- la 0.1.6 tal como se midió más arriba,
- y un ensayo de la 0.1.6 con el código para los archivos sacado de la función del intérprete que
  atiende las llamadas de la biblioteca, a la que `math.rs` llama para cada función matemática.

Por serie, 2,000 peticiones de `math.rs` con `x=39` por servidor y 30 arranques por programa con
`doubled.rs` como un solo archivo, cada uno hasta que se imprime la dirección.

| Programa | Mediana de `math.rs`, tres series | Mediana del arranque, tres series |
| --- | ---: | ---: |
| 0.1.5 tal como se instala | 3.149 a 3.210 | 6.340 a 6.478 |
| 0.1.5, el mismo código fuente compilado en un checkout | 3.274 a 3.322 | 6.451 a 6.535 |
| 0.1.6 | 3.360 a 3.414 | 6.366 a 6.516 |
| 0.1.6 con el código para los archivos sacado fuera | 3.437 a 3.462 | 6.373 a 6.494 |

- **Aproximadamente la mitad de la diferencia de `math.rs` viene de la compilación, y la otra mitad,
  del código:** el mismo código fuente de la 0.1.5 compilado en un checkout es entre un 2.6 y un 4.0
  por ciento más lento que el programa instalado en cada serie, y la 0.1.6 queda entre un 1.5 y un
  4.3 por ciento por encima de esa compilación. Los dos rangos se solapan. El trabajo pendiente
  recoge desde la 0.1.1 que dos compilaciones de un mismo intérprete difieren entre un 1 y un 3 por
  ciento; aquí llega a un 4.0 por ciento.
- **Sacar fuera el código para los archivos lo hizo más lento,** en las tres series, así que el
  tamaño de esa función no es el motivo. El ensayo no se adoptó.
- **El arranque tarda lo mismo que en la 0.1.5** cuando los programas se inician uno junto a otro: de
  6.37 a 6.52 ms frente a 6.34 a 6.48 ms. Los 0.46 ms del benchmark no aparecieron aquí. Las dos
  mediciones difieren: el benchmark crea una carpeta y escribe el código fuente antes de cada
  arranque, establece las variables que establecen sus pruebas, e inicia cada programa 20 veces
  seguidas, cada una justo después de que el anterior se detuviera junto con su proceso de análisis.
  La diferencia en el benchmark no está explicada.

### La misma llamada por cuatro vías

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.5 son las de su sección, medidas el mismo día a las
17:21, tres horas antes.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.289 a 0.343 | 0.324 a 0.364 | 0.779 a 0.858 |
| API HTTP: run | `/small` | 8 | 2000 | 0.357 a 0.375 | 0.391 a 0.411 | 0.614 a 0.642 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.398 a 0.400 | 0.414 a 0.420 | 0.545 a 0.647 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.085 a 0.102 | 0.101 a 0.196 | 0.119 a 0.251 |
| Navegador: GET | `/large` | 196 | 2000 | 0.546 a 0.548 | 0.571 a 0.586 | 1.143 a 1.294 |
| API HTTP: run | `/large` | 196 | 2000 | 0.580 a 0.581 | 0.609 a 0.618 | 1.194 a 1.375 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.608 a 0.610 | 0.633 a 0.639 | 1.107 a 1.341 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.285 a 0.290 | 0.295 a 0.536 | 0.651 a 0.819 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.024 a 7.099 | 7.680 a 7.978 | 10.372 a 10.723 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.403 a 7.438 | 8.170 a 8.792 | 11.203 a 11.805 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.471 a 7.480 | 8.329 a 8.617 | 32.258 a 52.983 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.683 a 6.848 | 8.297 a 9.556 | 13.621 a 23.558 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 36.966 a 37.533 | 45.044 a 51.834 | 55.171 a 58.143 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.430 a 37.723 | 44.240 a 51.249 | 53.369 a 57.219 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.556 a 37.960 | 48.657 a 50.882 | 55.975 a 59.147 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.609 a 37.120 | 43.746 a 48.803 | 54.784 a 57.396 |

- **La primera petición tras un cambio tarda lo mismo que en la 0.1.5 por todas las vías.** Las
  medianas se solapan con las de la 0.1.5 por todas las vías y para las dos páginas, por ejemplo de
  7.02 a 7.10 ms frente a 7.04 a 7.14 ms tal como un navegador pide la página pequeña, y de 36.97 a
  37.53 ms frente a 37.29 a 37.62 ms para la grande.
- **Una llamada sin cambios de la página pequeña por las tres vías de la interfaz queda más baja que
  las cifras de la 0.1.5:** de 0.357 a 0.375 ms frente a 0.381 a 0.395 ms por la API HTTP, de 0.398 a
  0.400 ms frente a 0.403 a 0.414 ms por MCP sobre HTTP, y de 0.085 a 0.102 ms frente a 0.106 a
  0.108 ms por MCP sobre la entrada estándar. Se midieron con tres horas de diferencia, no por
  turnos.

### El primer arranque y el tamaño en la 0.1.6

| Medición | 0.1.5 | 0.1.6 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.47 a 14.53 s | 14.44 a 14.74 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,321,072 bytes en el checkout, 1,321,192 bytes una vez instalado | 1,338,992 bytes |
| `cargo build --release` desde un directorio target limpio | 6.37 s | 6.46 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 35.6 a 35.7 MiB | 33.8 a 33.9 MiB |
| Memoria residente del servidor después de ellas | 35.6 a 35.7 MiB | 33.8 a 33.9 MiB |

El primer arranque tarda lo mismo que antes, y la biblioteca preparada es la misma. El binario es un
1.4 por ciento más grande. A lo largo de las 2,000 preparaciones del benchmark, el servidor no creció
en ninguna de las dos versiones. En el benchmark, el servidor de la 0.1.6 ocupó de 1.7 a 1.9 MiB
menos que el de la 0.1.5, en todas las ejecuciones; en `endurance`, los dos ocuparon lo mismo. Esto
no se investigó. El tiempo de compilación de la 0.1.5 es el que se midió para su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada»
significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.
Las cifras de la 0.1.5 son las de su sección, medidas el mismo día de las 17:24 a las 17:51, tres
horas antes.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 79.660 a 82.142 | 88.279 a 98.064 | 104.151 a 106.984 | 917.468 a 945.028 |
| Preparación, un cliente, máquina en reposo | 300 | 33.951 a 34.413 | 36.399 a 36.627 | 45.470 a 46.942 | 51.248 a 62.753 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 30.675 a 30.936 | 36.163 a 36.218 | 43.242 a 43.925 | 52.692 a 55.007 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 55.298 a 62.847 | 103.820 a 104.499 | 114.820 a 116.015 | 122.017 a 130.709 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 52.688 a 60.481 | 102.656 a 103.409 | 115.111 a 116.840 | 129.839 a 133.812 |

- **Las preparaciones en una máquina en reposo tardan lo mismo que en la 0.1.5:** de 36.4 a 36.6 ms
  con un cliente frente a 36.3 a 36.6 ms, y 36.2 ms con cuatro clientes frente a 36.1 a 36.2 ms.
- **En una máquina ocupada, un cliente queda de 0.7 a 2.4 ms más alto,** de 103.8 a 104.5 ms frente a
  102.1 a 103.1 ms, comparando los extremos de los rangos. Con cuatro clientes, los rangos se
  solapan: de 102.7 a 103.4 ms frente a 102.2 a 102.9 ms. Las dos versiones se midieron con tres
  horas de diferencia, con 32 bucles sin fin en la máquina, y esto no se investigó más.
- **Un proceso de análisis recién iniciado necesita de 88 a 98 ms para su primera preparación de este
  programa,** frente a 84 a 98 ms.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.6

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.8 a 27.9 | 1 | 30.4 a 30.5 | 58.2 a 58.3 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.8 a 99.1 | 130.5 a 130.8 | 37.5 a 37.7 |
| 1,001 | 1 | 32.3 | 1 | 120.3 a 120.8 | 152.6 a 153.0 | 59.3 a 59.7 |
| 3,001 | 1 | 32.6 | 1 | 120.5 a 120.8 | 153.1 a 153.3 | 59.7 a 60.0 |
| 5,001 | 1 | 32.6 | 1 | 120.5 a 121.0 | 153.1 a 153.5 | 59.7 a 60.2 |
| 4 | 4 | 42.8 a 43.0 | 4 | 98.7 a 99.2 | 438.1 a 438.8 | 139.7 a 140.0 |
| 4,004 | 4 | 45.2 a 45.3 | 4 | 111.8 a 139.0 | 536.3 a 572.9 | 236.5 a 272.9 |
| 12,004 | 4 | 45.3 a 45.4 | 4 | 121.1 a 139.6 | 568.2 a 578.8 | 268.2 a 278.6 |
| 20,004 | 4 | 45.3 a 46.0 | 4 | 121.5 a 139.8 | 568.8 a 587.4 | 268.8 a 287.1 |

- **El servidor ocupa la misma memoria que en la 0.1.5:** 32.6 MiB tras 5,001 preparaciones con un
  cliente, frente a 32.6 a 32.7 MiB, y de 45.2 a 46.0 MiB con cuatro clientes, frente a 45.1 a
  45.5 MiB.
- **Todos los procesos juntos con cuatro clientes ocupan de 536 a 593 MiB, frente a 527 a 598 MiB,**
  en todas las lecturas a partir de las 4,004 preparaciones, también las de después de 8,004 y
  16,004, que la tabla deja fuera. En esas mismas lecturas, un solo proceso de análisis ocupó de 112
  a 140 MiB, frente a 107 a 140 MiB.

### Memoria con 24 páginas

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 20:47, justo
después de la medición `endurance`.

| Después de | 0.1.5, servidor | 0.1.6, servidor | 0.1.5, proceso de análisis | 0.1.6, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.5 MiB |
| 24 páginas, primera preparación de cada una | 76.0 MiB | 76.0 MiB | 119.7 MiB | 123.1 MiB |
| la primera edición de cada página | 82.4 MiB | 82.4 MiB | 132.6 MiB | 130.0 MiB |
| la segunda edición de cada página | 82.7 MiB | 82.7 MiB | 133.5 MiB | 130.3 MiB |

- **24 páginas ocupan en el servidor la misma memoria que en la 0.1.5.** El proceso de análisis fue
  3.4 MiB más grande tras la primera preparación de cada página y de 2.6 a 3.2 MiB más pequeño tras
  las ediciones. En la ejecución para la sección de la 0.1.5, la 0.1.5 compilada en el checkout
  tenía 124.8 MiB tras las primeras preparaciones, así que dos ejecuciones de la 0.1.5 difieren ahí
  en 5 MiB.

## 0.1.5

Medido el 2026-11-30 entre las 16:55 y las 17:51 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.4. La
0.1.5 permite que una página responda a un formulario (consulta [`CHANGELOG.md`](CHANGELOG.md)). Lo
que cambió en el camino de una petición que no es un formulario: el servidor lee el método antes de
elegir la página, el proceso de análisis busca un segundo punto de entrada `post` cuando prepara una
página, y el intérprete recibe el punto de entrada al que debe llamar en lugar de buscarlo en el
programa. Ninguna de las páginas medidas aquí tiene `pub fn post`, así que estas cifras muestran lo
que el cambio cuesta a las páginas que ya existían.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,321,072 bytes |
| Comparado con | `rusterpret` 0.1.4 tal como se instala desde crates.io, 1,291,176 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo, salvo una perturbación. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9, y repite una ejecución del benchmark en la que los demás procesos usaron mucho tiempo de procesador. A las 17:00, una comprobación de otra sesión en la misma máquina se ejecutó durante cerca de un minuto: se repitieron la primera ejecución del benchmark de la 0.1.5 y la segunda ejecución de la 0.1.4, y en la primera ejecución conservada de la 0.1.5 los demás procesos usaron 0.19 procesadores. En todas las demás ejecuciones, los demás procesos usaron de 0.04 a 0.09 procesadores |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `endurance` y `pages`, sobre el código que se publica, salvo la
comparación directa que hay bajo la primera tabla, que dice cómo se midió. Cada tabla, salvo la de la
fase `pause`, con 15 arranques por fila, y la de las 24 páginas, con una ejecución por versión, da el
valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una columna indique otra
cosa. Las bibliotecas preparadas se expulsaron de la caché de páginas antes de cada ejecución del
benchmark y de `endurance`. Las fases `written` y `long` no se ejecutaron para la 0.1.5: el estado de
la caché de páginas está en la sección de la 0.1.1, y la memoria a lo largo de 100,000
preparaciones, en la sección de la 0.1.0.

### Peticiones en la 0.1.5

| Medición | Muestras por ejecución | Mediana 0.1.4 | p95 0.1.4 | Mediana 0.1.5 | p95 0.1.5 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.627 a 6.718 | 7.619 a 10.982 | 6.663 a 7.174 | 8.848 a 11.072 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.822 a 36.073 | 51.711 a 52.613 | 34.977 a 36.702 | 48.356 a 52.414 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.141 a 0.182 | 0.171 a 0.222 | 0.165 a 0.203 | 0.206 a 0.260 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.333 a 6.553 | 7.271 a 9.852 | 6.341 a 6.537 | 7.165 a 9.387 |
| Petición tras una edición, programa de 59 líneas | 300 | 8.009 a 8.216 | 9.142 a 12.083 | 8.072 a 8.253 | 8.861 a 10.970 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.224 a 10.301 | 15.030 a 15.730 | 10.208 a 10.309 | 11.485 a 13.720 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 36.486 a 36.694 | 43.281 a 45.304 | 36.346 a 36.858 | 43.529 a 44.003 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 25.299 a 25.680 | 27.443 a 38.900 | 25.381 a 25.594 | 27.402 a 33.158 |
| Petición `fib(27)`, interpretada | 30 | 34.670 a 35.070 | 35.970 a 38.366 | 34.866 a 36.683 | 36.243 a 58.171 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.574 a 0.596 | 0.586 a 0.601 | 0.578 a 0.601 | 0.587 a 0.612 |
| Petición detenida por el límite de pasos | 10 | 525.530 a 531.504 | 537.357 a 548.200 | 530.292 a 555.426 | 536.948 a 569.071 |

Qué dicen las cifras:

- **Una petición tras una edición tarda lo mismo que en la 0.1.4:** de 6.34 a 6.54 ms frente a 6.33 a
  6.55 ms para el programa de 7 líneas, de 36.35 a 36.86 ms frente a 36.49 a 36.69 ms para 196
  líneas, y de 25.38 a 25.59 ms frente a 25.30 a 25.68 ms para la página con un módulo.
- **Una ejecución de la 0.1.5 fue más lenta en cada fila que solo calcula.** La segunda ejecución
  tardó 36.68 ms para `fib(27)` y 555.4 ms hasta el límite de pasos, y el benchmark indicó 174.2
  millones de pasos por segundo, mientras que las otras dos ejecuciones de la 0.1.5 indicaron 183.3 y
  182.9 millones, y las de la 0.1.4, de 182.0 a 184.3 millones. Los demás procesos usaron 0.04
  procesadores durante esa ejecución. Una comparación directa justo después de la serie, con ambos
  programas iniciados uno junto a otro y consultados por turnos, 40 rondas dos veces, dio el mismo
  `fib(27)` para los dos: medianas de 34.51 y 34.52 ms para la 0.1.5 frente a 34.62 y 34.40 ms para
  la 0.1.4. El intérprete no cambió en la 0.1.5, salvo por el punto de entrada que recibe. El trabajo
  pendiente de `CONTRIBUTING.md` recoge desde la 0.1.1 que las ejecuciones sueltas de una misma
  compilación difieren más que dos compilaciones entre sí.
- **Una petición sin cambios del programa de 7 líneas** tarda de 0.165 a 0.203 ms frente a 0.141 a
  0.182 ms. Los rangos se solapan. En la comparación directa, las medianas fueron 0.419 y 0.413 ms
  frente a 0.422 y 0.403 ms, medidas desde Python con una conexión nueva por petición.
- **La primera petición de un proceso recién iniciado** tarda de 34.98 a 36.70 ms frente a 34.82 a
  36.07 ms.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.4 | Más bajo y más alto 0.1.4 | Mediana 0.1.5 | Más bajo y más alto 0.1.5 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 35.1 | 33.3 a 1053.1 | 34.0 | 33.0 a 49.3 |
| 0.2 segundos | 26.6 | 25.2 a 30.4 | 26.3 | 25.3 a 40.3 |
| 0.5 segundos | 26.6 | 25.2 a 29.4 | 27.4 | 25.2 a 40.8 |
| 1.0 segundos | 26.6 | 25.3 a 42.5 | 26.6 | 25.0 a 41.4 |

### Páginas normales en la 0.1.5

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.4 | Pasos por petición, 0.1.5 | Mediana 0.1.4 | Mediana 0.1.5 | p95 0.1.5 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.158 a 0.177 | 0.140 a 0.164 | 0.158 a 0.224 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.228 a 0.248 | 0.210 a 0.255 | 0.265 a 0.335 | 0.32 a 0.34 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.314 a 0.329 | 0.324 a 0.330 | 0.467 a 0.538 | 0.50 a 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.369 a 0.378 | 0.373 a 0.402 | 0.416 a 0.614 | 1.27 a 1.37 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.366 a 0.368 | 0.346 a 0.373 | 0.423 a 0.609 | 1.62 a 1.64 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.448 a 0.452 | 0.444 a 0.458 | 0.483 a 0.677 | 1.82 a 1.93 |
| `system.rs` | 101 | 39,664 a 39,824 | 39,755 a 39,834 | 0.479 a 0.563 | 0.478 a 0.552 | 0.533 a 0.591 | 1.25 a 1.30 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.795 a 0.826 | 0.817 a 0.845 | 0.920 a 1.013 | 4.45 a 4.62 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.017 a 1.026 | 1.023 a 1.067 | 1.131 a 1.213 | 5.25 a 5.58 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.194 a 3.248 | 3.168 a 3.365 | 3.727 a 4.521 | 26.30 a 26.57 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.628 a 9.224 | 8.402 a 9.015 | 9.644 a 10.387 | 83.25 a 86.48 |

- **Los once programas responden tan rápido como en la 0.1.4.** Sus rangos se solapan, y cada
  programa ejecuta el mismo número de pasos, salvo `system.rs`, que llena un `HashMap` cuyos hashes
  parten de bytes aleatorios, así que su número de pasos cambia de una petición a otra en las dos
  versiones.

### La misma llamada por cuatro vías

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.4 son las de su sección, medidas el mismo día a las
13:06, unas cuatro horas antes.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.296 a 0.349 | 0.368 a 0.377 | 0.761 a 0.874 |
| API HTTP: run | `/small` | 8 | 2000 | 0.381 a 0.395 | 0.399 a 0.412 | 0.564 a 0.770 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.403 a 0.414 | 0.420 a 0.433 | 0.552 a 0.793 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.106 a 0.108 | 0.112 a 0.194 | 0.147 a 0.269 |
| Navegador: GET | `/large` | 196 | 2000 | 0.548 a 0.552 | 0.575 a 0.606 | 1.143 a 1.232 |
| API HTTP: run | `/large` | 196 | 2000 | 0.580 | 0.609 a 0.613 | 1.214 a 1.309 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.607 a 0.611 | 0.634 a 0.638 | 1.158 a 1.241 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.282 a 0.293 | 0.505 a 0.538 | 0.617 a 0.875 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.043 a 7.141 | 7.816 a 11.679 | 10.368 a 131.280 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.355 a 7.504 | 7.794 a 8.823 | 11.015 a 37.963 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.427 a 7.471 | 7.917 a 8.622 | 10.321 a 23.509 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.681 a 6.779 | 7.644 a 10.121 | 10.591 a 72.578 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.292 a 37.622 | 42.958 a 47.450 | 53.757 a 62.141 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.425 a 37.795 | 48.193 a 50.585 | 55.525 a 57.381 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.712 a 37.957 | 44.717 a 51.950 | 52.327 a 70.860 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.197 a 37.158 | 42.413 a 45.246 | 53.580 a 167.931 |

Qué dicen las cifras:

- **Un cambio de la página pequeña tarda lo mismo que en la 0.1.4** por todas las vías, por ejemplo
  de 7.04 a 7.14 ms frente a 7.00 a 7.06 ms tal como la pide un navegador.
- **Un cambio de la página grande queda de 0.2 a 0.5 ms más alto tal como la pide un navegador, por
  la API HTTP y por MCP sobre HTTP,** comparando los extremos de los rangos: de 37.29 a 37.62 ms
  frente a 37.09 a 37.17 ms tal como la pide un navegador, y de 37.71 a 37.96 ms frente a 37.38 a
  37.59 ms por MCP sobre HTTP. Por MCP sobre la entrada estándar, los rangos se solapan. El
  benchmark, que midió ambas versiones por turnos, no muestra ninguna diferencia para el mismo
  programa, de 36.35 a 36.86 ms frente a 36.49 a 36.69 ms.
- **Una llamada sin cambios de la página pequeña queda de 0.002 a 0.017 ms más alta por las tres vías
  de la interfaz,** comparando los extremos de los rangos: de 0.381 a 0.395 ms frente a 0.377 a
  0.378 ms por la API HTTP, de 0.403 a 0.414 ms frente a 0.401 a 0.403 ms por MCP sobre HTTP, y de
  0.106 a 0.108 ms frente a 0.089 a 0.106 ms por MCP sobre la entrada estándar. Tal como la pide un
  navegador, la página pequeña tarda de 0.296 a 0.349 ms frente a 0.291 a 0.351 ms, y la página
  grande queda como mucho a 0.004 ms de la 0.1.4 por todas las vías.

### El primer arranque y el tamaño en la 0.1.5

| Medición | 0.1.4 | 0.1.5 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.67 a 14.75 s | 14.53 a 14.75 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,291,024 bytes en el checkout, 1,291,176 bytes una vez instalado | 1,321,072 bytes |
| `cargo build --release` desde un directorio target limpio | 6.12 s | 6.37 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,551 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 33.8 a 35.6 MiB | 35.7 MiB |
| Memoria residente del servidor después de ellas | 33.8 a 35.6 MiB | 35.7 MiB |

El primer arranque tarda lo mismo que antes, y la biblioteca preparada es la misma. El binario es un
2 por ciento más grande. A lo largo de las 2,000 preparaciones del benchmark, el servidor no creció en
ninguna de las dos versiones. El tiempo de compilación de la 0.1.4 es el que se midió para su propia
sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada»
significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.
Las cifras de la 0.1.4 son las de su sección, medidas el mismo día a las 13:09, unas cuatro horas
antes.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 78.228 a 79.187 | 84.133 a 97.614 | 99.558 a 106.117 | 877.120 a 903.681 |
| Preparación, un cliente, máquina en reposo | 300 | 34.263 a 34.810 | 36.335 a 36.586 | 43.585 a 46.641 | 51.424 a 60.888 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 30.489 a 30.987 | 36.125 a 36.202 | 42.672 a 45.058 | 53.816 a 56.697 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 61.260 a 77.515 | 102.069 a 103.122 | 113.808 a 116.065 | 127.613 a 132.931 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 51.918 a 64.012 | 102.221 a 102.870 | 114.054 a 117.254 | 127.160 a 135.650 |

Qué dicen las cifras:

- **Las preparaciones tardan lo mismo que en la 0.1.4:** de 36.3 a 36.6 ms con un cliente frente a
  36.2 ms, de 36.1 a 36.2 ms con cuatro clientes, como antes, y de 102 a 103 ms en una máquina ocupada
  frente a 102 a 104 ms.
- **Un proceso de análisis recién iniciado necesita de 84 a 98 ms para su primera preparación de este
  programa,** frente a 85 a 94 ms.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.5

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.9 | 1 | 30.3 a 30.5 | 58.2 a 58.4 | 12.7 |
| 1 | 1 | 31.7 | 1 | 98.7 a 98.9 | 130.4 a 130.7 | 37.5 a 37.8 |
| 1,001 | 1 | 32.3 a 32.4 | 1 | 120.0 a 120.2 | 152.4 a 152.6 | 59.2 a 59.3 |
| 3,001 | 1 | 32.6 a 32.7 | 1 | 120.1 a 120.5 | 152.8 a 153.2 | 59.6 a 59.9 |
| 5,001 | 1 | 32.6 a 32.7 | 1 | 120.1 a 120.5 | 152.8 a 153.2 | 59.5 a 59.9 |
| 4 | 4 | 42.1 a 42.9 | 4 | 98.8 a 99.2 | 438.0 a 438.5 | 139.1 a 139.9 |
| 4,004 | 4 | 45.1 a 45.3 | 4 | 106.7 a 139.2 | 526.9 a 560.7 | 227.1 a 260.9 |
| 12,004 | 4 | 45.1 a 45.5 | 4 | 119.4 a 139.6 | 559.7 a 582.0 | 259.9 a 282.1 |
| 20,004 | 4 | 45.1 a 45.5 | 4 | 124.4 a 139.7 | 564.2 a 592.7 | 264.3 a 292.7 |

Qué dicen las cifras:

- **El servidor ocupa la misma memoria que en la 0.1.4:** de 32.6 a 32.7 MiB tras 5,001 preparaciones
  con un cliente, frente a 32.6 MiB, y de 45.1 a 45.5 MiB con cuatro clientes, frente a 45.2 a
  45.9 MiB.
- **Todos los procesos juntos con cuatro clientes ocupan de 527 a 598 MiB, frente a 517 a 574 MiB,**
  en todas las lecturas a partir de las 4,004 preparaciones, también las de después de 8,004 y
  16,004, que la tabla deja fuera. Los rangos se solapan, y la 0.1.5 llega 24 MiB más arriba. En esas
  mismas lecturas, un solo proceso de análisis ocupó de 107 a 140 MiB, frente a 112 a 140 MiB en la
  0.1.4: el máximo es el mismo, y en la 0.1.5 había más de los cuatro cerca de él en una misma lectura. Su código para una
  página sin formulario no cambió, salvo por la búsqueda de `post`.

### Memoria con 24 páginas

La fase `pages`, como en la sección de la 0.1.4, con una ejecución por versión, a las 17:51, justo
después de la medición `endurance`.

| Después de | 0.1.4, servidor | 0.1.5, servidor | 0.1.4, proceso de análisis | 0.1.5, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.5 MiB | 26.3 MiB |
| 24 páginas, primera preparación de cada una | 76.3 MiB | 76.0 MiB | 125.3 MiB | 124.8 MiB |
| la primera edición de cada página | 82.6 MiB | 82.4 MiB | 132.4 MiB | 132.3 MiB |
| la segunda edición de cada página | 82.9 MiB | 82.7 MiB | 133.1 MiB | 133.3 MiB |

- **24 páginas ocupan la misma memoria que en la 0.1.4,** en el servidor y en el proceso de análisis.
  El servidor de la 0.1.4 ocupó lo mismo que en la ejecución para su propia sección, con una
  diferencia de como mucho 0.1 MiB.

## 0.1.4

Medido el 2026-11-30 entre las 12:50 y las 13:39 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 a la 0.1.3. La
0.1.4 cambia el camino de una preparación (consulta [`CHANGELOG.md`](CHANGELOG.md)): el proceso de
análisis envía al servidor las funciones de biblioteca conservadas de una página una sola vez, y
después solo las que ha añadido, y una página va al proceso de análisis que conserva sus funciones
siempre que este esté libre. El intérprete busca una función en dos listas en lugar de en una.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,291,024 bytes |
| Comparado con | `rusterpret` 0.1.3 tal como se instala desde crates.io, 1,254,872 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Los demás procesos usaron de 0.02 a 0.03 procesadores durante las ejecuciones |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface`, `endurance` y `pages`, sobre el código que se publica, salvo la
comparación de la primera petición que hay bajo la primera tabla, que dice cómo se midió. Cada tabla,
salvo la de la fase `pause`, con 15 arranques por fila, y la de las 24 páginas, con una ejecución por
versión, da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una
columna indique otra cosa. Las bibliotecas preparadas se expulsaron de la caché de páginas antes de
cada ejecución del benchmark y de `endurance`. Las fases `written` y `long` no se ejecutaron para la
0.1.4: el estado de la caché de páginas está en la sección de la 0.1.1, y la memoria a lo largo de
100,000 preparaciones, en la sección de la 0.1.0.

### Peticiones en la 0.1.4

| Medición | Muestras por ejecución | Mediana 0.1.3 | p95 0.1.3 | Mediana 0.1.4 | p95 0.1.4 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.597 a 6.706 | 7.174 a 7.535 | 6.583 a 6.926 | 7.812 a 10.042 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.405 a 35.239 | 48.870 a 50.916 | 34.813 a 36.151 | 50.482 a 54.412 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.141 a 0.178 | 0.177 a 0.229 | 0.141 a 0.189 | 0.176 a 0.220 |
| Petición tras una edición, programa de 7 líneas | 300 | 10.042 a 10.171 | 11.168 a 11.474 | 6.334 a 6.566 | 7.323 a 9.229 |
| Petición tras una edición, programa de 59 líneas | 300 | 11.601 a 11.997 | 12.385 a 13.218 | 7.985 a 8.222 | 9.234 a 11.304 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.218 a 10.282 | 11.728 a 14.100 | 10.147 a 10.341 | 11.763 a 13.386 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 40.894 a 41.277 | 46.869 a 47.417 | 36.134 a 36.404 | 42.132 a 42.520 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 28.875 a 29.298 | 30.379 a 31.236 | 25.089 a 25.211 | 26.641 a 26.966 |
| Petición `fib(27)`, interpretada | 30 | 34.136 a 34.728 | 35.615 a 44.645 | 34.212 a 34.974 | 35.418 a 43.102 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.525 a 0.567 | 0.537 a 0.576 | 0.537 a 0.545 | 0.547 a 0.553 |
| Petición detenida por el límite de pasos | 10 | 509.138 a 528.476 | 529.812 a 560.361 | 524.708 a 526.547 | 537.160 a 553.659 |

Qué dicen las cifras:

- **Una petición tras una edición tarda de 3.4 a 5.2 ms menos:** de 6.33 a 6.57 ms frente a 10.04 a
  10.17 ms para el programa de 7 líneas, de 7.99 a 8.22 ms frente a 11.60 a 12.00 ms para 59 líneas,
  de 36.13 a 36.40 ms frente a 40.89 a 41.28 ms para 196 líneas, y de 25.09 a 25.21 ms frente a 28.88
  a 29.30 ms para la página con un módulo. Para la página más pequeña eso es un tercio menos. La
  sección de la 0.1.3 había medido unos 0.004 ms por cada función de biblioteca conservada que lleva
  una preparación, y 973 de ellas son 3.9 ms.
- **La respuesta con un diagnóstico tarda lo mismo que antes,** de 10.15 a 10.34 ms frente a 10.22 a
  10.28 ms. No envía ningún programa.
- **El intérprete es tan rápido como en la 0.1.3.** `fib(27)` tarda de 34.21 a 34.97 ms frente a
  34.14 a 34.73 ms, el benchmark indica de 182.5 a 186.8 millones de pasos por segundo frente a 183.9
  a 187.0 millones, y una petición que el límite de pasos detiene tarda de 524.7 a 526.5 ms frente a
  509.1 a 528.5 ms. Los rangos se solapan.
- **La primera petición de un proceso recién iniciado** tarda de 34.81 a 36.15 ms frente a 34.41 a
  35.24 ms en esta tabla. Su primera preparación envía todas las funciones conservadas, como antes.
  Una comparación directa posterior inició cada programa 100 veces por turnos, tres veces, con
  `examples/calculator.rs` y la petición enviada en cuanto se imprimía la dirección: las medianas
  fueron 34.19, 34.30 y 34.18 ms para la 0.1.4 frente a 34.30, 34.24 y 34.16 ms para la 0.1.3. No
  hay ninguna diferencia.
- **Una petición sin cambios del programa de 7 líneas** tarda de 0.141 a 0.189 ms frente a 0.141 a
  0.178 ms.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.3 | Más bajo y más alto 0.1.3 | Mediana 0.1.4 | Más bajo y más alto 0.1.4 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 34.8 | 33.3 a 833.3 | 35.5 | 34.0 a 52.1 |
| 0.2 segundos | 26.5 | 25.4 a 28.2 | 26.7 | 25.7 a 40.5 |
| 0.5 segundos | 26.9 | 26.0 a 41.8 | 26.8 | 26.1 a 27.7 |
| 1.0 segundos | 27.3 | 26.2 a 43.2 | 26.8 | 26.1 a 28.7 |

### Páginas normales en la 0.1.4

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.3 | Pasos por petición, 0.1.4 | Mediana 0.1.3 | Mediana 0.1.4 | p95 0.1.4 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 447 | 447 | 0.142 a 0.165 | 0.144 a 0.180 | 0.169 a 0.213 | 0.03 |
| `waiting.rs` | 49 | 4,980 | 4,980 | 0.208 a 0.229 | 0.213 a 0.261 | 0.257 a 0.319 | 0.32 a 0.34 |
| `examples/vorgaenge`, página y módulo | 101 | 9,957 | 9,957 | 0.304 a 0.316 | 0.301 a 0.318 | 0.337 a 0.530 | 0.49 a 0.51 |
| `abstractions.rs` | 196 | 25,672 | 25,672 | 0.375 a 0.383 | 0.372 a 0.421 | 0.450 a 0.627 | 1.25 a 1.32 |
| `shapes.rs` | 169 | 26,525 | 26,525 | 0.361 a 0.369 | 0.368 a 0.411 | 0.454 a 0.601 | 1.56 a 1.66 |
| `numbers.rs` | 72 | 35,693 | 35,693 | 0.449 a 0.511 | 0.451 a 0.523 | 0.514 a 0.564 | 1.78 a 1.87 |
| `system.rs` | 101 | 39,692 a 39,962 | 39,725 a 40,045 | 0.475 a 0.496 | 0.477 a 0.509 | 0.528 a 0.583 | 1.26 a 1.34 |
| `details.rs` | 212 | 83,337 | 83,337 | 0.813 a 0.822 | 0.798 a 0.849 | 0.905 a 0.982 | 4.53 a 4.69 |
| `collections.rs` | 127 | 130,905 | 130,905 | 1.020 a 1.028 | 1.024 a 1.049 | 1.149 a 1.191 | 5.09 a 5.48 |
| `math.rs` | 189 | 392,548 | 392,548 | 3.234 a 3.286 | 3.215 a 3.284 | 4.266 a 4.325 | 24.51 a 26.19 |
| `integers.rs` | 214 | 1,148,961 | 1,148,961 | 8.580 a 8.692 | 8.476 a 8.990 | 9.849 a 10.158 | 79.23 a 87.20 |

- **Los once programas responden tan rápido como en la 0.1.3.** Sus rangos se solapan, y cada
  programa ejecuta el mismo número de pasos, salvo `system.rs`, que llena un `HashMap` cuyos hashes
  parten de bytes aleatorios, así que su número de pasos cambia de una petición a otra en las dos
  versiones.

### La misma llamada por cuatro vías

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python. La fase mide
solo el programa nuevo. Las cifras de la 0.1.3 son las de su sección, medidas la noche anterior, tras
el mismo arranque de la máquina.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.291 a 0.351 | 0.364 a 0.394 | 0.730 a 0.928 |
| API HTTP: run | `/small` | 8 | 2000 | 0.377 a 0.378 | 0.393 a 0.395 | 0.531 a 0.576 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.401 a 0.403 | 0.417 a 0.421 | 0.558 a 0.648 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.089 a 0.106 | 0.095 a 0.113 | 0.127 a 0.176 |
| Navegador: GET | `/large` | 196 | 2000 | 0.549 a 0.551 | 0.575 a 0.584 | 1.037 a 1.232 |
| API HTTP: run | `/large` | 196 | 2000 | 0.577 a 0.578 | 0.602 a 0.611 | 1.133 a 1.177 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.608 a 0.609 | 0.633 a 0.637 | 1.092 a 1.215 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.279 a 0.292 | 0.291 a 0.538 | 0.455 a 0.656 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 7.002 a 7.055 | 7.586 a 8.468 | 10.313 a 21.189 |
| API HTTP: write y run | `/small` | 8 | 200 | 7.336 a 7.388 | 7.780 a 8.055 | 10.731 a 11.196 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 7.431 a 7.478 | 8.257 a 8.829 | 10.562 a 54.539 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 6.668 a 6.693 | 7.252 a 7.869 | 10.572 a 35.866 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 37.091 a 37.168 | 43.678 a 46.200 | 54.388 a 59.272 |
| API HTTP: write y run | `/large` | 196 | 200 | 37.211 a 37.574 | 45.026 a 50.365 | 51.474 a 54.849 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 37.380 a 37.586 | 48.057 a 49.165 | 51.682 a 58.481 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 36.456 a 37.022 | 42.107 a 44.128 | 48.312 a 57.870 |

Qué dicen las cifras:

- **Un cambio tarda de 3.0 a 5.4 ms menos, por todas las vías:** de 7.00 a 7.06 ms frente a 10.33 a
  10.71 ms para la página pequeña tal como la pide un navegador, y de 37.09 a 37.17 ms frente a 41.70
  a 41.98 ms para la grande. La diferencia más pequeña es la de la página pequeña por MCP sobre la
  entrada estándar, de 3.0 a 3.4 ms, y la mayor, la de la grande por esa misma vía, de hasta 5.4 ms.
- **Una llamada sin cambios tarda más o menos lo mismo que en la 0.1.3:** de 0.377 a 0.378 ms por la
  API HTTP para la página pequeña, como antes. Para la página grande, las medianas quedan de 0.002 a
  0.005 ms más altas por tres de las cuatro vías, por ejemplo de 0.577 a 0.578 ms frente a 0.574 a
  0.576 ms por la API HTTP, con mediciones de dos días distintos.

### El primer arranque y el tamaño en la 0.1.4

| Medición | 0.1.3 | 0.1.4 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.51 a 14.63 s | 14.16 a 14.66 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,254,856 bytes en el checkout, 1,254,872 bytes una vez instalado | 1,291,024 bytes |
| `cargo build --release` desde un directorio target limpio | 5.84 s | 6.12 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 787,733 bytes | 787,551 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 36.0 a 38.0 MiB | 33.9 a 35.7 MiB |
| Memoria residente del servidor después de ellas | 36.0 a 38.0 MiB | 33.9 a 35.7 MiB |

El primer arranque tarda lo mismo que antes. El binario es un 3 por ciento más grande, y la
compilación de la 0.1.3 es la que se midió para su propia sección. En el benchmark, el servidor ocupa
de 2.1 a 2.4 MiB menos, y a lo largo de las 2,000 preparaciones no creció en ninguna de las dos
versiones.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada»
significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.
Las cifras de la 0.1.3 son las de su sección.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 78.198 a 78.687 | 85.496 a 94.477 | 103.671 a 105.657 | 849.806 a 914.037 |
| Preparación, un cliente, máquina en reposo | 300 | 32.580 a 34.827 | 36.206 a 36.237 | 42.266 a 43.177 | 50.059 a 50.944 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 30.364 a 31.093 | 36.098 a 36.183 | 42.129 a 42.994 | 53.530 a 55.050 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 54.379 a 67.119 | 102.102 a 104.030 | 113.748 a 114.840 | 124.003 a 132.979 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 53.320 a 54.439 | 102.048 a 102.342 | 114.679 a 115.688 | 131.573 a 137.088 |

Qué dicen las cifras:

- **Las preparaciones tardan entre un 9 y un 14 por ciento menos que en la 0.1.3:** 36.2 ms con un
  cliente frente a 40.8 a 41.5 ms, de 36.1 a 36.2 ms con cuatro clientes frente a 41.8 a 42.0 ms, y
  de 102 a 104 ms en una máquina ocupada frente a 114 a 116 ms.
- **Un proceso de análisis recién iniciado necesita de 85 a 94 ms para su primera preparación de este
  programa,** frente a 87 a 97 ms.
- **La preparación más lenta en una máquina ocupada tardó 137 ms, y la más lenta de todas,
  0.91 segundos.** Esta última es la primera de una ejecución, cuando la biblioteca no está en la
  caché de páginas y se lee del disco.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.4

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 a 27.8 | 1 | 30.5 | 58.2 a 58.3 | 12.7 |
| 1 | 1 | 31.6 a 31.7 | 1 | 98.7 a 98.8 | 130.4 a 130.5 | 37.4 a 37.5 |
| 1,001 | 1 | 32.2 a 32.3 | 1 | 120.0 a 120.9 | 152.3 a 153.2 | 59.0 a 59.9 |
| 3,001 | 1 | 32.6 | 1 | 120.1 a 121.0 | 152.7 a 153.6 | 59.3 a 60.2 |
| 5,001 | 1 | 32.6 | 1 | 120.1 a 121.0 | 152.7 a 153.6 | 59.4 a 60.2 |
| 4 | 4 | 42.8 a 42.9 | 4 | 98.4 a 99.0 | 437.7 a 438.7 | 139.1 a 139.9 |
| 4,004 | 4 | 45.2 a 45.3 | 4 | 112.4 a 137.8 | 516.5 a 544.0 | 216.4 a 244.3 |
| 12,004 | 4 | 45.2 a 45.9 | 4 | 112.6 a 135.6 | 535.6 a 554.0 | 235.5 a 253.8 |
| 20,004 | 4 | 45.2 a 45.9 | 4 | 116.0 a 139.2 | 544.9 a 563.4 | 245.1 a 263.1 |

Qué dicen las cifras:

- **Antes de la primera petición, el servidor y su proceso de análisis ocupan juntos 58 MiB,** como
  en la 0.1.3.
- **Con un cliente, el servidor ocupa 32.6 MiB tras 5,001 preparaciones, frente a 36.0 MiB,** y el
  proceso de análisis de 120 a 121 MiB frente a 121 a 124 MiB.
- **Con cuatro clientes, el servidor ocupa de 45 a 46 MiB, frente a 51 a 57 MiB en la 0.1.3,** y
  todos los procesos juntos de 517 a 574 MiB frente a 616 a 674 MiB. Como en la sección de la 0.1.3,
  estos rangos abarcan todas las lecturas a partir de las 4,004 preparaciones, también las de después
  de 8,004 y 16,004, que la tabla deja fuera. El servidor ya no vuelve a leer en cada preparación las
  funciones conservadas de una página.

### Memoria con 24 páginas

La fase `pages`, como en la sección de la 0.1.0: una carpeta de 24 páginas construidas a partir de
nueve de los programas de prueba, cada página pedida una vez y después editada dos veces, con la
memoria anónima del proceso de análisis y del servidor después de cada página. Una ejecución por
versión, a las 13:38.

| Después de | 0.1.3, servidor | 0.1.4, servidor | 0.1.3, proceso de análisis | 0.1.4, proceso de análisis |
| --- | ---: | ---: | ---: | ---: |
| la primera página | 7.1 MiB | 7.1 MiB | 26.8 MiB | 26.8 MiB |
| 24 páginas, primera preparación de cada una | 76.2 MiB | 76.3 MiB | 125.7 MiB | 114.7 MiB |
| la primera edición de cada página | 84.0 MiB | 82.6 MiB | 132.9 MiB | 133.7 MiB |
| la segunda edición de cada página | 85.5 MiB | 82.9 MiB | 133.6 MiB | 134.4 MiB |

- **24 páginas ocupan en el servidor la misma memoria que antes,** unos 3 MiB por cada una. La
  primera preparación de cada página sigue enviando todas las funciones conservadas, y el servidor
  guarda una copia de ellas por cada página, porque el proceso de análisis mantiene separadas las
  funciones de cada página. Las ediciones posteriores añaden menos: 6.6 MiB a lo largo de dos
  ediciones de cada página, frente a 9.3 MiB.
- **Compartir una sola copia entre las páginas de un proceso de análisis** reduciría los 3 MiB por
  página. Está en el trabajo pendiente.

## 0.1.3

Medido el 2026-11-29 entre las 20:04 y las 20:59 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1 y la 0.1.2. La
0.1.3 corrige el intérprete (consulta [`CHANGELOG.md`](CHANGELOG.md)). Lo que cambió en el camino de
una petición: antes de `run`, el intérprete llama a lo que el runtime de la biblioteca llama para
anotar el hilo principal, y después de `run`, a su limpieza, en total 439 pasos. Una función se llama
con su marco alineado para sus propios valores, y una llamada a través de un puntero compara el
número de sus argumentos. Lo que cambió en la preparación de una página: cada llamada directa se
compara con la función a la que llama, y se conservan 973 funciones de biblioteca traducidas en lugar
de 924, porque las funciones que se ejecutan alrededor de una página están entre ellas.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,254,856 bytes |
| Comparado con | `rusterpret` 0.1.2 tal como se instala desde crates.io, 1,213,952 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Los demás procesos usaron de 0.02 a 0.05 procesadores durante las ejecuciones |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface` y `endurance`, sobre el código que se publica, salvo la única
comparación de funciones de biblioteca conservadas que hay bajo la primera tabla, que dice cómo se
midió, y la primera serie del final. Cada tabla da el valor más bajo y el más alto de tres
ejecuciones, en milisegundos salvo que una columna indique otra cosa. Las bibliotecas preparadas se
expulsaron de la caché de páginas antes de cada ejecución del benchmark y de `endurance`. Las fases
`written`, `pages` y `long` no se ejecutaron para la 0.1.3: el estado de la caché de páginas está en
la sección de la 0.1.1, y la memoria con 24 páginas y a lo largo de 100,000 preparaciones, en la
sección de la 0.1.0.

### Peticiones en la 0.1.3

| Medición | Muestras por ejecución | Mediana 0.1.2 | p95 0.1.2 | Mediana 0.1.3 | p95 0.1.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.599 a 6.740 | 7.265 a 7.744 | 6.589 a 6.656 | 7.124 a 10.048 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 33.520 a 34.345 | 49.916 a 50.994 | 34.589 a 34.883 | 51.127 a 51.900 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.144 a 0.161 | 0.185 a 0.212 | 0.155 a 0.177 | 0.187 a 0.228 |
| Petición tras una edición, programa de 7 líneas | 300 | 9.681 a 9.886 | 10.325 a 17.139 | 9.975 a 10.071 | 10.898 a 11.370 |
| Petición tras una edición, programa de 59 líneas | 300 | 11.317 a 11.620 | 12.517 a 19.381 | 11.708 a 11.991 | 12.633 a 13.255 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.249 a 10.332 | 14.295 a 17.875 | 10.288 a 10.387 | 11.726 a 15.085 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 40.398 a 40.799 | 45.177 a 47.377 | 41.153 a 41.209 | 46.390 a 47.120 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 28.528 a 28.762 | 30.205 a 30.719 | 29.049 a 29.600 | 30.460 a 31.862 |
| Petición `fib(27)`, interpretada | 30 | 33.358 a 33.444 | 34.673 a 48.406 | 33.186 a 33.834 | 35.062 a 41.851 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.524 a 0.565 | 0.544 a 0.578 | 0.501 a 0.571 | 0.512 a 0.578 |
| Petición detenida por el límite de pasos | 10 | 511.849 a 515.973 | 520.269 a 532.361 | 519.938 a 525.301 | 525.236 a 539.782 |

Qué dicen las cifras:

- **El intérprete es tan rápido como en la 0.1.2.** `fib(27)` tarda de 33.19 a 33.83 ms frente a
  33.36 a 33.44 ms, y el benchmark indica de 188.7 a 192.6 millones de pasos por segundo para la
  0.1.3 y de 191.0 a 191.4 millones para la 0.1.2.
- **Una petición tras una edición tarda de 0.1 a 1.1 ms más:** de 9.98 a 10.07 ms frente a 9.68 a
  9.89 ms para el programa de 7 líneas, de 11.71 a 11.99 ms frente a 11.32 a 11.62 ms para 59 líneas,
  de 41.15 a 41.21 ms frente a 40.40 a 40.80 ms para 196 líneas, y de 29.05 a 29.60 ms frente a 28.53
  a 28.76 ms para la página con un módulo. Solo la respuesta con un diagnóstico tarda lo mismo que
  antes, de 10.29 a 10.39 ms frente a 10.25 a 10.33 ms.
- **La causa es el número de funciones de biblioteca conservadas.** Una página preparada lleva todas
  ellas del proceso de análisis al servidor, en cada preparación, y la 0.1.3 conserva 973 desde el
  principio donde la 0.1.2 conservaba 924: las funciones que se ejecutan alrededor de una página son
  49 más. El archivo que las contiene en la carpeta de caché tiene 787,733 bytes frente a 716,455.
  Una comparación directa después de la serie lo confirmó: un cliente pequeño editó el programa de
  7 líneas como única página de un servidor 300 veces por valor, tres valores seguidos, dos veces por
  versión, con los archivos de la biblioteca leídos antes de principio a fin. Después la página se
  reemplazó una vez por el programa de 196 líneas, lo que hace que el proceso de análisis conserve
  242 funciones más, y se editó de nuevo el programa de 7 líneas. En la 0.1.2 una preparación tardó
  de 8.8 a 9.2 ms antes y de 9.8 a 10.0 ms después, y en la 0.1.3, de 8.9 a 9.5 ms antes y de 10.1 a
  10.6 ms después. Eso son de 0.7 a 1.2 ms para 242 funciones en ambas versiones, unos 0.004 ms por
  cada una, y 0.2 ms para las 49 que añade la 0.1.3. Eso explica lo que tardan de más las páginas
  pequeñas. El programa de 196 líneas y la página con un módulo tardan de 0.3 a 1.1 ms más, y para lo
  que pasa de 0.2 ms no se aisló ninguna causa. Enviar las funciones conservadas una vez en lugar de
  cada vez es ahora el primer punto del trabajo pendiente.
- **La primera petición de un proceso recién iniciado tarda de 0.2 a 1.4 ms más,** de 34.59 a
  34.88 ms frente a 33.52 a 34.35 ms, por el mismo motivo.
- **Una petición que el límite de pasos detiene tarda de 520 a 525 ms frente a 512 a 516 ms.** Eso es
  entre un 1 y un 3 por ciento más para los mismos 100,000,000 de pasos, donde `fib(27)` no muestra
  ninguna diferencia. La causa no se aisló.
- **Una petición sin cambios del programa de 7 líneas** tarda de 0.155 a 0.177 ms frente a 0.144 a
  0.161 ms. Los rangos se solapan. La tabla de las cuatro vías, más abajo, mide lo mismo con menos
  dispersión.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.2 | Más bajo y más alto 0.1.2 | Mediana 0.1.3 | Más bajo y más alto 0.1.3 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 33.8 | 33.0 a 943.7 | 34.6 | 33.6 a 46.6 |
| 0.2 segundos | 26.2 | 24.4 a 39.6 | 26.0 | 25.3 a 28.5 |
| 0.5 segundos | 26.6 | 25.6 a 40.7 | 27.8 | 26.0 a 43.0 |
| 1.0 segundos | 26.3 | 25.4 a 41.7 | 27.0 | 25.0 a 42.2 |

- **Tras una pausa, la primera petición tarda de 26.0 a 27.8 ms frente a 26.2 a 26.6 ms,** entre
  0.2 ms menos y 1.2 ms más.

### Páginas normales en la 0.1.3

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.2 | Pasos por petición, 0.1.3 | Mediana 0.1.2 | Mediana 0.1.3 | p95 0.1.3 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 8 | 447 | 0.136 a 0.140 | 0.149 a 0.191 | 0.185 a 0.228 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,980 | 0.222 a 0.245 | 0.213 a 0.223 | 0.317 a 0.329 | 0.32 a 0.34 |
| `examples/vorgaenge`, página y módulo | 101 | 9,518 | 9,957 | 0.308 a 0.322 | 0.303 a 0.322 | 0.354 a 0.458 | 0.50 a 0.52 |
| `abstractions.rs` | 196 | 25,233 | 25,672 | 0.359 a 0.408 | 0.372 a 0.377 | 0.612 a 0.621 | 1.31 a 1.38 |
| `shapes.rs` | 169 | 26,086 | 26,525 | 0.359 a 0.392 | 0.348 a 0.395 | 0.400 a 0.562 | 1.66 a 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,693 | 0.433 a 0.480 | 0.480 a 0.488 | 0.527 a 0.593 | 1.80 a 1.91 |
| `system.rs` | 101 | 39,225 a 39,332 | 39,743 a 39,862 | 0.466 a 0.483 | 0.479 a 0.481 | 0.514 a 0.522 | 1.24 a 1.30 |
| `details.rs` | 212 | 82,898 | 83,337 | 0.787 a 0.800 | 0.782 a 0.842 | 0.868 a 0.986 | 4.28 a 4.55 |
| `collections.rs` | 127 | 130,466 | 130,905 | 0.997 a 1.040 | 1.011 a 1.022 | 1.065 a 1.170 | 5.13 a 5.57 |
| `math.rs` | 189 | 392,109 | 392,548 | 3.243 a 3.263 | 3.241 a 3.255 | 3.440 a 4.281 | 25.80 a 26.07 |
| `integers.rs` | 214 | 1,148,522 | 1,148,961 | 8.464 a 8.515 | 8.463 a 8.587 | 9.511 a 9.966 | 77.69 a 88.63 |

Qué dicen las cifras:

- **Todos los programas ejecutan 439 pasos más,** los pasos de la biblioteca antes y después de
  `run`. Para la página más pequeña eso son 447 pasos en lugar de 8.
- **La página más pequeña tarda de 0.149 a 0.191 ms frente a 0.136 a 0.140 ms.** Sus tres ejecuciones
  dieron 0.149, 0.191 y 0.178 ms. La tabla siguiente da el precio de los 439 pasos con menos
  dispersión.
- **Diez de los once programas responden tan rápido como en la 0.1.2.** Sus rangos se solapan, o se
  tocan como los de `numbers.rs`.

### La misma llamada por cuatro vías

La fase `interface`, como en la sección de la 0.1.2: un servidor con `--api` y otro con
`rusterpret mcp` sobre una carpeta de dos páginas, `examples/calculator.rs` con 8 líneas y
`abstractions.rs` con 196 líneas, consultados por cuatro vías por un cliente en Python.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.298 a 0.350 | 0.365 a 0.402 | 0.649 a 0.915 |
| API HTTP: run | `/small` | 8 | 2000 | 0.377 a 0.378 | 0.392 a 0.395 | 0.646 a 0.746 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.403 a 0.404 | 0.425 a 0.436 | 0.575 a 0.658 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.090 a 0.109 | 0.096 a 0.228 | 0.133 a 0.274 |
| Navegador: GET | `/large` | 196 | 2000 | 0.546 a 0.548 | 0.591 a 0.596 | 0.945 a 1.152 |
| API HTTP: run | `/large` | 196 | 2000 | 0.574 a 0.576 | 0.596 a 0.598 | 1.173 a 1.217 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.603 a 0.606 | 0.628 a 0.634 | 1.066 a 1.457 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.279 a 0.293 | 0.300 a 0.547 | 0.374 a 0.639 |

La primera petición tras un cambio:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 10.326 a 10.708 | 11.998 a 12.478 | 14.363 a 20.668 |
| API HTTP: write y run | `/small` | 8 | 200 | 10.659 a 10.783 | 12.026 a 13.408 | 23.635 a 26.055 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 10.654 a 10.708 | 11.752 a 12.791 | 14.751 a 16.103 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 9.691 a 10.052 | 11.706 a 12.649 | 24.510 a 40.040 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 41.703 a 41.979 | 48.130 a 50.249 | 55.241 a 59.428 |
| API HTTP: write y run | `/large` | 196 | 200 | 41.830 a 42.117 | 53.665 a 54.784 | 58.252 a 65.006 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 41.776 a 41.931 | 48.416 a 54.497 | 57.762 a 64.813 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 40.736 a 41.818 | 44.452 a 46.685 | 53.456 a 58.950 |

Qué dicen las cifras:

- **Una llamada sin cambios tarda de 0.006 a 0.021 ms más que en la 0.1.2, por todas las vías.** Por
  la API HTTP, la página pequeña tarda de 0.377 a 0.378 ms frente a 0.370 a 0.371 ms y la grande de
  0.574 a 0.576 ms frente a 0.558 a 0.562 ms. Por MCP sobre la entrada estándar, donde no se abre
  ninguna conexión, la página pequeña tarda de 0.090 a 0.109 ms frente a 0.084 a 0.102 ms. Ese es el
  precio del inicio y del final del runtime alrededor de cada página, un 2 por ciento de una llamada
  sobre HTTP y un 7 por ciento de una llamada sobre la entrada estándar.
- **Un cambio tarda hasta 0.8 ms más por siete de las ocho vías,** como en el benchmark: de 10.33 a
  10.71 ms frente a 10.19 a 10.25 ms para la página pequeña tal como la pide un navegador, y de 41.70
  a 41.98 ms frente a 41.02 a 41.18 ms para la grande. La octava, la página grande por MCP sobre la
  entrada estándar, salió de 0.5 a 0.6 ms más rápida, de 40.74 a 41.82 ms frente a 41.32 a 42.32 ms.

### El primer arranque y el tamaño en la 0.1.3

| Medición | 0.1.2 | 0.1.3 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.54 a 14.78 s | 13.70 a 14.55 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 1,213,016 bytes en el checkout, 1,213,952 bytes una vez instalado | 1,254,856 bytes |
| `cargo build --release` desde un directorio target limpio | 5.59 s | 5.84 s |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | 716,455 bytes | 787,733 bytes |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 35.0 a 36.7 MiB | 37.1 a 37.9 MiB |
| Memoria residente del servidor después de ellas | 35.1 a 36.8 MiB | 36.8 a 37.9 MiB |

El primer arranque tarda lo mismo que antes, y la biblioteca preparada es la misma. El binario es un
3 por ciento más grande. En el benchmark, el servidor ocupa de 0.4 a 2.9 MiB más antes de las 2,000
preparaciones, y a lo largo de ellas no creció: 0.00, -0.18 y -0.17 KiB por preparación en las tres
ejecuciones, frente a 0.05 a 0.06 KiB en la 0.1.2. El tiempo de compilación de la 0.1.2 es el que se
midió para su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada»
significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 77.103 a 79.250 | 86.863 a 97.490 | 102.483 a 103.660 | 900.037 a 904.282 |
| Preparación, un cliente, máquina en reposo | 300 | 38.445 a 38.994 | 40.845 a 41.540 | 45.941 a 48.175 | 55.341 a 67.197 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 35.337 a 35.758 | 41.818 a 42.002 | 49.718 a 51.504 | 64.212 a 69.248 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 67.838 a 78.571 | 114.367 a 116.118 | 136.716 a 141.756 | 146.430 a 157.942 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 56.908 a 66.795 | 114.034 a 115.048 | 139.234 a 140.377 | 153.844 a 160.994 |

Qué dicen las cifras:

- **Las preparaciones tardan hasta un 2 por ciento más que en la 0.1.2:** de 40.8 a 41.5 ms con un
  cliente frente a 40.8 a 41.2 ms, de 41.8 a 42.0 ms con cuatro clientes frente a 41.3 a 41.6 ms, y
  de 114 a 116 ms en una máquina ocupada frente a 112 a 114 ms.
- **Un proceso de análisis recién iniciado necesita de 87 a 97 ms para su primera preparación de este
  programa,** frente a 86 a 94 ms.
- **La preparación más lenta en una máquina ocupada tardó 161 ms, y la más lenta de todas,
  0.90 segundos.** Esta última es la primera de una ejecución, cuando la biblioteca no está en la
  caché de páginas y se lee del disco.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.3

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 | 1 | 30.4 a 30.5 | 58.1 a 58.2 | 12.7 |
| 1 | 1 | 31.6 a 31.7 | 1 | 98.9 | 130.6 | 37.5 a 37.7 |
| 1,001 | 1 | 35.6 a 35.7 | 1 | 123.2 a 124.1 | 158.8 a 159.7 | 65.5 a 66.4 |
| 3,001 | 1 | 36.0 | 1 | 123.0 a 124.2 | 159.0 a 160.2 | 65.6 a 66.8 |
| 5,001 | 1 | 36.0 | 1 | 120.7 a 124.2 | 156.7 a 160.2 | 63.3 a 66.9 |
| 4 | 4 | 42.2 a 42.3 | 4 | 98.6 a 99.1 | 437.1 a 437.7 | 138.6 a 138.9 |
| 4,004 | 4 | 53.4 a 57.1 | 4 | 132.4 a 155.2 | 621.4 a 647.3 | 321.7 a 347.4 |
| 12,004 | 4 | 52.7 a 54.5 | 4 | 132.4 a 155.9 | 623.1 a 648.8 | 323.4 a 348.8 |
| 20,004 | 4 | 55.0 a 56.4 | 4 | 132.4 a 155.9 | 635.4 a 672.3 | 335.3 a 372.3 |

Qué dicen las cifras:

- **Antes de la primera petición, el servidor y su proceso de análisis ocupan juntos 58 MiB,** como
  en la 0.1.2.
- **Con un cliente, el servidor es 0.7 MiB más grande,** de 35.6 a 36.0 MiB frente a 34.9 a 35.3 MiB,
  y el proceso de análisis tiene de 120 a 124 MiB como antes.
- **Con cuatro clientes, el servidor ocupa de 51 a 57 MiB,** frente a 45 a 56 MiB en la 0.1.2, y
  todos los procesos juntos de 616 a 674 MiB frente a 574 a 653 MiB. Ambos rangos se solapan con los
  de la 0.1.2 y llegan 1 y 22 MiB más arriba. Una página preparada es más grande en las 49 funciones,
  y el servidor guarda una por página.
- **No se midió para la 0.1.3:** la memoria a lo largo de 100,000 preparaciones y con 24 páginas.

### Una primera serie, y lo que mostró

El benchmark ya se había ejecutado una vez, entre las 16:52 y las 17:04 del mismo día, sobre el
código tal como estaba entonces, con las llamadas del runtime alrededor de una página y sin las
correcciones posteriores. Mostró pronto los dos costes de esta versión: la más baja de 5,000
peticiones sin cambios tardó de 0.132 a 0.135 ms frente a 0.127 a 0.128 ms, y una petición tras una
edición del programa de 7 líneas, de 9.99 a 10.04 ms frente a 9.76 a 9.78 ms. Después de ella, el
proceso de análisis se cambió para que busque las funciones de alrededor de una página una sola vez
en lugar de en cada preparación. La serie de arriba muestra que eso no eliminó el segundo coste, y la
comparación que hay bajo la primera tabla muestra dónde está.

## 0.1.2

Medido el 2026-11-29 entre las 13:20 y las 14:09 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.1. La 0.1.2 añade
la interfaz para programas, un servidor MCP y una API HTTP (consulta
[`CHANGELOG.md`](CHANGELOG.md)). El intérprete y la preparación de una página son los de la 0.1.1. Lo
que cambió en el camino de una petición: el servidor conserva las últimas 2,000 líneas de su log, y
lee una petición en dos pasos, la cabecera y, para la interfaz, el cuerpo.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 1,213,016 bytes |
| Comparado con | `rusterpret` 0.1.1 tal como se instala desde crates.io, 934,376 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Leída un momento después, cuando las bibliotecas ya se habían expulsado de la caché de páginas, fue de 0.70 a 0.87 al inicio de las seis ejecuciones de la comparación. Los demás procesos usaron de 0.03 a 0.06 procesadores durante estas ejecuciones y de 0.02 a 0.03 procesadores durante las demás |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `interface` y `endurance`, sobre el código que se publica. Cada tabla da el valor
más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una columna indique otra cosa.
Las bibliotecas preparadas se expulsaron de la caché de páginas antes de cada ejecución del benchmark
y de `endurance`. Las fases `written` y `pages` no se ejecutaron para la 0.1.2, y `long` solo a lo
largo de 8,000 preparaciones, para la comparación del final de esta sección: el estado de la caché de
páginas está en la sección de la 0.1.1, y la memoria con 24 páginas y a lo largo de
100,000 preparaciones, en la sección de la 0.1.0.

### Peticiones en la 0.1.2

| Medición | Muestras por ejecución | Mediana 0.1.1 | p95 0.1.1 | Mediana 0.1.2 | p95 0.1.2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.490 a 6.603 | 7.353 a 9.541 | 6.507 a 6.652 | 7.443 a 10.816 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 33.544 a 34.130 | 46.563 a 50.830 | 33.736 a 34.411 | 35.335 a 51.355 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.131 a 0.154 | 0.161 a 0.198 | 0.139 a 0.180 | 0.169 a 0.234 |
| Petición tras una edición, programa de 7 líneas | 300 | 9.787 a 9.882 | 10.659 a 19.618 | 9.433 a 9.911 | 10.816 a 11.837 |
| Petición tras una edición, programa de 59 líneas | 300 | 11.501 a 11.593 | 12.008 a 27.747 | 11.367 a 11.563 | 12.208 a 13.136 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.186 a 10.434 | 12.557 a 16.141 | 10.294 a 10.324 | 11.467 a 13.922 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 40.689 a 40.914 | 46.995 a 47.408 | 40.195 a 41.050 | 46.889 a 48.271 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 28.471 a 28.652 | 30.074 a 30.931 | 28.762 a 29.184 | 30.336 a 30.854 |
| Petición `fib(27)`, interpretada | 30 | 32.907 a 33.402 | 34.541 a 38.281 | 33.726 a 33.853 | 34.700 a 43.618 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.554 a 0.601 | 0.564 a 0.617 | 0.574 a 0.597 | 0.582 a 0.603 |
| Petición detenida por el límite de pasos | 10 | 504.249 a 519.016 | 520.237 a 536.349 | 500.970 a 513.433 | 520.437 a 533.186 |

Qué dicen las cifras:

- **Una petición tarda lo mismo que en la 0.1.1.** La primera petición de un proceso recién iniciado
  tarda de 33.7 a 34.4 ms frente a 33.5 a 34.1 ms, y una petición tras una edición, de 9.4 a 9.9 ms
  para el programa de 7 líneas frente a 9.8 a 9.9 ms y de 40.2 a 41.1 ms para el programa de
  196 líneas frente a 40.7 a 40.9 ms. Una petición que el límite de pasos detiene tarda de 501 a
  513 ms frente a 504 a 519 ms. Todos estos rangos se solapan.
- **Dos filas quedan por encima del rango de la 0.1.1.** La página con un módulo tardó de 28.76 a
  29.18 ms frente a 28.47 a 28.65 ms, lo que supone entre un 0.4 y un 2.5 por ciento más, y `fib(27)`
  de 33.73 a 33.85 ms frente a 32.91 a 33.40 ms, lo que supone entre un 1 y un 3 por ciento más. El
  intérprete es el mismo código fuente, y la causa no se aisló. El programa es un 30 por ciento más
  grande, y dos compilaciones de un mismo código fuente ya han diferido en esa medida (consulta la
  sección de la 0.1.1). En la primera serie de esta versión, descrita al final de esta sección,
  `fib(27)` había tardado de 33.3 a 33.8 ms frente a 33.1 a 33.5 ms.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea.

| Pausa antes de la primera petición | Mediana 0.1.1 | Más bajo y más alto 0.1.1 | Mediana 0.1.2 | Más bajo y más alto 0.1.2 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 33.4 | 32.3 a 877.8 | 33.2 | 31.8 a 49.5 |
| 0.2 segundos | 25.5 | 24.6 a 39.9 | 25.2 | 24.8 a 41.7 |
| 0.5 segundos | 25.5 | 24.8 a 28.0 | 26.0 | 24.2 a 39.2 |
| 1.0 segundos | 26.0 | 24.9 a 26.8 | 25.8 | 24.8 a 27.4 |

- **Tras una pausa, la primera petición tarda lo mismo que en la 0.1.1,** de 25.2 a 26.0 ms frente a
  25.5 a 26.0 ms.

### Páginas normales en la 0.1.2

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.1 | Pasos por petición, 0.1.2 | Mediana 0.1.1 | Mediana 0.1.2 | p95 0.1.2 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 8 | 8 | 0.129 a 0.176 | 0.146 a 0.162 | 0.189 a 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.197 a 0.201 | 0.209 a 0.250 | 0.239 a 0.310 | 0.32 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,518 | 9,518 | 0.288 a 0.324 | 0.313 a 0.315 | 0.488 a 0.515 | 0.48 a 0.53 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.361 a 0.398 | 0.364 a 0.401 | 0.441 a 0.612 | 1.30 a 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.342 a 0.383 | 0.357 a 0.384 | 0.436 a 0.597 | 1.61 a 1.68 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 a 0.473 | 0.428 a 0.447 | 0.481 a 0.730 | 1.83 a 1.89 |
| `system.rs` | 101 | 39,225 a 39,488 | 39,338 a 39,488 | 0.452 a 0.500 | 0.464 a 0.508 | 0.537 a 0.542 | 1.28 a 1.34 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.762 a 0.812 | 0.772 a 0.822 | 0.901 a 0.943 | 4.40 a 4.66 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.992 a 1.021 | 0.994 a 1.038 | 1.082 a 1.129 | 5.22 a 5.45 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.119 a 3.141 | 3.168 a 3.317 | 3.971 a 4.345 | 24.29 a 25.00 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.396 a 8.831 | 8.402 a 8.758 | 9.503 a 9.885 | 77.20 a 85.13 |

Qué dicen las cifras:

- **Todos los programas ejecutan los mismos pasos que en la 0.1.1.** `system.rs` llena un `HashMap`,
  cuyos hashes parten de bytes aleatorios, así que su número de pasos varía de una petición a otra en
  ambas versiones.
- **Nueve de los once programas responden tan rápido como en la 0.1.1.** Sus rangos se solapan.
- **Dos quedan por encima:** `waiting.rs` con 0.209 a 0.250 ms frente a 0.197 a 0.201 ms, y `math.rs`
  con 3.17 a 3.32 ms frente a 3.12 a 3.14 ms. En la primera serie de esta versión, otros cuatro
  programas habían quedado por encima, hasta en 0.065 ms, y estos dos no, así que las diferencias de
  este tamaño no son una propiedad de la versión. El camino de una petición sí se alargó, al
  conservar cada línea del log y al leer una petición en dos pasos, pero no en una cantidad que estas
  ejecuciones puedan mostrar.

### La misma llamada por cuatro vías

La fase `interface` inicia un servidor con `--api` y otro con `rusterpret mcp` sobre una carpeta de
dos páginas, `examples/calculator.rs` con 8 líneas y `abstractions.rs` con 196 líneas, y pide cada
página por cuatro vías: como lo hace un navegador, por la API HTTP, por MCP sobre HTTP y por MCP
sobre la entrada estándar. El cliente es Python con `http.client`. Sobre HTTP abre una conexión nueva
para cada petición, porque Rusterpret cierra la conexión después de cada respuesta. Sobre la entrada
estándar escribe una línea y lee una. Los tiempos de la API y de MCP incluyen escribir y leer el JSON
en el cliente.

Una página sin cambios:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: GET | `/small` | 8 | 2000 | 0.289 a 0.343 | 0.357 a 0.379 | 0.671 a 0.803 |
| API HTTP: run | `/small` | 8 | 2000 | 0.370 a 0.371 | 0.385 a 0.387 | 0.558 a 0.617 |
| MCP sobre HTTP: run | `/small` | 8 | 2000 | 0.397 a 0.398 | 0.417 a 0.425 | 0.569 a 0.749 |
| MCP sobre la entrada estándar: run | `/small` | 8 | 2000 | 0.084 a 0.102 | 0.091 a 0.197 | 0.124 a 0.273 |
| Navegador: GET | `/large` | 196 | 2000 | 0.535 | 0.558 a 0.569 | 0.962 a 1.131 |
| API HTTP: run | `/large` | 196 | 2000 | 0.558 a 0.562 | 0.583 a 0.587 | 1.075 a 1.157 |
| MCP sobre HTTP: run | `/large` | 196 | 2000 | 0.590 a 0.592 | 0.620 a 0.623 | 1.126 a 1.304 |
| MCP sobre la entrada estándar: run | `/large` | 196 | 2000 | 0.258 a 0.284 | 0.294 a 0.518 | 0.344 a 0.626 |

La primera petición tras un cambio. A mano, eso es «guardar el archivo y después pedir». Por la
interfaz son dos llamadas, `write` y `run`, y el tiempo es el de ambas:

| Vía | Página | Líneas | Llamadas por ejecución | Mediana | p95 | Más alto |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Navegador: guardar y GET | `/small` | 8 | 200 | 10.192 a 10.245 | 11.966 a 12.975 | 14.444 a 38.070 |
| API HTTP: write y run | `/small` | 8 | 200 | 10.476 a 10.527 | 11.823 a 11.972 | 14.096 a 29.398 |
| MCP sobre HTTP: write y run | `/small` | 8 | 200 | 10.446 a 10.665 | 11.491 a 13.163 | 14.253 a 157.888 |
| MCP sobre la entrada estándar: write y run | `/small` | 8 | 200 | 9.320 a 9.489 | 11.538 a 11.967 | 13.064 a 50.224 |
| Navegador: guardar y GET | `/large` | 196 | 200 | 41.021 a 41.177 | 46.993 a 47.501 | 56.339 a 59.198 |
| API HTTP: write y run | `/large` | 196 | 200 | 41.251 a 41.780 | 47.261 a 49.043 | 56.042 a 58.826 |
| MCP sobre HTTP: write y run | `/large` | 196 | 200 | 41.282 a 41.826 | 48.879 a 52.078 | 55.709 a 62.469 |
| MCP sobre la entrada estándar: write y run | `/large` | 196 | 200 | 41.323 a 42.323 | 45.237 a 46.222 | 55.628 a 63.575 |

Qué dicen las cifras:

- **Por la API HTTP, una llamada tarda de 0.02 a 0.08 ms más que la petición de un navegador, y por
  MCP sobre HTTP, de 0.05 a 0.11 ms más.** La respuesta va envuelta en JSON, y para MCP dos veces,
  como contenido estructurado y como texto.
- **MCP sobre la entrada estándar es la vía más rápida:** de 0.08 a 0.10 ms para la página pequeña y
  de 0.26 a 0.28 ms para la grande, porque no se abre ninguna conexión.
- **Un cambio cuesta más o menos lo mismo por todas las vías.** Para la página grande, las cuatro
  vías tardan de 41.0 a 42.3 ms. Para la página pequeña, las tres vías sobre HTTP tardan de 10.2 a
  10.7 ms y la entrada estándar de 9.3 a 9.5 ms, es decir, de 0.7 a 1.3 ms menos. Lo que lleva el
  tiempo es la preparación, y es la misma preparación.
- **Estos tiempos incluyen el cliente, que aquí es Python.** El cliente del benchmark, escrito en
  Rust, necesita de 0.14 a 0.18 ms para una petición a una página pequeña ya preparada (primera
  tabla), donde este necesita de 0.29 a 0.34 ms.

### El primer arranque y el tamaño en la 0.1.2

| Medición | 0.1.1 | 0.1.2 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 13.96 a 14.81 s | 14.13 a 14.63 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Binario release | 934,160 bytes en el checkout, 934,376 bytes una vez instalado | 1,213,016 bytes |
| `cargo build --release` desde un directorio target limpio | 3.91 s | 5.59 s |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 34.3 a 34.5 MiB | 35.1 a 36.7 MiB |
| Memoria residente del servidor después de ellas | 34.4 a 34.6 MiB | 35.2 a 36.8 MiB |

El primer arranque tarda lo mismo que antes. El binario es un 30 por ciento más grande y tarda
1.7 segundos más en compilarse: la interfaz son unas 2,800 líneas del programa, con las descripciones
y los esquemas de las operaciones como texto. En el benchmark, el servidor ocupa de 0.6 a 2.4 MiB
más. A lo largo de las 2,000 preparaciones creció de 0.05 a 0.06 KiB por preparación en ambas
versiones. El tiempo de compilación de la 0.1.1 es el que se midió para su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, entre las 13:39 y las 14:09, con la biblioteca expulsada de la caché de páginas antes de cada
ejecución. «Ocupada» significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin
durante la medición.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 76.802 a 78.192 | 85.659 a 93.947 | 99.675 a 104.302 | 882.123 a 904.586 |
| Preparación, un cliente, máquina en reposo | 300 | 38.533 a 39.358 | 40.820 a 41.156 | 46.663 a 47.932 | 58.672 a 63.471 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 34.539 a 35.541 | 41.341 a 41.625 | 50.103 a 51.128 | 61.651 a 67.826 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 70.262 a 79.358 | 112.617 a 114.330 | 134.920 a 138.472 | 142.276 a 147.643 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 60.421 a 64.624 | 112.392 a 113.780 | 136.225 a 138.349 | 152.062 a 155.881 |

Qué dicen las cifras:

- **Las preparaciones tardan lo mismo que en la 0.1.1:** de 40.8 a 41.2 ms con un cliente frente a
  40.8 a 41.6 ms, de 41.3 a 41.6 ms con cuatro clientes frente a 41.6 a 41.8 ms, y de 112 a 114 ms
  en una máquina ocupada frente a 113 a 116 ms.
- **Un proceso de análisis recién iniciado necesita de 86 a 94 ms para su primera preparación de este
  programa,** como en la 0.1.1.
- **La preparación más lenta en una máquina ocupada tardó 156 ms, y la más lenta de todas,
  0.90 segundos.** Esta última es la primera de una ejecución, cuando la biblioteca no está en la
  caché de páginas y se lee del disco. El límite de un análisis, 30 segundos, es 33 veces eso.

### Memoria a lo largo de 25,005 preparaciones en la 0.1.2

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.7 a 27.8 | 1 | 30.0 a 30.1 | 57.7 a 57.9 | 12.4 |
| 1 | 1 | 31.3 a 31.4 | 1 | 98.3 a 98.4 | 129.7 | 36.8 a 36.9 |
| 1,001 | 1 | 34.9 a 35.0 | 1 | 123.0 a 123.2 | 158.0 a 158.2 | 64.8 a 65.0 |
| 3,001 | 1 | 35.3 | 1 | 123.1 a 123.3 | 158.5 a 158.6 | 65.2 a 65.4 |
| 5,001 | 1 | 35.3 | 1 | 123.2 a 123.8 | 158.5 a 159.0 | 65.3 a 65.8 |
| 4 | 4 | 40.3 a 41.1 | 4 | 98.0 a 98.5 | 433.0 a 434.8 | 135.2 a 136.2 |
| 4,004 | 4 | 44.8 a 55.1 | 4 | 131.1 a 153.0 | 573.9 a 630.2 | 274.5 a 331.1 |
| 12,004 | 4 | 48.9 a 52.6 | 4 | 131.7 a 153.3 | 619.5 a 641.5 | 319.6 a 342.1 |
| 20,004 | 4 | 48.0 a 54.3 | 4 | 132.9 a 153.4 | 637.8 a 652.5 | 337.8 a 353.1 |

Qué dicen las cifras:

- **La memoria es la de la 0.1.1.** Antes de la primera petición, el servidor y su proceso de
  análisis ocupan juntos 58 MiB. Con cuatro clientes, todos los procesos juntos ocuparon de 574 a
  653 MiB, frente a 592 a 644 MiB en la 0.1.1, y el servidor de 45 a 56 MiB frente a 46 a 54 MiB.
  Son el valor más bajo y el más alto de las cinco lecturas de cada ejecución, de las que la tabla
  muestra tres.
- **Con un cliente, el servidor es de 0.4 a 0.8 MiB más grande en `endurance`:** de 34.9 a 35.3 MiB
  frente a 34.5 MiB. El anillo del log, que contiene 512 KiB como máximo, es una parte de ello.
- **El proceso de análisis se quedó en un solo tamaño en estas ejecuciones,** de 123.0 a 123.8 MiB en
  cada lectura con un cliente, donde las ejecuciones de la 0.1.1 habían mostrado en torno a 122 o en
  torno a 140 MiB. La 0.1.2 no cambia nada de lo que conserva un proceso de análisis, así que esto
  dice más de las ejecuciones que de la versión.
- **No se midió para la 0.1.2:** la memoria a lo largo de 100,000 preparaciones y con 24 páginas.

### Una primera serie, y lo que encontró

Las mismas fases ya se habían ejecutado una vez, entre las 11:52 y las 12:48 del mismo día, sobre el
código tal como estaba entonces. La memoria del servidor con cuatro clientes no encajaba con la
0.1.1:

| Medición | 0.1.1 | 0.1.2, primera serie | 0.1.2 tal como se publica |
| --- | ---: | ---: | ---: |
| Servidor con cuatro clientes, lecturas de `endurance` a partir de las 4,004 preparaciones, MiB | 46.1 a 53.9 | 75.2 a 79.6 | 44.8 a 56.0 |
| Servidor tras 4,000 y 8,000 preparaciones con cuatro clientes, una ejecución corta de la fase `long`, MiB | 48.6 a 53.5 | 81.1 | 48.9 a 51.5 |
| Lo mismo con las líneas conservadas del log desactivadas, MiB | | 47.0 | |

El servidor de aquella primera forma conservaba cada línea de su log como una asignación de memoria
propia, hecha en el hilo de la petición. Con ellas desactivadas, el servidor ocupaba 47.0 MiB, que es
lo que ocupa la 0.1.1 en `endurance`, así que eran la causa. El log se trasladó a un anillo que se
reserva una sola vez (consulta [`CHANGELOG.md`](CHANGELOG.md)), y todas las fases se midieron de
nuevo. Toda cifra de esta sección de la que no se dice que es de la primera serie es de la segunda.

## 0.1.1

Medido el 2026-11-29 entre las 06:57 y las 07:54 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.1.0. La 0.1.1 guarda
en la carpeta de caché las funciones de biblioteca de un pánico, que un proceso de análisis traducía
en cada arranque (consulta [`CHANGELOG.md`](CHANGELOG.md)). El intérprete es el de la 0.1.0.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 934,160 bytes |
| Comparado con | `rusterpret` 0.1.0 tal como se instala desde crates.io, 902,496 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. `measure.py` inicia una ejecución cuando la carga media del último minuto no supera 0.9. Leída un momento después, cuando las bibliotecas ya se habían expulsado de la caché de páginas, fue de 0.13 a 0.92 al inicio de las seis ejecuciones de la comparación. Los demás procesos usaron de 0.03 a 0.05 procesadores durante estas ejecuciones y de 0.03 a 0.08 procesadores durante las demás |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Todo lo de esta sección se midió con el `measure.py` del repositorio, con las fases `benchmarks`,
`pause`, `starts`, `written` y `endurance`, sobre el código que se publica. Cada tabla da el valor más
bajo y el más alto de tres ejecuciones, en milisegundos salvo que una columna indique otra cosa. Las
bibliotecas preparadas se expulsaron de la caché de páginas antes de cada ejecución, salvo donde se
dice «escrita». Las fases `pages` y `long` no se ejecutaron para la 0.1.1: lo que miden, la memoria
con 24 páginas y a lo largo de 100,000 preparaciones, está en la sección de la 0.1.0.

### Peticiones en la 0.1.1

| Medición | Muestras por ejecución | Mediana 0.1.0 | p95 0.1.0 | Mediana 0.1.1 | p95 0.1.1 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.455 a 6.709 | 6.928 a 8.810 | 6.381 a 6.622 | 7.479 a 9.788 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 114.529 a 115.512 | 129.948 a 135.918 | 33.469 a 33.782 | 47.513 a 50.722 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.143 a 0.170 | 0.181 a 0.215 | 0.132 a 0.154 | 0.168 a 0.199 |
| Petición tras una edición, programa de 7 líneas | 300 | 9.833 a 9.926 | 10.827 a 11.892 | 9.772 a 9.865 | 10.387 a 11.252 |
| Petición tras una edición, programa de 59 líneas | 300 | 11.505 a 11.734 | 12.579 a 13.219 | 11.507 a 11.618 | 12.291 a 15.305 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.223 a 10.459 | 10.954 a 14.203 | 10.215 a 10.305 | 15.347 a 15.651 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 40.803 a 41.783 | 46.902 a 50.051 | 40.798 a 41.252 | 47.137 a 48.004 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 29.801 a 29.963 | 31.607 a 32.523 | 28.690 a 29.092 | 30.421 a 31.277 |
| Petición `fib(27)`, interpretada | 30 | 32.979 a 33.423 | 34.077 a 34.785 | 33.349 a 33.490 | 34.596 a 36.365 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.568 a 0.628 | 0.573 a 0.632 | 0.566 a 0.628 | 0.576 a 0.634 |
| Petición detenida por el límite de pasos | 10 | 509.149 a 521.256 | 520.632 a 530.378 | 513.234 a 517.875 | 526.030 a 528.806 |

Qué dicen las cifras:

- **La primera petición de un proceso recién iniciado tarda de 33.5 a 33.8 ms en lugar de 114.5 a
  115.5 ms.** Es de nuevo el tiempo de la 0.0.3, que fue de 34.3 a 35.1 ms en la comparación de la
  versión 0.1.0. El proceso de análisis lee las funciones de biblioteca de un pánico de la carpeta de
  caché en lugar de traducirlas.
- **Una petición tras una edición tarda lo mismo que en la 0.1.0.** Los rangos se solapan para el
  programa de 7 líneas, el programa de 59 líneas, el error de tipos y el programa de 196 líneas. La
  página con un módulo salió de 0.7 a 1.3 ms más rápida. No se conoce nada en la 0.1.1 que lo
  explique, y no se presenta como una mejora. El percentil 95 del error de tipos es de 15.3 a 15.7 ms
  frente a 11.0 a 14.2 ms. Para la 0.1.0 por sí sola, ese valor fue de 11.0 a 18.2 ms en su propia
  comparación, así que esta fila varía más de lo que difieren las dos versiones.
- **`fib(27)` tarda lo mismo que en la 0.1.0,** de 33.3 a 33.5 ms frente a 33.0 a 33.4 ms, y lo mismo
  vale para una petición que el límite de pasos detiene.

La primera petición, enviada un rato después de que se imprimiera la dirección, medida por la fase
`pause`: 15 arranques del servidor con `examples/calculator.rs` por línea, con ambas bibliotecas en el
estado «expulsada» de la sección de la 0.1.0.

| Pausa antes de la primera petición | Mediana 0.1.0 | Más bajo y más alto 0.1.0 | Mediana 0.1.1 | Más bajo y más alto 0.1.1 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 115.7 | 108.4 a 961.1 | 34.4 | 32.8 a 58.5 |
| 0.2 segundos | 22.1 | 20.0 a 29.1 | 25.9 | 24.5 a 27.3 |
| 0.5 segundos | 24.4 | 23.4 a 34.0 | 26.0 | 25.4 a 28.0 |
| 1.0 segundos | 24.1 | 21.8 a 35.8 | 26.7 | 25.4 a 29.1 |

- **Sin pausa, la primera petición es 81 ms más rápida. Tras una pausa es de 1.6 a 3.8 ms más
  lenta.** En la 0.1.0, la traducción al arrancar era también el primer trabajo del compilador en el
  proceso de análisis, y una petición que llegaba más tarde encontraba el compilador ya caliente. En
  la 0.1.1, la primera petición es el primer trabajo del compilador. Solo se ve afectada la primera
  preparación de un proceso de análisis.

### Páginas normales en la 0.1.1

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.1.0 | Pasos por petición, 0.1.1 | Mediana 0.1.0 | Mediana 0.1.1 | p95 0.1.1 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 8 | 8 | 0.129 a 0.144 | 0.131 a 0.178 | 0.146 a 0.215 | 0.03 |
| `waiting.rs` | 49 | 4,541 | 4,541 | 0.198 a 0.236 | 0.202 a 0.225 | 0.230 a 0.290 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,518 | 9,518 | 0.299 a 0.308 | 0.304 a 0.344 | 0.369 a 0.485 | 0.51 a 0.54 |
| `abstractions.rs` | 196 | 25,233 | 25,233 | 0.353 a 0.420 | 0.355 a 0.358 | 0.408 a 0.590 | 1.28 a 1.35 |
| `shapes.rs` | 169 | 26,086 | 26,086 | 0.338 a 0.349 | 0.346 a 0.352 | 0.404 a 0.571 | 1.60 a 1.70 |
| `numbers.rs` | 72 | 35,254 | 35,254 | 0.419 a 0.425 | 0.427 a 0.456 | 0.476 a 0.556 | 1.83 a 1.90 |
| `system.rs` | 101 | 39,379 a 39,486 | 39,462 a 39,488 | 0.451 a 0.458 | 0.450 a 0.461 | 0.512 a 0.540 | 1.24 a 1.32 |
| `details.rs` | 212 | 82,898 | 82,898 | 0.769 a 0.802 | 0.775 a 0.795 | 0.912 a 0.946 | 4.31 a 4.54 |
| `collections.rs` | 127 | 130,466 | 130,466 | 0.978 a 0.982 | 0.983 a 0.989 | 1.025 a 1.078 | 4.93 a 5.27 |
| `math.rs` | 189 | 392,109 | 392,109 | 3.100 a 3.170 | 3.181 a 3.466 | 4.109 a 4.555 | 24.40 a 26.72 |
| `integers.rs` | 214 | 1,148,522 | 1,148,522 | 8.348 a 8.431 | 8.508 a 9.162 | 9.842 a 10.406 | 79.42 a 83.74 |

Qué dicen las cifras:

- **Todos los programas ejecutan los mismos pasos que en la 0.1.0.** `system.rs` llena un `HashMap`,
  cuyos hashes parten de bytes aleatorios, así que su número de pasos varía de una petición a otra en
  ambas versiones.
- **Nueve de los once programas responden tan rápido como en la 0.1.0.** Sus rangos se solapan o
  quedan como mucho a 0.002 ms uno del otro.
- **Los dos programas que más calculan salieron más lentos.** `integers.rs` tardó de 8.508 a 9.162 ms
  frente a 8.348 a 8.431 ms, y `math.rs` de 3.181 a 3.466 ms frente a 3.100 a 3.170 ms. En dos de las
  tres ejecuciones, cada uno queda entre un 0.3 y un 2.7 por ciento por encima de la 0.1.0, y en la
  tercera ejecución entre un 8.7 y un 11.8 por ciento. El intérprete es el mismo código fuente en
  ambas versiones. Lo que se compara son dos compilaciones de `rusterpret`, la 0.1.0 instalada y la
  compilación de la 0.1.1 en el checkout, y las compilaciones de un mismo código fuente ya han
  diferido antes: en la comparación de la 0.1.0, la compilación de la 0.1.0 en el checkout tardó de
  8.452 a 8.633 ms para `integers.rs` y de 3.200 a 3.235 ms para `math.rs`. Las dos ejecuciones
  normales de la 0.1.1 tardaron eso o menos. La tercera ejecución, que no fue la misma para
  `integers.rs` y para `math.rs`, no está explicada.

### El primer arranque, el tamaño y una biblioteca escrita

| Medición | 0.1.0 | 0.1.1 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.23 a 14.73 s | 14.15 a 14.62 s |
| Biblioteca estándar preparada en la carpeta de caché | 104,683,038 bytes | 104,683,038 bytes |
| Archivo de las funciones de biblioteca traducidas en la carpeta de caché | ninguno | 716,455 bytes |
| Binario release | 902,376 bytes en el checkout, 902,496 bytes una vez instalado | 934,160 bytes |
| `cargo build --release` desde un directorio target limpio | 3.89 s | 3.91 s |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 34.3 a 35.4 MiB | 34.3 a 35.3 MiB |
| Memoria residente del servidor después de ellas | 34.4 a 35.5 MiB | 34.4 a 35.4 MiB |

El primer arranque tarda lo mismo que antes. El binario es un 3.5 por ciento más grande, y la carpeta
de caché contiene un archivo más, de 0.7 MB, que el primer proceso de análisis escribe después de que
se imprima la dirección. A lo largo de las 2,000 preparaciones, el servidor creció de 0.05 a 0.06 KiB
por preparación en ambas versiones. El tiempo de compilación de la 0.1.0 es el que se midió para su
propia sección, y su memoria es la de las tres ejecuciones de aquí contra la 0.1.0 instalada.

El mismo benchmark con la biblioteca de la 0.1.1 escrita de nuevo antes de cada ejecución, que es el
estado «escrita» de la sección de la 0.1.0, frente al estado «expulsada» de las tablas de arriba:

| Medición | Muestras por ejecución | Mediana, expulsada | p95, expulsada | Mediana, escrita | p95, escrita |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.381 a 6.622 | 7.479 a 9.788 | 6.404 a 6.472 | 9.443 a 9.975 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 33.469 a 33.782 | 47.513 a 50.722 | 31.763 a 32.523 | 45.922 a 46.644 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.132 a 0.154 | 0.168 a 0.199 | 0.129 a 0.174 | 0.163 a 0.207 |
| Petición tras una edición, programa de 7 líneas | 300 | 9.772 a 9.865 | 10.387 a 11.252 | 8.596 a 9.122 | 10.712 a 11.056 |
| Petición tras una edición, programa de 59 líneas | 300 | 11.507 a 11.618 | 12.291 a 15.305 | 10.602 a 10.885 | 11.336 a 11.806 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.215 a 10.305 | 15.347 a 15.651 | 8.627 a 8.754 | 9.521 a 10.345 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 40.798 a 41.252 | 47.137 a 48.004 | 37.975 a 38.299 | 43.230 a 44.674 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 28.690 a 29.092 | 30.421 a 31.277 | 26.425 a 26.561 | 28.447 a 30.083 |
| Petición `fib(27)`, interpretada | 30 | 33.349 a 33.490 | 34.596 a 36.365 | 32.963 a 33.426 | 34.529 a 43.845 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.566 a 0.628 | 0.576 a 0.634 | 0.575 a 0.605 | 0.586 a 0.613 |
| Petición detenida por el límite de pasos | 10 | 513.234 a 517.875 | 526.030 a 528.806 | 505.621 a 515.513 | 528.263 a 538.261 |

- **La caché de páginas sigue decidiendo de 0.6 a 3.3 ms de una preparación,** como encontró la
  sección de la 0.1.0. Con una biblioteca recién escrita, una petición tras una edición tarda de 8.6
  a 9.1 ms para el programa de 7 líneas en lugar de 9.8 a 9.9 ms, y de 38.0 a 38.3 ms para el
  programa de 196 líneas en lugar de 40.8 a 41.3 ms. Las tablas de arriba muestran el estado más
  lento para ambas versiones.

### Preparaciones con cuatro clientes y en una máquina ocupada

La prueba ignorada `endurance`, como en la sección de la 0.1.0: edita una y otra vez un programa de
196 líneas (`abstractions.rs`) y lo pide, así que cada petición es una preparación. Se ejecutó tres
veces, entre las 07:24 y las 07:54, con la biblioteca expulsada de la caché de páginas antes de cada
ejecución. «Ocupada» significa que un proceso por procesador, 32 en total, ejecutó un bucle sin fin
durante la medición.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 75.498 a 78.939 | 85.620 a 94.458 | 102.509 a 106.378 | 951.939 a 998.948 |
| Preparación, un cliente, máquina en reposo | 300 | 37.831 a 39.077 | 40.772 a 41.558 | 47.095 a 49.318 | 56.903 a 69.641 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 35.999 a 36.130 | 41.642 a 41.761 | 49.374 a 51.861 | 66.937 a 72.508 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 66.355 a 81.839 | 113.171 a 115.549 | 136.839 a 139.486 | 142.882 a 159.965 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 52.444 a 76.778 | 113.504 a 114.451 | 132.790 a 137.693 | 154.865 a 157.531 |

Qué dicen las cifras:

- **Un proceso de análisis recién iniciado necesita de 86 a 94 ms para su primera preparación de este
  programa, en lugar de 156 a 158 ms.** Ya no traduce primero las funciones de biblioteca de un
  pánico. Cada preparación posterior tarda de 41 a 42 ms, como en la 0.1.0.
- **Cuatro clientes no se frenan entre sí.** Cada uno tiene un proceso de análisis propio, y la
  mediana es de 41.6 a 41.8 ms frente a 40.8 a 41.6 ms con un cliente.
- **En una máquina ocupada, una preparación tarda de 2.7 a 2.8 veces más tiempo,** de 113 a 116 ms, y
  la más lenta de las 4,500 tardó 160 ms.
- **La preparación más lenta de todas tardó 1.00 segundos.** Es la primera de una ejecución, cuando
  la biblioteca no está en la caché de páginas y se lee del disco. El límite de un análisis,
  30 segundos, es 30 veces eso.

### Memoria a lo largo de 25,005 preparaciones

Las mismas tres ejecuciones de `endurance` leyeron el tamaño residente de cada proceso, y su memoria
anónima de `/proc/<pid>/smaps_rollup`: 5,001 preparaciones de una página con un cliente, y después
20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.4 a 27.5 | 1 | 29.9 a 30.0 | 57.3 a 57.5 | 12.4 |
| 1 | 1 | 31.1 | 1 | 98.1 a 98.2 | 129.2 a 129.3 | 36.8 |
| 1,001 | 1 | 34.5 | 1 | 122.6 a 142.0 | 157.1 a 176.6 | 64.3 a 83.7 |
| 3,001 | 1 | 34.5 | 1 | 121.7 a 142.0 | 156.2 a 176.5 | 63.5 a 83.7 |
| 5,001 | 1 | 34.5 | 1 | 122.7 a 141.5 | 157.2 a 176.0 | 64.4 a 83.1 |
| 4 | 4 | 40.8 a 40.9 | 4 | 98.0 a 98.4 | 433.5 a 433.6 | 135.9 a 136.1 |
| 4,004 | 4 | 46.1 a 53.0 | 4 | 129.3 a 153.5 | 592.3 a 615.7 | 293.4 a 317.2 |
| 12,004 | 4 | 48.2 a 53.9 | 4 | 129.4 a 153.0 | 611.6 a 637.4 | 312.4 a 338.4 |
| 20,004 | 4 | 48.4 a 52.4 | 4 | 131.4 a 153.5 | 618.4 a 643.9 | 319.9 a 344.7 |

Qué dicen las cifras:

- **Un proceso de análisis que todavía no ha preparado ninguna página ocupa 30 MiB en lugar de 123 a
  124 MiB.** Ha leído de un archivo las funciones de biblioteca de un pánico y todavía no ha
  ejecutado el compilador. El servidor y este proceso ocupan juntos 57 MiB antes de la primera
  petición, en lugar de 151 a 152 MiB.
- **Una página, editada 5,000 veces, no cuesta memoria.** Tras las primeras mil preparaciones, el
  servidor se queda en 34.5 MiB. Su proceso de análisis tampoco crece, pero ya no se queda en un solo
  tamaño: en las cinco lecturas de cada ejecución, de las que la tabla muestra tres, tuvo de 121.4
  a 142.0 MiB, en torno a 122 MiB o en torno a 140 MiB, y en una ejecución ambos. En la 0.1.0 se
  había quedado entre 126.3 y 126.5 MiB. No se buscó por qué ahora tiene dos tamaños.
- **Con cuatro clientes, todos los procesos juntos ocuparon de 592 a 644 MiB,** frente a 587 a
  658 MiB en la 0.1.0, y cada proceso de análisis de 129 a 154 MiB.
- **No se midió para la 0.1.1:** la memoria a lo largo de 100,000 preparaciones y con 24 páginas. La
  versión 0.1.1 no cambia lo que el servidor o un proceso de análisis conserva entre preparaciones.

## 0.1.0

Medido el 2026-11-29 entre las 00:27 y las 02:03 en la máquina con Linux descrita en la 0.0.3, con la
misma toolchain y tras el mismo arranque de la máquina que las mediciones de la 0.0.3. La 0.1.0
desenrolla la pila tras un pánico, conserva las funciones de biblioteca traducidas entre preparaciones
y limita el tiempo de un análisis (consulta [`CHANGELOG.md`](CHANGELOG.md)).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`, en marcha desde el reinicio del 2026-11-28 a las 17:40 |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 902,376 bytes |
| Comparado con | `rusterpret` 0.0.3 tal como se instala desde crates.io, 758,008 bytes |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo. La carga media del último minuto fue de 0.83 a 0.88 al inicio de las seis ejecuciones de la comparación y de 1.05 a 1.23 al final, lo cual es el propio benchmark. Los demás procesos usaron de 0.03 a 0.04 procesadores durante las ejecuciones |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una
columna indique otra cosa.

### Cómo se comparó la 0.1.0

El mismo benchmark, el del checkout de la 0.1.0, se ejecutó por turnos contra la 0.0.3 instalada y
contra la nueva compilación: 0.0.3, 0.1.0, 0.0.3, 0.1.0, 0.0.3, 0.1.0. Con
`RUSTERPRET_BINARY=<program>`, las pruebas inician ese programa en lugar del que compiló cargo. Un
script inició cada ejecución, e hizo tres cosas que las mediciones anteriores no hacían:

- Esperó hasta que la carga media del último minuto estuvo por debajo de 0.9.
- Expulsó de la caché de páginas las bibliotecas estándar preparadas de ambas versiones antes de cada
  ejecución, por la razón que da la sección siguiente.
- Sumó el tiempo de procesador de cada proceso de la máquina que no pertenecía a la ejecución, y lo
  dividió por la duración de la ejecución. En las seis ejecuciones de la comparación, los demás
  procesos usaron de 0.03 a 0.04 procesadores.

### La caché de páginas cambia cada preparación

El proceso de análisis mapea la biblioteca estándar preparada en cada preparación. Cuánto tarda una
preparación depende de cómo llegaron los archivos de la biblioteca a la caché de páginas del sistema.
Se midieron tres estados con el mismo benchmark, tres ejecuciones por versión y estado, 15 ejecuciones
en total. La 0.0.3 no se midió en el tercer estado.

- **Expulsada:** la biblioteca se expulsa de la caché de páginas antes de la ejecución
  (`posix_fadvise` con `POSIX_FADV_DONTNEED`), así que los procesos de análisis son los primeros en
  tocarla, página a página.
- **Escrita:** la carpeta de la biblioteca se borra y el servidor se inicia una vez antes de la
  ejecución, así que la biblioteca se escribió unos segundos antes y nunca se expulsó.
- **Expulsada y leída:** la biblioteca se expulsa y después se lee una vez, cada archivo de principio
  a fin, antes de la ejecución.

«Expulsada» son las seis ejecuciones de la comparación, entre las 00:27 y las 00:42. «Escrita» se
midió entre las 00:42 y las 00:49 para la 0.1.0 y entre las 01:26 y las 01:34 para la 0.0.3,
«expulsada y leída» entre las 01:34 y las 01:41. Los primeros arranques, la primera petición tras una
pausa y la medición `endurance` se ejecutaron entre medias, y los dos scripts de la memoria después.
Nunca se ejecutaron dos mediciones a la vez.

Las medianas:

| Medición | 0.0.3, expulsada | 0.0.3, escrita | 0.1.0, expulsada | 0.1.0, escrita | 0.1.0, expulsada y leída |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera petición de un proceso recién iniciado | 34.345 a 35.123 | 31.823 a 32.057 | 112.112 a 116.265 | 106.361 a 107.288 | 107.240 a 109.969 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 0.151 a 0.160 | 0.141 a 0.171 | 0.152 a 0.165 | 0.139 a 0.152 | 0.131 a 0.180 |
| Petición tras una edición, programa de 7 líneas | 19.050 a 19.446 | 16.686 a 16.842 | 9.760 a 9.955 | 9.123 a 9.255 | 8.935 a 9.399 |
| Petición tras una edición, programa de 59 líneas | 20.713 a 21.106 | 18.317 a 18.573 | 11.534 a 11.820 | 10.800 a 11.021 | 10.726 a 11.107 |
| Petición tras una edición, error de tipos | 10.234 a 10.311 | 8.424 a 8.598 | 10.222 a 10.521 | 8.567 a 8.689 | 8.705 a 9.109 |
| Petición tras una edición, programa de 196 líneas | 56.634 a 56.786 | 53.418 a 53.534 | 40.838 a 41.671 | 37.972 a 38.359 | 38.160 a 39.260 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas | 33.656 a 33.832 | 30.669 a 31.028 | 29.555 a 30.086 | 26.539 a 27.250 | 27.019 a 27.348 |
| Petición `fib(27)`, interpretada | 33.653 a 34.076 | 33.288 a 34.284 | 32.672 a 33.978 | 33.192 a 33.874 | 33.460 a 33.512 |

Qué dicen las cifras:

- **Una preparación es de 0.5 a 3.7 ms más lenta cuando los procesos de análisis fueron los primeros
  en tocar la biblioteca.** En la 0.1.0 eso son de 0.5 a 0.8 ms para la página de 7 líneas y de 2.5 a
  3.7 ms para el programa de 196 líneas, en la 0.0.3 de 2.2 a 2.8 ms y de 3.1 a 3.4 ms. La primera
  petición de un proceso recién iniciado es de 5 a 10 ms más lenta en la 0.1.0. Una petición que no
  prepara nada no cambia.
- **Leer la biblioteca una vez devuelve el tiempo.** El estado «expulsada y leída» es tan rápido como
  «escrita». Así que lo que ayuda no es la escritura, sino que los archivos llegaran enteros a la
  caché de páginas. No se buscó por qué las páginas que se tocaron por primera vez a través del mapeo
  siguen siendo más lentas.
- **Las tablas de la 0.1.0 de más abajo muestran el estado más lento,** para ambas versiones, de modo
  que las dos se comparan en el mismo estado.
- **En el estado más rápido el resultado es el mismo:** de 9.1 a 9.3 ms en lugar de 16.7 a 16.8 ms
  para la página de 7 líneas, de 38.0 a 38.4 ms en lugar de 53.4 a 53.5 ms para el programa de
  196 líneas, y de 26.5 a 27.3 ms en lugar de 30.7 a 31.0 ms para la página con un módulo.
- **Las cifras de la sección de la 0.0.3 quedan entre los dos estados.** Esa sección da de 18.0 a
  18.3 ms para la página de 7 líneas, y esta noche la misma versión tardó de 16.7 a 16.8 ms y de 19.1
  a 19.4 ms. Su biblioteca se había escrito 70 minutos antes de que la máquina se reiniciara y se leyó
  de nuevo tras el reinicio, a lo largo de una hora de pruebas. La comprobación anterior de más abajo
  encontró otra biblioteca con la misma historia en el estado lento, en 19.1 a 19.2 ms. Así que, tras
  un reinicio de la máquina, una biblioteca está en algún punto entre los dos estados, según cómo se
  lean primero sus archivos. No es mejor que «escrita» ni peor que «expulsada».
- **Rusterpret todavía no lee la biblioteca él mismo.** Hacerlo al arrancar el servidor pondría cada
  instalación en el estado rápido. Está en el trabajo pendiente.

**Una comprobación anterior del mismo efecto.** La sesión que reforzó la base se encontró primero con
este efecto, la tarde del 2026-11-28, antes de que se unieran las dos ramas. Su compilación era la
0.0.3 con el límite de un análisis y nada más que toque una preparación, y salió dos milisegundos por
delante de la 0.0.3. Un cliente pequeño comprobó por qué, con 200 ediciones de la página de 7 líneas
por bloque y los programas por turnos. La tabla da la mediana más baja y la más alta de los bloques,
en milisegundos.

| Programa y estado de su biblioteca | Bloques | Mediana |
| --- | ---: | ---: |
| 0.0.3 tal como se instala desde crates.io, biblioteca leída de nuevo tras el reinicio | 3 | 19.07 a 19.22 |
| 0.0.3 compilada en el checkout, la misma biblioteca | 3 | 19.02 a 19.28 |
| La rama de refuerzo, biblioteca escrita minutos antes | 3 | 16.87 a 17.36 |
| La rama de refuerzo con el intercambio en el hilo de la petición en lugar de un hilo propio | 3 | 16.84 a 17.16 |
| 0.0.3 con una copia nueva de la biblioteca de la rama | 2 | 16.78 a 16.86 |
| La rama de refuerzo con una copia nueva de la biblioteca de la 0.0.3 | 2 | 16.91 a 16.99 |
| La rama de refuerzo tras expulsar su biblioteca de la caché de páginas | 2 | 19.20 a 19.51 |

Ninguna de las dos compilaciones era la causa: en el mismo estado de la biblioteca, ambas son igual de
rápidas. Y el hilo que espera un análisis, que el límite necesita, no cuesta nada que esta
comprobación pueda ver.

En cada una de las seis ejecuciones con una biblioteca recién escrita, una única petición tras una
edición tardó de 326 a 467 ms, en una de las dos mediciones que se ejecutan al final. En las nueve
ejecuciones con una biblioteca expulsada, la petición más lenta tras una edición tardó 135 ms, en una
ejecución de la 0.0.3. No se buscó la causa.

### Peticiones en la 0.1.0

| Medición | Muestras por ejecución | Mediana 0.0.3 | p95 0.0.3 | Mediana 0.1.0 | p95 0.1.0 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 6.373 a 6.915 | 8.896 a 9.536 | 6.033 a 6.191 | 6.758 a 7.456 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 34.345 a 35.123 | 48.223 a 51.887 | 112.112 a 116.265 | 124.707 a 132.380 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.151 a 0.160 | 0.191 a 0.209 | 0.152 a 0.165 | 0.180 a 0.204 |
| Petición tras una edición, programa de 7 líneas | 300 | 19.050 a 19.446 | 20.402 a 21.199 | 9.760 a 9.955 | 10.521 a 11.061 |
| Petición tras una edición, programa de 59 líneas | 300 | 20.713 a 21.106 | 21.882 a 22.813 | 11.534 a 11.820 | 12.646 a 13.742 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 10.234 a 10.311 | 10.911 a 14.772 | 10.222 a 10.521 | 10.977 a 18.156 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | 56.634 a 56.786 | 61.743 a 62.459 | 40.838 a 41.671 | 46.684 a 50.298 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | 33.656 a 33.832 | 38.195 a 39.180 | 29.555 a 30.086 | 31.222 a 36.703 |
| Petición `fib(27)`, interpretada | 30 | 33.653 a 34.076 | 34.855 a 35.668 | 32.672 a 33.978 | 34.963 a 35.855 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | 0.610 a 0.638 | 0.627 a 0.645 | 0.614 a 0.647 | 0.622 a 0.651 |
| Petición detenida por el límite de pasos | 10 | 517.535 a 536.338 | 531.864 a 565.359 | 505.310 a 519.387 | 519.959 a 555.912 |

La petición individual más lenta tras una edición tardó de 23 a 26 ms para el programa de 7 líneas, de
24 a 55 ms para el programa de 59 líneas, 43 ms para la página con su módulo y de 58 a 63 ms para el
programa de 196 líneas. El primero de los 20 procesos recién iniciados de cada ejecución arrancó con
la biblioteca expulsada de la caché de páginas, y su primera petición tardó de 0.83 a 0.92 segundos en
ambas versiones. Las medianas y los percentiles 95 de esa fila no la contienen.

Qué dicen las cifras:

- **La primera petición tras una edición de una página pequeña tarda la mitad.** De 9.8 a 10.0 ms en
  lugar de 19.1 a 19.4 ms para la página de 7 líneas, y de 11.5 a 11.8 ms en lugar de 20.7 a 21.1 ms
  para 59 líneas. Las funciones de biblioteca que estas páginas alcanzan ya no se traducen de nuevo.
- **El primer objetivo de la hoja de ruta se cumple para las páginas pequeñas y no para las más
  grandes.** El objetivo es un percentil 95 de 15 ms como máximo para la edición de un programa
  pequeño en un solo archivo. Es de 10.5 a 11.1 ms para 7 líneas y de 12.6 a 13.7 ms para 59 líneas.
  Para el programa de 196 líneas es de 46.7 a 50.3 ms y para la página con un módulo de 31.2 a
  36.7 ms.
- **Una página más grande gana menos.** El programa de 196 líneas tarda de 40.8 a 41.7 ms en lugar de
  56.6 a 56.8 ms, entre un 26 y un 28 por ciento menos, y la página con un módulo entre un 11 y un
  13 por ciento menos. Lo que queda es el análisis de la página que hace el propio compilador y la
  traducción de las funciones que llevan un tipo de la página, que no se pueden conservar a través de
  una edición. El registro de cambios dice que la 0.0.3 dedicaba 24 ms de una preparación así a las
  funciones de biblioteca. La petición se volvió de 15 a 16 ms más rápida, no 24: encontrar las
  funciones conservadas y entregárselas al programa cuesta una parte de lo que se ahorra. Esa parte
  no se midió por separado.
- **La primera petición de un proceso recién iniciado tarda de 77 a 82 ms más.** Con el desenrollado,
  cada página necesita unas 900 funciones de biblioteca para un pánico, y un proceso de análisis las
  traduce una vez, al arrancar. El benchmark envía su petición en el momento en que el puerto está
  abierto, así que esa petición espera. La tabla de abajo muestra que una petición que llega
  0.2 segundos más tarde no espera, y entonces se responde antes que en la 0.0.3. Cada proceso de
  análisis adicional, que son cuatro como máximo, paga lo mismo una vez.
- **Interpretar no cambió.** `fib(27)` tarda de 32.7 a 34.0 ms frente a 33.7 a 34.1 ms, lo que supone
  de 187.9 a 195.5 millones de pasos por segundo frente a 187.4 a 189.7, y de 50 a 55 veces la función
  nativa frente a 53 a 55 veces. Los rangos se solapan. El desenrollado no añadió ninguna clase de
  instrucción. La sección de la 0.0.3 da de 57 a 66 veces para la misma 0.0.3. Allí la función nativa
  tardó de 0.54 a 0.60 ms y la interpretada de 34.1 a 35.9 ms, aquí de 0.61 a 0.64 ms y de 33.7 a
  34.1 ms. El factor se mueve con ambas.
- **Una página preparada, un error de tipos y el arranque del proceso tardan lo mismo que antes.**

La primera petición, enviada un rato después de que se imprimiera la dirección. Cada línea son
15 arranques del servidor con `examples/calculator.rs`, medidos entre las 00:52 y las 00:54. La
biblioteca de la 0.1.0 estaba en el estado «escrita» y la de la 0.0.3 en el estado «expulsada», así
que aquí las dos versiones no están en el mismo estado. La tabla sirve para ver la diferencia entre
las líneas de una misma versión:

| Pausa antes de la primera petición | Mediana 0.0.3 | Más bajo y más alto 0.0.3 | Mediana 0.1.0 | Más bajo y más alto 0.1.0 |
| --- | ---: | ---: | ---: | ---: |
| ninguna | 34.6 | 33.2 a 789.4 | 107.5 | 103.7 a 110.7 |
| 0.2 segundos | 30.7 | 29.3 a 32.6 | 21.6 | 19.8 a 23.4 |
| 0.5 segundos | 30.7 | 28.5 a 31.1 | 22.5 | 20.1 a 31.6 |
| 1.0 segundos | 30.3 | 29.3 a 32.3 | 23.1 | 20.6 a 35.4 |

### Páginas normales en la 0.1.0

Los programas de prueba del proyecto y el ejemplo de aceptación, cada uno como página preparada con
`x=39` y como la misma función compilada de forma nativa dentro del proceso de pruebas, cronometrados
2,000 veces por ejecución tras 300 ms de calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición, 0.0.3 | Pasos por petición, 0.1.0 | Mediana 0.0.3 | Mediana 0.1.0 | p95 0.1.0 | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 8 | 8 | 0.127 a 0.174 | 0.131 a 0.156 | 0.145 a 0.196 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 4,541 | 0.192 a 0.206 | 0.211 a 0.215 | 0.230 a 0.304 | 0.32 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,354 | 9,518 | 0.291 a 0.330 | 0.285 a 0.312 | 0.310 a 0.468 | 0.49 a 0.53 |
| `abstractions.rs` | 196 | 24,777 | 25,233 | 0.347 a 0.353 | 0.353 a 0.356 | 0.392 a 0.584 | 1.27 a 1.33 |
| `shapes.rs` | 169 | 25,689 | 26,086 | 0.338 a 0.339 | 0.342 a 0.353 | 0.542 a 0.570 | 1.64 a 1.72 |
| `numbers.rs` | 72 | 34,769 | 35,254 | 0.422 a 0.432 | 0.425 a 0.441 | 0.467 a 0.495 | 1.82 a 1.93 |
| `system.rs` | 101 | 38,685 a 38,691 | 39,225 a 39,413 | 0.449 a 0.500 | 0.458 a 0.485 | 0.519 a 0.540 | 1.26 a 1.31 |
| `details.rs` | 212 | 81,428 | 82,898 | 0.775 a 0.791 | 0.785 a 0.800 | 0.913 a 0.952 | 4.27 a 4.56 |
| `collections.rs` | 127 | 128,270 | 130,466 | 0.999 a 1.038 | 0.980 a 1.030 | 1.022 a 1.152 | 5.07 a 5.25 |
| `math.rs` | 189 | 387,589 | 392,109 | 3.170 a 3.236 | 3.200 a 3.235 | 4.091 a 4.375 | 23.94 a 25.52 |
| `integers.rs` | 214 | 1,128,705 | 1,148,522 | 8.534 a 8.668 | 8.452 a 8.633 | 9.606 a 9.875 | 81.23 a 85.45 |

Qué dicen las cifras:

- **Una página preparada responde tan rápido como en la 0.0.3.** Para cada programa, los dos rangos se
  solapan o quedan a menos de 0.01 ms uno del otro.
- **Todos los programas salvo el más pequeño ejecutan entre un 1.2 y un 1.9 por ciento más de
  pasos.** A una llamada que tiene algo que limpiar cuando pasa un pánico le sigue un paso más, el
  salto por encima de su lugar de aterrizaje. El límite de pasos lo cuenta. `fib(27)` y la página más
  pequeña no tienen ninguna llamada así y ejecutan 6,356,207 y 8 pasos como antes.
- **Frente a Rust nativo no cambió nada.** Restando la página más pequeña de la misma ejecución, ocho
  de los programas son de 99 a 263 veces más lentos que sus funciones nativas. La 0.0.3 fue de 96 a
  267 veces más lenta en las mismas ejecuciones. Para los dos programas más pequeños, la diferencia
  entre dos peticiones es de 0.06 a 0.18 ms y demasiado pequeña para medirla bien.

### El primer arranque y el tamaño

| Medición | 0.0.3 | 0.1.0 |
| --- | ---: | ---: |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, tres arranques cada una, por turnos | 14.30 a 14.47 s | 14.26 a 14.48 s |
| Biblioteca estándar preparada en la carpeta de caché | 101,631,104 bytes, 98 MB según los cuenta `du` | 104,683,038 bytes, 100 MB según los cuenta `du` |
| Binario release | 757,920 bytes en el checkout, 758,008 bytes una vez instalado | 902,376 bytes |
| `cargo build --release` desde un directorio target limpio | 3.41 s | 3.89 s |
| `cargo test` con la biblioteca estándar ya preparada | 38 pruebas, unos 26 s | 45 pruebas, unos 26 s |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 30.8 a 31.0 MiB | 34.3 a 36.2 MiB |
| Memoria residente del servidor después de ellas | 28.8 a 28.9 MiB | 34.4 a 36.3 MiB |

El primer arranque tarda lo mismo que antes, aunque la biblioteca contiene ahora el crate `test`. El
binario es un 19 por ciento más grande. La memoria residente del servidor es de 3 a 8 MiB más alta. Un
programa preparado es más grande que antes, porque lleva consigo las funciones de biblioteca de un
pánico, unas 900. No se midió qué parte de la diferencia explica eso. A lo largo de las
2,000 preparaciones, el servidor creció 0.05 KiB por preparación en cada una de las tres ejecuciones,
lo que supone 0.1 MiB en total. El tiempo de compilación y el tiempo de las pruebas de la 0.0.3 son
los que se midieron para su propia sección.

### Preparaciones con cuatro clientes y en una máquina ocupada

```console
$ cargo test --release --test acceptance endurance -- --ignored --nocapture
```

La prueba ignorada `endurance` edita una y otra vez un programa de 196 líneas (`abstractions.rs`) y lo
pide, así que cada petición es una preparación. Se ejecutó tres veces, entre las 00:54 y las 01:25,
con la biblioteca expulsada de la caché de páginas antes de cada ejecución. «Ocupada» significa que un
proceso por procesador, 32 en total, ejecutó un bucle sin fin durante la medición.

| Medición | Muestras por ejecución | Más bajo | Mediana | p95 | Más alto |
| --- | ---: | ---: | ---: | ---: | ---: |
| Primera preparación de un proceso de análisis recién iniciado | 20 | 149.653 a 151.417 | 155.689 a 158.294 | 167.526 a 175.560 | 984.345 a 1041.829 |
| Preparación, un cliente, máquina en reposo | 300 | 38.540 a 39.454 | 41.735 a 41.832 | 48.052 a 48.460 | 61.470 a 63.125 |
| Preparación, cuatro clientes en cuatro páginas, máquina en reposo | 1200 | 35.846 a 36.514 | 42.156 a 42.624 | 50.879 a 52.665 | 62.538 a 70.219 |
| Preparación, un cliente, todos los procesadores ocupados | 300 | 63.875 a 86.790 | 113.953 a 114.878 | 138.090 a 139.015 | 151.893 a 157.964 |
| Preparación, cuatro clientes en cuatro páginas, todos los procesadores ocupados | 1200 | 57.642 a 69.433 | 114.128 a 115.124 | 136.979 a 138.857 | 153.679 a 158.295 |

Qué dicen las cifras:

- **Cuatro clientes no se frenan entre sí.** Cada uno tiene un proceso de análisis propio, y la
  mediana es de 42.2 a 42.6 ms frente a 41.7 a 41.8 ms con un cliente.
- **En una máquina ocupada, una preparación tarda de 2.7 a 2.8 veces más tiempo,** de 114 a 115 ms, y
  la más lenta de las 4,500 tardó 158 ms.
- **La preparación más lenta de todas tardó 1.04 segundos.** Es la primera de cada ejecución, cuando
  la biblioteca no está en la caché de páginas y se lee del disco.
- **Con esto se compara el límite de un análisis.** El valor por defecto de 30 segundos es más de
  28 veces la preparación más lenta de esta medición y más de 180 veces la más lenta en una máquina
  ocupada.
- **Un proceso de análisis recién iniciado necesita de 156 a 158 ms para su primera preparación de
  este programa,** frente a 42 ms para cada una de las siguientes. Primero traduce las funciones de
  biblioteca de un pánico y después, por primera vez, las que el programa alcanza.

### Memoria a lo largo de muchas preparaciones

La hoja de ruta pedía la memoria del servidor y de todos los procesos de análisis a lo largo de muchas
ediciones. Tres mediciones responden a ello. Todas leen el tamaño residente de cada proceso, y su
memoria anónima de `/proc/<pid>/smaps_rollup`, que es la memoria que un proceso no comparte con
archivos ni con otros procesos.

**La medición `endurance`,** tres ejecuciones: 5,001 preparaciones de una página con un cliente, y
después 20,004 preparaciones de cuatro páginas con cuatro clientes. En MiB:

| Preparaciones | Clientes | Servidor | Procesos de análisis | Cada proceso de análisis | Todos los procesos juntos | Memoria anónima de todos los procesos |
| ---: | ---: | ---: | ---: | --- | ---: | ---: |
| 0 | 1 | 27.5 a 27.6 | 1 | 122.9 a 124.1 | 150.5 a 151.6 | 26.9 a 27.2 |
| 1 | 1 | 31.1 | 1 | 117.2 a 117.4 | 148.2 a 148.5 | 55.4 a 55.8 |
| 1,001 | 1 | 34.5 | 1 | 126.3 a 126.4 | 160.8 a 160.9 | 67.8 a 67.9 |
| 3,001 | 1 | 34.5 | 1 | 126.4 a 126.5 | 160.9 a 161.0 | 67.9 a 68.0 |
| 5,001 | 1 | 34.5 | 1 | 126.5 | 161.0 | 67.9 a 68.0 |
| 4 | 4 | 40.8 a 40.9 | 4 | 106.1 a 117.4 | 477.0 a 487.9 | 178.2 a 189.5 |
| 4,004 | 4 | 46.2 a 49.5 | 4 | 120.3 a 156.9 | 586.7 a 618.3 | 286.9 a 318.8 |
| 12,004 | 4 | 49.2 a 50.5 | 4 | 132.4 a 157.1 | 617.3 a 641.3 | 317.4 a 341.8 |
| 20,004 | 4 | 45.3 a 52.7 | 4 | 131.5 a 157.1 | 613.2 a 658.3 | 313.2 a 358.3 |

**Una ejecución más larga,** porque la tercera ejecución de `endurance` subió de bloque en bloque
(587, 611, 630, 644 y 658 MiB) y 20,004 preparaciones no podían mostrar dónde termina eso. Un script
hizo las mismas ediciones con cuatro clientes en cuatro páginas durante 100,000 preparaciones, en
1,010 segundos, y leyó la memoria cada 4,000. La 0.0.3 ejecutó lo mismo durante 20,000 preparaciones.
En MiB:

| Preparaciones | 0.0.3, todos los procesos juntos | 0.1.0, servidor | 0.1.0, cada proceso de análisis | 0.1.0, todos los procesos juntos | 0.1.0, memoria anónima |
| ---: | ---: | ---: | --- | ---: | ---: |
| 4,000 | 526.7 | 50.1 | 132.3 a 151.7 | 612.6 | 312.7 |
| 20,000 | 610.3 | 52.6 | 132.6 a 152.0 | 637.7 | 337.8 |
| 40,000 | no se ejecutó | 53.9 | 135.9 a 152.8 | 645.2 | 345.1 |
| 60,000 | no se ejecutó | 52.4 | 132.6 a 153.5 | 623.1 | 323.1 |
| 80,000 | no se ejecutó | 50.1 | 149.9 a 153.6 | 658.1 | 358.0 |
| 100,000 | no se ejecutó | 51.6 | 144.4 a 151.9 | 644.4 | 344.3 |
| El más bajo y el más alto de las 25 lecturas | | 47.5 a 53.9 | 132.3 a 153.7 | 612.6 a 660.1 | 312.7 a 360.0 |

**Muchas páginas,** porque un proceso de análisis conserva funciones de biblioteca traducidas para
cada una de las últimas dieciséis páginas que preparó, y el servidor conserva el programa preparado de
cada página. Un script sirvió una carpeta de 24 páginas, construidas a partir de nueve de los
programas de prueba, pidió cada página una vez y después editó y pidió cada página dos veces más, todo
con un cliente y por tanto con un proceso de análisis. Memoria anónima en MiB:

| Páginas preparadas | 0.0.3, proceso de análisis | 0.0.3, servidor | 0.1.0, proceso de análisis | 0.1.0, servidor |
| ---: | ---: | ---: | ---: | ---: |
| 1 | 20.8 | 5.4 | 45.1 | 6.9 |
| 4 | 35.4 | 8.8 | 62.3 | 15.2 |
| 8 | 40.5 | 13.9 | 74.3 | 26.1 |
| 16 | 71.4 | 24.2 | 99.3 | 49.2 |
| 24 | 74.6 | 33.6 | 108.0 | 71.3 |
| 24, después de editar cada página una vez | 74.6 | 37.7 | 127.9 | 78.5 |
| 24, después de editar cada página dos veces | 70.9 | 38.0 | 130.4 | 79.3 |

Qué dicen las cifras:

- **Una página, editada 5,000 veces, no cuesta memoria.** Tras las primeras mil preparaciones, el
  servidor se queda en 34.5 MiB y el proceso de análisis entre 126.3 y 126.5 MiB.
- **Con cuatro clientes, la memoria se mueve dentro de una franja y no sale de ella.** A lo largo de
  100,000 preparaciones, todos los procesos juntos tuvieron entre 613 y 660 MiB, y la última lectura,
  644 MiB, es más baja que la de después de 36,000. Cada proceso de análisis se mueve entre 132 y
  154 MiB, en las tres ejecuciones de `endurance` hasta 157 MiB. La subida en la tercera ejecución de
  `endurance` era el camino de entrada a esa franja.
- **La mayor parte de esa memoria es del compilador, no de Rusterpret.** La 0.0.3, que no conserva
  nada entre preparaciones, tuvo de 527 a 610 MiB en la misma ejecución y seguía subiendo tras
  20,000 preparaciones. La 0.1.0 necesita de 27 a 86 MiB más.
- **Un proceso de análisis de la 0.1.0 tiene de unos 25 a 60 MiB propios más que uno de la 0.0.3,**
  según el número de páginas: 45 MiB frente a 21 MiB con una página, 130 MiB frente a 71 MiB con
  24 páginas editadas todas dos veces. Con 24 páginas llegó a 128 MiB después de editar cada página
  una vez y a 130 MiB después de la segunda vez, así que se estabiliza: conserva las funciones de
  biblioteca de dieciséis páginas como máximo.
- **El servidor necesita 2.8 MiB por cada página preparada, frente a 1.2 MiB en la 0.0.3.** Con
  24 páginas eso son 71 MiB en lugar de 34 MiB. Ahora un programa preparado lleva consigo las
  funciones de biblioteca de un pánico, unas 900, y cada página tiene un programa propio. Un sitio de
  cien páginas que se hubieran abierto todas necesitaría unos 280 MiB en el servidor. Eso se calculó,
  no se midió.
- **No se midió:** más de cuatro clientes, más de 24 páginas y una ejecución de varias horas.

## 0.0.3

Medido el 2026-11-28 en la máquina con Linux descrita en la 0.0.2, con la misma toolchain. La 0.0.3
tiene un nuevo núcleo del intérprete e interpreta la biblioteca estándar desde su propio MIR (consulta
[`CHANGELOG.md`](CHANGELOG.md)).

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`. La máquina se reinició con este kernel a las 17:40, después de las mediciones de la 0.0.2 de más abajo |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo, binario de 757,680 bytes para las ejecuciones de las tablas y de 757,920 bytes tal como se publica (consulta «El binario publicado») |
| Límites | 100,000,000 de pasos, 1,000 llamadas anidadas, una pila de 4 MiB y un heap de 64 MiB por petición |
| Carga | en reposo: un script iniciaba cada ejecución solo cuando la carga media del último minuto estaba por debajo de 0.6. Fue de 0.52 a 0.55 al inicio de las tres ejecuciones y de 0.99 a 1.12 al final, lo cual es el propio benchmark |
| Reloj del procesador | regulador `schedutil` con `acpi-cpufreq`: el procesador baja su frecuencia de reloj cuando no tiene nada que hacer |

Cada tabla da el valor más bajo y el más alto de tres ejecuciones, en milisegundos salvo que una
columna indique otra cosa. Las tres ejecuciones tuvieron lugar entre las 18:28 y las 18:36. Después de
ellas se hizo un cambio, y la sección «El binario publicado» lo mide.

### El reinicio cambió la máquina

La máquina se reinició a las 17:40 con un kernel nuevo. Por eso la 0.0.2 se midió de nuevo después del
reinicio, entre las 17:47 y las 17:49. La misma compilación que se midió antes del reinicio se había
vuelto más lenta en todo lo que hace el compilador:

| Mediana de la 0.0.2 | Antes del reinicio, Linux 7.0.0-43 | Después del reinicio, Linux 7.0.0-44 |
| --- | ---: | ---: |
| Primera petición de un proceso recién iniciado | 13.155 a 13.957 | 17.011 a 17.190 |
| Petición tras una edición, programa de 7 líneas | 4.682 a 4.879 | 5.848 a 6.068 |
| Petición tras una edición, programa de 59 líneas | 5.921 a 5.984 | 7.092 a 7.118 |
| Petición tras una edición, error de tipos | 9.092 a 9.320 | 11.647 a 11.796 |
| Petición sobre una versión reutilizada | 0.126 a 0.156 | 0.128 a 0.171 |
| Petición `fib(27)`, interpretada | 77.974 a 81.010 | 80.462 a 80.860 |

Una preparación tarda entre un 19 y un 29 por ciento más que antes del reinicio. Las peticiones que no
preparan nada no cambiaron. No se buscó la causa. Todo lo que sigue compara solo mediciones tomadas
después del reinicio. La sección de la 0.0.2 conserva sus cifras tal como se midieron.

### Peticiones en la 0.0.3

| Medición | Muestras por ejecución | Mediana 0.0.2 | p95 0.0.2 | Mediana 0.0.3 | p95 0.0.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 5.888 a 5.992 | 6.083 a 6.189 | 6.329 a 6.458 | 9.749 a 10.660 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 17.011 a 17.190 | 17.862 a 22.815 | 32.701 a 33.520 | 43.471 a 49.473 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.128 a 0.171 | 0.154 a 0.203 | 0.133 a 0.148 | 0.169 a 0.183 |
| Petición tras una edición, programa de 7 líneas | 300 | 5.848 a 6.068 | 6.867 a 8.188 | 18.119 a 18.336 | 18.952 a 19.774 |
| Petición tras una edición, programa de 59 líneas | 300 | 7.092 a 7.118 | 7.538 a 9.873 | 19.703 a 20.139 | 20.534 a 26.322 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 11.647 a 11.796 | 12.255 a 18.337 | 9.427 a 9.622 | 10.066 a 14.196 |
| Petición tras una edición, programa de 196 líneas (`abstractions.rs`) | 300 | no puede ejecutarlo | no puede ejecutarlo | 55.143 a 55.420 | 59.912 a 61.209 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas (`examples/vorgaenge`) | 300 | no puede ejecutarlo | no puede ejecutarlo | 32.424 a 32.726 | 35.773 a 36.699 |
| Petición `fib(27)`, interpretada | 30 | 80.462 a 80.860 | 82.078 a 82.330 | 34.144 a 34.922 | 35.464 a 46.583 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas, tras 300 ms de calentamiento | 300 | no se midió así | no se midió así | 0.568 a 0.601 | 0.575 a 0.631 |
| Petición detenida por el límite de pasos (diez veces más pasos en la 0.0.3) | 10 | 102.567 a 107.540 | 112.162 a 114.116 | 523.460 a 525.655 | 534.268 a 566.413 |

La petición individual más lenta tras una edición tardó de 27 a 34 ms para los dos programas pequeños,
de 44 a 52 ms para la página con su módulo y de 68 a 72 ms para el programa de 196 líneas.

Qué dicen las cifras:

- **Interpretar es de 2.3 a 2.4 veces más rápido.** `fib(27)` necesita 6,356,207 pasos en lugar de
  7,627,449 y se ejecuta a entre 182.8 y 186.9 millones de pasos por segundo en lugar de 94.5 a 94.9.
  El binario publicado es un poco más lento aquí, consulta «El binario publicado».
- **Frente a Rust nativo, `fib(27)` es de 57 a 61 veces más lento, no de 29 a 30 veces.** En el
  binario publicado es de 62 a 66 veces. Un texto anterior de esta sección decía de 29 a 30. El benchmark había cronometrado la función nativa treinta
  veces justo después de esperar al servidor, cuando el procesador había bajado su frecuencia de reloj,
  y midió 1.1 ms. Tras 300 ms de calentamiento, la misma función tarda de 0.568 a 0.601 ms. El tiempo
  nativo de la 0.0.2 se tomó del mismo modo y salió entre 0.510 y 1.150 ms en sus tres ejecuciones. Con
  el tiempo nativo de esta tabla, la 0.0.2 es de 134 a 142 veces más lenta que Rust nativo, no de 65 a
  74 veces. Los 65x a 75x de la 0.0.1, más abajo, se midieron del mismo modo en un Mac y no pueden
  comprobarse de nuevo.
- **La primera petición tras una edición es de 3.0 a 3.1 veces más lenta que en la 0.0.2 y no cumple
  el primer objetivo de la hoja de ruta,** un percentil 95 de 15 ms como máximo. Para la página de
  7 líneas es de 19.0 a 19.8 ms, para la página con un módulo de 35.8 a 36.7 ms y para un programa de
  196 líneas de 59.9 a 61.2 ms. Una medición dentro del proceso de análisis, tomada antes del reinicio,
  mostró adónde va el tiempo: de 15 a 19 ms para la página de 7 líneas, entre 10 y 12 ms eran la
  traducción de 109 funciones, de las que unas cien pertenecen a la biblioteca estándar y son las
  mismas para todas las páginas. Conservar las funciones de biblioteca traducidas entre preparaciones
  es el siguiente trabajo en el intérprete.
- **Un archivo con un error de tipos se responde más rápido que un archivo que compila,** porque no se
  traduce nada. También es más rápido que en la 0.0.2. No se buscó el motivo de eso.
- **Una petición de la página preparada de 7 líneas tarda lo mismo que antes.**
- **La primera petición tras el arranque tarda 16 ms más,** por la misma razón que la petición tras
  una edición.
- **Una clase más de instrucción costó un 10 por ciento.** La primera corrección para un `Option` de
  un número de 128 bits añadió una instrucción al bucle principal del intérprete. En tres ejecuciones
  con ella, `fib(27)` tardó de 37.171 a 37.590 ms, de 169.8 a 171.6 millones de pasos por segundo.
  Después la corrección se construyó con instrucciones que ya existían, y a continuación vinieron las
  tres ejecuciones de la tabla.

### El binario publicado

Después de las ejecuciones de la tabla, la traducción recibió tres comprobaciones que rechazan `f16` y
`f128` (consulta el registro de cambios). No tocan ni el intérprete ni el camino de una petición
preparada, y el binario creció de 757,680 a 757,920 bytes. Después el benchmark se ejecutó otras tres
veces sobre ese binario, entre las 19:15 y las 19:23, con una carga media de 0.52 a 0.54 al inicio de
las ejecuciones. Las medianas:

| Medición | Ejecuciones de la tabla | Binario publicado |
| --- | ---: | ---: |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 0.133 a 0.148 | 0.135 a 0.153 |
| Petición tras una edición, programa de 7 líneas | 18.119 a 18.336 | 18.047 a 18.243 |
| Petición tras una edición, programa de 196 líneas | 55.143 a 55.420 | 54.881 a 55.208 |
| Petición tras una edición de un módulo, página y módulo de 101 líneas | 32.424 a 32.726 | 32.409 a 32.577 |
| Petición `fib(27)`, interpretada | 34.144 a 34.922 | 35.294 a 35.854 |
| `fib(27)` en Rust nativo, tras 300 ms de calentamiento | 0.568 a 0.601 | 0.542 a 0.565 |
| Petición de `examples/vorgaenge`, preparada | 0.281 a 0.300 | 0.281 a 0.306 |
| Petición de `collections.rs`, preparada | 0.998 a 1.033 | 1.010 a 1.014 |

En seis de las siete peticiones los dos rangos se solapan. El `fib(27)` interpretado es la excepción:
es un 3 por ciento más lento en las ejecuciones sobre el binario publicado, lo que supone de 178.0 a
180.9 millones de pasos por segundo, de 62 a 66 veces más lento que la función nativa de las mismas
ejecuciones y de 2.2 a 2.3 veces más rápido que la 0.0.2. Una comparación directa de los dos binarios, cinco bloques alternos de
40 peticiones cada uno, dio de 33.1 a 34.0 ms para el binario de la tabla y de 33.9 a 34.5 ms para el
publicado, una diferencia de entre un 1 y un 4 por ciento. El intérprete es el mismo código fuente en
ambos. Las compilaciones del mismo bucle difieren en un pequeño porcentaje según la colocación de su
código máquina, y las demás series de esta tarde muestran lo mismo: de 33.4 a 34.1 ms a las 18:05 y de
34.1 a 34.9 ms a las 18:28.

### Páginas normales en la 0.0.3

`fib(27)` solo llama y suma. Esta tabla mide los programas de prueba del proyecto y el ejemplo de
aceptación, cada uno como página preparada con `x=39` y como la misma función compilada de forma nativa
dentro del proceso de pruebas. Cada uno se cronometra 2,000 veces por ejecución tras 300 ms de
calentamiento. Los tiempos nativos están en microsegundos.

| Programa | Líneas | Pasos por petición | Mediana de la petición | p95 de la petición | Mediana nativa, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, la página más pequeña | 7 | 8 | 0.153 a 0.178 | 0.181 a 0.195 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 0.206 a 0.236 | 0.222 a 0.303 | 0.33 a 0.35 |
| `examples/vorgaenge`, página y módulo | 101 | 9,354 | 0.281 a 0.300 | 0.353 a 0.486 | 0.50 a 0.54 |
| `abstractions.rs` | 196 | 24,777 | 0.347 a 0.362 | 0.439 a 0.586 | 1.30 a 1.34 |
| `shapes.rs` | 169 | 25,689 | 0.345 a 0.381 | 0.443 a 0.578 | 1.69 a 1.74 |
| `numbers.rs` | 72 | 34,769 | 0.424 a 0.431 | 0.484 a 0.501 | 1.88 a 1.91 |
| `system.rs` | 101 | 38,533 a 38,729 | 0.458 a 0.492 | 0.497 a 0.542 | 1.28 a 1.33 |
| `details.rs` | 212 | 81,428 | 0.789 a 0.790 | 0.921 a 0.938 | 4.22 a 4.62 |
| `collections.rs` | 127 | 128,270 | 0.998 a 1.033 | 1.109 a 1.140 | 5.33 a 5.36 |
| `math.rs` | 189 | 387,589 | 3.259 a 3.271 | 4.090 a 4.498 | 24.33 a 25.57 |
| `integers.rs` | 214 | 1,128,705 | 8.602 a 8.677 | 9.682 a 9.921 | 83.59 a 87.55 |

Qué dicen las cifras:

- **Una página normal responde en 0.2 a 1.0 ms.** Los dos programas que existen para llamar a cada
  operación numérica, `math.rs` e `integers.rs`, tardan 3.3 y de 8.6 a 8.7 ms.
- **Unos 0.15 ms de cada petición no son el programa.** Eso es la página más pequeña, que ejecuta
  8 pasos: la conexión, su hilo y el intercambio HTTP.
- **Aquí el código interpretado es de unas 100 a 250 veces más lento que el código nativo.** Restando la
  página más pequeña de la misma ejecución, interpretar cuesta de 0.18 a 0.86 ms para seis de los
  programas, 3.1 ms para `math.rs` y de 8.4 a 8.5 ms para `integers.rs`. Eso es de 97 a 160 veces el
  tiempo nativo para siete programas y de 227 a 255 veces para `system.rs`. Para los dos programas más
  pequeños, `waiting.rs` y el ejemplo de aceptación, la diferencia entre dos peticiones es de 0.03 a
  0.15 ms y demasiado pequeña para medirla bien: da de 80 a 294 veces. Las funciones nativas se
  compilan con optimizaciones y sin comprobaciones de desbordamiento, y el intérprete comprueba cada
  cálculo.
- **Un paso no es siempre el mismo trabajo.** Tras la misma resta, los ocho programas más grandes se
  ejecutan a entre 114 y 152 millones de pasos por segundo, `fib(27)` a entre 178 y 187 millones.
  Copian texto y valores más grandes, algo que `fib(27)` nunca hace.

### Las peticiones conservan su memoria

La tabla de páginas normales se midió por primera vez entre las 17:50 y las 17:56, y mostró que la
memoria de una petición solo la reutilizaban las páginas que nunca reservan memoria (consulta el
registro de cambios). Las medianas de tres ejecuciones antes y después de la corrección:

| Programa | Antes | Después |
| --- | ---: | ---: |
| `doubled.rs`, la página más pequeña | 0.127 a 0.156 | 0.153 a 0.178 |
| `waiting.rs` | 0.471 a 0.488 | 0.206 a 0.236 |
| `examples/vorgaenge`, página y módulo | 0.583 a 0.584 | 0.281 a 0.300 |
| `abstractions.rs` | 0.617 a 0.627 | 0.347 a 0.362 |
| `shapes.rs` | 0.612 a 0.620 | 0.345 a 0.381 |
| `numbers.rs` | 0.699 a 1.197 | 0.424 a 0.431 |
| `system.rs` | 0.728 a 0.735 | 0.458 a 0.492 |
| `collections.rs` | 1.274 a 1.275 | 0.998 a 1.033 |

Cada página que usa el heap responde de 0.23 a 0.30 ms antes. La página más pequeña no usa el heap y no
cambió: sus dos rangos proceden de seis ejecuciones del mismo camino de código. `numbers.rs` había
medido 0.699 ms en una ejecución y 1.182 y 1.197 ms en las otras dos. Eso no se explicó, y ha
desaparecido con la corrección.

### Memoria, tamaño y preparación en la 0.0.3

| Medición | 0.0.2 | 0.0.3 |
| --- | ---: | ---: |
| Memoria residente del servidor antes de otras 2,000 preparaciones, después del reinicio | 27.7 a 27.8 MiB | 31.0 a 31.1 MiB |
| Memoria residente del servidor después de ellas | 27.7 a 27.8 MiB | 28.9 a 29.0 MiB |
| Lo mismo antes del reinicio | 82.2 a 82.3 MiB | 82.9 a 83.5 MiB |
| Binario release | 403,256 bytes | 757,920 bytes |
| `cargo build --release` desde un directorio target limpio | 1.95 s | 3.41 s |
| Compilación del programa y del programa de pruebas, debug, desde un directorio target limpio | 4.32 s | 6.68 s |
| Primer arranque con una carpeta de caché vacía hasta que se imprime la dirección, lo que prepara la biblioteca estándar | no hace falta | 14.4 a 14.6 s en cuatro arranques |
| Biblioteca estándar preparada en la carpeta de caché | ninguna | 98 MB |
| `cargo test` con la biblioteca estándar ya preparada | 29 pruebas, unos 5.5 s | 38 pruebas, unos 26 s |

La memoria residente del servidor dice poco. La misma compilación midió 83 MiB antes del reinicio y de
29 a 31 MiB después. Una lectura de `/proc/<pid>/smaps_rollup` con el ejemplo de aceptación preparado
muestra por qué: de 29.0 MiB residentes, 23.6 MiB son páginas de la biblioteca del compilador, que el
servidor comparte con el proceso de análisis y que el kernel mapea como le parece, y 5.0 MiB son
propios del servidor. Después de 1,000 peticiones la lectura era la misma. El proceso de análisis tenía
85.3 MiB residentes, 18.0 MiB de ellos propios. El servidor no crece a lo largo de 2,000 preparaciones.
La memoria de los procesos de análisis a lo largo de muchas preparaciones se mide con la siguiente
versión. Los dos tiempos de compilación de la 0.0.2 se midieron antes del reinicio.

### Ejecuciones anteriores de la 0.0.3 en una máquina en uso

Las tres primeras ejecuciones de la 0.0.3 tuvieron lugar antes del reinicio, sobre el código anterior a
las correcciones de arriba, mientras una segunda sesión trabajaba en la máquina (carga media de 1.3 a
3.2). Se conservan como registro. Las columnas de la 0.0.2 son sus mediciones de antes del reinicio.

| Medición | Muestras por ejecución | Mediana 0.0.2 | p95 0.0.2 | Mediana 0.0.3 | p95 0.0.3 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 4.975 a 5.074 | 5.050 a 7.459 | 5.198 a 5.353 | 5.562 a 8.458 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 13.155 a 13.957 | 13.636 a 18.183 | 27.237 a 28.976 | 29.169 a 31.605 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.126 a 0.156 | 0.166 a 0.186 | 0.151 a 0.156 | 0.177 a 0.179 |
| Petición tras una edición, programa de 7 líneas | 300 | 4.682 a 4.879 | 5.970 a 6.266 | 15.897 a 16.516 | 17.431 a 23.098 |
| Petición tras una edición, programa de 59 líneas | 300 | 5.921 a 5.984 | 6.420 a 6.968 | 17.785 a 18.049 | 18.680 a 22.970 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 9.092 a 9.320 | 9.935 a 10.076 | 7.829 a 8.596 | 9.150 a 12.465 |
| Petición `fib(27)`, interpretada | 30 | 77.974 a 81.010 | 81.983 a 82.229 | 33.920 a 34.428 | 35.037 a 45.898 |
| Petición detenida por el límite de pasos (diez veces más pasos en la 0.0.3) | 10 | 101.580 a 106.729 | 107.247 a 111.898 | 522.038 a 535.775 | 546.454 a 601.369 |

Otras tres ejecuciones, iniciadas a las 17:29, tuvieron lugar mientras la segunda sesión cargaba los
32 procesadores para una medición propia (carga media de 3.5 a 5.8). Se descartan. Nueve ejecuciones en
reposo después del reinicio, hechas mientras se ampliaba el benchmark, coinciden con la tabla de más
arriba: de 18.0 a 18.4 ms de mediana para la edición del programa de 7 líneas y de 33.2 a 34.2 ms para
`fib(27)`.

En aquellas primeras ejecuciones, una petición de una página preparada había medido al principio de
0.22 a 0.41 ms, porque cada petición le pedía al sistema un bloque de memoria nuevo con una pila de
4 MiB. Después los bloques se conservaron y se reutilizaron, lo que devolvió la página de 7 líneas a
entre 0.151 y 0.156 ms, y solo esa clase de página, como muestra la sección de arriba.

## 0.0.2

Medido el 2026-11-28 en una segunda máquina, una torre con Linux. Las cifras de la 0.0.1, más abajo,
proceden de un Mac y no se pueden comparar con estas. Por eso la 0.0.1 publicada se midió primero de
nuevo en esta máquina, y cada comparación de abajo es entre dos compilaciones en la misma máquina y en
la misma tarde.

| Entorno | Valor |
| --- | --- |
| Máquina | AMD Ryzen 9 3950X, 16 núcleos, 32 hilos, 60 GiB de memoria |
| Sistema | Ubuntu 26.04.1 LTS, Linux 7.0.0-43, `x86_64-unknown-linux-gnu` |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo |
| Límites | 10,000,000 de pasos y 1,000 llamadas anidadas por petición |
| Carga | en reposo: carga media de 0.1 a 1.1, no se ejecutaba nada más |

### El proceso de análisis aparte

El front end del compilador pasó del proceso del servidor a un proceso de análisis de larga vida
(consulta [`CHANGELOG.md`](CHANGELOG.md)). La pregunta era qué cuesta eso para la primera petición tras
una edición. Cada compilación ejecutó el benchmark tres veces, la 0.0.2 sobre su código final. La tabla
da el valor más bajo y el más alto de las tres ejecuciones, en milisegundos.

| Medición | Muestras por ejecución | Mediana 0.0.1 | p95 0.0.1 | Mediana 0.0.2 | p95 0.0.2 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 4.971 a 5.002 | 5.211 a 5.636 | 4.975 a 5.074 | 5.050 a 7.459 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 8.402 a 8.591 | 8.840 a 9.356 | 13.155 a 13.957 | 13.636 a 18.183 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.129 a 0.147 | 0.161 a 0.163 | 0.126 a 0.156 | 0.166 a 0.186 |
| Petición tras una edición, programa de 7 líneas | 300 | 6.100 a 6.312 | 7.223 a 7.629 | 4.682 a 4.879 | 5.970 a 6.266 |
| Petición tras una edición, programa de 59 líneas | 300 | 6.999 a 7.594 | 8.561 a 9.293 | 5.921 a 5.984 | 6.420 a 6.968 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 8.706 a 9.056 | 10.909 a 13.462 | 9.092 a 9.320 | 9.935 a 10.076 |
| Petición `fib(27)`, interpretada | 30 | 75.558 a 76.202 | 77.351 a 77.890 | 77.974 a 81.010 | 81.983 a 82.229 |
| Petición detenida por el límite de pasos | 10 | 95.609 a 101.246 | 103.001 a 106.004 | 101.580 a 106.729 | 107.247 a 111.898 |

Los programas son los mismos que para la 0.0.1: `tests/programs/doubled.rs` (7 líneas), `scope.rs`
(59 líneas) y `fib.rs`.

Qué dicen las cifras:

- **La primera petición tras una edición no se volvió más lenta.** Su mediana bajó entre 1.0 y 1.7 ms
  en los dos programas que compilan, y subió entre 0.0 y 0.6 ms en el archivo con un error de tipos.
  Enviar el archivo al otro proceso y recibir el programa traducido cuesta menos de lo que se ahorra:
  el análisis se ejecuta ahora en un hilo que permanece, mientras que la 0.0.1 lo ejecutaba en el hilo
  nuevo de cada conexión. Esa explicación encaja con las cifras y no se midió por separado.
- **La primerísima petición tras el arranque se volvió entre 4.6 y 5.6 ms más lenta.** El proceso de
  análisis se inicia junto con el servidor, y todavía está cargando la biblioteca del compilador cuando
  llega una petición en los primeros milisegundos.
- **Las peticiones individuales más lentas son parecidas.** La más lenta de 300 peticiones tras una
  edición tardó de 15 a 38 ms en la 0.0.2 y de 11 a 28 ms en la 0.0.1. Una serie anterior de tres
  ejecuciones mostró peticiones individuales de hasta 147 ms, pero en ese momento se ejecutaban en la
  máquina una descarga y una descompresión, así que esa serie se descartó y se midió de nuevo.
- **`fib(27)` es entre un 2 y un 7 por ciento más lento.** El bucle del intérprete no cambió, salvo por
  un tipo de valor más. No se buscó la causa, porque el intérprete se sustituye en la siguiente
  versión.

### Memoria con el proceso aparte

| Medición | 0.0.1 | 0.0.2 |
| --- | ---: | ---: |
| Memoria residente del servidor antes de otras 2,000 preparaciones | 134.1 a 141.4 MiB | 82.2 a 82.3 MiB |
| Memoria residente del servidor después de otras 2,000 preparaciones | 136.1 a 148.7 MiB | 82.2 a 82.3 MiB |
| Crecimiento del servidor por preparación | -1.71 a 3.75 KiB | 0.00 KiB |
| Binario release | 329,696 bytes | 403,256 bytes |

El servidor ya no crece con las preparaciones, porque la memoria del compilador pertenece ahora al
proceso de análisis. La memoria del propio proceso de análisis **todavía no se ha medido**: una única
lectura durante una ejecución mostró 198 MiB residentes para un proceso de análisis. Queda abierto si
crece a lo largo de muchas preparaciones.

### Compilación y tamaño en Linux

| Medición | Resultado |
| --- | ---: |
| `cargo build --release` desde un directorio target limpio | 1.95 s |
| Compilación del programa y del programa de pruebas, debug, desde un directorio target limpio | 4.32 s |
| Binario release `target/release/rusterpret` | 403,256 bytes |
| Toolchain `nightly-2026-11-14` con los componentes que necesita Rusterpret, en disco | 1.4 GB |
| `cargo test`, 29 pruebas | unos 5.5 s |

## 0.0.1

Medido el 2026-11-28.

| Entorno | Valor |
| --- | --- |
| Máquina | MacBook Pro `Mac17,6`, Apple M5 Max, 18 núcleos, 64 GB |
| Sistema | macOS 27.0.1 (26A434) |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Compilación | perfil `release` con los valores por defecto de cargo |
| Límites | 10,000,000 de pasos y 1,000 llamadas anidadas por petición |
| Carga | **no estaba en reposo**: la máquina estaba en uso interactivo (navegador, carga media de 4 a 7.5) |

Como la máquina estaba en uso, estas cifras son un registro honesto de ese día y una línea base
prudente. Sigue pendiente una ejecución en una máquina en reposo.

### Peticiones, una ejecución antes de páginas y sitios

| Medición | Muestras | Mín. ms | Mediana ms | p95 ms | Máx. ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 15.796 | 16.533 | 17.556 | 28.724 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 5.465 | 5.942 | 6.489 | 6.880 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.133 | 0.161 | 0.185 | 2.557 |
| Petición tras una edición, programa de 7 líneas | 300 | 2.178 | 2.477 | 2.966 | 8.784 |
| Petición tras una edición, programa de 59 líneas | 300 | 2.896 | 3.292 | 3.709 | 4.933 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 4.047 | 4.804 | 5.992 | 7.077 |
| Petición `fib(27)`, interpretada | 30 | 19.676 | 20.067 | 21.108 | 21.276 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas | 30 | 0.262 | 0.269 | 0.321 | 0.325 |
| Petición detenida por el límite de pasos | 10 | 25.815 | 26.573 | 30.033 | 30.033 |

«Petición tras una edición» significa: el contenido del archivo cambió, así que esta petición lee el
archivo, ejecuta el front end del compilador (análisis sintáctico, comprobación de tipos, comprobación
de préstamos), traduce el MIR y después interpreta. Los programas son `tests/programs/doubled.rs`
(7 líneas), `scope.rs` (59 líneas) y `fib.rs`.

### Peticiones con páginas y sitios

Después de añadir páginas y sitios, el intérprete conoce texto, tuplas y referencias, y sus valores se
hicieron más grandes. El benchmark se ejecutó tres veces sobre el código final de la 0.0.1, de nuevo en
una máquina en uso (carga media de 3.4 a 3.6). Una ejecución completa:

| Medición | Muestras | Mín. ms | Mediana ms | p95 ms | Máx. ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Desde el arranque del proceso hasta que el puerto está abierto | 20 | 17.806 | 18.663 | 19.298 | 260.485 |
| Primera petición de un proceso recién iniciado (incluye la primera preparación) | 20 | 6.285 | 6.600 | 6.679 | 6.788 |
| Petición sobre una versión reutilizada, programa de 7 líneas, `x=7` | 5000 | 0.132 | 0.150 | 0.182 | 2.953 |
| Petición tras una edición, programa de 7 líneas | 300 | 2.397 | 2.921 | 3.575 | 12.588 |
| Petición tras una edición, programa de 59 líneas | 300 | 3.306 | 3.713 | 4.268 | 6.752 |
| Petición tras una edición, error de tipos (la respuesta es el diagnóstico) | 300 | 4.571 | 5.190 | 5.815 | 6.338 |
| Petición `fib(27)`, interpretada | 30 | 21.188 | 21.646 | 22.030 | 23.394 |
| `fib(27)` en Rust nativo, mismo archivo, dentro del proceso de pruebas | 30 | 0.281 | 0.284 | 0.329 | 0.336 |
| Petición detenida por el límite de pasos | 10 | 27.896 | 28.239 | 32.016 | 32.016 |

Las medianas de las tres ejecuciones:

| Medición | Mediana más baja | Mediana más alta |
| --- | ---: | ---: |
| Petición sobre una versión reutilizada | 0.150 ms | 0.161 ms |
| Petición tras una edición, programa de 7 líneas | 2.921 ms | 3.295 ms |
| Petición `fib(27)`, interpretada | 21.345 ms | 21.646 ms |
| Petición detenida por el límite de pasos | 28.060 ms | 28.239 ms |
| Ralentización frente a Rust nativo para `fib(27)` | 75x | 76x |
| Velocidad del intérprete | 355 millones de pasos por segundo | 360 millones de pasos por segundo |
| Crecimiento de memoria por preparación | 0.24 KiB | 1.58 KiB |

`fib(27)` sigue necesitando 7,627,449 pasos. Interpretarlo se volvió aproximadamente un 7 por ciento
más lento que en las ejecuciones anteriores a páginas y sitios, y el límite de pasos se alcanza ahora al
cabo de unos 28 ms. El único arranque de 260 ms es un valor atípico aislado entre veinte. No se
reprodujo y no se deriva nada de él.

### Dispersión entre ejecuciones antes de páginas y sitios

Ese día se hicieron ocho ejecuciones. Las medianas de cada ejecución:

| Medición | Mediana más baja | Mediana más alta | Observación |
| --- | ---: | ---: | --- |
| Petición sobre una versión reutilizada | 0.076 ms | 0.175 ms | siete ejecuciones entre 0.159 y 0.175 ms, una ejecución con 0.076 ms |
| Petición tras una edición, programa de 7 líneas | 2.079 ms | 3.732 ms | |
| Petición `fib(27)`, interpretada | 18.635 ms | 21.634 ms | |
| `fib(27)` nativo | 0.261 ms | 0.289 ms | |
| Petición detenida por el límite de pasos | 24.502 ms | 27.890 ms | |
| Crecimiento de memoria por preparación | 0.02 KiB | 1.43 KiB | memoria residente de 69 a 72 MiB en las cuatro ejecuciones en las que se anotó |

Las tres primeras ejecuciones usaron el código anterior a los dos últimos cambios del día (dirección
raíz, cierre silencioso de las conexiones sin usar). El camino de la petición que se mide es el mismo.

La única ejecución con 0.076 ms para una petición reutilizada no tiene explicación. Queda registrada,
pero no se deriva nada de ella. La causa más probable es la carga variable de la máquina, y eso no se
verificó.

### Valores derivados

| Valor | Resultado | Calculado a partir de |
| --- | ---: | --- |
| Peticiones por segundo, un cliente, versión reutilizada | 5,700 a 6,300 | 1 / mediana de una petición reutilizada, siete de ocho ejecuciones |
| Lo que cuesta preparar el programa de 7 líneas tras una edición | 2 a 3.6 ms | mediana tras una edición menos mediana reutilizada |
| Pasos del intérprete para `fib(27)` | 7,627,449 | cabecera `X-Rusterpret-Steps` |
| Velocidad del intérprete | 355 a 411 millones de pasos por segundo | pasos / (mediana de la petición `fib(27)` menos mediana de la petición reutilizada) |
| Ralentización frente a Rust nativo para `fib(27)` | 65x a 75x | tiempo interpretado / mediana nativa |
| Tiempo máximo que una petición descontrolada puede ocupar un hilo | 25 a 28 ms | mediana de la petición detenida por el límite de pasos |

### Memoria

La memoria residente se lee con `ps -o rss=` antes y después de otras 2,000 preparaciones del programa
de 59 líneas dentro del mismo proceso del servidor. En la ejecución mostrada arriba pasó de 69.0 MiB a
71.8 MiB (1.43 KiB por preparación, el valor más alto del día). En las ocho ejecuciones, el
crecimiento estuvo entre 0.02 y 1.43 KiB por preparación. El valor se mueve entre ejecuciones sin una
tendencia, así que no hay indicios de una fuga por preparación. Todavía no se han medido ejecuciones
de más de 2,000 preparaciones.

### Compilación y tamaño

| Medición | Resultado |
| --- | ---: |
| `cargo build --release` desde un directorio target limpio | 4.07 s |
| Compilación del programa y del programa de pruebas, debug, desde un directorio target limpio | 2.23 s |
| Binario release `target/release/rusterpret` | 243,776 bytes |
| `cargo build --release` desde un directorio target limpio, con páginas y sitios | 1.64 s |
| Binario release con páginas y sitios | 332,640 bytes |
| Toolchain `nightly-2026-11-14` con todos los componentes en disco | 1.0 GB |
| `cargo test`, 20 pruebas | unos 5 s |
| Tamaño del código fuente | 1 archivo de programa, 1 archivo de pruebas, 0 dependencias de crates.io |

Los dos tiempos de compilación se midieron antes de los últimos cambios del día y no se repitieron
después.

El binario es pequeño porque el compilador no está dentro. Rusterpret carga `librustc_driver` desde la
toolchain instalada al arrancar. Esa es la razón probable de los 16 ms de arranque del proceso y de
los 70 MiB de memoria, pero no se midió por separado.

`cargo test` tarda 5 segundos porque dos pruebas esperan a que venza el tiempo de espera de 5 segundos
de un cliente deliberadamente lento o silencioso. Todas las pruebas se ejecutan en paralelo.

### Ejecución aleatoria en profundidad

`testctl.py` ejecuta las pruebas de comparación y la prueba de peticiones aleatorias con una semilla
nueva y 20,000 rondas cada una (perfiles `nightly` y `full`). En esta máquina eso supone unas 80,000
peticiones en 4 a 7 segundos contra la compilación en modo debug, todas respondidas y todas iguales a
Rust nativo.

### Cómo leer estas cifras

- **Lo que importa es el ciclo de edición.** Guardar un archivo y ver la nueva respuesta cuesta de 2 a
  4 ms en esta máquina, incluido el front end completo del compilador. Una persona no puede
  percibirlo.
- **La comparación con nativo favorece a Rust nativo.** El `fib` nativo lo compila LLVM con
  optimizaciones y, en el perfil release, sin comprobaciones de desbordamiento. Rusterpret comprueba el
  desbordamiento en cada suma y cada resta, como hace una compilación en modo debug. Ese 65x a 75x es
  el precio honesto de interpretar hoy, no una comparación en igualdad de condiciones.
- **El intérprete todavía no está optimizado.** Recorre bloques básicos y copia valores. Hasta ahora
  ninguna medición ha motivado una optimización. Estas cifras son la línea base.
- **Un programa, una máquina, una tarde ajetreada.** `fib(27)` es un microbenchmark con muchas
  llamadas. Dice poco sobre otros programas y nada sobre otras máquinas.
- **Todavía sin medir:** una máquina en reposo, varios clientes a la vez, archivos fuente grandes,
  servidores que llevan mucho tiempo en marcha, otras plataformas.

### Una conclusión errónea, conservada como advertencia

Tras la tercera ejecución, que mostró 0.076 ms para una petición reutilizada en lugar de 0.159 ms,
este archivo afirmaba que las cifras anteriores eran demasiado altas porque el cliente de pruebas
había cerrado primero su lado de envío. Es cierto que el cliente se había corregido entre esas
ejecuciones. Cinco ejecuciones más con el cliente corregido volvieron a mostrar de 0.161 a 0.175 ms,
así que la afirmación era errónea y se eliminó. Lo que el cliente antiguo causaba en realidad era otra
cosa: agotaba los puertos efímeros del cliente en las ejecuciones largas (consulta `CHANGELOG.md`).
