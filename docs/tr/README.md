<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · **Türkçe** · [العربية](../ar/README.md)

**Kaydet. Yenile. Gör.** Dosyayı kaydettiğin anda tarayıcıda yanıt veren düz Rust.

Rusterpret, kendi HTTP sunucusu olan bir Rust yorumlayıcısıdır. Sıradan bir `.rs` dosyası yazarsın,
kaydedersin ve bir adres açarsın. Rusterpret dosyanın ayrıştırılmasını, tip denetimini ve borrow
denetimini gerçek Rust derleyicisinin ön ucuna bırakır, sonra sonucu kendisi çalıştırır ve yanıtı
geri gönderir. Dosyayı değiştirirsin, sayfayı yenilersin ve yanıtı yeni kod verir. Sunucu süreci hiç
yeniden başlamaz ve arada hiçbir şey derlenmez. Bu tür dosyalardan oluşan bir klasör bir web
sitesidir: sıradan dosyaların yanında, HTML ile yanıt veren ve Rust ile yazılmış sayfalar.

## Kurulum

Tek komut:

```console
$ curl -fsSL https://raw.githubusercontent.com/LEVOGNE/rusterpret/main/install.sh | sh
```

Hepsi bu. Betik, Rusterpret'ın ihtiyaç duyduğu her şeyi kurar:

- Rust henüz kurulu değilse önce [rustup.rs](https://rustup.rs) adresindeki resmî kurulum aracıyla
  kurar. Bu kurulum aracı `~/.cargo/bin` dizinini yeni terminallerin PATH'ine ekler.
- Tam olarak Rusterpret'ın üzerine kurulduğu Rust toolchain'ini indirir (diskte 1.0 ila 1.4 GB, bir
  kereliğine). Zaten kurulu olan Rust olduğu gibi kalır. Rust olmayan bir makinede bu toolchain ayrıca
  varsayılan olur, `rustup default stable` bunu istediğin zaman değiştirir.
- `rusterpret` komutunu derler. Bu birkaç saniye sürer.

Mac'te betik önce, her Rust programının bağlama (linking) için ihtiyaç duyduğu Xcode Command Line
Tools'un kurulu olup olmadığını denetler. Eksikse hiçbir şey indirmeden durur ve onları kuran komutu
söyler. Linux'ta ise aynı şekilde bir C derleyicisinin (`cc`) olup olmadığını denetler, çünkü Rust onu
bağlayıcı olarak kullanır. Betik Rust'ı kurmak zorunda kaldıysa, `rusterpret` komutunun bulunması için
ardından yeni bir terminal aç.

Kendin yazmayı tercih edersen, Rust kurulduktan sonra betiğin çalıştırdığı iki komut şunlar:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.0.2
```

Rusterpret 0.0.2, x86_64 üzerinde Linux'ta test edilmiştir. 0.0.1, Apple Silicon üzerinde macOS'te test
edilmişti ve 0.0.2 henüz bir Mac'te çalıştırılmadı. Windows henüz desteklenmiyor.

## İlk sayfan

`hello.rs` adında bir dosya oluştur:

```rust
pub fn run() -> i32 {
    6 * 7
}
```

Rusterpret'ı bu dosyayla başlat:

```console
$ rusterpret serve hello.rs
rusterpret 0.0.2 serving hello.rs
http://127.0.0.1:8787/
```

Tarayıcında http://127.0.0.1:8787/ adresini aç. Sayfa `42` gösterir.

Şimdi `6 * 7` ifadesini `6 * 8` yap, dosyayı kaydet ve sayfayı yenile. Sayfa `48` gösterir. Hiçbir
şeyi yeniden başlatmadın ve hiçbir şeyi derlemedin.

## Biraz daha büyük bir örnek

Depoda `examples/calculator.rs` dosyası bulunur:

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

`let x = 8;` satırını `let x = 9;` yap ve kaydet. Sonraki istek `18` döndürür.

### Adresten gelen bir değer

`run` bir parametre alıyorsa değer adresten gelir:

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

`/run`, `/` için ikinci bir addır. Bu yüzden `/run?x=7` de çalışır.

## Bir klasörden bir web sitesi

Rusterpret'a bir dosya yerine bir klasör ver; içindeki her `.rs` dosyası bir sayfa olur. `run`
fonksiyonu metin döndüren bir sayfa HTML ile yanıt verir. Diğer tüm dosyalar olduğu gibi teslim edilir.

Depoda `examples/site/` klasörü bulunur:

| Dosya | Adres | Nedir |
| --- | --- | --- |
| `index.rs` | `/` | Rust ile yazılmış başlangıç sayfası |
| `double.rs` | `/double?x=21` | bir sayı döndüren sayfa |
| `about.html` | `/about` | statik bir HTML sayfası |
| `favicon.svg`, `manifest.webmanifest` | `/favicon.svg`, `/manifest.webmanifest` | olduğu gibi teslim edilir |

Başlangıç sayfası HTML'ini `format!` ile oluşturur. `page`, aynı dosyadaki bir fonksiyondur ve gövdeyi
eksiksiz bir HTML belgesine sarar:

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

Tarayıcında http://127.0.0.1:8787/ adresini aç. Sayfa "21 doubled is 42." gösterir. `let x = 21;`
satırını değiştir, kaydet ve sayfayı yenile.

### Bir adres dosyasını nasıl bulur

| Adres | Yanıtlayan |
| --- | --- |
| `/` | `index.rs`, yoksa `index.html` |
| `/about` | `about.rs`, yoksa `about.html` |
| `/blog/` | `blog/index.rs`, yoksa `blog/index.html` |
| `/blog`, `blog` bir klasörse | `/blog/` adresine yönlendirme (301) |
| `/favicon.svg` | `favicon.svg` dosyası, olduğu gibi |

- `about.rs` ve `about.html` ikisi de varsa program yanıt verir. Yanıt, gizlenen dosyayı
  `X-Rusterpret-Hidden` başlığında belirtir ve sunucu günlüğü hangi dosyanın öncelikli olduğunu söyler.
- Her sayfa kendi başına hazırlanır ve önbelleğe alınır. `?x=`, `run` fonksiyonu `x` alan her sayfada
  çalışır.
- `.rs` dosyaları asla dosya olarak teslim edilmez, `/index.rs` olarak bile. Adı nokta ile başlayan
  dosyalar ve klasörler teslim edilmez; sembolik bir bağlantının klasörün dışında gösterdiği hiçbir
  şey de teslim edilmez.
- İçerik tipi uzantıya göre belirlenir: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, aksi hâlde `application/octet-stream`.
  Dosyalar belleğe yüklenmez, akış olarak gönderilir.
- HTML, `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` ile gönderilir: bir
  sayfa stilleri, betikleri ve görselleri aynı sunucudan yükleyebilir, başka hiçbir yerden yükleyemez.
  Diğer tüm yanıtlar `default-src 'none'` alır.

## Fikir

Bazı diller web'deki yerini, sonucu anında göstererek kazandı. Bir dosyayı sunucuya koyarsın, onu
istersin ve çalışır. Bir satırı değiştirirsin, sayfayı yenilersin ve değişiklik oradadır. Bazıları
ise bu yeri, ziyaretçiden tarayıcı dışında hiçbir şey istemeyerek kazandı. Rust hiç böyle
hissettirmedi: kaydetmekle görmek arasında hep bir derleme vardı.

Rusterpret, Rust'a bu ritmi kazandırma ve iki dünyanın en iyi yanlarını koruma denemesidir. Sıradan
Rust yazmaya devam edersin. Her istek gerçek ayrıştırıcıdan, gerçek tip denetleyicisinden ve gerçek
borrow checker'dan geçmiş kodu çalıştırır. Bir fikir ile görünür bir sonuç arasındaki mesafe de bir
kaydetmeye ve bir yenilemeye iner. Ziyaretçinin tarayıcıdan başka hiçbir şeye ihtiyacı yoktur.

Bu, 0.0.2 sürümüdür. 0.0.1, dilin bilerek çok küçük tutulmuş bir bölümü için, gerçek bir `.rs`
dosyasından tarayıcıdaki yanıta giden ilk eksiksiz yoldu. 0.0.2 bu yolu doğru ve güvenilir kılar, dile
ise hiçbir şey eklemez. Herkese açık biçimde üzerine inşa edilecek bir temeldir, henüz üzerine bir
şeyler kurabileceğin bir araç değildir.

## 0.0.2 neleri çalıştırabilir

Rusterpret 0.0.2 **sayfa başına tek bir kaynak dosyayı** yorumlar.

| Alan | 0.0.2'de desteklenenler |
| --- | --- |
| Tipler | `i32`, `bool`, metin (`&str`, `String`), bunlardan oluşan tuple'lar, yerel değişkenlere referanslar |
| Öğeler | fonksiyonlar (iç içe olanlar da), `const` öğeleri |
| İfadeler | literaller, sabitler, yerel değişkenler (`mut` ve gölgeleme de), `+`, `-`, `*`, `==`, `!=`, `<`, `<=`, `>`, `>=`, `&&`, `\|\|` |
| Metin | `String::new`, `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `i32`, `bool` ve metin üzerinde `to_string`, `+ &str`, metin üzerinde `==` ve `!=`, `{}`, `{x}`, `{0}` ve `{{ }}` ile `format!` |
| Kontrol akışı | `if` / `else`, erken `return` |
| Çağrılar | aynı dosyadaki generic olmayan fonksiyonlara doğrudan çağrılar, özyineleme dâhil |
| Giriş noktası | `i32`, `String` veya `&'static str` döndüren `pub fn run()` veya `pub fn run(x: i32)` |
| Sonuçlar | bir `i32` düz metin olarak, metin HTML olarak |

Aynı işlemlere derlendikleri için şunlar da çalışır ve testlerle kapsanmıştır: `while`, `break` içeren
`loop`, `i32` ve `bool` üzerinde `match` (literaller, aralıklar, `_`), dönüş değeri olmayan
fonksiyonlar.

Bunların dışındaki her şey yanlış çalıştırılmak yerine **açıkça bildirilir**. Yanıt, konumu ve yapıyı
belirten bir HTTP 501 olur. Örneğin:

```console
$ curl http://127.0.0.1:8787/
rusterpret: hello.rs is valid Rust, but it goes beyond what this version can run.

Not supported yet:
  line 3, column 5: division (`/`)

Version 0.0.2 interprets one source file per page with functions, i32, bool, text (`&str` and `String`), tuples, references to local variables, constants, local variables, `+`, `-`, `*`, comparisons, if/else, loops, direct calls, return values and `format!` with `{}`. A page returns `i32` (sent as plain text) or text (sent as HTML).
```

Henüz desteklenmeyenlerden bazıları: `/`, `%`, tekli `-` ve `!`, bit ve kaydırma operatörleri, `as`,
diğer tüm tipler (diğer tamsayılar, kayan noktalı sayılar, `char`, diziler, slice'lar), struct'lar,
enum'lar, trait'ler, impl'ler, modüller, static'ler, generic'ler, closure'lar, `for` döngüleri,
`println!` ve `assert!` gibi makrolar, `{}` dışındaki biçimlendirmeler (örneğin `{:?}` veya `{:x}`) ve
yukarıdaki metin fonksiyonları dışında standart kütüphaneye yapılan çağrılar. Sayfa başına ikinci bir
kaynak dosya (`mod other;`, `include!`) reddedilir.

## Nasıl çalışır

1. Rusterpret istenen sayfanın dosyasını okur ve içeriğinin anlık görüntüsünü saklar.
2. Rust derleyicisinin ön ucu, Rusterpret'ın başlatıp açık tuttuğu ayrı bir analiz sürecinde çalışır:
   ayrıştırma, tip denetimi, borrow denetimi. Rusterpret derleyiciyi bir kütüphane olarak bağlar
   (`rustc_driver`). Nesne kodu üretilmez.
3. Analiz süreci derleyiciden her fonksiyonun tipli MIR'ini ister.
4. MIR, Rusterpret'a ait küçük bir gösterime çevrilir: atamalar, denetimli aritmetik,
   karşılaştırmalar, tuple'lar, referanslar, atlamalar, dallanmalar, çağrılar, metin işlemleri ve
   dönüşler. Analiz süreci bu gösterimi sunucuya geri gönderir.
5. Rusterpret'ın kendi yorumlayıcısı bu gösterimi sunucunun içinde yürütür: çağrı başına bir çağrı
   çerçevesi, temel bloklar, yerel değişkenler.
6. Sonuç HTTP yanıtı olarak gönderilir: bir sayı düz metin olarak, metin HTML olarak.

Sunucu, kullanıcı kodu için asla `cargo run` çalıştırmaz, asla üretilmiş bir native program başlatmaz
ve asla Miri kullanmaz. İsimli sabitleri, dosya hazırlanırken derleyici ön ucu hesaplar.

### Canlı yenileme

Rusterpret her istekte sayfanın dosyasını okur ve içeriğini o dosya için en son hazırladığı içerikle
karşılaştırır. Yalnızca yeni içerik yeniden hazırlanır. Hazırlanmış talimatlar sonraki her istekte
yeniden kullanılır. Bozuk ya da desteklenmeyen bir dosya da aynı şekilde hatırlanır, böylece her
istekte yeniden analiz edilmez.

Her sayfa kendi başına hazırlanır. Bir sayfa analiz edilirken hazırlanmış sayfalar yanıt vermeye devam
eder, aynı yeni içerik için gelen istekler de tek bir ortak hazırlamayı bekler.

Beş yanıt başlığı bunu görünür kılar:

| Başlık | Anlamı |
| --- | --- |
| `X-Rusterpret-Version` | sunucu başladığından beri hazırlanan dosya içeriklerinin sayacı |
| `X-Rusterpret-Prepared` | içeriği bu istek hazırladıysa `fresh`, başka bir isteğin hazırlamasını beklediyse `shared`, aksi hâlde `reused` |
| `X-Rusterpret-Error` | başarısızlığın türü: `diagnostic`, `unsupported`, `runtime` veya `compiler`. Başarılı yanıtta bulunmaz |
| `X-Rusterpret-Steps` | bu istekte yürütülen yorumlayıcı adımları |
| `X-Rusterpret-Hidden` | aynı adlı bir `.rs` dosyasının gizlediği `.html` dosyası |

### Yanıtlar

| Durum | Durum kodu | Gövde |
| --- | --- | --- |
| Sayı | 200 | düz metin olarak sayı, örneğin `16` |
| Metin | 200 | HTML olarak metin |
| Bir klasörün diğer dosyası | 200 | dosya, uzantısının tipiyle |
| Sonunda `/` olmayan klasör | 301 | `/` eklenmiş hâliyle `Location` |
| `x` tekrarlanmış, bir `i32` değil ya da `run` onu aldığı hâlde eksik | 400 | `x` ile ilgili sorunun ne olduğu |
| Adres için sayfa veya dosya yok, bir `.rs` kaynağı, gizli bir dosya | 404 | hangi dosyaların arandığı |
| `GET` dışında bir metot | 405 | `Allow: GET` |
| İstek başlık bölümü başlamış ama 5 saniye sonra tamamlanmamış | 408 | kısa bir bildirim |
| İstek başlık bölümü 8 KiB'tan büyük | 431 | kısa bir bildirim |
| Dosya derlenmiyor | 500 | derleyicinin tanılama mesajı, değiştirilmeden |
| Çalışma zamanı hatası (`i32` taşması, sınıra ulaşıldı) | 500 | fonksiyon ve neden |
| Dosya okunamıyor | 500 | nedeni |
| Desteklenen bölümün dışında kalan geçerli Rust | 501 | konum ve yapı |
| Analiz süreci başarısız oldu (derleyici panic'i, abort, sürecin öldürülmesi) | 503 | ne olduğu. Sonraki istek yeni bir analiz süreci başlatır |

Hiçbir şey göndermeyen bir bağlantı yanıt verilmeden kapatılır. Tarayıcılar bu tür bağlantıları
önceden açar.

Düzeltmeden sonra aynı adres, yeniden başlatmaya gerek kalmadan tekrar çalışır. Analiz sürecinin
başarısız olması sunucuyu asla sonlandırmaz: hazırlanmış sayfalar yanıt vermeye devam eder ve
başarısız olan içerik sonraki istekle yeniden analiz edilir.

### Çalışma zamanı hataları ve sınırlar

Aritmetik, Rust'ın debug derlemesindekiyle birebir aynı şekilde denetlenir. Taşma sunucuyu değil,
isteği sonlandırır:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: i32 overflow: 2000000000 * 2 does not fit in i32
```

Her istek en fazla 10,000,000 adım yürütebilir, en fazla 1,000 çağrıyı iç içe yapabilir ve en fazla
64 MiB metin ve tuple tutabilir. Kontrolden çıkan bir program açık bir mesajla durdurulur ve sunucu
erişilebilir kalır. Adım sınırına 0.0.2'nin Linux test makinesinde 100 ila 110 ms sonra, 0.0.1'in
Mac'inde ise yaklaşık 28 ms sonra ulaşılır.

## Komut satırı

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>]
```

Klasör veya dosya verilmezse geçerli klasör sunulur.

Sunucu yalnızca `127.0.0.1` üzerinde dinler. Varsayılan port `8787`. `--port 0` ile sistem boş bir
port seçer ve Rusterpret bunu yazdırır.

## Ayrıntılı gereksinimler

Rusterpret derleyicinin iç yapısını kullanır, bu yüzden iki ek bileşen içeren, tam olarak belirli tek
bir nightly toolchain'e ihtiyaç duyar. Kurulum betiği bunu halleder. Ayrıntılar:

| Gereksinim | Değer |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Bileşenler | `rustc-dev` (kütüphane olarak derleyici), `llvm-tools` (o olmadan bağlama `ld: library 'LLVM' not found` hatasıyla başarısız olur) |
| Disk alanı | toolchain için macOS'te 1.0 GB, Linux'ta 1.4 GB |
| Bağlayıcı | sistemin bağlayıcısı: macOS'te Xcode Command Line Tools içinden (`xcode-select --install`), Linux'ta bir C derleyicisi olan `cc` (Debian ve Ubuntu'da `build-essential` paketinden) |
| Test edilen platform | 0.0.2: x86_64 üzerinde Ubuntu 26.04 (`x86_64-unknown-linux-gnu`). 0.0.1: Apple Silicon üzerinde macOS 27 (`aarch64-apple-darwin`) |

Derlenen program, bu toolchain'in derleyici kütüphanelerini `build.rs` tarafından ayarlanan bir rpath
üzerinden bulur. Bu yüzden toolchain kurulu kalmalıdır. Normal Rust toolchain'in değişmez. Stable bir
toolchain Rusterpret'ı derleyemez ve `error[E0463]: can't find crate for rustc_driver` hatasıyla durur.

## Kaynak koddan

```console
$ git clone https://github.com/LEVOGNE/rusterpret
$ cd rusterpret
$ rustup toolchain install
$ cargo run --release -- serve ./examples/calculator.rs
```

Çalışma kopyasının içinde `rustup toolchain install`, `rust-toolchain.toml` dosyasını okur ve tam
olarak gerekeni kurar. `cargo install --path .` ise `rusterpret` komutunu çalışma kopyasından kurar.

## Gerçekte neler çalıştırıldı

Bu tablodaki her komut, 0.0.2 yayımlanmadan önce Linux test makinesinde çalıştırıldı. O makine 8787
portunu başka işler için boş tutar, bu yüzden her `serve` orada `--port` ve başka bir portla çalıştı
ve her `curl` o porta istek gönderdi:

| Komut | Sonuç |
| --- | --- |
| çalışma kopyasında `rustup toolchain install` | `nightly-2026-11-14` toolchain'ini `rust-toolchain.toml` dosyasındaki bileşenlerle kurar |
| `cargo build --release` | temiz bir target dizininden 1.9 s, yaklaşık 403 KB'lık çalıştırılabilir dosya |
| `cargo run --release -- serve ./examples/calculator.rs` | `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `./target/release/rusterpret serve ./examples/calculator.rs` | aynısı, cargo olmadan |
| `cargo install --path . --root <directory>`, ardından `rusterpret serve ./examples/calculator.rs` | kurulan komut `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `cargo package`, ardından çalışma kopyasının dışında `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | crate, yayımlandığı hâliyle kurulur ve hizmet verir |
| aynı kurulum, stable toolchain ile | yukarıda anlatıldığı gibi başarısız olur |
| `rusterpret serve hello.rs`, ardından `curl http://127.0.0.1:8787/` | `42`, `6 * 7` ifadesi `6 * 8` yapıldıktan sonra `48` |
| `examples/calculator.rs` ile `curl http://127.0.0.1:8787/` | `16`, `let x = 8;` satırı `let x = 9;` yapıldıktan sonra `18` |
| `run(x: i32)` ile `curl 'http://127.0.0.1:8787/?x=7'` ve `?x=-1` | `14` ve `0` |
| `rusterpret serve ./examples/site`, ardından `/`, `/about` ve `/double?x=21` üzerinde `curl` | `21 doubled is 42.` içeren başlangıç sayfası, HTML olarak statik sayfa, `42` |
| `index.rs` içinde `let x = 21;` satırı `let x = 50;` yapıldı | sonraki istekte `50 doubled is 100.` |
| adresi tarayıcıda açmak, dosyayı düzenlemek, sayfayı yenilemek | 0.0.2 için tekrarlanmadı, çünkü test makinesinin tarayıcısının yerel adresleri açmasına izin verilmiyor. En son 0.0.1 ile Mac'te çalıştırıldı |
| `cargo test` | 29 test geçti |
| `cargo test --release --test acceptance benchmark -- --ignored --nocapture` | `BENCHMARKS.md` dosyasındaki ölçümler |
| `uv run --no-project testctl.py full` | biçimlendirme, lint, testler, derin rastgele çalıştırma ve paketleme geçti |

Tek satırlık kurulum betiği ve crates.io'dan kurulum, ancak bir sürüm herkese açık olduğunda
çalıştırılabilir. Bu kontrol her sürüm yayınının son adımıdır ve sonucu değişiklik günlüğüne
kaydedilir. Rust olmayan bir makine için olan yol, test makinesinde hiçbir şey değişmesin diye boş bir
ev diziniyle çalıştırıldı. Onun sonucu da değişiklik günlüğündedir.

## Testler ve katkıda bulunma

```console
$ cargo test
```

Testler gerçek sunucuyu başlatır, gerçek HTTP istekleri gönderir ve yanıtları **native olarak
derlenmiş Rust** ile karşılaştırır: Rusterpret'ın yorumladığı `.rs` dosyalarının aynıları test
programının içine de derlenir ve ikisi sabit girdiler, uç değerler ve seed'li rastgele girdiler için
aynı sonucu vermek zorundadır. Native Rust'ın taşma yüzünden panic verdiği yerde Rusterpret bir taşma
hatasıyla yanıt vermek zorundadır. Metin döndüren sayfalar karakter karakter aynı olmak zorundadır.

[`CONTRIBUTING.md`](../../CONTRIBUTING.md) dosyası, çalışma kopyasının nasıl hazırlanacağını,
testlerin nasıl düzenlendiğini, kodun hangi kurallara uyduğunu ve bir sürümün nasıl yayımlandığını
anlatır.

## Belgeler

- [`CHANGELOG.md`](CHANGELOG.md): her sürümün ne içerdiği, arkasındaki kararlar ve çıkarılan dersler
- [`BENCHMARKS.md`](BENCHMARKS.md): yöntem ve makine bilgisiyle birlikte tüm ölçümler
- [`CONTRIBUTING.md`](../../CONTRIBUTING.md): geliştirme, testler, kurallar, sürüm yayınları (yalnızca İngilizce)

Bu README, değişiklik günlüğü ve benchmark'lar altı dilde tutulur: İngilizce, Almanca, İspanyolca,
Fransızca, Türkçe ve Arapça. Programın kendi mesajları ve derleyicinin tanılama mesajları
İngilizcedir.

## 0.0.2 sürümünün bilinen sınırları

- Sayfa başına, en fazla bir parametresi (`x: i32`) olan tek bir giriş noktası. Bir sayfa yalnızca
  `run` fonksiyonunun döndürdüğü değerle yanıt verir: kendi durum kodları, başlıkları veya çerezleri
  yok, form da yok, çünkü yalnızca `GET` kabul edilir.
- Bir dosya, bir istek geldiğinde kontrol edilir. Arka planda çalışan bir izleyici yok.
- Her sayfanın yalnızca en yeni içeriği saklanır. Daha önceki bir içeriğe dönülürse o içerik yeniden
  hazırlanır.
- Bağlantı başına bir thread, keep-alive yok. Bu, tek bir makine için bir geliştirme sunucusudur.
- Hiç bitmeyen bir analiz durdurulmaz. Onu başlatan istek bekler, diğer sayfalar yanıt verir.
- Kurulum için Rust'ın toolchain yöneticisi ve sabitlenmiş toolchain için 1.0 ila 1.4 GB gerekir.

## Lisans

Rusterpret, aşağıdaki lisanslardan biri kapsamında lisanslanmıştır:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

Hangisini seçeceğin sana bağlıdır.

Aksini açıkça belirtmediğin sürece, Apache-2.0 lisansında tanımlandığı şekliyle, Rusterpret'a dâhil
edilmek üzere bilerek gönderdiğin her katkı, hiçbir ek koşul veya şart olmaksızın yukarıdaki gibi çift
lisanslı olur.
