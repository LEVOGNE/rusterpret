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
