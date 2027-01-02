<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · **Español** · [Français](../fr/README.md) · [Türkçe](../tr/README.md) · [العربية](../ar/README.md)

<p align="center">
  <img src="../demo.gif" alt="Playground de Rusterpret: el compilador informa de un error de tipos en la vista previa, se corrige la línea 2 y la página muestra Total: 42" width="900">
</p>

## Usar con Codex o Claude Code

Un asistente puede escribir una página en Rust con Rusterpret, leer lo que el compilador dice de
ella, corregirla y ejecutarla, mientras tú ves el resultado en tu navegador.
[Instala Rusterpret](#instalación) primero. Después abre un terminal en una carpeta vacía e inicia
uno de los dos clientes con Rusterpret como su servidor MCP para esta carpeta:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

Los dos comandos dan al cliente el servidor solo para esta sesión; `codex mcp add` y
`claude mcp add` lo escribirían en la configuración del cliente. El servidor vive lo que dura la
sesión, y sirve la carpeta también a tu navegador, en un puerto libre de `127.0.0.1` que elige el
sistema. El asistente recibe la dirección de Rusterpret y te la dice. Dale este prompt:

```text
Use the Rusterpret tools to create index.rs with this page:

pub fn run() -> String {
    let total: i32 = "42";
    format!("<h1>Rusterpret</h1><p>Total: {total}</p>")
}

Request / and show me what the compiler says. Then change line 2 to
let total: i32 = 6 * 7;
request / again, and tell me the address where I can see the page in my browser.
```

Esto se ejecutó el 2026-12-04 en un MacBook con Apple M5 Max y macOS 27.0.1, con el código de esta
versión, en la interfaz interactiva de Codex CLI 0.174.0 y de Claude Code 2.1.336. Cada cliente
escribió `index.rs`, recibió el estado 500 con `error[E0308]: mismatched types` en
`index.rs:2:22`, cambió la línea 2, recibió el estado 200 y nombró la dirección. Un navegador
mostró allí el diagnóstico y después "Total: 42". El registrador de la ejecución fijó el puerto en
29480, porque la máquina solo permitía a esa ejecución un rango fijo de puertos.

Codex preguntó antes de cada llamada a una herramienta que cambia archivos o ejecuta una página,
aquí `write` y `get` ("Allow the rusterpret MCP server to run tool "write"?"), y no antes de
`about`, que solo lee. Mientras arrancaba el servidor, recorrió la carpeta con su propia shell sin
preguntar. Claude Code pregunta según el modo de permisos que configures: en su modo por defecto
preguntó "Do you want to proceed?" antes de cada llamada a una herramienta de Rusterpret, también
antes de `about`, y en su modo automático no preguntó nada.

El primer arranque prepara la biblioteca estándar, una vez. Con la carpeta de caché vacía, las
herramientas llegaron a Codex 14.9 s y a Claude Code 12.1 s después del arranque del cliente en ese
MacBook, y los dos clientes las esperaron. Codex 0.174.0 arrancó el servidor una segunda vez
mientras esperaba, y el segundo proceso encontró la biblioteca que el primero había preparado. En
Linux la preparación tarda unos 15 s, y allí todavía no se ha ejecutado ningún cliente. Cómo se
ejecutaron los clientes está en
[`research/2026-12-04-clients/`](../../research/2026-12-04-clients/mac-acceptance.txt).

**Guarda. Recarga. Mira.** Rust normal que responde en el navegador en cuanto guardas el archivo.

Rusterpret es un intérprete de Rust con su propio servidor HTTP. Escribes un archivo `.rs` normal, lo
guardas y abres una dirección. Rusterpret deja que el front end real del compilador de Rust analice el
archivo y compruebe sus tipos y sus préstamos, después ejecuta el resultado él mismo y devuelve la
respuesta. Cambia el archivo, recarga, y responde el código nuevo. El proceso del servidor nunca se
reinicia y no hay ninguna compilación de por medio. Una carpeta con archivos así es un sitio web:
páginas escritas en Rust que responden con HTML, junto a archivos normales.

Lo que haces a mano también lo puede hacer un programa: Rusterpret tiene un servidor MCP para
asistentes y una API HTTP para scripts, consulta [MCP y API](#mcp-y-api). Y `rusterpret playground`
pone un editor y una vista previa de una página uno junto a otro en el navegador, consulta
[Un playground en el navegador](#un-playground-en-el-navegador).

## Instalación

Un solo comando:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

Eso es todo. El script prepara todo lo que necesita Rusterpret:

- Si Rust todavía no está instalado, primero lo instala con el instalador oficial de
  [rustup.rs](https://rustup.rs). Ese instalador añade `~/.cargo/bin` al PATH de las terminales
  nuevas.
- Descarga la toolchain exacta de Rust sobre la que está construido Rusterpret (de 1.0 a 1.5 GB en
  disco, una sola vez). El Rust que ya tengas se queda como está. En una máquina sin Rust esta
  toolchain pasa además a ser la predeterminada, y `rustup default stable` lo cambia en cualquier
  momento.
- Compila el comando `rusterpret`, lo que tarda unos segundos.

La primera vez que se inicia, `rusterpret` prepara la biblioteca estándar para interpretarla. Eso
tarda unos 15 segundos, una sola vez, y no necesita red. Desde la 0.1.29 hay dos bibliotecas
preparadas de unos 101 MB cada una: una para `rusterpret serve` sin la interfaz y otra, cuyos
archivos nombran la toolchain por el marcador `<toolchain>`, para la interfaz para programas
(`--api`, `rusterpret mcp`, el playground). Una máquina que usa ambos caminos guarda las dos, y el
primer arranque en el segundo camino prepara la segunda, de nuevo unos 15 segundos. Los 15 segundos
son los de la máquina Linux de las mediciones; en un Mac con Apple Silicon, tres primeros arranques
seguidos tardaron 7.4, 8.1 y 8.5 segundos con la 0.1.42.

En un Mac, el script comprueba primero si están las Command Line Tools de Xcode, que todo programa de
Rust necesita para enlazar. Si faltan, se detiene antes de descargar nada e indica el comando que las
instala. En Linux comprueba del mismo modo si hay un compilador de C (`cc`), porque Rust lo usa como
enlazador. Si el script tuvo que instalar Rust, abre después una terminal nueva para que se encuentre
el comando `rusterpret`.

Si prefieres escribirlo por tu cuenta, estos son los dos comandos que ejecuta el script una vez que
Rust está instalado:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.49
```

`rusterpret --version` o `-V` muestra la versión instalada, por ejemplo `rusterpret 0.1.49`; hasta
la 0.1.17 mostraba en su lugar la ayuda de uso.

Rusterpret 0.1.49 está probado en Linux sobre x86_64. Sus pruebas se ejecutan también con la
biblioteca estándar de macOS con Apple Silicon, interpretada en Linux. En un MacBook con Apple M5
Max y macOS 27.0.1, el agente «Rusterpret Debugger» instaló la 0.1.7 con el instalador de este
README, tomado de la etiqueta `v0.1.7`, sirvió la primera página y su cambio, y ejecutó las pruebas:
dos de ellas fallaron. La 0.1.8 cambia el servidor y la prueba para ambas, y en el mismo MacBook la
0.1.8 publicada se instaló con el mismo instalador, sirvió la primera página y su cambio, y pasó las
80 pruebas. El código y las pruebas de la 0.1.9 pasaron las 84 pruebas en el mismo MacBook después
de que se publicara la 0.1.9, y la 0.1.10 publicada pasó allí su instalación, su primera página y su
cambio, las 88 pruebas y el ejemplo de guardado. La 0.1.11 publicada pasó allí su instalación, su
primera página y su cambio, 86 de sus 90 pruebas y el ejemplo de guardado; el agente dejó fuera las
cuatro pruebas que sustituyen una carpeta mientras se ejecuta una llamada, así que no se han
ejecutado en un Mac. Antes de que se publicara la 0.1.12, su código pasó allí 86 de sus 93 pruebas
como el candidato `714fb6c`, con las siete pruebas que sustituyen una carpeta mientras se ejecuta
una llamada o una lectura dejadas fuera de la misma manera. Antes de que se publicara la 0.1.13, su
código pasó allí 94 de sus 106 pruebas como el candidato `aa1e014`: el agente dejó fuera las mismas
siete pruebas y tres que intentan leer fuera de la carpeta servida o la sesión de otro visitante, y
las dos pruebas de una sesión detrás de una máquina virtual solo se ejecutan en Linux. La página del
playground se comprobó allí en Chromium 158. Antes de que se publicara la 0.1.14, la sección para
asistentes superó allí sus ejecuciones como el candidato `45d925e`, antes de unirse al playground de
la 0.1.13, y 87 de sus 98 pruebas: el agente dejó fuera las mismas siete pruebas, dos en las que una
página intenta sortear el límite de la carpeta servida y dos que arrancan el servidor en un puerto
que elige el sistema, lo que esa máquina no permitía. El código unido de la 0.1.14 y el código de la
0.1.15 y la 0.1.16 solo se ejecutaron en Linux antes de su publicación, porque la máquina de la
comprobación no estaba disponible. Tras su publicación, la 0.1.17 se instaló desde crates.io con
`--locked` en el mismo MacBook, su primer cambio dio 1 y luego 3 como `cargo run`, y 217 de sus 226
pruebas pasaron allí: cuatro fallaron porque esperaban el lado nativo de Linux, que la 0.1.18
plantea por plataforma, y 5 se ignoraron. Después de su publicación, la 0.1.18 se instaló desde
crates.io con `--locked` en un Mac con macOS 27.3 sobre arm64: 225 de sus pruebas pasaron allí, 3
fallaron porque esperan el lado nativo de Linux y pasan cuando el Mac se nombra como destino, 5 se
ignoraron y 7 se dejaron fuera. Después de su publicación, la 0.1.19 se instaló desde crates.io con
`--locked` en un Mac con macOS 27.3 sobre arm64: su primer cambio lo sirvió el mismo proceso, un
lockfile ausente se escribió byte por byte como lo escribe `cargo run --offline`, y un workspace por
encima de la carpeta de caché dejó la misma biblioteca estándar en tres formas. De sus 259 pruebas,
ejecutadas allí sin nombrar un destino, pasaron 223, 3 fallaron porque tomaron el lado nativo de
Linux y pasan cuando el Mac se nombra como destino, 4 se ignoraron y 29 se dejaron fuera: las que
necesitan una tubería con nombre o una fuente de cargo redirigida, las que cambian una carpeta
mientras se ejecuta una llamada y la que lee la memoria del servidor de `/proc`. Tras su
publicación, la 0.1.20 se instaló desde crates.io con `--locked` en un Mac con macOS 27.3 sobre
arm64: su primer cambio lo sirvió el mismo proceso, y sin la interfaz un flag, un nivel de lint y
`env!("CARGO_PKG_NAME")` en una página y en una biblioteca respondieron como `cargo run` allí. De
sus 270 pruebas, ejecutadas allí sin nombrar un objetivo, 231 pasaron, ninguna falló, 3 se ignoraron
y 36 se omitieron por las reglas de la máquina de la comprobación, ninguna por una propiedad de
macOS. Antes de su publicación, el código de la 0.1.21 en el commit `0b3970f` corrió en el mismo
Mac: un proyecto con una biblioteca nombrada para Windows y otro con una nombrada para Linux
respondieron como `cargo run`, cada uno con un lockfile ausente, desfasado y al día, y el lockfile
era byte por byte el de cargo. De las 312 pruebas de ese commit, ejecutadas allí sin nombrar un
objetivo, 259 pasaron, ninguna falló, 3 se ignoraron y 50 se omitieron por las reglas de la máquina
de la comprobación. Después de su publicación, la 0.1.21 instalada desde crates.io corrió allí
también: una página cambió bajo un mismo proceso del servidor y respondió 200 antes y después, de
las 315 pruebas de la etiqueta 262 pasaron, ninguna falló, 3 se ignoraron y 50 se omitieron, y una
biblioteca nombrada solo para Windows respondió como `cargo run`, con su lockfile byte por byte.
Después de su publicación, la 0.1.22 instalada desde crates.io con `--locked` corrió allí también:
una página cambió bajo un mismo proceso del servidor y respondió 200 antes y después, de las 362
pruebas de la etiqueta 299 pasaron, ninguna falló, 13 se ignoraron y 50 se omitieron por las reglas
de la máquina de la comprobación, y un workspace con `members = ["crates/*"]` respondió como
`cargo run` sin la interfaz. Antes de su publicación, el código de la 0.1.23 corrió allí dos veces:
un desbordamiento y un pánico dentro de la biblioteca estándar dieron el mensaje y el lugar de Rust
nativo por la API HTTP y MCP, y los procesos que deja un servidor se encontraron sin `/proc`.
`cargo test` sin una lista llevada a mano no corrió allí para la 0.1.23: el agente que comprueba
omite pruebas por las reglas de su máquina, 52 de 368 en la primera ejecución, y 8 más no corrieron
porque había desactivado `mkfifo`. Después de su publicación también corrió allí la 0.1.23 tal como
se instala desde crates.io con `--locked`: una página cambió bajo un solo proceso de servidor y
respondió 200 antes y después, y un valor lanzado con `panic_any`, un desbordamiento de `pow` y un
aborto tras un pánico capturado dieron por MCP el tipo, el mensaje y el lugar de Rust nativo, el
aborto con el lugar de su llamada, que Rust nativo no imprime. De las 372 pruebas de la etiqueta,
ejecutadas allí sin nombrar un destino, 290 pasaron completas, 2 pasaron sin la parte que lee
`/proc` o el pico de memoria, 8 informaron ok sin haber corrido porque `mkfifo` estaba reemplazado,
ninguna falló, 25 se ignoraron y 47 se omitieron por las reglas de la máquina de la comprobación.
Antes de su publicación, el código de la 0.1.24 corrió allí: detrás de la interfaz un crate lo
compiló un compilador con un entorno vaciado y respondió como de forma nativa, y un pánico dentro de
un crate nombró `<cargo-home>/vendor/…` en la respuesta, en los datos y en el registro, con el cargo
home escrito de dos maneras. De sus 381 pruebas 290 pasaron completas, 1 pasó sin el pico de
memoria, 8 informaron ok sin haber corrido porque `mkfifo` estaba reemplazado, ninguna falló, 25 se
ignoraron y 57 se omitieron por las reglas de la máquina de la comprobación, entre ellas ocho de las
diez pruebas nuevas de los lugares. Después de su publicación, también corrió allí la 0.1.24, tal
como se instaló desde crates.io con `--locked`: detrás de la interfaz un crate local respondió `42`
desde una caché vacía y `43` tras un cambio, como de forma nativa, y un pánico dentro de él nombró
`<cargo-home>` en cada respuesta y en el registro. Antes de su publicación, el código de la 0.1.25
corrió allí: páginas, módulos y una biblioteca local respondieron como cargo con y sin la interfaz,
y un módulo que se usa y no se declara no recibió ninguna sugerencia detrás de la interfaz. Un
archivo fuera de la carpeta servida en sus estados no se probó allí. Después de su publicación,
también corrió allí la 0.1.25, tal como se instaló desde crates.io con `--locked`: 16 comparaciones
de una página, un módulo y una biblioteca local con `cargo run`, con y sin la interfaz,
coincidieron. Después de su publicación, también corrió allí la 0.1.26, tal como se instaló desde
crates.io: un crate de un origen de directorio que incorpora un archivo por la ruta de su manifiesto
respondió como cargo detrás de la interfaz, y un módulo nombrado por una ruta absoluta se rechazó
allí. Lo que un crate o una página lee fuera de su carpeta no se probó en un Mac. Antes de su publicación, el código de la 0.1.27 corrió
allí: 40 respuestas de páginas, módulos, una biblioteca local y un crate coincidieron con cargo
con y sin la interfaz, y las pruebas pasaron sin ningún fallo. Después de su publicación también corrió allí la 0.1.27, instalada desde
crates.io con `--locked`: 36 respuestas coincidieron con cargo con y sin la interfaz, y las
pruebas de la etiqueta pasaron sin ningún fallo. Antes de su publicación, el código de la 0.1.28 corrió
allí: un crate compilado de nuevo respondió como cargo con y sin la interfaz, y un socket en el lugar
de un módulo se rechazó con 501. Después de su publicación también corrió allí la 0.1.28, instalada
desde crates.io con `--locked`: una página, su cambio y un cambio de un crate local respondieron como
cargo con y sin la interfaz, y las pruebas de la etiqueta pasaron sin ningún fallo, por primera vez
sin una lista de pruebas omitidas a mano. Antes de su publicación corrió allí el código de la
0.1.29: sin la interfaz diez respuestas fueron los mismos bytes que las de la 0.1.28 instalada,
detrás de ella la biblioteca se nombró `<toolchain>` también a través de `/tmp` frente a
`/private/tmp` y a través de un segundo nombre de la toolchain, y las pruebas pasaron sin ningún
fallo y sin ninguna omitida a mano. Después de su publicación también corrió allí la 0.1.29,
instalada desde crates.io con `--locked`: una página y su cambio en el mismo proceso, la segunda
biblioteca preparada junto a la primera después de un arranque con la interfaz, y las pruebas de la
etiqueta sin ningún fallo y sin ninguna omitida a mano.
Las versiones 0.1.30 a 0.1.35 corrieron allí antes de su publicación y, instaladas desde crates.io
con `--locked`, después de ella, y las pruebas de cada etiqueta pasaron sin ningún fallo y sin
ninguna omitida a mano. En la 0.1.33 una página que es un objetivo de su paquete respondió con el
nombre que `cargo run` da a ese objetivo, en cuatro casos con y sin la interfaz, y un archivo suelto
conservó `rusterpret_source`.
La 0.0.1 se probó en macOS con Apple Silicon. Windows todavía no
se admite.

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
rusterpret 0.1.49 serving hello.rs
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

Los parámetros se encuentran por su nombre. `run` puede recibir varios, de cualquier tipo entero de
hasta 128 bits, de tipo `bool`, de tipo `&str` y de tipo `Option<&str>`, que es `None` cuando falta el
valor:

```rust
pub fn run(name: &str, times: u8, loud: bool) -> String {
    let text = name.repeat(usize::from(times));
    if loud { text.to_uppercase() } else { text }
}
```

```console
$ curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'
HOHOHO
```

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

Una página se puede repartir en varios archivos. `examples/vorgaenge/` tiene una página `vorgaenge.rs`
que declara `mod records;` y un módulo `records.rs` con tres registros y una función que los filtra:

```console
$ rusterpret serve ./examples/vorgaenge
$ curl 'http://127.0.0.1:8787/vorgaenge?status=offen'
<h1>Vorgänge: offen</h1>
<ul>
  <li><strong>A-101</strong> Angebot prüfen (offen)</li>
  <li><strong>A-103</strong> Termin bestätigen (offen)</li>
</ul>
<p>2 of 3</p>
```

Cambia el estado de A-103 en `records.rs`, guarda, y la siguiente petición lista solo A-101.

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

- Si existen a la vez `about.rs` y `about.html`, responde el programa en `/about`. La respuesta nombra
  el archivo oculto en `X-Rusterpret-Hidden` y el registro del servidor indica qué archivo tiene
  prioridad. El archivo en sí se sigue entregando en `/about.html`.
- Un archivo sin extensión no le quita la dirección a un programa del mismo nombre: si existen a la
  vez `about.rs` y un archivo `about`, responde el programa en `/about`, y la respuesta y el registro
  nombran `about` del mismo modo. Ese archivo no tiene otra dirección, así que un navegador no lo
  obtiene mientras el programa esté ahí. La interfaz para programas lo sigue leyendo.
- Cada página se prepara y se guarda en caché por separado. `?x=` funciona en todas las páginas cuyo
  `run` recibe `x`.
- Los archivos `.rs` nunca se entregan como archivos, ni siquiera como `/index.rs`. No se entregan los
  archivos y carpetas cuyo nombre empieza por un punto, ni nada a lo que apunte un enlace simbólico
  fuera de la carpeta.
- Una dirección solo encuentra un archivo con la grafía de su nombre en la carpeta: `/About` no
  encuentra `about.rs`. Esto está hecho para un sistema de archivos que no distingue mayúsculas de
  minúsculas, como el de un Mac, y comprobado en Linux y, con la 0.1.8 y la 0.1.9, en un Mac.
- El tipo de contenido sigue a la extensión: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG,
  JPEG, GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, y si no
  `application/octet-stream`. Los archivos se transmiten en flujo, no se cargan en memoria.
- El HTML se envía con `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'`: una
  página puede cargar estilos, scripts e imágenes del mismo servidor y nada más. Todas las demás
  respuestas reciben `default-src 'none'`.

## Formularios

Una página puede responder a un formulario. Junto a `run` declara `pub fn post`, a la que el servidor
llama para un `POST` a la dirección de la página. Sus parámetros se leen del formulario por su nombre,
igual que los de `run` se leen de la dirección. Una función que quiere elegir su estado y una cabecera
`Location` devuelve un struct con los campos `status: u16`, `location: Option<String>` y
`body: String`. El nombre del struct lo eliges tú. Un parámetro del tipo `Option<&str>` es `None`
cuando falta el valor.

`examples/formular/vorgang.rs` muestra un expediente con un botón "Erledigt". El botón envía el
número del expediente a la misma dirección, la página responde `303 See Other` y el navegador sigue
la redirección hasta una confirmación:

```rust
pub struct Antwort {
    pub status: u16,
    pub location: Option<String>,
    pub body: String,
}

pub fn post(id: &str) -> Antwort {
    if id != VORGANG.id {
        return Antwort::seite(
            400,
            "<h1>Ungültige Vorgangs-ID</h1>\n<p>Das Formular nennt keinen bekannten Vorgang. Erwartet wird zum Beispiel A-101.</p>\n",
        );
    }
    Antwort {
        status: 303,
        location: Some(format!("/vorgang?erledigt={id}")),
        body: String::new(),
    }
}
```

`run(erledigt: Option<&str>)` muestra el expediente con su formulario cuando falta `erledigt`, y la
confirmación para `/vorgang?erledigt=A-101`. `Antwort::seite` envuelve un texto en un documento HTML
con el estado indicado.

```console
$ rusterpret serve ./examples/formular
```

Abre http://127.0.0.1:8787/vorgang en tu navegador y pulsa "Erledigt". El navegador muestra la
confirmación en `/vorgang?erledigt=A-101`. Al recargarla se vuelve a pedir esa dirección y el
formulario no se envía una segunda vez. Cambia un texto en `vorgang.rs`, guarda y recarga: el
servidor, que sigue en marcha, muestra el texto nuevo.

Lo mismo con `curl`, que muestra el estado y la cabecera `Location`:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgang
HTTP/1.1 303 See Other
Content-Type: text/html; charset=utf-8
Content-Security-Policy: default-src 'self'; frame-ancestors 'none'
Cache-Control: no-store
X-Content-Type-Options: nosniff
Referrer-Policy: no-referrer
Connection: close
Content-Length: 0
Location: /vorgang?erledigt=A-101
X-Rusterpret-Steps: 960
X-Rusterpret-Version: 1
X-Rusterpret-Prepared: reused

$ curl -i -X POST http://127.0.0.1:8787/vorgang
HTTP/1.1 400 Bad Request
...
Form field id is missing: `post` takes `id: &str`.
```

La confirmación dice que el formulario se procesó. Esta página no guarda nada, así que en la
siguiente visita el expediente vuelve a estar abierto. Cómo conserva una página lo que se le envía lo
muestra la sección siguiente, [Guardar datos](#guardar-datos).

Un programa envía el mismo formulario a través de la interfaz, con `run` y los campos en `form`.
Iniciado con `--api` y el token `my-secret`, el servidor responde:

```console
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/vorgang","form":{"id":"A-101"}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
```

La herramienta `run` del servidor MCP acepta el mismo `form`. La interfaz no sigue la `Location`: el
programa la lee y la pide con `get`.

Qué hace el servidor con un formulario:

- Solo acepta un formulario desde su propia dirección. `Host` tiene que ser `127.0.0.1:<port>` o
  `localhost:<port>`, una cabecera `Origin`, si el navegador la envía, tiene que nombrar esa
  dirección, y se rechaza `Sec-Fetch-Site: cross-site` o `same-site`. Si no, la respuesta es 403, así
  que otro sitio web abierto en el mismo navegador no puede enviar un formulario a una página.
- Lee `application/x-www-form-urlencoded`, con `+` como espacio y `%XX` como un byte de UTF-8. Las
  demás codificaciones, como `multipart/form-data`, se responden con 415.
- Lee 64 KiB como máximo. Un `Content-Length` mayor se responde con 413 antes de leer el cuerpo. Un
  cuerpo que termina antes de su `Content-Length` se responde con 400, uno que deja de llegar durante
  5 segundos con 408, y `Transfer-Encoding` con 400.
- Un campo que falta se responde con 400 y su nombre, salvo que el parámetro sea un `Option<&str>`,
  que entonces es `None`. Un campo repetido o que no es UTF-8 válido en codificación porcentual se
  responde con 400 y su nombre, también para un `Option<&str>`.
- Una página sin `pub fn post`, y un archivo de la carpeta, responden a un formulario con 405 y
  `Allow: GET`. Una `fn post` privada es una función normal de la página, no un punto de entrada.
- El estado de una respuesta de página es uno de 200, 201, 202, 301, 302, 303, 307, 308, 400, 403,
  404, 409, 410, 422, 429, 500 y 503. Una cabecera `Location` es una ruta en este servidor: empieza
  con una sola `/` y solo contiene caracteres ASCII visibles. Un estado de 300 a 399 necesita una. Una
  página que responde de otro modo recibe 500 con el motivo.
- El cuerpo de una respuesta de página se envía como HTML.

## Guardar datos

Una página conserva datos en archivos, con `std::fs` como en cualquier programa de Rust. Lo que
escribe está ahí en la siguiente petición y tras reiniciar el servidor. `examples/ablage/` marca
expedientes como terminados y los conserva en `.daten/erledigt.txt`:

```console
$ cd examples/ablage
$ rusterpret serve
```

Abre http://127.0.0.1:8787/vorgaenge, pulsa "Erledigt" junto a A-101, detén el servidor con Ctrl+C,
vuelve a iniciarlo y recarga: A-101 sigue terminado. `vorgaenge.rs` muestra la lista y recibe el
formulario, `speicher.rs` guarda un expediente. Guardar es Rust normal:

```rust
pub fn erledigen(&self, id: &str) -> io::Result<bool> {
    fs::create_dir_all(&self.ordner)?;
    let sperre = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(self.ordner.join(Self::SPERRE))?;
    sperre.lock()?;
    let mut ids = self.erledigte()?;
    if ids.iter().any(|vorhanden| vorhanden == id) {
        return Ok(false);
    }
    ids.push(id.to_owned());
    let entwurf = self.ordner.join(Self::ENTWURF);
    let mut datei = File::create(&entwurf)?;
    for vorhanden in &ids {
        writeln!(datei, "{vorhanden}")?;
    }
    datei.sync_all()?;
    fs::rename(&entwurf, self.ordner.join(Self::LISTE))?;
    File::open(&self.ordner)?.sync_all()?;
    Ok(true)
}
```

El bloqueo impide que dos peticiones que guardan a la vez lean ambas la lista antigua: el servidor
ejecuta cada petición en un hilo propio. La lista entera se escribe en un archivo nuevo que se
renombra sobre el antiguo, así que un lector ve la lista antigua o la nueva, y una escritura que
falla deja la lista antigua como estaba. `post` responde `303 See Other` solo después de que esto
haya terminado, y el servidor solo envía una respuesta cuando la función ha terminado, así que el
navegador recibe la confirmación después de que el expediente se haya guardado. Un formulario
enviado dos veces guarda su expediente una sola vez.

Lo mismo con `curl`, iniciado en una copia de `examples/ablage`:

```console
$ curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 303 See Other
...
Location: /vorgaenge?erledigt=A-101

$ cat .daten/erledigt.txt
A-101
$ chmod 555 .daten
$ curl -i -d id=A-102 http://127.0.0.1:8787/vorgaenge
HTTP/1.1 500 Internal Server Error
...
<h1>Nicht gespeichert</h1>
<p>Vorgang A-102 wurde nicht gespeichert: Permission denied (os error 13). Der bisherige Stand ist unverändert.</p>
<p><a href="/vorgaenge">Zur Liste</a></p>
</html>
```

El 500 viene de la página, que dice por qué; no lleva `X-Rusterpret-Error`, que marca los errores
del propio Rusterpret.

Qué puede hacer una página con archivos:

- leer y escribir: `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`,
  `File::create_new`, `OpenOptions`, `Read`, `Write` y `Seek`, `BufReader`, `BufWriter`,
  `set_len`, `try_clone`, `fs::copy`
- carpetas y nombres: `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`,
  `fs::remove_dir_all`, `fs::rename`, `fs::metadata`, `fs::read_dir` con el nombre, la ruta, el
  tipo y los metadatos de cada entrada, `fs::canonicalize`, `std::env::current_dir`,
  `std::env::set_current_dir`, `std::path::absolute`
- enlaces, permisos y marcas de tiempo: `std::os::unix::fs::symlink`, `fs::read_link`,
  `fs::symlink_metadata`, `fs::hard_link`, `fs::set_permissions`, `File::set_permissions`,
  `File::set_times`, `File::set_modified`
- durabilidad y bloqueos: `sync_all`, `sync_data`, `File::lock`, `lock_shared`, `try_lock`,
  `try_lock_shared`, `unlock`

Un error tiene el código y el texto que da el sistema, como en un programa nativo, y una prueba
compara 35 casos con el mismo archivo compilado por `rustc`, en Linux y en un Mac. El orden de las
entradas de una carpeta es el orden que da el sistema, que tampoco promete Rust nativo, así que la
prueba compara los nombres ordenados. Una ruta que termina con una barra sigue las reglas de cada
sistema: macOS sigue un enlace antes de la barra, Linux no. Todos los archivos y carpetas que abre
una petición se cierran cuando termina la petición.

La carpeta de trabajo de una página es la carpeta servida, o la carpeta del archivo cuando el
servidor sirve un solo archivo: `std::env::current_dir` la devuelve, y `fs::canonicalize` y
`std::path::absolute` dan rutas dentro de ella, como en un programa nativo iniciado en esa carpeta.
`std::env::set_current_dir` la cambia a otra carpeta dentro de la carpeta servida durante el resto
de la petición. La petición siguiente vuelve a empezar en la carpeta servida.

Una petición que espera un bloqueo que tiene otra petición u otro programa espera como máximo 30
segundos. Después termina con 500, `X-Rusterpret-Error: runtime` y un mensaje que nombra el archivo,
y el log del servidor dice que dejó de esperar. `--lock-limit` fija otro límite, consulta
[Línea de comandos](#línea-de-comandos). Una página que bloquea un archivo que ya tiene a través de
otro `File`, lo que en un programa nativo esperaría para siempre, se responde con 501 en el acto.

**Una página solo alcanza los archivos dentro de la carpeta servida.** Una ruta relativa empieza en
la carpeta que sirve el servidor, también para una página en una subcarpeta, o en la carpeta del
archivo cuando el servidor sirve un solo archivo. Una ruta que sale de ella, con `..`, como ruta
absoluta o a través de un enlace simbólico, termina la petición con 501 y nombra la ruta. No se
responde con un error que un programa podría tomar por la respuesta del sistema. Eso vale para cada
llamada de arriba: un enlace que crea una página también tiene que llevar a la carpeta cuando se
crea, una copia, un enlace duro y un cambio de permisos solo aceptan rutas dentro de ella, y leer un
enlace que lleva fuera, con `fs::read_link` o `fs::symlink_metadata`, termina con 501. El destino
de un enlace que crea una página tampoco puede contener `..`, aunque lleve dentro: un enlace así
llevaría a otro lugar en cuanto una página o la interfaz lo moviera a él o a una carpeta por encima
de él, así que la petición termina con 501, y lo mismo un enlace duro que una página crea de un
enlace así. Un destino relativo sin `..` baja desde la carpeta del enlace, uno absoluto nombra un solo lugar, y ninguno lleva fuera después de un movimiento. Un enlace
que creas tú mismo puede contener `..`, y un enlace de una página puede pasar a través de él. Cuando
un movimiento hace que un enlace así lleve fuera, cada acceso a través de él se rechaza como
cualquier otra ruta que lleva fuera, por una página, por la interfaz y por el compilador. Un
programa ajeno a Rusterpret que trabaja en la carpeta sigue el enlace como lo hace el sistema. `fs::read_dir` enumera los nombres de
una carpeta tal como los da el sistema, entre ellos un enlace que lleva fuera. La frontera se
mantiene también mientras cambian las carpetas de una ruta: cada ruta se recorre desde un descriptor
abierto de la carpeta servida, una carpeta cada vez, y se usa de forma relativa a la carpeta abierta
que contiene su último nombre, así que una carpeta que se sustituye por un enlace a otro lugar
mientras se ejecuta una llamada no puede sacar la llamada fuera. El servidor lee del mismo modo un
archivo que entrega y el código fuente de una página, así que un enlace que una página crea después
de que el servidor haya comprobado una dirección tampoco puede sacar la respuesta fuera. El servidor
no entrega ningún archivo cuya ruta tenga una parte que empiece por un punto, así que un navegador
no puede obtener los datos de una carpeta como `.daten`.

Mientras la interfaz para programas está activa, una página solo alcanza los archivos que alcanza la
interfaz: únicamente el archivo servido cuando el servidor sirve un solo archivo y, en otro caso,
ninguna ruta con una parte que empiece por un punto. Las demás rutas se responden entonces con 501,
igual que el listado de una carpeta que contiene un nombre así, cuando `fs::read_dir` lo alcanza, y
un enlace a un nombre así (consulta
[Qué puede leer una página mientras la interfaz está activa](#qué-puede-leer-una-página-mientras-la-interfaz-está-activa)).
`examples/ablage` guarda con `rusterpret serve`. Una página que también deba guardar a través de la
interfaz conserva sus datos en una carpeta sin punto, que el servidor también entrega a un
navegador.

## Una biblioteca de crates.io

Una carpeta con un `Cargo.toml` y un `Cargo.lock` es un proyecto, y sus páginas pueden llamar a las
bibliotecas de las que depende el proyecto. `research/2026-12-04-first-crate/project/` es un
proyecto así, el que usan las pruebas del primer crate externo, en un checkout de este repositorio:
su página `index.rs` llama a `strsim` 0.11.1 de crates.io.

```rust
pub fn run() -> i32 {
    match strsim::hamming("café", "cafe") {
        Ok(distance) => distance as i32,
        Err(_) => -1,
    }
}
```

```console
$ cd research/2026-12-04-first-crate/project
$ rusterpret serve
rusterpret: preparing the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project with cargo ...
prepared the dependencies of /home/you/rusterpret/research/2026-12-04-first-crate/project in 336 ms (ready: strsim 0.11.1)
rusterpret 0.1.49 serving /home/you/rusterpret/research/2026-12-04-first-crate/project
http://127.0.0.1:8787/
$ curl http://127.0.0.1:8787/
1
```

Cambia `"cafe"` por `"Kanu"`, guarda y recarga: `3`. `cargo run` del mismo proyecto también imprime
`1` y `3`.

**Cuando el servidor arranca en un proyecto, prepara las dependencias antes de imprimir su
dirección.** Ejecuta `cargo metadata` y `cargo check` de la toolchain de Rusterpret, contra la
biblioteca estándar que preparó, para que el compilador conserve el MIR de cada función de una
dependencia. No se enlaza nada y no se ejecuta código de ninguna dependencia: el intérprete ejecuta
su MIR como ejecuta el de la página. Cargo se ejecuta sin conexión (`--frozen`) con tu carpeta de
cargo: usa lo que tu propio `cargo build` o `cargo fetch` descargó, y **Rusterpret no descarga
nada**. Cuando falta una fuente, la página responde 500 con el mensaje de cargo y el consejo de
ejecutar `cargo fetch` una vez en el proyecto. Desde la 0.1.20 esta preparación tarda alrededor de
un tercio del tiempo de la 0.1.19, 115 a 118 ms en lugar de 310 a 315 ms en un arranque posterior
sobre un proyecto con una crate, porque cargo conserva lo que el compilador le dijo; las tablas
están en [`BENCHMARKS.md`](BENCHMARKS.md). Desde la 0.1.19 Rusterpret escribe `Cargo.lock` donde
`cargo run` lo escribiría: cuando el archivo falta o no encaja con `Cargo.toml`, y solo cuando eso
no necesita red. El registro lo dice y `describe` nombra el archivo en `dependencies.written`. Desde
la 0.1.21 esto vale también para un lockfile que nombra un paquete que ya nadie necesita: pierde ese
paquete como lo quita `cargo run`, y un lockfile que cargo dejaría como está no se toca. No se
escribe nada más en el proyecto, y lo que cargo comprueba se queda en la carpeta de caché, no en la
carpeta `target` del proyecto.

**Un cambio de una página prepara solo la página.** Un cambio de `Cargo.toml`, `Cargo.lock` o un
archivo de configuración de cargo prepara de nuevo las dependencias, y la siguiente petición espera
a eso, hasta el límite de un análisis (`--analysis-limit`). En el límite se responde con 503, y la
preparación sigue para una petición posterior. Cuando cargo falla, la página responde 500 con el
mensaje de cargo, y el servidor sigue sirviendo; las dependencias se preparan de nuevo cuando cambia
uno de esos archivos o arranca el servidor. Una página de un proyecto se compila con la edición de
su paquete y las features que su paquete activa. La operación `describe` de la interfaz nombra el
estado de las dependencias y sus paquetes.

**Lo que Rusterpret rechaza antes de que se ejecute `cargo check`.** Lo que pide un proyecto lo
decide el propio cargo: Rusterpret lee el grafo de `cargo metadata` y el plan de
`cargo check --unit-graph`, que enumera cada unidad que `cargo check` construiría sin construir
ninguna, y nunca el texto de `Cargo.toml` por sí solo. Rechaza con 501:

- un script de compilación y una macro procedimental, y cualquier otra cosa que se construiría para
  tu máquina para ejecutarse allí, porque `cargo check` la ejecutaría de forma nativa;
- una fuente distinta de crates.io y de tus propias bibliotecas: una dependencia de git o de otro
  registry, una dependencia de ruta fuera de la carpeta servida y un paquete que `[patch]` o
  `[replace]` toma de una carpeta, véase [Tus propias bibliotecas](#tus-propias-bibliotecas);
- un proyecto dentro del workspace de una carpeta superior, y un workspace sin paquete en su raíz.

El propio cargo rechaza cada característica inestable que pide `cargo-features` en un manifiesto,
en cualquier forma de escribirlo, porque Rusterpret lo arranca con `-Zallow-features=`: mediante una
feature así un perfil podría hacer que el compilador cargara una biblioteca de código nativo incluso
mientras solo comprueba. Una característica que cargo ha estabilizado, como `edition2024`, la
acepta, como de forma nativa, y también una lista vacía. Desde la 0.1.44 un proyecto que cargo
rechaza así se responde con 501 y no con el 500 de un diagnóstico, y la respuesta nombra el archivo.
Para ello deben cumplirse dos cosas: Rusterpret encuentra el lugar por sí mismo, leyendo los
manifiestos que cargo lee para el proyecto (el suyo, los de sus bibliotecas locales, aquel al que
apunta `package.workspace` o los de las carpetas superiores hasta el primer workspace) en busca de
`cargo-features` y los archivos de configuración en busca de una tabla `unstable`; y cargo dice que
la característica no está en la lista de características permitidas. Un proyecto con una línea así
cuyo cargo falla por otro motivo conserva su 500 y su mensaje. Desde la 0.1.45 también un crate de
un registry cuyo propio manifiesto pide una característica inestable de cargo se lee en busca de
ella y se nombra en la respuesta, «the manifest of the crate `…`», también donde está bajo
`registry/src` de la carpeta de cargo (hasta la 0.1.44 un 500 con el mensaje de cargo). Y desde la
0.1.45 `rustflags` en un perfil, junto a `[unstable] profile-rustflags = true` en una configuración
de cargo, que compila de forma nativa, se responde con un 501 que nombra el archivo; sin el
desbloqueo sigue siendo el 500 que también da `cargo run`. `codegen-backend` y
`panic = "immediate-abort"` en un perfil siguen siendo un 500 cuando una configuración los
desbloquea: de forma nativa el primero necesita un backend real del compilador, y `cargo run`
rechaza el segundo sin una biblioteca estándar compilada para ello. Los
ajustes inestables de cargo que podrían hacer lo mismo o cambiar el enlazador, de una configuración
o del entorno, se desactivan en cada llamada. Cargo lee una copia privada exactamente del
`Cargo.toml` y el `Cargo.lock` que leyó Rusterpret, así que un archivo escrito mientras cargo
trabaja no es lo que cargo comprueba. Como última capa, el enlazador de los scripts de compilación y
las macros procedimentales es un programa que no existe, y no se usa un wrapper de rustc de una
configuración.

**En quién confía esto.** Sin la interfaz para programas, Rusterpret prepara las dependencias con la
misma confianza que tu propio `cargo build`: con tu entorno y tu configuración de cargo, que todavía
puede fijar `[patch]`, `[source]`, `paths` e `include` para la preparación. Sin la
interfaz, un nombre de `[env]` llega a una página o a una biblioteca que pregunta por él con `env!`
u `option_env!`, como de forma nativa. Un nombre que empieza por `RUSTERPRET_` está reservado para
Rusterpret: desde la 0.1.27 una configuración que fija uno bajo `[env]`, con o sin `force`, recibe
un 501 con ese nombre, con y sin la interfaz. Desde la 0.1.41 vale lo mismo para una variable con la que
el cargador de programas, la biblioteca de C o una shell cargan código en un programa (`LD_*`, `DYLD_*`,
`GCONV_PATH`, `GETCONF_DIR`, `BASH_ENV`, `ENV`, `BASH_FUNC_*`, `SHELLOPTS`, `BASHOPTS`, `PS4`, `IFS`): el proyecto recibe un 501, con la interfaz y
sin ella. De la 0.1.16 a la 0.1.40 `LD_PRELOAD` bajo `[env]` cargaba la biblioteca que nombra en el
compilador y en los procesos de Rusterpret. Mientras la interfaz está activa, un proyecto recibe un 501
en cuanto una configuración de cargo que vale para él fija `[env]`, pregunte la página por lo que
pregunte, y la respuesta no nombra ningún nombre, ningún valor ni ningún archivo. Mientras la
interfaz está activa, protege contra lo que puede escribir un programa que la maneja o una página,
es decir, los archivos sin punto de la carpeta servida: pueden escribir `Cargo.toml`, pero ninguna
carpeta `.cargo`, cargo no recibe más entorno que `PATH`, `HOME` y `TMPDIR`, y se rechaza un ajuste
de `[unstable]` que no sea verdadero o falso. El mensaje de cargo no llega entonces ni a la
respuesta ni al registro de la interfaz, porque cargo cita los archivos que lee, también un
`Cargo.toml` fuera de la carpeta servida que nombra una dependencia de ruta; la respuesta nombra el
tipo de fallo y el archivo de la carpeta de caché donde encuentras el mensaje. Con `--api` o
`rusterpret mcp` el servidor no arranca cuando la carpeta servida está dentro de su carpeta de
caché, o su carpeta de caché dentro de la carpeta servida bajo un primer nombre sin punto; bajo un
primer nombre con punto, como `.cache` cuando sirves tu carpeta personal, la caché queda fuera del
alcance de la interfaz y de una página. Tampoco arranca cuando la ruta de su carpeta de caché pasa
por una carpeta o un enlace de la parte visible de la carpeta servida, porque un programa podría
decidir entonces dónde pone la caché el siguiente arranque. Fija entonces `RUSTERPRET_CACHE`. Una
sesión del playground no prepara dependencias y responde a un `Cargo.toml` que allí no se admite. Un
servidor que sirve un solo archivo no lee ningún `Cargo.toml`. La carpeta de caché pertenece al
usuario que arranca el servidor y no debe estar debajo de la carpeta servida: contiene la biblioteca
estándar preparada y lo que cargo conserva para un proyecto, entre ello las respuestas del
compilador, y quien puede escribir allí decide lo que responde una página. Sin la interfaz, una
página escribe allí con tus permisos cuando la carpeta está debajo de la servida.

## Tus propias bibliotecas

Una aplicación de varios paquetes de Rust nombra sus propias bibliotecas con un `path`. Un proyecto
puede hacerlo para bibliotecas que están debajo de su carpeta.
`research/2026-12-05-local-library/project/` es un proyecto así: su `Cargo.toml` nombra
`mylib = { path = "mylib" }`, y su página llama a una función de ella.

```rust
// mylib/src/lib.rs
pub struct Counter {
    pub start: i32,
}

impl Counter {
    pub fn next(&self) -> i32 {
        self.start + 1
    }
}

pub fn value() -> i32 {
    Counter { start: 0 }.next()
}
```

```rust
// index.rs
pub fn run() -> i32 {
    mylib::value()
}
```

```console
$ cd research/2026-12-05-local-library/project
$ rusterpret serve
$ curl http://127.0.0.1:8787/
1
```

Cambia `self.start + 1` por `self.start + 2` en `mylib/src/lib.rs`, deja la página como está, guarda
y recarga: `2`. `cargo run` del mismo proyecto imprime también `1` y `2`. Lo mismo vale a través de
la HTTP API, MCP sobre HTTP y MCP sobre la entrada estándar, cuando un programa escribe el archivo de
la biblioteca con `write` y llama a `run`.
`describe` nombra cada biblioteca local bajo `libraries` de `dependencies`, con su nombre, su ruta,
los argumentos con los que se compila y las bibliotecas que usa, y los ajustes de la página bajo
`page`.

**Un cambio de una biblioteca prepara la biblioteca y la página, sin cargo.** Cargo planifica las
bibliotecas locales cuando arranca el servidor y cuando cambian `Cargo.toml`, `Cargo.lock` o un
archivo de configuración de cargo: el plan de `cargo check --unit-graph` da a cada biblioteca su
edición, sus features, su perfil y sus dependencias. Después el proceso de análisis compila la
biblioteca él mismo, con los argumentos que `cargo check -v` pasa a `rustc` para la misma unidad, lo
que compara una prueba. Cada compilación da a la biblioteca un nombre nuevo para el compilador, así
que no se ejecuta ninguna traducción de una versión anterior, tampoco cuando solo cambió el cuerpo
de una función con el mismo nombre y la misma firma. El propio cargo no distinguiría las dos: nombra
un paquete de ruta por su lugar, no por su contenido. Si la biblioteca se compila de nuevo lo decide
el contenido de los archivos que lee, así que también se reconoce un archivo cuya hora retrocede.
Los archivos que lee
una biblioteca se vigilan como los archivos de una página, así que un cambio de uno de sus módulos, o
un archivo de módulo que faltaba y se escribe, la prepara de nuevo en la siguiente petición.

Lo que se ejecuta:

- bibliotecas debajo de la carpeta del proyecto, nombradas con una ruta relativa en su `Cargo.toml`;
- una biblioteca que usa otra biblioteca local, nombrada con una ruta relativa en el `Cargo.toml` de
  esa biblioteca;
- sus dependencias de crates.io, sus features tal como el proyecto las activa, sus ediciones 2021 y
  2024, y el perfil del proyecto con sus comprobaciones de desbordamiento.

Una prueba ejecuta un proyecto de dos bibliotecas, una de la edición 2021 con una feature y `strsim`
de crates.io, otra de la edición 2024, a través del servidor y a través de `cargo run`, con la
feature activada y desactivada, un desbordamiento y un pánico, y compara cada respuesta. En cada
biblioteca el valor temporal de un `if let` se descarta como decide su edición.

Desde la 0.1.18 una biblioteca también puede nombrarse con una ruta absoluta debajo de la carpeta
servida, mientras la interfaz para programas está desactivada. Una biblioteca que el proyecto nombra
solo bajo `[dev-dependencies]`, o solo bajo `[build-dependencies]` mientras el proyecto no tiene un
script de compilación, no actúa sobre la página y se deja en paz, como la deja `cargo run`. Desde la
0.1.21 una biblioteca nombrada solo para otro objetivo, como una bajo
`[target.'cfg(windows)'.dependencies]`, se deja igual de intacta, donde la 0.1.19 y la 0.1.20
respondían 500 para el proyecto. Una biblioteca nombrada con una ruta absoluta en un manifiesto y
con una relativa en otro es un solo paquete desde la 0.1.36, como lo toma cargo; antes respondía 501.

Desde la 0.1.22 el `Cargo.toml` de la página puede nombrar miembros de un workspace junto a su
paquete: `members`, también por un patrón como `crates/*`, `exclude`, y lo que
`[workspace.package]`, `[workspace.dependencies]` y `[workspace.lints]` dan a los miembros. Un
miembro es una biblioteca local como cualquier otra, el lockfile contiene todos los miembros como lo
escribe `cargo run`, y a un miembro que llega bajo un patrón o se va se le sigue en la siguiente
petición. Un miembro que nadie usa no se compila, y su script de compilación no se ejecuta.
Mientras la interfaz para programas está activada, un patrón con una parte que empieza por `*`, `?`
o un conjunto que contiene el punto se rechaza con 501: los patrones de cargo encuentran nombres que
empiezan por un punto, a los que la interfaz no llega, y ninguna respuesta puede decir a un programa
si un nombre así está ahí. Por eso el habitual `members = ["crates/*"]` responde 501 mientras la
interfaz está activada; escribe `members = ["crates/[a-z]*"]`, que funciona con ella y sin ella, o
nombra los miembros uno a uno.

Lo que responde 501, todavía no admitido: un workspace sin paquete en su raíz o con `default-members` que dejan fuera la página, `default-members` junto a la página de los que uno tiene un binario, entre los que `cargo run` tampoco puede elegir (desde la 0.1.36 los demás miembros junto a la página se compilan como los compila `cargo run` y unen sus features con las de la página), un `Cargo.toml` de una biblioteca local de más de 16 MiB, una biblioteca a la que se
llega por un enlace dentro de la carpeta servida, una biblioteca nombrada con una ruta absoluta
mientras la interfaz para programas está activada y, como antes, una biblioteca con un script de
compilación o una que es una macro procedimental, porque cargo o el compilador ejecutarían su código
de forma nativa. Una ruta que sale de la carpeta servida, directamente o por un enlace, se rechaza
antes de que cargo abra nada allí. Mientras la interfaz para programas está activada, también se
rechaza una biblioteca debajo de un nombre con punto, y un rechazo no nombra ningún paquete de una
biblioteca local. Una página o una biblioteca que pregunta con `env!` u `option_env!` por una
variable que cargo fija para un paquete, como `CARGO_PKG_NAME`, recibe el valor que le da
`cargo run`, y sin la interfaz también un nombre de `[env]` de la configuración de cargo; una
variable que cargo y la toolchain fijan para la propia compilación, como `LD_LIBRARY_PATH`, recibe
un 501 que la nombra (los nombres de macOS son `DYLD_LIBRARY_PATH` y
`DYLD_FALLBACK_LIBRARY_PATH`; el segundo se ejecutó en un Mac con la 0.1.42, el primero no). Una
pregunta por una variable que Rusterpret fija o lee para sí mismo, `RUSTC_ICE` o uno de los nombres
`RUSTERPRET_…` que lee el programa, recibe un 501 que la nombra cuando el proceso de análisis la
tiene, y `None` cuando no la tiene (desde la 0.1.45; hasta la 0.1.44 una página recibía
`Some("0")` para `RUSTC_ICE`). Desde la 0.1.47 lo mismo vale en Linux para `MALLOC_ARENA_MAX` cuando
Rusterpret la fijó para el proceso de análisis: la pregunta es 501, mientras que un valor que tú
fijas para el servidor se lee sin la interfaz como de forma nativa. Desde la 0.1.45 un crate que
cargo compila para el proyecto lee
`RUSTC_WRAPPER`, `RUSTC`, `CARGO_TARGET_DIR`, `CARGO_ENCODED_RUSTFLAGS`, el enlazador del target y
sus parientes tal como los da `cargo run` en el entorno del servidor, y no los valores que
Rusterpret da a cargo. Para `PATH` y `RUST_RECURSION_COUNT` la medida es `cargo run` con el cargo de
la toolchain fijada iniciado por su ruta, como lo inicia Rusterpret, y no a través del proxy de
rustup, que pone `$CARGO_HOME/bin` delante de `PATH` y cuenta el segundo uno más; para un
crate de un registro `RUST_TARGET_PATH` es una carpeta vacía de Rusterpret, y una biblioteca local
lo lee como de forma nativa en Linux (véase Límites conocidos). Desde la 0.1.20 diez flags para el
compilador se toman como los toma
`cargo run`, de `build.rustflags` o `target.<…>.rustflags` en una configuración de cargo y de
`RUSTFLAGS` y sus parientes en el entorno del servidor: `--cfg`, `--check-cfg`, los niveles de lint
`-A`, `-W`, `-D`, `-F` y `--force-warn`, `--cap-lints`, `-C overflow-checks` y
`-C debug-assertions`. Todo otro flag recibe un 501 que nombra el ajuste y el flag, igual que un
`build.target` para otra máquina y, mientras la interfaz está activada, todo flag en el entorno del
servidor. Los niveles de `[lints]` en el `Cargo.toml` del proyecto o de una biblioteca que compila
se aplican como los aplica `cargo run`. `[patch]` y `[replace]` en un `Cargo.toml` o una
configuración de cargo se rechazan antes de que cargo abra el lugar que nombran.

Una biblioteca compilada antes y reutilizada trae sus advertencias en cada preparación, en
`diagnostics` y en el registro del servidor, como `cargo run` las muestra cada vez, y los límites de
los diagnósticos valen para la página y sus bibliotecas juntas. Desde la 0.1.18 una biblioteca
local puede activar una característica inestable con `#![feature]`, como puede una página y como
de forma nativa con la nightly fijada. Para un crate de crates.io el compilador responde `E0725`,
y desde la 0.1.44 la página responde 501 y nombra el crate, sea cual sea la característica y lo
que ese crate informe además, y no dice nada sobre si compila de forma nativa; un error de otro crate
junto a él conserva el 500. Antes era el 500 de un diagnóstico.

## La idea

Algunos lenguajes se ganaron su lugar en la web por ser inmediatos. Pones un archivo en un servidor,
lo pides y se ejecuta. Cambias una línea, recargas y el cambio está ahí. Otros se lo ganaron por no
pedirle al visitante nada más que un navegador. Rust nunca ha dado esa sensación: entre guardar y ver
siempre ha habido una compilación.

Rusterpret es un intento de darle a Rust ese ritmo y conservar lo mejor de ambos mundos. Sigues
escribiendo Rust normal. Cada petición ejecuta código que ha pasado por el parser real, el comprobador
de tipos real y el borrow checker real. Y la distancia entre una idea y un resultado visible se reduce
a guardar y recargar. Un visitante no necesita nada más que un navegador.

Esta es la versión 0.1.49. La 0.0.1 fue el primer camino completo desde un archivo `.rs` real hasta
una respuesta en el navegador, para una parte deliberadamente diminuta del lenguaje. La 0.0.2 hizo
que ese camino fuera correcto y fiable. La 0.0.3 ejecutó por primera vez Rust normal: tus propios
tipos de datos, módulos y la biblioteca estándar. La 0.1.0 fue la primera versión con un hito
demostrado: su aritmética se comparó con Rust nativo en 25,456 casos límite, donde nada difirió, y
en los 70 archivos de prueba de aritmética del propio compilador, de los que 66 terminan como los
programas nativos y cuatro se notifican como no admitidos. Desde la 0.1.0 un pánico desenrolla la
pila como en Rust nativo: `catch_unwind` lo captura y los destructores se ejecutan. La 0.1.1 reforzó
esa versión. La 0.1.2 añadió una interfaz para programas: un servidor MCP y una API HTTP. La 0.1.3
corrige el intérprete allí donde llama a funciones, entre otras cosas errores que devolvían
resultados erróneos, los peores de ellos con un closure usado como puntero a función y con un objeto
trait convertido a su segundo supertrait. Hace que una petición empiece y termine como un proceso, y
ejecuta llamadas normales a la biblioteca que la 0.1.2 rechazaba, como `collect` en un `Result` y
una búsqueda en un texto largo. La 0.1.4 envía al servidor las funciones de biblioteca traducidas de
una página una sola vez en lugar de con cada preparación, compara 22,400 llamadas con Rust nativo y
atiende `std::process::exit`, el número de proceso y los textos de los errores del sistema. La 0.1.5
permite que una página responda a un formulario con su propio estado y una redirección. La 0.1.6
permite que una página conserve datos en archivos dentro de su carpeta, de modo que lo que envía un
formulario sigue ahí tras reiniciar el servidor. La 0.1.7 prepara una segunda plataforma: atiende lo
que la biblioteca estándar de macOS pide al sistema, entre otras cosas sus llamadas para los
archivos, y mide paso a paso una instalación nueva. La 0.1.8 cambia lo que encontró una comprobación
en un Mac: una dirección solo encuentra un archivo con la grafía que tiene en su carpeta. La 0.1.9
permite que una página liste una carpeta, copie un archivo, pida su carpeta de trabajo y rutas
canónicas, fije permisos y cree y lea enlaces, todo dentro de la carpeta servida, y termina la
espera a un bloqueo de archivo al llegar a un límite. La 0.1.10 lee cada rama que toma la biblioteca
estándar porque Rusterpret la prepara en la forma que tiene para Miri, y corrige la que una página
veía sin ningún error: la línea que nombra un pánico dentro de algunas funciones de la biblioteca.
Además conserva cada línea que imprime una página, que desde la 0.1.0 perdía una línea que empezaba
como una nota del hook de pánico, y en macOS da a `remove_dir_all` el resultado nativo cuando se
sustituye una carpeta. La 0.1.11 usa cada ruta de una página allí donde se comprobó, a través de
carpetas abiertas, de modo que una carpeta sustituida por un enlace mientras se ejecuta una llamada
no puede sacarla de la carpeta servida, lo que con la 0.1.10 dejaba salir 20 de 22 llamadas. Permite
que una página cambie su carpeta de trabajo y fije las marcas de tiempo de un archivo. La 0.1.12
hace lo mismo para las operaciones de la interfaz para programas, para los archivos que entrega el
servidor, para el código fuente de una página y para los archivos a partir de los que se compila una
página mientras la interfaz está activa, de modo que una página puede volver a crear y mover enlaces
mientras la interfaz está activa. La 0.1.13 añade un playground: un editor y una vista previa de una
página en el navegador, con una sesión propia para cada pestaña, en la máquina que lo ejecuta. La
0.1.14 permite que Codex y Claude Code lo manejen por MCP: una sección al principio de este README
muestra cómo, y el repositorio contiene una entrada para el MCP Registry y un plugin para Claude
Code. La 0.1.15 ejecuta páginas que llaman a una biblioteca de crates.io: una carpeta con un
`Cargo.toml` y un `Cargo.lock` es un proyecto, cargo prepara sus dependencias sin ejecutar nada de
su código, y el intérprete las ejecuta. La 0.1.16 da a un asistente las advertencias y los
diagnósticos del compilador como datos y la regla de los parámetros de una página antes de su
primera página. La 0.1.17 ejecuta páginas cuyo proyecto nombra bibliotecas propias con una ruta: el
cambio de una función de una de esas bibliotecas da el resultado nuevo en la siguiente petición.
Además rechaza lo que un programa nativo ejecuta fuera de las funciones que llama, como una función
en `.init_array`, el ensamblador, un nombre de símbolo fijo o una biblioteca nativa que la toolchain
no nombra. Sigue siendo una herramienta de desarrollo para una sola máquina, y la lista de lo que
todavía no puede ejecutar está más abajo.

## Qué puede ejecutar la 0.1.49

Rusterpret 0.1.49 interpreta Rust normal. Una página es un archivo `.rs` con los módulos que
declara.

| Área | Admitido en la 0.1.49 |
| --- | --- |
| Tipos | todos los tipos enteros, `f32`, `f64`, `bool`, `char`, tuplas, arrays, slices, `&str`, referencias, punteros crudos, punteros a función hechos a partir de funciones y de closures |
| Tus propios tipos | structs, enums con datos, unions, bloques `impl`, traits con métodos por defecto, tipos y constantes asociados, genéricos, objetos trait (`dyn`), sobrecarga de operadores, `Drop` |
| Expresiones | todos los operadores, conversiones con `as`, `match` con rangos, guardas y enlaces, `if let`, `let else`, closures de las tres clases, `?` |
| Flujo de control | `if`, `loop`, `while`, `for` sobre cualquier iterador, `break` y `continue` con etiquetas, `return` anticipado, `async fn` y `.await` con un ejecutor escrito en la página |
| Pánicos | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` y `take_hook`, destructores durante el desenrollado de la pila, `std::thread::panicking()`, `#[track_caller]` y `Location::caller()` |
| Biblioteca estándar | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, también de objetos trait y de slices, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, iteradores y sus adaptadores, `collect` en `Result` y `Option`, ordenación, búsqueda, también en textos largos, análisis de números, las funciones matemáticas de `f64` y `f32`, `format!` con todas las opciones, `print!` y `println!` (al log del servidor), `Instant` con un reloj propio que nunca retrocede, `SystemTime`, statics, `thread_local!` con y sin destructores, `std::thread::current()`, `std::alloc::System`, un `#[global_allocator]` de la página, de una biblioteca local o de un crate de crates.io, atómicos, `Mutex` y `OnceLock` en un solo hilo, `std::process::exit` (se responde con 500 y el código de salida), `std::process::id()`, `is_terminal()`, `io::Error` con el texto de un error del sistema |
| Hilos | en Linux, desde la 0.1.47: `std::thread::spawn`, `Builder` con un nombre y un tamaño de pila, `scope`, `join`, `park` y `unpark`, `yield_now`, `Mutex` y `RwLock` entre hilos con envenenamiento, `Condvar`, `Barrier`, `Once` y `OnceLock`, los canales de `std::sync::mpsc`, atómicos y valores `thread_local!` de cada hilo. Los hilos de una petición se turnan en el único intérprete, véase [Hilos](#hilos). Desde la 0.1.48 también lo que espera un tiempo, con hilos o sin ellos: `thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` y `wait_timeout_while`, hasta 10 segundos de espera en una petición, y `available_parallelism`, que responde 1. No en macOS |
| Archivos | dentro de la carpeta servida: leer, escribir, añadir al final, posicionarse, copiar, crear y borrar archivos y carpetas, listar carpetas, renombrar, metadatos, rutas canónicas, la carpeta de trabajo y su cambio, permisos, las marcas de tiempo de un archivo, enlaces simbólicos y duros (un enlace que crea la página, también como enlace duro de un enlace, no contiene `..` en su destino), `sync_all`, `File::lock` con un límite de la espera, con los errores del sistema, consulta [Guardar datos](#guardar-datos). En macOS se comprobaron en un Mac con el ejemplo de guardado y las pruebas de la 0.1.8 a la 0.1.10, y con 86 de las 90 pruebas de la 0.1.11, antes y después de su publicación |
| Código unsafe | punteros crudos, `transmute`, unions, `Box::into_raw`, 22 funciones de `std::arch::x86_64` para SSE2. El comportamiento indefinido no se detecta |
| Varios archivos | `mod name;` junto a la página, carpetas de módulos anidadas (`outer.rs` con `outer/inner.rs`, o `tree/mod.rs`), `include_str!` |
| Bibliotecas | las dependencias que nombran un `Cargo.toml` y un `Cargo.lock` de la carpeta servida, de crates.io y ya presentes en la carpeta de cargo, sin scripts de compilación ni macros procedimentales, ver [Una biblioteca de crates.io](#una-biblioteca-de-cratesio), y tus propias bibliotecas debajo de esa carpeta, ver [Tus propias bibliotecas](#tus-propias-bibliotecas). Ejecutado con `strsim` 0.11.1 y con bibliotecas locales de las ediciones 2021 y 2024. Rechazado con 501: una biblioteca local a la que se llega por un enlace, un workspace con miembros, `panic = "abort"` en el perfil; `[lints]` en un `Cargo.toml`, los flags para el compilador, `[patch]` y `[replace]`; `#![feature]` en un crate de crates.io da `E0725`; el crate `libc`, y con él todo crate que lo usa, se rechaza por su script de compilación |
| Punto de entrada | `pub fn run`, con parámetros de tipos enteros de hasta 128 bits, `bool`, `&str` u `Option<&str>`, que devuelve un entero, `String`, `&'static str` o una respuesta de página, un struct con `status`, `location` y `body`. `pub fn post` para un formulario, con las mismas reglas |
| Resultados | un entero como texto plano, texto como HTML, una respuesta de página con su propio estado y `Location` |

Los resultados, el texto y los mensajes de pánico se comparan en las pruebas con los mismos archivos
compilados de forma nativa. Cada fila de esta tabla está cubierta por una prueba así, en las formas
que usan los programas de prueba. Esas no son todas las formas que tiene el lenguaje: antes de la
0.1.3 los punteros a función se probaban con funciones y nunca con closures, y un closure usado como
puntero a función devolvía resultados erróneos, igual que un objeto trait convertido a su segundo
supertrait (consulta el [registro de cambios](CHANGELOG.md)). Desde la 0.1.4 las llamadas se comparan
como un catálogo: 20 clases de llamada con 10 listas de argumentos y 28 tipos.

Lo que un programa alcanza y Rusterpret no puede ejecutar se **notifica de forma explícita** en lugar
de ejecutarse mal. La respuesta es HTTP 501 y lo nombra:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet
```

Todavía no se admite: archivos fuera de la carpeta servida,
el propietario de un archivo, el entorno, procesos y sockets, tres cosas en macOS (los hilos, todo
lo que espera un tiempo, es decir `sleep`, `park_timeout`, `recv_timeout` y `wait_timeout`, y
`available_parallelism`), closures `async`, crates con un
script de compilación o una macro procedimental, workspaces sin paquete en su raíz, crates de git o de un
registry distinto de crates.io, funciones externas, ensamblador en línea, operaciones vectoriales
más allá de las que la biblioteca usa para el texto, `f16`, `f128` y los intrínsecos de fast-math.
Rechazado ya al preparar la página, en la página, una biblioteca local o un crate de crates.io por
igual: una función que el cargador del sistema ejecuta antes o después de `main` porque un static la
pone en `.preinit_array`, `.init_array` o `.fini_array` (en macOS `__mod_init_func` y
`__mod_term_func`, ejecutado en un Mac con la 0.1.42 para una página y una biblioteca local, no
para un crate de crates.io), o desde la 0.1.30 en `.ctors` o `.dtors`, que solo algunos enlazadores
ejecutan, el ensamblador con `global_asm!`, una función desnuda y un `asm!` en cualquier
parte del código, porque su texto no se lee, y una función o un static exportados con un nombre de
símbolo fijo mediante `#[no_mangle]` o `#[export_name]`, que de forma nativa pueden ocupar el lugar
de una función de la biblioteca de C, y una biblioteca nativa nombrada con `#[link(name = …)]` que
ningún crate de la toolchain nombra, o una de otra clase o con un modificador distinto de los de la
toolchain, cuyos inicializadores ejecutaría el cargador, y un elemento marcado a mano con
`#[rustc_std_internal_symbol]` fuera de `#[global_allocator]`. En macOS `pthread` y `dl`
se aceptan, como en Linux, y `util` se rechaza con 501, aunque allí cargo lo enlaza de forma nativa
(ejecutado en un Mac con la 0.1.42).

## Cómo funciona

1. Rusterpret lee el archivo de la página pedida y guarda una instantánea de su contenido.
2. El front end del compilador de Rust se ejecuta en un proceso de análisis aparte que Rusterpret
   inicia y mantiene: análisis sintáctico, comprobación de tipos, comprobación de préstamos. Rusterpret
   enlaza el compilador como biblioteca (`rustc_driver`). No se genera código objeto.
3. Empezando por `run`, y por `post` en una página que acepta un formulario, el proceso de análisis
   le pide al compilador el MIR de cada función que la página puede alcanzar, con sus argumentos
   genéricos ya sustituidos. Eso incluye las funciones de la biblioteca estándar, que Rusterpret
   preparó con su MIR en su primer arranque.
4. El MIR se traduce a instrucciones que pertenecen a Rusterpret. Trabajan sobre bytes: los tamaños,
   los desplazamientos de los campos y la disposición de los enums son los del propio compilador. El
   proceso de análisis conserva las funciones traducidas de la biblioteca estándar para la siguiente
   preparación de la misma página, y envía las instrucciones y las constantes de vuelta al servidor.
   Las funciones de biblioteca conservadas viajan una sola vez: tras la primera preparación de una
   página solo se envían las que se han añadido.
5. El intérprete propio de Rusterpret las ejecuta dentro del servidor, en un bloque de memoria por
   petición con constantes, una pila y un heap.
6. El resultado se envía como respuesta HTTP: un entero como texto plano, el texto como HTML, una
   respuesta de página con su estado, su `Location` y su cuerpo como HTML.

Para el código del usuario, el servidor nunca ejecuta `cargo run`, nunca inicia un programa nativo
generado y nunca usa Miri. La biblioteca estándar se interpreta igual que el código del usuario. Lo que
el intérprete aporta por sí mismo (reserva de memoria, también para el asignador de la biblioteca de C,
el mensaje de un pánico y el desenrollado de la pila que le sigue, intrínsecos, funciones matemáticas,
bytes aleatorios, salida estándar, el reloj, los archivos dentro de la carpeta servida, y lo que el
runtime de la biblioteca hace antes y después de `main`) figura en el registro de cambios.

### Recarga en vivo

En cada petición, Rusterpret lee el archivo de la página y compara su contenido con el último que
preparó para ese archivo. Solo se vuelve a preparar el contenido nuevo. Las instrucciones preparadas se
reutilizan en todas las peticiones siguientes. Un archivo roto o no admitido se recuerda del mismo
modo, así que no se analiza de nuevo en cada petición.

Cada página se prepara por separado. Mientras se analiza una página, las páginas ya preparadas siguen
respondiendo, y las peticiones del mismo contenido nuevo esperan una única preparación compartida.

Una página conoce los archivos a partir de los que se construyó: sus módulos, los archivos que
incluye y los archivos de módulo que el compilador buscó y no encontró. Cuando uno de ellos cambia o
aparece, la página se prepara de nuevo, y también cualquier otra página que lo use. Si uno de ellos
cambia mientras la página se está preparando, la petición que inició la preparación recibe su
resultado, y las peticiones que la esperaban comparten una nueva preparación.

Seis cabeceras de respuesta lo hacen visible:

| Cabecera | Significado |
| --- | --- |
| `X-Rusterpret-Version` | contador de contenidos de archivo preparados desde que se inició el servidor |
| `X-Rusterpret-Prepared` | `fresh` si esta petición preparó el contenido, `shared` si esperó la preparación de otra petición, `reused` en caso contrario |
| `X-Rusterpret-Error` | el tipo de fallo: `diagnostic`, `unsupported`, `runtime` o `compiler`. Ausente si no hubo fallo |
| `X-Rusterpret-Error-Kind` | qué ocurrió, cuando hubo un fallo: `panic`, `overflow`, `index` y los demás tipos del miembro `error`, véase [Las operaciones](#las-operaciones). Desde la 0.1.23 |
| `X-Rusterpret-Steps` | pasos del intérprete ejecutados en esta petición |
| `X-Rusterpret-Hidden` | el archivo `.html` que oculta un archivo `.rs` del mismo nombre |

### Respuestas

| Situación | Estado | Cuerpo |
| --- | --- | --- |
| Número | 200 | el número como texto plano, por ejemplo `16` |
| Texto | 200 | el texto como HTML |
| Respuesta de página | su estado | su cuerpo como HTML, con `Location` si la tiene |
| Otro archivo de una carpeta | 200 | el archivo, con el tipo de su extensión |
| Carpeta sin `/` final | 301 | `Location` con la `/` |
| `x` repetido o que no es un `i32`, o ausente aunque `run` lo recibe | 400 | qué falla en `x` |
| Ninguna página ni archivo para la dirección, un fuente `.rs`, un archivo o una carpeta cuyo nombre empieza por un punto | 404 | qué archivos se buscaron |
| Un método distinto de `GET` y `POST` | 405 | `Allow: GET, POST` |
| Un formulario para una página sin `pub fn post`, o para un archivo | 405 | `Allow: GET` |
| Un formulario desde otro host u otro origen | 403 | aviso breve |
| Un formulario que no es `application/x-www-form-urlencoded` | 415 | aviso breve |
| Un formulario de más de 64 KiB | 413 | aviso breve |
| Un campo del formulario que falta, está repetido o no es de su tipo | 400 | qué falla en el campo |
| Cabecera de la petición empezada pero incompleta tras 5 segundos | 408 | aviso breve |
| Cabecera de la petición de más de 8 KiB | 431 | aviso breve |
| El archivo no compila | 500 | el diagnóstico del compilador, sin cambios hasta 128 KiB tal como los cuenta JSON |
| Un pánico que nada captura (desbordamiento, índice, `unwrap`, `panic!`), o un límite alcanzado | 500 | función, posición y el mensaje que imprimiría Rust nativo |
| El programa alcanzó algo que Rusterpret todavía no puede ejecutar | 501 | qué se alcanzó |
| Archivo no legible | 500 | el motivo |
| Un crate de crates.io activa `#![feature]`, o un manifiesto o una configuración con los que se compila el proyecto piden una característica inestable de cargo y cargo falla (desde 0.1.44; antes un 500) | 501 | el crate, o el archivo que la pide |
| Una página, un módulo o una biblioteca incorpora una tubería con nombre, un socket o un dispositivo (desde 0.1.28) | 501 | el archivo. El compilador esperaría en él o lo leería sin fin |
| Rust válido fuera de la parte admitida | 501 | posición y construcción |
| El proceso de análisis falló (pánico del compilador, aborto, proceso matado) | 503 | qué ocurrió. La siguiente petición inicia un nuevo proceso de análisis |
| Un archivo de cargo que el propio cargo no puede leer: una carpeta en el lugar de una configuración o de `Cargo.lock`, un error de sintaxis, un archivo sin permiso de lectura | 500 | la ruta y el motivo de cargo, como falla `cargo run` |
| Un archivo de cargo que Rusterpret no admite a propósito: una tubería con nombre u otro archivo especial, un archivo mayor de 16 MiB, `paths` en una configuración, un archivo que una configuración incorpora con `include` que es una tubería o mayor de 16 MiB, más de 64 archivos así, detrás de la interfaz un archivo incorporado fuera de la carpeta servida desde una configuración de ella y un archivo incorporado en ella que se alcanza por un enlace o tiene un segundo nombre, un valor de una configuración que contiene un salto de línea, `resolver.lockfile-path` y `build.build-dir`, una fuente de directorio con algo que no es un archivo | 501 | el archivo o el ajuste y el motivo |
| Una configuración de cargo por encima de la carpeta de caché impide preparar la biblioteca estándar | 501 | el archivo o la clave y la salida, véanse [Límites conocidos](#límites-conocidos-de-la-0149). La siguiente petición la prepara de nuevo |
| Algo en la carpeta de un proyecto en la carpeta de caché es un enlace o de otro tipo que lo que Rusterpret pone allí, o un enlace o un archivo está donde va la carpeta de una ejecución (desde la 0.1.49) | 503 | la ruta, y que lo elimines. No se escribe nada, véanse [Límites conocidos](#límites-conocidos-de-la-0149) |
| Una llamada de cargo duró más que `--cargo-limit` | 503 | el límite. La siguiente petición prepara de nuevo |
| Otro proceso ha retenido la preparación de la biblioteca estándar más tiempo que `--cargo-limit` (desde la 0.1.32) | 503 | el límite. La siguiente petición lo intenta de nuevo y toma la biblioteca que preparó el otro proceso |
| La biblioteca estándar todavía se está preparando tras un arranque sin ella, y la petición esperó `--analysis-limit` (desde la 0.1.32) | 503 | el límite. La preparación sigue, y las peticiones la comparten |
| La preparación tardó más que su límite | 503 | el límite, cuánto esperó la petición a un proceso de análisis libre y cuánto duró el análisis, o que ningún proceso de análisis quedó libre, y cómo cambiar el límite. Un proceso de análisis detenido se sustituye para la siguiente petición |

Una conexión que nunca envía nada se cierra sin respuesta. Los navegadores abren conexiones así por
adelantado.

Tras una corrección, la misma dirección vuelve a funcionar sin reiniciar. Un fallo del proceso de
análisis nunca termina el servidor: las páginas preparadas siguen respondiendo, y el contenido que
falló lo vuelve a analizar la siguiente petición.

Una preparación puede durar 30 segundos: la espera a un proceso de análisis libre, de los que como
máximo cuatro funcionan a la vez, y el análisis juntos. Si el proceso de análisis no ha respondido
para entonces, Rusterpret lo detiene. La petición que esperaba y todas las que esperaban con ella
reciben el mismo 503, que indica cuánto esperó la petición y cuánto duró el análisis. Las demás
páginas siguen respondiendo, y la siguiente petición inicia un nuevo análisis. `--analysis-limit`
fija otro límite. Las mediciones que respaldan los 30 segundos están en
[`BENCHMARKS.md`](BENCHMARKS.md).

Desde 0.1.27 un proceso de análisis responde antes de que el compilador haya desmontado su sesión.
La siguiente petición que toma ese proceso espera primero a ese desmontaje, como mucho un segundo;
un proceso que no ha terminado para entonces se detiene, la salida del servidor nombra el
desmontaje y la petición pasa a un proceso de análisis nuevo. Con un `--analysis-limit` de 1
segundo, esa espera puede llevar la petición al 503 del límite.

Desde 0.1.28 un crate que cargo compila de nuevo se traduce de nuevo: un proceso de análisis anota
el hash que el compilador da a cada crate y suelta lo que conservaba para una página cuando un crate
tiene otro. De 0.1.15 a 0.1.27 una página así respondía con el código antiguo del crate hasta que el
servidor arrancaba de nuevo. Sin la interfaz, un crate que incorpora una tubería con nombre espera
en cargo, como de forma nativa, hasta `--cargo-limit`, y recibe su 503.

### Errores en tiempo de ejecución y límites

La aritmética se comprueba exactamente igual que en una compilación de Rust en modo debug, porque las
comprobaciones son el mismo código. Un pánico que nada captura termina la petición, no el servidor,
después de que se ejecuten los destructores que hay en su camino:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Por la interfaz el mismo error llega como datos, con su tipo, su lugar y la cadena de llamadas: el
miembro `error`, véase [Las operaciones](#las-operaciones).

Cada petición puede ejecutar como máximo 100,000,000 de pasos, anidar como máximo 1,000 llamadas, usar
una pila de 4 MiB y un heap de 64 MiB. Un programa descontrolado se detiene con un mensaje claro y el
servidor sigue disponible. En la máquina de pruebas con Linux, el límite de pasos se alcanza al cabo de
unos 0.5 segundos.

Este presupuesto pertenece a la página en ejecución y se cuenta en pasos. La espera a un bloqueo de
archivo no cuenta pasos, porque la página no hace ningún trabajo mientras espera, y tiene un límite
propio en tiempo: 30 segundos, o `--lock-limit`. La espera de un tiempo tampoco cuenta pasos y tiene
un límite fijo, 10 segundos en una petición, véase [Hilos](#hilos). El límite de un análisis
pertenece a la preparación de la página y se mide en tiempo.

### Hilos

Desde la 0.1.47 una página puede iniciar hilos en Linux. Son hilos del intérprete, no del sistema:
todos los hilos de una petición se ejecutan en la única máquina de esa petición, uno cada vez. Un
hilo se ejecuta hasta que espera (un cerrojo, un `Condvar`, un canal, un `join`, `park`), hasta
que cede el turno (`yield_now`, `spin_loop`) o hasta que termina, y entonces sigue el siguiente que
puede ejecutarse. Ningún hilo se interrumpe en ningún otro punto. Así, dos peticiones a la misma
página con la misma entrada toman el mismo camino, con el mismo número de pasos, y lo que calcula
una página no depende de una carrera.

```rust
use std::sync::{Arc, Mutex};
use std::thread;

pub fn run(x: u64) -> u64 {
    let sum = Arc::new(Mutex::new(0));
    let workers: Vec<_> = (1..=4)
        .map(|part| {
            let sum = Arc::clone(&sum);
            thread::spawn(move || *sum.lock().unwrap() += part * x)
        })
        .collect();
    for worker in workers {
        worker.join().unwrap();
    }
    *sum.lock().unwrap()
}
```

Los pasos de todos los hilos cuentan contra el único límite de la petición, y también su memoria: la
pila de un hilo iniciado tiene 2 MiB, o lo que pida `Builder::stack_size`, y se toma de los 64 MiB
del heap. Así, con la pila por defecto una petición mantiene 31 hilos a la vez, y solo una página
que pide pilas más pequeñas alcanza el otro límite, 256 hilos que no han terminado. Donde la memoria
o ese número se agotan, `spawn` falla como en un sistema en su límite, con
`Os { code: 11, kind: WouldBlock, .. }`. Un programa que trata este error sigue con menos hilos, y
uno que usa `thread::spawn` entra en pánico: una página que inicia 400 hilos que esperan todos
cuenta 400 iniciados de forma nativa y 31 aquí. Los resultados se comparan con Rust nativo donde el
programa los fija: lo que un hilo devuelve a `join`, lo que contiene al final un cerrojo, un canal o
un atómico.

Cinco cosas difieren de un programa nativo, y cada una es un límite de esta versión:

1. **Un hilo que espera sin decirlo nunca recibe su respuesta.** Un bucle como
   `while !flag.load(Ordering::SeqCst) {}` espera a otro hilo sin una llamada al sistema, sin
   `yield_now` y sin `spin_loop`. De forma nativa el otro hilo pone la bandera entretanto. Aquí
   nunca se ejecuta, y la petición termina en el límite de pasos con 500. Falla; nunca calcula un
   valor erróneo. Con `std::hint::spin_loop()` o `thread::yield_now()` en el bucle se ejecuta como
   de forma nativa.
2. **Un límite de pila puede llegar antes que de forma nativa.** La pila de un hilo tiene el tamaño
   que tiene de forma nativa, pero un marco del intérprete no es el marco de la función compilada.
   Una recursión profunda en un hilo puede terminar con `stack limit of 2 MiB exceeded` donde el
   hilo nativo todavía tiene espacio, nunca al revés.
3. **Cuando termina el primer hilo, los demás se abandonan.** Después de que `run` haya devuelto,
   los hilos iniciados siguen solo mientras el final de la petición espera a uno de ellos. Un hilo
   al que nadie esperó con join se detiene donde estaba, y lo que habría hecho después no ocurre,
   donde de forma nativa podría haber seguido. Después de `exit` en cualquier hilo y después de un
   error en el primer hilo los demás se abandonan enseguida, y la respuesta es esa salida o ese
   error. El hilo que llamó a `exit` se cierra como de forma nativa: sus valores locales de hilo se
   abandonan y se escribe lo que había en el búfer de la salida estándar. Donde el final de una
   petición necesita un cerrojo que tiene un hilo abandonado, el programa nativo se cuelga, porque
   ese hilo nunca lo suelta. Aquí una petición que devolvió termina como interbloqueo, y una que
   terminó con un pánico o con `exit` conserva esa respuesta.
4. **El orden de la salida que escriben varios hilos a la vez no se compara.** Sigue el orden
   descrito arriba y es el mismo en cada ejecución, pero es uno de los órdenes que puede mostrar un
   programa nativo, no el que muestra.
5. **Un hilo iniciado no se ejecuta antes de que el que lo inició espere o ceda el turno.** Un bucle
   que inicia 40 hilos y suelta sus handles mantiene 40 pilas a la vez y falla en el 32.º con
   `WouldBlock`, donde de forma nativa cada hilo termina antes de que empiece el siguiente:

   ```rust
   for round in 0..40 {
       drop(thread::spawn(move || round));
   }
   ```

   Con un `join`, o un `thread::yield_now()` después de cada inicio, se ejecutan los 40.

Una página cuyos hilos esperan todos, sin que quede ninguno que pueda despertar a otro, se colgaría
de forma nativa. Aquí termina enseguida con 500, `X-Rusterpret-Error: runtime` y
`X-Rusterpret-Error-Kind: deadlock`: `every thread of the page waits and none can wake another`.
Esto, a propósito, no es lo que hace el programa nativo, que espera para siempre; `lock` sigue
siendo el tipo de una espera a un bloqueo de archivo que alcanzó su límite de tiempo.

Desde la 0.1.48 una página espera un tiempo en Linux, con hilos o sin ellos: `thread::sleep`,
`park_timeout`, `recv_timeout`, `Condvar::wait_timeout` y `wait_timeout_while`. El tiempo se espera
de verdad, en el reloj de la máquina. Una espera a la que se despierta a tiempo responde como de
forma nativa, y una a la que no se despierta responde como de forma nativa cuando ha llegado su
tiempo. Los hilos que duermen a la vez esperan juntos: dos hilos que duermen 6 segundos cada uno
cuestan a la petición 6 segundos, no 12, y la máquina duerme solo mientras ningún hilo puede
ejecutarse. Un hilo que cede el turno (`yield_now`, `spin_loop`) más de 128 veces seguidas
mientras ningún otro puede ejecutarse y al menos uno duerme hace esperar también a la máquina, hasta
el tiempo más temprano y como mucho 1 ms, así que `while !handle.is_finished() { thread::yield_now() }`
junto a hilos que duermen responde como de forma nativa. Esta espera cuenta para el límite de abajo,
y tras sus primeras 128 vueltas un bucle así da unas 1,000 vueltas por segundo; sin un hilo que
duerma no cambió nada. El compás necesita un hilo que ceda el turno solo: donde dos o más hilos
ceden el turno junto a un hilo que duerme, uno de ellos siempre puede ejecutarse, y giran sin pausa
hasta que ha llegado un tiempo o el límite de pasos termina la petición, como giran de forma nativa
dos hilos así. Se compara con Rust nativo que una página duerme al menos tanto como pidió, en qué
orden despiertan los hilos que duermen y qué devuelve una espera con un límite de tiempo. No se
compara cuánto más de lo pedido tarda una espera, ni el orden cuando un tiempo y un despertar llegan
en el mismo momento.

Dos cosas de aquí no son, a propósito, lo que hace el programa nativo:

- **Una petición espera un tiempo como mucho 10 segundos,** contados sobre toda la petición en el
  reloj de la máquina. El límite es fijo, como el límite de pasos, y ninguna opción lo cambia. La
  máquina nunca duerme más allá de él: una espera que lo pasaría termina la petición enseguida,
  antes de esa espera, con 500, `X-Rusterpret-Error: runtime` y `X-Rusterpret-Error-Kind: wait`.
  Así, `thread::sleep(Duration::from_millis(10_000))` vuelve al cabo de 10 segundos, y con `10_001`
  la petición termina en milisegundos, donde el programa nativo duerme y sigue. Esto vale donde
  ningún hilo puede ejecutarse. Donde un hilo cede el turno junto a un hilo que duerme más allá del
  límite, los compases corren hasta el límite y `wait` llega al cabo de 10 segundos: el hilo que
  cede el turno no tiene que esperar al que duerme, y una página que vuelve mientras un hilo que
  dejó atrás todavía duerme responde enseguida, como de forma nativa. Una espera sin tiempo, a un
  cerrojo o a un canal, no cuenta; donde nadie puede terminarla, es un `deadlock` como antes.
- **`std::thread::available_parallelism()` responde 1,** tenga la máquina los procesadores que
  tenga, porque los hilos de una petición se turnan en un único intérprete. Se compara con un
  programa nativo ligado a un procesador (`taskset -c 0`).

El servidor responde a otras peticiones mientras una página duerme. Un cliente que cierra la
conexión no termina su petición: la página sigue durmiendo hasta su final o hasta el límite. En el
playground valen los mismos 10 segundos. Las llamadas de una sesión se ejecutan una tras otra, así
que tres llamadas que duermen cada una se esperan entre sí, mientras otras sesiones y el propio
playground responden; `--call-limit` se vigila desde fuera como antes y termina una sesión cuya
llamada tarda más, lo que por debajo de 10 segundos llega antes que el límite de la página.

Una página que llama a mano a la llamada al sistema `clock_nanosleep` recibe 501 para cada reloj
distinto de `CLOCK_MONOTONIC` y para otros flags, y `futex` con `FUTEX_CLOCK_REALTIME` es 501. En
macOS `available_parallelism` y cada espera de un tiempo se responden con 501: `thread::sleep`,
`Condvar::wait_timeout`, y `park_timeout` y `recv_timeout` donde tendrían que esperar. Una espera
sin tiempo, y una que no necesita esperar porque al hilo se le hizo unpark o un mensaje ya está,
responden como de forma nativa. Hasta la 0.1.47 `park_timeout` volvía allí enseguida y
`recv_timeout` mantenía ocupado un procesador hasta su tiempo o el límite de pasos. El rechazo de
estos dos se ejecutó en un Mac con 20 ms, 3 s y 15 s. Una página que llama a mano
a la llamada al sistema `futex` recibe 501 para cada operación sin `FUTEX_PRIVATE_FLAG`, porque aquí
ningún futex se comparte entre procesos. En macOS el inicio de un hilo se responde con 501
`the start of a thread`, como antes de la 0.1.47.

Desde la 0.1.48 los hilos y las esperas de un tiempo se ejecutan también en un crate de crates.io y
bajo `--analysis-memory`. Aún no comprobado: Linux sobre aarch64, macOS, y `thread::sleep_until`,
que es inestable.

## MCP y API

Todo lo que haces a mano con Rusterpret también lo puede hacer un programa: listar las páginas, leer y
escribir los fuentes, ejecutar una página con valores, leer las advertencias y los diagnósticos del
compilador como datos y leer lo que el servidor anotó en su log. Hay dos vías de entrada, y ambas ofrecen las mismas once operaciones:

- un servidor MCP para asistentes que hablan el Model Context Protocol,
- una API HTTP con JSON para scripts y editores.

### Las operaciones

| Operación | Qué hace | Cambia archivos |
| --- | --- | --- |
| `about` | versión, toolchain, qué se sirve, dónde encuentra un navegador el sitio, los límites de una petición, cuántas páginas se mantienen preparadas | no |
| `pages` | cada archivo de la carpeta con la dirección que responde por él, si la hay | no |
| `describe` | prepara una página como lo haría una petición: los parámetros de `run` con sus tipos de Rust, qué devuelve, los parámetros de `post` para una página que acepta un formulario, los archivos a partir de los que se construyó, y las advertencias del compilador o su diagnóstico | no |
| `run` | ejecuta una página con valores con nombre, exactamente igual que una petición `GET` con esos parámetros, o con `form` envía esos campos como formulario con `POST`, al que responde `pub fn post` de la página | a través de la página que ejecuta |
| `get` | responde a cualquier dirección como se le responde a un navegador, tanto páginas como archivos | a través de la página que ejecuta |
| `evaluate` | analiza y ejecuta un texto fuente con `pub fn run` sin escribir ningún archivo, o con `form` su `pub fn post` | a través de la página que ejecuta |
| `read` | el contenido de un archivo, incluidos los fuentes de Rust | no |
| `write` | crea o reemplaza un archivo, a partir de texto o de base64, y las carpetas que llevan hasta él | sí |
| `move` | mueve o renombra un archivo o una carpeta. No se reemplaza nada: la ruta nueva debe estar libre | sí |
| `remove` | borra un archivo o una carpeta vacía | sí |
| `log` | líneas del log del servidor: preparaciones, peticiones y lo que imprimieron las páginas, y con una petición que falló su `error` | no |

`run`, `get` y `evaluate` devuelven lo que recibe un navegador: `status`, `content_type`, `headers` y
`body`, y en `printed` lo que la página escribió en la salida estándar y en la salida de error
estándar. Una página que no compila no es una operación fallida. Es una respuesta con el estado 500 y
el diagnóstico en `body`, como en el navegador.

Una respuesta que viene de una página lleva además `diagnostics`: lo que el compilador informó sobre
el fuente que se ejecutó, las advertencias de una página que aceptó, y los errores y advertencias de
una que no aceptó. Cada entrada tiene `level`, `code` (el lint, como `unused_variables`, o el código
del error, como `E0308`), `message`, `file`, `line`, `column`, `end_line`, `end_column` y las
`notes` del compilador como texto. `version` nombra el estado preparado al que pertenecen, el
contador que llevan `X-Rusterpret-Version` y `describe`, para que una advertencia sobre un fuente que
ya se sustituyó nunca se tome por actual. Una petición que encuentra la página preparada recibe las
mismas entradas sin un segundo análisis. `describe` lleva lo mismo, y `evaluate` lleva las entradas
sin versión. Llegan como máximo 1,000 entradas, con 128 KiB en total como máximo tal como se escriben
en JSON, escapes incluidos, y un mensaje o una nota de más de 4,096 bytes de JSON se corta y termina
con el número de bytes omitidos;
`truncated` dice cuándo se omitieron entradas, y `omitted` cuántas. Las entradas llegan en el orden
en que el compilador las informó; entre funciones distintas ese orden puede cambiar de una
preparación a la siguiente, como con el propio `rustc`, así que no te apoyes en él. Un archivo dentro
de la carpeta servida se nombra por su ruta allí, un archivo de fuera con un marcador, `<toolchain>`
para la biblioteca estándar, y ningún campo contiene una línea del fuente. Para un error dentro de
una macro de otro crate, las entradas nombran el lugar dentro de la macro, como hace
`rustc --error-format=json`, y el texto nombra el lugar donde se llama a la macro. El texto de
`body` y del navegador es el texto del compilador, sin cambios, hasta 128 KiB tal como los cuenta
JSON: un texto más largo se corta, y su última línea dice cuántos bytes se omitieron. Así una
respuesta con ambos queda por debajo de 1 MiB, también por MCP, que escribe el resultado dos veces. El
límite de 1,048,576 bytes de un cuerpo cuenta los bytes tal como son, como desde la 0.1.2.

Desde la 0.1.23 una respuesta que no es la respuesta de la propia página lleva además `error`: el
motivo, como datos. `class` es el valor de `X-Rusterpret-Error`. `kind` dice qué ocurrió: `panic`,
`overflow`, `division`, `index`, `unwrap_none`, `expect_none` y `unwrap_err` para un pánico;
`stack`, `steps`, `memory` y `lock` para un límite de una petición; desde la 0.1.47 `deadlock` para
una página cuyos hilos esperan todos; desde la 0.1.48 `wait` para una petición que habría
esperado un tiempo de más de 10 segundos; `abort`, `exit` y `access` para
un final; `unsupported`, `outside` y `hidden` para lo que una página no puede hacer aquí; `response`
para un estado o un destino que una respuesta no puede llevar; y `diagnostic`, `unsupported` y
`compiler` para una página que no se ejecutó. El tipo de un pánico se lee de la función de la
biblioteca estándar que lo lanzó, no del texto de su mensaje; un camino que esta versión no conoce
es `panic`, y un cliente que encuentra un tipo que no conoce puede tratarlo como `panic`. `message`
es el mensaje sin su lugar, `location` tiene `file`, `line` y `column`, para un pánico el lugar que
nombra Rust nativo, y `function` es la función a la que el cuerpo culpa. `trace` es la cadena de
llamadas, la más interna primero: una función de la página o de una biblioteca local con el lugar
donde estaba, una función de la biblioteca estándar o de una dependencia solo con su nombre.
`version` es el estado preparado, como en `diagnostics`. Para la página de [Un valor desde la
dirección](#un-valor-desde-la-dirección) y `x=2000000000`:

```json
{"version":1,"class":"runtime","kind":"overflow","status":500,"message":"attempt to multiply with overflow","function":"double","location":{"file":"hello.rs","line":2,"column":5},"trace":[{"function":"double","file":"hello.rs","line":2,"column":5},{"function":"run","file":"hello.rs","line":6,"column":27}],"truncated":false,"omitted":0}
```

`describe` lleva el mismo miembro para una página rechazada, `evaluate` lo lleva sin versión, y
`log` lo lleva en la línea de la petición, de modo que un programa que lee el registro obtiene el
error de una petición que hizo un navegador. Un mensaje tiene como máximo 4,096 bytes de JSON y se
corta como en `diagnostics`, el nombre de una función como máximo 256 bytes, y `trace` como máximo
32 llamadas: de una cadena más larga las 24 más internas y las 8 más externas, con `truncated` y con
`omitted` para las llamadas omitidas entre ellas. Un archivo fuera de la carpeta servida se nombra
con un marcador, como en `diagnostics`. Para una página rechazada, `message` es el texto del cuerpo
y nada más. El cuerpo y las demás cabeceras son lo que eran en la 0.1.22. Un error del propio
intérprete no lleva `error`; lo dicen su estado, su cabecera y su cuerpo. El tipo sigue el camino
que tomó la biblioteca estándar, no la intención del código fuente: `map[key]` con una clave que
falta es `expect_none`, porque la biblioteca llama allí a `expect`. Mientras la interfaz está
encendida, el cuerpo de un error en ejecución, `printed` y el registro nombran un archivo fuera de
la carpeta servida con los mismos marcadores, desde la 0.1.23; antes nombraban la ruta entera de un
crate en el cargo home. Desde la 0.1.24 el propio programa lleva el marcador: el lugar de un pánico
que una página atrapó, `file!()` de un crate y la carpeta de su manifiesto son `<cargo-home>/…`,
`<toolchain>/…` o `<outside>/…` ya como valores, en cualquier forma en que una página los dé, y el
texto de un diagnóstico del compilador también los nombra así; véase [Qué puede leer una página
mientras la interfaz está activa](#qué-puede-leer-una-página-mientras-la-interfaz-está-activa). Una
operación que es rechazada ella misma,
como `read` de una ruta fuera de la carpeta, responde como antes con un estado HTTP propio y un
objeto `error` con `kind` y `message`: esa es la respuesta de la operación y no un miembro de un
resultado.

Las instrucciones del servidor MCP, el prompt `new-page` y las descripciones de `describe` y `run`
dicen qué tipos pueden tener los parámetros de `pub fn run` y `pub fn post`, con las palabras de la
respuesta 501 que rechaza otro tipo, así que un asistente conoce la regla antes de su primera página.

Una página es Rust corriente y puede escribir, mover y borrar archivos en la carpeta servida, así que
`run`, `get` y `evaluate`, que ejecutan páginas, también pueden cambiar archivos. MCP las marca, igual
que `write`, `move` y `remove`, como herramientas que pueden cambiar algo (`readOnlyHint` false,
`destructiveHint` true), y `GET /.rusterpret/api` las lista con `runs_pages`. Una página no llega a
ningún otro ordenador: un socket y la resolución de un nombre terminan la petición con 501, porque el
intérprete no ejecuta esas llamadas. Por eso todas las herramientas dicen `openWorldHint` false.

Un archivo se nombra por su ruta dentro de la carpeta servida, por ejemplo `blog/post.rs`. Se rechazan
una ruta que sale de la carpeta, un nombre que empieza por un punto y un enlace que lleva fuera o a un
nombre así. Cuando Rusterpret sirve un archivo en lugar de una carpeta, solo se puede leer y escribir
ese archivo. `pages` y `describe` nombran los archivos tal como los acepta `read`. `pages` no entra en
una carpeta que es un enlace. De un enlace, `remove` borra el enlace y nunca aquello a lo que lleva, y
`move` no mueve enlaces. Cada operación recorre su ruta desde un descriptor abierto de la carpeta
servida y usa el último nombre de forma relativa a la carpeta abierta que lo contiene, como las
llamadas de una página, así que una carpeta sustituida por un enlace entre la comprobación de una
ruta y su uso no puede sacar fuera una operación.

Una respuesta lleva como máximo 1,048,576 bytes de un cuerpo, de un archivo y de lo que imprimió una
página. Un cuerpo más largo se corta y `truncated` lo indica, un archivo más largo lo rechaza `read`, y
`printed_bytes` dice cuánto imprimió una página en total. `write` acepta tanto como devuelve `read`. El
texto llega como texto. El contenido que no es UTF-8, o que contiene caracteres de control distintos
del tabulador, el salto de línea y el retorno de carro, llega en base64, y `encoding` dice cuál de los
dos es. `write` acepta ambos del mismo modo, así que una imagen se puede leer de un lugar y escribir en
otro.

`pages` lista como máximo 5,000 archivos e indica en `truncated` si hay más. `log` devuelve las 200
líneas más recientes de las últimas 2,000 que conserva el servidor o, con `after`, las líneas que
siguen a un número de línea. Las líneas conservadas contienen 512 KiB de texto como máximo, así que
son menos cuando las líneas son largas. Una línea de más de 1,024 bytes se corta allí y termina con
su longitud completa.

### MCP para un asistente

```console
$ rusterpret mcp ./site
```

Esto habla MCP por la entrada estándar y la salida estándar. Así es como un cliente MCP inicia un
servidor local, de modo que la línea de arriba es el comando que le das a tu cliente. La mayoría de
los clientes lo aceptan de esta forma:

```json
{
  "mcpServers": {
    "rusterpret": {
      "command": "rusterpret",
      "args": ["mcp", "/path/to/site"]
    }
  }
}
```

Para Claude Code, lo mismo es un solo comando. Sigue la ayuda del propio cliente y no se ejecutó para
esta versión:

```console
$ claude mcp add rusterpret -- rusterpret mcp /path/to/site
```

El repositorio es también un marketplace para Claude Code. Su plugin arranca `rusterpret mcp` sobre
la carpeta en la que trabaja Claude Code, con un puerto que elige el sistema:

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

El plugin no contiene ningún programa, así que `rusterpret` tiene que estar en el `PATH`. El
2026-12-04, Claude Code 2.1.336 lo instaló en el MacBook con estos dos comandos, con una copia de
trabajo de esta versión en lugar de `LEVOGNE/rusterpret`. Instalado con `--scope local` para una
carpeta, listó sus 11 herramientas en `/mcp` y creó una página a través de él. Desde GitHub todavía
no se ha instalado. La página respondió primero con 501, porque su parámetro era un
`Option<String>`, y el asistente lo corrigió a `Option<&str>` a partir del mensaje.

En este modo nada escucha en un puerto y no hay token: solo el programa que inició Rusterpret puede
hablar con él. El log va a la salida de error estándar.

Con un puerto, el asistente mira el mismo sitio que tú. El asistente trabaja por MCP, y tú abres las
páginas en el navegador. `about` le indica la dirección al asistente:

```console
$ rusterpret mcp ./site --port 8787
```

Lo que ofrece el servidor MCP:

| Parte de MCP | Lo que ofrece Rusterpret |
| --- | --- |
| Herramientas | las once operaciones. Cada una tiene un esquema de entrada y un esquema de salida. Un resultado llega como `structuredContent` y como el mismo JSON en un bloque de texto |
| Recursos | cada archivo de la carpeta servida bajo su dirección `file://`, y una plantilla para un archivo por su ruta |
| Prompts | `new-page`, `fix-page` y `explain-page`: tres instrucciones que guían a un asistente por las herramientas |
| Revisiones del protocolo | `2026-07-28` sin negociación inicial, y `2025-11-25`, `2025-06-18`, `2025-03-26` y `2024-11-05` con `initialize`. Hasta 16 mensajes en un array JSON, que la revisión `2025-03-26` permite, se responden en un array |
| Transportes | entrada y salida estándar y, con `--api` y el token, HTTP en `/.rusterpret/mcp`: una respuesta JSON por cada petición, y el estado 202 sin cuerpo para un mensaje que no pide ninguna |

Una operación que se rechaza, por ejemplo una ruta fuera de la carpeta, es un resultado de herramienta
con `isError` y el motivo. Una herramienta desconocida y una petición mal formada son errores de
protocolo.

Rusterpret no envía notificaciones. Un cliente se entera de que un archivo cambió cuando vuelve a
preguntar. No hay muestreo, elicitación, autocompletado ni tareas.

El MCP Registry oficial vincula una entrada con un crate mediante una línea en el README de ese
crate. Esta es la línea de Rusterpret:

`mcp-name: io.github.LEVOGNE/rusterpret`

Rusterpret también figura en el [directorio MCP de Glama](https://glama.ai/mcp/servers/LEVOGNE/rusterpret). Allí puedes ver sus herramientas, consultar su puntuación de calidad y probarlo con el [MCP Inspector](https://glama.ai/mcp/inspector) antes de instalarlo.

### La API HTTP

La API está desactivada hasta que la activas:

```console
$ RUSTERPRET_TOKEN=my-secret rusterpret serve ./site --api
rusterpret 0.1.49 serving /home/you/site
http://127.0.0.1:8787/
api http://127.0.0.1:8787/.rusterpret/api and mcp http://127.0.0.1:8787/.rusterpret/mcp, token from RUSTERPRET_TOKEN
```

Sin `RUSTERPRET_TOKEN`, Rusterpret crea un token nuevo en cada arranque, 16 bytes de la fuente de
aleatoriedad del sistema, y lo imprime en esa línea.

Una operación que no escribe, mueve ni borra ningún archivo por sí misma acepta `GET` con una
consulta o `POST` con un objeto JSON, también `run`, `get` y `evaluate`. Una operación que cambia
archivos por sí misma solo acepta `POST`:

```console
$ curl -H 'Authorization: Bearer my-secret' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/double'
{"page":"/double","kind":"program","file":"double.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"state":"ready","parameters":[{"name":"x","type":"i32","example":"7"}],"returns":"integer","content_type":"text/plain; charset=utf-8","library_functions":{"kept":975,"translated":1},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"page":"/double","arguments":{"x":21}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":200,"content_type":"text/plain; charset=utf-8","headers":{"X-Rusterpret-Steps":"443","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"reused"},"body":"42","encoding":"utf-8","bytes":2,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' \
       -d '{"file":"triple.rs","content":"pub fn run(x: i32) -> i32 {\n    x * 3\n}\n"}' \
       http://127.0.0.1:8787/.rusterpret/api/write
{"file":"triple.rs","bytes":40,"created":true}
$ curl 'http://127.0.0.1:8787/triple?x=14'
42
```

`GET /.rusterpret/api` lista las operaciones con sus esquemas.

| Situación | Estado | Cuerpo |
| --- | --- | --- |
| La operación se llevó a cabo | 200 | su resultado como JSON |
| Falta un argumento o es incorrecto, o la operación necesita `POST` | 400 | `{"error":{"kind":"invalid","message":…}}` |
| Sin token o con uno incorrecto | 401 | tipo `unauthorized` |
| Una ruta que el servidor no puede tocar, o una petición desde otro origen | 403 | tipo `denied` |
| No existe ese archivo o esa operación | 404 | tipo `missing` |
| Un método distinto de `GET` y `POST` | 405 | tipo `invalid` |
| Un cuerpo de más de 4 MiB, en una petición que lleva el token | 413 | aviso breve |
| Un cuerpo de `POST` que no se declara como `application/json` | 415 | tipo `invalid` |
| El sistema de archivos se negó | 500 | tipo `failed` |

### Quién puede acceder a ella

El servidor solo escucha en `127.0.0.1`, con `--api` y sin ella. La interfaz solo responde a una
petición cuando lleva el token, va dirigida a `127.0.0.1` o a `localhost` con el puerto del servidor
y no nombra ningún otro origen. Por eso una página web abierta en tu navegador no puede llamarla,
aunque se ejecute en la misma máquina.

Mientras la interfaz está activa, con `--api` o con `rusterpret mcp --port`, el servidor responde
también a una página y a un archivo solo cuando la petición va dirigida a `127.0.0.1` o a `localhost`
con el puerto del servidor. Una petición que nombra otro host en su cabecera `Host` recibe 403 y el
nombre por el que preguntó. Esto apunta a una página web cuyo propio nombre se hizo llevar a
`127.0.0.1`: sus peticiones siguen llevando ese nombre. No se probó contra un navegador.
`--host <name>` añade un nombre, escrito exactamente como la petición escribe la cabecera `Host`, por
ejemplo `--host dev.example:8787`. La interfaz misma sigue respondiendo solo a `127.0.0.1` y a
`localhost`. Sin la interfaz, `rusterpret serve` responde como antes a cualquier nombre, para que un
túnel o un proxy delante de tu propio sitio siga funcionando.

Quien tiene el token puede escribir y borrar archivos dentro de la carpeta servida, y nada fuera de
ella. Rusterpret imprime en su log un token que ha creado él mismo, así que guarda ese log para ti, o
define `RUSTERPRET_TOKEN`.

### Qué puede leer una página mientras la interfaz está activa

Una página es código fuente de Rust, y el código fuente de Rust puede incorporar otros archivos y el
entorno mientras se compila: `include_str!("../notes.txt")`, `#[path = "/somewhere/else.rs"]`,
`option_env!("HOME")`. En las páginas que escribes tú, eso es Rust normal. Un programa que escribe
páginas por ti podría usarlo para leer lo que nunca le enseñaste. Por eso, mientras la interfaz está
activa, con `--api` o con `rusterpret mcp`:

- una página solo se compila a partir de archivos que la propia interfaz puede leer: archivos dentro
  de la carpeta servida cuyo nombre no empieza por un punto y, cuando se sirve un solo archivo,
  únicamente ese archivo, así que sirve la carpeta cuando una página tenga módulos. Para cualquier
  otro archivo, el compilador notifica que no pudo leerlo, también cuando un enlace dentro de la
  carpeta lleva hasta él, y el diagnóstico termina con los archivos que no se leyeron, tal como los
  escribió la página. Los fuentes de la biblioteca estándar siguen siendo legibles, porque los
  diagnósticos los citan,
- desde la 0.1.25 el compilador no lee por sí mismo ningún archivo que se le haya denegado. Para
  `include!` y `#[path]` recibe en su lugar un texto fuente con `compile_error!`, el mismo tanto si
  el archivo existe como si falta, es una carpeta o no es texto; el diagnóstico nombra ese archivo
  en la línea 1. Hasta la 0.1.24 el parser del compilador volvía a leer por sí mismo un archivo
  denegado y citaba una línea de él cuando no era UTF-8, y resolvía una ruta relativa desde la
  carpeta en la que se arrancó el servidor, donde nombraba archivos de esa carpeta en una
  sugerencia. El análisis trabaja ahora en una carpeta vacía de la caché, así que la sugerencia
  «use `mod x`» para un módulo que se usa y no se declara ya no aparece mientras la interfaz está
  activa, y el lugar de un diagnóstico se forma a partir de su nombre, nunca siguiendo un enlace,
- el análisis de un archivo suelto se ejecuta con un entorno vacío, así que `option_env!` no
  encuentra nada y `env!` no compila. En un proyecto se ejecuta con las variables que cargo da al
  paquete, como `CARGO_PKG_NAME`, y nada más del entorno: una configuración de cargo que fija
  `[env]` rechaza el proyecto con 501,
- mientras la interfaz está activa, un proyecto se compila y se ejecuta en un entorno vacío, y la
  medida es `cargo run` en un entorno vacío, no en el del servidor. Una variable que cargo mismo
  fija para la unidad se entrega como de forma nativa o, donde no, se rechaza con 501 y su nombre.
  Un ajuste de cargo en el entorno del servidor rechaza el proyecto con 501 sin nombre, pregunte la
  página por lo que pregunte. Cualquier otra variable del servidor, como `HOME`, falta, y la
  respuesta es la misma tenga el servidor la variable o no, de modo que ninguna página puede saber
  qué nombres has fijado,
- una página en ejecución solo alcanza con `std::fs` esos mismos archivos: únicamente el archivo
  servido cuando se sirve un solo archivo y, en otro caso, ninguna ruta con una parte que empiece por
  un punto. Otra ruta termina la petición con 501, igual que una ruta fuera de la carpeta, y lo
  mismo un listado que alcanza un nombre así, y un enlace a un nombre así. Una página mueve enlaces
  como de forma nativa, porque cada ruta que comprueban el servidor, la interfaz y el compilador se
  usa donde se comprobó, y los crea como de forma nativa, salvo que un destino con `..` termina la
  petición con 501.
- En un proyecto con un `Cargo.toml`, cargo lee los manifiestos que nombra el proyecto, y una
  dependencia de ruta o `package.workspace` puede nombrar una carpeta fuera de la carpeta servida.
  Ninguna respuesta y ninguna línea del registro muestra una línea de un archivo así ni el nombre de
  su paquete. El tipo de fallo sigue diciendo a un programa si una ruta que eligió contiene un
  `Cargo.toml` que cargo puede leer, uno que no puede leer, o ninguno; esto se queda así, ver [Una
  biblioteca de crates.io](#una-biblioteca-de-cratesio).
- en un workspace, `members = ["crates/*"]` responde 501 mientras la interfaz está activa, y lo
  mismo todo patrón con una parte que empieza por `*`, `?` o un conjunto que contiene el punto. Un
  patrón así encuentra nombres que empiezan por un punto, como en cargo, y su respuesta diría a un
  programa si un archivo como `.env` está ahí. Escribe `members = ["crates/[a-z]*"]`, que funciona
  con la interfaz y sin ella, o nombra los miembros uno a uno; ver [Tus propias
  bibliotecas](#tus-propias-bibliotecas).
- desde la 0.1.24 un programa no conoce por sus propios valores ningún lugar fuera de la carpeta
  servida. El lugar de un pánico dentro de la biblioteca estándar es
  `<toolchain>/lib/rustlib/src/rust/library/…`, y un crate se compila de modo que `file!()`, cada
  lugar de un pánico en él y `env!("CARGO_MANIFEST_DIR")` empiecen por `<cargo-home>/` para un
  crate debajo del cargo home y sean `<outside>/` y el nombre de su carpeta para un crate de un
  origen en otro sitio. La respuesta son los mismos bytes dondequiera que esté el cargo home. El
  texto de un diagnóstico nombra esos lugares con los mismos marcadores, con las líneas de código
  fuente que citaba antes; de la 0.1.16 a la 0.1.23 ese texto llevaba la ruta de la toolchain y del
  cargo home, mientras que los datos a su lado llevaban los marcadores,
- desde la 0.1.24 `option_env!` y `env!` en el código de un crate no encuentran ninguna de las
  variables del servidor: del entorno, el compilador de un crate recibe `CARGO_PKG_…`,
  `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` y las dos rutas de su manifiesto como marcadores.
  Hasta la 0.1.23 un crate leía `PATH`, `HOME`, `TMPDIR` y las rutas que fijan cargo y Rusterpret,
  con `option_env!`. Un crate que incorpora un archivo por
  `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` no compilaba detrás de la interfaz en la 0.1.24 y la
  0.1.25; desde la 0.1.26 sí compila, porque el compilador encuentra el archivo detrás del marcador,
- desde la 0.1.26 un crate se compila dentro de Rusterpret mientras la interfaz está activa, solo a
  partir de los archivos de su propia carpeta: la carpeta de su manifiesto, mediante un recorrido
  que no sigue ningún enlace hacia fuera de ella, y los fuentes de la biblioteca estándar. Un crate
  que incorpora otro archivo, por una ruta absoluta o con `..`, no compila, la página responde 500,
  y ningún byte de ese archivo llega a una respuesta ni al registro. Hasta la 0.1.25 el compilador
  real compilaba un crate con tus derechos, y un crate escrito para ello podía incorporar cualquier
  archivo que tú puedas leer, también el entorno del servidor a través de `/proc`. Un crate que
  incorpora de buena fe un archivo fuera de su carpeta deja de compilar detrás de la interfaz; sin
  la interfaz compila como con cargo,
- desde la 0.1.26 una página y una biblioteca local no incorporan ningún archivo por una ruta
  absoluta mientras la interfaz está activa. Nombra un archivo de la carpeta servida por una ruta
  relativa y un archivo de un crate por su marcador, `<cargo-home>/…` o `<outside>/…`; el rechazo lo
  dice. Solo `include_str!` e `include_bytes!` de un archivo de la carpeta servida siguen aceptando
  su ruta absoluta. Hasta la 0.1.25 un módulo nombrado por una ruta absoluta hacía que el compilador
  buscara a su lado, a través de un enlace que pusiste, archivos fuera de la carpeta servida, y una
  ruta real dentro de un crate distinguía una conjetura acertada de una errónea,
- desde la 0.1.26 lo que imprime una página y el texto de un error en tiempo de ejecución vuelven
  tal como los escribió el programa. De la 0.1.23 a la 0.1.25 una ruta del cargo home, de la
  toolchain o de la carpeta de caché en ese texto se sustituía por su marcador, lo que confirmaba
  una conjetura,
- **la ruta de la carpeta servida no se oculta.** Un programa detrás de la interfaz sabe dónde está
  la carpeta: `env!("CARGO_MANIFEST_DIR")` de la página, `std::env::current_dir()`,
  `std::fs::canonicalize` y `std::path::absolute` dan su ruta absoluta, y también un mensaje sobre
  el proyecto,
- desde la 0.1.31 **no se sustituye ningún texto detrás de la interfaz.** Una ruta del cargo home,
  de la carpeta de caché o de la toolchain que un programa escribió él mismo, en un
  `compile_error!`, en una línea que el compilador cita, en un flag para el compilador o como nombre
  de un archivo, vuelve tal como se escribió, acertada o equivocada, y un archivo fuera de la carpeta
  servida que una página nombró ella misma es `<outside>` en los datos. Los marcadores
  `<cargo-home>/…`, `<cache>/…`, `<copy>/…` y `<toolchain>/…` solo aparecen donde el compilador o
  Rusterpret nombran una ruta propia: un crate se compila de modo que el propio compilador imprime
  `<cargo-home>/…`, y un mensaje de Rusterpret nombra una ruta donde la escribe. Hasta la 0.1.30 el
  texto de un diagnóstico se sustituía para el cargo home y la carpeta de caché, lo que confirmaba
  una conjetura acertada; hasta la 0.1.28 también para la toolchain. Desde la 0.1.29 la biblioteca
  estándar detrás de la interfaz está preparada de modo que sus archivos se llaman `<toolchain>/…`,
  y el propio compilador lo imprime. Una página alcanza los fuentes de
  la biblioteca estándar por ese marcador, como lo hace el compilador, e `include!`, `#[path]`,
  `include_str!` e `include_bytes!` con la ruta real de la toolchain se rechazan como toda ruta
  absoluta, así que una conjetura correcta se responde como una equivocada. Hasta la 0.1.28
  `include!` o `#[path]` con una ruta adivinada dentro de esos fuentes solo compilaba cuando la
  conjetura acertaba,
- **un programa conoce el número del proceso del servidor,** como de forma nativa:
  `std::process::id()` lo da, y el texto de un pánico que nadie atrapó nombra el hilo.

Sin la interfaz no cambia nada: `rusterpret serve` compila lo que escribiste, con los archivos y el
entorno que le diste, y una página en ejecución alcanza todos los archivos dentro de la carpeta,
también uno cuyo nombre empieza por un punto. Una página en ejecución no alcanza el entorno en ningún
modo, porque el intérprete todavía no ejecuta esa llamada.

## Un playground en el navegador

`rusterpret playground` sirve un editor y una vista previa: a la izquierda `index.rs`, a la derecha
lo que responde la página. **Save** escribe el archivo y vuelve a cargar la vista previa, y una
página que no compila muestra el diagnóstico del compilador en lugar de la vista previa. El
navegador solo muestra esto. El front end del compilador y el intérprete trabajan en la máquina que
ejecuta el comando, como con `serve`.

```console
$ rusterpret playground
rusterpret 0.1.49 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Cada pestaña que abre la dirección recibe una sesión propia: una carpeta con un `index.rs` nuevo, y
un Rusterpret que sirve esa carpeta y nada más. La página con la que empieza una sesión es una
lista de tres casos, cada uno con un botón:

- Pulsa «Erledigt» junto a un caso. La página lo guarda en un archivo de su sesión.
- Cambia `const KNOPF: &str = "Erledigt";` por otra etiqueta y guarda. Los botones llevan la
  etiqueta nueva, y el caso que cerraste sigue cerrado. La sesión continuó; solo su página es
  nueva.
- Abre la dirección en una segunda pestaña. Empieza con la página intacta y no ve nada de la
  primera.
- **Reset** termina la sesión e inicia una nueva.

Una sesión termina sola tras 600 segundos sin uso, tras 3,600 segundos como mucho, y cuando una
llamada a ella tarda más de 120 segundos, y su carpeta se borra con ella. El playground mantiene 8
sesiones a la vez y pide a un noveno visitante que vuelva más tarde. Una sesión ocupa unos 128 MiB
de memoria en sus dos procesos tras su primera vista previa, así que 8 sesiones ocupan alrededor de
1 GiB; las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md).

Las vistas previas vienen de un segundo puerto, así que para el navegador la página que editas
tiene otro origen que el editor que la rodea, y cada respuesta de una vista previa lleva una
`Content-Security-Policy` con `sandbox`. Allí una página vive bajo `/.rusterpret/preview/<key>/` y
no en `/`, así que enlaza sus propias direcciones de forma relativa, como hace el ejemplo con
`<form method="post">`. Un `Location` con el que responde una página se transmite con ese prefijo.

Un programa llega a una sesión igual que llega a un servidor con `--api`: las mismas once
operaciones bajo `/.rusterpret/api/`, y MCP en `/.rusterpret/mcp`, con la sesión como token:

```console
$ curl -X POST http://127.0.0.1:8787/.rusterpret/playground/session
{"session":"6aff…","preview":"http://127.0.0.1:41873/.rusterpret/preview/838c…/","file":"index.rs","idle_seconds":600,"isolation":"none"}
$ curl -H 'Authorization: Bearer 6aff…' 'http://127.0.0.1:8787/.rusterpret/api/describe?page=/'
{"page":"/","kind":"program","file":"index.rs","version":1,"prepared":"fresh","sources":[],"dependencies":{"state":"none","packages":[],"libraries":[],"page":[]},"form":{"parameters":[{"name":"id","type":"&str","example":"text"}],"returns":"response"},"state":"ready","parameters":[],"returns":"response","content_type":"text/html; charset=utf-8","library_functions":{"kept":975,"translated":250},"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
$ curl -s -o /dev/null -w '%{http_code} %{redirect_url}\n' -d id=A-102 http://127.0.0.1:41873/.rusterpret/preview/838c…/
303 http://127.0.0.1:41873/.rusterpret/preview/838c…/
$ curl -s http://127.0.0.1:41873/.rusterpret/preview/838c…/ | grep A-102
  <li><strong>A-102</strong> Rechnung senden: erledigt</li>
```

La sesión y la clave de una vista previa tienen 32 dígitos hexadecimales cada una y aquí aparecen
acortadas.

### Qué separa una sesión y qué no

Lee esto antes de mostrar un playground a otra persona.

En la 0.1.49 **el sistema operativo no separa nada**. Cada sesión es un proceso del usuario que
inició el playground, con los derechos de ese usuario. Lo que mantiene una página dentro de su
sesión es el propio Rusterpret, con las comprobaciones de
[la interfaz](#qué-puede-leer-una-página-mientras-la-interfaz-está-activa): una página se compila
solo a partir de los archivos de su carpeta y con un entorno vacío, y una página en ejecución
alcanza los archivos bajo su carpeta y ni el entorno ni un socket ni otro proceso. Una prueba
escribe once intentos de este tipo en la página de un visitante, entre ellos un archivo de fuera
en tiempo de compilación y en tiempo de ejecución, el código fuente de la sesión vecina, un enlace
que lleva fuera, una conexión saliente, un bucle y una reserva de memoria sin fin, y comprueba que
ninguno obtiene nada de fuera y que la vecina y el archivo de fuera quedan intactos.

Estas comprobaciones se hicieron para un programa que escribe páginas por ti. No son una frontera
contra un extraño. Un error en el intérprete o en el compilador sería un error con los derechos de
tu usuario, y mientras que la ejecución de una página está limitada en pasos y en memoria, su
análisis solo está limitado en tiempo. Por eso el playground escucha solo en `127.0.0.1`, responde
solo a peticiones dirigidas a `127.0.0.1` o `localhost` con su puerto o a un nombre dado con
`--host`, y **no hay ningún playground público ni ningún enlace a uno**.

Hay una segunda frontera escrita que nunca se ha ejecutado. Con `--machine`, `--kernel` e
`--image` cada sesión es una máquina virtual propia, iniciada por Firecracker sin dispositivo de
red, con una imagen de solo lectura del entorno de ejecución y con su carpeta en memoria. La
máquina de pruebas con Linux no puede iniciar máquinas virtuales, así que solo se comprobó el
inicio, contra un sustituto de Firecracker. Si la máquina arranca, cuánto cuesta y si aguanta
sigue abierto, consulta [Límites conocidos](#límites-conocidos-de-la-0149).

## Línea de comandos

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]
rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>]
rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]
rusterpret cache [prune [--all] [--dry-run]]
```

Sin carpeta ni archivo se sirve la carpeta actual. Desde la 0.1.35 la carpeta o el archivo pueden ir
antes, entre o después de las opciones: `rusterpret serve --api ./site --port 0` sirve `./site`.

Una opción y su valor también pueden ser un solo argumento con `=` entre ambos: `--port=8787`
significa `--port 8787`. Una opción sin valor tampoco lo admite así, de modo que `--api=true` termina
con la ayuda de uso y el código de salida 2.

`serve` responde a los navegadores. El servidor solo escucha en `127.0.0.1`. El puerto por defecto es
`8787`. Con `--port 0`, el sistema elige un puerto libre y Rusterpret lo imprime.

`mcp` responde a un cliente MCP por la entrada estándar y la salida estándar y no escucha en ningún
puerto. Con `--port` sirve además el sitio a un navegador.

`--api` activa la API HTTP y MCP sobre HTTP bajo `/.rusterpret/`, consulta
[MCP y API](#mcp-y-api).

`--host` añade un nombre bajo el que responde el servidor mientras la interfaz está activa, consulta
[Quién puede acceder a ella](#quién-puede-acceder-a-ella).

`--analysis-limit` es el tiempo que puede durar una preparación, incluida la espera a un proceso de
análisis libre, en segundos enteros de 1 a 3600. El valor por defecto es 30. Desde la 0.1.32 es
también lo máximo que una petición espera a la biblioteca estándar cuando un servidor que arrancó
sin ella la prepara.

`--analysis-memory` (desde la 0.1.41) es el máximo de espacio de direcciones que recibe un proceso
de análisis de una página, en MiB de 1024 a 1048576. Sin ella no hay tal límite, como antes: una
fuente que hace que el compilador construya algo enorme toma lo que el sistema da hasta el límite
de tiempo. Con ella el proceso de análisis se arranca a través de `/bin/sh` con `ulimit -v`; el
número se comprueba como número y se pasa como argumento, nunca como texto de la shell. Una fuente
que el límite detiene recibe la respuesta que le da el compilador, con su diagnóstico donde lo tiene
(«tried to allocate more memory than available to compiler») y si no con 503 y la frase de que el
proceso de análisis terminó y puede haber alcanzado su límite; la siguiente petición la atiende un
proceso nuevo. Si el sistema rechaza el límite, el servidor no arranca (código de salida 2). `about`
de la interfaz lo muestra como `analysis_memory_mib`. Tres cosas que no hace: limita el espacio de
direcciones, que es más que la memoria en uso, así que un límite por debajo de unos 2048 puede
detener un análisis corriente; protege contra un análisis que crece de forma enorme y no contra la
memoria que un proceso de análisis retiene a lo largo de muchas preparaciones, que en Linux estuvo
entre 37 y 113 MiB para una página de 196 líneas y depende de las arenas del asignador de memoria
(véase [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.44). Desde la 0.1.47 el servidor inicia su proceso de
análisis en Linux con `MALLOC_ARENA_MAX=2` cuando esa variable no está fijada en su propio entorno,
y un proceso de análisis retuvo entonces como máximo 56.9 MiB de memoria anónima a lo largo de
100,000 preparaciones donde sin ella retenía hasta 124.0 MiB (medido con la 0.1.46 y la variable
fijada a mano, véase [`BENCHMARKS.md`](BENCHMARKS.md), 0.1.47); un valor que fijas tú mismo para el
servidor llega sin cambios al proceso de análisis, y entonces Rusterpret no fija nada; y en macOS,
que no tiene ningún límite de
espacio de direcciones que fijar, la opción se acepta y no limita nada, lo que el arranque dice en
una línea y `about` de la interfaz como `analysis_memory_enforced` (ejecutado en un Mac para la 0.1.42, véase el changelog). En la 0.1.41 eso se prometió y
no era así: en macOS el servidor terminaba en su arranque con código de salida 2 cuando se daba la
opción (corregido en la 0.1.42).

Desde la 0.1.46 el mismo límite acota cargo y cada compilador que cargo arranca, para las
dependencias de un proyecto y para la preparación de la biblioteca estándar; antes estos tenían un
límite de tiempo y ninguno de memoria. El valor llega también como argumento a la shell que arranca
cargo. Cada llamada de cargo que falla con la opción termina su respuesta con la frase «It may have
reached its limit of N MiB of address space (`--analysis-memory`).», tras el mensaje de cargo, y la
interfaz lleva el número como `memory_limit_mib` en `error`. La frase dice «may» porque nada
distingue un compilador que alcanzó el límite de uno que falló por otro motivo: aparece tras cada
fallo de cargo con la opción, también tras un error corriente en un crate. El tipo de la respuesta
no cambia por ella, así que un proyecto que se compila de forma nativa puede recibir con la opción
500 con un diagnóstico del compilador, donde 503 sería más exacto. Sin la opción ninguna respuesta
cambia. En la máquina de pruebas, con 32 procesadores, la biblioteca estándar se preparó con 2304
MiB y no con 2176, donde el compilador no pudo arrancar sus hilos; un crate se comprobó con 512 MiB
y no con 448. Por debajo de 2304 el arranque dice en una línea que la preparación de la biblioteca
estándar puede fallar, salvo que ya esté preparada, y el servidor arranca de todos modos. El número
se midió en esa única máquina y depende del número de procesadores. Esto cambia una actualización
desde la 0.1.45, donde la opción no acotaba cargo: un servidor arrancado con un valor por debajo de
2304 y una carpeta de caché vacía preparaba allí la biblioteca estándar y respondía 200, y la 0.1.46
responde 503 hasta que la biblioteca se haya preparado una vez con un límite más alto o sin él.
Ejecutado con 1024 tras la publicación, el compilador terminó con «memory allocation of 22020112
bytes failed», y la misma carpeta de caché respondió 200 tras un arranque con 4096.
Una preparación que el límite detuvo no deja nada que un arranque posterior tome por preparado: el
siguiente arranque con un límite más alto o sin él prepara la biblioteca estándar y responde. Los
scripts de compilación y las macros procedimentales se rechazan antes de que cargo se ejecute, así
que el límite no los alcanza; lo haría en cuanto se ejecutaran.

`--cargo-limit` es el tiempo que puede durar una llamada de cargo, para las dependencias de un
proyecto y para la biblioteca estándar, en segundos enteros de 1 a 3600. El valor por defecto
es 600. Después la llamada se termina, las peticiones que esperaban reciben 503 y la siguiente
petición prepara de nuevo. Desde la 0.1.32 es también lo máximo que un arranque o una petición
espera a otro proceso que prepara la biblioteca estándar en la misma carpeta de caché.

`--lock-limit` es el tiempo que una petición espera un bloqueo de archivo, en segundos enteros de 1
a 3600. El valor por defecto es 30.

`playground` sirve el editor de [Un playground en el navegador](#un-playground-en-el-navegador) en
`--port` y no recibe ninguna carpeta: cada sesión recibe una propia bajo la carpeta temporal del
sistema, y las carpetas de un playground anterior en el mismo puerto se borran al iniciar.

`--preview-port` es el puerto del que vienen las vistas previas. Sin él, el sistema elige uno libre
y Rusterpret lo muestra. `--one-address` sirve en cambio las vistas previas en el puerto del
editor, para un lugar que ofrece un solo puerto. Entonces solo el sandbox del navegador mantiene
una vista previa separada del editor, y el log lo dice.

`--sessions` es el número de sesiones a la vez, de 1 a 1000. El valor por defecto es 8. `--idle`
es el tiempo tras el cual termina una sesión que no se usó, `--lifetime` el tiempo tras el cual
termina en cualquier caso, y `--call-limit` el tiempo que puede tardar una llamada a una sesión
antes de que la sesión se termine, cada uno en segundos enteros de 1 a 86400. Los valores por
defecto son 600, 3600 y 120.

`--host` nombra una dirección más a la que responde el playground, por ejemplo
`play.example:8080` detrás de un proxy que transmite el nombre. Puede darse varias veces. El
playground sigue escuchando solo en `127.0.0.1`.

`--machine`, `--kernel` e `--image` inician cada sesión en una máquina virtual: el programa
Firecracker, el kernel del invitado y la imagen con el entorno de ejecución, en Linux con KVM.
`--memory` es la memoria de una máquina en MiB de 128 a 65536, 1024 por defecto, y `--processors`
su número de procesadores de 1 a 32, 1 por defecto. Estas opciones nunca han iniciado una máquina
real, consulta [Qué separa una sesión y qué no](#qué-separa-una-sesión-y-qué-no).

`cache` lista las bibliotecas estándar preparadas en la carpeta de caché, de unos 100 MB cada una,
como arriba, con la versión que la creó y si está en uso. Cada versión prepara la suya y deja las
demás; desde la 0.1.35 el arranque de un servidor indica cuántas hay y cuánto ocupan sus
bibliotecas, sin lo demás que contiene una carpeta así, que suma `cache`. `cache prune` elimina las
carpetas de otras versiones que ningún servidor usa y ningún arranque prepara:

```console
$ rusterpret cache prune --dry-run
would remove 0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu (106 MB)
kept 0.1.34-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: another process holds its file in-use: a server of that version, or another prune
kept 0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: this version
would free 106 MB
```

Cuenta los tamaños en millones de bytes, así que una biblioteca aparece allí con 106 MB. Desde la
0.1.48 una carpeta que se conserva se nombra sin su tamaño: `cache prune` suma solo lo que elimina o
eliminaría, y `cache` lo suma todo. `cache prune` solo toca
carpetas de la carpeta de caché cuyo nombre y archivos son los que crea Rusterpret, no sigue ningún
enlace y deja la biblioteca de la versión que lo ejecuta. Desde la 0.1.35 cada servidor y cada
proceso de análisis mantiene un bloqueo compartido sobre el archivo `in-use` de la biblioteca que
usa, y un arranque que prepara una mantiene `lock`; `prune` elimina una carpeta solo cuando obtiene
ambos para sí a la vez, y la conserva cuando el sistema de archivos no bloquea. Un servidor de una
versión anterior a la 0.1.35 no mantiene ese bloqueo, así que su carpeta se conserva y se lista con
ese motivo. `--all` la elimina también; un servidor de esa versión que siga en marcha no recoge
entonces ningún cambio de una página hasta que se reinicie. `--dry-run` muestra lo que se eliminaría
y no elimina nada. Una carpeta que elimina se renombra primero a un nombre oculto y después se
elimina, así que un segundo `prune` al mismo tiempo ya no la encuentra; una carpeta oculta así, que
dejó un `prune` al terminar abruptamente, la lista `cache` y la elimina el siguiente `prune`. Desde
la 0.1.48 una línea `removing` nombra una carpeta antes de sumarla y eliminarla, porque ambas cosas
pueden tardar en un disco que no ha leído la carpeta últimamente; el tamaño figura en la línea
`removed`. Un `prune` interrumpido ahí deja una carpeta oculta así. Desde
la 0.1.37 un `prune` mantiene un bloqueo propio mientras trabaja, y una carpeta oculta que otro
`prune` está eliminando en ese momento se le deja a él; la 0.1.35 y la 0.1.36 podían tomarla y
contarla dos veces. `RUSTERPRET_CACHE` indica la carpeta en la que trabaja: una carpeta allí cuyo
nombre y archivos siguen el esquema se toma por una de Rusterpret, así que no indiques ninguna
carpeta que contenga otra cosa. La interfaz para programas no tiene esa operación: un programa no
elimina nada en la carpeta de caché del usuario que ejecuta el servidor.

Un servidor de la 0.1.35 o posterior cuya biblioteca se elimina mientras está en marcha la vuelve a
preparar en el siguiente cambio de una página, que entonces tarda una vez unos 15 segundos; una
página que no cambió responde como antes.

## Requisitos en detalle

Rusterpret usa partes internas del compilador, así que necesita una toolchain nightly exacta con tres
componentes adicionales. El instalador se encarga de ello. Los detalles:

| Requisito | Valor |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Componentes | `rustc-dev` (el compilador como biblioteca), `llvm-tools` (sin él, el enlazado falla con `ld: library 'LLVM' not found`), `rust-src` (el código fuente de la biblioteca estándar, que se prepara en el primer arranque) |
| Espacio en disco | 1.0 GB para la toolchain en macOS, 1.5 GB en Linux, y 100 MB para la biblioteca estándar preparada, 200 MB cuando se usan tanto el servidor sin la interfaz como la interfaz para programas (desde la 0.1.29) |
| Carpeta de caché | `~/.cache/rusterpret` en Linux, `~/Library/Caches/rusterpret` en macOS, o la carpeta indicada en `RUSTERPRET_CACHE` |
| Enlazador | el enlazador del sistema: en macOS el de las Command Line Tools de Xcode (`xcode-select --install`), en Linux un compilador de C `cc` (en Debian y Ubuntu, el de `build-essential`) |
| Plataforma probada | 0.0.2 a 0.1.49: Ubuntu 26.04 sobre x86_64 (`x86_64-unknown-linux-gnu`). Desde la 0.1.7 las pruebas se ejecutan allí también con la biblioteca estándar de `aarch64-apple-darwin`, interpretada en Linux. 0.1.7 a 0.1.11, el código de la 0.1.12 y de la 0.1.13 antes de su publicación, y la sección para asistentes de la 0.1.14 antes de unirse al playground: comprobados a mano en macOS 27.0.1 con Apple M5 Max (`aarch64-apple-darwin`). 0.0.1: macOS 27 con Apple Silicon |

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

Los comandos de esta tabla se ejecutaron en la máquina de pruebas con Linux para la 0.1.34 sobre el
código de `b995b12`, antes de publicarla (`research/2026-12-22-0.1.34/readme-table/`); las filas de
la compilación, la instalación, el paquete y el primer arranque se ejecutaron sobre `9980ad0`, cuyo
programa es el mismo, y las cuatro últimas filas con `testctl.py full` sobre `7a8e228` y con la
medición de la versión. Para la 0.1.35 las filas de la compilación, la instalación, el paquete y el
primer arranque se ejecutaron de nuevo sobre el código de su etiqueta, y `testctl.py full` sobre
`169a037`; las demás filas no se ejecutaron de nuevo para ella, y los comandos de `rusterpret cache`
se muestran en [Línea de comandos](#línea-de-comandos). Para la 0.1.40, cuya compilación release es
una sola unidad, las filas de la compilación, la instalación, el paquete y el primer arranque se
ejecutaron de nuevo sobre `c674ffa8`, el primer arranque en 14.9 s. Para la 0.1.46 las filas de la
compilación, la instalación, el paquete, el primer arranque, `hello.rs`, `examples/calculator.rs`,
la página con `run(x: i32)`, `examples/site`, `examples/vorgaenge` y el primer formulario de
`examples/ablage` se ejecutaron de nuevo sobre `eef2dcd1`, el primer arranque en 14.6 s. Para la
0.1.47 las mismas filas se ejecutaron de nuevo sobre `c394852e`, el primer arranque en 16.9 s en una
máquina bajo la carga de otro usuario, y con ellas una página que inicia un hilo y lo espera con
join, que responde `42`. Para la 0.1.48 las mismas filas se ejecutaron de nuevo sobre `22dcf2f1`,
el primer arranque en 17.3 s bajo la misma carga, y con ellas una página que duerme 50 ms, que
respondió al cabo de 78 ms. Para la 0.1.49 las mismas filas se ejecutaron de nuevo sobre
`189364d7`, el primer arranque en 15.3 s mientras una comprobación de la máquina ocupaba el disco, y
con ellas un enlace puesto en `calls` en la carpeta de un proyecto en la caché, que se
rechazó con 503. Hasta la 0.1.33 esta frase nombraba cada nueva versión, mientras que el
registro de cambios recoge la última ejecución de estos comandos para la 0.1.22. Esa máquina
mantiene libre el puerto 8787 para otros trabajos, así que cada `serve` y cada `mcp` con puerto se
ejecutaron allí con otro puerto, y cada `curl` consultó ese puerto:

| Comando | Resultado |
| --- | --- |
| `rustup toolchain install` en la copia de trabajo | instala `nightly-2026-11-14` con los componentes de `rust-toolchain.toml` |
| `cargo build --release` | 23.5 s desde un directorio target limpio, medido para la 0.1.40, cuya compilación release es una sola unidad; 16.9 s para la 0.1.39, dividida en 16 unidades; binario de 2,705,688 bytes |
| `cargo run --release -- serve ./examples/calculator.rs` | sirve en `127.0.0.1` y responde `16` |
| `./target/release/rusterpret serve ./examples/calculator.rs` | lo mismo, sin cargo |
| `cargo install --path . --root <directory>` y después `rusterpret serve ./examples/calculator.rs` | el comando instalado sirve en `127.0.0.1` y responde `16` |
| `cargo package` y después, fuera de la copia de trabajo, `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | el crate, tal como se publica, se instala y sirve |
| la misma instalación con la toolchain estable | falla como se describe más arriba |
| el primer arranque del comando instalado con una carpeta de caché vacía | prepara la biblioteca estándar, que ocupa 101 MB, y después sirve: en 14.8 a 19.2 s en la medición de la 0.1.24, y para la 0.1.35 en 31.8 s una vez mientras el sistema comprobaba sus archivos y después en 14.7 y 15.2 s, frente a 14.8 y 15.1 s con la 0.1.34 por turnos |
| `rusterpret serve hello.rs` y después `curl http://127.0.0.1:8787/` | `42`, y `48` tras cambiar `6 * 7` por `6 * 8` |
| `curl http://127.0.0.1:8787/` con `examples/calculator.rs` | `16`, y `18` tras cambiar `let x = 8;` por `let x = 9;` |
| `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, sin `x` y con `?x=2000000000`, con `run(x: i32)` | `14`, `0`, la frase sobre el parámetro que falta con el estado 400, y el mensaje de desbordamiento con el estado 500 |
| `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` con la página que recibe tres parámetros | `HOHOHO` |
| `rusterpret serve ./examples/site` y después `curl` sobre `/`, `/about`, `/double?x=21` y `/index.rs` | la página de inicio con `21 doubled is 42.`, la página estática como HTML, `42`, y el estado 404 para el fuente |
| `let x = 21;` cambiado por `let x = 50;` en `index.rs` | `50 doubled is 100.` en la siguiente petición |
| `rusterpret serve ./examples/vorgaenge` y después `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 y A-103, y solo A-101 tras cambiar el estado de A-103 en `records.rs` |
| `rusterpret serve ./examples/formular` y después `curl -i http://127.0.0.1:8787/vorgang` | 200 y el formulario con el botón "Erledigt" |
| `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang` y después `curl -i` sobre la `Location` dos veces | `303 See Other` con `Location: /vorgang?erledigt=A-101`, después la confirmación dos veces, y el log muestra un solo `POST` |
| `curl -i -d id=B-7`, `curl -i -X POST` y `curl -i -H 'Origin: http://example.com' -d id=A-101` sobre la misma dirección | 400 con el mensaje de la página, 400 con `Form field id is missing`, y 403 |
| un texto cambiado en `vorgang.rs` mientras el servidor está en marcha | la siguiente petición muestra el texto nuevo |
| `rusterpret serve ./examples/formular --api` con `RUSTERPRET_TOKEN=my-secret` y después la línea de `curl` de la sección «Formularios» que envía el formulario a través de la API HTTP | la respuesta que se muestra allí, con el estado 303 y la `Location` |
| `rusterpret serve` en una copia de `examples/ablage`, después `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge` y después `GET /vorgaenge` | `303 See Other` con `Location: /vorgaenge?erledigt=A-101`, `.daten/erledigt.txt` contiene `A-101`, y la lista muestra A-101 como terminado |
| el mismo servidor detenido con Ctrl+C e iniciado de nuevo, y después `GET /vorgaenge` | A-101 sigue terminado |
| `chmod 555 .daten`, después `curl -i -d id=A-102` sobre la misma dirección y después `GET /vorgaenge` | 500 con `Nicht gespeichert` y `Permission denied (os error 13)`, y después la lista como antes |
| una página que cambia el propietario de un archivo y una que lee el entorno | el estado 501 con el nombre de la función que se alcanzó |
| una página que copia un archivo, lista su carpeta y pide su carpeta de trabajo | el número de bytes copiados, los nombres ordenados de la carpeta y la carpeta servida como carpeta de trabajo |
| una página que cambia su carpeta de trabajo, lee allí un archivo y fija su marca de tiempo de modificación | `true`, el contenido del archivo y la marca de tiempo que fijó |
| una página que lee `../outside.txt` | el estado 501 y `which lies outside the served folder` |
| una carpeta con `about.rs` y un archivo `about`, y después `curl -i http://127.0.0.1:8787/about` | responde el programa, con `X-Rusterpret-Hidden: about` |
| `rusterpret serve` en `research/2026-12-04-first-crate/project`, con `strsim` en la carpeta de cargo, y después `curl http://127.0.0.1:8787/` | prepara las dependencias con cargo en 235 a 653 ms en cuatro arranques con una carga de 0.5 a 1.4 antes de imprimir su dirección, después `1`, y `3` después de copiar `index-two.rs` sobre `index.rs`, sin reiniciar; `cargo run` en el mismo proyecto imprime `1` y `3` |
| el mismo proyecto con `--api`, con `RUSTERPRET_CACHE` en su carpeta `cache/rusterpret` y después en `.cache/rusterpret` | el primero termina con el código de salida 2 y nombra la carpeta de caché dentro de la carpeta servida; el segundo sirve `1`, y `read` de un archivo bajo `.cache` responde 403 |
| `rusterpret serve` en una copia de `research/2026-12-05-local-library/project`, después `curl http://127.0.0.1:8787/`, y después `self.start + 1` cambiado por `self.start + 2` en `mylib/src/lib.rs` | `1`, y `2` en la siguiente petición, con la página intacta y sin reiniciar; `cargo run` en el mismo proyecto imprime `1` y `2` |
| `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api` y después las cuatro líneas de `curl` de la sección «La API HTTP» | las respuestas que se muestran allí: la descripción de `/double`, `42` para `x=21`, el archivo nuevo `triple.rs`, y `42` de `/triple?x=14` |
| la primera de esas líneas de `curl` sin el token, y con el token y `Origin: http://example.com` | el estado 401, y el estado 403 |
| con `--api`, una página que crea un enlace simbólico a un archivo de la carpeta y lo mueve | `Ok(())` para ambas cosas, y el archivo leído a través del enlace movido |
| con `--api`, una página que crea un enlace con el destino `x/../about.html` | 501 con la frase sobre `..` en el destino de un enlace, y no se creó ningún enlace |
| con `--api`, `describe` y `run` a través de la API HTTP y `GET` de una página con una variable sin usar | ambas llevan en `diagnostics` la advertencia `unused_variables` en la línea 2, columna 9, de la preparación con la versión 1, y `run` el cuerpo `42`; `GET` responde solo `42` |
| `rusterpret mcp <copy of examples/site>`, consultado por el cliente oficial de MCP para TypeScript | once herramientas, tres prompts, los archivos de la carpeta como recursos, y `42` de la herramienta `run` para `/double` con `x=21` |
| `rusterpret mcp <copy of examples/site> --port 8787` y después `curl 'http://127.0.0.1:8787/double?x=21'` mientras el cliente está conectado | `42`, y la herramienta `about` nombra esa dirección |
| `rusterpret mcp <copy of examples/site> --port 0`, consultado por la entrada estándar | la herramienta `about` nombra un puerto que eligió el sistema; `/double?x=21` responde `42` con `Host` `127.0.0.1:<port>` y `localhost:<port>`, y 403 con `Host: rebound.example`; `tools/list` da a `run`, `get` y `evaluate` `readOnlyHint` false |
| lo mismo con `--port <port> --host rebound.example` | `42` con `Host: rebound.example`, 403 con `Host: other.example` |
| `rusterpret serve <copy of examples/site> --api` y después `GET /about.html` con `Host: rebound.example` | 403, y 200 con la dirección del servidor; sin `--api` 200 con cualquier nombre; `--host` sin `--api` termina con la ayuda de uso y el código de salida 2 |
| `claude plugin validate ./claude-plugin` y `claude plugin validate .` con Claude Code 2.1.332 | `✔ Validation passed` para los dos, y «These checks found nothing to report» para el plugin |
| `mcp-publisher validate server.json` del MCP Registry, versión 1.8.33 | `server.json is valid` |
| la línea de órdenes de la entrada para el MCP Registry, consultada por la entrada estándar: `rusterpret mcp <copy of examples/site> --port 0`, y `rusterpret mcp . --port=0` en esa carpeta | las dos veces `about` nombra la carpeta y una dirección con un puerto elegido por el sistema, y `/double?x=21` responde `42`; `rusterpret serve <copy of examples/site> --api=true` termina con la ayuda de uso y el código de salida 2 |
| los dos comandos de la sección «Usar con Codex o Claude Code» | no en la máquina de pruebas con Linux, donde ninguno de los dos clientes tiene sesión iniciada. Se ejecutaron en un MacBook, como dice esa sección |
| abrir la dirección en un navegador, editar el archivo, recargar | no se ha repetido desde la 0.0.1, porque el navegador de la máquina de pruebas no puede abrir direcciones locales. Última ejecución con la 0.0.1 en un Mac |
| `rusterpret playground` y después las cuatro líneas de `curl` de la sección «Un playground en el navegador» | las respuestas que se muestran allí: una sesión con su vista previa, la descripción de su página, `303` con la dirección de la vista previa, y A-102 como hecho |
| en esa sesión `read` y `write` a través de la API, con `"Erledigt"` cambiado a `"Abhaken"`, y después `GET` de la vista previa | dos botones «Abhaken», ninguno «Erledigt», y A-102 sigue hecho |
| un segundo `POST` a `/.rusterpret/playground/session` y después `GET` de su vista previa | tres botones «Erledigt» y ningún caso hecho |
| `POST /.rusterpret/playground/reset` con la primera sesión | la vista previa antigua responde 404 y la sesión antigua 401, y la vista previa nueva muestra tres botones «Erledigt» y ningún caso hecho |
| una página con un error de tipos escrita en una sesión y después `GET` de la vista previa | 500 con `X-Rusterpret-Error: diagnostic` y `error[E0308]: mismatched types` |
| `GET /` y `GET /about` en el puerto de las vistas previas, y una vista previa pedida en el puerto del editor | 404 cada una |
| `POST` a `/.rusterpret/playground/session` con `Origin: http://example.com`, y con `Host: example.com` | 403 cada una |
| `rusterpret playground --sessions 1` y después dos sesiones | la segunda responde 503 con el tipo `busy` |
| `rusterpret playground --idle 2`, una sesión, y su vista previa enseguida y tras 3.5 segundos | 200, y después 404 |
| `rusterpret playground --one-address`, una sesión y su vista previa | la vista previa es la dirección relativa `.rusterpret/preview/<key>/`, y su respuesta lleva `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'` |
| `node tests/playground/page.mjs`, que ejecuta el script de la página contra dos playgrounds reales y un sustituto del documento | 40 comprobaciones superadas |
| la página del playground en un navegador | no en la máquina de pruebas con Linux, que no tiene navegador para ello. El agente que comprueba la abrió en Chromium 158 en macOS 27.0.1 con el código de la 0.1.13, commit `aa1e014`: superó 19 comprobaciones de un visitante y 2 del historial del navegador. Los archivos de la página no cambiaron después de la 0.1.13 |
| una sesión en una máquina virtual (`--machine`, `--kernel`, `--image`) | no se ejecutó. La máquina de pruebas con Linux no tiene acceso a `/dev/kvm`. Una prueba inicia el playground con un sustituto de Firecracker y comprueba el plan de la máquina y el camino a su socket |
| `cargo test` | 435 pruebas superadas, 8 ignoradas: el benchmark, la ejecución de resistencia, las cinco pruebas del arranque en frío y un ayudante que las pruebas arrancan como proceso propio |
| `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`, que ejecuta todas las pruebas con la biblioteca estándar de macOS con Apple Silicon, interpretada en Linux | todas las pruebas superadas salvo dos, que se omiten a propósito: una compara código vectorial de x86_64, y otra compara los argumentos de una biblioteca local con `cargo check -v` para ese destino, para el que la toolchain del anfitrión no tiene biblioteca estándar |
| `uv run --no-project measure.py <results> <program of 0.1.33> <port> benchmarks crates`, que ejecuta `cargo test --release --test acceptance benchmark -- --ignored --nocapture` seis veces; cada una de sus fases se ejecutó por última vez para la 0.1.30 | las mediciones de `BENCHMARKS.md` |
| `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full` | formato, lint, el paquete de fuzzing, pruebas, la comprobación con el cliente de referencia, ejecución aleatoria en profundidad, tres minutos de fuzzing para cada uno de los cuatro objetivos, el arranque en frío y empaquetado superados |

El instalador de una línea y la instalación desde crates.io solo se pueden ejecutar cuando una versión
ya es pública. Esa comprobación es el último paso de cada lanzamiento, y su resultado se anota en el
registro de cambios. El camino para una máquina sin Rust se ejecuta con un directorio personal vacío,
para no cambiar nada en la máquina de pruebas.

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

La interfaz para programas se prueba del mismo modo. Las mismas llamadas pasan por la API HTTP, por MCP
sobre HTTP y por MCP sobre la entrada estándar y deben devolver lo mismo, y cada resultado se comprueba
contra el esquema que anuncia su herramienta.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) explica cómo preparar una copia de trabajo, cómo están
organizadas las pruebas, qué reglas sigue el código y cómo se hace un lanzamiento.

## Documentos

- [`CHANGELOG.md`](CHANGELOG.md): qué contiene cada versión, las decisiones que hay detrás y lo que se aprendió
- [`BENCHMARKS.md`](BENCHMARKS.md): todas las mediciones, con método y máquina
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md): desarrollo, pruebas, reglas, lanzamientos (solo en inglés)

Este README, el registro de cambios y los benchmarks se mantienen en seis idiomas: inglés, alemán,
español, francés, turco y árabe. Los mensajes del propio programa y los diagnósticos del compilador
están en inglés.

## Límites conocidos de la 0.1.49

- **Desde la 0.1.49: un enlace en la carpeta de un proyecto en la carpeta de caché se rechaza, y
  quedan abiertas tres cosas.** Antes de su primer acceso una preparación comprueba que
  `crates/<project>` en la carpeta de caché y `calls`, `manifests`, `shared` y
  `no-target-specifications` en ella son carpetas, y `message-of-cargo.txt` un archivo, donde
  existen, y que ninguna entrada directamente en `crates/<project>` o directamente en su `shared` es
  un enlace. La carpeta de cada ejecución, `calls/<number>-<run>` y las copias en `manifests`, se
  crea de nuevo y nunca a través de lo que hay bajo su nombre: una carpeta dejada allí se elimina
  primero, y un enlace o un archivo termina la petición. Cualquier cosa de estas termina la petición
  con 503 y la ruta, y no se escribe nada. Hasta la 0.1.48 Rusterpret seguía un enlace así: escribía
  y eliminaba sus propios archivos detrás de él, y a través de un enlace bajo el nombre de una
  ejecución escribía la instantánea de la configuración de cargo, que puede contener un token. Solo
  quien puede escribir en tu carpeta de caché puede poner uno. Lo que queda abierto: la ventana
  entre la comprobación y el uso, así que un enlace puesto después de la comprobación, mientras
  cargo se ejecuta, no se nota; las carpetas que cargo crea más adentro en la carpeta de compilación
  no se comprueban; y un enlace por encima de `crates/<project>` sigue permitido, porque una carpeta
  de caché alcanzada a través de un enlace es un caso corriente.
- **Desde la 0.1.48: las peticiones que esperan un tiempo solo están limitadas por el sistema.** El
  servidor no tiene un número de peticiones que puedan esperar a la vez: 300 peticiones que
  durmieron 5 segundos cada una lo llevaron a 301 hilos y 80 MiB, de los que 74 MiB se quedaron
  después (una ejecución en Linux bajo otra carga). Una petición cuyo cliente ha cerrado la conexión
  no se termina; sigue esperando hasta su tiempo o hasta el límite de 10 segundos. Juntas, estas dos
  cosas permiten a un cliente con conexiones cortas dejar atrás muchas peticiones que esperan. Esto
  no es peor que una petición que calcula hasta el límite de pasos, pero es más barato de provocar.
  No sirvas páginas que duermen a clientes en los que no confías.
- **En macOS, desde la 0.1.43, `fs::copy` lo hace el propio sistema, a través de una carpeta
  propia,** para que los atributos extendidos, los flags y el resource fork de un archivo se copien
  como de forma nativa. Lo que se sigue de cómo está construido: una página en macOS no puede usar
  un nombre que empiece por `.rusterpret-copy-`, con sus letras en cualquier combinación de
  mayúsculas y minúsculas (501). Si el servidor se mata en medio de una copia, una carpeta con ese
  nombre se queda en la carpeta del destino; una página la ve en un listado y no puede nombrarla ni
  eliminarla, `fs::remove_dir_all` de la carpeta de arriba termina con 501, y la eliminas a mano,
  porque Rusterpret nunca lo hace. No dejes que dos servidores de versiones distintas sirvan la
  misma carpeta en macOS: un servidor de la 0.1.42 o anterior no mantiene sus páginas fuera de esa
  carpeta. El intérprete no compara el propietario de la carpeta que creó; comprueba que la carpeta
  es la que abrió y que está vacía. Donde el sistema de archivos no nombra ningún archivo por su
  identidad o no admite un enlace duro, una copia recibe 501. Que ninguna página llega a la carpeta
  de una copia bajo ningún nombre se ejecutó en Linux con la biblioteca estándar de macOS
  interpretada, y no en macOS; una copia de un volumen a otro se ejecutó en un Mac después de la
  publicación y da lo que da la copia nativa. Una ruta que pasa por más de 32 enlaces simbólicos, o
  de 1,024 bytes o más, termina en macOS como de forma nativa desde la 0.1.43 (ejecutado en un Mac).
- Mientras la interfaz está activa, un crate se compila solo a partir de los archivos de su propia
  carpeta, así que un crate que incorpora un archivo fuera de ella no compila allí, y una página o
  una biblioteca local incorporan un archivo por una ruta relativa o por el marcador de un crate, no
  por una ruta absoluta. Un cargo home que esté dentro de la carpeta servida se rechaza como carpeta
  del proyecto; una toolchain dentro de ella no se probó con la interfaz. Un programa detrás de la
  interfaz conoce la ruta de la carpeta servida y el número del proceso del servidor; y la
  sugerencia «use `mod x`» del compilador no aparece allí, véase
  [Qué puede leer una página mientras la interfaz está activa](#qué-puede-leer-una-página-mientras-la-interfaz-está-activa).
- Un argumento que no es UTF-8 válido, como una carpeta nombrada con otros bytes, se rechaza al
  arrancar con el código de salida 2 (desde la 0.1.34; antes, se omitía y se servía la carpeta del
  arranque). Un servidor arrancado dentro de una carpeta así sin nombrarla la sirve.
- Dos puntos de entrada por página, `run` para `GET` y `post` para un formulario. Una página elige su
  estado y una cabecera `Location`, ninguna otra cabecera y ninguna cookie. Un formulario se lee como
  `application/x-www-form-urlencoded` de 64 KiB como máximo, sin archivos.
- Un pánico no tiene backtrace. El texto del hook de pánico por defecto va al log del servidor, sin su
  nota sobre backtraces.
- Un enlace que crea una página no puede contener `..` en su destino, aunque el destino esté dentro
  de la carpeta, ni tampoco un enlace duro que una página crea de un enlace: la petición termina con
  501, donde Rust nativo crea el enlace. Un destino relativo
  sin `..` y uno absoluto siguen dentro después de cualquier movimiento. Un enlace que creas tú mismo
  puede contener `..`, y cada acceso a través de él se comprueba.
- En un diagnóstico Rusterpret nombra los tipos con su ruta completa, `std::string::String` donde
  `rustc` escribe `String`, y un tipo largo entero, donde `rustc` lo escribe en un archivo. El texto
  de los diagnósticos de una preparación termina después de 128 KiB, tal como los cuenta JSON, con una
  línea que dice cuánto se omitió.
- Un parámetro de `run` o `post` de tipo `&mut str` termina la petición con 501. Los enteros de 128
  bits son parámetros desde la 0.1.35.
- La carpeta de caché conserva las bibliotecas de versiones anteriores hasta que
  `rusterpret cache prune` las elimina; nada las elimina por sí solo.
- La página de un proyecto y sus bibliotecas locales las compila Rusterpret, no cargo, con los
  ajustes que cargo les da en sus propias llamadas al compilador. De los flags para el compilador se
  toman diez, véase [Tus propias bibliotecas](#tus-propias-bibliotecas); un proyecto que fija otro
  recibe un 501 que lo nombra, y lo mismo todo flag en el entorno del servidor mientras la interfaz
  está activa.
- Una página solo alcanza los archivos dentro de la carpeta servida y, mientras la interfaz para
  programas está activa, solo los que alcanza la interfaz. Cada ruta se usa a través de carpetas
  abiertas, en las llamadas de una página, en las operaciones de la interfaz, en la entrega de un
  archivo y en el compilador mientras la interfaz está activa, así que una carpeta sustituida por un
  enlace entre la comprobación de una ruta y su uso no puede sacarla fuera. Un archivo cuya ruta
  cambió en ese momento no se entrega (404). En un sistema de archivos que no puede nombrar un
  archivo de forma relativa a una carpeta abierta (sin `/proc/self/fd` y sin `/.vol`), un cambio de
  permisos, una carpeta con un modo, los enlaces y una ruta a través de un enlace terminan con 501, y
  allí la interfaz no lee ni escribe a través de un enlace. Una carpeta que otro programa mueve fuera
  de la carpeta servida mientras una página trabaja en ella sigue siendo utilizable para esa petición
  por los nombres que hay dentro de ella, como de forma nativa, pero una página no puede subir fuera
  de ella. El propietario de un archivo todavía no se puede cambiar. El acceso a archivos en macOS se
  ha comprobado en un Mac con el ejemplo de guardado y las pruebas de la 0.1.8 a la 0.1.11; las
  pruebas que sustituyen una carpeta mientras se ejecuta una llamada no se han ejecutado en un Mac.
- Una petición que espera un bloqueo de archivo lo intenta de nuevo cada 1 a 16 ms, así que puede
  tardar hasta 16 ms más que un programa nativo en obtener un bloqueo que se soltó, y su espera no
  aparece en `/proc/locks`. A los 30 segundos, o a los que fije `--lock-limit`, termina con un error.
- El entorno y las funciones externas todavía no se admiten, y la entrada estándar tampoco. Desde
  la 0.1.47 los hilos se ejecutan en Linux, uno cada vez y con los cinco límites enumerados en
  [Hilos](#hilos); en macOS el inicio de un hilo se responde con 501. El registro de cambios
  de la 0.1.3 enumera qué más
  encontró su revisión que no se admite, y el de la 0.1.4, cuáles de esas cosas funcionan ya.
- En unos pocos puntos, una página muestra otra cosa que el mismo archivo compilado como programa
  nativo: `std::any::type_name` y `module_path!` llaman `rusterpret_source` al crate de una página,
  salvo que la página sea el archivo de un objetivo de su paquete (desde la 0.1.33): `src/lib.rs`,
  `src/main.rs`, un archivo bajo `src/bin` o un archivo que nombra un `[[bin]]` o `[lib]` tiene el
  nombre que cargo da a ese objetivo. Rusterpret compila cada página como raíz de un crate propio,
  así que una página que de forma nativa es un módulo de la biblioteca, como `src/foo.rs` detrás de
  `mod foo;`, sigue siendo `rusterpret_source` donde el programa nativo dice `my_pack::foo`, y lo
  mismo un archivo bajo `examples`, `tests` o `benches` o en una carpeta más profunda bajo
  `src/bin` que cargo encuentra por sí mismo. Cuando dos objetivos comparten un archivo, la página
  tiene el nombre de la biblioteca, o si no el del objetivo que el manifiesto nombra primero. Un
  pánico dentro de la biblioteca nombra siempre el archivo en la carpeta de la toolchain, en x86_64
  un `HashMap` con un hasher fijo se recorre en otro orden a partir de 100 entradas y un `HashSet`
  de 1 a 7 elementos tiene una capacidad de 7 en lugar de 14 (Rust no promete ninguna de las dos
  cosas; la biblioteca se prepara con `--cfg miri`, con lo que la tabla toma un grupo más estrecho),
  `Backtrace::force_capture()` no captura nada, y las macros `is_x86_feature_detected!` e `is_aarch64_feature_detected!` solo notifican las
  características que el target activa al compilar. Los registros de cambios de la 0.1.3 y la 0.1.10
  tienen la lista.
- Un `static` empieza con su valor inicial en cada petición. Lo que una página conserva más allá de
  una petición, lo escribe en un archivo.
- El comportamiento indefinido en código `unsafe` no se detecta.
- Cada archivo `.rs` de una carpeta es una página, también un archivo de módulo. Si se le pregunta
  directamente, un módulo responde que le falta el punto de entrada.
- Un archivo se comprueba cuando llega una petición. No hay ningún observador en segundo plano.
- Un análisis que se detiene en su límite no se explica. La respuesta no dice qué estaba haciendo el
  compilador.
- Solo se conserva el contenido más reciente de cada página. Volver a un contenido anterior hace que se
  prepare de nuevo.
- Un hilo por conexión, sin keep-alive. Es un servidor de desarrollo para una sola máquina.
- Cuando el propio intérprete detiene una página, en un límite o ante algo que no puede ejecutar, la
  salida que aún quedaba en el búfer de la salida estándar se escribe en el log desde la 0.1.41;
  hasta la 0.1.40 se perdía tras el último salto de línea. Desde la 0.1.45 también cuando la página
  se detiene mientras la biblioteca estándar escribe en ese búfer o toma el bloqueo de la salida
  estándar. Cuando la página se detuvo mientras el búfer salía, se omite y el mensaje lo dice, para
  que ningún byte se escriba dos veces. La salida sigue siendo más corta que de forma nativa, donde
  ningún límite detiene el programa. Salvo que la página se detuviera dentro de una escritura, el
  cierre de la biblioteca estándar se ejecuta también después de la detención, con un margen de
  1,000,000 de pasos. Un asignador global de la página puede ejecutarse en él cuando se libera el
  búfer, y lo que hace allí ocurre: puede escribir un archivo en la carpeta servida o imprimir un
  segundo mensaje. La respuesta sigue siendo la de la detención.
- Una página puede abrir a la vez tantos archivos como el programa nativo con el mismo límite
  blando, y como mucho 1,021: por encima de un límite blando de 1,024 el programa nativo sigue hasta
  su límite (4,093 con 4,096) y la página se detiene en 1,021. Para los descriptores que mantiene él
  mismo, el servidor eleva al arrancar el límite blando de su propio proceso en 64, dentro del
  límite duro, de modo que una petición que llega mientras una página mantiene todos sus archivos se
  responde como de costumbre (medido en Linux con los límites blandos 64, 256, 1,024, 4,096 y
  16,384). Los procesos de análisis y cargo heredan ese límite, el límite blando del arranque
  más 64. Donde el límite duro deja al servidor menos de 64, lo dice en una línea al arrancar, y una
  página choca entonces primero con el límite del servidor, antes que el programa nativo. Las
  páginas que se ejecutan a la vez comparten la reserva del proceso.
- El servidor MCP no envía notificaciones. Un cliente se entera de que un archivo cambió cuando vuelve
  a preguntar. Se comprobó con el cliente oficial de MCP para TypeScript, y en un Mac con Codex CLI
  0.174.0 y Claude Code 2.1.336 (0.1.14); ningún asistente lo ha manejado en Linux.
- La interfaz no puede iniciar ni detener un servidor. Solo le da un cuerpo a una página en forma de
  formulario, con `run` y `evaluate`, como hace un navegador.
- El playground mantiene sus sesiones separadas con las comprobaciones de la interfaz y con nada
  del sistema operativo. Es para tu propia máquina, y escucha solo en `127.0.0.1`. Hay escrita una
  máquina virtual para cada sesión: las opciones, el primer proceso del invitado y un script que
  construye la imagen. Nada de ello se ha ejecutado en una máquina, porque la máquina de pruebas
  con Linux no tiene acceso a `/dev/kvm`: ni el arranque, ni los límites, ni un solo ataque contra
  ella. La prueba de los once intentos de salir de una sesión solo se ejecutó en Linux. Un
  playground al que se mata deja las carpetas de sus sesiones hasta que el siguiente se inicia en
  ese puerto. `about` le dice a una sesión la ruta de su carpeta en la máquina, y lo mismo hacen
  `current_dir`, `canonicalize` y `path::absolute` con una página de esa sesión.
- La página del playground se abrió en un navegador, Chromium 158 en macOS. Firefox y Safari no la
  han mostrado. El editor es un campo de texto sencillo para el único archivo `index.rs`, sin
  resaltado ni autocompletado, y no se acepta un archivo de más de 1 MiB. La página de la vista
  previa es el ejemplo tal cual, sin estilos propios.
- Una página en una vista previa vive bajo `/.rusterpret/preview/<key>/`. Un enlace o un
  formulario que nombra una dirección desde la raíz, como `href="/about"`, sale de la vista previa
  y recibe 404.
- La primera petición tras una edición tarda de 6 a 38 ms en la máquina de pruebas con Linux, según
  la página. Una petición que llega en el momento en que el servidor ha arrancado tarda unos 36 ms,
  y una que llega 0.2 segundos más tarde, 28 ms. Las cifras están en [`BENCHMARKS.md`](BENCHMARKS.md).
- Un proyecto solo puede depender de crates de crates.io y de sus propias bibliotecas debajo de su
  carpeta, sin script de compilación y sin macro procedimental. Un crate de crates.io no puede
  activar `#![feature]`, porque Rusterpret arranca cargo con `-Zallow-features=`; la respuesta es 501
  desde la 0.1.44 y nombra el crate. Se rechazan una
  biblioteca local a la que se llega por un enlace, un crate de git o de otro registry y un
  workspace sin paquete en su raíz, y mientras la interfaz está activa también
  `members = ["crates/*"]`, donde funciona `crates/[a-z]*`. Cargo se ejecuta sin conexión: lo que no
  está en la carpeta de cargo lo descargas tú con `cargo fetch`. Una preparación que falló se conserva hasta que cambia
  `Cargo.toml`, `Cargo.lock` o un archivo de configuración de cargo, o hasta que arranca el
  servidor. Un servidor que sirve un solo archivo no lee ningún `Cargo.toml`. Con la interfaz
  activa, el servidor no arranca cuando la carpeta de caché está dentro de la carpeta servida bajo
  un primer nombre sin punto, como `~/Library/Caches/rusterpret` en macOS cuando se sirve la propia
  carpeta personal (ejecutado en un Mac con la 0.1.42, con una carpeta personal creada para la comprobación); `RUSTERPRET_CACHE` nombra entonces otra carpeta. Lo que cargo comprobó se queda
  en la carpeta de caché, en una carpeta por proyecto.
- Desde la 0.1.20 una página y una biblioteca local reciben de las propias llamadas de cargo al
  compilador lo que cargo da a un paquete de forma nativa: los niveles de `[lints]` en `Cargo.toml`,
  diez flags para el compilador de una configuración de cargo y del entorno, y el entorno que cargo
  fija para un paquete, como `CARGO_PKG_NAME`. Un nombre de `[env]` de su configuración llega al
  código sin la interfaz; mientras está activa, una configuración que fija `[env]` rechaza el
  proyecto con 501. Un flag fuera de los diez rechaza el proyecto con 501 y su nombre.
- Cuando `Cargo.lock` falta o no encaja con `Cargo.toml`, por ejemplo después de cambiar la
  versión de una biblioteca local, Rusterpret lo escribe como `cargo run`, sin la red. Cuando el
  lockfile necesita un paquete que no está en el cargo home, responde 500, nombra
  `cargo generate-lockfile` y no escribe nada. Una sesión del playground nunca escribe uno. Lo que
  mantiene a cargo dentro de la carpeta servida se comprueba antes de escribir el archivo; un
  proyecto que después se rechaza por algo que Rusterpret todavía no puede ejecutar conserva el
  lockfile escrito, porque `cargo run` también lo escribe allí. A través de un `Cargo.lock` que es
  un enlace no se escribe, ni se sustituye (501, donde cargo escribe a través de él), y uno sin
  permiso de escritura se deja como está (500, como de forma nativa). Rusterpret no mantiene un
  bloqueo del paquete mientras escribe: un editor que guarda `Cargo.lock` en el mismo instante
  puede perder su cambio.
- Un paquete del proyecto con otro `overflow-checks` que la página, fijado con
  `[profile.dev.package.<name>]` o `[profile.release.package.<name>]`, se ejecuta desde la 0.1.38:
  cada función sigue al crate cuyo código la ejecuta, como en el programa que construye cargo,
  comparado con `cargo run`. Desde la 0.1.39 esto vale también donde dos crates con ajustes
  distintos exportan la misma función: Rusterpret pregunta a cargo por los nombres que tienen los
  crates en el programa de `cargo run` y toma la copia que toma rustc. Se sigue respondiendo con 501
  a: comprobaciones de desbordamiento distintas junto a opt-levels distintos; un proyecto así
  analizado para otro objetivo; dos versiones de un crate, o dos crates con el mismo nombre, entre
  los paquetes; una función que exportan a la vez un crate de la biblioteca estándar y un crate del
  proyecto con ajustes distintos; y un caso en el que cargo no nombra todos los crates de ese
  programa. Dar a cada paquete el ajuste de la página funciona siempre. Un proyecto así paga por
  esa pregunta: unos 113 ms más por cada preparación de las dependencias, en un arranque y tras un
  cambio de `Cargo.toml`, medido para la 0.1.39 con una dependencia (`BENCHMARKS.md`); un cambio de
  una página no paga nada. De la 0.1.36 a la 0.1.37
  cada proyecto así se respondía con 501, y antes de la 0.1.36 las funciones de la biblioteca
  estándar se comprobaban en cada página.
- Desde la 0.1.36 `include` en una configuración de cargo se toma como lo toma cargo, también
  anidado y con `optional`: Rusterpret sigue los archivos antes de que cargo se ejecute, los vigila,
  y cada regla para una configuración vale también en ellos. Se rechazan con 501 un archivo incluido
  que es una tubería con nombre o mayor de 16 MiB, más de 64 archivos incluidos y, mientras la
  interfaz para programas está activa, un archivo incluido fuera de la carpeta servida desde una
  configuración dentro de ella y un archivo incluido dentro de ella al que se llega por un enlace o
  que tiene un segundo nombre. En la 0.1.36 detrás de la interfaz se rechazaba cada `include` en la
  carpeta servida o hacia ella; desde la 0.1.37 la instantánea de abajo lo deja pasar. Un ciclo de
  inclusiones termina con 500, como termina cargo.
- Desde la 0.1.37 cargo lee la configuración de un proyecto una sola vez: Rusterpret toma lo que
  devuelve `cargo config get` en una instantánea, comprueba la instantánea y ejecuta cada llamada
  posterior de cargo con ella en una carpeta vacía propia, así que una configuración cambiada
  después de la comprobación no llega a ninguna llamada. De ello se siguen cuatro cosas. Un valor
  de la configuración que contiene un salto de línea se responde con 501, porque la instantánea no
  puede distinguirlo; la 0.1.36 respondía como `cargo run`. Una
  configuración de cargo por encima de la carpeta de caché que no está por encima del proyecto se
  responde con 501, porque cargo la tomaría allí; fija `RUSTERPRET_CACHE` en otra carpeta. Una lista
  como `build.rustflags` que fijan tanto una configuración como el entorno del servidor se responde
  con 501, donde cargo une las dos. Y la configuración del cargo home la sigue leyendo el propio
  cargo en cada llamada.
- En un sistema de archivos que no distingue mayúsculas de minúsculas ni las dos formas Unicode de
  una letra (APFS), un miembro o una biblioteca local cuyo nombre está escrito en otra forma que su
  carpeta se acepta desde la 0.1.36, como lo acepta cargo; antes respondía 501.
- Mientras la interfaz para programas está activa, un nombre que empieza por un punto le queda
  oculto, y desde la 0.1.36 también un nombre cuyo punto va detrás de un espacio en blanco, un
  carácter ignorable, un carácter de formato o una marca combinante, o es un punto de otra anchura.
  En un sistema de archivos que toma varias grafías por un solo nombre (APFS en macOS),
  `.Cargo/config.toml` es la propia configuración de cargo. Allí la protección de la configuración
  de cargo detrás de la interfaz la muestra solo esta regla de los nombres y no una ejecución: la
  prueba de las 23 grafías se ejecutó en Linux, donde las grafías son nombres distintos, y no se
  ejecutó en un Mac.
- Desde la 0.1.37 `include` en la carpeta servida se admite detrás de la interfaz, y un archivo de
  la configuración sustituido por un enlace antes de que cargo lo lea se rechaza. La prueba de esa
  sustitución
  (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`)
  se ejecutó en Linux y no se ejecutó en macOS: el agente que comprueba en el Mac la rechazó.
  Lo mismo vale para la prueba de un archivo incorporado que en esa ventana empieza a incorporar
  un archivo de fuera (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`).
- Desde la 0.1.36 `resolver.lockfile-path` y `build.build-dir` en una configuración de cargo, y
  `CARGO_RESOLVER_LOCKFILE_PATH` y `CARGO_BUILD_BUILD_DIR` en el entorno del servidor, se
  responden con 501, y cada llamada de cargo recibe el lockfile y la carpeta de compilación que le
  da Rusterpret. Antes, cargo leía y escribía un lockfile o una carpeta de compilación donde un
  ajuste así lo indicaba, también fuera de la carpeta servida y también mientras la interfaz para
  programas estaba activa. Los flags para el compilador que Rusterpret comprobó llegan a cargo como
  `CARGO_ENCODED_RUSTFLAGS`, de modo que una configuración cambiada después de la comprobación no
  trae otros flags, y el wrapper de Rusterpret no inicia ningún programa salvo el compilador de su
  toolchain. Un archivo
  de configuración o un `Cargo.lock` que es una tubería con nombre o mayor de 16 MiB se responde
  también con 501, igual que una fuente de directorio cuyos paquetes contienen algo que no es un
  archivo. Desde la 0.1.22 el `Cargo.toml` de una biblioteca local de más de 16 MiB también se
  responde con 501; de la 0.1.19 a la 0.1.21 se leía y no se veía un cambio en él.
- La biblioteca estándar se prepara con cargo en la carpeta de caché, y cargo lee cada
  `.cargo/config.toml` de una carpeta por encima, también `~/.cargo/config.toml` cuando la caché
  está en su lugar habitual. Desde la 0.1.19, lo que una configuración así fija no llega a la
  biblioteca: un wrapper y un enlazador nombrados allí no se ejecutan, y un perfil, los flags, una
  carpeta de destino y una fuente que sustituye a crates.io se anulan, igual que las variables del
  entorno del servidor. Lo que no se puede anular rechaza la preparación con 501, el archivo o la
  clave y el motivo: `[env]`, `paths`, `[patch]`, `include`, un enlazador en una tabla
  `target.'cfg(..)'`, una sustitución de un paquete en `[profile.release]`, una tabla que
  Rusterpret no conoce, y un archivo que es una carpeta, una tubería, mayor de 16 MiB o TOML no
  válido. El servidor escucha de todos modos y prepara la biblioteca en la siguiente petición una
  vez reparado el archivo; el playground termina al arrancar con el motivo. Para conservar un
  ajuste así, fija `RUSTERPRET_CACHE` en una carpeta sin ninguna configuración de cargo por encima.
  Tampoco decide nada un `Cargo.toml` por encima de la caché: el proyecto auxiliar de la
  preparación es un workspace propio, y un proyecto cuya copia en la caché tomaría como miembro un
  workspace superior se responde con 501.
- `[patch]` y `[replace]` se encuentran por las cabeceras de las tablas y las claves del
  `Cargo.toml`, en cualquier escritura, no buscando la palabra: una dependencia que se llama ella
  misma `patch`, `replace` o `lints` funciona. Un `Cargo.toml` cuya forma Rusterpret no puede seguir
  se rechaza.
- Un crate lee `PATH` y `RUST_RECURSION_COUNT` tal como los da el cargo de la toolchain fijada
  iniciado por su ruta, que es la medida desde la 0.1.47 y así se compara, y no como `cargo run` a
  través del proxy de rustup, que pone `$CARGO_HOME/bin` delante de `PATH` y cuenta uno más.
  Un crate de un registro lee `RUST_TARGET_PATH` como una carpeta vacía de Rusterpret donde
  `cargo run` no lee nada, porque el compilador lee él mismo ese mismo nombre para buscar la
  descripción de un objetivo, y sin él buscaría en la copia del proyecto; una biblioteca local lo
  lee como de forma nativa, ejecutado en Linux. Igual en Linux y en macOS; la comparación de todo
  el entorno con `cargo run` solo se ejecuta en Linux, porque lee `/proc`.
- Un proyecto cuyo `Cargo.toml` nombra su workspace con `package.workspace` se responde con 501,
  «a project that belongs to a workspace named so is not supported yet», también donde de forma
  nativa se ejecuta.
- En macOS, Rust compilado de forma nativa en el perfil release responde `sin` y `cos` de un mismo
  valor hasta 1 ULP distinto de las mismas funciones preguntadas por separado, porque el
  compilador las une en `__sincos_stret` de Apple. Rusterpret responde como la compilación de
  depuración y como las funciones preguntadas por separado.
- `panic = "abort"` en un perfil se responde con 501. La página toma `overflow-checks` y
  `debug-assertions` del perfil de su paquete, como una biblioteca local.
- La instalación necesita el gestor de toolchains de Rust, de 1.0 a 1.5 GB para la toolchain fijada y
  15 segundos en el primer arranque.
- Cada versión prepara una biblioteca estándar propia. Tras una actualización, la carpeta de la
  versión anterior se queda en la carpeta de caché hasta que la borres.
- El servidor conserva unos 1.3 MiB de memoria por cada página preparada (3 MiB hasta la 0.1.26).
  Cada uno de sus procesos de análisis, que son cuatro como máximo, ocupa 30 MiB antes de su primera
  preparación y de 98 a 140 MiB después.
- El servidor no envía ninguna señal a sus procesos de análisis cuando termina. Cada uno de ellos
  termina cuando lee el final de su tubería. Desde la 0.1.49 el servidor pasa su número de proceso a
  cada uno de ellos, y uno que arranca cuando su servidor ya no está termina antes de tomar su
  semilla: 0.015 s tras su inicio en la mediana de 11 arranques con la compilación release, donde la
  0.1.48 tardaba 0.021 s, y 0.014 s en lugar de 0.627 s con la compilación de desarrollo, que lee
  sus 98.8 MB una vez a su inicio (una ejecución en Linux bajo otra carga; un orden de magnitud, no
  una medición de la versión). Lo que queda: un proceso cuyo servidor muere mientras toma su semilla
  solo termina después de eso, y un proceso que arrancó un servidor vivo necesita el tiempo de su
  arranque antes de ver que su servidor ya no está; nada acorta el tiempo que necesita el sistema
  para cargar el programa. Bajo 700 bucles que solo calculan, con una carga de 230 a 725, un proceso
  así desapareció 36.41 s después de su servidor en una de 7 ejecuciones con la compilación de
  desarrollo, y no quedó ninguno al cabo de 0.56 a 1.70 s en las otras 6. No se ejecutó en macOS.

## Licencia

Rusterpret se distribuye bajo cualquiera de estas dos licencias

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

a tu elección.

Salvo que indiques explícitamente lo contrario, toda contribución que envíes de forma intencionada
para su inclusión en Rusterpret, según se define en la licencia Apache-2.0, quedará bajo la doble
licencia indicada arriba, sin términos ni condiciones adicionales.
