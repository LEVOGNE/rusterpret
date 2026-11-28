# Registro de cambios

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · **Español** · [Français](../fr/CHANGELOG.md) · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

La memoria de desarrollo de Rusterpret. Recoge qué contiene cada versión y también por qué está
construido como está: las decisiones con sus motivos, las medidas de seguridad, los errores cometidos
por el camino y lo que se aprendió de ellos. La versión más reciente va primero. Las fechas tienen el
formato `YYYY-MM-DD`.

Las mediciones van en [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 0.0.3 (2026-11-28)

La 0.0.3 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). No se ha
ejecutado en un Mac, y desde el día de su publicación la máquina con Linux tiene la única copia de
trabajo del proyecto.

La 0.0.3 es el paso de una parte diminuta del lenguaje a Rust normal. Una función con sus propios tipos
de datos, módulos y código de biblioteca se toma tal cual: structs, enums, `match`, referencias,
movimientos y destructores, arrays, slices, `Vec`, `String`, `Option`, `Result` y `?`, genéricos,
traits y objetos trait, closures, iteradores y `for`, `async fn` y `.await`, todos los tipos enteros,
flotantes y `char`, `format!` al completo. El intérprete de la 0.0.1 y la 0.0.2 se sustituyó, no se
amplió.

### Un nuevo núcleo del intérprete

El intérprete de la 0.0.2 conocía diez clases de valores tipados, y un error vino exactamente de ahí:
un tipo con dos representaciones. El nuevo núcleo no tiene valores tipados en absoluto. La memoria es
un bloque de bytes por petición, y un valor es los bytes que el compilador dice que es.

- **La disposición en memoria viene del compilador.** El tamaño, la alineación, los desplazamientos de
  los campos, la etiqueta de un enum y sus nichos se piden a `layout_of`, nunca los decide Rusterpret.
  `Option<&T>` es un único puntero, como en Rust nativo, porque lo calcula el mismo código.
- **Las funciones se traducen por instancia.** Empezando por `run`, cada función alcanzable se traduce
  con sus argumentos genéricos ya sustituidos, como hace la compilación nativa. Las llamadas a métodos
  de traits las resuelve el compilador. Las llamadas a través de `dyn` leen la función de la vtable,
  que es la vtable del propio compilador, copiada en la imagen de memoria.
- **La memoria es plana.** Una página nula, después las constantes, los statics y las vtables, después
  la pila, después el heap. Un puntero es una dirección dentro de ese bloque, y una referencia a una
  variable local es la dirección de su ranura en el marco. Cada acceso se comprueba contra el bloque
  en su conjunto, así que ningún programa puede tocar la memoria del servidor. El acceso a través de
  un puntero salvaje dentro del bloque no se detecta: el comportamiento indefinido no se diagnostica.
- **Las instrucciones trabajan sobre ranuras.** Los operandos son desplazamientos dentro del marco
  actual o dentro de las constantes, así que la mayoría de las operaciones no necesitan aritmética de
  punteros en tiempo de ejecución.

### La biblioteca estándar se ejecuta desde su propio MIR

`Vec`, `String`, `format!`, los iteradores, la ordenación, `BTreeMap`, `HashMap`, `Rc`, `RefCell` y el
análisis de números no son copias hechas para el intérprete. Son la biblioteca estándar, interpretada.

La biblioteca estándar que viene con una toolchain solo lleva MIR para las funciones genéricas e
inline. Por eso Rusterpret prepara la suya una vez: en el primer arranque compila la biblioteca
estándar a partir del componente `rust-src` con `cargo check -Zbuild-std`, con `-Zalways-encode-mir`
para que cada función conserve su MIR, y con `--cfg miri` para que la biblioteca evite el código
específico del procesador. No se genera código máquina. Las dependencias de la biblioteca estándar se
toman de las copias que hay dentro de `rust-src`, así que el paso no necesita red. En la máquina de
pruebas con Linux tarda unos 15 segundos y ocupa 98 MB en la carpeta de caché (`~/.cache/rusterpret`, o
`RUSTERPRET_CACHE`). Ocurre antes de que el servidor responda a su primera petición, nunca durante una
petición.

Lo que el intérprete aporta por sí mismo, y por qué:

| Operación | Por qué no puede venir del MIR de la biblioteca | Comprobado contra Rust nativo por |
| --- | --- | --- |
| Reserva de memoria (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`, puesta a cero) | el asignador es una función externa detrás de la biblioteca | cada programa de prueba que usa `Vec` o `String` |
| El final de un pánico (`panic_impl`) | el manejador pertenece al runtime. El mensaje lo sigue produciendo código de la biblioteca: el intérprete llama a `to_string` sobre el `PanicInfo` de la propia biblioteca | mensajes de desbordamiento, división, índice, `unwrap`, `expect`, `assert_eq!`, `unreachable!` |
| Intrínsecos del compilador, unos 60 (tamaños, desplazamientos de punteros, recuento de bits, aritmética saturada, atómicos en un solo hilo, `write_bytes`, `copy`) | por definición no tienen cuerpo | `numbers.rs`, `collections.rs`, `shapes.rs` |
| Funciones matemáticas, 33, cada una para `f64` y para `f32` (`sqrt`, `floor`, `pow`, `sin`, `mul_add`, `powi` y las demás) | la biblioteca llama para ellas a la biblioteca de C o a una rutina del compilador | `math.rs`: todas ellas para ambas anchuras, comparadas bit a bit |
| Bytes aleatorios para `HashMap` (`getrandom`) | una llamada al sistema operativo | `system.rs`, que llena un `HashMap` y un `HashSet` |
| `write` en la salida estándar y en la salida de error estándar | una llamada al sistema operativo. El texto de `println!` va al log del servidor | la prueba de parámetros lee el log |
| `clock_gettime` | una llamada al sistema operativo. Los dos relojes de la biblioteca se responden a partir de la hora del sistema, así que `Instant` retrocede cuando se atrasa el reloj de la máquina | `clock.rs`, y una prueba que compara los segundos que lee una página con el reloj de la prueba |

Todo lo demás que saldría del programa, como abrir un archivo, leer el entorno o iniciar un hilo,
termina la petición con el estado 501 y nombra la función que se alcanzó.

### Los pánicos son los de la propia biblioteca

Un desbordamiento ya no tiene un mensaje escrito por Rusterpret. La comprobación en el MIR llama a la
misma función de biblioteca que en una compilación nativa en modo debug, y la petición termina con lo
que dice esa función:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Las pruebas comparan este mensaje con el mensaje del programa compilado de forma nativa, para cada
entrada en la que Rust nativo entra en pánico. Un pánico termina la petición. No se desenrolla la pila:
los destructores no se ejecutan después de un pánico, y `catch_unwind` ejecuta su closure pero no puede
capturar nada.

### Parámetros por nombre

`run` toma sus parámetros de la dirección por sus nombres. Se aceptan enteros de cualquier anchura
hasta 64 bits, `bool` y `&str`. Un parámetro que falta, un valor fuera del rango de su tipo y un valor
dado dos veces se responden con 400 y una frase que nombra el parámetro y, si falta, un ejemplo con la
dirección de la propia página. Un parámetro que la página no recibe se ignora. `run` puede devolver
cualquier tipo entero, `String` o `&'static str`.

### Varios archivos

Una página puede declarar módulos (`mod records;`) e incluir archivos (`include_str!`). El proceso de
análisis los lee él mismo e informa de cada archivo que leyó y de cada archivo que buscó y no encontró,
cada uno con un hash de su contenido. Antes de reutilizar una página preparada, estos se comparan con
el disco. Así:

- una edición de un módulo compartido vuelve a preparar cada página que lo usa, y ninguna otra
- un archivo de módulo que faltaba y ahora existe se encuentra: el compilador había buscado `later.rs`
  y `later/mod.rs`, ambos se recuerdan como ausentes, y la página se prepara de nuevo cuando aparece
  uno
- un archivo de texto incluido se sigue del mismo modo

### La primera aceptación práctica

`examples/vorgaenge/` es un sitio pequeño: la página `vorgaenge.rs` y el módulo `records.rs` con tres
registros y una función de filtro. La prueba lo sirve, pide `/vorgaenge?status=offen` y espera
exactamente A-101 y A-103, carácter por carácter lo que devuelve la página compilada de forma nativa.
Después cambia A-103 a terminado en `records.rs` mientras el servidor está en marcha, y la siguiente
petición muestra solo A-101. Después escribe un error de tipos en el módulo, espera el diagnóstico del
compilador con el nombre del archivo de módulo, lo repara y espera de nuevo 200, todo contra un único
proceso del servidor.

### Un logotipo

Rusterpret tiene un logotipo: una corona dentada roja alrededor de la letra R, con un prompt de
terminal dentro de la letra. El archivo es `docs/logo.png`, de 512 × 512 píxeles con fondo
transparente, y está al principio del README en los seis idiomas. GitHub lo muestra desde el
repositorio. crates.io no tiene un logotipo propio para un crate: muestra el README de una versión
publicada y carga la imagen desde el repositorio. La página de la 0.0.2 no puede cambiarse, así que
el logotipo aparece en crates.io con la 0.0.3.

### Lo que encontraron las pruebas antes de la publicación

El primer estado completo de la 0.0.3 pasó sus 32 pruebas. Antes de la publicación, cada operación que
el intérprete aporta por sí mismo se comparó con Rust nativo, no solo las que algún programa de prueba
usaba por casualidad, y las peticiones se midieron con páginas normales, no solo con la más pequeña.
Así se encontraron cinco errores y un camino lento. Tres de los errores daban respuestas erróneas con
el estado 200.

- **`f64::powf` daba un resultado erróneo.** `2.0_f64.powf(10.0)` respondía `2.000000473111868` en lugar de `1024`.
  La operación del compilador se llama `powf` para todas las anchuras. El intérprete leía la `f` del
  final de ese nombre como la marca de `f32` y calculaba sobre los cuatro bytes inferiores de ambos
  números.
- **Las funciones matemáticas sobre `f32` daban resultados erróneos.** `2.0_f32.sqrt()` respondía `0`,
  `(-2.0_f32).abs()` respondía `-2` y `2.0_f32.sin()` respondía `2`. Los nombres `sqrt`, `fabs`, `sin`
  y los demás no llevan anchura, y el intérprete tomaba ocho bytes para ellos.
- **`round_ties_even`, `mul_add`, `powi`, `acosh`, `asinh` y `abs_sub` terminaban la petición con
  501.** Para ellas la biblioteca alcanza las funciones de C `roundeven`, `fma`, `__powidf2`, `acosh`,
  `asinh` y `fdim`, y el intérprete no las aportaba.
- **`checked_ilog2` y `checked_ilog10` sobre `u128` terminaban la petición con un error interno.**
  Usan un `Option` de un número de 128 bits que no puede ser cero. Su caso vacío se guarda en el propio
  número, y el intérprete leía esa marca con ocho bytes como máximo.
- **`f16` y `f128` se calculaban como `f64`.** Ambos tipos son inestables y figuran como no
  admitidos, pero una página puede activarlos con `#![feature(f16, f128)]`. Una función matemática,
  una negación o una conversión de un número así respondía entonces un número erróneo con el estado
  200, cuando el README promete que lo que no se puede ejecutar se notifica.

**Corrección.** La anchura de una operación matemática viene del tipo de su argumento, nunca de su
nombre. Las seis funciones que faltaban se aportan. La marca de un caso vacío se lee en toda su
anchura. Esa última corrección se escribió primero como una instrucción nueva del intérprete, y el
benchmark mostró con ella todos los programas un 10 por ciento más lentos. Ahora está construida con
instrucciones que ya existían. Las funciones matemáticas, las negaciones y las conversiones de `f16` y
`f128` terminan la petición con 501, como ya hacía su aritmética.

**Pruebas.** Son nuevos cinco programas de prueba y seis pruebas, y cada uno de los cuatro primeros
programas se ejecuta para 128 entradas fijas y 100 entradas aleatorias con semilla:

- `tests/programs/math.rs` llama a cada función matemática para `f64` y para `f32` y compara los bits
  de 96 resultados por anchura, y con ellos la aritmética, las comparaciones, las conversiones, la
  salida y el análisis de flotantes.
- `tests/programs/integers.rs` ejecuta 58 operaciones sobre cada uno de los doce tipos enteros, 12 más
  sobre los que tienen signo, 8 más sobre los que no tienen signo y 23 sobre números de 128 bits con
  ambas mitades en uso. Las funciones se generan con `macro_rules!` dentro de la página.
- `tests/programs/details.rs` cubre partes del lenguaje que el README nombra y que ningún programa de
  prueba había usado: patrones con `@`, patrones de slice, `while let`, closures pasados como `FnOnce`,
  cláusulas `where`, `isize`, `const fn`, `VecDeque` y funciones de texto.
- `tests/programs/clock.rs` usa `Instant` y `SystemTime`. Una prueba lee además los segundos de una
  página y espera que estén entre dos lecturas de su propio reloj.
- `tests/programs/exotic.rs` ejecuta 17 operaciones sobre `f16` y `f128` para siete entradas cada una.
  Cada respuesta debe ser el estado 501 o el número que calcula Rust nativo.
- Una prueba sirve carpetas de módulos anidadas en ambas formas y una página en una subcarpeta con un
  módulo propio, y edita cada módulo.

### Las peticiones conservan su memoria

La memoria de una petición es un bloque, y la 0.0.3 conserva los bloques terminados para la siguiente
petición en lugar de pedirle cada vez al sistema un bloque nuevo. La medición que lo justificó usó la
página de 7 líneas, que nunca reserva memoria. Una tabla de páginas normales, añadida al benchmark
antes de la publicación, mostró que esas páginas no se beneficiaban: una página que construye texto
hace crecer su bloque, un bloque que había crecido se consideraba demasiado grande para conservarlo, y
se devolvía al sistema. Cada petición así pagaba unos 0.3 ms por un bloque nuevo. Ahora un bloque tiene
sitio para 1 MiB de heap desde el principio, y un bloque que creció más se recorta en lugar de
devolverse. La página del ejemplo de aceptación pasó de 0.58 ms a entre 0.28 y 0.30 ms. Las cifras de
antes y de después están en [`BENCHMARKS.md`](BENCHMARKS.md).

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, en series
de tres ejecuciones, y están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método. La máquina se reinició
con un kernel nuevo el día de la medición, y la misma 0.0.2 necesitó entonces entre un 19 y un 29 por
ciento más de tiempo para una preparación que antes. Por eso la 0.0.2 se midió de nuevo, y la
comparación es entre dos compilaciones tras el mismo arranque de la máquina.

- **Interpretar se volvió más rápido.** `fib(27)` tarda de 34.1 a 35.9 ms en lugar de 80.5 a 80.9 ms,
  de 178 a 187 millones de pasos por segundo en lugar de 95.
- **Preparar se volvió más lento.** La primera petición tras una edición tarda de 18.0 a 18.3 ms para
  una página de 7 líneas en lugar de 5.8 a 6.1 ms, de 32.4 a 32.7 ms para el ejemplo de aceptación con
  su módulo y de 54.9 a 55.4 ms para un programa de 196 líneas. Cada preparación traduce ahora también
  las funciones de biblioteca que la página alcanza, y se traducen de nuevo cada vez. El primer
  objetivo de la hoja de ruta, un percentil 95 de 15 ms, no se cumple. Conservar las funciones de
  biblioteca traducidas es el siguiente trabajo.
- **Una página preparada responde en 0.13 a 0.15 ms** cuando es la página de 7 líneas, como antes, y
  en 0.2 a 1.0 ms cuando es una de las páginas normales de los programas de prueba.
- **Frente a Rust nativo**, `fib(27)` es de 57 a 66 veces más lento y las páginas normales, de unas
  100 a 250 veces. Un estado anterior de este texto y de los benchmarks decía de 29 a 30 veces para
  `fib(27)`. Esa cifra procedía de una medición nativa en un procesador que había bajado su frecuencia
  de reloj, y era errónea.
- **El primer arranque prepara la biblioteca estándar en 14.4 a 14.6 s,** una vez por instalación.

### Verificación de la 0.0.3

- 38 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 37 se ejecutan contra el servidor real
  por HTTP real, y una mantiene sincronizados los seis idiomas y el instalador. Diez programas de
  prueba se compilan de forma nativa dentro de la prueba y se interpretan (`numbers.rs`, `shapes.rs`,
  `collections.rs`, `abstractions.rs`, `system.rs`, `waiting.rs`, `details.rs`, `integers.rs`,
  `math.rs`, `clock.rs`). Cada uno se compara para 128 entradas fijas y 100 entradas aleatorias con
  semilla, incluidas las entradas en las que Rust nativo entra en pánico: ahí el mensaje debe ser el
  mismo. Un undécimo programa, `exotic.rs`, comprueba las operaciones sobre `f16` y `f128`.
- Pruebas nuevas respecto a la 0.0.2: la aceptación de arriba, un módulo compartido con un archivo de
  módulo ausente y un archivo incluido, carpetas de módulos anidadas, parámetros por nombre con sus
  siete clases de rechazo, el texto de `println!` en el log, el reloj, flotantes de anchura poco
  habitual, y las comparaciones de los diez programas.
- Las pruebas de la 0.0.2 para la caché y para un proceso del compilador que falla pasan sin cambios.
- `uv run --no-project testctl.py full` pasó sobre el código final. Ejecutado: formato, lint, las
  38 pruebas, la ejecución aleatoria en profundidad con una semilla nueva (20,000 rondas tanto para las
  comparaciones con Rust nativo como para las peticiones aleatorias, sin encontrar nada dentro de ese
  presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido: Miri (el programa no
  tiene `unsafe` y necesita la biblioteca del compilador, sockets y procesos hijo), fuzzing
  (`cargo-fuzz` no está instalado) y Loom (ninguna sincronización escrita a mano). Incompleto: nada.
- El benchmark se ejecutó tres veces mientras la máquina estaba en reposo, y otras tres veces sobre el
  binario publicado después del último cambio. Todas las cifras que los documentos citan para la 0.0.3
  proceden de esas seis ejecuciones, y la 0.0.2 se midió de nuevo esa misma tarde.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, ningún caso del conjunto de pruebas del propio
  compilador, ningún fuzzing de esta versión (`cargo-fuzz` no está instalado, y el fuzzer pertenece a
  la siguiente versión) y ninguna medición de los procesos de análisis a lo largo de muchas
  preparaciones.

### Publicación de la 0.0.3

Publicado el 2026-11-28: el commit `1b63aea` con la etiqueta `v0.0.3` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.0.3 en crates.io. Es la primera versión publicada sin una aprobación aparte del propietario, que suprimió ese paso el mismo día. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario nuevo, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.0.3 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 4.5 segundos y la compilación 3.7 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 14.6 segundos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 758,008 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.0.3. 27 segundos en total, 3.9 segundos de compilación. El instalador de rustup avisó de que el directorio personal no era el del usuario, que es exactamente lo que hace la simulación, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 38 pruebas.

No se reemplazó nada en la máquina. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.0.3

- Desenrollado de la pila. Un pánico termina la petición, `catch_unwind` no puede capturar nada, los
  destructores no se ejecutan después de un pánico.
- Archivos, directorios, el entorno, procesos y sockets. Alcanzar uno de ellos se responde con 501.
- Hilos. Los atómicos, `Mutex`, `OnceLock` y `Arc` funcionan en el único hilo que tiene una petición.
- Closures `async` y un runtime procedente de un crate. `async fn`, `.await` y los futures escritos a
  mano funcionan con un ejecutor escrito en la página, como muestra `waiting.rs`.
- Estado entre peticiones. Cada petición empieza con memoria nueva, así que un `static` vuelve a tener
  su valor inicial. Un servidor nativo lo conservaría.
- Crates distintos de la biblioteca estándar. Con ellos, los scripts de compilación y las macros
  procedimentales.
- Funciones externas distintas de las de la tabla de arriba, ensamblador en línea, SIMD, `f16`, `f128`.
- Detección del comportamiento indefinido. Las comprobaciones propias de la biblioteca para las
  precondiciones del código unsafe están desactivadas.
- El texto escrito con `print!` sin un fin de línea al final de una petición se pierde.
- Un reloj que nunca retrocede. `Instant` se responde a partir de la hora del sistema.
- macOS. Nada de la 0.0.3 se ha ejecutado en un Mac.

### Errores conocidos en la 0.0.3

Dos errores en la redirección de la dirección de una carpeta se encontraron después de haber medido el
código de la 0.0.3, en el trabajo sobre la siguiente versión, que hace fuzzing del parser de HTTP. El
fuzzer no forma parte de la 0.0.3. Ambos errores existen desde la 0.0.1, ambos se reprodujeron con la
0.0.3, y la siguiente versión los corrige. El servidor solo escucha en `127.0.0.1`.

- **Un salto de línea en la dirección llega a la cabecera `Location`.** Una petición de una carpeta sin
  su `/` final se responde con una redirección que repite la dirección. Si la dirección contiene un
  salto de línea sin codificar, el resto de ella se convierte en una línea de cabecera propia: la línea
  de petición `GET /blog?a<LF>Injected:1 HTTP/1.1` se responde con `Location: /blog/?a` y una línea
  siguiente `Injected:1`. Un navegador no puede enviar esa dirección, porque escribe `%0A` para un
  salto de línea. Un programa que escribe la petición él mismo sí puede.
- **`//blog` se redirige a `//blog/`** cuando `blog` es una carpeta del sitio, y un navegador lee
  `//blog/` como el nombre de un host.

### Errores cometidos en la 0.0.3 y lo que enseñaron

- **Un nombre recordado en lugar de leído.** `String` se buscó como un diagnostic item, como lo es el
  trait `ToString`. Es un language item. Todas las páginas respondían que la biblioteca estándar no
  tenía `String::as_str`. La regla ya existía: las interfaces del compilador se leen, no se recuerdan.
  Vale también para los atributos de dentro de la biblioteca.
- **El mismo comando equivocado por segunda vez.** Un servidor sobrante se terminó otra vez por una
  parte de su línea de comandos, una hora después de que se escribiera la regla en contra. Regla, más
  estricta: los scripts que inician un servidor para una comprobación guardan su número de proceso y
  terminan exactamente ese.
- **Una variable que se definió para un solo comando.** Una comprobación inició el servidor sin la
  carpeta de caché de las pruebas, y el servidor empezó a preparar la biblioteca estándar en el
  directorio personal. Regla: lo que una comprobación necesita en su entorno se define en el script
  que inicia el servidor, no en la línea anterior.
- **Una constante que debía compartirse.** Un `const` de tipo `OnceLock` se copia en cada uso, así que
  nunca se compartió nada. El compilador avisó. El reloj ya no necesita ningún estado compartido.
- **Una anchura leída de un nombre.** Los resultados erróneos de `powf` y de las funciones sobre `f32`
  venían de una sola línea que tomaba el tamaño de un número del nombre de la operación. La regla se
  había escrito para la disposición en memoria y no se aplicó aquí. Regla: un tamaño viene del tipo, y
  nunca se lee un nombre para algo que el tipo indica.
- **Anotado como no comparado, y dejado así.** Este registro de cambios decía que las funciones
  matemáticas distintas de `floor` y `sqrt` todavía no se habían comparado con Rust nativo. La frase
  era cierta, y la versión esperaba su publicación con ella. Compararlas llevó una hora y encontró tres
  errores. Regla: lo que el intérprete aporta por sí mismo se compara con Rust nativo antes de publicar
  una versión. Una frase que dice que algo no está comparado es una tarea, no una descripción.
- **Una promesa sin prueba.** El README dice que todo lo que Rusterpret no puede ejecutar se notifica y
  nunca se ejecuta mal. Para `f16` y `f128` ninguna prueba comprobaba esa frase, y tres clases de
  operación calculaban números erróneos. Regla: una frase del README que promete un comportamiento
  tiene una prueba.
- **Una optimización medida solo en el caso para el que se hizo.** La reutilización de la memoria de
  las peticiones se comprobó con la página más pequeña, y solo funcionaba para esa clase de página.
  Regla: una medición que justifica una optimización usa páginas normales.
- **Una comparación con una cifra medida con un reloj lento.** El benchmark cronometró el `fib(27)`
  nativo treinta veces justo después de esperar al servidor. El procesador había bajado su frecuencia
  de reloj, la ejecución nativa tardó 1.1 ms en lugar de 0.6 ms, y el factor frente a Rust nativo salió
  de 29 a 30. Es de 57 a 66. Regla: el código nativo se cronometra después de que haya estado
  ejecutándose un rato, y una cifra derivada que tiene buen aspecto se comprueba contra las dos cifras
  de las que procede.
- **Dos versiones comparadas a través de un reinicio.** La máquina se reinició a las 17:40 con un
  kernel nuevo. La misma 0.0.2 necesitó entonces entre un 19 y un 29 por ciento más de tiempo para una
  preparación que antes del reinicio. Regla: dos versiones solo se comparan cuando ambas se midieron
  tras el mismo arranque de la máquina, y la más antigua se mide de nuevo.
- **Mediciones alteradas por la segunda sesión del propio proyecto.** Tres ejecuciones del benchmark
  tuvieron lugar mientras otra sesión del proyecto cargaba los 32 procesadores para una medición
  propia. Se descartaron. Regla: un script inicia una ejecución solo cuando la carga es baja y anota la
  carga antes y después de ella, y las sesiones se anuncian entre sí las ejecuciones pesadas.
- **Un script de comprobación que dejó su servidor en marcha.** Un script para los comandos del README
  inició el servidor, y salió sin terminarlo cuando falló un paso intermedio. La siguiente comprobación
  habría hablado con el servidor antiguo. Regla: un script así termina su servidor en todos los caminos
  de salida.

## 0.0.2 (2026-11-28)

La 0.0.2 hace que el camino de la 0.0.1 sea correcto y fiable. Corrige una respuesta errónea, permite
que las páginas se preparen de forma independiente unas de otras y traslada el compilador a un proceso
propio, de modo que un compilador que falla ya no termina el servidor. La parte admitida del lenguaje
es la misma que en la 0.0.1. El trabajo sobre el propio lenguaje es la siguiente versión.

La 0.0.2 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). La 0.0.1 solo se
había ejecutado en un único Mac, y la 0.0.2 todavía no se ha ejecutado en un Mac.

### Un par de un número y un indicador tiene una sola representación

Una revisión de la 0.0.1 señaló una sospecha concreta: el intérprete podría confundir una tupla
corriente de tipo `(i32, bool)` con el resultado interno de un cálculo comprobado. La sospecha era
cierta. Este programa es Rust válido y devuelve `21` para `x = 21` cuando se compila de forma nativa:

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1 respondía a `/?x=21` con HTTP 500:

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Causa.** En el MIR, un `+`, `-` o `*` comprobado tiene el tipo `(i32, bool)`: el resultado y el
indicador de desbordamiento. El intérprete guardaba un valor así en una forma compacta propia y
cualquier otra tupla como un grupo en su heap. La traducción decidía solo a partir del tipo cómo se lee
un campo, así que `paar.0` sobre un `(i32, bool)` esperaba siempre la forma compacta, mientras que
`(x, true)` había construido un grupo. Un tipo tenía dos representaciones y el lector solo conocía una
de ellas.

**Corrección.** El tipo decide la representación, y nada más la decide. Todo `(i32, bool)` es el par
compacto, lo haya producido un cálculo o una expresión de tupla corriente. Los nombres del código lo
siguen: el valor es un `Pair`, y sus campos se leen como `Number` y `Flag`.

**Prueba.** El programa de arriba es `tests/programs/pair.rs`, sin cambios, compilado de forma nativa e
interpretado. Otros tres programas cubren el segundo campo con `true`, `false` y un indicador calculado
a través de una frontera de función, un `x + 1` comprobado de verdad junto a un par corriente (se
desborda en `i32::MAX` de forma nativa y en Rusterpret), y pares como variable local, como copia, como
valor de retorno, detrás de una referencia y anidados en otra tupla. La prueba fallaba antes de la
corrección y pasa después. Ninguna prueba de la 0.0.1 contenía una tupla de tipo `(i32, bool)`.

### Las páginas ya no se esperan unas a otras

En la 0.0.1 un único bloqueo protegía toda la caché, y se mantenía mientras el compilador analizaba un
archivo. Mientras se analizaba `a.rs`, una petición del `b.rs` ya preparado tenía que esperar.

- **Cada página tiene su propia entrada.** El bloqueo de toda la caché solo se mantiene para encontrar
  la entrada. El bloqueo de una entrada solo se mantiene para leer el archivo y compararlo. Durante el
  análisis no se mantiene ningún bloqueo.
- **Las peticiones del mismo contenido nuevo comparten una sola preparación.** Una petición que
  encuentra su contenido ya en preparación espera esa preparación y recibe su resultado. Una respuesta
  así lleva `X-Rusterpret-Prepared: shared`, y el log nombra la versión que la petición espera.
- **Un resultado más antiguo nunca sustituye a uno más nuevo.** Cada preparación recibe su número en el
  momento en que se lee el archivo, bajo el bloqueo de su página. Una preparación terminada solo se
  conserva si su número es mayor que el número de la que está guardada. Una preparación más antigua que
  termina tarde sigue respondiendo a las peticiones que la esperan, y no cambia nada más.

**Cómo se prueba.** Un tiempo de espera fijo no demostraría nada, así que las pruebas detienen el
análisis en un punto exacto. Cuando la variable de entorno `RUSTERPRET_GATE` contiene una dirección,
cada análisis se conecta a ella después de la comprobación de tipos, dice qué página analiza y espera
la respuesta. La prueba es el otro extremo: sabe que `a.rs` está dentro del compilador, envía
peticiones reales a `b.rs`, a un archivo estático, a una página que no existe y a una tercera página
que necesita su propio análisis, y solo entonces deja que `a.rs` continúe. La prueba del orden retiene
una preparación más antigua, deja que termine una más nueva y libera la más antigua al final. Si se
quita la comparación de los números, esa prueba falla, cosa que se comprobó una vez. La compuerta
existe para las pruebas y no hace nada cuando la variable no está definida.

### El compilador se ejecuta en un proceso propio

La 0.0.1 ejecutaba el compilador dentro del proceso del servidor y capturaba sus pánicos con
`catch_unwind`. Eso solo captura los pánicos que desenrollan la pila. Un aborto, un desbordamiento de
pila, una reserva de memoria fallida o una señal habrían terminado el servidor entero.

El análisis se ejecuta ahora en un proceso aparte y de larga vida: el mismo programa, iniciado por el
servidor con `--worker`. El servidor envía el nombre y el contenido de un archivo y recibe o bien el
programa traducido o bien un informe. Un proceso de análisis se inicia junto con el servidor, y se
inician más cuando se analizan varias páginas a la vez, cuatro como máximo. El intérprete se queda en
el proceso del servidor, así que una petición de una página preparada nunca toca el proceso de
análisis.

Lo que está demostrado con pruebas, cada una con peticiones reales:

| Qué ocurre durante el análisis | Respuesta a la petición que espera | Después |
| --- | --- | --- |
| El compilador informa de un error en el archivo | 500 con el diagnóstico, `X-Rusterpret-Error: diagnostic` | la respuesta se conserva hasta que el archivo cambie |
| El archivo es Rust válido fuera de la parte admitida | 501 con posición y construcción, `X-Rusterpret-Error: unsupported` | la respuesta se conserva hasta que el archivo cambie |
| El compilador entra en pánico y desenrolla la pila | 503, `X-Rusterpret-Error: compiler` | ese proceso se retira, la siguiente petición inicia uno nuevo y se atiende |
| El proceso de análisis aborta dentro del compilador (`abort`, señal 6) | 503 con el estado de salida, `X-Rusterpret-Error: compiler` | la siguiente petición inicia un proceso nuevo y se atiende |
| Se mata el proceso de análisis desde fuera (señal 9) | 503 con el estado de salida, `X-Rusterpret-Error: compiler` | la siguiente petición inicia un proceso nuevo y se atiende |
| El proceso de análisis muere mientras está inactivo | como máximo una petición recibe el 503 | la siguiente petición se atiende |
| El programa falla mientras se ejecuta (desbordamiento, un límite) | 500 con función y causa, `X-Rusterpret-Error: runtime` | nada que reparar, el programa preparado se conserva |

Las páginas preparadas siguen respondiendo durante todo esto. Un fallo del proceso del compilador no se
conserva: la siguiente petición vuelve a analizar el mismo contenido, porque el fallo puede no haber
tenido nada que ver con el archivo.

**Sin garantía.** Un análisis que nunca termina no se detiene. La petición que lo inició espera, y
también las peticiones del mismo contenido. Las demás páginas se atienden. Un fallo dentro del propio
intérprete terminaría el hilo de esa única petición sin respuesta. Los límites de pasos, de profundidad
de llamadas y de memoria existen para que un programa no pueda provocarlo.

**El coste, medido.** En la máquina de pruebas con Linux, la primera petición tras una edición del
programa de 7 líneas tardó de 6.1 a 6.3 ms (mediana de 300, tres ejecuciones) con el compilador dentro
del servidor, y de 4.7 a 4.9 ms con el proceso aparte. Enviar el archivo y recibir el programa cuesta
menos de lo que se ahorra al analizar en un hilo que permanece, en lugar de en un hilo nuevo por cada
conexión. La primerísima petición tras el arranque del servidor se volvió más lenta, de 13.2 a 14.0 ms
en lugar de 8.4 a 8.6 ms, porque en ese momento el proceso de análisis todavía está cargando la
biblioteca del compilador. Todas las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md).

### El instalador en Linux

La 0.0.1 solo se instaló en un Mac, y el instalador sabía una cosa sobre el sistema: en macOS se
detiene antes de cualquier descarga cuando faltan las Command Line Tools de Xcode, porque sin ellas no
se puede enlazar nada. En Linux el mismo problema tiene otro nombre. Rust enlaza con el compilador de C
`cc`, y un sistema recién instalado no siempre tiene uno. La compilación fallaría entonces después de
descargar la toolchain. Ahora el instalador comprueba primero en Linux si hay `cc` e indica el paquete
que hay que instalar. La toolchain necesita 1.4 GB en Linux y 1.0 GB en macOS, y el instalador y el
README lo dicen.

### Verificación de la 0.0.2

- 29 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 28 se ejecutan contra el servidor real
  por HTTP real, y una mantiene sincronizados los seis idiomas y el instalador. Seis pruebas son
  nuevas: pares comparados con Rust nativo, una página preparada que responde mientras otra página está
  en el compilador, una única preparación compartida por varias peticiones, una preparación más antigua
  que termina después de una más nueva, las tres formas en que puede fallar un proceso de análisis, y
  un proceso de análisis al que se mata mientras está inactivo.
- Los tres tipos de fallo que se conservan o se responden de inmediato (`diagnostic`, `unsupported`,
  `runtime`) se comprueban por su cabecera en las pruebas que ya existían para ellos.
- `uv run --no-project testctl.py full` pasó sobre el código final: formato, lint, las pruebas, la
  ejecución aleatoria en profundidad con una semilla nueva (20,000 rondas tanto para la comparación con
  Rust nativo como para las peticiones aleatorias, sin encontrar nada dentro de ese presupuesto) y
  `cargo package`.
- El benchmark se ejecutó tres veces sobre el código final. Todas las cifras que los documentos citan
  para la 0.0.2 proceden de esas ejecuciones.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron en la máquina con
  Linux, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS ni nada en Windows.

### Publicación de la 0.0.2

Publicado el 2026-11-28 tras la aprobación del propietario: el commit `c424a05` con la etiqueta `v0.0.2` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.0.2 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario nuevo, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.0.2 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 2.9 segundos y la compilación 2.4 segundos. El comando instalado sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/site/`: la página de inicio con `21 doubled is 42.` y `42` para `/double?x=21`.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain (1.4 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.0.2. 21 segundos en total, 2.5 segundos de compilación. El instalador de rustup avisó de que el directorio personal no era el del usuario, que es exactamente lo que hace la simulación, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Antes del lanzamiento, el instalador también se ejecutó sin ningún compilador de C en su ruta. Se detuvo antes de cualquier descarga e indicó el paquete que hay que instalar.
- Un clon nuevo del repositorio pasó `cargo test` con 29 pruebas.

No se reemplazó nada en la máquina. La misma comprobación en un Mac sigue pendiente.

### Límites conocidos de la 0.0.2

- El lenguaje es el de la 0.0.1. Todo lo que figura en «Límites conocidos» de la 0.0.1, más abajo,
  sigue vigente.
- Un análisis que nunca termina no se detiene.
- Cada proceso de análisis mantiene el compilador en memoria. Una lectura mostró 198 MiB para un
  proceso, y pueden existir hasta cuatro. No se ha medido si un proceso crece a lo largo de muchas
  preparaciones.
- Una página cuyo `run` recibe `x` indica el ejemplo `/?x=7` cuando falta `x`, también cuando la página
  tiene otra dirección, como `/double`.

### Errores cometidos en la 0.0.2 y lo que enseñaron

- **Un tipo, dos representaciones.** El error del par de arriba nació de una optimización: un valor
  compacto para el resultado de la aritmética comprobada, junto a la tupla general. Regla: la
  representación de un valor se deriva únicamente de su tipo. Donde dos representaciones de un mismo
  tipo parezcan útiles, hay que demostrar con una prueba que cada lugar que lee el valor acepta ambas.
- **Una prueba esperó un análisis que nunca empezó.** La primera
  versión de la prueba de un proceso del compilador que falla restauraba el mismo contenido del archivo
  entre sus rondas. El servidor reutilizó con razón el resultado guardado, no se inició ningún análisis,
  y la prueba esperaba uno. Regla: una prueba que necesita una preparación nueva debe cambiar el
  contenido, porque la caché funciona por contenido.
- **Un comando que termina procesos por su línea de comandos terminó la shell que lo ejecutaba.**
  Mientras se comprobaba el lanzamiento, había que terminar un servidor sobrante con `pkill -f` y una
  parte de su ruta. La shell que ejecutaba el comando llevaba el mismo texto en su propia línea de
  comandos y también se terminó. Regla: termina un proceso por su número, que se conoce desde el
  momento en que se inició.
- **Un comando en segundo plano ocultó el proceso que había iniciado.** La comprobación de `hello.rs`
  iniciaba el servidor al final de una cadena de comandos unidos con `&&` y ponía la cadena entera en
  segundo plano. El número que devolvió la shell pertenecía a la cadena, no al servidor. El servidor
  siguió vivo en su puerto, la siguiente comprobación no pudo abrir el puerto, y sus peticiones las
  respondió el servidor antiguo con el archivo antiguo. Las respuestas parecían plausibles y eran
  erróneas. Regla: pon solo el servidor en segundo plano, y haz que cada comprobación lea la primera
  línea del log del servidor para ver qué archivo sirve.

## 0.0.1 (2026-11-28)

El primer camino completo: un archivo `.rs` real pasa por el front end del compilador de Rust, se
convierte en MIR, se traduce a las instrucciones propias de Rusterpret, lo ejecuta el intérprete propio
de Rusterpret y responde por HTTP. El archivo se puede editar mientras el servidor está en marcha. Una
carpeta con archivos así es un pequeño sitio web: páginas escritas en Rust que responden con HTML,
junto a archivos normales.

El nombre une Rust e interpretar. Antes de elegirlo se comprobaron crates.io y GitHub: `rusti`,
`irust` y `rustint` están ocupados, `rusterpret` estaba libre en ambos.

### Páginas y sitios

- `rusterpret serve <folder>` sirve una carpeta como sitio web. Cada archivo `.rs` es una página: `/`
  es `index.rs`, `/about` es `about.rs`, `/blog/` es `blog/index.rs`. Donde no hay archivo `.rs`,
  responde el archivo `.html` del mismo nombre. Cualquier otro archivo se entrega tal como está, con un
  tipo de contenido que sigue a su extensión. Sin destino se sirve la carpeta actual, y la palabra
  `serve` se puede omitir.
- `run` puede devolver `String` o `&str`. El texto se envía como `text/html; charset=utf-8`, así que
  una página escrita en Rust responde con HTML. Un `i32` se sigue enviando como texto plano.
- El lenguaje admitido creció con el texto y con lo que necesitan las páginas: `&str` y `String`,
  `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` sobre `i32`,
  `bool` y texto, `+ &str`, `==` y `!=` sobre texto, `format!` con `{}`, argumentos con nombre (`{x}`)
  y numerados (`{0}`) y `{{ }}`, tuplas, referencias a variables locales y `*`.
- Cada página se prepara y se guarda en caché por separado. Editar una página no toca las demás.
- `examples/site/` es un sitio pequeño: una página de inicio en Rust construida con `format!`, una
  página que devuelve un número, una página HTML estática, un icono y un web manifest.

**La dirección nombra la página, no el archivo.** `/about`, no `/about.rs`. Un archivo `.rs` nunca se
entrega como archivo, en ninguna grafía (`.RS`, `.r%73`), así que el código fuente de una página no se
puede leer a través del servidor. El 404 de `/about.rs` indica la dirección correcta.

**Un programa gana a un archivo HTML del mismo nombre.** Ambos existen durante un tiempo cuando una
página estática se convierte en una página de Rust. La respuesta lleva entonces `X-Rusterpret-Hidden`
con el archivo oculto, y el log indica qué archivo tiene prioridad, así que el ocultamiento se ve.

**Solo se entrega lo que está visiblemente dentro de la carpeta.** Cada ruta se decodifica, se resuelve
con `canonicalize` y debe seguir estando dentro de la carpeta. Los nombres que empiezan por un punto
(`.env`, `.git`) se rechazan en cualquier nivel, igual que las barras invertidas y los bytes NUL. Un
enlace simbólico que lleva fuera de la carpeta o a un archivo `.rs` no se sigue.

**Una dirección de carpeta sin barra se redirige.** `/blog` responde 301 hacia `/blog/`, conservando
la consulta, para que los enlaces relativos dentro de `blog/index.html` se queden dentro de la carpeta.

**Los archivos se transmiten en flujo.** Un archivo se envía desde su descriptor abierto con su
longitud y no se lee antes en memoria. Una prueba envía un archivo de 24 MiB.

**El HTML recibe su propia política de seguridad de contenido.** El texto de una página y los archivos
`.html` se envían con `default-src 'self'; frame-ancestors 'none'`: una página puede cargar estilos,
scripts e imágenes del mismo servidor y nada más, y ningún otro sitio puede incrustarla en un marco.
Todas las demás respuestas conservan `default-src 'none'`.

**`format!` se lee de la propia plantilla del compilador.** En el commit fijado, `format!` se convierte
en una llamada a `Arguments::new` con una plantilla codificada en bytes: fragmentos de texto literal con
su longitud (un byte hasta 127, dos bytes a partir de ahí), marcas para el siguiente argumento y para
un argumento por número, y un byte final. Rusterpret decodifica esa plantilla una sola vez mientras se
prepara el archivo y la rellena en tiempo de ejecución. Todo lo demás (`{:?}`, `{:x}`, ancho,
precisión, alineación) se notifica con su posición.

**El texto tiene un límite de memoria.** El texto y las tuplas de una petición cuentan contra 64 MiB,
más un coste fijo por pieza. Una página que duplica un texto en un bucle infinito termina con
`memory limit of 64 MiB for text and tuples exceeded`, y el servidor sigue disponible.

### Instalación con un solo comando

El README pedía dos comandos: el instalador de Rust y después el de Rusterpret. El propietario pidió una sola línea. Ahora `install.sh` hace las dos cosas:

- Si falta `rustup`, el script ejecuta sin preguntas el instalador oficial de rustup.rs: `sh -s -- -y --default-toolchain none`. Sin toolchain por defecto solo se descarga la nightly fijada, no una estable adicional. rustup añade `~/.cargo/bin` al PATH de las terminales nuevas, como siempre. El perfil por defecto de rustup no se toca.
- En macOS el script comprueba primero `xcode-select -p`. Todo programa de Rust necesita el enlazador del sistema de las Command Line Tools. Sin ellas, `cargo install` fallaría solo después de descargar 1 GB. Ahora el script se detiene enseguida e indica `xcode-select --install`.
- Si rustup sigue sin encontrarse después de ejecutar su instalador (por ejemplo, sin red), el script se detiene con un mensaje claro en lugar de fallar más tarde con `rustup: not found`.
- El README empieza con un solo comando. Los dos comandos para escribirlo a mano se mantienen, y el enlazador del sistema aparece entre los requisitos.

Comprobado antes de la publicación:

- Sin las Command Line Tools (simulado con un `xcode-select` que falla): el script se detuvo con código de salida 1 antes de descargar nada y no creó ningún archivo.
- Sin Rust, en un directorio personal vacío: rustup se instaló, después la toolchain fijada (1.0 GB), y convirtió esa toolchain en la predeterminada, como hace rustup cuando no hay ninguna por defecto. El README lo dice, junto con `rustup default stable` para cambiarlo. Una frase sobre lo que deja un instalador solo se escribe después de haber ejecutado el instalador en un directorio personal vacío.

La ejecución de la versión publicada desde crates.io se anota en «Publicación».

### Qué hace la 0.0.1

- `rusterpret serve <folder>` sirve una carpeta como sitio web, `rusterpret serve <file.rs>` sirve un
  único archivo fuente de Rust, ambos en `127.0.0.1`, por defecto en el puerto `8787`. `--port 0` deja
  que el sistema elija un puerto libre.
- Con un solo archivo, `GET /` llama a `pub fn run()` de ese archivo. Con una carpeta, la dirección
  elige la página. Un `i32` devuelto se envía como texto plano, el texto devuelto como HTML.
- Si el punto de entrada es `pub fn run(x: i32)`, el valor viene de la dirección: `GET /?x=7`. Con un
  solo archivo, `/run` es un segundo nombre para `/`.
- El análisis sintáctico, la comprobación de tipos y la comprobación de préstamos los hace el front
  end real del compilador, dentro del propio proceso, mediante `rustc_driver`. Los diagnósticos del
  compilador se devuelven sin cambios.
- Lenguaje admitido: funciones (también anidadas y recursivas), `i32`, `bool`, literales, ítems
  `const`, variables locales con `mut` y shadowing, `+`, `-`, `*`, las seis comparaciones, `&&`, `||`,
  `if`/`else`, `return` anticipado, llamadas directas a funciones no genéricas del mismo archivo, y
  para las páginas texto, tuplas, referencias y `format!` (consulta «Páginas y sitios»).
- También funcionan y están probados, porque producen las mismas operaciones de MIR: `while`, `loop`
  con `break`, `match` sobre `i32` y `bool`, funciones sin valor de retorno.
- El desbordamiento de `i32` es un error en tiempo de ejecución que nombra la función, la operación y
  ambos operandos.
- El Rust válido que queda fuera de esta parte se notifica con línea, columna y construcción
  (HTTP 501) en lugar de ejecutarse mal.
- El contenido de un archivo de página se compara en cada petición. Solo se prepara el contenido nuevo.
  Las instrucciones preparadas se reutilizan en todas las peticiones siguientes. Los fallos se
  recuerdan del mismo modo.
- Cada petición está limitada a 10,000,000 de pasos del intérprete, 1,000 llamadas anidadas y 64 MiB
  de texto y tuplas.
- Las cabeceras de respuesta `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` o `reused`),
  `X-Rusterpret-Steps` y `X-Rusterpret-Hidden` muestran lo que ha ocurrido.
- `install.sh` instala la toolchain fijada y el comando `rusterpret` con una sola línea.
- El README, el registro de cambios y los benchmarks existen en seis idiomas: inglés, alemán,
  español, francés, turco y árabe.
- Licencia: `MIT OR Apache-2.0`.

### Aceptación

Todos los puntos se demostraron con llamadas HTTP reales contra la compilación en modo release
iniciada con `cargo run --release -- serve ./examples/calculator.rs`. El proceso del servidor fue el
mismo desde la primera llamada hasta la última. En ese momento el ejemplo tomaba su valor de la
dirección (`run(x: i32)`, `x * 2`) y se llamaba como `/run?x=`. Ese programa se conserva como
`tests/programs/doubled.rs`.

| Paso | Petición | Respuesta |
| --- | --- | --- |
| Archivo original, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| Archivo cambiado a `x * 3` con el servidor en marcha | `/run?x=7` | `21`, versión 2, `fresh` |
| | `/run?x=8` | `24`, versión 2, `reused` |
| Archivo cambiado a `x * true` | `/run?x=7` | HTTP 500 con `error[E0277]: cannot multiply i32 by bool`, versión 3 |
| Archivo corregido a `x * 2` | `/run?x=7` | `14`, versión 4, sin reinicio |
| `x` no válido | `/run?x=abc`, `/run?x=2147483648`, `/run?` | HTTP 400 en cada caso |

El log del servidor de esa sesión muestra una preparación por cada contenido del archivo: la versión 1
en 6 ms, la versión 2 en 3 ms, la versión 3 (rechazada) en 8 ms y la versión 4 en 3 ms.

### Primer uso en un navegador, y lo que cambió

La primera persona que usó Rusterpret en un navegador cambió el ejemplo a `x * 4` y obtuvo `32` para
`x=8`. De esa sesión salieron dos cosas.

**La dirección pasó a ser `/` y el valor se trasladó al archivo.** Escribir `/run?x=...` no es el
ritmo que busca Rusterpret. El ejemplo ahora dice `pub fn run() -> i32` con `let x = 8;` dentro, y la
dirección es simplemente `http://127.0.0.1:8787/`. Demostrado con llamadas reales:

| Paso | Petición | Respuesta |
| --- | --- | --- |
| Ejemplo tal como se distribuye (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` cambiado a `let x = 9;` | `/` | `36` |
| Punto de entrada cambiado a `run(x: i32)` | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Las conexiones del navegador sin usar se trataban como peticiones rotas.** Consulta «Errores
cometidos» más abajo.

Después el ejemplo se devolvió a `x * 2`, así que el `examples/calculator.rs` que se distribuye
responde `16`, y `18` con `let x = 9;`.

### Decisiones antes de la publicación

**Instalar tiene que ser tan fácil como en los lenguajes de scripting.** Rusterpret necesita una
toolchain nightly exacta con dos componentes adicionales, y nadie debería tener que saberlo.
`install.sh` lo hace en una línea: instala esa toolchain junto al Rust que ya haya y compila el
comando. El README empieza por la instalación y una primera página, no por los detalles internos. Lo
que queda es un requisito previo honesto, el instalador propio de Rust, `rustup`, y aproximadamente
1 GB para la toolchain. Una versión que no necesitara nada de Rust en la máquina tendría que incluir
ella misma las bibliotecas del compilador. Eso no forma parte de la 0.0.1.

**El instalador nombra su versión y su toolchain.** `install.sh` instala `rusterpret@0.0.1` con
`nightly-2026-11-14`, no «la más reciente». Una versión más nueva del crate puede necesitar una
toolchain más nueva, y las dos nunca deben desincronizarse. Una prueba compara ambos valores con
`Cargo.toml` y `rust-toolchain.toml`.

**Seis idiomas, sincronizados por una prueba.** Los documentos públicos se escriben en inglés y se
mantienen en alemán, español, francés, turco y árabe en `docs/<language>/`. Las traducciones se quedan
obsoletas sin que nadie lo note, así que una prueba compara cada traducción con el original en inglés:
los mismos bloques de código byte a byte, los mismos encabezados por nivel y cantidad, el mismo número
de filas de tabla. Un cambio en un idioma hace fallar la prueba hasta que los demás lo siguen. Los
mensajes del propio programa siguen en inglés en la 0.0.1, igual que los diagnósticos del compilador.

**Un único documento en inglés para quien quiera probar o contribuir.** Las notas de trabajo del
primer día (notas del proyecto, plan de pruebas, lista de tareas, lecciones) se convirtieron en
`CONTRIBUTING.md`. Los errores y sus reglas se quedan en este registro de cambios. Nada se guarda solo
en la máquina del autor: el repositorio y la carpeta de trabajo son lo mismo.

**Doble licencia `MIT OR Apache-2.0`.** Es la licencia del propio Rust y de la mayor parte de su
ecosistema. Los usuarios eligen: MIT es corta y compatible con casi todo, Apache-2.0 añade una
concesión explícita de patentes.

**Nombres en inglés en el ejemplo.** La carpeta del ejemplo, su archivo y su función se llamaban `beispiele/rechner.rs` y `doppelt` durante el primer día y se renombraron a `examples/calculator.rs` y `double` antes de la publicación. Los comandos y las salidas de este registro de cambios muestran los nombres nuevos. Cargo trataría los archivos de `examples/` como programas independientes, por eso está puesto `autoexamples = false`.

### Decisiones de arquitectura

**El front end del compilador se enlaza, no se invoca.** Rusterpret es un programa `rustc_private`.
Llama a `rustc_driver::compiler_entrypoint` con sus propios `Callbacks`, deja que el compilador
trabaje hasta terminar el análisis y entonces lo detiene (`Compilation::Stop`). Sin generación de
código, sin enlazador, sin archivos de salida. Por eso una preparación cuesta de 2 a 4 ms en lugar de
los segundos que tarda una compilación.

**MIR después de la comprobación de préstamos, sin optimizaciones.** Rusterpret lee `optimized_mir` con
`-Zmir-opt-level=0`. Este MIR ha pasado la comprobación de tipos y la de préstamos y sigue siendo una
imagen directa del código fuente, así que el intérprete realiza él mismo cada operación y el
compilador no resuelve nada por adelantado. `-Coverflow-checks=on` está fijado, así que la aritmética
tiene la semántica de una compilación en modo debug sin importar cómo se haya compilado el propio
Rusterpret.

**Una representación pequeña y propia.** El MIR se traduce una sola vez a `Program`, `Function`,
`Block`, `Assign`, `Rvalue`, `Terminator` y `Operand`. No tiene lifetimes ni referencias hacia el
compilador, así que sobrevive a la sesión del compilador y se comparte entre peticiones. Conoce
exactamente lo que admite la 0.0.1: `Use`, aritmética comprobada, comparación, tuplas, préstamos de
variables locales, `Goto`, `Switch`, `Call`, `Assert`, `Return`, `Unreachable`. Una llamada va o bien a
una función del mismo archivo o bien a una de un conjunto fijo de funciones de biblioteca para texto y
formato. Los textos literales y las plantillas de `format!` se guardan en tablas del programa; el texto
creado en tiempo de ejecución vive en la máquina de la petición.

**La aritmética comprobada sigue el MIR al pie de la letra.** El compilador convierte `x * 2` en una
multiplicación que produce un par formado por el resultado y un indicador de desbordamiento, seguida
de una aserción sobre ese indicador. Rusterpret conserva esa forma: `Value::Checked(i32, bool)`,
operandos que leen el resultado o el indicador, y un terminador `Assert` que lleva la operación y
ambos operandos para el mensaje de error. Por eso el error en tiempo de ejecución se produce en el
mismo punto en el que Rust nativo entraría en pánico.

**El intérprete tiene una pila de llamadas explícita.** Un `Frame` por llamada con la función, el
bloque actual, la base de sus variables locales y el lugar donde el llamador quiere el resultado.
Todas las variables locales de todos los marcos viven en un único vector. Una llamada lo amplía y un
retorno lo trunca, así que una llamada solo reserva memoria cuando el vector tiene que crecer. El
intérprete nunca hace recursión sobre la pila del host, así que una recursión profunda en el código
del usuario no puede desbordar la pila del servidor.

**Los límites se cuentan por bloque básico.** Un paso es una asignación o un terminador. El contador
se incrementa una vez por bloque en el número de sus asignaciones más uno y se compara una vez. El
límite de profundidad se comprueba al apilar un marco.

**La detección de cambios compara contenido, no marcas de tiempo.** Cada petición lee el archivo y
compara el texto con el texto preparado. Las marcas de tiempo pueden ser iguales para contenidos
distintos y distintas para contenidos iguales. El archivo es pequeño y leerlo es mucho más barato que
una petición.

**El compilador recibe exactamente el texto que se comparó.** Un `FileLoader` propio le entrega al
compilador la instantánea que se leyó para la comparación. De lo contrario, el archivo podría cambiar
entre la comparación y la compilación, y la caché guardaría instrucciones que no corresponden al texto
que recuerda.

**Que haya exactamente un archivo fuente por página se impone, no se da por supuesto.** El mismo cargador rechaza
cualquier otro archivo. Por eso `mod other;` e `include!` fallan con el mensaje
`rusterpret 0.0.1 reads exactly one source file`. Sin esto, un segundo archivo podría cambiar sin que el
servidor lo notara.

**Una entrada de caché por archivo de página, y los fallos también se guardan en caché.** `Workshop`
mantiene el contenido preparado más reciente de cada archivo de página detrás de un único mutex. Un archivo que no compila o no está admitido se
almacena igual que un programa, así que un archivo roto no se analiza de nuevo en cada recarga. El
mutex permanece bloqueado durante la preparación, así que las peticiones paralelas de un contenido
nuevo lo preparan una sola vez. Las peticiones se interpretan fuera del bloqueo.

**El Rust no admitido se detecta durante la traducción.** Cada sentencia, valor, operando, terminador
y tipo de variable local del MIR que Rusterpret no conoce produce un hallazgo con una posición en el
código fuente. Cada hallazgo tiene un peso. Una división produce comprobaciones auxiliares en la misma
posición, que de otro modo aparecerían como hallazgos separados y confusos. El hallazgo de mayor peso
(«división») oculta los de menor peso en la misma posición. Todo lo que sale de una macro o de un
desugaring se notifica una sola vez como esa macro o construcción, en el lugar donde el usuario lo
escribió.

**Las clases de ítem también se comprueban.** Structs, enums, traits, impls, módulos, statics, macros
y closures se notifican aunque `run` nunca los use, así que los límites de la versión se ven de
inmediato.

**El punto de entrada decide si la dirección lleva un valor.** `run()` no necesita nada, `run(x: i32)`
necesita `?x=`. Un `x` presente debe ser siempre un `i32` válido, y eso se comprueba antes de mirar el
archivo, así que un `x` mal formado es un 400 incluso mientras el archivo está roto. Si la falta de
`x` es un error solo se sabe después de preparar el archivo. Un `x` que se pasa a un `run()` sin
parámetro se ignora.

**HTTP está escrito a mano sobre `std::net`.** Rusterpret gestiona HTTP por sí mismo, como exige el
objetivo, y no tiene ninguna dependencia de crates.io. Un hilo por conexión, tiempos de espera de
lectura y escritura de 5 segundos, una cabecera de petición de 8 KiB como máximo, `Connection: close`.
Después de responder, el servidor cierra su lado de envío y consume lo que el cliente todavía envía,
para que una respuesta de error temprana (por ejemplo 431) no se pierda por un reinicio de la
conexión.

**Los códigos de estado separan las causas.** 301 para una dirección de carpeta sin barra, 400 para
un `x` incorrecto, 404 para una dirección sin página ni archivo, 500 para un archivo que no compila y
para errores en tiempo de ejecución, 501 para Rust válido que esta versión no puede ejecutar.

**Un archivo por responsabilidad.** Todo el programa es `src/main.rs`, todo el conjunto de pruebas es
`tests/acceptance.rs`. La estructura viene de los tipos: `Machine`, `Lowering`, `Frontend`,
`Workshop`, `Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. El código no tiene comentarios. Los nombres llevan
el significado.

**El benchmark vive junto a las pruebas.** Necesita la misma infraestructura de servidor. Un target de
benchmark aparte la habría duplicado. Es una prueba ignorada y solo se ejecuta cuando se pide.

### Toolchain

- Fijada en `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`, 2026-11-13) en
  `rust-toolchain.toml`, perfil `minimal`, componentes `rustc-dev`, `llvm-tools`, `rustfmt`, `clippy`.
- `rustc-dev` aporta los crates del compilador. Se comprobó que `llvm-tools` es necesario: sin él, la
  compilación falla al enlazar con `ld: library 'LLVM' not found`.
- `build.rs` le pide al compilador su sysroot y añade su directorio `lib` como rpath, así que el
  programa encuentra `librustc_driver` sin variables de entorno, también cuando se inicia sin cargo y
  cuando está instalado.
- Las interfaces del compilador se leyeron en el código fuente del compilador, exactamente en el
  commit fijado, no de memoria. Eso importó: en este commit el punto de entrada del driver es
  `compiler_entrypoint` (no `run_compiler`), `Rvalue::Use` lleva un segundo campo,
  `TerminatorKind::Goto` lleva indicaciones de bucle, el emisor de diagnósticos es
  `AnnotateSnippetEmitter` escribiendo en un `AutoStream`, y `DefKind` no tiene `InlineConst`.
- Llamar al compilador muchas veces en un mismo proceso funciona. Tras 2,000 preparaciones seguidas
  no se vio un crecimiento de memoria digno de mención (consulta `BENCHMARKS.md`).

### Seguridad

- El servidor solo escucha en `127.0.0.1`.
- Todas las respuestas llevan `X-Content-Type-Options: nosniff`, `Cache-Control: no-store` y
  `Referrer-Policy: no-referrer`, fijadas en un único lugar. Los números, los diagnósticos del
  compilador, los mensajes de error y la entrada que se devuelve en la respuesta son `text/plain` con
  `Content-Security-Policy: default-src 'none'; frame-ancestors 'none'`, así que un navegador no puede
  interpretarlos como marcado. Solo el texto que devuelve una página y los archivos `.html` son HTML,
  con `default-src 'self'; frame-ancestors 'none'`.
- Las cabeceras de petición están limitadas en tamaño y en tiempo. A las líneas de petición se les
  quitan los caracteres de control antes de escribirlas en el log.
- El código del usuario no puede bloquear el servidor: límite de pasos, límite de profundidad, sin
  recursión en el host.
- El código del usuario no puede hacer que el servidor lea otros archivos: cargador de un único
  archivo por página.
- El servidor solo entrega archivos que están dentro de la carpeta servida, nunca fuentes `.rs`, nunca
  nombres que empiezan por un punto y nunca el destino de un enlace que sale de la carpeta (consulta
  «Páginas y sitios»).
- Una caída dentro del compilador se captura y se responde como error, así que el servidor sigue
  funcionando. Este camino está implementado pero no cubierto por ninguna prueba, porque no hay una
  forma fiable de hacer que el compilador se caiga a propósito.
- Rusterpret no contiene código `unsafe`.

### Verificación

- 23 pruebas en `tests/acceptance.rs`. De ellas, 22 se ejecutan contra el servidor real por HTTP
  real, y una mantiene sincronizados los seis idiomas y el instalador.
- Los resultados se comparan con Rust ejecutado de forma nativa. El ejemplo y seis programas de
  prueba se compilan dentro del programa de pruebas (módulos `#[path]`) y Rusterpret los interpreta a
  partir del mismo texto. Ambos deben coincidir para los valores de -150 a 150, para valores límite en
  torno a `i32::MIN`, `i32::MAX` y la frontera del desbordamiento, y para entradas aleatorias con
  semilla. Donde Rust nativo entra en pánico por un desbordamiento, Rusterpret debe responder con un
  error de desbordamiento.
- Las páginas que devuelven texto se comparan con Rust nativo carácter por carácter:
  `tests/programs/page.rs` para -20 a 20, valores límite y entradas aleatorias con semilla, una tabla
  de 20,000 filas construida con `format!`, una página que devuelve `&'static str`, y el límite de
  memoria.
- Carpetas: direcciones de páginas, archivos HTML y otros archivos con sus tipos de contenido y sus
  políticas, redirecciones, un archivo de 24 MiB, 18 direcciones que deben responder 404 (fuentes en
  todas las grafías, archivos ocultos, enlaces que salen de la carpeta, `..` codificado de varias
  formas, NUL, barra invertida), páginas en caché por separado, una página eliminada y restaurada, un
  archivo HTML editado, y una página rota cuyo diagnóstico no revela la ubicación de la carpeta en el
  disco.
- Otras pruebas: la dirección raíz con y sin parámetro, edición en vivo y reutilización, error de
  tipos y recuperación, error de préstamo, 18 formas no válidas de `x`, 22 clases de Rust no admitido
  con sus mensajes exactos, segundos archivos fuente, ambos límites, casos límite de HTTP, un cliente
  lento, un cliente silencioso, peticiones aleatorias y mal formadas, peticiones paralelas antes y
  después de una edición, un archivo ilegible, la línea de comandos.
- Cada prueba verifica primero que el programa que se prueba no sea más antiguo que `src/main.rs`.
- `cargo fmt --check` y `cargo clippy --all-targets -- -D warnings` terminan sin avisos.
- `testctl.py` registra qué comprobaciones se ejecutaron sobre qué estado de las entradas. Consulta
  `CONTRIBUTING.md`.

### Publicación

Publicado el 2026-11-28 tras la aprobación del propietario: el repositorio https://github.com/LEVOGNE/rusterpret con la etiqueta `v0.0.1` y el crate `rusterpret` 0.0.1 en crates.io.

Después se ejecutó la instalación como la ejecuta un usuario nuevo, fuera del checkout:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.0.1 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 7 segundos y la compilación 5.4 segundos. El comando instalado sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/site/`: la página de inicio con `21 doubled is 42.` y `42` para `/double?x=21`.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain (1.0 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.0.1. 113 segundos en total, casi todo la descarga, 6.1 segundos de compilación. Una zsh nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, cuyo historial empieza con esta versión, pasó `cargo test` con 23 pruebas.

No se reemplazó nada en la máquina.

### Errores cometidos y lo que enseñaron

- **Las pruebas se ejecutaron contra un programa obsoleto, y cargo no dijo nada.** `cargo package`
  verifica el crate compilando una copia en `target/package/`. Con el cargo de la nightly fijada, esa
  compilación comparte su sitio en el directorio target con la compilación normal del programa.
  Después, cargo vigilaba la copia intacta en lugar de `src/main.rs` y daba el programa por `Fresh`
  tras cada edición. La siguiente ejecución de pruebas inició el programa antiguo, y casi todas las
  pruebas fallaron con respuestas de la versión antigua. Si la edición hubiera sido más pequeña, las
  pruebas podrían haber pasado contra un código que ya no existía. Se reprodujo a propósito:
  `cargo package`, `touch src/main.rs`, `cargo build -v` imprime `Fresh`. Con
  `cargo package --target-dir target/verify` imprime `Dirty` y recompila. Reglas: la verificación del
  paquete recibe siempre su propio directorio target, también con `cargo publish`. Y cada prueba se
  niega a iniciar un programa más antiguo que su código fuente.
- **Las conexiones del navegador sin usar se trataban como peticiones rotas.** Los navegadores abren
  una segunda conexión por adelantado y a menudo nunca la usan. Tras 5 segundos, Rusterpret la respondía
  con 408 y escribía `unreadable request -> 408 Request Timeout` en su log, una vez por cada carga de
  página. Ninguna prueba había cubierto una conexión que no envía nada, porque `curl` nunca hace eso.
  Se encontró en el log de la primera sesión con navegador, se reprodujo con una prueba y se corrigió:
  una conexión que nunca envía un byte se cierra en silencio. Una petición que se empezó y no se
  terminó sigue recibiendo 408. Regla: prueba lo que hacen los navegadores, no solo lo que hace
  `curl`.
- **La corrección de las conexiones silenciosas rompió una expectativa de la prueba aleatoria, y la
  ejecución en profundidad lo encontró.** Con una semilla nueva, la prueba aleatoria produjo una
  petición completamente vacía en la ronda 261. Desde la corrección anterior, una conexión así se
  cierra sin respuesta, y la prueba todavía esperaba una. Con la semilla fija de la ejecución normal
  de pruebas esta petición nunca aparece, así que solo la ejecución en profundidad con semillas nuevas
  podía encontrarla. La expectativa se corrigió y la ejecución se repitió con la misma semilla.
- **Se anotó una causa tras una sola medición.** Una ejecución del benchmark mostró la mitad del
  tiempo para una petición reutilizada, justo después de corregir el cliente de pruebas, y la
  diferencia se atribuyó al cliente. Cinco ejecuciones más lo desmintieron. Regla: una causa solo se
  anota después de reproducirla, y una afirmación sobre un benchmark necesita varias ejecuciones.
  Consulta la última sección de `BENCHMARKS.md`.
- **El cliente de pruebas cerraba primero la conexión.** Cerraba su lado de envío justo después de la
  petición. Cada conexión dejaba entonces un puerto del cliente en `TIME_WAIT` durante 30 segundos. La
  primera ejecución en profundidad de `testctl.py` (80,000 peticiones) agotó los 16,384 puertos
  efímeros y falló con `Can't assign requested address`. El servidor no tenía la culpa. Regla: un
  cliente de pruebas se comporta como un navegador y deja que el servidor cierre primero. Solo cierra
  su lado de envío en las peticiones que están incompletas a propósito.
- **La prueba de peticiones aleatorias podría haber fallado con una respuesta correcta.** Solo
  aceptaba 200, 400, 404, 405 y 431. Una consulta aleatoria puede ser un número grande válido, y
  entonces un error de desbordamiento (500) es la respuesta correcta. No ocurrió en las ejecuciones
  hechas hasta ahora, y la prueba ya lo acepta.
- **Los valores esperados calculados a mano estaban mal.** Los primeros valores de referencia del
  programa de prueba de ámbitos se calcularon de cabeza y tres de cuatro estaban mal, mientras que
  Rusterpret acertaba. Regla: los valores esperados de las pruebas salen de Rust nativo, y los valores
  de referencia fijos también se comprueban contra Rust nativo.
- **`curl --retry` repite con HTTP 500.** Un error en tiempo de ejecución apareció seis veces en una
  transcripción, lo que parecía un fallo del servidor y era el cliente reintentando. Regla: nada de
  `--retry` cuando la respuesta esperada es un error.
- **Un hallazgo apuntaba a la línea 1, columna 1.** La constante de cadena dentro de `assert!` no
  tiene una posición propia utilizable. Regla: los hallazgos usan la posición de la sentencia que los
  rodea, nunca la posición guardada en una constante.
- **Las pruebas se ejecutaron contra binarios compilados en otra carpeta.** Después de mover la
  carpeta del proyecto, `cargo test` reutilizó binarios de prueba compilados en la carpeta antigua.
  Llevan `CARGO_MANIFEST_DIR` y `CARGO_TARGET_TMPDIR` de la ruta antigua, no encontraron `README.md` y
  volvieron a crear la carpeta antigua para sus archivos temporales. Regla: después de mover un
  checkout, ejecuta `cargo clean` antes de las pruebas.
- **Las interfaces del compilador cambian de una nightly a otra.** Varios nombres diferían de los que
  tenían versiones anteriores del compilador. Regla: lee el código fuente del commit fijado antes de
  escribir contra él, y fija la fecha exacta.
- **Una función terminada faltaba en todos los documentos.** Las páginas y los sitios estaban terminados y probados en la copia de trabajo, pero ni el README ni el changelog los mencionaban, y el README aún decía que las cadenas no estaban admitidas. Se notó solo al preparar la publicación. Regla: una función está terminada cuando el changelog y el README la describen, en los seis idiomas, no cuando pasan sus pruebas.
- **Los documentos citaban cifras de un intérprete anterior.** El README y los límites conocidos aún decían de 25 a 28 ms hasta el límite de pasos y de 65 a 75 veces más lento que el código nativo, medidos antes de que el texto y las tuplas hicieran más grandes los valores. Las nuevas ejecuciones mostraron 28 ms y de 75 a 76 veces. Regla: cuando cambia el intérprete, el benchmark se vuelve a ejecutar antes de una publicación y cada cifra de los documentos se contrasta con él.

### Límites conocidos

- Un único punto de entrada por página con un parámetro como máximo, `x: i32`. Una página solo responde
  con el valor que devuelve `run`: sin códigos de estado, cabeceras ni cookies propios, y sin
  formularios, porque solo se acepta `GET`.
- Sin observador en segundo plano. Un archivo se comprueba cuando llega una petición.
- Solo se guarda en caché el contenido más reciente de cada página.
- Un hilo por conexión, sin keep-alive, sin TLS. Un servidor de desarrollo para una sola máquina.
- Probado solo en macOS 27 con Apple Silicon.
- La instalación necesita la toolchain nightly exacta con `rustc-dev` y `llvm-tools`, aproximadamente
  1.0 GB.
- El intérprete no está optimizado. `fib(27)` es entre 75 y 76 veces más lento que Rust nativo
  optimizado.
- Todas las mediciones se tomaron en una máquina que estaba en uso. Queda pendiente una ejecución en
  una máquina en reposo.
