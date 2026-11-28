<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · **Español** · [Français](../fr/README.md) · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

**Guarda. Recarga. Mira.** Rust normal que responde en el navegador en cuanto guardas el archivo.

Rusterpret es un intérprete de Rust con su propio servidor HTTP. Escribes un archivo `.rs` normal, lo
guardas y abres una dirección. Rusterpret deja que el front end real del compilador de Rust analice el
archivo y compruebe sus tipos y sus préstamos, después ejecuta el resultado él mismo y devuelve la
respuesta. Cambia el archivo, recarga, y responde el código nuevo. El proceso del servidor nunca se
reinicia y no hay ninguna compilación de por medio. Una carpeta con archivos así es un sitio web:
páginas escritas en Rust que responden con HTML, junto a archivos normales.

## Instalación

Un solo comando:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

Eso es todo. El script prepara todo lo que necesita Rusterpret:

- Si Rust todavía no está instalado, primero lo instala con el instalador oficial de
  [rustup.rs](https://rustup.rs). Ese instalador añade `~/.cargo/bin` al PATH de las terminales
  nuevas.
- Descarga la toolchain exacta de Rust sobre la que está construido Rusterpret (de 1.0 a 1.4 GB en
  disco, una sola vez). El Rust que ya tengas se queda como está. En una máquina sin Rust esta
  toolchain pasa además a ser la predeterminada, y `rustup default stable` lo cambia en cualquier
  momento.
- Compila el comando `rusterpret`, lo que tarda unos segundos.

En un Mac, el script comprueba primero si están las Command Line Tools de Xcode, que todo programa de
Rust necesita para enlazar. Si faltan, se detiene antes de descargar nada e indica el comando que las
instala. En Linux comprueba del mismo modo si hay un compilador de C (`cc`), porque Rust lo usa como
enlazador. Si el script tuvo que instalar Rust, abre después una terminal nueva para que se encuentre
el comando `rusterpret`.

Si prefieres escribirlo por tu cuenta, estos son los dos comandos que ejecuta el script una vez que
Rust está instalado:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.0.2
```

Rusterpret 0.0.2 está probado en Linux sobre x86_64. La 0.0.1 se probó en macOS con Apple Silicon, y la
0.0.2 todavía no se ha ejecutado en un Mac. Windows todavía no se admite.

## Tu primera página

Crea un archivo `hello.rs`:

```rust
pub fn run() -> i32 {
    6 * 7
}
```

Inicia Rusterpret con él:

```console
$ rusterpret serve hello.rs
rusterpret 0.0.2 serving hello.rs
http://127.0.0.1:8787/
```

Abre http://127.0.0.1:8787/ en tu navegador. Muestra `42`.

Ahora cambia `6 * 7` por `6 * 8`, guarda el archivo y recarga la página. Muestra `48`. No has
reiniciado nada ni has compilado nada.

## Un ejemplo algo más grande

El repositorio contiene `examples/calculator.rs`:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> i32 {
    let x = 8;
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ rusterpret serve ./examples/calculator.rs
$ curl http://127.0.0.1:8787/
16
```

Cambia `let x = 8;` por `let x = 9;`, guarda, y la siguiente petición devuelve `18`.

### Un valor desde la dirección

Si `run` recibe un parámetro, el valor viene de la dirección:

```rust
pub fn run(x: i32) -> i32 {
    if x < 0 { 0 } else { double(x) }
}
```

```console
$ curl 'http://127.0.0.1:8787/?x=7'
14
$ curl 'http://127.0.0.1:8787/?x=-1'
0
$ curl http://127.0.0.1:8787/
Parameter x is missing: `run` takes `x: i32`. Example: /?x=7
```

`/run` es un segundo nombre para `/`, así que `/run?x=7` también funciona.

## Un sitio web a partir de una carpeta

Dale a Rusterpret una carpeta en lugar de un archivo, y cada archivo `.rs` que contenga se convierte en
una página. Una página cuyo `run` devuelve texto responde con HTML. Todos los demás archivos se entregan
tal como están.

El repositorio contiene `examples/site/`:

| Archivo | Dirección | Qué es |
| --- | --- | --- |
| `index.rs` | `/` | la página de inicio, escrita en Rust |
| `double.rs` | `/double?x=21` | una página que devuelve un número |
| `about.html` | `/about` | una página HTML estática |
| `favicon.svg`, `manifest.webmanifest` | `/favicon.svg`, `/manifest.webmanifest` | se entregan tal como están |

La página de inicio construye su HTML con `format!`. `page` es una función del mismo archivo que
envuelve el cuerpo en un documento HTML completo:

```rust
fn double(x: i32) -> i32 {
    x * 2
}

pub fn run() -> String {
    let x = 21;
    let body = format!(
        "  <h1>Hello from Rust</h1>
  <p>{x} doubled is {}.</p>
  <p><a href=\"/about\">About</a> · <a href=\"/double?x={x}\">The number alone</a></p>",
        double(x)
    );
    page("Rusterpret", &body)
}
```

```console
$ rusterpret serve ./examples/site
$ curl 'http://127.0.0.1:8787/double?x=21'
42
```

Abre http://127.0.0.1:8787/ en tu navegador. Muestra "21 doubled is 42." Cambia `let x = 21;`,
guarda y recarga.

### Cómo encuentra una dirección su archivo

| Dirección | Responde |
| --- | --- |
| `/` | `index.rs`, si no `index.html` |
| `/about` | `about.rs`, si no `about.html` |
| `/blog/` | `blog/index.rs`, si no `blog/index.html` |
| `/blog`, si `blog` es una carpeta | redirección (301) a `/blog/` |
| `/favicon.svg` | el archivo `favicon.svg`, tal como está |

- Si existen a la vez `about.rs` y `about.html`, responde el programa. La respuesta nombra el archivo
  oculto en `X-Rusterpret-Hidden` y el registro del servidor indica qué archivo tiene prioridad.
- Cada página se prepara y se guarda en caché por separado. `?x=` funciona en todas las páginas cuyo
  `run` recibe `x`.
- Los archivos `.rs` nunca se entregan como archivos, ni siquiera como `/index.rs`. No se entregan los
  archivos y carpetas cuyo nombre empieza por un punto, ni nada a lo que apunte un enlace simbólico
  fuera de la carpeta.
- El tipo de contenido sigue a la extensión: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG,
  JPEG, GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, y si no
  `application/octet-stream`. Los archivos se transmiten en flujo, no se cargan en memoria.
- El HTML se envía con `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'`: una
  página puede cargar estilos, scripts e imágenes del mismo servidor y nada más. Todas las demás
  respuestas reciben `default-src 'none'`.

## La idea

Algunos lenguajes se ganaron su lugar en la web por ser inmediatos. Pones un archivo en un servidor,
lo pides y se ejecuta. Cambias una línea, recargas y el cambio está ahí. Otros se lo ganaron por no
pedirle al visitante nada más que un navegador. Rust nunca ha dado esa sensación: entre guardar y ver
siempre ha habido una compilación.

Rusterpret es un intento de darle a Rust ese ritmo y conservar lo mejor de ambos mundos. Sigues
escribiendo Rust normal. Cada petición ejecuta código que ha pasado por el parser real, el comprobador
de tipos real y el borrow checker real. Y la distancia entre una idea y un resultado visible se reduce
a guardar y recargar. Un visitante no necesita nada más que un navegador.

Esta es la versión 0.0.2. La 0.0.1 fue el primer camino completo desde un archivo `.rs` real hasta una
respuesta en el navegador, para una parte deliberadamente diminuta del lenguaje. La 0.0.2 hace que ese
camino sea correcto y fiable y no añade nada al lenguaje. Es una base sobre la que construir en
abierto, todavía no una herramienta sobre la que construir.

## Qué puede ejecutar la 0.0.2

Rusterpret 0.0.2 interpreta **un único archivo fuente por página**.

| Área | Admitido en la 0.0.2 |
| --- | --- |
| Tipos | `i32`, `bool`, texto (`&str`, `String`), tuplas de estos, referencias a variables locales |
| Ítems | funciones (también anidadas), ítems `const` |
| Expresiones | literales, constantes, variables locales (también `mut` y shadowing), `+`, `-`, `*`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `\|\|` |
| Texto | `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `to_string` sobre `i32`, `bool` y texto, `+ &str`, `==` y `!=` sobre texto, `format!` con `{}`, `{x}`, `{0}` y `{{ }}` |
| Flujo de control | `if` / `else`, `return` anticipado |
| Llamadas | llamadas directas a funciones no genéricas del mismo archivo, recursión incluida |
| Punto de entrada | `pub fn run()` o `pub fn run(x: i32)`, que devuelve `i32`, `String` o `&'static str` |
| Resultados | un `i32` como texto plano, texto como HTML |

También funcionan, porque se compilan a las mismas operaciones, y están cubiertos por pruebas:
`while`, `loop` con `break`, `match` sobre `i32` y `bool` (literales, rangos, `_`), funciones sin
valor de retorno.

Todo lo demás se **notifica de forma explícita** en lugar de ejecutarse mal. La respuesta es HTTP 501
con la posición y la construcción, por ejemplo:

```console
$ curl http://127.0.0.1:8787/
rusterpret: hello.rs is valid Rust, but it goes beyond what this version can run.

Not supported yet:
  line 3, column 5: division (`/`)

Version 0.0.2 interprets one source file per page with functions, i32, bool, text (`&str` and `String`), tuples, references to local variables, constants, local variables, `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. A page returns `i32` (sent as plain text) or text (sent as HTML).
```

Todavía no se admiten, entre otros: `/`, `%`, `-` y `!` unarios, operadores de bits y de
desplazamiento, `as`, todos los demás tipos (otros enteros, flotantes, `char`, arrays, slices),
structs, enums, traits, impls, módulos, statics, genéricos, closures, bucles `for`, macros como
`println!` y `assert!`, formatos distintos de `{}` (por ejemplo `{:?}` o `{:x}`) y llamadas a la
biblioteca estándar distintas de las funciones de texto de arriba. Un segundo archivo fuente por
página (`mod other;`, `include!`) se rechaza.

## Cómo funciona

1. Rusterpret lee el archivo de la página pedida y guarda una instantánea de su contenido.
2. El front end del compilador de Rust se ejecuta en un proceso de análisis aparte que Rusterpret
   inicia y mantiene: análisis sintáctico, comprobación de tipos, comprobación de préstamos. Rusterpret
   enlaza el compilador como biblioteca (`rustc_driver`). No se genera código objeto.
3. El proceso de análisis le pide al compilador el MIR tipado de cada función.
4. El MIR se traduce a una representación pequeña que pertenece a Rusterpret: asignaciones, aritmética
   comprobada, comparaciones, tuplas, referencias, saltos, bifurcaciones, llamadas, operaciones de
   texto y retornos. El proceso de análisis la envía de vuelta al servidor.
5. El intérprete propio de Rusterpret ejecuta esa representación dentro del servidor: un marco de
   llamada por cada llamada, bloques básicos, variables locales.
6. El resultado se envía como respuesta HTTP: un número como texto plano, el texto como HTML.

Para el código del usuario, el servidor nunca ejecuta `cargo run`, nunca inicia un programa nativo
generado y nunca usa Miri. Las constantes con nombre las evalúa el front end del compilador mientras
se prepara el archivo.

### Recarga en vivo

En cada petición, Rusterpret lee el archivo de la página y compara su contenido con el último que
preparó para ese archivo. Solo se vuelve a preparar el contenido nuevo. Las instrucciones preparadas se
reutilizan en todas las peticiones siguientes. Un archivo roto o no admitido se recuerda del mismo
modo, así que no se analiza de nuevo en cada petición.

Cada página se prepara por separado. Mientras se analiza una página, las páginas ya preparadas siguen
respondiendo, y las peticiones del mismo contenido nuevo esperan una única preparación compartida.

Cinco cabeceras de respuesta lo hacen visible:

| Cabecera | Significado |
| --- | --- |
| `X-Rusterpret-Version` | contador de contenidos de archivo preparados desde que se inició el servidor |
| `X-Rusterpret-Prepared` | `fresh` si esta petición preparó el contenido, `shared` si esperó la preparación de otra petición, `reused` en caso contrario |
| `X-Rusterpret-Error` | el tipo de fallo: `diagnostic`, `unsupported`, `runtime` o `compiler`. Ausente si no hubo fallo |
| `X-Rusterpret-Steps` | pasos del intérprete ejecutados en esta petición |
| `X-Rusterpret-Hidden` | el archivo `.html` que oculta un archivo `.rs` del mismo nombre |

### Respuestas

| Situación | Estado | Cuerpo |
| --- | --- | --- |
| Número | 200 | el número como texto plano, por ejemplo `16` |
| Texto | 200 | el texto como HTML |
| Otro archivo de una carpeta | 200 | el archivo, con el tipo de su extensión |
| Carpeta sin `/` final | 301 | `Location` con la `/` |
| `x` repetido o que no es un `i32`, o ausente aunque `run` lo recibe | 400 | qué falla en `x` |
| Ninguna página ni archivo para la dirección, un fuente `.rs`, un archivo oculto | 404 | qué archivos se buscaron |
| Un método distinto de `GET` | 405 | `Allow: GET` |
| Cabecera de la petición empezada pero incompleta tras 5 segundos | 408 | aviso breve |
| Cabecera de la petición de más de 8 KiB | 431 | aviso breve |
| El archivo no compila | 500 | el diagnóstico del compilador, sin cambios |
| Error en tiempo de ejecución (desbordamiento de `i32`, límite alcanzado) | 500 | función y causa |
| Archivo no legible | 500 | el motivo |
| Rust válido fuera de la parte admitida | 501 | posición y construcción |
| El proceso de análisis falló (pánico del compilador, aborto, proceso matado) | 503 | qué ocurrió. La siguiente petición inicia un nuevo proceso de análisis |

Una conexión que nunca envía nada se cierra sin respuesta. Los navegadores abren conexiones así por
adelantado.

Tras una corrección, la misma dirección vuelve a funcionar sin reiniciar. Un fallo del proceso de
análisis nunca termina el servidor: las páginas preparadas siguen respondiendo, y el contenido que
falló lo vuelve a analizar la siguiente petición.

### Errores en tiempo de ejecución y límites

La aritmética se comprueba exactamente igual que en una compilación de Rust en modo debug. Un
desbordamiento termina la petición, no el servidor:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32
```

Cada petición puede ejecutar como máximo 10,000,000 de pasos, anidar como máximo 1,000 llamadas y
mantener como máximo 64 MiB de texto y tuplas. Un programa descontrolado se detiene con un mensaje
claro y el servidor sigue disponible. El límite de pasos se alcanza al cabo de 100 a 110 ms en la
máquina de pruebas con Linux de la 0.0.2 y al cabo de unos 28 ms en el Mac de la 0.0.1.

## Línea de comandos

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>]
```

Sin carpeta ni archivo se sirve la carpeta actual.

El servidor solo escucha en `127.0.0.1`. El puerto por defecto es `8787`. Con `--port 0`, el sistema
elige un puerto libre y Rusterpret lo imprime.

## Requisitos en detalle

Rusterpret usa partes internas del compilador, así que necesita una toolchain nightly exacta con dos
componentes adicionales. El instalador se encarga de ello. Los detalles:

| Requisito | Valor |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Componentes | `rustc-dev` (el compilador como biblioteca), `llvm-tools` (sin él, el enlazado falla con `ld: library 'LLVM' not found`) |
| Espacio en disco | 1.0 GB para la toolchain en macOS, 1.4 GB en Linux |
| Enlazador | el enlazador del sistema: en macOS el de las Command Line Tools de Xcode (`xcode-select --install`), en Linux un compilador de C `cc` (en Debian y Ubuntu, el de `build-essential`) |
| Plataforma probada | 0.0.2: Ubuntu 26.04 sobre x86_64 (`x86_64-unknown-linux-gnu`). 0.0.1: macOS 27 con Apple Silicon (`aarch64-apple-darwin`) |

El programa compilado encuentra las bibliotecas del compilador de esa toolchain mediante un rpath que
establece `build.rs`, así que la toolchain debe seguir instalada. Tu toolchain normal de Rust no se
modifica. Una toolchain estable no puede compilar Rusterpret y se detiene con
`error[E0463]: can't find crate for rustc_driver`.

## Desde el código fuente

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

Dentro de la copia de trabajo, `rustup toolchain install` lee `rust-toolchain.toml` e instala
exactamente lo necesario. `cargo install --path .` instala el comando `rusterpret` desde la copia de
trabajo.

## Qué se ejecutó realmente

Todos los comandos de esta tabla se ejecutaron en la máquina de pruebas con Linux antes de publicar la
0.0.2. Esa máquina mantiene libre el puerto 8787 para otros trabajos, así que cada `serve` se ejecutó
allí con `--port` y otro puerto, y cada `curl` consultó ese puerto:

| Comando | Resultado |
| --- | --- |
| `rustup toolchain install` en la copia de trabajo | instala `nightly-2026-11-14` con los componentes de `rust-toolchain.toml` |
| `cargo build --release` | 1.9 s desde un directorio target limpio, binario de unos 403 KB |
| `cargo run --release -- serve ./examples/calculator.rs` | sirve en `127.0.0.1` y responde `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | lo mismo, sin cargo |
| `cargo install --path . --root <directory>` y después `rusterpret serve ./examples/calculator.rs` | el comando instalado sirve en `127.0.0.1` y responde `16` |
| `cargo package` y después, fuera de la copia de trabajo, `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | el crate, tal como se publica, se instala y sirve |
| la misma instalación con la toolchain estable | falla como se describe más arriba |
| `rusterpret serve hello.rs` y después `curl http://127.0.0.1:8787/` | `42`, y `48` tras cambiar `6 * 7` por `6 * 8` |
| `curl http://127.0.0.1:8787/` con `examples/calculator.rs` | `16`, y `18` tras cambiar `let x = 8;` por `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'` y `?x=-1` con `run(x: i32)` | `14` y `0` |
| `rusterpret serve ./examples/site` y después `curl` sobre `/`, `/about` y `/double?x=21` | la página de inicio con `21 doubled is 42.`, la página estática como HTML, `42` |
| `let x = 21;` cambiado por `let x = 50;` en `index.rs` | `50 doubled is 100.` en la siguiente petición |
| abrir la dirección en un navegador, editar el archivo, recargar | no se repitió para la 0.0.2, porque el navegador de la máquina de pruebas no puede abrir direcciones locales. Última ejecución con la 0.0.1 en el Mac |
| `cargo test` | 29 pruebas superadas |
| `cargo test --release --test acceptance benchmark -- --ignored --nocapture` | las mediciones de `BENCHMARKS.md` |
| `uv run --no-project testctl.py full` | formato, lint, pruebas, ejecución aleatoria en profundidad y empaquetado superados |

El instalador de una línea y la instalación desde crates.io solo se pueden ejecutar cuando una versión
ya es pública. Esa comprobación es el último paso de cada lanzamiento, y su resultado se anota en el
registro de cambios. El camino para una máquina sin Rust se ejecutó con un directorio personal vacío,
para no cambiar nada en la máquina de pruebas. Su resultado también está en el registro de cambios.

## Pruebas y contribuciones

```console
$ cargo test
```

Las pruebas inician el servidor real, envían peticiones HTTP reales y comparan las respuestas con
**Rust compilado de forma nativa**: los mismos archivos `.rs` que Rusterpret interpreta se compilan
también dentro del programa de pruebas, y ambos deben coincidir para entradas fijas, valores límite y
entradas aleatorias con semilla. Donde Rust nativo entra en pánico por un desbordamiento, Rusterpret
debe responder con un error de desbordamiento. Las páginas que devuelven texto deben coincidir carácter
por carácter.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) explica cómo preparar una copia de trabajo, cómo están
organizadas las pruebas, qué reglas sigue el código y cómo se hace un lanzamiento.

## Documentos

- [`CHANGELOG.md`](CHANGELOG.md): qué contiene cada versión, las decisiones que hay detrás y lo que se aprendió
- [`BENCHMARKS.md`](BENCHMARKS.md): todas las mediciones, con método y máquina
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md): desarrollo, pruebas, reglas, lanzamientos (solo en inglés)

Este README, el registro de cambios y los benchmarks se mantienen en seis idiomas: inglés, alemán,
español, francés, turco y árabe. Los mensajes del propio programa y los diagnósticos del compilador
están en inglés.

## Límites conocidos de la 0.0.2

- Un único punto de entrada por página con un parámetro como máximo, `x: i32`. Una página solo responde
  con el valor que devuelve `run`: sin códigos de estado, cabeceras ni cookies propios, y sin
  formularios, porque solo se acepta `GET`.
- Un archivo se comprueba cuando llega una petición. No hay ningún observador en segundo plano.
- Solo se conserva el contenido más reciente de cada página. Volver a un contenido anterior hace que se
  prepare de nuevo.
- Un hilo por conexión, sin keep-alive. Es un servidor de desarrollo para una sola máquina.
- Un análisis que nunca termina no se detiene. La petición que lo inició espera, las demás páginas
  responden.
- La instalación necesita el gestor de toolchains de Rust y de 1.0 a 1.4 GB para la toolchain fijada.

## Licencia

Rusterpret se distribuye bajo cualquiera de estas dos licencias

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

a tu elección.

Salvo que indiques explícitamente lo contrario, toda contribución que envíes de forma intencionada
para su inclusión en Rusterpret, según se define en la licencia Apache-2.0, quedará bajo la doble
licencia indicada arriba, sin términos ni condiciones adicionales.
