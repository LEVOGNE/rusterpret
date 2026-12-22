# Registro de cambios

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · **Español** · [Français](../fr/CHANGELOG.md) · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

La memoria de desarrollo de Rusterpret. Recoge qué contiene cada versión y también por qué está
construido como está: las decisiones con sus motivos, las medidas de seguridad, los errores cometidos
por el camino y lo que se aprendió de ellos. La versión más reciente va primero. Las fechas tienen el
formato `YYYY-MM-DD`.

Las mediciones van en [`BENCHMARKS.md`](BENCHMARKS.md).

---

## 0.1.31 (2026-12-22)

La 0.1.31 cierra una fuga detrás de la interfaz para programas que estaba abierta desde la 0.1.24: un programa podía distinguir una conjetura acertada de la ruta del cargo home o de la carpeta de caché de una equivocada. Detrás de la interfaz ya no se sustituye ningún texto. Sin la interfaz nada cambia.

### Seguridad: una conjetura del cargo home o de la carpeta de caché se responde como una equivocada

Hasta la 0.1.30 el texto de un diagnóstico y de un mensaje se recorría en busca de las rutas reales del cargo home y de la carpeta de caché, y cada una se sustituía por su marcador. Un programa que escribía una conjetura en un `compile_error!`, en una línea que el compilador cita, en un flag para el compilador o como nombre de un archivo recibía `<cargo-home>` o `<cache>` donde la conjetura era correcta, y su propio texto donde era equivocada, muchas conjeturas en una sola petición. Para la toolchain esto se cerró en la 0.1.29. Ahora el lugar del que viene una ruta decide cómo se llama, y no se recorre ningún texto:

- **El compilador** nombra él mismo el archivo de un crate `<cargo-home>/…`, porque el crate se compila así, y un archivo de la biblioteca estándar `<toolchain>/…`, desde la 0.1.29. Lo que escribió un programa vuelve tal como lo escribió.
- **Un archivo fuera de la carpeta servida que una página nombró ella misma,** que se rechaza detrás de la interfaz, es `<outside>` en los datos de un diagnóstico, exista la ruta o no. Hasta la 0.1.30 una conjetura acertada de la carpeta de caché volvía allí como `<cache>/…`.
- **Un mensaje de Rusterpret** sobre la preparación de las dependencias nombra una ruta de la carpeta de caché, del cargo home o de la copia para cargo por su marcador en el lugar donde se escribe, `<cache>/…`, `<cargo-home>/…` o `<copy>/…`.
- **Los argumentos del compilador que muestra `describe`** se nombran argumento por argumento: uno que es una ruta, o que termina en una después de `=`, se muestra por su marcador; todo otro argumento se muestra tal como es, también un `--cfg` con una ruta adivinada en su valor.
- **Un proyecto dentro del workspace de una carpeta superior** se rechaza detrás de la interfaz con las palabras `a folder above the served folder` donde estaba la ruta de esa carpeta, lo que le decía a un programa qué carpeta superior contiene un workspace. Sin la interfaz la ruta se nombra como antes.
- **Una biblioteca estándar que no se puede preparar,** hallado mientras se comprobaba esta versión; afectadas están de la 0.1.19 a la 0.1.30, y solo se ejecutó la 0.1.30: el rechazo nombraba el archivo de configuración de cargo por encima de la carpeta de caché que lo impide, con su ruta real, como `…/.cargo/config.toml names include`, o citaba lo que cargo decía de él, también para una configuración debajo de la carpeta personal; la sustitución de texto no lo quitaba. Detrás de la interfaz la respuesta lleva ahora solo el motivo, como `the standard library is not prepared, because a configuration of cargo above the folder of the cache would change it`, y dice que lo que lo impide se nombra en la salida del servidor. Sin la interfaz la respuesta es como antes.

### Comportamiento cambiado a propósito

Detrás de la interfaz un programa recibe lo que escribió él mismo donde antes recibía un marcador: el valor de un `--cfg` o de un `--check-cfg` con una ruta dentro, en los argumentos que muestra `describe`, y el nombre de un archivo que una página o una biblioteca local incorpora por una ruta absoluta, en el texto del diagnóstico que lo rechaza. En los datos de ese diagnóstico el archivo es `<outside>`.

### El precio, y lo que queda abierto

- Un diagnóstico sobre un archivo que una página nombró por una ruta absoluta de la carpeta de caché mostraba `<cache>/…` y ahora muestra la ruta tal como la escribió la página, y `<outside>` en los datos.
- Detrás de la interfaz el rechazo de una biblioteca estándar que no se puede preparar ya no dice qué ajuste lo impide, tampoco donde no nombraba ninguna ruta. El operador lo lee en la salida del servidor.
- **`about` le dice a una sesión del playground la ruta de su carpeta** (L5 del inventario). Se examinó para esta versión y no es pequeño: el propio playground lee esa carpeta de `about`. Se queda con el límite del playground.
- **El rechazo breve de la biblioteca estándar sigue distinguiendo cuatro motivos y 501 de 503,** detrás de la interfaz: una configuración que cambiaría la biblioteca, una que cargo no puede leer, un paquete de otro origen, y todo lo demás. Se deja así a propósito; ninguno de ellos nombra un lugar.
- Lo que lista el inventario de `CONTRIBUTING.md`.

### Aún no admitido en la 0.1.31

- Lo que lista la 0.1.30.

### Pruebas

- La suite tiene 428 pruebas donde la 0.1.30 tenía 423: 421 se ejecutan en `quick`, y siete se ignoran allí como antes. La prueba de una conjetura acertada y una equivocada pregunta ahora por los tres lugares, el cargo home, la toolchain y la carpeta de caché, como texto de un diagnóstico y como archivo que nombra una página; estaba en rojo para el cargo home con la 0.1.30. Nueva: una conjetura acertada y una equivocada en una biblioteca local que no compila, en un manifiesto como ruta de una dependencia y como nota, y en un flag para el compilador, se responden igual en el cuerpo, en `describe`, en `about` y en el registro; estaba en rojo para la biblioteca local con la 0.1.30. La prueba de una ruta en un mensaje compara un archivo de la carpeta de caché que nombra una página con uno que no existe. Nuevas tras la revisión: cada argumento que muestra `describe`, para una página y una biblioteca local, como dependencia de ruta y como miembro de un workspace con flags del proyecto que contienen un espacio, nombra una ruta solo por un marcador o dentro de la carpeta servida (las listas están en `research/2026-12-22-0.1.31/arguments-shown.txt`); un mensaje de cargo que no se puede guardar nombra su lugar como `<cache>/…` y el fallo sin una ruta, y un manifiesto de más de 16 MiB se rechaza detrás de la interfaz sin un lugar; una biblioteca estándar que no se puede preparar, por un ajuste de una configuración por encima de la caché, por una configuración que cargo no puede leer y por una carpeta de caché en la que no se puede escribir, responde 501 o 503 sin un lugar mientras la salida del servidor lo nombra; y un proyecto dentro del workspace de una carpeta superior, por los dos caminos que toma el rechazo, con un lockfile que encaja y con uno que hay que escribir. **Se lee cada respuesta detrás de la interfaz en cada prueba,** con sus cabeceras, por HTTP, la API, MCP por HTTP y MCP por la entrada estándar, y con ellas cada línea del registro que da la interfaz: en busca de cada forma de escribir la carpeta de caché con las copias que contiene, el cargo home, la toolchain, la carpeta personal y la carpeta temporal del servidor, después de quitar la propia carpeta servida. En una ejecución de la suite se leyeron 4,973 respuestas. Se nombran once pruebas en las que un programa escribe él mismo una ruta así y la recibe de vuelta; una prueba sostiene esa lista y ejecuta cada una de ellas sola para ver que de verdad recibe de vuelta una ruta así.
- Mutaciones: un argumento del compilador recorrido de nuevo como texto, la carpeta por encima de la carpeta de caché o por encima de la carpeta servida nombrada detrás de la interfaz, una ruta de la copia nombrada sin `<copy>`, y una duodécima prueba en la lista que no escribe ninguna ruta: cada una pone una prueba en rojo. La revisión encontró dos de ellas en verde sobre el primer candidato; se elimina una rama de la función nueva a la que nada llegaba, para una ruta del cargo home.

### Medido

En la máquina Linux, cada fase de `measure.py` salvo `install` contra la 0.1.30 tal como se instala desde crates.io, el 2026-12-22 de 12:44 a 14:27, sobre el programa que se publica (`BENCHMARKS.md`, `research/2026-12-22-0.1.31/measurement/`); las 35 esperas a una máquina en reposo alcanzaron su umbral, y tres ejecuciones se repitieron.

- **La petición después de una edición es tan rápida como con la 0.1.30:** de 7 líneas 6.181 a 6.295 ms en la mediana junto a 6.205 a 6.283 ms, de 196 líneas 35.360 a 36.137 ms junto a 35.550 a 36.546 ms. Diez de los once programas de ejemplo dan el mismo número de pasos, y el número de `system.rs` varía de una ejecución a otra con ambas.
- **Tres filas quedan más altas y fuera de los rangos de las ejecuciones,** el arranque del proceso, fib(27) y la petición detenida por el límite de pasos, ninguna de las cuales ejecuta una línea que esta versión haya cambiado. Tres programas por turnos, la 0.1.30 tal como se instala, la 0.1.30 compilada en esta máquina desde su etiqueta y la 0.1.31, dieron medianas que se solapan en las tres filas, para fib(27) con la 0.1.31 entre las dos compilaciones de la 0.1.30: sigue a la compilación, no al código.
- **Una conjetura acertada tarda lo mismo que una equivocada,** medido por primera vez: 1,000 pares para cada una de la carpeta de caché, el cargo home y la toolchain, como texto y como archivo, con medianas de 4.689 a 5.092 ms que difieren en -0.021 a +0.013 ms sin dirección.
- **Memoria** como con la 0.1.30: tras 100,000 preparaciones de cuatro clientes sobre cuatro páginas los procesos de análisis retienen 343.5 MiB de memoria anónima.

### Verificación de la 0.1.31

`testctl.py full` pasó en `7cc029cb`, en una copia aislada. Ejecutado: formato y lint del programa, del paquete de fuzzing y del invitado, las 421 pruebas con 7 ignoradas, la página del playground, el cliente de referencia con el TypeScript SDK 1.32.2 por ambos transportes, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797947568 en 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, sin encontrar nada en el presupuesto en ninguno, el arranque en frío y el paquete. Tomado de una ejecución anterior: nada. Omitido: dos partes de dos pruebas del tipo `case-folding` en las pruebas y en las de la biblioteca estándar de macOS, porque el sistema de archivos de esta máquina distingue mayúsculas y minúsculas; y Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. Los comandos del README no se ejecutaron de nuevo para esta versión.

Un agente del equipo que no escribió el código comprobó el candidato y dos deltas junto a la 0.1.30 (rama `review-0.1.31`). Sobre `275b08e` no encontró ninguna ruta real del cargo home, de la carpeta de caché, de la toolchain o de la carpeta personal detrás de la interfaz que el proyecto no hubiera escrito él mismo, en 36 causas y 40 pares de una conjetura acertada y una equivocada, de los que la 0.1.30 distinguía 15, y dijo que se publicara una vez que la prueba de los documentos estuviera en verde; encontró dos mutaciones que las pruebas dejaron en verde, que ahora están en rojo. El coordinador no publicó por eso: la versión quita la red que atrapaba una ruta real en un texto, así que la prueba de que no queda nada es lo principal, y pidió la guarda que lee cada respuesta, cada argumento mostrado, y los casos que la revisión no había ejecutado. Sobre el delta `875168a` el revisor no encontró nada en el programa; su suite tuvo 419 aprobadas, 7 ignoradas y 1 fallida, la prueba de los documentos, que esperaba las traducciones. Sobre el segundo delta `bdb1562`, que cierra lo que el desarrollador encontró en el rechazo de la biblioteca estándar, ejecutó ocho casos de una biblioteca que no se puede preparar detrás de la interfaz y no encontró ninguna ruta en GET, `run`, `describe` y MCP, el mensaje completo en la salida del servidor, y las respuestas sin la interfaz como con la 0.1.30; la suite tuvo 420 aprobadas, 7 ignoradas y la misma 1 fallida, y la mutación de un duodécimo nombre está en rojo. Dijo que se publicara. No ejecutado por el revisor: fuentes de la toolchain que faltan o se han movido, un bloqueo, un cargo home del servidor que es un enlace, el registro de la interfaz, `write`, `list` y `move`, un miembro de un workspace con `<copy>`, y la comparación de los tiempos; las cabeceras y el camino a través de un lockfile escrito de nuevo los comprobó solo a través de la suite.

En un Mac con Apple M5 Max (macOS 27.3) el agente «Rusterpret Debugger» ejecutó el candidato y el segundo delta (`research/2026-12-22-0.1.31/mac-275b08e0/`, `mac-bdb15625/`, `mac-bdb15625-cargo/`). Sobre `275b08e`: 306 respuestas registradas de nueve casos en dos disposiciones de las rutas, por GET, la API con `get`, `run`, `evaluate`, `describe` y `log`, y MCP por HTTP y por la entrada estándar, con sus cabeceras, no contenían ninguna de las cuatro formas privadas de escribir la carpeta de caché (bajo `/tmp` y bajo `/private/tmp`) y el cargo home; `describe` de un proyecto con un crate nombró `<cache>/` en sus argumentos; y sin la interfaz el cuerpo, el estado y cada cabecera fueron los de la 0.1.30 tal como se instala. De 424 pruebas 301 pasaron por completo y 10 en parte, 84 se omitieron por sus tipos, 28 están ignoradas allí, y 1 falló, la prueba de los documentos. Las dos pruebas de una conjetura acertada y una equivocada no se ejecutaron allí, se omiten por el tipo `isolation-probe`, y no ejecutó ninguna conjetura propia. Sobre `bdb1562`: una carpeta de caché en la que no se puede escribir respondió 503 detrás de la interfaz sin la ruta de la caché en cabeceras y cuerpo, en ambas formas de escribirla; las pruebas de la biblioteca estándar que no se puede preparar, del workspace de una carpeta superior y de los argumentos mostrados pasaron solas, y la guarda no tuvo ninguna coincidencia que no se esperara. De 428 pruebas 297 pasaron por completo y 8 en parte, 94 se omitieron, tres de ellas a mano antes del arranque porque una parte de ellas no lleva ningún tipo, 28 están ignoradas allí, y 1 falló, la prueba de los documentos; 20 comparaciones con cargo se ejecutaron de nuevo después de corregir su lanzador y pasaron.

### Errores cometidos en la 0.1.31 y lo que enseñaron

- **Una frase sobre un camino que nadie ejecutó.** El desarrollador escribió que un servidor cuya biblioteca estándar no se puede preparar termina antes de imprimir su dirección, de modo que ninguna respuesta detrás de la interfaz podía nombrar un lugar. Eso se leyó del código y era falso: el servidor arranca desde la 0.1.19 y responde a cada página con el motivo. Ejecutadas con la interfaz, tres ramas de ese motivo nombraron un archivo por encima de la carpeta de caché. La regla: una frase sobre lo que no puede ocurrir es un caso que hay que ejecutar.
- **Una sustitución de texto no puede saber quién escribió el texto.** Desde la 0.1.23 una ruta se ocultaba buscándola en una respuesta, y tres versiones cerraron cada una un camino por el que un programa podía poner allí su propio texto (la 0.1.26 para lo que imprime una página, la 0.1.29 para la toolchain, esta para el resto). La regla: lo que no debe decirse se nombra donde se escribe, por quien sabe de dónde viene, y en una respuesta nunca se busca.

## 0.1.30 (2026-12-22)

La 0.1.30 empieza el final del endurecimiento de la 0.1.x. Un inventario de todo lo que la 0.1.x aún deja abierto está en `CONTRIBUTING.md`, 82 puntos por tipo, y esta versión cierra los dos resultados falsos silenciosos de ese inventario que se podían cerrar: una carga lanzada con `panic_any` dentro de un crate tiene ahora su lugar, y un elemento en `.ctors` o `.dtors` se rechaza en lugar de no ejecutarse en silencio. La revisión independiente encontró un tercero del mismo tipo, en versiones desde la 0.1.23: una carga lanzada en una función que registra a quien la llama nombraba el lugar equivocado. Una página que respondía con la 0.1.29 responde igual, salvo en estos tres casos.

### Corrección: el lugar de una carga lanzada dentro de un crate

`std::panic::panic_any(7u8)` dentro de un crate o de la biblioteca estándar: Rust nativo imprime `panicked at <file>:<line>:<column>:` y debajo `Box<dyn Any>`. Desde la 0.1.23 Rusterpret respondía `a panic without a message left the page`, y los datos del error no tenían `location`, porque el lugar se tomaba de la cadena de llamadas, que solo tiene líneas para una página y una biblioteca local. Ahora el lugar es el que la biblioteca entrega a su manejador: el intérprete lee la `Location` con la que se llamó a la función `std::panicking::panic_with_hook` y deja que la biblioteca la escriba. El cuerpo es `panicked at <cargo-home>/vendor/…/src/lib.rs:14:5:` con `Box<dyn Any>` debajo, `error.location` nombra ese lugar, y la línea y la columna son las de `cargo run`. Una carga pasada con `resume_unwind` no tiene lugar de forma nativa y aquí tampoco. Un pánico con un texto y una carga lanzada en una página responden como antes, byte por byte.

### Corregido, en versiones desde la 0.1.23: una carga lanzada donde se registra a quien llama

Encontrado por la revisión independiente (F8) y confirmado en un Mac, también en la 0.1.29 tal como se publicó. Una función marcada con `#[track_caller]` que lanza una carga con `panic_any`, en una página o una biblioteca local: Rust nativo nombra la línea de quien la llama, y Rusterpret nombraba la línea del `panic_any` en su propia respuesta, en el cuerpo y en `error.location`. Para una biblioteca local con `#[track_caller] pub fn tracked() -> i32 { panic_any(1i32) }` llamada desde la página, `cargo run` dice `index.rs:26:14` y Rusterpret decía `mylib/src/lib.rs:3:5`. El lugar venía de la cadena de llamadas, que guarda dónde estaba la función y no lo que quien la llama le pasó. Lo que recibían el manejador de la biblioteca estándar y un manejador de la página era correcto desde siempre; equivocada era solo la respuesta de Rusterpret. Ahora el lugar de toda carga que se lanza es la `Location` que la biblioteca entrega a su manejador, en una página, una biblioteca local y un crate por igual. Llamada a través de un puntero a función, una función así nombra su propia primera línea, como de forma nativa. Una carga lanzada en una función que no registra a quien la llama, y todo pánico con un texto, responden como antes, byte por byte; un texto lanzado en una función que registra a quien la llama ya era correcto antes y ahora lo sostiene la misma prueba.

### Un cambio de comportamiento a propósito: un elemento en `.ctors` o `.dtors` se rechaza

Una función puesta en la sección `.ctors` o `.dtors` se ejecuta antes o después de `main` con enlazadores que llevan esas secciones antiguas a `.init_array` y `.fini_array`, como GNU ld, y no se ejecuta con el enlazador de la toolchain. Medido de forma nativa con la toolchain fijada (`research/2026-12-22-0.1.30/linkers/`): un programa que cuenta en una función de `.ctors` imprime `0` con el enlazador de la toolchain y `1` con `-Clink-arg=-fuse-ld=bfd`. Rusterpret no enlaza nada y descarta `linker`, `linker-flavor` y `link-arg`, así que hasta la 0.1.29 una página con un elemento así respondía como con el enlazador de la toolchain, también para un proyecto que nombra otro enlazador, sin decir nada. Ahora un elemento así se rechaza con 501, como un elemento en `.init_array` desde la 0.1.17, en una página, una biblioteca local y un crate. El precio: una página cuyo elemento en `.ctors` no hace nada de forma nativa con el enlazador de la toolchain respondía 200 y ahora responde 501.

### El inventario de lo que la 0.1.x deja abierto

`CONTRIBUTING.md` empieza su trabajo abierto con "What 0.1.x still leaves open (inventory of 2026-12-22)": 82 puntos sacados de cada "Left open by", cada "stays open", cada "not checked" de una verificación y de los límites conocidos, cada uno con su origen, su tipo (10 resultados falsos, 6 fugas detrás de la interfaz, 6 bloqueos, 27 pruebas que faltan, 22 de comodidad, 11 huecos en la medición), la prueba que sostiene su estado abierto o la indicación de que ninguna lo hace, y una propuesta. Una segunda lectura lo comprobó contra sus fuentes. La hoja de ruta nombra el orden que se sigue de él.

### Dejado fuera tras medir

- **Una tabla hash como en el programa nativo.** La biblioteca estándar se prepara con `--cfg miri`, con lo que `hashbrown` toma su grupo de 8 bytes en lugar del grupo SSE2 de 16; por eso un conjunto de 1 a 7 elementos tiene una capacidad de 7 donde el nativo tiene 14, y por eso el recorrido de un mapa con un hasher fijo difiere a partir de 100 entradas. Una variante que prepara `hashbrown` sin esa marca da la tabla nativa y hace un 42 a 45 por ciento más lenta una página que llena tablas hash (12.3 a 12.6 ms junto a 17.9 ms para la página de la variante con x = 1,000). No se adopta: Rust promete `capacity()` como cota inferior y el orden de un `HashMap` como arbitrario.
- **La cuarta arena del asignador de memoria,** véanse los benchmarks de la 0.1.29: un proceso de análisis que espera a los hilos de su último análisis no toma una cuarta arena y sigue reteniendo más que la 0.1.26; no se adopta.

### El precio, y lo que queda abierto

- Una página con un elemento en `.ctors` o `.dtors` recibe 501 donde antes respondía.
- **`module_path!` y `type_name` nombran el crate de una página `rusterpret_source`,** también para una página de un proyecto, cuyo manifiesto nombra su crate. Recibe una versión propia después de la 0.1.32: con otro nombre la primera preparación de una página traduce 67 en lugar de 30 funciones de la biblioteca, porque las instancias genéricas hechas en la página llevan ese nombre en la clave con la que se guardan.
- Lo que lista el inventario.

### Aún no admitido en la 0.1.30

- Un elemento en la sección `.ctors` o `.dtors`.
- Lo que lista la 0.1.29.

### Pruebas

- La suite tiene 423 pruebas donde la 0.1.29 tenía 418: 416 se ejecutan en `quick`, y siete se ignoran allí como antes. Nuevas: un enlace que no lleva a ninguna parte, como módulo y como texto incorporado, con y sin la interfaz, es el diagnóstico del compilador y responde después de que su archivo exista; sin la interfaz un crate que incorpora una tubería con nombre recibe 503 en `--cargo-limit`, y el mismo servidor responde después de que la tubería ya no se incorpore. Cambiadas: la prueba de una carga lanzada dentro de un crate espera el lugar de `cargo run` en el cuerpo y en los datos, donde sostenía el lugar que faltaba; la prueba de las secciones que ejecuta el cargador espera 501 para `.ctors` y `.dtors`, donde sostenía que `.ctors` sigue permitido. Nuevas tras la revisión: una carga y un texto lanzados donde se registra a quien llama, en la página y en una biblioteca local, directamente, a través de una segunda función y a través de un puntero a función, y con un manejador de la página, cada uno junto a `cargo run`, con y sin la interfaz; en la misma prueba una función de la página con el nombre `std::panicking::panic_with_hook` a la que llama un crate, que una lectura del marco más externo con ese nombre toma por el de la biblioteca (esa mutación está en rojo ahora). Una carga lanzada en el límite de pasos y en el límite de memoria es un error de la página en cada caso probado: el lugar y `Box<dyn Any>`, después, para unos 20 valores del contador de un bucle, `a panic without a message left the page`, porque los pasos se acaban mientras se lee el texto de la carga, después el límite de pasos; en el límite de memoria la respuesta pasa del lugar directamente al límite. Y una prueba lee lo que lista `git ls-files`: ninguna carpeta de compilación, ningún par de nombres que solo difieren en mayúsculas y minúsculas, ningún archivo de más de 1 MiB salvo los changelogs, los benchmarks, las pruebas y el programa.
- Mutaciones (`research/2026-12-22-0.1.30/mutations.txt`): un enlace contado como archivo especial sigue en verde también con la prueba nueva; es equivalente salvo por una carrera, porque un enlace se resuelve antes de que se pregunte por su tipo.

### Medido

En la máquina Linux, cada fase de `measure.py` salvo `install` contra la 0.1.29 tal como se instala desde crates.io, el 2026-12-22 de 02:44 a 04:26 (`BENCHMARKS.md`, `research/2026-12-22-0.1.30/measurement/`); las 35 esperas a una máquina en reposo alcanzaron su umbral, y una ejecución que vio 0.65 procesadores usados por otros se repitió.

- **Ninguna petición es más lenta que con la 0.1.29:** la petición después de una edición de 7 líneas 6.151 a 6.162 ms en la mediana junto a 6.187 a 6.284 ms, de 196 líneas 35.295 a 36.017 ms junto a 35.294 a 35.997 ms, una petición sin cambios 0.147 a 0.171 ms junto a 0.145 a 0.171 ms. Diez de los once programas de ejemplo dan el mismo número de pasos, y el número de `system.rs` varía de una ejecución a otra con ambas.
- **Memoria:** tras 100,000 preparaciones de cuatro clientes sobre cuatro páginas los procesos de análisis retienen 361.6 MiB de memoria anónima (la 0.1.29 en su propia medición: 379.1 MiB); tras 20,000 retienen 339.5 MiB donde la 0.1.29 retiene 308.3 MiB en la misma ejecución y retuvo 335.9 MiB en la suya. Lo que retienen de más desde la 0.1.27 no ha cambiado.
- **La compilación medida** es la del commit `9a0ad0c`, 2,687,080 bytes junto a 2,682,048 bytes de la 0.1.29; el programa publicado difiere de ella en el lugar de una carga lanzada donde se registra a quien llama, que ninguna petición medida recorre, y en una frase de la descripción del esquema de salida.
- **Sobre el código final** la fase `benchmarks` se ejecutó dos veces más por turnos con la 0.1.29, una vez bajo carga en el disco y otra en una máquina en reposo, y la petición después de una edición de 59 líneas quedó 0.003 a 0.2 ms más alta en ambas; tres programas por turnos solo en esa fila, la 0.1.29, la compilación de `9a0ad0c` y la de `dba962d`, dieron medianas que se solapan (6.823 a 6.968 ms). Es la dispersión entre ejecuciones, no un precio (`BENCHMARKS.md`).

### Verificación de la 0.1.30

`testctl.py full` pasó en `2415a1ff`, en una copia aislada. Ejecutado: formato y lint del programa, del paquete de fuzzing y del invitado, las 416 pruebas con 7 ignoradas, la página del playground, el cliente de referencia con el TypeScript SDK 1.32.2 por ambos transportes, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797921177 en 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, sin encontrar nada en el presupuesto en ninguno, el arranque en frío y el paquete. Tomado de una ejecución anterior: nada. Omitido: dos partes de dos pruebas del tipo `case-folding` en las pruebas y en las de la biblioteca estándar de macOS, porque el sistema de archivos de esta máquina distingue mayúsculas y minúsculas; y Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. Una ejecución de `full` sobre `8a106c97` falló en las pruebas con la biblioteca estándar de macOS, porque la nueva prueba de una carga en el límite de pasos fijaba un número de vueltas de un bucle que solo es correcto con la biblioteca de x86_64; desde entonces la prueba busca el límite por sí misma y pasó con ambas bibliotecas. Los comandos del README no se ejecutaron de nuevo para esta versión.

Un agente del equipo que no escribió el código comprobó el candidato y un delta junto a Rust nativo (rama `review-0.1.30`). Sobre `45bba70` no encontró nada en lo que cambia la 0.1.30 y dijo que se publicara una vez que la prueba de los documentos estuviera en verde; su suite tuvo 412 aprobadas, 7 ignoradas y 1 fallida, la prueba de los documentos, que esperaba las traducciones. Encontró F8, que es anterior a esta versión, y dos mutaciones que las pruebas no pusieron en rojo: una que lee el marco más externo con el nombre de la función de la biblioteca, y una que lee un lugar también para una carga pasada con `resume_unwind`. Sobre el delta `dba962d` dijo que se publicara: F8 está corregido en cada forma que probó, 28 casos responden como `cargo run`, sus 61 y 95 páginas responden como con la 0.1.29 salvo por el número de funciones conservadas de la biblioteca, 975 donde la 0.1.29 conserva 973, y la suite tuvo 415 aprobadas, 7 ignoradas y 1 fallida, la misma. La primera mutación y una que toma el lugar de la cadena de llamadas están en rojo ahora; la segunda es equivalente, allí la biblioteca no entrega ningún lugar. Comprobado por el revisor solo a través de la suite: un miembro de un workspace, el enlace que no lleva a ninguna parte, la tubería en un crate sin la interfaz, `.ctors` en un crate y en una biblioteca local, y los límites de pasos y de memoria. No ejecutado de nuevo por él: 20 páginas y más, el reemplazo de un proceso de análisis, y un crate compilado de nuevo.

En un Mac con Apple M5 Max (macOS 27.3) el agente «Rusterpret Debugger» ejecutó el candidato dos veces (`research/2026-12-22-0.1.30/mac-45bba70e/`, `mac-f8-45bba70e/`, `mac-dba962d8/`). Sobre `45bba70`: de 420 pruebas 301 pasaron por completo y 10 en parte, 80 se omitieron por sus tipos, 28 están ignoradas allí, y 1 falló, la prueba de los documentos, como en Linux; la prueba del enlace se omitió por completo por el tipo `fs-links` y la de la tubería en un crate por `fifo`. Seis ejecuciones de `cargo run` junto a doce respuestas, un texto, un `u8` y un tipo propio lanzados en una biblioteca local y en un crate, con y sin la interfaz: mensaje, archivo, línea y columna coincidieron en las doce. `.ctors` solo no es un nombre de sección en macOS, y cargo y ambos caminos del servidor responden con el mismo error del compilador; `__DATA,.ctors` responde 200 con cargo y con ambos caminos, como antes. Memoria por turnos con la 0.1.29 tal como se instala desde crates.io, tres pares, 24 páginas, 6,000 cambios: el servidor retiene 34.59 a 34.67 MiB residentes con la 0.1.29 y 34.64 a 34.69 MiB con la 0.1.30, el proceso de análisis 129.78 a 130.38 MiB y 128.34 a 130.34 MiB, y el p95 de la petición después de un guardado es 7.16 a 7.21 ms y 7.16 a 7.26 ms. Confirmó F8 sobre `45bba70` y sobre la 0.1.29 tal como se publicó, y encontró la carpeta de compilación en el candidato. Sobre `dba962d`, desde un checkout nuevo en un sistema de archivos que no distingue mayúsculas y minúsculas, con 7,065 archivos y nada cambiado después: 15 casos de `cargo run` junto a 30 respuestas, con y sin la interfaz, coincidieron en la salida del manejador, el mensaje, el archivo, la línea y la columna, en el cuerpo y en `error.location`; de 423 pruebas 302 pasaron por completo y 10 en parte, 82 se omitieron por sus tipos, 28 están ignoradas allí, y 1 falló, la prueba de los documentos.

### Publicación de la 0.1.30

Publicado el 2026-12-22: el commit `8919f1d` con la etiqueta `v0.1.30` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.30 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: `main` y la etiqueta se enviaron y se leyeron de vuelta del servidor antes de publicar el crate, y lo que listaba `git status --short` se leyó antes del commit. La entrada del MCP Registry es el paso del coordinador.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-22-0.1.30/publication/`). Ejecuciones sueltas, no una medición:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.30 desde crates.io en un directorio vacío (`--root`) en 15.6 segundos, la compilación 14.9 segundos. El primer arranque del comando instalado tardó 15.0 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de un cambio.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.29, lo reemplazó por la 0.1.30 en 15.4 segundos. Antes, la 0.1.29 servía `hello.rs` con `42`; después, el primer arranque preparó la biblioteca estándar de la 0.1.30 e imprimió su dirección tras 15.1 segundos, y la 0.1.30 sirvió `42`. La carpeta de la 0.1.29 se quedó en la carpeta de caché junto a la nueva, con 101 MB cada una.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, la toolchain con las fuentes de la biblioteca estándar (1.5 GB) y `rusterpret` 0.1.30 en 43.9 segundos, la compilación 17.2 segundos. Un bash nuevo en ese directorio home encontró `rusterpret`; sirvió `42`, y `48` después de un cambio. Su primer arranque tardó 41.2 segundos mientras otro trabajo cargaba la máquina, y 14.1 segundos cuando se repitió con una carpeta de caché vacía en una máquina tranquila.
- Un clon nuevo del repositorio, en `8919f1d` con la etiqueta `v0.1.30`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 416 superadas y 7 ignoradas, en 201.1 segundos.
- Lo nuevo de esta versión, con el comando instalado: en una página, una carga lanzada en una función que registra a quien la llama nombró la línea de quien la llama, `page.rs:10:14`, donde la 0.1.29 tal como se instaló nombra `page.rs:3:5`; una carga lanzada en una función que no registra a quien la llama nombró su propia línea, `page.rs:8:14`, como antes.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

- Añadido después de la publicación: en un Mac con Apple M5 Max (macOS 27.3) el agente "Rusterpret Debugger" comprobó la 0.1.30 publicada, instalada desde crates.io con `--locked` en un cargo home nuevo, cuyo paquete es la etiqueta `8919f1d` (`research/2026-12-22-0.1.30/mac-published/`). La primera página y su cambio respondieron `41` y `42` en el mismo proceso. 15 casos de una carga y un texto lanzados donde se registra a quien llama se ejecutaron junto a `cargo run`: las 30 respuestas, con y sin la interfaz, coincidieron en el estado, el mensaje y el lugar. Sin una lista de pruebas hecha a mano y solo con `RUSTERPRET_TEST_SKIP`: de las 423 pruebas de la etiqueta pasaron por completo 303, 10 con una parte omitida, 82 se omitieron por sus tipos, entre ellas la prueba de los límites de pasos y de memoria por el tipo `duration`, 28 estaban ignoradas, y ninguna falló; los 801 listeners se quedaron dentro del rango asignado a esa máquina.

### Errores cometidos en la 0.1.30 y lo que enseñaron

- **Carpetas de compilación en el repositorio.** Las etiquetas `v0.1.28` y `v0.1.29` llevan 27 y 54 archivos de dos carpetas de compilación, `target-arm` y `target-b01534`, 11.8 MB en `v0.1.29`: cuatro programas de unos 2.68 MB cada uno y los archivos que cargo guarda junto a ellos, entre ellos rutas de la máquina que los compiló (la carpeta de la toolchain y una carpeta temporal), y ninguna credencial. Una compilación con una carpeta de destino de otro nombre que `target` no estaba cubierta por `.gitignore`, y `git add -A` la incorporó. El candidato de la 0.1.30 llevaba una tercera, `target-lab`, con 25,138 archivos; la comprobación en el Mac la encontró, porque nombres en ella chocan en un sistema de archivos que no distingue mayúsculas y minúsculas, y 19 archivos diferían tras un checkout nuevo. El paquete en crates.io nunca contuvo ninguna de ellas: se construye a partir de una lista de lo que incluye, y los paquetes de la 0.1.28 y la 0.1.29 tienen 356 archivos cada uno. Las tres carpetas se eliminaron, `.gitignore` nombra `/target-*/`, las etiquetas no se reescriben, y una prueba lee `git ls-files`. La regla: antes de un commit se lee `git status --short`, no se añade con `git add -A` nada que no se haya leído allí, y una compilación con una carpeta propia queda fuera del árbol de trabajo.
- **Una prueba que sostenía como permitida una diferencia silenciosa.** Desde la 0.1.17 una prueba decía que `.ctors` "sigue permitido" y comparaba con el programa nativo bajo un solo enlazador. El programa nativo con otro enlazador ejecutó la función. La regla: una comparación con el programa nativo nombra el ajuste en el que se hizo, y donde un ajuste del proyecto cambia el resultado nativo y aquí se descarta, el caso se rechaza.

## 0.1.29 (2026-12-21)

La 0.1.29 nombra la biblioteca estándar por un marcador detrás de la interfaz para programas. La biblioteca que usa allí el análisis está preparada de modo que el propio compilador escribe `<toolchain>/…` para sus archivos, y ya no se reemplaza para ello ningún texto de un diagnóstico; una página alcanza sus fuentes solo por ese marcador. Sin la interfaz nada cambia: el servidor usa una biblioteca preparada como en la 0.1.28, los mismos bytes, y cada respuesta es la de la 0.1.28.

### Detrás de la interfaz la biblioteca estándar se nombra por su marcador

Hasta la 0.1.28 la biblioteca estándar preparada llevaba la ruta real de la toolchain en los nombres de sus archivos, y detrás de la interfaz el texto de un diagnóstico se reemplazaba después: cada forma de escribir esa ruta se convertía en `<toolchain>`. Eso daba dos maneras de confirmar una ruta adivinada de la toolchain, ambas encontradas en la 0.1.26: una página que ponía una conjetura en un `compile_error!` recibía el marcador donde era correcta, e `include!` o `#[path]` con una ruta adivinada hacia las fuentes de la biblioteca solo compilaba cuando la conjetura era correcta, porque el compilador leía esas fuentes por esa ruta.

- **Dos bibliotecas preparadas.** Sin la interfaz la biblioteca se prepara como en la 0.1.28, con los mismos flags y la misma receta; una carpeta nueva de la 0.1.29 contiene los mismos 50 archivos, byte a byte, que la carpeta de la 0.1.28 tal como se instaló. Detrás de la interfaz, con `--api`, `rusterpret mcp` y en cada sesión del playground, se prepara una segunda carpeta con `--remap-path-prefix` para cada forma de escribir la ruta de la toolchain, de modo que el compilador nombra los archivos de la biblioteca `<toolchain>/…` en los diagnósticos, en los lugares de un pánico y en `file!()` de la biblioteca. Ningún archivo de esa carpeta contiene la ruta real.
- **No se reemplaza ningún texto para la toolchain.** Detrás de la interfaz el texto de un diagnóstico y los lugares en los valores vienen del compilador tal como son. Una página que escribe `<toolchain>/…` en su propio texto, en una constante, en un archivo que incorpora, en un pánico o en un `compile_error!` lo recibe tal como lo escribió, con y sin la interfaz.
- **Las fuentes de la biblioteca se alcanzan por el marcador.** El cargador lleva `<toolchain>/…` a las fuentes de la biblioteca de la toolchain y a ningún otro sitio, así que el compilador sigue mostrando las líneas de la biblioteca que cita, para una página, una biblioteca local y un crate detrás de la interfaz. Una página que nombra esas fuentes por el marcador las lee como lo hace el compilador. La ruta real de la toolchain se rechaza como toda ruta absoluta, con `include!`, `#[path]`, `include_str!` e `include_bytes!`, así que una conjetura correcta se responde como una equivocada.
- **Las marcas de la biblioteca para Miri se leen a través del marcador.** Rusterpret mantiene `#[track_caller]` donde la biblioteca lo marca como uno solo para Miri; encontraba esas marcas por la ruta del archivo, que una biblioteca nombrada por su marcador ya no da, y ahora lleva el marcador al archivo.
- **El precio:** una máquina que usa ambos caminos guarda dos bibliotecas preparadas de unos 101 MB cada una, y el primer arranque en el segundo camino prepara la segunda: 14.6 a 15.0 segundos una vez, donde la 0.1.28 tardaba 0.01 segundos, y 211 MB en la carpeta de caché donde la 0.1.28 retenía 106 MB. El primer arranque tras una actualización desde la 0.1.28 prepara de nuevo la biblioteca de la 0.1.29 en cada camino usado: 14.2 a 14.8 segundos sin la interfaz y 14.3 a 14.9 segundos con ella.

### Las pruebas en el Mac sin una lista a mano

La ejecución de la 0.1.28 publicada en el Mac dejó fuera 66 pruebas por su propia selección; 55 de ellas ya llevaban un tipo. Las otras 11 llevan uno ahora: 10 el tipo `isolation-probe`, y una, cuya página hace una llamada de red dentro del invitado, el nuevo tipo `guest-network`. La próxima ejecución en el Mac desactiva tipos solo con `RUSTERPRET_TEST_SKIP`.

### El precio, y lo que queda abierto

- **Dos bibliotecas preparadas** cuando se usan ambos caminos, véase arriba. Las carpetas de versiones anteriores se quedan en la carpeta de caché: tras una actualización una o dos de unos 101 MB cada una por versión. Rusterpret no borra ninguna; cuáles puede borrar por sí mismo queda abierto.
- **El cargo home y la carpeta de caché** se siguen nombrando por marcadores mediante un reemplazo de texto detrás de la interfaz, y una ruta adivinada de ellos se puede confirmar a través del texto de un diagnóstico.
- Lo que lista la 0.1.28.

### Aún no admitido en la 0.1.29

- Lo que lista la 0.1.28.

### Pruebas

- La suite tiene 418 pruebas donde la 0.1.28 tenía 411: 411 se ejecutan en `quick`, y siete se ignoran allí como antes. Nuevas: una página que escribe un texto que parece un lugar de la biblioteca, en una constante, un archivo incorporado, un pánico y un `compile_error!`, junto a un pánico dentro de `alloc` y un error de tipos en `unwrap_or`, con y sin la interfaz, los lugares comparados con el programa nativo; la biblioteca preparada detrás de la interfaz no contiene ninguna forma de escribir la ruta de la toolchain; una biblioteca local y un crate nombran la biblioteca como la página, con y sin la interfaz; cada camino con la interfaz, MCP por la entrada estándar, `run` y `evaluate` a través de la interfaz, una página de un servidor así y una sesión del playground, nombra la biblioteca por su marcador, y un servidor sin ella por la ruta real; una ruta real adivinada de la toolchain en `include!`, `#[path]`, `include_str!` e `include_bytes!` se responde como una equivocada, lo que falla con la 0.1.28; una carpeta de la carpeta servida llamada `<toolchain>` sigue siendo de la página, con y sin la interfaz, y una carpeta de ese nombre fuera de la carpeta servida no cambia ninguna respuesta; el playground, sus sesiones y `rusterpret mcp` preparan y toman la biblioteca solo con el marcador. Cambiadas: una ruta adivinada de la toolchain en un `compile_error!` se responde como una equivocada, donde la prueba mantenía el estado abierto de la 0.1.26; una página alcanza las fuentes de la biblioteca por el marcador; un módulo nombrado por la ruta real de un archivo de la biblioteca se rechaza.
- Mutaciones (`research/2026-12-21-0.1.29/mutations.txt`): el análisis detrás de la interfaz con la carpeta sin el marcador, el cargador sin el camino del marcador a las fuentes, y la ruta real de la toolchain dejada pasar para un texto leído de nuevo: cada una pone una prueba en rojo. El servidor que prepara detrás de la interfaz la carpeta sin el marcador solo se ve con una carpeta de caché nueva, donde cada página responde que no encuentra `std`. Dos mutaciones del revisor, `rusterpret mcp` y el playground sin el marcador, siguieron en verde sobre el candidato, porque los valores seguían velándose después; el velo ya no cubre la toolchain, y ambas están en rojo ahora.

### Medido

Cada fase de `measure.py` salvo `install` corrió contra la 0.1.28 tal como se instala desde crates.io, en un AMD Ryzen 9 3950X, y cada espera a una máquina en reposo alcanzó su umbral; antes, los costes de la segunda biblioteca y las peticiones detrás de la interfaz se midieron por turnos. Las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **La petición después de una edición es tan rápida como con la 0.1.28,** sin la interfaz 6.245 a 6.309 ms en la mediana para 7 líneas junto a 6.200 a 6.276 ms, y detrás de ella 6.079 ms junto a 6.070 ms para 8 líneas, 1,800 peticiones por turnos; un error de tipos que cita una línea de la biblioteca 12.25 a 12.43 ms junto a 12.26 a 12.76 ms.
- **El segundo camino cuesta una preparación:** 14.6 a 15.0 segundos una vez y unos 105 MB más en la carpeta de caché.
- **Dos peticiones que solo interpretan fueron más lentas en esta ejecución,** fib(27) en alrededor de 1 ms y la petición detenida por el límite de pasos en alrededor de 10 ms, sin ningún cambio del intérprete; en la medición de la 0.1.28 la petición detenida por el límite de pasos fue más lenta para la 0.1.28 junto a la 0.1.27 de la misma manera, y fib(27) se solapó.
- **El programa es 4,928 bytes más grande:** 2,679,920 bytes junto a 2,674,992 de la 0.1.28 tal como se instala.

### Lo que la revisión encontró en los candidatos de la 0.1.29

Un agente del equipo que no escribió el código comprobó `ff1499e` y sus deltas `01534a7`, `7ed0198` y `5640826` (rama `review-0.1.29`):

- **F5, una carpeta de la carpeta servida llamada `<toolchain>` quedaba fuera de alcance detrás de la interfaz:** el cargador llevaba el marcador a la toolchain antes que a cualquier otra cosa, e `include_str!("<toolchain>/own.txt")` o un módulo allí respondía 500 donde en nativo y sin la interfaz responden. Cerrado en `01534a7`: una ruta que nombra algo de la carpeta servida sigue siendo de la página.
- **La objeción del coordinador a esa corrección:** preguntaba al sistema de archivos por cada ruta, también por una absoluta y por una que sale de la carpeta servida con `..`, de modo que la respuesta podía depender de lo que hay fuera. Corregido en `01534a7`: solo se pregunta por una ruta relativa que por su forma se queda dentro.
- **F6, un enlace fuera de la carpeta servida:** la pregunta seguía todavía un enlace del propietario fuera de la carpeta, y `la/<toolchain>/…` respondía de otra manera según el destino del enlace contuviera una carpeta de ese nombre o no. Cerrado en `7ed0198`: la pregunta pasa por el recorrido acotado, que no sigue ningún enlace hacia fuera.
- **F7, el recorrido acotado corría para cada lectura relativa:** en `7ed0198` cada lectura detrás de la interfaz recorría la ruta dos veces y se anunciaba dos veces en la compuerta de las pruebas, y la prueba de una carpeta cambiada por un enlace se puso en rojo. Cerrado en `5640826`: el recorrido corre solo para una ruta que contiene el marcador; una lectura relativa es tan rápida como antes, cuatro rondas de 300 alternadas.
- **Dos mutaciones siguieron en verde sobre el candidato,** `rusterpret mcp` y el playground sin el marcador, porque el velo de los valores seguía convirtiendo la ruta real en el marcador. El velo ya no cubre la toolchain, y una prueba sujeta el playground y `rusterpret mcp` a su carpeta; ambas mutaciones están en rojo ahora.
- Leído en el código y dejado: un archivo de la carpeta servida llamado `<toolchain>/lib/rustlib/src/rust/library/…` sería citado por el compilador como una línea de la biblioteca; eso cambia la línea citada, nunca un valor.

### Verificación de la 0.1.29

`testctl.py full` pasó en `5640826`, en una copia aislada. Ejecutado: formato y lint del programa, del paquete de fuzzing y del invitado, las 411 pruebas con 7 ignoradas, la página del playground, el cliente de referencia con el TypeScript SDK 1.32.2 por ambos transportes, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797887994 en 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, sin encontrar nada en el presupuesto en ninguno, el arranque en frío y el paquete. Tomado de una ejecución anterior: nada. Omitido: dos partes de dos pruebas del tipo `case-folding` en las pruebas y en las de la biblioteca estándar de macOS, porque el sistema de archivos de esta máquina distingue mayúsculas y minúsculas; y Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. Una ejecución de `full` sobre `01534a7` falló en las pruebas con la biblioteca estándar de macOS, porque la prueba de la biblioteca preparada encontró la carpeta para ese objetivo junto a la del host; desde entonces la prueba mira en cada carpeta con el marcador. Los comandos del README no se ejecutaron de nuevo para esta versión.

El revisor dijo que se publicara `5640826`; sus hallazgos están arriba. Ejecutó allí la suite con 411 aprobadas y 7 ignoradas, la prueba de una carpeta cambiada por un enlace tres veces de tres, los casos de F6 iguales en los cuatro estados, y puso en rojo la mutación que recorre para cada lectura relativa; 80 módulos relativos detrás de la interfaz tardaron 21 ms donde `01534a7` tardó 22 ms, y 24 ms con esa mutación, de modo que F6 costó de 2 a 3 ms por cada guardado con muchos módulos hasta que se cerró F7. Un miembro de un workspace, los crates detrás de la interfaz y los mensajes de cargo los comprobó el revisor solo a través de las pruebas.

En un Mac con Apple M5 Max (macOS 27.3) el agente «Rusterpret Debugger» ejecutó el candidato cuatro veces (`research/2026-12-21-0.1.29/mac-ff1499e/`, `mac-01534a7/`, `mac-7ed0198/`, `mac-5640826/`). Sobre `ff1499e`: sin la interfaz diez respuestas fueron los mismos bytes que las de la 0.1.28 instalada, una página, una biblioteca local y un crate respondieron como cargo después de un cambio en el mismo proceso, y un texto `<toolchain>/…` de una página volvió tal como se escribió; detrás de la interfaz un diagnóstico con una línea de la biblioteca y un panic dentro de `core` y `alloc` nombraron `<toolchain>/…`, también con la caché bajo `/tmp` frente a `/private/tmp` y con un segundo nombre de la toolchain, y ninguno de los 60 archivos de la carpeta con el marcador nombró la toolchain real. Sobre `5640826`, por primera vez sin ninguna prueba omitida a mano, solo con `RUSTERPRET_TEST_SKIP`: de 418 pruebas 303 pasaron por completo, 9 con una parte omitida, 78 se omitieron por sus tipos, 28 se ignoraron, ninguna falló; los 807 puertos de escucha se quedaron dentro del rango asignado a esa máquina. No comprobado en macOS: un enlace fuera de la carpeta servida detrás del cual hay o no hay una carpeta llamada `<toolchain>` (F6); en Linux lo comprueban el revisor y una prueba. Una toolchain detrás de un enlace no se ejecutó en Linux; el Mac comprobó un segundo nombre de ella.

### Publicación de la 0.1.29

Publicado el 2026-12-21: el commit `04e5c9d` con la etiqueta `v0.1.29` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.29 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: `main` y la etiqueta se enviaron y se leyeron de vuelta del servidor antes de publicar el crate. La entrada del MCP Registry es el paso del coordinador.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-21-0.1.29/publication/`). Ejecuciones sueltas, no una medición:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.29 desde crates.io en un directorio vacío (`--root`) en 18.2 segundos, la compilación 16.4 segundos. El primer arranque del comando instalado tardó 16.5 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de un cambio.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.28, lo reemplazó por la 0.1.29 en 15.6 segundos. Antes, la 0.1.28 servía `hello.rs` con `42`; después, el primer arranque preparó la biblioteca estándar de la 0.1.29 e imprimió su dirección tras 14.8 segundos, y la 0.1.29 sirvió `42`. La carpeta de la 0.1.28 se quedó en la carpeta de caché junto a la nueva, con 101 MB cada una.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, la toolchain con las fuentes de la biblioteca estándar (1.5 GB) y `rusterpret` 0.1.29 en 38.4 segundos, la compilación 15.1 segundos. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 17.4 segundos; sirvió `42`, y `48` después de un cambio.
- Un clon nuevo del repositorio, en `04e5c9d` con la etiqueta `v0.1.29`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 411 superadas y 7 ignoradas, en 179.2 segundos.
- Lo nuevo de esta versión, con el comando instalado: una página que entra en pánico dentro de `alloc` nombró sin la interfaz la ruta real de la toolchain y con ella `<toolchain>/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:29:5`. El primer arranque con la interfaz preparó la segunda biblioteca en 14.4 segundos, junto a la preparada sin la interfaz en la misma carpeta de caché.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

- Añadido después de la publicación: en un Mac con Apple M5 Max (macOS 27.3) el agente "Rusterpret Debugger" comprobó la 0.1.29 publicada, instalada desde crates.io con `--locked`, cuyo paquete es la etiqueta `04e5c9d` (`research/2026-12-21-0.1.29/mac-published/`). La primera página y su cambio respondieron `41` y `42` en el mismo proceso. En una carpeta de caché vacía, un arranque sin la interfaz preparó `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin`, y un arranque con ella el mismo nombre con `-placed` al lado; ese arranque sirvió su primera página tras 7.6 segundos, un único arranque. Una página con un pánico dentro de `alloc` nombró la ruta real de la toolchain sin la interfaz y `<toolchain>/…` con ella. Sin una lista de pruebas hecha a mano y solo con `RUSTERPRET_TEST_SKIP`: de las 418 pruebas de la etiqueta pasaron por completo 303, 9 con una parte omitida, 78 se omitieron por sus tipos, 28 estaban ignoradas, y ninguna falló; los 807 listeners se quedaron dentro del rango asignado a esa máquina.

### Errores cometidos en la 0.1.29 y lo que enseñaron

- **Un texto reemplazado por su aspecto.** La primera forma de la 0.1.29 volvía a poner sin la interfaz la ruta real en cada línea de un diagnóstico que empezaba como un lugar de la biblioteca. Un `compile_error!` con una línea así en su mensaje recibía también la ruta real. La regla: un texto solo se cambia donde se conoce su origen, nunca por su aspecto; donde no se conoce el origen, no cambiar nada y preparar en su lugar lo que hace falta.
- **El texto de cargo no tiene origen.** La segunda forma volvía a poner la ruta según los spans de un diagnóstico. Un crate que el compilador real compila a través de cargo sin la interfaz informa a través de cargo, como texto terminado sin spans, así que la forma no podía sostenerse allí; las dos carpetas de la biblioteca la sustituyeron.
- **Una parte tomada por el todo.** Tras la publicación, el trabajo sobre la memoria leyó la cuarta arena del asignador de memoria como la memoria que los procesos de análisis retienen de más desde la 0.1.27. Esperar a los hilos del último análisis eliminó la cuarta arena y 20 a 24 MiB, de una diferencia de unos 50 a 80 MiB con la 0.1.26. La regla: una causa se nombra para la parte que la medición mostró que explica, y el resto queda abierto con su tamaño.

## 0.1.28 (2026-12-21)

La 0.1.28 es la estabilización tras la versión de la velocidad y la memoria. Corrige un fallo antiguo que hacía que una página respondiera con el código antiguo de un crate, cierra lo que encontró la revisión de la 0.1.26, y da a las pruebas interruptores por tipo en lugar de una lista de nombres que la ejecución en el Mac llevaba a mano. Una página que respondía con la 0.1.27 responde igual.

### Corrección: un crate compilado de nuevo no era el crate con el que respondía la página, en las versiones tal como se publicaron

Desde la 0.1.15, la primera versión con crates, hasta la 0.1.27. Un proceso de análisis conserva las funciones traducidas de los crates entre las preparaciones de una página, bajo el nombre de símbolo de cada función. Ese nombre lleva el nombre del crate y lo que cargo hace de su paquete, su fuente, sus features y su perfil, y nada de su contenido. Cuando cargo compilaba de nuevo un crate con el mismo paquete, las mismas features y el mismo perfil, la página seguía respondiendo con las funciones traducidas antes, hasta que el servidor arrancaba de nuevo, y nada lo decía: una función con un cuerpo cambiado, una función genérica instanciada en la página, una función `#[inline]`, un valor leído con `env!`, y un crate detrás de otro crate que depende de él.

Mostrado con la 0.1.15, la 0.1.16, la 0.1.17 y la 0.1.27 construidas desde sus commits, cada respuesta comparada con `cargo run` del mismo proyecto, con y sin la interfaz por igual (`research/2026-12-21-0.1.28/recompiled/`):

- **Código antiguo:** un crate de una fuente de directorio cambiado en su sitio y compilado de nuevo por cargo. cargo compila de nuevo un crate así solo cuando cambió algo que sigue, como una variable que el crate lee con `env!` (la `description` de su manifiesto); un cambio solo del texto fuente no lo nota cargo ni de forma nativa ni aquí.
- **Código nuevo, no afectado:** otra versión de un crate mediante `Cargo.toml` y `Cargo.lock`; una feature de un crate activada; `overflow-checks` y `debug-assertions` del perfil desactivados. Para `opt-level` la página no mostró diferencia en ningún sentido.
- **No alcanzable:** una dependencia git, `[patch]` y `paths` se rechazan con 501 antes de preparar nada.
- **Una biblioteca local** era correcta desde la 0.1.17, donde llegó: sus funciones no se conservan entre preparaciones.

Ahora un proceso de análisis recuerda para cada crate el hash que el compilador da a su contenido, y cuando un crate que conoce tiene otro hash, suelta lo que conservaba para esa página y traduce de nuevo, como ya hacía en el límite de su tamaño. La semilla lleva los hashes de los crates de la biblioteca estándar de la misma manera.

### Lo que encontró la revisión de la 0.1.26, cerrado

- **Una tubería con nombre, un socket o un dispositivo que una página incorpora se rechaza enseguida con 501,** con el nombre del archivo, donde la preparación esperaba hasta su límite y retenía con ella cada otra página. Esto vale para `include_str!` e `include_bytes!`, para un archivo de módulo y para un archivo de módulo que es un enlace a un archivo así, en una página, en una biblioteca local y en un miembro del workspace, con y sin la interfaz, y para un crate detrás de la interfaz. El tipo se lee en el descriptor abierto, así que también se rechaza un archivo cambiado por una tubería después de comprobar su ruta; un archivo se abre sin esperar (`O_NONBLOCK`), lo que no cambia nada para un archivo regular, porque una lectura de uno nunca espera a un escritor. Cuando un archivo no se abre, su tipo viene de sus metadatos. Una tubería que solo está junto a las fuentes no cambia nada, una carpeta en el lugar de un archivo conserva el diagnóstico del compilador, y un archivo regular que no se puede leer conserva también su diagnóstico.
- **Un crate con `#![feature(…)]`** se nombra como el crate que pide una característica inestable del compilador, donde el mensaje hablaba de un manifiesto y de una característica inestable de cargo.
- **Las advertencias de una página a la que se pide una vez más todo** se imprimen una vez.

### Las pruebas: interruptores por tipo

La ejecución en el Mac había dejado fuera 90 pruebas mediante una lista de nombres, algunas por la plataforma y muchas por decisión de quien la inició. Las pruebas que necesitan más que páginas corrientes, HTTP y MCP llevan ahora sus tipos, 17 tipos sobre 73 pruebas, y `RUSTERPRET_TEST_SKIP` desactiva tipos. Solo la leen las pruebas, nunca el programa. Una prueba que está desactivada, o cuya base no está, escribe una línea con su tipo; `testctl.py` las informa como saltadas, por tipo y en total, no traslada ningún resultado anterior a una ejecución con otros interruptores, y no inicia nada cuando la variable nombra un tipo que no existe.

`measure.py` deja una marca de su medición en la carpeta que nombra `RUSTERPRET_MEASURE_MARKS` y espera mientras la marca de otra medición nombre un proceso que aún corre; lo pidió otro proyecto que mide en la misma máquina.

### El precio, y lo que queda abierto

- **Una página después de que un crate se compilara de nuevo se traduce de nuevo,** con la semilla, una vez: 93 a 120 ms para la preparación de la página tras el cambio donde la 0.1.27 tardaba 18 a 23 ms con el código antiguo, cinco arranques cada una, y con ambas se suma el tiempo que tarda cargo en el crate..
- **Sin la interfaz cargo mismo compila un crate,** y un crate que incorpora una tubería con nombre espera allí, como de forma nativa, hasta `--cargo-limit`, y se responde con 503.
- **Cuatro clientes sobre cuatro páginas retienen más memoria en sus procesos de análisis que con la 0.1.26, y no solo antes:** a lo largo de 100,000 preparaciones cada uno, por turnos, 348.2 a 359.2 MiB de memoria anónima en mediana de las últimas 50,000 donde la 0.1.26 retiene 287.9 a 301.4 MiB, un 19 a 21 por ciento más. En dos o tres de los cuatro procesos de análisis de la 0.1.27 el asignador de memoria de glibc mantiene una cuarta arena de hilos, que ningún proceso de la 0.1.26 tiene. La 0.1.27 dijo que no se encontró la causa y nombró el 15 por ciento tras 20,000 preparaciones; la meseta es más alta. Un límite de dos arenas para el proceso de análisis (`MALLOC_ARENA_MAX=2`) se midió por turnos contra el candidato: 182.1 y 194.1 MiB donde el candidato retenía 320.5 y 295.7 MiB y la 0.1.26 308.4 y 264.9 MiB, a lo largo de 50,000 preparaciones cada uno, y la petición tras un guardado 0.14 a 0.20 ms más lenta en la mediana sin pausa, en cada ronda; no se adopta (`research/2026-12-21-0.1.28/arena/`). Sin la interfaz un proceso de análisis tiene el entorno del servidor, así que un operador que inicia el servidor con `MALLOC_ARENA_MAX=2` obtiene ese límite allí; detrás de la interfaz el proceso de análisis arranca con un entorno vaciado y no lo obtiene.
- Un enlace que no lleva a ninguna parte se responde detrás de la interfaz con el diagnóstico del compilador (500), y ninguna prueba lo pregunta.

### Aún no admitido en la 0.1.28

- Lo que lista la 0.1.27.

### Pruebas

- La suite tiene 411 pruebas donde la 0.1.27 tenía 402: 404 corren en `quick`, y siete se ignoran allí como antes. Nuevo: un crate compilado de nuevo, comparado con `cargo run` sin la interfaz, con ella y con un miembro del workspace, que responde con el código antiguo con la 0.1.27; una página, un módulo, un enlace a un módulo, una biblioteca local y un miembro que incorporan una tubería con nombre, un socket, `/dev/full`, `/dev/zero` o una tubería sin derecho de lectura, con y sin la interfaz, cada uno en menos de 5 segundos; un archivo cambiado por una tubería después de comprobar su ruta; un crate detrás de la interfaz que incorpora una tubería, y uno que solo la tiene al lado; el nombre de un crate con `#![feature]`; las advertencias de una página a la que se pide una vez más; y el guardián de los interruptores por tipo.
- Mutaciones: quitar el reinicio de la reserva pone en rojo la prueba de un crate compilado de nuevo; quitar la comprobación del tipo en el descriptor pone en rojo la prueba del cambio de archivo; quitar la comprobación de los tipos en `testctl.py` pone en rojo la prueba guardiana. Las mutaciones del revisor de la apertura bloqueante, de `told` y de `#![feature]` están en rojo también; una del revisor, un enlace contado como archivo especial, sigue en verde, porque ninguna prueba pregunta por un enlace que no lleva a ninguna parte detrás de la interfaz.

### Medido

Cada fase de `measure.py` corrió contra la 0.1.27 tal como se instala desde crates.io, sobre el programa de `d3e909d`, en un AMD Ryzen 9 3950X, y cada espera a una máquina en reposo alcanzó su umbral. Las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **La petición después de una edición es tan rápida como con la 0.1.27:** 6.110 a 6.256 ms en la mediana para 7 líneas junto a 6.109 a 6.205 ms, 35.573 a 35.818 ms para 196 líneas junto a 35.719 a 35.914 ms, tres ejecuciones cada una; para un módulo de 101 líneas 0.1 a 0.2 ms más alta.
- **Una página después de que un crate se compilara de nuevo** se prepara en 93 a 120 ms donde la 0.1.27 tardaba 18 a 23 ms y respondía con el código antiguo.
- **La memoria de cuatro clientes sobre cuatro páginas a lo largo de 100,000 preparaciones,** medida por turnos para la 0.1.26 y la 0.1.27, es un 19 a 21 por ciento más alta con la 0.1.27; la 0.1.28 retiene más o menos lo mismo que la 0.1.27.
- **Un límite de dos arenas** retendría alrededor de un 40 por ciento menos e hizo la petición tras un guardado 0.1 a 0.2 ms más lenta en la mediana; se dejó fuera.
- **El programa es 22,280 bytes más grande:** 2,674,800 bytes junto a 2,652,520 de la 0.1.27 tal como se instala.

### Lo que la revisión encontró en los candidatos de la 0.1.28

Un agente del equipo que no escribió el código comprobó `8cb73fa` y su delta `d3e909d` (rama `review-0.1.28`, allí `research/2026-12-21-0.1.28-review/`):

- **F4, un archivo de módulo que es una tubería con nombre o un dispositivo esperaba sin la interfaz** hasta el límite, 503 tras 8 y 11.7 segundos, con `#[path = "pipe"] mod inner;`, `mod link;` con un enlace a una tubería, y un enlace a `/dev/full`, que el compilador leía sin fin. El cargador daba al compilador un error para un archivo así, y el analizador sintáctico del compilador leía entonces el archivo él mismo con `std::fs::read` para redactar su diagnóstico. Así desde la 0.1.27, y no nuevo; detrás de la interfaz el cargador ya daba un texto con `compile_error!`. Cerrado en `d3e909d`: el cargador da ese texto también sin la interfaz.
- **Un archivo que no se abría se juzgaba por su número de error.** En Linux un socket falla con `ENXIO`, que se conocía; en macOS con `EOPNOTSUPP` (102), y un socket en el lugar de un módulo respondía allí 500, lo que encontró la ejecución en el Mac. Un dispositivo o una tubería sin derecho de lectura respondía 500 en Linux. Cerrado en `d3e909d`: el tipo viene de los metadatos de la misma ruta.
- Leído en el código y dejado: la carrera entre una apertura fallida y la lectura de los metadatos, en la que otro archivo podría ocupar el lugar, solo puede cambiar la redacción del rechazo.

### Verificación de la 0.1.28

`testctl.py full` pasó en `3f7c208`, en una copia aislada; su programa es el de `d3e909d` con el número 0.1.28. Ejecutado: formato y lint del programa, del paquete de fuzzing y del invitado, las 404 pruebas con 7 ignoradas, la página del playground, el cliente de referencia con el TypeScript SDK 1.32.2 por ambos transportes, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797861943 en 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, sin encontrar nada en el presupuesto en ninguno, el arranque en frío y el paquete. Tomado de una ejecución anterior: nada. Omitido: dos partes de dos pruebas del tipo `case-folding` en las pruebas y en las de la biblioteca estándar de macOS, porque el sistema de archivos de esta máquina distingue mayúsculas y minúsculas; y Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. `quick` pasó en `ad49497` y en `d3e909d`. Los comandos del README no se ejecutaron de nuevo para esta versión.

Un agente del equipo que no escribió el código comprobó `8cb73fa` y el delta `d3e909d` (rama `review-0.1.28`) y dijo que se publicara `d3e909d`; sus hallazgos están arriba. Ejecutó la suite sobre `d3e909d` con 404 aprobadas y 7 ignoradas, mostró el código antiguo de la 0.1.27 en 12 de 12 casos de un crate compilado de nuevo y el candidato correcto con y sin la interfaz, y puso en rojo las mutaciones que pidió: el reinicio de la reserva quitado, una apertura bloqueante, la comprobación del tipo, `told` y el mensaje de `#![feature]`. Una mutación sigue en verde: un enlace contado como archivo especial, porque ninguna prueba pregunta por un enlace que no lleva a ninguna parte detrás de la interfaz; un enlace así se responde allí con 500. Su mutación que deja los hashes de los crates fuera de la semilla es equivalente. Abierto según su informe: la carrera entre la apertura y stat solo se ha leído en el código; el nombre de un archivo rechazado se escribe una vez como `pipe` y otra como `sub/../pipe`.

En un Mac con Apple M5 Max (macOS 27.3) el agente «Rusterpret Debugger» ejecutó el candidato dos veces (`research/2026-12-21-0.1.28/mac-8cb73fa/`, `mac-d3e909d/`), por primera vez sin una lista de pruebas omitidas a mano y sin `RUSTERPRET_TEST_SKIP`. Sobre `8cb73fa`: un crate compilado de nuevo respondió como cargo por ambas vías y en el workspace, 340 de 410 listadas pasaron por completo, 7 de 8 pruebas con una tubería con nombre que su iniciador había omitido antes pasaron, y una falló: un socket en el lugar de un módulo respondió 500, lo que `d3e909d` corrige. Sobre `d3e909d`: ese socket respondió 501 en 3.76 ms sin y en 3.72 ms con la interfaz, y 200 con el valor nuevo después de que volviera el módulo, en el mismo servidor; de 411 listadas 313 pasaron por completo, 2 con una parte sobre `/proc` omitida, ninguna falló, 28 ignoradas, 68 dejadas sin comprobar con un motivo por su selección, entre ellas la prueba de módulos que son tuberías, sockets o dispositivos; los 815 puertos de escucha se quedaron dentro del rango asignado a esa máquina. Un archivo de módulo que es una tubería con nombre sin la interfaz no se probó en un Mac.

### Publicación de la 0.1.28

Publicado el 2026-12-21: el commit `bbc9418` con la etiqueta `v0.1.28` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.28 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: `main` y la etiqueta se enviaron y se leyeron de vuelta del servidor antes de publicar el crate. La entrada del MCP Registry es el paso del coordinador.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-21-0.1.28/publication/`). Ejecuciones sueltas, no una medición:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.28 desde crates.io en un directorio vacío (`--root`) en 19.4 segundos, la compilación 17.2 segundos. El primer arranque del comando instalado tardó 15.0 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de un cambio.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.27, lo reemplazó por la 0.1.28 en 15.0 segundos. Antes, la 0.1.27 servía `hello.rs` con `42`; después, el primer arranque preparó otra vez la biblioteca estándar e imprimió su dirección tras 16.0 segundos, y la 0.1.28 sirvió `42`. La carpeta de la 0.1.27 se quedó en la carpeta de caché junto a la nueva, con 101 MB cada una.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, la toolchain con las fuentes de la biblioteca estándar (1.5 GB) y `rusterpret` 0.1.28 en 36.9 segundos, la compilación 15.0 segundos. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 17.6 segundos; sirvió `42`, y `48` después de un cambio.
- Un clon nuevo del repositorio, en `bbc9418` con la etiqueta `v0.1.28`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 404 superadas y 7 ignoradas, en 164.1 segundos.
- Lo nuevo de esta versión, con el comando instalado: una página que incorpora una tubería con nombre con `include_str!` recibió sin la interfaz 501 y el nombre del archivo tras 0.024 segundos.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

- Añadido después de la publicación: en un Mac con Apple M5 Max (macOS 27.3) el agente "Rusterpret Debugger" comprobó la 0.1.28 publicada, instalada desde crates.io con `--locked`, cuyo paquete es la etiqueta `bbc9418` (`research/2026-12-21-0.1.28/mac-published/`). Con y sin la interfaz, la primera página, su cambio y un cambio de un crate local respondieron `41`, `42` y `43` en el mismo proceso, como hace cargo. La prueba de un crate compilado de nuevo, la prueba de los documentos y la prueba del instalador pasaron. Sin `RUSTERPRET_TEST_SKIP` y sin una lista de pruebas hecha a mano: de las 411 pruebas de la etiqueta pasaron por completo 315, 2 pasaron con una parte sobre `/proc` omitida, 28 estaban ignoradas, 66 quedaron omitidas por la selección de la máquina de comprobación tras una lectura de su código fuente, y ninguna falló; los 841 listeners se quedaron dentro del rango asignado a esa máquina. No comprobado en macOS: la prueba de módulos que son tuberías, sockets o dispositivos, y un archivo de módulo que es una tubería con nombre sin la interfaz. Las 66 omitidas son el objeto de la próxima ejecución: 55 de ellas ya llevan un tipo, y la 0.1.29 da uno a las otras 11.

### Errores cometidos en la 0.1.28 y lo que enseñaron

- **Una suposición sobre la memoria escrita como hallazgo.** Tras una ejecución de 20,000 preparaciones, el trabajo de la 0.1.28 dijo que la 0.1.27 llega antes a la misma meseta. 100,000 preparaciones por turnos muestran una meseta más alta, con una cuarta arena del asignador. La regla: una afirmación sobre dónde termina la memoria necesita una ejecución lo bastante larga para que ambas versiones se queden quietas, por turnos.
- **El número de error de una plataforma como comprobación de un tipo de archivo.** `ENXIO` es lo que Linux da para un socket; Darwin da otro número. La regla: el tipo de un archivo se lee del archivo, no de la manera en que falló una operación sobre él.

## 0.1.27 (2026-12-21)

La 0.1.27 es la versión de la velocidad y la memoria en la hoja de ruta. Cada cambio que contiene se midió por turnos con la versión anterior antes de tomarlo, y dos variantes que la medición no sostuvo se dejaron fuera. Entran tres cambios: un proceso de análisis responde antes de que el compilador desmonte su sesión, el servidor conserva las funciones de biblioteca de la semilla una vez por proceso de análisis en lugar de una vez por página, y la espera al desmontaje del último análisis está acotada. Con ellos llega la corrección de una debilidad antigua: una configuración de cargo podía pasar ajustes de Rusterpret a los procesos que inicia. Una página responde como con la 0.1.26, y la salida del servidor conserva su texto y su orden.

### Un proceso de análisis responde antes de que el compilador desmonte su sesión

Tras un análisis limpio el worker envía el programa preparado desde `after_analysis`, antes de que el compilador suelte su contexto global, termine sus diagnósticos y finalice su hilo, lo que costaba 0.6 a 0.9 ms de cada preparación. Responde antes solo cuando la página no pidió ninguna variable del entorno, la traducción tuvo éxito y el compilador no guarda ningún diagnóstico apartado ni ningún error o bug diferido; si no, responde como antes. Imprime los diagnósticos con su recuento final (`warning: 1 warning emitted`) antes de enviar la respuesta, así que la salida del servidor tiene el texto y el orden de la 0.1.26; lo que el compilador escribe en el desmontaje solo puede ser, según su código fuente, ese recuento otra vez, y no se imprime. Tras el desmontaje el worker envía una respuesta de cierre. El servidor devuelve el worker enseguida y lee esa respuesta de cierre antes de darle al worker su siguiente página, que espera tanto como la página habría esperado en la tubería.

- **Un worker que termina en el desmontaje no le cuesta un error a ninguna otra página.** Si la respuesta de cierre no llega, o dice que el worker se rindió, el servidor lo termina, escribe `the analysis process ended after its last answer (<status>)` en su salida y toma o inicia otro; la siguiente página se sirve como siempre.
- **La espera al desmontaje es como mucho de un segundo** (`Worker::TEARDOWN`). Un desmontaje que no termina ya no le cuesta a la siguiente página todo su límite con un mensaje de que ningún proceso de análisis quedó libre; el proceso se detiene, la salida nombra el desmontaje, y la página recibe un proceso de análisis nuevo. Con `--analysis-limit 1` la página aún puede llegar al 503 del límite después de esa espera. Lo encontró la revisión del primer candidato.

### El servidor conserva la semilla una vez por proceso de análisis

Un proceso de análisis empieza cada página desde su semilla, unas 973 funciones de la biblioteca estándar. Hasta la 0.1.26 las enviaba todas con cada página nueva para él, y el servidor las conservaba para cada página como funciones propias, copiadas en profundidad, unos 2.2 MiB por página; cuando una página crecía en una función de la biblioteca, el servidor las copiaba todas otra vez. Un proceso de análisis conserva la reserva de 16 páginas, así que con más páginas por turnos cada preparación enviaba otra vez la semilla. Ahora el servidor conserva la semilla de cada proceso de análisis una sola vez, ligada a ese proceso por su número y por un sello de su longitud y un hash sobre los nombres, marcos, parámetros, resultados y longitudes de código de sus funciones, que el servidor calcula otra vez por sí mismo cuando toma la semilla. Una página envía solo lo que va más allá de la semilla, también cuando es nueva para el proceso o se expulsó de su reserva, y la manera en que una llamada encuentra su función no cambió. Un programa que no encaja con lo que conserva el servidor no se toma: el servidor lo olvida, escribe `did not fit those the server holds` y pide al mismo proceso una vez más todo; si eso tampoco encaja, la página recibe un 503 y el proceso se termina. Hooks para las pruebas deciden, según el patrón de la compuerta, qué semilla toma un proceso nuevo y cuánto puede crecer una reserva; solo funcionan cuando el propio servidor se inicia con ellos.

### Seguridad y corrección: ajustes de Rusterpret desde la configuración de un proyecto, en las versiones tal como se publicaron

Se encontró mientras se probaban los hooks de esta versión, y se mostró con la 0.1.26 tal como se instala; según el código desde la 0.1.20, donde el entorno que cargo da a una página se pasa al proceso de análisis. Sin la interfaz, una configuración de cargo que vale para el proyecto, como `.cargo/config.toml` en la carpeta servida o por encima de ella, podía fijar ajustes de Rusterpret bajo `[env]`: la dirección de la compuerta de las pruebas con uno de sus interruptores, y el proceso de análisis y el compilador de un crate se conectaban a esa dirección y esperaban en cada análisis hasta el límite (503 tras 30 s); `RUSTERPRET_TARGET`, y la página se analizaba para otro objetivo; los interruptores del wrapper al que llama cargo, y trabajaba como detrás de la interfaz o con otras carpetas propias. Un proyecto clonado de otro sitio trae consigo su configuración. Detrás de la interfaz `[env]` ya se rechazaba. Ahora una configuración de cargo que fija bajo `[env]` un nombre que empieza por `RUSTERPRET_`, con o sin `force = true`, se rechaza con 501 y el nombre, `a name reserved for Rusterpret`, con y sin la interfaz, antes de que cargo compruebe el proyecto. Por debajo de eso, cada ajuste de Rusterpret cuenta solo cuando no está vacío, el servidor los fija para cargo él mismo, con su propio valor o uno vacío, y el proceso de análisis los toma solo del servidor.

### El precio, y lo que queda abierto

- **El proceso de análisis de una página mantiene de vez en cuando un hilo a un reloj más bajo.** En el Ryzen 9 3950X de las mediciones, con el regulador `schedutil`, el hilo nuevo que el compilador inicia para un análisis cae a veces en un núcleo a 2.2 a 2.4 GHz en lugar de 4.3 GHz y se queda allí, unos 4.5 ms más para una página de 190 líneas. Ocurre con más frecuencia desde que la respuesta sale antes del desmontaje; no se encontró por qué.
- **El primer arranque con un crate de muchos archivos** tarda 12 a 15 ms más que con la 0.1.25 para `base64` (21 archivos), el precio de compilarlo en un proceso propio de Rusterpret desde la 0.1.26. Otro asignador de memoria cierra la mitad y hace más lenta la petición después de guardar; se queda.
- **Un desmontaje que no termina le cuesta a la siguiente página alrededor de un segundo** y un proceso de análisis nuevo.
- **Cuatro clientes sobre cuatro páginas retienen más memoria en sus procesos de análisis,** alrededor de un 15 por ciento tras 20,000 preparaciones, en escalones de unos 19 MiB que en parte vuelven a bajar; no se encontró la causa.
- **En la vía de pedir una vez más todo,** a la que no llega ningún proceso de análisis sin un fallo, las advertencias de una página se imprimen dos veces.
- Lo que la 0.1.26 dejó abierto sigue abierto: la tubería con nombre, la `description` desactualizada de un crate, el mensaje sobre `#![feature]`.

### Dejado fuera tras medir

- **Una ruta canónica por análisis, y ninguna marca en el cargador de un crate:** ninguna ganancia medible por turnos con la 0.1.26.
- **Otro asignador de memoria (jemalloc), medido en una copia de laboratorio:** el compilador de un crate tan rápido como el real para `strsim` y a medio camino para `base64`, el proceso de análisis con un 47 por ciento menos de memoria, y la petición después de guardar 1.5 a 1.8 ms más lenta.
- **Un proceso de análisis nuevo tras un número de análisis o a partir de un tamaño:** el proceso de análisis no crece a lo largo de 3,000 preparaciones, así que devolvería unos 11 MiB y haría de la siguiente petición una en frío.
- **Los ajustes del asignador de memoria de glibc:** cada uno que ahorra memoria hizo más lenta la petición después de guardar, en 1 a 6 ms con 24 páginas.

### Lo que la revisión encontró en los candidatos de la 0.1.27

Un agente del equipo que no escribió el código comprobó `8301d98`, su delta `6480c9c`, después `6992aa6` y su delta `3da49fa` (rama `review-0.1.27`, `research/2026-12-21-0.1.27-review/`):

- **F1, un desmontaje que no termina le costaba a otra página todo su límite,** en el primer candidato: la siguiente petición esperaba la respuesta de cierre con todo el tiempo que tenía y después recibía `no analysis process became free`. Cerrado en `6480c9c` con el límite de un segundo y una línea que nombra el desmontaje.
- **Un mutante equivalente:** la comprobación de si una página pidió una variable del entorno en `Frontend::answer` no podía dispararse nunca, porque la compilación se detiene antes. Se quitó.
- **F2, la semilla de un proceso de análisis vivo se expulsaba,** en el segundo candidato: un proceso que se encontraba muerto se terminaba sin soltar su semilla, las entradas muertas se quedaban, y por ellas se soltaba la más antigua, de un proceso aún vivo. A su siguiente página se le pedía todo, con una línea en la salida, aunque no se había enviado nada erróneo; la respuesta era correcta. Cerrado en `3da49fa`: la semilla se va dondequiera que se termina un proceso.
- **F3, una página a la que se pedía una vez más recibía un 503 cuando fallaba el desmontaje de su primera respuesta,** en el segundo candidato. Cerrado en `3da49fa`: esa vía espera como cada petición, como mucho un segundo, y después toma un proceso nuevo.
- Leído en el código y dejado: en esa vía de pedir una vez más, las advertencias de la página se imprimen dos veces. Sin un fallo en un proceso de análisis no se alcanza.

### Aún no admitido en la 0.1.27

- Una configuración de cargo que fija bajo `[env]` un nombre que empieza por `RUSTERPRET_` se rechaza; esos nombres están reservados.
- Con `--analysis-limit 1` una página que sigue a un desmontaje que no termina puede llegar al 503 del límite.
- Lo que lista la 0.1.26.

### Pruebas

- La suite tiene 402 pruebas donde la 0.1.26 tenía 389: 395 corren en `quick`, y siete se ignoran allí como antes. Nuevo, para la respuesta antes del desmontaje: la salida entera del servidor, salida estándar y error estándar en una sola tubería, para una página con una advertencia y una sin ella, dos peticiones seguidas, un guardado y dos más, línea por línea la de la 0.1.26, que pasa con la 0.1.26 tal como se publicó; un proceso de análisis que la compuerta termina tras su respuesta, por `abort` y por un pánico, después de lo cual la siguiente petición la sirve uno nuevo; y un desmontaje que la compuerta nunca deja terminar, después del cual otra página responde en alrededor de un segundo y la salida nombra el desmontaje.
- Nuevo, para la semilla: 20 páginas en tres rondas, más de las que conserva un proceso de análisis, sin y con la interfaz, cada respuesta comparada con el mismo archivo ejecutado de forma nativa, y la semilla enviada una vez; dos procesos de análisis con semillas distintas, cada una enviada una vez y nunca mezcladas; un proceso que envía contra una semilla que el servidor no conserva para él, al que se pide una vez más todo; un proceso que cambia su semilla y lo dice, al que nunca se vuelve a pedir; una semilla cuyo sello no encaja con sus funciones, que nunca se toma; una reserva que empieza de nuevo sin la semilla; la semilla de un proceso vivo mientras otros cinco se matan desde fuera; y una página a la que se pide una vez más cuyo primer desmontaje aborta o se cuelga. La prueba de la 0.1.3 que sostenía «a una página nueva para un proceso de análisis le llega cada función conservada» sostiene el nuevo contrato con un nombre nuevo.
- Nuevo, para los ajustes: un proyecto cuya configuración fija bajo `[env]` la dirección de la compuerta y uno de nueve ajustes de Rusterpret, con y sin `force = true`, con y sin la interfaz: 501 con ambos nombres, las dependencias sin preparar, ningún contacto con la compuerta; un nombre que solo empieza como los reservados sigue siendo del proyecto. Con la 0.1.26 tal como se publicó el primer caso espera 30 s a un 503.
- Una prueba preguntaba a `rustc` por la ruta de la toolchain en la carpeta de trabajo y dependía así de dónde se iniciaba; ahora pregunta en la carpeta del repositorio.
- Mutaciones del código nuevo (`research/2026-12-21-0.1.27/seed/mutate-seed.py`, y las del revisor en `research/2026-12-21-0.1.27-review/`): de las seis del desarrollador, cinco ponen una prueba en rojo. La sexta, y dos del revisor, siguen en verde: quitan la segunda capa detrás del rechazo de los nombres reservados, a la que ninguna prueba llega desde que existe ese rechazo. La capa se queda como precaución y no la cubre ninguna prueba.

### Medido

Cada fase de `measure.py` corrió contra la 0.1.26 tal como se instala desde crates.io, sobre el programa de `3da49fa`, en un AMD Ryzen 9 3950X; cada cambio se midió por turnos antes de tomarlo. Las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **La petición después de una edición es 0.4 a 1.3 ms más rápida en la mediana:** 6.123 a 6.320 ms para 7 líneas donde la 0.1.26 tarda 6.515 a 6.869 ms, y 35.560 a 35.962 ms para 196 líneas junto a 36.825 a 37.214 ms, tres ejecuciones cada una. Medido por turnos con una pausa antes de cada guardado, como mientras un desarrollador lee, el p95 de 190 líneas bajó de unos 19.1 a 12.7 ms.
- **Una página nueva para un proceso de análisis** se responde en 15.1 ms en la mediana donde tardaba 19.0 ms, y con 24 páginas guardadas por turnos una preparación tarda 13.3 a 15.3 ms junto a 16.9 a 17.9 ms; con una página no cambia nada.
- **El servidor retiene una octava parte de la memoria con muchas páginas:** 9.8 a 13.0 MiB de memoria anónima con 24 páginas guardadas por turnos, donde la 0.1.26 retenía 60.4 a 110.0 MiB; 43.4 MiB junto a 82.7 MiB tras 24 páginas editadas dos veces cada una.
- **Cuatro clientes sobre cuatro páginas retienen más memoria en los procesos de análisis:** 322.1 MiB de memoria anónima tras 20,000 preparaciones donde la 0.1.26 retiene 279.0 MiB en la misma ejecución, en escalones de unos 19 MiB en un proceso cada vez; a lo largo de 100,000 entre 277.4 y 387.8 MiB. No se encontró la causa.
- **Una página tras un desmontaje que no termina** responde tras 1,039 a 1,056 ms.
- En un Mac con Apple M5 Max la mediana es más baja en cada fila de la medición por turnos, la primera petición de una página nueva 8.06 → 6.68 ms y 24 páginas por turnos 8.54 → 7.07 ms, y el servidor retiene 34.8 a 34.9 MiB donde la 0.1.26 retenía 86.0 a 87.2 MiB. El p95 de 190 líneas sin pausa es más alto allí, 5.23 → 5.59 ms.
- **Visto una vez y no otra:** una petición de 315 ms entre 1,800, que no se repitió en 3,600 más.
- **El programa es 41,688 bytes más grande:** 2,652,456 bytes junto a 2,610,768 de la 0.1.26 tal como se instala.

### Verificación de la 0.1.27

`testctl.py full` pasó en `18eaea5`, en una copia aislada. Ejecutado: formato y lint del programa, del paquete de fuzzing y del invitado, las 395 pruebas con 7 ignoradas, la página del playground, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797830907 en 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, sin encontrar nada en el presupuesto en ninguno, el arranque en frío y el paquete. Tomado de una ejecución anterior: nada. Omitido: la comprobación con el cliente de referencia, que no está instalado en la máquina, mientras que la interfaz para programas no cambió; y Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. Una ejecución anterior en `dd65886`, antes del rechazo de los nombres reservados, también pasó. Los commits posteriores a `18eaea5` cambian documentos y registros; el programa es el de `3da49fa`. Los comandos del README se ejecutaron sobre la compilación release de `786a9b9` (`research/2026-12-21-0.1.27/readme/`).

Un agente del equipo que no escribió el código comprobó los candidatos en dos rondas (rama `review-0.1.27`, `research/2026-12-21-0.1.27-review/`) y dijo que se publicara `6480c9c` y después `3da49fa`; sus hallazgos están arriba. Lo que se sostuvo: las respuestas de la 0.1.26 y del candidato por HTTP y por la interfaz en los once casos del desarrollador y en los suyos propios, las mismas salvo el número de un hilo en el texto de un pánico; la salida del servidor en texto y orden; señales a un proceso de análisis entre su respuesta y el final de su desmontaje, y una tormenta de 360 peticiones con un aborto tras cada respuesta; en la ronda 2, 485 respuestas en seis variantes, entre ellas reservas limitadas a 0, 150,000, 300,000 y 500,000 bytes, sin diferencia con la 0.1.26; y el rechazo de los nombres reservados en cada variante que probó. Ejecutó la suite sobre `3da49fa` con 395 aprobadas y 7 ignoradas. Abierto según su informe, en sus palabras: "No measurement of time or memory. cargo config get failing or slow was not tried. The second layer behind the 501 (M5, O5, O6) has no test. In the Mixed way the warnings of a page are printed twice (read, not run; the developer names it in the changelog). The Mac is the debugger's." Después de ese informe el desarrollador probó `cargo config get` fallando (`research/2026-12-21-0.1.27/seed/config/`): Rusterpret inicia el cargo de la toolchain fijada por su ruta, así que un sustituto en el `PATH` nunca se ejecuta, y un archivo de configuración que cargo no puede leer termina en un 500 sin nada preparado; un cargo que se cuelga allí no se ejecutó. La segunda capa detrás del rechazo de los nombres reservados no la cubre ninguna prueba.

Una observación del revisor se explicó después: una prueba falló en cada una de sus compilaciones mutantes, también donde la mutación no podía tocarla. La prueba preguntaba a `rustc` por la toolchain en la carpeta de trabajo, y los mutantes se iniciaron fuera del repositorio, donde `rustc` es otra toolchain; la compilación sin cambios falla de la misma manera desde allí. La clave del archivo en el que un proceso de análisis conserva su semilla es un hash sobre los bytes del programa, así que dos programas de un mismo número de versión nunca comparten ese archivo: tres programas que se llaman todos 0.1.26 escribieron tres archivos en una misma caché (`research/2026-12-21-0.1.27/seed/key.txt`).

En un Mac con Apple M5 Max (macOS 27.3) el agente «Rusterpret Debugger» ejecutó tres comprobaciones (`research/2026-12-21-0.1.27/mac-6480c9c/`, `mac-6992aa6/`, `mac-3da49fa/`). Sobre `6480c9c`: las dos pruebas de la respuesta temprana, 56 respuestas como las dieron cargo y la 0.1.26, un archivo de módulo que faltaba y después se creó respondió 500 y después 200 en el mismo proceso, y la suite con 271 aprobadas por completo de 392 listadas. Sobre `6992aa6`: 40 respuestas como cargo, las nueve pruebas nuevas una por una, y la medición por turnos contra la 0.1.26 tal como se instala desde crates.io, que está en los benchmarks; su ejecución de la suite no cuenta como aceptación, porque el iniciador que mantiene los puertos de las pruebas dentro del rango asignado a esa máquina se perdió en el camino a través de `/bin/bash`, y dos auxiliares escucharon fuera del rango. Sobre `3da49fa`: la suite otra vez, con cada uno de 780 puertos de escucha dentro del rango: 402 listadas, 281 aprobadas por completo, 1 aprobada con una parte omitida, 2 informaron ok con su cuerpo omitido porque se había sustituido `mkfifo`, 28 ignoradas, 90 omitidas por las reglas de la máquina de la comprobación, ninguna falló; y las dos pruebas del delta pasaron. El estado final cambia un oráculo de una prueba después de `3da49fa` y no se ejecutó en un Mac.

### Publicación de la 0.1.27

Publicado el 2026-12-21: el commit `355c065` con la etiqueta `v0.1.27` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.27 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: `main` y la etiqueta se enviaron y se leyeron de vuelta del servidor antes de publicar el crate. El árbol del commit del release es el de `c20f006`, sobre el que `quick` corrió completo antes de la etiqueta, con 395 pruebas superadas y 7 ignoradas; `full` corrió sobre `18eaea5`, que solo se diferencia de él en documentos.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-21-0.1.27/publication/`). La comprobación diaria de AIDE leyó el disco durante todo ello, así que los tiempos son ejecuciones sueltas y no una medición:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.27 desde crates.io en un directorio vacío (`--root`) en 17.1 segundos, la compilación 15.4 segundos, con una carga de 5.6 al empezar. El primer arranque del comando instalado tardó 15.2 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,652,520 bytes, 64 más que la compilación en el checkout; eso no se investigó.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.26, lo reemplazó por la 0.1.27 en 15.8 segundos, la compilación 15.0 segundos. Antes, la 0.1.26 servía `hello.rs` con `42`; después, el primer arranque preparó otra vez la biblioteca estándar e imprimió su dirección tras 15.6 segundos, y la 0.1.27 sirvió `42`. La carpeta de la 0.1.26 se quedó en la carpeta de caché junto a la nueva, con 101 MB cada una.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB) y después `rusterpret` 0.1.27, en 76.3 segundos en total, la compilación 28.5 segundos. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 52.2 segundos, donde el mismo paso tardó 18.0 segundos con la 0.1.26; la toolchain se acababa de escribir en el disco que AIDE estaba leyendo, y la causa no se investigó. `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,656,616 bytes.
- Un clon nuevo del repositorio, en `355c065` con la etiqueta `v0.1.27`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 395 superadas y 7 ignoradas, en 189.0 segundos.
- Lo nuevo de esta versión, con el comando instalado: un proyecto cuya configuración de cargo fija `RUSTERPRET_TARGET` bajo `[env]`, y uno que fija `RUSTERPRET_GATE_STOCK` con `force = true`, recibieron sin la interfaz 501 y el nombre reservado; uno que fija un nombre propio recibió 200. Con `--api` los tres recibieron el 501 para `[env]` que rige allí desde antes. Veinte páginas nuevas para el proceso de análisis se prepararon una tras otra, y solo la primera envió las funciones de biblioteca de la semilla: 1,002 funciones, y 29 en cada una de las demás.
- Añadido después de la publicación: el área `mcp-client`, que `full` omitió porque `RUSTERPRET_REFERENCE` no estaba definida en esa ejecución, se ejecutó el 2026-12-21 a las 07:28 contra la 0.1.27 publicada con el TypeScript SDK 1.32.2: 36 comprobaciones en cada uno de los dos transportes, todas superadas (`research/2026-12-21-0.1.27/publication/mcp-client.txt`). El SDK no había desaparecido: las ejecuciones anteriores nombraban en esa variable una carpeta de otro hilo, y esta ejecución no la definió.
- Añadido después de la publicación: la instalación en una máquina sin Rust se ejecutó de nuevo el 2026-12-21 a las 09:12, después de que AIDE terminara, sin ningún otro proceso por encima del 16 por ciento de un procesador y con una carga de 4.0 que bajaba desde la ejecución anterior (`publication/bare-quiet.txt`). Tardó 40.6 segundos, la compilación 15.9 segundos y el primer arranque 18.2 segundos, como en la 0.1.26 (18.0 segundos); los 52.2 segundos de arriba corresponden al disco que AIDE leía. El comando instalado allí tiene 2,656,792 bytes.
- Añadido después de la publicación: en un Mac con Apple M5 Max (macOS 27.3) el agente "Rusterpret Debugger" comprobó la 0.1.27 publicada, instalada desde crates.io con `--locked`, cuyo paquete es la etiqueta `355c065` (`research/2026-12-21-0.1.27/mac-published/`). Con cada listener de las pruebas dentro del rango asignado a esa máquina: de las 402 pruebas de la etiqueta pasaron por completo 281, entre ellas las 13 nuevas una por una y la prueba de los documentos, 1 pasó con una parte omitida, 2 informaron ok con su cuerpo omitido porque `mkfifo` estaba sustituido, 28 estaban ignoradas y 90 omitidas por las reglas de la máquina de comprobación, ninguna falló. 36 respuestas coincidieron con cargo con y sin la interfaz, una página respondió `20` y luego `31` tras un cambio en el mismo proceso, un archivo de módulo que faltaba dio E0583 y la siguiente petición tras crearlo respondió, y las advertencias llegaron completas y en su orden.
- El MCP Registry es el paso del coordinador: el 2026-12-21 a las 07:30 la 0.1.27 no estaba registrada allí, y se anota cuando lo esté.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.27 y lo que enseñaron

- **Diez arranques no sostienen ninguna afirmación sobre valores atípicos.** Los benchmarks de la 0.1.26 decían de tres preparaciones lentas tras un cambio de `Cargo.toml` que la 0.1.25 «no tiene ningún arranque así entre sus diez». Medidas por turnos, ambas versiones los tienen; son la máquina. La regla: una diferencia entre dos versiones se afirma solo a partir de una medición por turnos.
- **Una prueba que nunca desencadenó lo que prueba.** La primera forma de la prueba de F3 marcaba el fallo como hecho en el primer evento de la compuerta, así que el aborto nunca se enviaba, y la prueba pasaba sobre el código con el fallo. La ejecución contra el programa anterior a la corrección lo mostró. La regla: una prueba nueva para un fallo se ejecuta una vez contra el programa que tiene el fallo, y tiene que fallar allí con el mensaje propio del fallo.
- **Una capa que nadie podía ver se mantuvo hasta que una prueba la mostró.** Dos comprobaciones de la semilla siguieron en verde bajo mutación porque detrás de cada una había otra comprobación. Cada una recibió un hook que desactiva la otra capa y una prueba propia.

## 0.1.26 (2026-12-20)

La 0.1.26 cierra lo que la 0.1.24 y la 0.1.25 nombraron como su primer punto abierto: detrás de la interfaz un crate lo compilaba el compilador real, que lee cualquier archivo que el usuario pueda leer. Ahora Rusterpret compila allí un crate por sí mismo, en un proceso propio, solo a partir de los archivos de la carpeta de ese crate. Con ello llegan tres cosas menores detrás de la interfaz: un crate ya no se compila de nuevo en cada preparación, el texto que un programa escribe en tiempo de ejecución ya no se sustituye, y una página no incorpora ningún archivo por una ruta absoluta. Sin la interfaz nada cambió: allí una página responde byte por byte como con la 0.1.25, y un crate lo compila el compilador real como lo hace cargo.

### Detrás de la interfaz un crate se compila dentro de Rusterpret

- **El wrapper ya no se convierte en el compilador.** Para un crate, una unidad que no es miembro del proyecto, el wrapper al que llama cargo inicia Rusterpret una vez más, con el entorno vaciado de la 0.1.24 y ninguna variable más, y ese proceso ejecuta el compilador que contiene con los argumentos de cargo y un cargador ligado a la carpeta del crate. El cargador entrega los archivos debajo de esa carpeta, mediante un recorrido que no sigue ningún enlace hacia fuera de ella, y los fuentes de la biblioteca estándar; para cualquier otro archivo el compilador recibe el rechazo de la 0.1.25. Lo que escribe el compilador, los metadatos y las notas para cargo, lo escribe donde cargo le dijo, como antes.
- **Un crate que incorpora un archivo por la ruta de su manifiesto vuelve a compilar:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))`. El crate lleva un marcador para esa ruta desde la 0.1.24, y el cargador encuentra ahora el archivo detrás de él, también donde el compilador ha puesto la carpeta del archivo que incorpora delante del marcador. Para una página y una biblioteca local esto levanta el límite que nombró la 0.1.24: un archivo debajo de la carpeta servida llega a un crate detrás de su marcador como lo hace un archivo que está en él.
- **Un crate que pregunta por una variable que nunca recibe no se compila de nuevo.** Con `option_env!("HOME")`, `PATH`, `TMPDIR` o `CARGO_HOME` en un crate, la 0.1.24 y la 0.1.25 compilaban ese crate y cada crate por encima de él en cada preparación detrás de la interfaz, porque el compilador anotaba para cargo que la variable no estaba fijada, y cargo la tiene. El compilador dentro de Rusterpret quita una nota así cuando la variable no es ninguna de las que recibe (`CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` y las dos rutas del manifiesto); una nota con un valor, y una nota para uno de esos nombres, se quedan, así que un crate cuya `description` cambió se compila de nuevo cuando pregunta por `CARGO_PKG_DESCRIPTION`. La página responde con el valor antiguo hasta que el servidor arranca de nuevo, con y sin la interfaz, e igual en la 0.1.25; eso es trabajo pendiente.

### Seguridad y corrección: lo que un crate leía detrás de la interfaz, en las versiones tal como se publicaron

Lo encontró la revisión independiente de la 0.1.24 y se mostró allí con la 0.1.23 y la 0.1.24 tal como se instalan; así que desde la 0.1.15, y se mostró otra vez con la 0.1.25 tal como se instala con las pruebas de esta versión. Detrás de la interfaz un crate del cargo home o de un origen configurado incorporaba, con `include_str!` o `include_bytes!` y una ruta absoluta o `..`, la línea de comandos del compilador con las rutas reales, el entorno del servidor a través de `/proc` con sus secretos y el token de la interfaz, un archivo de credenciales en el cargo home y `/etc/hostname`, y la página daba el valor a quien lo pidiera. Hacía falta un crate escrito para ello; no se conocía ninguna vía por la que un programa detrás de la interfaz lleve uno al origen. Ahora ninguno de ellos compila, la página responde 500, y ningún byte del archivo está en una respuesta ni en el registro; la respuesta es la misma tanto si el archivo está como si no.

### Detrás de la interfaz el texto de un programa en tiempo de ejecución ya no se sustituye

Desde la 0.1.23 la sustitución de rutas pasaba por lo que imprimía una página y por el texto de un error en tiempo de ejecución, y una página que imprimía una ruta adivinada del cargo home, de la toolchain o de la carpeta de caché recibía el marcador donde la conjetura acertaba. Desde la 0.1.24 ningún valor de un programa lleva una ruta así, de modo que esa sustitución no ocultaba nada y solo confirmaba una conjetura. Ahora lo que imprime una página, el texto de un error en tiempo de ejecución y su `error.message` vuelven tal como los escribió el programa, también para un acceso a un archivo que se rechaza, donde el mensaje nombra la ruta: una conjetura acertada y una errónea dan los mismos bytes por `run`, un `GET` y el registro. Los 60 casos del inventario de la 0.1.24 siguen sin llevar ninguna ruta real detrás de la interfaz, y sus 64 líneas son byte por byte las de la 0.1.25.

### Detrás de la interfaz una página no incorpora ningún archivo por una ruta absoluta

Un cambio de comportamiento a propósito, para una página y una biblioteca local mientras la interfaz está activa. Cada uno de estos casos funcionaba de la 0.1.18 a la 0.1.25 y ahora se rechaza, con un texto que nombra la salida; la prueba de cada uno se ha dado la vuelta:

- **Un módulo o un `include!` por la ruta absoluta de un archivo de la carpeta servida,** `#[path = "/…/site/helper/part.rs"]`. Nómbralo por una ruta relativa. Esto cierra el punto que la 0.1.25 dejó abierto: el compilador busca un módulo no declarado junto a un archivo por el nombre que tiene el archivo, y junto a un archivo nombrado de forma absoluta seguía un enlace del propietario fuera de la carpeta servida, a través de un enlace a una carpeta y `..` hasta cualquier nombre dos carpetas por encima de su destino. Para un archivo nombrado de forma relativa busca desde la carpeta vacía de la 0.1.25 y no encuentra nada.
- **Un archivo de un crate por su ruta real,** con `include!`, `#[path]`, `include_str!` o `include_bytes!`, también en una biblioteca local. Nómbralo por su marcador, `<cargo-home>/…` o `<outside>/…`, que alcanza los crates que usa el proyecto. Una página que probaba una ruta real del cargo home averiguaba por la respuesta si la conjetura acertaba; ahora una ruta acertada y una errónea reciben el mismo rechazo.
- **Un archivo fuera de la carpeta servida por una ruta absoluta,** e `include_str!` o `include_bytes!` de un fuente de la biblioteca estándar por su ruta real, reciben también este rechazo, el mismo para un archivo que existe y para uno que no.
- `include_str!` e `include_bytes!` por la ruta absoluta de un archivo de la carpeta servida funcionan como antes.

El rechazo se decide a partir de la ruta tal como está escrita, antes de mirar el sistema de archivos.

### El precio, y lo que queda abierto

- **El texto de un diagnóstico se sigue sustituyendo, así que una ruta adivinada en él se confirma.** Una página que pone una ruta adivinada de la toolchain, del cargo home o de la carpeta de caché en un `compile_error!`, o en una línea que el compilador cita junto a un error, recibe el marcador donde la conjetura acertó. El texto tiene que sustituirse, porque la biblioteca estándar preparada lleva la ruta real de la toolchain como nombres de sus archivos y el compilador los imprime. Una prueba sostiene el estado abierto.
- **La ruta de la toolchain se puede confirmar con `include!` o `#[path]`** por una ruta absoluta adivinada dentro de los fuentes de la biblioteca estándar, que el propio compilador lee por esa ruta cuando un diagnóstico los cita. Los dos puntos tienen una raíz, y una manera de cerrarlos: una biblioteca estándar preparada cuyos archivos se nombran por el marcador, con la ruta real repuesta donde la interfaz está apagada. Eso rehace cómo se prepara la biblioteca y necesita una medición propia; está en la hoja de ruta después de la velocidad y la memoria.
- **Un programa conoce el número del proceso del servidor,** como de forma nativa: `std::process::id()` lo da, y el texto de un pánico que nadie atrapó nombra el hilo. No se cambia. Como un crate ya no lee `/proc`, no se conoce nada detrás de la interfaz que lea un archivo a través de él.
- **El mensaje de cargo sobre un crate que no compila se queda en la máquina del servidor,** como antes; nombra la ruta real de un archivo que el crate pidió.
- **Un crate de un origen que no es una carpeta de archivos tal como están escritos,** de git, y un script de compilación o una macro procedimental siguen rechazados como antes.
- La ruta de la carpeta servida no se oculta, como dijo la 0.1.24.

### Lo que la revisión encontró en los candidatos de la 0.1.26

Un agente del equipo que no escribió el código comprobó `881fac0` y después la diferencia hasta `5d5ea17` (rama `review-0.1.26`, `research/2026-12-20-0.1.26-review/`), y dijo que se publicara el segundo y no el primero:

- **El mensaje de un error aún confirmaba una ruta adivinada,** en el primer candidato: una página que leía `<guess>/q.txt` en tiempo de ejecución, con el cargo home real como conjetura, recibía en una sola respuesta su propio texto en el cuerpo y `<cargo-home>/q.txt` en `error.message`. La primera forma reconocía un error en tiempo de ejecución por su clase, y un acceso rechazado a un archivo tiene otra clase. Cerrado en `5d5ea17`, donde decide el origen; el revisor ejecutó después 96 pares de una conjetura acertada y una errónea sobre 12 operaciones y encontró los mismos bytes salvo la conjetura.
- **Un crate leía `RUSTC_ICE`,** que el primer candidato daba a su compilador, y por ello se compilaba de nuevo en cada preparación. La variable ya no está; el archivo que debía evitar lo escribe un hook que este camino al compilador no instala.
- **Una mutación siguió en verde en las 53 pruebas de la interfaz:** una ruta absoluta con un marcador dentro, como `/etc/<cargo-home>/vendor/…`, llega al archivo del crate, y ninguna prueba lo decía. Ahora lo dice una.
- No de esta versión, y por tanto también en la 0.1.25: una tubería con nombre en la carpeta de un crate o en la carpeta servida detiene para siempre la preparación de las dependencias; después de que cambiara la `description` de un crate, la página responde con la antigua hasta que el servidor arranca de nuevo; un crate con `#![feature]` se notifica como un manifiesto que pide una característica inestable de cargo. Son trabajo pendiente.

### Aún no admitido en la 0.1.26

- Detrás de la interfaz una página y una biblioteca local incorporan un archivo por una ruta relativa o por el marcador de un crate, no por una ruta absoluta.
- Detrás de la interfaz una ruta adivinada de la toolchain, del cargo home o de la carpeta de caché se confirma por el texto de un diagnóstico, y la ruta de la toolchain por `include!` o `#[path]`.
- Lo que lista la 0.1.25, sin su primer punto.

### Pruebas

- La suite tiene 389 pruebas donde la 0.1.25 tenía 385: 382 corren en `quick`, y siete se ignoran allí como antes. Nuevo: un crate detrás de la interfaz que incorpora lo que está fuera de su carpeta, diez casos (la línea de comandos y el entorno del compilador a través de `/proc`, de dos maneras de escribirlo, un archivo del cargo home con `..` y detrás del marcador, `/etc/hostname`, un crate que no es una dependencia por su ruta y detrás del marcador, un enlace en el crate que lleva fuera, y un archivo que no es texto para el parser), cada uno con el archivo presente y ausente, comparando la respuesta entera de un `GET`, de `describe` y de `run` y el registro; un crate que incorpora un archivo de su propia carpeta de tres maneras, con y sin la interfaz, junto a `cargo run`; un crate que pregunta por `HOME`, `PATH` y `TMPDIR` bajo un crate que depende de él, no compilado de nuevo a lo largo de dos cambios del manifiesto de la página, leyendo lo que el compilador anota para cargo; y una conjetura acertada y una errónea del cargo home, de la toolchain y de la carpeta de caché en lo que imprime una página, en un pánico, en su respuesta y en la ruta de un archivo que lee, por el que pregunta o que crea, y de la ruta de un crate en `include_str!`, `include_bytes!` e `include!`.
- Dadas la vuelta, porque el comportamiento cambió a propósito: el crate que incorpora un archivo por la ruta de su manifiesto, que ahora compila; el módulo nombrado por la ruta absoluta de la carpeta servida, la biblioteca local que incorpora un archivo de un crate por su ruta absoluta, la página que incorpora uno así, e `include_bytes!` de un fuente de la biblioteca estándar, que ahora se rechazan; y en la prueba de la 0.1.25 el módulo nombrado por una ruta absoluta junto a un enlace, que sostenía el estado abierto y sostiene el cerrado, con el caso a través de un enlace a una carpeta y `..` añadido.
- La prueba del límite de un crate se ignora fuera de Linux, como las dos de la 0.1.25.
- La prueba que falló una vez bajo carga en la 0.1.25 espera a las dependencias antes de preguntar; con una barrera retenida 3 s la forma antigua falló como había fallado, la nueva pasa.
- Mutaciones del código nuevo, cada una construida y ejecutada contra once pruebas (`research/2026-12-20-0.1.26/mutations.txt`): diez, nueve en rojo. La verde, el compilador de un crate movido a la carpeta vacía o no, no cambia nada que un caso pueda alcanzar, y su código se quitó.
- El inventario de la 0.1.24 se ejecutó otra vez (`research/2026-12-20-0.1.26/inventory.txt`): detrás de la interfaz ninguna línea lleva el cargo home, la toolchain ni la carpeta de caché, y las 64 líneas son los mismos bytes que con la 0.1.25, aunque el texto de una ejecución ya no se sustituye; sin la interfaz 61 de 62 líneas son las mismas, y la que difiere lleva el número de un proceso. Una sonda de 13 valores más en tiempo de ejecución, entre ellos la carpeta del manifiesto y `file!()` de una página, de una biblioteca local y de un crate, tres pánicos dentro de la biblioteca estándar, `current_dir`, `current_exe` y `temp_dir`, tampoco lleva ninguno (`research/2026-12-20-0.1.26/probes/`).

### Medido

Medido con `measure.py` en las dos fases que alcanzan el análisis detrás de la interfaz y con dos scripts para un proyecto con un crate, en un AMD Ryzen 9 3950X; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md). El benchmark y las demás fases no se ejecutaron.

- **Un crate compilado por el propio Rusterpret cuesta más o menos lo que costaba el compilador real:** lo mismo dentro de la dispersión para un crate, 12 a 15 ms más en ambos extremos para uno más grande. Detrás de la interfaz, sin nada del proyecto compilado, la preparación de las dependencias de un proyecto con `strsim` 0.11.1 tarda 246 a 257 ms donde la 0.1.25 tal como se instala tarda 237 a 266 ms, y con `base64` 0.22.1, 6,967 líneas, 264 a 288 ms junto a 252 a 273 ms; cinco arranques por programa por turnos. Después de un cambio de `Cargo.toml` tarda 98 a 105 ms en doce de quince casos en cada proyecto, como con la 0.1.25 (98 a 107 ms); tres seguidos en un arranque de cada proyecto tardaron 135, 432 y 172 ms y 130, 163 y 133 ms, y no se encontró qué los perturbó.
- **Un crate que pregunta por `HOME` ya no cuesta su comprobación en cada arranque:** 99 a 114 ms en los siete arranques después del primero detrás de la interfaz, donde la 0.1.25 tarda 195 a 416 ms; sin la interfaz 101 a 102 ms junto a 99 a 103 ms. Una pasada.
- **Por la interfaz** la 0.1.26 se midió sola, tres ejecuciones, como la 0.1.25, tres horas y media después de ella; ninguna comparación por turnos. La petición después de guardar por la API HTTP tarda 7.237 a 7.622 ms para una página de 8 líneas donde la pasada de la 0.1.25 tenía 7.078 a 7.168 ms, y 37.044 a 37.541 ms para 196 líneas donde tenía 36.717 a 37.361 ms; la mediana más baja de cada vía es más alta en 0.16 a 0.65 ms. No se midió si eso es el programa; es un tema de la 0.1.27.
- **Memoria con 24 páginas, por turnos con la 0.1.25:** el servidor retiene 82.7 MiB con ambas después de la segunda edición de cada página, el proceso de análisis 133.8 MiB junto a 137.4 MiB.
- **El programa es 14,944 bytes más grande** que la 0.1.25 tal como se instala: 2,610,600 bytes junto a 2,595,656.
- Nada de la 0.1.26 se midió en un Mac.

### Verificación de la 0.1.26

`testctl.py full` pasó en `f12c34e`, sobre una copia aislada, con el cliente de referencia (`research/2026-12-20-0.1.26/full-f12c34e.txt`). Ejecutadas, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado, las 382 pruebas con 7 ignoradas, la página del playground, la comprobación con el SDK de TypeScript 1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797802453 a lo largo de 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, en cada uno sin hallazgos dentro del presupuesto, el arranque en frío con 4 pruebas en 530 s y el paquete. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación configurada. Una primera ejecución sobre `c1611cb` falló solo en una prueba, la de los documentos, en dos áreas, porque la segunda ronda de las traducciones llegó después de ese commit (`full-c1611cb.txt`); la ejecución de arriba es la del estado que las incluye. Los comandos del README corrieron sobre la compilación release de `611725d` (`research/2026-12-20-0.1.26/readme/`). El programa es en todo esto el de `5d5ea17`: los commits posteriores cambian pruebas, documentos y registros.

Un agente del equipo que no escribió el código comprobó `881fac0` y después la diferencia hasta `5d5ea17` (rama `review-0.1.26`, `research/2026-12-20-0.1.26-review/`) y dijo que se publicara `5d5ea17`; sus hallazgos están arriba. Lo que se sostuvo detrás de la interfaz: 172 casos de lo que lee un crate, ocho vías por siete escrituras por cuatro estados del destino, sin contenido y con los mismos bytes en cada estado, y los destinos fijos, entre ellos `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`, `credentials.toml` y otro crate, rechazados, mientras que la 0.1.25 daba el contenido en 30 de los casos; cada programa que inician el servidor y sus hijos, registrado con `strace`, con el secreto y el token solo en el entorno del servidor; 90 grupos de lo que incorporan una página y una biblioteca local, con los mismos bytes en cada estado; 30 pánicos y lugares y 25 variables en tiempo de ejecución sin ninguna ruta real; ningún crate compilado de nuevo por una variable a lo largo de tres arranques y dos cambios; 76 casos de un crate junto a `cargo run` en tres perfiles; sin la interfaz 106 de 107 respuestas byte por byte las de la 0.1.25, y la otra difiere en el número de la versión dentro de la ruta de la caché. De sus 13 mutaciones sobre `5d5ea17` doce pusieron una prueba en rojo; la decimotercera tiene ahora una prueba. Ejecutó la suite completa sobre `cba37fd`, con 382 aprobadas y 7 ignoradas. No comprobado por ese agente: macOS y cualquier toolchain salvo la fijada; la 0.1.25 tal como se instala desde crates.io, porque comparó con una compilación de la etiqueta; un cargo home con la estructura de un registro, y fuentes de git, ya que todas sus sondas usan orígenes de directorio; una toolchain detrás de un enlace; un error interno real del compilador dentro de Rusterpret, solo leído en el código fuente; un archivo intercambiado mientras corre el compilador, enlaces duros, rutas que no son UTF-8; `rusterpret mcp` sobre la entrada estándar, el playground y las mediciones.

En un Mac con Apple Silicon (macOS 27.3) el agente «Rusterpret Debugger» ejecutó el primer candidato `38c378e` (`research/2026-12-20-0.1.26/mac/`), de forma defensiva: un crate de un origen de directorio que incorpora un archivo por la ruta de su manifiesto respondió `42` como lo hizo cargo, primero compilado desde una caché vacía y después reutilizado; un pánico dentro de él se nombró `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` por HTTP y por la interfaz, con el texto del Rust nativo; una página, un módulo, un módulo nombrado con un `#[path]` relativo y una biblioteca local respondieron `42` y `43` tras un cambio en el mismo proceso, con y sin la interfaz; y un módulo nombrado por una ruta absoluta se rechazó detrás de la interfaz y funcionó sin ella, como se pretendía. De las 389 pruebas, 278 pasaron por completo, 1 pasó sin el pico de memoria, 2 informaron ok con su cuerpo omitido, 28 estaban ignoradas y 79 omitidas por las reglas de la máquina de la comprobación; una falló, la prueba de los documentos, porque las traducciones aún no estaban en ese commit. No ejecutado en un Mac: el delta de `5d5ea17`, un archivo fuera de la carpeta servida o un crate en sus estados, y las pruebas del límite, que allí están ignoradas.

Añadido después de la publicación: el mismo agente comprobó después en ese Mac la 0.1.26 publicada, instalada desde crates.io con `--locked`; su paquete es la etiqueta `7470c3c` y contiene por tanto el delta de `5d5ea17` (`research/2026-12-20-0.1.26/mac-published/`). Nueve pares de una respuesta antes y después de un cambio coincidieron con `cargo run`, con la interfaz `42` y `43` en el mismo proceso. Un crate de un origen de directorio que incorpora un archivo por la ruta de su manifiesto respondió como lo hizo cargo, y un pánico dentro de él se nombró `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` como de forma nativa, con estado 500 para un `GET` y dentro de la respuesta de la interfaz. Una página, un módulo, un módulo nombrado con un `#[path]` relativo y una biblioteca local pasaron con y sin la interfaz, y un módulo nombrado por una ruta absoluta se rechazó con ella y funcionó sin ella. De las 389 pruebas de la etiqueta 279 pasaron por completo, 1 pasó sin la parte que lee `/proc`, 2 informaron ok con su cuerpo omitido porque se había sustituido `mkfifo`, ninguna falló, 28 se ignoraron y 79 se omitieron por las reglas de la máquina de la comprobación; la prueba de los documentos pasó. Todavía no comprobado en un Mac: lo que un crate o una página lee más allá de este alcance defensivo.

### Publicación de la 0.1.26

Publicado el 2026-12-20: el commit `7470c3c` con la etiqueta `v0.1.26` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.26 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: la etiqueta y `main` se enviaron y se leyeron de vuelta del servidor antes de publicar el crate.

Antes de la etiqueta, `quick` corrió sobre el estado final sin reutilizar nada: el formato y el lint pasaron, y las 382 pruebas pasaron con 7 ignoradas, en 285 s con una carga de 12 mientras otros agentes compilaban, lo que dejó 6 s del presupuesto de 300 s para la página del playground, y esa área se cortó. Una segunda ejecución reutilizó las áreas superadas y ejecutó sola la página del playground; pasó en 7.8 s.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-20-0.1.26/publication/`), mientras otros agentes compilaban en la máquina:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.26 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 16.4 segundos, la compilación 14.8 segundos, con una carga de 1.8 al empezar. El primer arranque del comando instalado tardó 15.1 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,610,768 bytes, 168 más que la compilación en el checkout; eso no se investigó.
- Lo nuevo de esta versión, con el comando instalado, en un proyecto con un crate de un origen de directorio. Con `--api`: un crate que incorpora un archivo por la ruta de su manifiesto respondió 200 con el archivo; un crate que incorpora `credentials.toml` del cargo home con `..`, y uno que incorpora `/proc/self/environ`, respondieron 500, y ni la línea de ese archivo ni un secreto del entorno del servidor estaban en la respuesta ni en la salida del servidor. Los mismos tres sin `--api`: 200 cada uno, con el archivo del crate, con la línea del cargo home y con el secreto del servidor, tal como los compila el compilador real. Y con `--api` una página que imprimía y respondía la ruta correcta del cargo home la recibió de vuelta tal como la escribió, igual que una errónea.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.25, lo reemplazó por la 0.1.26 en 15.5 segundos, la compilación 14.2 segundos, con una carga de 22.8. El primer arranque posterior preparó otra vez la biblioteca estándar e imprimió su dirección tras 15.0 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.25 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,610,768 bytes.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y después `rusterpret` 0.1.26. 38.2 segundos en total, 14.9 segundos para la compilación, con una carga de 12.3. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 18.0 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,614,896 bytes, 4,128 más que el instalado en un directorio vacío; eso no se investigó.
- Un clon nuevo del repositorio, en `7470c3c` con la etiqueta `v0.1.26`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 382 superadas y 7 ignoradas, en 166.2 segundos. Corrió una vez.
- El coordinador leyó el estado publicado: la etiqueta es la punta de `main`, el crate es la 0.1.26, `server.json` nombra la 0.1.26 arriba y en el paquete, y el README contiene `mcp-name: io.github.LEVOGNE/rusterpret`. El MCP Registry no está actualizado: el 2026-12-20 a las 23:30 listaba la 0.1.16 y la 0.1.21, y de la 0.1.22 a la 0.1.26 no están registradas allí. El registro es el paso del coordinador y se anota cuando esté allí.
- Cuando se escribió esto, nada de la 0.1.26 publicada se había ejecutado en un Mac; la comprobación que siguió está al final de «Verificación de la 0.1.26».

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.26 y lo que enseñaron

- **Un rechazo tenía dos redacciones, y la redacción revelaba el estado.** La primera forma de la regla para rutas absolutas respondía a una ruta dentro de la carpeta de un crate con un texto y a cualquier otra ruta de fuera con otro, así que el texto distinguía una conjetura acertada de una errónea. La prueba que compara una conjetura acertada y una errónea lo encontró la primera vez que corrió. La regla: un rechazo que depende de adónde lleva una ruta se decide a partir de la ruta tal como está escrita, y tiene un solo texto para cada ruta de su clase.
- **Se construyó un cambio que nada puede observar y se quitó otra vez.** El compilador para un crate se movió primero a la carpeta vacía de la 0.1.25, como lo está el análisis de una página. cargo nombra cada archivo de un crate por su ruta absoluta, así que allí el compilador no busca nada desde su carpeta de trabajo, y la mutación sin el movimiento siguió en verde. El movimiento se eliminó.
- **Una página que conservaba su respuesta se leyó como un crate que no se compilaba de nuevo.** La prueba del crate que no se compila de nuevo debía sostener también que una variable cambiada que el crate recibe lo compila de nuevo. El desarrollador cambió la `description` de un crate, vio que la página respondía con la antigua, con y sin la interfaz, y escribió que cargo no compila de nuevo un crate así. El revisor miró los archivos: el crate se compila de nuevo, y la página conserva el crate que tenía hasta que el servidor arranca de nuevo. La prueba sostiene lo que el compilador anota para cargo; la respuesta desactualizada es trabajo pendiente. La regla: lo que una prueba no miró no se deduce de lo que vio.

## 0.1.25 (2026-12-20)

La 0.1.25 cierra una vía que una página detrás de la interfaz abre por sí misma, sin un crate: cuando el cargador denegaba un archivo que una página nombra con `include!` o `#[path]`, el parser del compilador volvía a leer ese archivo por su cuenta y citaba una línea de él en el diagnóstico. Se encontró en el código fuente del compilador cuando empezó el trabajo para los crates, que estaban fijados para este número; los crates, encerrados en un compilador dentro de Rusterpret, pasan a la 0.1.26, y la velocidad y la memoria a la 0.1.27. Sin la interfaz nada cambió: allí una página responde byte por byte como con la 0.1.24.

### Seguridad y corrección: lo que el compilador leía por sí mismo detrás de la interfaz, en las versiones tal como se publicaron

Se mostró con la 0.1.16, la 0.1.20 y la 0.1.24 tal como se instalan (`research/2026-12-20-0.1.25/probes/`); por el código es así desde la 0.1.2, cuando llegó el cargador que deniega un archivo, sin ejecutarlo con versiones anteriores.

- **Una línea de un archivo fuera de la carpeta servida.** Una página que nombra un archivo de fuera por su ruta absoluta, `include!("/…/file")` o `#[path = "/…/file"] mod x;`, recibía el rechazo del cargador, y después el parser leía el archivo por su cuenta (`std::fs::read` tras cada error del cargador) y, cuando el archivo no era UTF-8, citaba su línea hasta el primer byte que no lo es, con el número de la línea y la columna, en el cuerpo, en `describe`, en `run` y en `evaluate`. Una línea por cada archivo así, y con ella si existe un archivo así. No en el registro.
- **La carpeta en la que se arrancó el servidor.** El parser y una sugerencia del compilador resuelven una ruta relativa desde la carpeta en la que trabaja el proceso de análisis, y esa era la carpeta en la que se arrancó el servidor. Un servidor arrancado con `rusterpret serve site --api` desde la carpeta de arriba mostraba, para `include!("outside/bad.rs")`, la línea de ese archivo de la carpeta de arriba, y para `include!("outside/names/statemenx.rs")` la sugerencia «you might have meant to open `outside/names/statement.rs`», los nombres de los archivos de una carpeta que no se servía. Quien arrancaba el servidor en la propia carpeta servida se encontraba con esto solo para esa carpeta.
- **Un enlace que el propietario puso en la carpeta servida.** Un módulo que se usa y no se declara recibe la sugerencia «use `mod x`» cuando el compilador encuentra `x.rs` junto al archivo. Desde la carpeta servida eso encontraba un enlace que lleva fuera, así que la sugerencia revelaba si su destino existe. Se mostró con la 0.1.24, arrancada en la carpeta servida.
- **El lugar de un diagnóstico en los datos.** Desde la 0.1.16 `diagnostics` y `error.location` nombran el archivo de un diagnóstico, y se resolvía con `canonicalize`, que sigue un enlace. Un archivo dentro de la carpeta servida nombrado a través de un enlace a una carpeta de fuera, como en `#[path = "a/dl/../../present.rs"]`, se situaba como `present.rs` o como `<outside>`, según lo que hubiera fuera. Lo encontró la revisión independiente, se mostró con la 0.1.24.

Ahora, detrás de la interfaz:

- el cargador nunca responde al parser con un error. Para un archivo que no entrega da un texto fuente, `compile_error! { "rusterpret: …" }`, el mismo tanto si el archivo existe como si falta, es una carpeta o no es texto, así que el parser nunca lee por su cuenta. `include_str!` e `include_bytes!` no tienen esa segunda lectura y responden como antes;
- el análisis trabaja en una carpeta vacía de la caché, `apart` junto a `locals`, así que el compilador no encuentra nada por una ruta relativa. Una carpeta que no se puede crear, en la que no se puede entrar o que no está vacía termina la preparación con 503 y su motivo, que no nombra ninguna ruta, y la siguiente petición lo intenta de nuevo;
- el lugar de un diagnóstico se forma solo a partir de su nombre, nunca siguiendo un enlace;
- la línea final de un rechazo, «It was not shown: …», nombra la ruta como la escribió la página, no el lugar al que se resuelve.

Para un crate el parser lee como antes, porque el compilador real todavía compila un crate; véase «El precio, y lo que queda abierto».

### El precio, y lo que queda abierto

- **Un diagnóstico sobre un archivo denegado nombra ese archivo, línea 1, columna 1,** con la línea del `compile_error!`, donde antes nombraba la línea de la página. Un archivo de la carpeta servida que no es UTF-8 se nombra con el byte donde se rompe, sin la línea que citaría el compilador: de forma nativa, y sin la interfaz, el compilador la cita.
- **La sugerencia «use `mod x`» ya no aparece detrás de la interfaz** para un módulo que se usa y no se declara. Sin la interfaz aparece como con cargo.
- **Un módulo nombrado por una ruta absoluta revela si existe un archivo a su lado.** Cuando una página nombra un módulo por la ruta absoluta de un archivo de la carpeta servida, `#[path = "/…/site/blog/part.rs"]`, y ese archivo usa `linked::x()` sin declararlo, el propio compilador busca `linked.rs` y `linked/mod.rs` a su lado. A través de un enlace que puso el propietario y que lleva fuera, la sugerencia revela si su destino existe; a través de un enlace a una carpeta y `..`, `#[path = "/…/site/a/dl/../../x/part.rs"]`, revela si existe `<two folders above the target of the link>/x/<name>.rs`, para cualquier nombre que escriba la página. Ningún contenido y ningún nombre de archivo. Así también en la 0.1.24. Una prueba sostiene el estado abierto; está fijado para la 0.1.26, con la ruta adivinada de la 0.1.24, como un solo tema: texto fuente por una ruta absoluta detrás de la interfaz.
- **Un crate sigue siendo de confianza.** Todo lo que la 0.1.24 dice bajo este nombre sigue valiendo: un crate del cargo home o de un origen configurado lo compila el compilador real con los derechos del usuario, y puede incorporar cualquier archivo que ese usuario pueda leer. Compilarlo dentro de Rusterpret es la 0.1.26.
- `rusterpret serve --api <folder>` imprime el uso y termina con 2; la carpeta va primero, como dice la línea de uso. Así también en la 0.1.24, y ningún documento muestra el otro orden.

### Lo que la revisión encontró en los candidatos de la 0.1.25

Un agente del equipo que no escribió el código comprobó `7ae7a8c` (rama `review-0.1.25`, `research/2026-12-20-0.1.25-review/`) y dijo que no se publicara mientras un hallazgo estuviera abierto:

- **El archivo de un diagnóstico revelaba si existe una ruta de fuera,** nuevo con el candidato: el texto del rechazo era el mismo en cada estado, pero `diagnostics.items[].file` y `error.location.file` eran `"l.rs"` mientras faltaba el destino de un enlace del propietario y `"<outside>"` en cuanto existía, y a través de un enlace a una carpeta y `..` esto preguntaba por cualquier ruta junto a los antecesores del destino. La causa era `canonicalize` del lugar, al que el texto de sustitución hacía llegar; la forma más estrecha de arriba era así en la 0.1.24. Las pruebas comparaban solo el cuerpo, por eso no lo vieron. Cerrado en `60769f1`; las pruebas comparan ahora la respuesta entera.
- **El punto abierto es más amplio de lo que había escrito el desarrollador:** un bit por cada enlace con un nombre adecuado era la palabra del desarrollador; con un enlace a una carpeta es un archivo de cualquier nombre, como se escribe arriba.
- Una prueba fallaba sola en un árbol de trabajo nuevo, porque pedía la carpeta de caché antes de que otra prueba la hubiera creado; así también en la 0.1.24. Ahora crea la carpeta.

El coordinador, que leyó la diferencia, rechazó dos líneas del primer candidato antes de la revisión: el cambio de carpeta descartaba su error, y su condición estaba muerta. El segundo candidato cambiaba a la carpeta servida, y su propia sonda de un enlace allí llevó la decisión a la carpeta vacía.

### Aún no admitido en la 0.1.25

- Detrás de la interfaz un crate lo compila el compilador real, que lee cualquier archivo que el usuario pueda leer.
- Detrás de la interfaz no aparece la sugerencia «use `mod x`» para un módulo que no está declarado.
- Lo que lista la 0.1.24.

### Pruebas

- La suite tiene 385 pruebas donde la 0.1.24 tenía 382: 378 corren en `quick`, y siete se ignoran allí como antes. Es nuevo lo que el compilador lee por sí mismo detrás de la interfaz, con 26 casos, cada uno con el archivo de fuera en cuatro estados (ausente, un archivo válido, un archivo que no es UTF-8 con una palabra secreta, una carpeta), comparados sobre la respuesta entera por `evaluate`, MCP, un `GET`, `describe`, `run` y el registro; arrancado desde la carpeta de arriba y en la carpeta servida; enlaces de un archivo y de una carpeta que llevan fuera; lo mismo para una biblioteca local; y la carpeta vacía del análisis, rechazada con un archivo dentro. La prueba de una ruta en un mensaje lee el lugar nuevo.
- Las dos pruebas del límite se ignoran fuera de Linux, como las quince de la 0.1.23.
- Mutaciones del código nuevo, cada una construida y ejecutada contra las pruebas nuevas: diez, nueve en rojo (`research/2026-12-20-0.1.25/mutations.txt`): sin texto de sustitución; sin cambio de carpeta, en dos formas; la carpeta sin comprobar que está vacía; el cambio a la carpeta servida en lugar de a la vacía; el error del cambio descartado; la línea final con la ruta resuelta; el lugar resuelto con `canonicalize`, para una página y, encontrada por el revisor, para una biblioteca local que no compila. En verde: el rechazo nombrado junto con el error del sistema, lo que no cambia nada que alcance un caso, porque fuera el texto es el mismo en cada estado de todos modos. El revisor construyó ocho más sobre `7ae7a8c`, todas en rojo, y tres sobre `60769f1`, de las que la de la biblioteca local siguió en verde hasta que su caso estuvo en la prueba.
- El inventario de la 0.1.24, 60 casos que piden un lugar o una variable y dos diagnósticos, se ejecutó otra vez sobre el candidato (`research/2026-12-20-0.1.25/inventory.txt`): detrás de la interfaz ninguna línea lleva el cargo home, la toolchain ni la carpeta de caché, como con la 0.1.24; sin la interfaz 61 de 62 líneas son los mismos bytes que con la 0.1.24, y la que difiere lleva el número de un proceso.

### Medido

Medido con `measure.py` en las dos fases que alcanzan el análisis detrás de la interfaz, en un AMD Ryzen 9 3950X; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md). El benchmark y las demás fases no se ejecutaron, porque no cambió nada más.

- **Por la interfaz,** donde corre el código nuevo, la 0.1.25 se midió sola, tres ejecuciones, como la 0.1.24; las dos pasadas están separadas por tres horas y no son una comparación por turnos. La petición después de guardar una página de 8 líneas por la API HTTP tarda 7.078 a 7.168 ms donde la pasada de la 0.1.24 tenía 7.005 a 7.103 ms, de 196 líneas 36.717 a 37.361 ms donde tenía 36.090 a 36.628 ms, y por la entrada estándar 36.230 a 36.432 ms donde tenía 37.389 a 39.914 ms. Lo que una preparación hace de más es un cambio de carpeta y una mirada a una carpeta vacía; no se midió si las diferencias vienen de ello.
- **Memoria con 24 páginas, por turnos con la 0.1.24:** el servidor retiene 82.7 MiB con ambas después de la segunda edición de cada página, el proceso de análisis 136.3 MiB junto a 134.4 MiB. La fase corrió con una carga de 5.8 a 6.4.
- **El programa es 3,320 bytes más grande:** 2,595,336 bytes junto a 2,592,016.
- Nada de la 0.1.25 se midió en un Mac.

### Verificación de la 0.1.25

`testctl.py full` pasó en `1898f95`, sobre una copia aislada, con el cliente de referencia (`research/2026-12-20-0.1.25/full-1898f95.txt`). Ejecutadas, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado, las 378 pruebas con 7 ignoradas, la página del playground, la comprobación con el SDK de TypeScript 1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797787563 a lo largo de 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, en cada uno sin hallazgos dentro del presupuesto, el arranque en frío con 4 pruebas en 560 s y el paquete. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación configurada. Los comandos del README corrieron sobre la compilación release de `55f4e1f` (`research/2026-12-20-0.1.25/readme/`). El programa es en todo esto el de `60769f1`: los commits posteriores cambian pruebas, documentos y registros.

Antes de esa ejecución, `quick` falló una vez sobre el segundo candidato, con una carga de 22 mientras otros agentes compilaban: `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`, una prueba sin la interfaz, esperó un análisis al que cargo no había llegado tras 4.1 s (`research/2026-12-20-0.1.25/red/`). Sola pasó tres veces, `quick` pasó después, y también `full`; la prueba está pendiente de endurecer, véase `CONTRIBUTING.md`. Después de `full` solo cambiaron documentos; `quick` pasó en el estado final con 378 pruebas.

Un agente del equipo que no escribió el código comprobó los candidatos (rama `review-0.1.25`, `research/2026-12-20-0.1.25-review/`): `7ae7a8c` con el veredicto de no publicar mientras su único hallazgo siguiera abierto, y después la diferencia hasta `60769f1` con el veredicto de publicar. Lo que se sostuvo en `7ae7a8c`, detrás de la interfaz, aparte de ese hallazgo: 25 formas de incorporar un archivo, desde `include!` como expresión, como ítem, como tipo y como patrón, pasando por `include_str!`, `include_bytes!`, `#[path]`, `#[doc = include_str!]`, una macro que genera el `include!` y `debugger_visualizer`, hasta `global_asm!`, con cinco escrituras de una ruta hacia fuera y ocho estados del archivo, dieron los mismos bytes a través de `evaluate`, un `GET`, `describe` y MCP, y ninguna palabra secreta en una respuesta ni en el registro; lo mismo con el servidor arrancado desde la carpeta superior, en la propia carpeta, por una ruta absoluta y con un enlace como carpeta servida; 19 casos especiales en cada arranque; 13 casos de una biblioteca local; `rusterpret mcp` sobre la entrada estándar; una sesión del playground; la carpeta vacía del análisis sin permisos, como archivo, como enlace y con un archivo dentro, respondida cada vez con 503 y sin ruta, y con 200 en cuanto desapareció la causa; y sin la interfaz 1,771 respuestas byte por byte las de la 0.1.24. De sus ocho mutaciones todas pusieron una prueba en rojo, y de otras tres sobre `60769f1`, dos; la tercera tiene ahora una prueba. No comprobado por ese agente: macOS, la suite completa, `full` y las mediciones, crates detrás de la interfaz, un archivo colocado en la carpeta vacía entre su comprobación y su uso, algo que solo puede hacer el propietario, las cabeceras de las respuestas sin la interfaz aparte del estado, y la máquina virtual del playground.

En un Mac con Apple Silicon (macOS 27.3) el agente «Rusterpret Debugger» ejecutó tres candidatos, `b359673`, `7ae7a8c` y `60769f1` (`research/2026-12-20-0.1.25/mac/`). En cada uno, una página, un módulo, un módulo nombrado con `#[path]` dentro del proyecto y una biblioteca local respondieron con y sin la interfaz como lo hizo `cargo run`, 16 comparaciones, y `41` pasó a ser `52` tras un cambio en el mismo proceso del servidor. En `7ae7a8c` además: dos servidores con la interfaz sobre una misma caché no se estorbaron, un servidor arrancado desde la carpeta superior con una ruta relativa respondió, y un módulo que se usa y no se declara recibió la indicación de cargo sin la interfaz y ninguna con ella. En `60769f1`: el lugar de un pánico y de un diagnóstico en `error.location` y `diagnostics` fue `index.rs` con la línea y la columna del Rust nativo, y una página que es un enlace a un archivo de la misma carpeta respondió como en nativo. De las 385 pruebas sobre `60769f1`, todas ejecutadas de nuevo, 288 pasaron por completo, 1 pasó sin el pico de memoria, 6 informaron ok con su cuerpo omitido porque se había sustituido `mkfifo`, ninguna falló, 27 estaban ignoradas y 63 omitidas por las reglas de la máquina de la comprobación. No ejecutado en un Mac: un archivo fuera de la carpeta servida en sus estados, un enlace que lleva hacia fuera, las dos pruebas del límite, que allí están ignoradas, y la prueba de la carpeta vacía del análisis, que se omitió.

### Publicación de la 0.1.25

Publicado el 2026-12-20: el commit `9861189` con la etiqueta `v0.1.25` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.25 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: la etiqueta y `main` se enviaron y se leyeron de vuelta del servidor antes de publicar el crate.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-20-0.1.25/publication/`), mientras otros agentes compilaban en la máquina:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.25 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 16.9 segundos, la compilación 14.9 segundos, con una carga de 4.3 al empezar. El primer arranque del comando instalado tardó 14.6 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,595,656 bytes, 320 más que la compilación en el checkout; eso no se investigó.
- Lo nuevo de esta versión, con el comando instalado, un servidor arrancado en la carpeta por encima de la servida. Con `--api`: `include!` de un archivo de fuera que no es UTF-8, por su ruta absoluta, respondió con el único texto del rechazo y el archivo en la línea 1; `include!` por una ruta que existe desde la carpeta en la que se arrancó el servidor, y junto a un archivo de nombre parecido allí, respondió que el archivo no se puede leer, sin línea y sin nombre de archivo; un módulo que se usa sin declararse y que está en esa carpeta no recibió ninguna sugerencia; y la página volvió a responder `1` después. El mismo servidor sin `--api` citó la línea del archivo, nombró `outside/names/statement.rs` y dio la sugerencia «use `mod hidden`», como hace el compilador para cargo.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.24, lo reemplazó por la 0.1.25 en 15.9 segundos, la compilación 14.5 segundos, con una carga de 24.0. El primer arranque posterior preparó otra vez la biblioteca estándar e imprimió su dirección tras 15.3 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.24 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,595,656 bytes.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y después `rusterpret` 0.1.25. 48.7 segundos en total, 19.3 segundos para la compilación, con una carga de 13.9. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 17.1 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,599,600 bytes, 3,944 más que el instalado en un directorio vacío; eso no se investigó.
- Un clon nuevo del repositorio, en `9861189` con la etiqueta `v0.1.25`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 378 superadas y 7 ignoradas, en 191.1 segundos. Corrió una vez.
- El coordinador leyó la página del crate en crates.io: el README que muestra para la 0.1.25 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. Cuando se escribió esto, el MCP Registry listaba la 0.1.21 como la versión más nueva; de la 0.1.22 a la 0.1.25 no están registradas allí. El registro es el paso del coordinador y se anota cuando esté allí.
- El informe de la revisión independiente, que el commit del release no contenía, está en el repositorio desde el commit siguiente (`research/2026-12-20-0.1.25-review/`).
- Cuando se escribió esto, nada de la 0.1.25 publicada se había ejecutado en un Mac.
- Después, en un Mac con Apple Silicon (macOS 27.3), el agente «Rusterpret Debugger» instaló la 0.1.25 desde crates.io con `--locked`; el paquete es la etiqueta `9861189`. Una página, un módulo, un módulo nombrado con `#[path]` dentro del proyecto y una biblioteca local respondieron con y sin la interfaz como lo hizo `cargo run`, 16 comparaciones, y `41` pasó a ser `52` tras un cambio en el mismo proceso del servidor, ocho veces. Un pánico nombró `index.rs:2:5` como hace cargo, y un módulo no declarado `index.rs:1:21`, también en `error.location` y en `diagnostics`. De las 385 pruebas de la etiqueta 288 pasaron por completo, 1 pasó sin el pico de memoria, 6 informaron ok con su cuerpo omitido porque se había sustituido `mkfifo`, ninguna falló, 27 se ignoraron y 63 se omitieron por las reglas de la máquina de la comprobación. No comprobado allí: una ruta fuera de la carpeta servida.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.25 y lo que enseñaron

- **Una prueba comparaba una parte de la respuesta y pasó por alto la parte que cambiaba.** La prueba del archivo denegado comparaba el cuerpo de la respuesta en cuatro estados del archivo; los datos a su lado, `diagnostics` y `error.location`, llevaban el lugar, y el lugar revelaba el estado. El revisor comparó la respuesta entera. La regla: una prueba que sostiene «lo mismo en cada estado» compara todo lo que lee un cliente, por cada vía.
- **Una primera sonda estaba donde no está el caso.** La primera sonda del parser arrancó el servidor con una ruta absoluta y no vio ninguna sugerencia que nombrara un archivo; la misma sonda arrancada desde la carpeta de arriba mostró los nombres. Una sonda de una ruta se ejecuta desde cada carpeta en la que se puede arrancar el servidor.
- **Una corrección movió el alcance y no lo terminó.** El segundo candidato hacía trabajar el análisis en la carpeta servida, y una pregunta del coordinador mostró después que allí sigue un enlace del propietario. Un cambio de la carpeta desde la que resuelve el compilador se comprueba también contra enlaces, no solo contra la carpeta que deja.

## 0.1.24 (2026-12-20)

La 0.1.24 cierra lo que la 0.1.23 dejó abierto como su primer punto: detrás de la interfaz, un programa podía leer la ruta del cargo home y de la toolchain, que contienen el nombre del usuario. Ahora el propio programa lleva un marcador donde estaba una ruta así, y `option_env!` en un crate no encuentra nada del entorno del servidor. Esto vale para una página, para las bibliotecas locales y para los crates tal como son; un crate escrito para leer más todavía puede hacerlo, véase «El precio, y lo que queda abierto». Sin la interfaz nada cambió: allí una página responde byte por byte como con la 0.1.23 y como `cargo run`. La velocidad y la memoria, que el plan del 2026-12-15 nombraba para este número, pasan a la 0.1.26, porque una vía que está abierta en versiones publicadas no espera, y la 0.1.25 está fijada para los crates, véase más abajo.

### Detrás de la interfaz un programa no lleva ningún lugar fuera de la carpeta servida

- **El lugar de un pánico dentro de la biblioteca estándar es `<toolchain>/lib/rustlib/src/rust/library/…`** ya como valor del programa: una página que atrapa el pánico con un hook propio y lee `Location::file()` recibe el marcador, y también cada forma en la que lo dé. El análisis escribe el marcador cuando traduce el lugar.
- **Un crate se compila de modo que sus lugares lleven el marcador.** `file!()`, el lugar de un pánico en el crate, también en una función genérica, `Location::caller()`, una constante y un static construidos a partir de ellos empiezan por `<cargo-home>/` para un crate debajo del cargo home, en las dos escrituras de esa carpeta, la dada y la que hay detrás de un enlace. Un crate de un origen en otro sitio se nombra `<outside>/` y el nombre de su carpeta. La respuesta son los mismos bytes dondequiera que esté el cargo home, lo que una prueba sostiene con dos homes cuyos nombres difieren en longitud.
- **La carpeta de cargo y el archivo de las funciones de biblioteca conservadas son uno por modo.** Un servidor con la interfaz y uno sin ella en la misma caché no leen los resultados del otro, tampoco al mismo tiempo; el primer arranque después de un cambio de modo compila los crates del proyecto una vez más.
- **Un diagnóstico conserva sus líneas de código fuente.** El compilador pide el código fuente de un crate por el nombre que tiene ahora, y el análisis encuentra el archivo detrás de `<cargo-home>` y `<outside>`, para las carpetas de los crates que usa el proyecto y para nada más.

### Seguridad y corrección: lo que un crate y un diagnóstico daban detrás de la interfaz, en las versiones tal como se publicaron

- **Un crate leía variables del servidor en tiempo de compilación, con `option_env!`.** Detrás de la interfaz una página no recibe ninguna variable del servidor desde la 0.1.15, pero el compilador se ejecutaba para un crate con el entorno en el que corría cargo: `option_env!("HOME")`, `PATH`, `TMPDIR` y las rutas que fijan cargo y Rusterpret, como `CARGO_HOME` y la carpeta de caché, eran valores del programa. Se mostró con la 0.1.23 tal como se instala (`research/2026-12-20-0.1.24/inventory/`); desde la 0.1.15 por el código, sin ejecutarlo. Ninguna otra variable pasaba por `option_env!`: un servidor arrancado con un secreto en una variable propia y con `RUSTERPRET_TOKEN` daba a un crate `None` para las dos, entonces y ahora. Un secreto era legible solo si estaba en uno de esos valores. Ahora el compilador de un crate recibe `CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` y las dos rutas del manifiesto como marcadores, y nada más; las variables con las que Rusterpret desvía la llamada también desaparecieron de él.
- **El texto de un diagnóstico nombraba la ruta de la toolchain y del cargo home,** en `report` de `describe`, en el cuerpo de `run` y `evaluate` y en la respuesta a un navegador, mientras que los datos a su lado, `diagnostics`, llevaban los marcadores. Así estaba pensado en la 0.1.16, para conservar el texto de la 0.1.15. Un programa podía leer la ruta con un error de tipos hecho a propósito. Se mostró con la 0.1.16, la 0.1.20 y la 0.1.23, cada una tal como se instala (`research/2026-12-20-0.1.24/text.txt`). Ahora, mientras la interfaz está activa, el texto pasa por la sustitución de la 0.1.23 y nombra `<toolchain>`, `<cargo-home>` y `<cache>`; el texto y los datos nombran el mismo archivo, la misma línea y la misma columna. Sin la interfaz el texto es el del compilador, byte por byte. Es un cambio de comportamiento a propósito: un programa que leía una ruta real de ese texto encuentra el marcador.
- **La ruta de un crate como valor,** el punto que la 0.1.23 nombró como abierto: cerrado como se describe arriba. La prueba que sostenía el estado abierto está invertida.

### El precio, y lo que queda abierto

- **Un crate es de confianza, y esta versión no cambia eso.** Lo encontró la revisión independiente en el candidato, y es así en cada versión desde la 0.1.15: un crate del cargo home o de un origen configurado lo compila el compilador real, con los derechos del usuario que ejecuta el servidor, y nada limita los archivos que lee ese compilador. Un crate escrito para ello incorpora, con `include_str!` o `include_bytes!` y una ruta absoluta o `..`, un archivo del cargo home, `/etc/hostname`, y a través de `/proc` la línea de comandos del compilador, con las rutas reales, y el entorno del servidor, con sus secretos y el token de la interfaz; el valor llega a quien pida la página. Para ello no hace falta adivinar el número del proceso del servidor: el texto de un pánico que nadie atrapó lo nombra, como de forma nativa. El entorno vaciado de esta versión cierra `option_env!` y nada más. Lo que queda encerrado detrás de la interfaz es la página y las bibliotecas locales. No se conoce ninguna vía por la que un programa detrás de la interfaz lleve un crate propio al origen; la revisión buscó una. Dar la interfaz a un programa en el que no confías significa confiar en cada crate de tu origen. Compilar un crate dentro de Rusterpret, con un cargador que solo alcance su carpeta, es la 0.1.25, una versión solo para eso.
- **Un crate que incorpora un archivo por la ruta de su manifiesto no compila detrás de la interfaz:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))` busca el archivo debajo del marcador. La página responde 500, y el mensaje de cargo, en la máquina del servidor, nombra el archivo. Sin la interfaz se ejecuta como con `cargo run`. Una prueba sostiene las dos cosas.
- **La ruta de la carpeta servida no se oculta** a un programa detrás de la interfaz: `env!("CARGO_MANIFEST_DIR")` de la página, `current_dir`, `canonicalize` y `path::absolute` la dan. Decidido, y dicho en el README.
- **Una ruta adivinada se puede confirmar.** El compilador puede leer las carpetas de los crates que usa un proyecto y los fuentes de la biblioteca estándar también por su ruta real, así que una página que incorpora un archivo de allí por una ruta absoluta adivinada compila solo cuando acierta. No alcanza ningún contenido fuera de esas carpetas. La propia sustitución también confirma una conjetura, lo encontró la revisión independiente: una página que imprime una ruta adivinada del cargo home, de la toolchain o de la carpeta de caché, o la pone en un `compile_error!`, recibe el marcador donde la conjetura acertó y su propio texto donde falló, muchas conjeturas en una sola petición. En lo que una página imprimió, en el registro y en los datos de un diagnóstico es así desde la 0.1.23; en el texto de un diagnóstico es nuevo, donde antes estaba la ruta real. Ambas cosas eran así antes de la 0.1.24 o son más débiles que lo que había allí, y son puntos abiertos después de ella; `CONTRIBUTING.md` dice qué hace falta para cerrarlo y qué rompería.
- **Un crate que pregunta por `HOME`, `PATH`, `TMPDIR` o `CARGO_HOME` se compila de nuevo en cada preparación de las dependencias** detrás de la interfaz, y también cada crate que depende de él, porque cargo tiene la variable y al compilador no se le dio. Con tres crates pequeños que no dependen unos de otros una preparación tarda de 139 a 150 ms con y sin eso (`research/2026-12-20-0.1.24/recompiled.txt`); la revisión independiente, con crates diminutos que dependen del que pregunta, vio 200 ms donde de otro modo son 140 ms, en tres de tres ejecuciones. Para un crate en lo hondo de un árbol es todo el árbol por encima de él. Se levantará en la 0.1.25.

### Lo que la revisión encontró en el candidato de la 0.1.24

En el estado `50f6ad9`, cuyo programa es el que se publica. El revisor no escribió nada del código, puso 42 fuentes de un lugar en un crate, una página y una biblioteca local junto a nueve escrituras del cargo home, y dijo que se publicara. Tres hallazgos, ninguno de ellos un obstáculo, todos ahora en los documentos, y una mutación que quedó en verde:

- **Un crate lee cualquier archivo,** el primer punto de «El precio, y lo que queda abierto». Por `run` el revisor obtuvo la línea de comandos del compilador, el entorno del servidor con un secreto y el token, un archivo del cargo home y `/etc/hostname`, cada uno con estado 200, y lo mismo con la 0.1.23. No se encontró ninguna vía para que un programa detrás de la interfaz lleve un crate propio al origen: una fuente de directorio dentro de la carpeta servida, una dependencia de ruta a una carpeta de fuera y un archivo con un punto por la interfaz se rechazaron.
- **El crate compilado de nuevo arrastra consigo cada crate por encima de él,** lo que el desarrollador había visto solo para ese crate.
- **La sustitución confirma una conjetura,** véase arriba.
- **Una mutación siguió en verde en toda la suite:** sin la línea que nombra la carpeta servida entre los lugares, ninguna prueba falló. A esa línea se llega con un módulo que una página incorpora por la ruta absoluta de un archivo de la carpeta servida; ahora la sostiene una prueba.

### Aún no admitido en la 0.1.24

- Una toolchain o un cargo home que esté dentro de la carpeta servida no se probó con la interfaz.
- Detrás de la interfaz, un crate que pregunta a `option_env!` por `HOME`, `PATH`, `TMPDIR` o `CARGO_HOME`, y cada crate que depende de él, se compila de nuevo en cada preparación de las dependencias.
- Un marcador en una ruta que una página escribe ella misma solo se resuelve en un archivo de la carpeta de la página; debajo de ella `<outside>` es el nombre de una carpeta.
- Lo que lista la 0.1.23.

### Pruebas

- La suite tiene 382 pruebas donde la 0.1.23 tenía 372: 375 corren en `quick`, y siete se ignoran allí como antes. Son nuevos los lugares y las variables que un crate puede leer, 19 casos por `run` con dos cargo homes, en cuatro escrituras en el cuerpo, en lo que la página imprimió y en el registro; el mismo proyecto sin la interfaz junto a `cargo run` y junto a un servidor con la interfaz en la misma caché; un origen de crates fuera del cargo home; un cargo home nombrado a través de un enlace; el único archivo de funciones conservadas por modo; un lugar en la biblioteca estándar para una página con un asignador propio y después de que las funciones conservadas de una página superaran su límite; el texto de un diagnóstico por la vía del navegador, `describe`, `evaluate`, el registro y una biblioteca local; un marcador en nueve rutas que una página o una biblioteca local escribe ella misma; un módulo que una página nombra por la ruta absoluta de la carpeta servida; y el crate que incorpora un archivo por la ruta de su manifiesto. Tres pruebas de la 0.1.16 que pedían la ruta real en el texto de un diagnóstico piden ahora el marcador.
- Dos crates nuevos para las pruebas: `rusterpret-test-places`, que da cada lugar y cada variable, y `rusterpret-test-carried`, que incorpora un archivo por la ruta de su manifiesto.
- Se construyeron 25 mutaciones del código nuevo (`research/2026-12-20-0.1.24/mutations.txt`): 22 ponen en rojo sus pruebas. Tres quedan en verde, cada una por un motivo que está escrito en `CONTRIBUTING.md`: un marcador para un archivo que nadie conoce, al que nada llega; el orden de los marcadores, que solo importa con una toolchain dentro de la carpeta servida; y el envoltorio que deja un miembro sin tocar, lo que no cambia nada. Otras dos estaban al principio en verde y están en rojo desde que se afinaron sus pruebas: una sola carpeta de cargo para los dos modos, que la prueba no veía porque su crate se compilaba de nuevo de todos modos, y las funciones conservadas descartadas en su límite, que la prueba no alcanzaba.
- El inventario de la 0.1.23 se ejecutó otra vez sobre el candidato (`research/2026-12-20-0.1.24/inventory/`): 60 casos que piden un lugar o una variable por cada vía encontrada, y dos diagnósticos. Detrás de la interfaz, la 0.1.23 tal como se instala lleva el cargo home en 12 líneas de sus respuestas, la toolchain en 6 y la carpeta de caché en 1; el candidato no lleva ninguno de ellos, ni en bruto, ni en hexadecimal, ni al revés, ni con otro signo entre las partes. Sin la interfaz, 61 de 62 líneas son los mismos bytes con los dos programas; la que difiere lleva el número de un proceso en el nombre de una carpeta.

### Medido

Medido contra la 0.1.23 tal como se instala desde crates.io, con ambos programas por turnos, en un AMD Ryzen 9 3950X mientras un proceso de otro usuario ocupaba un procesador; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **Sin la interfaz una petición cuesta lo que costaba.** La primera petición después de un cambio de una página de 7 líneas tarda 6.484 a 6.771 ms junto a 6.550 a 6.671 ms con la 0.1.23, de 196 líneas 37.075 a 39.309 ms junto a 36.644 a 38.472 ms, una petición sin cambios de la página más pequeña 0.153 a 0.203 ms junto a 0.164 a 0.203 ms. Ninguna línea del benchmark es más lenta más allá de la dispersión de sus ejecuciones.
- **Ocho líneas son más rápidas y no se investigaron:** el diagnóstico de un error de tipos 10.365 a 10.398 ms junto a 10.459 a 10.558 ms, `fib(27)` 31.268 a 31.491 ms junto a 31.796 a 32.547 ms, una petición detenida por el límite de pasos 483.3 a 484.5 ms junto a 490.6 a 497.6 ms, y de las páginas ordinarias `collections.rs` 0.987 a 1.007 ms junto a 1.024 a 1.040 ms, `abstractions.rs` 0.365 a 0.378 ms junto a 0.384 a 0.417 ms, `details.rs` 0.788 a 0.817 ms junto a 0.827 a 0.839 ms, `math.rs` 3.117 a 3.214 ms junto a 3.221 a 3.346 ms e `integers.rs` 8.373 a 8.431 ms junto a 8.646 a 8.713 ms. Nada de esta versión se escribió para ganar velocidad.
- **Por la interfaz,** donde corre el código nuevo, la 0.1.24 se midió sola; la tabla de la 0.1.23 viene de su propia pasada, así que las dos no son una comparación por turnos. La primera petición después de un cambio de una página de 8 líneas por la API HTTP tarda 7.005 a 7.103 ms donde la pasada de la 0.1.23 tenía 7.043 a 7.117 ms, de 196 líneas 36.090 a 36.628 ms donde tenía 36.424 a 36.673 ms.
- **Un crate que se compila de nuevo cuesta su comprobación en cada arranque.** Con un crate de 1,311 líneas por encima de uno que pregunta por `HOME`, la preparación de las dependencias tarda 197 a 213 ms en cada uno de siete arranques detrás de la interfaz, y 100 a 108 ms sin ella; la 0.1.23 tarda 99 a 103 ms en ambos modos. Una pasada.
- **El primer arranque después de un cambio de modo compila los crates una vez más:** 279 ms para la preparación de ese proyecto donde la 0.1.23, que tiene una sola carpeta de cargo para ambos modos, tarda 101 ms.
- **Memoria con 24 páginas:** el servidor retiene 82.7 MiB junto a 82.8 MiB después de la segunda edición de cada página, el proceso de análisis 135.4 MiB junto a 138.2 MiB.
- **El programa es un 2.5 por ciento más grande:** 2,592,016 bytes junto a 2,528,600.
- Nada de la 0.1.24 se midió en un Mac.

### Verificación de la 0.1.24

`testctl.py full` pasó en `fceca18`, sobre una copia aislada, con el cliente de referencia. Ejecutadas, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado, las 375 pruebas con 7 ignoradas, la página del playground, la comprobación con el SDK de TypeScript 1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797776577 a lo largo de 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, en cada uno sin hallazgos dentro del presupuesto, el arranque en frío con 4 pruebas en 552 s y el paquete. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación configurada. Los comandos del README corrieron sobre la compilación release de `d25421b`. El programa es en todo esto el de `d25421b`: los commits posteriores cambian documentos y registros.

Después de esa ejecución solo cambiaron documentos; `quick` pasó en el estado final con 375 pruebas.

Un agente del equipo que no escribió el código comprobó el candidato `50f6ad9` junto a la 0.1.23 (rama `review-0.1.24`, `research/2026-12-20-0.1.24-review/`) y dijo que se publicara. Lo que se sostuvo: 42 fuentes de un lugar en un crate, una página y una biblioteca local, con nueve escrituras del cargo home, no dieron ningún cargo home real, ni toolchain, ni carpeta de caché, ni secreto en las respuestas, en lo que una página imprimió, en `describe`, en el registro ni en la salida del servidor, ni en bruto, ni en hexadecimal, ni al revés, ni escapados; 30 casos de una ruta detrás de un marcador alcanzaron los archivos de un crate que usa el proyecto y nada más, y un archivo de fuera recibió el mismo rechazo tanto si existe como si no; sin la interfaz 41 casos fueron byte por byte los de la 0.1.23 salvo el número de un proceso y el nombre del programa; y las vías por las que intentó llevar un crate propio al origen se rechazaron. De sus once mutaciones nueve pusieron una prueba en rojo; de las dos que quedaron en verde una tiene ahora una prueba, y la otra no cambia nada que alcance un caso. Sus tres hallazgos están arriba. Ejecutó toda la suite sobre `50f6ad9`, con 374 pasadas y 7 ignoradas, y leyó la diferencia hasta `e5fca67`. No comprobado por ese agente: macOS, un cargo home con la estructura del registro de paquetes de crates.io, una toolchain o un cargo home dentro de la carpeta servida, rutas que no son UTF-8, `rusterpret mcp` sobre la entrada estándar, el playground, crates de git, y el tiempo como forma de distinguir una conjetura acertada de una fallida. La estructura del registro de paquetes la ejecutó después una vez el desarrollador, con `adler2` 2.0.1 del cargo home real de la máquina: el diagnóstico nombra `<cargo-home>/registry/src/…/adler2-2.0.1/src/lib.rs` con su línea de código fuente, y ninguna respuesta lleva la ruta real (`research/2026-12-20-0.1.24/registry.txt`).

En un Mac con Apple Silicon (macOS 27.3, APFS) el agente «Rusterpret Debugger» ejecutó `50f6ad9` (`research/2026-12-20-0.1.24/mac-50f6ad9/`). Detrás de la interfaz, un crate de una fuente de directorio lo compiló el compilador con el entorno vaciado, sin `PATH` y sin `DYLD_…`, desde una caché vacía, y la página respondió `42` como el programa nativo, primero preparado y después reutilizado. Un pánico dentro de ese crate fue `index` en `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5` en la respuesta, en los datos, en el registro y en la salida del servidor, con el cargo home del servidor nombrado a través de `/tmp` y el código fuente a través de `/private/tmp`; ninguna de las dos escrituras aparecía en ninguna parte. De 381 pruebas 290 pasaron por completo, 1 pasó sin el pico de memoria, 8 informaron ok con todo su cuerpo omitido porque el agente había sustituido `mkfifo`, ninguna falló, 25 estaban ignoradas y 57 omitidas por las reglas de la máquina de la comprobación. Entre las omitidas están ocho de las diez pruebas nuevas de los lugares, porque sus páginas leen a propósito un lugar o una ruta; la prueba del texto de un diagnóstico y la del crate que incorpora un archivo por la ruta de su manifiesto corrieron y pasaron. No ejecutado en un Mac: la confirmación de una ruta adivinada, y la prueba añadida después de ese estado.

### Publicación de la 0.1.24

Publicado el 2026-12-20: el commit `79e0bb7` con la etiqueta `v0.1.24` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.24 en crates.io. Todo se envió y se publicó desde la máquina Linux, cada paso del procedimiento como un comando propio: la etiqueta y `main` se enviaron y se leyeron de vuelta del servidor antes de publicar el crate.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-20-0.1.24/publication/`), mientras otros agentes compilaban en la máquina:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.24 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 20.7 segundos, la compilación 16.9 segundos, con una carga de 9.8 al empezar. El primer arranque del comando instalado tardó 15.4 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,592,232 bytes, 216 más que la compilación en el checkout; eso no se investigó.
- Lo nuevo de esta versión, con el comando instalado. Con `--api`, una página con un error de tipos cuya nota apunta dentro de la biblioteca estándar nombró `<toolchain>/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:965:12` en `report` de `describe`, en el cuerpo de `run` y en la respuesta a un navegador; la misma página sin `--api` nombró la ruta real de la toolchain. Un proyecto que usa `adler2` 2.0.1 de la carpeta del registro de paquetes del cargo home de la máquina, con `--api`: el diagnóstico de una llamada equivocada nombró `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs:170:8`, la página corregida respondió 200 con `38600999`, y ninguna línea del log llevó el cargo home real.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.23, lo reemplazó por la 0.1.24 en 15.3 segundos, la compilación 14.7 segundos. El primer arranque posterior preparó otra vez la biblioteca estándar e imprimió su dirección tras 15.0 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.23 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,592,232 bytes.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y después `rusterpret` 0.1.24. 45.9 segundos en total, 19.9 segundos para la compilación, con una carga de 7.4. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 14.8 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,596,272 bytes, 4,040 más que el instalado en un directorio vacío; eso no se investigó.
- Un clon nuevo del repositorio, en `79e0bb7` con la etiqueta `v0.1.24`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 375 superadas y 7 ignoradas, en 188.7 segundos. Corrió una vez.
- El README que crates.io muestra para la 0.1.24 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. Cuando se escribió esto, el MCP Registry listaba la 0.1.21 como la versión más nueva; la 0.1.22, la 0.1.23 y la 0.1.24 no están registradas allí. El registro es el paso del coordinador y se anota cuando esté allí.
- Cuando se escribió esto, nada de la 0.1.24 publicada se había ejecutado en un Mac.
- Después, en un Mac con Apple Silicon (macOS 27.3), el agente «Rusterpret Debugger» instaló la 0.1.24 desde crates.io con `--locked`; el paquete es la etiqueta `79e0bb7` (`research/2026-12-20-0.1.24/mac-published/`). Detrás de la interfaz un crate local respondió `42` dos veces desde una caché vacía, y `43` tras un cambio de la página en el mismo proceso, como de forma nativa. Un pánico dentro de él nombró `<cargo-home>` en el cuerpo de la respuesta, en `body` y `printed` de `run`, en el registro de la interfaz y en la salida del servidor; `/tmp` y `/private/tmp`, las dos escrituras de su cargo home, no aparecían en ninguna parte. De las 382 pruebas de la etiqueta, ejecutadas sin nombrar un destino, 290 pasaron por completo, 1 pasó sin el pico de memoria, 8 informaron ok con su cuerpo omitido porque `mkfifo` estaba sustituido, ninguna falló, 25 se ignoraron y 58 se omitieron por las reglas de la máquina de la comprobación.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.24 y lo que enseñaron

- **La versión estuvo parada 18 horas, porque un turno terminó mientras su propia ejecución estaba en segundo plano.** El hilo que empezó la 0.1.24 arrancó `quick`, escribió que el final de la ejecución lo despertaría, y terminó su turno. Nada lo despertó. Era la tercera vez que un hilo se detenía así. La regla, ahora en el procedimiento de publicación: un turno no termina mientras una ejecución propia está en segundo plano; quien espera, espera dentro del turno. Y el estado se envía antes de que termine un turno, también sin terminar: el trabajo de ese hilo estaba solo en su árbol de trabajo.
- **Un comando leyó la carpeta personal del propietario de la máquina, porque una variable estaba vacía.** Durante la 0.1.23 un comando de la forma `cd $R && grep -rL …` corrió con `R` vacía; `cd` sin argumento fue a la carpeta personal, y `grep` leyó allí de forma recursiva. Se detuvo, y no se cambió nada. La regla: una variable en un comando que lee o escribe de forma recursiva se escribe `${name:?}`, o la ruta se escribe entera.
- **Una prueba pasaba por un motivo distinto de aquel para el que se escribió.** La prueba de que un servidor sin la interfaz no toma los resultados de uno con ella usaba un crate que cargo compila de nuevo en cada arranque de todos modos; con una sola carpeta para los dos modos se quedaba en verde. Una mutación lo encontró. El proyecto de esa prueba tiene ahora un segundo crate, que no pregunta por nada.
- **El código fuente se editó mientras corría sobre él una prueba larga.** La primera ejecución del arranque en frío falló en tres de sus cuatro pruebas después de ocho minutos: arrancan el programa que construyó cargo y rechazan uno que sea más antiguo que `src/main.rs`, y el desarrollador había seguido escribiendo. La protección tenía razón. La ejecución se repitió sobre el estado terminado.
- **La primera pasada de la medición comparó dos programas con un solo número.** El candidato aún decía 0.1.23, como el programa anterior instalado, y los dos habrían compartido una carpeta de caché, que la medición separa por la versión. El registro de la pasada lo mostró en su segunda línea, antes de la primera ejecución, y la pasada se detuvo; primero se subió el número, como hace de todos modos el procedimiento de publicación, y la pasada corrió de nuevo.
- **Un archivo de resultados conservados dependía de algo que no le importa.** Las funciones de biblioteca conservadas detrás de la interfaz eran al principio un archivo por cargo home, aunque solo contienen lugares de la biblioteca estándar, y el archivo llevaba la tabla de las rutas reales. Las pruebas se volvieron 80 segundos más lentas, y esa fue la señal. Ahora el archivo es uno por modo y no lleva ninguna ruta, y una prueba lo lee buscando la ruta de la toolchain.

## 0.1.23 (2026-12-19)

La 0.1.23 trata de los errores de una página, para un programa que maneja Rusterpret. Hasta ahora un pánico, un límite alcanzado y un rechazo llegaban como un solo texto en el cuerpo, y el único dato era la cabecera `X-Rusterpret-Error` con cuatro valores. Ahora la misma respuesta dice también como datos qué ocurrió, dónde y a través de qué llamadas, por la API HTTP y por las dos vías de MCP. Nada de lo que había cambió: un programa que leía el texto de la 0.1.22 lee el mismo texto. Además, las pruebas quedan dispuestas para que un Mac pueda ejecutarlas sin una lista llevada a mano.

### Un error de una página como datos

- **Un miembro nuevo, `error`,** en las respuestas de `run`, `get` y `evaluate`, en `describe` para una página rechazada y en la línea de la petición en `log`: `class`, que es el valor de `X-Rusterpret-Error`, `kind`, `status`, `message`, `function`, `location` con archivo, línea y columna, y `trace`, la cadena de llamadas. La vía del navegador recibe una cabecera más, `X-Rusterpret-Error-Kind`. El README describe cada parte en «Las operaciones».
- **Veinte tipos, cada uno producido por una prueba:** `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` y `unwrap_err` para un pánico; `stack`, `steps`, `memory` y `lock` para un límite; `abort`, `exit` y `access`; `unsupported`, `outside` y `hidden`; `response`; `diagnostic` y `compiler`. El tipo de un pánico sale de la función de la biblioteca estándar por la que pasó el pánico, tal como se leyó en el código fuente de la toolchain fijada, y no del texto del mensaje. Un camino que la lista no contiene es `panic`, nunca otro tipo.
- **El mensaje y el lugar son los de Rust nativo.** Un archivo con 54 maneras de fallar o de terminar, `tests/programs/errors.rs`, se compila de forma nativa y se sirve. Para las 46 que entran en pánico de forma nativa, el mensaje, el archivo, la línea y la columna de `error` son los de la salida nativa, por la API HTTP, MCP sobre HTTP y MCP sobre la entrada estándar, y las tres vías dan los mismos datos. Entre ellas hay un pánico en una closure, en una función genérica, en una función de la biblioteca estándar que nombra su propio lugar (dado con `<toolchain>` por su carpeta), uno que `catch_unwind` atrapa, que no es un error, `resume_unwind`, un pánico en un destructor mientras otro se desenrolla, que es `abort`, y `std::process::exit`.
- **Una biblioteca local y un crate de un registro.** Un pánico en una dependencia de ruta nombra `mylib/src/lib.rs` con la línea y la columna que nombra `cargo run`, y la cadena de llamadas nombra las funciones de la biblioteca con sus lugares. Un pánico dentro de un crate en el cargo home nombra `<cargo-home>` y el resto de la ruta, con la línea y la columna de `cargo run`.
- **La cadena de llamadas tiene como máximo 32 entradas,** la más interna primero. Una función de la página o de una biblioteca local llega con el archivo, la línea y la columna de la llamada en la que estaba, una función de la biblioteca estándar o de una dependencia con su nombre. De una cadena más larga quedan las 24 más internas y las 8 más externas, de modo que el punto de entrada siempre está: una recursión que alcanza el límite de 1,000 llamadas responde con 32 entradas y `omitted` 968.
- **Límites, y lo que no sale de la carpeta:** un mensaje de como máximo 4,096 bytes de JSON y un nombre de como máximo 256 bytes; un archivo fuera de la carpeta servida solo como marcador; en un rechazo que a propósito no nombra nada, `error` tampoco nombra nada, lo que la prueba de `[env]` detrás de la interfaz sostiene para el miembro nuevo. La página del playground pone lo que un servidor responde solo como texto, lo que una prueba sostiene.

### Las pruebas en un Mac sin una lista llevada a mano

El agente que comprueba en el Mac dejó fuera 50 pruebas de la 0.1.22 con una lista de nombres. Según su lista del 2026-12-17, ahora las pruebas deciden por sí mismas:

- **Una capacidad se muestra antes de que una prueba la use.** `Ground` en las pruebas crea un enlace simbólico, un enlace duro y un enlace duro de un enlace, una tubería con nombre y una carpeta cambiada por un enlace mientras está abierta, y mira si la biblioteca estándar de otro destino está instalada. 24 pruebas le preguntan primero e imprimen `not run on this platform` con lo que falta; una prueba imprime lo que se mostró.
- **Los procesos que deja un servidor se encuentran con `ps` donde no hay `/proc`:** los que están debajo del servidor por sus padres, anotados mientras corre, y los de los grupos de procesos que ellos encabezan, cada uno conocido por su número y el momento de su arranque. Una primera forma preguntaba a `ps` solo por el entorno y no encontró nada en el Mac de la comprobación, donde `ps` no muestra el entorno de un programa del sistema como `/bin/sleep`; una lista vacía habría pasado toda comprobación de que no queda nada. Por eso una línea de `ps` que no se puede leer termina la prueba, cada prueba nombra el tipo de proceso que tiene que haber encontrado debajo del servidor en marcha antes de comprobar que no queda ninguno, el proceso de control es el propio programa de las pruebas, y una prueba sostiene que los hijos sin marca se encuentran debajo de su padre y después de él. Las tres pruebas que se ignoraban fuera de Linux por `/proc` se ejecutan donde se puede crear una tubería con nombre. Con `RUSTERPRET_TEST_PS` definido la máquina Linux toma también la vía de `ps`, y las pruebas de los procesos pasan con ella.
- **Una parte de una prueba que no se ejecuta queda anotada.** Una prueba que pasa no imprime nada, así que una línea `not run on this platform` se perdía. Cada parte así añade ahora una línea con la prueba y el motivo a un archivo, uno por ejecución, y `testctl.py` informa de su número: dos en la máquina Linux, los dos casos de un nombre en otra forma en un sistema de archivos que distingue las formas.
- **Quince pruebas se ignoran fuera de Linux, cada una con su motivo en el atributo:** intentan a propósito el borde de la carpeta servida o de una sesión, desvían la ejecución del compilador o cambian un manifiesto mientras cargo espera, lo que la máquina de la comprobación no permite. `CONTRIBUTING.md` las lista. `cargo test -- --ignored` las ejecuta.
- **Nada de esto había corrido en un Mac cuando se escribió.** Lo que el agente que comprueba encontró allí está en «Verificación de la 0.1.23».

### Seguridad y corrección: un lugar fuera de la carpeta servida detrás de la interfaz, de la 0.1.15 a la 0.1.22 tal como se publicaron

- **Detrás de la interfaz, el cuerpo de un error en ejecución, lo que una página imprimía y el registro nombraban la ruta absoluta del cargo home** cuando un crate de allí entraba en pánico: `panicked at` y la ruta entera de su fuente, un lugar fuera de la carpeta servida que contiene el nombre del usuario. La revisión independiente lo encontró al poner el miembro nuevo, que enmascaraba la ruta, junto al cuerpo, que no lo hacía. Se mostró con cada versión desde la 0.1.15, la primera que ejecutó un crate, hasta la 0.1.22, cada una tal como se instala (`research/2026-12-19-0.1.23/place.txt`); una ruta de la toolchain llegaba por la misma vía.
- **Ahora, mientras la interfaz está encendida, estos tres llevan los marcadores de los diagnósticos:** `<cargo-home>`, `<toolchain>` y `<cache>`. Sin la interfaz la ruta se queda, como la imprime `cargo run`. Lo que una página imprime es texto del programa, y la sustitución alcanza allí todo texto que contenga una ruta así, también uno que la página imprima por sí misma. El cuerpo de una página que responde no se toca.
- **Abierto: un programa detrás de la interfaz todavía puede leer la ruta y darla.** La sustitución cierra lo que Rusterpret mismo escribía: el texto de un error, la salida y el registro, donde la ruta está tal como la escriben cargo y el compilador. Una página puede leer la misma ruta como datos, como el lugar de un pánico que atrapó o como `file!()` de un crate, y devolverla o imprimirla en una forma que la sustitución no conoce; el revisor lo hizo en hexadecimal y al revés. La prueba `left_open_by_0_1_23_a_page_behind_the_interface_reads_the_place_of_a_crate_and_gives_it_out` sostiene ese estado. Cerrarlo en el origen es el primer punto de la 0.1.24.
- **Después de un pánico atrapado, un aborto nombraba la función del pánico atrapado.** `catch_unwind` alrededor de un desbordamiento en `nested`, y luego `std::process::abort()` en `run`, respondía en la 0.1.22 ``runtime error in `nested`: the program aborted``. La máquina conservaba el último pánico también después de atrapado. Ahora un pánico atrapado se olvida, y el cuerpo dice `run`.

### Lo que la revisión encontró en el candidato de la 0.1.23

En el estado `acdd58b`, nada de ello publicado. El revisor puso 71 casos propios junto al programa nativo, de los que 61 coincidieron:

- **Un aborto o una salida después de un pánico atrapado tomaba el lugar y la cadena del atrapado,** por la misma causa que el cuerpo de arriba.
- **`std::panic::panic_any` no daba mensaje, ni lugar, ni cadena,** porque no pasa por el manejador del que se leía el miembro. Ahora el mensaje es lo que la propia biblioteca estándar hace de la carga, `Box<dyn Any>` o el texto de un `&str` o de un `String`, y el lugar y la cadena son los de la llamada, como los imprime Rust nativo; el cuerpo lleva ahora la misma línea, donde decía `a panic without a message left the page`. `resume_unwind` no imprime nada de forma nativa y aquí no lleva lugar.
- **El desbordamiento de `pow` y de los métodos `strict_` era `panic`,** porque entran en pánico por funciones propias. Ahora son `overflow`, cada uno con un caso junto al programa nativo; `strict_div` pasa por la división ordinaria, entre cero `division` y en lo demás `overflow`.
- **La primera corrección dejó dos huecos, que encontraron en ella el coordinador y el revisor.** La sustitución de un lugar detrás de la interfaz tomaba lo que una página imprimía solo cuando todo ello era texto: un byte que no es UTF-8 antes del pánico, y la ruta volvía. Ahora trabaja sobre los bytes. Y una carga lanzada dentro de un crate recibía el lugar de la llamada en la página, donde Rust nativo nombra el lugar en el crate; ahora no recibe lugar.
- **En el Mac, la primera vía por `ps` no encontró nada, y las líneas de las partes que no se ejecutaron se perdían,** véase la sección sobre las pruebas en un Mac.

### Aún no admitido en la 0.1.23

- Un error del propio intérprete no lleva `error`; lo dicen su estado, su cabecera y su cuerpo.
- Una carga lanzada con `panic_any` dentro de un crate o de la biblioteca estándar llega con su mensaje y su cadena de llamadas y sin lugar: de forma nativa el lugar es el de dentro del crate, que lleva `printed`. El cuerpo dice para ella `a panic without a message left the page`, como en la 0.1.22.
- Una lectura o escritura fuera de la memoria de una petición (`access`), y un límite de pasos o de memoria alcanzado dentro de una función de la página, llegan con la función y sin línea.
- Un nombre de un miembro o de una dependencia de ruta en otra forma Unicode que la de su carpeta, en un sistema de archivos que toma las dos por una, sigue siendo 501. Para tomar la misma carpeta por el mismo nombre, cada comprobación de un miembro tendría que trabajar con el nombre que tiene la carpeta mientras la copia para cargo conserva el escrito, y ningún sistema de archivos de la máquina Linux puede mostrar el caso; queda para una ronda en un Mac.
- Lo que lista la 0.1.22: workspaces sin un paquete en su raíz, `default-members` junto a la página, patrones detrás de la interfaz, scripts de compilación y macros procedimentales.

### Pruebas

- La suite tiene 372 pruebas donde la 0.1.22 tenía 362: 365 corren en `quick`, y siete se ignoran allí, que son el benchmark, la prueba de resistencia, las cuatro del arranque en frío y un ayudante que las pruebas arrancan como proceso propio. Una prueba sostiene que el ejemplo de `error` del README es lo que el servidor da para la página del README. Son nuevas el catálogo de errores junto al programa nativo por las tres vías, los límites y los bordes de una petición como tipos con una cadena de 1,000 y de 100 llamadas, el registro y `evaluate`, la biblioteca local y el crate junto a `cargo run`, la vía de `ps` junto a `/proc`, y las capacidades que se muestran. Seis pruebas de versiones anteriores miran también la cabecera nueva o el miembro nuevo: el bloqueo que alcanza su límite, el análisis que falla, `panic = "abort"`, `[env]` detrás de la interfaz, el diagnóstico en el playground y el cliente de referencia, que hace tres comprobaciones más.
- Un crate nuevo para las pruebas, `rusterpret-test-faulty`, entra en pánico dentro de su propio código.
- Se construyeron 25 mutaciones del código nuevo y del control de los procesos en las pruebas (`research/2026-12-19-0.1.23/mutations.txt`): las 25 ponen en rojo sus pruebas. La revisión construyó 14 propias sobre el candidato, de las que dos quedaron en verde, y tres sobre el control de los procesos, que quedaron todas en verde; se escribieron pruebas para cada una de las cinco.

### Medido

Medido contra la 0.1.22 tal como se instala desde crates.io, con ambos programas por turnos, en un AMD Ryzen 9 3950X mientras un proceso de otro usuario ocupaba un procesador; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **Una petición que responde cuesta lo que costaba.** La primera petición después de un cambio de una página de 7 líneas tarda 6.52 a 6.65 ms junto a 6.44 a 6.69 ms con la 0.1.22, de 196 líneas 36.38 a 36.72 ms junto a 37.49 a 39.03 ms, y todas las demás líneas del benchmark se solapan salvo una: una petición sin cambios de la página más pequeña está en dos niveles, 0.145 a 0.158 ms y 0.168 a 0.196 ms, en las ejecuciones de ambos programas por igual a lo largo de dos pasadas. La causa no se determinó.
- **Una petición que falla lleva más por la interfaz.** La respuesta de `run` para un desbordamiento una llamada por debajo de `run` tiene 873 bytes junto a 496 y tarda 0.444 a 0.501 ms junto a 0.372 a 0.431 ms; bajo 100 llamadas 2,697 bytes junto a 501 y 0.435 a 0.552 ms junto a 0.434 a 0.503 ms; una recursión hasta el límite de 1,000 llamadas 2,468 bytes junto a 388 y 0.358 a 0.461 ms junto a 0.334 a 0.397 ms. Por la vía del navegador los bytes son los mismos y los tiempos se solapan. Estas tres pasadas corrieron una vez, mientras otro agente compilaba en la máquina.
- **Memoria con 24 páginas:** el servidor retiene 82.8 MiB junto a 82.3 MiB después de la segunda edición de cada página, el proceso de análisis 135.0 MiB junto a 134.1 MiB. Los lugares de las instrucciones se guardan solo para las funciones de una página y de una biblioteca local.
- **Encontrado por esta medición y corregido antes de repetirla:** cada preparación de una página tardaba 2.6 ms más que con la 0.1.22, véanse los errores más abajo.
- **Tres líneas son más rápidas y no se investigaron:** `math.rs` 3.115 a 3.198 ms junto a 3.374 a 3.404 ms, `integers.rs` 8.305 a 8.394 ms junto a 8.911 a 9.426 ms, y una petición detenida por el límite de pasos 488.8 a 491.4 ms junto a 517.1 a 524.4 ms.
- **El programa es un 2.3 por ciento más grande:** 2,528,600 bytes junto a 2,471,544.
- Nada de la 0.1.23 se midió en un Mac.

### Verificación de la 0.1.23

`testctl.py full` pasó en `bdcfc51`, sobre una copia aislada, con el cliente de referencia. Ejecutadas, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado, las 365 pruebas con 7 ignoradas, la página del playground, la comprobación con el SDK de TypeScript 1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se omiten como antes, la ejecución aleatoria profunda con la semilla 1797694880 a lo largo de 20,000 rondas, 181 s de fuzzing para cada uno de los cuatro objetivos, en cada uno sin hallazgos dentro del presupuesto, el arranque en frío con 4 pruebas en 540 s y el paquete. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación configurada. Una ejecución anterior, sobre `bfd29dd`, falló en la ejecución aleatoria profunda con la semilla 1797690842 y pasó en las otras dieciséis áreas (`research/2026-12-19-0.1.23/full/`); lo que encontró está entre los errores de más abajo. Los comandos del README corrieron sobre la compilación release de `873a999`. El programa es en todo esto el de `873a999`: los commits posteriores cambian pruebas, documentos y registros.

Después de esa ejecución solo cambiaron documentos; `quick` pasó en el estado final con 365 pruebas.

Un agente del equipo que no escribió el código comprobó el candidato en tres rondas junto a Rust nativo (rama `review-0.1.23`, `research/2026-12-19-0.1.23-review/`). Sobre `acdd58b`, con 71 casos propios, encontró los tres fallos nombrados arriba (el aborto después de un pánico atrapado, `panic_any`, el desbordamiento de `pow`) y dijo que no se publicara. Sobre `a916e90` estaban corregidos, y encontró la salida que no es UTF-8 y la carga lanzada dentro de un crate. Sobre `0fd5a12` encontró los cinco corregidos, y que una página puede leer ella misma la ruta de un crate, lo que por decisión del coordinador queda abierto y documentado. Leyó la diferencia hasta `873a999` y las tres líneas de `bdcfc51` en las pruebas y no las ejecutó. Sin la interfaz, 106 respuestas y la salida del servidor eran byte por byte las de la 0.1.22, salvo los cuerpos nombrados arriba y el campo nuevo de una línea del registro. Sus 11 mutaciones del producto pusieron al final todas una prueba en rojo. No comprobado por ese agente: macOS, `quick` y `full` en su conjunto, y el playground en un navegador.

En un Mac con Apple Silicon (macOS 27.3, APFS) el agente «Rusterpret Debugger» ejecutó `a07c2e6`, `4fb184c` y `a916e90` (`research/2026-12-19-0.1.23/mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/`). Sobre `a07c2e6`: un desbordamiento y un pánico dentro de la biblioteca estándar dieron el mensaje, el archivo, la línea y la columna de Rust nativo por la API HTTP y MCP, y la vía por `ps` no encontró nada para `/bin/sleep`, lo que cambió cómo se encuentran los procesos. De 368 pruebas corrieron y pasaron 283, 8 más volvieron en la sonda de una tubería con nombre, que él había desactivado, 1 falló, 24 estaban ignoradas por un atributo y 52 omitidas por las reglas de su máquina. Sobre `4fb184c`: dos hijos sin marca se encontraron debajo de su shell y después de ella, por número, arranque y grupo; la prueba de ello falló una vez más en una parte que aún pedía la marca de `/bin/sleep`, y que `a916e90` sustituyó por el ayudante de las pruebas. `cargo test` sin una lista llevada a mano no corrió allí para la 0.1.23. Sobre `a916e90` no falló nada: de 371 pruebas 292 pasaron por completo, 2 pasaron sin su comparación con `/proc`, 8 volvieron en la sonda de una tubería con nombre, 25 estaban ignoradas por un atributo y 44 omitidas por las reglas de su máquina; las dos pruebas de los procesos pasaron, y por MCP `panic_any`, el desbordamiento de `pow` y el aborto después de un pánico atrapado respondieron como pedía la revisión. Sobre `0fd5a12`, cuyo programa difiere del publicado solo en la longitud corregida en `873a999`, tampoco falló nada: con el cargo home escrito con otras mayúsculas y minúsculas que su carpeta, el cuerpo, `printed` y el registro nombraron un crate de allí siempre como `<cargo-home>/vendor/…`; de 371 pruebas 290 pasaron por completo, 2 en parte, 8 volvieron en la sonda de una tubería con nombre, 25 estaban ignoradas y 46 omitidas. No ejecutado en un Mac cuando se escribió esto: las pruebas de los procesos que necesitan una tubería con nombre, el playground en un navegador, que solo se leyó en su fuente, y una página que lee una ruta por sí misma.

### Publicación de la 0.1.23

Publicado el 2026-12-19: el commit `aa8f23b` con la etiqueta `v0.1.23` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.23 en crates.io. Todo se envió y se publicó desde la máquina Linux. El crate se publicó alrededor de un minuto antes de enviar la etiqueta, contra el orden del procedimiento de publicación: el primer envío falló, y su fallo no detuvo el comando siguiente. Los dos salen del mismo commit; véanse los errores más abajo.

Después la instalación se ejecutó como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-19-0.1.23/publication/`), mientras otro agente compilaba en la máquina:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.23 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 16.9 segundos, la compilación 14.6 segundos, con una carga de 7.1 al empezar. El primer arranque del comando instalado tardó 14.9 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Luego sirvió un `hello.rs` nuevo: `42`, y `48` después de cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,528,664 bytes, 64 más que la compilación en el checkout; eso no se investigó.
- Lo nuevo de esta versión, con el comando instalado y `--api`. La página del README con `x=2000000000` respondió al navegador con 500, `X-Rusterpret-Error: runtime`, `X-Rusterpret-Error-Kind: overflow` y el texto de la 0.1.22, y `run` con el miembro `error` que muestra el README: `overflow`, `attempt to multiply with overflow`, `hello.rs` línea 2 columna 5 y las dos llamadas. Con `x=7` respondió 200 sin `error`. Una recursión sin fin respondió `stack` con 32 llamadas de 1,000, `truncated` y `omitted` 968, la más interna `down` y la más externa `run`. `describe` de una página con un error de tipos llevó `diagnostic` con `mismatched types` y su lugar. `log` llevó el error en las líneas de las tres peticiones que fallaron.
- Una actualización: la misma línea, ejecutada para un directorio en el que el instalador había puesto `rusterpret` 0.1.22, lo reemplazó por la 0.1.23 en 15.0 segundos, la compilación 14.3 segundos. El primer arranque posterior preparó otra vez la biblioteca estándar e imprimió su dirección tras 16.2 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.22 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,528,664 bytes.
- En una máquina sin Rust, simulada con un directorio home vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y después `rusterpret` 0.1.23. 64.7 segundos en total, 21.7 segundos para la compilación, con una carga de 7.7. Un bash nuevo en ese directorio home encontró `rusterpret`, cuyo primer arranque tardó 32.9 segundos con una carga por encima de 20, y `hello.rs` respondió `42`, luego `48`. Ese arranque corrió unos minutos después de la instalación, porque en la primera llamada faltaba un script de la comprobación. El comando instalado allí tiene 2,532,928 bytes, 4,264 más que el instalado en un directorio vacío; eso no se investigó.
- Un clon nuevo del repositorio, en `aa8f23b` con la etiqueta `v0.1.23`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 365 superadas y 7 ignoradas, en 188.5 segundos. Corrió una vez.
- En un Mac con Apple Silicon (macOS 27.3, arm64) el agente «Rusterpret Debugger» instaló la 0.1.23 desde crates.io con `--locked` en un cargo home nuevo (`research/2026-12-19-0.1.23/mac-published/`). El paquete nombra el commit de la etiqueta, `aa8f23b`. Un proceso de servidor respondió una página con 200 y `113`, y con 200 y `227` después de sobrescribir la página. Por MCP el comando instalado dio para tres casos de `tests/programs/errors.rs` lo que Rust nativo dio allí: `Box<dyn Any>` en `errors.rs:101:15` para un valor lanzado con `panic_any`, `attempt to exponentiate with overflow` en `<toolchain>/lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5`, y para un aborto tras un pánico capturado el tipo `abort` en `errors.rs:90:25`, donde Rust nativo termina con SIGABRT y no nombra ningún lugar. Con un cargo home escrito con otras mayúsculas, el cuerpo, `printed` y el log nombraron `<cargo-home>` y no la ruta. De las 372 pruebas de la etiqueta, cada una ejecutada sola y sin nombrar un destino, 290 pasaron completas, 2 pasaron sin una parte (el pico de memoria, la comparación por `/proc`), 8 informaron ok con todo su cuerpo omitido porque el agente había reemplazado `mkfifo`, ninguna falló, 25 se ignoraron y 47 se omitieron por las reglas de la máquina de la comprobación. Su primer checkout había tomado la rama del mismo nombre en lugar de la etiqueta; la ejecución contada usó el nombre completo de la etiqueta.
- Antes de la publicación el mismo agente había ejecutado allí el commit `0fd5a12` (`research/2026-12-19-0.1.23/mac-0fd5a12/`), una ejecución que la verificación de arriba no nombra: de sus 371 pruebas 290 pasaron completas, 2 sin una parte, 8 informaron ok con todo su cuerpo omitido, ninguna falló, 25 se ignoraron y 46 se omitieron.
- El README que crates.io muestra para la 0.1.23 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. Cuando se escribió esto, el MCP Registry listaba la 0.1.21 como la versión más nueva; ni la 0.1.22 ni la 0.1.23 están registradas allí. El registro es el paso del coordinador y se anota cuando esté allí.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.23 y lo que enseñaron

- **La primera medición fue perturbada por quien medía.** Mientras `measure.py` corría, el desarrollador compiló y ejecutó pruebas en el mismo hilo, para la corrección que el Mac había pedido, y contó con que el script repitiera una ejecución perturbada. El script solo nota lo que cruza su umbral. La medición se detuvo y se desechó, y corrió otra vez desde el principio mientras el código y las pruebas descansaban. La regla: mientras corre una medición, el hilo que mide escribe documentos y nada más.
- **El código del producto cambió después de que el estado se diera por fijo.** Tres descripciones de herramientas se escribieron en el programa después del commit que habían recibido el revisor y el Mac. Solo palabras, pero se publican, y una comprobación vale para el estado que leyó. La regla existía desde la 0.1.21; lo que faltó fue tomar una descripción por código. El estado fijo se nombró de nuevo, con el comando que muestra la diferencia.
- **Una comprobación de que no queda nada no sostenía nada en la plataforma para la que se escribió.** La vía de `ps` se probó en Linux forzándola allí, donde `ps` muestra el entorno de todo proceso del usuario. En macOS no muestra el de un programa del sistema, y la lista estaba vacía justo para los ayudantes que las pruebas buscan. Forzar una vía en otra plataforma muestra que el código corre, no que su suelo aguante allí. La regla: una comprobación que espera una lista vacía tiene que encontrar antes lo que busca, en la misma máquina, en la misma ejecución.
- **Un cambio en lo que aparece detrás de la interfaz no pasó por la ejecución profunda antes de `full`.** La sustitución de un lugar alcanzó también la ruta de la toolchain en lo que una página imprime, y la prueba de las 172 páginas de la revisión compara esa salida con el programa nativo byte por byte. `quick` ejecuta una muestra de sus entradas y pasó; `full` las ejecutó todas y falló en el área `random-deep`, después de 45 minutos. La comparación lee ahora el marcador para la carpeta de la toolchain y nada más, una mutación que cambia una línea de la salida la sigue poniendo en rojo, y `full` corrió de nuevo. La regla: un cambio en lo que contiene una respuesta detrás de la interfaz ejecuta la comparación profunda antes de `full`.
- **Un paso que no se puede deshacer corrió detrás de un comando cuyo fallo se había tragado una tubería.** El envío de `main` y de la etiqueta estaba escrito en una cadena con `cargo publish`, con su salida pasada por `tail`. El envío falló, porque la rama de trabajo en el servidor tenía el nombre de la etiqueta, `v0.1.23`; la cadena vio el éxito de `tail` y publicó el crate. El envío se repitió enseguida con los nombres completos, y la etiqueta y el crate son el mismo commit. Las reglas, ahora en el procedimiento de publicación: cada paso es un comando propio cuyo código de salida se lee antes del siguiente, y una rama de trabajo nunca lleva el nombre de una etiqueta.
- **Una longitud estaba junto a la lista que cuenta, y una corrección cambió solo la lista.** La corrección de `panic_any` añadió una séptima función a las funciones en torno a una petición; el número que una lista conservada de ellas debe tener para volver a tomarse siguió siendo seis. Nada respondió mal: cada preparación de una página buscaba otra vez las funciones y tardaba 2.6 ms más que con la 0.1.22. La medición lo encontró, en los tres pares. El desarrollador había visto el primer par, detuvo la pasada, luego leyó un archivo mientras el script lo reescribía, tomó la diferencia por la dispersión de la máquina y lo comunicó; la fase entera, leída después de terminar, decía otra cosa. La lista es ahora un array de esa longitud, de modo que el compilador mantiene juntas las dos. La regla: un archivo de una medición se lee solo cuando la ejecución ha terminado de escribirlo, y una diferencia de un tercio no es dispersión hasta que dos ejecuciones del mismo programa la muestren.
- **Una línea que dice que una parte no se ejecutó se imprimía donde nadie lee.** El arnés de pruebas muestra la salida de una prueba solo cuando falla. El revisor lo encontró leyendo; las líneas van ahora a un archivo que se cuenta.

## 0.1.22 (2026-12-19)

La 0.1.22 trata de los workspaces. Un proyecto cuyo `Cargo.toml` nombra miembros junto a su paquete respondía 501 hasta ahora. Primero se puso una matriz de 41 proyectos así junto a `cargo run`, con la 0.1.21 instalada y con una compilación en la que ese único rechazo estaba desactivado: ningún proyecto respondió con otro valor que el que imprimió `cargo run`, los miembros nombrados por un patrón respondieron 500 donde `cargo run` funciona, y una forma respondió donde `cargo run` falla. El rechazo ha desaparecido, los patrones se siguen, y la matriz, ya de 49 proyectos, forma parte de las pruebas. Antes de la publicación, un agente que no escribió el código y el agente de comprobación en un Mac encontraron caminos hacia una respuesta equivocada, hacia un servidor que espera y hacia una pregunta que un programa detrás de la interfaz podía hacer sobre archivos ocultos, uno de ellos en las 0.1.19 a 0.1.21 publicadas; están cerrados y se describen abajo. La 0.1.22 se desarrolla y se prueba en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.21.

### Workspaces

- **Un workspace con miembros funciona.** La página es, como antes, el paquete de la raíz del workspace, y sus miembros son bibliotecas locales como cualquier dependencia de ruta: la página los usa, un cambio en uno da el resultado nuevo en la siguiente petición, y el lockfile es el que escribe `cargo run`, con todos los miembros dentro, también uno que nadie usa. Un `[workspace]` vacío junto a una dependencia de ruta, que convierte por sí solo esa biblioteca en miembro, también se rechazaba y ahora funciona.
- **Lo que un workspace da a sus miembros se toma como lo toma cargo:** `[workspace.package]` con versión y edición, `[workspace.dependencies]` con una ruta, con features y tomada como opcional, en dev y build dependencies, `[workspace.lints]` para los miembros que los piden y para la página, `[workspace.metadata]`, los perfiles y el `resolver` de la raíz, también un perfil para un solo paquete. Un perfil en el manifiesto de un miembro no se mira, como en cargo.
- **Un miembro que nadie usa no estorba.** Ninguna feature que pida llega a un miembro que comparte con la página, con el resolver 1, 2 y 3. Su script de compilación y su macro procedimental no se ejecutan en ninguna parte, lo que una prueba sostiene con una marca que tal script dejaría, y su fuente no se lee, de modo que una que no compila no detiene nada. Un miembro que la página usa y que tiene un script de compilación se rechaza con 501 y su nombre, como cualquier biblioteca local.
- **Miembros por un patrón.** `members = ["crates/*"]` se sigue con `*`, `?` y un conjunto entre corchetes, en cualquier parte de la ruta, y `exclude` saca carpetas como en cargo. 18 patrones están junto a `cargo run` en una prueba: un nombre que empieza por un punto se encuentra, `[!ab]` excluye y `[^ab]` no, un patrón que encuentra un archivo no toma de él ningún miembro, y uno que no encuentra nada falla como falla cargo. `./` delante de una ruta en `members` y en `exclude` se toma como lo toma cargo. Un patrón con `**` se rechaza con 501, y también uno que encuentra más de 256 carpetas, uno para el que se leerían más de 4096 entradas de carpetas y uno con una parte de más de 255 caracteres o de más de 16 `*`.
- **Mientras la interfaz para programas está activa, `members = ["crates/*"]` responde 501.** Un patrón de cargo encuentra nombres que empiezan por un punto, así que su respuesta diría a un programa detrás de la interfaz si un nombre así está ahí. Allí se rechaza una parte de un patrón que empieza por `*`, `?` o un conjunto que contiene el punto, y la respuesta nombra la salida: `members = ["crates/[a-z]*"]`, que funciona con la interfaz y sin ella, o los miembros uno a uno. Sin la interfaz, `crates/*` funciona como en cargo.
- **La carpeta bajo un patrón se vigila.** Una carpeta que llega allí, una que recibe su manifiesto más tarde y una que se va cambian el workspace en la siguiente petición, sin reiniciar y sin cambiar ningún archivo leído antes; el lockfile lo sigue. La carpeta se vigila por los nombres que contiene, de modo que un miembro que llega se ve también cuando la hora de la carpeta se retrasa, como la fijan `tar` y `rsync -t`. Lo mismo vale para un miembro que un agente escribe con `write` de la interfaz.
- **Un miembro pasa las comprobaciones de una dependencia de ruta antes de que se lea su manifiesto:** uno alcanzado por un enlace o fuera de la carpeta servida y uno cuyo manifiesto no es un archivo regular se rechazan con 501, y con la interfaz activa también uno bajo un nombre que empieza por un punto. Una tubería con nombre como manifiesto de un miembro bajo `.m/*` se responde con 501 enseguida con la interfaz activa. Una carpeta que `exclude` nombra ni se comprueba ni se lee, como en cargo: una tubería con nombre como su manifiesto no detiene nada. Un miembro nombrado por una ruta absoluta se rechaza antes de preguntar a cargo.

### Donde `cargo run` no ejecuta la página

- **`default-members` sin el paquete de la raíz se rechaza con 501.** `cargo run` en una carpeta así busca un binario entre los miembros por defecto y no toma la página; la compilación de sondeo respondía allí 200 con la página. El motivo nombra `default-members` y `cargo run -p`.
- **`default-members` que nombran un miembro junto al paquete de la raíz también se rechazan con 501.** `cargo run` en una carpeta así compila cada miembro por defecto y une sus features con las de la página. Con un miembro por defecto que activa una feature de una biblioteca que usa la página, `cargo run` imprimió `100` donde la página sola imprime `1`, con los resolvers 1, 2 y 3; un miembro por defecto que no compila detiene `cargo run`; y uno con binario propio deja a cargo sin saber qué binario ejecutar. El primer candidato rechazaba solo la última forma y respondía 200 con `1` para las otras, lo que encontró la revisión independiente. Con `default-members = ["."]`, o sin la clave, la página funciona como antes.
- **Un rechazo por la forma del workspace no escribe ningún lockfile.** El agente de comprobación halló en el Mac que la 0.1.21 escribía `Cargo.lock` al arrancar un proyecto que luego rechazaba, donde `cargo run` falla antes de escribir uno. Para un workspace sin paquete en su raíz, para las dos formas de `default-members` de arriba, para un patrón con `**` y para un manifiesto demasiado grande, el rechazo llega ahora antes del lockfile, lo que sostienen pruebas.
- **La carpeta servida como miembro de un workspace superior sigue rechazada,** ahora con ese motivo cuando la interfaz está apagada: el lockfile, los perfiles y `[patch]` de un proyecto así están fuera de la carpeta servida. No se escribe nada, ni en la carpeta servida ni por encima.

### Seguridad y corrección: un manifiesto de una biblioteca local de más de 16 MiB, de la 0.1.19 a la 0.1.21 tal como se publicaron

- **Un cambio en el `Cargo.toml` de una biblioteca local de más de 16 MiB no se veía, y la página seguía respondiendo con el valor antiguo.** Lo encontró la revisión independiente, con una dependencia de ruta cuyo manifiesto tiene 18 MB y cuya feature por defecto se cambia por otra de la misma longitud: `cargo run` imprime `100` y luego `1`; la 0.1.19, la 0.1.20 y la 0.1.21 tal como se instalan desde crates.io respondían 200 con `100` las dos veces. La 0.1.18 respondía 500 para un proyecto así. El manifiesto se leía entero para cargo, pero solo se vigilaba por cambios hasta 16 MiB, y más allá solo como «un archivo grande». La 0.1.21 había dejado escrito que se acepta un manifiesto de una biblioteca de 17 MiB; ese era el error.
- **Ahora un manifiesto así se rechaza con 501 y el motivo, sin leerlo, y no se escribe ningún lockfile,** igual para un miembro de un workspace, usado o no, que para una dependencia de ruta. `cargo run` lee un manifiesto de ese tamaño; un proyecto con uno tiene que hacerlo más pequeño para funcionar aquí. Una prueba pone las tres formas sin y con la interfaz, lleva cada una de pequeña a grande y de vuelta, y cambia una grande con la misma longitud.

### Lo que la revisión encontró en el primer candidato de la 0.1.22

Además de los dos puntos de arriba (`default-members` junto a la raíz y el manifiesto demasiado grande), sobre el estado `2dc276b`, nada de ello publicado:

- **Un patrón con muchos `*` podía retener la preparación para siempre.** La comparación de un patrón con un nombre probaba todas las formas de partir el nombre; `*a*a*a*a*a*a*a*a*b` frente a un nombre de 60 letras `a` esperaba más de 30 segundos donde `cargo run` responde enseguida, y un agente podía escribir un manifiesto así a través de la interfaz. La comparación vuelve ahora solo hasta el último `*`, y una parte con más de 16 `*` o más de 255 caracteres se rechaza.
- **El manifiesto de un miembro detrás de un enlace se abría y se leía aunque el miembro se rechazaba.** La respuesta era 501 y nada del archivo llegaba a una respuesta ni al registro, pero el archivo detrás del enlace, también uno fuera de la carpeta servida, se abría en cada petición para ver si había cambiado. Ahora un miembro se vigila solo después de pasar sus comprobaciones; uno rechazado se vigila sin seguir un enlace, de modo que el proyecto funciona en la siguiente petición en cuanto el enlace desaparece. Con una tubería con nombre detrás de un enlace así, la primera respuesta tardaba 30 segundos sin la interfaz, porque se preguntaba a cargo en la carpeta real por el motivo; esa pregunta ya no se hace una vez rechazado un miembro.
- **Detrás de la interfaz, un patrón le decía a un programa si existe un nombre que empieza por un punto.** Los patrones de cargo encuentran esos nombres, y la respuesta a `members = ["?env"]` era 200, 500 o 501 según lo que hubiera allí; `[.]hid/secret` decía lo mismo de una ruta adivinada bajo un nombre así. Mientras la interfaz está activa, una parte de un patrón que empieza por `*`, `?` o un conjunto que contiene el punto, y una escrita con un punto al principio, se rechaza ahora con 501 antes de listar ninguna carpeta. `crates/[a-z]*` y `crates/lib-*` funcionan detrás de la interfaz; `crates/*` funciona solo sin ella. Una prueba pone once formas con seis estados de un nombre así cada una y sostiene que la respuesta, el estado que describe la interfaz, el lockfile y el registro son los mismos.
- **`exclude = ["./m/out"]` no excluía, y `members = ["./m/*"]` respondía 500** donde `cargo run` funciona. Ambos se toman ahora como los toma cargo.
- **En un Mac, un nombre en `members` con otras mayúsculas y minúsculas que el de la carpeta se rechazaba como «alcanzado por un enlace».** El sistema de archivos habitual allí no distingue mayúsculas de minúsculas, así que `m/A` llega a la carpeta `m/a`, y cargo lo toma. Se sigue rechazando con 501, ahora con el motivo de que el nombre no es el que tiene la carpeta, y antes de escribir un lockfile; lo encontró el agente «Rusterpret Debugger». En Linux no se puede alcanzar, así que se comprueba solo en el Mac.

### Aún no admitido en la 0.1.22

- Un workspace sin paquete en su raíz, la carpeta servida como miembro de un workspace superior, `default-members` que dejan fuera la página o nombran un miembro junto a ella, un patrón para miembros con `**`, con más de 256 carpetas o con más de 16 `*` en una parte, un miembro nombrado por una ruta absoluta, y en un sistema de archivos que no distingue mayúsculas de minúsculas, ni las dos formas Unicode de una letra (APFS), un nombre en `members` o en `path` que no está escrito como la carpeta.
- Un `Cargo.toml` de un miembro o de una dependencia de ruta de más de 16 MiB.
- Mientras la interfaz está activa, un patrón para miembros con una parte que empieza por `*`, `?` o un conjunto que contiene el punto, como `crates/*`. Sin la interfaz funciona.
- Un miembro a través de un enlace, fuera de la carpeta servida o, con la interfaz activa, bajo un nombre que empieza por un punto.
- `[patch]` y `[replace]`, dependencias con un script de compilación o una macro procedimental, `links`, y lo que la 0.1.21 enumera más allá de eso.

### Pruebas

- La suite tiene 362 pruebas donde la 0.1.21 tenía 315: 356 corren en `quick`, y seis se ignoran
  allí, que son el benchmark, la prueba de resistencia y las cuatro del arranque en frío. 28 de las
  nuevas son casos de la matriz, cada uno junto a `cargo run` de un gemelo de su proyecto, cinco de
  ellos solo sin la interfaz, porque nombran sus miembros con `crates/*`. 20 están escritas a mano:
  los patrones junto a cargo, las comprobaciones de un miembro antes de leer su manifiesto, los
  rechazos sin lockfile, el miembro que llega y se va, también con la hora de su carpeta retrasada,
  el script de compilación de un miembro que nadie usa, la fuente que llega después de su
  manifiesto, el manifiesto de la misma longitud, el manifiesto de más de 16 MiB, `default-members`
  junto a la raíz, el miembro detrás de un enlace y el manifiesto que se convierte en enlace, el
  nombre en otra forma de una letra, el patrón de muchos `*`, `./` delante de una ruta, `exclude`,
  la carpeta servida bajo un workspace, y la prueba de que ninguna respuesta detrás de la interfaz
  depende de un nombre que empieza por un punto. Una prueba de la 0.1.21, que sostenía el rechazo de
  los miembros, se fue.
- Dos casos de la matriz que eran pruebas en el primer candidato se fueron con las decisiones de
  arriba: `default-members = [".", "u"]` y el miembro que nadie usa con un manifiesto de 17 MiB
  respondían allí 200 y responden ahora 501, lo que sostienen las pruebas nuevas.
- Se construyeron 40 mutaciones del código nuevo (`research/2026-12-17-0.1.22/mutations.txt`): 33
  ponen en rojo sus pruebas. De las siete que quedan en verde, dos cambian solo el tiempo de un
  arranque y de una petición, lo que muestra la medición; una quita un segundo rechazo de un
  workspace sin paquete en su raíz, que cubre uno anterior; una conserva una parte de un patrón
  donde no hay nada y una deja que `exclude` saque un miembro nombrado por sí mismo, y cargo
  responde igual en ambos casos; y dos afectan al nombre con otras mayúsculas y minúsculas, que solo
  puede mostrar un sistema de archivos que no las distingue.

### Medido

Medido contra la 0.1.21 tal como se instala desde crates.io, con ambos programas por turnos, en un
AMD Ryzen 9 3950X mientras un proceso de otro usuario ocupaba un procesador; las tablas están en
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Vigilar cada manifiesto por sus bytes cuesta en cada petición de un workspace con muchos
  miembros.** Una página con cinco bibliotecas locales como miembros responde una petición sin
  cambios en 0.72 ms, la mediana de 20 rondas. Con 200 miembros más bajo un patrón tarda 5.02 ms:
  antes de cada petición el servidor lee el manifiesto de cada miembro y los nombres de la carpeta
  del patrón, unos 0.02 ms por miembro. Un arranque tarda allí 627.76 ms frente a 262.75 ms con
  cinco miembros, y la primera petición después de que llegara un miembro 932.80 ms frente a 387.24
  ms. Es el precio de no fiarse de la hora de un archivo; una forma de pagarlo solo cuando algo
  cambió es trabajo pendiente.
- **Cinco bibliotecas locales como miembros arrancan más rápido que como dependencias de ruta:**
  262.75 ms frente a 312.62 ms, porque a cargo se le pregunta una vez por todos los miembros y no
  una vez por cada manifiesto. La primera petición tras un cambio en la hoja tarda 45.39 ms frente a
  43.21 ms.
- **El mismo proyecto sin workspace responde como con la 0.1.21,** salvo 0.02 ms por petición: un
  arranque 312.62 ms frente a 313.30 ms, una petición sin cambios 0.63 ms frente a 0.61 ms, la
  primera petición tras un cambio en la hoja 43.21 ms frente a 41.87 ms. Los 0.02 ms son la pregunta
  de si el manifiesto de una biblioteca local es un enlace, hecha antes de leerlo.
- **El proyecto del primer crate, tres ejecuciones cada uno:** un arranque posterior 118.69 a 130.03
  ms frente a 115.96 a 125.19 ms, la primera petición tras un cambio de `Cargo.toml` 115.19 a 116.92
  ms frente a 115.45 a 116.24 ms.
- **Las páginas responden como en la 0.1.21:** cada línea del benchmark se solapa, una petición sin
  cambios 0.161 a 0.192 ms frente a 0.158 a 0.199 ms, la primera petición tras un cambio de una
  página de 196 líneas 36.29 a 37.04 ms frente a 36.75 a 40.40 ms, una petición detenida por el
  límite de pasos 524.94 a 528.72 ms frente a 518.00 a 525.34 ms. De las once páginas de las pruebas
  consultadas 2,000 veces, `system.rs` queda por encima de lo que mostró la 0.1.21, 0.520 a 0.535 ms
  frente a 0.498 a 0.506 ms, y `doubled.rs` por debajo; el porqué no se investigó.
- **El programa es un 2.7 por ciento mayor:** 2,471,544 bytes frente a 2,407,392 de la compilación
  de la 0.1.21.
- No se midió nada de la 0.1.22 en un Mac.

### Verificación de la 0.1.22

`testctl.py full` pasó sobre `79599a0`, en una copia aislada, con el cliente de referencia.
Ejecutado, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado,
las 356 pruebas con 6 ignoradas, la página del playground, la comprobación con el SDK de TypeScript
1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que se omiten dos
como antes, la pasada aleatoria profunda con la semilla 1797668035 durante 20,000 rondas, 181 s de
fuzzing para cada uno de los cuatro objetivos, sin hallar nada en el presupuesto en ninguno, el
arranque en frío con 4 pruebas en 541 s y el paquete. Tomado de una pasada anterior: nada. Omitido:
Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación
configurada. El arranque en frío pasó además solo antes de cada push que tocaba el camino hacia
cargo, sobre los estados que se convirtieron en `81a84aa` y `8886800`. Los comandos del README
corrieron sobre la compilación de release de `8886800`. El programa es el de `8886800` en todo esto:
los commits posteriores cambian pruebas, documentos y registros.

Después de esa pasada solo cambiaron documentos; `quick` pasó sobre el estado final con 356 pruebas.

Un agente del equipo que no escribió el código comprobó el candidato en tres rondas junto a
`cargo run` (rama `review-0.1.22`, `7c8cf03`, `research/2026-12-19-0.1.22-review/`). En el primer
candidato `2dc276b` encontró, con 39 sondeos: el valor equivocado con `default-members` junto a la
raíz, el cambio por encima de 16 MiB que no se ve, también en la 0.1.21 publicada, el patrón que
retiene la preparación, el manifiesto leído detrás de un enlace, `./` delante de una ruta, y un
miembro que llega mientras la hora de su carpeta se retrasa. Sobre `2eb8059` todo esto estaba
corregido, y encontró que un patrón detrás de la interfaz informaba sobre una ruta adivinada bajo un
nombre con punto. Sobre `8886800` no encontró nada: 27 formas de un patrón, cada una como `members`,
`exclude` y `default-members`, frente a siete estados de un nombre con punto, 567 arranques de un
servidor con la interfaz, dieron una respuesta por forma, con estado, cuerpo y lockfile; un miembro
nombrado expresamente bajo un nombre con punto provoca un `stat` y ninguna apertura ni ningún
listado; un nombre con diéresis y un espacio, y rutas con `//`, `./` y `x/..`, no se rechazan por
error; y los 39 sondeos responden como `cargo run`. No comprobado por ese agente sobre `8886800`: la
suite, las mutaciones, `full`, macOS, la prueba añadida en `34242eb`, y el manifiesto que se
convierte en enlace, que leyó y no ejecutó.

En un Mac con Apple Silicon (macOS 27.3, APFS), el agente «Rusterpret Debugger» corrió `2dc276b`,
`2eb8059` y `8886800` (`research/2026-12-17-0.1.22/mac-8886800/`). Sobre `2dc276b` encontró el
manifiesto de 17 MiB que respondía 200 y el nombre con otras mayúsculas y minúsculas al que se
llamaba enlace. Sobre `8886800`, sin nombrar un objetivo: de 361 pruebas 298 pasaron, ninguna falló,
13 se ignoraron y 50 se omitieron por las reglas de la máquina de la comprobación. La matriz de
workspaces, 36 casos con 327 peticiones: 221 respuestas con el valor de `cargo run`, 33 con el mismo
tipo de fallo, 73 con 501, y ninguna con otro valor. Un nombre con otras mayúsculas y minúsculas,
como miembro y como dependencia de ruta, respondió 501 con el motivo del nombre en ambos modos, y no
había ningún lockfile antes del arranque, después de la respuesta ni al final. Nuevo allí: un nombre
cuya forma Unicode difiere de la de la carpeta se rechaza en las ocho combinaciones donde cargo
funciona, lo que es un límite de esta versión. Sobre `2eb8059` el lockfile fue el de cargo byte por
byte en los 28 estados de los dos casos que lo cambian. La prueba añadida después de `8886800` no ha
corrido en un Mac, y allí no se midió nada.

Añadido después de la publicación, el 2026-12-19: el agente «Rusterpret Debugger» comprobó la
versión publicada en el Mac (macOS 27.3 en arm64, APFS; `research/2026-12-17-0.1.22/mac-v0.1.22/`).
El paquete de crates.io, instalado con `--locked`, nombra el commit de la etiqueta, `20153e5`. Una
página cambió bajo un mismo proceso del servidor y respondió 200 antes y después. La suite de la
etiqueta, ejecutada sin nombrar un destino: de 362 pruebas 299 pasaron, ninguna falló, 13 se
ignoraron y 50 se omitieron, las mismas 50 que en `8886800`; la prueba añadida después de `8886800`,
la de un miembro nombrado en otra forma de una letra, pasó allí. Un workspace con `members =
["crates/*"]` respondió 200 con el valor de `cargo run` sin la interfaz y 501 con la indicación con
`--api`, y `crates/[a-z]*` respondió 200 con ese valor con `--api`. Un miembro nombrado en la otra
forma Unicode de su carpeta respondió 501 con el motivo del nombre en los dos modos, donde cargo
corrió, y no había lockfile antes del arranque, cuando el servidor estuvo listo, después de la
respuesta ni al final.

### Publicación de la 0.1.22

Publicado el 2026-12-19: el commit `20153e5` con la etiqueta `v0.1.22` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.22 en crates.io. Todo se subió y se publicó desde la máquina Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-17-0.1.22/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.22 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 16.0 segundos, la compilación 14.4 segundos, con una carga de 5.4 al empezar. El primer arranque del comando instalado tardó 15.1 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,471,544 bytes, tantos como la compilación en el checkout.
- Lo nuevo de esta versión, con el comando instalado, sobre proyectos preparados para ello, cada uno junto a `cargo run` en un gemelo. Un proyecto con `members = ["crates/*"]`, un miembro que usa la página y uno que nadie usa respondió 200 con `1`, como imprimió `cargo run`, luego `2` tras un cambio del miembro, y después de que llegara un tercer miembro bajo el patrón, el lockfile del proyecto lo nombraba y era byte por byte el de `cargo run`. El mismo proyecto con `--api` respondió 501 con el motivo que nombra `crates/[a-z]*`, y no escribió ningún lockfile; con `members = ["crates/[a-z]*"]` y `--api` respondió 200 con `1` y el lockfile de cargo. Un proyecto cuyos `default-members` nombran junto a la raíz un miembro que activa una feature respondió 501 sin lockfile, donde `cargo run` imprimió `100`. Un miembro con un manifiesto de 18,480,072 bytes respondió 501, donde `cargo run` imprimió `1`, y 200 con `1` en cuanto el manifiesto fue pequeño.
- Una actualización: la misma línea, ejecutada para un directorio en el que se había instalado `rusterpret` 0.1.21 desde crates.io, lo sustituyó por la 0.1.22 en 15.4 segundos, la compilación 14.1 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 15.0 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.21 quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,471,544 bytes. El primer intento de esta comprobación falló antes de llegar al instalador: el script de la comprobación instaló la 0.1.21 con la toolchain estable de la carpeta desde la que se le llamó; luego se instaló la 0.1.21 con la toolchain fijada, y la comprobación se ejecutó de nuevo.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup, luego la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y luego `rusterpret` 0.1.22. 38.1 segundos en total, 14.5 segundos de compilación. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 17.9 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,475,512 bytes, 3,968 más que el instalado en un directorio vacío; no se investigó.
- Un clon nuevo del repositorio, en `20153e5` con la etiqueta `v0.1.22`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 356 superadas y 6 ignoradas, en 151.1 segundos. Se ejecutó una vez.
- El README que crates.io muestra para la 0.1.22 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. Cuando se escribió esto, el MCP Registry listaba la 0.1.21 como la versión más nueva; el registro de la 0.1.22 es el paso del coordinador y se anota cuando esté allí.
- Añadido el 2026-12-19: la 0.1.22 no está registrada en el MCP Registry. Dos códigos de dispositivo del inicio de sesión, de las 09:11 y las 09:28 UTC del 2026-12-19, caducaron sin confirmar. El registro lista la 0.1.21 como la versión más nueva, desde el 2026-12-19, 05:04 UTC, y la 0.1.16.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.22 y lo que enseñaron

- **Un límite se aplicó donde se vigila un archivo y no donde se lee.** Desde la 0.1.19 no se lee
  un archivo de cargo de más de 16 MiB. El manifiesto de una biblioteca local se leía sin ese límite
  y se vigilaba con él, y las dos mitades juntas dieron una página que conservaba un valor antiguo.
  La 0.1.21 llegó a dejar escrito, como decisión, que un manifiesto así se acepta, y una prueba
  sostenía el 200. Un límite pertenece a la lectura, y la vigilancia nunca puede ver menos de lo que
  tomó la lectura.
- **La pregunta era «qué binario ejecutaría cargo», y tendría que haber sido «qué compila
  cargo».** El primer candidato rechazaba un miembro por defecto con un binario y servía la página
  junto a cualquier otro miembro por defecto. `cargo run` los compila todos y une sus features, así
  que la página respondía con otro valor que de forma nativa. La matriz tenía el caso, con un
  miembro que no cambiaba nada, y coincidía.
- **Una comparación de patrones se escribió por recursión y nadie cronometró su peor caso.** Se
  pusieron 18 patrones junto a cargo por lo que encuentran, ninguno por cuánto tardan.
- **Un miembro se puso en la lista de lo que se vigila antes de comprobarlo.** La comprobación lo
  rechazó, y la vigilancia lo leyó de todos modos, a través de un enlace.
- **Un oráculo se llamó primero un límite conocido.** Un patrón detrás de la interfaz decía si
  existe un nombre con un punto. La primera respuesta fue anotarlo para una versión posterior; el
  revisor mostró entonces que alcanzaba cualquier ruta adivinada bajo un nombre así. Ahora está
  cerrado para todas las formas, al precio de que `crates/*` no funciona detrás de la interfaz.
- **El desarrollo se detuvo 33 horas con un commit que solo era local.** El hilo que construyó el
  primer candidato terminó en medio de una medición, y su último commit estaba en su árbol de
  trabajo. El coordinador lo subió desde allí. Cada turno termina ahora con un push, a una rama
  `wip/` cuando el estado no está listo.
- **Una medición se empezó dos veces sobre código que cambió después.** Una vez en el primer hilo, y
  otra sobre `2dc276b`, diez minutos antes de que llegaran los hallazgos de la revisión. No se usa
  nada de ninguna de las dos. La medición del release corre después del veredicto de la revisión.

## 0.1.21 (2026-12-17)

La 0.1.21 trata de proyectos de varios crates que dependen unos de otros. Antes de cambiar nada se
puso una matriz de 37 proyectos así junto a `cargo run`: ninguno respondió con otro valor, dos
respondieron 500 donde `cargo run` funciona, y el lockfile difería del de `cargo run` en dos formas.
Eso está corregido, y la matriz forma ahora parte de las pruebas. Dos pruebas que fallaron una vez
cada una bajo la carga de otros durante el trabajo en la 0.1.20 ya no dependen del tiempo. La 0.1.21
se desarrolla y se prueba en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.20.

### Crates que dependen unos de otros

- **Una biblioteca local nombrada solo para otro objetivo ya no detiene el proyecto.** Una
  biblioteca bajo `[target.'cfg(windows)'.dependencies]`, o bajo `cfg(target_os = "macos")` en
  Linux, no se compila, y `cargo run` funciona. La 0.1.19 y la 0.1.20 respondían 500, «no matching
  package named ... found» (mostrado con ambas tal como se instalan; las versiones anteriores no se
  ejecutaron de nuevo): la copia del proyecto sobre la que trabaja cargo no contenía el manifiesto
  de esa biblioteca. La copia contiene ahora el manifiesto de cada dependencia de ruta que nombran
  los manifiestos, también de una que no se compila, y de las bibliotecas que esa biblioteca nombra
  a su vez. Pasa antes de cargo las mismas comprobaciones que una biblioteca que se compila: una
  ruta que sale de la carpeta servida y un manifiesto que no es un archivo regular se rechazan
  con 501. Un cambio de su manifiesto se sigue como el de cualquier otro. Mientras la interfaz
  está activa, una biblioteca así bajo un nombre que empieza por punto se rechaza como una que se
  compila; el primer candidato respondía 200 allí, y lo encontró la revisión independiente.
- **Una biblioteca nombrada con una ruta absoluta en un manifiesto y con una relativa en otro se
  rechaza con 501 y el motivo.** Sin la interfaz, la 0.1.19 y la 0.1.20 respondían 500 con el
  «package collision in the lockfile» de cargo: la ruta absoluta lleva a cargo a la carpeta servida
  y la relativa a su copia, y cargo toma las dos por paquetes distintos. `cargo run` ejecuta un
  proyecto así; aquí tiene que nombrar la biblioteca con una ruta relativa en ambos manifiestos. Con
  la interfaz activa, una ruta absoluta sigue rechazada como antes.
- **Lo que según la matriz responde como `cargo run`,** cada caso con y sin la interfaz, en un
  primer y en un segundo arranque, en dos peticiones seguidas y tras cambios de los archivos sin
  reiniciar: una biblioteca que comparten otras dos, con un solo `static`, una cadena de tres, una
  biblioteca renombrada con `package`, dos versiones de una biblioteca y de un crate, un nombre para
  dos bibliotecas distintas en dos crates, features unidas entre varios usuarios, una biblioteca
  opcional con su feature activa e inactiva, features por defecto desactivadas, un crate con un
  crate propio, un tipo de un crate que cruza una biblioteca y la página, una dependencia dev y una
  build de una biblioteca, un ciclo a través de una dependencia dev, `[lints]` que valen solo para
  su propio paquete, `--cfg` del entorno y de una configuración en la página, una biblioteca y un
  crate, un lint denegado que se limita para un crate, un perfil para un paquete y para `"*"`,
  destructores de dos bibliotecas que escriben en un `static` de una tercera, un trait de una
  tercera biblioteca usado de forma genérica, mediante `dyn` y por su `TypeId`, un tipo cuyo layout
  cambia en la hoja y vuelve, módulos del mismo nombre en dos bibliotecas, un nombre de crate y una
  ruta de fuente que difieren del paquete, una biblioteca dentro de la carpeta de otra, y un cambio
  de la versión y de la edición de la hoja.

### El lockfile

- **Un lockfile pierde lo que `cargo run` saca de él.** Cuando una biblioteca deja de usar otra,
  `cargo run` escribe el lockfile sin esa arista y sin el paquete que ya nadie necesita. La 0.1.19 y
  la 0.1.20 dejaban ese lockfile como estaba, porque cargo lo acepta con `--locked`; cada respuesta
  era correcta, el archivo no era el de `cargo run`. Ahora un lockfile que nombra un paquete local
  que el plan de cargo no contiene se entrega a cargo en la copia, y se escribe de nuevo cuando
  cargo lo cambia allí, y solo entonces: un lockfile con un paquete para otro objetivo no se toca,
  ni sus bytes ni su hora.
- **Un lockfile que cargo escribe antes de fallar se escribe también aquí.** Para un proyecto que
  cargo rechaza después de resolver las dependencias, como un paquete bajo dos nombres, `cargo run`
  deja un lockfile nuevo y falla. La 0.1.19 y la 0.1.20 fallaban como cargo y no escribían ninguno.
- **Un lockfile que tendría que cambiar y no puede escribirse** responde 500 con el motivo, como
  falla `cargo run` en él, también cuando solo nombra un paquete de más.

### Pruebas que esperaban lo equivocado

- **Las pruebas leen el registro del servidor solo cuando contiene la línea de cada respuesta que
  han leído.** Un hilo de las pruebas guarda el registro; una prueba podía mirarlo antes de que ese
  hilo tuviera las líneas que el servidor escribió antes de la respuesta. Con ese hilo frenado 5 ms
  por línea, la forma antigua falló en tres de tres pasadas de la suite y la nueva pasó tres de
  tres.
- **La prueba del cargo que un estado más nuevo termina espera la llamada que se queda colgada.**
  Tomaba una llamada corta de cargo por la que espera y contaba otra vez entre dos llamadas. Bajo
  400 bucles de cálculo la prueba antigua falló en 5 de 10 pasadas junto a la nueva, que no falló en
  ninguna; dos servidores construidos mal a propósito ponen en rojo la prueba nueva.

### Todavía no admitido en la 0.1.21

- Un workspace con miembros, dependencias con un script de compilación o una macro procedimental,
  `links`.
- Una biblioteca local nombrada a la vez con una ruta absoluta y con una relativa, y una ruta
  absoluta mientras la interfaz está activa.
- Un flag para el compilador fuera de los diez de la 0.1.20, `profile.rustflags`, `panic = "abort"`.
- Mientras la interfaz está activa, un rechazo por un script de compilación no nombra ningún paquete
  de una biblioteca local, como desde la 0.1.18; sin ella la respuesta nombra el paquete, también en
  la hoja de una cadena.

### Pruebas

- La suite tiene 315 pruebas donde la 0.1.20 tenía 270: 309 corren en `quick`, y seis se ignoran
  allí, que son el benchmark, la prueba de resistencia y las cuatro del arranque en frío. 40 de las
  nuevas son la matriz, cada una junto a `cargo run` de un gemelo de su proyecto; tres más fijan el
  lockfile que se deja como está, el que no puede escribirse y las comprobaciones de una biblioteca
  que no se compila. En la máquina tranquila `quick` tarda unos 23 segundos más por ellas. Otra
  prueba fija que el script de compilación de una biblioteca que no se compila no corre en ningún
  sitio.
- Nueve mutaciones, cada una compilada y ejecutada contra sus pruebas
  (`research/2026-12-17-0.1.21/mutations.txt`): ocho pusieron en rojo sus pruebas. La novena,
  preguntar a cargo también por un crate de un registro que el plan no contiene, no cambia ninguna
  respuesta ni ningún archivo, solo el tiempo de un arranque, y la muestra la medición.

### Medido

Medido contra la 0.1.20 tal como se instala desde crates.io, con ambos programas por turnos, en un
AMD Ryzen 9 3950X mientras un proceso de otro usuario ocupaba un procesador; las tablas están en
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Un proyecto de varios crates arranca y responde como con la 0.1.20.** Una página con cinco
  bibliotecas locales en cadena, medianas de 20 rondas: un arranque 310.19 ms frente a 310.08 ms,
  una petición sin cambios 0.61 ms frente a 0.61 ms. La primera petición tras un cambio en la hoja
  tuvo en tres pasadas una mediana de 41.88 a 45.29 ms frente a 42.03 a 45.05 ms.
- **Un lockfile que nombra un crate para otro objetivo ya no cuesta nada más:** un arranque 316.98
  ms frente a 317.98 ms. Una forma anterior de la corrección tardaba allí 344.11 ms frente a 317.11
  ms.
- **El proyecto del primer crate, tres ejecuciones cada uno:** un arranque posterior 117.75 a 127.34
  ms frente a 115.45 a 124.78 ms, la primera petición tras un cambio de `Cargo.toml` 115.17 a 115.94
  ms frente a 114.77 a 115.42 ms. El primer arranque con una carpeta de caché y un cargo home que no
  contienen nada del proyecto: 372.03 ms frente a 384.66 ms, medianas de 10 arranques.
- **Las páginas responden como en la 0.1.20:** una petición sin cambios 0.172 a 0.193 ms frente a
  0.162 a 0.189 ms, la primera petición tras un cambio de una página de 196 líneas 36.72 a 37.00 ms
  frente a 36.14 a 40.52 ms. Una petición detenida por el límite de pasos tardó en torno a un uno
  por ciento más, 525.09 a 529.08 ms frente a 519.88 a 522.57 ms; medido de nuevo con cuatro
  programas por turnos, una compilación de la 0.1.20 en el checkout es tan lenta como la 0.1.21, y
  solo el programa que compila `cargo install` es más rápido: el mismo código fuente, otro programa.
  Qué propiedad de esa compilación es no se determinó.
- **El programa es un 0.5 por ciento mayor:** 2,407,392 bytes frente a 2,395,616 de la compilación
- **En un Mac vale lo mismo,** medido por el agente «Rusterpret Debugger» en un Apple M5 Max con
  batería, 20 pares por turnos sobre `0b3970f`: un arranque de la página con cinco bibliotecas
  locales hasta la primera respuesta 1068.28 ms frente a 1068.33 ms con la 0.1.20, la primera
  petición tras un cambio en la hoja 20.21 ms frente a 20.71 ms.
  de la 0.1.20.

### Verificación de la 0.1.21

`testctl.py full` pasó sobre `8f303d8`, en una copia aislada, con el cliente de referencia.
Ejecutado, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado,
las 309 pruebas con 6 ignoradas, la página del playground, la comprobación con el SDK de TypeScript
1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que se omiten dos
como antes, la pasada aleatoria profunda con la semilla 1797527510 durante 20.000 rondas, 181 s de
fuzzing para cada uno de los cuatro objetivos, sin hallar nada en el presupuesto en ninguno, el
arranque en frío con 4 pruebas en 538 s y el paquete. Tomado de una pasada anterior: nada. Omitido:
Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación
configurada. El arranque en frío pasó además solo sobre `a7db76f`, `7545975`, `1af4d44`, `52dc7f1`,
`bbd8b4e` y `8f303d8`, antes de cada push que tocaba el camino hacia cargo. Los comandos del README
corrieron sobre la compilación de release de `8f303d8`.

Después de esa pasada solo cambiaron documentos; `quick` pasó sobre el estado final con 309 pruebas.

Un agente del equipo que no escribió el código comprobó el candidato `32dc70b` junto a `cargo run`:
20 formas de una biblioteca que no se compila, entre ellas una con script de compilación, `links`,
una macro procedimental, `[patch]`, `[replace]`, una tabla de workspace, `[lints]` y un manifiesto
de 17 MiB, 24 variantes de un lockfile, un lockfile que es un enlace, un enlace duro o una carpeta,
y un manifiesto que cambia mientras se lee, con 25 peticiones por vía. No encontró ningún valor
equivocado sin una palabra, ningún programa nativo ni nada escrito fuera. Encontró que una
biblioteca para otro objetivo bajo un nombre con punto no se rechazaba detrás de la interfaz, lo
cual está corregido, y cinco mutaciones que ninguna prueba ponía en rojo. Una de ellas está en rojo
desde entonces (una entrada de un lockfile que no puede leerse). Cuatro no las fija ninguna prueba:
el plan se consulta por nombre y versión, donde cargo rechaza el caso por sí mismo; las palabras de
un fallo después de que cargo escribiera un lockfile; la lectura del manifiesto de una biblioteca
que no se compila a través del archivo ligado, un segundo muro que solo cuenta en una carrera; y un
fallo de cargo que deja el lockfile como estaba. La revisión no comprobó un lockfile de versión 1.
Las dos correcciones hechas después, ambas para el nombre con punto, no las volvió a comprobar ese
agente; la primera la leyó el coordinador.

En un Mac con Apple Silicon, el agente «Rusterpret Debugger» corrió el estado `0b3970f` sin nombrar
un objetivo: de sus 312 pruebas 259 pasaron, ninguna falló, 3 se ignoraron y 50 se omitieron por las
reglas de la máquina de la comprobación (`research/2026-12-17-0.1.21/mac-0b3970f/`). Un proyecto con
una biblioteca para Windows y otro con una para Linux respondieron como `cargo run` en tres estados
del lockfile cada uno, con el lockfile de cargo byte por byte, y el caso de la matriz con una
biblioteca para macOS respondió con esa biblioteca, con y sin la interfaz. A ese estado le faltaban
tres pruebas de la matriz por un error descrito abajo, y el cambio posterior, el nombre con punto
rechazado antes de leer su manifiesto, no ha corrido en un Mac; la etiqueta tampoco.

Añadido después de la publicación, el 2026-12-17: la comprobación de un nombre con punto pasó a
hacerse antes de la lectura del manifiesto después del veredicto de la revisión independiente y
después de la pasada en el Mac, así que en la etiqueta nadie más que el desarrollador había leído
esas líneas. El revisor comprobó entonces la propia etiqueta `c7f0f75` y no halló nada
(`research/2026-12-17-0.1.21-review/delta-v0.1.21.txt` en la rama `review-0.1.21`, `80940a0`): 15
formas de una biblioteca bajo un nombre que empieza por un punto, cada una sin y con `--api`, junto
a `cargo run`; la mutación que quita la comprobación de `Crates::traced` pone una prueba en rojo;
una tubería con nombre como `.w/Cargo.toml` se responde con 501 en 42 ms; y una carpeta `.w` que
falta y una que está dan el mismo 501. El código escrito después del veredicto recibe desde ahora
una ronda delta antes de la etiqueta (`CONTRIBUTING.md`, procedimiento de release).

Añadido después de la publicación, el 2026-12-17: el agente «Rusterpret Debugger» comprobó la
versión publicada en el Mac (macOS 27.3, Apple M5 Max; `research/2026-12-17-0.1.21/mac-v0.1.21/`).
El paquete de crates.io, instalado con `--locked`, nombra el commit de la etiqueta, `c7f0f75`. Una
página cambió bajo un mismo proceso del servidor y respondió 200 antes y después. La suite de la
etiqueta, ejecutada sin nombrar un objetivo: de 315 pruebas 262 pasaron, ninguna falló, 3 se
ignoraron y 50 se omitieron, las mismas 50 que sobre `0b3970f`; las tres pruebas que le faltaban a
aquel estado pasaron. Una biblioteca nombrada solo para Windows respondió como `cargo run`, con el
mismo lockfile byte por byte. Una biblioteca bajo `.w`, nombrada solo para Windows y compilada,
respondió como `cargo run` sin la interfaz y 501 con el motivo del nombre con punto con `--api`. Con
ello el cambio posterior a `0b3970f` y la etiqueta han corrido en un Mac.

### Publicación de la 0.1.21

Publicado el 2026-12-17: el commit `c7f0f75` con la etiqueta `v0.1.21` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.21 en crates.io. Todo se subió y se publicó desde la máquina Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-17-0.1.21/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.21 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 14.9 segundos, la compilación 14.1 segundos, con una carga de 4.2 al empezar. El primer arranque del comando instalado tardó 15.0 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,407,208 bytes, 184 menos que la compilación en el checkout. No se investigó.
- Lo nuevo de esta versión, con el comando instalado, sobre proyectos preparados para ello, cada uno junto a `cargo run` en un gemelo. Un proyecto con una biblioteca nombrada solo bajo `[target.'cfg(windows)'.dependencies]` y sin lockfile respondió 200 con `1`, como imprimió `cargo run`, y su lockfile era byte por byte el que escribió `cargo run`, con el paquete para Windows dentro; un segundo arranque dejó ese archivo como estaba, el mismo archivo con la misma hora. Con la biblioteca bajo `.w` el proyecto respondió 200 sin la interfaz y 501 con `--api`. Un proyecto en el que una biblioteca usa otra respondió `11`; cuando la biblioteca dejó de usarla, el mismo servidor respondió `1`, y el lockfile ya no nombraba el paquete y era byte por byte el de cargo. Una biblioteca nombrada con una ruta absoluta en la página y con una relativa en una biblioteca respondió 501, donde `cargo run` imprimió `1`. Tras el fin de los servidores no quedó ningún proceso de cargo.
- Una actualización: la misma línea, ejecutada para una copia de un directorio en el que se había instalado `rusterpret` 0.1.20 desde crates.io, lo sustituyó por la 0.1.21 en 14.2 segundos, la compilación 13.6 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 15.2 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.20 quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,407,208 bytes, tantos como el instalado en un directorio vacío.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup, luego la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y luego `rusterpret` 0.1.21. 36.8 segundos en total, 14.0 segundos de compilación. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 18.4 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,411,528 bytes, 4,320 más que el instalado en un directorio vacío; tampoco se investigó.
- Un clon nuevo del repositorio, en `c7f0f75` con la etiqueta `v0.1.21`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 309 superadas y 6 ignoradas, en 131.1 segundos. Se ejecutó una vez.
- El README que crates.io muestra para la 0.1.21 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. El MCP Registry lista la 0.1.16: de la 0.1.17 a la 0.1.21 no están registradas allí.
- Añadido el 2026-12-19: desde el 2026-12-19, 05:04 UTC, el MCP Registry lista `io.github.LEVOGNE/rusterpret` 0.1.21 como la versión más nueva, activa, con los tres argumentos `mcp`, la carpeta y `--port`. El coordinador la registró con `mcp-publisher` 1.8.33 a partir del `server.json` de la etiqueta `v0.1.21`, tras iniciar sesión con un código de dispositivo que confirmó el propietario. La 0.1.16 sigue allí como versión anterior; de la 0.1.17 a la 0.1.20 nunca se registraron.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.21 y lo que enseñaron

- **El precio de una corrección estuvo a punto de anotarse como su precio.** La primera forma de la
  corrección del lockfile preguntaba a cargo una vez más por cada lockfile que nombra un paquete que
  el plan no contiene, también un crate para otro objetivo, como tienen muchos proyectos. Un
  arranque sobre un proyecto así tardaba 344.11 ms frente a 317.11 ms con la 0.1.20. Se vio solo
  porque la medición tenía un segundo proyecto junto al habitual. Desde entonces solo se pregunta a
  cargo por un paquete local.
- **Se escribió una comprobación que ninguna prueba podía mostrar.** La segunda forma miraba cada
  arista del lockfile. Dos mutaciones de ella quedaron en verde, también contra dos pruebas escritas
  para ellas: cargo rechaza por sí mismo un lockfile así con `--locked`, y el camino de un lockfile
  que no encaja se hace cargo. La comprobación volvió a salir. Una rama nueva se muta antes de
  quedarse.
- **Una medición empezó sobre un programa que se llamaba a sí mismo con el número antiguo.** Los
  archivos de versión iban a cambiar con los documentos, después de la medición. Una pasada se
  desechó y otra se detuvo a los pocos minutos. Los archivos de versión cambian antes de medir nada.
- **Se añadió una prueba en un árbol de trabajo mientras allí trabajaba una pasada del arranque en
  frío.** La pasada usó el programa que había cargado, y `src/` no cambió, así que cuenta para el
  push ante el que estaba y para nada más; el arranque en frío corrió de nuevo en `full`. También se
  desechó una vez una comparación de una prueba antigua y una nueva bajo carga: el árbol de trabajo
  de la prueba antigua preparó su biblioteca estándar durante las rondas y corrió cuando la carga ya
  había terminado.
- **Desde la 0.1.19 tres pruebas habrían pasado en un Mac sin comprobar su parte de procesos.**
  Buscan los procesos que deja un servidor a través de `/proc`, no encontraron ninguno donde no hay
  `/proc`, y lo tomaron por «no queda ninguno». Ninguna ejecución publicada en un Mac las contó como
  superadas, porque el agente que comprueba las había omitido por otro motivo; un desarrollador que
  las ejecutara en un Mac habría visto verde sin prueba. Lo encontró ese agente al leer sus
  exclusiones contra las pruebas. Ahora una comprobación así falla en voz alta donde no puede mirar,
  y una parte de una prueba que no corre en una plataforma lo dice.
- **Una edición de las pruebas recortó tres pruebas, y una pasada completa pasó sin ellas.** La
  prueba de las comprobaciones se sustituyó entre dos nombres del archivo, y tres pruebas de la
  matriz estaban entre ellos. `full` pasó con 306 pruebas donde se esperaban 309, y la ejecución en
  un Mac corrió ese estado. Se vio al leer el número del informe contra el esperado. Las tres han
  vuelto, y los nombres de las pruebas de cada estado anterior se pusieron junto a los del final: no
  falta ninguno. Un número esperado se anota antes de la pasada, no se lee de ella.

## 0.1.20 (2026-12-17)

La 0.1.20 toma los ajustes de una página y de cada biblioteca local de las llamadas al compilador
que hace el propio cargo. Rusterpret está en cada una de esas llamadas como `RUSTC_WRAPPER`,
registra lo que cargo da a las unidades del proyecto, y el análisis compila la página y las
bibliotecas exactamente con eso. Con ello terminan tres rechazos de la 0.1.18 allí donde una prueba
muestra el resultado de `cargo run`: los flags para el compilador, `[lints]` y el entorno que cargo
da a un paquete. Lo que no está mostrado sigue rechazado con su nombre. El borrador se escribió para
la 0.1.18 y pasó aquí con el plan del propietario del 2026-12-15. La 0.1.20 se desarrolla y se
prueba en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.19.

### Las llamadas de cargo al compilador pasan por Rusterpret

- **Qué hace el wrapper.** Para cada llamada al compilador cargo inicia Rusterpret, que lee los
  argumentos antes de que el compilador se ejecute. Una llamada para una unidad del proyecto, el
  paquete de la página o una biblioteca local, se registra con sus argumentos y su entorno y recibe
  después una fuente vacía, de modo que cargo obtiene los metadatos que espera y no compila código
  del proyecto; el proceso de análisis compila la página y las bibliotecas a partir del registro.
  Una llamada para una crate de crates.io ejecuta el compilador como antes, solo para metadatos.
- **Qué rechaza el wrapper, antes de que arranque el compilador:** todo ajuste fuera de dos listas,
  una macro procedural, una llamada que produce más que metadatos (un programa, un script de
  compilación, cualquier cosa que se enlace) y una llamada con otra cosa que un único archivo
  fuente. La primera lista contiene lo que el análisis toma: la edición, el nombre y el tipo de la
  crate, `--cfg`, `--check-cfg`, los niveles de lint, `--cap-lints`, `--extern`, `-L`, `-O` y `-C`
  con `overflow-checks`, `debug-assertions`, `panic` y `opt-level`. La segunda contiene lo que no
  tiene efecto en el análisis, entre ello los ajustes que cargo pasa por sí mismo, como `-C
  debuginfo`, `-C metadata`, `-C incremental` y `-C codegen-units`. Las dos listas están en
  `CONTRIBUTING.md`.
- **Los dos ajustes propios de Rusterpret** para el compilador, `-Zalways-encode-mir` y su
  biblioteca estándar preparada, se añaden en el wrapper a las llamadas para el destino. Hasta la
  0.1.19 iban por `CARGO_ENCODED_RUSTFLAGS`, que ocupaba el lugar de todo flag del proyecto.
- **Una biblioteca nombrada con una ruta absoluta,** que se ejecuta desde la 0.1.18 mientras la
  interfaz está apagada, es conocida por el wrapper por su carpeta real.

### Flags para el compilador

- **Diez flags se toman como los toma `cargo run`:** `--cfg`, `--check-cfg`, `-A`, `-W`, `-D`, `-F`,
  `--force-warn`, `--cap-lints`, `-C overflow-checks` y `-C debug-assertions`. Se toman de
  `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` y
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` en el entorno del servidor, y de `build.rustflags`,
  `target.<triple>.rustflags` y `target.<cfg>.rustflags` en una configuración de cargo. Las pruebas
  comparan la página y una biblioteca local con `cargo run` para cada fuente, y cada flag con él y
  sin él. Un cambio de los flags en una configuración se ve en la petición siguiente, sin reinicio.
- **Todo otro flag sigue rechazado con 501,** con su fuente y su nombre, antes de que cargo arranque
  un compilador con él: entre ellos `-C target-cpu`, `-C link-arg`, `-C linker`, `-C panic`, `-C
  opt-level`, `-C codegen-units`, todo `-Z`, `--emit` y `-g`. Afectan al código nativo o a
  programas, y ninguna prueba muestra su efecto en el intérprete. `build.target` para otra máquina y
  `profile.rustflags` siguen rechazados como antes. Cuando Rusterpret prepara para otro destino que
  esta máquina, también se rechaza todo flag de un destino, porque `cargo run` elige esos flags por
  esta máquina; `testctl.py full` encontró una página que respondía 200 con `1` donde `cargo run`
  imprime `110`.
- **Mientras la interfaz para programas está encendida, los flags del entorno del servidor siguen
  rechazados.** cargo se ejecuta allí sin el entorno del servidor, así que un flag así no se
  aplicaría. Una prueba lo encontró durante el desarrollo: la página respondió 200 con `1` donde
  `cargo run` imprime `110`. Los flags de una configuración de cargo se toman también allí.

### `[lints]`

Los niveles de `[lints]` en el `Cargo.toml` del proyecto y de una biblioteca local se aplican como
los aplica `cargo run`: cargo los da a la unidad del paquete, y el análisis los toma de la llamada
registrada. Las pruebas comparan cinco formas de la tabla, entre ellas un nivel con prioridad y una
tabla para clippy, en ambos manifiestos, con y sin la interfaz. `[lints]` de un workspace sigue
rechazado con el propio workspace.

### El entorno que cargo da a un paquete

- **`env!` y `option_env!` responden como de forma nativa** para las variables que cargo fija para
  un paquete, como `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` y `CARGO_PRIMARY_PACKAGE`, en una página y
  en una biblioteca local, con y sin la interfaz. Hasta la 0.1.19 una pregunta así se respondía con
  501.
- **`CARGO_MANIFEST_DIR` es la carpeta servida,** no la copia sobre la que trabaja cargo.
- **Un nombre de `[env]` de una configuración de cargo** llega al código sin la interfaz, como de
  forma nativa. Mientras la interfaz está encendida, una configuración de cargo que fija `[env]`
  rechaza el proyecto con 501, pregunte la página por lo que pregunte, y la respuesta no nombra
  ningún nombre, ningún valor ni ningún archivo. De la 0.1.17 a la 0.1.19 el nombre faltaba allí y
  la página respondía 200 con `None` donde `cargo run` da el valor: un valor equivocado sin una
  palabra, que la prueba de la 0.1.19 fijaba como intencionado.
- **Detrás de la interfaz un proyecto se compila y se ejecuta en un entorno vacío,** y la medida
  allí es `cargo run` en un entorno vacío, no en el del servidor. Una página o una biblioteca que
  pregunta con `env!` u `option_env!` por otra variable del entorno del servidor, como `HOME`, o por
  un nombre como `CARGO_FEATURE_<NAME>`, `CARGO_CFG_<NAME>` o `CARGO_BIN_NAME` que cargo no fija
  para esta unidad, no encuentra nada, tenga el servidor la variable o no. Un 501 ante una pregunta
  así diría a un programa que escribe páginas qué nombres ha fijado el operador, también nombres de
  credenciales. Una prueba pregunta a dos servidores, uno con los nombres y otro sin ellos, y recibe
  los mismos bytes.
- **Una biblioteca que pregunta por una variable que su paquete fija de otro modo que el de la
  página** recibe el valor que cargo le da; se compila en un proceso propio.
- **Rechazada con 501 y el nombre:** una pregunta por una variable que cargo y la toolchain fijan
  para la propia compilación, que son `PATH`, `LD_LIBRARY_PATH`, las dos de `DYLD`,
  `CARGO_MAKEFLAGS`, `MAKEFLAGS`, `MFLAGS` y `CARGO_TARGET_DIR`.

### Seguridad

- **Un flag del entorno no llega a ningún compilador antes de ser rechazado.** Desde el wrapper,
  `RUSTFLAGS` se queda en el entorno de cargo, de donde la 0.1.19 lo quitaba. Una prueba pone en
  cada una de las cuatro variables un flag que el compilador no conoce y obtiene el rechazo con el
  nombre de la variable; sin el rechazo, `cargo metadata` arranca el compilador con el flag y la
  prueba falla. Un flag que la primera comprobación dejara pasar se encontraría aún con el wrapper,
  que lo rechaza antes de que arranque el compilador.
- **La biblioteca estándar se prepara como en la 0.1.19:** su cargo se ejecuta con el entorno
  vaciado y los wrappers vaciados, y el caso `environment` del área `cold-start` fija ahora también
  `RUSTFLAGS`.
- **Cada comprobación anterior a cargo está donde estaba:** lo que hay en el lugar de un archivo de
  cargo, `include`, `paths`, `[patch]`, `[replace]`, el tamaño, el guardián y el límite.

### Correcciones

- **Un workspace por encima de la caché cuyos miembros cargo no puede cargar** se rechaza con el
  mensaje del caso de la caché y el consejo de fijar `RUSTERPRET_CACHE`. La 0.1.19 nombraba un
  miembro fuera de la carpeta servida, que el proyecto no tiene. Lo encontró la revisión
  independiente de la 0.1.19.
- **`cargo test` no necesita `RUSTERPRET_TARGET` en un Mac.** Tres pruebas tomaban el lado nativo de
  Linux cuando no se nombraba destino; ahora toman el destino del host, como el servidor, y la
  prueba del límite de tamaño lee la memoria de `/proc` solo en Linux.

- **Detrás de la interfaz se rechaza una variable que cargo fija para el compilador cuando una
  página pregunta por ella.** En el primer candidato `option_env!("CARGO")` respondía allí 200 con
  `None`, donde `cargo run` da la ruta de cargo. La respuesta es ahora 501 con el nombre. Lo
  encontró la revisión independiente.
- **Detrás de la interfaz un ajuste de cargo en el entorno del servidor rechaza el proyecto. Están
  afectadas de la 0.1.15 a la 0.1.19.** cargo se ejecuta allí sin el entorno del servidor, así que
  `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false` se perdía sin una palabra: la 0.1.19 publicada responde
  200 con `true` donde `cargo run` imprime `false`. Toda variable fijada, también vacía, cuyo nombre
  empieza por `CARGO_` recibe ahora 501, salvo los nombres que cargo fija por sí mismo y
  `CARGO_HOME`; y junto a ellas `RUSTFLAGS` y `RUSTC_BOOTSTRAP`. La respuesta da el tipo y no el
  nombre, que el servidor escribe en su propia salida. Sin la interfaz esas variables llegan a cargo
  como antes. Lo encontró la revisión independiente.
- **De un ajuste del compilador dado dos veces vale el último,** como para `cargo run`, con una
  prueba desde la revisión; y `-C overflow_checks` con guion bajo se toma como lo toma el
  compilador.

### Aún no admitido en la 0.1.20

- Un flag para el compilador fuera de los diez, de cualquier fuente, y todo flag en el entorno del
  servidor mientras la interfaz está encendida.
- `profile.rustflags`, `[lints]` de un workspace, `panic = "abort"` y un `build.target` para otra
  máquina.
- Dependencias con un script de compilación o una macro procedural, y un workspace con miembros.
- `--cfg` se da a la página, a las bibliotecas y a las crates de crates.io, como de forma nativa; un
  nombre que lea la biblioteca estándar solo actuaría de forma nativa con una biblioteca estándar
  compilada para él, y eso no se examinó.
- Una pregunta con `env!` u `option_env!` por la ruta de las bibliotecas (`LD_LIBRARY_PATH`, en
  macOS `DYLD_FALLBACK_LIBRARY_PATH`) o por `CARGO_MAKEFLAGS` responde 501 también sin la interfaz,
  donde `cargo run` da un valor: ese valor nombra la carpeta de cargo del proyecto real, y
  Rusterpret prepara en una copia, así que un 200 llevaría otra ruta sin una palabra.
- Mientras la interfaz está activa, una variable del entorno del servidor no llega a ninguna página
  ni biblioteca: `option_env!` da `None` donde `cargo run` en ese entorno da el valor. La diferencia
  se mantiene a propósito: la respuesta no debe depender de lo que el operador ha fijado.

### Pruebas

- La suite tiene 270 pruebas donde la 0.1.19 tenía 259: 264 corren en `quick`, y seis se ignoran
  allí, que son el benchmark, la prueba de resistencia y las cuatro del arranque en frío. Los
  rechazos de flags y de `[lints]` pasaron a ser comparaciones con `cargo run`, las preguntas por el
  entorno responden como de forma nativa, y pruebas nuevas fijan los rechazos detrás de la interfaz,
  los wrappers de rustc, la caché de cargo y el entorno vacío.
- Diecisiete mutaciones, cada una compilada y ejecutada contra su prueba
  (`research/2026-12-17-0.1.20/mutations.txt`): catorce sobre el código terminado pusieron en rojo
  sus pruebas, y otras tres se vieron en rojo antes de la corrección que lleva su commit.

### Medido

La 0.1.20 contra la 0.1.19 tal como se instala desde crates.io, por turnos; las tablas están en
[`BENCHMARKS.md`](BENCHMARKS.md).

- **Un proyecto con un `Cargo.toml` prepara sus dependencias en alrededor de un tercio del tiempo.**
  Un arranque posterior tarda 115 a 118 ms junto a 310 a 315 ms con la 0.1.19, el primer arranque
  358 a 375 ms junto a 473 a 513 ms, y la primera petición tras un cambio de `Cargo.toml` 113 a 114
  ms junto a 298 a 299 ms, ambos programas por turnos. El camino hasta ahí: el primer candidato de
  la 0.1.20 era unos 190 ms más lento que la 0.1.19, porque cada llamada al compilador que hace
  cargo arranca primero Rusterpret, 16,3 ms en lugar de 9,3 ms para `rustc -vV`, y cargo hacía unas
  27 de esas llamadas para una preparación. Las hacía porque Rusterpret ponía
  `RUSTC_WORKSPACE_WRAPPER` a un valor vacío desde la 0.1.15, lo que apaga la caché de cargo con lo
  que le dice el compilador, sin intención. La 0.1.20 vacía la variable solo donde una configuración
  o el entorno nombran un wrapper así, y en ningún caso se ejecuta un wrapper.
- **Las páginas no cambiaron** más allá de lo que difieren las ejecuciones de un mismo programa: una
  petición sin cambios 0,155 a 0,207 ms junto a 0,168 a 0,204 ms con la 0.1.19, la primera petición
  tras editar una página de 196 líneas 36,6 a 40,0 ms junto a 36,4 a 37,5 ms. En un proyecto, una
  petición sin cambios tarda 0,41 a 0,50 ms junto a 0,42 a 0,44 ms, y la primera petición tras un
  cambio de la página 6,8 a 7,2 ms junto a 7,3 a 7,3 ms.
- **El primer arranque tras la actualización prepara de nuevo la biblioteca estándar,** como tras
  cada actualización: 15,11 s junto a 14,83 s de la 0.1.19, un arranque de cada una.
- **El programa es un 4,5 por ciento mayor:** 2.395.616 bytes junto a 2.291.880.
- **En un Mac ocurre lo mismo,** medido por el agente «Rusterpret Debugger» en un Apple M5 Max con
  batería, medianas de 20 ejecuciones por turnos: un arranque posterior 153 ms junto a 453 ms con la
  0.1.19, la primera petición tras un cambio de `Cargo.toml` 114 ms junto a 295 ms. El primer
  candidato era allí de 360 a 370 ms más lento que la 0.1.19.

### Verificación de la 0.1.20

`testctl.py full` pasó sobre `d66810a`, en una copia aislada, con el cliente de referencia.
Ejecutado, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del invitado,
las 264 pruebas con 6 ignoradas, la página del playground, la comprobación con el SDK de TypeScript
1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que se omiten dos
como antes, la pasada aleatoria profunda con la semilla 1797499484 durante 20.000 rondas, 181 s de
fuzzing para cada uno de los cuatro objetivos, sin hallar nada en el presupuesto en ninguno, el
arranque en frío con 4 pruebas en 552 s y el paquete. Tomado de una pasada anterior: nada. Omitido:
Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna planificación
configurada. Tres pasadas anteriores se guardan al lado en `research/2026-12-17-0.1.20/full/`: la de
`41f3794` falló en las pruebas con la biblioteca estándar de macOS, con el error de los flags de un
objetivo descrito arriba, la de `4ba1b91` pasó, y la de `cf2e7b1` pasó dieciséis áreas y falló en el
arranque en frío, en la prueba del límite que describen los errores de abajo; el programa es el
mismo en `cf2e7b1` y en `d66810a`, solo difieren pruebas y documentos. Por el camino `quick` falló
dos veces con una prueba cada vez, una por la lectura del registro descrita abajo y otra bajo la
compilación de otro agente, y pasó en la máquina tranquila. Los comandos del README corrieron sobre
la compilación de release de `d66810a`.

Un agente del equipo que no escribió el código comprobó el candidato `ac2c7d2` contra `cargo run` de
los mismos proyectos, con 114 comparaciones, diez llamadas al wrapper a mano y tres mutaciones.
Encontró los dos valores equivocados sin una palabra detrás de la interfaz que describe
«Correcciones», y una mutación que ninguna prueba ponía en rojo. Tras las correcciones comprobó
`a379021`, cuyo código es el publicado: 171 comparaciones en 11 sondas, cada una con un primer y un
segundo arranque del servidor, el segundo con la caché de cargo llena. Los dos hallazgos están
cerrados, el nombre de una variable rechazada no aparece en ninguna respuesta, cabecera, operación
de la interfaz ni descripción para MCP, ningún wrapper de rustc corrió en ocho casos, y cuatro
mutaciones se pusieron en rojo. Su punto sobre las variables del entorno del servidor llevó a la
regla del entorno vacío y a su prueba. La revisión no comprobó: un wrapper de workspace de una
configuración en `CARGO_HOME` y el arranque en frío y en caliente por separado, que fijan las
pruebas de esta versión, un objetivo ajeno, macOS y la medición. Las carreras, un registro ausente
del wrapper y `--cfg` sobre la biblioteca estándar los leyó y no los ejecutó. Un `.rustc_info.json`
falsificado no cambió ninguna respuesta en sus cuatro casos; el efecto solo lo muestra la única
pasada del desarrollo, de 0 a 100.

En un Mac con Apple Silicon, el agente «Rusterpret Debugger» corrió las pruebas sobre `a379021` sin
nombrar un objetivo: 231 pasaron, ninguna falló, 4 ignoradas y 34 omitidas por las reglas de la
máquina de la comprobación, ninguna por una propiedad de macOS
(`research/2026-12-17-0.1.20/mac-a379021/`). La prueba añadida y las dos cambiadas después de ese
estado no han corrido en un Mac.

### Publicación de la 0.1.20

Publicado el 2026-12-17: el commit `b128700` con la etiqueta `v0.1.20` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y el crate `rusterpret` 0.1.20 en crates.io. Todo se subió y se publicó desde la máquina Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-17-0.1.20/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.20 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 15.9 segundos, la compilación 13.9 segundos, con una carga de 2.8 al empezar. El primer arranque del comando instalado tardó 15.4 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,395,712 bytes, 96 más que la compilación en el checkout. No se investigó.
- Lo nuevo de esta versión, con el comando instalado, sobre copias del proyecto con una biblioteca local del clon nuevo de abajo, cada una junto a `cargo run` del mismo proyecto. Una página que pregunta `cfg!(fast)` respondió 200 con `1` sin flag, y con `101` con `RUSTFLAGS=--cfg fast` en el entorno del servidor y con `build.rustflags` en `.cargo/config.toml`; `cargo run` imprimió `1` y `101`. Con `-C target-cpu=native` en ese archivo el mismo servidor respondió 501 con la fuente y el flag, y `1` de nuevo tras quitar el archivo. Con `[lints.rust] unused_variables = "deny"` añadido a `Cargo.toml`, una página con una variable sin usar pasó de 200 a 500 con el diagnóstico en el mismo servidor, y `cargo run` no la compiló. Una página con `env!("CARGO_PKG_NAME")`, `env!("CARGO_PKG_VERSION")` y `option_env!("HOME")` respondió `local-page 0.1.0 true 1`, como imprimió `cargo run`, y con `--api` `local-page 0.1.0 false 1`, que es el entorno vacío. Con `--api`, `RUSTFLAGS` y `CARGO_BUILD_JOBS=2` en el entorno del servidor respondieron cada uno 501, y la respuesta no nombró la variable. Tres arranques sobre el proyecto tardaron 0.25, 0.18 y 0.16 segundos hasta imprimir la dirección. Tras el fin de los servidores no quedó ningún proceso de cargo.
- Una actualización: la misma línea, ejecutada para una copia de un directorio en el que se había instalado `rusterpret` 0.1.19 desde crates.io, lo sustituyó por la 0.1.20 en 14.5 segundos, la compilación 13.4 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 15.0 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.19 quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,395,712 bytes, tantos como el instalado en un directorio vacío.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup, luego la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup dejó como predeterminada, y luego `rusterpret` 0.1.20. 34.9 segundos en total, 13.8 segundos de compilación. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 16.3 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,399,912 bytes, 4,200 más que el instalado en un directorio vacío; tampoco se investigó.
- Un clon nuevo del repositorio, en `b128700` con la etiqueta `v0.1.20`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 264 superadas y 6 ignoradas, en 115.8 segundos. Se ejecutó una vez.
- El README que crates.io muestra para la 0.1.20 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. El MCP Registry lista la 0.1.16: de la 0.1.17 a la 0.1.20 no están registradas allí.

Aparte del almacén propio de cargo con los crates descargados, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.20 y lo que enseñaron

- **Tres fases de la medición se ejecutaron bajo la carga de otros.** La pasada no alcanzó su umbral
  en las fases `playground`, `crates` e `install` y midió de todos modos. No se usa nada de ellas;
  se repitieron tres horas después en una máquina tranquila, y la comparación del proyecto se
  ejecutó con ambos programas por turnos.
- **Una frase del changelog de la 0.1.19 nombra los dos programas en el orden equivocado.** Bajo
  «Medido» da una petición sin cambios como 0,162 a 0,174 ms frente a 0,145 a 0,172 ms y la edición
  de una página de 196 líneas como 36,7 a 39,3 ms frente a 36,4 a 39,0 ms, en una frase que se lee
  como la 0.1.19 frente a la 0.1.18; los primeros valores son los de la 0.1.18. Las tablas de los
  benchmarks son correctas, y la afirmación de que las páginas no cambiaron se mantiene. Se encontró
  al leer el mismo informe para la 0.1.20. La frase está corregida en su sitio, en los seis idiomas;
  nada más cambió en esa sección.
- **Durante cinco versiones cargo se ejecutó sin su caché.** Desde la 0.1.15 se ponía
  `RUSTC_WORKSPACE_WRAPPER` a un valor vacío, para anular un wrapper de una configuración, y nadie
  midió lo que costaba. Se vio cuando el wrapper de la 0.1.20 encareció cada arranque del compilador
  y una comprobación en un Mac encontró el arranque casi el doble de lento. Desde entonces un ajuste
  que anula algo se fija solo donde hay algo que anular, y un número más lento se rastrea hasta su
  causa antes de anotarlo como el precio.
- **Una prueba del límite tomó una máquina lenta por un error.**
  `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` da a cargo
  40 s y quería 200 de la primera petición después de quitar la tubería. En la pasada de `full`
  sobre `cf2e7b1` esa preparación, 16 s en una máquina tranquila, duró más de 40 s bajo la carga de
  otros y fue terminada, como dice el límite, y el área `cold-start` falló. Bajo 64 bucles de
  cálculo la prueba antigua falló tres veces de tres con el mismo mensaje, y la nueva pasó tres
  veces de tres: pregunta hasta cuatro veces, y cada petición debe empezar la preparación de nuevo.
  Un servidor que conserva el primer fallo la pone en rojo
  (`research/2026-12-17-0.1.20/cold-start-limit-under-load.txt`). Una ventana de tiempo en una
  prueba se mide contra lo que el servidor puede responder, no contra una pasada tranquila.
- **Una prueba contó líneas del registro del servidor antes de que llegaran.**
  `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` falló una
  vez en `quick`: la respuesta estaba ahí, y el hilo de la prueba que lee el registro aún no había
  guardado las líneas que el servidor escribió antes de la respuesta
  (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Bajo carga el fallo no volvió en 17
  pasadas, así que la causa está leída del código y de esa única salida. Esta prueba y la prueba del
  límite esperan ahora la línea de su propia petición antes de contar. Otras pruebas que leen el
  registro justo después de una respuesta no se revisaron.
- **Una línea del README conservó los números de una versión anterior.** La tabla de lo que
  realmente se ejecutó daba el primer arranque con la caché vacía como 14.4 a 14.6 s en la medición
  y 14.1 s en la ejecución de la tabla, también en el README de la 0.1.19, cuya ejecución tardó 17.2
  s. Para la 0.1.20 la medición dio 14.6 a 15.0 s y la ejecución de la tabla 15.1 s, mientras una
  pasada de `full` trabajaba al lado. Encontrado al leer los números de la tabla contra la salida de
  su ejecución, línea por línea.

## 0.1.19 (2026-12-17)

La 0.1.19 trata de los archivos que cargo lee para un proyecto: el lockfile, las configuraciones de
cargo y las fuentes que una configuración nombra. Su regla es la de la 0.1.18: un caso admitido da
el resultado de `cargo run`, y uno que no lo está da 501 con su motivo. Los hallazgos vienen de la
revisión independiente de la 0.1.18 y de las comprobaciones del agente «Rusterpret Debugger» en un
Mac el 2026-12-16. La 0.1.19 se desarrolla y se prueba en Linux (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04), sobre la 0.1.18.

### `Cargo.lock` se escribe como lo escribe `cargo run`

Hasta la 0.1.18, un proyecto cuyo `Cargo.lock` no encajaba con `Cargo.toml` respondía 500 hasta que
alguien ejecutaba cargo a mano, por ejemplo después de cambiar la versión de una biblioteca local, y
un proyecto sin lockfile respondía 500 también. `cargo run` escribe el archivo en los dos casos. La
0.1.19 hace lo mismo.

- **Cómo:** cargo resuelve sin red en la copia privada de los manifiestos que tiene Rusterpret,
  después de cada rechazo que va antes de cargo. Solo se escribe un resultado que difiere, mediante
  un archivo temporal en la carpeta servida y un cambio de nombre.
- **El mismo archivo:** en un gemelo del proyecto, `cargo run --offline` escribe el lockfile que la
  prueba compara byte a byte, para un proyecto sin dependencias, con una biblioteca local, con una
  biblioteca cuyo código tiene un lugar propio y con un crate de una fuente de directorio.
- **Responde el mismo servidor,** sin reinicio. Un lockfile que encaja no se toca.
- **Se dice:** el registro indica que Rusterpret escribió el archivo, y `describe` lo nombra en
  `dependencies.written`.
- **Sin la red.** Cuando el lockfile necesita un paquete que no está en el cargo home, la respuesta
  sigue siendo la que avisa, con `cargo generate-lockfile` como salida, y no aparece ningún archivo.
- **Nunca en el playground,** donde no se ejecuta cargo para una sesión.
- **No antes de un rechazo que mantiene a cargo dentro.** Todo lo que impide que cargo lea o
  escriba fuera de la carpeta servida o que arranque un programa se comprueba primero: la clase y
  el tamaño de los archivos, los flags, `paths`, `include`, un camino fuera de la carpeta y un
  workspace en una carpeta superior, para el que cargo escribiría el lockfile allí y Rusterpret no
  escribe ninguno.
- **Se queda cuando el proyecto se rechaza después.** Un proyecto que Rusterpret todavía no puede
  ejecutar, con un script de compilación o `[lints]`, responde 501, y el lockfile se escribe
  igualmente: `cargo run` lo escribe en ese mismo proyecto antes de compilar. `describe` lo nombra
  junto con el rechazo.
- **Ni a través de un enlace ni contra los permisos del archivo.** Un `Cargo.lock` que es un
  enlace responde 501 cuando habría que escribirlo, donde cargo escribe a través del enlace. Uno
  sin permiso de escritura, o uno que no se puede leer, responde 500, como falla `cargo run` allí,
  y no se sustituye. Si se puede escribir se prueba como lo prueba cargo, abriéndolo para
  escritura, y no se lee de su modo; un lockfile de otro propietario no se ejecutó.
- **Sin bloqueo del paquete.** cargo mantiene un bloqueo mientras escribe. Rusterpret compara el
  archivo una vez más antes del cambio de nombre y no escribe nada si ha cambiado; un editor que
  guarda entre la comparación y el cambio de nombre pierde su cambio.
- **Una protección no tiene prueba:** cuando cargo deja el lockfile como está después de haberlo
  dado por desfasado, no se escribe nada. Ese estado no se pudo producir.

### Un límite propio para cargo

`--analysis-limit` termina la espera de una petición y no cargo, así que un cargo colgado seguía
hasta el final del servidor. `--cargo-limit <seconds>` termina una llamada de cargo, a los 600 s si
no se fija otro valor. Las peticiones que esperaban reciben 503 con el motivo, el resultado no se
conserva y la siguiente petición prepara las dependencias de nuevo. Las llamadas de cargo que
preparan la biblioteca estándar están bajo el mismo límite.

### Lo que hay en el lugar de un archivo de cargo

- **Cada clase es un estado propio.** Ausente, un archivo, una carpeta, un archivo especial, mayor
  de 16 MiB, ilegible, un enlace que no lleva a ninguna parte: el mismo servidor sigue un cambio de
  una a otra. La 0.1.18 tomaba una carpeta por un archivo ausente, así que una carpeta en el lugar
  de `.cargo/config.toml` respondía 500 y seguía respondiendo 500 después de quitarla (hallado por
  el depurador en un Mac).
- **Aquello en lo que cargo falla de forma nativa es 500 con el motivo de cargo,** como falla
  `cargo run` de la página: una carpeta en el lugar de una configuración o de `Cargo.lock`, un
  error de sintaxis, un archivo que no se puede leer.
- **Un archivo mayor de 16 MiB se rechaza con 501** y no se lee. Con una configuración de 400 MiB,
  el servidor de la 0.1.18 ocupaba unos 1.258 MB y tardaba de 1,2 a 1,4 s en cada petición; la
  0.1.19 ocupa unos 31 MB y tarda menos de 1 ms (compilaciones de release, tres ejecuciones cada
  una, `research/2026-12-16-0.1.19/large.txt`; la carga de la máquina por otros subió durante las
  ejecuciones, de lo que la memoria no depende).

### Rechazos nuevos

- **`include` en una configuración de cargo responde 501.** De forma nativa cargo toma los archivos
  que nombra. Rusterpret lo rechaza por ahora, porque cargo leería esos archivos antes de que
  Rusterpret los haya mirado: una tubería con nombre allí retenía a cargo. Admitir `include` es
  trabajo pendiente.
- **Una fuente de directorio con algo que no es un archivo responde 501:** el manifiesto y la
  lista de sumas de comprobación de cada paquete de una fuente de directorio que la configuración
  nombra se miran antes de que cargo los lea.

### Seguridad y corrección: la biblioteca estándar y tu propia configuración de cargo

Rusterpret prepara la biblioteca estándar una vez por versión, con cargo, en la carpeta de su
caché. cargo lee cada `.cargo/config.toml` de una carpeta por encima de aquella en la que se
ejecuta, y con la caché en su lugar habitual eso incluye `~/.cargo/config.toml`. Hasta la 0.1.18
esto tenía cuatro efectos, mostrados con la 0.1.18 publicada
(`research/2026-12-16-0.1.19/cold-0.1.18-*.txt`):

- Un `rustc-wrapper` nombrado allí se ejecutaba, 40 veces en la ejecución, y un enlazador del host
  5 veces.
- Un `[profile.release]` allí construía otra biblioteca estándar, que se quedaba en la caché. Se
  buscó en 19 casos una página que responda distinto con una biblioteca así y no se encontró.
- `paths` a una carpeta que falta, un `include` de un archivo ausente o una carpeta en el lugar del
  archivo terminaban el servidor antes de que escuchara.
- Un `Cargo.toml` en una carpeta por encima de la caché que nombra el proyecto auxiliar de la
  preparación como miembro de su workspace decidía cómo se construía la biblioteca: con una
  sustitución de un paquete en su perfil de release la página respondía 200 con otra biblioteca,
  y cargo escribía un `Cargo.lock` en esa carpeta. Hallado por la revisión independiente de la
  0.1.19 y mostrado con la 0.1.18 publicada.

Una configuración del propio proyecto no tenía efecto, y con la interfaz para programas activa un
programa no puede escribir una: `write` y `move` de `.cargo/config.toml` se deniegan, y una página
que alcanza `.cargo` se detiene. Sin la interfaz, una página escribe con los derechos del
desarrollador, y con la caché debajo de la carpeta servida podía dejar una configuración por
encima de ella.

Desde la 0.1.19:

- **La misma biblioteca digan lo que digan la configuración y el entorno.** cargo se ejecuta con un
  entorno vaciado que conserva `PATH`, `HOME`, `TMPDIR`, `SDKROOT` y `DEVELOPER_DIR`. Los wrappers
  se vacían, el enlazador del host y diez valores del perfil de release se fijan con la llamada, y
  la fuente tiene un nombre propio, que ninguna configuración puede nombrar. La prueba prepara la
  biblioteca con cada uno de esos ajustes y compara cada archivo con la biblioteca de una ejecución
  sin configuración. No se ejecuta ningún programa de una configuración.
- **Nada por encima de la caché se toma por el workspace.** El proyecto auxiliar de la
  preparación es un workspace propio, así que cargo no busca más arriba ni escribe allí ningún
  lockfile. La prueba compara la biblioteca y la lista de archivos por encima de la caché antes y
  después. La copia privada de un proyecto se protege igual: cuando un workspace por encima de la
  caché la nombra como miembro, el proyecto responde 501 y cargo no escribe nada.
- **Lo que no se puede anular rechaza la preparación,** con el archivo o la clave y la salida:
  `[env]`, `paths`, `[patch]`, `include`, un enlazador en una tabla `target.'cfg(..)'`, una
  sustitución de un paquete en el perfil, una tabla que Rusterpret no conoce, un archivo que no es
  un archivo regular o mayor de 16 MiB, una carpeta, un error de sintaxis. La respuesta es 501.
  Antes de construir nada se lee el plan de cargo, y un paquete de la biblioteca estándar que
  vendría de otro lugar que las fuentes de la toolchain rechaza la preparación también; las rutas
  se resuelven primero, porque cargo conserva un `..` en ellas.
- **El servidor escucha de todos modos.** Cada página responde con el motivo, y una vez reparada
  la configuración la siguiente petición prepara la biblioteca, sin reinicio. El playground termina
  al arrancar con el motivo y un código de salida distinto de 0.
- **La biblioteca se construye de nuevo para la 0.1.19,** como para cada versión: la carpeta de la
  caché lleva la versión, así que una biblioteca de la 0.1.18 no se aprovecha.
- **Frente a la 0.1.18, las llamadas del compilador difieren en dos añadidos,** `-C linker=cc` y
  `-C codegen-units=16`, en las 31 unidades (`units.txt` allí).

### Todavía no admitido en la 0.1.19

- `include` en una configuración de cargo, y un enlazador en una tabla `target.'cfg(..)'` por
  encima de la carpeta de la caché.
- Las fuentes distintas de una fuente de directorio a las que una configuración lleva a cargo no
  se miran; el límite para cargo termina un cargo que se cuelga allí.
- La configuración del cargo home propio de Rusterpret, debajo de la carpeta de caché, no se
  mira antes de que se ejecute cargo: quien puede escribir allí puede sustituir también la
  biblioteca preparada. Y cargo lee la configuración tres veces mientras se prepara la biblioteca
  estándar, para los ajustes, el plan y la compilación; un cambio entre ellas no se nota.
- Lo que listaba la 0.1.18 sigue: flags para el compilador, `[lints]`, `[patch]` y `[replace]`, un
  workspace con miembros, una biblioteca alcanzada a través de un enlace.

### Pruebas

- 14 pruebas nuevas en `quick` y cuatro en la nueva área `cold-start` de `full`, que prepara la
  biblioteca estándar 29 veces con una caché vacía propia (unos 9 minutos).
- Mutaciones, cada una construida y ejecutada contra sus pruebas
  (`research/2026-12-16-0.1.19/`): 9 de 10 para el lockfile, el límite, `include`, el tamaño y la
  fuente de directorio se pusieron en rojo, la décima es la protección sin prueba nombrada arriba;
  la mutación que toma una carpeta por un archivo ausente puso en rojo sus dos pruebas; 7 de 7
  para la biblioteca estándar se pusieron en rojo.

### Medido

La 0.1.19 contra la 0.1.18 tal como se instala desde crates.io, por turnos, sobre el commit
`266200d` desde un worktree propio, la fase `install` sobre `64273bf` y la fase `crates` una vez
más sobre `e40c674`, cuyo código es el final; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **Las páginas no cambiaron** más allá de lo que difieren las ejecuciones de un mismo programa:
  una petición sin cambios 0,145 a 0,172 ms frente a 0,162 a 0,174 ms, la primera petición tras
  editar una página de 196 líneas 36,4 a 39,0 ms frente a 36,7 a 39,3 ms. El formulario de un caso
  ya guardado está 0,02 ms más bajo en las tres ejecuciones.
- **Un proyecto con un `Cargo.toml` tarda lo mismo que en la 0.1.18:** un arranque posterior 296 a
  309 ms, la primera petición tras un cambio de `Cargo.toml` 297 a 298 ms, una petición sin cambios
  0,39 a 0,49 ms.
- **El primer arranque tras la actualización prepara de nuevo la biblioteca estándar,** como tras
  cada actualización: 15,34 s y 15,18 s con la caché vacía, junto a 15,09 s y 14,94 s de la 0.1.18,
  un arranque de cada una. En la instalación nueva tardó de 14,7 a 15,1 s en tres ejecuciones. Que
  las llamadas del compilador lleven ahora `-C linker=cc` y `-C codegen-units=16` no se nota en
  ninguna línea de las páginas.
- **Una configuración de cargo de 400 MiB** está arriba, en la parte sobre los archivos de cargo.

### Verificación de la 0.1.19

En un Mac se ejecutaron a mano casos sueltos, sobre los commits que se nombran, con macOS 27.3
sobre arm64; las pruebas de la 0.1.19 no se ejecutaron allí en su conjunto.

- Sobre `46f26fe`: una carpeta en el lugar de `.cargo/config.toml` y de `.cargo/config`, en la
  carpeta servida y en la carpeta superior, responde 500 con la ruta y `Is a directory` y, una vez
  quitada, 200 con el valor nativo desde el mismo proceso.
- Sobre `1f03ad5`: con la caché vacía y una configuración por encima de la caché, un wrapper y un
  enlazador responden 200 y su marcador no se escribe, `overflow-checks` responde 200, `[env]` y
  `paths` responden 501 con la clave, y una carpeta responde 501 y después 200 desde el mismo
  proceso.
- Sobre `64273bf`, el código del primer candidato: el primer arranque con la caché vacía responde
  200 con y sin `SDKROOT` y `DEVELOPER_DIR`, así que `cc` encuentra las herramientas en el entorno
  vaciado; un wrapper en la configuración y en el entorno del servidor no deja marcador; `[env]`,
  `paths`, una tabla `source.rusterpret-std` y una carpeta responden 501 y después 200. Un lockfile
  ausente se escribe como lo escribe cargo, uno sin permiso de escritura responde 500 como falla
  cargo, un enlace se rechaza con el enlace y el destino sin cambios, y un miembro de un workspace
  superior no recibe ninguno. De los casos del área `cold-start` pasaron 17 y el de la caché debajo
  de la carpeta servida. No se ejecutaron allí: los casos con una fuente ajena y su script de
  compilación, el enlace que no lleva a ninguna parte, la tubería con nombre y el límite para un
  cargo que se cuelga.
- También sobre `64273bf`: un enlace que no lleva a ninguna parte como `~/.cargo/config.toml`
  responde 200 con la caché vacía y con la caché llena, como de forma nativa; `paths` y una tabla
  `source.rusterpret-std` responden 501 y después 200; seis servidores terminados con SIGTERM no
  dejan nada. El guardián se ejecutó allí bajo el `/bin/sh` de macOS, Bash 3.2.57, con un sustituto
  de cargo: con `--cargo-limit 2` la respuesta es 503 con el motivo tras 2,013 s mientras una
  página estática responde 200, tras SIGTERM y SIGKILL del servidor los dos grupos de procesos
  quedan vacíos en unos 40 ms, y un código de salida de 42 con 3.145.728 bytes de salida estándar y
  4.194.304 bytes de error estándar pasa sin cambios. No se ejecutó en macOS: una fuente llevada a
  otro lugar con un marcador en su script de compilación, una tubería que bloquea, y SIGKILL con un
  cargo real que se cuelga; en Linux los muestran el área `cold-start` y las pruebas del guardián.

La revisión independiente del candidato `f4f4e5c` por otro hilo del desarrollador, que no escribió
el código (`research/2026-12-16-0.1.19-review-2/`): sus sondeos aguantaron para una fuente de la
biblioteca estándar nombrada con cuatro grafías, para el entorno del servidor y `[alias]`, que no
cambian nada, y para cada caso del lockfile, cada uno junto a `cargo run`. Encontró un error: un
`Cargo.toml` por encima de la carpeta de la caché que toma el proyecto auxiliar por miembro de su
workspace daba otra biblioteca estándar y escribía un `Cargo.lock` a su lado, también en la 0.1.18.
Y mostró que la comprobación del plan de cargo por sí sola se podía pasar con una ruta a través de
las fuentes de la toolchain, que el permiso de escritura de un lockfile se leía de su modo en lugar
de abrirlo, y que los dos límites no estaban descritos. `e40c674` corrige los cuatro, como se
describe arriba. La contraprueba con la 0.1.18 publicada muestra allí el mismo error: otra
biblioteca y un `Cargo.lock` escrito en la carpeta por encima de la caché
(`research/2026-12-16-0.1.19/workspace-0.1.18.txt`). En su segunda ronda, sobre `21dcc50` con el
código de `e40c674`, se ejecutaron once sondeos: los diez de la primera ronda pasaron sin cambios,
un workspace por encima de la caché en cuatro formas deja la misma biblioteca y ningún `Cargo.lock`
encima, y un proyecto cuya página desborda responde 501 bajo un workspace por encima de la caché con
un perfil propio, donde un 200 con un valor equivocado habría sido el error. Sin el rechazo de la
fuente, la comprobación del plan por sí sola rechazó con 501 la ruta simple y la ruta con `..`, y no
se ejecutó ningún script de compilación. Su veredicto fue publicar. Solo leído, no ejecutado: un
lockfile de otro propietario, los dos momentos entre una comprobación y la llamada de cargo que la
sigue, y un lockfile que cargo deja como está. Un mensaje queda como trabajo pendiente: un workspace
por encima de la caché cuyos miembros cargo no puede cargar se rechaza con 501 por un miembro fuera
de la carpeta servida, donde corresponde el consejo de mover la caché; de forma nativa el proyecto
se ejecuta allí.

Las comprobaciones propias del desarrollador en Linux, con su salida en
`research/2026-12-16-0.1.19/`: mutaciones del código, cada una construida y ejecutada contra sus
pruebas, de las que 9 de 10, 1 de 1, 7 de 7, 7 de 9 y, para las correcciones tras la revisión, 4 de
4 pusieron una prueba en rojo. Dos que siguieron en verde son protecciones sin prueba propia: un
lockfile que cargo deja como está, y un lockfile que no se puede leer tomado por uno ausente, lo que
atrapa la comprobación de los permisos. La lectura del plan de cargo, la tercera que siguió en
verde, tiene una prueba desde la revisión: sin el rechazo de la fuente, el plan por sí solo sigue
rechazando la carpeta ajena, y si además sus rutas quedan sin resolver, el arranque en frío se pone
en rojo. Una más terminó la ejecución que la medía y no cuenta. Un flag para el compilador en el
entorno del servidor deja la biblioteca estándar como está y rechaza un proyecto con 501, como desde
la 0.1.18, mientras un archivo suelto responde 200; el caso `environment` de `cold-start` y la
prueba de los flags lo fijan.

`testctl.py full` pasó sobre `21dcc50`, en una copia aislada, con el cliente de referencia.
Ejecutadas, las diecisiete áreas: formato y lint del programa, del paquete de fuzzing y del
invitado, las 253 pruebas con 6 ignoradas (el benchmark, la ejecución de resistencia y las cuatro
del arranque en frío), la página del playground, la comprobación con el SDK de TypeScript 1.32.2,
las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que dos se dejan fuera como
antes, la ejecución aleatoria en profundidad con la semilla 1797464046 durante 20.000 rondas, 181 s
de fuzzing para cada uno de los cuatro objetivos, sin nada encontrado en el presupuesto en ninguno,
el arranque en frío con 4 pruebas en 541 s y el paquete. Tomado de una ejecución anterior: nada.
Omitido: Miri y Loom, que no tienen nada que comprobar. Incompleto: nada. No hay ninguna
planificación configurada. Después de ese commit solo cambiaron documentos. Los comandos del README
se ejecutaron sobre la compilación release de `e40c674`.

### Publicación de la 0.1.19

Publicado el 2026-12-17: el commit `d3e9f2f` con la etiqueta `v0.1.19` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y la crate `rusterpret` 0.1.19 en crates.io. Todo se envió y se publicó desde la máquina Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-16-0.1.19/publication/`):

- El instalador de una línea del README, obtenido de GitHub, instaló `rusterpret` 0.1.19 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 14.1 segundos, la compilación 13.2 segundos, con una carga de 2.0 al empezar. El primer arranque del comando instalado tardó 15.1 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,291,880 bytes, 40 menos que la compilación del checkout. No se investigó.
- Lo nuevo de esta versión, con el comando instalado, sobre una copia del proyecto de la primera crate del clon nuevo de abajo, con `strsim` desde una fuente de directorio: la página respondió 200 con `1`. Con `Cargo.lock` quitado respondió 200 con `1`, y el lockfile estaba de nuevo allí, byte por byte el original. Con la versión del paquete puesta a 0.2.0 en `Cargo.toml` respondió 200 con `1`, y el lockfile era igual al que `cargo run --offline` escribió en un gemelo del proyecto; el registro nombró ambas escrituras con su motivo. Con `include` en `.cargo/config.toml` respondió 501 con el nombre, con una carpeta en el lugar de ese archivo 500, como falla cargo en ella, y tras retirar cada uno de nuevo 200 con `1`, sin reinicio. Tras el final del servidor no quedó ningún proceso de cargo. `--cargo-limit` no se ejecutó con el comando instalado.
- Una actualización: la misma línea, ejecutada para una copia de un directorio en el que se había instalado `rusterpret` 0.1.18 desde crates.io, lo sustituyó por la 0.1.19 en 13.6 segundos, la compilación 13.1 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 14.9 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.18 quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,291,880 bytes, tantos como el instalado en un directorio vacío.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup puso por defecto, y después `rusterpret` 0.1.19. 35.7 segundos en total, 13.3 segundos para la compilación. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.3 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,295,968 bytes, 4,088 más que el instalado en un directorio vacío; tampoco se investigó.
- Un clon nuevo del repositorio, en `d3e9f2f` con la etiqueta `v0.1.19`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 253 superadas y 6 ignoradas, en 114.3 segundos. Se ejecutó una vez.
- El README que crates.io muestra para la 0.1.19 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. El MCP Registry lista la 0.1.16: la 0.1.17, la 0.1.18 y la 0.1.19 no están inscritas allí.

Aparte del almacén propio de cargo con las crates descargadas, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.19 y lo que enseñaron

- **Se subió un commit que rechazaba todo primer arranque.** La comprobación del plan de cargo
  leía el identificador de un paquete, y cargo nombra los paquetes incluidos de la toolchain con
  el identificador de crates.io. `quick` pasó, porque su caché está caliente y nunca prepara la
  biblioteca estándar; el área `cold-start` lo mostró minutos después. Desde entonces un cambio de
  esa preparación ejecuta `cold-start` antes de subir, y el plan de pruebas lo nombra como
  disparador.
- **Un mensaje de commit nombró una ejecución en verde que estaba en rojo.** La ejecución de
  `quick` anterior al commit tuvo un fallo, de una prueba que leía el registro del servidor antes
  de que estuviera su última línea; el mensaje llevaba la cuenta de una ejecución anterior. Desde
  entonces la cuenta de un mensaje se lee de la salida de la ejecución de ese mismo estado. La
  prueba espera ahora su línea.
- **Un script cambió el programa y se detuvo antes de cambiar la prueba.** Dos veces una
  ejecución de seis minutos repitió un fallo que se creía corregido, porque la salida del script
  se había filtrado. Desde entonces un script así cambia un solo archivo o imprime lo que cambió,
  y su salida se lee entera.
- **Se editaron las fuentes mientras una ejecución las usaba.** Una ejecución de `quick` volvió
  con veinte pruebas en rojo que no tenían nada que ver con el cambio. Desde entonces no se edita
  nada en la carpeta desde la que compila una ejecución hasta que ha terminado.
- **Una mutación terminó la ejecución que la medía.** Sin grupo de procesos propio, el guardián
  de cargo mata el grupo del servidor, y bajo una prueba ese es la ejecución de pruebas y el
  script que la rodea. El resultado cuenta como no obtenido y así se informa.
- **Sustituir el número de versión alcanzó una frase nueva.** En cinco idiomas la frase sobre la
  ejecución de la 0.1.18 en un Mac pasó a ser una sobre la 0.1.19. La cuenta de cada versión por
  idioma, contra el archivo inglés, lo encontró antes del commit.

## 0.1.18 (2026-12-16)

La 0.1.18 refuerza las bibliotecas de un proyecto de la 0.1.17. Su regla: un caso admitido da el
resultado de `cargo run`, y uno que no lo está da 501 con su motivo, nunca 200 con otro valor. Los
hallazgos vienen de las comprobaciones del agente «Rusterpret Debugger» sobre el candidato de la
0.1.17, en Linux y en un Mac, el 2026-12-15. La 0.1.18 se desarrolla y se prueba en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.17.

### Los flags para el compilador se rechazan con su nombre

La 0.1.17 omitía los rustflags de una configuración de cargo y del entorno sin decir nada: con
`rustflags = ["--cfg", "fast"]` bajo `[build]`, una página que devuelve `cfg!(fast)` respondía
`false` con 200, donde `cargo run` imprime `true`. Es una respuesta errónea. La 0.1.18 responde a
un proyecto así con 501 y nombra el ajuste, hasta que una versión posterior tome los flags de las
propias llamadas de cargo al compilador.

- **Qué se rechaza:** `build.rustflags` y `target.<triple>.rustflags` o `target.<cfg>.rustflags`
  en una configuración de cargo, como lista o como un solo texto; `RUSTFLAGS`,
  `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` y `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` en el
  entorno del servidor; y `build.target` o `CARGO_BUILD_TARGET` que nombra otro target que aquel
  para el que prepara Rusterpret.
- **Sin reinicio.** Cuando el archivo de configuración desaparece, la siguiente petición vuelve a
  responder.
- **Una tabla `target.<cfg>` se rechaza sin evaluar su `cfg`.** Puede rechazar un proyecto cuyos
  flags no se aplicarían en esta máquina: ruidoso, no erróneo.
- **Una llamada en lugar de dos.** Los ajustes vienen de un solo `cargo config get`, que da toda la
  configuración tal como cargo la ha combinado. La misma respuesta da los nombres de `[env]` y la
  tabla `unstable`, para los que la 0.1.17 llamaba a cargo una vez cada uno.

### Las dependencias de ruta se comprueban antes de que cargo resuelva nada

Para una biblioteca a la que se llega por un enlace que sale de la carpeta servida, la 0.1.17
respondía 501, pero una traza de las llamadas al sistema hecha por el debugger mostró que cargo ya
había abierto el `Cargo.toml` de fuera y mirado su `src/lib.rs`. La 0.1.18 pregunta primero a
cargo solo por las dependencias de ruta de una copia privada del manifiesto
(`cargo metadata --no-deps`, que no abre ninguna de ellas), abre el manifiesto de cada una por sí
misma, debajo de la carpeta servida y sin pasar por ningún enlace, lo coloca en la copia y vuelve a
preguntar hasta que no aparece ninguna ruta nueva. Una ruta que sale de la carpeta, o un enlace en
su camino, se rechaza ahí.

- **Comprobado con una traza:** con el enlace hacia fuera, ningún proceso del servidor abre un
  archivo debajo de la carpeta de fuera; lo que queda es un `readlink` de esa carpeta, con el que
  Rusterpret distingue un enlace hacia dentro de uno que lleva fuera.
- **Una trampa en el lugar del manifiesto:** un manifiesto de fuera que no es válido, o una tubería
  con nombre en su lugar, que retendría a un lector, no cambia nada: la respuesta es el 501, y el
  mensaje de cargo sobre el archivo no aparece.
- **Un manifiesto que nombra un workspace o un miembro fuera de la carpeta servida** se rechaza con
  501, donde la 0.1.17 respondía 500 con el mensaje de cargo sobre el archivo de fuera.
- **`[patch]` y `[replace]` se rechazan antes de que cargo resuelva.** Un paquete que toman de una
  ruta no está entre las dependencias de ruta que nombra cargo, y cargo abría su manifiesto, también
  fuera de la carpeta servida, antes de que la 0.1.17 lo rechazara. Ahora un `Cargo.toml` que
  nombra `patch` o `replace`, y una configuración de cargo que fija uno de ellos, se responde con
  501 antes de esa ejecución de cargo. La 0.1.17 ya rechazaba todo paquete así de una carpeta, de
  modo que no se rechaza ningún proyecto que funcionaba.
- **Encontrado por las cabeceras de las tablas y las claves.** Rusterpret sigue las cabeceras de las
  tablas, las claves con puntos y las tablas en línea del manifiesto, con los nombres entre comillas
  y sus escapes resueltos, después de que cargo haya aceptado el archivo, y rechaza cuando una clave
  empieza por `patch` o `replace` en el nivel superior. Una dependencia que se llama ella misma
  `patch`, `replace` o `lints` funciona, como muestra una prueba frente a `cargo run`. Un archivo
  cuya forma no puede seguir se rechaza.
- **No cerrado:** un `Cargo.toml` en una carpeta por encima de la servida lo lee la propia búsqueda
  de workspace de cargo. Cuando no se puede leer, la respuesta nombra ese tipo de fallo.

### `[lints]` se rechaza con su nombre

Rusterpret no aplica los niveles de `[lints]` de un `Cargo.toml`, y la 0.1.17 lo decía como límite
conocido: con `dead_code = "deny"` y una función que nadie llama, `cargo run` se detiene con el
error y la página respondía 200. La 0.1.18 responde 501 y nombra el archivo cuando el `Cargo.toml`
del proyecto, o de una biblioteca local que se compila para la página, nombra `lints`, también como
`lints.workspace = true`. Sin la tabla, la siguiente petición responde de nuevo, sin reinicio. Una
biblioteca que no se compila, una solo para pruebas, no trae ningún rechazo. Una tabla `[lints]` en
una configuración de cargo no tiene efecto con el cargo fijado: probada, da la advertencia y ningún
error, así que no se rechaza. A través de la interfaz el rechazo llega como el estado 501 de `run`
con el mismo texto.

### Tus propias bibliotecas

- **Una biblioteca solo para pruebas o solo para una compilación se deja en paz.** Una biblioteca
  local solo bajo `[dev-dependencies]` respondía 500 en la 0.1.17 («no matching package»), y una
  bajo `[build-dependencies]` de un paquete sin script de compilación, 501. Ninguna actúa sobre
  `cargo run`, y ambos proyectos responden ahora como de forma nativa. Con un script de compilación
  el 501 se mantiene.
- **`#![feature]` en una biblioteca local.** Una biblioteca local puede activar una característica
  inestable de la nightly fijada, como puede una página y como de forma nativa; la 0.1.17
  respondía `E0725`. Una prueba ejecuta una biblioteca con `#![feature(specialization)]` frente a
  `cargo run`. Un crate de crates.io conserva `E0725`.
- **Una biblioteca nombrada con una ruta absoluta** debajo de la carpeta servida se ejecuta
  mientras la interfaz para programas está desactivada, y un cambio en ella da el resultado nuevo en
  la siguiente petición. Mientras la interfaz está activada, sigue rechazada con 501.
- **Una versión nueva de una biblioteca local.** Cuando cambia la versión en el `Cargo.toml` de una
  biblioteca, `cargo run` escribe por sí mismo el `Cargo.lock` nuevo, y Rusterpret, que nunca
  escribe un archivo de bloqueo, responde 500. La respuesta nombra ahora el tipo de fallo también
  sin la interfaz: `Cargo.lock` no encaja con `Cargo.toml`, con el comando que lo escribe. Después
  de que cargo lo haya escrito, la siguiente petición responde sin reinicio. Escribir el archivo de
  bloqueo es trabajo de una versión posterior.
- **`pthread` y `dl` en un Mac.** La biblioteca del sistema de macOS incluye ambas, así que para un
  target de Apple ya no se rechaza un crate que las nombra con `#[link]`. `util` sigue rechazada
  allí. Comprobado con la biblioteca estándar de macOS interpretada en Linux; el debugger vio los
  tres rechazos de la 0.1.17 en un Mac.

### Seguridad

- **`paths` en una configuración de cargo se rechaza antes de que cargo se ejecute.** La revisión
  independiente del candidato `b1662c5` encontró que `paths = [...]` en la configuración de la
  carpeta de cargo o del proyecto hacía que el primer `cargo metadata` abriera un manifiesto fuera
  de la carpeta servida antes de que llegara el rechazo: con un manifiesto no válido allí la
  respuesta era 500 con el mensaje de cargo, y con una tubería con nombre en su lugar 503 tras 74 s,
  y un proceso de cargo seguía vivo después de que el servidor hubiera terminado. La 0.1.17 y las
  versiones anteriores están afectadas, como muestra el caso: la tubería contra la 0.1.17 instalada
  dio 503 tras 75 s y dejó cargo detrás. La 0.1.18 rechaza `paths` con 501 y su nombre a partir de
  la respuesta de `cargo config get`, como `[patch]` y `[replace]`, antes de cualquier otra llamada
  de cargo.
- **Una tubería con nombre en el lugar de un archivo que cargo lee ya no retiene al servidor.** El
  delta de la revisión encontró que una tubería con nombre como `.cargo/config.toml` en la carpeta
  servida o en una carpeta por encima hacía esperar al propio servidor: el puerto abierto, ninguna
  respuesta, ninguna línea en el registro, y `--analysis-limit` no actuaba, en un caso durante 14
  minutos. El servidor leía esos archivos él mismo, para la marca del proyecto, sin límite. La
  0.1.17 y las versiones anteriores están afectadas, demostrado con el caso en la carpeta servida.
  Ahora el servidor lee `Cargo.toml`, `Cargo.lock` y los archivos de configuración de cargo solo
  cuando son archivos regulares, y antes de cada llamada de cargo mira `Cargo.toml`, `.cargo/config`
  y `.cargo/config.toml` desde la carpeta servida hasta la raíz, `Cargo.lock` y la carpeta de cargo:
  si uno de ellos es una tubería, un dispositivo o un socket, se responde con 501 y su motivo, y
  cargo no se ejecuta. Un `Cargo.toml` por encima de la carpeta servida pertenece ahora también a lo
  que el servidor vigila, así que un cambio suyo prepara el proyecto de nuevo. Una prueba pone una
  tubería en ocho lugares, con y sin la interfaz: 501 en segundos, un archivo de la carpeta
  entregado mientras tanto, y la página de nuevo sin la tubería, sin reinicio. Entre la mirada y la
  lectura un archivo aún puede cambiarse; para ese caso el guardián de abajo termina cargo con el
  servidor.
- **Ningún proceso de cargo sobrevive al servidor.** Hasta ahora solo un estado más nuevo del
  proyecto terminaba una llamada anterior de cargo. Ahora un guardián inicia cada llamada de cargo:
  `/bin/sh`, como líder de un nuevo grupo de procesos, inicia cargo en ese grupo y espera en una
  tubería del servidor; cuando la tubería se cierra, también porque se mató el servidor, mata su
  propio grupo y nada más. El guardián está antes que cargo, no mata ningún proceso por un número y
  usa solo lo que el shell trae incorporado, así que no se ejecuta ningún programa del `PATH` del
  servidor. Un estado más nuevo termina una llamada anterior cerrando esa tubería. Las pruebas
  retienen cargo en una tubería con nombre donde busca un workspace por encima del proyecto, con y
  sin la interfaz y con un `PATH` cuyos `cat`, `kill`, `sleep` y `sh` dejarían una marca, terminan
  el servidor con SIGKILL y no encuentran ningún proceso que este haya iniciado; un estado más nuevo
  deja un cargo esperando, no dos. De cinco mutaciones del guardián, cuatro hacen fallar una prueba,
  y una, en la que cargo hereda el extremo de lectura de la tubería, no cambia nada.

### Todavía no admitido en la 0.1.18

Todo lo listado para la 0.1.17 sigue valiendo, salvo lo que corrige esta versión. Un workspace con
miembros, una biblioteca a la que se llega por un enlace dentro de la carpeta servida y una
biblioteca nombrada con una ruta absoluta mientras la interfaz está activada responden 501.
`[lints]`, los flags para el compilador y el entorno que cargo fija para un paquete no se aplican y
responden 501 con su nombre. Se conoce un caso en el que un proyecto responde 200 donde `cargo run`
da otro valor: mientras la interfaz para programas está activada, un nombre que fija el `[env]` de
una configuración de cargo está ausente para `option_env!`, como decidió la 0.1.17, porque el
rechazo le diría a un programa lo que contiene la configuración.

Tres cosas que encontró la revisión del delta quedan abiertas para la próxima versión, y ninguna es
nueva. Un `include` en una configuración de cargo lleva a cargo a un archivo que Rusterpret no mira:
con una tubería o un dispositivo allí cargo espera, la página responde 503, el servidor sigue
respondiendo y no queda nada tras su final; con `/dev/zero` cargo lee sin fin, y su memoria no se
midió. Un archivo vigilado muy grande: con 400 MB como `.cargo/config.toml` la primera respuesta fue
500 tras 50 s a pesar del límite, cada una de las siguientes tardó 2.5 s y el servidor creció hasta
1,230 MB, porque lee y calcula el hash de ese archivo en cada petición; esto no se ejecutó con la
0.1.17. Y las carpetas de una fuente de directorio, donde una tubería como `Cargo.toml` de un
paquete retiene a cargo.

### Pruebas

Pruebas nuevas, cada una comparada con `cargo run` del mismo proyecto:

- flags en una configuración, en cuatro escrituras, con y sin la interfaz, cada uno rechazado con
  su nombre y respondido de nuevo después de quitar el archivo, y `build.target` para otra máquina;
- flags en el entorno del servidor, en cuatro variables, con y sin la interfaz, y
  `CARGO_BUILD_TARGET`;
- un enlace a una biblioteca de fuera, con un manifiesto no válido y con una tubería con nombre en
  su lugar;
- una dependencia de ruta de fuera cuyo manifiesto no es válido, con y sin la interfaz: el 501, y
  ninguna palabra del archivo en la respuesta, el registro o el mensaje de cargo;
- una biblioteca solo bajo `[dev-dependencies]`, y una solo bajo `[build-dependencies]`;
- una biblioteca con `#![feature(specialization)]` y una con `#![feature(rustc_attrs)]`;
- una biblioteca nombrada con una ruta absoluta, cambiada dos veces, rechazada mientras la interfaz
  está activada, y rechazada cuando la ruta lleva fuera;
- una biblioteca cuya versión cambia, hasta y después de que cargo escriba el archivo de bloqueo;
- `[lints]` en el `Cargo.toml` de la página y de una biblioteca, frente a `cargo run`, que se
  detiene con el lint: rechazado por HTTP y a través de `run` de la interfaz, respondido de nuevo
  sin la tabla, y no rechazado para una biblioteca solo para pruebas;
- `[patch]` en dos escrituras, una con un escape en su nombre, y `[replace]`, cada uno nombrando un
  manifiesto de fuera que no es válido, con y sin la interfaz, y `[patch]` en una configuración de
  cargo, frente a `cargo run`, que toma el parche;
- un proyecto con tres bibliotecas locales llamadas `patch`, `replace` y `lints`, con las tres
  palabras también como palabras clave, en un texto de varias líneas y bajo `[package.metadata]`,
  que responde como `cargo run`; y las tres tablas en 14 escrituras, como cabeceras, claves con
  puntos y tablas en línea, cada una rechazada, tres de ellas como workspace con miembros;
- `pthread`, `dl` y `util` nombradas por una página, para Linux y para la biblioteca estándar de
  macOS;
- `paths` en la configuración del proyecto y de la carpeta de cargo, cada una nombrando como
  manifiesto una tubería con nombre de fuera: 501 en pocos segundos y ningún proceso de cargo tras
  el final del servidor, y un cargo que se queda colgado en una tubería por encima del proyecto, que
  termina con el servidor;
- `rusterpret --version` y `-V`, que imprimen `rusterpret` y la versión y terminan con 0. Hasta la
  0.1.17 ambos imprimían la ayuda de uso.

Pruebas de la 0.1.17 que ahora indican también el lado nativo, escritas por el debugger: un módulo
encontrado dos veces (`E0761`) con la ejecución de cargo, un script de compilación del paquete de
la página que cargo ejecuta, los valores que cargo da para `CARGO_PKG_NAME`,
`CARGO_PRIMARY_PACKAGE` y `CARGO_PKG_VERSION`, y `cfg!(panic = "abort")` bajo el perfil. Dos
expectativas valen por plataforma desde la ejecución en un Mac: una biblioteca nombrada con
`+verbatim` enlaza de forma nativa en macOS y falla en Linux, y cargo pasa `-C split-debuginfo` en
macOS, que no actúa sobre un análisis. La segunda ejecución en un Mac, de la 0.1.17 publicada,
añadió dos: el enlazador de macOS solo advierte de un segundo `__rust_dealloc`, y el programa
imprime 11, donde en Linux no enlaza; y cargo nombra allí `DYLD_FALLBACK_LIBRARY_PATH` en lugar de
`LD_LIBRARY_PATH`. En ambas Rusterpret responde como antes, en la primera con 501. Las cuatro se
ejecutaron en Linux, también con la biblioteca estándar de macOS interpretada, y no en un Mac: si
`+verbatim` y `-C split-debuginfo=unpacked` pasan allí lo comprueba el debugger después de la
publicación.

### Medido

La 0.1.18 contra la 0.1.17 tal como se instala desde crates.io, por turnos, sobre el commit
`4f539ea` desde un worktree propio; las tablas están en [`BENCHMARKS.md`](BENCHMARKS.md).

- **Las páginas sin proyecto** no cambiaron más allá de lo que difieren las ejecuciones de un
  programa: una petición sin cambios, de 0.158 a 0.189 ms contra 0.159 a 0.187 ms; la primera
  petición tras editar una página de 196 líneas, de 36.0 a 37.3 ms contra 36.6 a 37.2 ms.
- **Un proyecto con un `Cargo.toml` arranca de 10 a 20 ms más tarde** y tarda otro tanto más tras un
  cambio de `Cargo.toml`: un arranque posterior tardaba de 283 a 298 ms y tarda de 300 a 310 ms. Una
  llamada más de cargo nombra las dependencias de ruta antes de resolver nada, y hay un shell
  alrededor de cada llamada.
- **Una petición sin cambios a un proyecto** tardó de 0.45 a 0.51 ms junto a 0.38 ms, porque el
  servidor preguntaba dos veces al sistema por cada archivo vigilado que falta. El commit `058c277`
  pregunta una vez. Solo se midió mientras otro agente compilaba: de 0.39 a 0.42 ms junto a los 0.39
  a 0.49 ms de la 0.1.17, una observación y no una comparación.
- **El formulario para un caso ya guardado** midió 0.03 ms más en las tres ejecuciones, de 0.425 a
  0.432 ms contra 0.390 a 0.411 ms. No se buscó su causa.

### Verificación de la 0.1.18

La revisión independiente del candidato `b1662c5` por otro hilo del desarrollador, que no escribió
el código (`research/2026-12-15-0.1.18-review/`): sus sondeos de las salidas de la carpeta servida,
del perfil, de los flags, de `[env]`, de programas nombrados en una configuración, de git y de otro
registry sin conexión y de `[lints]` en 18 escrituras resistieron, y 9 de sus 11 mutaciones del
código hicieron fallar una prueba. De las dos que pasaron, la de los nombres en Apple hace fallar la
prueba cuando se ejecuta con la biblioteca estándar de macOS, como la ejecuta el área
`foreign-target` de `testctl.py full`, y la otra convierte `-Zallow-features=` de cargo en
`-Zallow-features=x`, que sigue sin permitir ninguna feature que pida un manifiesto, de modo que no
cambia nada que una prueba pudiera ver. Su veredicto fue no publicar antes del caso de `paths`, que
la 0.1.18 corrige como se indica arriba.

El mismo hilo revisó después cada corrección. En `bd42a22` leyó el primer guardián y señaló dos
momentos en los que cargo no tenía ninguno, y programas tomados del `PATH`. En `fbe5b2c`, con el
guardián como es ahora, 17 sondeos aguantaron: ningún proceso quedó después de terminar el servidor
con KILL, TERM o INT, la tubería la tenían solo el servidor y el shell, y el código de salida y 70
MB de salida de cargo se transmitieron. La misma ronda encontró la tubería con nombre en el lugar de
un archivo de configuración, que retenía al propio servidor. En `ce9734a`, que lo corrige, nueve
sondeos aguantaron, cada una de seis mutaciones de las correcciones hizo fallar una prueba, y su
veredicto fue publicar (`research/2026-12-16-0.1.18-delta/`). No comprobado: un socket en el lugar
de un archivo así, la fuente de directorio con una tubería por la propia revisión, el caso por
encima de la carpeta servida contra la 0.1.17, `-C split-debuginfo` y `+verbatim` en un Mac, y el
instante entre la mirada a un archivo y su lectura.

`testctl.py full` pasó sobre `a4c6fd6`, en una copia aislada, con el cliente de referencia.
Ejecutadas, las dieciséis áreas: formato y lint del programa, del paquete de fuzzing y del invitado,
las 238 pruebas con 2 ignoradas, la página del playground, la comprobación con el TypeScript SDK
1.32.2, las pruebas con la biblioteca estándar de `aarch64-apple-darwin`, de las que se omiten dos
como antes, la ejecución aleatoria profunda con la semilla 1797446525 a lo largo de 20,000 rondas,
181 s de fuzzing para cada uno de los cuatro objetivos, en cada uno sin hallazgos en el presupuesto,
y el paquete. Tomado de una ejecución anterior: nada. Omitidos: Miri y Loom, que no tienen nada que
comprobar. Incompleto: nada. No hay ninguna programación configurada. Los comandos del README se
ejecutaron sobre `058c277`; después de ese commit solo cambiaron documentos. `mcp-publisher` 1.8.33
declaró válido `server.json`. El MCP Registry sigue listando la 0.1.16: la 0.1.17 no se inscribió
allí, porque el inicio de sesión para ello caducó sin confirmar.

### Publicación de la 0.1.18

Publicado el 2026-12-16: el commit `c22b783` con la etiqueta `v0.1.18` en el repositorio https://github.com/LEVOGNE/rusterpret, el release de esa etiqueta y la crate `rusterpret` 0.1.18 en crates.io. Todo se envió y se publicó desde la máquina Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-16-0.1.18/publication/`):

- El instalador de una línea del README, obtenido de GitHub, instaló `rusterpret` 0.1.18 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. Toda la ejecución tardó 15.4 segundos, la compilación 13.9 segundos, con una carga de 48 al empezar, por el trabajo de otros. El primer arranque del comando instalado tardó 15.2 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,211,616 bytes, 184 más que la compilación del checkout. No se investigó.
- Lo nuevo de esta versión, con el comando instalado: `rusterpret --version` y `-V` imprimieron `rusterpret 0.1.18`. Una copia del proyecto de la biblioteca local del clon nuevo de abajo, cuya página devuelve `cfg!(fast)`, respondió 200 con `false`. Con `rustflags = ["--cfg", "fast"]` bajo `[build]` de su configuración respondió 501 y nombró `build.rustflags`, donde `cargo run` del mismo proyecto imprimió `true`. Con `paths` en la configuración, con `[lints]` en `Cargo.toml` y con una tubería con nombre como `.cargo/config.toml` respondió cada vez 501 con el motivo, y tras retirar cada uno de nuevo 200 con `false`, sin reinicio. Tras el final del servidor no quedó ningún proceso de cargo.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.17, lo sustituyó por la 0.1.18 en 13.2 segundos, la compilación 12.5 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 15.0 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.17 quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando que instaló tiene 2,211,616 bytes, tantos como el instalado en un directorio vacío. Un primer intento de esta comprobación falló por su propio montaje, que instalaba la 0.1.17 con la toolchain por defecto de la máquina en lugar de la fijada.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup puso por defecto, y después `rusterpret` 0.1.18. 34.9 segundos en total, 13.0 segundos para la compilación. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 15.9 segundos, y `hello.rs` respondió `42`, luego `48`. El comando instalado allí tiene 2,215,112 bytes, 3,496 más que el instalado en un directorio vacío; tampoco se investigó.
- Un clon nuevo del repositorio, en `c22b783` con la etiqueta `v0.1.18`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` pasó en su primera ejecución, con 238 superadas y 2 ignoradas, en 102.8 segundos. Se ejecutó una vez.
- El README que crates.io muestra para la 0.1.18 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez. El MCP Registry lista la 0.1.16: ni la 0.1.17 ni la 0.1.18 están inscritas allí, porque el inicio de sesión con un código de dispositivo caducó sin confirmar y el token del repositorio no puede añadir el workflow que publicaría la entrada.

Aparte del almacén propio de cargo con las crates descargadas, no se cambió nada en la máquina fuera de los directorios de esta comprobación.

### Errores cometidos en la 0.1.18 y lo que enseñaron

- **Una medición sobre código que cambió bajo ella.** El benchmark compila el programa antes de cada
  ejecución, y el guardián se reescribió en el mismo checkout mientras la medición corría. Desde su
  segunda ejecución midió código que ninguna prueba había ejecutado, y se detuvo en la fase `crates`
  porque ese guardián mataba cargo de inmediato: un trabajo en segundo plano de un shell lee
  `/dev/null`, no la tubería. No se usa nada de esa pasada. Desde entonces una medición corre desde
  un worktree propio sobre un commit fijo, en el que no se edita nada, y su nota nombra ese commit.
- **Una ejecución que nadie esperaba.** La medición se inició separada, para que sobreviviera a la
  sesión. Se detuvo a los 46 minutos, nada despertó al desarrollador, y el trabajo estuvo parado 16
  horas con un servidor de la ejecución detenida todavía a la escucha. Desde entonces una ejecución
  larga es un comando en segundo plano del turno, cuyo final se notifica, y tras una interrupción el
  primer paso es buscar las ejecuciones y los procesos propios.

## 0.1.17 (2026-12-15)

La 0.1.17 ejecuta páginas cuyo proyecto nombra bibliotecas propias con `path`, el encargo del
propietario del 2026-12-05: cambiar solo una función de tu propia biblioteca, dejar la página sin
tocar, recargar y ver el resultado nuevo. La 0.1.17 se desarrolla y se prueba en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.16.

### Tus propias bibliotecas

Un proyecto puede nombrar bibliotecas debajo de su carpeta con un `path` relativo, y una biblioteca
así puede usar otra del mismo modo. Un cambio de una función de una biblioteca, de uno de sus
módulos o de un archivo de módulo que faltaba da el resultado nuevo en la siguiente petición y no
ejecuta cargo; véase [Tus propias bibliotecas](README.md#tus-propias-bibliotecas).

- **Cargo planifica, el proceso de análisis compila.** Cuando arranca el servidor, y cuando cambian
  `Cargo.toml`, `Cargo.lock` o un archivo de configuración de cargo, el plan de
  `cargo check --unit-graph` sobre la copia privada da a cada biblioteca local su edición, sus
  features, su perfil y sus dependencias, y `cargo check` prepara solo los crates de crates.io.
  Después el proceso de análisis compila él mismo cada biblioteca local, en el orden de sus usos, a
  través del mismo lector de archivos que la página, y se la pasa a la página con `--extern`.
- **Una biblioteca recibe un nombre nuevo en cada compilación.** El proceso de análisis pasa como
  `-C metadata` un valor aleatorio propio y un contador, así que un nombre de símbolo de una
  biblioteca local nunca representa dos contenidos distintos, y no puede ejecutarse ninguna
  traducción que el proceso de análisis guardó de una compilación anterior. Si una biblioteca se
  compila de nuevo se decide como para una página, por los archivos que leyó el compilador y los que
  buscó en vano: una biblioteca se compila de nuevo cuando cambiaron sus argumentos, uno de esos
  archivos, la compilación de una biblioteca que usa o los nombres que fija `[env]`, es decir, todo
  lo que entra en su resultado. La compilación de una biblioteca que usa se compara por su número,
  no por el nombre de su archivo.
- **Lo que guarda un proceso de análisis.** Las funciones y los statics de una biblioteca local, y
  las funciones de otros crates instanciadas con sus tipos, se traducen con la página y no se guardan
  entre preparaciones, como las de la página. Las funciones de biblioteca que guarda un proceso de
  análisis no crecen con los cambios de una biblioteca.
- **Por qué no `cargo check` de la biblioteca.** La sonda previa a todo código
  (`research/2026-12-05-local-library/probe.txt`) encontró dos fallos en ese camino. Cargo nombra
  un paquete de ruta por su lugar, no por su contenido, así que tras un cambio solo del cuerpo de una
  función los nombres de símbolo siguen iguales, y en la sonda se ejecutó la traducción guardada del
  cuerpo antiguo en 2 de 2 casos (hallazgo A). Y cargo decide por la hora de un archivo si lo
  comprueba de nuevo, así que un archivo cuya hora retrocedió no se comprobó (hallazgo B). Los dos
  tienen ahora una prueba.
- **Los argumentos son los de cargo.** Una prueba compara los argumentos de cada biblioteca con los
  que `cargo check -v` pasa a `rustc` para la misma unidad: con una feature activada y desactivada,
  las ediciones 2021 y 2024, y una biblioteca que usa otra biblioteca local. Cualquier diferencia
  hace fallar la prueba salvo `-C metadata`, `-C extra-filename`, `-C incremental`, las rutas de la
  salida y de `-L`, la ruta de la fuente y el formato de los mensajes, `-C linker=` y `-C strip=`,
  que no actúan sobre un análisis, y `--sysroot`, `-Zalways-encode-mir` y `-Zallow-features=`, que
  son de Rusterpret: como para un crate de crates.io añade `-Zalways-encode-mir` y el `--sysroot` de
  su biblioteca estándar preparada, y `-Zallow-features=` viene de la forma en que arranca cargo.
- **La página toma los ajustes de su paquete.** Los ajustes de la página vienen de la unidad de su
  paquete en el mismo plan, por la misma función que una biblioteca: `--cfg` de sus features,
  `--check-cfg`, `-C overflow-checks`, `-C debug-assertions` y las bibliotecas de crates.io. La
  prueba de arriba también los compara con `cargo check -v`, con un perfil que desactiva las
  comprobaciones de desbordamiento, las aserciones de depuración y la información de depuración.
  Hasta ahora una página se ejecutaba con comprobaciones de desbordamiento y aserciones de depuración
  dijera lo que dijera el perfil, así que `[profile.dev] overflow-checks = false` daba un pánico
  donde `cargo run` da el valor envuelto; esto vale para las páginas desde la 0.1.15.
- **Se rechaza `panic = "abort"`.** Un perfil con `panic = "abort"` se responde con 501, para una
  página y para una biblioteca local. De forma nativa un pánico termina entonces el proceso sin
  desenrollar, y ninguna prueba muestra que el intérprete haga lo mismo. Hasta ahora una biblioteca
  recibía `-C panic=abort` y la página no, así que `cfg!(panic = "abort")` difería entre ellas.
- **Una dependencia sin usar, como la trata cargo.** Cargo pasa a cada unidad
  `--force-warn=unused_crate_dependencies` junto con `--json=unused-externs-silent`. Con ese ajuste
  JSON el compilador no informa en absoluto de ese lint, leído en `report_unused_deps_in_crate` del
  compilador fijado, así que una biblioteca o una página con `#![deny(unused_crate_dependencies)]` y
  una dependencia que no usa compila de forma nativa. Rusterpret escribe sus mensajes como texto y no
  puede tomar ese ajuste; en su lugar limita el lint a `allow` en el compilador, para páginas y
  bibliotecas locales por igual, lo que bajo `deny` y `forbid` da la respuesta de `cargo run`. Los
  dos ajustes de cargo quedan fuera de la comparación anterior. La corrección vale también para
  páginas con dependencias de crates.io: desde la 0.1.15 una página así respondía 500.
- **`describe`** nombra las bibliotecas locales bajo `dependencies.libraries`, cada una con su
  nombre de crate, su carpeta, sus argumentos y las bibliotecas locales que usa, también en el
  esquema que anuncia la herramienta. Mientras la interfaz está activada, las rutas de los argumentos
  se enmascaran como en los mensajes de cargo.
- **Cuenta toda respuesta sobre un archivo.** Cuando el compilador pregunta si un archivo existe y
  recibe que sí sin leerlo, como en `mod a;` con `a.rs` y `a/mod.rs`, ese archivo también es ahora
  una de las fuentes de la página o de la biblioteca. Hasta ahora una página conservaba el error
  `E0761` después de quitar `a/mod.rs`, hasta que cambiaba otro archivo; esto vale para las páginas
  desde antes de la 0.1.15. Una respuesta, sea resultado o diagnóstico, depende de los archivos de
  cada biblioteca compilada para ella, así que el diagnóstico de una biblioteca desaparece cuando
  cambia un archivo de una biblioteca compilada antes que ella. Una carpeta cuenta como la cuenta el
  compilador: su lector de archivos pregunta `path.exists()`, a lo que una carpeta responde que sí,
  así que una carpeta `part.rs` junto a `part/mod.rs` da `E0761` como de forma nativa, donde hasta
  ahora la respuesta era 200, también para las páginas desde la 0.1.16, y se ve cuando esa carpeta
  se quita. Cargo mismo no ve una carpeta así, porque los archivos de sus huellas son archivos:
  `cargo run` sobre un destino compilado antes conserva el programa viejo, y una compilación nueva
  da `E0761`.
- **Un script de compilación que aparece después.** La existencia de `build.rs` y de `src/lib.rs`
  en la carpeta del paquete de la página y de cada biblioteca local se vigila como los manifiestos,
  porque cargo los encuentra sin una línea en un manifiesto. Un `build.rs` escrito mientras el
  servidor funciona prepara de nuevo las dependencias y se rechaza con 501; nada de él se ejecuta.
- **Un proceso de análisis detenido no deja nada.** Las bibliotecas compiladas de un proceso de
  análisis están en una carpeta propia en la caché, y el servidor la elimina cuando detiene el
  proceso. Cada compilación deja allí una biblioteca y un archivo de dependencias; hasta ahora se
  quedaba el archivo de dependencias de cada compilación anterior, porque el compilador lo llama
  `mylib-<name>.d` y la eliminación buscaba `libmylib-<name>.d`.
- **Un asignador global en cualquier parte del programa.** Si el programa tiene un
  `#[global_allocator]` se pregunta a cada crate del programa, como lo pregunta el compilador
  (`has_global_allocator` de cada crate, leído en `inject_allocator_crate` del compilador fijado), y
  ya no solo a la página. Un asignador que cuenta, en una biblioteca local o en un crate de
  crates.io, se ejecuta ahora como uno en la página. Hasta ahora se omitía en silencio: la página
  respondía `12345 0` donde `cargo run` da `12345 1`, y para un crate de crates.io esto valía desde
  la 0.1.15. Dos asignadores globales en el programa, o un `#[alloc_error_handler]` junto al de la
  biblioteca estándar, dan el error del compilador con sus palabras, que el compilador solo emite
  donde enlaza un programa y por tanto no cuando compila una biblioteca. Un asignador de otro crate
  cuyas funciones llegan sin MIR se responde con un 501 que nombra el crate.
- **Se rechaza una función que el cargador ejecuta antes o después de `main`.** Un static que pone
  una función en una sección que ejecuta el cargador del sistema, como
  `#[used] #[link_section = ".init_array"]` tal como lo escribe el crate `ctor`, hace que la función
  se ejecute de forma nativa antes de `main`, o después con `.fini_array`. Rusterpret nunca la
  ejecutó: una prueba respondió `0` donde `cargo run` imprime `5`, en silencio, desde la 0.1.0.
  Ahora un static así en la página, en una biblioteca local o en un crate de crates.io se responde
  con un 501 al preparar la página, que nombra la sección, el static y el crate. Se pregunta al
  compilador por el atributo (`link_section` de `codegen_fn_attrs`), no por el texto. Las secciones
  son las que ejecuta un programa nativo de la toolchain fijada, probadas una a una contra
  `cargo run`: `.preinit_array`, `.init_array` y `.init_array.<n>` antes de `main`, `.fini_array` y
  `.fini_array.<n>` después, las tablas que lee el cargador (`DT_PREINIT_ARRAY`, `DT_INIT_ARRAY`,
  `DT_FINI_ARRAY` en `elf.h`). `.ctors` y `.dtors` no se ejecutan con el enlazador de la toolchain
  (`rust-lld`), así que siguen permitidas y responden como de forma nativa, igual que cualquier otra
  sección, como `.data.mine`. En macOS se rechazan `__mod_init_func` y `__mod_term_func`; esa lista
  todavía no está comprobada en un Mac. Los crates de la toolchain quedan fuera, porque la propia
  biblioteca estándar pone en Linux una función en `.init_array` para leer los argumentos del
  proceso.
- **Se rechazan el ensamblador, las funciones desnudas y los nombres de símbolo fijos.** Un
  `global_asm!`, una función desnuda (`#[unsafe(naked)]` con `naked_asm!`) y un `asm!` en cualquier
  parte del código de la página, de una biblioteca local o de un crate de crates.io se responden con
  501 al preparar la página, y también una función o un static exportados con un nombre de símbolo
  fijo mediante `#[no_mangle]` o `#[export_name]`. El texto del ensamblador no se lee: con
  `.pushsection .init_array` pone una función antes de `main` como lo hace un static, y el
  compilador lo ensambla también donde el código nunca se llama; la revisión delta encontró una
  página que respondía `1` donde `cargo run` imprime `51`. Un nombre de símbolo fijo ocupa de forma
  nativa el lugar de una función de la biblioteca de C:
  `#[no_mangle] pub extern "C" fn getpid() -> i32 { 4242 }` hace que `std::process::id()` dé `4242`
  bajo `cargo run`, donde Rusterpret respondía con el número de su proceso, y `_init`, `_fini` o
  `main` ni siquiera enlazan. No decide ninguna lista de símbolos, porque sería distinta para cada
  plataforma y cada biblioteca de C. Se pregunta al compilador: el tipo `GlobalAsm` de una
  definición, la marca de las funciones desnudas y el nombre de símbolo en `codegen_fn_attrs`, y el
  ensamblador en línea en el MIR de cada función; los crates de la toolchain quedan fuera. Un `asm!`
  al que llega la página se nombra con su línea, como antes. Todo esto fue así probablemente desde
  la 0.1.0; no se reprodujo con una versión anterior. Lo mismo vale para una función o un static
  marcados a mano con `#[rustc_std_internal_symbol]`, como `__rust_dealloc` solo, que de forma
  nativa detiene al enlazador con un símbolo duplicado y que el intérprete tomaba por una función
  del asignador; las funciones que `#[global_allocator]` crea con esa marca se reconocen por su
  expansión y siguen permitidas.
- **Se rechaza una biblioteca nativa que la toolchain no nombra.** Una biblioteca que la página, una
  biblioteca local o un crate de crates.io nombran con `#[link(name = …)]` se carga de forma nativa,
  y el cargador ejecuta sus inicializadores antes de `main`, cosa que Rusterpret nunca hizo. Se
  responde con 501 al preparar la página, nombrando la biblioteca y el crate, salvo que un crate de
  la toolchain nombre la misma biblioteca en la misma ejecución (`native_libraries` del compilador);
  la toolchain de esta versión nombra en Linux `gcc_s`, `util`, `rt`, `pthread`, `m`, `dl` y `c`
  (`rustc --print native-static-libs`), lo que cubre las seis que nombra allí el crate `libc`. El
  propio crate `libc` tiene un script de compilación y por eso se rechaza desde la 0.1.15. Solo se
  permite la clase que usa la toolchain: ninguna clase o `dylib`, en Apple también `framework`
  cuando la toolchain nombra el mismo framework, y ningún modificador. `kind = "static"`,
  `raw-dylib`, `link-arg` y cualquier modificador, como `+whole-archive` o `+verbatim`, se rechazan
  con el nombre y la clase, también para `c`: de forma nativa `cargo run` se detiene con «could not
  find native static library `c`».
- **En macOS esa regla es más estricta que el programa nativo.** La toolchain de macOS no nombra
  `util`, `pthread` ni `dl`, que un Mac enlaza a través de su biblioteca del sistema, así que un
  crate que nombra una de ellas recibe allí un 501; `rt` no existe en un Mac. Visto con la
  biblioteca estándar de macOS interpretada en Linux, no en un Mac.
- **Las advertencias de una biblioteca que se reutiliza.** Una biblioteca compilada antes y
  reutilizada trae sus advertencias en cada preparación, en `diagnostics` de la respuesta y de
  `describe` y en el registro del servidor, como `cargo run` las muestra cada vez. Hasta ahora solo
  llegaban con la compilación. Los límites de la 0.1.16 para los diagnósticos, 1,000 entradas y
  128 KiB de JSON, valen para la página y sus bibliotecas juntas, donde los 128 KiB valían para cada
  compilación por separado.

Lo que responde 501, todavía no admitido: un workspace con miembros, una biblioteca nombrada con una
ruta absoluta, una biblioteca a la que se llega por un enlace dentro de la carpeta servida y una
biblioteca que ni el proyecto ni otra biblioteca local usan como dependencia normal.

### El entorno que cargo da a un paquete

Cuando cargo compila un paquete, fija variables como `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`,
`CARGO_MANIFEST_DIR` y `CARGO_CRATE_NAME` (`fill_env` en la fuente del cargo fijado), y las
variables de `[env]` de su configuración. Hasta ahora una página de un proyecto o una biblioteca
local que preguntaba por una de ellas con `option_env!` recibía `None`, y con `env!` un diagnóstico,
donde `cargo run` da el valor; bajo `cargo test` el servidor las heredaba de cargo, así que las
pruebas no lo veían. Ahora el análisis mira tras la expansión de las macros por qué variables
preguntó la página o la biblioteca, y una variable de esa lista, o un nombre que
`cargo config get env` da para la configuración vigente, se responde con un 501 que la nombra. La
lista contiene cada variable que `cargo check -vv` muestra para una unidad de biblioteca, entre
ellas la ruta de búsqueda de las bibliotecas dinámicas (`LD_LIBRARY_PATH` en Linux, el nombre de
`dylib_path_envvar` en cargo), y `CARGO_MAKEFLAGS`, que fija el jobserver de cargo; una prueba lee
las variables de `cargo check -vv` y falla en cada una que no se responde con 501. Hasta ahora estas
dos respondían con el valor del servidor. Una página sin `Cargo.toml` recibe `None`, como con
`rustc` solo. Mientras la interfaz para programas está activada, los nombres de `[env]` no se
preguntan y una variable así falta, como con `rustc` solo: un 501 diría a un programa qué nombres
fija la configuración del desarrollador. Los servidores de las pruebas arrancan sin ninguna variable
heredada de cargo. Esto vale para las páginas desde la 0.1.15.

### Los argumentos de la entrada para el MCP Registry

El propietario ordenó el 2026-12-05 que Rusterpret se inscriba en el MCP Registry oficial, con los
argumentos que él fijó. `server.json` da ahora al programa tres argumentos: la palabra fija `mcp`,
la carpeta como argumento posicional con el valor por defecto `.`, que es la carpeta en la que el
cliente inicia el servidor, y el puerto como argumento con nombre `--port` con el valor `0`. Hasta
la 0.1.16 el puerto eran dos argumentos posicionales.

- **Una opción y su valor pueden ser un solo argumento.** El esquema del registro describe un
  argumento con nombre como `--flag={value}`, un cliente como VS Code pasa nombre y valor como dos
  argumentos, y la documentación del registro escribe `--port 8080`. Por eso Rusterpret acepta
  ambas formas: cada argumento que empieza por `--` y contiene un `=` se parte en el primer `=` en
  nombre y valor, igual para `serve`, `mcp` y `playground`. Hasta ahora `--port=0` terminaba con la
  ayuda de uso y el código de salida 2. Una opción sin valor no admite ninguno: `--api=true` sigue
  terminando con la ayuda de uso.
- **La prueba inicia el programa como dice la entrada.** `registry_entry_and_plugin_stay_in_step`
  comprueba la forma de los tres argumentos y que la entrada no nombra ningún `runtimeHint`, e
  inicia el programa real dos veces con la línea de órdenes construida a partir de la entrada: con
  una carpeta absoluta y `--port` y `0` como dos argumentos, y con el valor por defecto `.` en la
  carpeta del sitio y `--port=0` como un solo argumento. Cada vez pregunta a `about` por la carpeta
  y la dirección, escribe una página y la obtiene. `an_option_and_its_value_may_be_one_argument`
  muestra la partición para `--analysis-limit=30`, para un valor que contiene un `=`
  (`--host=first=second`), para una carpeta con un `=` en su nombre, que sigue siendo un solo
  argumento, y para `playground --sessions=1`.
- **Cada parte del guardián se quitó una vez:** la versión de arriba de la entrada y la del paquete
  cambiadas, la línea `mcp-name:` cambiada en un README, `--port` renombrado en la entrada, el
  valor por defecto de la carpeta eliminado, un `runtimeHint` añadido, y la partición quitada del
  analizador, hecha en el último `=` o hecha para cada argumento. Cada vez falló una prueba
  (`research/2026-12-05-0.1.17/registry/mutations.txt`).
- **Comprobado, no enviado.** `server.json` no tiene ningún error frente al esquema que nombra,
  2025-12-11, con `jsonschema` 4.25.1, y `mcp-publisher validate` 1.8.21 del registro respondió que
  es válido (`research/2026-12-05-0.1.17/registry/validate.txt`). Para la 0.1.17 no se envió nada
  antes de su publicación: una entrada describe una versión publicada. El propietario inscribió él
  mismo la 0.1.16, con los argumentos de esa versión, el 2026-12-06.
- **Una regla para cada publicación.** La `version` de `server.json` avanza con cada publicación, y
  después de `cargo publish` vienen `mcp-publisher publish` y la comprobación de que el registro
  muestra la nueva versión. El procedimiento de publicación de `CONTRIBUTING.md` tiene ahora ese
  paso.

### Todavía no admitido en la 0.1.17

Todo lo listado para la 0.1.16 sigue valiendo, salvo lo que corrige esta versión. Tres cosas que
cargo da a un paquete de forma nativa todavía no llegan a una página ni a una biblioteca local, y
la versión siguiente toma las tres de las propias llamadas de cargo al compilador:

- **`[lints]` en `Cargo.toml`.** Los niveles no se aplican: `dead_code = "deny"` da un error de
  forma nativa y aquí una respuesta.
- **Los rustflags de una configuración y del entorno** se omiten en silencio. Un `--cfg fast` en los
  rustflags de `[build]` vale de forma nativa para cada unidad y aquí para ninguna, así que
  `cfg!(fast)` es falso, como en la 0.1.15.
- **El entorno que cargo fija para un paquete,** ahora respondido con 501 como arriba.

Una biblioteca local no puede activar una característica inestable del compilador con
`#![feature]`: el compilador responde `E0725`, como para un crate de crates.io, porque ambos se
compilan con `-Zallow-features=`. Una página sí puede activarla, como de forma nativa con la nightly
fijada.

El crate `libc` tiene un script de compilación y se rechaza, y con él todo crate que depende de él,
que son muchos. La 0.1.18 no lo cambia, porque allí los scripts de compilación siguen cerrados;
ejecutarlos como código nativo declarado corresponde a la serie 0.4.x.

### Seguridad

Los rechazos de la 0.1.15 valen también para las bibliotecas locales: un script de compilación, una
macro procedimental, una característica inestable de cargo que pide `cargo-features`, también en el
`Cargo.toml` de una biblioteca local, una característica inestable del compilador activada con
`#![feature]`, y toda fuente salvo crates.io y una ruta relativa debajo de la carpeta servida. La
0.1.15 decía que cargo rechaza cualquier `cargo-features`; solo rechaza las inestables, y una que ha
estabilizado, como `edition2024`, la acepta, como de forma nativa. La ruta de una biblioteca se
resuelve a través de sus enlaces y debe estar en la carpeta servida, y una biblioteca a la que lleva
un enlace dentro de la carpeta servida se rechaza antes de que se ejecute cargo. Mientras la
interfaz para programas está activada, se rechaza una biblioteca debajo de un nombre con punto, el
compilador lee los archivos de una biblioteca solo donde llega la interfaz, y un rechazo no nombra
ningún paquete de una biblioteca local. Un paquete que `[patch]` o `[replace]` toma de una carpeta
se rechaza como antes, también cuando está en la carpeta servida: una biblioteca local es solo un
paquete que un manifiesto del proyecto nombra con `path`.

### Pruebas

54 pruebas nuevas:

- una opción y su valor como un solo argumento con `=`, como arriba;
- la aceptación del propietario: solo cambia el cuerpo de `Counter::next`, tres veces, con el mismo
  nombre y la misma firma, y cada respuesta es igual a `cargo run`; la página queda sin tocar y cargo
  se ejecuta una vez;
- lo mismo por la HTTP API, MCP sobre HTTP y MCP sobre la entrada estándar, con `write` de la
  biblioteca y `run`;
- un archivo de una biblioteca cuyo contenido cambió y cuya hora retrocedió al año 2000;
- dos bibliotecas a través del servidor y de `cargo run`: edición 2021 con las features `loud` y
  `quiet` y `strsim` de crates.io, edición 2024, la feature activada y desactivada, un
  desbordamiento, un pánico y el valor temporal de un `if let` que las dos ediciones descartan en
  momentos distintos (`213` y `123`), diez entradas cada una;
- los argumentos de cada biblioteca y los ajustes de la página frente a `cargo check -v`, como arriba;
- una biblioteca que usa otra biblioteca local con una feature y con `strsim`, cambiada tres veces
  sola, frente a `cargo run`, y una página que nombra la biblioteca interior sin declararla, lo que
  falla con `E0433` como de forma nativa;
- un módulo de una biblioteca que falta en la primera petición y se escribe después;
- una biblioteca exterior cuyo diagnóstico nombra una función que le falta a la interior, y luego
  solo la interior corregida, frente a `cargo run`;
- una biblioteca compilada antes de que una configuración fijara un nombre de `[env]` por el que
  pregunta, que se compila de nuevo y responde 501;
- un workspace con miembros y uno sin paquete, con y sin la interfaz;
- una biblioteca local que es una macro procedimental, cuyo control muestra que `cargo check` la
  ejecuta, y una cuyo manifiesto pide `cargo-features`;
- mientras la interfaz está activada, una biblioteca debajo de un nombre con punto y una detrás de un
  enlace que sale de la carpeta servida;
- una biblioteca que incluye un archivo con punto: sin la interfaz responde como `cargo run`, con la
  interfaz al compilador no se le muestra el archivo y la respuesta no contiene nada de él;
- una biblioteca nombrada con una ruta absoluta;
- una biblioteca que activa `#![feature(rustc_attrs)]`, lo que `-Zallow-features=` rechaza;
- una página bajo `#![deny(unused_crate_dependencies)]` y una biblioteca bajo `#![forbid(...)]` del
  mismo lint, cada una con una dependencia que no usa, frente a `cargo run`, sin diagnóstico en la
  respuesta y sin advertencia en el log;
- la carpeta de las bibliotecas de un proceso de análisis que el servidor detuvo en el límite de un
  análisis mientras una compuerta retenida lo frenaba;
- una biblioteca que mete un módulo, lo saca y lo vuelve a meter con otro cuerpo, el caso de la
  revisión independiente, y después lo mismo con `#[path]`, con `include_str!`, con un archivo de
  módulo que falta al principio, y en una biblioteca interior bajo una exterior, cada paso frente a
  `cargo run`;
- cambios aleatorios de los tres módulos de una biblioteca (un cuerpo, un módulo metido o sacado, un
  archivo quitado o escrito, un estado anterior otra vez), con una semilla fija en `quick` y una
  nueva en `full`, cada paso frente a `cargo run`;
- seis cambios de una biblioteca, tras los cuales el proceso de análisis guarda tantas funciones de
  biblioteca como tras la segunda preparación;
- `mod a;` con `a.rs` y `a/mod.rs`, y luego `a/mod.rs` quitado, en una biblioteca y junto a una
  página;
- un `build.rs` escrito después en una biblioteca y en el paquete de la página, cuyo archivo de
  marca no aparece, y el control de que `cargo check` lo ejecuta;
- una biblioteca a la que se llega por un enlace dentro de la carpeta servida, con y sin la
  interfaz;
- `cargo-features = ["edition2024"]`, que cargo acepta;
- `env!` y `option_env!` para variables de cargo en una página y en una biblioteca, con y sin la
  interfaz, y una página sin `Cargo.toml` que no ve ninguna;
- los límites conocidos de esta versión: `[lints]` con `dead_code = "deny"` y `--cfg fast` de los
  rustflags de `[build]`, cada uno vigente de forma nativa y no aquí;
- una página bajo `overflow-checks = false` y otra bajo `debug-assertions = false` en el perfil, y
  dos bajo un perfil con `opt-level`, donde cargo deja un ajuste al valor por defecto del nivel y la
  página lo recibe escrito, frente a `cargo run`; las dos bibliotecas de la prueba de arriba se
  ejecutan una vez más bajo `opt-level = 2` sin comprobaciones de desbordamiento;
- `panic = "abort"` en el perfil de un proyecto con solo una página y de uno con una biblioteca
  local;
- un nombre de `[env]` de la configuración de la carpeta de cargo por el que preguntan una página y
  una biblioteca: 501 sin la interfaz, ausente con ella;
- una página cuyo paquete llama a su biblioteca un `cdylib`, que se ejecuta con las features de esa
  unidad, y el mismo paquete como macro procedimental, que se rechaza;
- mientras la interfaz está activada, `env!` y `option_env!` para un nombre que fija `[env]` y para
  un nombre que nada fija, en una página y en una biblioteca: el estado, el cuerpo y los diagnósticos
  son iguales byte por byte, salvo el nombre;
- dos páginas en dos procesos de análisis, retenidas juntas en la compuerta, y dos cambios de su
  biblioteca, tras cada uno de los cuales ambas responden de nuevo;
- una función genérica, un método genérico, un const, dos statics y un tipo con `Drop` de una
  biblioteca, cada uno cambiado solo y luego de vuelta, frente a `cargo run`;
- un destino de biblioteca del paquete de la página que una ruta con `..` pone fuera de su carpeta,
  lo que responde 501 y no escribe nada fuera;
- un asignador global que cuenta, en una biblioteca local y en un crate de prueba de la fuente de
  directorio, contra `cargo run`, y dos asignadores globales en el programa, de la página y una
  biblioteca y de una biblioteca y un crate de crates.io, y un `#[alloc_error_handler]` en una
  página, cada uno de los cuales da el error del compilador, como de forma nativa;
- cada variable que `cargo check -vv` muestra para una unidad de biblioteca, y `CARGO_MAKEFLAGS`,
  por las que pregunta una página y que se responden con 501;
- cinco compilaciones de una biblioteca, una de ellas con un error, tras las cuales su carpeta
  contiene una biblioteca y un archivo de dependencias;
- una carpeta `part.rs` junto a `part/mod.rs` en una biblioteca y junto a una página, contra un
  compilador recién iniciado, y la carpeta quitada de nuevo;
- una biblioteca con una advertencia y tres cambios solo de la página, cada uno contra `cargo run`,
  con la misma entrada en `run` y `describe` y la advertencia en el registro cada vez, y lo mismo
  con una biblioteca interior con una advertencia bajo una exterior sin ella;
- 400 advertencias de una biblioteca y 400 de la página, que comparten el espacio de 128 KiB;
- una función en `.init_array` de la página, en `.preinit_array` de una biblioteca local, en
  `.init_array.00200` de un crate de prueba de la fuente de directorio y en `.fini_array` de la
  página, cada una de las cuales se ejecuta de forma nativa y aquí se rechaza, y un static en
  `.data.mine` y otro en `.ctors`, que responden como `cargo run`;
- un `global_asm!` que pone una función en `.init_array`, una función desnuda que hace lo mismo con
  `naked_asm!` y un `asm!` en una función que nadie llama, cada uno en la página y en una biblioteca
  local, los dos primeros también en crates de prueba de la fuente de directorio, un `global_asm!`
  con una sección vacía en la página, y `getpid` bajo `#[no_mangle]` en la página, en una biblioteca
  local y en un crate de prueba, cada uno contra `cargo run`, y `_init` bajo `#[no_mangle]` y bajo
  `#[export_name]` en una página, que de forma nativa no enlazan; todos se responden con 501;
- `#[link(name = "z")]` en la página y en una biblioteca local, respondido con 501, y un crate de
  prueba de la fuente de directorio que nombra las seis bibliotecas de `libc` en Linux y responde
  como `cargo run`;
- `c` de la clase `static`, con y sin `+whole-archive`, y `c` con `+verbatim` en una página, y `m`
  de la clase `static` en una biblioteca local, cada una rechazada, y `c` como `dylib` y sin clase,
  que responden como `cargo run`;
- `__rust_dealloc` solo bajo `#[rustc_std_internal_symbol]` en una página, que de forma nativa es un
  símbolo duplicado y aquí se rechaza;
- un nombre de símbolo fijo que aparece en una biblioteca local, se mantiene tras un cambio de la
  página y desaparece de nuevo, y uno en un crate de crates.io a lo largo de tres cambios de la
  página, que la comprobación guardada de ese crate encuentra de nuevo cada vez;
- una página que escribe ella misma `__rust_alloc` de la biblioteca estándar bajo
  `#[rustc_std_internal_symbol]`, que de forma nativa no enlaza y se responde con 501;
- mientras la interfaz está activada, una biblioteca que incluye un archivo de un crate de crates.io
  por su ruta, tras lo cual la configuración toma ese crate de una copia de la fuente de directorio:
  la primera carpeta ya no es una cuyas fuentes se pueden mostrar, mientras los argumentos de la
  biblioteca siguen iguales, así que la biblioteca se compila de nuevo solo por esa comparación y no
  se le muestra el archivo;
- una biblioteca exterior sobre una interior cuyo nombre sigue igual en cada compilación, mediante
  un interruptor de las pruebas, con tres cambios de la interior, contra `cargo run`;
- las trece páginas de la revisión delta (arrays y slices, punteros a funciones y punteros crudos,
  `dyn`, closures, constantes, statics, un valor local de hilo, `#[track_caller]`, `Drop`, `Clone`,
  un crate de crates.io, un enum) sobre los estados de una biblioteca cuyos tipos cambian su tamaño
  y su disposición, cada página contra `cargo run`, una vez con un nombre nuevo en cada compilación
  y otra con un nombre fijo: seis estados en `quick`, los once en `full`.

Cambiado: las dos pruebas de una dependencia de ruta dentro de la carpeta servida chocan ahora con
el rechazo del script de compilación de su biblioteca, que nombran; la prueba de `[patch]` desde una
carpeta espera el mensaje nuevo. Sin su protección, la prueba de la dependencia sin usar falla (la
respuesta es 500), la prueba del proceso de análisis detenido falla (la carpeta se queda), y las
pruebas de los hallazgos A y B fallan en la 0.1.16, que rechaza la biblioteca. La comparación con
`cargo check -v` encontró los dos ajustes de cargo para dependencias sin usar. Las correcciones
tras la revisión independiente se omitieron cada una en una compilación propia, y la prueba de cada
una falló: diez protecciones en `research/2026-12-05-local-library/results/mutations-delta.txt`, y
las dos del nombre nuevo en `mutations-f1.txt` al lado. Allí la forma antigua de nombrar no cambia
por sí sola ninguna respuesta, porque no se guarda nada de una biblioteca; sin las dos protecciones
fallan las cinco pruebas, cuatro de ellas pruebas de respuestas, y el recuento de funciones
guardadas falla cuando solo falta la segunda. Las correcciones de la revisión delta se omitieron
del mismo modo, cada una en una compilación propia:
`research/2026-12-05-local-library/results/mutations-delta2.txt`.

### Medido

Los números se midieron en la máquina de pruebas Linux con `measure.py` el 2026-12-05 de 21:27 a
22:11, sobre el commit `14eee82`, con una carga de 0.12 a 1.96, tras el reinicio de la máquina a las
05:31 de ese día; cada espera a una máquina tranquila alcanzó su umbral. El benchmark, los primeros
arranques y las fases `pause` y `pages` se ejecutaron por turnos contra `rusterpret` 0.1.16 tal como
se instala desde crates.io, y las fases `interface` y `crates` se ejecutaron después por turnos
contra él. Tras la medición, el commit `1ab95cf` cambió cómo se lee la línea de órdenes, una vez al
arrancar el programa; no se repitió ninguna fase por eso. Los números están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método, y la salida en bruto está en
`research/2026-12-05-0.1.17/measurement/`.

- **Las páginas responden como en la 0.1.16.** Cada línea del benchmark menos dos se solapó con el
  rango de la 0.1.16: la respuesta con un diagnóstico quedó justo por debajo, de 10.29 a 10.35 ms
  frente a 10.36 a 10.56 ms, y la comparación nativa del proceso de prueba justo por encima. Cinco
  de los once programas de prueba respondieron por debajo del rango de la 0.1.16 como páginas
  preparadas, y los otros seis se solaparon con él.
- **La primera petición tras un cambio de una página pequeña tarda de 0.1 a 0.2 ms más,** de 6.805 a
  7.335 ms frente a 6.650 a 7.231 ms en las cuatro vías de la interfaz, con los dos programas por
  turnos: cada preparación comprueba ahora la página en busca de lo que el intérprete no ejecutaría
  como lo hace el programa nativo. Una página de 196 líneas se solapó con el rango de la 0.1.16 por
  cada vía.
- **Un arranque sobre un proyecto con `strsim` y un cambio de su `Cargo.toml` tardan unos 10 ms
  más,** del 3 al 4 por ciento: de 273.82 a 285.10 ms frente a 267.21 a 272.82 ms para un arranque
  posterior, y de 273.18 a 276.23 ms frente a 263.63 a 264.40 ms para un cambio de `Cargo.toml`, con
  tres programas por turnos el 2026-12-06 a las 04:21. Un servidor sin la interfaz pide ahora a
  cargo la tabla `env` de su configuración, un proceso más de cargo en cada preparación de las
  dependencias. Una compilación del mismo código sin esa llamada tardó de 263.32 a 271.56 ms y de
  262.06 a 265.42 ms (`measurement/crates-three-04-21/`). La llamada se queda en la 0.1.17, porque
  sin ella una página que pide un nombre de `[env]` recibiría otro valor que con `cargo run`; un
  cambio de la página no la paga.
- **Una instalación nueva en Linux** tardó de 45.8 a 48.2 segundos de instalación única, frente a
  46.0 a 48.4 segundos para la 0.1.16, de ellos la descarga de la toolchain de 19.4 a 21.0 s; el
  primer arranque tardó de 14.4 a 14.6 s. Es la tercera pasada de esa fase, el 2026-12-06 de 04:12 a
  04:16: la primera encontró una descarga lenta y tenía su carpeta de resultados dentro del
  checkout, donde la toolchain salió 24.7 MB mayor, y la segunda se ejecutó junto a la compilación
  de otro proyecto con una carga de hasta 7.46. `measure.py` se detiene ahora cuando su carpeta de
  resultados está dentro del checkout.
- **El programa es 201,040 bytes mayor,** 2,146,264 bytes frente a 1,945,224 bytes de la 0.1.16 tal
  como se instala, un 10.3 por ciento; la compilación que se midió, antes del último cambio del
  código, tenía 2,141,872 bytes.

La biblioteca local, que la 0.1.16 no sirve, se midió aparte. En la máquina Linux (AMD Ryzen 9
3950X, 16 núcleos, 32 hilos, 60 GiB de memoria) el 2026-12-05 de 21:14 a 21:16 con una carga de 0.7
a 1.2, compilaciones release, 40 peticiones de cada tipo, una tras otra, cada cambio escrito justo
antes de su petición, con `research/2026-12-05-local-library/probe.py`. El código de la 0.1.17 tal
como se midió se pone junto a `e8ab26d`, la misma versión antes de los rechazos del ensamblador, de
los nombres de símbolo fijos, de las bibliotecas nativas y de las marcas de la biblioteca estándar
(`results/*-0.1.17.txt` y `results/*-e8ab26d.txt`):

| Del cambio a la respuesta | 0.1.17 mediana | p95 | `e8ab26d` mediana | p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, petición sin cambios | 0.5 ms | 0.7 ms | 0.4 ms | 0.6 ms |
| `project/`, cambio de una función de la biblioteca | 16.3 ms | 18.3 ms | 16.4 ms | 20.2 ms |
| `project/`, cambio de la página | 10.0 ms | 10.3 ms | 9.8 ms | 10.3 ms |
| `project/`, cambio de `Cargo.toml`, con cargo | 202.0 ms | 210.6 ms | 202.2 ms | 208.0 ms |
| una biblioteca de 400 funciones, la página llama a 200: cambio de una función | 100.6 ms | 112.5 ms | 100.1 ms | 111.1 ms |
| la misma, cambio de la página | 18.5 ms | 19.2 ms | 18.5 ms | 19.6 ms |
| una página con `pxfm` 0.1.30 (3,715 KiB de Rust), cambio de la página | 9.0 ms | 12.7 ms | 8.9 ms | 9.9 ms |
| una página con `linux-raw-sys` 0.12.1 (16,495 KiB), cambio de la página | 8.4 ms | 9.3 ms | 9.1 ms | 9.9 ms |

- **Qué cambió desde la medición anterior a F1.** Medido en `9c837b1`, un cambio de la biblioteca
  tardaba 12.5 ms y un cambio de la página 5.2 ms. Ahora tardan unos 16 y 10 ms, porque desde la
  corrección de F1 no se guarda nada de una biblioteca local: cada preparación traduce de nuevo lo
  que la página usa de la biblioteca, también cuando solo cambió la página. Con una biblioteca de
  400 funciones de las que la página llama a 200 son unos 100 ms para un cambio de la biblioteca y
  18.5 ms para un cambio de la página. `e8ab26d` ya da estas cifras, así que las comprobaciones
  añadidas después no cuestan nada medible.
- **La comprobación de cada crate se guarda por crate.** La primera versión de las comprobaciones
  pedía en cada preparación el MIR de cada función de cada crate fuera de la toolchain: un cambio de
  la página con `pxfm` tardaba 39.6 ms en lugar de 9.0 ms, y con `linux-raw-sys` 18.0 ms en lugar de
  8.9 ms (`results/check-without-cache.txt`). Desde entonces el proceso de análisis guarda el
  resultado de cada crate bajo su hash de crate y vuelve a comprobar un crate solo cuando el hash
  cambia, lo que una biblioteca local hace en cada compilación; la página se comprueba cada vez.
  `pxfm` y `linux-raw-sys` son los crates más grandes de la caché local de cargo sin script de
  compilación y sin dependencias.
- **La primera petición tras un arranque paga esa comprobación una vez.** Con `pxfm` tardó 315.8 y
  317.3 ms frente a 276.9 y 277.4 ms antes de las comprobaciones, la mediana de 15 arranques en dos
  rondas, y con `linux-raw-sys` 265.7 y 265.9 ms frente a 260.6 y 260.0 ms (`results/start-*.txt`).
- **Memoria** a lo largo de 1,000 cambios de una función de la biblioteca de 400 funciones, en la
  misma compilación (`results/memory.txt`): el servidor creció de 33,780 a 34,756 KiB, el proceso de
  análisis de 105,348 KiB a 133,768 KiB tras 100 cambios y a 135,212 KiB tras 1,000. Crece unos
  28 MB en los primeros 100 cambios y apenas después; la causa de esa subida no se investigó. Las
  funciones de biblioteca que guarda el proceso de análisis se quedaron en 980, y ninguna respuesta
  fue errónea. El mismo escenario a lo largo de 100 cambios, ejecutado uno tras otro con la
  compilación de release de `e8ab26d`, el estado anterior a las comprobaciones de la revisión delta,
  y con 0.1.17 (`results/memory-e8ab26d.txt`, `results/memory-0.1.17.txt`, carga de 0.4 a 1.1): el
  proceso de análisis creció de 104,264 a 135,296 KiB con `e8ab26d` y de 98,492 a 134,236 KiB con
  0.1.17. La subida ya existía antes de las comprobaciones y de su caché, y 0.1.17 no la cambia.

### Verificación de la 0.1.17

- 224 pruebas en `tests/acceptance.rs`, todas en Linux, y 2 que allí se ignoran y que ejecuta
  `measure.py`: el benchmark y la ejecución de resistencia. 54 de las 224 son nuevas.
- `uv run --no-project testctl.py full` pasó en una copia aislada del commit `b5f6c3d`, con
  `RUSTERPRET_REFERENCE` fijado y con la carpeta de caché de la copia vaciada antes, de modo que
  cada prueba encontró un primer arranque. Ejecutado: formato y lint del programa, del paquete de
  fuzzing y del paquete del invitado, las 224 pruebas, las mismas pruebas con la biblioteca estándar
  de macOS interpretada en Linux (222 pasaron, 2 se dejaron fuera, cada una con su motivo), la
  prueba de la página en Node (40 comprobaciones), la comprobación con el cliente oficial de
  TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución aleatoria profunda con
  la nueva semilla 1797364875 y 20,000 rondas, en la que las trece páginas de la revisión delta se
  ejecutaron en once estados, tres minutos de fuzzing para cada uno de los cuatro objetivos (nada
  encontrado en ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido:
  Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico ni ningún `UnsafeCell`
  en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice. Se
  ejecutó el 2026-12-15, después de mezclar `main` con la grabación del playground del propietario;
  una ejecución sobre `30823ad` había pasado el 2026-12-06. Desde `b5f6c3d` solo cambiaron los
  changelogs y el informe de `research/`.
- Una primera ejecución de `full`, sobre `9e20259`, falló en el área de la biblioteca estándar de
  macOS: tres de las pruebas nuevas valían solo para Linux. Dos ejecutan allí ahora una contraparte
  para macOS, un static en `__DATA,__mod_init_func` o `__DATA,__mod_term_func`, que se rechaza, y la
  biblioteca `rt`, que la toolchain de macOS no nombra; la tercera compara con `cargo check -v` para
  el destino y allí se deja fuera con su motivo. Con la regla para las secciones de macOS quitada
  del programa, la primera de ellas falla. Todas las demás áreas de esa ejecución pasaron.
- Una revisión independiente leyó los candidatos de la biblioteca local en varias rondas, con casos
  propios y sin cambiar el código, y el hilo coordinador leyó después cada corrección; lo que
  encontraron se nombra en las secciones de arriba, cada cosa con su prueba. Las trece páginas de la
  revisión delta se conservan como pruebas en `tests/lab/`.
- Cada protección que nombran «Pruebas» y la sección de la entrada para el MCP Registry se quitó una
  vez a mano, y cada vez falló una prueba (`mutations-*.txt` en
  `research/2026-12-05-local-library/results/`, y `research/2026-12-05-0.1.17/registry/`).
- La medición se ejecutó como se describe arriba; todas sus ejecuciones están en
  `research/2026-12-05-0.1.17/measurement/` y `research/2026-12-05-local-library/results/`.
- Cada comando de la tabla «Qué se ejecutó realmente» del README se ejecutó el 2026-12-06 con el
  programa del commit `e222cae`, cuyo código es el final, y dio el resultado que nombra la tabla
  (`research/2026-12-05-0.1.17/readme/`). Aparte de los campos `libraries` y `page` que `describe`
  lleva ahora, las respuestas de las páginas, de los formularios, de la interfaz y del playground
  son iguales a las de la 0.1.16.
- El hilo coordinador inició a mano por MCP la compilación de release del código final el
  2026-12-06, con la línea de órdenes de la entrada en las dos grafías y puertos propios en lugar de
  `0`: `mcp <folder> --port <port>`, y `mcp . --port=<port>` en la carpeta del sitio. Cada vez el
  servidor nombró la 0.1.17, `about` nombró la carpeta, `write` creó una página y `GET /?x=21`
  respondió 200 con `42`; `mcp . --api=true` terminó con la ayuda de uso y el código de salida 2.
- No ejecutado: nada en un Mac, entre ello la aceptación del primer crate externo allí, que el orden
  del 2026-12-05 pone primero; un cliente en Linux; el plugin instalado desde GitHub.
- El propietario escribió el 2026-12-15 que ninguna versión espera ya su autorización. La 0.1.17 la
  esperaba desde el 2026-12-05 y se publicó ese día; la entrada en el MCP Registry sigue a la
  publicación.

### Publicación de la 0.1.17

Publicado el 2026-12-15: el commit `58c0f9d` con la etiqueta `v0.1.17` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.17 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-05-0.1.17/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.17 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 13.4 segundos, la compilación 12.5 segundos. El primer arranque del comando instalado tardó 15.3 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 2,146,520 bytes, 256 más que la compilación en el checkout. Eso no se investigó.
- Una biblioteca local, con el comando instalado: una copia de `research/2026-12-05-local-library/project/` del clon nuevo de abajo. `rusterpret serve` preparó las dependencias en 214 ms antes de imprimir su dirección y respondió `1`; después de que `self.start + 1` pasara a ser `self.start + 2` en `mylib/src/lib.rs`, con la página intacta y sin reiniciar, respondió `2`. `cargo run` del mismo proyecto imprimió `2`, y `1` con la biblioteca como antes.
- La línea de órdenes de la entrada para el MCP Registry, con el comando instalado: `rusterpret mcp . --port=0` en ese proyecto, consultado por su entrada estándar, nombró la versión 0.1.17, y `about` nombró la carpeta y una dirección con un puerto elegido por el sistema. `run` de `/` respondió 200 con `1`; tras `write` de `mylib/src/lib.rs` con `self.start + 2`, `run` respondió 200 con `2`, `describe` nombró las dependencias `ready` con la biblioteca `mylib`, y un `GET` en la dirección de `about` respondió `2`. `rusterpret serve` con `--api=true` terminó con la ayuda de uso y el código de salida 2.
- Una página con un static en `.init_array`, servida por el comando instalado: 501 con "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page".
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.16, lo sustituyó por la 0.1.17 en 15.1 segundos, la compilación 14.1 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 23.0 segundos, mientras la máquina estaba con una carga de hasta 18, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.16 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando así instalado tiene 2,146,520 bytes, tantos como el instalado en un directorio vacío.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup hizo predeterminada, y después `rusterpret` 0.1.17. 58.4 segundos en total, 12.6 segundos para la compilación. El instalador de rustup volvió a indicar que el directorio personal no era el del usuario, y siguió. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.7 segundos, y `hello.rs` respondió `42`, después `48`. El comando instalado allí tiene 2,150,344 bytes, 3,824 más que el instalado en un directorio vacío; eso tampoco se investigó.
- Un clon nuevo del repositorio, en `58c0f9d` con la etiqueta `v0.1.17`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` se superó en su primera ejecución, con 224 superadas y 2 ignoradas, en 102.9 segundos. Se ejecutó una vez.
- El README que crates.io renderizó para la 0.1.17 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez, seguido de `<`.

Aparte del almacén propio de cargo para los crates descargados, nada fuera de los directorios de esta comprobación cambió en la máquina.

### Errores cometidos en la 0.1.17 y lo que enseñaron

- **Una marca hecha de lo que se leyó la vez anterior es una predicción.** El primer candidato
  nombraba una biblioteca por sus argumentos, su primer archivo y los archivos que había leído cuando
  se compiló la vez anterior. La revisión independiente metió un módulo, lo sacó y lo volvió a meter
  con otro cuerpo: la tercera compilación no había leído el módulo, así que la cuarta recibió el
  nombre de la segunda, y la página respondió `10` donde `cargo run` da `20`. Regla: un nombre que
  debe representar un contenido nunca se deriva de una suposición sobre lo que se leerá; es nuevo en
  cada compilación, y lo leído decide solo si se compila.
- **Un nombre tomado por una identidad.** Las traducciones que guarda un proceso de análisis se
  encuentran por el nombre de símbolo, y el nombre de símbolo de un paquete de ruta no cambia con su
  contenido. Una biblioteca de crates.io no podía mostrarlo, porque otra versión cambia su nombre.
  Regla: lo que una caché encuentra por nombre necesita un nombre que cambie con lo que contiene.
- **Un ajuste contado como formato que no era solo formato.** La primera comparación con
  `cargo check -v` dejó fuera `--force-warn=unused_crate_dependencies` como parte del formato de
  los mensajes. La revisión independiente pidió una prueba con `#![deny(unused_crate_dependencies)]`,
  y falló: el ajuste decide si un crate compila, y lo hacía para páginas desde la 0.1.15. Regla: lo
  que cargo pasa al compilador puede cambiar el comportamiento también donde parece un formato de la
  salida, así que un ajuste solo queda fuera de una comparación cuando una prueba muestra que
  dejarlo fuera no cambia nada observable.
- **«De una carpeta» no es «nombrado con `path`».** La primera versión tomaba por biblioteca local
  todo paquete sin fuente en `cargo metadata`, también uno que `[patch]` toma de una carpeta, y la
  prueba de `[patch]` respondía con el código parcheado. Regla: decide lo que el proyecto declara,
  no lo que les falta a los metadatos.
- **Una pregunta sobre el programa, hecha a la página.** Si el programa tiene un asignador propio se
  preguntaba solo a las funciones de la página, así que el asignador de una biblioteca se omitía en
  silencio. Regla: una propiedad del programa entero se pregunta a cada crate del programa, del modo
  en que la pregunta el compilador.
- **Lo que da un paso lo da también cuando su resultado se reutiliza.** Una biblioteca reutilizada
  devolvía su archivo y sus fuentes, pero no sus advertencias, así que lo que un programa sabía de
  su código dependía de si una biblioteca se había compilado de nuevo. Regla: un resultado
  reutilizado trae todo lo que trajo la primera compilación, también sus mensajes.
- **Nunca se preguntó qué se ejecuta antes de `main`.** Desde la 0.1.0 una página se ejecuta desde
  su punto de entrada, y nadie preguntó qué ejecuta un programa nativo antes de `main` o después. Un
  static en `.init_array` daba una respuesta falsa en silencio, en una página igual que en una
  biblioteca. Regla: todo lo que un programa nativo hace fuera de las funciones que se llaman forma
  parte de las preguntas ante un tipo nuevo de código, el cargador igual que el asignador.
- **Se cerró un camino, no se respondió la pregunta.** Para la función en `.init_array` se rechazó
  el único camino conocido para ejecutar código antes de `main`, un static, y quedó sin respuesta la
  pregunta de qué más puede poner código allí: la revisión delta encontró `global_asm!`, funciones
  desnudas y nombres de símbolo fijos en menos de una hora. Regla: cuando se encuentra un tipo de
  diferencia silenciosa, se enumeran desde la fuente todos los caminos hacia ella antes de cerrar el
  primero.
- **Una prueba tras un `cd` fallido se ejecuta en la carpeta compartida.** Tres veces una prueba se
  ejecutó en la carpeta que comparten los hilos en lugar de en la suya: una página del hilo de
  revisión, el archivo que escribe `rustc -Zls` cuando falla y un `cargo run` que compiló allí el
  proyecto. Cada vez había fallado un `cd` delante, y el shell inicia cada orden en la carpeta
  compartida. Regla: una prueba nombra cada ruta de forma absoluta y da a cargo `--manifest-path`,
  nunca un `cd` delante.
- **La carpeta de resultados estaba dentro del checkout.** `CONTRIBUTING.md` dice que los resultados
  de `measure.py` van fuera de él; la pasada de la 0.1.17 los escribió directamente en `research/`.
  La instalación nueva allí salió con dos componentes más, 24.7 MB, y las fases `install` y `crates`
  se ejecutaron otra vez. Regla: `measure.py` se detiene cuando su carpeta de resultados está dentro
  del checkout, y la salida en bruto se copia después a `research/`.
- **Una prueba nueva nunca se ejecutó para macOS antes de `full`.** `quick` ejecuta las pruebas solo
  para Linux, así que tres pruebas que nombran una sección de ELF, las bibliotecas de Linux o un
  control nativo se encontraron con la biblioteca estándar de macOS por primera vez en la ejecución
  de `full` sobre el candidato, y la regla para las secciones de macOS no tenía ninguna prueba.
  Regla: una prueba que nombra algo de la plataforma, una sección, una biblioteca nativa o un
  control nativo, se ejecuta una vez con `RUSTERPRET_TARGET=aarch64-apple-darwin` cuando se escribe.
- **Una protección ocultó la pérdida de otra.** Con el nombre nuevo en cada compilación, todas las
  pruebas siguieron en verde cuando se retiró la regla para los argumentos de tipo en lo que guarda
  un proceso de análisis; solo con un nombre fijo fallaron 17 de 143 comparaciones de la revisión
  delta. Regla: cada capa de una defensa recibe una prueba que la ejecuta sola.

## 0.1.16 (2026-12-05)

La 0.1.16 da a un agente tres cosas que necesita para manejar Rusterpret a través de la interfaz, la
primera prioridad que fijó el propietario el 2026-12-04. Las advertencias y los diagnósticos del
compilador llegan como datos, cada uno con su archivo, línea, columna, nivel, código y texto, y con la
versión preparada de la página a la que pertenece. Los tipos que puede tener un parámetro de una
página se dicen antes de la primera página, en las instrucciones del servidor MCP, en el prompt
`new-page` y en las descripciones de `describe` y `run`. Y un enlace que crea una página no contiene
`..` en su destino, de modo que ningún movimiento lo saca de la carpeta servida, lo que cierra el
caso S3 de la revisión de la 0.1.15. Una revisión independiente del primer candidato encontró cuatro
cosas más, corregidas aquí: un enlace duro que una página creaba de un enlace podía contener `..`, la
regla de los parámetros prometía enteros de 128 bits que el punto de entrada rechazaba, el compilador
escribía un archivo para un tipo largo en su carpeta de trabajo, también en la 0.1.15, y los datos
tenían un límite de número pero ninguno de tamaño. La 0.1.16 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.15.

### Advertencias y diagnósticos como datos

Hasta la 0.1.15 las advertencias de una página que el compilador aceptaba iban a la salida de error
estándar del servidor y no llegaban a ninguna respuesta, y el diagnóstico de una página que no
compilaba era un texto. Ahora `run`, `get` y `evaluate` llevan un miembro `diagnostics` junto a
`body`, y `describe` también lo lleva, por la API HTTP, por MCP sobre HTTP y por MCP sobre la entrada
estándar por igual:

```json
{"version":1,"items":[{"level":"warning","code":"unused_variables","message":"unused variable: `unused`","file":"index.rs","line":2,"column":9,"end_line":2,"end_column":15,"notes":[{"level":"note","message":"`#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default"},{"level":"help","message":"if this is intentional, prefix it with an underscore"}]}],"truncated":false,"omitted":0}
```

- **Qué contiene una entrada:** el nivel (`error` o `warning`), el código (el lint, como
  `unused_variables`, o el código del error, como `E0308`), el mensaje, el lugar del primer tramo
  principal con línea y columna contadas desde 1 como las cuenta `rustc --error-format=json`, y las
  notas y la ayuda del compilador como texto. Ningún campo contiene una línea del fuente.
- **Qué versión:** `version` es el contador que llevan `X-Rusterpret-Version` y la `version` de
  `describe`. Una petición que encuentra la página preparada, o que espera una preparación que inició
  otra petición, recibe las mismas entradas sin un segundo análisis. `evaluate` no tiene estado
  preparado, así que sus entradas llegan sin versión.
- **Cuántas:** como máximo 1,000, con 128 KiB en total como máximo tal como se escriben en JSON,
  contados con el codificador que escribe la respuesta, y cada mensaje y cada nota de 4,096 bytes de
  JSON como máximo, cortados en un carácter con el número de bytes omitidos al final. Después
  `truncated`, y `omitted` cuenta las entradas omitidas. Una página con 10,000 advertencias responde
  con las primeras en menos de 1 MB; una página con 1,000 advertencias de 100,000 caracteres cada
  una, que escribió la revisión y que dio 100 MB en una sola respuesta del primer candidato, responde
  con 127,879 bytes. Con `"`, `\`, un carácter de control o `é` en lugar de las letras, que JSON
  escribe más largos, una respuesta de la API HTTP ocupó como máximo 259,050 bytes y una de MCP sobre
  HTTP, que escribe el resultado dos veces, como máximo 772,073 bytes. Los límites se aplican donde
  se crean las entradas, en el proceso de análisis. La primera corrección contaba los bytes del
  texto, y la nueva revisión obtuvo con caracteres de control respuestas de 1.8 MB por la API HTTP y
  de 3.8 MB por MCP.
- **Lugares fuera de la carpeta servida:** un archivo dentro de ella se nombra por su ruta allí. Un
  archivo de fuera se nombra con un marcador, `<toolchain>` para los fuentes de la biblioteca
  estándar, `<cache>`, `<copy>` y `<cargo-home>` como en los mensajes de cargo desde la 0.1.15, y
  `<outside>` para cualquier otro.
- **El texto se queda.** El compilador escribe su texto como antes, y el texto de `body`, del
  navegador y de la salida de error estándar del servidor es el texto de la 0.1.15, byte a byte, salvo
  un texto de más de 256 KiB y un tipo largo, más abajo. El
  proceso de análisis entrega cada diagnóstico al emisor de antes y anota los datos a su lado, así
  que el compilador se ejecuta una sola vez.
- **El orden** es el orden en que el compilador informó las entradas. Entre funciones distintas puede
  cambiar de una preparación a la siguiente, como ocurre de forma nativa: en seis ejecuciones de
  `rustc` sobre los mismos dos archivos, una dio las advertencias de dos funciones en otro orden.
- **Una macro de otro crate:** para un error dentro de ella, las entradas nombran el lugar dentro de
  la macro, como hace `rustc --error-format=json`, y el texto nombra el lugar de la llamada.

### El texto de un diagnóstico

- **Como máximo 128 KiB tal como los cuenta JSON.** El proceso de análisis guarda el texto de los
  diagnósticos de una preparación hasta 128 KiB tal como lo escribe JSON, escapes incluidos, y lo
  termina con una línea que dice cuántos bytes se omitieron.
  Eso vale para `body`, para `report` y para la salida de error estándar del servidor. Hasta la
  0.1.15 el texto no tenía límite: la página de la revisión escribía 100 MB. Con el primer candidato,
  que también daba las entradas sin límite de tamaño, la revisión midió hasta 805 MB de memoria para
  el servidor y sus procesos de análisis; con los dos límites la misma página usó como máximo 141 MB
  en una compilación de depuración.
- **Ningún archivo para un tipo largo.** Cuando un tipo es demasiado largo para una línea, el
  compilador lo escribía entero en un archivo `rusterpret_source.long-type-<hash>.txt` en la carpeta
  de trabajo del proceso de análisis, que es la carpeta servida cuando el servidor se inicia allí,
  también con la interfaz, y nombraba el archivo en una nota. Así era en la 0.1.15. El análisis se
  ejecuta ahora con `-Zwrite-long-types-to-disk=no`, no escribe ningún archivo, y el diagnóstico da
  el tipo entero. El informe que el compilador escribe sobre un error interno propio,
  `rustc-ice-<time>-<process>.txt`: el hook que lo escribe ante un pánico del compilador solo lo
  instala `rustc_driver::main`, que Rusterpret no llama, pero el informe de los errores diferidos
  toma su ruta en `compiler_entrypoint`, que Rusterpret sí llama, de la carpeta de trabajo si no está
  fijado `RUSTC_ICE=0`. El proceso de análisis se inicia con él. Leído en el código fuente, y no se
  provocó ningún error interno.

Los lints se ejecutan dentro de la consulta `analysis` del compilador, antes de que Rusterpret reciba
el programa, según se lee en el código fuente del compilador fijado, commit `5f4effd57`. El nombre de
un lint es privado del crate del compilador que contiene los diagnósticos; Rusterpret lo toma de la
forma JSON propia del compilador para el diagnóstico.

### Los tipos de los parámetros antes de la primera página

`run` y `post` aceptan enteros de hasta 64 bits, `bool`, `&str` y `Option<&str>`. Hasta la 0.1.15
un agente lo
aprendía del 501 de su primera página con otro tipo: en la aceptación del 2026-12-04 Claude Code
escribió `Option<String>` y lo corrigió después de la respuesta. Ahora las instrucciones del servidor
MCP, el prompt `new-page` y las descripciones de `describe` y `run` llevan la regla, hecha con el
mismo texto que la respuesta 501, así que las dos no pueden diferir. La skill del plugin no la
repite, porque solo llega a Claude Code con el plugin. El primer candidato decía «integer types», y
la revisión encontró que `u128` e `i128` responden con 501; la regla dice ahora «up to 64 bits», y
una prueba recorre cada borde: los tipos enteros de hasta 64 bits, `bool`, `&str`, `&'static str` y
`Option<&str>` se ejecutan, mientras que `u128`, `i128`, `String`, `Option<String>`, `Option<u8>`,
`char`, `f64` y `&mut str` responden con 501. `&mut str` se aceptaba antes, y nada mostraba que un
cambio del argumento funcione como de forma nativa.

### Un enlace que crea una página no contiene `..`

Un enlace que crea una página tiene que llevar a la carpeta servida cuando se crea. Un destino con
`..` llevaba fuera en cuanto la página movía el enlace, o una página o la interfaz movían la carpeta
que lo contenía, y solo el muro en cada acceso rechazaba lo que estaba fuera. Ahora una página no
puede crear un enlace cuyo destino contenga `..`, en ninguna escritura que el sistema lea igual:
`x/../y`, `./..`, `..` al final, varias barras. La petición termina con 501, donde Rust nativo crea
el enlace. Un destino relativo sin `..` baja desde la carpeta del enlace, y un destino absoluto nombra
un solo lugar, así que un enlace de una página no lleva fuera de la carpeta servida después de ningún
movimiento. Un enlace duro que una página crea de un enlace recibe la misma comprobación, porque copia
el enlace con su destino: la revisión creó un enlace duro del enlace del desarrollador `a/up → ../c`
en la raíz de la carpeta, donde llevaba fuera enseguida. Rusterpret rechaza un nombre que ya existe
con `EEXIST`, como Rust nativo, antes de enlazar nada. Cuando el origen es un enlace, lee y comprueba
su destino antes de crear nada, así que un enlace con `..` no deja ninguna entrada. Después enlaza el
origen bajo un nombre propio
que empieza por un punto, en la misma carpeta, que con la interfaz activa no alcanza ni una página
ni la interfaz, comprueba esa entrada, cuyo destino no puede cambiar, y solo entonces la enlaza bajo
el nombre que pidió la página. La primera corrección comprobaba la entrada con su nombre definitivo
después de crearla, y la nueva revisión hizo que una página la renombrara en ese momento: uno de
1,000 intentos pasó la comprobación. Una segunda ronda de esa revisión cambió los permisos de la
carpeta en un bucle, de modo que el nombre con punto se podía crear pero no eliminar, y encontró de
92 a 108 de ellos abandonados, entre ellos enlaces con `..`; ahora no se crea ningún enlace así, y un
nombre con punto que no se puede eliminar se nombra en el log del servidor con el error del sistema.
Un enlace del desarrollador que una página mueve puede llevar
fuera después, y el muro rechaza cada acceso a través de él.

- **También cerrado:** un destino con `..` a través de una carpeta que todavía no existe. Una página
  creaba `x/../..` antes de que existiera `x`, lo que pasaba la comprobación porque el destino no
  llevaba a ninguna parte, creaba `x`, y el enlace llevaba fuera sin ningún movimiento. Una prueba de
  la 0.1.15 hacía exactamente eso, y lo esperaba.
- **Lo que se queda:** un enlace que crea el desarrollador u otro programa puede contener `..`, y un
  enlace de una página puede pasar a través de él. Una prueba crea `a/b/d → ../../c`, deja que una
  página cree `a/b/p → d/x.txt` y mueva `a/b` a la raíz de la carpeta; entonces `p` lleva fuera a
  través de `d`, y cada acceso a través de él se rechaza, por la página, por la interfaz y por una
  petición, como antes.
- **No adoptado:** rechazar que una página mueva un enlace, como hace `move` de la interfaz. Con la
  regla no protege nada más, y rompería lo que funciona de forma nativa: un enlace sustituido de una
  vez con `fs::rename`. Rechazar también el movimiento de una carpeta que contiene un enlace con `..`
  exigiría recorrer toda la carpeta antes de cada movimiento, y una segunda petición podría aun así
  crear un enlace en ella entre el recorrido y el movimiento.

### El primer crate a través de la interfaz

La aceptación del primer crate externo a través de la interfaz, `write` de la página cambiada y `run`
con `1` y luego `3` por la API HTTP, por MCP sobre HTTP y por MCP sobre la entrada estándar, se
ejecuta como prueba desde la 0.1.15. Su `describe` comprueba ahora también los diagnósticos de la
versión preparada.

### Pruebas

170 pruebas. Nuevas:

- las advertencias y los diagnósticos como datos por la API HTTP, por MCP sobre HTTP y por MCP sobre
  la entrada estándar, comparados cada vez con `rustc --error-format=json` de los mismos archivos: una
  advertencia, tres advertencias en dos archivos después de un cambio, dos ejecuciones y un `get` que
  reutilizan la preparación con las mismas entradas y la misma versión, un error de tipos, dos errores
  con notas sobre la biblioteca estándar, y `evaluate` sin versión;
- una segunda petición que espera la preparación que inició la primera, con las mismas entradas y la
  misma versión;
- el texto de un diagnóstico y de una advertencia frente al texto que dio la 0.1.15 para los mismos
  archivos;
- una página con 10,000 advertencias;
- un módulo tomado con `#[path]` de un fuente de la biblioteca estándar, cuyos lugares se nombran con
  `<toolchain>`, y en la prueba del fuente de una dependencia un módulo tomado de `strsim`, cuyas 25
  advertencias nombran `<outside>`;
- la regla de los parámetros en las instrucciones, en el prompt `new-page` y en las descripciones de
  `describe` y `run`, por las tres vías, frente al texto de la respuesta 501;
- enlaces con `..` en ocho escrituras, dos nombres que terminan en dos puntos, y un enlace de una
  página a través de un enlace del desarrollador que un movimiento vuelve hacia fuera;
- enlaces duros que una página crea de enlaces del desarrollador: con `..` en la raíz de la carpeta y
  en una subcarpeta, con un destino absoluto fuera, y con un destino dentro sin `..`, que funciona;
- cada tipo de parámetro que nombra la regla o que queda justo fuera de ella, cada uno ejecutado o
  rechazado;
- un tipo largo en un diagnóstico, con y sin la interfaz, tras el cual la carpeta servida no contiene
  ningún archivo nuevo;
- la página de la revisión con 1,000 advertencias de 100,000 caracteres por las tres vías, y un error
  de 400,000 caracteres, cada respuesta por debajo de 1 MiB;
- un mensaje que nombra un archivo de la carpeta de caché, que los datos dan como `<cache>/…`;
- `"`, `\`, un carácter de control y `é` en una nota de 30,000 caracteres, 300 veces, por las tres
  vías, cada respuesta por debajo de 1 MiB con sus entradas contadas;
- 1,000 enlaces duros de un enlace con `..` mientras una página renombra su nombre en un bucle,
  ninguno de los cuales se crea, y siete enlaces duros sobre nombres que existen o no, respondidos
  como de forma nativa;
- un enlace duro que sigue a un enlace (`AT_SYMLINK_FOLLOW`), que enlaza el archivo, comparado con
  Rust nativo;
- 300 enlaces duros de un enlace con `..` y 300 de un archivo mientras una página cambia los permisos
  de su carpeta en un bucle, tras lo cual ningún nombre con punto es un enlace y cada uno que queda
  está en el log.

Cambiado: la prueba de S3 de la 0.1.15 crea sus enlaces como el desarrollador y comprueba que una
página recibe 501 para ellos; la prueba de un enlace que crea una página mientras una lectura está
detenida espera el 501; `files.rs` recibe de la prueba el enlace hacia arriba de su caso 27, como
enlace del desarrollador, y usa destinos absolutos en su caso 28. La prueba de un `Cargo.toml` creado,
cambiado y eliminado contaba las líneas del log justo después de una respuesta, mientras que la línea
que contaba se escribe después de liberar el estado; ahora espera la línea. Falló una vez en `quick`
mientras se construía la 0.1.16, sin un cambio del código que prueba.

Cada prueba nueva falla frente a una compilación a la que le falta su protección: entradas solo para
la petición que preparó, sin versión, sin límite, sin marcadores, la ruta de un archivo de fuera en
lugar de `<outside>`, sin marcadores en un mensaje, un emisor de texto que omite la línea sobre
`--explain`, una copia antigua de la regla en las instrucciones, sin regla en el prompt, la
comprobación de `..` solo en la primera parte del destino, sin comprobación de un enlace duro,
`&mut str` aceptado, enteros de 128 bits aceptados, los tipos largos escritos en un archivo, y cada
uno de los tres límites en bytes elevado, los límites contados en bytes del texto en lugar de JSON,
la comprobación de un enlace duro después de recibir su nombre, la comprobación del origen de un
enlace duro antes de crear nada, y la línea del log sobre un resto.

### Medido

Los números se midieron en la máquina de pruebas Linux con `measure.py` el 2026-12-05 de 16:42 a
17:34, sobre el commit `a97e2db`, cuyo programa es el publicado, con una carga de 1.17 a 4.47, tras
un reinicio de la máquina a las 05:31 de ese día. El benchmark, los primeros arranques y las fases
`pause` y `pages` se ejecutaron por turnos contra `rusterpret` 0.1.15 tal como se instala desde
crates.io. Durante el benchmark una ejecución de Miri de otro agente ocupó un procesador más o menos.
Los números están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método, y la salida en bruto está en
`research/2026-12-05-0.1.16/measurement/`.

- **Las páginas responden como en la 0.1.15.** Cada línea del benchmark se solapó con el rango de la
  0.1.15; la respuesta con un diagnóstico quedó en su extremo superior, de 10.45 a 10.64 ms frente a
  10.34 a 10.47 ms.
- **Las cuatro vías de la interfaz:** en la pasada, de 17:15 a 17:20, la primera petición tras un
  cambio de la página pequeña tardó de 20.3 a 25.8 ms; cada ejecución posterior, y los dos programas
  uno junto al otro, tardaron unos 7 ms. La fase midió el guardado y la petición juntos. En la fase
  `install` de la misma pasada el guardado de un archivo pequeño tardó 19.7 ms en la mediana en su
  primera ejecución y 0.15 ms en las dos siguientes; la propia fase `interface` no los separó. Ahora
  lo hace, y una ejecución con la separación dio de 6.7 a 7.6 ms para la página pequeña, de ello de
  0.1 a 0.5 ms para el guardado. Por qué un guardado tardó unos 20 ms en esa ventana no está
  determinado.
- **Un proyecto con `strsim`:** en una ejecución de la fase a solas a las 19:20, los arranques
  posteriores tardaron de 259 a 265 ms y un cambio de `Cargo.toml` de 260 a 263 ms, como en la
  0.1.15, y un cambio de la página de 6.88 a 7.23 ms, frente a 7.03 a 7.08 ms. En la pasada, en la
  ventana del guardado lento, un cambio de la página tardó de 22.0 a 24.8 ms.
- **Una instalación nueva en Linux** tardó de 46.0 a 48.4 segundos de instalación única, frente a
  42.9 a 44.3 segundos para la 0.1.15, de ello la descarga de la toolchain de 20.6 a 22.6 s; el
  primer arranque tardó de 14.3 a 14.6 s.
- **El programa es 63,760 bytes mayor,** 1,945,056 bytes frente a 1,881,296 bytes de la 0.1.15 tal
  como se instala, un 3.4 por ciento.

### Verificación de la 0.1.16

- 170 pruebas en `tests/acceptance.rs`, todas en Linux, y 2 que allí se ignoran y que ejecuta
  `measure.py`: el benchmark y la ejecución de resistencia.
- `uv run --no-project testctl.py full` pasó en una copia aislada del commit `2c629d6`, con
  `RUSTERPRET_REFERENCE` fijado y con la carpeta de caché de la copia vaciada antes, de modo que
  cada prueba encontró un primer arranque. Ejecutado: formato y lint del programa, del paquete de
  fuzzing y del paquete del invitado, las 170 pruebas, las mismas pruebas con la biblioteca estándar
  de macOS interpretada en Linux (169 pasaron, una se dejó fuera con su motivo), la prueba de la
  página en Node (40 comprobaciones), la comprobación con el cliente oficial de TypeScript para MCP
  (33 comprobaciones por cada transporte), la ejecución aleatoria profunda con la nueva semilla
  1796492104 y 20,000 rondas, tres minutos de fuzzing para cada uno de los cuatro objetivos (nada
  encontrado en ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido:
  Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico ni ningún `UnsafeCell`
  en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice.
  Desde `2c629d6` solo cambiaron documentos y los datos en bruto de `research/`.
- Una revisión independiente leyó el primer candidato `d3216c1` con casos propios y encontró las
  cuatro cosas que esta sección nombra como hallazgos de la revisión; una segunda ronda leyó `92bf313`
  y encontró que los límites contaban bytes del texto y que un enlace duro podía renombrarse antes de
  su comprobación; una tercera ronda leyó `79098f4` y encontró los nombres con punto abandonados
  mientras cambiaban los permisos de una carpeta. Cada uno está corregido con una prueba; el hilo
  coordinador leyó la última corrección, `9c4356e`. Los casos de la revisión sirvieron de modelo a
  las pruebas.
- Cada protección que nombra «Pruebas» se quitó una vez a mano, y su prueba falló cada vez.
- Los límites de lo que cargo da a un crate, que nombra el README, se ejecutaron contra `cargo run`
  de los mismos proyectos con el programa de la 0.1.16 y con la 0.1.15 tal como se instala, con las
  mismas respuestas en ambos (`research/2026-12-05-0.1.16/probes/`).
- La medición se ejecutó con `measure.py` el 2026-12-05 de 16:42 a 17:34, como se describe arriba,
  y la fase `interface` se ejecutó cuatro veces más hasta las 18:31 para encontrar lo que la hacía
  lenta, y la fase `crates` una vez más a solas a las 19:20; todas las ejecuciones están en
  `research/2026-12-05-0.1.16/measurement/`.
- Cada comando de la tabla «Qué se ejecutó realmente» del README se ejecutó con el programa del
  commit `a97e2db`, cuyo código es el final, y dio el resultado que nombra la tabla; `cargo package`
  y la instalación del crate empaquetado se ejecutaron sobre los documentos del candidato final. Los
  tiempos de la tabla nombran la carga donde era alta. No repetido en la máquina Linux: abrir una
  página en un navegador, para lo que no tiene navegador, y los dos comandos de la sección para
  asistentes, para los que allí ningún cliente tiene sesión iniciada.
- En el Mac no se ejecutó nada de la 0.1.16, porque la máquina de la comprobación no estaba
  disponible. Queda por comprobar allí: las 170 pruebas, entre ellas el enlace duro que sigue a un
  enlace, cuya página usa las constantes de macOS, y los enlaces duros de enlaces, cuyo origen macOS
  sigue cuando termina en una barra; los diagnósticos como datos por las tres vías; el instalador de
  una línea y el primer arranque. Las comprobaciones de la 0.1.13 a la 0.1.15 en el Mac tal como las
  instala un usuario, y la aceptación del primer crate externo allí, siguen pendientes, esta última
  primero según el orden del 2026-12-05.
- No ejecutado: un cliente en Linux, el plugin instalado desde GitHub, un envío a un directorio y
  nada en el Mac.

### Publicación de la 0.1.16

Publicado el 2026-12-05: el commit `379af67` con la etiqueta `v0.1.16` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.16 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-05-0.1.16/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.16 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 12.2 segundos, la compilación 10.9 segundos. El primer arranque del comando instalado tardó 14.8 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 1,945,224 bytes, 168 más que la compilación en el checkout. Eso no se investigó.
- El proyecto con `strsim`, con el comando instalado: una copia de `research/2026-12-04-first-crate/project/` del clon nuevo de más abajo, con una carpeta de cargo que toma crates.io de `tests/crates/` del clon. `rusterpret serve` preparó las dependencias en 473 ms antes de imprimir su dirección, respondió `1`, y `3` después de copiar `index-two.rs` sobre `index.rs`, sin reiniciar. `rusterpret mcp` sobre el mismo proyecto, por su entrada estándar: `run` de `/` respondió 200 con `1`; tras `write` de `index.rs` con el contenido de `index-two.rs`, `run` respondió 200 con `3`, y `describe` nombró las dependencias `ready` con `strsim 0.11.1` y llevó `diagnostics` sin ninguna entrada, para la versión 2 de la página.
- Una página con una variable sin usar, servida por el comando instalado con `--api`: `run` a través de la API HTTP respondió 200 con el cuerpo `42` y una entrada en `diagnostics`, la advertencia `unused_variables` en `warn.rs` en la línea 2, columna 9, y `GET` respondió `42`. La 0.1.15 instalada respondió al mismo `run` con el cuerpo `42` y sin `diagnostics`.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.15, lo sustituyó por la 0.1.16 en 11.1 segundos, la compilación 10.5 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 14.6 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.15 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando así instalado tiene 1,945,224 bytes, tantos como el instalado en un directorio vacío.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup hizo predeterminada, y después `rusterpret` 0.1.16. 32.3 segundos en total, 11.0 segundos para la compilación. El instalador de rustup volvió a indicar que el directorio personal no era el del usuario, y siguió. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.5 segundos, y `hello.rs` respondió `42`, después `48`. El comando instalado allí tiene 1,949,112 bytes, 3,888 más que el instalado en un directorio vacío; eso tampoco se investigó.
- Un clon nuevo del repositorio, en `379af67` con la etiqueta `v0.1.16`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` se superó en su primera ejecución, con 170 superadas y 2 ignoradas, en 83.8 segundos. Se ejecutó una vez.
- Antes de enviar la entrada para el MCP Registry: el README que crates.io renderizó para la 0.1.16 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez, seguido de `<`, y `mcp-publisher validate` 1.8.21 encontró válido el `server.json` de la etiqueta `v0.1.16`, con la versión 0.1.16. No se envió nada.

Aparte del almacén propio de cargo para los crates descargados, nada fuera de los directorios de esta comprobación cambió en la máquina.

### Todavía no admitido en la 0.1.16

Todo lo que se enumera para la 0.1.15 sigue valiendo. Además:

- **Un enlace con `..` en su destino, creado por una página,** también como enlace duro de un enlace.
  Responde con 501.
- **Parámetros de tipos enteros de 128 bits y de tipo `&mut str`.** Responden con 501.
- **Lo que cargo da a un crate y la página no recibe,** como en la 0.1.15: las variables de cargo,
  los `rustflags` y el `[env]` de una configuración, un perfil y los `[lints]`; tres de ellos
  responden 200 con otro valor que `cargo run`. Además, un diagnóstico que se queda tras un módulo
  encontrado dos veces, un `build.rs` que aparece después del arranque y un crate que prohíbe
  `unused_crate_dependencies`. El README los enumera.
- **Un `#[global_allocator]` que declara una dependencia,** como en la 0.1.15: la página responde
  200 con otro valor que `cargo run`.
- **El navegador no muestra nada de una advertencia.** Lo que debería mostrar no está decidido.
- **Los hallazgos de un 501** (una construcción que el intérprete no puede ejecutar, con línea y
  columna) son un texto, no datos.
- **Nombres de tipos abreviados en los diagnósticos.** Rusterpret nombra `std::string::String` donde
  `rustc` escribe `String`, porque su compilador se inicia sin el ajuste que los abrevia, y cambiarlo
  cambiaría el texto.

### Errores cometidos en la 0.1.16 y lo que enseñaron

- **Una comprobación en el momento en que se crea un enlace valía para ese momento.** Un destino que
  no llevaba a ninguna parte pasaba la comprobación, y `x/../..` llevaba fuera en cuanto la página
  creaba `x`; una prueba de la 0.1.15 incluso lo esperaba como comportamiento nativo. Regla: una
  propiedad de un enlace que debe valer más tarde es una propiedad de su texto, aquí ningún `..`, no
  de adónde lleva cuando se crea.
- **Un punto abierto que ya estaba hecho.** «Open work» nombraba como abierta la segunda aceptación
  del primer crate a través de la interfaz, mientras que la 0.1.15 había entregado su prueba; el
  trabajo empezó leyendo las pruebas, y la encontró. Regla: antes de construir un punto abierto, se
  buscan en las pruebas.
- **Una prueba leía enseguida el log de otro hilo.** La prueba de un `Cargo.toml` contaba una línea
  que el hilo de cargo escribe después de liberar el nuevo estado, así que una petición podía recibir
  su respuesta antes de que la línea estuviera en el log. Regla: una prueba que lee lo que escribe
  otro hilo lo espera, con un límite.
- **La comparación con Rust nativo mostró un ajuste de nuestro propio driver.** Los diagnósticos de
  Rusterpret nombran los tipos con su ruta completa, porque sus callbacks no fijan
  `trimmed_def_paths` como lo hace el driver de `rustc`; solo se notó al comparar los datos con
  `rustc --error-format=json`. Regla: un formato que produce el compilador se compara con el mismo
  formato de `rustc`, campo por campo.
- **Un orden que se tomó por estable.** La primera comparación falló porque el propio `rustc` dio las
  advertencias de dos funciones en otro orden en otra ejecución. Regla: lo que el compilador no
  promete, una prueba no lo compara.
- **Una regla en una de dos puertas.** La comprobación de `..` estaba en `symlink`, y `hard_link`
  también crea un enlace cuando su origen es uno; la revisión pasó por ahí enseguida. Regla: una
  regla sobre lo que puede existir se comprueba sobre lo que se creó, en cada llamada que puede
  crearlo, mediante una sola función.
- **Un texto prometía más de lo que aceptaba la comprobación.** La regla decía «integer types», el
  punto de entrada aceptaba como máximo 64 bits, y `&mut str` se aceptaba sin una palabra. Regla: el
  texto de una regla y la comprobación salen de un mismo sitio, y una prueba recorre los bordes de
  ambos.
- **El compilador escribía en la carpeta servida, en una versión publicada.** Un tipo largo iba a un
  archivo en la carpeta de trabajo del proceso de análisis; la 0.1.15 y las versiones anteriores lo
  hacían, la revisión lo encontró. Regla: cada archivo que puede escribir una herramienta que inicia
  el servidor se busca en el código fuente de la herramienta, y una prueba lista la carpeta después de
  la ejecución.
- **Un límite del número no es un límite del tamaño.** El primer candidato daba como máximo 1,000
  entradas, cada una tan larga como la hacía el compilador, y la revisión metió 100 MB en una
  respuesta. Regla: lo que se limita para un programa se limita en bytes, donde se crea.
- **Un límite contado en otros bytes que la respuesta.** La primera corrección contaba los bytes del
  texto, mientras que la respuesta los escribe escapados, y MCP dos veces; las comillas y los
  caracteres de control hacían una respuesta tres veces más larga que el límite. Regla: un límite de
  una respuesta se cuenta con el codificador que escribe la respuesta, para cada vía que toma.
- **Una comprobación después de crear, con el nombre definitivo.** La primera corrección creaba el
  enlace duro con el nombre que pedía la página y lo comprobaba allí, y una segunda página lo
  renombraba en ese momento. Regla: lo que una página puede alcanzar se comprueba antes de que reciba
  un nombre que la página puede alcanzar.

## 0.1.15 (2026-12-04)

La 0.1.15 ejecuta páginas que llaman a una biblioteca de crates.io. Una carpeta servida con un
`Cargo.toml` y un `Cargo.lock` es un proyecto: cargo prepara sus dependencias con su MIR, sin
conexión y sin ejecutar nada de su código, y el intérprete las ejecuta como ejecuta la página. La
página del proyecto del depurador llama a `strsim` 0.11.1, responde `1`, y `3` tras un cambio, como
el mismo proyecto de forma nativa, sin reiniciar. Una revisión independiente del primer candidato
encontró cinco formas de saltarse sus comprobaciones, dos de ellas mediante la forma de escribir
`Cargo.toml` y `Cargo.lock`; las comprobaciones de texto han desaparecido, y lo que se construye es
ahora lo que planifica el propio cargo. Dos rondas más de la revisión leyeron las correcciones y
encontraron que la primera de ellas escribía fuera de la carpeta de caché. La 0.1.15 se desarrolló y
se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre la 0.1.14.

### Una biblioteca de crates.io

El encargo del propietario del 2026-12-04 nombraba la prueba: un proyecto con un `Cargo.toml`, un
`Cargo.lock` y una biblioteca normal, servido una vez, una página que llama a la biblioteca, un
cambio, una recarga, y el segundo valor de la biblioteca sin reiniciar. El proyecto es el del
depurador, en `research/2026-12-04-first-crate/project/`, sin cambios. Su página devuelve
`strsim::hamming("café", "cafe")` como `i32`, `1`, y tras el cambio
`strsim::hamming("café", "Kanu")`, `3`. Una prueba ejecuta el mismo proyecto de forma nativa con
`cargo run` y compara, por HTTP, por la API HTTP, por MCP sobre HTTP y por MCP sobre la entrada
estándar (`write` y `run`).

- **Cuando el servidor arranca en un proyecto,** prepara las dependencias después de abrir el puerto
  y antes de imprimir su dirección, como prepara la biblioteca estándar. La primera petición no las
  espera.
- **Lo que hace cargo:** `cargo metadata`, `cargo check --unit-graph` y `cargo check` de la
  toolchain de Rusterpret, con `-Zalways-encode-mir` y `--sysroot` de la biblioteca estándar
  preparada, para que el `.rmeta` de cada dependencia lleve el MIR de sus funciones. Una página se
  analiza con `--extern` para cada dependencia directa, `-L dependency=` para las de estas, la
  edición de su paquete y sus features. El intérprete trata las funciones de una dependencia como
  funciones de biblioteca, las conserva para la siguiente preparación como las de la biblioteca
  estándar y ejecuta su MIR tal como es: el perfil dev las compila con `mir-opt-level` 1 sin
  inlining, la forma de una página, con las comprobaciones de desbordamiento de un `cargo run`
  nativo.
- **Un cambio de una página prepara solo la página;** cargo no se ejecuta. Un cambio de
  `Cargo.toml`, `Cargo.lock` o un archivo de configuración de cargo prepara de nuevo las
  dependencias, y la siguiente petición las espera dentro del límite de un análisis
  (`--analysis-limit`); en el límite recibe un 503 con el motivo, y la preparación sigue para una
  petición posterior. Un `Cargo.toml` eliminado vuelve a convertir la carpeta en una sin
  dependencias. Una preparación que falló se conserva hasta que cambia uno de estos archivos o
  arranca el servidor, y su mensaje lo dice.
- **`describe`** nombra el estado de las dependencias (`none`, `preparing`, `ready` o el tipo de
  problema) y sus paquetes.
- **Sin conexión.** Cada llamada a cargo se ejecuta con `--frozen`. Rusterpret no descarga nada; a
  una fuente que falta en la carpeta de cargo se responde con 500 y el consejo de ejecutar
  `cargo fetch`.

### Lo que decide lo que se construye

Cargo solo se ejecuta sobre una copia privada exactamente del `Cargo.toml` y el `Cargo.lock` que
leyó Rusterpret, en su carpeta de caché, sin más archivo que un `src/lib.rs` vacío en una ruta fija,
y el resultado se conserva bajo una marca de esos bytes. Para un proyecto se ejecuta como mucho un
cargo; un estado más nuevo detiene el grupo de procesos de una ejecución anterior. Antes de
`cargo check`, `cargo check --unit-graph` sobre la misma copia enumera cada unidad que construiría,
sin construir ninguna, y Rusterpret rechaza con 501:

- una unidad que ejecuta un script de compilación, una macro procedimental y cualquier unidad
  construida para la propia máquina, porque `cargo check` las ejecutaría de forma nativa;
- una fuente distinta de crates.io: git, otro registry, una dependencia de ruta, también dentro de
  la carpeta servida, y un paquete que `[patch]` o `[replace]` toma de una carpeta;
- un proyecto dentro del workspace de una carpeta superior y un workspace con otros miembros.

Cada llamada empieza con `-Zallow-features=`, así que cargo rechaza cada `cargo-features` de un
manifiesto en cualquier forma de escribirlo y pasa la lista vacía a rustc, y fija a false con
`--config` trece campos de `[unstable]`, entre ellos `codegen-backend`, `profile-rustflags`,
`host-config` y `target-applies-to-host`, que una configuración podría activar de otro modo: un
perfil podría hacer que rustc cargara una biblioteca de código nativo mientras solo comprueba, y un
host podría recibir otro enlazador. `RUSTC_WRAPPER` y `RUSTC_WORKSPACE_WRAPPER` están vacíos,
`RUST_TARGET_PATH` nombra una carpeta vacía de Rusterpret, y el enlazador del host es un programa
que no existe, de modo que ningún script de compilación ni ninguna macro procedimental puede
enlazarse aunque una comprobación pasara alguno por alto. Mientras la interfaz está activa, cargo no
recibe más entorno que `PATH`, `HOME` y `TMPDIR`, y `cargo config get unstable` rechaza un ajuste
que no sea verdadero o falso, como `build-std`. Las fuentes en cargo `ede6cefea` y rustc `5f4effd57`
de cada una de estas cosas están en `CONTRIBUTING.md`, en "Decisions so far".

Sin la interfaz, Rusterpret confía en la configuración y el entorno del desarrollador como lo hace
su propio `cargo build`. Con la interfaz, protege contra lo que puede escribir un programa o una
página: los archivos sin punto de la carpeta servida. Entonces el mensaje de cargo no llega ni a la
respuesta ni al registro que entrega la interfaz, porque cargo cita los archivos que lee, y una
dependencia de ruta puede hacer que lea un `Cargo.toml` fuera de la carpeta servida; la respuesta
nombra el tipo de fallo, el consejo y el archivo de la carpeta de caché que contiene el mensaje. El
servidor no arranca cuando la carpeta servida está dentro de la carpeta de caché, o la carpeta de
caché dentro de la carpeta servida bajo un primer nombre sin punto; bajo un primer nombre con punto,
como `~/.cache/rusterpret` cuando se sirve la carpeta personal, no la alcanzan ni la interfaz ni una
página. La regla vale para la ruta con sus enlaces resueltos; cuando un enlace del camino todavía no
lleva a nada o `..` sigue a una carpeta que todavía no existe, el servidor no arranca, y una vez
creada la carpeta de caché compara de nuevo. Cuando otro servidor crea la carpeta de caché mientras
la comprobación mira su ruta, la comprobación mira de nuevo; una ruta que sigue cambiando en su
última mirada termina el arranque con el código de salida 1 y el consejo de arrancar de nuevo. La
carpeta de caché que se comprobó es la que se usa: después de la comprobación su ruta se resuelve
una vez, y el proceso usa solo esa ruta. Una ruta escrita que pasa por una carpeta o un enlace de la
parte visible de la carpeta servida se rechaza, porque de otro modo un programa podría decidir dónde
pone la caché el siguiente arranque. Un enlace de la ruta se sigue por cada estación de su destino,
y los enlaces que llevan uno a otro terminan el arranque. Una respuesta y el registro de la interfaz
nombran la caché, la copia y la carpeta de cargo con marcadores, y un rechazo no nombra ningún
paquete que sea una dependencia de ruta, dentro o fuera de la carpeta servida. El tipo de un fallo
sigue diciendo a un programa si una ruta que eligió contiene un `Cargo.toml` que cargo puede leer,
uno que no puede leer, o ninguno.

### El playground y un solo archivo

Una sesión del playground no prepara dependencias, porque cargo se ejecutaría en la máquina del
playground, y responde a un `Cargo.toml` con 501. Un servidor que sirve un solo archivo no lee
ningún `Cargo.toml`. El huésped de una máquina virtual de una sesión fija la misma marca de sesión
(`RUSTERPRET_SESSION`).

### Documentos

El README árabe marca ahora la dirección alrededor de `mcp-name: io.github.LEVOGNE/rusterpret`, como
alrededor de cualquier otro código en línea. Una línea del changelog inglés de la 0.1.14 empezaba
por un número y un punto, y la comprobación de las traducciones la contaba como un punto de lista;
ahora se corta de otra forma.

El README decía que un enlace que crea una página tiene que llevar a la carpeta. Eso vale en el
momento en que se crea el enlace: un enlace cuyo destino contiene `..` lleva fuera en cuanto una
página lo mueve, o una página o la interfaz mueven la carpeta que lo contiene, como mostró la
revisión, también en la 0.1.14. Cada acceso a través de un enlace así se rechaza, lo que ahora
registra una prueba, y el README lo dice así.

### Pruebas

153 pruebas. Nuevas para el primer crate externo, todas en `tests/acceptance.rs`, con `strsim`
0.11.1 de crates.io sin cambios y cinco paquetes de las pruebas como fuente de directorio de cargo
en `tests/crates/`, para que ninguna prueba necesite la red:

- la aceptación por HTTP y por la interfaz, cada una contra `cargo run` del mismo proyecto;
- un script de compilación, una macro procedimental, una dependencia de ruta fuera y dentro de la
  carpeta y un patch mediante una carpeta, cada uno rechazado, y cada uno con un control en el que
  el propio cargo ejecuta el script de compilación o la macro y escribe un archivo;
- cinco formas de escribir `cargo-features`, y la tabla `[unstable]` de una carpeta de cargo que
  habilita un backend o `rustflags`, cada una sin que rustc cargue nada, con un control en el que
  cargo hace que rustc intente cargar el archivo;
- git mediante una clave escapada y otros dos registries, cada uno contra un servidor sustituto al
  que no llega ninguna conexión, con un control en el que `cargo metadata` sin `--frozen` llega a
  él; una dependencia de git que la carpeta de cargo ya contiene, rechazada por su fuente; una
  fuente que falta en la carpeta de cargo;
- el entorno de cargo mientras la interfaz está activa, un wrapper de rustc en una configuración,
  `build-std` de una configuración con la interfaz activa e inactiva, un workspace de una carpeta
  superior de dos maneras;
- un `Cargo.toml` creado, cambiado y eliminado sin reiniciar, el 503 en el límite, un error en el
  código de una dependencia, la fuente de una dependencia en un diagnóstico mientras la interfaz
  está activa, y una sesión del playground;
- la marca de una preparación, y dos carreras en las que la interfaz o una página en ejecución
  escribe un manifiesto mientras cargo espera en una puerta antes de `cargo check`, con una feature
  que traería una dependencia con script de compilación; y `cargo check` con el enlazador que le da
  Rusterpret, que no ejecuta ningún script de compilación;
- un manifiesto cuyos objetivos nombran rutas fuera de la carpeta servida, que no cambia ningún
  archivo allí; la carpeta de caché dentro de la carpeta servida, donde el servidor con la interfaz
  activa solo arranca bajo un primer nombre con punto, al que la interfaz entonces no llega, también
  en los casos de arranque de la revisión con enlaces, `..` y un enlace que no lleva a nada, y la
  carpeta servida dentro de la carpeta de caché, donde no arranca; la carpeta de caché bajo un
  workspace, con los marcadores de la respuesta; y una dependencia de ruta cuyo `Cargo.toml` de
  fuera no es TOML válido, cuya línea no llega ni a la respuesta ni al registro mientras la interfaz
  está activa; y una dependencia de ruta de fuera con un script de compilación, cuyo nombre y
  versión no nombra ningún rechazo.
- un arranque con la interfaz activa que se detiene en una puerta entre las dos miradas de la
  comprobación de la carpeta de caché mientras la carpeta se crea allí, como la crea un segundo
  servidor que arranca en el mismo momento. Fuera de las pruebas: 32 servidores arrancados a la vez
  sobre una carpeta de caché que todavía no existe, en 300 rondas ninguno terminó en el arranque,
  donde el programa de `e1536ad` terminó uno en 2 de 100 rondas
  (`research/2026-12-04-first-crate/review/start-race/`).
- el arranque con una ruta de caché que pasa por una carpeta visible o un enlace de la carpeta
  servida, que se rechaza; una carpeta cambiada en la ruta escrita de la caché después del arranque,
  que no mueve la caché; una ruta de caché que el sistema no puede seguir, respondida con el error
  del sistema; una dependencia de ruta a través de un enlace que lleva fuera, cuyo paquete no nombra
  ningún rechazo; y un enlace que lleva fuera después de que él o su carpeta se movieran, rechazado
  en cada acceso.
- una ruta de caché a través de un enlace cuyo destino pasa por una carpeta visible, desde fuera de
  la carpeta servida, a través de un nombre con punto y a través de una cadena de dos enlaces, cada
  una rechazada, y enlaces que llevan uno a otro; y una dependencia de ruta dentro de la carpeta
  servida, cuyo paquete no nombra ningún rechazo mientras la interfaz está activa.

Diez de las pruebas nuevas fallan contra el programa de `ca998c4`, el primer candidato que leyó la
revisión, cada una en su hallazgo
(`research/2026-12-04-first-crate/review/new-tests-with-ca998c4.txt`); la prueba de las rutas de los
objetivos vacía el archivo de fuera con el programa de `d5ff16a`, y la prueba del mensaje de cargo
muestra la línea de fuera con el programa de `27971df`. Las compilaciones a las que falta una capa
hacen fallar su prueba: sin la copia y el enlazador juntos se ejecuta el script de compilación de la
carrera, y sin los rechazos del grafo de `cargo metadata` el plan de unidades sigue rechazando un
script de compilación, una macro procedimental y git (`review/race-mutants-*.txt`,
`review/layers-*.txt`). Las tres pruebas de las últimas correcciones fallan igual sin las suyas.

### Medido

Los números se midieron en la máquina de pruebas Linux con `measure.py` el 2026-12-04 de 21:49 a
22:30, después del mismo arranque de la máquina que los números de la 0.1.1 a la 0.1.14, en el
commit `cf1472e`, cuyo programa es el publicado salvo la comprobación de arranque de la carpeta de
caché de `7d48808`, con una carga de 0.07 a 3.26 y de 0.02 a 0.09 procesadores de otros procesos en
las ejecuciones conservadas. El benchmark, los primeros arranques y las fases `pause` y `pages` se
ejecutaron por turnos contra `rusterpret` 0.1.14 tal como se instala desde crates.io. Los números
están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método, y la salida sin procesar en
`research/2026-12-04-first-crate/measurement/`.

- **Un proyecto con `strsim`:** un cambio de la página tardó de 7.03 a 7.08 ms desde el guardado
  hasta la respuesta, como en una carpeta sin `Cargo.toml`. Un arranque posterior sobre el proyecto
  tardó de 265 a 279 ms hasta la dirección, de ellos de 257 a 261 ms la preparación de las
  dependencias, y un cambio de `Cargo.toml` de 262 a 265 ms hasta la respuesta.
- **Las páginas responden como en la 0.1.14.** Todas las líneas del benchmark se solaparon con el
  rango de la 0.1.14 salvo `fib(27)` en Rust nativo; en la tercera ejecución de la 0.1.15, `fib(27)`
  y el límite de pasos quedaron más altos, lo que no se investigó. `collections.rs` respondió más
  alto en cada ejecución, de 1.056 a 1.065 ms frente a 1.045 a 1.055 ms, con los mismos pasos.
- **Las cuatro vías de la interfaz:** la primera petición después de un cambio se solapó con el
  rango de la 0.1.14 en todas las líneas. Para una página sin cambios, la API HTTP y MCP sobre HTTP
  quedaron de 0.003 a 0.007 ms más altos para la página grande.
- **El playground,** medido por primera vez desde la 0.1.13: una sesión arrancó en 7.7 a 8.4 ms y su
  primera vista previa tardó de 72.4 a 73.4 ms, como en la 0.1.13.
- **Una instalación nueva en Linux** tardó de 42.9 a 44.3 segundos de instalación única, frente a
  43.9 a 44.7 segundos para la 0.1.14, y el primer arranque de 14.3 a 14.6 s. Los primeros arranques
  por turnos con la 0.1.14 se solapan: de 14.64 a 14.83 s frente a 14.03 a 14.71 s.
- **El programa es 130,216 bytes mayor,** 1,864,200 bytes frente a 1,733,984 bytes de la 0.1.14 tal
  como se instala, un 7.5 por ciento; con la comprobación de arranque, el programa publicado tiene
  1,881,248 bytes.
- **La comprobación del puerto de `measure.py` detuvo la fase `crates` dos veces:** un servidor
  terminado y esperado puede dejar su puerto enlazado durante menos de un milisegundo. Las fases
  `crates` e `install` se ejecutaron a través de un envoltorio cuya comprobación espera hasta 2
  segundos, y `measure.py` hace lo mismo desde `e1536ad`.
- **La comprobación de arranque cambió después de la medición y se midió de nuevo en `7d48808` el
  2026-12-05,** con las fases `interface` y `playground`, después de un reinicio de la máquina:
  ninguna petición fue más lenta que en las tablas, y el arranque de una sesión tardó de 8.37 a 8.42
  ms frente a 7.72 a 8.35 ms.

### Verificación de la 0.1.15

- 153 pruebas en `tests/acceptance.rs`, todas en Linux, y 2 que allí se ignoran y que ejecuta
  `measure.py`: el benchmark y la ejecución de resistencia.
- `uv run --no-project testctl.py full` se superó en una copia aislada del commit `0666975`, con
  `RUSTERPRET_REFERENCE` fijado y con la carpeta de caché de la copia vaciada antes, para que cada
  prueba encontrara un primer arranque. Ejecutado: formato y lint del programa, del paquete de
  fuzzing y del paquete del huésped, las 153 pruebas, las mismas pruebas con la biblioteca estándar
  de macOS interpretada en Linux (152 superadas, una omitida con su motivo), la prueba de la página
  en Node (40 comprobaciones), la comprobación con el cliente oficial de TypeScript para MCP (33
  comprobaciones por cada transporte), la ejecución aleatoria profunda con la nueva semilla
  1796474365 y 20,000 rondas, tres minutos de fuzzing para cada uno de los cuatro objetivos (nada
  encontrado en ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido:
  Miri y Loom, porque el script no encontró `unsafe`, atomics ni `UnsafeCell` en `src/`. Incompleto:
  nada. No hay ninguna planificación configurada, y la ejecución lo dice.
- La revisión independiente leyó el primer candidato `ca998c4` y cada corrección posterior, y
  comprobó `e1536ad`, `cd608a3`, `5f3eec3` y `7d48808`. Lo que encontró está corregido y descrito
  arriba: la carpeta de caché usada por su ruta escrita, el paquete nombrado a través de un enlace y
  los enlaces de la ruta de la caché seguidos de una vez. Su última comprobación en `7d48808` no
  encontró nada (`research/2026-12-04-first-crate/review/7d48808/`).
- Las capas se comprobaron con compilaciones a las que falta una capa
  (`research/2026-12-04-first-crate/review/layers-*.txt`), y la comprobación de arranque de la
  carpeta de caché y el lugar de un paquete con trece mutantes, doce de los cuales hacen fallar una
  prueba; sin la segunda comparación después de crear la carpeta de caché no falla ninguna prueba
  (`research/2026-12-04-first-crate/review/dot-mutants.txt`).
- 32 servidores arrancados a la vez con la interfaz activa sobre una carpeta de caché que todavía no
  existía: en 300 rondas ninguno terminó en el arranque, donde el programa de `e1536ad` terminó uno
  en 2 de 100 rondas, y en 3 rondas que llegaron al final los 32 servidores prepararon la biblioteca
  estándar tras su bloqueo y cada uno respondió `1`
  (`research/2026-12-04-first-crate/review/start-race/`).
- En el Mac no se ejecutó nada de la 0.1.15, porque la máquina de la comprobación no estaba
  disponible. Queda por comprobar allí: las 153 pruebas; el proyecto con `strsim` por `serve` y por
  la interfaz; la comprobación de arranque de la carpeta de caché en un sistema de archivos que no
  distingue mayúsculas de minúsculas; el instalador de una línea y el primer arranque. La
  comprobación de la 0.1.13 y la 0.1.14 en el Mac tal como las instala un usuario sigue pendiente.
- Las mediciones se ejecutaron con `measure.py` el 2026-12-04 de 21:49 a 22:30, y las fases
  `interface` y `playground` de nuevo el 2026-12-05 de 13:27 a 13:31 en `7d48808`, como se describe
  arriba.
- Cada comando de la tabla «Qué se ejecutó realmente» del README se ejecutó en el commit `0666975`,
  cuyo programa es el final, y dio el resultado que nombra la tabla. No se repitió en la máquina
  Linux: abrir una página en un navegador, para lo que no tiene navegador, y los dos comandos de la
  sección para asistentes, para los que ninguno de los dos clientes tiene una sesión allí.
- No ejecutado: un cliente en Linux, el plugin instalado desde GitHub, un envío a un directorio y
  nada en el Mac.

### Publicación de la 0.1.15

Publicado el 2026-12-05: el commit `bf6f54f` con la etiqueta `v0.1.15` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.15 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-04-first-crate/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.15 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 13.2 segundos, la compilación 11.8 segundos. El primer arranque del comando instalado tardó 14.8 segundos hasta imprimir la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 1,881,296 bytes, 48 más que la compilación en el checkout. Eso no se investigó.
- El proyecto con `strsim`, con el comando instalado: una copia de `research/2026-12-04-first-crate/project/` del clon nuevo de más abajo, con una carpeta de cargo que toma crates.io de `tests/crates/` del clon. `rusterpret serve` preparó las dependencias en 457 ms antes de imprimir su dirección, respondió `1`, y `3` después de copiar `index-two.rs` sobre `index.rs`, sin reiniciar. `rusterpret mcp` sobre el mismo proyecto, por su entrada estándar: `run` de `/` respondió 200 con `1`; tras `write` de `index.rs` con el contenido de `index-two.rs`, `run` respondió 200 con `3`, y `describe` nombró las dependencias `ready` con `strsim 0.11.1`.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.14, lo sustituyó por la 0.1.15 en 10.3 segundos, la compilación 9.7 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección tras 14.7 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.14 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB. El comando así instalado tiene 1,885,408 bytes, 4,112 más que el instalado en un directorio vacío; eso tampoco se investigó.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup hizo predeterminada, y después `rusterpret` 0.1.15. 33.5 segundos en total, 11.9 segundos para la compilación. El instalador de rustup volvió a indicar que el directorio personal no era el del usuario, y siguió. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 18.3 segundos, y `hello.rs` respondió `42`, después `48`.
- Un clon nuevo del repositorio, en `bf6f54f` con la etiqueta `v0.1.15`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` se superó en su primera ejecución, con 153 superadas y 2 ignoradas, en 85.8 segundos. Se ejecutó una vez.
- Antes de enviar la entrada para el MCP Registry: el README que crates.io renderizó para la 0.1.15 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez, seguido de `<`, y `mcp-publisher validate` 1.8.21 encontró válido el `server.json` de la etiqueta `v0.1.15`, con la versión 0.1.15. No se envió nada.

Aparte del almacén propio de cargo para los crates descargados, nada fuera de los directorios de esta comprobación cambió en la máquina.

### Todavía no admitido en la 0.1.15

Todo lo enumerado para la 0.1.14 sigue valiendo. Además:

- **Una dependencia con un script de compilación o una macro procedimental.** Ejecutar uno es
  ejecución nativa y llegará como un paso propio.
- **Una biblioteca local, un crate de git o de otro registry,** y un workspace con miembros.
- **`#![feature]` en una dependencia,** que rustc rechaza, porque cargo le pasa la lista vacía de
  `-Zallow-features=`.
- **Descargar.** Rusterpret ejecuta cargo sin conexión; `cargo fetch` es cosa tuya.
- **La carpeta de caché dentro de la carpeta servida bajo un primer nombre sin punto mientras la
  interfaz está activa,** como `~/Library/Caches/rusterpret` en macOS cuando se sirve la carpeta
  personal: el servidor no arranca, y `RUSTERPRET_CACHE` nombra otra carpeta.
- **Un proyecto en un Mac.** Nada del primer crate externo se ha ejecutado allí.

### Errores cometidos en la 0.1.15 y lo que enseñaron

- **Una comprobación del texto de un archivo en lugar de la comprobación de la herramienta que lo
  lee.** El primer candidato buscaba líneas que empezaran por `cargo-features` o nombraran `git`.
  Cargo también lee una marca de orden de bytes, una clave entre comillas y una clave escapada, y la
  revisión se saltó ambas comprobaciones. Regla: una decisión sobre seguridad se basa en lo que la
  propia herramienta informa o impone, aquí `-Zallow-features=`, `--frozen` y el plan de
  `cargo check --unit-graph`, nunca en leer a mano su formato de entrada.
- **Una protección contra la red que actúa después de la red.** `--locked` compara el archivo de
  bloqueo después de que cargo resuelve, y `cargo metadata` descargaba antes una fuente de git y el
  índice de otro registry. Regla: una protección contra la red es el interruptor que mantiene a
  cargo sin conexión, y su prueba escucha la conexión.
- **Lo comprobado y lo construido se leían en momentos distintos.** El grafo venía de
  `cargo metadata`, y `cargo check` volvía a leer `Cargo.toml` y `Cargo.lock`; un manifiesto escrito
  entretanto por la interfaz o por una página en ejecución se habría construido sin comprobar. El
  resultado también se conservaba bajo una marca de otros bytes distintos de aquellos con los que se
  construyó. Regla: lo que se comprueba y lo que se usa son los mismos bytes, leídos una vez, y la
  clave de un resultado conservado se toma exactamente de esos bytes.
- **Se atribuyó a un interruptor más alcance del que tiene.** El plan esperaba que
  `-Zallow-features=` detuviera también `[unstable]` de una configuración; la fuente muestra que
  cargo lee esa tabla entera y solo comprueba la línea de órdenes y los manifiestos. Regla: antes de
  nombrar un interruptor como protección, se lee su alcance en la fuente, y lo que no alcanza se
  cierra o se nombra.
- **Una prueba de una carrera que no podía fallar.** La primera prueba de la carrera usaba
  `[replace]`, y sin ninguna protección cargo terminaba con un panic propio antes de construir nada,
  así que la prueba no demostraba nada; una prueba con la interfaz activa perdía además su prueba,
  porque el script de compilación informaba mediante una variable del entorno que la interfaz
  elimina. Regla: una prueba de una protección solo cuenta después de que una compilación sin la
  protección la haga fallar con el efecto contra el que protege, y su evidencia sobrevive al entorno
  de la protección.
- **Una ruta de la salida de una herramienta es una entrada del agente.** La reconstrucción
  `d5ff16a` ponía en la copia sustitutos vacíos para los objetivos del paquete, en las rutas que
  nombraba `cargo metadata`. Cargo conserva un `..` inicial en la ruta de un objetivo, así que un
  manifiesto escrito por la interfaz con `[[bin]] path = "../../…"` hacía que Rusterpret vaciara o
  creara cualquier archivo que el usuario del servidor puede escribir; la revisión lo encontró con
  un caso. La copia contiene ahora solo `Cargo.toml`, `Cargo.lock` y un archivo vacío en la ruta
  fija `src/lib.rs`, y cada ruta que se escribe en ella se comprueba para que esté formada por
  nombres simples. Regla: una ruta que viene de la salida de una herramienta que leyó los archivos
  del agente se trata como entrada del agente, y nunca se escribe ni se lee sin una comprobación que
  la mantenga dentro.
- **El mensaje de una herramienta cita lo que la herramienta leyó.** La primera reconstrucción
  pasaba el mensaje de cargo a la respuesta y al registro, y cargo lee el `Cargo.toml` de una
  dependencia de ruta antes de que Rusterpret pueda rechazar la ruta; un manifiesto escrito por la
  interfaz mostraba así una línea de un archivo fuera de la carpeta servida. Regla: mientras la
  interfaz está activa, la salida de una herramienta que leyó rutas elegidas por el agente va a un
  archivo del desarrollador, y la respuesta nombra su tipo.
- **Un rechazo nombraba lo que rechazaba.** El rechazo de un script de compilación nombraba el
  paquete, también cuando el paquete venía de una ruta fuera de la carpeta servida; un programa que
  había adivinado un nombre y una versión en `Cargo.lock` los veía confirmados. Regla: un rechazo
  nombra solo lo que quien pregunta puede saber, y la fuente de algo se comprueba antes de decir
  cualquier otra cosa sobre ello.
- **Una medición empezada sobre un candidato en revisión.** La medición de la 0.1.15 empezó antes de
  la revisión, y la reconstrucción del código la anuló al cabo de ocho minutos. Regla: la medición
  de una versión empieza después de la revisión de su código.
- **Un script auxiliar escribió en la copia de trabajo medida.** El envoltorio de `measure.py` lo
  importó desde la copia de trabajo, y Python dejó allí una carpeta `__pycache__`, que la fase
  `install` registró como cambios sin confirmar; la fase se ejecutó de nuevo. Regla: un script
  auxiliar que carga un script de la copia de trabajo se ejecuta con `PYTHONDONTWRITEBYTECODE=1`, y
  el estado de la copia de trabajo se mira antes de una ejecución que lo registra.
- **Una comprobación que miraba dos veces tomó a su vecino por un ataque.** La comprobación de
  arranque de la carpeta de caché resolvía la parte de la ruta que existe y después miraba si la
  primera parte que faltaba faltaba de verdad, para reconocer un enlace que no lleva a nada. Un
  segundo servidor que creaba la carpeta entre las dos miradas se tomaba por un enlace así, y su
  arranque terminaba con el código de salida 2 y un consejo sobre enlaces. `testctl.py full` se lo
  encontró en una copia nueva, donde cada prueba arranca sobre una caché vacía. La comprobación mira
  ahora de nuevo cuando la parte está ahí en la segunda mirada. Regla: una comprobación que mira dos
  veces el sistema de archivos cuenta con que el uso normal lo haya cambiado entretanto, y lo dice
  cuando es así.
- **Las pruebas solo se habían ejecutado sobre una caché preparada.** `quick` se ejecuta en la
  carpeta de trabajo, cuya carpeta de caché contiene la biblioteca estándar, así que el candidato
  fue a la revisión y a la medición con pruebas que nunca habían arrancado sobre una caché vacía; la
  copia nueva de `full` fue el primer lugar donde lo hicieron. Regla: antes de que un candidato vaya
  a la revisión, sus pruebas se ejecutan una vez con una carpeta de caché vacía, como la encuentra
  un primer arranque.
- **Un ayudante de las pruebas se apoyaba en lo que otras pruebas habían preparado, y enlazaba lo
  que escribe un servidor.** El ayudante que pone una carpeta de caché en un lugar elegido copiaba
  la primera carpeta de la versión de la caché de las pruebas. En una caché vacía no había ninguna,
  y con la biblioteca estándar de otro objetivo tomaba la carpeta del host, de modo que el servidor
  preparaba su biblioteca bajo el workspace que la prueba había creado, y cargo lo rechazaba. Además
  creaba enlaces duros a archivos de la caché compartida que un servidor escribe, su bloqueo y sus
  funciones conservadas. Regla: una prueba prepara ella misma lo que necesita, y comparte con otras
  pruebas solo lo que nadie escribe.
- **Un servidor que terminaba durante el arranque no decía nada.** Las pruebas no entregaban a nadie
  la salida de error del servidor, así que el fallo en `full` decía «rusterpret ended during
  startup», y su causa hubo que encontrarla reproduciéndolo. Regla: una prueba que arranca un
  programa conserva su salida y la muestra, con el estado de salida, cuando el arranque falla.
- **Una ejecución que sobrevivió a su turno.** `testctl.py full` se inició al final de un turno de
  trabajo del agente y terminó con él, con tres pruebas fallidas en sus registros, sin que nadie lo
  notara durante medio día; lo mismo le había ocurrido a una medición antes, el 2026-12-04. Regla:
  el agente no termina ningún turno mientras quede pendiente una ejecución propia, y la espera
  dentro del turno.
- **La comprobación miraba dónde termina la ruta, y se usaba el camino.** La comprobación de
  arranque decidía según adónde llevaba la ruta de la carpeta de caché con sus enlaces resueltos, y
  después la caché se usaba por la ruta tal como estaba escrita. Con `RUSTERPRET_CACHE` escrito a
  través de una carpeta visible de la carpeta servida, una página apartaba esa carpeta y ponía otra
  en su lugar, y el mensaje de cargo quedaba donde lee la interfaz; la revisión lo encontró con un
  caso. Ahora la ruta se resuelve una vez después de la comprobación y solo se usa esa ruta, y una
  ruta escrita que pasa por la parte que un programa puede cambiar se rechaza. Regla: lo que una
  comprobación resolvió es lo que se usa después, y no se acepta una ruta que la otra parte puede
  cambiar por el camino.
- **Un lugar se comparaba tal como lo escribía la herramienta.** El rechazo de una dependencia de
  ruta fuera de la carpeta servida comparaba la carpeta de su manifiesto tal como la nombra cargo,
  así que una dependencia a través de un enlace que lleva fuera contaba como de dentro, y el rechazo
  nombraba su paquete. Regla: una ruta se resuelve antes de compararla con una frontera.
- **Una frase del README valía solo para un momento.** Decía que un enlace que crea una página tiene
  que llevar a la carpeta, y las pruebas lo mostraban para el momento en que se crea el enlace; un
  enlace que se mueve después puede llevar fuera. Cada acceso a través de él se rechaza, pero la
  frase decía más. Regla: una frase sobre una frontera nombra el momento para el que vale, y una
  prueba registra el estado después de los demás momentos.
- **La comprobación por pasos seguía las partes tal como estaban escritas, no el camino que recorre
  el sistema.** La comprobación de la ruta escrita de la carpeta de caché resolvía cada parte
  escrita de una vez, así que no veía las estaciones entre un enlace y su destino: un enlace fuera
  de la carpeta servida que llevaba a un enlace de una carpeta visible pasaba, y un programa que
  cambiaba el enlace visible elegía dónde ponía la caché el siguiente arranque. La revisión lo
  encontró con un caso. La comprobación despliega ahora cada enlace a mano y mira cada estación.
  Regla: una comprobación de una ruta la recorre como lo hace el sistema, un nombre y un enlace cada
  vez.

## 0.1.14 (2026-12-04)

La 0.1.14 pone al principio del README una sección para asistentes: los comandos que inician Codex o
Claude Code con Rusterpret como su servidor MCP, un prompt que crea una página con un error de tipos
y la corrige, y lo que hicieron los dos clientes con exactamente estos comandos y este prompt en un
Mac. Trae una entrada para el MCP Registry oficial y un plugin para Claude Code, y corrige dos
errores de la interfaz para programas que encontró el trabajo en ellos: de la 0.1.2 a la 0.1.13, MCP
describía las herramientas que ejecutan una página como herramientas que solo leen, y un servidor
con la interfaz activa respondía a una petición de una página o de un archivo con cualquier nombre
de host. La 0.1.14 se desarrolló y probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04), sobre
la 0.1.13; los clientes se ejecutaron en el MacBook del propietario, con el código de esta versión
antes de que se fusionara en él el playground de la 0.1.13.

### Una sección para asistentes

El README empieza con «Usar con Codex o Claude Code». Imprime un comando para cada cliente,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

que dan al cliente el servidor para una sesión y no escriben nada en su configuración, y un prompt:
escribir `index.rs` con `let total: i32 = "42";` en la línea 2, pedir `/`, mostrar el diagnóstico,
cambiar la línea a `6 * 7`, pedirla de nuevo y nombrar la dirección para el navegador. El puerto es
0, así que el sistema elige uno libre, y el asistente recibe la dirección de la herramienta `about`.
Un puerto fijo puede estar ocupado en la máquina de un usuario, y entonces el servidor no arranca.

Una prueba, `the_steps_of_the_section_for_assistants_run_through_every_way`, recorre los pasos del
prompt por MCP sobre la entrada estándar, MCP sobre HTTP y la API HTTP, con una petición por HTTP
después de cada estado, y compara la última respuesta con la página compilada de forma nativa. Otra,
`the_commands_of_the_section_start_the_server_on_a_free_port`, fija los dos comandos, arranca el
servidor con sus argumentos y comprueba que los seis README los imprimen igual.

### Codex y Claude Code en un Mac

El agente «Rusterpret Debugger» ejecutó los comandos y el prompt a mano en el MacBook (Mac17,6,
Apple M5 Max, macOS 27.0.1), en la interfaz interactiva de Codex CLI 0.174.0 y de Claude Code
2.1.336, con una compilación del candidato (`research/2026-12-04-clients/mac-acceptance.txt`). El
registrador que ocupaba el lugar del programa fijó el puerto en 29480, porque la máquina solo
permitía a esa ejecución un rango fijo de puertos. Cada cliente escribió `index.rs`, recibió 500 con
`error[E0308]: mismatched types` en `index.rs:2:22`, cambió la línea 2, recibió 200 y nombró la
dirección, y Chromium mostró allí el diagnóstico y después «Total: 42».

Lo que preguntaron los clientes difiere, y la sección lo dice para cada uno:

- Codex preguntó antes de cada llamada a `write` y a `get`, «Allow the rusterpret MCP server to run
  tool "write"?», y no antes de `about`. Mientras arrancaba el servidor, recorrió la carpeta con su
  propia shell, sin preguntar.
- Claude Code pregunta según el modo de permisos que configuró su usuario. En su modo automático no
  preguntó nada. Con `--permission-mode default`, añadido al comando impreso para esta ejecución,
  preguntó «Do you want to proceed?» antes de cada una de las cinco llamadas, también antes de
  `about`.

Con la carpeta de caché vacía, las herramientas llegaron a Codex 14.9 s y a Claude Code 12.1 s
después del arranque del cliente, y los dos las esperaron. Los dos clientes abren con
`server/discover` y envían además `initialize` cuando no ha llegado respuesta. Codex 0.174.0 terminó
entonces el primer proceso del servidor y arrancó un segundo, que encontró la biblioteca que había
preparado el primero. En un modelo que retenía cada respuesta del servidor 15 s, lo que tarda la
preparación en Linux, los dos clientes esperaron, y Codex recibió las herramientas de su segundo
proceso. En Linux todavía no se ha ejecutado ningún cliente.

Una ejecución temprana con la 0.1.12 publicada, Codex 0.172.0 y Claude Code 2.1.336 había mostrado
la misma espera con la caché vacía (`research/2026-12-04-clients/mac-0.1.12-start.txt`). Así que el
arranque del servidor se queda como estaba: no responde nada antes de que la biblioteca estándar
esté preparada.

El plugin, instalado desde una copia de trabajo con `--scope local`, dio a Claude Code las 11
herramientas. A «Create a page that greets a visitor by the name in the address», Claude Code
escribió `pub fn run(name: Option<String>) -> String`, recibió 501 con el hallazgo que nombra los
tipos que puede tener un parámetro, lo cambió a `Option<&str>` y nombró la dirección, donde Chromium
mostró «Hallo, Lena!». Después, el perfil listaba los mismos plugins y marketplaces que antes.

Las pruebas del candidato en el Mac: 87 pasaron, ninguna falló, 2 ignoradas y 11 omitidas: las siete
que cambian una carpeta mientras se ejecuta una llamada o una lectura, las dos en las que una página
intenta sortear la frontera de la carpeta servida mientras la interfaz está activa, y las dos que
arrancan el servidor en un puerto que elige el sistema, lo que esa máquina no permitía.

### Las herramientas que ejecutan una página pueden cambiar archivos

Una página es Rust corriente y puede escribir, mover y borrar archivos en la carpeta servida. De la
0.1.2 a la 0.1.13, MCP marcaba `run`, `get` y `evaluate`, que ejecutan una página, con
`readOnlyHint` true y `destructiveHint` false, porque las indicaciones salían de si la operación
misma cambia archivos. Un cliente decide según estas indicaciones si pregunta a una persona: con la
0.1.12, Codex ejecutó `get` sin preguntar. Estas tres herramientas dicen ahora `readOnlyHint` false
y `destructiveHint` true, y `GET /.rusterpret/api` las lista con `runs_pages`. Si una operación de
la API HTTP acepta `GET` sigue dependiendo de lo que hace ella misma (`changes_files`), así que para
un script no cambia nada. Todas las herramientas dicen `openWorldHint` false, porque una página no
llega a ningún otro ordenador: `TcpStream`, `UdpSocket` y la resolución de un nombre terminan la
petición con 501. `tools_say_that_running_a_page_can_change_files` muestra una página que escribe y
borra un archivo a través de `get`, el 501 de las tres llamadas de red, y las indicaciones por los
dos caminos de MCP y en la lista de la API HTTP.

### Un servidor con la interfaz solo responde a sus propios nombres

Hasta la 0.1.13, solo la interfaz y los formularios comprobaban el nombre al que iba dirigida una
petición. Un `GET` de una página o de cualquier archivo cuyo nombre no empieza por un punto se
respondía con cualquier nombre en la cabecera `Host`
(`research/2026-12-04-clients/tower/expose/result.txt`). Un servidor que un asistente o un plugin
arranca con un puerto sirve una carpeta que nadie decidió publicar, y una página web cuyo propio
nombre se hizo llevar a `127.0.0.1` envía ese nombre. Ahora un servidor con la interfaz activa, con
`--api` o `rusterpret mcp --port`, solo responde a una petición de la red cuando su cabecera `Host`
es `127.0.0.1` o `localhost` con el puerto del servidor, o un nombre dado con `--host`, comparado
con la cabecera entera como lo compara el playground. Cualquier otra petición recibe 403 con el
nombre por el que preguntó y la opción que lo permitiría. No se probó contra un navegador.
`rusterpret serve` sin la interfaz responde como antes a cualquier nombre, porque allí un
desarrollador sirve su propio sitio, también a través de un túnel. La interfaz misma sigue
respondiendo solo a `127.0.0.1` y `localhost`, también con `--host`. Las operaciones llegan a las
páginas sin la red y no se ven afectadas. `a_server_with_the_interface_answers_only_its_own_names`
lo muestra para un archivo y una página, con y sin `--host`, sobre `rusterpret mcp --port` y con
`--api`, y que `serve` no cambia.

### Una entrada para el MCP Registry

`server.json` en la raíz es la entrada de Rusterpret para el MCP Registry oficial,
`io.github.LEVOGNE/rusterpret`, un paquete del tipo `cargo` en crates.io que arranca
`rusterpret mcp <folder> --port 0`. El registro vincula la entrada con el crate mediante la línea
`mcp-name: io.github.LEVOGNE/rusterpret` en el README que muestra crates.io, que el README lleva
ahora en seis idiomas. Su comprobación, leída en el código fuente del registro en el commit
`0a04a16`, exige que justo después del nombre no venga ninguna letra, ningún dígito ni `.`, `_`, `/`
o `-`, así que la línea va como código propio. El puerto son dos argumentos posicionales, porque el
esquema describe un argumento con nombre como `--flag={value}` y `rusterpret` no acepta
`--port=8787`. `server.json` se comprobó contra el esquema que nombra, 2025-12-11, con `jsonschema`
4.25.1, y con `mcp-publisher validate` 1.8.21 del registro: ningún error.
`registry_entry_and_plugin_stay_in_step` mantiene su nombre, las dos versiones, el paquete, el
repositorio y la línea de los seis README a la par con `Cargo.toml`, y arranca el servidor con
exactamente sus argumentos. No se envió nada: una entrada describe una versión publicada, y en el
registro inicia sesión el propietario.

### Un plugin para Claude Code

`claude-plugin/` contiene un plugin para Claude Code y para el directorio de Anthropic, y
`.claude-plugin/marketplace.json` convierte el repositorio en un marketplace para él. Arranca
`rusterpret mcp` sobre la carpeta en la que trabaja Claude Code, con `--port 0`, no pregunta nada y
tiene un skill que guía a un asistente por `about`, `pages`, `write` y `get`. No contiene ningún
programa, así que `rusterpret` tiene que estar en el `PATH`. El directorio de Anthropic solo acepta
un servidor local dentro de un plugin así, leído de una carpeta de un repositorio de GitHub.
`claude plugin validate` pasó para el plugin y para el marketplace con Claude Code 2.1.332 en Linux
y 2.1.336 en el Mac. La misma prueba mantiene su nombre, versión, repositorio y licencia a la par
con `Cargo.toml` y arranca el servidor con sus argumentos. Para OpenAI no se construyó nada: un
plugin para el escritorio necesita el programa dentro del paquete, y no existe un programa de
Rusterpret que se pueda mover.

### Pruebas

111 pruebas, cinco más que en la 0.1.13: las cinco nombradas arriba.
`command_line_rejects_bad_invocations` comprueba además `--host` sin la interfaz, sin valor, vacío y
con un espacio. La página de la sección es `tests/programs/total.rs`, compilada de forma nativa en
el programa de pruebas.

- **La prueba de la vida más larga de una sesión** falló en una de seis ejecuciones de `cargo test`
  en un clon nuevo de la 0.1.13 publicada. Con 64 bucles de shell al lado, la primera vista previa
  de una sesión con una vida de 2 segundos tardó más de 2 segundos, y la sesión terminó durante
  ella, como debe, con 500 y «the session has ended». Así la prueba de la 0.1.13 falló 64 de 64
  veces, y la nueva pasó 64 de 64, 24 de ellas en su forma final. La prueba acepta ahora esa
  respuesta, o el 404 de una vista previa terminada, solo cuando la vista previa tardó toda la vida,
  y acota el final por ambos lados: no antes de 2 segundos después de pedir la sesión, y no más
  tarde de 3.5 segundos después de que se abriera. Contra dos servidores construidos para la
  comprobación, que terminan una sesión a la mitad y al doble de su vida, la prueba de la 0.1.13
  pasó 6 de 6 ejecuciones y la nueva falló 6 de 6. Una prueba que falla imprime ahora todo el log
  del servidor que arrancó. `src/` no cambió (`research/2026-12-04-playground/lifetime/`).

### Medido

Los números se midieron en la máquina de pruebas Linux con `measure.py` el 2026-12-04 de 18:27 a
18:55, después del mismo arranque de la máquina que los números de la 0.1.1 a la 0.1.13, en el
commit `9311720`, cuyo programa es el publicado salvo el número de versión, con una carga de 0.40 a
2.30 y de 0.02 a 0.06 procesadores de otros procesos en las ejecuciones conservadas. El benchmark,
los primeros arranques y las fases `pause` y `pages` se ejecutaron alternando con `rusterpret`
0.1.13 instalado desde crates.io. Los números están en [`BENCHMARKS.md`](BENCHMARKS.md) con su
método, y la salida sin procesar en `research/2026-12-04-clients/measure/`.

- **Las páginas responden como en la 0.1.13.** Cada línea del benchmark se solapó con el rango de la
  0.1.13 excepto `fib(27)`, que quedó de 0.02 a 0.28 ms más bajo; `waiting.rs` y `details.rs`
  respondieron más rápido en cada ejecución con los mismos pasos. El intérprete no cambió, y el
  porqué no se investigó.
- **Las cuatro vías de la interfaz, con la comparación de la cabecera `Host`:** la primera petición
  después de un cambio tardó de 6.66 a 7.49 ms para la página pequeña y de 36.46 a 37.78 ms para la
  grande, y cada línea se solapó con el rango de la 0.1.13 o quedó por debajo. Para una página sin
  cambios, la primera de tres ejecuciones quedó más alta para un `GET` y para MCP sobre HTTP, hasta
  0.066 ms de mediana.
- **Una instalación nueva en Linux** tardó de 43.9 a 44.7 segundos de instalación única, frente a
  52.2 a 62.2 segundos de la 0.1.13 en una máquina ocupada, y el primer arranque de 13.9 a 14.4 s.
  Los primeros arranques alternados con la 0.1.13 se solapan: de 14.32 a 14.89 s frente a 14.61 a
  14.77 s.
- **El programa es 6,432 bytes más grande,** 1,733,920 bytes frente a 1,727,488 bytes de la 0.1.13
  instalada.

### Verificación de la 0.1.14

- 111 pruebas en `tests/acceptance.rs`, todas en Linux, y 2 que allí se ignoran y que ejecuta
  `measure.py`: el benchmark y la ejecución de resistencia. 110 de ellas arrancan el programa real y
  hablan con él por HTTP, por su entrada estándar o a través de un playground, y una mantiene los
  seis idiomas y el instalador al paso.
- Las pruebas nuevas se ejecutaron contra el código de la 0.1.13: su `src/` en una copia del commit
  `593c101` con las pruebas de esta versión
  (`research/2026-12-04-clients/tests-against-0.1.13.txt`). La prueba de las indicaciones falló,
  porque la 0.1.13 marca `run` como de solo lectura. La prueba de los comandos de la sección falló,
  porque la 0.1.13 respondió con 200 y la página a una petición para `rebound.example`. La prueba de
  la regla del host falló antes de llegar a la regla, porque la 0.1.13 no conoce `--host` para
  `mcp`. La prueba de la entrada del registro y del plugin, la prueba de los pasos de la sección y
  `command_line_rejects_bad_invocations` se superaron allí.
- La aceptación de la sección en el MacBook del propietario se describe arriba
  (`research/2026-12-04-clients/mac-acceptance.txt`). Se hizo con una compilación de `45d925e`, cuyo
  código y cuyas pruebas son los de `62d6de6`; el playground de la 0.1.13 entró en la rama después.
- `e033f8b`, el candidato a versión, que une la sección para asistentes con el playground de la
  0.1.13: solo en Linux, en `quick` y `full`. Su comprobación en el Mac no se hizo, porque la
  máquina de la comprobación no estaba disponible. En el Mac las dos partes se comprobaron por
  separado: la sección en `45d925e`, arriba, y el código del playground en `aa1e014`, que es el
  código de la 0.1.13. La prueba de la duración máxima de una sesión todavía no se ha ejecutado en
  el Mac. Una comprobación de la 0.1.13 y la 0.1.14 en el Mac tal como las instala un usuario está
  en cola; su resultado irá a una versión posterior.
- `uv run --no-project testctl.py full` se superó en una copia aislada del commit `e033f8b`, con
  `RUSTERPRET_REFERENCE` definido. Ejecutado: formato y lint del programa, del paquete de fuzzing y
  del paquete del invitado, las 111 pruebas, las mismas pruebas con la biblioteca estándar de macOS
  interpretada en Linux (110 superadas, una dejada fuera con su razón), la prueba de la página en
  Node (40 comprobaciones), la comprobación con el cliente oficial de TypeScript para MCP (33
  comprobaciones por cada transporte), la ejecución aleatoria profunda con la nueva semilla
  1796408727 y 20,000 rondas, tres minutos de fuzzing para cada uno de los cuatro objetivos (nada
  encontrado en ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido:
  Miri y Loom, porque el script no encontró `unsafe`, ni atómicos, ni `UnsafeCell` en `src/`.
  Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice.
- Las mediciones se hicieron con `measure.py` de 18:27 a 18:55, como se describe arriba.
- Cada comando de la tabla «Qué se ejecutó realmente» del README se ejecutó sobre el código final y
  dio el resultado que nombra la tabla. No se repitió en la máquina con Linux: abrir una página en
  un navegador, para lo que no tiene navegador, y los dos comandos de la sección, para los que allí
  ninguno de los dos clientes tiene sesión iniciada.
- No ejecutado: un cliente en Linux, dos preparaciones de la biblioteca estándar al mismo tiempo, el
  plugin instalado desde GitHub, un envío a un directorio, y en el Mac las 11 pruebas nombradas
  arriba, que se ejecutaron en Linux.

### Publicación de la 0.1.14

Publicado el 2026-12-04: el commit `72ba3d5` con la etiqueta `v0.1.14` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.14 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux (`research/2026-12-04-clients/publication/`):

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.14 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 10.5 segundos y la compilación 9.3 segundos. El primer arranque del comando instalado tardó 14.7 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. El comando instalado tiene 1,733,984 bytes, 88 más que la compilación en el checkout. Esto no se investigó.
- Los pasos de la sección para asistentes con el comando instalado, por su entrada estándar: `rusterpret mcp . --port 0` en una carpeta vacía, con la caché de ese primer arranque. Respondió a `initialize` enseguida como 0.1.14 y listó las 11 herramientas, con `run`, `get` y `evaluate` entre las que no son de solo lectura, y `about` nombró una dirección en un puerto que eligió el sistema. Tras `write` de `index.rs` con `let total: i32 = "42";`, `get` de `/` respondió 500 con `error[E0308]: mismatched types` en `index.rs:2:22`, igual que una petición por HTTP. Tras el `write` corregido las dos respondieron 200 con `<h1>Rusterpret</h1><p>Total: 42</p>`, y una petición con `Host: rebound.example` recibió 403.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.13, lo reemplazó por la 0.1.14 en 9.6 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 14.9 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.13 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con las fuentes de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.14. 29.3 segundos en total, 9.3 segundos para la compilación. El instalador de rustup volvió a avisar de que el directorio personal no era el del usuario, y siguió. Un bash nuevo en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.6 segundos, y `hello.rs` respondió `42`, después `48`.
- Un clon nuevo del repositorio, en `72ba3d5` con la etiqueta `v0.1.14`: el comando instalado sirvió su `examples/vorgaenge/` con A-101 y A-103 para `/vorgaenge?status=offen`, y `cargo test` se superó en su primera ejecución, con 111 superadas y 2 ignoradas, en 87.3 segundos, entre ellas la prueba de la duración máxima de una sesión. Se ejecutó una vez.
- Antes de enviar la entrada para el MCP Registry: el README que crates.io generó para la 0.1.14 contiene `mcp-name: io.github.LEVOGNE/rusterpret` una vez, seguido de `<`, y `mcp-publisher validate` 1.8.21 dio por válido el `server.json` de la etiqueta `v0.1.14`. No se envió nada.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.14

Todo lo enumerado para la 0.1.13 sigue vigente. Además:

- **Un agente solo se entera por un 501 de qué tipos puede tener un parámetro.** Las instrucciones
  de MCP, el prompt `new-page` y las descripciones de las herramientas no los nombran.
- **Un arranque que espera a la preparación de otro proceso espera sin límite** y no escribe nada en
  su log hasta que tiene el bloqueo.
- **En Linux todavía no se ha ejecutado ningún cliente;** allí la preparación tarda unos 15 s, y en
  el Mac Codex 0.174.0 terminó su primer proceso 2.7 s después de su `initialize`.
- **El plugin no se instaló desde GitHub ni en Cowork,** y no se envió nada a ningún directorio.
- **En un Mac** no se ejecutaron las once pruebas de arriba, y no se probó un puerto elegido por
  macOS.

### Errores cometidos en la 0.1.14 y lo que enseñaron

- **Una indicación describía la operación, no lo que causa.** Desde la 0.1.2, `readOnlyHint` era
  true para toda operación que no escribe ningún archivo por sí misma, también para `run`, `get` y
  `evaluate`, que ejecutan una página que puede escribir. Nada lo mostró hasta que un cliente
  decidió según la indicación y ejecutó `get` sin preguntar a una persona. Regla: una indicación
  para un cliente dice lo que una llamada puede causar, incluido el código que ejecuta, y se
  comprueba con un cliente real.
- **Una comprobación del nombre protegía la interfaz y los formularios, y no el resto.** Desde que
  llegó la interfaz en la 0.1.2, las peticiones corrientes de un servidor con la interfaz activa se
  respondían con cualquier nombre. Salió a la luz cuando se consideró un puerto por defecto para el
  registro y el plugin: un valor por defecto habría abierto la carpeta a quien llegue al puerto.
  Regla: antes de que un valor por defecto abra algo que nadie eligió, se comprueba quién puede
  llegar a ello, con qué nombre y por cada vía de entrada.
- **Una frase sobre un cliente escrita antes de que el cliente se ejecutara.** El primer borrador de
  la sección pedía al lector que aprobara las escrituras cuando se le preguntara. Claude Code en su
  modo automático no preguntó nada. Regla: lo que hace un cliente solo se escribe a partir de una
  ejecución registrada de ese cliente, en el modo en que se ejecutó, y para cada cliente por
  separado.
- **Un puerto fijo en un comando impreso para otros.** El borrador usaba 8787, que puede estar
  ocupado y que la máquina de la aceptación no permitía. Regla: un comando impreso para otros no
  ocupa ningún recurso fijo de la máquina.
- **Un modelo de un arranque lento que retenía un solo mensaje.** El primer modelo solo retrasaba la
  respuesta a `initialize`, y Claude Code abre con `server/discover`, así que no vio ningún retraso.
  Regla: un modelo de un servidor lento retiene cada respuesta desde el primer mensaje del cliente,
  en cada proceso que arranque el cliente.
- **Los registros de un perfil en uso llevan ese perfil.** Archivos de la aceptación procedían del
  perfil de Claude Code del propietario, y sus propias instrucciones se veían en la respuesta del
  asistente, en el código fuente y el HTML de la página y en su imagen. Una búsqueda de nombres y
  rutas no lo encontró. Regla: un registro de un perfil en uso se lee por lo que muestra, y no solo
  se busca en él por nombres, antes de que entre en el repositorio.
- **Una prueba de un límite de tiempo que solo comprobaba que se alcanzaba el límite.** La prueba de
  la vida más larga de una sesión esperaba la línea de que la sesión había terminado y comprobaba
  que ya no estaba. No comprobaba cuándo terminaba, así que la pasaban servidores que terminaban una
  sesión a la mitad o al doble de su vida, y esperaba la primera vista previa dentro de la vida, lo
  que una máquina ocupada no concede. Regla: una prueba de un límite de tiempo acota el momento del
  evento por ambos lados y acepta cada respuesta que el límite permite mientras corre.

## 0.1.13 (2026-12-04)

La 0.1.13 trae el playground: `rusterpret playground` sirve una página con un editor para
`index.rs`, una vista previa y el diagnóstico del compilador, y da a cada visitante una sesión
propia. El propietario lo encargó el 2026-12-04, antes de cualquier otro encargo abierto, como un
playground al que llega un enlace. Esta versión es la parte de ese encargo que hoy se puede
demostrar como cierta: el playground en la máquina de la persona que lo inicia. Escucha solo en
`127.0.0.1`, el sistema operativo no separa ninguna sesión de otra, y **no hay ningún playground
público ni ningún enlace**. Hay escrita una máquina virtual para cada sesión que nunca se ha
ejecutado, porque la máquina de pruebas con Linux no puede iniciar ninguna. Se desarrolló y probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### El playground

```console
$ rusterpret playground
rusterpret 0.1.13 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

La página en esa dirección tiene a la izquierda el código fuente de `index.rs` y a la derecha la
vista previa. **Save**, o Ctrl+S (Cmd+S en un Mac), escribe el archivo y vuelve a cargar la vista
previa. Una página que no compila, que llega a algo que Rusterpret no puede ejecutar o que falla en
tiempo de ejecución muestra lo que respondió el servidor en lugar de la vista previa, bajo uno de
cuatro títulos. **Reset** pregunta una vez y después termina la sesión e inicia una nueva. Una
sesión que había terminado se sustituye en el siguiente guardado, con el código fuente que el
visitante tiene en pantalla, y la página dice que la sesión había terminado y que lo guardado se ha
perdido. No nombra ninguna razón, porque solo se entera de que la sesión ya no está; el playground
escribe la razón en su log.

La página con la que empieza una sesión es `examples/playground/index.rs`: tres casos, cada uno con
un botón que lo marca como hecho mediante un formulario, guardado en un archivo de la sesión. La
etiqueta del botón es una constante de la página. Una prueba y el README recorren con ella el
encargo del 2026-12-04: un caso cerrado en una sesión sigue cerrado cuando se cambia y se guarda la
etiqueta, y un segundo visitante empieza sin nada cerrado.

La página está construida con los archivos con los que empieza cada proyecto del propietario, y no
trae nada de fuera: ninguna biblioteca, ninguna fuente, ninguna petición a otra máquina. Su script y
su hoja de estilos se recortaron a lo que usa esta página.

### Una sesión es un Rusterpret propio

- **Una sesión es un proceso: `rusterpret mcp` sobre una carpeta propia.** El playground lo inicia
  y llama a sus operaciones con `tools/call` por su entrada y su salida estándar. La otra opción
  era un servidor con un puerto y un token para cada sesión. La entrada estándar no necesita
  ninguna de las dos cosas, la sesión termina cuando termina el playground, porque su entrada se
  cierra, y lo que pasa del playground a una sesión es un par de flujos de bytes. Un proceso hijo es
  un par así, y también lo es una conexión hacia una máquina virtual, así que el mismo código habla
  con ambos. Una sesión responde a una llamada cada vez.
- **El playground construye cada respuesta él mismo.** De una sesión toma datos, el resultado de
  una operación, y nunca una respuesta terminada. Transmite el estado, el cuerpo, un tipo de medio
  solo si es uno de la lista que usa el propio servidor, y siete cabeceras por su nombre:
  `Location`, `Allow` y las cinco cabeceras `X-Rusterpret-`. Un `Location` solo se transmite
  cuando es una ruta en la sesión, con el prefijo de la vista previa delante. Una sesión que
  alguien haya tomado no puede, por tanto, enviar una cabecera de su elección ni un script a la
  dirección del editor.
- **Un visitante es un token en una cabecera.** `POST /.rusterpret/playground/session` abre una
  sesión y devuelve su token, 16 bytes de la fuente aleatoria del sistema, y
  `POST /.rusterpret/playground/reset` la termina y abre una nueva. La página guarda el token en el
  almacenamiento de sesión de su pestaña y lo envía como `Authorization: Bearer`. No hay cookie, así
  que ninguna petición lleva una sesión sin conocerla, y una segunda pestaña es un segundo
  visitante.
- **Las operaciones de una sesión son la interfaz que ya existe.** Con el token,
  `/.rusterpret/api/<operation>` responde como lo hace la API HTTP de un servidor, con las mismas
  once operaciones, argumentos, resultados y tipos de error, y `/.rusterpret/mcp` habla MCP por
  HTTP para la sesión. La página del playground usa `read`, `write` y `describe` de esa forma y no
  tiene ninguna entrada propia. Dentro del programa, el servidor MCP ya no contiene un servidor:
  contiene algo que responde a una operación y nombra la carpeta servida, y un servidor y una
  sesión son cada uno una de esas cosas.

### La vista previa

- **Una vista previa se nombra con una clave propia,** no con el token:
  `/.rusterpret/preview/<key>/<address of the page>`. Quien ve la dirección de una vista previa,
  en un log o en un `Referer`, no tiene la sesión. El log del playground muestra cuatro caracteres
  de una clave.
- **Toda respuesta de una vista previa va en un sandbox.** Lleva
  `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'` y un
  `frame-ancestors` que nombra al editor, y el marco de la página tiene el mismo `sandbox`. El
  navegador da a un documento así un origen propio, venga de la dirección que venga, de modo que el
  script de la página de un visitante no puede leer el almacenamiento del editor, donde está el
  token. Lo lleva toda respuesta del puerto de las vistas previas, también un 404 fuera de las
  vistas previas y la respuesta a una petición que no se pudo leer, como un formulario de más de
  64 KiB (413) o una cabecera demasiado grande (431). En una sola dirección lo recibe una ruta bajo
  `/.rusterpret/preview/`, hasta donde llegó la línea de la petición.
- **Dos orígenes, o una dirección.** Por defecto las vistas previas vienen de un segundo puerto, un
  segundo origen: el puerto del editor no responde ninguna vista previa, y el puerto de las vistas
  previas no responde nada más. `--one-address` sirve ambos en un puerto, para un lugar que ofrece
  un solo puerto. Entonces solo el sandbox mantiene una vista previa separada del editor, y el
  playground lo dice al iniciar.
- **Una página en una vista previa enlaza de forma relativa.** La vista previa está bajo un
  prefijo, así que `href="/x"` sale de ella y recibe 404. El playground reescribe un `Location` y
  nada en un cuerpo. Un nombre de host para cada sesión dejaría que una página enlazara como
  quisiera. Eso necesita un nombre y un certificado comodín y se decide junto con un host.

### A quién se responde, y durante cuánto tiempo

- **El playground escucha en `127.0.0.1` y no tiene ninguna opción para otra dirección.** `Host`
  tiene que ser `127.0.0.1` o `localhost` con el puerto, o un nombre dado con `--host`, pensado
  para un proxy en la misma máquina. Otro nombre recibe 403 y una frase que nombra `--host`.
- **Una petición que abre, reinicia o usa una sesión no nombra ningún origen ajeno:** ningún
  `Origin`, uno de los nombres conocidos, o cualquier origen cuando el propio navegador dice que la
  petición es del mismo origen (`Sec-Fetch-Site: same-origin`), que es lo que un proxy que
  reescribe `Host` deja de la dirección que escribió el visitante. `cross-site` y `same-site` se
  rechazan. Una vista previa se responde solo por su clave, porque un documento en un sandbox no
  tiene origen que nombrar.
- **Límites:** 8 sesiones a la vez (`--sessions`), y un visitante más allá de ellas recibe 503 con
  el tipo `busy`. Una sesión termina tras 600 segundos sin uso (`--idle`), tras 3,600 segundos en
  cualquier caso (`--lifetime`), y cuando una llamada a ella tarda más de 120 segundos
  (`--call-limit`), que es más de lo que pueden tardar juntos un análisis y la espera de un
  bloqueo. Para terminar una sesión, el playground mata su proceso, cierra él mismo la conexión
  con ella y borra su carpeta, así que una sesión que mantiene abierto su extremo no puede hacer
  esperar a una petición. Un hilo termina las sesiones. Duerme hasta el plazo más temprano que
  conoce y nunca más que el límite de llamada, así que una llamada que empieza mientras duerme se
  termina en su propio plazo.
- **Dentro de una sesión rigen los límites de una petición y de un análisis,** como en cualquier
  Rusterpret con la interfaz activa: 100,000,000 pasos, 1,000 llamadas anidadas, 4 MiB de pila y
  64 MiB de montón por ejecución, 30 segundos por análisis, archivos solo bajo la carpeta de la
  sesión, un entorno vacío para el compilador. Una prueba escribe once intentos de salir en la
  página de un visitante mientras existen un segundo visitante y un archivo de fuera: un archivo
  de fuera y el código fuente de la vecina, cada uno en tiempo de compilación y en tiempo de
  ejecución, un módulo de fuera, un enlace que lleva fuera, el entorno en tiempo de compilación y
  en tiempo de ejecución, una conexión saliente, un bucle sin fin y memoria sin fin. Diez se
  responden con el estado y el tipo de error que tienen en un servidor con `--api`,
  `option_env!("HOME")` no encuentra nada, y después ambas sesiones muestran el ejemplo intacto y
  el archivo de fuera no ha cambiado.

### La frontera que está escrita y no se ha ejecutado

El encargo nombra lo que necesita un playground detrás de un enlace: aislamiento por el sistema
operativo, un entorno de ejecución preparado y de solo lectura, una sesión en memoria, recursos
limitados y ninguna red saliente. Las comprobaciones de arriba no son nada de eso. Se hicieron para
que un programa que escribe páginas por ti no pueda leer lo que no le mostraste, y un error en el
intérprete o en el front end del compilador sería un error con los derechos del usuario que inició
el playground. El análisis de una página está limitado en tiempo y en nada más.

Por eso hay escrita una segunda frontera. Con `--machine`, `--kernel` e `--image`, y `--memory` y
`--processors`, cada sesión es una máquina virtual: el playground escribe un plan para Firecracker
con el kernel, la imagen como dispositivo raíz de solo lectura, el tamaño de la memoria, el número
de procesadores, un dispositivo vsock y ningún dispositivo de red, inicia un Firecracker por sesión
con `--no-api` y ese plan, y llega a la sesión conectándose al socket Unix de la máquina y enviando
`CONNECT 1024`. Su interfaz se leyó en los documentos de Firecracker 1.18.0 y no se escribió de
memoria. En el invitado, un primer proceso de 79 líneas (`guest/`, un paquete propio con los crates
`vsock` y `nix`, porque la biblioteca estándar no tiene socket vsock ni `mount`) monta `/proc` y
dos sistemas de archivos en memoria de 64 MiB cada uno, espera la única conexión y se la da a
`rusterpret mcp` como entrada y salida estándar, como un usuario sin derechos. Cuando la sesión
termina, termina la máquina. `guest/image.py` construye la imagen a partir del programa, las
bibliotecas con las que está enlazado, el código fuente de la biblioteca estándar y la biblioteca
preparada: 559 MB de archivos en un squashfs de 167 MB, construido en 12 segundos.

**Nada de esto se ha ejecutado en una máquina virtual.** El usuario con el que trabajan los agentes
en la máquina de pruebas con Linux no puede abrir `/dev/kvm`. Lo que se ejecutó: se construyó el
primer proceso, se construyó y se listó la imagen, y una prueba inicia el playground con un
sustituto de Firecracker, un script que solo se mantiene vivo, mientras la prueba escucha donde lo
haría Firecracker, responde `OK` y pasa los bytes a una sesión real. Eso muestra que el plan, la
conexión y el final de una sesión encajan. No muestra que Firecracker haga lo que dicen sus
documentos, que el invitado arranque, cuánto cuesta una máquina, ni que ella detenga un solo
ataque. `research/2026-12-04-playground/border.txt` contiene cada archivo descargado con su suma de
comprobación, lo que se leyó y lo que queda sin comprobar.

### Pruebas

106 pruebas, trece más que en la 0.1.12:

- `a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page` recorre el
  encargo: un caso cerrado con el formulario, la etiqueta del botón cambiada, el caso todavía
  cerrado, un segundo visitante con la página intacta. Las funciones del ejemplo también se
  compilan en la prueba y responden lo mismo de forma nativa.
- `the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction`.
- `a_reset_ends_a_session_and_starts_a_fresh_one`,
  `a_session_ends_when_it_was_not_used_for_the_idle_time`, `a_session_ends_at_its_longest_lifetime`
  y `the_playground_takes_no_more_sessions_than_it_was_started_for`.
- `the_playground_keeps_the_application_and_the_previews_apart` y
  `a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them`: qué puerto responde
  qué, las cabeceras de cada tipo de respuesta, los nombres y orígenes que se rechazan.
- `an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp`.
- `a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached`: 40 peticiones que el
  servidor no puede leer, en ambos puertos y en una sola dirección, cada una comprobada por su
  estado y su `Content-Security-Policy` completa.
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket`
  y `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer`, con
  el sustituto descrito arriba. Se ignoran en todo sistema que no sea Linux. La segunda da a dos
  sesiones un invitado que deja de responder, con un tiempo sin uso de 60 segundos y un límite de
  llamada de 2 segundos, y exige que cada sesión termine entre el límite de llamada y 1.5 segundos
  después, una vez para la primera llamada de una sesión y otra para una llamada que empieza
  después de que el hilo que termina las sesiones se haya dormido.
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`, los once intentos descritos arriba.

`command_line_rejects_bad_invocations` recibió las opciones del playground. Un área nueva del
control de pruebas, `playground-page`, ejecuta el script de la página en Node contra un playground
real y un sustituto del documento que cuenta las entradas del historial de la pestaña, y en un
segundo playground con una vida de 3 segundos: 40 comprobaciones. Con el script del primer modelo
fallan 9 de las 35 comprobaciones que tenía entonces, y con el script de `d8a8cfd` las 2 que
comprueban el texto del aviso tras el final de una sesión, como se describe en los errores de más
abajo. Dos áreas más comprueban el formato y el lint del paquete del invitado.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py` el 2026-12-04, tras el
mismo arranque de la máquina que las cifras de la 0.1.1 a la 0.1.12, en el commit `aa1e014`, cuyo
código es el código publicado salvo el número de versión, en dos pasadas: de 14:08 a 15:27, mientras
otro proyecto de la máquina compilaba y probaba con una carga de hasta 54, y de 15:40 a 16:15, con
una carga de 0.4 a 3.5, para las cuatro fases cuyas primeras ejecuciones no sostenían una
comparación. El benchmark, los primeros arranques y las fases `pause` y `pages` se ejecutaron por
turnos contra `rusterpret` 0.1.12 tal como se instala desde crates.io. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método y las dos pasadas, y la salida en bruto de ambas está
en `research/2026-12-04-playground/measure/`.

- **El playground:** una sesión arranca en unos 8 ms, y su primera vista previa, que prepara la
  página en un proceso de análisis nuevo de la sesión, tarda de 71 a 74 ms. Una vista previa sin
  cambios tarda 0.51 ms de mediana, de 0.12 a 0.13 ms más que la misma página desde `serve`, y un
  guardado hasta que la vista previa lo muestra de 24.2 a 29.5 ms, de 0.6 a 2.3 ms más que un
  guardado y un `GET` desde `serve` en la misma ejecución. Una sesión ocupa 128 MiB en sus dos
  procesos tras su primera vista previa y 142 MiB tras 200 guardados, así que las 8 sesiones que un
  playground mantiene por defecto ocupan unos 1.0 GiB.
- **Las páginas responden como en la 0.1.12.** Cada línea del benchmark se solapó con el rango de la
  0.1.12; en una ejecución de la 0.1.13, con 0.75 procesadores de otros procesos, tres líneas tras
  una edición quedaron más altas. `examples/vorgaenge`, `collections.rs` e `integers.rs` quedaron
  más bajos en cada ejecución con los mismos pasos, lo que no se investigó. Las cuatro vías de la
  interfaz quedaron dentro de los rangos de la sección de la 0.1.12 o por debajo.
- **Una instalación nueva en Linux** tardó de 52.2 a 62.2 segundos de instalación única, frente a
  44.9 y 47.5 segundos de la 0.1.12 en dos de sus ejecuciones, con 25.0 a 30.1 s para la toolchain y
  16.6 a 16.9 s para el primer arranque. Los primeros arranques de la segunda pasada, por turnos con
  la 0.1.12, se solapan: de 13.85 a 14.62 s frente a 14.41 a 14.77 s.
- **El programa es un 13.9 por ciento más grande:** 1,727,504 bytes frente a 1,516,368 bytes de la
  0.1.12 una vez instalada. Los archivos de la página del playground y de su ejemplo son 58,721
  bytes de ellos.
- **En la primera pasada la primera petición tras un cambio de la página pequeña de la interfaz
  tardó de 22.7 a 33.2 ms de mediana** en lugar de unos 7 ms, en las tres ejecuciones y por las
  cuatro vías. Lado a lado ambos programas tardaron de 7.0 a 7.6 ms, y la segunda pasada dio de 6.8
  a 7.6 ms. Lo que hizo más lenta la primera pasada no se encontró.

### Verificación de la 0.1.13

- 106 pruebas en `tests/acceptance.rs`, todas en Linux, y 2 que allí se ignoran y que ejecuta
  `measure.py`: el benchmark y la ejecución de resistencia. 105 de ellas arrancan el programa real y
  hablan con él por HTTP, por su entrada estándar o a través de un playground, y una mantiene los
  seis idiomas y el instalador al paso.
- Cada prueba nueva se ejecutó contra el código que corrige: la prueba de la página en Node con el
  script del primer modelo `b2edcb2`, donde fallaron 9 de sus 35 comprobaciones, y con el script de
  `d8a8cfd`, donde fallaron las 2 comprobaciones del aviso; la prueba de las peticiones que no se
  pueden leer y la de una llamada colgada contra el código de `d8a8cfd`, donde fallaron ambas, la
  segunda en 4 de 4 ejecuciones (`research/2026-12-04-playground/corrections-with-d8a8cfd.txt`).
- Comprobaciones independientes del agente «Rusterpret Debugger» en el MacBook con Apple M5 Max y
  macOS 27.0.1, con Chromium 158.0.8127.108, desde fuera como visitante y leyendo el código
  (`research/2026-12-04-playground/probe.txt` y `mac/`):
  - `b2edcb2`, el primer modelo: superó 18 de 19 comprobaciones de un visitante; el marco volvía a
    una vista previa terminada tras un reinicio y tras un paso atrás (el primer error de abajo).
  - `fba5524`, la corrección: superó 19 de 19 comprobaciones y las dos pruebas del historial.
  - `d8a8cfd`, el primer candidato: 19 de 19 comprobaciones y las dos pruebas del historial, doce
    pares de imágenes contra `fba5524`, los límites como visitante, tres tipos de errores de una
    página a través del editor, y las 18 respuestas de la interfaz de un servidor iguales a las de
    `v0.1.12`. La suite: 94 superadas, 0 fallidas, 2 ignoradas y 10 dejadas fuera por su nombre, que
    el agente no ejecuta: las siete que sustituyen una carpeta mientras se ejecuta una llamada o una
    lectura y tres que intentan leer fuera de la carpeta servida o en la sesión de otro visitante,
    entre ellas los ataques de un visitante. Encontró los tres errores de abajo que corrige
    `aa1e014`.
  - `aa1e014`, la comprobación de esas correcciones: 19 de 19 comprobaciones y las dos pruebas del
    historial, un formulario de 65,537 bytes respondido con 413 y el sandbox en las dos puertas y en
    una sola dirección, el aviso sin razón tras la vida más larga, el vigilante en un modelo de los
    tiempos, la prueba de la página en Node con 40 comprobaciones, y la suite: 94 superadas,
    0 fallidas, 4 ignoradas, las mismas 10 dejadas fuera.
  - `6a6f779`, el candidato de la versión, cuyo código es el código publicado: no comprobado en el
    Mac, porque la máquina de la comprobación no estaba disponible antes de la publicación. El
    último estado comprobado allí es `aa1e014`, arriba, cuyo código solo se diferencia en el número
    de versión; la prueba de los documentos se ejecutó en `full` en Linux.
- `uv run --no-project testctl.py full` se superó en una copia aislada del commit `6a6f779`, cuyo
  código es el código publicado, con `RUSTERPRET_REFERENCE` definido. Ejecutado: formato y lint del
  programa, del paquete de fuzzing y del paquete del invitado, las 106 pruebas, las mismas pruebas
  con la biblioteca estándar de macOS interpretada en Linux (105 superadas, una dejada fuera con su
  razón), la prueba de la página en Node (40 comprobaciones), la comprobación con el cliente oficial
  de TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución aleatoria profunda con
  la nueva semilla 1796398725 y 20,000 rondas, tres minutos de fuzzing para cada uno de los cuatro
  objetivos (nada encontrado en ese presupuesto) y `cargo package`. Tomado de una ejecución anterior:
  nada. Omitido: Miri y Loom, porque el script no encontró `unsafe`, ni atómicos, ni `UnsafeCell` en
  `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice.
- Las mediciones se hicieron con `measure.py`, en dos pasadas, como se describe arriba.
- Cada comando de la tabla «Qué se ejecutó realmente» del README se ejecutó sobre el código final y
  dio el resultado que nombra la tabla, entre ellos las 13 líneas del playground. No se repitió:
  abrir una página en un navegador en la máquina con Linux, que no tiene navegador para ello.
- No ejecutado: una sesión en una máquina virtual, en ninguna máquina, y en el Mac las 10 pruebas
  nombradas arriba, que se ejecutaron en Linux.

### Publicación de la 0.1.13

Publicado el 2026-12-04: el commit `f11be59` con la etiqueta `v0.1.13` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.13 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.13 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 10.4 segundos y la compilación 9.1 segundos. El primer arranque del comando instalado tardó 14.8 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,727,488 bytes, 256 más que la compilación en el checkout. Esto no se investigó.
- El playground del comando instalado, con dos puertos y la caché de ese primer arranque: su página respondió 200. Una sesión nueva mostró en su vista previa el ejemplo con el botón `Erledigt`, y su respuesta llevaba `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:20015 http://localhost:20015`; el registro indicó 76 ms para la primera preparación de la página en la sesión. Tras un guardado por la interfaz de la sesión que cambió la etiqueta del botón a `Abhaken`, la vista previa mostró `Abhaken`. Tras un guardado con un error de tipos respondió 500 con `error[E0308]: mismatched types`, y de nuevo 200 tras el guardado que lo corrigió. Una segunda sesión mostró `Erledigt`. Un reinicio dio a la sesión un token nuevo, y su vista previa anterior respondió 404.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.12, lo reemplazó por la 0.1.13 en 9.5 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 14.5 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.12 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.13. 31.7 segundos en total, 9.4 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.7 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `f11be59` con la etiqueta `v0.1.13`, no pasó `cargo test` en su primera ejecución: 105 superadas, 1 fallida, 2 ignoradas, en 80.6 segundos. La prueba que falló, `a_session_ends_at_its_longest_lifetime`, inicia un playground cuyas sesiones duran 2 segundos y espera que la primera vista previa de una sesión responda 200 dentro de ese tiempo; respondió otra cosa. No se sabe qué respondió, porque la prueba borra su carpeta con el registro y el script de esta comprobación solo conservó las líneas que nombraban el fallo. Después, la misma prueba pasó sola 5 de 5 veces, y la suite completa pasó otras 5 de 5 veces con 106 superadas y 2 ignoradas, en 64.3 a 64.5 segundos. En la compilación en modo debug que usa `cargo test`, la primera preparación de la página de una sesión tardó de 408 a 571 ms en un playground iniciado solo. La prueba es lo primero en la 0.1.14.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.13

Todo lo que figura para la 0.1.12 sigue valiendo. Además:

- **Un playground para otros.** No se ha ejecutado ninguna frontera del sistema operativo, así que
  no hay ningún playground público, y el programa no puede escuchar en otra dirección que
  `127.0.0.1`.
- **Una sesión en una máquina virtual** está escrita y no comprobada, como se describe arriba.
  Tampoco se ha ejecutado en ningún sitio: código fuente que hace que el análisis use memoria o
  tiempo sin fin, porque sin frontera se los quitaría a la propia máquina. Faltan un límite de
  tiempo de procesador en el host y el jailer de Firecracker, que necesita derechos.
- **Navegadores.** La página se abrió en Chromium 158 en macOS. Firefox y Safari no la han
  mostrado.
- **El editor** es un campo de texto para el único archivo `index.rs`, sin resaltado. Una sangría
  hecha con la tecla tabulador no la deshace el deshacer del navegador en todos los navegadores.
- **Una página en una vista previa que enlaza desde la raíz** sale de la vista previa.
- **Un playground al que se mata** deja las carpetas de sus sesiones hasta que el siguiente se
  inicia en el mismo puerto. Las sesiones mismas terminan, porque su entrada se cierra.
- **`about` le dice a una sesión la ruta de su carpeta** en la máquina del playground.

### Errores cometidos en la 0.1.13 y lo que enseñaron

- **Un diálogo y un marco compartían el historial de la pestaña.** La página del playground cerraba
  un diálogo retrocediendo un paso en el historial, que es como la página de la que partió deja que
  el gesto de retroceso cierre un diálogo, y mostraba una vista previa nueva dando a su marco una
  dirección nueva. Un marco que navega añade una entrada al historial de su pestaña. Tras un
  reinicio, el paso atrás del diálogo tomaba esa entrada en lugar de la suya, y el marco volvía a
  la vista previa que acababa de terminar. Después de que una sesión terminara por inactividad, el
  botón de retroceso del navegador hacía lo mismo. La máquina con Linux no tiene navegador, así que
  la página se había comprobado por HTTP y ejecutando su script en Node contra un sustituto del
  documento, y ese sustituto no tenía historial. El agente «Rusterpret Debugger» encontró ambas
  cosas en Chromium en un Mac en la primera visita. Regla: una página que contiene un marco con
  documentos ajenos no construye nada sobre el historial de la pestaña. Una vista previa recibe un
  marco nuevo para cada dirección, un diálogo no añade ninguna entrada, y el sustituto del
  documento cuenta las entradas del historial, de modo que la prueba falla con el script tal como
  estaba. Lo que una página hace con el historial, el foco o un marco se ve en un navegador antes
  de mostrarla a nadie. La página corregida superó la misma visita en Chromium 158 en macOS,
  también con pasos atrás sobre las entradas que un formulario había dejado en un marco
  sustituido. Firefox y Safari quedan pendientes.
- **Una sesión que trabajaba contaba como inactiva.** El tiempo sin uso se contaba desde el
  comienzo de la última llamada a una sesión. Una llamada que durase más que ese tiempo, un
  análisis por ejemplo, habría terminado su propia sesión. Se encontró al escribir una prueba con
  un tiempo de inactividad de un segundo, antes de que una ejecución lo mostrara. Regla: un tiempo
  sin uso empieza cuando termina el trabajo, y lo que está trabajando no está inactivo.
- **Una prueba esperaba a hilos que no podían terminar.** Una prueba de la segunda frontera
  pasaba bytes entre un socket y una sesión en dos hilos dentro de `thread::scope`. Cuando falló
  una aserción, el scope esperó a esos hilos, que esperaban al otro extremo, y la ejecución se
  quedó colgada en lugar de fallar. Retuvo la máquina con Linux durante diez minutos poco antes
  de la medición de otro hilo de trabajo y hubo que detenerla a mano. Regla: un hilo que solo
  termina cuando termina el otro lado no se inicia en un scope cuyas aserciones pueden fallar, y
  una prueba nueva que inicia procesos se ejecuta primero sola y con un límite de tiempo.
- **`std::io::copy` entre un socket y una tubería.** La misma prueba se colgaba por una segunda
  razón. `std::io::copy` de un socket Unix a una tubería usa `splice` en Linux, y en la máquina
  con Linux (kernel 7.0.0-44) el proceso que leía la tubería no recibía nada mientras la copia
  esperaba más del socket: quedaba en un sueño no interrumpible, como muestra un programa de 60
  líneas (`research/2026-12-04-playground/splice/`). Con un bucle de `read` y `write` la prueba
  pasa. Regla: donde un proceso lee una tubería alimentada desde un socket, los bytes se pasan
  con `read` y `write`, o el proceso recibe el socket mismo, como hace el primer proceso de un
  huésped.
- **Una respuesta que no llevaba las cabeceras de su puerta.** Toda respuesta de una vista previa
  lleva una `Content-Security-Policy` con `sandbox`, y el playground la ponía donde responde a una
  petición. Una petición que el servidor no puede leer, como un formulario de más de 64 KiB, una
  cabecera demasiado grande o mal formada, o una petición que no llega a tiempo, se responde antes,
  donde se lee la conexión, y esa respuesta salía con la política que todo servidor da a sus
  propios textos, sin `sandbox`. Un visitante veía un marco bloqueado en lugar del 413. El agente
  «Rusterpret Debugger» lo encontró con un formulario de 65,537 bytes, en las dos puertas y con
  `--one-address`. Regla: lo que se promete para toda respuesta de una puerta se pone donde la
  puerta responde, también para una respuesta que llega antes de que se pudiera leer la petición,
  y una prueba envía cada clase de petición ilegible a cada puerta.
- **Un aviso nombraba una razón que la página no conocía.** Cuando un guardado encontraba
  terminada su sesión, la página decía que la sesión llevaba un rato sin usarse. La página solo
  sabe que la sesión ya no está. También puede haber alcanzado su vida más larga o haber terminado
  por una llamada que tardó demasiado. El agente «Rusterpret Debugger» lo vio con `--lifetime 20` y
  una lectura cada 750 ms. El playground conoce la razón y la escribe en su registro. Regla: una
  página dice lo que sabe. El aviso dice ahora que la sesión había terminado, y las dos respuestas
  del servidor que solo nombraban un reinicio y el tiempo sin uso nombran todas las razones o
  ninguna.
- **Un vigilante dormía más allá de un plazo que surgió mientras dormía.** El vigilante de las
  sesiones dormía hasta el plazo más temprano que conocía: el fin del tiempo sin uso, la vida más
  larga o el límite de llamada de una llamada en curso. Una llamada que empezaba después de que se
  durmiera ponía un plazo anterior a su despertar, y nada lo despertaba; con los valores por
  defecto, una llamada colgada se veía así tras hasta 600 segundos y no tras 120. La prueba de la
  máquina tenía un tiempo sin uso más corto que el límite de llamada, y eso ocultaba el error. El
  agente «Rusterpret Debugger» lo encontró en el código y en un modelo de los tiempos. Regla: un
  vigilante duerme como mucho hasta el plazo más temprano que puede surgir mientras duerme, para
  este el límite de llamada, y una prueba de un límite demuestra una cota superior, con un evento
  que ordena sus pasos en lugar de una espera.
- **Una prueba que volvía pronto contaba como superada.** La prueba de una sesión detrás de una
  máquina volvía antes de su primera aserción en todo sistema que no fuera Linux, y la ejecución
  del agente «Rusterpret Debugger» en macOS la contó como superada. Regla: una prueba que no puede
  ejecutarse en un sistema se marca allí como ignorada, con su razón, para que los números digan
  lo que se ejecutó.
- **Una prueba que necesita que un paso termine antes de un tiempo fijo mientras la suite se ejecuta
  a su lado.** `a_session_ends_at_its_longest_lifetime` da a una sesión 2 segundos y espera su
  primera vista previa dentro de ese tiempo. Sola, esa vista previa se prepara en 0.4 a 0.6
  segundos en la compilación en modo debug, pero `cargo test` ejecuta a la vez tantas pruebas como
  hilos tiene la máquina, 32 aquí, y casi todas inician servidores y análisis. En una de seis
  ejecuciones en un clon nuevo de la 0.1.13 publicada, la vista previa no respondió 200. Regla: una
  prueba que necesita que un paso termine antes de un límite de tiempo mide ese paso bajo la carga
  de la suite completa, o toma el límite de un evento en lugar del reloj.
- **Una comprobación tras la publicación que conservó una línea de un fallo.** El script que
  ejecutó `cargo test` en el clon nuevo pasó su salida por un filtro para las líneas del resultado,
  y la prueba borra su carpeta con el registro de su playground, así que se perdió lo que respondió
  la vista previa cuando la prueba falló. Regla: una comprobación conserva en un archivo la salida
  completa de cada ejecución, y una prueba que falla muestra el registro del servidor que inició.

## 0.1.12 (2026-12-04)

La 0.1.12 aplica la regla de la 0.1.11, que una ruta se usa donde se comprobó, a todo lo demás que
comprueba una ruta: las operaciones de la interfaz para programas que leen, escriben, mueven y borran
archivos, la entrega de un archivo, el código fuente de una página y los archivos a partir de los que
se compila una página mientras la interfaz está activa. Con el código de la 0.1.11, una carpeta
sustituida por un enlace simbólico entre la comprobación y el uso sacó de la carpeta servida cada una
de las 15 operaciones de una prueba nueva, por cada una de las tres vías de la interfaz: 13 cambiaron
archivos de fuera y 2 respondieron con un archivo de fuera. Un archivo entregado, el código fuente de
una página, un archivo que incluye una página, la respuesta de `get` y el tamaño que da `describe`
también seguían una sustitución así. Como ahora cada lector de una ruta comprobada está vinculado,
una página puede volver a crear y mover enlaces simbólicos mientras la interfaz está activa, lo que
de la 0.1.9 a la 0.1.11 se rechazaba con 501. Un archivo sin extensión ya no le quita la dirección a
un programa del mismo nombre. Esta sección recoge además que la 0.1.11 publicada pasó la
comprobación en el MacBook. La 0.1.12 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04).

### La 0.1.11 en un Mac, después de su publicación

El agente «Rusterpret Debugger» comprobó la 0.1.11 publicada, la etiqueta `v0.1.11` en `29e7cb9`, el
2026-12-04 a partir de la 01:33 aproximadamente con los pasos 1 a 4 de «Checking a Mac by hand» en
`CONTRIBUTING.md`, en el MacBook del propietario, que imprimió `Mac17,6` como modelo, macOS 27.0.1
(build `26A434`) sobre `arm64`, Apple M5 Max, y con la toolchain fijada
(`rustc 1.102.0-nightly 5f4effd57`, LLVM 23.1.5).

- **Tres instalaciones nuevas desde crates.io** con `measure.py` y la fase `install`: rustup tardó
  0.8, 1.2 y 0.9 segundos, la toolchain 13.1, 10.7 y 12.9 segundos, `cargo install` 10.5, 9.4 y 9.7
  segundos. El primer arranque con una carpeta de caché vacía tardó 8.22, 11.11 y 8.08 segundos, y
  la primera petición después de él 156.05, 161.39 y 156.13 ms. Las 13,299 respuestas, 4,433 por
  ejecución, tuvieron el estado, el cuerpo, la versión y el modo de preparación esperados. La carga
  media del Mac se mantuvo por encima de 0.9 en todas las ejecuciones: 4.62, 5.05 y 8.05 tras las
  esperas más largas.
- **El instalador tal como lo ejecuta un usuario**, descargado de la etiqueta e idéntico byte a byte
  a `install.sh`, instaló la 0.1.11 en un directorio personal vacío en 27.641 segundos. El servidor
  imprimió `rusterpret 0.1.11 serving hello.rs`, la página respondió `42`, y tras cambiar `6 * 7`
  por `6 * 8` respondió `48` 11.3 ms después del cambio.
- **Las pruebas:** `cargo test -- --skip swapped --skip climbs` terminó así: 86 pasaron, ninguna
  falló, el benchmark y la medición `endurance` se ignoraron, y las cuatro pruebas que sustituyen una
  carpeta mientras se ejecuta una llamada se dejaron fuera, como se acordó, porque el agente no las
  ejecuta. Las pruebas tardaron 83.61 segundos. El arnés del agente mantuvo los puertos de los
  servidores en un rango asignado a él; el código fuente y las pruebas de la etiqueta no se
  cambiaron.
- **El ejemplo de guardado:** los dos `POST` para A-101 respondieron 303 con
  `Location: /vorgaenge?erledigt=A-101`, el archivo contenía A-101 una sola vez, y tras un reinicio
  la lista lo mostraba como terminado. Con la carpeta `.daten` en `555`, el `POST` para A-102
  respondió 500 con `Permission denied (os error 13)`, y los seis bytes del archivo no cambiaron.

La comprobación encontró un error en las instrucciones: esperaban tres filas en cada tabla de
`install.txt`, y la tabla de las peticiones tiene una fila para cada una de las dos páginas de
ejemplo en cada ejecución, seis en total. `CONTRIBUTING.md` lo dice ahora. No se ejecutó: el
benchmark contra la 0.1.10 en un Mac en reposo, el quinto paso, que el propietario deja libre, y las
cuatro pruebas que sustituyen una carpeta, que quedan para la comprobación a mano del propietario.

### Las operaciones de la interfaz usan una ruta donde la comprobaron

La interfaz para programas lee, escribe, mueve y borra archivos con sus operaciones `read`, `write`,
`move` y `remove`, igual por la API HTTP, por MCP sobre HTTP y por MCP sobre la entrada estándar.
Hasta la 0.1.11 cada una de ellas comprobaba su ruta, resolviendo la parte de ella que existe y
viendo que está dentro de la carpeta servida y no tiene ninguna parte que empiece por un punto, y
después daba la misma ruta al sistema, que la volvía a seguir. Ahora toman el recorrido de las
llamadas de una página, `Walk` en `src/main.rs`, desde un descriptor abierto de la carpeta servida:

- `read` y `write` recorren la ruta entera. El recorrido lee un enlace del camino o del final, y el
  archivo se abre de forma relativa a la carpeta abierta que contiene su último nombre, con
  `O_NOFOLLOW` y `O_NONBLOCK`, para que una tubería con nombre puesta ahí en ese momento no retenga
  la petición. Solo se lee un archivo regular.
- `write` crea las carpetas que faltan una a una: cada una se recorre y se comprueba, y se crea en
  la carpeta abierta de encima. Una carpeta de la ruta que es un enlace a una carpeta se sigue, como
  antes, y un archivo en el lugar de una carpeta termina la operación con el error que da
  `fs::create_dir_all`, `File exists` para la carpeta del archivo y `Not a directory` por encima de
  ella, como en la 0.1.11.
- Una ruta que pasa por un enlace que no lleva a ninguna parte se rechaza con 403, como en la
  0.1.11, donde la comprobación no podía resolver un enlace así: `write` no crea el destino que le
  falta a un enlace, y `read`, `move` y `remove` rechazan una ruta así antes de decir que falta un
  archivo. La ruta nueva de `move` también se rechaza con 403 cuando es un enlace a un nombre que
  empieza por un punto o fuera de la carpeta, antes de mirar el origen, como en la 0.1.11.
- `move` y `remove` recorren la carpeta que contiene el último nombre y usan el nombre de forma
  relativa a ella. Nunca siguen un enlace al final de una ruta: `remove` borra un enlace y no aquello
  a lo que lleva, y `move` rechaza un enlace, como antes.
- Lo que se rechazaba se sigue rechazando con 403: una ruta que sale de la carpeta, un nombre que
  empieza por un punto, un enlace que lleva fuera o a un nombre así, y cada archivo salvo el servido
  cuando se sirve un solo archivo. Una ruta con un archivo en el lugar de una carpeta es un archivo
  que falta (404) para `read`, `move` y `remove`, como antes, y el orden en que `move` mira sus dos
  rutas es el de la 0.1.11.

`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
lo muestra. Ejecuta 15 operaciones sobre rutas bajo `tor`, por cada una de las tres vías: leer un
archivo y un enlace a él, escribir un archivo existente, un archivo nuevo, un archivo en una carpeta
nueva y un archivo en una carpeta, mover un archivo a una carpeta, una carpeta, un archivo a una
carpeta nueva, un archivo a la carpeta servida y un archivo de la carpeta servida a `tor`, y borrar
un archivo, un enlace, una carpeta vacía y un archivo en una carpeta. Con `RUSTERPRET_GATE`
definida, cada operación anuncia cada ruta que ha comprobado y espera antes de usarla. La prueba
ejecuta cada operación una vez sin sustitución y después una vez por cada anuncio, y en ese momento
aparta `tor` y pone en su lugar un enlace a una carpeta fuera del sitio que contiene los mismos
nombres con otros contenidos. Primero comprueba el estado: la carpeta de fuera con los nombres, los
modos, los contenidos y las marcas de tiempo de todas sus entradas antes y después, y el enlace.
Después comprueba la respuesta: tras la última comprobación es la respuesta sin sustitución, y el
sitio, con la carpeta apartada en el lugar de `tor`, contiene lo que deja la operación sin
sustitución; tras una comprobación anterior, una ruta posterior de la operación topa con el enlace y
se rechaza con 403. Cuando se rechaza, la carpeta servida contiene lo que contenía antes, salvo las
carpetas vacías que la operación creó en su ruta antes de la sustitución. Imprime los eventos, los
dos estados y la respuesta en cada ejecución, y que la sustitución llegó en la comprobación a la que
iba destinada. De 153 sustituciones, 99 se rechazaron en una ruta posterior y 54 se usaron donde se
comprobaron, y nada de fuera cambió. Sin sustitución, las tres vías responden igual, y un `read` no
cambia nada.

La misma prueba contra el código de la 0.1.11, con solo el anuncio añadido al final de su
comprobación (`research/2026-12-04-interface`), dio este resultado por cada una de las tres vías:

| Operaciones | Tras una sustitución, con el código de la 0.1.11 |
| --- | --- |
| `read` de un archivo y de un enlace a él | respondió con el contenido del archivo de fuera |
| `write` de un archivo existente, un archivo nuevo, un archivo en una carpeta nueva y un archivo en una carpeta | escribió los archivos de fuera, y creó allí la carpeta nueva |
| `move` de un archivo a una carpeta, de una carpeta y de un archivo a una carpeta nueva | movió las entradas de la carpeta de fuera dentro de ella |
| `move` de un archivo a la carpeta servida y de un archivo de la carpeta servida a `tor` | movió el archivo de fuera a la carpeta servida, y el archivo de la carpeta servida fuera |
| `remove` de un archivo, un enlace, una carpeta vacía y un archivo en una carpeta | los borró fuera |

En Linux, el camino de un sistema sin ruta vinculada se forzó de nuevo con una compilación que
buscaba `/proc/self/fdX` y `/.volX`: nada de fuera cambió en 150 sustituciones, y leer a través de
un enlace terminó con 500 y el mensaje de que el sistema de archivos no nombra ningún archivo de
forma relativa a una carpeta abierta, porque allí el recorrido no puede leer un enlace.

Los dos primeros candidatos de esta versión, `b63f9d5` y `e1760f1`, respondieron nueve casos de
forma distinta a la 0.1.11 sin ninguna sustitución, lo que encontró la comprobación independiente
(consulta «Verificación de la 0.1.12»). Una tabla de 15 rechazos en
`api_is_closed_without_its_switch_its_token_and_its_own_origin` plantea ahora cada uno de ellos,
espera la respuesta de la 0.1.11 y comprueba después que la carpeta no ha cambiado, con nombres,
modos, contenidos y marcas de tiempo: enlaces que no llevan a ninguna parte al final y en medio de
una ruta, un enlace movido a un nombre oculto, un archivo que falta y uno existente movidos sobre un
enlace que no lleva a ninguna parte y sobre un enlace a un archivo oculto, y un archivo en el lugar
de una carpeta para cada operación. La misma tabla pasa con la 0.1.11 y falla con los dos
candidatos.

### Cada lectura de una ruta comprobada

Tres lugares más comprobaban una ruta y la usaban después, y ninguno de ellos figuraba en el trabajo
pendiente de la 0.1.11:

- **La entrega de un archivo.** Una dirección se resuelve a la ruta canónica de un archivo dentro de
  la carpeta servida, y después el archivo se abría por esa ruta. Ahora se abre desde la carpeta
  servida, una carpeta cada vez, con `O_NOFOLLOW`, y solo se entrega un archivo regular. Un archivo
  cuya ruta cambió entre medias se responde con 404. El tamaño que da `describe` para un archivo se
  lee del mismo modo desde la carpeta abierta que lo contiene, sin abrir el archivo, para que un
  archivo que no se puede leer siga teniendo su tamaño; un archivo que ya no está responde 404,
  donde la 0.1.11 daba 0 bytes.
- **El código fuente de una página,** que el servidor lee en cada petición para ver si ha cambiado,
  se lee del mismo modo.
- **Los archivos a partir de los que se compila una página mientras la interfaz está activa.** El
  compilador pide cada módulo y cada archivo incluido, y de cada uno se comprobaba que estuviera
  dentro de la carpeta servida y después se leía por su ruta. Ahora la ruta se recorre desde `/` y
  entra en la carpeta servida a través de su descriptor abierto cuando llega a ella, como hace la
  ruta absoluta de una página, y el archivo se lee de forma relativa a la carpeta abierta. Los
  fuentes de la biblioteca estándar se leen como antes. Sin la interfaz, una página se compila a
  partir de los archivos que nombra, tal como están escritos, como antes.

`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
retiene cada uno de ellos en el momento entre la comprobación y el uso: el servidor anuncia
`read <path>` antes de leer un archivo entregado o el código fuente de una página cuando
`RUSTERPRET_GATE_READS` está definida, y el compilador anuncia las rutas del recorrido. Cinco
peticiones, cada una sustituida en cada anuncio: `/tor/datei.txt`, la página `/tor/seite`, una
página que incluye `tor/datei.txt`, y `get` y `describe` de `/tor/datei.txt` a través de la
interfaz. En 6 sustituciones no se respondió nada de lo que hay fuera: el archivo no se encontró
(404, también dentro de la respuesta de `get`), la página no se pudo leer (500), la página que
incluye el archivo no compiló cuando la sustitución llegó antes de que el compilador lo leyera y
mostró el archivo de dentro cuando llegó después, y `describe` respondió 404. La prueba exige cada
anuncio que espera y la respuesta exacta tras cada sustitución. Con el código de la 0.1.11 y los
mismos anuncios, 5 de las 6 respondieron con lo que hay fuera: el archivo, la página de fuera se
ejecutó, el archivo incluido, la respuesta de `get` y su tamaño.

Algunas rutas se siguen leyendo por sus nombres, y ninguna de ellas da un archivo del usuario a una
página o a un programa: los fuentes de la biblioteca estándar, que están fuera de la carpeta servida,
donde ninguna página puede cambiarlos; los fuentes a partir de los que se preparó una página, que se
vuelven a leer en cada petición solo para ver si han cambiado; los nombres que lista `pages`, cada
uno de los cuales se comprueba contra la carpeta servida antes de mostrarse; y la propia carpeta
servida, que cada petición abre por su ruta canónica, ya que lo que hay por encima de ella está
fuera del alcance de una página.

¿Quién podía hacer una sustitución así? Otro programa del usuario puede, pero de todos modos ya
alcanza los archivos. Una página también podía, sin la interfaz: en la 0.1.11 una página podía crear
un enlace `pub` a `x/../..` mientras `x` no existía, lo que se permitía porque el destino de un
enlace que no lleva a ninguna parte no se puede juzgar, y después crear la carpeta `x`, tras lo cual
el enlace llevaba a la carpeta por encima de la servida. Una petición de `/pub/geheim.txt` que se
había comprobado antes de que la página hiciera esto entregaba entonces el archivo `geheim.txt` por
encima de la carpeta servida. `research/2026-12-04-interface/held.py` retiene esa petición en la
compuerta: la 0.1.11 respondió con el archivo de fuera, la 0.1.12 con 404. Sin la interfaz, el
código fuente de una página puede leer cualquier archivo en tiempo de compilación, así que esto no
daba a una página nada que no pudiera alcanzar de todos modos. Con la interfaz activa, las páginas
no podían crear enlaces en la 0.1.11, y esa regla era lo que se lo impedía.

### Enlaces de una página mientras la interfaz está activa

La 0.1.9 rechazaba con 501 `symlink` y el cambio de nombre de un enlace mientras la interfaz está
activa, porque un enlace de una página podía hacer que una ruta comprobada llevara fuera de la
carpeta antes de usarse. Cada lugar que comprueba una ruta la usa ahora donde la comprobó: las
llamadas de una página, las operaciones de la interfaz, la entrega de un archivo, el código fuente
de una página y el compilador. Por eso la 0.1.12 levanta la regla. Una página crea y mueve enlaces
como de forma nativa. Un enlace a un nombre que empieza por un punto o fuera de la carpeta se sigue
rechazando al crearse, porque entonces se recorre su destino, y cada uso posterior lo vuelve a
recorrer, también un enlace que no llevaba a ninguna parte cuando se creó. Cuando se sirve un solo
archivo, una página no puede crear ningún enlace, porque no alcanza ningún otro nombre.

`a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder` crea
el caso de la sección anterior con la interfaz activa: una petición de `/pub/geheim.txt` y lo mismo
a través de `get` de la interfaz se retienen tras su comprobación, una página aparta `pub`, crea el
enlace `pub` a `x/../..` y la carpeta `x`, y responde `Ok(()) Ok(()) Ok(())` como de forma nativa.
La prueba lee el archivo por encima de la carpeta servida a través del enlace, y las peticiones
retenidas responden 404. `read` de la interfaz rechaza la ruta con 403.
`a_page_reaches_no_hidden_file_while_the_interface_is_on` crea y mueve enlaces con la interfaz
activa, y rechaza un enlace a `.env`. La prueba de 24 llamadas con una carpeta sustituida entre la
comprobación y el uso ejecuta ahora con `--api` la llamada que crea un enlace como las demás,
comparada con el programa nativo en cada sustitución.

### Un archivo sin extensión y un programa del mismo nombre

Una dirección que nombra exactamente un archivo se respondía con ese archivo antes de buscar un
programa del mismo nombre. Una página que guardaba sus datos en un archivo `doppelt` junto a
`doppelt.rs` perdía su dirección `/doppelt` frente a ese archivo, como encontró una prueba de la
versión 0.1.9. Ahora responde un programa en su dirección también cuando un archivo sin extensión
tiene el mismo nombre, como ya hace cuando lo tiene un archivo `.html`. La respuesta nombra el
archivo en `X-Rusterpret-Hidden`, el registro dice que el programa tiene prioridad, `pages` lista el
archivo sin dirección y con `hidden_by`, y `describe` lo nombra en `hides`. El archivo no tiene otra
dirección, así que un navegador no lo obtiene mientras el programa esté ahí; la interfaz lo sigue
leyendo. Un archivo cuyo nombre tiene un punto no se ve afectado: `/about.html` y `/notes.txt`
entregan el archivo como antes.

El motivo es la dirección de la página: es `/doppelt` porque la página es `doppelt.rs`, y un archivo
que la propia página puede escribir no debería quitarle esa dirección en silencio, ni los datos de
una página deberían llegar a un navegador que pide la página.

### Pruebas

93 pruebas, tres más que en la 0.1.11:

- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
  `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
  y `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  se describen más arriba.

Cambiado: `api_is_closed_without_its_switch_its_token_and_its_own_origin` plantea los 15 rechazos
descritos más arriba y el tamaño de un archivo de modo 000 a través de `describe`, que deja fuera
con su motivo cuando las pruebas se ejecutan con los derechos de root;
`a_page_reaches_no_hidden_file_while_the_interface_is_on` espera que se creen y se muevan enlaces;
la prueba de 24 llamadas con una carpeta sustituida entre la comprobación y el uso compara la
llamada que crea un enlace con el programa nativo también con `--api`;
`folder_serves_pages_files_and_programs` pone un archivo `calc` junto a `calc.rs`, y
`pages_lists_what_answers_and_follows_no_link_to_a_folder` espera que `/README` ejecute
`README.rs`. Los procesos de análisis de un servidor con la interfaz activa, que empiezan con un
entorno vacío, conservan `RUSTERPRET_GATE` y `RUSTERPRET_GATE_READS` para que una prueba pueda
retenerlos.

El auxiliar que pregunta si el sistema nombra una carpeta abierta, al que tres pruebas llaman al
mismo tiempo, usaba una carpeta por proceso de pruebas. El 2026-12-04 una llamada eliminó la carpeta
de otra en una máquina ocupada, y
`remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` falló
con `NotFound` en el auxiliar después de que sus dos casos respondieran como debían. Ahora el
auxiliar usa una carpeta propia para cada llamada.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, tres ejecuciones cada
una, salvo la fase `pause`, con 15 arranques por fila, y la fase `pages`, con una ejecución por
versión, el 2026-12-04 entre las 10:07 y las 10:56, tras el mismo arranque de la máquina que las
cifras de la 0.1.1 a la 0.1.11, sobre el commit `3f7f65c`, cuyo código es el código publicado. El
benchmark, los primeros arranques y las fases `pause` y `pages` se ejecutaron por turnos contra
`rusterpret` 0.1.11 tal como se instala desde crates.io. Para las cuatro vías de la interfaz y para
una instalación nueva, las cifras de la 0.1.11 son las de su propia sección, que se midió en una
máquina en reposo. La medición `endurance` y las fases `written` y `long` no se ejecutaron. Esta vez
la máquina estaba ocupada: las pruebas, el fuzzing y Miri de otros dos proyectos se ejecutaron
durante toda la mañana, y una espera de una máquina en reposo de las 08:00 a las 10:07 no encontró
ninguna. Otros procesos usaron de 0.05 a 1.33 procesadores durante las ejecuciones del benchmark y
de 0.12 a 2.08 durante las de la interfaz, y 10 de las 19 esperas de `measure.py` de una carga por
debajo de 0.9 no la alcanzaron. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una instalación nueva en Linux** tardó 44.9 y 47.5 segundos de puesta a punto única en dos
  ejecuciones y 102.5 segundos en la primera, que comenzó con una carga de 4.75, frente a 41.8 a
  43.4 de la 0.1.11. Después, la primera petición tras un arranque del servidor tarda de 30.1 a 31.6
  ms para `examples/calculator.rs` y de 49.5 a 50.7 ms para la página y el módulo de
  `examples/vorgaenge`, una petición sin cambios de 0.28 a 0.30 ms y de 0.38 a 0.46 ms, y la primera
  petición tras un cambio de 6.5 a 7.4 ms y de 23.3 a 24.3 ms, contados desde el final del guardado,
  con un cliente en Python.
- **Una petición de una página preparada tarda unos pocos microsegundos más.** En cada petición, el
  servidor abre la carpeta servida y después el código fuente de la página relativo a ella: un
  `openat`, un `close` y un `lseek` más que la 0.1.11, contados con `strace`. Una petición de una
  página preparada de 7 líneas tardó de 0.179 a 0.206 ms en la mediana frente a 0.144 a 0.198 ms, y
  su petición más rápida quedó de 6 a 16 µs por encima de la de la 0.1.11 en cada par de
  ejecuciones.
- **Por lo demás, las páginas responden tan rápido como en la 0.1.11, dentro de los rangos de las
  ejecuciones.** La primera petición tras una edición del programa de 196 líneas tardó de 36.69 a
  37.18 ms frente a 37.36 a 40.29 ms, y `fib(27)` de 32.51 a 34.19 ms frente a 33.89 a 34.57 ms. La
  primera petición de un proceso nuevo quedó más alta en una ejecución, la que tuvo menos carga de
  otros procesos, y la primera petición tras una edición de un módulo en las dos ejecuciones que
  encontraron 0.59 y 0.61 procesadores de otros procesos. `math.rs` tardó de 3.43 a 3.47 ms frente a
  3.33 a 3.38 ms con los mismos pasos; con los programas uno junto a otro, la 0.1.11 instalada y el
  código de la 0.1.11 y de la 0.1.12, compilados los dos de la misma manera, lo respondieron sin
  ningún orden que siga al código.
- **Las cuatro vías de la interfaz:** en la primera ejecución, con 0.12 procesadores de otros
  procesos, cada fila quedó dentro del rango de la sección de la 0.1.11 o como mucho 0.006 ms por
  encima para una página sin cambios y 0.38 ms tras un cambio. Las otras dos ejecuciones encontraron
  1.67 y 2.08 procesadores y quedaron más altas.
- **El programa es un 2.2 por ciento más grande:** 1,520,104 bytes frente a 1,487,272 bytes de la
  0.1.11 una vez instalada. El primer arranque con una carpeta de caché vacía tarda de 14.64 a 14.78
  s hasta que se imprime la dirección, frente a 14.07 a 14.80 s.

### Verificación de la 0.1.12

- 93 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 92 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Comprobación independiente del primer candidato `b63f9d5` por el agente «Rusterpret Debugger» en
  la máquina con Linux, por HTTP y leyendo el código, contra `8aa9c5d`, cuyo código es el de la
  versión 0.1.11: dos falsos éxitos sin ninguna sustitución, `describe` de un archivo de modo 000
  con 0 bytes en lugar de 4, y `write` a través de un enlace a un archivo que falta, que creó ese
  archivo donde la 0.1.11 lo rechazaba con 403, y cinco respuestas con otro estado: un enlace movido
  a un nombre oculto (400 pasó a 403), un archivo que falta movido sobre un enlace que no lleva a
  ninguna parte (403 pasó a 404), uno existente movido sobre él (403 pasó a 400), leer un enlace que
  no lleva a ninguna parte (403 pasó a 404), y un archivo en el lugar de una carpeta para `read`,
  `move` y `remove` (404 pasó a 500). Los siete casos responden ahora como en la 0.1.11. El agente
  leyó el código buscando lugares que todavía comprueban una ruta y la usan por su nombre, que
  enumera la sección de más arriba, y encontró que las tres pruebas nuevas no comparaban la carpeta
  servida tras un rechazo, no exigían la respuesta exacta tras una sustitución y no comparaban la
  carpeta de fuera en la prueba de un enlace que crea una página; las tres lo hacen ahora. El agente
  no ejecutó las pruebas que sustituyen una carpeta, porque los puertos que puede usar no incluyen
  los puertos libres que toman las pruebas.
- Comprobación de los cambios del segundo candidato `e1760f1` por el mismo agente: los dos falsos
  éxitos y los cinco estados responden como en la 0.1.11, y también los 22 casos de su primera
  matriz y los ejemplos. Encontró dos respuestas más de `move` que diferían sin sustitución: sobre un
  enlace a un archivo oculto, un archivo existente daba 400 y uno que falta 404, donde la 0.1.11
  rechazaba la ruta nueva con 403. Ahora responden como en la 0.1.11. También encontró que la prueba
  de las lecturas no exigía que la sustitución llegara en la lectura a la que iba destinada; las dos
  pruebas que sustituyen lo exigen ahora.
- Cada caso nuevo se ejecutó contra el código que corrige: las operaciones de la interfaz contra el
  código de la 0.1.11 con solo el anuncio añadido, donde las 15 operaciones alcanzaron lo de fuera
  por cada una de las tres vías; las lecturas contra el código de la 0.1.11 con los mismos anuncios,
  donde 5 de 6 respondieron con lo que hay fuera; la página que crea un enlace mientras se retiene
  una entrega, sin la interfaz contra la 0.1.11, que entregó el archivo de fuera; y el camino de un
  sistema sin ruta vinculada, forzado en una compilación que buscaba rutas que no existen.
- Comprobaciones independientes del agente «Rusterpret Debugger» en el MacBook con Apple M5 Max y
  macOS 27.0.1, con las siete pruebas que sustituyen una carpeta mientras se ejecuta una llamada o
  una lectura dejadas fuera, como se acordó, porque el agente no las ejecuta:
  - `3f7f65c`, el tercer candidato, cuyo código es el código publicado: pasaron 85 pruebas, la
    prueba de los documentos falló porque las traducciones aún no estaban hechas, y 2 se ignoraron.
    Los 15 rechazos de la interfaz respondieron como en Linux, y un archivo de modo 000 tenía 4
    bytes en `describe`. Las 70 respuestas de `files.rs` fueron iguales byte a byte a Rust nativo, y
    las 24 llamadas de la página de la frontera respondieron como el programa nativo con y sin
    `--api`.
  - `714fb6c`, el candidato de la publicación: `cargo test` terminó con 86 pruebas
    pasadas, ninguna fallida y 2 ignoradas.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `714fb6c`, cuyo
  código es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del
  programa y del paquete de fuzzing, las 93 pruebas, las mismas pruebas con la biblioteca estándar
  de macOS interpretada en Linux (92 pasaron, una omitida con su motivo), la comprobación con
  el cliente oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la
  ejecución aleatoria en profundidad con la semilla nueva 1796380184 y 20,000 rondas, que ejecuta todas
  las páginas de la revisión, tres minutos de fuzzing para cada uno de los cuatro objetivos (sin
  encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior:
  nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún
  `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución
  lo dice.
- Las mediciones se ejecutaron con `measure.py`, como se describe más arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final y dieron el resultado que nombra la tabla. Una línea no se repitió: abrir una página en un
  navegador, porque el navegador de esa máquina no puede abrir direcciones locales.

### Publicación de la 0.1.12

Publicado el 2026-12-04: el commit `6b6a426` con la etiqueta `v0.1.12` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.12 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.12 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 10.4 segundos y la compilación 8.6 segundos. El primer arranque del comando instalado tardó 15.0 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,516,368 bytes, 3,736 menos que la compilación en el checkout. Esto no se investigó.
- Las llamadas nuevas con el comando instalado, con `--api`: una página que creó un enlace simbólico a `about.html`, lo movió y leyó el archivo a través de él respondió `Ok(()) Ok(()) Ok(556)`, y `about.html` tiene 556 bytes. Junto a `doppelt.rs`, un archivo `doppelt` dejó la dirección `/doppelt` al programa, que respondió `7` con `X-Rusterpret-Hidden: doppelt`, y el registro dijo `note: doppelt.rs takes precedence over doppelt`.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.11, lo reemplazó por la 0.1.12 en 9.6 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 20.2 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.11 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.12. 38.9 segundos en total, 9.0 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 15.1 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `6b6a426` con la etiqueta `v0.1.12`, pasó `cargo test` con 93 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.12

Todo lo que figura para la 0.1.11 sigue valiendo. Además:

- **Un archivo cuya ruta cambió entre la comprobación y la entrega** se responde con 404, también
  cuando la ruta nueva lleva a un archivo dentro de la carpeta servida.
- **`move` puede reemplazar un archivo** que aparece en su ruta nueva entre la comprobación y el
  cambio de nombre, porque la biblioteca estándar no tiene ningún cambio de nombre que se niegue a
  reemplazar un archivo. El archivo reemplazado está dentro de la carpeta servida. La 0.1.11 hacía
  lo mismo.
- **En un sistema de archivos sin ruta vinculada** la interfaz no lee ni escribe a través de un
  enlace y responde 500, donde la 0.1.11 sí lo hacía.
- **Las pruebas que sustituyen una carpeta mientras se ejecuta una llamada,** cuatro de la 0.1.11 y
  las tres nuevas, no se han ejecutado en un Mac.

### Errores cometidos en la 0.1.12 y lo que enseñaron

- **Se corrigió un lugar de un tipo y no se buscaron los demás.** La 0.1.11 vinculó las llamadas de
  una página y nombró las operaciones de la interfaz como trabajo pendiente. La entrega de un
  archivo, el código fuente de una página y el compilador comprobaban una ruta y la usaban después
  del mismo modo, y nadie los había nombrado. Salieron a la luz cuando la decisión sobre los enlaces
  preguntó a qué lectores podía sacar fuera un enlace de una página. Regla: cuando se corrige un
  tipo de error, se busca en el código cada lugar con la misma forma, aquí cada comprobación de una
  ruta seguida de un uso de la misma ruta, y cada uno se corrige o se nombra como trabajo pendiente.
- **Una regla que protegía una comprobación débil la ocultaba.** El 501 para los enlaces mientras la
  interfaz está activa impedía a las páginas aprovechar tres lugares que comprobaban una ruta y la
  usaban después, y esos lugares se quedaron como estaban. Regla: una restricción que protege una
  comprobación débil se anota junto con la comprobación que protege, como trabajo pendiente sobre
  esa comprobación.
- **Una comprobación que no puede juzgar lo que todavía no existe.** Un enlace cuyo destino no existe
  se permite al crearse, y una carpeta creada después puede llevarlo fuera. Solo se puede juzgar el
  uso de una ruta. Regla: una frontera se comprueba en cada uso, a través del objeto que se usa.
- **Una forma nueva comprobada contra ataques, no contra las respuestas antiguas.** Los dos primeros
  candidatos pasaron todas las pruebas que sustituyen una carpeta y aun así respondieron nueve casos
  normales de forma distinta a la 0.1.11: enlaces que no llevan a ninguna parte o que llevan a un
  archivo oculto, un archivo en el lugar de una carpeta, un archivo que no se puede leer. La
  comprobación por ruta había dado esas respuestas como efecto secundario, y nadie las había
  anotado. Regla: cuando se sustituye la forma en que se resuelve una ruta, las respuestas de la
  versión anterior para los casos límite de una ruta se toman como tabla y se comparan antes de las
  pruebas de ataque, y una prueba de un rechazo comprueba también que nada cambió.
- **Una salida esperada descrita en lugar de copiada.** Los pasos para un Mac esperaban tres filas en
  cada tabla de `install.txt`. La tabla de las peticiones tiene dos filas por ejecución. Regla: la
  salida esperada en las instrucciones se toma de una ejecución real.
- **Una medición que debía arrancar sola.** La medición de esta versión debía arrancar a las 04:12,
  en una ventana tranquila acordada con el resto del trabajo de la máquina, mediante un proceso que
  el trabajo de la publicación dejó en marcha al detenerse para esperar. El proceso terminó con él,
  y no se midió nada. La medición se ejecutó a las 10:07, en una máquina ocupada. Regla: quien
  espera una ejecución propia se queda con ella hasta que termina, y una ventana tranquila la
  aprovecha quien mide, no un temporizador.

## 0.1.11 (2026-12-04)

La 0.1.11 cierra el hueco entre la comprobación de una ruta y su uso. Hasta la 0.1.10, cada llamada
de una página que recibe una ruta comprobaba la frontera de la carpeta servida en esa ruta y después
daba la misma ruta al sistema, que la volvía a seguir. Una carpeta de la ruta que entre medias se
sustituía por un enlace simbólico sacaba la llamada de la carpeta servida: con el código de la
0.1.10, 20 de 22 llamadas alcanzaron archivos de fuera tras una sustitución así, y 17 de 21 con la
interfaz para programas activa. Ahora cada ruta se recorre desde un descriptor abierto de la carpeta
servida, una carpeta cada vez, sin seguir ningún enlace que el propio recorrido no haya leído, y el
último nombre se usa de forma relativa a la carpeta abierta que lo contiene. El recorrido corrige
además un error silencioso: `fs::symlink_metadata` de un enlace que apunta a sí mismo respondía
`FilesystemLoop`, donde Rust nativo da el enlace. Una página puede ahora cambiar su carpeta de
trabajo y fijar las marcas de tiempo de un archivo. Una comprobación en un Mac encontró dos
diferencias más, que están corregidas: en macOS `fs::canonicalize` acepta un archivo seguido de `/`,
y una barra final sigue un enlace donde Linux no lo hace. Esta sección recoge además que la 0.1.10
publicada pasó la comprobación en el MacBook. Las operaciones de la interfaz para programas no han
cambiado. La 0.1.11 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La 0.1.10 en un Mac, después de su publicación

El agente «Rusterpret Debugger» comprobó la 0.1.10 publicada, la etiqueta `v0.1.10` en `f6ded2a`, el
2026-12-03 a partir de las 22:29 aproximadamente con los pasos de «Checking a Mac by hand» en
`CONTRIBUTING.md`, en el MacBook del propietario, que imprimió `Mac17,6` como modelo, macOS 27.0.1
(build `26A434`) sobre `arm64`, Apple M5 Max con 18 procesadores lógicos y 64 GiB de memoria, y con
la toolchain fijada (`rustc 1.102.0-nightly 5f4effd57`).

- **Tres instalaciones nuevas desde crates.io** con `measure.py` y la fase `install`: rustup tardó
  1.1, 2.1 y 1.0 segundos, la toolchain 20.2, 21.6 y 18.3 segundos, `cargo install` 10.4, 7.7 y 9.5
  segundos, 31.7, 31.4 y 28.8 segundos en total. El primer arranque con una carpeta de caché vacía
  tardó 8.07, 8.09 y 8.04 segundos, y la primera petición después de él 158.80, 164.97 y
  159.31 ms. Las 13,299 respuestas, 4,433 por ejecución, tuvieron el estado, el cuerpo, la versión y
  el modo de preparación esperados. La carga media del Mac se mantuvo por encima de 0.9 en todas las
  ejecuciones: 6.39, 5.11 y 5.02 tras las esperas más largas.
- **El instalador tal como lo ejecuta un usuario**, descargado de la etiqueta e idéntico byte a byte
  a `install.sh`, instaló la 0.1.10 en un directorio personal vacío en 23.234 segundos. El servidor
  imprimió su dirección a los 8.687 segundos, la página respondió `42` a los 8.846 segundos, y tras
  cambiar `6 * 7` por `6 * 8` respondió `48` 12 ms después de que empezara el cambio.
- **Las pruebas:** `cargo test` terminó con el código de salida 0: 88 pasaron, ninguna falló, el
  benchmark y la medición `endurance` se ignoraron, en 91.788 segundos con la compilación. El arnés
  del agente mantuvo los puertos de los servidores en un rango asignado a él; el código fuente y las
  pruebas de la etiqueta no se cambiaron. La prueba de una carpeta sustituida después de abrirse
  imprimió `bound true` y `Err(NotADirectory)` con el estado 200 para el destino dentro del sitio y
  para el de fuera, los dos destinos conservaron cada entrada con su nombre, su tamaño y su marca de
  tiempo, el enlace se quedó, y la carpeta apartada quedó vacía. Los eventos muestran el orden del
  Mac: `zwei` se listó y se vació antes de `x.txt` y `tief`.
- **El ejemplo de guardado:** los dos `POST` para A-101 respondieron 303 con
  `Location: /vorgaenge?erledigt=A-101`, el archivo contenía A-101 una sola vez, y tras un reinicio
  la lista lo mostraba como terminado. Con la carpeta `.daten` en `555`, el `POST` para A-102
  respondió 500 con `Permission denied (os error 13)`, y el archivo no cambió ni un byte.

No se ejecutó: el benchmark contra la 0.1.9 en un Mac en reposo, el quinto paso, que el propietario
deja libre para ello.

### Una ruta se usa donde se comprobó

Cada llamada de una página que recibe una ruta pasa ahora por un solo recorrido, `Walk` en
`src/main.rs`. Empieza en un descriptor de la carpeta servida, que una petición abre una vez, en la
carpeta de trabajo de la página, o en la carpeta abierta que nombra una llamada (`fstatat` de una
entrada de un listado). Toma la ruta nombre a nombre:

- Una carpeta del camino se abre de forma relativa a la carpeta anterior, con `O_NOFOLLOW` y
  `O_DIRECTORY`, en Linux con `O_PATH` y en macOS con `O_EXEC`, para que se pueda atravesar una
  carpeta en la que una página puede buscar pero que no puede leer, como de forma nativa.
- El sistema no sigue ningún enlace del camino. El recorrido lo lee a través de una ruta vinculada a
  su carpeta abierta y continúa con su destino: de forma relativa a esa carpeta, o desde la raíz
  para un destino absoluto. Tras 40 enlaces responde `FilesystemLoop`, como hace Linux.
- `..` sube a través de la carpeta abierta. En la propia carpeta servida sale de ella, lo que se
  reconoce por el dispositivo y el inodo de la carpeta, y una ruta que termina fuera se rechaza como
  antes. Un recorrido que subió se comprueba una vez más al final: desde la carpeta a la que llegó,
  hacia arriba hasta la carpeta servida. Una carpeta que otro programa mueve fuera de la carpeta
  servida mientras una página trabaja en ella no se puede abandonar hacia arriba.
- El último nombre se da al sistema de forma relativa a la carpeta abierta que lo contiene: `openat`,
  `fstatat`, `mkdirat`, `unlinkat` y `renameat` a través de `std::fs::Dir`. Donde la biblioteca
  estándar no tiene una llamada así, para un cambio de permisos, una carpeta con un modo, un enlace
  simbólico o duro y la lectura de un enlace, la llamada recibe una ruta que nombra la propia
  carpeta abierta: `/proc/self/fd/<descriptor>/<name>` en Linux y `/.vol/<device>/<inode>/<name>` en
  macOS. En un sistema de archivos que no ofrece ninguna de las dos, estas llamadas terminan con
  501, igual que una ruta a través de un enlace.
- Una llamada que sigue el último enlace, como `fs::read` o `fs::metadata`, lo resuelve en el
  recorrido y después usa el nombre con `O_NOFOLLOW` o su equivalente. Si entre medias aparece ahí
  un enlace, el recorrido vuelve a empezar.
- Dos lugares siguen dando al sistema una ruta más larga, y ninguno usa un archivo a través de ella:
  `fs::canonicalize` pide al sistema la grafía de la ruta a la que llegó el recorrido, que en macOS
  es la grafía que tiene la carpeta, y la conserva solo cuando está dentro de la carpeta servida y
  nombra el archivo que encontró el recorrido, por su dispositivo y su inodo; `remove_dir_all`
  conserva las rutas de las carpetas que lista para encontrar el listado del nivel superior, como
  desde la 0.1.9.

Las reglas de la 0.1.10 se quedan: una ruta que termina fuera de la carpeta servida, un enlace que
crea una página y que llevaría fuera, y con la interfaz activa un nombre oculto, se rechazan con 501
y la ruta que dio la página. Si una entrada de un listado está oculta se decide ahora también a
través de la carpeta abierta.

`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` lo
muestra. La página `tests/programs/border.rs` tiene 24 llamadas sobre rutas bajo `tor`: leer, una
ruta con `..`, una ruta absoluta, escribir, crear, añadir al final, los metadatos de un archivo y de
un enlace, un listado y los metadatos de sus entradas, una ruta canónica, permisos, leer y crear un
enlace, un enlace duro, crear y borrar carpetas, borrar, renombrar y copiar un archivo,
`remove_dir_all`, un cambio de la carpeta de trabajo y las marcas de tiempo de un archivo. Con
`RUSTERPRET_GATE` definida, el servidor anuncia cada ruta que ha comprobado y espera antes de usarla.
La prueba ejecuta cada llamada una vez sin sustitución y después una vez por cada anuncio así, y en
ese momento aparta `tor` y pone en su lugar un enlace a una carpeta fuera del sitio, que contiene los
mismos nombres con otros contenidos. Lo hace con y sin `--api`, compara cada respuesta con la misma
llamada del programa nativo sobre una carpeta sin sustituir, e imprime los eventos, la carpeta de
fuera antes y después, la carpeta apartada y la respuesta en cada ejecución. Nada de fuera cambia.
Tras la última comprobación de una llamada, la respuesta es la nativa y la carpeta apartada contiene
lo que deja allí la llamada nativa, como si la llamada hubiera llegado justo antes de la sustitución.
Tras una comprobación anterior de una llamada con dos rutas, la ruta posterior topa con el enlace y
se rechaza con 501.

La misma prueba contra el código de la 0.1.10, con solo el anuncio añadido al final de su
comprobación, dio este resultado para las 22 llamadas que admite
(`research/2026-12-03-border/swap-with-0.1.10.txt`):

| Sin la interfaz | Con la interfaz activa |
| --- | --- |
| 13 llamadas cambiaron la carpeta de fuera: escribir, crear, añadir al final, permisos, un enlace, un enlace duro, dos formas de crear una carpeta, borrar una carpeta y un archivo, renombrar, copiar, y `remove_dir_all`, que borró entradas allí | 11 llamadas cambiaron la carpeta de fuera: las mismas sin crear un enlace, que se rechaza mientras la interfaz está activa, y sin `remove_dir_all`, que intentó borrar la carpeta de allí y que el sistema detuvo solo porque no estaba vacía |
| 7 llamadas respondieron con lo que hay fuera: leer de tres maneras, el tamaño del archivo, un listado, los tamaños de sus entradas y una ruta canónica que nombraba la carpeta de fuera | 5 llamadas respondieron con lo que hay fuera: leer de tres maneras, el tamaño del archivo y la ruta canónica |
| `symlink_metadata` y `read_link` de un enlace dieron respuestas que no permiten distinguir las dos carpetas | el listado y sus entradas se rechazaron como ocultos, porque la comprobación de una entrada volvía a leer su ruta |

Con la interfaz activa, 17 llamadas alcanzaron lo de fuera: las 11 que cambiaron algo allí, las 5
que respondieron con lo que hay allí y `remove_dir_all`, que intentó borrar la carpeta de allí.

Una segunda prueba, `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`,
cambia la carpeta de trabajo de una página a `tor/unter`, mueve `tor` fuera del sitio en ese momento
y deja que la página lea `../datei.txt`. La respuesta es 501 con la ruta. Sin la comprobación al
final de un recorrido que subió, la página leía el archivo de la carpeta que se había movido fuera.

En Linux, el camino de un sistema sin ruta vinculada se forzó con una compilación que buscaba
`/proc/self/fdX` y `/.volX`: nada de fuera cambió, las cinco llamadas que necesitan una ruta
vinculada y cada llamada cuya ruta pasa por un enlace terminaron con 501, también una ruta que topó
con la carpeta sustituida, y un listado tras la sustitución con el 501 de la 0.1.10
(`research/2026-12-03-border/swap-without-a-bound-path.txt`).

### Un enlace que apunta a sí mismo

`fs::symlink_metadata` y `fs::read_link` describen un enlace y no lo siguen. Hasta la 0.1.10, la
comprobación de la frontera seguía un enlace hasta su final para ver adónde lleva, también para
estas llamadas, y un enlace que apunta a sí mismo terminaba esa comprobación con `FilesystemLoop`,
que la página recibía como la respuesta del sistema. Rust nativo da los metadatos del enlace. El
nuevo caso 32 de `tests/programs/files.rs` lo encontró para `fs::symlink_metadata`; con el código de
la 0.1.10 es la única respuesta de ese caso que difiere. Ahora la comprobación sigue el enlace como
antes, pero un enlace que no se puede resolver hasta su final ya no cambia la respuesta de una
llamada que no lo sigue.

### Una barra final

Un nombre con una barra al final ya nunca se da al sistema. Linux y macOS lo tratan de forma
distinta, y la comparación nativa en los dos sistemas lo encontró (`research/2026-12-03-border`):
cuando el último nombre antes de la barra es un enlace, macOS lo sigue en cada llamada de la
comparación, así que `rmdir` de `link/` borra la carpeta que nombra el enlace, `mkdir` de `link/`
crea el destino que le falta al enlace, y `rename` de `link/` renombra esa carpeta. Linux nunca lo
sigue ahí: responde `NotADirectory` para `rmdir` y `rename` y `AlreadyExists` para `mkdir`. Dado al
sistema con su barra, el nombre habría permitido a macOS seguir un enlace que el recorrido no había
leído. El recorrido sigue ahora por sí mismo un enlace así en un Mac y nunca en Linux, y el
intérprete da los errores de cada sistema para una barra tras un archivo, tras un nombre que falta y
tras un enlace: `mkdir` de `file/` responde `NotADirectory` en macOS y `AlreadyExists` en Linux, y
crear `new/` con `File::create` responde `NotFound` en macOS e `IsADirectory` en Linux. Un caso
nuevo de `files.rs` ejecuta 36 llamadas así en los dos sistemas y compara cada respuesta y el estado
de la carpeta después con el programa nativo. El agente «Rusterpret Debugger» ejecutó las mismas
llamadas como programa nativo en el MacBook; una compilación que aplicaba las reglas de macOS en
Linux dio los mismos estados de la carpeta para las 36 llamadas y las mismas respuestas para 34; las
otras dos, `unlink` de una carpeta y de un enlace a una carpeta, difieren solo en el error que da el
kernel: `IsADirectory` en Linux, `PermissionDenied` en macOS.

### Una ruta canónica en macOS

En un Mac, `fs::canonicalize` de `file.txt/` da la ruta del archivo, donde Linux responde
`NotADirectory`. El agente «Rusterpret Debugger» lo encontró en el candidato `d787ef8`, que respondió
`NotADirectory` en el MacBook con el estado 200. `realpath` en macOS es un bucle de su biblioteca de
C, no una llamada al kernel (`stdlib/FreeBSD/realpath.c` en la Libc de Apple): se salta las partes
vacías y `.`, y `..` quita la última parte que resolvió, también tras un archivo. En un Mac, el
recorrido para `fs::canonicalize` hace ahora lo mismo: `file/` y `file/.` nombran el archivo,
`file/..` su carpeta, y `file/x` es `NotADirectory`. Diez rutas más de `files.rs` lo comprueban en
los dos sistemas.

### La carpeta de trabajo y las marcas de tiempo de un archivo

`std::env::set_current_dir` cambia la carpeta de trabajo de la página durante el resto de la
petición. Tiene que estar dentro de la carpeta servida, se mantiene como carpeta abierta, y las rutas
relativas empiezan allí, también para `fs::canonicalize` y `std::env::current_dir`. La petición
siguiente vuelve a empezar en la carpeta servida, igual que un programa nativo empieza en la carpeta
en la que se inicia.

`File::set_times` y `File::set_modified` fijan las marcas de tiempo a través del archivo abierto:
`futimens` en Linux, donde una marca de tiempo se puede omitir (`UTIME_OMIT`) o fijar al momento
presente (`UTIME_NOW`), y `fsetattrlist` en macOS, que la biblioteca estándar de macOS usa para las
marcas de tiempo de modificación, de acceso y de creación. En Linux no se puede fijar la marca de
tiempo de creación de un archivo, así que una página de macOS interpretada en Linux recibe
`Unsupported` para ella.

Un caso nuevo de `files.rs` compara las dos con Rust nativo: dos marcas de tiempo con nanosegundos,
una marca de tiempo anterior a 1970, marcas de tiempo fijadas a través de un archivo abierto solo
para lectura, un conjunto vacío de marcas de tiempo, y una página que cambia a una carpeta, lee y
escribe allí, sube con `..`, no consigue cambiar a un archivo ni a una carpeta que falta, y vuelve
atrás.

### Pruebas

90 pruebas, dos más que en la 0.1.10:

- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` y
  `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` se describen más
  arriba.

`tests/programs/files.rs` tiene tres casos más, comparados dos veces con Rust nativo como los demás:
el 32, con una carpeta en la que se puede buscar pero que no se puede leer, cadenas de enlaces, un
enlace a sí mismo, barras finales, permisos a través de un enlace, una carpeta con un modo bajo un
enlace y una ruta absoluta que sale de la carpeta servida y vuelve; el 33, las marcas de tiempo de un
archivo y la carpeta de trabajo; el 34, las 36 llamadas con una barra final. El caso 25 tiene diez
rutas más para `fs::canonicalize`.

`rust_outside_the_scope_is_reported` usaba `std::env::set_current_dir` como llamada que no se
admite. Ahora usa `std::os::unix::fs::chown`, que se sigue respondiendo con 501.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, con tres ejecuciones de
cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una
ejecución por versión, el 2026-12-03 entre las 23:34 y las 00:02 del día siguiente, tras el mismo
arranque de la máquina que las cifras de la 0.1.1 a la 0.1.10, sobre el commit `e5d4f0e`, cuyo
código es el código publicado. El benchmark, los primeros arranques y las fases `pause` y `pages` se
ejecutaron por turnos contra `rusterpret` 0.1.10 tal como se instala desde crates.io. Para las
cuatro vías de la interfaz y para una instalación nueva, las cifras de la 0.1.10 son las de su
propia sección. La medición `endurance` y las fases `written` y `long` no se ejecutaron. Los demás
procesos usaron de 0.04 a 0.09 procesadores durante cada ejecución en la que se cuentan. Las cifras
están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una instalación nueva en Linux** tarda de 41.8 a 43.4 segundos de puesta a punto única, frente a
  42.2 a 42.6 de la 0.1.10. Después, la primera petición tras un arranque del servidor tarda de 29.5
  a 30.1 ms para `examples/calculator.rs` y de 47.9 a 49.6 ms para la página y el módulo de
  `examples/vorgaenge`, una petición sin cambios, de 0.28 a 0.29 ms y de 0.39 a 0.51 ms, y la
  primera petición tras un cambio, de 6.2 a 6.3 ms y de 22.4 a 22.7 ms, contados desde el final del
  guardado, con un cliente en Python.
- **Las páginas responden tan rápido como en la 0.1.10 o más rápido, dentro de la diferencia entre
  dos compilaciones.** Una petición de una página preparada de 7 líneas tardó de 0.144 a 0.165 ms
  frente a 0.174 a 0.194 ms, la primera petición tras una edición del programa de 59 líneas, de 8.09
  a 8.17 ms frente a 8.26 a 8.37 ms, un expediente que ya está guardado de 0.415 a 0.420 ms frente a
  0.477 a 0.507 ms, y el arranque, las demás primeras peticiones tras una edición, el límite de
  pasos y guardar un expediente nuevo tardaron lo mismo que en la 0.1.10. `fib(27)` tardó de 33.47 a
  33.78 ms frente a 32.36 a 33.37 ms, y `numbers.rs` y `math.rs` quedaron algo más altos con los
  mismos pasos. Con los programas uno junto a otro, el código de la 0.1.10 y el código de la 0.1.11,
  compilados cada uno a partir de un crate empaquetado, ejecutaron `fib(27)`, `math.rs`,
  `integers.rs` y `numbers.rs` igual de rápido, o más rápido con la 0.1.11; compilados desde el
  checkout, `math.rs` quedó un 2.2 por ciento más alto con la 0.1.11. La 0.1.10 instalada ejecutó
  `fib(27)` más rápido que cada compilación de su propio código hecha en esta máquina: la diferencia
  sigue a la compilación y no al código.
- **Las cuatro vías de la interfaz** tardan lo mismo que en la sección de la 0.1.10, en las dieciséis
  filas.
- **El programa es un 3.1 por ciento más grande:** 1,487,232 bytes frente a los 1,442,272 bytes de la
  0.1.10 tal como se instala. El primer arranque con una carpeta de caché vacía tarda de 14.34 a
  14.70 s hasta que se imprime la dirección, frente a 14.40 a 14.56 s.

### Verificación de la 0.1.11

- 90 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 89 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Cada caso nuevo se ejecutó contra el código que corrige: la prueba de una carpeta sustituida entre
  la comprobación y el uso, contra el código de la 0.1.10 con solo el anuncio añadido, donde 20 de 22
  llamadas alcanzaron lo de fuera sin la interfaz y 17 de 21 con ella; la prueba de una carpeta
  movida fuera de la carpeta servida, sin la comprobación de un recorrido que subió, donde la página
  leyó el archivo de fuera; el caso 32 de `files.rs`, contra el código de la 0.1.10, donde
  `fs::symlink_metadata` de un enlace a sí mismo difería; el camino de un sistema sin ruta
  vinculada, forzado en una compilación que buscaba rutas que no existen; y las reglas de macOS para
  una barra final, forzadas en una compilación en Linux, que dio 34 de las 36 respuestas nativas del
  MacBook, y las otras dos son el error del propio kernel.
- Comprobaciones independientes del agente «Rusterpret Debugger», en el MacBook con Apple M5 Max y
  macOS 27.0.1:
  - `d787ef8`, el primer candidato: 64 de 66 respuestas de `files.rs` iguales a Rust nativo, las
    otras dos la ruta canónica de `file.txt/` en macOS, un error silencioso del candidato (consulta
    «Una ruta canónica en macOS»). Un programa del agente mostró en APFS que `mkdir`, `symlink`,
    `link`, `fchmodat` y `readlink` a través de `/.vol/<device>/<inode>/<name>` alcanzan la carpeta
    que se abrió, también después de renombrarla, y que `O_EXEC` abre una carpeta en la que se puede
    buscar pero que no se puede leer. Una lectura del código encontró que un enlace se seguía leyendo
    por su ruta donde no existe ninguna ruta vinculada, que un nombre conservaba su barra final, y
    que `..` desde una carpeta movida fuera de la carpeta servida no se comprobaba; las tres cosas
    están corregidas.
  - Las 36 llamadas con una barra final como programa nativo, que mostraron que macOS sigue un
    enlace antes de la barra.
  - `b802c8f`: las 70 respuestas de `files.rs`, los casos 0 a 34 dos veces, iguales byte a byte a
    Rust nativo, entre ellas las de los casos 25, 32, 33 y 34 con el estado de la carpeta después de
    cada una de las 36 llamadas; `unlink` de una carpeta respondió `PermissionDenied` en los dos
    lados. Pasaron 86 pruebas, con las tres pruebas de una carpeta sustituida dejadas fuera por el
    agente, y las 24 llamadas de la página de la frontera respondieron como el programa nativo con y
    sin `--api`, con `bound true`.
  - `9e42947`, el candidato de la publicación: pasaron 86 pruebas, entre ellas la prueba de los
    documentos, ninguna falló y 2 se ignoraron, y la página de la frontera respondió como el programa
    nativo sin sustitución, con `bound true`. El agente dejó fuera las cuatro pruebas que sustituyen
    una carpeta mientras se ejecuta una llamada, también cuando se le pidieron, porque no reproduce
    la sustitución de una ruta durante un acceso en curso a un archivo. Estas cuatro pruebas no se
    han ejecutado en un Mac para la 0.1.11.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `9e42947`, cuyo
  código es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del
  programa y del paquete de fuzzing, las 90 pruebas, las mismas pruebas con la biblioteca estándar de
  macOS interpretada en Linux (89 pasaron, una omitida con su motivo), la comprobación con el
  cliente oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la
  ejecución aleatoria en profundidad con la semilla nueva 1796341570 y 20,000 rondas, que ejecuta todas
  las páginas de la revisión, tres minutos de fuzzing para cada uno de los cuatro objetivos (sin
  encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior:
  nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún
  `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución
  lo dice.
- Las mediciones se ejecutaron con `measure.py` sobre `e5d4f0e`, como se describe más arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final y dieron el resultado que nombra la tabla, también el formulario enviado a través de la API
  HTTP y la página nueva que cambia su carpeta de trabajo. Una línea no se repitió: abrir una página
  en un navegador, porque el navegador de esa máquina no puede abrir direcciones locales.

### Publicación de la 0.1.11

Publicado el 2026-12-04: el commit `29e7cb9` con la etiqueta `v0.1.11` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.11 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.11 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 17.6 segundos y la compilación 12.3 segundos. El primer arranque del comando instalado tardó 19.8 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,487,272 bytes, 40 más que la compilación en el checkout. Esto no se investigó.
- Las llamadas nuevas con el comando instalado: una página que cambiaba su carpeta de trabajo a `daten`, leía allí un archivo y fijaba su marca de tiempo de modificación respondió `true eins 1000000000`; una página que leía `../outside.txt` respondió con 501 y `which lies outside the served folder`; una página que llamaba a `std::os::unix::fs::chown` respondió con 501 y el nombre de la función.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.10, lo reemplazó por la 0.1.11 en 9.0 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 17.5 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.10 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.11. 33.1 segundos en total, 8.8 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 16.8 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `29e7cb9` con la etiqueta `v0.1.11`, pasó `cargo test` con 90 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.11

Todo lo que figura para la 0.1.10 sigue valiendo, salvo cambiar la carpeta de trabajo y las marcas
de tiempo de un archivo, a lo que responde la 0.1.11. Además:

- **Un sistema de archivos sin ruta vinculada.** Donde ni `/proc/self/fd` ni `/.vol` nombran una
  carpeta abierta, un cambio de permisos, una carpeta con un modo, un enlace simbólico o duro, la
  lectura de un enlace y cada ruta a través de un enlace terminan con 501. En Linux `/proc` está
  disponible; en un Mac `/.vol` se probó en el volumen APFS del MacBook, y no se probó un volumen de
  otro sistema de archivos en un Mac.
- **Una carpeta movida fuera de la carpeta servida por otro programa** mientras una página la tiene
  abierta, como su carpeta de trabajo o como un listado, sigue siendo utilizable para esa petición
  por los nombres que hay dentro de ella, como en un programa nativo. Subir desde ella se rechaza.
- **Las cuatro pruebas que sustituyen una carpeta mientras se ejecuta una llamada no se han
  ejecutado en un Mac.** En el MacBook el recorrido se comprobó con los 35 casos de `files.rs`, las
  36 llamadas con una barra final, la página de la frontera sin sustitución y un programa que usó
  `/.vol/<device>/<inode>/<name>` después de un cambio de nombre (consulta «Verificación de la
  0.1.11»).
- **La marca de tiempo de creación de un archivo** solo se puede fijar en un Mac.
- **Una cadena de enlaces** se sigue hasta 40 enlaces, el límite de Linux, también en un Mac, cuyo
  kernel se detiene después de 32 (`MAXSYMLINKS` en sus cabeceras). Esto está leído, no ejecutado:
  una cadena de 33 a 40 enlaces respondería en un Mac donde Rust nativo da `FilesystemLoop`.

### Errores cometidos en la 0.1.11 y lo que enseñaron

- **Una frontera comprobada en un momento y usada en otro.** Desde la 0.1.6 una página solo podía
  alcanzar archivos dentro de su carpeta, y las pruebas lo mostraban para cada ruta que lleva fuera.
  Ninguna de ellas cambiaba una carpeta entre la comprobación y el uso, y con el código de la 0.1.10
  una sustitución en ese momento dejó salir 20 de 22 llamadas. El hueco se conocía y figuraba en
  «Open work», pero solo como posibilidad; la prueba que hace la sustitución mostró lo que alcanza.
  Regla: una comprobación que protege un recurso se hace sobre el mismo objeto que se usa después,
  aquí la carpeta abierta, y una prueba de una comprobación así cambia el estado entre la
  comprobación y el uso.
- **El kernel no es el único que resuelve una ruta.** El primer candidato daba al sistema el nombre
  con su barra final, confiando en Linux, que nunca sigue un enlace ahí; macOS sí lo hace. Y
  `realpath` en macOS es un bucle de la biblioteca de C con reglas propias. Las dos cosas se
  encontraron solo en el Mac. Regla: lo que el recorrido entrega al sistema no lleva ninguna parte
  que el sistema resolvería por sí mismo, y para una función de la biblioteca de C que hace más de
  una llamada al sistema, se lee el código fuente de esa biblioteca en cada target antes de imitarla.
- **Una comprobación de una plataforma pedida al final.** Las pruebas que sustituyen una carpeta
  eran la demostración que la orden de trabajo pedía en Linux y en un Mac. El agente que comprueba
  el Mac las dejó fuera en cada candidato y, cuando se le pidieron en el último, dijo que no
  reproduce la sustitución de una ruta durante un acceso en curso a un archivo. Regla: lo que una
  comprobación en una plataforma puede y no puede ejecutar se acuerda en el primer candidato, y una
  comprobación que allí nadie puede ejecutar se nombra como abierta antes de preparar la publicación.
- **Una comprobación que seguía lo que solo debía describir.** La comprobación de la frontera seguía
  un enlace hasta su final también para las llamadas que describen el enlace, y convertía un enlace a
  sí mismo en un error del sistema. Regla: una comprobación que rechaza una ruta deja sin cambios la
  respuesta de la propia llamada dondequiera que deja pasar la ruta.

## 0.1.10 (2026-12-03)

La 0.1.10 lee cada rama que toma la biblioteca estándar porque se prepara con `--cfg miri`, en `std`,
`core`, `alloc` y los crates a partir de los que se construyen, y juzga cada una por lo que puede ver
una página. Una de ellas daba un resultado erróneo sin ningún error, y está corregida: 148 funciones
de la biblioteca llevan `#[track_caller]` solo para Miri, así que un pánico dentro de una operación
atómica con un orden de memoria no válido, o dentro de `offset_from` para un tipo de tamaño cero,
nombraba la línea de la página en lugar de la línea de la biblioteca. También está corregido un
segundo error silencioso: desde la 0.1.0 el servidor cortaba cada línea de una página que empezaba
como una de las dos notas del hook de pánico por defecto, también sin pánico, y ahora el intérprete
deja fuera solo lo que escribe el hook. Tres diferencias se quedan y están documentadas: las
características del procesador detectadas en tiempo de ejecución, los bytes de
`mem::uninitialized`, y en x86_64 el orden de una tabla hash con un hasher fijo, su memoria y la
capacidad de una pequeña, de los cuales solo la capacidad es nueva. En macOS, una
carpeta que una página tiene abierta se lista ahora a través de `/.vol/<device>/<inode>`, y
`remove_dir_all` da allí el resultado nativo cuando se sustituye una carpeta. Otras 34 formas de
llamada se comparan con Rust nativo. Esta sección recoge además que las pruebas finales de la 0.1.9
pasaron en un MacBook con Apple M5 Max después de que se publicara la 0.1.9, lo que corrige dos
afirmaciones de su registro de cambios. Las operaciones de la interfaz para programas no han
cambiado. La 0.1.10 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La 0.1.9 en un Mac, después de su publicación

El agente «Rusterpret Debugger» ejecutó las pruebas de `e036d9f` el 2026-12-03 de las 14:44:32 a las
14:45:42 en el MacBook del propietario, que imprimió `Mac17,6` como modelo y macOS 27.0.1 (build
`26A434`) sobre `arm64`. Funcionaba con su batería, entre el 78 y el 79 por ciento, con una carga
media del último minuto de 1.59 a 1.75, y con una copia propia de la toolchain fijada
(`rustc 1.102.0-nightly 5f4effd57`). `e036d9f` contiene el código y las pruebas de la 0.1.9:
`git diff e036d9f v0.1.9 -- src tests` está vacío, y la etiqueta difiere en 19 archivos Markdown.
`/proc/self/fd` no existe allí.

- **Las pruebas:** `cargo test` terminó con el código de salida 0: 84 pasaron, ninguna falló, el
  benchmark y la medición `endurance` se ignoraron, en 60.12 segundos.
- **Una carpeta sustituida después de abrirse:** la prueba pasó en la ejecución completa y una vez
  más sola. Para el destino dentro del sitio y para el de fuera, las cinco entradas del destino
  conservaron sus nombres, tamaños y marcas de tiempo, la carpeta que se había apartado perdió
  exactamente las entradas cuyo borrado anunció el mecanismo de retención, y `baum/a` seguía siendo
  un enlace. Un observador propio del agente, que solo leía las carpetas de esa prueba, vio en su
  última lectura con el enlace en su sitio que en la carpeta apartada quedaban `tief` y `tief/y.txt`
  y que `x.txt`, `zwei` y `zwei/z.txt` habían desaparecido, dentro y fuera. El Mac lista las entradas
  de una carpeta en otro orden que Linux, así que `zwei` y `x.txt` se borraron a través de la carpeta
  abierta antes de llegar a `tief`.
- **Lo que esta ejecución no muestra:** la prueba imprimía sus eventos y su estado solo cuando
  fallaba, así que la ejecución no registró ni el código de estado de la respuesta ni el orden de
  los eventos. El código de la 0.1.9 responde 501 en ese punto en un Mac, y ninguna cifra de esta
  ejecución lo muestra. El primer candidato de la 0.1.10, `8312749`, todavía listaba por la ruta en
  un Mac, como hace la 0.1.9, y su prueba, que los imprime en cada ejecución, mostró 501 en
  `baum/a/tief` para los dos destinos (consulta «Un listado en macOS a través de `/.vol`»).

Dos afirmaciones del registro de cambios de la 0.1.9 ya no se sostienen: el punto «Las pruebas
finales de la 0.1.9 no se han ejecutado en un Mac» de «Todavía no admitido en la 0.1.9», y el punto
de «Verificación de la 0.1.9» que dice que la prueba cambiada de `e036d9f` no se ejecutó en un Mac.
Las dos se quedan en la sección de la 0.1.9 tal como se escribieron cuando se publicó, y la 0.1.9
publicada no ha cambiado.

### Las ramas que toma la biblioteca para Miri

Rusterpret prepara la biblioteca estándar con `--cfg miri` (desde la 0.0.3), para que la biblioteca
evite el código para un procesador concreto. Cada crate de la preparación se compila con esa opción:
`std`, `core` con `core_arch` y `core_simd`, `alloc`, `std_detect`, `panic_unwind`, `unwind`, `test`,
`compiler_builtins` con su `libm`, `hashbrown`, `memchr` y los crates del backtrace. La 0.1.9 leyó
`std/src/sys/fs` y `std/src/sys/pal` tras un error silencioso en `remove_dir_all`. La 0.1.10 lee el
resto: cada línea del código fuente de la toolchain fijada que nombra `miri` fuera de un comentario
(31 en `std`, 138 en `core`, 56 en `alloc`, 40 en `core_arch`, 7 en `core_simd`, 8 en el backtrace,
1 en `std_detect`, 2 en `panic_unwind`, 3 en `test`, 8 en `libm`, 4 en `hashbrown` y 2 en `memchr`),
para Linux sobre x86_64 y para macOS con Apple Silicon.

Una rama cuenta como alcanzada solo cuando una ejecución lo muestra: una compilación del programa en
la que la llamada que hace la rama se saca de la tabla del intérprete, de modo que una página que la
alcanza termina con 501 en esa llamada, o un resultado que solo puede dar la rama. Una rama que nombra
el código y que ninguna ejecución alcanza está «leída». La tabla da cada lugar, si una página puede
ver la diferencia con Rust nativo y qué se hizo.

| Dónde | Qué hace la rama para Miri | ¿Lo puede ver una página? | Leída, ejecutada | Resultado |
| --- | --- | --- | --- | --- |
| `core`, `alloc`, `std`: `#[cfg_attr(miri, track_caller)]` en 148 funciones compiladas para Linux sobre x86_64 (115 en `core`, 26 en `alloc`, 7 en `std`) y en 147 para macOS, que no tiene `cmpxchg16b` | da a la función el lugar de quien la llama, así que un pánico dentro de ella, o dentro de una función con `#[track_caller]` a la que llama, nombra ese lugar | sí: un pánico de una operación atómica con un orden de memoria no válido o de `offset_from` y `offset_from_unsigned` para un tipo de tamaño cero nombraba la línea de la página, en el mensaje y en `PanicHookInfo::location` | leída, ejecutada: `places.rs` con 24 entradas iguales byte a byte al programa nativo; sin la corrección difieren 20 de sus 21 lugares | corregido, consulta más abajo |
| `core`: `hint::spin_loop` | llama a `miri_spin_loop` en lugar de la instrucción `pause` o `isb` | no, solo espera | leída, ejecutada: con `miri_spin_loop` fuera de la tabla, `spin_loop` termina con 501 | nada que cambiar |
| `core`: `ptr::align_offset`, `slice::align_to`, `align_to_mut` | llama a `miri_promise_symbolic_alignment` | no: los resultados son los de Rust nativo (`pages/m19-addresses.rs`) | leída, ejecutada: con la llamada fuera de la tabla, las dos terminan con 501 | nada que cambiar |
| `core`: `slice::fill` para enteros | toma `write_bytes` para más de 32 elementos cuyos bytes son todos iguales | no: los mismos valores, en menos pasos | leída, ejecutada: con `write_bytes` fuera de la tabla, 40 elementos de `0x01010101` terminan con 501, y 32 elementos y bytes desiguales toman el bucle | nada que cambiar |
| `core`: `ub_checks::check_language_ub` | desactiva las comprobaciones de las precondiciones del lenguaje | no a través de esta rama: el intérprete responde a `ub_checks` con false, así que tampoco se comprueba ninguna precondición de la biblioteca, donde una compilación nativa en modo debug las comprueba y aborta. Solo lo ve un programa con comportamiento indefinido | leída | se queda, como figura en «Todavía no admitido» desde la 0.0.3 |
| `core`: `mem::uninitialized` | no llena la memoria con `0x01` | sí, pero solo a través de comportamiento indefinido: la función está obsoleta y documentada como comportamiento indefinido para casi todos los tipos | leída, ejecutada: `pages/d08-library-for-miri.rs` da `0` y `[0, 0, 0, 0]` donde Rust nativo da `1` y `[257, 257, 257, 257]` | documentado |
| `core`: `intrinsics::va_copy` | asegura que su implementación de respaldo no se usa bajo Miri | no: solo la alcanza una función variádica al estilo de C escrita en Rust, y esas son inestables | leída | nada que cambiar |
| `core`: `#[miri::intrinsic_fallback_is_spec]` en 23 intrínsecos | un atributo para la herramienta Miri, ningún `cfg` | no | leída | nada que cambiar |
| `std`: el hook por defecto de un pánico y de una reserva de memoria fallida | imprime una segunda nota, sobre `MIRIFLAGS` | no: el intérprete deja las dos notas del hook fuera de la salida de una página; una reserva fallida no llega hasta ahí, consulta «Todavía no admitido». Hasta la 0.1.10 el servidor cortaba cada línea de una página que empezaba como una de las notas, también sin pánico | leída, ejecutada: sin el filtro, la nota sobre `MIRIFLAGS` aparece en el log tras un pánico; `printing.rs` compara líneas de la página que se leen como las notas | corregido, consulta más abajo |
| `std`: `sys::backtrace::_print_fmt` | no pide la carpeta de trabajo | no: imprime un backtrace solo cuando `RUST_BACKTRACE` está definida, y una página nunca la ve definida | leída | nada que cambiar |
| backtrace: la implementación para Miri | pide los marcos a Miri | sí, conocido desde la 0.1.3: `Backtrace::force_capture()` tiene el estado `Unsupported` | leída, ejecutada: con `miri_backtrace_size` fuera de la tabla, `force_capture` termina con 501 | se queda |
| `std`: `sys::fs` | toma el `remove_dir_all` portable | sí, un error silencioso hasta la 0.1.9 | leída y ejecutada en la 0.1.9 | vinculado a carpetas abiertas en la 0.1.9 |
| `std`: `sys::pal::unix::stack_overflow` | no instala ningún manejador para un desbordamiento de pila | no: `std::rt::init` no se ejecuta para una página, los hilos no se admiten, y el intérprete termina una página en su propio límite de la pila | leída en la 0.1.9 | nada que cambiar |
| `std`: `sys::thread::unix`, en Linux | no lee la cuota de procesadores de un cgroup | todavía no: `available_parallelism` termina con 501 en `sched_getaffinity`, no en `/proc/self/cgroup` | leída, ejecutada | se queda en 501, el motivo en los documentos está corregido |
| `std`: `sync::mpmc::list` | cede el procesador una vez tras el primer mensaje de un canal | no: los mismos resultados | leída, ejecutada: con `sched_yield` fuera de la tabla, el primer `send` termina con 501 | nada que cambiar |
| `std_detect` | notifica como ausente cada característica del procesador que el target no activa al compilar | sí: `is_x86_feature_detected!("sse3")` da false donde Rust nativo dice true. En Apple Silicon el target activa al compilar las características del M1, y solo una característica que añade un chip posterior, como `i8mm`, se notificaría como ausente | leída, ejecutada: `pages/d08-library-for-miri.rs` difiere en Linux y coincide en un Mac para `pmull`, que `aes` implica al compilar; `i8mm` en un Mac solo leída | documentado |
| `panic_unwind` | iniciaría un desenrollado de la pila a través de Miri | no: la rama para Unix va primero, en Linux y en macOS | leída, ejecutada: con `miri_start_unwind` fuera de la tabla no cambia nada, con `_Unwind_RaiseException` fuera de la tabla cada pánico termina con 501 | el `miri_start_unwind` sin uso ya no está en la tabla del intérprete |
| `test`: terminfo | colores para el arnés de pruebas | no: el crate `test` es inestable para una página | leída | nada que cambiar |
| `hashbrown`: `control/group` | toma el grupo genérico de 8 posiciones en lugar de SSE2 con 16 o NEON con 8 | en x86_64, conocido desde la 0.1.3: el orden de un `HashMap` con un hasher fijo, y su memoria. En Apple Silicon, NEON tiene grupos de 8 como los genéricos | leída, ejecutada: `pages/m25-hash-order.rs` difiere en una entrada en Linux, `pages/l17-allocator-accounting.rs` y `found2/02-hash-table-layout.rs` en las 19, y ninguna de las tres en un Mac; `found2/09-hash-capacity.rs` muestra la capacidad de un `HashSet<u8>` | se queda: es observable, y no es un error según las reglas de Rust, que no especifican ni el orden ni la capacidad más allá de la que se pide. La expectativa de la revisión es ahora por procesador |
| `memchr`, `libm` de `compiler_builtins` | código de pruebas, `allow(dead_code)`, ningún ensamblador en `libm` | no: el intérprete atiende las funciones de la biblioteca de C por su nombre y nunca ejecuta el `libm` de `compiler_builtins` | leída, ejecutada: con `cbrt` fuera de la tabla, `f64::cbrt` termina con 501 en `core::num::imp::libm::cbrt` | nada que cambiar |
| `cfg_attr(miri, ignore)` y `cfg!(miri)` en pruebas, y las ramas para Windows | no se compilan para una página | no | leídas | nada que cambiar |
| la propia página | la página se compila sin `--cfg miri` | no: `cfg!(miri)` es false en una página, como de forma nativa | leída, ejecutada: `pages/d08-library-for-miri.rs` | nada que cambiar |

No se comparó con un programa nativo: `std::arch::x86_64::cmpxchg16b`, que llega a la misma
comprobación del orden de memoria que `compare_exchange`, porque un programa nativo necesita para
ello `-C target-feature=+cmpxchg16b` o la biblioteca `libatomic`. Interpretado, termina como
`compare_exchange`.

### Un pánico dentro de la biblioteca nombra su propio lugar

`#[track_caller]` da a una función, como argumento oculto, el lugar desde el que se la llamó, y un
pánico dentro de ella nombra ese lugar. La biblioteca preparada tiene el atributo en 148 funciones más
que la biblioteca nativa, a través de `#[cfg_attr(miri, track_caller)]` y el comentario «even without
panics, this helps for Miri backtraces». La mayoría de ellas nunca entra en pánico. Las que sí lo
hacen son las operaciones atómicas con un orden de memoria no válido, `load` con `Release` o
`AcqRel`, `store` con `Acquire` o `AcqRel`, `compare_exchange`, `compare_exchange_weak`, `update` y
`try_update` con un orden de memoria para el fallo `Release` o `AcqRel`, `fence` y `compiler_fence`
con `Relaxed`, y `offset_from` y `offset_from_unsigned` para un tipo de tamaño cero. Rust nativo
nombra `library/core/src/sync/atomic.rs:4322:24` para `load(Release)`, y el intérprete nombraba la
línea de la página. Un hook de la página ve el mismo lugar en `PanicHookInfo::location`.

El intérprete pregunta ahora, para cada función de la biblioteca con `#[track_caller]`, de dónde viene
el atributo: el compilador conserva su lugar en el código fuente (`TrackCaller(span)`), el código
fuente de la biblioteca preparada es el de la toolchain, y cuando la línea del atributo contiene
`cfg_attr(miri, track_caller)`, la función se trata como de forma nativa, sin el lugar de quien la
llama. Donde no se puede leer el código fuente, el atributo cuenta, como antes. El resultado se
guarda para cada función en el proceso de análisis. Cada punto que pasa o recibe el lugar de quien
llama toma la misma respuesta, así que quien llama y la función a la que llama no pueden discrepar.

### Un listado en macOS a través de `/.vol`

Desde la 0.1.9, una carpeta que una página tiene abierta se lista a través de `/proc/self/fd/<n>`,
así que el listado lee la carpeta abierta y no aquello a lo que lleve ahora su ruta. macOS no tiene
`/proc`, y la 0.1.9 listaba allí por la ruta, con 501 cuando la ruta ya no llevaba a la carpeta
abierta. El plan para la 0.1.10 era `/dev/fd/<n>`. El agente «Rusterpret Debugger» ejecutó un
candidato con ese camino, `8312749`, en el MacBook: allí `/dev/fd/<n>` de una carpeta responde
`NotADirectory`, así que el listado seguía yendo por la ruta, la sustitución tardía terminó con 501
para los dos destinos, y los dos destinos conservaron cada entrada con su nombre, su tamaño y su
marca de tiempo. Después, un pequeño programa del agente mostró en el mismo MacBook que
`/.vol/<device>/<inode>`, la ruta por la que macOS alcanza un archivo a través del número de su
volumen y de su inodo, lista la carpeta que se abrió, también después de sustituirla y después de
moverla a otra carpeta padre, con el dispositivo y el inodo de la carpeta abierta, y que responde
`NotFound` en cuanto se borra la carpeta.

La 0.1.10 lista una carpeta a través de `/proc/self/fd/<n>`, después a través de
`/.vol/<device>/<inode>`, y solo después por su ruta, y en cada caso compara el dispositivo y el
inodo de lo que lista con los de la carpeta abierta, con 501 cuando difieren. `/.vol` se probó en el
volumen APFS del MacBook; en un sistema de archivos que no lo atiende, el listado va por su ruta como
antes.

La prueba de una carpeta sustituida después de abrirse averigua ahora por sí misma si un listado se
puede vincular a una carpeta abierta: abre una carpeta, la aparta, crea una nueva en su lugar y la
lista por los dos caminos. Espera la respuesta nativa cuando uno de ellos lista la carpeta que abrió,
y 501 en otro caso, e imprime los eventos, el estado y la respuesta de cada ejecución. En Linux, el
camino por la ruta se forzó con una compilación en la que el intérprete y la prueba buscaban
`/proc/self/fdX`: la sustitución tardía terminó con 501 en `baum/a/zwei`, los destinos conservaron
todas sus entradas y todas sus marcas de tiempo, y la carpeta apartada perdió las dos entradas que se
borraron a través de su descriptor. En el MacBook, el agente ejecutó la prueba sobre `8445d13` el
2026-12-03 a las 15:53: `bound true` y `Err(NotADirectory)` para los dos destinos, como de forma
nativa. Los dos destinos conservaron cada entrada con su nombre, su tamaño y su marca de tiempo, el
enlace se quedó, y la carpeta apartada quedó vacía: el Mac lista `zwei` primero, así que la
sustitución llegó en el primer borrado bajo `baum/a`, y las cinco entradas se borraron después a
través de las carpetas abiertas, con el último paso, `rmdir` de `baum/a`, topando con el enlace.

### Una página preparada que leía la biblioteca en cada petición

La corrección del lugar de un pánico hizo más lenta cada petición de una página preparada, y la
medición del candidato `38ea394` frente a la 0.1.9 lo mostró: con los mismos pasos, nueve de las once
páginas normales tardaron de 0.18 a 0.69 ms más en la mediana, `numbers.rs` de 0.86 a 0.87 ms frente
a 0.47 ms. El informe de esa medición está en `research/2026-12-03-library-sources`. Para decidir si
el `#[track_caller]` de una función
de la biblioteca viene de `cfg_attr(miri, track_caller)`, el análisis lee la línea del atributo en el
código fuente de la toolchain. El compilador lee ese archivo a través del cargador de archivos de la
página, y el cargador registraba cada archivo que leía como un archivo a partir del que se compiló la
página. Antes de cada petición de una página preparada, el servidor vuelve a leer cada uno de esos
archivos y compara su hash, para que se note un módulo editado: 13 archivos de `core` con 1,057,755
bytes para `numbers.rs`, como mostró `strace`. Compilados de la misma manera y ejecutados por turnos,
`99000d0` (el código de la 0.1.9) respondió en 0.67 a 0.70 ms, el commit de la corrección en 1.02 a
1.09 ms, y los dos commits posteriores como ese.

El análisis lee ahora por sí mismo la línea del atributo: el compilador nombra el archivo y la línea
del atributo (`lookup_char_pos`), sin cargar el archivo a través del cargador de archivos de la
página, y el análisis lee ese único archivo. Así, el cargador de archivos registra solo lo que lee el
crate de la página, sus módulos, `include_str!` e `include_bytes!`, dondequiera que estén. La
respuesta para una función de la biblioteca se guarda además junto a las funciones traducidas del
proceso de análisis, de modo que una edición de la misma página no vuelve a leer el archivo. Una
primera corrección, `fa1d51d`, dejaba fuera de la lista, en cambio, cada archivo bajo el código fuente
de la toolchain. El agente «Rusterpret Debugger» sirvió una página cuya carpeta estaba dentro de ese
código fuente, con un programa compilado para esa prueba, y su módulo perdió la comprobación de
cambios: tras una edición, la página respondió `11`, versión 1, `reused`, donde tocaba `22`. En una
ejecución por turnos, la corrección por origen respondió en 0.57 a 0.79 ms y `99000d0` en 0.57 a 0.71
ms, en una máquina en la que otros proyectos mantenían una carga media de unos 11, y una petición de
la página preparada no abrió ningún archivo de la toolchain. Los resultados en bruto están en
`research/2026-12-03-library-sources`.

Una prueba lo mantiene así: cuando `RUSTERPRET_GATE` está definida, el servidor anuncia cada archivo
fuera de la carpeta servida que comprueba antes de reutilizar una página preparada, y
`a_reused_page_checks_its_own_files_and_no_source_of_the_library` no ve ninguno para una página que
llama a una operación atómica, a `Option::unwrap` y a un módulo propio. Con la corrección retirada, ve
`core/src/sync/atomic.rs`.

### Líneas de una página que se leen como una nota de la biblioteca

Tras el mensaje del primer pánico de un proceso, el hook por defecto de un pánico escribe una nota
sobre `RUST_BACKTRACE`, y en la biblioteca preparada para Miri una segunda, sobre `MIRIFLAGS`. Desde
la 0.1.0 el servidor dejaba las dos fuera de lo que imprimía una página: nombran una variable de
entorno que una página no puede fijar y una herramienta que no se usa. Lo hacía cortando cada línea
que empezaba por ``note: run with `RUST_BACKTRACE=1` environment variable`` o por
`note: in Miri, you may have to set` de toda la salida, la salida estándar y la salida de error
estándar, con y sin pánico. Una página que imprimía `note: in Miri, you may have to set MEIN TEXT` y
devolvía 7 respondía 7 con un `printed` vacío, donde el programa nativo imprime la línea. El agente
«Rusterpret Debugger» lo encontró el 2026-12-03 leyendo el código de `6cef8c3`. La 0.1.9 publicada
hace lo mismo: una página con tres líneas así respondió 200 con `"printed":""`, y el programa nativo
imprimió las tres.

El intérprete deja ahora fuera una escritura solo cuando va a la salida de error estándar, contiene
exactamente una de las dos notas tal como la escribe el hook, con el salto de línea, y una función de
`std::panicking::default_hook` está en la pila de la página. Todo lo demás que escribe una página
llega a `printed` y al log sin cambios, también una línea que se lee exactamente como una nota, y
también el mensaje de un pánico que empieza como una.

### Más formas de llamada

El agente «Rusterpret Debugger» escribió 34 casos para las formas de llamada que el catálogo de la
0.1.4 aún no tenía, los compiló de forma nativa y los comparó con el intérprete sobre `fa1d51d`: una
`async fn` que retorna, que retorna antes de tiempo con `?`, que entra en pánico, que se descarta
tras `Pending` y que se descarta antes de sondearla; una llamada a través de
`Arc<dyn Fn(i32) -> Result<…> + Send + Sync>` y a través de un clon de él; una función `extern "C"`
de la página detrás de un puntero, con un resultado `#[repr(C)]`; un método alcanzado a través de
`Deref` y `DerefMut`; un método por defecto de un trait llamado a través de `&dyn`; un método
genérico con cláusulas `where` para dos combinaciones de tipos; `#[track_caller]` llamado
directamente y detrás de un puntero a función; closures que capturan por referencia y por referencia
mutable y se ejecutan dos veces; y un resultado de 192 bytes devuelto por valor. Cada caso registra
el orden de sus llamadas y destructores, también en el camino de un error y de un pánico capturado.
Los 33 casos que retornan dieron el mismo texto que el programa nativo, los destructores en el mismo
orden, y el puntero a función hacia `#[track_caller]` nombró la línea de su definición, como de forma
nativa.

`tests/programs/forms.rs` contiene las nueve páginas de estos casos como módulos de una sola página,
con 32 de las entradas, y `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order`
compara cada una con la misma función compilada dentro del programa de pruebas. Los casos 33 y 34 son
`tests/programs/boundary.rs`: una función `extern "C"` que retorna, y una que entra en pánico. Un
pánico que saldría de una función de la ABI de C aborta un programa nativo con `SIGABRT` tras el
mensaje «panic in a function that cannot unwind». El intérprete termina la petición con 500,
`X-Rusterpret-Error: runtime` y «the program aborted», la salida contiene el mensaje del pánico, y el
servidor atiende la petición siguiente.
`a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` compara las
dos entradas con el mismo archivo compilado como programa nativo.

### Pruebas

88 pruebas, cuatro más que en la 0.1.9:

- `a_panic_inside_the_library_names_the_place_the_native_program_names` compila
  `tests/programs/places.rs` como programa propio y compara su salida y su final con los de la
  página para 24 entradas: 21 pánicos dentro de la biblioteca, cada uno sin capturar, una vez todos
  ellos capturados por un hook que imprime `PanicHookInfo::location`, y dos entradas sin pánico.
- `a_reused_page_checks_its_own_files_and_no_source_of_the_library`,
  `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` y
  `a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` se
  describen más arriba.

`tests/programs/printing.rs` tiene cinco entradas más, de la 21 a la 25: líneas que empiezan como
las notas, en los dos flujos, sin pánico; el texto exacto de las dos notas, impreso por la página;
una línea así antes de un pánico cuyo mensaje empieza como una nota; una línea así después de un
pánico capturado; y un pánico cuyo mensaje es la nota. `Process::told` ya no quita la nota de las
dos salidas. `Process::heard` la quita solo de la salida nativa, la primera después del informe de
un pánico, donde la escribe el hook. Sin la corrección, la prueba falla en la entrada 21 con un
`printed` vacío.

`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
toma su expectativa de su propia comprobación del sistema en lugar de la existencia de
`/proc/self/fd`, como se describe más arriba.

Dos pruebas, `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` y
`the_process_number_is_the_server_and_no_output_is_a_terminal`, guardaban sus archivos en una carpeta
del mismo nombre, `process`, desde la 0.1.4, y cuando una de ellas terminaba eliminaba la carpeta de
la otra. Una ejecución de la 0.1.10 falló por eso. La segunda usa ahora `process-number`, y una
prueba que toma el nombre de una carpeta que tiene otra prueba en ejecución termina de inmediato con
un mensaje que lo dice.

`tests/review/pages/d08-library-for-miri.rs` es una página nueva de la revisión. Tres de sus entradas
difieren de Rust nativo en Linux y dos en un Mac, y la ejecución en profundidad comprueba el número.
La prueba habitual ejecuta una de cada diecisiete páginas, y la página nueva cambia cuáles son. Una
de ellas es ahora `pages/m25-hash-order.rs`, cuya única entrada distinta solo difiere en x86_64, como
se describe en «Errores cometidos en la 0.1.10 y lo que enseñaron». La prueba toma ahora el número
esperado de una página de la revisión de tres listas: el número de diferencias en cada sistema
(`Review::DIFFERENT`), y las entradas que difieren donde el programa nativo sondea un `HashMap` en
grupos de 16 (`Review::WIDER_GROUPS`, en x86_64: una de `m25-hash-order.rs`, todas las de
`l17-allocator-accounting.rs` y `found2/02-hash-table-layout.rs`, ocho de la nueva
`found2/09-hash-capacity.rs`) o detecta `sse3` en tiempo de ejecución (`Review::DETECTED`, una
entrada de `d08`, donde la página y el programa nativo se ejecutan los dos en x86_64 y el procesador
tiene `sse3`). Para las entradas de estas dos listas, la prueba exige que difieran exactamente esas,
cada una respondida con 200, para que un error de otra clase no pueda ocupar el lugar de la
diferencia esperada. Un `RUSTERPRET_TARGET` vacío representa al host, como para el servidor.
`found2/09-hash-capacity.rs` pregunta a `HashSet::<u8>::with_capacity` y a
`HashMap::<u64, u64>::with_capacity` por su capacidad: Rust nativo en x86_64 da al conjunto una
capacidad de 14 para 1 a 7 elementos, el intérprete 7, y el mapa coincide.
`pages/d07-process-identity.rs` llamaba a `is_x86_feature_detected!` sin un `cfg` y
no se podía compilar para Apple Silicon, lo que mostró una ejecución de todas las páginas de la
revisión en un Mac; ahora pregunta detrás de `cfg(target_arch = "x86_64")` y responde como antes en
x86_64. Todas las páginas de la revisión compilan ahora para `aarch64-apple-darwin`.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, con tres ejecuciones de
cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una
ejecución por versión, el 2026-12-03 entre las 20:33 y las 21:05, tras el mismo arranque de la
máquina que las cifras de la 0.1.1 a la 0.1.9, sobre el commit `58ec278`. El benchmark, los primeros
arranques y las fases `pause` y `pages` se ejecutaron por turnos contra `rusterpret` 0.1.9 tal como
se instala desde crates.io. Para las cuatro vías de la interfaz y para una instalación nueva, las
cifras de la 0.1.9 son las de su propia sección, medidas antes ese mismo día. La medición
`endurance` y las fases `written` y `long` no se ejecutaron. Los demás procesos usaron de 0.04 a
0.08 procesadores durante cada ejecución en la que se cuentan. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una instalación nueva en Linux** tarda de 42 a 43 segundos de puesta a punto única, frente a 42
  a 45 de la 0.1.9. Después, la primera petición tras un arranque del servidor tarda de 29.6 a
  30.3 ms para `examples/calculator.rs` y de 47.8 a 49.1 ms para la página y el módulo de
  `examples/vorgaenge`, una petición sin cambios, 0.28 ms y de 0.38 a 0.50 ms, y la primera petición
  tras un cambio, de 6.4 a 6.5 ms y de 22.4 a 22.9 ms, contados desde el final del guardado, con un
  cliente en Python.
- **Las páginas responden tan rápido como en la 0.1.9, dentro de la diferencia entre dos
  compilaciones.** Las peticiones del benchmark, el arranque, la primera petición tras una edición,
  el límite de pasos y guardar un expediente tardan lo mismo que en la 0.1.9. `fib(27)` tardó de
  33.78 a 34.28 ms frente a 33.31 a 33.48 ms, y `shapes.rs`, `math.rs` e `integers.rs` quedaron algo
  más altos con los mismos pasos. Con los programas uno junto a otro, el commit que contiene todos
  los cambios de la 0.1.10 en el bucle del intérprete ejecutó `fib(27)` tan rápido como el código de
  la 0.1.9, y el commit anterior a él y el código de la publicación, compilados de la misma manera,
  entre un 0.2 y un 3.6 por ciento más lentos en cada ronda: la diferencia sigue a la compilación y
  no al código.
- **El candidato `38ea394` era más lento, y la causa está corregida,** como se describe en «Una
  página preparada que leía la biblioteca en cada petición».
- **Las cuatro vías de la interfaz** tardan lo mismo que en la sección de la 0.1.9 para una página
  sin cambios, salvo la API HTTP para la página pequeña, y hasta 0.6 ms más tras un cambio en cuatro
  de las ocho filas; el benchmark, que ejecuta las dos versiones por turnos, no encuentra ninguna
  diferencia tras una edición.
- **El programa es un 1.4 por ciento más grande:** 1,442,416 bytes frente a los 1,422,912 bytes de
  la 0.1.9 tal como se instala. El primer arranque con una carpeta de caché vacía tarda de 14.51 a
  14.76 s hasta que se imprime la dirección, frente a 14.13 a 14.83 s.

### Verificación de la 0.1.10

- 88 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 87 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Cada caso nuevo se ejecutó contra el código que corrige: sin la corrección del lugar de un pánico,
  difieren 20 de los 21 lugares de `places.rs`; sin la corrección de la salida, la prueba de
  `printing.rs` falla en la entrada 21 con un `printed` vacío; con los archivos fuente de la
  biblioteca de nuevo entre los archivos de una página, la prueba que lo vigila ve
  `core/src/sync/atomic.rs`. La prueba de una carpeta sustituida después de abrirse se ejecutó en
  Linux con `/proc/self/fd` y, en una compilación que buscaba rutas que no existen, con el listado
  por la ruta. Con las 171 páginas de la revisión en Linux y las 172 en un Mac, la prueba de la
  revisión comprobó las entradas que difieren solo en un procesador.
- Comprobaciones independientes del agente «Rusterpret Debugger», en la máquina con Linux por HTTP
  real con una compilación propia y una carpeta de caché vacía para cada servidor, y en el MacBook
  con Apple M5 Max y macOS 27.0.1:
  - `8312749` en el Mac: pasaron 84 pruebas y falló una, la de la página de la revisión
    `m25-hash-order.rs`, cuya diferencia esperada solo vale en x86_64. La prueba de una sustitución
    tardía imprimió `bound false` y 501 para los dos destinos, los destinos conservaron cada entrada,
    nombre, tamaño y marca de tiempo, y el enlace se quedó: `/dev/fd/<n>` de una carpeta responde
    `NotADirectory` en macOS. Una ejecución de todas las páginas de la revisión encontró otras tres
    páginas cuya expectativa solo vale en x86_64, y `d07`, que no compilaba para Apple Silicon.
  - Un programa del agente en el Mac: `/.vol/<device>/<inode>` lista la carpeta que se abrió,
    después de una sustitución y después de moverla a otra carpeta padre, con su dispositivo y su
    inodo.
  - `8445d13` en el Mac: `bound true` y `Err(NotADirectory)` para los dos destinos, como de forma
    nativa, los destinos sin cambios, el enlace en su sitio, y la carpeta apartada vacía.
  - `662a14a`: en el Mac, las 171 páginas de la revisión con 19 entradas cada una, 2,993 iguales a
    Rust nativo y 256 distintas como se esperaba; en Linux, los lugares de seis pánicos dentro de la
    biblioteca y de cuatro pánicos de la página, cada uno con el hook por defecto y con un hook de la
    página, byte a byte iguales a Rust nativo en 20 comparaciones, los casos 22 a 31 de `files.rs`,
    un `DirEntry` después de renombrar su carpeta, el ejemplo de guardado con un reinicio y un
    bloqueo retenido, y las 25 rutas que salen de la carpeta.
  - `fa1d51d` en Linux: otras 34 formas de llamada comparadas de forma nativa e interpretadas
    (consulta «Más formas de llamada»), y un error silencioso de este candidato: una página cuya
    carpeta estaba dentro del código fuente de la toolchain seguía respondiendo con su módulo
    antiguo (consulta «Una página preparada que leía la biblioteca en cada petición»).
  - `9a3a1d5` en Linux: la misma página, servida dentro del código fuente de la toolchain y junto a
    él, respondió `22`, versión 2, `fresh` después de editar su módulo.
  - `664db9f`: en el Mac pasaron 87 pruebas y falló la prueba de los documentos, porque las
    traducciones no estaban terminadas; las 172 páginas de la revisión coincidieron donde debían,
    entre ellas `found2/09-hash-capacity.rs` con sus 19 entradas; el programa nativo de
    `boundary.rs` terminó con la señal 6, y la página con 500 y después con 200. En Linux, una página
    reutilizada abrió solo su propio archivo, `numbers.rs` tardó 0.636 ms en la mediana frente a
    0.639 ms de la 0.1.9 en 50 pares, las líneas de una página que se leen como una nota llegaron
    byte a byte, y nueve respuestas de `forms.rs` fueron iguales al programa nativo.
  - `58ec278`, el código de la publicación, en el Mac: pasaron 87 pruebas, y la prueba de los
    documentos falló en los marcadores de posición que los documentos en inglés todavía contenían
    entonces; la prueba de los lugares de un pánico pasó.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `cc331ff`, cuyo código
  es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa
  y del paquete de fuzzing, las 88 pruebas, las mismas pruebas con la biblioteca estándar de macOS
  interpretada en Linux (87 pasaron, una omitida con su motivo), la comprobación con el cliente
  oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución aleatoria en
  profundidad con la semilla nueva 1796330163 y 20,000 rondas, que ejecuta todas las páginas de la
  revisión, tres minutos de fuzzing para cada uno de los cuatro objetivos (sin encontrar nada dentro
  de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido: Miri y
  Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún `UnsafeCell` en
  `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice. Una
  primera ejecución de `quick` sobre `92770e6` había fallado dos veces con una carga media de 12:
  una vez porque dos pruebas compartían el nombre de su carpeta (consulta «Pruebas»), y otra en la
  compuerta de un análisis que no llegó en 60 segundos; esa prueba pasó tres veces ejecutada sola y
  en todas las ejecuciones posteriores.
- Las mediciones se ejecutaron con `measure.py` sobre `58ec278`, como se describe más arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final y dieron el resultado que nombra la tabla, también el formulario enviado a través de la API
  HTTP. Una línea no se repitió: abrir una página en un navegador, porque el navegador de esa máquina
  no puede abrir direcciones locales.

### Publicación de la 0.1.10

Publicado el 2026-12-03: el commit `f6ded2a` con la etiqueta `v0.1.10` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.10 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.10 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 13.4 segundos y la compilación 9.8 segundos. El primer arranque del comando instalado tardó 16.4 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,442,272 bytes, 144 menos que la compilación en el checkout. Esto no se investigó.
- Las correcciones con el comando instalado: una página cuyo `load` atómico recibe `Release` respondió con 500 y nombró `core/src/sync/atomic.rs:4322:24`, el lugar que nombra Rust nativo, y la misma página con `Relaxed` respondió `1`; una página que imprimía `note: in Miri, you may have to set MEIN TEXT` y devolvía 7 respondió `7`, y la línea figuraba en el log.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.9, lo reemplazó por la 0.1.10 en 8.8 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 15.4 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.9 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.10. 39.0 segundos en total, 8.6 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 15.8 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `f6ded2a` con la etiqueta `v0.1.10`, pasó `cargo test` con 88 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.10

Todo lo que figura para la 0.1.9 sigue valiendo, salvo «Las pruebas finales de la 0.1.9 no se han
ejecutado en un Mac», a lo que responde la comprobación de la 0.1.9 de arriba, y «En macOS
`remove_dir_all` responde con 501 a una carpeta sustituida después de abrirse», a lo que responde el
listado a través de `/.vol` en el volumen APFS del MacBook. Además:

- **Las características del procesador detectadas en tiempo de ejecución.**
  `is_x86_feature_detected!` e `is_aarch64_feature_detected!` notifican una característica solo
  donde el target la activa al compilar: en x86_64 `sse2` pero no `sse3`, en Apple Silicon las
  características del M1 pero no las que añaden chips posteriores, como `i8mm`. Cualquier otra
  característica se notifica como ausente, también donde el procesador la tiene, así que una página
  toma el camino de su código que no necesita ninguna característica así. La biblioteca preparada
  para Miri no detecta nada en tiempo de ejecución, y el intérprete tiene las operaciones vectoriales
  de solo unas pocas de estas características.
- **`mem::uninitialized` da los bytes que la memoria tenía antes,** donde un programa nativo la
  llena con `0x01`. La función está obsoleta, y para un entero, un número en coma flotante, un
  `bool` o un array de ellos es comportamiento indefinido según su documentación.
- **`std::alloc::handle_alloc_error` termina la petición con 501** en
  `__rust_alloc_error_handler`, donde un programa nativo imprime que falló la reserva de tantos
  bytes y aborta.
- **Un `HashMap` y un `HashSet` tienen los grupos de una tabla sin instrucciones vectoriales** en
  x86_64: un `HashSet<u8>` creado con una capacidad de 1 a 7 tiene una capacidad de 7 donde un
  programa nativo tiene 14, una tabla pide a su asignador 8 bytes menos, y una tabla con un hasher
  fijo se recorre en otro orden. Rust no especifica ninguna de estas cosas, y en Apple Silicon
  coinciden.
- **`std::thread::available_parallelism` termina la petición con 501** en `sched_getaffinity`.
  Documentos anteriores decían que lee archivos del sistema: la biblioteca preparada para Miri no
  lee la cuota de un cgroup, y si el intérprete atendiera `sched_getaffinity`, una página en un
  contenedor con una cuota así vería más procesadores que un programa nativo.

### Errores cometidos en la 0.1.10 y lo que enseñaron

- **Una opción de la preparación leída solo donde llevó un error.** La biblioteca se prepara con
  `--cfg miri` desde la 0.0.3, y sus ramas se leyeron solo en la 0.1.9, tras un error silencioso en
  `remove_dir_all`. Los lugares de un pánico dentro de una operación atómica eran erróneos desde
  entonces, y ninguna prueba preguntaba por uno, porque las comparaciones comprueban pánicos de la
  página y de funciones que tienen `#[track_caller]` de forma nativa. Regla: una opción que cambia
  cómo se compila la biblioteca viene con una lista de cada rama que selecciona, leída para los dos
  sistemas, y un caso para cada diferencia que puede ver una página.
- **Una comprobación que no sacaba nada.** Las primeras ejecuciones que sacaban de la tabla
  `miri_spin_loop`, `miri_promise_symbolic_alignment`, `miri_backtrace_size` y el inicio de un
  desenrollado de la pila no mostraron ningún cambio. El programa guarda la traducción de las
  funciones que necesita cada página en un archivo de la carpeta de caché, con el nombre del
  programa, y ese archivo lo había escrito antes la misma compilación, sin el cambio. Con una
  carpeta de caché vacía para cada ejecución, las cuatro mostraron su efecto. Regla: una compilación
  que saca una llamada se ejecuta con una carpeta de caché propia, y una ejecución que no muestra
  ningún efecto se repite así antes de contar.
- **Expectativas de x86_64 en la revisión.** Desde la 0.1.3, `Review::DIFFERENT` decía que una
  entrada de `pages/m25-hash-order.rs` difiere de Rust nativo. Eso se cumple donde Rust nativo
  sondea un `HashMap` con SSE2 en grupos de 16 posiciones; en Apple Silicon sondea grupos de 8 con
  NEON, el ancho del grupo genérico que toma en todas partes la biblioteca preparada para Miri. La
  prueba habitual ejecuta una de cada diecisiete páginas, la página nueva `d08` metió la página en
  esa muestra, y la primera ejecución en un Mac falló porque allí la página coincidía con Rust
  nativo. La ejecución en profundidad de la revisión en el mismo Mac, la primera allí, encontró dos
  páginas más que difieren solo en x86_64, `l17-allocator-accounting.rs` y
  `found2/02-hash-table-layout.rs`, encontró que la página nueva `d08` coincide allí para la
  característica por la que pregunta, y encontró `d07-process-identity.rs`, que no compilaba para
  Apple Silicon. Regla: una expectativa
  que depende del procesador lo dice en la prueba, y a una página nueva de la revisión le sigue una
  ejecución en profundidad de la revisión en cada sistema comprobado.
- **Un filtro por el comienzo de una línea.** Para dejar dos notas de la biblioteca fuera del log, el
  servidor cortaba cada línea de la salida que empezaba como una de ellas, y las comparaciones de las
  pruebas quitaban la nota de las dos salidas dondequiera que estuviera, así que ninguna prueba podía
  ver cortada una línea de la página. La lectura de las ramas para Miri en esta versión juzgó la nota
  invisible para una página, porque el filtro funcionaba con el pánico con el que se probó. Regla: lo
  que el servidor deja fuera de la salida de una página se elige donde se escribe, según quién lo
  escribe, y una comparación quita una diferencia conocida solo de la salida que la tiene.
- **Un archivo leído para una decisión de la traducción se convirtió en un archivo de la página.**
  La comprobación de `cfg_attr(miri, track_caller)` leía el código fuente de la biblioteca a través
  del cargador de archivos de la página, que registra lo que lee, y cada petición de una página
  preparada calculaba entonces el hash de 1 MB de código fuente de la biblioteca. Las pruebas
  pasaron, porque comprueban lo que responde una página y no lo que cuesta; la medición frente a la
  versión anterior lo encontró. La primera corrección elegía los archivos que dejar fuera según dónde
  están, y una página que estaba entre ellos perdió la comprobación de su propio módulo. Regla: lo que
  el análisis lee para sí mismo no pasa por el cargador de archivos de la página, un archivo se deja
  fuera de la lista de una página por su origen y nunca por su lugar, una prueba ve lo que comprueba
  una página reutilizada, y la medición frente a la versión anterior se ejecuta antes de dar un
  candidato por definitivo.
- **Una prueba que callaba cuando pasaba.** La prueba de una carpeta sustituida después de abrirse
  imprimía sus eventos y el estado solo cuando fallaba. Pasó en el Mac, y así la ejecución no mostró
  ni el código de estado de la respuesta ni el orden de los borrados, y un observador propio del
  agente tuvo que leer las carpetas. Regla: una prueba de un camino que difiere entre los sistemas
  imprime sus eventos, su estado y su respuesta en cada ejecución.

## 0.1.9 (2026-12-03)

La 0.1.9 atiende el resto de las llamadas para archivos que hace el código de aplicación normal: una
página puede listar una carpeta, copiar un archivo, pedir su carpeta de trabajo y la forma canónica
de una ruta, fijar permisos, y crear y leer enlaces simbólicos y duros. Cada una de ellas respeta las
fronteras de la 0.1.6: una ruta o un enlace que lleva fuera de la carpeta servida termina la petición
con 501, y mientras la interfaz para programas está activa, una página solo alcanza lo que alcanza
la interfaz. La espera a un bloqueo de archivo tiene ahora un límite propio, y un bloqueo que una
página tiene ella misma a través de un segundo `File` se notifica en el acto en lugar de esperar
para siempre. Esta sección recoge además que el agente «Rusterpret Debugger» comprobó la 0.1.8 en un
MacBook con Apple M5 Max: el candidato y la versión publicada, y pasaron todas las pruebas. El mismo
agente encontró un error silencioso en el primer candidato de la 0.1.9, una carpeta leída a través
de un descriptor después de renombrarla, y la corrección forma parte de esta versión. Las operaciones
de la interfaz para programas no han cambiado. La 0.1.9 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Listar, copiar, enlaces y la carpeta de trabajo

La 0.1.8 atendía las llamadas de la biblioteca de C que hace `std::fs` para leer, escribir, bloquear,
renombrar y borrar. Una página que listaba una carpeta o copiaba un archivo terminaba con 501 en su
primera llamada al sistema. El intérprete atiende ahora también estas llamadas, con las mismas
operaciones de la propia biblioteca estándar del servidor, así que un error tiene el código y el
texto que da el sistema:

| Lo que llama la página | Linux | macOS |
| --- | --- | --- |
| `fs::read_dir`, `DirEntry` | `opendir`, `readdir64`, `dirfd`, `closedir`, `statx` relativo a la carpeta | `opendir`, `readdir`, `dirfd`, `closedir`, `fstatat` relativo a la carpeta |
| `fs::copy` | `fchmod`, `copy_file_range`, y `sendfile64` donde esa no copia nada | `fclonefileat`, y donde el destino existe `fchmod`, `fcopyfile` y las tres funciones de `copyfile_state` |
| `fs::canonicalize` | `realpath` | `realpath$DARWIN_EXTSN` |
| `std::env::current_dir`, `std::path::absolute` | `getcwd` | `getcwd` |
| `fs::set_permissions`, `File::set_permissions` | `chmod`, `fchmod` | `chmod`, `fchmod` |
| `fs::read_link`, `symlink`, `fs::hard_link` | `readlink`, `symlink`, `linkat` | `readlink`, `symlink`, `linkat` |

Los nombres de los Mac con Intel, `opendir$INODE64`, `readdir$INODE64` y `fstatat$INODE64`, también
están en la tabla. Las filas de macOS se comprobaron con la biblioteca estándar de macOS interpretada
en Linux, no en un Mac. Sacar `fstatat`, `fclonefileat` o `fcopyfile` de la tabla hace que la misma
prueba termine con 501 en el caso que la necesita, así que estas llamadas se alcanzan allí. En Linux
lo mismo vale para `readdir64`, `copy_file_range` y `sendfile64`.

Cómo se atiende cada una:

- **Una carpeta** se abre con un descriptor propio en la tabla de la petición, como hace la
  biblioteca de C, así que `dirfd` da un número y una carpeta abierta cuenta para los 1,021 archivos
  abiertos. `readdir64` da las entradas una a una, primero `.` y `..`, las demás en el orden en que
  las enumera el sistema, en un `struct dirent` dispuesto como lo dispone el target: 280 bytes con
  el nombre en el byte 19 en Linux, 1,048 bytes con el nombre en el byte 21 y su longitud en el
  byte 18 en macOS. El tipo de una entrada es el que da el sistema, así que `DirEntry::file_type` no
  necesita ninguna llamada más. `DirEntry::metadata` pregunta a `statx` o `fstatat` con el
  descriptor de la carpeta y el nombre. La 0.1.8 rechazaba una ruta relativa a una carpeta abierta,
  y ahora las dos llamadas la aceptan. Cómo están vinculadas a la carpeta abierta se describe en
  «Una carpeta que cambia mientras está abierta».
- **Una copia** en Linux sigue el camino de la biblioteca: abre los dos archivos, fija los permisos
  de la copia con `fchmod` y copia con `copy_file_range`, que encuentra a través de un símbolo débil,
  y con `sendfile64` donde `copy_file_range` no copió nada. El intérprete copia como mucho 1 MiB por
  llamada, desde la posición de un archivo a la posición del otro, y avanza las dos, como hace el
  sistema. Como el kernel, responde a una copia dentro de un mismo archivo cuyos rangos se solapan
  con `EINVAL`, y a un destino abierto para añadir al final con `EBADF`. En macOS la biblioteca clona
  primero el archivo con `fclonefileat`. El intérprete lo atiende con un archivo nuevo que tiene el
  contenido, los permisos sin los bits setuid y setgid, y las marcas de tiempo del origen, que es lo
  que promete `clonefile` salvo compartir los bloques en el disco. Donde el destino existe, la
  biblioteca llama a `fcopyfile`, y el intérprete hace lo que hace `copyfile.c` de Apple: copia
  desde la posición actual de cada archivo, recorta el destino a la longitud copiada y, con
  `COPYFILE_STAT`, fija los permisos y las marcas de tiempo del origen. Los atributos extendidos y
  las listas de control de acceso no se copian. La biblioteca estándar no tiene ninguna llamada para
  leerlos.
- **Una ruta canónica** viene del propio `fs::canonicalize` del servidor. La biblioteca de C la
  devuelve en memoria de `malloc` cuando quien llama no pasa ningún búfer, y la biblioteca estándar
  la libera con `free`, así que el intérprete toma esa memoria del asignador de C de la petición.
- **La carpeta de trabajo** de una página es la carpeta servida, o la carpeta del archivo cuando el
  servidor sirve un solo archivo, que es donde ya empezaba una ruta relativa de una página. `getcwd`
  da su ruta canónica y responde a un búfer demasiado pequeño con `ERANGE`, lo que hace que la
  biblioteca lo intente de nuevo con uno más grande. Una prueba sirve una carpeta cuya ruta es más
  larga que los 512 bytes que la biblioteca prueba primero.
- **Enlaces:** `readlink` da el texto de un enlace, `symlink` crea uno y `linkat` crea un enlace
  duro.
- **`fs::remove_dir_all`** también funciona, y no necesita ninguna llamada propia. La biblioteca
  estándar se prepara para la interpretación con `--cfg miri`, y para Miri toma el camino portable,
  que lista las carpetas y borra cada entrada por su ruta. Un programa nativo en Linux toma otro
  camino, con `openat`, `fdopendir` y `unlinkat` relativos a las carpetas abiertas. Sin un cambio de
  las carpetas durante la llamada, los dos dan el mismo resultado, y una prueba compara ambos en un
  árbol con enlaces que salen de él. Cómo mantiene el intérprete el mismo resultado mientras cambian
  las carpetas se describe en la sección siguiente.

`tests/programs/files.rs` tiene diez casos más, 32 en total, y cada uno se ejecuta dos veces de forma
nativa e interpretada: carpetas con archivos, enlaces y un enlace a un archivo que falta, leídas con
cada parte de `DirEntry`; una carpeta de 120 archivos leída entera y detenida tras dos entradas, una
carpeta vacía, una carpeta que falta, un archivo y una ruta vacía; copias de 5,000 bytes, sobre un
archivo más largo, de un archivo vacío, de 1,300,000 bytes en varias llamadas, desde un archivo que
falta, sobre una carpeta, desde una carpeta y de un archivo sobre sí mismo, lo que lo vacía, como de
forma nativa; rutas canónicas a través de `.`, `..` y un enlace, de un archivo que falta y a través
de un archivo; permisos de un archivo, a través de un archivo abierto y de una carpeta; enlaces, un
enlace a una carpeta, un enlace colgante cuyo destino crea una escritura, enlaces duros y enlaces
que ya existen; `fs::remove_dir_all`; una entrada leída a través de `DirEntry` después de que su
carpeta se renombrara, y después de que otra carpeta tomara el nombre antiguo; `read_dir` sobre un
enlace a un archivo, sobre un enlace colgante y sobre un enlace a su propia carpeta; y
`fs::remove_dir_all` mientras la página tiene abiertos listados de la carpeta de arriba, de la
carpeta servida, del destino y de las tres a la vez, después de renombrar la carpeta de arriba y
crear una nueva con el nombre antiguo. Cada caso compara el resultado, el tipo de un error, su código
y su texto. Rust nativo no promete ningún orden de las entradas de una carpeta, así que el caso que
lista una carpeta compara los nombres ordenados y lo dice en su resultado.

### Una carpeta que cambia mientras está abierta

El primer candidato de la 0.1.9, `8d5a0c0`, dio un resultado erróneo sin ningún error. El agente
«Rusterpret Debugger» listó una carpeta, se quedó con un `DirEntry`, renombró la carpeta y pidió a la
entrada sus metadatos. Rust nativo en Linux responde con el archivo que listó, 4 bytes, porque la
biblioteca pregunta a `statx` con el descriptor de la carpeta abierta y el nombre. El intérprete
había guardado la ruta con la que se abrió la carpeta y preguntaba por esa ruta: respondió `NotFound`
y, en cuanto otra carpeta tomó el nombre antiguo, los 14 bytes del archivo que había en ella. Las
pruebas de la 0.1.9 habían listado carpetas, pero ninguna que cambiara entre dos llamadas. Una ruta
se comprueba y después se usa, y un descriptor sigue vinculado a lo que abrió, así que donde Rust
nativo tiene un descriptor, el intérprete también tiene que tener uno.

Dos llamadas de la biblioteca trabajan relativas a una carpeta abierta, y ahora las dos están
vinculadas a ella:

- **`DirEntry::metadata` y `DirEntry::file_type`.** `statx` y `fstatat` con un solo nombre preguntan
  a la propia carpeta abierta, a través de `std::fs::Dir` de la toolchain fijada, que llama a `statx`
  o `fstatat` con el descriptor que tiene el servidor, sin `unsafe`. Donde la llamada sigue un enlace
  o la ruta tiene más de una parte, la ruta guardada solo se usa mientras siga llevando al
  dispositivo y al inodo de la carpeta abierta, y en otro caso la petición termina con 501 y nombra
  la carpeta.
- **`fs::remove_dir_all`.** De forma nativa abre cada carpeta relativa a su carpeta padre sin seguir
  un enlace y borra relativo a la carpeta abierta, de modo que una carpeta sustituida por un enlace
  mientras trabaja solo pierde el enlace (la corrección de CVE-2022-21658 en Rust 1.58.1). La
  biblioteca preparada se compila con `--cfg miri` y toma su camino portable, que abre y borra por
  rutas. El camino nativo no se puede ejecutar, porque la biblioteca preparada no lo contiene, y
  hacerse cargo de la función iría en contra de la regla de que el código de la biblioteca se
  interpreta, no se vuelve a escribir. Así que el intérprete vincula el camino portable a carpetas
  abiertas: mientras `std::sys::fs::common::remove_dir_all_recursive` está en la pila de la página,
  cada listado recuerda esa llamada y su nivel, el número de sus marcos en la pila. La carpeta en la
  que empieza la llamada, el primer nivel, se abre y al final se borra por su ruta, como de forma
  nativa. Una carpeta de un nivel más profundo se abre relativa al listado del nivel superior en la
  misma llamada, sin seguir un enlace; un enlace o un archivo encontrado en el lugar de la carpeta se
  borra a través de la carpeta padre abierta y el listado queda vacío, que es lo que hace la función
  nativa en ese punto, y cada `unlink` y `rmdir` de una entrada pasa por la carpeta abierta de su
  nivel en la misma llamada (`unlinkat`). Un listado que la página tenía abierto antes no se toma
  nunca, y donde no encaja ningún listado de la llamada, la petición termina con 501 en lugar de
  recurrir a la ruta. Una carpeta se lista a través de su descriptor, mediante `/proc/self/fd/<n>`
  en Linux, y `ReadDir::dir` muestra que el listado lee la carpeta abierta, por su dispositivo y su
  inodo. Donde falta `/proc`, como en macOS, la carpeta se lista por su ruta y la petición termina
  con 501 si esa ruta ya no lleva a la carpeta abierta.

Una primera corrección, `b4a3307`, comprobaba en cambio la ruta antes de cada paso y respondía 501
donde había cambiado. La comprobación independiente mostró que la comprobación de una ruta y su uso
son dos pasos, de modo que una sustitución entre ambos no se detecta, y que la misma corrección
respondía con 501 a `read_dir` sobre un enlace a un archivo y sobre un enlace colgante, donde Rust
nativo da `NotADirectory` y `NotFound`, que una página puede tratar. Las dos cosas están corregidas:
los pasos de `remove_dir_all` actúan a través de carpetas abiertas, y `read_dir` sobre un enlace así
vuelve a dar el error del sistema. La vinculación del candidato siguiente, `0be9066`, tomaba como
carpeta padre de un paso el listado abierto más reciente de la petición cuya ruta encajaba, también
un listado que la página había abierto antes de la llamada. Una página que tenía un listado de
`sub`, renombraba `sub` a `alt`, creaba un `sub/x` nuevo y lo borraba, borraba `alt/x` en su lugar,
sin ningún error. La comprobación independiente lo encontró en el código, el caso 31 de `files.rs`
lo mostró, y ahora deciden el nivel y la llamada de cada listado.

`RUSTERPRET_GATE`, que detenía análisis para las pruebas, detiene ahora también cada carpeta que abre
una página y la anuncia como `folder <path>`, y mientras se ejecuta `remove_dir_all`, cada borrado
como `unlink <path>` y `rmdir <path>`. Dos pruebas nuevas detienen `remove_dir_all("baum")` sobre un
árbol cuya carpeta `baum/a` contiene un archivo y dos carpetas con un archivo cada una, sustituyen
`baum/a` por un enlace, una vez a otra carpeta del sitio y otra vez a una carpeta fuera de él, y
comparan las entradas y sus marcas de tiempo antes y después. Cada prueba comprueba primero el estado
de las carpetas y al final su respuesta, e imprime los eventos del mecanismo de retención y los dos
estados cuando falla una comprobación:

- **Sustituida antes de abrirse:** la llamada devuelve `Ok(())`, el enlace se borra, y el destino
  del enlace y la carpeta que se apartó conservan todas sus entradas y todas sus marcas de tiempo.
- **Sustituida después de abrirse,** en su primer borrado: en Linux la llamada devuelve
  `Err(NotADirectory)`, la carpeta que estaba abierta se vacía a través de su descriptor en su nuevo
  lugar, el destino del enlace conserva todas sus entradas y todas sus marcas de tiempo, y el enlace
  se queda, porque el último paso, `rmdir` de `baum/a` a través de `baum`, se encuentra con el
  enlace. En macOS la siguiente carpeta por debajo de `baum/a` se lista por su ruta, que ahora pasa
  por el enlace, así que allí la petición termina con 501: el destino conserva todas sus entradas y
  todas sus marcas de tiempo, la carpeta que estaba abierta ha perdido exactamente las entradas que
  se borraron antes a través de su descriptor, y el enlace se queda. Rust nativo seguiría a través
  del descriptor. La prueba toma la respuesta esperada de si existe `/proc/self/fd` y de si se abrió
  una carpeta por debajo de `baum/a` después de la sustitución, y comprueba el resto igual en los dos
  sistemas.

Ambos son los resultados que da el código de la función nativa. Una ejecución nativa con una
sustitución en el mismo momento no existe en las pruebas, porque la biblioteca estándar nativa no se
puede detener en medio de `remove_dir_all`. Sin la vinculación, la segunda prueba encontró vacío el
destino del enlace. Sin sustitución, el mecanismo de retención muestra las carpetas `baum`, `baum/a`,
`baum/a/tief` y `baum/a/zwei` abiertas una tras otra por sus rutas, el camino portable.

**Mientras la interfaz para programas está activa, una página ya no puede crear ni mover un
enlace.** Cada frontera de una página se comprueba en una ruta, y después se usa la ruta. Una página
que crea enlaces propios podría sincronizar dos peticiones de modo que una carpeta se sustituya por
un enlace así entre la comprobación y el uso, y un programa que escribe páginas a través de la
interfaz podría alcanzar en ese momento algo fuera de la carpeta. Por eso, con `--api` o
`rusterpret mcp`, `symlink` y el renombrado de un enlace terminan con 501. Un enlace que creó la
persona se queda y se comprueba cada vez que se usa. Sin la interfaz, la frontera se comprueba en
cada uso, sin vincularse a una carpeta abierta: protege contra errores, no contra una página que
provoca una carrera con sus propios enlaces.

La biblioteca estándar se prepara con `--cfg miri` desde la 0.0.3, lo que aquí la llevó por otro
camino. Para esta versión se leyeron las ramas con `cfg(miri)` en `std/src/sys/fs` y
`std/src/sys/pal` de la biblioteca estándar fijada: `sys/fs` tiene la de `remove_dir_all`, y
`sys/pal/unix` no instala el manejador para un desbordamiento de pila, algo que una página no ve
porque el intérprete termina una página en su propio límite de la pila, y marca `abort_internal` con
`#[track_caller]`, lo que no muestra ningún mensaje. Las demás ramas de la biblioteca estándar y las
de `core` y `alloc` son trabajo pendiente.

Lo que muestra una ejecución y lo que solo muestra la lectura: los resultados de arriba, el caso de
`DirEntry` y los errores de `read_dir` sobre enlaces son ejecuciones en Linux, también con la
biblioteca estándar de macOS interpretada en Linux. Que los pasos de `remove_dir_all` no dejan ningún
hueco entre una comprobación y su uso se deduce de las llamadas que hace el intérprete, que toman la
carpeta abierta, y no se atacó con una sustitución en medio de una llamada al host. El camino sin
`/proc` se ejecutó en Linux en una compilación hecha para esta comprobación, en la que el intérprete
y la prueba buscaban `/proc/self/fdX`: la sustitución tardía terminó con 501 en la carpeta
`baum/a/zwei`, los destinos conservaron todas sus entradas y marcas de tiempo, y la carpeta apartada
había perdido las dos entradas que se borraron a través de su descriptor. En un Mac, la prueba de
`c83b156`, que todavía esperaba la respuesta de Linux, falló con 501 (consulta «Verificación de la
0.1.9»).

### Dónde terminan las rutas de las llamadas nuevas

Cada ruta que toma una llamada nueva se resuelve como en la 0.1.6, también una ruta relativa a una
carpeta abierta:

- **Una ruta que lleva fuera** de la carpeta servida, con `..`, como ruta absoluta o a través de un
  enlace, termina la petición con 501 y nombra la ruta. Esto vale para la carpeta que abre
  `read_dir`, para las dos rutas de `fs::copy` y `fs::hard_link`, para `fs::set_permissions`, para
  `fs::canonicalize` y para la ruta de un enlace nuevo.
- **Un enlace que lleva fuera** termina la petición con 501 cuando una página lo lee, con
  `fs::read_link`, `fs::symlink_metadata` o `DirEntry::metadata`. Rust nativo describiría el enlace,
  pero su texto es una ruta fuera de la carpeta que la página no podría usar. Una página solo puede
  crear un enlace a un lugar dentro de la carpeta: un enlace cuyo destino lleva fuera no se crea, y
  la petición termina con 501 y nombra el destino. Un destino que todavía no se resuelve, por ejemplo
  un archivo que se escribirá más tarde, está permitido, y la frontera se comprueba de nuevo cada vez
  que se usa el enlace. Mientras la interfaz para programas está activa, una página no puede crear
  ni mover ningún enlace, consulta la sección de arriba.
- **`read_dir` enumera nombres.** Da cada nombre de una carpeta, entre ellos un enlace que lleva
  fuera, porque el nombre está en la carpeta y Rust nativo también lo da. Leer aquello a lo que lleva
  el enlace termina con 501, como arriba.
- **Mientras la interfaz para programas está activa,** un listado que alcanza un nombre que la
  interfaz no puede leer, un nombre que empieza por un punto o un enlace a un nombre así, termina la
  petición con 501 y nombra la entrada, como lo haría leer ese archivo. Dejar fuera la entrada sería
  un resultado que Rust nativo no da. Cuando el servidor sirve un solo archivo, la carpeta de ese
  archivo no se puede listar, y `fs::canonicalize` da solo la ruta de ese archivo. `getcwd` responde
  en todos los modos: la carpeta servida no es ningún archivo, y la operación `about` de la interfaz
  ya la nombra.

La prueba de las fronteras pide 17 rutas más que deben terminar con 501, comprueba después que el
modo del archivo de fuera no ha cambiado y que no se creó ningún enlace, enlace duro ni copia, y pide
diez rutas dentro que deben responder. La prueba de la interfaz lista una carpeta con `.env` dentro y
pide la ruta canónica de `.env`, ambas 501, lista una carpeta visible y, con un solo archivo servido,
lista la carpeta de ese archivo, lo que también es 501.

### La espera a un bloqueo de archivo tiene un límite

La 0.1.8 anotaba en su log cuándo una petición esperaba un bloqueo, y después esperaba lo que hiciera
falta. Un bloqueo que otro programa tenía para siempre retenía para siempre un hilo del servidor, y
una página que bloqueaba el mismo archivo dos veces a través de dos `File` esperaba para siempre,
igual que el programa nativo se quedaría colgado. Había que decidir dos cuestiones: si una espera
cuenta para los límites de una petición, y qué ve el cliente cuando termina una espera.

- **Una espera no cuenta pasos.** El presupuesto de una página se cuenta en pasos, llamadas y
  memoria, y esperar no es trabajo. Contar el tiempo como pasos haría que la respuesta de una página
  dependiera de la velocidad de otro programa.
- **En su lugar, una espera tiene un límite en tiempo:** 30 segundos, o `--lock-limit` de 1 a 3600
  segundos. El valor por defecto es el de una preparación, y está por debajo de los 60 segundos tras
  los que se rinden las herramientas habituales. Una petición que obtiene el bloqueo antes sigue
  como hasta ahora.
- **El cliente ve un error con nombre.** Al llegar al límite, la petición termina con 500 y
  `X-Rusterpret-Error: runtime`, como en el límite de pasos. El mensaje nombra el archivo y el
  límite,
  `the program waited 30 seconds for a lock of the file "…", the longest a request waits for one`,
  seguido del nombre de la opción, y el log dice
  `… gave up waiting for a file lock after 30 seconds`. Un programa nativo seguiría esperando. Una
  espera sin fin no es ninguna respuesta que un navegador pueda mostrar, y el límite la termina con
  un mensaje que la nombra en lugar de un resultado.
- **Un bloqueo que tiene la propia página** a través de otro `File` del mismo archivo se responde
  con 501 en el acto:
  `a lock of the file "…", which the program holds through another descriptor, so that it waits forever in a single thread`.
  Un segundo bloqueo de un `Mutex` que tiene la página se responde del mismo modo. El intérprete
  sabe qué descriptores comparten un bloqueo, así que un bloqueo que se vuelve a tomar a través de
  una copia hecha con `try_clone` cambia el bloqueo que tiene, como de forma nativa.

La biblioteca estándar no tiene ninguna espera a un bloqueo con límite. Un hilo bloqueado en `flock`
no se puede despertar sin una señal, que el programa no puede enviar sin `unsafe`, y un hilo
abandonado retendría el descriptor hasta que el bloqueo quedara libre. Así que el intérprete lo
intenta de nuevo, tras 1 ms, y después tras el doble de tiempo cada vez, hasta 16 ms. Una petición
que espera puede obtener un bloqueo soltado hasta 16 ms más tarde que un programa nativo, y su
espera no aparece en `/proc/locks`, donde sí aparece un proceso nativo que espera. La prueba de dos
guardados a la vez leía en Linux `/proc/locks` además del log desde la 0.1.8, y ahora lee solo el
log, como hizo siempre en un Mac.

Una prueba nueva retiene un bloqueo con un servidor iniciado con `--lock-limit 1`: la petición
termina al cabo de un segundo con 500 y el mensaje, el log muestra las dos líneas, una petición cuyo
bloqueo se suelta mientras espera responde 200, una página que bloquea un archivo dos veces responde
501 en menos de un segundo, y una página que bloquea un archivo y después su copia hecha con
`try_clone` responde 200.

### La 0.1.8 en un Mac

El agente «Rusterpret Debugger» comprobó la 0.1.8 el 2026-12-03 en un MacBook del propietario, que
imprimió `Mac17,6` como modelo, `Apple M5 Max` como procesador, 18 procesadores lógicos,
68,719,476,736 bytes (64 GiB) de memoria y macOS 27.0.1 (build `26A434`) sobre `arm64`. Funcionaba
con su batería, al 100 por ciento, y la carga media del último minuto estuvo entre 2.94 y 3.54 en las
cuatro lecturas antes y después de los pasos. Cada tiempo de abajo es una sola observación en esa
máquina y no una medición, así que ninguno de ellos está en [`BENCHMARKS.md`](BENCHMARKS.md).

Primero, de las 10:31 a las 10:39, el candidato `6d79c1b`, cuyo código es el código de la 0.1.8:
`git diff 6d79c1b v0.1.8 -- src tests` está vacío, y la etiqueta añade el número de versión y dos
líneas de `measure.py`, la comprobación anticipada del puerto descrita en «Verificación de la
0.1.8».

- **Las pruebas:** `cargo test` terminó con el código de salida 0: 80 pasaron, ninguna falló, el
  benchmark y la medición `endurance` se ignoraron, en 110.94 segundos. Las dos pruebas que fallaron
  con la 0.1.7 en este MacBook pasaron.
- **La grafía de una dirección:** en la prueba de la lista de páginas, las 19 direcciones que deben
  responder 404 lo hicieron, entre ellas `/UP` y `/UP.RS` para el archivo `UP.RS`, `/HELLO`,
  `/sub/PAGE`, `/a/SELF/x.txt` a través de un enlace y `/2024/PLAIN.txt`. `/Hello`,
  `/2024/plain.txt` y `/a/self/x.txt` respondieron 200. El nombre `cafe\u{301}.txt`, con el acento
  como carácter propio tal como lo tiene la carpeta, respondió 200 como `/cafe%CC%81.txt` y 404 como
  `/caf%C3%A9.txt`, con el acento en un solo carácter. Así que la comprobación de la 0.1.8 se
  sostiene en el sistema de archivos de este Mac, que no distingue mayúsculas de minúsculas.
- **Dos guardados a la vez:** el log del servidor mostró dos líneas
  `/vorgaenge waits for a file lock` antes de las dos respuestas `303` para A-101 y A-103. Los dos
  expedientes seguían ahí tras el reinicio, el formulario para A-102 se respondió con 500 mientras la
  carpeta estaba en solo lectura, y con 303 en cuanto se pudo volver a escribir en ella. El Mac no
  tiene `/proc/locks`, así que la prueba vio la espera solo en el log.
- **`measure.py` del candidato con un puerto en uso:** el agente ocupó el puerto con un servidor
  propio. `install --runs 1` terminó con el código de salida 1 y el mensaje de que el puerto está
  ocupado, pero solo al cabo de 325 segundos: 300 segundos de espera a una carga por debajo de 0.9
  (la carga era 3.11 al principio y 3.58 al final de la espera), después rustup, la toolchain y la
  compilación. Es otra vez el hallazgo de la comprobación de la 0.1.8 en Linux, que corrige la
  etiqueta.
- **`measure.py` con un puerto libre:** `install --runs 1 --load 50 --starts 1 --calls 1 --changes 1`
  imprimió su espera, esperó 0 segundos con una carga de 3.27 y terminó con el código de salida 0.
  Las nueve respuestas se comprobaron y fueron 200. `report` terminó con el código de salida 0, y su
  tabla de esperas, una espera que alcanzó el umbral, coincide con `waits.tsv`.
- **Un efecto secundario:** antes de las pruebas el agente ejecutó `rustup toolchain list` en el
  checkout. Después, la toolchain fijada estaba en `~/.rustup` de la cuenta del Mac, instalada a las
  10:32, porque rustup instala la toolchain que nombra un `rust-toolchain.toml` cuando se ejecuta un
  comando suyo en esa carpeta. Las pruebas en sí se ejecutaron con una copia privada de la
  toolchain.

Después, de las 10:45 a las 10:51, la versión publicada, la etiqueta `v0.1.8` (`29df9ba`, que apunta
al commit `b1f996b`):

- **El instalador del README,** descargado de la etiqueta en GitHub e idéntico byte a byte a
  `install.sh` de la etiqueta, ejecutado con `/bin/zsh -f` bajo `env -i` con un `HOME` vacío,
  `RUSTUP_HOME` y `CARGO_HOME` dentro de él, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `SHELL=/bin/zsh`
  y un `TMPDIR` propio: instaló rustup, la toolchain y `rusterpret` 0.1.8, la compilación en 9.53
  segundos, y terminó con el código de salida 0 y `Rusterpret 0.1.8 is installed.` al cabo de 27.74
  segundos. rustup dijo que `HOME` no es el directorio personal del usuario y siguió adelante, como
  en Linux.
- **La primera página:** `rusterpret serve hello.rs` imprimió su dirección 7.52 segundos después del
  arranque, con la preparación de la biblioteca estándar, y respondió `42` con 200 a los 7.67
  segundos. Tras cambiar `6 * 7` por `6 * 8`, la misma dirección respondió `48` con 200 desde el
  mismo proceso, que mantenía el mismo puerto.
- **Las pruebas de la etiqueta:** `cargo test` en un clon limpio terminó con el código de salida 0:
  80 pasaron, ninguna falló, dos ignoradas, en 112.97 segundos.
- **La comprobación anticipada del puerto:** con el puerto ocupado por un servidor del agente,
  `measure.py` con la fase `install` terminó con el código de salida 1 y el mensaje que nombra el
  puerto, al cabo de 0.25 segundos, y de 0.20 segundos en una segunda ejecución, las dos veces antes
  de la espera a una máquina en reposo y antes de instalar nada. Su carpeta de resultados contenía
  solo `log.txt` con ese mensaje. El primer script de control de este paso esperaba además que el
  directorio personal privado se quedara vacío, lo que falló porque el Python de macOS escribe allí
  una caché. Fue un fallo del script de control, y la segunda ejecución comprobó lo que pide el
  paso.

Todavía abierto en un Mac: el benchmark contra la 0.1.7 en un Mac en reposo, que el propietario deja
libre para ello, y la repetición por parte del propietario de los pasos de «Checking a Mac by hand»
en `CONTRIBUTING.md`.

### Pruebas

84 pruebas, cuatro más que en la 0.1.8:

- `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes` sirve una carpeta cuya
  ruta tiene más de 512 bytes y compara `current_dir` y `path::absolute` con su ruta canónica.
- `a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported`,
  `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` y
  `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
  se describen más arriba.

Cinco pruebas comprueban más: `files_answer_like_native_rust` con 32 casos en lugar de 22,
`a_page_reaches_files_only_inside_its_folder` con las llamadas nuevas en la frontera y un listado que
da lo que la propia prueba lista en lugar de 501,
`a_page_reaches_no_hidden_file_while_the_interface_is_on` con listados, rutas canónicas, un enlace
que una página no puede crear, un enlace de la persona que no puede mover pero sí leer, y un archivo
que sí puede mover, `command_line_rejects_bad_invocations` con tres usos erróneos de `--lock-limit`,
y `rust_outside_the_scope_is_reported` con `std::env::set_current_dir` en lugar de `fs::read_dir`
como la llamada que no se admite. Una comprueba menos:
`cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` ve la espera solo en el log, sin
`/proc/locks`.

Una página de la revisión de la 0.1.3 responde como el programa nativo con una entrada más:
`pages/d05-runtime-services.rs` pregunta `std::env::current_dir().is_ok()`, a lo que la 0.1.8
respondía con 501 y la 0.1.9 responde con `true`, como de forma nativa. El número de sus entradas que
difieren en `Review::DIFFERENT` bajó de 9 a 8 porque la 0.1.9 acierta con esta entrada, no porque se
relajara una comprobación. La prueba habitual ejecuta una de cada diecisiete páginas de la revisión;
la ejecución en profundidad de `testctl.py full` encontró el número cambiado.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, con tres ejecuciones de
cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una
ejecución por versión, el 2026-12-03 entre las 12:32 y las 13:01, tras el mismo arranque de la
máquina que las cifras de la 0.1.1 a la 0.1.8, sobre el commit `1e71aea`. El benchmark, los primeros
arranques y las fases `pause` y `pages` se ejecutaron por turnos contra `rusterpret` 0.1.8 tal como
se instala desde crates.io. Para las cuatro vías de la interfaz y para una instalación nueva, las
cifras de la 0.1.8 son las de su propia sección, medidas dos días antes. La medición `endurance` y
las fases `written` y `long` no se ejecutaron: la preparación y los procesos de análisis no
cambiaron, y `written` y `long` tampoco se ejecutaron para la 0.1.8. Los demás procesos usaron de
0.03 a 0.17 procesadores durante cada ejecución en la que se cuentan. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una instalación nueva en Linux** tarda de 42 a 45 segundos de puesta a punto única, frente a 39
  a 43 de la 0.1.8, lo que depende de la red. Después, la primera petición tras un arranque del
  servidor tarda de 30.0 a 30.4 ms para `examples/calculator.rs` y de 47.3 a 48.4 ms para la página
  y el módulo de `examples/vorgaenge`, una petición sin cambios, de 0.28 a 0.29 ms y de 0.50 a
  0.51 ms, y la primera petición tras un cambio, de 6.2 a 6.4 ms y de 22.2 a 22.4 ms, contados desde
  el final del guardado, con un cliente en Python.
- **Las páginas responden tan rápido como en la 0.1.8.** Las peticiones del benchmark, el arranque,
  `fib(27)`, el límite de pasos y guardar un expediente tardan lo mismo que en la 0.1.8, con 190.1 a
  191.8 millones de pasos por segundo frente a 188.6 a 192.0 millones. Diez de las once páginas
  normales se solapan, todas con los mismos pasos salvo `system.rs`, cuyo `HashMap` parte de bytes
  aleatorios. `collections.rs` quedó más alto en todas las ejecuciones del benchmark, de 1.062 a
  1.105 ms frente a 1.036 a 1.051 ms; con los dos programas uno junto a otro, las dos versiones
  tardaron lo mismo.
- **El candidato `703bb68` era más lento, y la causa está corregida.** Sobre él, `fib(27)` tardó de
  35.0 a 35.5 ms frente a 33.3 a 34.3 ms de la 0.1.8, y el límite de pasos llegó entre un 2.7 y un
  7.2 por ciento más tarde. Con los dos programas uno junto a otro, compiladas las dos versiones de
  la misma manera, `fib(27)` tardó de 35.2 a 35.4 ms frente a 31.4 a 32.3 ms, de 35.1 a 35.5 ms con
  `#[inline(never)]` en la función que atiende las llamadas al sistema, y de 31.4 a 31.8 ms en cuanto
  `Fault::Waited` tuvo un campo en lugar de dos. `Fault` conservó sus 32 bytes, pero con dos campos
  el compilador guardaba la variante del error en un nicho de un campo de 8 bytes en lugar de en una
  etiqueta propia, y cada instrucción la comprueba. Sobre `1e71aea`, `fib(27)` tarda de 33.33 a
  33.60 ms frente a 33.28 a 33.85 ms.
- **Las cuatro vías de la interfaz** tardan lo mismo que en la sección de la 0.1.8 o menos: 14 de las
  16 medianas se solapan, y dos quedan más abajo.
- **El programa es un 4.2 por ciento más grande:** 1,424,224 bytes en lugar de 1,366,728, y
  1,424,248 bytes con la comprobación de la disposición en memoria de `Fault` que añade el código
  final. El primer arranque con una carpeta de caché vacía tarda de 13.98 a 14.73 s hasta que se
  imprime la dirección, frente a 14.10 a 14.60 s.

### Verificación de la 0.1.9

- 84 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 83 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador. Las pruebas que cambiaron para la 0.1.9 se ejecutaron también con la biblioteca
  estándar de macOS interpretada en Linux.
- Cada caso nuevo se ejecutó contra el candidato que corrige: el caso 29 de `files.rs` falla sobre
  `8d5a0c0` con el hallazgo de la comprobación independiente, el caso 30 sobre `b4a3307`, el caso 31
  sobre `0be9066`, y la prueba de una carpeta sustituida después de abrirse encuentra vacío el
  destino del enlace cuando se quita la vinculación. Sacar `fstatat`, `fclonefileat`, `fcopyfile`,
  `readdir64`, `copy_file_range` o `sendfile64` de la tabla de llamadas hace que `files.rs` termine
  con 501 en el caso que la necesita. Una variante de `Fault` con dos campos no compila.
- Comprobaciones independientes del agente «Rusterpret Debugger» por HTTP real en la máquina con
  Linux, con una compilación propia y una carpeta de caché vacía para cada servidor:
  - `8d5a0c0`: no superó la comprobación. Los casos 22 a 29 de `files.rs` coinciden byte a byte con
    el programa nativo, con 168 entradas de `stat`, 7 destinos de enlaces y 140 hashes; las 25 rutas
    que salen de la carpeta terminan con 501 y no cambian nada fuera; las entradas ocultas con
    `--api` y un solo archivo servido se comportan como se describe; el límite de un bloqueo termina
    a los 2.001 s con 500 y las dos líneas del log, un bloqueo soltado antes responde 200 a los
    0.403 s, el bloqueo tomado dos veces responde 501 a los 1.2 ms, y no queda ningún descriptor ni
    ningún bloqueo. No superado: `DirEntry::metadata` después de renombrar la carpeta (consulta «Una
    carpeta que cambia mientras está abierta»).
  - `b4a3307`: no superó la comprobación. El caso de `DirEntry` coincide con el programa nativo.
    `read_dir` sobre un enlace a un archivo y sobre un enlace colgante terminó con 501 donde
    `8d5a0c0` había respondido como de forma nativa, y el último paso de `remove_dir_all` usaba una
    ruta que solo se había comprobado.
  - `0be9066`: pasaron el caso 30 y las reglas para enlaces con y sin `--api`, así como las 25 rutas
    que salen de la carpeta, el límite de un bloqueo, el ejemplo de guardado y las direcciones. En el
    código, el agente encontró que un paso de `remove_dir_all` podía tomar un listado que la página
    había abierto antes.
  - `9ec5b14`: superó la comprobación. El caso 31 en sus cuatro formas, dos llamadas una tras otra
    con un listado abierto, una primera llamada que falló con `PermissionDenied` y una segunda que
    borró el árbol correcto, el caso 30, las reglas para enlaces y las 25 rutas que salen de la
    carpeta. En el código, el agente pidió que el identificador de una llamada fuera único entre
    llamadas, lo que hace `703bb68`.
  - `c83b156`, el código de la publicación: superó la comprobación. 44 respuestas de `files.rs` con
    las entradas 0 a 31 y de las páginas propias del agente para `DirEntry`, para listados que se
    mantienen abiertos y para `remove_dir_all`, todas 200 y byte a byte iguales a los programas
    nativos; el límite de un bloqueo a los 2.001 s con 500, su cuerpo y las tres líneas que el log
    escribió para esa petición byte a byte iguales a los de `9ec5b14`, un bloqueo soltado antes
    respondido con 200 a los 0.402 s, el bloqueo tomado dos veces con 501 a los 1.2 ms, y después
    los mismos descriptores que antes y ningún bloqueo restante; las 25 rutas que salen de la
    carpeta con 501 y nada cambiado fuera; enlaces creados y movidos con y sin `--api`; entradas
    ocultas y un solo archivo servido; el ejemplo de guardado con dos formularios que esperaron, un
    reinicio y una escritura fallida; 19 direcciones con otra grafía con 404; y la prueba de los
    documentos. Solo leído en el código y en la compilación: el identificador de una llamada tomado
    de listados más antiguos, y la disposición en memoria de `Fault`.
- El agente «Rusterpret Debugger» comprobó `c83b156` en el MacBook con Apple M5 Max el 2026-12-03
  entre las 13:28 y las 13:36, con su batería. `cargo test`: 83 pasaron, 1 falló, 2 ignoradas. La
  prueba que falló fue la de una carpeta sustituida después de abrirse, que esperaba la respuesta de
  Linux; el Mac respondió 501 en la carpeta `baum/a/tief`, como dice su código, y la prueba se detuvo
  antes de comprobar las carpetas. La prueba se ha cambiado en consecuencia (consulta «Una carpeta
  que cambia mientras está abierta»). Diez comparaciones de `files.rs` con las entradas 22 a 31 por
  HTTP, cada una con un servidor propio, dieron los mismos bytes que el programa nativo en el Mac y
  los mismos archivos, nombres, tipos, modos, contenidos, enlaces duros y destinos de enlaces. Un
  bloqueo que tenía otro proceso terminó la petición a los 2.008 s con 500,
  `X-Rusterpret-Error: runtime` y el mensaje; un bloqueo soltado mientras la petición esperaba
  respondió 200; el bloqueo tomado dos veces respondió 501 a los 1.1 ms; los bloqueos compartidos y
  una copia hecha con `try_clone` respondieron 200. Las dos líneas del log estaban ahí.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `e036d9f`, cuyo código
  es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa
  y del paquete de fuzzing, las 84 pruebas, las mismas pruebas con la biblioteca estándar de macOS
  interpretada en Linux (83 pasaron, una omitida con su motivo), la comprobación con el cliente
  oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución aleatoria en
  profundidad con la semilla nueva 1796302578 y 20,000 rondas, que ejecuta todas las páginas de la
  revisión de la 0.1.3, tres minutos de fuzzing para cada uno de los cuatro objetivos (sin encontrar
  nada dentro de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada.
  Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún
  `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución
  lo dice. Una primera ejecución de `full` sobre `c83b156` había encontrado el número cambiado de la
  página de la revisión `d05-runtime-services.rs` que se describe en «Pruebas».
- La prueba cambiada de una carpeta sustituida después de abrirse, en `e036d9f`, no se ejecutó en un
  Mac: el Mac estaba desconectado cuando se publicó la 0.1.9. Su comprobación allí es el primer
  punto de la próxima versión.
- Las mediciones se ejecutaron con `measure.py` sobre `1e71aea`, como se describe más arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final y dieron el resultado que nombra la tabla, también el formulario enviado a través de la API
  HTTP, que ningún script de la tabla cubre y que se ejecutó a mano. Una línea no se repitió: abrir
  una página en un navegador, porque el navegador de esa máquina no puede abrir direcciones locales.

### Publicación de la 0.1.9

Publicado el 2026-12-03: el commit `75cfd9b` con la etiqueta `v0.1.9` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.9 en crates.io. Todo se subió y se publicó desde la máquina con Linux. El Mac estaba desconectado en ese momento, así que la prueba cambiada de una sustitución tardía no se ejecutó allí antes de la publicación (consulta «Verificación de la 0.1.9»).

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.9 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 9.3 segundos y la compilación 7.7 segundos. El primer arranque del comando instalado tardó 17.2 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,422,912 bytes, 1,336 menos que la compilación en el checkout. Esto no se investigó.
- Las llamadas nuevas con el comando instalado: una página en una carpeta nueva copió un archivo, listó su carpeta y pidió su carpeta de trabajo, y respondió `5 ["a.txt", "b.txt"] true`. Con el comando iniciado con `--lock-limit 1`, una página cuyo bloqueo tenía otro proceso respondió a los 1.04 segundos con 500, `X-Rusterpret-Error: runtime` y `the program waited 1 second for a lock of the file "daten/sperre"`, el log mostró `/warten waits for a file lock` y `/warten gave up waiting for a file lock after 1 second`, y una vez soltado el bloqueo la misma página respondió `gesperrt`.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.8, lo reemplazó por la 0.1.9 en 8.1 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 14.9 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.8 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.9. 30.4 segundos en total, 7.8 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 14.4 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `75cfd9b` con la etiqueta `v0.1.9`, pasó `cargo test` con 84 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación.

### Todavía no admitido en la 0.1.9

Todo lo que figura para la 0.1.8 sigue valiendo, salvo «La 0.1.8 todavía no se ha comprobado en un
Mac», a lo que responde la comprobación de la 0.1.8 de arriba. Además:

- **Las pruebas finales de la 0.1.9 no se han ejecutado en un Mac.** El agente «Rusterpret Debugger»
  comprobó `c83b156`, cuyo código del programa es el código de la 0.1.9, en el MacBook con Apple M5 Max: 83
  pruebas pasaron, 1 falló y 2 se ignoraron, y la prueba que falló esperaba una respuesta que solo se
  cumple en Linux. La prueba cambiada de `e036d9f` no se ha ejecutado en un Mac, que estaba
  desconectado cuando se publicó la 0.1.9. Lo que ocurre con los archivos después de que una carpeta
  se sustituya tarde en macOS lo muestran el código y el camino sin `/proc` ejecutado en Linux, no
  una ejecución en un Mac.
- **Cambiar la carpeta de trabajo y las marcas de tiempo de un archivo:**
  `std::env::set_current_dir` (`chdir`), `File::set_modified` y `File::set_times` (`futimens`) se
  responden con 501.
- **`copy_file_range` y `sendfile` con posiciones propias** se responden con 501. La biblioteca
  estándar nunca las pasa.
- **`fs::copy` en macOS no copia atributos extendidos ni listas de control de acceso.** Una página
  no puede leerlos con la biblioteca estándar.
- **Una espera a un bloqueo** puede obtener un bloqueo soltado hasta 16 ms más tarde que un programa
  nativo.
- **La frontera se comprueba en una ruta, y después se usa la ruta.** Sin la interfaz para
  programas, una página que crea sus propios enlaces y sincroniza dos peticiones entre sí podría
  sustituir una carpeta por un enlace así entre la comprobación y el uso. Con la interfaz activa, una
  página no puede crear ni mover enlaces. `remove_dir_all` y `DirEntry` trabajan a través de
  carpetas abiertas y no están afectados.
- **En macOS `remove_dir_all` responde con 501 a una carpeta sustituida después de abrirse,** donde
  Rust nativo sigue borrando a través del descriptor. Allí una carpeta se lista por su ruta, porque
  no hay `/proc/self/fd`, y un listado cuya ruta ya no lleva a la carpeta abierta termina con 501.
  No se borra nada en el lugar equivocado.
- **Un archivo sin extensión toma la dirección de una página del mismo nombre.** Una prueba de esta
  versión escribió sus datos en un archivo `doppelt` junto a la página `doppelt.rs`, y a partir de
  entonces `/doppelt` entregaba el archivo vacío en lugar de ejecutar la página. Cuál de los dos
  responde es una decisión que aún hay que tomar.

### Errores cometidos en la 0.1.9 y lo que enseñaron

- **Una comparación sin un cambio entre dos llamadas.** `files.rs` comparaba cada llamada nueva con
  Rust nativo, pero ningún caso renombraba ni sustituía una carpeta entre listarla y preguntar a una
  entrada, y el primer candidato guardaba una ruta donde la biblioteca guarda un descriptor. La
  comprobación independiente lo encontró. Regla: donde Rust nativo tiene un descriptor, un caso
  cambia lo que nombra la ruta entre dos llamadas y compara el resultado.
- **Leer la biblioteca sin las opciones con las que se prepara.** El plan para `fs::remove_dir_all`
  salió del código de la biblioteca para Linux, que toma `openat` y `unlinkat`. La biblioteca se
  prepara para la interpretación con `--cfg miri`, y con ella la función toma el camino portable,
  que no está protegido contra una carpeta sustituida. El primer candidato anunció la función como
  operativa porque la prueba sin cambio pasaba. Regla: un camino a través de la biblioteca estándar
  se lee con los `cfg` de la preparación, `miri` incluido, que una llamada se alcanza se demuestra
  sacándola de la tabla y viendo que la prueba termina con 501, y donde el camino difiere del
  nativo, una prueba lo perturba donde los dos caminos difieren.
- **Una comprobación en una ruta donde Rust nativo se vincula a una carpeta abierta.** La corrección
  `b4a3307` se aseguraba antes de cada paso de `remove_dir_all` de que la ruta seguía llevando a la
  carpeta abierta, y después usaba la ruta. Una comprobación y un uso son dos pasos, y una carpeta
  sustituida entre ellos no se ve. La comprobación independiente lo encontró leyendo el código.
  Regla: donde Rust nativo trabaja relativo a una carpeta abierta, el intérprete también llama al
  sistema relativo a una carpeta abierta, y la comprobación de una ruta solo es la respuesta donde
  no existe una llamada así, con 501 cuando falla.
- **Un handle tomado por su ruta.** La primera vinculación de `remove_dir_all` buscaba la carpeta
  abierta de un paso por la ruta del paso, y encontró una carpeta que la página había abierto antes
  con esa ruta. Regla: una carpeta abierta que hace las veces de un paso de la biblioteca pertenece a
  esa llamada de la biblioteca, y se encuentra por la llamada y su nivel, nunca solo por una ruta.
- **Una expectativa de Linux en una prueba para los dos sistemas.** La prueba de una carpeta
  sustituida después de abrirse esperaba la respuesta de Linux, donde el intérprete lista una carpeta
  a través de `/proc`. En un Mac lista por la ruta y responde 501, como dice el código, y la prueba
  falló en su comprobación de la respuesta antes de comprobar las carpetas, así que la ejecución en
  el Mac no mostró ni que no se borrara nada en el lugar equivocado ni lo contrario. Regla: una
  prueba que toca un camino que difiere entre los sistemas deriva su expectativa de lo que ve,
  comprueba el estado antes de la respuesta e imprime el estado cuando falla.
- **Una corrección de un camino de error comprobada solo contra su propio caso.** `b4a3307`
  respondía con 501 a un `opendir` fallido sobre un enlace, para la sustitución para la que se
  escribió, y también para un enlace a un archivo y un enlace colgante que nunca cambiaron, donde
  Rust nativo da un error que una página trata. `8d5a0c0` había respondido bien a los dos. Regla: un
  cambio de un camino de error ejecuta los casos de ese error que no tienen nada que ver con el
  cambio, antes del caso para el que se escribió.
- **Un campo en una variante de un error que hizo más lenta cada instrucción.**
  `Fault::Waited(String, u64)` conservó el tamaño del error de una instrucción, pero cambió dónde
  guarda el compilador su variante, y `fib(27)` tardó entre un 9 y un 13 por ciento más con los dos
  programas uno junto a otro, y entre un 2 y un 7 por ciento más en el benchmark. Lo mostró el
  benchmark contra la versión anterior, una comparación de programas compilados de la misma manera
  lo redujo al cambio de `Fault`, y `offset_of!` mostró el campo desplazado. Regla: lo que devuelve
  cada instrucción conserva su disposición en memoria, `Fault::LAID_OUT` la comprueba cuando se
  compila el programa, y una fila más lenta del benchmark se sigue hasta su causa antes de la
  publicación.
- **Datos de prueba en la dirección de su propia página.** Una página de una prueba escribía sus
  datos en un archivo con el nombre de la página y sin extensión, y la siguiente petición recibía ese
  archivo en lugar de la página. Regla: los datos de una página en una prueba tienen una extensión o
  viven en una carpeta propia.

## 0.1.8 (2026-12-01)

La 0.1.8 cambia lo que encontró la comprobación de la 0.1.7 en un Mac. Una dirección solo encuentra
ahora un archivo con la grafía que tiene en su carpeta, de modo que en el sistema de archivos de un
Mac, que no distingue mayúsculas de minúsculas, `/UP` ya no debería llegar a la página `UP.RS`, y la
lista de páginas y las respuestas deberían coincidir allí como en Linux. Una petición que encuentra
un bloqueo de archivo ya tomado lo dice en el log del servidor, así que la prueba de dos guardados a
la vez ve la espera en el log y ya no necesita `/proc/locks` de Linux. Las dos cosas están
comprobadas en Linux; en un Mac todavía no se han comprobado. `measure.py` dice qué espera y
cuánto esperó, recibe el umbral de la carga como opción, comprueba el puerto antes de iniciar un
servidor y muestra por qué terminó un servidor. Esta sección recoge además lo que encontró el agente
«Rusterpret Debugger» al comprobar la 0.1.7 en un MacBook con Apple M5 Max. Las operaciones de la
interfaz para programas no han cambiado. La 0.1.8 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Una dirección con su grafía exacta

En el Mac, la prueba de la lista de páginas recibió 400 en lugar de 404 para `/UP`. El servidor
buscó `UP.rs`, el sistema de archivos del Mac encontró `UP.RS`, y el servidor lo preparó, aunque la
lista de páginas nombra ese archivo sin dirección, porque `.RS` no es la extensión de una página.
Del mismo modo `/INDEX` habría encontrado `index.rs`, `/sub/PAGE` la página `sub/page.rs`, y una
dirección con una letra acentuada en la otra de sus dos formas, el archivo con la primera. El código
fuente de una página no se entregó nunca.

Ahora cada parte de una dirección tiene que escribirse como la tiene la carpeta:

- El servidor compara la ruta canónica del archivo que encontró con la dirección. Donde son iguales,
  no se lee nada más. En macOS eso basta: `realpath` sustituye cada parte que no es un enlace por el
  nombre que guarda el sistema de archivos, que pide con `getattrlist` (en el código fuente de Apple
  de la biblioteca de C, `stdlib/FreeBSD/realpath.c`, con el comentario de que esto "matters on
  case-insensitive filesystems").
- En Linux `realpath` conserva la grafía de la petición, así que una carpeta que no distingue
  mayúsculas de minúsculas no mostraría la diferencia. Para cada parte de la dirección, el servidor
  pregunta si existe el nombre con las mayúsculas y las minúsculas intercambiadas. En un sistema de
  archivos normal de Linux no existe, y no se lee nada más.
- Donde la ruta canónica es distinta, porque hay un enlace en el camino o la grafía es otra, y donde
  el nombre intercambiado existe o el nombre no tiene ninguna letra, el servidor lee las carpetas
  del camino y acepta la dirección solo si cada parte es una de sus entradas, byte a byte.
- La redirección de `/blog` a `/blog/` necesita también la grafía exacta de la carpeta.

La lista de páginas obtiene sus direcciones a través de la misma función, así que ella y las
respuestas no pueden diferir. Lo que esto cuesta se midió en Linux con la 0.1.7 y la 0.1.8 una junto
a otra, 2,000 peticiones por dirección por turnos, dos veces (`research/2026-12-01-spelling`, y
`BENCHMARKS.md`): como mucho 10 µs más para una página o un archivo, de 13 a 14 µs más para un
archivo a través de un enlace, y de 0.32 a 0.33 ms más para una página alcanzada a través de un
enlace a una carpeta de 1,000 archivos, que se lee por el camino. Leer una carpeta en cada petición
habría costado 10 µs para 14 entradas y 240 µs para 1,000 en la mediana (`folders.rs` de esa
carpeta), así que solo se lee donde la ruta canónica no puede mostrar la grafía.

En Linux la diferencia no se puede mostrar: la prueba pasa también con la 0.1.7. En la máquina con
Linux no se pudo crear una carpeta que no distingue mayúsculas de minúsculas, porque esa máquina
niega a su runner los espacios de nombres sin privilegios y FUSE. Solo una comprobación en un Mac
puede mostrarla, y «Verificación de la 0.1.8» dice hasta dónde ha llegado esa comprobación.

### Una petición que espera un bloqueo de archivo

Una página bloquea un archivo con `File::lock`. Cuando otra petición u otro programa tiene el
bloqueo, el servidor lo intenta ahora una vez sin esperar, escribe
`/vorgaenge waits for a file lock` (con la dirección de la petición) en su log, y después espera
como antes. La página no ve ninguna diferencia: el intento que no espera no cambia nada cuando
falla, y la página sigue cuando tiene el bloqueo. El log muestra por qué una petición no responde,
algo que antes era invisible, porque un bloqueo no tiene límite de tiempo.

La prueba de dos guardados a la vez leía antes `/proc/locks` para ver que ambas peticiones esperan
el bloqueo que tiene la prueba. macOS no tiene `/proc`, así que la prueba fallaba allí. Ahora espera
dos de esas líneas del log en todos los sistemas, después comprueba que no ha llegado ninguna
respuesta y que no hay nada guardado, y además lee `/proc/locks` donde existe. Ejecutada contra la
0.1.7, que no escribe ninguna línea así, la prueba falla a los 60 segundos con "the server never
logged `/vorgaenge waits for a file lock`".

### `measure.py` dice qué espera

En el Mac, la fase `install` esperó 5 minutos antes de su primera ejecución y un minuto antes de cada
una de las siguientes sin imprimir nada, porque la carga media de un Mac en uso está a menudo por
encima de 0.9, y un servidor que terminaba antes de su dirección no daba ningún motivo. Ahora:

- Antes de cada espera a que la máquina esté en reposo, una línea nombra el propósito, el umbral, la
  carga y la espera más larga, y después de ella una línea dice cuánto esperó y si se alcanzó el
  umbral. `--load` fija el umbral, 0.9 por defecto.
- Cada espera es una línea de `waits.tsv` en la carpeta de resultados, y la fase `report` muestra
  una tabla de las esperas y cada una de las que no alcanzaron el umbral.
- El puerto se comprueba antes de la primera fase y otra vez antes de iniciar cada servidor. Un
  puerto en uso termina la medición con un mensaje que lo nombra.
- Un servidor que termina antes de imprimir su dirección se notifica con su código de salida y las
  últimas 20 líneas de su salida estándar y de su salida de error estándar.

### La 0.1.7 en un Mac

El agente «Rusterpret Debugger» comprobó la 0.1.7 el 2026-12-01 en un MacBook con Apple M5 Max, 18
procesadores lógicos, 64 GiB de memoria y macOS 27.0.1, conectado a la corriente, con carga
compartida: en 49 lecturas, una por minuto de las 17:09 a las 17:57, mientras se comprobaba el
candidato, la carga media del último minuto estuvo entre 2.83 y 7.29, nunca por debajo del umbral de
0.9 de `measure.py`. El propietario ejecutó `cargo test` de un candidato de la 0.1.7 en un Mac del
propietario con Apple Silicon, con el resultado que nombra el registro de cambios de la 0.1.7.

- **El instalador del README**, desde la etiqueta `v0.1.7` en GitHub, en un directorio personal
  vacío con solo `HOME`, `PATH` y `SHELL`: instaló rustup, la toolchain y `rusterpret` 0.1.7 en
  142.36 segundos y terminó con `Rusterpret 0.1.7 is installed.` El primer arranque tardó 8.55
  segundos hasta la dirección. `hello.rs` respondió `42`, y `48` tras cambiar `6 * 7` por `6 * 8`,
  desde el mismo proceso, sin reinicio.
- **Las pruebas de la etiqueta `v0.1.7`:** 80 ejecutadas, 78 pasaron, 2 fallaron, 2 ignoradas. Los
  dos fallos son los que aborda esta versión: `/proc/locks` y `/UP`. La prueba de los documentos
  pasó.
- **El ejemplo de guardado** sobre el candidato `9396fd0`, cuyo código es el de la 0.1.7: dos
  formularios para A-101, uno tras otro, respondieron ambos `303` con
  `Location: /vorgaenge?erledigt=A-101`, el archivo contenía `A-101` una sola vez, A-101 estaba
  terminado después de detener el servidor con SIGINT e iniciarlo de nuevo, y con la carpeta en solo
  lectura el formulario para A-102 respondió 500 con `Permission denied (os error 13)` mientras el
  archivo y la lista se quedaban como estaban. Allí no se probaron dos peticiones en el mismo
  bloqueo.
- **Tres instalaciones nuevas medidas** con la fase `install` sobre el mismo candidato: 13,299
  respuestas, todas comprobadas y todas 200. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md).
- **La 0.1.6 no ejecuta la mayoría de las páginas en un Mac.** En los nueve intentos del benchmark
  contra la 0.1.6, su servidor respondió al programa de prueba `system.rs` con 501, porque la 0.1.6
  no atiende `CCRandomGenerateBytes`, a la que llama la biblioteca estándar de macOS para las claves
  de cada `HashMap` con `RandomState`. La 0.1.7 la atiende, y su benchmark se ejecutó hasta el
  final. Así que el benchmark de la 0.1.7 contra la 0.1.6 no se pudo comparar en el Mac. La
  siguiente comparación allí es la 0.1.8 contra la 0.1.7, en un Mac en reposo.

### Pruebas

80 pruebas, como en la 0.1.7. Dos de ellas comprueban más:

- `pages_lists_what_answers_and_follows_no_link_to_a_folder` tiene tres archivos más, `Hello.rs`,
  `cafe\u{301}.txt` con el acento como carácter propio, y `2024/plain.txt`, y pide 17 direcciones
  más que deben responder 404 porque escriben un archivo o una carpeta de forma distinta a como los
  tiene la carpeta, entre ellas `/up`, `/hello`, `/readme`, `/SUB/page`, `/sub/PAGE`, `/SUB`,
  `/a/SELF/x.txt` a través de un enlace y `/caf%C3%A9.txt` con el acento en un solo carácter.
  `/Hello`, `/cafe%CC%81.txt`, `/2024/plain.txt` y `/a/self/x.txt` a través de un enlace deben
  responder. En Linux la prueba pasa también con la 0.1.7, porque el sistema de archivos de allí
  distingue mayúsculas de minúsculas.
- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` espera dos líneas
  `/vorgaenge waits for a file lock` en el log antes de soltar el bloqueo, y lee `/proc/locks` solo
  donde existe.
- Las partes nuevas de `measure.py` se ejecutaron una vez en un ensayo en Linux: un puerto ocupado
  por otro programa, un servidor iniciado para un archivo que no existe, y esperas con un umbral de
  100 y de 0.01. El agente «Rusterpret Debugger» las ejecutó de nuevo por su cuenta (consulta
  «Verificación de la 0.1.8»).

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, con tres ejecuciones de
cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una
ejecución por versión, el 2026-12-01 entre las 23:01 y las 23:58, tras el mismo arranque de la
máquina que las cifras de la 0.1.1 a la 0.1.7. El benchmark, los primeros arranques y las fases
`pause` y `pages` se ejecutaron por turnos contra `rusterpret` 0.1.7 tal como se instala desde
crates.io. Para las cuatro vías de la interfaz y para la medición `endurance`, las cifras de la
0.1.7 son las de su propia sección, medidas ocho horas antes. Los demás procesos usaron de 0.03 a
0.06 procesadores durante cada ejecución en la que se cuentan. El coste de la comprobación de la
grafía se midió después con un programa propio, con la 0.1.7 y la 0.1.8 una junto a otra. Las
cifras están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una instalación nueva en Linux** tarda de 39 a 43 segundos de puesta a punto única, frente a 41
  a 44 de la 0.1.7, lo que depende de la red. Después, la primera petición tras un arranque del
  servidor tarda de 29.3 a 30.1 ms para `examples/calculator.rs` y de 47.1 a 47.5 ms para la página
  y el módulo de `examples/vorgaenge`, una petición sin cambios, de 0.28 a 0.29 ms y de 0.39 a
  0.51 ms, y la primera petición tras un cambio, de 5.9 a 6.3 ms y de 22.2 a 22.6 ms, contados desde
  el final del guardado, con un cliente en Python.
- **Las páginas responden tan rápido como en la 0.1.7.** Las peticiones del benchmark, el arranque,
  `fib(27)`, el límite de pasos y guardar un expediente tardan lo mismo que en la 0.1.7, salvo una
  fila que se nombra más abajo. Las preparaciones de `endurance`, medidas con ocho horas de
  diferencia, tardan lo mismo o hasta un 1.7 por ciento más, y la memoria es la misma. `math.rs` e
  `integers.rs` fueron entre un 1.5 y un 4.5 por ciento más rápidos en todas las ejecuciones, con
  los mismos pasos.
- **La comprobación de la grafía cuesta como mucho 0.010 ms** para una página o un archivo, de
  0.013 a 0.014 ms para un archivo a través de un enlace, y de 0.32 a 0.33 ms para una página a
  través de un enlace a una carpeta de 1,000 archivos. La lista del ejemplo de guardado quedó de
  0.02 a 0.03 ms más alta en todas las ejecuciones del benchmark; con los dos programas uno junto a
  otro, tardó lo mismo que en la 0.1.7.
- **MCP sobre la entrada estándar** tardó de 0.102 a 0.107 ms para una página pequeña sin cambios,
  frente a 0.085 a 0.089 ms en la sección de la 0.1.7, medida ocho horas antes. Con los dos
  programas uno junto a otro, las dos versiones tardaron lo mismo.
- **El programa es un 0.5 por ciento más grande:** 1,366,728 bytes en lugar de 1,359,824. El primer
  arranque con una carpeta de caché vacía tarda de 14.60 a 14.80 s hasta que se imprime la
  dirección, de 0.0 a 0.4 s más que la 0.1.7 en cada par de arranques.

### Verificación de la 0.1.8

- 80 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 79 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Las dos pruebas cambiadas se ejecutaron también contra la 0.1.7: la prueba del almacén falla allí
  a los 60 segundos, porque la 0.1.7 no escribe ninguna línea cuando una petición espera un
  bloqueo, y la prueba de la lista de páginas pasa allí, porque el sistema de archivos de la máquina
  con Linux distingue mayúsculas de minúsculas.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `39cb19e`, cuyo código
  es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa
  y del paquete de fuzzing, las 80 pruebas, las mismas pruebas con la biblioteca estándar de macOS
  interpretada en Linux (79 pasaron, una omitida con su motivo), la comprobación con el cliente
  oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución aleatoria en
  profundidad con la semilla nueva 1796166105 y 20,000 rondas, tres minutos de fuzzing para cada uno
  de los cuatro objetivos (sin encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado
  de una ejecución anterior: nada. Omitido: Miri y Loom, porque el script no encontró ningún
  `unsafe`, ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna
  planificación configurada, y la ejecución lo dice.
- Una comprobación independiente del agente «Rusterpret Debugger» por HTTP real en la máquina con
  Linux, con una compilación propia de `39cb19e`, cuyo código es el código publicado, y una carpeta
  de caché vacía para cada servidor: la primera página del README, `42` y `48` desde el mismo
  proceso; dos formularios para el almacén enviados mientras el propio agente tenía el bloqueo, que
  dejaron en el log dos líneas `/vorgaenge waits for a file lock`, no enviaron ningún byte antes de
  que se soltara el bloqueo, después respondieron `303` y guardaron los dos expedientes una sola
  vez, y un tercer formulario que no añadió nada; ocho direcciones con otra grafía de un archivo, una
  carpeta o un enlace, todas 404, mientras las grafías correctas y los enlaces respondieron, y
  respondió cada dirección de `pages`; y las tres partes nuevas de `measure.py`: un puerto ocupado,
  un servidor que termina antes de su dirección y un umbral de la carga con su informe. Los seis
  puntos pasaron.
  Un hallazgo: un puerto ocupado se notificó solo tras cinco minutos y 28 segundos, después de la
  espera a que la máquina estuviera en reposo, la toolchain y la compilación, porque el puerto solo
  se comprobaba antes de cada servidor. Ahora `measure.py` lo comprueba antes de la primera fase y se
  detiene en el acto; para ello no cambió ningún código del programa. El primer arranque de una
  instalación nueva de `39cb19e` con una carpeta de caché vacía tardó allí 14.90 s hasta la
  dirección, 14.89 s de ellos la preparación de la biblioteca estándar.
- Todavía no comprobado en un Mac: `cargo test` y las partes nuevas de `measure.py` del candidato
  `c524216`, que es `6d79c1b` con la comprobación anticipada del puerto, los ejecutará allí el agente
  «Rusterpret Debugger» en cuanto el propietario deje libre el Mac. En Linux la prueba de la lista de
  páginas pasa también con la 0.1.7, así que ninguna ejecución muestra todavía si `/UP` responde
  ahora 404 en un Mac.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica, como se describe más
  arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo, y dieron el resultado que
  nombra la tabla. El primer arranque del comando instalado tardó allí 15.9 s, mientras
  `testctl.py full` se ejecutaba a su lado. Una línea no se repitió: abrir una página en un
  navegador, porque el navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en Windows, ningún navegador real, ningún producto de asistente conectado al
  servidor MCP, las fases `written` y `long` de `measure.py`, una medición de varias horas, más de
  cuatro clientes a la vez, una carpeta en Linux que no distingue mayúsculas de minúsculas, ni el
  benchmark en un Mac en reposo.

### Publicación de la 0.1.8

Publicado el 2026-12-02: el commit `b1f996b` con la etiqueta `v0.1.8` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.8 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.8 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 10.2 segundos y la compilación 8.7 segundos. El primer arranque del comando instalado tardó 17.5 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,366,816 bytes, 88 más que la compilación en el checkout. Esto no se investigó.
- Guardar con el comando instalado, sobre una copia de `examples/ablage/` del clon nuevo: mientras la propia comprobación tenía el bloqueo del almacén, se enviaron dos formularios para A-101 y A-103. El log del servidor mostró dos líneas `/vorgaenge waits for a file lock`, y no llegó ninguna respuesta antes de que se soltara el bloqueo. Después ambos se respondieron con `303 See Other` y su `Location`, y los dos expedientes se guardaron una sola vez. Un tercer formulario para A-101 se respondió con `303` y no añadió nada.
- El cliente oficial de MCP para TypeScript, con el comando instalado sobre una copia de `examples/site`: once herramientas, tres prompts, los archivos de la carpeta como recursos, y `42` de la herramienta `run` para `/double` con `x=21`; con un puerto, lo mismo, y `42` de `curl` mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.7, lo reemplazó por la 0.1.8 en 7.8 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 14.8 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.7 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.8. 31.0 segundos en total, 7.7 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, cuyo primer arranque tardó 15.0 segundos, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `b1f996b` con la etiqueta `v0.1.8`, pasó `cargo test` con 80 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La 0.1.8 todavía no está comprobada en un Mac; el agente «Rusterpret Debugger» ejecutará allí el candidato `c524216` en cuanto el propietario deje libre el Mac.

### Todavía no admitido en la 0.1.8

Todo lo que figura para la 0.1.7 sigue valiendo, salvo «En un Mac, comprobado solo con sus pruebas»,
«Una dirección en un sistema de archivos que no distingue mayúsculas de minúsculas» y «Una prueba
necesita Linux», a los que sustituye el primer punto de abajo. Para la segunda plataforma:

- **La 0.1.8 todavía no se ha comprobado en un Mac.** La 0.1.7 se comprobó allí a mano. Si `/UP`
  responde ahora 404 en un Mac, si la prueba de dos guardados pasa allí y lo rápida que es la 0.1.8
  en un Mac en reposo frente a la 0.1.7 no se sabrá hasta que lo muestre una ejecución en un Mac.
- **La grafía de una dirección donde ninguna comprobación llegó.** En Linux, una carpeta que no
  distingue mayúsculas de minúsculas toma el camino que lee las carpetas. Ese camino solo se ejecutó
  en Linux para nombres sin ninguna letra y para enlaces, porque allí no se pudo crear una carpeta
  así. No se probaron un sistema de archivos del Mac en el que `getattrlist` no dé el nombre que
  tiene la carpeta, ni un sistema de archivos que ignore la forma de las letras acentuadas pero no
  las mayúsculas y minúsculas.
- **Una dirección a través de un enlace lee las carpetas de su camino.** Para un enlace a una
  carpeta de 1,000 archivos, eso tardó de 0.32 a 0.33 ms más por petición en la máquina con Linux.

### Errores cometidos en la 0.1.8 y lo que enseñaron

- **Una prueba que solo valía en su propio sistema de archivos.** La prueba de la lista de páginas
  pedía `/UP` y pasaba en Linux en todas las versiones, porque los sistemas de archivos de allí
  distinguen mayúsculas de minúsculas. El servidor contaba con ello sin decirlo, y la primera
  ejecución en un Mac lo mostró. Regla: donde el servidor convierte un nombre en un archivo, compara
  el nombre que encontró con el que se le pidió, y la prueba pide las grafías que otro sistema de
  archivos aceptaría.
- **Una máquina nombrada sin su propia salida.** El registro de cambios de la 0.1.7 llamaba al Mac
  de la ejecución del propietario un MacBook con Apple M5, aunque ninguna salida de ese Mac lo
  decía, y un mensaje anterior había nombrado un Mac Studio. No se sabe qué Mac era, así que ahora
  se llama un Mac del propietario con Apple Silicon. Regla: una máquina se nombra a partir de lo que
  ella misma imprimió, como `sysctl -n hw.model`, y por lo demás solo hasta donde se sabe.
- **Una espera sin ninguna línea.** `measure.py` esperaba hasta cinco minutos a que la máquina
  estuviera en reposo sin imprimir nada, y en un Mac en uso eso parecía un cuelgue. Regla: una
  espera que puede durar más de unos segundos dice qué espera y cuánto como máximo, y después cuánto
  tardó.
- **Una comprobación que llegó demasiado tarde.** La primera corrección de `measure.py` comprobaba el
  puerto antes de cada servidor, y la fase `install` inicia su primer servidor después de la
  toolchain y la compilación, así que un puerto ocupado se mostraba tras más de cinco minutos. La
  comprobación independiente lo encontró. Regla: lo que se puede comprobar antes del trabajo largo
  se comprueba antes de él, también cuando se vuelve a comprobar más tarde.

## 0.1.7 (2026-12-01)

La 0.1.7 prepara la segunda plataforma y mide la primera. La biblioteca estándar de macOS con Apple
Silicon se puede interpretar ahora en Linux: una opción hace que el servidor prepare la biblioteca de
`aarch64-apple-darwin` y analice cada página para ese target, y las pruebas en profundidad ejecutan
las pruebas de ese modo. Se atiende lo que esa biblioteca pide al sistema: sus llamadas para los
archivos, sus números aleatorios, su mutex y el semáforo que pone en espera un hilo, y las
reducciones NEON que usa `is_ascii`. `Instant` sigue un reloj propio que nunca retrocede.
`measure.py` mide paso a paso una instalación nueva, desde rustup hasta la primera petición tras un
cambio, y conserva cada respuesta. En Linux todo esto se ejecutó para esta versión. En un Mac, el
propietario ejecutó a mano las pruebas de un candidato, y todas pasaron salvo tres, nombradas en
«Verificación de la 0.1.7». El resto de la comprobación en un Mac queda abierto, con los pasos de
`CONTRIBUTING.md`, y su resultado entra en una versión posterior. Las operaciones de la interfaz
para programas no han cambiado. La 0.1.7 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### La biblioteca estándar de macOS, interpretada en Linux

Con `RUSTERPRET_TARGET=aarch64-apple-darwin` el servidor prepara la biblioteca estándar para ese
target, en una carpeta propia dentro de la carpeta de caché cuyo nombre termina en
`-for-aarch64-apple-darwin`, y los procesos de análisis analizan cada página para él. El MIR que
ejecuta entonces el intérprete es el MIR de macOS: otras funciones de la biblioteca de C, otras
constantes, otras disposiciones en memoria y los caminos NEON de `core`. Se ejecuta en Linux, así
que lo que responde el sistema viene de Linux, traducido donde los dos numeran las cosas de forma
distinta. Eso no es una comprobación de macOS. Encuentra lo que alcanza la biblioteca de macOS antes
de tener un Mac a mano, y cada llamada que encontró se atiende ahora. La opción es para las pruebas.
Sin ella no cambia nada.

Las llamadas que hizo la biblioteca de macOS, y lo que hace el intérprete con ellas:

- `CCRandomGenerateBytes` y `getentropy`: bytes aleatorios, de la misma fuente que `getrandom` en
  Linux, para las claves de `HashMap`.
- `pthread_mutex_lock`, `pthread_mutex_trylock` y `pthread_mutex_unlock`, con `init`, `destroy` y
  los atributos, que no hacen nada: el `Mutex` de la biblioteca en macOS. Una petición se ejecuta en
  un solo hilo, así que el intérprete registra qué mutex están bloqueados. `trylock` sobre uno
  bloqueado responde `EBUSY`, y un segundo `lock` sobre uno bloqueado, que esperaría para siempre,
  termina la petición con 501.
- `dispatch_semaphore_create`, `dispatch_semaphore_wait`, `dispatch_semaphore_signal`,
  `dispatch_time` y `dispatch_release`: cómo pone en espera un hilo la biblioteca en macOS. El
  contador se guarda en la memoria de la petición. Una espera sin límite de tiempo con el contador en
  cero, que ningún otro hilo podría terminar, termina la petición con 501, y una espera con límite
  responde que el tiempo se agotó.
- `__error` y `strerror_r`: el lugar de `errno` y el texto de un error, como `__errno_location` y
  `__xpg_strerror_r` en Linux. El texto se le pide al host con el número del host.
- `_tlv_atexit`: los destructores de los valores locales del hilo, como `__cxa_thread_atexit_impl`
  en Linux.
- `pthread_threadid_np`: el número del hilo, el número de proceso, como en Linux.
- `simd_reduce_max` y `simd_reduce_min` sobre carriles de enteros se traducen a código, porque los
  usa `vmaxvq_u8` de NEON en `is_ascii`.

### Archivos en macOS

Las quince llamadas para archivos que atiende la 0.1.6 son las de Linux. En macOS la biblioteca
estándar abre un archivo con `open`, pide sus datos con `fstat`, `stat` y `lstat` y `struct stat` en
lugar de `statx`, se desplaza con `lseek`, recorta con `ftruncate`, y hace duraderos `sync_all` y
`sync_data` con `fcntl` y `F_FULLFSYNC` (51). Ahora son entradas de la tabla del host, junto a las
llamadas de Linux, y `struct stat` se escribe campo a campo tal como lo dispone macOS, con la hora de
creación. El borrador de estas llamadas se escribió en el worktree de la rama de la plataforma y
nunca se compiló. Para esta versión se compiló y se comprobó.

Los dos sistemas numeran las cosas de forma distinta, y el intérprete traduce en la frontera:

- Los indicadores de `open` y los comandos de `fcntl` se leen con los números del target y se
  traducen a los del host: `O_CREAT` es `0x200` en macOS y `0o100` en Linux, `F_DUPFD_CLOEXEC` es
  67 y 1030. Un indicador que no tiene equivalente en el host termina la petición con 501 y nombra
  los indicadores.
- Un error del host se le comunica a la página con el número que le da el target: `EWOULDBLOCK` es
  35 en macOS y 11 en Linux, `ENOTEMPTY`, 66 y 39. Se traducen trece números, los de los errores de
  las llamadas para archivos que los dos sistemas numeran de forma distinta, tomados de libc
  0.2.191, que usa la biblioteca estándar de la toolchain fijada. `strerror_r` traduce el número de
  vuelta antes de pedirle el texto al host.
- El target se lee una vez por proceso, no en cada petición.

En un Mac el host y el target son el mismo y no se traduce nada: los indicadores de `open` van al
sistema tal como los dio la página, como en Linux para Linux, así que un indicador fuera de la tabla,
como `O_LARGEFILE`, se pasa al sistema como en la 0.1.6. Interpretados para macOS en Linux, los 22
casos de `files.rs` responden como el programa nativo en Linux, después de cambiar los números de
error de su salida por los de macOS. Con `F_FULLFSYNC` sacado de la tabla, la misma
prueba termina en la entrada 10 con 501, así que la llamada se alcanza.

### La clave de la biblioteca de hilos

`pthread_key_t` tiene cuatro bytes en Linux y ocho en macOS, y `pthread_key_create` escribía cuatro.
Una clave cuya variable no valía cero antes de la llamada conservaba los cuatro bytes superiores de
lo que había allí, un valor erróneo sin ningún error. Las notas de la rama de la plataforma lo
recogían, y para esta versión está corregido: la clave se escribe con la anchura del target.
`process.rs` empieza sus claves en el valor más grande y dice si son pequeñas, como lo son de forma
nativa, y con la anchura antigua la biblioteca de macOS interpretada en Linux responde `false` donde
Rust nativo responde `true`. En Linux no cambia nada.

### `Instant` con un reloj propio

`clock_gettime` respondía a todos los relojes con la hora del sistema, así que un `Instant` seguía
el reloj de pared y podía retroceder cuando se ajustaba el reloj. Ahora solo `CLOCK_REALTIME`, el
número 0 en Linux y en macOS, lee la hora del sistema. Todos los demás relojes cuentan desde el
comienzo de la petición, empezando en un día, de modo que un `Instant` se puede desplazar hasta un
día hacia atrás, como de forma nativa en una máquina que lleva un día en marcha.

### Una instalación nueva, medida

La hoja de ruta pide cifras para comparar: la instalación desde un entorno nuevo y, por separado
unas de otras, la primera petición tras el arranque del servidor, la primera petición tras una
edición y las peticiones repetidas de la página preparada, con la puesta a punto única indicada
aparte. Eso lo hace la fase `install` de `measure.py`. El agente «Rusterpret Debugger» revisó su
primera versión antes de tomar de ella ninguna cifra y encontró cinco cosas que habrían hecho
imposible volver a calcular sus cifras:

- Compilaba el programa e iniciaba la versión anterior antes de empezar, lo que calentaba las cachés
  y necesitaba un segundo programa. Además le pasaba al servidor el entorno de la sesión, en el que
  podían estar definidas `RUSTERPRET_TARGET` o `RUSTERPRET_GATE`. Ahora la fase no compila nada, y
  cada paso y el servidor reciben el entorno limpiado.
- No miraba las respuestas: la primera petición y las peticiones sin cambios tiraban el cuerpo, y el
  "cambio" era un comentario, así que el cuerpo antiguo y el nuevo eran ambos `16`. Ahora cada
  respuesta se comprueba en su estado, su versión, cómo se preparó y su cuerpo, cada cambio es un
  valor nuevo, y cada respuesta es una línea de un archivo en bruto.
- El primer arranque incluía la preparación de la biblioteca estándar, y el tiempo de una recarga
  empezaba antes de escribir el archivo. Ahora ambas cosas van por separado.
- La mediana era el mayor de los dos valores centrales, no se nombraba el método del p95, y la
  toolchain estaba fijada en el script y faltaba en el informe. Ahora la mediana es
  `statistics.median`, y el informe nombra el método del p95, `rustc -vV`, el commit y el origen de
  los ejemplos.
- En un sistema sin `/proc`, como macOS, el script habría terminado en el primer proceso ajeno: un
  atributo y un método tenían el mismo nombre. Está corregido, y una ejecución de ensayo recorrió en
  Linux el camino que toma macOS.

### Pruebas

80 pruebas, dos más que en la 0.1.6:

- `reductions_over_vector_lanes_answer_like_native_rust` ejecuta `tests/programs/lanes.rs`, que
  reduce vectores de seis tipos enteros con `vmaxvq` y `vminvq` en `aarch64` y con iteradores en las
  demás plataformas, y consulta `is_ascii`. Interpretado para `aarch64-apple-darwin` en Linux,
  coincide en cada muestra con la ejecución nativa en x86_64.
- `instant_follows_a_clock_of_its_own_like_native_rust` compara con Rust nativo que un `Instant` no
  es la hora del sistema, que no retrocede a lo largo de muchas lecturas y que se puede desplazar un
  minuto hacia atrás. Con el reloj antiguo, la primera respuesta es distinta.
- Cambiadas: `files_answer_like_native_rust` cambia los números de error de la salida nativa por los
  de macOS cuando la opción nombra un target de Apple. `files.rs` además abre un archivo con
  `O_LARGEFILE` en Linux sobre x86_64 en su caso 17. `process.rs` empieza las claves de la
  biblioteca de hilos en el valor más grande y dice si son pequeñas.
- `testctl.py` tiene un área nueva, `foreign-target`, en `nightly` y `full`: todas las pruebas con
  `RUSTERPRET_TARGET=aarch64-apple-darwin`. Se omite una prueba con su motivo, porque compara código
  vectorial de x86_64 con la ejecución nativa en x86_64. La prueba que nombra la llamada para listar
  una carpeta también se ejecutó allí en cuanto se atendió `open`, y ya no se omite.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, con tres ejecuciones de
cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una
ejecución por versión, tras el mismo arranque de la máquina que las cifras de la 0.1.1 a la 0.1.6.
El benchmark, los primeros arranques y las fases `pause` y `pages` se ejecutaron por turnos contra
`rusterpret` 0.1.6 tal como se instala desde crates.io. Para las cuatro vías de la interfaz y para la
medición `endurance`, las cifras de la 0.1.6 son las de su propia sección, medidas el día anterior.
Los demás procesos usaron de 0.02 a 0.04 procesadores durante cada ejecución en la que se cuentan.
Una comparación se midió después con un programa propio: la petición sobre una versión reutilizada,
con los dos programas uno junto a otro. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md) con su
método.

- **Una instalación nueva en Linux** tarda de 41 a 44 segundos de puesta a punto única: rustup en
  0.7 s, la toolchain de 1.5 GB en 19 a 22 s, `cargo install` en 6.6 a 6.7 s, y la biblioteca
  estándar en 14.2 a 14.5 s en el primer arranque. La primera petición después tarda de 106 a 111 ms.
- **Trabajar con el comando instalado:** tras un arranque del servidor con la biblioteca preparada,
  la primera petición tarda de 29.3 a 29.7 ms para `examples/calculator.rs` y de 46.9 a 47.2 ms para
  la página y el módulo de `examples/vorgaenge`. Una petición sin cambios tarda de 0.27 a 0.29 ms y
  de 0.37 a 0.50 ms, y la primera petición tras un cambio, de 6.0 a 6.2 ms y de 22.0 a 22.7 ms,
  contados desde el final del guardado, con un cliente en Python.
- **Las páginas responden tan rápido como en la 0.1.6.** Una petición tras una edición, `fib(27)`, el
  límite de pasos, el arranque, el almacén y las cuatro vías de la interfaz tardan lo mismo que en la
  0.1.6, las preparaciones de `endurance`, lo mismo o algo menos, y la memoria es la misma. Una fila
  quedó más alta en todas las ejecuciones del benchmark, una petición sobre una versión reutilizada
  de una página de 7 líneas, de 0.161 a 0.204 ms frente a 0.142 a 0.160 ms. Uno junto a otro, en
  cuatro rondas de 5,000 peticiones, la 0.1.7 fue más lenta en dos rondas y más rápida en dos.
- **Tres programas de prueba fueron más rápidos en todas las ejecuciones,** con los mismos pasos:
  `math.rs`, entre un 2.2 y un 5.5 por ciento, `integers.rs`, entre un 0.4 y un 2.0 por ciento, y
  `abstractions.rs`, entre un 0.2 y un 12.1 por ciento. La 0.1.7 no cambió nada de lo que ejecutan.
- **El programa es un 1.6 por ciento más grande:** 1,359,824 bytes en lugar de 1,338,992, compilado
  en 6.58 segundos en lugar de 6.46. El primer arranque con una carpeta de caché vacía tarda de
  14.57 a 14.74 s hasta que se imprime la dirección, como antes.

### Verificación de la 0.1.7

- 80 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 79 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Pruebas nuevas y cambiadas respecto a la 0.1.6: las dos pruebas nuevas y los cambios enumerados
  más arriba. Todas comparan con Rust nativo: `lanes.rs` e `instant.rs`, con las mismas funciones
  llamadas de forma nativa; `files.rs` y `process.rs`, con programas nativos propios.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `4086c12`, cuyo código
  es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa
  y del paquete de fuzzing, las 80 pruebas, las mismas pruebas con la biblioteca estándar de macOS
  interpretada en Linux (79 pasaron, una omitida con su motivo), la comprobación con el
  cliente oficial de TypeScript para MCP (33 comprobaciones por cada transporte), la ejecución
  aleatoria en profundidad con la semilla nueva 1796141905 y 20,000 rondas, tres minutos de fuzzing para
  cada uno de los cuatro objetivos (sin encontrar nada dentro de ese presupuesto) y `cargo package`.
  Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, porque el script no encontró ningún
  `unsafe`, ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna
  planificación configurada, y la ejecución lo dice.
- Una comprobación independiente hecha por el agente «Rusterpret Debugger» por HTTP real, con una
  compilación propia sobre `0db80f3`, cuyo código es el código publicado: una instalación nueva desde
  `CARGO_HOME` y `RUSTUP_HOME` vacíos, la primera página del README, una edición del módulo de
  `examples/vorgaenge` con un error de tipos y su corrección, versiones reutilizadas y un reinicio, el
  almacén de `examples/ablage` con dos formularios retenidos en el bloqueo, un formulario repetido, un
  reinicio, una carpeta de solo lectura y `--api`, el mismo almacén con la biblioteca estándar de
  macOS interpretada en Linux, `WouldBlock` con el número 35 para macOS y 11 para Linux, y 20 líneas
  de los archivos en bruto de la fase `install`, a partir de las cuales volvió a calcular la mediana y
  el p95 de una fila. Pasaron los siete criterios.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica, como se describe más
  arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo, y dieron el resultado que
  nombra la tabla. El primer arranque del comando instalado tardó allí 17.8 s, mientras
  `testctl.py full` se ejecutaba a su lado. Una línea no se repitió: abrir una página en un
  navegador, porque el navegador de esa máquina no puede abrir direcciones locales.
- En un Mac, el propietario ejecutó `cargo test` del candidato `9396fd0`, cuyo código es el código
  publicado, en un Mac del propietario con Apple Silicon: 82 pruebas, 77 pasaron, 3 fallaron,
  2 ignoradas.
  `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` lee `/proc/locks`, que macOS
  no tiene. `documents_and_installer_stay_in_step` falló porque ese commit estaba en mitad de una
  ronda de traducciones, como ocurre también en Linux. Y
  `pages_lists_what_answers_and_follows_no_link_to_a_folder` recibió 400 en lugar de 404 para `/UP`,
  porque el sistema de archivos del Mac no distingue mayúsculas de minúsculas (consulta «Todavía no
  admitido»). Las correcciones llegan en la 0.1.8.
- No se ejecutó: el resto de la comprobación en un Mac, nada en Windows, ningún navegador real,
  ningún producto de asistente conectado al servidor MCP, las fases `written` y `long` de
  `measure.py`, una medición de varias horas, más de cuatro clientes a la vez, ni un almacén en un
  disco sin partes móviles o en un sistema de archivos en red.

### Publicación de la 0.1.7

Publicado el 2026-12-01: el commit `5131bab` con la etiqueta `v0.1.7` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.7 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.7 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 9.2 segundos y la compilación 7.4 segundos. El primer arranque del comando instalado tardó 15.3 segundos hasta que se imprimió la dirección, con la preparación de la biblioteca estándar. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,359,928 bytes, 104 más que la compilación en el checkout. Esto no se investigó.
- Guardar con el comando instalado: sobre una copia de `examples/ablage/`, respondió al formulario para A-101 con `303 See Other` y `Location: /vorgaenge?erledigt=A-101`, escribió `A-101` en `.daten/erledigt.txt` y mostró A-101 como terminado después de detenerlo con SIGINT e iniciarlo de nuevo. Con `.daten` en solo lectura, el formulario para A-102 se respondió con 500 y `Permission denied (os error 13)`, y la lista y el archivo se quedaron como estaban. Iniciado con `--api`, el mismo formulario se respondió con 501.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.6, lo reemplazó por la 0.1.7 en 7.9 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar e imprimió su dirección a los 15.4 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.6 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.7. 29.2 segundos en total, 7.6 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `5131bab` con la etiqueta `v0.1.7`, pasó `cargo test` con 80 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La interfaz para programas no cambió en la 0.1.7 y no se probó con el comando instalado. En el Mac, el propietario ejecuta a mano el instalador como siguiente paso de la comprobación.

### Todavía no admitido en la 0.1.7

Todo lo que figura para la 0.1.6 sigue valiendo, salvo «Solo Linux»: las llamadas de macOS para
archivos se atienden ahora, y se comprueban como dice esta sección. Para la segunda plataforma:

- **En un Mac, comprobado solo con sus pruebas.** Las llamadas de macOS se comprueban con su
  biblioteca estándar interpretada en Linux, y el propietario ejecutó en un Mac las pruebas de un
  candidato, de las que fallaron tres. Lo rápido que es un Mac y si el instalador funciona allí
  quedan abiertos hasta que el propietario informe del resto de la comprobación.
- **Una dirección en un sistema de archivos que no distingue mayúsculas de minúsculas.** En un Mac,
  cuyo sistema de archivos no distingue por defecto mayúsculas de minúsculas, la dirección `/UP`
  encuentra la página `UP.RS`, que la lista de páginas nombra sin dirección, y del mismo modo
  `/INDEX` encontraría `index.rs`. El código fuente de una página sigue sin entregarse nunca.
- **Se traducen trece números de error** entre Linux y macOS, los de las llamadas para archivos que
  los dos sistemas numeran de forma distinta. Cualquier otro número pasa tal cual, lo que solo
  importa cuando la biblioteca de macOS se interpreta en Linux.
- **Una prueba necesita Linux:** la prueba de dos guardados a la vez lee `/proc/locks` para ver que
  ambas peticiones esperan el bloqueo. macOS no tiene `/proc`.

### Errores cometidos en la 0.1.7 y lo que enseñaron

- **Un borrador que nunca se compiló.** Las llamadas de macOS para archivos se escribieron el
  2026-11-30 en el worktree de la rama de la plataforma y se quedaron allí, sin commit y sin
  compilar, cuando terminó esa sesión. Se encontraron porque las notas de esa sesión se leyeron antes
  de empezar ningún trabajo, la regla de la 0.1.0. Al compilarlo por primera vez, el borrador
  compiló, y la primera ejecución de los archivos de macOS en Linux encontró enseguida su primer
  fallo: el número de error se traducía para la página, pero su texto se le pedía a Linux con el
  número de macOS, así que `ENOTEMPTY` decía "Object is remote". Regla: un número que pasa de un
  sistema al otro se traduce en las dos direcciones, y la comparación muestra el número y el texto.
- **Una medición que no miraba sus respuestas.** La primera versión de la fase `install`
  cronometraba peticiones, tiraba los cuerpos y cambiaba un comentario, así que un cuerpo erróneo se
  habría cronometrado como si fuera correcto. La revisión hecha por el agente «Rusterpret Debugger»
  lo encontró antes de tomar ninguna cifra de la fase. Regla: una medición comprueba cada respuesta que cronometra, la
  conserva como línea en bruto, y un cambio que cronometra cambia un valor.
- **Un camino para otro sistema que nunca se ejecutó.** El camino alternativo de `measure.py` para
  sistemas sin `/proc` habría terminado en el primer proceso ajeno, porque un atributo y un método
  tenían el mismo nombre. Se escribió para el Mac y nunca se ejecutó. Regla: un camino escrito para
  otra plataforma se ejecuta una vez en esta, simulado, antes de describirlo como funcional.
- **El mismo error otra vez, el mismo día.** Las opciones que hacen más pequeño un ensayo de la fase
  `install` establecen un atributo `starts`, y `starts` también es una fase. El ensayo ejecutó solo
  `install`, así que la medición para la versión fue la primera ejecución que pidió la fase
  `starts`, y terminó allí con un `TypeError` después de `benchmarks` y `pause`, que había
  conservado. Los recuentos tienen ahora otros nombres, las fases restantes se ejecutaron de nuevo
  desde el comienzo de `starts`, y `measure.py` comprueba antes de empezar que cada fase que se le
  pide es un método. Regla: un error que se acaba de corregir en un lugar se busca en todo el
  archivo, y una comprobación que lo encuentra se ejecuta antes del trabajo largo.
- **Una traducción que cambiaba Linux.** La primera versión de la tabla de indicadores traducía cada
  `open`, también en Linux para Linux, así que un indicador fuera de la tabla que la 0.1.6 pasaba al
  sistema habría terminado la petición con 501. Se encontró al releer el cambio antes de la
  medición, y el caso 17 de `files.rs` abre ahora un archivo con un indicador así. Regla: una
  traducción entre dos sistemas no hace nada cuando son el mismo sistema.
- **Una anchura tomada de una sola plataforma.** La clave de la biblioteca de hilos se escribía con
  la anchura de Linux. Las pruebas pasaban con la biblioteca de macOS porque sus claves empezaban en
  cero. Regla: un valor que el intérprete escribe para el sistema tiene la anchura del target, y una
  prueba inicializa la memoria en la que se escribe con algo distinto de cero.

## 0.1.6 (2026-11-30)

La 0.1.6 permite que una página conserve lo que se le envía. Una página lee y escribe archivos con
`std::fs` dentro de la carpeta que sirve el servidor, y lo que escribió está ahí en la siguiente
petición y tras reiniciar el servidor. `examples/ablage/` marca expedientes como terminados con un
formulario y los conserva en un archivo. Dos clientes que envían a la vez reciben ambos su
confirmación solo cuando su expediente está guardado, un formulario enviado dos veces guarda su
expediente una sola vez, la lista muestra ambos expedientes después de matar el servidor y volver a
iniciarlo, y una escritura que falla se responde con su motivo mientras la lista guardada antes sigue
siendo legible. La 0.1.6 corrige además lo que recibe una petición que llega mientras su página se
está preparando y se acaba de guardar un módulo de la página, y el 503 al llegar al límite de una
preparación dice ahora cuánto esperó la petición a un proceso de análisis libre. Las operaciones de
la interfaz para programas no han cambiado. La 0.1.6 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en Windows.

### Lo que faltaba para guardar

La 0.1.5 procesaba un formulario y no conservaba nada. La página más pequeña que guarda un
expediente mostró lo que faltaba: `std::fs::write` terminaba en su primera llamada a la biblioteca
de C, `open64`, con 501. Para el ejemplo no faltaba nada más. Crear la carpeta, el bloqueo, el
archivo nuevo, el renombrado y `sync_all` son funciones normales de la biblioteca estándar, y el
intérprete ejecuta la biblioteca a partir de su MIR. Lo que no tenía eran las llamadas que la
biblioteca hace al sistema para los archivos.

Se consideraron otros tres caminos y no se tomaron:

- **Un almacén propio de Rusterpret,** una función a la que una página llama con una clave y un
  valor. Una página que lo usa ya no compila de forma nativa, y cada página de las pruebas se compara
  con el mismo archivo compilado por `rustc`.
- **Una base de datos como SQLite.** Es una biblioteca escrita en C, y el intérprete no ejecuta
  código externo.
- **Un valor conservado en el servidor entre dos peticiones.** Desaparece al reiniciar, y un
  `static` empieza con su valor inicial en cada petición.

Así que la 0.1.6 atiende las llamadas que la biblioteca estándar hace para los archivos, y el
formato de los datos, el bloqueo y lo que es un expediente se quedan en el código Rust de la página.

### Archivos en una página

El intérprete atiende 15 funciones de la biblioteca de C a las que llama `std::fs` en Linux:
`open64`, `read`, `write`, `close`, `fsync`, `fdatasync`, `flock`, `lseek64`, `ftruncate64`,
`statx`, `mkdir`, `rmdir`, `unlink`, `rename`, y `fcntl` para lo que la biblioteca le pide. Las
atiende con las mismas operaciones de la propia biblioteca estándar del servidor, así que un error
tiene el código y el texto que da el sistema, como en un programa nativo. Lo que una página puede
usar con ellas:

- `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`, `File::create_new`,
  `OpenOptions` con `append`, `truncate`, `create` y lectura y escritura a la vez, `Read`, `Write` y
  `Seek` sobre un archivo, `BufReader` y `BufWriter`, `set_len`, `try_clone`
- `fs::metadata` y `File::metadata`: la longitud, el tipo, los permisos y las marcas de tiempo
- `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`, `fs::rename`
- `sync_all` y `sync_data`, de un archivo y de una carpeta
- `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` y `unlock`

Una petición tiene su propia tabla de archivos abiertos. Los números empiezan en 3, como en un
proceso nuevo, como máximo hay 1,021 archivos abiertos a la vez, y todo archivo que siga abierto se
cierra cuando termina la petición, también tras un pánico o en un límite. Un bloqueo que tiene la
petición termina con ella.

**Una página alcanza los archivos dentro de su carpeta.** Una ruta relativa empieza en la carpeta
que sirve el servidor, también para una página en una subcarpeta, o en la carpeta del archivo cuando
el servidor sirve un solo archivo. Una ruta que lleva fuera de ella, con `..`, como ruta absoluta o
a través de un enlace simbólico, termina la petición con 501, como todo lo demás que el intérprete
no ejecuta, y la respuesta nombra la ruta:

```text
rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
```

Una ruta dentro de la carpeta se resuelve como la resuelve el sistema: antes de cada `..` se
consulta la carpeta alcanzada hasta ese momento, así que `missing/../file` no se encuentra y
`file.txt/` no es una carpeta, como en un programa nativo. Un enlace simbólico dentro de la carpeta
se sigue, también uno cuyo destino todavía no existe, siempre que el destino esté dentro de la
carpeta. Un archivo que no es ni un archivo regular ni una carpeta, como una tubería con nombre, se
notifica con 501 cuando la página lo abre.

El servidor no entrega ningún archivo cuya ruta tenga una parte que empiece por un punto, así que
una página conserva sus datos en una carpeta como `.daten`, que un navegador no puede obtener.

### Archivos mientras la interfaz está activa

Mientras la interfaz para programas está activa, con `--api` o con `rusterpret mcp`, una página solo
se compila a partir de archivos que la propia interfaz puede leer: solo el archivo servido cuando el
servidor sirve un solo archivo, y en otro caso los archivos dentro de la carpeta cuyos nombres y
carpetas no empiezan por un punto. Esa regla de la 0.1.2 impide que un programa que escribe páginas
lea lo que la persona nunca le enseñó, como `.env` o `.git`. Una página en ejecución que lee archivos
podría haberla eludido, así que la misma regla rige ahora para `std::fs`: mientras la interfaz está
activa, una ruta con una parte que empieza por un punto termina la petición con 501:

```text
rusterpret: runtime error in `run`: the program reached the file ".env", which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot
```

Cuando el servidor sirve un solo archivo, la interfaz lee solo ese archivo, y mientras está activa
una página en ejecución también alcanza solo ese archivo, no los demás archivos de su carpeta.
`examples/ablage` conserva sus datos en `.daten` y guarda con `rusterpret serve`. Con la interfaz
activa responde a un formulario con ese 501. Una página que también deba guardar a través de la
interfaz conserva sus datos en una carpeta sin punto, que entonces el servidor también entrega a un
navegador. Sin la interfaz, una página alcanza todos los archivos dentro de la carpeta.

### El ejemplo: expedientes que siguen terminados

`examples/ablage/` tiene dos archivos. `vorgaenge.rs` enumera tres expedientes en `/vorgaenge`, cada
uno de los abiertos con un botón "Erledigt", y guarda un expediente en `pub fn post`. `speicher.rs`
conserva los números de los expedientes terminados en `.daten/erledigt.txt`, uno por línea. Guardar
un expediente:

1. `create_dir_all(".daten")` y después `File::lock` sobre `.daten/sperre`. Una segunda petición
   espera aquí hasta que la primera ha terminado.
2. Leer la lista. Si el expediente está en ella, parar: un formulario enviado dos veces no guarda
   nada una segunda vez.
3. Escribir la lista entera en un archivo nuevo `.daten/erledigt.txt.neu`, aplicarle `sync_all` y
   renombrarlo con `rename` sobre la lista. Después, `sync_all` de la carpeta, para que el renombrado
   esté en el disco.
4. Solo entonces devuelve `post` `303 See Other` con `Location: /vorgaenge?erledigt=A-101`. El
   servidor envía una respuesta cuando la función ha terminado, así que el navegador recibe la
   confirmación después de que el expediente se haya guardado.

Leer no necesita bloqueo. El renombrado sustituye la lista en un solo paso, así que un lector ve la
lista antigua o la nueva, nunca una parte. Si un paso falla, `post` responde 500 con el motivo, y la
lista que estaba guardada se queda como estaba, porque solo se sustituye por una nueva completa.

El bloqueo hace falta porque el servidor ejecuta cada petición en un hilo propio, cada uno con su
propio intérprete. Dos peticiones que guardan a la vez leerían ambas la lista antigua, y el segundo
renombrado eliminaría el expediente de la primera. Un bloqueo tomado con `flock` pertenece a un
archivo abierto, así que dos peticiones del mismo servidor se excluyen entre sí como lo harían dos
procesos.

### Una petición tras el cambio de un módulo

El contenido nuevo de una página se prepara una vez. Las peticiones que llegan durante la
preparación la esperan y comparten su resultado (`X-Rusterpret-Prepared: shared`). Si una petición
podía esperar a una preparación en curso lo decidía solo el texto de la página. Pero el resultado
depende también de los módulos y de los archivos incluidos de la página, y un resultado reutilizado
se comprueba contra ellos; uno compartido, no. La revisión de la 0.1.4 lo encontró: se detuvo el
análisis de una página `a.rs` con `mod shared;`, se guardó `shared.rs` con `2` en lugar de `1`, y
una petición enviada después de guardar recibió `1`, versión 1, `shared`. Solo la petición siguiente
recibió `2`. La 0.1.4 y la 0.1.5 tienen este fallo.

Cuando termina la preparación, una petición que esperaba comprueba ahora los archivos con los que se
construyó su resultado. Si uno de ellos cambió, la petición no toma el resultado y vuelve a pedir la
página: la primera de las peticiones que esperaban inicia una nueva preparación y las demás la
esperan. Una petición lo comprueba una sola vez, porque la preparación que espera entonces empezó
después de que llegara la petición, así que su resultado nunca es más antiguo que la petición. La
petición que inició la primera preparación sigue recibiendo su resultado, porque llegó antes de
guardar. Un fallo del proceso del compilador sigue llegando a todas las peticiones que esperan sin
una nueva preparación, porque un resultado así no registra archivos.

### El mensaje al llegar al límite de una preparación

El límite de una preparación, 30 segundos o `--analysis-limit`, abarca la espera a un proceso de
análisis libre y el análisis juntos, y como máximo funcionan cuatro análisis a la vez. Al llegar al
límite, el 503 decía que el análisis de la página había tardado más que el límite, también para una
página que había esperado 2.6 de 3 segundos a un proceso libre. También esto lo encontró la revisión
de la 0.1.4. El 503 nombra ahora ambas partes, por ejemplo
`p4.rs was not prepared within the limit of 3 s: 2624 ms went to waiting for a free analysis process and 381 ms to the analysis, which was stopped`.
Si el límite ya pasó cuando un proceso queda libre, la página no se analiza, el proceso vuelve a la
reserva en lugar de detenerse, y el 503 dice que ningún proceso de análisis quedó libre dentro del
límite. Ninguna prueba ha llegado todavía a ese último mensaje: en la prueba, un proceso quedó libre
antes del límite cada vez. El README decía en dos lugares que el límite es el tiempo de un análisis;
ahora nombra también la espera.

### Pruebas

78 pruebas, seis más que en la 0.1.5:

- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` sirve `examples/ablage/` y
  lo compila dentro del programa de pruebas. La propia prueba mantiene el bloqueo del almacén, envía
  `A-101` y `A-103` a la vez y espera hasta que `/proc/locks` muestra las dos peticiones del servidor
  esperando ese bloqueo. Ninguna tiene entonces respuesta, y no hay nada guardado. Cuando la prueba
  suelta el bloqueo, ambas reciben 303, y cada cliente encuentra su expediente en el archivo en el
  momento en que llega su respuesta. Después vienen la confirmación, el mismo formulario otra vez
  (303, y el archivo conserva dos líneas), el servidor matado y vuelto a iniciar en el mismo puerto
  con la misma carpeta, la lista sin parámetro (A-101 y A-103 terminados, A-102 abierto), la carpeta
  de los datos puesta en solo lectura y A-102 enviado (500 con `Permission denied (os error 13)` y
  sin `X-Rusterpret-Error`, la lista legible y el archivo sin cambios), y A-102 enviado de nuevo
  cuando la carpeta admite escritura, lo que lo guarda. Cada respuesta se compara con lo que
  devuelven las mismas funciones de forma nativa para una carpeta propia.
- `files_answer_like_native_rust` ejecuta `tests/programs/files.rs`, 22 casos con archivos, como
  programa nativo en una carpeta propia y como página, dos veces seguidas, y compara el texto:
  carpetas, lectura y escritura, archivos que faltan, `create_new`, añadir al final, renombrar,
  borrar, metadatos, bloqueos, posicionamiento y `set_len`, `sync_all` de un archivo y de una
  carpeta, 200,000 bytes, líneas con búfer, una carpeta leída como archivo, `try_clone`, escribir en
  un archivo abierto para lectura, UTF-8 no válido, `..` y una barra al final. Los resultados, los
  tipos de los errores, sus códigos y sus textos coinciden.
- `a_page_reaches_files_only_inside_its_folder` lee y escribe fuera de la carpeta a través de `..`,
  de una ruta absoluta, de un enlace simbólico y de un enlace a un archivo que falta, y espera cada
  vez 501 con la ruta y el archivo de fuera sin cambios. Dentro de la carpeta escribe con `..`, con
  una ruta absoluta y a través de un enlace a un archivo que falta, y espera 501 para una tubería con
  nombre. También comprueba que `fs::read_dir` se notifica como no admitido.
- `a_page_reaches_no_hidden_file_while_the_interface_is_on` inicia el servidor con `--api` y espera
  501 con el motivo para un formulario a `examples/ablage` y para leer `.env`, y que no se haya
  creado nada. Una página que conserva sus datos en `daten/` guarda un expediente a través de `run`
  de la API HTTP con un formulario, y el archivo y la lista lo muestran. Un servidor para un solo
  archivo con `--api` responde con 501 a una página que lee el archivo de al lado, y con su texto a
  una página que se lee a sí misma.
- `request_after_a_module_change_never_gets_the_older_module` detiene el análisis de `a.rs` en la
  compuerta, guarda `shared.rs`, envía tres peticiones y comprueba que las tres reciben `2` en la
  versión 2, una `fresh` y dos `shared`, y que la petición siguiente recibe `reused`. Con el código
  de la 0.1.4 falla.
- `a_saved_waker_resumes_a_pending_future_like_native_rust`: un future responde a su primer `poll`
  con `Pending` y conserva el waker, y la página lo despierta una vez y vuelve a sondearlo. De forma
  nativa e interpretada, la página devuelve `first=Pending before=0 after=1 second=Ready(42)`.
- Cambiadas: `rust_outside_the_scope_is_reported` usaba la lectura de un archivo como ejemplo de una
  llamada no admitida. Ahora usa `fs::read_dir`.
  `waiting_for_an_analysis_process_counts_against_the_limit` detiene cuatro páginas en la compuerta
  antes de pedir la quinta, como hizo la revisión, y comprueba que el 503 de la quinta nombra al
  menos un segundo de espera o dice que ningún proceso quedó libre.
  `analysis_that_never_ends_is_stopped_at_the_limit` comprueba el mensaje nuevo.
  `a_form_is_posted_redirected_and_confirmed_like_native_rust` espera la frase nueva de
  `examples/formular`, que ya no dice que esta versión no guarda nada.
- El benchmark tiene tres líneas nuevas para el almacén. Un programa más antiguo, que no puede
  guardar, las omite.

### Medido

Las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, tras el mismo
arranque de la máquina que las cifras de la 0.1.1 a la 0.1.5, con tres ejecuciones de cada medición,
salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una ejecución por versión.
El benchmark, los primeros arranques y las fases `pause` y `pages` se ejecutaron por turnos contra
`rusterpret` 0.1.5 tal como se instala desde crates.io. Para las cuatro vías de la interfaz y para la
medición `endurance`, las cifras de la 0.1.5 son las de su propia sección, medidas el mismo día tres
horas antes. Los demás procesos usaron de 0.02 a 0.07 procesadores durante cada ejecución. Dos
comparaciones se midieron después con programas propios: el tiempo nativo de guardar, y `math.rs` y
el arranque uno junto a otro. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Guardar un expediente tarda de 66.4 a 67.1 ms, y de forma nativa, 67.1 ms.** El mismo
  `speicher.rs` compilado con `rustc -C opt-level=3` y llamado en una carpeta del mismo disco
  necesita lo mismo, porque los dos `sync_all` esperan a un disco duro que gira. Un formulario para
  un expediente que ya está guardado tarda de 0.47 a 0.50 ms, y la lista, de 0.40 a 0.43 ms.
- **Las páginas responden tan rápido como en la 0.1.5.** Una petición tras una edición tarda de 6.37
  a 6.61 ms frente a 6.43 a 6.54 ms para una página de 7 líneas y de 36.65 a 37.18 ms frente a 36.29
  a 36.84 ms para 196 líneas, las cuatro vías de la interfaz tardan lo mismo que antes o menos, y
  `fib(27)` y el límite de pasos, lo mismo que antes.
- **Tres de los once programas de prueba son más lentos en todas las ejecuciones:** `math.rs`, entre
  un 4.1 y un 7.1 por ciento, e `integers.rs`, entre un 1.1 y un 3.5 por ciento, con los mismos
  pasos, y `system.rs`, entre un 0.8 y un 3.2 por ciento. Ninguno de ellos abre un archivo.
  `math.rs` se midió de nuevo uno junto a otro: el mismo código fuente de la 0.1.5 compilado en un
  checkout ya era entre un 2.6 y un 4.0 por ciento más lento que la 0.1.5 instalada, y la 0.1.6 quedó
  entre un 1.5 y un 4.3 por ciento por encima de esa compilación. Un ensayo que sacó el código para
  los archivos de la función que atiende las llamadas de la biblioteca fue aún más lento y no se
  adoptó.
- **El arranque del proceso queda unos 0.46 ms más alto en el benchmark,** de 7.24 a 7.39 ms frente
  a 6.79 a 6.93 ms. Iniciados uno junto a otro, sin los pasos que el benchmark da antes de cada
  arranque, ambos tardan lo mismo, de 6.37 a 6.52 ms frente a 6.34 a 6.48 ms. La diferencia en el
  benchmark no está explicada.
- **La memoria es la misma** en `endurance`: el servidor ocupó de 45.2 a 46.0 MiB con cuatro
  clientes, y todos los procesos juntos llegaron a 593 MiB frente a 598 MiB. Con 24 páginas, el
  servidor es el mismo con una diferencia de como mucho 0.1 MiB. En el benchmark, el servidor ocupó
  de 1.7 a 1.9 MiB menos que el de la 0.1.5.
- **El programa es un 1.4 por ciento más grande:** 1,338,992 bytes en lugar de 1,321,072, compilado
  en 6.46 segundos en lugar de 6.37. El primer arranque prepara la biblioteca estándar en 14.44 a
  14.74 s, como antes.

### Verificación de la 0.1.6

- 78 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 77 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Pruebas nuevas y cambiadas respecto a la 0.1.5: las seis nuevas y las cuatro cambiadas enumeradas
  más arriba. Tres de las nuevas comparan con Rust nativo: lo que guarda `examples/ablage`, con las
  mismas funciones llamadas dentro del proceso de pruebas; los 22 casos de `files.rs`, con un
  programa nativo propio; y el waker, con la misma función llamada de forma nativa.
- `uv run --no-project testctl.py full` pasó sobre una copia aislada del commit `00af3ca`, cuyo código
  es el código publicado, con `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa
  y del paquete de fuzzing, las 78 pruebas, la comprobación con el cliente oficial de TypeScript para
  MCP (33 comprobaciones por cada transporte), la ejecución aleatoria en profundidad con la semilla
  nueva 1796070099 y 20,000 rondas, tres minutos de fuzzing para cada uno de los cuatro objetivos
  (sin encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior:
  nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún
  `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación configurada, y la ejecución
  lo dice.
- Una comprobación independiente hecha por una segunda sesión, el agente «Rusterpret Debugger», por
  HTTP real con una compilación propia: en `c1418e0` pasaron los seis criterios de la aceptación y
  tres más. Tras las correcciones comprobó `f095aaf`, cuyo código es el código publicado: dos
  formularios a la vez retenidos en el bloqueo, con dos peticiones en espera en `/proc/locks`, ambos
  confirmados solo una vez guardados, un formulario repetido, el servidor matado y vuelto a iniciar,
  la lista sin parámetro, una escritura fallida, los límites de la carpeta, los archivos ocultos y el
  único archivo servido mientras la interfaz está activa, y que no quedara ningún descriptor de
  archivo ni ningún bloqueo tras las peticiones. Todo pasó.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica, como se describe más
  arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo, entre ellos
  `examples/ablage` con `curl`: guardado, detenido con Ctrl+C, iniciado de nuevo, una carpeta de solo
  lectura y la misma carpeta con `--api`. Una línea no se repitió: abrir una página en un navegador.
  El navegador de esa máquina no puede abrir direcciones locales, así que los formularios los
  enviaron `curl` y las pruebas, que envían lo que envía un navegador, pero no un navegador.
- No se ejecutó: nada en macOS, nada en Windows, ningún navegador real, ningún producto de asistente
  conectado al servidor MCP, las fases `written` y `long` de `measure.py`, una medición de varias
  horas, más de cuatro clientes a la vez, ni un almacén en un disco sin partes móviles o en un sistema
  de archivos en red.

### Publicación de la 0.1.6

Publicado el 2026-11-30: el commit `e4a8895` con la etiqueta `v0.1.6` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.6 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.6 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 8.2 segundos y la compilación 7.2 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 14.7 segundos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/` desde un clon nuevo: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,343,264 bytes, 4,272 más que la compilación en el checkout. El crate empaquetado, compilado desde una carpeta del checkout, tiene el tamaño de la compilación en el checkout, así que la diferencia viene de compilar en la carpeta de cargo para los crates descargados; en la 0.1.5 era de 120 bytes. Esto no se investigó más.
- Guardar con el comando instalado: sobre una copia de `examples/ablage/`, respondió al formulario para A-101 con `303 See Other` y `Location: /vorgaenge?erledigt=A-101`, escribió `A-101` en `.daten/erledigt.txt` y mostró A-101 como terminado después de detenerlo con SIGINT e iniciarlo de nuevo. Con `.daten` en solo lectura, el formulario para A-102 se respondió con 500 y `Permission denied (os error 13)`, y la lista y el archivo se quedaron como estaban. Iniciado con `--api`, el mismo formulario se respondió con 501 y el motivo, y no se escribió nada.
- La interfaz del comando instalado: iniciado como `rusterpret mcp` sobre una copia de `examples/site`, respondió al cliente oficial de MCP para TypeScript con once herramientas, tres prompts y los archivos de la carpeta, y `run` devolvió `42` para `/double` con `x=21`. Iniciado con `--port`, la herramienta `about` nombró la dirección, y `curl` recibió `42` allí mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.5, lo reemplazó por la 0.1.6 en 7.4 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.6 segundos, y sirvió `hello.rs` con `42`. La carpeta de la 0.1.5 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.6. 28 segundos en total, 7.1 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio, en `e4a8895` con la etiqueta `v0.1.6`, pasó `cargo test` con 78 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no se ejecutó: para la 0.1.7 está previsto un runner en un Mac.

### Todavía no admitido en la 0.1.6

Todo lo que figura para la 0.1.5 sigue valiendo, salvo que ahora una página puede conservar datos.
Para los archivos:

- **Todavía sin atender,** y notificado con 501 y el nombre de la función: listar una carpeta
  (`fs::read_dir`), `fs::copy`, `fs::canonicalize`, el directorio actual, cambiar permisos, crear
  enlaces y la entrada estándar.
- **Nada fuera de la carpeta,** tampoco a través de un enlace y tampoco para examinar con
  `fs::symlink_metadata` un enlace que lleva fuera.
- **Solo Linux.** En macOS la biblioteca estándar llama a otras funciones para los archivos
  (`open`, `fstat`, `lseek`), y la 0.1.6 solo atiende las que llama en Linux.
- **Un bloqueo no tiene límite de tiempo.** Una petición espera un bloqueo mientras otra lo tenga, y
  la espera no cuenta pasos, así que el límite de pasos no la termina. Una página que toma dos veces
  el mismo bloqueo espera para siempre, como hace un programa nativo, y se queda con su hilo del
  servidor. Lo mismo vale para un bloqueo que tiene otro programa de la máquina.
- **Los datos son archivos de la carpeta.** El servidor ni hace copias de seguridad de ellos ni
  cambia su formato cuando cambia la página.

### Errores cometidos en la 0.1.6 y lo que enseñaron

- **Un rechazo que parecía una respuesta.** La primera versión respondía a una ruta fuera de la
  carpeta con "permission denied". Un programa puede tratar ese error, y Rust nativo da otro: la
  página de la revisión que lee `/definitely/not/here` recibe `NotFound` de forma nativa. Se
  encontró al volver a ejecutar las páginas de la revisión que usan archivos, antes de que nada se
  incluyera en un commit como terminado. Una ruta así termina ahora la petición con 501. Regla: donde
  Rusterpret hace deliberadamente menos que Rust nativo, la petición termina con el motivo, y nunca
  responde con un valor que Rust nativo no daría.
- **Una promesa del README se leyó después de escribir el código.** Los archivos para las páginas se
  escribieron, se probaron y se incluyeron una vez en un commit antes de volver a leer la sección del
  README sobre lo que puede leer una página mientras la interfaz está activa. Prometía que un
  programa que escribe páginas a través de la interfaz no puede leer archivos que empiezan por un
  punto, y las nuevas llamadas rompían esa promesa durante el tiempo en que se ejecuta una página. Se
  encontró al poner al día el README, antes de medir o publicar la versión. Un traductor encontró un
  segundo caso al comprobar esa frase: con un solo archivo servido, la interfaz lee solo ese
  archivo, pero una página en ejecución alcanzaba todos los archivos sin punto de la carpeta del
  archivo, que para un archivo en el directorio personal es el directorio personal. Se corrigió
  antes de publicar la versión, y la medición se inició de nuevo. Regla: una nueva capacidad de una
  página en ejecución se comprueba contra cada frase de los documentos sobre lo que una página puede
  alcanzar, antes de su primer commit.
- **Una ruta resuelta por su texto.** Esa misma primera versión resolvía `..` quitando la parte
  anterior, así que `missing/../file` se escribía donde Rust nativo no encuentra nada, y se
  descartaba una barra al final. Se encontró al anotar los motivos para este registro de cambios, y
  una revisión de esa versión hecha por una segunda sesión encontró un tercer caso: un enlace a un
  archivo que falta fuera de la carpeta se respondía con `NotFound` en lugar de notificarse. Regla:
  lo que el sistema decide sobre una ruta se le pregunta al sistema, paso a paso, y cada una de esas
  reglas recibe un caso en la comparación con Rust nativo.
- **Una pregunta con dos respuestas.** Si un resultado preparado sigue sirviendo a una petición se
  decidía en dos lugares: para un resultado reutilizado, por el texto de la página y los archivos
  con los que se construyó; para uno compartido, solo por el texto. El segundo lugar se escribió
  después y adoptó solo la mitad del primero. Regla: donde una caché decide en más de un lugar si un
  contenido es el mismo, todos los lugares usan la misma comprobación, y una prueba cambia un
  archivo del que depende la página mientras hay una preparación en curso.
- **Una prueba perdió una línea del registro.** La primera versión de la prueba del módulo esperaba
  tres líneas del registro de un tipo y después dos de otro. La ayuda que lee el registro descarta
  toda línea que no coincide. En la primera ejecución de toda la batería, una línea del segundo tipo
  llegó entre dos del primero y se descartó, y la prueba falló. Ahora espera solo las dos líneas que
  necesita. Regla: una prueba espera líneas del registro de varios hilos en una sola búsqueda, nunca
  en dos rondas con una ayuda que descarta lo que salta.

## 0.1.5 (2026-11-30)

La 0.1.5 permite que una página responda a un formulario HTML. Un desarrollador escribe una página
`.rs` con un botón, el navegador envía el formulario con `POST` a la misma dirección, la página
responde con su propio estado y una cabecera `Location`, y el navegador la sigue hasta una
confirmación. Cambiar la página y recargar muestra el código nuevo en el servidor en marcha, como en
cualquier otra página. Las páginas que solo tienen `pub fn run` responden como antes. La interfaz
para programas también envía un formulario: `run` y `evaluate` aceptan `form`, y `describe` informa
del formulario de una página. La 0.1.5 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en Windows.

### Una página responde a un formulario

La interfaz se derivó de la página que escribiría un desarrollador, `examples/formular/vorgang.rs`.
Esa página muestra un expediente con un botón "Erledigt" cuando se le pide con `GET`, toma del
formulario el número del expediente, responde `303 See Other` con
`Location: /vorgang?erledigt=A-101` y muestra una confirmación en esa dirección. Necesitaba tres
cosas, y la 0.1.5 añade exactamente esas:

- **`pub fn post`.** Junto a `run`, una página puede declarar `pub fn post`, que responde a un
  `POST` a su dirección. Sus parámetros se leen del formulario por su nombre, con los mismos tipos y
  las mismas reglas que los parámetros de `run`, que se leen de la dirección. La función que se
  ejecuta le indica a la página el método, así que la página lo conoce sin necesitar un parámetro
  para ello. Una `fn post` privada sigue siendo una función normal de la página.
- **`Option<&str>` como parámetro.** La página muestra el formulario sin `erledigt` y la
  confirmación con él, en la misma dirección. Un parámetro de este tipo es `None` cuando falta el
  valor, en lugar de responderse con 400.
- **Una respuesta de página.** Una función puede devolver un struct con los campos `status: u16`,
  `location: Option<String>` y `body: String`, en cualquier orden y con cualquier nombre. El
  servidor envía el estado, una cabecera `Location` cuando la hay, y el cuerpo como HTML. Son tipos
  de la biblioteca estándar, así que el mismo archivo sigue compilando de forma nativa y las pruebas
  lo comparan con Rust nativo.

La traducción lee del compilador la disposición en memoria de estos tipos: dónde están los campos
del struct y cómo se escribe `None` en un `Option<&str>` y en un `Option<String>`. No se supone nada
sobre la disposición. Un struct con otros campos u otros tipos, o una disposición que el servidor no
puede leer de este modo, se rechaza cuando se prepara la página, con la regla en el mensaje.

### Un formulario solo desde su propia dirección

Un formulario cambia cosas, y a partir de la próxima versión, datos. Por eso el servidor solo acepta
un formulario cuando `Host` nombra su propia dirección, `127.0.0.1:<port>` o `localhost:<port>`,
cuando una cabecera `Origin`, si el navegador la envía, nombra la misma, y cuando `Sec-Fetch-Site`
no es `cross-site` ni `same-site`. Si no, responde 403. Así, otro sitio web abierto en el mismo
navegador no puede enviar un formulario a una página, y tampoco puede hacerlo un nombre que el DNS de
un tercero resuelve a la máquina. La regla es la que usa la interfaz para programas desde la 0.1.2, y
ahora ambas usan el mismo código.

### Límites de un formulario

Antes de leer un cuerpo, el servidor comprobaba los límites que ya tenía: 4 MiB para la interfaz para
programas, 5 segundos para una conexión que se queda parada, 400 para un cuerpo que termina antes de
su `Content-Length`, 400 para `Transfer-Encoding`. Un formulario tiene límites más estrictos, porque
nadie tiene que demostrar quién es para enviar uno:

- **64 KiB.** Un `Content-Length` mayor se responde con 413 antes de leer un solo byte del cuerpo.
- **Solo `application/x-www-form-urlencoded`.** Los demás tipos, también `multipart/form-data`, se
  responden con 415. Un `POST` sin cuerpo y sin tipo es un formulario vacío.
- **La decodificación** es la misma que en la consulta de una dirección: `+` es un espacio, `%XX` un
  byte, y el resultado tiene que ser UTF-8. Un campo que aparece dos veces, un campo que no es UTF-8
  válido y un campo que falta se responden con 400 y el nombre del campo.
- **Se comprueba la respuesta de la página.** Su estado tiene que ser uno de los 17 que el servidor
  sabe nombrar, una cabecera `Location` tiene que ser una ruta en este servidor que empiece con una
  sola `/` y solo contenga caracteres ASCII visibles, y un estado de 300 a 399 necesita una. Una
  página que responde de otro modo recibe 500 con el motivo, como ante un error en tiempo de
  ejecución.

### Un formulario a través de MCP y de la API HTTP

Lo que una persona hace en el navegador, un programa lo hace a través de la interfaz. `run` acepta
`form`, un objeto de campos por nombre. Con él la página se pide con `POST`, responde `pub fn post`, y
el resultado lleva el estado y las cabeceras, entre ellas `Location`, como todo resultado de `run`.
`evaluate` acepta `form` para un texto fuente que no está en el disco, y `describe` informa de los
parámetros de `post` bajo `form`. Es igual en la API HTTP, en MCP sobre HTTP y en MCP sobre la
entrada estándar, y una prueba compara las tres vías.

- **La respuesta es la de la página.** La interfaz no sigue una redirección. Un programa lee
  `Location` y la pide con `get`.
- **Rigen los mismos límites.** Un formulario de más de 64 KiB se responde con 413, una página sin
  `pub fn post` y un archivo con 405, un campo que falta con 400. El origen del formulario no se
  comprueba una segunda vez: por HTTP, la interfaz ya ha comprobado la petición con su token y con
  su propia comprobación de `Host` y `Origin`, y por la entrada estándar la petición procede del
  programa que inició el servidor.
- **`arguments` y `form` se excluyen mutuamente,** porque `post` solo lee el formulario.

### Las páginas que ya existían

Una página con `pub fn run` y parámetros en la consulta responde como antes, y las pruebas que
comparan esas páginas con Rust nativo se ejecutan sin cambios. Tres respuestas cambiaron a propósito:

- **Un `POST` a una página** se respondía con 405 antes de mirar nada más. Ahora es un formulario.
  Enviado desde otro host se responde con 403, enviado sin el tipo de un formulario con 415, y
  enviado a una página sin `pub fn post` con 405 y `Allow: GET`, como antes.
- **Un método distinto de `GET` y `POST`** se responde con 405 y `Allow: GET, POST`.
- **Un `POST` a la interfaz para programas mientras está desactivada** se responde con 405, como
  antes, y su cuerpo no se lee.

### Pruebas

72 pruebas, dos más que la 0.1.4:

- `a_form_is_posted_redirected_and_confirmed_like_native_rust` sirve `examples/formular/` y compila
  `vorgang.rs` dentro del programa de pruebas. Compara el estado, la cabecera `Location`, el tipo y
  el cuerpo de `GET /vorgang`, del `POST`, de la confirmación a la que lleva la redirección y de una
  recarga de ella, de un expediente desconocido y de cuatro números erróneos con lo que devuelven las
  mismas funciones de forma nativa, y comprueba en el log que la recarga no envió ningún formulario.
  Además envía un número escrito con `%2D`, un formulario sin el número y un número dado dos veces,
  llama a `describe` y a `run` de la interfaz, envía el formulario por `run` de la interfaz y compara
  la respuesta con la que llega por HTTP, pide una página antigua con una consulta, y edita
  `vorgang.rs` mientras el servidor está en marcha.
- `form_values_and_bodies_have_defined_limits` hace lo mismo con `tests/programs/form.rs`, cuyo
  struct de respuesta tiene sus campos en otro orden: la decodificación de `+`, de `%XX` y de UTF-8,
  un `Option<&str>` que falta, un entero y un `bool` desde un formulario, 400 para cada clase de
  campo erróneo, 500 para un estado que el servidor no envía, para una cabecera `Location` que lleva
  a otro sitio y para una redirección sin ella. Envía formularios desde otro origen, desde el origen
  `null`, con `Sec-Fetch-Site: cross-site`, a otro host y sin `Host` (403 cada uno), de otros tres
  tipos (415), sin tipo (415), de 65,537 bytes (413), de exactamente 65,536 bytes (201), un cuerpo
  que termina antes de tiempo (400), uno que se queda parado (408) y uno por fragmentos (400), un
  formulario a una página sin `pub fn post`, a una página con una `fn post` privada, a un archivo y
  a ninguna página, y un `PUT`.
- `mcp_over_http_agrees_with_stdio_and_with_the_api` envía diez llamadas más por las tres vías y las
  compara: `describe` de una página con un formulario, un formulario que se responde con 303, uno con
  caracteres que hay que codificar, uno vacío, formularios a una página sin `pub fn post`, a un
  archivo y a ninguna página, `arguments` junto con `form`, un `form` que no es un objeto, y un
  formulario a una dirección de la propia interfaz. `mcp_results_fit_the_schemas_the_tools_announce`
  comprueba los resultados de `describe`, `run` y `evaluate` con un formulario contra sus esquemas y
  contra lo que devuelven las funciones de forma nativa. La comprobación con el cliente oficial de
  MCP para TypeScript escribe una página con `pub fn post`, le envía un formulario y espera 303 con
  la `Location`: 33 comprobaciones por cada transporte.
- `http_edges_are_answered` espera ahora 403 para un `POST` con un `Host` ajeno y 405 para uno con
  el `Host` correcto, `api_is_closed_without_its_switch_its_token_and_its_own_origin` 415 para un
  `POST` grande sin tipo a una página, que sigue sin leerse, y `rust_outside_the_scope_is_reported`
  el texto nuevo de la regla para un punto de entrada.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux con `measure.py`, tras el mismo
arranque de la máquina que las cifras de la 0.1.1 a la 0.1.4, con tres ejecuciones de cada medición,
salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`, con una ejecución por versión.
El benchmark, los primeros arranques y las fases `pause` y `pages` se ejecutaron por turnos contra
`rusterpret` 0.1.4 tal como se instala desde crates.io. Para las cuatro vías de la interfaz y para la
medición `endurance`, las cifras de la 0.1.4 son las de su propia sección, medidas el mismo día unas
cuatro horas antes. A las 17:00, una comprobación de otra sesión se ejecutó en la máquina durante cerca de
un minuto; `measure.py` repitió las dos ejecuciones que perturbó. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método. Ninguna de las páginas medidas tiene `pub fn post`:
las cifras muestran lo que los formularios cuestan a las páginas que ya existían.

- **Las páginas responden tan rápido como en la 0.1.4.** Una petición tras una edición tarda de 6.34
  a 6.54 ms frente a 6.33 a 6.55 ms para una página de 7 líneas y de 36.35 a 36.86 ms frente a 36.49
  a 36.69 ms para 196 líneas, y los once programas de prueba tardan lo mismo que antes.
- **Una ejecución del benchmark de la 0.1.5 fue más lenta en todo lo que solo calcula,** con 174.2
  millones de pasos por segundo frente a 182.0 a 184.3 millones en todas las demás ejecuciones de
  ambas versiones. Una comparación directa posterior, con ambos programas consultados por turnos, dio
  el mismo `fib(27)` para los dos, 34.51 y 34.52 ms frente a 34.62 y 34.40 ms. El intérprete no
  cambió.
- **Dos cifras de la interfaz quedan más altas, frente a las de la 0.1.4 medidas cuatro horas
  antes:** una llamada sin cambios a la página pequeña por las tres vías de la interfaz, de 0.002 a
  0.017 ms, y un cambio de la página grande tal como la pide un navegador, por la API HTTP y por MCP
  sobre HTTP, de 0.2 a 0.5 ms. El benchmark, que midió ambas versiones por turnos, no muestra
  ninguna diferencia para un cambio.
- **La memoria es la misma** para el servidor, de 45.1 a 45.5 MiB con cuatro clientes, y con 24
  páginas. Todos los procesos juntos con cuatro clientes llegaron a 598 MiB frente a 574 MiB, porque
  en una misma lectura había más procesos de análisis cerca de su tamaño máximo, 140 MiB en ambas
  versiones.
- **El programa es un 2 por ciento más grande:** 1,321,072 bytes en lugar de 1,291,024, compilado en
  6.4 segundos en lugar de 6.1. El primer arranque prepara la biblioteca estándar en 14.53 a 14.75 s,
  como antes.

### Verificación de la 0.1.5

- 72 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 71 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Pruebas nuevas y ampliadas respecto a la 0.1.4: las dos nuevas y las cinco ampliadas enumeradas más
  arriba. Las dos nuevas compilan las páginas de formulario dentro del programa de pruebas y comparan
  cada respuesta con lo que devuelven las mismas funciones de forma nativa.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada, con
  `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa y del paquete de fuzzing,
  las 72 pruebas, la comprobación con el cliente oficial de TypeScript (33 comprobaciones por cada
  transporte), la ejecución aleatoria en profundidad con una semilla nueva, tres minutos de fuzzing
  para cada uno de los cuatro objetivos (sin encontrar nada dentro de ese presupuesto) y
  `cargo package`. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom, porque el script no
  encontró ningún `unsafe`, ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay
  ninguna planificación configurada, y la ejecución lo dice.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica, como se describe más
  arriba.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo, entre ellos el formulario de
  `examples/formular/` con `curl` y por la API HTTP. Una línea no se repitió: abrir una página en un
  navegador. El navegador de esa máquina no puede abrir direcciones locales, así que el formulario lo
  enviaron `curl` y las pruebas, que envían lo que envía un navegador, pero no un navegador.
- No se ejecutó: nada en macOS, nada en Windows, ningún navegador real, ningún producto de asistente
  conectado al servidor MCP, las fases `written` y `long` de `measure.py`, una medición de varias
  horas, ni más de cuatro clientes a la vez.

### Publicación de la 0.1.5

Publicado el 2026-11-30: el commit `6e1049b` con la etiqueta `v0.1.5` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.5 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.5 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 9.2 segundos y la compilación 8.2 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 15.4 segundos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,321,192 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas.
- Los formularios del comando instalado: sobre una copia de `examples/formular/`, respondió a `/vorgang` con el formulario, al formulario con `303 See Other` y `Location: /vorgang?erledigt=A-101`, dos veces con la confirmación, a `id=B-7` y a un formulario sin el número con 400, y a un formulario desde `http://example.com` con 403. Un texto cambiado en `vorgang.rs` se mostró en la petición siguiente.
- La interfaz del comando instalado: iniciado como `rusterpret mcp` sobre una copia de `examples/site`, respondió al cliente oficial de MCP para TypeScript con once herramientas, tres prompts y los archivos de la carpeta, y `run` devolvió `42` para `/double` con `x=21`. Iniciado con `--port`, la herramienta `about` nombró la dirección, y `curl` recibió `42` allí mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.4, lo reemplazó por la 0.1.5 en 7.1 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.8 segundos. La carpeta de la 0.1.4 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.5. 29 segundos en total, 6.8 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 72 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.5

Todo lo que figura para la 0.1.4 sigue valiendo. Para los formularios:

- **No se guarda nada.** Una página no conserva nada entre dos peticiones, así que un formulario se
  procesa y su resultado desaparece tras la respuesta. El siguiente paso es un almacenamiento que
  sobreviva a una petición y a un reinicio del servidor.
- **Ni archivos ni `multipart/form-data`,** ni cookies ni más cabeceras que `Location`.
- **`Option` solo alrededor de `&str`.** Un entero o un `bool` opcional todavía no se admite.

### Errores cometidos en la 0.1.5 y lo que enseñaron

- **Un nombre nuevo chocaba con una página antigua.** La primera versión de `post` tomaba toda
  función con ese nombre en el nivel superior de una página como punto de entrada de un formulario.
  Una página anterior a la 0.1.5 con una función auxiliar `fn post`, una palabra tan corriente como
  en «el post de un blog», habría sido rechazada entonces al prepararse. Se encontró al leer el
  cambio una vez más frente a la regla de que las páginas que ya existían responden como antes, y
  antes de que nada se incluyera en un commit como terminado. Ahora solo `pub fn post` es un punto
  de entrada, y una prueba conserva una página con una `fn post` privada. Regla: un nombre que el
  servidor empieza a buscar se comprueba con las páginas que ya puedan usarlo, y una prueba conserva
  una de ellas.

## 0.1.4 (2026-11-30)

La 0.1.4 hace más rápida la primera petición tras una edición y responde más de lo que un proceso le
pregunta al sistema. El proceso de análisis envía al servidor las funciones de biblioteca traducidas
de una página una sola vez en lugar de con cada preparación, y una edición de la página más pequeña
se responde en 6.3 a 6.6 ms en lugar de 10.0 a 10.2 ms. `std::process::exit`, `std::process::id()`,
`is_terminal()` y los textos de los errores del sistema funcionan, y a una página que inicia un hilo
se le responde con un mensaje que nombra ese inicio. Un catálogo nuevo compara 22,400 llamadas con
Rust nativo, y un cuarto objetivo de fuzzing compara los valores de los parámetros con cómo los lee
Rust. Al escribirlo se descubrió que un parámetro sin signo aceptaba `-0`. La interfaz para
programas no ha cambiado. La 0.1.4 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en Windows.

### Las funciones de biblioteca conservadas se envían una sola vez

Un proceso de análisis conserva las funciones de biblioteca que ha traducido, para que la siguiente
preparación de una página no las traduzca de nuevo. Hasta la 0.1.3, cada página preparada seguía
llevándolas todas al servidor: el proceso de análisis las copiaba, las enviaba por la tubería y el
servidor las volvía a leer, 973 funciones en cada preparación de la página más pequeña. La medición
de la 0.1.3 dio unos 0.004 ms por cada una.

Ahora el proceso de análisis las envía la primera vez que se prepara una página, y después solo las
que ha añadido. El servidor conserva lo que tiene de cada página, y el intérprete encuentra una
función allí o entre las funciones de la preparación. Ambos lados llevan la cuenta: con cada
encargo, el servidor dice cuántas tiene para la página de las que le envió ese proceso de análisis,
y el proceso de análisis envía a partir de ahí solo cuando su propia cuenta es la misma. Si no, lo
envía todo, como antes. Eso ocurre cuando otro proceso de análisis prepara la página, cuando el
proceso de análisis ha olvidado la página (conserva 16) y cuando ha empezado de nuevo porque sus
funciones de biblioteca superaron su límite. Para que el primer caso siga siendo raro, el servidor
entrega una página al proceso de análisis que conserva sus funciones siempre que este esté libre, y
a otro solo cuando está ocupado. Una página con un asignador global propio no conserva nada y envía
sus funciones cada vez. La línea del log de una preparación dice cuántas se enviaron, por ejemplo
`ready, 973 library functions kept, 1 translated, 974 sent` la primera vez y
`ready, 974 library functions kept, 0 translated, 0 sent` tras una edición.

La medición confirma la causa encontrada para la 0.1.3: una edición de la página de 7 líneas tarda
de 6.33 a 6.57 ms en lugar de 10.04 a 10.17 ms, de 3.5 a 3.8 ms menos, y se esperaba que las 973
funciones conservadas costaran 3.9 ms. El intérprete, que ahora busca una función en dos listas, es
tan rápido como antes.

### Una página que termina el proceso

`std::process::exit` se respondía con 501, porque la biblioteca le pregunta a la biblioteca de C
dónde está la variable `errno` del hilo antes de terminar el proceso. Ahora el intérprete atiende
esa pregunta, y también el propio final del proceso: la biblioteca vacía la salida estándar, se
ejecutan los destructores de los valores locales del hilo, como los ejecuta la biblioteca de C en
`exit`, y la petición se responde con 500 y `the program ended the process with exit code 3`. Lo
que la página imprimió está en el log, como siempre. Una prueba compara cinco casos con el programa
nativo, entre ellos uno en el que un destructor de un valor local del hilo imprime después de
`exit`.

### Servicios del sistema

- **El lugar de `errno`.** Cada petición tiene uno, cuatro bytes en su heap que al principio valen
  cero. `io::Error::last_os_error()` funciona.
- **El texto de un error del sistema.** Mostrar un `io::Error` que contiene un número del sistema,
  como el que crea `io::Error::from_raw_os_error(2)`, le pide su texto a la biblioteca de C. El
  intérprete se lo pide a la biblioteca de C del servidor, a través de la biblioteca estándar del
  servidor, así que en la página se lee `No such file or directory (os error 2)`, igual que en un
  programa nativo en la misma máquina. El texto no está escrito dentro del intérprete.
- **`strlen`**, a la que la biblioteca llama para leer un texto así.
- **`std::process::id()`** responde con el número de proceso del servidor. La página se ejecuta en
  ese proceso, y un mensaje de pánico ya lo nombra como número del hilo. Un programa nativo responde
  con el suyo.
- **`is_terminal()`** responde `false` para la entrada estándar, la salida estándar y la salida de
  error estándar. Lo que una página imprime va al log del servidor, no a una terminal.
- **Las funciones externas se encuentran también por el nombre con el que se enlazan.** La
  biblioteca declara el lugar de `errno` como `errno_location` y lo enlaza como `__errno_location`,
  y el texto de un error como `strerror_r`, enlazado como `__xpg_strerror_r`.

### El inicio de un hilo se nombra

Una página que inicia un hilo se respondía con 501 y el nombre `getenv`, porque la biblioteca lee la
variable `RUST_MIN_STACK` antes de iniciar el hilo. Ahora `std::thread::spawn`,
`thread::Builder::spawn` y `std::thread::scope` terminan con
`the program reached the start of a thread, which is not supported yet`.

### Un parámetro sin signo rechaza el signo menos

`?count=-0` para un parámetro `count: u8` se tomaba como cero. El propio Rust rechaza ese texto:
`"-0".parse::<u8>()` es un error, porque un tipo sin signo no admite más signo que `+`. Ahora la
respuesta es 400, como para `-1`. Se encontró mientras se escribía el oráculo del nuevo objetivo de
fuzzing.

### Un catálogo de llamadas

Lo que la aritmética recibió en la 0.1.0 lo tienen ahora las llamadas. `tests/programs/calls.rs`
contiene 20 clases de llamada, desde una llamada directa, pasando por punteros a función hechos a
partir de funciones y de closures, closures detrás de `impl Fn`, `&dyn Fn`, `&mut dyn FnMut`,
`Box<dyn FnOnce>` y `Rc<dyn Fn>`, métodos de un trait con despacho estático, a través de `&dyn`,
`Box<dyn>` y `Rc<dyn>`, sobre un tipo de tamaño cero, tras una conversión al segundo supertrait y
con `self: Box<Self>`, hasta una función con `#[track_caller]` y un puntero a función en un struct
y en un array. Cada una se llama con diez listas de argumentos: un valor; dos valores; un valor de
tamaño cero delante de dos valores; `()` entre dos valores; dos valores entre un `u128`, un `f32` y
un `char`; un array de 96 bytes entre dos valores; un `&str`, una referencia y un valor; un slice
entre dos valores; un `Box`, un valor y un valor de tamaño cero; y una tupla de dos valores con un
`i8`. Cada lista se llena con 28 tipos, desde `()` y todos los tamaños de entero, pasando por
flotantes, `char`, tuplas con relleno, structs, enums con datos, arrays, `&str`, `String`, `Vec`,
`Box`, `Rc<str>` y slices, hasta `Option` con un nicho y `Result`. Con cuatro valores para cada
uno, eso son 22,400 casos, y cada uno se compara con el mismo archivo compilado dentro del proceso
de pruebas. La ejecución habitual toma uno de cada 29, y la ejecución en profundidad todos, lo que
tarda 45 segundos. Los 22,400 coinciden. La 0.1.2 no puede ejecutar el archivo en absoluto, porque
rechaza `Rc<dyn Trait>` cuando se prepara la página. A la 0.1.3 publicada se le pidieron 120 casos
elegidos al azar, y respondió a todos como Rust nativo.

### Un cuarto objetivo de fuzzing

El objetivo `inputs` toma el valor de un parámetro de una consulta y compara cómo lo lee el
intérprete con cómo lo lee Rust: `str::parse` para los ocho tipos enteros de hasta 64 bits y para
`bool`, y el texto sin cambios. Comprueba además que aplicar la codificación porcentual a un valor
y volver a leerlo devuelve el valor. Los otros tres objetivos solo llegan a los valores de una
consulta a través de la línea de petición.

### Pruebas

70 pruebas, cinco más que la 0.1.3:

- `kept_library_functions_are_sent_once_per_page_and_analysis_process` prepara una página, la
  edita, prepara 16 páginas más para que el proceso de análisis olvide la primera, edita de nuevo
  la primera, y convierte la última en una página con un asignador global propio y después la deja
  como estaba. Lee en el log cuántas funciones de biblioteca envió cada preparación, y comprueba
  cada respuesta.
- `a_page_returns_to_the_analysis_process_that_keeps_its_functions` retiene el primer proceso de
  análisis en la compuerta mientras se prepara una segunda página, de modo que dos procesos de
  análisis conservan una página cada uno, y después edita las dos páginas por turnos seis veces.
  Ninguna edición debe enviar ninguna función de biblioteca.
- `the_process_number_is_the_server_and_no_output_is_a_terminal`.
- `a_page_that_ends_the_process_prints_what_the_native_program_prints` compila
  `tests/programs/exit.rs` de forma nativa, lo ejecuta para cinco valores y compara el código de
  salida y la salida con la respuesta y la salida de la página.
- `catalogue_of_calls_answers_like_native_rust` ejecuta el catálogo de más arriba.
- `library_functions_are_translated_once_per_analysis_process` comprueba también cuántas funciones
  envió cada preparación, `rust_outside_the_scope_is_reported` espera el mensaje nuevo para un hilo
  iniciado con `spawn` y con `scope`, y `parameters_are_taken_from_the_address_by_name` espera 400
  para `-0` como `u8` y acepta `+2`.
- En los archivos de la revisión, `pages/d03-io-errors.rs` coincide ahora con el programa nativo en
  las 19 entradas, `pages/d02-environment.rs` difiere en 4 en lugar de 5 y
  `pages/e02-output-more.rs` en 2 en lugar de 3. De los 170 archivos, 141 coinciden en todas las
  entradas.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, con
`measure.py`, tras el mismo arranque de la máquina que las cifras de la 0.1.1 a la 0.1.3, con tres
ejecuciones de cada medición, salvo la fase `pause`, con 15 arranques por línea, y la fase `pages`,
con una ejecución por versión. El benchmark, los primeros arranques y las fases `pause` y `pages` se
ejecutaron por turnos contra `rusterpret` 0.1.3 tal como se instala desde crates.io. Para las cuatro
vías de la interfaz y para la medición `endurance`, las cifras de la 0.1.3 son las de su propia
sección, medidas la noche anterior. Los demás procesos usaron de 0.02 a 0.03 procesadores durante
las ejecuciones. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una petición tras una edición tarda de 3.4 a 5.2 ms menos:** de 6.33 a 6.57 ms frente a 10.04 a
  10.17 ms para una página de 7 líneas, de 7.99 a 8.22 ms frente a 11.60 a 12.00 ms para 59 líneas,
  de 36.13 a 36.40 ms frente a 40.89 a 41.28 ms para un programa de 196 líneas, y de 25.09 a 25.21
  ms frente a 28.88 a 29.30 ms para la página con un módulo. Por la API HTTP y por MCP ocurre lo
  mismo.
- **Las preparaciones de la medición `endurance` tardan entre un 9 y un 14 por ciento menos:** 36.2
  ms frente a 40.8 a 41.5 ms con un cliente en una máquina en reposo, y de 102 a 104 ms frente a 114
  a 116 ms en una máquina ocupada.
- **El intérprete es tan rápido como en la 0.1.3.** `fib(27)` tarda de 34.21 a 34.97 ms frente a
  34.14 a 34.73 ms, y una petición sin cambios, la primera petición de un proceso recién iniciado y
  los once programas de prueba tardan lo mismo que antes.
- **El servidor ocupa menos memoria:** de 45 a 46 MiB con cuatro clientes frente a 51 a 57 MiB, y
  todos los procesos juntos de 517 a 574 MiB frente a 616 a 674 MiB. Con 24 páginas ocupa lo mismo
  que antes, unos 3 MiB por cada una, porque cada página sigue recibiendo la primera vez su propia
  copia de las funciones conservadas.
- **El programa es un 3 por ciento más grande:** 1,291,024 bytes en lugar de 1,254,856, compilado en
  6.1 segundos en lugar de 5.8. El primer arranque prepara la biblioteca estándar en 14.16 a 14.66 s,
  como antes.
- **Nada se ha vuelto claramente más lento.** La primera petición de un proceso recién
  iniciado quedó más alta en el benchmark, con 34.81 a 36.15 ms frente a 34.41 a 35.24 ms. Se midió
  de nuevo de forma directa, con 100 arranques de cada programa por turnos, tres veces, y las
  medianas coincidieron con una diferencia de 0.11 ms como mucho. El percentil 95 desde el arranque
  hasta que el puerto está abierto queda más alto, de 7.8 a 10.0 ms frente a 7.2 a 7.5 ms, mientras
  que las medianas se solapan, de 6.58 a 6.93 ms frente a 6.60 a 6.71 ms. El arranque del servidor
  no cambió en la 0.1.4, y esto no se investigó más. Una llamada sin cambios a la página grande
  tarda de 0.002 a 0.005 ms más por tres de las cuatro vías, frente a cifras de la 0.1.3 que se
  midieron la noche anterior.

### Verificación de la 0.1.4

- 70 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 69 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador.
- Pruebas nuevas respecto a la 0.1.3: las cinco enumeradas más arriba. Una de ellas compara con un
  programa nativo que la prueba compila con `rustc`, y otra con 22,400 casos de un archivo compilado
  dentro del programa de pruebas.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada, con
  `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa y del paquete de fuzzing,
  las 70 pruebas, la comprobación con el cliente oficial de TypeScript por ambos transportes, la
  ejecución aleatoria en profundidad con una semilla nueva (cada caso de los catálogos de aritmética y
  de llamadas, cada uno de los 70 archivos del compilador, cada uno de los 170 archivos de la revisión
  con sus 19 entradas, y 20,000 rondas tanto para las demás comparaciones como para las peticiones
  aleatorias, sin encontrar nada dentro de ese presupuesto), tres minutos de fuzzing para cada uno de
  los cuatro objetivos (sin encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una
  ejecución anterior: nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`,
  ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación
  configurada, y la ejecución lo dice.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica: el benchmark tres
  veces contra la 0.1.3 instalada y tres veces contra la 0.1.4, por turnos, la primera petición tras
  una pausa con 15 arranques por línea, el primer arranque tres veces por versión, tres ejecuciones
  de la fase `interface`, tres ejecuciones de la medición `endurance` y una ejecución de la fase
  `pages` por versión. Todas las cifras que los documentos citan para la 0.1.4 proceden de estas
  ejecuciones, salvo la comparación directa de la primera petición, que dice cómo se midió.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, ningún producto de asistente conectado al servidor
  MCP, las fases `written` y `long` de `measure.py`, una medición de varias horas, ni más de cuatro
  clientes a la vez.

### Publicación de la 0.1.4

Publicado el 2026-11-30: el commit `e604164` con la etiqueta `v0.1.4` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.4 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.4 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 7.4 segundos y la compilación 6.6 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 14.7 segundos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,291,176 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas.
- La interfaz del comando instalado: iniciado como `rusterpret mcp` sobre una copia de `examples/site`, respondió al cliente oficial de MCP para TypeScript con once herramientas, tres prompts y los archivos de la carpeta, y `run` devolvió `42` para `/double` con `x=21`. Iniciado con `--port`, la herramienta `about` nombró la dirección, y `curl` recibió `42` allí mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.3, lo reemplazó por la 0.1.4 en 6.7 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.4 segundos. La carpeta de la 0.1.3 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.4. 29 segundos en total, 6.7 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 70 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.4

Todo lo que figura para la 0.1.3 sigue valiendo, salvo `std::process::exit`, `std::process::id()`,
`is_terminal()`, el texto de un error del sistema e `io::Error::last_os_error()`.

### Errores cometidos en la 0.1.4 y lo que enseñaron

- **Un cambio por el que pasan todas las funciones externas se comprobó con el caso para el que se
  hizo.** Encontrar las funciones externas por el nombre con el que se enlazan hizo que
  `__errno_location` funcionara, y su prueba pasó. También hizo que todos los pánicos terminaran
  con 501, porque la función que notifica un pánico se enlaza con otro nombre. La siguiente prueba
  con un pánico lo mostró antes de que nada se incluyera en un commit como terminado. Ahora se
  prueba primero el nombre del enlace y después el nombre del ítem. Regla: a un cambio en un camino
  que toman todas las llamadas de una clase le sigue todo el conjunto de pruebas antes del
  siguiente paso, no la prueba del caso nuevo.
- **Un rango comparado con otras lecturas, y una frase sobre una vía aplicada a todas.** El primer
  borrador de las cifras medidas comparaba todos los procesos de la 0.1.4 tras 20,004 preparaciones
  con los de la 0.1.3 en todas las lecturas a partir de las 4,004, y daba la diferencia de la vía del
  navegador como la de todas las vías. Los traductores encontraron ambas cosas al comprobar las
  cifras con las tablas. Regla: un rango que se cita frente a otro procede de las mismas lecturas, y
  una frase sobre varias filas de una tabla se comprueba con cada fila.

## 0.1.3 (2026-11-30)

La 0.1.3 corrige el intérprete. Varios de sus errores devolvían resultados erróneos sin ningún
mensaje. Los dos peores: un closure que se usaba como puntero a función recibía sus argumentos
desplazados un lugar, y un objeto trait que se convertía a su segundo supertrait llamaba al método
equivocado. Ambos están en todas las versiones desde la 0.0.3, lo que se comprobó ejecutando la
0.0.3, la 0.1.0, la 0.1.1 y la 0.1.2. El primero se encontró por casualidad, mientras se corregía un
fallo menor de la lista del trabajo pendiente, y llevó a una revisión de cómo llama el intérprete a
las funciones y de cómo termina una petición. Esa revisión encontró más: mensajes de pánico que
nombraban la línea equivocada, llamadas normales a la biblioteca como
`collect::<Result<Vec<_>, _>>()` y `text.contains("fox")` que se respondían con 501, un asignador
global de la página al que nunca se llamaba, y valores en la pila que no estaban alineados. La
interfaz para programas no ha cambiado. La 0.1.3 se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en Windows.

### Un closure usado como puntero a función devolvía un resultado erróneo

```rust
pub fn run(x: i32) -> i32 {
    let first: fn(i32, i32) -> i32 = |a, b| a * 10 + b;
    let second: fn(i32) -> i32 = |a| a + 1;
    first(x, 3) * 1000 + second(x)
}
```

Rust nativo responde `53006` para `x=5` y `73008` para `x=7`. Rusterpret 0.1.2 respondía `30004` en
ambos casos, con el estado 200.

- **La causa.** El intérprete entregaba los argumentos de una llamada a la función llamada por
  posición. Un closure que no captura nada es un valor de tamaño cero, y la función que el compilador
  crea para él recibe ese valor como primer parámetro. Una llamada a través de un puntero a función
  no lo pasa. Así que el primer argumento iba a parar al lugar del valor vacío, cada uno de los demás
  un lugar demasiado pronto, y el último parámetro no se escribía nunca. La función leía ahí lo que
  una llamada anterior había dejado en la pila, o cero en una pila nueva.
- **La corrección.** Un valor de tamaño cero no ocupa ningún lugar en una llamada, ni del lado de
  quien llama ni del lado de la función llamada, como en la convención de llamada del propio Rust.
  Eso vale para todas las llamadas: directas, a través de un puntero, a través de un objeto trait, y
  con los argumentos de un closure que el compilador pasa como una tupla.
- **A quién afectaba.** A todo programa que convierte un closure en un puntero a función: una tabla
  de valores `fn` escritos como closures, un parámetro de callback de tipo `fn(...)` al que se le da
  un closure, y `thread_local!`, porque la biblioteca estándar guarda la función de acceso de cada
  valor local del hilo exactamente como un puntero así. Así se encontró: una página con dos valores
  locales del hilo terminaba con `invalid memory access at address 0x1`, y el `1` era el valor del
  primero, leído como puntero por el segundo.
- **Por qué ninguna prueba lo había visto.** Las pruebas de los punteros a función usaban ítems de
  función, `fn name`, y nunca un closure. El README decía de su tabla del lenguaje que cada fila está
  cubierta por una prueba que compara con Rust nativo. Eso era cierto de cada fila y no de cada forma
  que tiene una fila.

### Un objeto trait convertido a su segundo supertrait llamaba al método equivocado

```rust
trait Named {
    fn name(&self) -> String;
}

trait Measured {
    fn size(&self) -> i32;
}

trait Figure: Named + Measured {}

struct Disc(i32);

impl Named for Disc {
    fn name(&self) -> String {
        String::from("disc")
    }
}

impl Measured for Disc {
    fn size(&self) -> i32 {
        self.0
    }
}

impl Figure for Disc {}

pub fn run(x: i32) -> i32 {
    let figure: &dyn Figure = &Disc(x);
    let measured: &dyn Measured = figure;
    measured.size()
}
```

Rust nativo responde `x`. Rusterpret 0.1.2 respondía `4` para 5, 7 y 21, con el estado 200.

- **La causa.** Un objeto trait lleva un puntero a la tabla de sus métodos. La tabla de `Figure`
  empieza como la tabla de su primer supertrait, así que una conversión a `Named` puede conservar el
  puntero. Para cualquier otro supertrait, la tabla de `Figure` contiene un puntero a una tabla
  propia, y la conversión tiene que cargarlo. El intérprete conservaba el puntero antiguo en todos
  los casos, así que `size` se buscaba en el lugar donde la tabla de `Figure` tiene `name`.
- **La corrección.** La conversión le pregunta al compilador en qué lugar de la tabla está el puntero
  del supertrait y lo carga de ahí, como hace la generación de código del propio compilador. Se
  encontró leyendo ese código después del primer error, no por una página que fallara.
- **A quién afectaba.** A todo programa que convierte un objeto trait a un supertrait distinto del
  primero, con `&dyn`, `Box<dyn>` u otro puntero. La conversión forma parte de Rust estable desde la
  versión 1.86.

### `Box<dyn FnOnce>` se puede llamar

Un closure de la clase `FnOnce` dentro de un box terminaba con el estado 500 e
`invalid memory access`, tanto con un closure que captura algo como con uno que no. Llamarlo saca del
box un valor de tamaño desconocido, y el intérprete pasaba ese valor como si tuviera un tamaño. Ahora
un valor así se pasa como lo que es en Rust compilado: un puntero a él junto con su tabla de métodos.

### `Rc<dyn Trait>`, `Arc<dyn Trait>` y `Rc<[T]>`

Convertir un `Rc` o un `Arc` de un valor en uno de un objeto trait o de un slice se respondía
con 501. En la toolchain fijada, el puntero que llevan dentro es un pattern type, un puntero que
nunca es nulo, y la conversión no miraba a través de él. Ahora lo hace. `Box<dyn Trait>` y las
referencias no estaban afectados.

### Los mensajes de pánico nombraban la línea equivocada

```rust
            value
                .or(None)
                .unwrap()
```

En una llamada escrita como método, el intérprete tomaba como lugar de la llamada el lugar donde
empieza la expresión entera, y el compilador toma el lugar del nombre del método. En una sola línea
eso desplaza la columna. En una cadena de varias líneas nombra otra línea: con estas tres líneas como
líneas 27 a 29 de un archivo y `value` con el valor `None`, Rust nativo indica `29:18` y Rusterpret
0.1.2 indicaba `27:13`. Estaban afectados todos los `unwrap`, `expect`, `borrow_mut` y
`Location::caller()` que van detrás de una llamada a un método. Ahora el intérprete toma el lugar que
toma la generación de código del compilador.

Dos errores más con el lugar de quien llama:

- **Un método con `#[track_caller]` llamado a través de un objeto trait** terminaba con el estado 500
  e `invalid memory access`. Bastaba con indexar un `&dyn Index<usize, Output = u32>` fuera de sus
  límites, porque `Index::index` lleva ese atributo. Quien llamaba no pasaba su lugar en una llamada
  a través de una tabla de métodos.
- **`#[track_caller]` en el propio `run`** se respondía con `internal interpreter error`. Nada en el
  programa llama a `run`, así que ahora recibe el lugar de su propia definición, como lo recibe una
  función a la que se llama a través de un puntero.

### Los constructores de la biblioteca como funciones

`Some`, `Ok`, `Err`, `Wrapping`, `Reverse` y los demás constructores de tipos de la biblioteca, usados
como valor de función como en `.map(Some)`, se respondían con 501 y
«for which the compiler has no MIR». La biblioteca lo hace ella misma en código normal, así que
también se respondían con 501 `collect::<Result<Vec<_>, _>>()`, `collect::<Option<Vec<_>>>()`,
`.cycle().skip(n)` y `.chain(..).nth(n)`, los dos últimos solo cuando saltan lo bastante lejos. El
compilador guarda el cuerpo de un constructor en la forma que usa para la evaluación en tiempo de
compilación, y ahora el intérprete lo toma de ahí. Los constructores de los tipos propios de la
página ya funcionaban.

### La búsqueda en texto llegaba a instrucciones vectoriales

`text.contains("fox")` se respondía con 501 y el nombre `simd_splat` cuando el patrón tenía de 2 a
32 bytes y el texto al menos 15 bytes más que el patrón, e `is_ascii()` con 501 y `simd_or` a partir
de 64 bytes. En x86_64, la biblioteca busca en textos así con instrucciones vectoriales, también en
la forma en que la prepara Rusterpret. Ahora el intérprete lleva a cabo las operaciones vectoriales
que usa la biblioteca, un carril tras otro: las operaciones aritméticas y bit a bit, las
comparaciones, `simd_splat`, `simd_bitmask`, `simd_shuffle`, `simd_select`, `simd_cast`, las
reducciones con and, or y xor, la suma y la resta saturadas, y la lectura y la escritura de un
carril. Con ellas, `find`, `rfind`, `matches`, `split` y `replace` con un patrón de texto funcionan
en textos largos, y también 22 funciones de `std::arch::x86_64` para SSE2 a las que llama el
programa de prueba. Las operaciones vectoriales que van más allá de estas, por ejemplo sobre números
en coma flotante, se siguen respondiendo con 501.

### Nunca se llamaba a un asignador global de la página

Una página con `#[global_allocator]` se ejecutaba con el asignador del intérprete, y un asignador que
cuenta no contaba nada: Rust nativo responde `1` para un `Box::new`, Rusterpret 0.1.2 respondía `0`.
Ahora el intérprete llama al asignador de la página en cada reserva de memoria, y ese asignador puede
pasarle el trabajo a `std::alloc::System`. Una página así se prepara sin las funciones de biblioteca
conservadas, porque esas se tradujeron para el asignador del intérprete, así que su preparación tarda
más.

### Valores alineados a más de 16 bytes en la pila

Un valor local de un tipo con `#[repr(align(128))]` quedaba en una dirección que no era múltiplo de
128: Rust nativo responde `0` para el resto, Rusterpret 0.1.2 respondía `32` o `96`. En el heap y en
un `static` la dirección era correcta. Ahora una función con un valor así recibe su parte de la pila
en una dirección que encaja, hasta 4096 bytes. Por encima de eso, la página se responde con 501.

### Valores locales del hilo con destructor

Un `thread_local!` cuyo tipo tiene destructor, por ejemplo un `RefCell<Vec<T>>` o un
`RefCell<String>`, se respondía con 501 y el nombre `pthread_key_create`, cuando el error del puntero
a función no terminaba antes la página. La biblioteca estándar registra el destructor de un valor así
en la biblioteca de C, a través de `__cxa_thread_atexit_impl`, y donde falta esa función, con una
clave de la biblioteca de hilos, que es lo que nombraba el 501. Ahora el intérprete atiende él mismo
la primera llamada: guarda los destructores registrados y los ejecuta cuando termina la petición, el
último registrado primero, que es el orden de la biblioteca de C al final del hilo principal. Los
valores locales del hilo sin destructor ya funcionaban antes.

### Una petición empieza y termina como un proceso

Cada petición se ejecuta en una memoria propia, como un programa que se inicia para ella. Alrededor
de `run` faltaba lo que el runtime de la biblioteca estándar hace alrededor de `main`:

- **Antes de `run`** la biblioteca anota qué hilo es el hilo principal, la primera sentencia de
  `std::rt::init`. Ahora el intérprete llama a las dos funciones de esa sentencia,
  `thread::current_id` y `thread::main_thread::set`. Un mensaje de pánico empieza con
  `thread 'main'` como en un programa nativo, donde antes decía `thread '<unnamed>'`.
- **Después de `run`** la biblioteca ejecuta `std::rt::cleanup`, que escribe lo que queda en el búfer
  de la salida estándar. Ahora el intérprete la llama cuando `run` ha retornado y cuando un pánico ha
  salido de `run`, los dos casos en los que lo hace un programa nativo. Después ejecuta los
  destructores de los valores locales del hilo. **Lo que una página imprime sin un salto de línea al
  final ya no se pierde**, cosa que había encontrado la revisión de la 0.1.2.
- **El valor de un pánico que sale de `run` se destruye**, con su destructor, antes de la limpieza,
  como hace el runtime con un pánico que sale de `main`. Antes no se destruía nunca.
- **No después de un aborto**, como en un programa nativo, ni cuando el propio intérprete detiene una
  página, en un límite o ante algo que no puede ejecutar. Lo que había entonces en el búfer no se
  escribe.
- **`std::thread::current()` funciona** y nombra el hilo `main` con el `ThreadId` 1, como en un
  programa nativo. Se respondía con 501. La biblioteca reserva el handle de un hilo con el asignador
  del sistema y registra su limpieza con una clave de la biblioteca de hilos, y ambas cosas son
  llamadas a la biblioteca de C. Ahora el intérprete atiende él mismo `malloc`, `calloc`, `realloc`,
  `free` y `posix_memalign`, en su propio heap, con el tamaño de cada bloque guardado delante de él,
  y `pthread_key_create`, `pthread_setspecific` y `pthread_getspecific`. Así, `std::alloc::System`
  también se puede usar en una página. El destructor de una clave no se ejecuta nunca: un programa
  nativo tampoco lo ejecuta al final de su hilo principal, como muestra el programa de prueba.
- **El precio.** Cada petición ejecuta 439 pasos de la biblioteca alrededor de la página, 75 antes de
  ella y 364 después. `doubled.rs`, la página más pequeña del benchmark, tiene 447 pasos donde tenía
  8 pasos. Lo que eso cuesta en tiempo está en «Medido». Las funciones que se ejecutan alrededor de
  una página son privadas de la biblioteca y se encuentran por su ruta. Un proceso de análisis las
  busca una vez y las guarda con las funciones de biblioteca traducidas.

### Correcciones menores

- **Un pánico capturado ya no retiene memoria.** Para la respuesta a un pánico que sale de la página,
  el intérprete escribe el mensaje de cada pánico en un texto propio, y nunca liberaba ese texto,
  que ocupa unas dos veces la longitud del mensaje. Tras 20 pánicos capturados con un mensaje de
  10,000 bytes seguían reservados 402,040 bytes, y una página que capturaba 5,000 de ellos terminaba
  en el límite del heap, donde Rust nativo retorna. Ahora el texto se libera en cuanto el intérprete
  lo ha leído.
- **`std::env::args()` y `std::env::vars()` se responden con 501.** No devolvían nada, como si la
  página fuera un proceso sin argumentos y sin entorno, donde un programa nativo tiene al menos su
  propio nombre. Preguntar por una sola variable con `std::env::var` ya se respondía antes con 501,
  y ahora las tres se comportan igual.
- **`Backtrace::capture()` devuelve un backtrace con el estado `Disabled`**, como hace un programa
  nativo cuando no están definidas ni `RUST_LIB_BACKTRACE` ni `RUST_BACKTRACE`. Se respondía con 501,
  porque la biblioteca pregunta por la primera de estas variables, y el intérprete solo respondía
  por la segunda. Ahora dice de ambas que no están definidas.
- **`fetch_max`, `fetch_min` y `fetch_nand` de los tipos atómicos**, `std::hint::spin_loop()` y
  `std::thread::yield_now()` funcionan. Se respondían con 501.

### Dos comprobaciones contra esta clase de error

El primer error se mantuvo oculto porque nada comparaba los dos lados de una llamada, y porque el
parámetro que nunca se escribía leía a menudo cero. Ahora hay dos cosas contra eso:

- **Se comprueba el número de argumentos.** Cuando se prepara una página, cada llamada directa que
  hay en ella se compara con la función a la que llama, y una llamada a través de un puntero se
  compara cuando ocurre. Una diferencia termina la preparación o la petición con
  `internal interpreter error` en lugar de seguir adelante. Con la forma antigua de pasar los
  argumentos puesta de nuevo a modo de ensayo, la página de más arriba respondió
  `a call through a pointer with the wrong number of arguments` en lugar de `30004`. Las funciones
  externas con un número variable de argumentos, de las que la biblioteca llama a una, son la
  excepción.
- **Las pruebas se ejecutan con memoria marcada.** Cuando la variable de entorno `RUSTERPRET_MARK`
  está definida, cada byte de la pila y del heap que el programa no ha escrito contiene `0xA5` en
  lugar de cero, así que un valor que se lee sin haberse escrito no resulta verosímil por casualidad.
  Las pruebas la definen para cada servidor que inician. Sin ella la memoria es cero, como antes, y
  una prueba comprueba ambas cosas.

### Pruebas

65 pruebas, nueve más que la 0.1.2:

- `closures_as_function_pointers_and_thread_locals_answer_like_native_rust` ejecuta
  `tests/programs/pointers.rs` para 128 valores fijos y 100 valores aleatorios con semilla de `x` y
  compara cada respuesta con el mismo archivo compilado de forma nativa: closures como punteros a
  función con ningún, uno, dos y tres argumentos de distintos tamaños, con una tupla, con argumentos
  de tamaño cero en todas las posiciones, punteros a función en un struct, en un array, en un static
  y como resultado de una función, un puntero a función y un ítem de función pasados donde se espera
  un closure, `Box<dyn Fn>`, `Box<dyn FnOnce>` con y sin valores capturados, una lista de closures en
  boxes llamados a través de un `Box<dyn FnMut>`, `&dyn Fn`, `Rc<dyn Fn>`, `Arc<dyn Fn>`,
  `Rc<dyn Trait>`, `Rc<[T]>`, un objeto trait convertido a su primer y a su segundo supertrait como
  referencia y como box, valores alineados a 64 y a 4096 bytes en la pila, en el heap y como
  argumentos, y cuatro valores locales del hilo, dos de ellos con destructor.
- `caller_locations_and_constructors_as_functions_answer_like_native_rust` hace lo mismo con
  `tests/programs/callers.rs`: la línea y la columna de `Location::caller()` detrás de llamadas a
  métodos en una sola línea y en una cadena de varias líneas, detrás de un puntero a función y detrás
  de objetos trait con y sin `#[track_caller]`, un índice fuera de los límites a través de
  `&dyn Index`, `#[track_caller]` en `run`, los constructores `Some`, `Ok`, `Wrapping`, `Reverse` y
  `ControlFlow::Break` como funciones, `collect` en `Result` y en `Option`, `cycle().skip(n)`,
  `chain(..).nth(n)`, y `fetch_max`, `fetch_min` y `fetch_nand`.
- `searches_in_text_and_vectors_of_the_processor_answer_like_native_rust` hace lo mismo con
  `tests/programs/text.rs`: diez patrones en un texto de 113 bytes y en tres veces ese texto con
  `contains`, `find`, `rfind`, `matches` y `split`, `is_ascii` sobre seis textos y slices a ambos
  lados de los 64 bytes, y 22 funciones de `std::arch::x86_64` sobre vectores de 16 bytes.
- `a_page_prints_what_the_native_program_prints_until_its_end` compila
  `tests/programs/printing.rs` como un programa nativo con un `main` que llama a `run`, lo inicia
  para cada uno de 21 casos con su salida estándar y su salida de error estándar en un mismo archivo,
  y compara el código de salida y ese archivo con el estado, la respuesta y la salida de la página.
  Entre los casos: salida sin salto de línea, después de una línea, más larga que el búfer, mezclada
  con la salida de error estándar, con un bloqueo que nunca se devuelve, a través de un `BufWriter`,
  vaciada por la página, alrededor de un pánico capturado, desde un destructor, antes de un pánico
  que sale de la página con y sin mensaje, desde los destructores de valores locales del hilo en
  ambos órdenes de registro y después de un pánico, un `unwrap` al final de una cadena de tres
  líneas, un pánico dentro de una función genérica de la biblioteca, y un pánico cuyo valor tiene
  destructor. La comparación deja fuera dos cosas que difieren por naturaleza: el número entre
  paréntesis que sigue al nombre del hilo en un mensaje de pánico, y la línea
  `note: run with RUST_BACKTRACE=1`, que el intérprete no imprime.
- `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` compara
  `tests/programs/process.rs` con el programa nativo del mismo modo, en 7 casos: el nombre y el
  `ThreadId` del hilo actual, dos claves de la biblioteca de hilos con un destructor que no debe
  ejecutarse, bloques de seis tamaños y alineaciones de `std::alloc::System`, reservados, puestos a
  cero, ampliados, reducidos y devueltos, y un pánico después de que se creara el handle del hilo.
- `a_global_allocator_of_the_page_is_called_like_in_the_native_program` compara
  `tests/programs/allocator.rs` con el programa nativo en 8 casos: cuántas veces se le pide al
  asignador de la página reservar, reservar memoria puesta a cero, cambiar un tamaño y liberar, y
  para cuántos bytes, mientras se crean y se destruyen un `Box`, un `Vec` que crece, un búfer puesto
  a cero, textos, una lista de textos y un `Rc`, y cuántos bloques quedan tras 20 pánicos capturados.
- La prueba de lo que no se admite, `rust_outside_the_scope_is_reported`,
  espera ahora también 501 para `std::env::args()` y para `std::env::vars()`, y el estado `Disabled`
  de `Backtrace::capture()`.
- `memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise` lee memoria recién reservada, con
  y sin `RUSTERPRET_MARK`.
- `a_value_aligned_beyond_a_page_on_the_stack_is_reported` espera 501 para un valor local alineado a
  8192 bytes.
- `pages_of_the_review_answer_like_native_rust_where_they_did` ejecuta los 170 archivos de la
  revisión descrita más abajo, que están en `tests/review/`. Compila cada uno como un programa
  nativo, lo ejecuta a él y a la página con 19 entradas, y compara cómo terminan ambos, qué devuelven
  y qué imprimen. Para 140 archivos tienen que coincidir todas las entradas. Para los otros 30, la
  prueba guarda cuántas entradas difieren, y falla cuando ese número cambia en cualquiera de los dos
  sentidos. La ejecución habitual toma uno de cada diecisiete archivos, y la ejecución en profundidad
  todos, lo que tarda 17 minutos.

### Una revisión independiente de las llamadas y del final de una petición

Tras las primeras correcciones, un revisor que no había escrito el intérprete atacó el programa
compilado, como antes de la 0.1.2, esta vez no por la interfaz sino por el lenguaje. El revisor tenía
una herramienta que compila una página como un programa nativo, lo ejecuta, ejecuta la misma página a
través del intérprete y compara cómo terminan ambos, qué devuelven y qué imprimen. En 94 páginas
sobre todas las formas de llamar a una función, sobre las formas de los argumentos y de los
resultados, sobre el orden de la evaluación y de los destructores, sobre los valores locales del hilo
y sobre el final de una petición, el revisor encontró once diferencias:

| Encontrado | Tipo | En la 0.1.3 |
| --- | --- | --- |
| el lugar de una llamada a un método en `Location::caller()` y en los mensajes de pánico | resultado erróneo | corregido |
| nunca se llama a un asignador global de la página | resultado erróneo | corregido |
| valores alineados a más de 16 bytes en la pila | resultado erróneo | corregido |
| un método con `#[track_caller]` a través de un objeto trait | estado 500 para Rust válido | corregido |
| `#[track_caller]` en `run` | estado 500 para Rust válido | corregido |
| el valor de un pánico que sale de la página no se destruye | salida que falta | corregido |
| la ruta de la biblioteca en un mensaje de pánico | otro texto | se queda, consulta más abajo |
| los constructores de la biblioteca como funciones | 501 | corregido |
| operaciones vectoriales dentro de la biblioteca | 501 | corregido para lo que la biblioteca usa con texto |
| el crate de una página se llama `rusterpret_source` en `type_name` y `module_path!` | otro texto | se queda, consulta más abajo |
| la salida de una página en una respuesta de la interfaz termina tras 1 MiB | por diseño | se queda, `printed_bytes` da la longitud completa |

Los dos errores que el desarrollador había encontrado antes de la revisión, el closure como puntero a
función y la conversión al segundo supertrait, se le contaron al revisor, con el encargo de probar a
fondo lo que los rodea. Ahí no se encontró nada más. Lo que la revisión alcanzó y el intérprete sigue
rechazando con 501 está en la lista de lo que no se admite.

En una segunda pasada, el revisor dejó las llamadas y escribió lo que contendría una página: 34
programas de 100 a 250 líneas, entre ellos una tabla de registros, un motor de plantillas, un lector
y un escritor de JSON, un conversor de Markdown, un calendario, dinero con redondeo, composición de
texto con Unicode, un índice de búsqueda y una pequeña expresión regular, cada uno con 12 entradas.
De estas comparaciones, 403 coincidieron con Rust nativo y 5 terminaron en el límite de pasos.
Después siguieron los métodos de la biblioteca, con entradas largas: la búsqueda en textos de hasta
1,000 bytes, la clasificación de cada carácter hasta `0x40000`, la familia de `sort` para hasta 1,500
elementos, las colecciones frente a un modelo, unos 70 iteradores en 12 posiciones cada uno, el
formateo y el análisis de enteros y de unos 4,000 números en coma flotante. De las páginas de la
primera pasada se ejecutaron de nuevo 78, con 1,705 comparaciones que coincidieron. Esta pasada
encontró:

| Encontrado | Tipo | En la 0.1.3 |
| --- | --- | --- |
| un pánico capturado retiene la memoria de su mensaje | estado 500 tras muchos pánicos | corregido |
| `std::env::args()` y `std::env::vars()` no devuelven nada | resultado erróneo | corregido a 501 |
| `Backtrace::capture()` | 501 | corregido |
| un `HashMap` con un hasher fijo se recorre en otro orden | otro resultado donde Rust no especifica ninguno | se queda, consulta más abajo |
| `Backtrace::force_capture()` tiene el estado `Unsupported` | otro resultado | se queda, consulta más abajo |
| un asignador global de la página ve más reservas de memoria para un pánico | otro resultado | se queda, consulta más abajo |
| el texto de un `TypeId` de un tipo de la biblioteca | otro texto | se queda, consulta más abajo |
| la ruta de la biblioteca en un mensaje de pánico tiene dos formas en un programa nativo | otro texto | se queda, consulta más abajo |

Las páginas de ambas pasadas y el programa más pequeño para cada diferencia están en el repositorio,
en `tests/review/`, y a partir de ahora las ejecuta una prueba. La herramienta del revisor y el
resultado de una ejecución están en `research/2026-11-29-review/`. Ejecutadas una vez más sobre el
código que se publica, con 19 entradas para cada uno de los 170 archivos, coinciden 2,931 de 3,230
comparaciones. `results.md`, en esa carpeta, enumera las 299 que no coinciden, con el motivo de cada
una: 69 se responden con 501, 85 muestran lo que sigue siendo distinto (la ruta de la biblioteca, el
nombre del crate, la tabla de un `HashMap`, un backtrace forzado, el texto de un `TypeId`), 76
cuentan las reservas de memoria de un pánico o de un `HashMap`, 41 devuelven o imprimen más de lo que
la interfaz entrega en una respuesta, 27 terminan en el límite de pasos, y una no se puede comparar.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, con
`measure.py`, por turnos contra `rusterpret` 0.1.2 tal como se instala desde crates.io, tres
ejecuciones por versión, tras el mismo arranque de la máquina que las cifras de la 0.1.1 y la 0.1.2.
Los demás procesos usaron de 0.02 a 0.05 procesadores durante las ejecuciones. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **El intérprete es tan rápido como en la 0.1.2.** `fib(27)` tarda de 33.19 a 33.83 ms frente a
  33.36 a 33.44 ms.
- **Una petición sin cambios tarda de 0.006 a 0.021 ms más,** tanto por la vía del navegador como por
  la API HTTP y por MCP: de 0.377 a 0.378 ms frente a 0.370 a 0.371 ms para una página pequeña por la
  API. Ese es el precio de los 439 pasos alrededor de cada página.
- **Una petición tras una edición tarda de 0.1 a 1.1 ms más:** de 9.98 a 10.07 ms frente a 9.68 a
  9.89 ms para una página de 7 líneas, y de 41.15 a 41.21 ms frente a 40.40 a 40.80 ms para un
  programa de 196 líneas. Se buscó y se encontró una causa: una página preparada lleva cada función
  de biblioteca conservada del proceso de análisis al servidor, y la 0.1.3 conserva 973 desde el
  principio donde la 0.1.2 conservaba 924. Una comparación directa dio unos 0.004 ms por cada función
  conservada, en ambas versiones, lo que supone 0.2 ms para las 49 de más. Eso explica las páginas
  pequeñas. Para las más grandes explica una parte, y el resto no se aisló. No se corrige en esta
  versión. Es el primer punto del trabajo pendiente.
- **La primera petición de un servidor recién iniciado tarda de 34.6 a 34.9 ms frente a 33.5 a
  34.3 ms,** por el mismo motivo.
- **Una petición que el límite de pasos detiene tarda de 520 a 525 ms frente a 512 a 516 ms.** La
  causa no se aisló.
- **La memoria es un poco mayor.** Con cuatro clientes, el servidor ocupa de 51 a 57 MiB frente a 45
  a 56 MiB, y todos los procesos juntos de 616 a 674 MiB frente a 574 a 653 MiB.
- **El programa es un 3 por ciento más grande:** 1,254,856 bytes en lugar de 1,213,016, compilado en
  5.8 segundos en lugar de 5.6. El primer arranque prepara la biblioteca estándar en 13.70 a 14.55 s,
  como antes.
- **Una primera serie** solo del benchmark se había ejecutado por la tarde, sobre un estado anterior.
  Mostró ambos costes, y después de ella el proceso de análisis se cambió para que busque las
  funciones de alrededor de una página una sola vez en lugar de en cada preparación. Eso no eliminó
  el segundo coste.

### Verificación de la 0.1.3

- 65 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 64 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador y rechaza un marcador de posición que se haya quedado en un documento.
- Pruebas nuevas respecto a la 0.1.2: las nueve enumeradas más arriba. Cuatro de ellas comparan con
  un programa nativo que la prueba compila con `rustc`, y tres con el mismo archivo compilado dentro
  del programa de pruebas.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada, con
  `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa y del paquete de fuzzing,
  las 65 pruebas, la comprobación con el cliente oficial de TypeScript (32 comprobaciones por cada
  transporte), la ejecución aleatoria en profundidad con una semilla nueva (cada caso del catálogo de
  aritmética, cada uno de los 70 archivos del compilador, cada uno de los 170 archivos de la revisión
  con sus 19 entradas, y 20,000 rondas tanto para las demás comparaciones como para las peticiones
  aleatorias, sin encontrar nada dentro de ese presupuesto), tres minutos de fuzzing para cada uno de
  los tres objetivos (sin encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una
  ejecución anterior: nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`,
  ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación
  configurada, y la ejecución lo dice.
- La revisión descrita más arriba: dos pasadas de un revisor que no había escrito el código, con el
  programa compilado y una herramienta que compara con Rust nativo. El programa no ha cambiado desde
  la compilación que el revisor ejecutó por última vez.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica: el benchmark tres
  veces contra la 0.1.2 instalada y tres veces contra la 0.1.3, por turnos, la primera petición tras
  una pausa con 15 arranques por línea, el primer arranque tres veces por versión, tres ejecuciones
  de la fase `interface` y tres ejecuciones de la medición `endurance`. Todas las cifras que los
  documentos citan para la 0.1.3 proceden de estas ejecuciones, salvo las cifras que presentan como
  las de la primera serie y las de la comparación directa de funciones de biblioteca conservadas.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, ningún producto de asistente conectado al servidor
  MCP, ningún cliente de la revisión `2026-07-28` escrito por otra persona, las fases `written`,
  `pages` y `long` de `measure.py`, una medición de varias horas, ni más de cuatro clientes a la vez.

### Publicación de la 0.1.3

Publicado el 2026-11-30: el commit `19c4e2f` con la etiqueta `v0.1.3` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.3 en crates.io. Todo se subió y se publicó desde la máquina con Linux. La versión estaba lista la noche del 2026-11-29, y su ejecución completa de pruebas pasó entonces. El lanzamiento esperó hasta el día siguiente porque el desarrollador no pudo trabajar entretanto, y la ejecución completa de pruebas se repitió sobre el commit publicado.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.3 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 8.6 segundos y la compilación 7.6 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 19.7 segundos, mientras en la máquina se ejecutaban otros trabajos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,254,872 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas.
- La interfaz del comando instalado: iniciado como `rusterpret mcp` sobre una copia de `examples/site`, respondió al cliente oficial de MCP para TypeScript con once herramientas, tres prompts y los archivos de la carpeta, y `run` devolvió `42` para `/double` con `x=21`. Iniciado con `--port`, la herramienta `about` nombró la dirección, y `curl` recibió `42` allí mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.2, lo reemplazó por la 0.1.3 en 6.6 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.8 segundos. La carpeta de la 0.1.2 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.3. 54 segundos en total, 6.5 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 65 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.3

Todo lo que figura para la 0.1.2 sigue valiendo, salvo la salida perdida sin salto de línea y, de las
operaciones vectoriales, las nombradas más arriba. Encontrado mientras se hacía esta versión, y no
corregido en ella:

- **`std::process::exit` se responde con 501.** La salida se vacía antes, como en un programa nativo,
  pero no está decidido qué debe responder la petición cuando una página termina el proceso.
- **Lo que había en el búfer de la salida estándar cuando el intérprete detuvo una página no se
  escribe.**
- **Un mensaje de pánico no tiene ninguna línea sobre `RUST_BACKTRACE`,** y el número entre
  paréntesis que sigue al nombre del hilo es el número de proceso del servidor.
- **El crate de una página se llama `rusterpret_source`.** `std::any::type_name` y `module_path!`
  muestran ese nombre, donde una compilación nativa muestra el nombre del archivo.
- **`Backtrace::force_capture()` devuelve un backtrace con el estado `Unsupported`**, donde un
  programa nativo captura uno.
- **Un `HashMap` con un hasher fijo se recorre en otro orden que en un programa nativo,** y ocupa
  otra cantidad de memoria. La biblioteca se prepara en la forma que tiene para Miri, y en esa forma
  la tabla de un `HashMap` se dispone sin instrucciones vectoriales. Rust no especifica el orden, y
  con el hasher por defecto difiere de una ejecución a otra de todos modos.
- **Un asignador global de la página ve más reservas de memoria para un pánico,** seis donde un
  programa nativo hace tres: el intérprete escribe el mensaje en un texto para su propia respuesta.
- **El número que aparece en el texto de un `TypeId`** de un tipo de la biblioteca, tal como lo
  muestra `{:?}`, es otro que en un programa nativo, porque la biblioteca se prepara en otra forma
  que la que se distribuye.
- **Un pánico dentro de la biblioteca nombra siempre el archivo en la carpeta de la toolchain.** Un
  programa nativo hace eso con el código de la biblioteca que se compila junto con el programa, que
  son las funciones genéricas y las inline, y nombra
  `/rustc/5f4effd579500175af844241eb179e756190f1e7/library/…` para el código que se compiló con la
  biblioteca. `Vec::swap_remove` con un índice demasiado grande es un caso de la segunda clase.
  Preparar la biblioteca con las rutas reescritas se probó y se retiró, porque le da la vuelta a la
  diferencia: entonces difieren las funciones genéricas.
- **Alcanzado por la revisión y respondido con 501:** `Condvar` y `Barrier`, que esperan en el
  sistema, `std::thread::available_parallelism()`, `std::process::id()`, la lectura de la entrada
  estándar, `is_terminal()`, el texto de un error del sistema (al mostrar un `io::Error` creado con
  `from_raw_os_error`, e `io::Error::last_os_error()`), los closures `async`, y las operaciones
  vectoriales distintas de las nombradas más arriba.
- **Alcanzado por la segunda pasada de la revisión y respondido con 501:** `std::thread::sleep` con
  una duración distinta de cero, `env::current_dir()`, `env::temp_dir()`, `env::set_var`,
  `env::current_exe()`, `thread::park_timeout`, `Path::exists()`, el nombre de un host en
  `to_socket_addrs`, y `Command`.
- **Un valor en la pila se puede alinear a 4096 bytes como máximo.**

### Errores cometidos en la 0.1.3 y lo que enseñaron

- **Una fila se probó en la forma que vino a la cabeza.** Los punteros a función se probaron con
  ítems de función, los closures en boxes con `Fn`, los punteros compartidos sin objetos trait, los
  valores locales del hilo sin destructor, las conversiones a un supertrait con un solo supertrait.
  Cada una de estas cosas tiene una segunda forma que el lenguaje trata de otra manera, y cada
  segunda forma estaba rota. Dos de ellas devolvían resultados erróneos. Regla: una característica se
  prueba en todas las formas que el lenguaje tiene para ella, tomadas de la referencia y no de
  memoria, como se hizo con la aritmética en la 0.1.0. Las llamadas son el siguiente catálogo.
- **Un 501 honesto puede ser aun así un agujero en medio de código normal.** `text.contains("fox")`
  y `collect::<Result<Vec<_>, _>>()` se rechazaban correctamente, con el nombre de lo que faltaba, y
  en ninguna versión los había pedido una prueba, porque los programas de prueba usaban textos cortos
  y nunca recogían en un `Result`. Regla: los programas de prueba no los escribe solo el
  desarrollador. Un revisor al que se le encarga escribir el Rust que contendría una página encuentra
  las llamadas que el desarrollador no hace.
- **El programa del revisor se reemplazó mientras el revisor trabajaba.** El desarrollador copió
  encima una compilación más nueva dos veces durante la segunda pasada sin decir nada, y cuatro
  hallazgos dejaron de reproducirse en mitad del trabajo del revisor. El revisor se fijó en la hora
  del archivo y lo ejecutó todo de nuevo. Regla: el programa que se revisa se reemplaza entre dos
  pasadas, o con un mensaje al revisor que nombra la hora.
- **Una traducción escrita a partir del aspecto del tipo.** La conversión de un objeto trait
  conservaba el puntero a la tabla porque ambos tipos son objetos trait. El código del propio
  compilador para la misma conversión es corto y dice cuándo eso es correcto. Regla: donde el
  intérprete hace lo que hace la generación de código del compilador, primero se lee ese código, en
  el commit fijado.
- **Una respuesta errónea que parecía correcta en una pila limpia.** El parámetro que nunca se
  escribía leía cero mientras nada hubiera usado antes la pila, y cero era a menudo el valor
  correcto. El error solo se mostraba cuando una llamada anterior había dejado allí otra cosa. Regla:
  las pruebas se ejecutan con memoria marcada en lugar de puesta a cero, para que leer lo que nadie
  escribió no pueda dar un valor verosímil.
- **La afirmación era mayor que la demostración.** El README decía que cada fila de su tabla está
  cubierta por una comparación con Rust nativo. Una fila con una sola forma probada no está cubierta.
  Ahora la frase dice qué se compara.

## 0.1.2 (2026-11-29)

La 0.1.2 da a Rusterpret una interfaz para programas: un servidor MCP y una API HTTP. Lo que una
persona hace a mano con Rusterpret, ahora también lo puede hacer un asistente o un script. El
intérprete y la parte del lenguaje que ejecuta son los de la 0.1.1. Se desarrolló y se probó en Linux
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en Windows.

### Once operaciones

| Operación | Lo que una persona hace a mano en su lugar |
| --- | --- |
| `about` | leer las primeras líneas que imprime el servidor |
| `pages` | mirar dentro de la carpeta |
| `describe` | abrir la página y leer el diagnóstico, o leer la firma de `run` |
| `run` | abrir la dirección de una página con valores en la consulta |
| `get` | abrir cualquier dirección |
| `evaluate` | guardar un archivo, abrirlo y volver a borrarlo |
| `read` | abrir un archivo en el editor |
| `write` | guardar un archivo en el editor, o copiar una imagen a la carpeta |
| `move` | renombrar o mover un archivo |
| `remove` | borrar un archivo o una carpeta vacía |
| `log` | leer la terminal en la que se ejecuta el servidor |

- **Una implementación, tres vías de entrada.** La API HTTP, MCP sobre la entrada estándar y MCP
  sobre HTTP llaman a la misma función para cada operación, y una página se ejecuta a través de la
  función que responde a la petición de un navegador. Una prueba hace las mismas llamadas por las
  tres vías y compara los resultados.
- **Una página que falla es un resultado.** `run`, `get` y `evaluate` devuelven el estado que recibe
  un navegador, con el diagnóstico o el mensaje del pánico en el cuerpo. Solo lo que la propia
  interfaz rechaza es un error, de uno de cinco tipos: `invalid`, `unauthorized`, `denied`, `missing`
  y `failed`.
- **`describe` dice qué recibe una página.** Prepara la página como lo haría una petición y devuelve
  los parámetros de `run` con sus tipos de Rust y un valor de ejemplo para cada uno, qué devuelve
  `run`, los archivos a partir de los que se construyó la página, y el diagnóstico del compilador
  cuando no compila.
- **`evaluate` ejecuta código fuente que no está en el disco.** Un proceso de análisis analiza el
  texto como una página, sus módulos se leen de la carpeta servida, y no se conserva nada de él.
- **`read` y `write` transportan cualquier archivo.** El texto viaja como texto. Un archivo que no es
  texto plano viaja en base64, y `encoding` dice cuál de los dos es.
- **`log` devuelve lo que muestra la terminal.** El servidor conserva ahora las últimas 2,000 líneas
  de su log, 512 KiB de texto como máximo, en un anillo que se reserva una sola vez cuando arranca el
  servidor. Quien pasa el número de la última línea que vio recibe solo lo que vino después. Una
  línea de más de 1,024 bytes se corta y termina con su longitud completa, así que una página que
  imprime mucho no puede llenar la memoria del servidor.
- **Los archivos se quedan dentro de la carpeta servida.** Se rechazan una ruta que sale de ella, un
  nombre que empieza por un punto y un enlace que lleva fuera. `move` no reemplaza nada, y `remove`
  acepta un archivo o una carpeta vacía, así que ninguna llamada destruye por sí sola más de un
  archivo. Cuando se sirve un archivo en lugar de una carpeta, solo se puede leer y escribir ese
  archivo.

### El servidor MCP

- **`rusterpret mcp <folder>`** habla MCP por la entrada estándar y la salida estándar, que es como
  un cliente inicia un servidor local. Nada escucha en un puerto. El log va a la salida de error
  estándar.
- **`rusterpret mcp <folder> --port <port>`** sirve además el sitio a un navegador, así que una
  persona ve las páginas que escribe un asistente. `about` devuelve la dirección.
- **Herramientas.** Las once operaciones, cada una con un esquema de entrada y un esquema de salida.
  Un resultado llega como `structuredContent` y como el mismo JSON en un bloque de texto. Una
  operación rechazada es un resultado con `isError` y sin `structuredContent`, porque el esquema de
  salida describe el resultado de una operación que tuvo éxito y un cliente comprueba contra él lo
  que recibe.
- **Recursos.** Cada archivo de la carpeta servida bajo su dirección `file://`, y una plantilla para
  un archivo por su ruta.
- **Prompts.** `new-page`, `fix-page` y `explain-page` guían a un asistente por las herramientas. Una
  prueba comprueba que existen todas las herramientas y todos los miembros de un resultado que nombra
  un prompt.
- **Dos generaciones del protocolo.** Una petición cuyo `_meta` nombra la revisión `2026-07-28` se
  responde sin negociación inicial, con `resultType`, indicaciones de caché y la identidad del
  servidor. Cualquier otra petición se responde como esperan las revisiones con `initialize`:
  `2025-11-25`, `2025-06-18`, `2025-03-26` y `2024-11-05`.
- **Sobre HTTP,** el mismo servidor responde en `/.rusterpret/mcp`, con una respuesta JSON por cada
  `POST` que pide una, y con el estado 202 sin cuerpo para los demás. Las cabeceras
  `MCP-Protocol-Version`, `Mcp-Method` y `Mcp-Name` de la revisión más reciente deben coincidir con el
  cuerpo.
- **No están:** las notificaciones, `subscriptions/listen` y `resources/subscribe`, el muestreo, la
  elicitación, el autocompletado y las tareas. Un cliente se entera de que un archivo cambió cuando
  vuelve a preguntar.

### La API HTTP

- **`--api` la activa.** Sin la opción, toda dirección bajo `/.rusterpret/` responde como antes: con
  404 para `GET` y con 405 para cualquier otro método.
- **Hace falta un token.** `RUSTERPRET_TOKEN` lo fija. Sin la variable, Rusterpret lee en cada
  arranque 16 bytes de la fuente de aleatoriedad del sistema y los imprime como token.
- **`GET` o `POST`.** Una operación que no cambia nada acepta una consulta o un objeto JSON. Una
  operación que cambia archivos solo acepta `POST`. `GET /.rusterpret/api` lista las operaciones con
  sus esquemas.
- **Las peticiones tienen ahora cuerpo.** El servidor lee un cuerpo de hasta 4 MiB para una dirección
  de la interfaz, y solo después de que la petición haya pasado las comprobaciones del token, del
  host y del origen. Sin `--api` no se lee ningún cuerpo, y una página sigue aceptando solo `GET`.
- **Lo que lleva una respuesta está acotado.** Un cuerpo y el texto que imprimió una página se cortan
  a los 1,048,576 bytes, `read` rechaza un archivo más largo, y `write` acepta tanto como devuelve
  `read`. El servidor conserva una línea de su log hasta 1,024 bytes.

### Quién puede acceder a la interfaz

El servidor solo escucha en `127.0.0.1`, como antes. Una página web abierta en un navegador de la
misma máquina puede enviar peticiones a esa dirección, así que la interfaz sobre HTTP solo responde a
una petición que lleva el token, va dirigida a `127.0.0.1` o a `localhost` con el puerto del servidor
y no nombra ningún otro origen. La comparación del token no se detiene en el primer byte que difiere.
MCP sobre la entrada estándar no necesita nada de esto: solo el proceso que inició Rusterpret tiene
acceso a su entrada.

### Una página no lee nada fuera de la carpeta mientras la interfaz está activa

El código fuente de Rust puede incorporar otros archivos y el entorno mientras se compila, con
`include_str!`, `include_bytes!`, `#[path]` y `option_env!`. Un programa que escribe páginas a través
de la interfaz habría podido leer con ello cualquier archivo del usuario, y las variables del entorno
del servidor, entre ellas el token. Mientras la interfaz está activa, con `--api` o con
`rusterpret mcp`:

- **El análisis solo lee lo que la interfaz puede leer:** archivos dentro de la carpeta servida cuyo
  nombre no empieza por un punto y, cuando se sirve un solo archivo, únicamente ese archivo.
  Cualquier otro archivo, también detrás de un enlace dentro de la carpeta, se rechaza con un motivo,
  y el compilador notifica que no pudo leerlo. Una ruta se lleva primero a su forma simple, así que
  `..` no sirve para preguntar si una carpeta existe en otro lugar. Los fuentes de la biblioteca
  estándar siguen siendo legibles, porque los diagnósticos los citan.
- **Los procesos de análisis arrancan con un entorno vacío.**
- **Sin la interfaz no cambia nada.** `rusterpret serve` sin `--api` compila las páginas como antes.
- **Prueba.** Una prueba pide un archivo fuera de la carpeta de seis maneras y un archivo oculto de
  cinco, a través de la API, a través de una página escrita por la API y a través de MCP, con una
  carpeta y con un solo archivo, y comprueba que el contenido no aparece nunca. Comprueba también que
  la misma página responde con el contenido cuando la interfaz está desactivada.

### JSON, escrito a mano

Rusterpret no tiene dependencias, así que lee y escribe JSON él mismo. El lector es estricto: rechaza
un nombre que aparece dos veces en un objeto, medio par sustituto, un número que JSON no permite y
más de 64 niveles anidados. Un número se conserva como el texto con el que se escribió y nunca se
convierte en un flotante, así que un valor para el parámetro de una página llega tal como lo escribió
quien llama.

### Pruebas

- **Diez pruebas nuevas,** 56 en total: las operaciones por la API, la interfaz cerrada (opción,
  token, `Host`, `Origin`, método, tipo de medio, un cuerpo que no se lee), mover y borrar, MCP sobre
  la entrada estándar en ambas generaciones, MCP sobre HTTP frente a la entrada estándar y a la API,
  cada resultado contra el esquema de salida que anuncia su herramienta, los prompts, `mcp` con un
  puerto, los archivos y las variables que una página pide cuando se compila, y la lista de páginas
  con enlaces en círculo, nombres que no responden en ninguna parte y páginas cuyo archivo ya no
  está.
- **Un segundo lector comprueba los resultados contra los esquemas.** La prueba tiene un lector de
  JSON y una comprobación de esquemas propios, así que no es el lector del programa quien juzga la
  salida del programa.
- **Dos objetivos de fuzzing más.** `json`: lo que lee el lector de JSON se escribe y se vuelve a
  leer con el mismo valor, y base64 y la codificación porcentual devuelven lo que se introdujo.
  `message`: mensajes MCP completos y peticiones completas a la interfaz HTTP se ejecutan contra un
  sitio en la carpeta temporal, y leer, escribir, mover y borrar se llevan a cabo de verdad. Después
  de cada entrada, los archivos de fuera del sitio y los archivos ocultos que hay en él deben ser los
  que eran, y cada respuesta debe ser una línea de JSON válido.
- **El cliente oficial.** `tests/reference/check.mjs` maneja el servidor con el SDK de TypeScript
  para MCP, versión 1.32.2, por ambos transportes: 32 comprobaciones en cada uno. Ese cliente
  comprueba cada resultado contra el esquema de salida de la herramienta con un validador propio. El
  SDK no forma parte del repositorio, así que `testctl.py` ejecuta esta área donde está instalado y
  la notifica como omitida en los demás lugares.

### Una revisión independiente antes de la publicación

Antes de publicar la 0.1.2, un segundo revisor que no había escrito el código lo leyó y atacó el
programa compilado: como una página web en el navegador, como un cliente sin el token y como un
cliente que lo tiene. Las comprobaciones de acceso resistieron. Se encontraron catorce puntos. Todos
están corregidos, y cada uno tiene una prueba:

| Encontrado | Corregido |
| --- | --- |
| A través de `evaluate`, `include_str!(".env")` devolvía un archivo oculto de la carpeta y, con un solo archivo servido, cualquier archivo de la carpeta que lo rodea | el análisis solo lee lo que devuelve `read` |
| `pages` y la lista de recursos no terminaban cuando los enlaces de la carpeta formaban un círculo | una carpeta que es un enlace se lista y no se entra en ella |
| El servidor conservaba para siempre el programa preparado de cada página, también el de las páginas que se habían borrado | un programa preparado se descarta cuando su archivo ya no está. `about` dice cuántos se mantienen |
| Un nombre que empieza por `@` hacía que el compilador leyera un archivo de argumentos | un nombre así llega al compilador como `./@…` |
| `describe` y `pages` nombraban archivos de una forma que `read` rechaza: rutas absolutas, el nombre de la línea de comandos, un nombre sin su carpeta | nombran los archivos tal como los acepta `read` |
| La respuesta a un cuerpo demasiado grande no llegaba cuando el cliente enviaba de verdad el cuerpo | el servidor lee hasta 8 MiB de lo que no usa antes de cerrar, y responde a `Expect: 100-continue` |
| `..` detrás de una carpeta de fuera del sitio revelaba si esa carpeta existe | una ruta se lleva a su forma simple antes de preguntarle nada al sistema de archivos |
| Un enlace de la carpeta a un archivo oculto abría ese archivo a `read` y `write` | el nombre al que lleva un enlace se comprueba igual que el nombre que se pidió |
| El análisis conservaba cuatro variables del entorno | no conserva ninguna |
| Un cuerpo cortado a los 1,048,576 bytes en mitad de un carácter llegaba en base64 | el corte se hace en el carácter anterior |
| `read` devolvía un megabyte de bytes cero como seis megabytes de texto, que `write` rechazaba | el texto con caracteres de control así llega en base64 |
| `pages` nombraba direcciones que no responden, para `UP.RS` y para un programa junto a un archivo del mismo nombre | cada dirección se le pregunta al mismo código que responde a una petición. Un archivo que no la tiene se queda sin dirección |
| Se ofrecía la revisión `2025-03-26`, y sus arrays de mensajes se rechazaban | los arrays se responden |
| Un valor de cabecera con un tabulador se descartaba sin decir nada | un tabulador forma parte de un valor |

Después, el objetivo de fuzzing `message` encontró un error más, en su propia comprobación: esperaba
una respuesta donde un array de mensajes recibe un array de respuestas. La entrada se conserva como
semilla y como caso de las pruebas.

El programa corregido volvió al revisor, que confirmó las catorce correcciones y encontró ocho puntos
menores, la mayoría en las propias correcciones:

- **Un array de mensajes podía pedir una respuesta de cualquier tamaño.** Ahora un array lleva 16
  mensajes como máximo.
- **Un archivo rechazado seguía rechazado.** Una página que había pedido un archivo que no puede leer
  conservaba su diagnóstico cuando el archivo pasaba a ser legible. Ahora cada petición vuelve a
  preparar una página así.
- **Un diagnóstico engañoso.** Con un solo archivo servido, `mod helper;` se respondía con el consejo
  de crear un archivo que existe. Ahora el diagnóstico termina con los archivos que no se leyeron.
- **`pages` no nombraba ninguna dirección para un archivo cuyo nombre completo responde,** para
  `twin.html` junto a un archivo `twin`. Ahora prueba la dirección corta y después la completa.
- **Un mensaje de la revisión `2026-07-28` dentro de un array se saltaba la comparación con las
  cabeceras.** Esa revisión no tiene arrays, así que un mensaje así se rechaza allí.
- **`move` podía hacer que un enlace pasara a llevar fuera,** y después nada podía tocarlo. Ahora
  `move` no mueve enlaces, y `remove` borra el propio enlace, lleve adonde lleve.
- **El análisis podía leer todos los archivos de la toolchain,** no solo los fuentes de la biblioteca
  estándar. Ahora son solo esos fuentes.
- **Lo que una página imprime sin un salto de línea al final se pierde.** Esto es anterior a la
  interfaz y no se corrige en la 0.1.2. Figura entre los límites conocidos.

Una tercera pasada confirmó estas correcciones y encontró dos cosas más. La línea que nombra los
archivos que no se le mostraron al compilador aparecía también con un nombre de archivo mal escrito,
porque el compilador mira una carpeta más arriba en busca de una sugerencia: ahora la línea dice qué
ocurrió y no por qué falla la página. Y una notificación de la revisión `2026-07-28` dentro de un
array recibía respuesta, cosa que una notificación no recibe nunca.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, con
`measure.py`, por turnos contra `rusterpret` 0.1.1 tal como se instala desde crates.io, tres
ejecuciones por versión, tras el mismo arranque de la máquina que las cifras de la 0.1.1. Los demás
procesos usaron de 0.02 a 0.06 procesadores durante las ejecuciones. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **Una petición tarda lo mismo que en la 0.1.1.** La primera petición de un servidor recién iniciado
  tarda de 33.7 a 34.4 ms frente a 33.5 a 34.1 ms, y una petición tras una edición, de 9.4 a 9.9 ms
  para una página de 7 líneas y de 40.2 a 41.1 ms para un programa de 196 líneas.
- **`fib(27)` salió entre un 1 y un 3 por ciento más lento,** de 33.73 a 33.85 ms frente a 32.91 a
  33.40 ms, y la página con un módulo, de 0.1 a 0.7 ms. El intérprete es el mismo código fuente, y la
  causa no se aisló. Una primera serie con otra compilación de la 0.1.2 no lo había mostrado para
  `fib(27)`.
- **Una llamada por la interfaz cuesta poco más que la petición de un navegador:** de 0.02 a 0.08 ms
  más por la API HTTP, y de 0.05 a 0.11 ms más por MCP sobre HTTP. MCP sobre la entrada estándar es
  la vía más rápida, con 0.08 a 0.10 ms para una página pequeña, porque no se abre ninguna conexión.
- **Un cambio por la interfaz cuesta más o menos lo que cuesta a mano.** `write` y `run` juntas
  tardan de 9.3 a 10.7 ms para una página pequeña y de 41.3 a 42.3 ms para 196 líneas. Guardar el
  archivo y pedir como un navegador tarda 10.2 ms y de 41.0 a 41.2 ms.
- **La memoria está donde estaba,** después de que la primera serie mostrara el servidor en 75 a
  80 MiB con cuatro clientes (consulta los errores más abajo). En la forma publicada, el servidor
  ocupa ahí de 45 a 56 MiB, frente a 46 a 54 MiB en la 0.1.1, y todos los procesos juntos de 574 a
  653 MiB frente a 592 a 644 MiB.
- **El programa es un 30 por ciento más grande:** 1,213,016 bytes en lugar de 934,160, compilado en
  5.6 segundos en lugar de 3.9. El primer arranque prepara la biblioteca estándar en 14.13 a 14.63 s,
  como antes.

### Verificación de la 0.1.2

- 56 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 55 inician el programa real y hablan
  con él por HTTP o por su entrada estándar, y una mantiene sincronizados los seis idiomas y el
  instalador y rechaza un marcador de posición que se haya quedado en un documento. Las comparaciones
  con Rust nativo son las de la 0.1.0.
- Pruebas nuevas respecto a la 0.1.1: las diez pruebas de la interfaz enumeradas más arriba. Donde
  una prueba de la interfaz ejecuta una página, compara la respuesta con el mismo archivo compilado
  de forma nativa, como hacen las pruebas de las páginas.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada, con
  `RUSTERPRET_REFERENCE` definida. Ejecutado: formato y lint del programa y del paquete de fuzzing,
  las 56 pruebas, la comprobación con el cliente oficial de TypeScript (32 comprobaciones por cada
  transporte), la ejecución aleatoria en profundidad con una semilla nueva (cada caso del catálogo de
  aritmética, cada uno de los 70 archivos del compilador, y 20,000 rondas tanto para las demás
  comparaciones como para las peticiones aleatorias, sin encontrar nada dentro de ese presupuesto),
  tres minutos de fuzzing para cada uno de los tres objetivos (sin encontrar nada dentro de ese
  presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido: Miri y Loom,
  porque el script no encontró ningún `unsafe`, ningún atómico y ningún `UnsafeCell` en `src/`.
  Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice.
- La revisión descrita más arriba: tres pasadas de un revisor que no había escrito el código, con el
  programa compilado. Tras la tercera pasada, el programa cambió en dos lugares, la redacción de una
  línea de un diagnóstico y la respuesta a una notificación dentro de un array, y ambos tienen una
  prueba.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica: el benchmark tres
  veces contra la 0.1.1 instalada y tres veces contra la 0.1.2, por turnos, tres ejecuciones de la
  medición `endurance`, el primer arranque tres veces por versión, la primera petición tras una pausa
  con 15 arranques por línea, y tres ejecuciones de la fase `interface`. Todas las cifras que los
  documentos citan para la 0.1.2 proceden de estas ejecuciones, salvo las cifras que presentan como
  las de la primera serie y las de la ejecución corta de la fase `long` que comparó la memoria del
  servidor.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, ningún producto de asistente conectado al servidor
  MCP, ningún cliente de la revisión `2026-07-28` escrito por otra persona, las fases `written` y
  `pages` de `measure.py` y su fase `long` a lo largo de más de 8,000 preparaciones, una medición de
  varias horas, ni más de cuatro clientes a la vez.

### Publicación de la 0.1.2

Publicado el 2026-11-29: el commit `1236962` con la etiqueta `v0.1.2` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.2 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.2 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 7.4 segundos y la compilación 6.0 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 15.5 segundos, mientras en la máquina se ejecutaban otros trabajos. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 1,213,952 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas.
- La interfaz del comando instalado: iniciado como `rusterpret mcp` sobre una copia de `examples/site`, respondió al cliente oficial de MCP para TypeScript con once herramientas, tres prompts y los archivos de la carpeta, y `run` devolvió `42` para `/double` con `x=21`. Iniciado con `--port`, la herramienta `about` nombró la dirección, y `curl` recibió `42` allí mientras el cliente estaba conectado.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.1, lo reemplazó por la 0.1.2 en 6.3 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.9 segundos. La carpeta de la 0.1.1 se quedó en la carpeta de caché junto a la nueva, con 101 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.2. 27 segundos en total, 6.1 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 56 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.2

Todo lo que figura para la 0.1.1 sigue valiendo. La 0.1.2 no añade nada al lenguaje. Para la
interfaz:

- **Lo que una página imprime sin un salto de línea al final se pierde,** a menos que la página vacíe
  su salida estándar. Lo encontró la revisión de la interfaz, y vale también para el log del
  servidor.
- **No se conectó ningún asistente.** El servidor MCP se comprobó con sus propias pruebas y con el
  cliente oficial de TypeScript, que habla la revisión `2025-11-25`. No se probó ningún producto de
  asistente, y no había disponible ningún cliente ajeno que hable `2026-07-28`.
- **Sin notificaciones.** El servidor no le dice a ningún cliente que un archivo cambió.
- **Una página solo acepta `GET`,** así que la interfaz no tiene forma de enviarle un cuerpo a una
  página.
- **Las listas largas se cortan.** `pages` y los recursos listan como máximo 5,000 archivos e indican
  si hay más. No hay forma de pedir el resto.

### Errores cometidos en la 0.1.2 y lo que enseñaron

- **Un log que retenía la memoria de los hilos de las peticiones.** La primera forma del log
  conservaba cada línea como una pequeña asignación de memoria propia, hecha en el hilo que respondía
  a la petición. Estas asignaciones viven mucho tiempo, y quedaban entre las grandes y breves del
  mismo hilo, así que el asignador no podía devolver nada de esa memoria. Con cuatro clientes, el
  servidor ocupaba de 75 a 80 MiB en lugar de 46 a 54 MiB, es decir, de 21 a 34 MiB más. La medición
  `endurance` lo mostró, una ejecución sin las líneas conservadas confirmó la causa, y el log es
  ahora un anillo que se reserva una sola vez. La regla de la 0.1.1 se cumplió: lo que una versión
  empeora se mira antes de publicarla. Regla añadida: lo que vive mucho tiempo no se asigna trozo a
  trozo en el camino de una petición.
- **Tres ejecuciones en un solo archivo.** La fase de `measure.py` para la interfaz se probó con una
  ejecución y después se cambió a tres. Una variable de bucle tenía el nombre de la variable que
  nombraba el archivo de resultados, así que cada ejecución se escribió en el mismo archivo y dos de
  las tres se perdieron. La fase se ejecutó de nuevo. Regla: un script de medición se ejecuta una vez
  en su forma final antes de gastar en él el tiempo en que la máquina está en reposo.
- **Una frontera escrita y probada por la misma persona.** La regla de que una página no lee nada
  fuera de la carpeta se escribió con una prueba que pedía un archivo de fuera de seis maneras, y las
  seis se rechazaban. Un archivo oculto dentro de la carpeta no estaba entre ellas, aunque la
  operación `read` rechaza exactamente eso. Lo primero que pidió el revisor fue `.env`. Regla: el
  código que recibe entradas de un programa lo ataca alguien que no lo escribió, antes de publicarlo,
  y una frontera se prueba contra todo lo que rechaza la frontera vecina.
- **Un código de estado que el cliente no podía leer.** La primera versión respondía a cada error de
  JSON-RPC sobre HTTP con el estado 400. El cliente oficial solo lee un error de una respuesta con el
  estado 200 y notificó una conexión rota en lugar de «unknown tool». Las pruebas propias habían
  pasado, porque esperaban lo que hacía el programa. Regla: un protocolo se comprueba con una
  implementación escrita por otra persona antes de publicarlo.
- **Una comprobación que comparaba el orden de los nombres.** La comprobación de las capacidades
  comparaba dos objetos JSON como texto y fallaba aunque ambos contenían los mismos miembros. Regla:
  una comprobación compara lo que define el protocolo, y el orden de los miembros de un objeto no
  forma parte de ello.
- **Un esquema de salida cambia lo que puede llevar un error.** Con los esquemas, una operación
  rechazada ya no podía devolver su motivo como `structuredContent`: el cliente comprueba ese miembro
  contra el esquema del resultado de una operación que tuvo éxito y habría descartado todos los
  rechazos. Eso se encontró leyendo el código fuente del cliente antes de escribir los esquemas, no
  con una prueba que fallara.

## 0.1.1 (2026-11-29)

La 0.1.1 refuerza la 0.1.0 y ejecuta la misma parte del lenguaje. Vuelve a hacer rápido lo único que
la 0.1.0 había hecho más lento, la primera petición de un servidor recién iniciado, lleva al
repositorio los scripts de las mediciones y corrige una indicación del instalador. Se desarrolló y se
probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) y no se ha ejecutado en un Mac ni en
Windows.

### La primera petición ya no espera a las funciones de biblioteca de un pánico

Desde la 0.1.0, cada proceso de análisis traduce al arrancar las funciones de biblioteca de un
pánico, unas 900, para que cada página pueda partir de ellas. Eso tardaba unos 80 ms, y una petición
que llegaba en el momento en que el servidor había abierto su puerto tenía que esperarlo: de 112 a
116 ms en lugar de los 34 a 35 ms de la 0.0.3, en la medición de la 0.1.0.

Ahora un proceso de análisis escribe estas funciones traducidas en la carpeta de caché, junto a la
biblioteca estándar preparada, y el siguiente proceso de análisis las lee en lugar de traducirlas.

- **El archivo pertenece a un programa y a una biblioteca.** Su nombre lleva un hash del programa
  `rusterpret` que lo escribió, y está en la carpeta de la biblioteca a partir de la cual se tradujo.
  Otra compilación del programa no lo lee.
- **Un archivo dañado no cuesta más que tiempo.** El archivo termina con un hash de su contenido. Un
  archivo cuyo hash no coincide se ignora, las funciones se traducen como antes y el archivo se
  sustituye. Primero se escribe con otro nombre y después se renombra, así que ningún proceso lee un
  archivo a medio escribir.
- **Se conservan los tres archivos más recientes,** para que las compilaciones que se suceden durante
  el desarrollo no llenen la carpeta.
- **Lo que cuesta.** La traducción al arrancar había sido también el primer trabajo del compilador en
  ese proceso. Sin ella, la primera preparación de un proceso de análisis tarda de 25.9 a 26.7 ms en
  lugar de 22.1 a 24.4 ms cuando la petición llega 0.2 segundos o más después del arranque. Solo se
  ve afectada esa única preparación.
- **Prueba.** Una prueba inicia un servidor con una carpeta de caché propia y comprueba que el
  archivo aparece, que un segundo servidor lo lee y no lo escribe de nuevo, y que un archivo dañado y
  un archivo con un byte cambiado se sustituyen. La página de la prueba captura pánicos, así que las
  funciones que se leyeron son las que se ejecutan.

### Las mediciones están en el repositorio

Las cifras de la 0.1.0 se midieron con scripts que estaban fuera del repositorio. `measure.py` los
reúne: ejecuta el benchmark por turnos contra un programa más antiguo, fija el estado de la caché de
páginas antes de cada ejecución, suma lo que usan los demás procesos de la máquina, y mide el primer
arranque, la primera petición tras una pausa, y la memoria con muchas páginas y a lo largo de
100,000 preparaciones. Su última fase imprime el valor más bajo y el más alto de las ejecuciones, que
son las líneas de las tablas de [`BENCHMARKS.md`](BENCHMARKS.md). `CONTRIBUTING.md` describe cada
fase con su duración. Las cifras de la 0.1.1 se midieron con el propio `measure.py`.

### El instalador nombra la carpeta correcta

Ejecutado con `--root <folder>`, el instalador terminaba con la indicación de añadir `~/.cargo/bin`
al PATH, aunque el comando había ido a parar a `<folder>/bin`. Lo encontró la comprobación de la
instalación de la 0.1.0. Ahora la indicación nombra la carpeta que se pidió.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, con
`measure.py`, por turnos contra `rusterpret` 0.1.0 tal como se instala desde crates.io, tres
ejecuciones por versión, tras el mismo arranque de la máquina que las cifras de la 0.1.0. Los demás
procesos usaron de 0.03 a 0.08 procesadores durante las ejecuciones. Las cifras están en
[`BENCHMARKS.md`](BENCHMARKS.md) con su método.

- **La primera petición de un servidor recién iniciado tarda de 33.5 a 33.8 ms en lugar de 114.5 a
  115.5 ms.** Es de nuevo el tiempo de la 0.0.3, que fue de 34.3 a 35.1 ms.
- **Una petición que llega 0.2 segundos o más después del arranque tarda de 25.9 a 26.7 ms en lugar
  de 22.1 a 24.4 ms,** porque ahora es el primer trabajo del compilador en el proceso de análisis.
- **Un proceso de análisis recién iniciado necesita de 86 a 94 ms para su primera preparación de un
  programa de 196 líneas en lugar de 156 a 158 ms,** y hasta entonces ocupa 30 MiB en lugar de 123 a
  124 MiB.
- **Una petición tras una edición tarda lo mismo que en la 0.1.0:** de 9.8 a 9.9 ms para una página
  de 7 líneas, de 40.8 a 41.3 ms para un programa de 196 líneas y de 28.7 a 29.1 ms para una página
  con un módulo.
- **El código del intérprete es el mismo, y dos programas salieron más lentos.** `fib(27)` tarda de
  33.3 a 33.5 ms, como en la 0.1.0. `integers.rs` y `math.rs`, los dos programas de prueba que más
  calculan, quedan entre un 0.3 y un 2.7 por ciento por encima de la 0.1.0 en dos de tres
  ejecuciones, y entre un 8.7 y un 11.8 por ciento en la tercera. La 0.1.0 instalada y la compilación
  de la 0.1.1 en el checkout son compilaciones distintas, y la compilación de la 0.1.0 en el checkout
  había quedado tan por encima de su compilación instalada como lo están las dos ejecuciones
  normales. La única ejecución lenta de cada programa no está explicada.
- **En una máquina ocupada,** con cada uno de los 32 procesadores ocupado, una preparación del
  programa de 196 líneas tarda de 113 a 116 ms en lugar de 41 a 42 ms, y la más lenta de 4,500 tardó
  160 ms.
- **La memoria con cuatro clientes está donde estaba:** el servidor y sus cuatro procesos de análisis
  ocuparon juntos de 592 a 644 MiB a lo largo de 20,004 preparaciones, frente a 587 a 658 MiB en la
  versión 0.1.0. Con un cliente, el proceso de análisis tuvo de 121 a 142 MiB en lugar de 126.3 a
  126.5 MiB. No crece, y no se buscó por qué ahora su tamaño se mueve.
- **El primer arranque prepara la biblioteca estándar en 14.15 a 14.62 s,** como antes. El binario
  ocupa 934,160 bytes en lugar de 902,376, y el archivo de la carpeta de caché 716,455 bytes.

### Verificación de la 0.1.1

- 46 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 45 se ejecutan contra el servidor real
  por HTTP real, y una mantiene sincronizados los seis idiomas y el instalador y rechaza un marcador
  de posición que se haya quedado en un documento. La prueba nueva es la del archivo de la carpeta de
  caché. Las comparaciones con Rust nativo son las de la 0.1.0.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada. Ejecutado:
  formato y lint del programa y del paquete de fuzzing, las 46 pruebas, la ejecución aleatoria en
  profundidad con una semilla nueva (cada caso del catálogo de aritmética, cada uno de los
  70 archivos del compilador, y 20,000 rondas tanto para las demás comparaciones como para las
  peticiones aleatorias, sin encontrar nada dentro de ese presupuesto), tres minutos de fuzzing del
  parser de HTTP (sin encontrar nada dentro de ese presupuesto) y `cargo package`. Tomado de una
  ejecución anterior: nada. Omitido: Miri y Loom, porque el script no encontró ningún `unsafe`,
  ningún atómico y ningún `UnsafeCell` en `src/`. Incompleto: nada. No hay ninguna planificación
  configurada, y la ejecución lo dice.
- Las mediciones se ejecutaron con `measure.py` sobre el código que se publica: el benchmark tres
  veces contra la 0.1.0 instalada y tres veces contra la 0.1.1, por turnos, otras tres ejecuciones con
  una biblioteca recién escrita, tres ejecuciones de la medición `endurance`, el primer arranque tres
  veces por versión, y la primera petición tras una pausa con 15 arranques por línea. Todas las
  cifras que los documentos citan para la 0.1.1 proceden de estas ejecuciones. Una primera serie se
  había medido antes de que el archivo recibiera el hash de su contenido. No se cita.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, las fases `pages` y `long` de `measure.py` (la
  memoria con 24 páginas y a lo largo de 100,000 preparaciones, medida por última vez para la 0.1.0),
  una medición de varias horas, más de cuatro clientes a la vez, ni fuzzing de algo que no sea el
  parser de HTTP.

### Publicación de la 0.1.1

Publicado el 2026-11-29: el commit `dc3f250` con la etiqueta `v0.1.1` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.1 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.1 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 5.2 segundos y la compilación 4.4 segundos. Con `--root`, el instalador termina ahora nombrando la carpeta a la que fue a parar el comando. El primer arranque del comando instalado preparó la biblioteca estándar en 14.8 segundos, mientras en la máquina se ejecutaban otros trabajos. Antes de la publicación había tardado de 14.15 a 14.62 segundos en los tres arranques medidos y 14.71 segundos con el crate empaquetado, y el README da ambos como un solo rango. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 934,376 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas. Tras el primer arranque, la carpeta de caché contenía la biblioteca preparada y el archivo de las funciones de biblioteca traducidas.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.1.0, lo reemplazó por la 0.1.1 en 4.8 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.8 segundos. La carpeta de la 0.1.0 se quedó en la carpeta de caché junto a la nueva, con 100 MB y 101 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.1. 27 segundos en total, 4.4 segundos de compilación. El instalador de rustup avisó de nuevo de que el directorio personal no era el del usuario, y siguió adelante. Sin `--root`, el instalador termina con la indicación de añadir `~/.cargo/bin` al PATH, que es adonde fue a parar el comando. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 46 pruebas.

Aparte del almacén propio de cargo para los crates descargados, en la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.1

Todo lo que figura para la 0.1.0 sigue valiendo. La 0.1.1 no añade nada al lenguaje.

### Errores cometidos en la 0.1.1 y lo que enseñaron

- **Cifras de scripts que nadie más tiene.** Las mediciones de la 0.1.0 salieron de scripts que
  estaban en una carpeta temporal, y el documento de trabajo describía con palabras lo que hacían. El
  documento dice también que nada del proyecto se guarda fuera del repositorio. Regla: un script que
  produce una cifra publicada se incluye en un commit antes de que la cifra se publique.
- **Más lenta a sabiendas, y sin corregir antes de la publicación.** La 0.1.0 se publicó con una
  primera petición tres veces más lenta que en la 0.0.3. El registro de cambios lo decía, y el
  trabajo pendiente nombraba la salida. La salida costó una hora, pocas horas después de la
  publicación. Regla: antes de publicar una versión, todo lo que esa versión vuelve más lento se mira
  una vez más en busca de una corrección que quepa en la misma versión.
- **Un número de versión que el propietario no esperaba.** La 0.1.0 siguió a la 0.0.3, porque la
  regla vigente permitía al desarrollador dar un nuevo número menor cuando se alcanzaba un hito de la
  hoja de ruta. El propietario esperaba la 0.0.4 y consideró que el salto era un error. Un número
  publicado no se puede retirar, así que la 0.1.0 se queda. Regla: cada lanzamiento recibe el
  siguiente número de parche, sin huecos, y un nuevo número menor necesita la aprobación expresa del
  propietario.

## 0.1.0 (2026-11-29)

La 0.1.0 se desarrolló y se probó en Linux (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). No se ha
ejecutado en un Mac ni en Windows.

La 0.1.0 es la primera versión con un número menor. La hoja de ruta da un número así cuando una serie
ha superado su demostración, y con esta versión lo han hecho dos: la base de la 0.0.x está reforzada,
y la aritmética de la 0.1.x está demostrada frente a Rust nativo. Dos sesiones trabajaron en ella al
mismo tiempo, cada una en una rama propia: una en el refuerzo y en la demostración, la otra en el
desenrollado de la pila y en una preparación más rápida. Las ramas se unieron, y todo lo que sigue se
probó y se midió sobre el código combinado.

### La aritmética está demostrada

La serie 0.1.x de la hoja de ruta pide un catálogo de valores límite por tipo y una referencia nativa
con las mismas comprobaciones de desbordamiento.

- **Un catálogo de 25,456 casos.** `tests/programs/arithmetic.rs` contiene los doce tipos enteros con
  28 grupos de operaciones sobre 8 × 8 valores límite, la negación y el valor absoluto de los tipos
  con signo, las conversiones desde cada tipo entero, `f32` y `f64` con diez grupos sobre 12 × 12
  valores límite, incluidos NaN, los infinitos y ambos ceros, y caracteres, booleanos, asignaciones
  compuestas, desplazamientos de bits por otros tipos, `Wrapping`, `Saturating` y `NonZero`. En 2,952
  de los casos Rust nativo entra en pánico, con doce mensajes distintos (el desbordamiento de un
  operador, la división por cero, `MIN / -1`, un desplazamiento demasiado ancho, el logaritmo de
  cero), y ahí el mensaje debe ser el mismo. Ningún caso difiere.
- **El catálogo encuentra errores reales.** Una forma anterior del catálogo, con 24,624 casos, se
  ejecutó también contra la copia de trabajo de la tarde del 2026-11-28, antes de las correcciones
  que la 0.0.3 contiene para `f32` y para las funciones matemáticas. Allí informó de 1,218
  desviaciones en 22 grupos, así que también habría encontrado esos errores.
- **Los archivos de prueba del propio compilador.** `tests/suite/numbers-arithmetic` contiene los 70
  archivos de Rust de `tests/ui/numbers-arithmetic` del compilador en el commit fijado, sin cambios.
  Una prueba compila cada uno de forma nativa con las opciones del intérprete (edición 2024,
  comprobaciones de desbordamiento y aserciones de depuración activadas), lo ejecuta y le pide a
  Rusterpret el mismo archivo con un punto de entrada añadido al final. Ambos deben terminar igual:
  con éxito, con el mismo pánico en la misma línea y columna, o con un diagnóstico. 66 de los 70
  coinciden. Los otros cuatro figuran en la prueba con lo que responde Rusterpret, que es el estado
  501 para cada uno de ellos: dos inician hilos, uno usa `f16` y `f128`, uno usa los intrínsecos de
  fast-math. Ninguno de ellos es un resultado erróneo.
- **Con la 0.0.3 solo coincidían 59.** Seis archivos necesitan el crate `test` por su `black_box`, y
  la biblioteca estándar preparada no contenía ese crate. Ahora lo contiene. Un archivo necesita
  `catch_unwind`, que funciona desde esta versión.
- **Con qué frecuencia se ejecutan.** La prueba habitual ejecuta uno de cada 29 casos del catálogo y
  uno de cada siete archivos. La ejecución en profundidad, `random-deep` de `testctl.py`, los ejecuta
  todos.

Cada versión prepara una biblioteca estándar propia en su primer arranque, así que la 0.1.0 lo hace
una vez tras una actualización, como hace una instalación nueva. La carpeta de una versión anterior
se queda en la carpeta de caché hasta que se borra a mano.

Lo que dice el número 0.1.0: la aritmética del lenguaje estable en el compilador fijado se comporta
como Rust nativo allí donde se comparó, con las mismas comprobaciones de desbordamiento, en Linux
sobre x86_64. Lo que deja abierto: nada se ejecutó en macOS ni en Windows, `f16`, `f128` y los
intrínsecos de fast-math se responden con 501, y la aritmética dentro de hilos no forma parte de ello,
porque los hilos tampoco.

### Un análisis que nunca termina se detiene

Hasta ahora una petición esperaba su análisis todo el tiempo que el análisis tardara. Un proceso de
análisis que se colgaba retenía sus peticiones para siempre.

- **Un límite.** Una preparación puede durar 30 segundos, o lo que diga `--analysis-limit <seconds>`,
  de 1 a 3600. El tiempo cuenta desde el momento en que la petición pide un proceso de análisis, así
  que la espera de uno libre forma parte de él.
- **Pasado el límite** se mata el proceso de análisis y se sustituye por otro. La petición que
  esperaba y todas las que esperaban con ella reciben la misma respuesta: el estado 503 del tipo
  `compiler`, con el límite y la opción que lo cambia. El resultado no se conserva, así que la
  siguiente petición lo intenta de nuevo con un proceso de análisis nuevo. Las páginas ya preparadas
  siguen respondiendo todo el tiempo.
- **Sin `unsafe`.** El intercambio con el proceso de análisis se ejecuta en un hilo con ámbito, y el
  hilo de la petición espera en un canal con tiempo de espera. Una medición de la sesión que lo
  construyó no encontró que ese hilo cueste nada en una preparación. Está en
  [`BENCHMARKS.md`](BENCHMARKS.md).
- **Por qué 30 segundos.** La preparación más lenta que se midió tardó 1.04 segundos: la primera de un
  proceso de análisis recién iniciado, con la biblioteca preparada fuera de la caché de páginas. Con
  todos los procesadores de la máquina ocupados, la preparación más lenta de un programa de
  196 líneas tardó 158 ms. 30 segundos son más de 28 veces la primera y más de 180 veces la segunda,
  y menos que los 60 segundos tras los que las herramientas habituales abandonan una petición.
- **Pruebas.** Dos pruebas retienen análisis en la compuerta. En la primera, varias peticiones se
  suman al análisis retenido de una página mientras una página preparada sigue respondiendo. En la
  segunda, cinco páginas piden cuatro procesos de análisis, así que la quinta espera primero un
  proceso, y las cinco terminan en el límite.

### Refuerzos menores

- **El puerto se abre antes de preparar la biblioteca estándar.** En el primerísimo arranque, el
  servidor preparaba la biblioteca estándar durante unos 15 segundos y solo entonces probaba el
  puerto, así que un puerto en uso se notificaba pasados esos 15 segundos. Una prueba inicia el
  servidor con una carpeta de caché vacía en un puerto ocupado. Antes del cambio, la prueba fallaba
  al cabo de 14.7 segundos, y ahora pasa en 0.1 segundos.
- **Un servidor termina con la prueba que lo inició.** Una prueba a la que se mataba dejaba atrás su
  servidor y los procesos de análisis. Con `RUSTERPRET_TETHER` definida, el servidor lee su entrada
  estándar en un hilo y termina cuando la entrada se cierra. Las pruebas inician así todos los
  servidores. Sin la variable, una entrada cerrada no cambia nada, y una prueba lo comprueba también.
- **La carga de una medición termina con su prueba.** La medición `endurance` mantiene ocupados todos
  los procesadores con un proceso cada uno. Ahora esos procesos buscan a su proceso padre en cada
  ronda. Una prueba a la que se mató había dejado 32 de ellos en marcha.

### Se hace fuzzing del parser de HTTP y se corrigen dos errores de la redirección

El paquete `fuzz/` contiene un objetivo de libFuzzer que incluye `src/main.rs`. El tipo `Fuzz`, que
solo existe cuando el programa se compila para fuzzing, analiza la línea de petición, resuelve la
dirección contra un sitio pequeño con archivos ocultos, un archivo fuera de la carpeta y enlaces que
salen de ella, y construye la respuesta. Una lista fija dice qué archivos se pueden elegir, así que la
comprobación no repite la lógica que comprueba. Una redirección tiene que quedarse en el servidor, y
ninguna línea de la cabecera puede contener un carácter de control. `cargo-fuzz` no hace falta: el
objetivo se compila con cargo y las opciones de cobertura del compilador. El paquete de fuzzing no
forma parte del crate publicado, que sigue sin tener dependencias.

El primer hallazgo llegó tras unas 40,000 entradas. Eran los dos errores que el registro de cambios
de la 0.0.3 recoge como conocidos, ambos presentes desde la 0.0.1: un salto de línea en la dirección
llegaba a la cabecera `Location` de una redirección de carpeta como una línea de cabecera propia, y
`//blog` se redirigía a `//blog/`, que un navegador lee como el nombre de un host.

**Corrección.** El parser rechaza una línea de petición con un carácter de control, con una versión
distinta de `HTTP/1.0` y `HTTP/1.1` o con un método vacío, y responde 400. Una redirección empieza con
exactamente una barra. Cada valor de cabecera pierde sus caracteres de control en un único lugar, sea
cual sea su origen.

**Pruebas.** Tres semillas para el fuzzer, ocho líneas de petición que deben responderse con 400, dos
redirecciones y una página cuyo nombre de archivo contiene un salto de línea.

**Un segundo hallazgo fue un error del propio objetivo de fuzzing.** En una ejecución de `full` sobre
los documentos terminados, tras 37 millones de entradas en total, el fuzzer pidió `/sub/page.html`.
En su sitio hay un programa `page.rs` junto a ese archivo. El programa responde en `/sub/page`, y el
archivo se sigue entregando bajo su propio nombre. Así es desde la 0.0.1, y una prueba lo exige. La
lista fija del objetivo de fuzzing no lo permitía, así que el fuzzer notificó un archivo que no debe
elegirse. La lista se corrigió, la entrada se conserva como dos semillas, tal como la escribió el
fuzzer y como una petición completa, y el README dice en una frase propia qué ocurre con un archivo
así.

### Un pánico desenrolla la pila

Hasta ahora un pánico terminaba la petición de inmediato: los destructores no se ejecutaban, y
`catch_unwind` ejecutaba su closure pero no podía capturar nada. Ahora un pánico desenrolla la pila
como en Rust nativo.

- **Se ejecuta el tratamiento de pánicos de la propia biblioteca.** El intérprete sigue tomando el
  mensaje del `PanicInfo` de la biblioteca, para la respuesta de un pánico que nada captura. Después
  entrega el pánico al manejador de la biblioteca: se ejecuta el hook (el hook por defecto imprime el
  mensaje, que va al log del servidor), y el runtime de pánico inicia el desenrollado.
- **El intérprete lleva a cabo el desenrollado.** Los bloques de limpieza del MIR se traducen como
  cualquier otro bloque. Cada llamada que puede desenrollar la pila vuelve a un lugar propio, y una
  función guarda una tabla que lleva de esos lugares a su limpieza. El desenrollado abandona un marco
  tras otro hasta que uno tiene una entrada, ejecuta su limpieza y continúa, hasta que `catch_unwind`
  recoge el pánico o se sale de la página.
- **Lo que funciona:** `catch_unwind`, `resume_unwind`, `panic_any`, cargas útiles de tipo `&str`,
  `String` y cualquier otro tipo, los destructores en el orden nativo, `std::thread::panicking()`
  dentro de un destructor, `set_hook` y `take_hook`. Un pánico en un destructor durante el
  desenrollado aborta la petición, igual que aborta un programa nativo.
- **Un pánico que nada captura responde como antes,** con el estado 500 y el mensaje, después de que
  se hayan ejecutado sus destructores.
- **El bucle principal del intérprete no cambió.** Iniciar, continuar y capturar un pánico son
  llamadas al host, no clases nuevas de instrucción, y la tabla de lugares de aterrizaje está fuera
  de las instrucciones. La 0.0.3 había mostrado que una clase más de instrucción cuesta un 10 por
  ciento.
- **Pruebas.** `tests/programs/unwinding.rs` termina una llamada anidada de seis maneras (un pánico
  con un texto, con un texto formateado, con un número como carga útil, un índice fuera de rango, un
  desbordamiento, un retorno), con destructores en el camino que anotan si se ejecutan durante el
  desenrollado, y con un pánico que se captura y se vuelve a lanzar. Se compara con Rust nativo para
  128 entradas fijas y 100 entradas aleatorias con semilla. Otras tres páginas comprueban un pánico
  que nada captura (el destructor se ejecuta, el hook escribe su línea en el log), un pánico dentro
  de un destructor durante el desenrollado (la petición se aborta) y un hook definido por la página.

Lo que el intérprete aporta por sí mismo para esto, y por qué:

| Operación | Por qué no puede venir del MIR de la biblioteca | Comprobado por |
| --- | --- | --- |
| El inicio del desenrollado (`_Unwind_RaiseException`) | el desenrollador es una biblioteca externa que recorre marcos de máquina | `unwinding.rs`, comparado con Rust nativo |
| `gettid`, a través de `syscall` | una llamada al sistema operativo, que se responde con el número de proceso del servidor. El hook por defecto lo imprime | la prueba de un pánico que nada captura lee la línea del hook en el log |
| `getenv` para `RUST_BACKTRACE` | una llamada al sistema operativo. El intérprete responde que la variable no está definida. Cualquier otra variable sigue terminando la petición con 501 | la misma prueba, y una página que lee otra variable |
| El tamaño y los marcos de un backtrace (`miri_backtrace_size`, `miri_get_backtrace`) | la biblioteca se prepara con `--cfg miri` y por eso le pide un backtrace a Miri. Rusterpret responde en su lugar, con un backtrace vacío | la prueba con un pánico dentro de un destructor |

Una función que la biblioteca solo declara y que define en otro de sus crates, como
`__rust_start_panic`, se conecta con su definición, como haría un enlazador. El hook por defecto añade
a su texto dos notas sobre backtraces. Rusterpret no tiene backtrace, así que las notas se omiten en
el log.

### Las funciones de biblioteca se traducen una sola vez

Cada preparación traducía de nuevo las funciones de biblioteca que una página alcanza, aunque son las
mismas de una preparación a la siguiente. En la 0.0.3, para un programa de 196 líneas, eso eran 547 de
581 funciones y 24 de 55 ms. Ahora un proceso de análisis conserva la traducción de cada función de
biblioteca cuya instancia no nombra ningún tipo de la página, con las constantes y los statics que
usa, y la siguiente preparación de esa página parte de este almacén. Un programa se sigue enviando
entero al servidor. La petición del programa de 196 líneas se volvió de 15 a 16 ms más rápida, no 24:
encontrar las funciones conservadas y entregárselas al programa cuesta una parte de lo que se ahorra.

- **Por página.** Un almacén para todas las páginas juntas hacía que cada programa cargara con todas
  las funciones conservadas: tras diez programas distintos bajo un mismo nombre contenía 3,138
  funciones, y la página más pequeña se preparaba 3 ms más despacio. Por eso cada página tiene un
  almacén propio, para las últimas dieciséis páginas que preparó un proceso de análisis.
- **Una semilla.** Con el desenrollado, cada página necesita unas 900 funciones de biblioteca para un
  pánico. Un proceso de análisis prepara una página pequeña al arrancar y usa el resultado como
  comienzo de cada almacén.
- **Visible en el log.** Una preparación dice cuántas funciones de biblioteca se conservaron y cuántas
  se tradujeron, y una prueba lo lee.
- **Medido y no adoptado:** el modo incremental del compilador (`-Cincremental`). Ahorra la
  comprobación de tipos, 10 ms de un programa de 196 líneas, solo cuando no se mueve ninguna línea
  anterior a la edición, y cuesta de 4 a 5 ms por escribir su estado en cada preparación.

### Las pruebas en profundidad se ejecutan sobre una copia aislada

`testctl.py` ejecuta `nightly` y `full` sobre una instantánea de la copia de trabajo, archivos con y
sin seguimiento, extraída como un worktree de git en `.teststatus/deep`. Una edición durante una
ejecución larga no llega a ella, y un resultado pertenece a un commit solo cuando la copia de trabajo
estaba limpia. En cada ejecución, el script busca `unsafe`, atómicos y `UnsafeCell` en `src/` e
informa de que Miri y Loom siguen sin tener nada que comprobar, comprueba el formato y el lint del
paquete de fuzzing, e informa de si hay una planificación activa. `nightly` y `full` hacen fuzzing del
parser de HTTP durante tres minutos y añaden las entradas a un corpus que se conserva. No hay ninguna
planificación activa: las ejecuciones empiezan cuando alguien las inicia.

### Medido

Todas las cifras se midieron en la máquina de pruebas con Linux mientras estaba en reposo, tras el
mismo arranque de la máquina que las cifras de la 0.0.3, y están en [`BENCHMARKS.md`](BENCHMARKS.md)
con su método. El benchmark se ejecutó por turnos contra la 0.0.3 instalada y contra la nueva
compilación, tres ejecuciones cada una. Un script inició cada ejecución, expulsó antes de ella las
bibliotecas preparadas de la caché de páginas y sumó lo que usaron durante ella todos los demás
procesos de la máquina: de 0.03 a 0.04 procesadores.

- **La primera petición tras una edición de una página pequeña tarda la mitad.** De 9.8 a 10.0 ms en
  lugar de 19.1 a 19.4 ms para una página de 7 líneas. Su percentil 95 es de 10.5 a 11.1 ms, así que
  el primer objetivo de la hoja de ruta, 15 ms, se cumple para las páginas pequeñas. Un programa de
  196 líneas tarda de 40.8 a 41.7 ms en lugar de 56.6 a 56.8 ms, y una página con un módulo de 29.6 a
  30.1 ms en lugar de 33.7 a 33.8 ms. Ambos siguen sin cumplir el objetivo.
- **La primerísima petición se volvió más lenta.** Una petición que llega en el momento en que el
  servidor ha abierto su puerto tarda de 112 a 116 ms en lugar de 34 a 35 ms, porque ahora un proceso
  de análisis traduce las funciones de biblioteca de un pánico al arrancar. Una petición que llega
  0.2 segundos más tarde tarda 22 ms, frente a 31 ms en la 0.0.3.
- **Interpretar no cambió.** `fib(27)` tarda de 32.7 a 34.0 ms, una página preparada de 7 líneas de
  0.15 a 0.17 ms y una página normal preparada de 0.2 a 1.0 ms, como en la 0.0.3. Todos los programas
  salvo el más pequeño ejecutan entre un 1.2 y un 1.9 por ciento más de pasos, porque a una llamada
  con algo que limpiar le sigue un paso más.
- **La caché de páginas decide hasta 3.7 ms de cada preparación.** Una preparación es de 0.5 a 3.7 ms
  más lenta cuando los procesos de análisis fueron los primeros en tocar la biblioteca preparada que
  cuando sus archivos se habían escrito o leído enteros antes. La comparación muestra el estado más
  lento para ambas versiones. Las cifras de la sección de la 0.0.3 quedan entre los dos.
- **En una máquina ocupada,** con cada uno de los 32 procesadores ocupado, una preparación del
  programa de 196 líneas tarda de 114 a 115 ms en lugar de 42 ms, y la más lenta de 4,500 tardó
  158 ms.
- **La memoria se mantiene dentro de una franja.** Una página editada 5,000 veces deja el servidor en
  34.5 MiB y su proceso de análisis en 126.5 MiB. Con cuatro clientes en cuatro páginas, el servidor
  y sus cuatro procesos de análisis tuvieron juntos entre 613 y 660 MiB a lo largo de 100,000
  preparaciones, sin tendencia. La 0.0.3 tuvo de 527 a 610 MiB en las primeras 20,000 de la misma
  ejecución, así que la mayor parte de esa memoria es del compilador.
- **Una página preparada cuesta más memoria que antes.** El servidor conserva 2.8 MiB por cada página
  preparada en lugar de 1.2 MiB, porque ahora cada programa lleva consigo las funciones de biblioteca
  de un pánico. Un proceso de análisis tiene de 25 a 60 MiB propios más que en la 0.0.3, por las
  funciones de biblioteca que conserva.
- **El primer arranque prepara la biblioteca estándar en 14.3 a 14.5 s,** como antes. La biblioteca
  ocupa 100 MB en lugar de 98 MB y el binario 902,376 bytes en lugar de 757,920.

### Verificación de la 0.1.0

- 45 pruebas en `tests/acceptance.rs`, todas en Linux. De ellas, 44 se ejecutan contra el servidor real
  por HTTP real, y una mantiene sincronizados los seis idiomas y el instalador y rechaza un marcador
  de posición que se haya quedado en un documento. Once programas de prueba se compilan de forma
  nativa dentro de la prueba y se interpretan, cada uno para 128 entradas fijas y 100 entradas
  aleatorias con semilla, incluidas las entradas en las que Rust nativo entra en pánico:
  `unwinding.rs` es el nuevo. El catálogo de aritmética y los 70 archivos del compilador son otras dos
  comparaciones con Rust nativo, y `exotic.rs` y `hook.rs` tienen expectativas fijas.
- Pruebas nuevas respecto a la 0.0.3: el catálogo, los archivos del compilador, un análisis que nunca
  termina, la espera de un proceso de análisis, un servidor cuyo iniciador ha desaparecido, un puerto
  ocupado en el primer arranque, las líneas de petición que se rechazan y las redirecciones, las
  funciones de biblioteca conservadas a través de ediciones y páginas, los pánicos capturados con sus
  destructores, y una página que lee el entorno o inicia un hilo.
- `uv run --no-project testctl.py full` pasó sobre el estado final, en una copia aislada. Ejecutado:
  formato y lint del programa y del paquete de fuzzing, las 45 pruebas, la ejecución aleatoria en
  profundidad con una semilla nueva (cada caso del catálogo, cada uno de los 70 archivos, y 20,000
  rondas tanto para las demás comparaciones como para las peticiones aleatorias, sin encontrar nada
  dentro de ese presupuesto), tres minutos de fuzzing del parser de HTTP (sin encontrar nada dentro
  de ese presupuesto) y `cargo package`. Tomado de una ejecución anterior: nada. Omitido: Miri y
  Loom, porque el script no encontró ningún `unsafe`, ningún atómico y ningún `UnsafeCell` en `src/`.
  Incompleto: nada. No hay ninguna planificación configurada, y la ejecución lo dice.
- Dos ejecuciones anteriores de `full` fallaron. La primera, antes de escribir los documentos, falló
  en la ejecución aleatoria en profundidad: encontró la entrada de la lista de archivos que difieren
  que el desenrollado había vuelto errónea (consulta los errores de más abajo). La segunda, sobre los
  documentos terminados, falló en el fuzzer, que había encontrado el error en la lista de su propio
  objetivo que se describe más arriba. Las pruebas habituales pasaron las dos veces. Entre la segunda
  y la última ejecución solo cambiaron esa lista, dos semillas y los documentos, y el programa que se
  compiló es el mismo, byte a byte, que el que se midió.
- El benchmark se ejecutó tres veces contra la 0.0.3 y tres veces contra la 0.1.0, por turnos, sobre
  el código que se publica. Otras nueve ejecuciones midieron los estados de la caché de páginas, tres
  ejecuciones la medición `endurance`, y dos scripts la memoria a lo largo de 100,000 preparaciones y
  con 24 páginas. El primer arranque con una carpeta de caché vacía se midió tres veces por versión, y
  la primera petición tras una pausa con 15 arranques por línea. Todas las cifras que los documentos
  citan para la 0.1.0 proceden de estas ejecuciones.
- Todos los comandos de la tabla «Qué se ejecutó realmente» del README se ejecutaron sobre el código
  final, con el crate empaquetado instalado fuera de la copia de trabajo. Una línea no se repitió:
  abrir una página en un navegador. El navegador de esa máquina no puede abrir direcciones locales.
- No se ejecutó: nada en macOS, nada en Windows, una medición de varias horas, más de cuatro clientes
  a la vez, ni fuzzing de algo que no sea el parser de HTTP.

### Publicación de la 0.1.0

Publicado el 2026-11-29: el commit `1b03fe3` con la etiqueta `v0.1.0` en el repositorio https://github.com/LEVOGNE/rusterpret, el lanzamiento de esa etiqueta y el crate `rusterpret` 0.1.0 en crates.io. Todo se subió y se publicó desde la máquina con Linux.

Después se ejecutó la instalación como la ejecuta un usuario, fuera del checkout, en Linux:

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.1.0 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 5.6 segundos y la compilación 4.2 segundos. El primer arranque del comando instalado preparó la biblioteca estándar en 14.6 segundos, un poco más que los 14.3 a 14.5 segundos medidos antes de la publicación. Después sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/vorgaenge/`: A-101 y A-103 para `/vorgaenge?status=offen`. El comando instalado tiene 902,496 bytes, un poco más que la compilación en el checkout, porque las rutas compiladas dentro de él son más largas. Con `--root`, el instalador sigue terminando con la indicación de añadir `~/.cargo/bin` al PATH, que en ese caso nombra la carpeta equivocada.
- Una actualización: la misma línea, ejecutada para un directorio que contenía `rusterpret` 0.0.3, lo reemplazó por la 0.1.0 en 4.7 segundos. El primer arranque posterior preparó de nuevo la biblioteca estándar, en 14.6 segundos. La carpeta de la 0.0.3 se quedó en la carpeta de caché junto a la nueva, con 98 MB y 100 MB.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain con el código fuente de la biblioteca estándar (1.5 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.1.0. 50 segundos en total, 4.4 segundos de compilación. El instalador de rustup avisó de que el directorio personal no era el del usuario, que es exactamente lo que hace la simulación, y siguió adelante. Una bash nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
- Un clon nuevo del repositorio pasó `cargo test` con 45 pruebas.

En la máquina no se cambió nada fuera de los directorios de esta comprobación. La misma comprobación en un Mac no es posible por ahora: no hay ningún Mac para este proyecto.

### Todavía no admitido en la 0.1.0

- Un backtrace para un pánico.
- Archivos, directorios, el entorno, procesos y sockets. Alcanzar uno de ellos se responde con 501.
- Hilos. Los atómicos, `Mutex`, `OnceLock` y `Arc` funcionan en el único hilo que tiene una petición.
  Una página que inicia un hilo se responde con 501 y el nombre `getenv`, porque esa es la primera
  función externa que la biblioteca alcanza de camino a un hilo.
- Closures `async` y un runtime procedente de un crate. `async fn`, `.await` y los futures escritos a
  mano funcionan con un ejecutor escrito en la página, como muestra `waiting.rs`.
- Estado entre peticiones. Cada petición empieza con memoria nueva, así que un `static` vuelve a tener
  su valor inicial. Un servidor nativo lo conservaría.
- Crates distintos de la biblioteca estándar. Con ellos, los scripts de compilación y las macros
  procedimentales.
- Funciones externas distintas de las de las tablas de este registro de cambios, ensamblador en línea,
  SIMD, `f16`, `f128` y los intrínsecos de fast-math.
- Detección del comportamiento indefinido. Las comprobaciones propias de la biblioteca para las
  precondiciones del código unsafe están desactivadas.
- El texto escrito con `print!` sin un fin de línea al final de una petición se pierde.
- Un reloj que nunca retrocede. `Instant` se responde a partir de la hora del sistema.
- macOS y Windows. Nada de la 0.1.0 se ha ejecutado en ninguno de los dos.

### Errores cometidos en la 0.1.0 y lo que enseñaron

- **Pidió silencio y después hizo ruido.** Para las mediciones de la 0.0.3 se pidió a la otra sesión
  del proyecto que no iniciara nada pesado. Una hora después, la misma sesión que lo había pedido
  ejecutó compilaciones y pruebas durante veinte minutos mientras la otra medía, y preguntó solo
  después. Hubo que repetir una serie entera de la otra sesión. Regla: antes de cualquier cosa que
  calcule, mirar si hay una medición en marcha y preguntar, también para una compilación de pocos
  segundos y una prueba en un solo hilo.
- **Un nombre, dos funciones.** El almacén de funciones de biblioteca traducidas usaba como clave el
  nombre del símbolo. Una función que la biblioteca solo declara y la función que la define tienen el
  mismo nombre de símbolo, a propósito, así que el manejador de pánicos se encontró bajo la clave de
  su propia declaración y se llamó a sí mismo hasta el límite de profundidad. Regla: una clave que
  representa una identidad se comprueba contra los pares que la comparten por diseño.
- **Un almacén para todos.** La primera forma del almacén era uno por proceso de análisis. Crecía con
  cada página, y cada programa cargaba con todo él. Regla: lo que se conserva se mide con muchas
  páginas distintas, no con la única página del benchmark.
- **Una lista de excepciones que sobrevivió a su motivo.** La lista de los archivos del compilador que
  no terminan como los programas nativos nombraba un archivo que necesita `catch_unwind`. El
  desenrollado llegó en la otra rama, y la prueba habitual siguió en verde, porque ejecuta uno de cada
  siete archivos y ese archivo no está entre ellos. Regla: cuando llega una capacidad, las listas de
  lo que se sabe que difiere se ejecutan completas, antes de escribir nada sobre el resultado.
- **«A mano» en una tabla de comprobaciones.** El primer texto sobre el desenrollado decía que la
  línea del hook de pánico en el log se había comprobado a mano, y las respuestas de una página que
  lee el entorno y de una que inicia un hilo solo se ejecutaron para el README. La regla de la 0.0.3
  dice que una frase que promete un comportamiento tiene una prueba. Ahora las tres son pruebas.
  Regla, más estricta: «a mano» en una lista de comprobaciones es una tarea, no una comprobación.
- **Un marcador de posición en un documento ya incluido en un commit.** El documento de trabajo se
  incluyó en un commit con un marcador de posición donde aún había que medir un número, y la sesión
  que lo escribió se quedó en silencio antes de la medición. Regla: un número que aún no se ha medido
  se escribe como una frase que lo dice. La prueba de los documentos rechaza ahora un marcador de
  posición que se haya quedado en alguno de ellos.
- **Dos sesiones, una versión.** Una sesión había preparado la 0.1.0 y se detuvo con dos archivos
  cambiados y sin commit. La otra recogió los cambios en un commit propio, con un mensaje que dice de
  dónde vienen, y construyó el lanzamiento a partir de ambas. Regla: una sesión hace commit de lo que
  tiene antes de iniciar una medición larga, para que lo que deja atrás sea un commit y no una copia
  de trabajo.
- **Una comparación en el perfil equivocado.** Dos pruebas de comparación se ejecutaron con
  `--release` y fallaron: la referencia nativa había dado la vuelta donde el intérprete entró en
  pánico por un desbordamiento, porque el perfil release no tiene comprobaciones de desbordamiento.
  El intérprete no tenía ningún fallo. Regla: las pruebas se ejecutan en el perfil que nombra el
  documento de trabajo, y el documento de trabajo dice ahora por qué.
- **Un oráculo que contradecía una prueba.** La lista del objetivo de fuzzing que dice qué archivos
  se pueden entregar se escribió a partir de una idea de lo que significa «oculto». Una prueba de la
  0.0.1 dice lo que significa, y dice otra cosa. Hicieron falta 37 millones de entradas hasta que el
  fuzzer pidió el único archivo en el que las dos difieren, una hora antes de la publicación
  prevista. Regla: el oráculo de un objetivo de fuzzing se compara con las pruebas existentes del
  mismo comportamiento antes de ejecutarlo.
- **Una espera que se encontró a sí misma.** Las mediciones debían empezar cuando terminara una
  ejecución de fuzzing de otro proyecto en la misma máquina. El comando que esperaba buscaba un
  proceso por una parte de su línea de comandos, y esa parte estaba también en la línea de comandos
  del comando que esperaba, así que habría esperado para siempre. Se notó a los diez minutos, antes de
  que terminara la otra ejecución. Es el cuarto error de esta clase en el proyecto. Regla: un comando
  nunca busca procesos por un texto que su propia línea de comandos contiene.
- **Un comando que terminó su propia shell.** Una medición sobrante se terminó por una parte de su
  línea de comandos. El patrón coincidía también con la shell que ejecutaba el comando. La shell
  terminó con ella, y los pasos siguientes nunca se ejecutaron. La regla existía para los servidores y
  no se aplicó a las pruebas. Regla: un proceso se termina por su número, y el número sale de una
  búsqueda que no puede encontrarse a sí misma.
- **Procesos que sobrevivieron a su prueba.** La medición mantiene ocupados todos los procesadores
  con 32 procesos pequeños. Cuando la prueba se terminó desde fuera, siguieron en marcha, y la
  siguiente medición se habría ejecutado en una máquina ocupada sin decirlo. Un servidor cuya prueba
  se terminaba desde fuera se quedaba del mismo modo. Ahora cada uno de los procesos de carga
  comprueba que su proceso padre sigue existiendo. Y las pruebas retienen la entrada estándar del
  servidor que inician: con `RUSTERPRET_TETHER` definida, el servidor termina cuando esa entrada se
  cierra, lo que ocurre en cuanto la prueba desaparece, termine como termine. Una prueba cubre ambas
  cosas, un servidor atado y uno que sigue sirviendo tras cerrarse su entrada.
- **Un archivo copiado llevaba otro cambio.** Un cambio se comprobó en una copia separada del último
  commit. Se copió allí un archivo entero desde la carpeta compartida, y trajo consigo un número de
  versión que otra sesión acababa de subir. La comprobación falló por la razón equivocada. Regla: un
  cambio llega a una copia de prueba como un parche de sus propias líneas, nunca como la copia de un
  archivo.
- **Dos columnas que dependían de los vecinos.** La tabla de la medición de memoria tuvo primero una
  columna para el tamaño proporcional del árbol de procesos y luego otra para su tamaño privado.
  Ambas cambiaban con lo que hacían otros procesos de la máquina, aunque los procesos medidos hacían
  el mismo trabajo: entre dos lecturas la primera cayó de 169 a 120 MiB, y la segunda subió de 64 a
  108 MiB. Ambas cuentan páginas de la biblioteca del compilador, y que una de esas páginas cuente
  como compartida depende de quién más tenga abierto el archivo. La columna contiene ahora la
  memoria anónima, la que los procesos medidos han reservado por sí mismos.
- **Una ventaja que era la caché de páginas.** La primera comparación de la rama de refuerzo sola,
  que no cambia nada en una preparación, la mostró dos milisegundos más rápida que la 0.0.3 en cada
  preparación, en tres ejecuciones de tres. No era la rama. La biblioteca de una compilación se había
  escrito minutos antes y la de la otra se había leído de nuevo del disco tras un reinicio, y Linux
  sirve las dos de forma distinta. Una copia nueva de cualquiera de las dos bibliotecas hizo que
  ambas compilaciones fueran igual de rápidas, y expulsar una biblioteca de la caché de páginas
  volvió lenta a su compilación. Regla: antes de comparar dos compilaciones, sus bibliotecas
  preparadas se llevan al mismo estado, y una diferencia que no tiene causa en el código se desmonta
  antes de ponerla por escrito.
- **Documentos escritos dos veces.** La sesión que reforzó la base había redactado su parte del
  registro de cambios y de los benchmarks, en los seis idiomas, fuera del repositorio. La sesión que
  unió las ramas leyó los commits y no esos borradores. Escribió los documentos de nuevo, los hizo
  traducir de nuevo y encontró los borradores una hora antes de la publicación. Cinco de las
  lecciones de arriba, dos datos sobre el catálogo y una medición se tomaron de ellos en ese momento.
  Regla: lo que una sesión prepara para una versión se incluye en un commit en su rama, también
  cuando no está terminado, y una sesión que recoge un trabajo lee primero las notas de la otra.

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
