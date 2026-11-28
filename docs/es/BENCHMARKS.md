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
