# Registro de cambios

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · **Español** · [Français](../fr/CHANGELOG.md) · [Türkçe](../tr/CHANGELOG.md) · [العربية](../ar/CHANGELOG.md)

La memoria de desarrollo de Rusterpret. Recoge qué contiene cada versión y también por qué está
construido como está: las decisiones con sus motivos, las medidas de seguridad, los errores cometidos
por el camino y lo que se aprendió de ellos. La versión más reciente va primero. Las fechas tienen el
formato `YYYY-MM-DD`.

Las mediciones van en [`BENCHMARKS.md`](BENCHMARKS.md).

---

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

- El instalador de una línea del README, descargado de GitHub, instaló `rusterpret` 0.0.1 desde crates.io en un directorio vacío (`--root`). La toolchain ya estaba en la máquina. La ejecución completa tardó 7 segundos y la compilación 5,4 segundos. El comando instalado sirvió un `hello.rs` nuevo: `42`, y `48` tras cambiar `6 * 7` por `6 * 8`. También sirvió `examples/site/`: la página de inicio con `21 doubled is 42.` y `42` para `/double?x=21`.
- En una máquina sin Rust, simulada con un directorio personal vacío y un entorno mínimo: la misma línea instaló rustup 1.29.3, después la toolchain (1,0 GB), que rustup convirtió en la predeterminada, y después `rusterpret` 0.0.1. 113 segundos en total, casi todo la descarga, 6,1 segundos de compilación. Una zsh nueva en ese directorio personal encontró `rusterpret`, y `hello.rs` respondió `42` y luego `48`.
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
