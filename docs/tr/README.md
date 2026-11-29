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
- Tam olarak Rusterpret'ın üzerine kurulduğu Rust toolchain'ini indirir (diskte 1.0 ila 1.5 GB, bir
  kereliğine). Zaten kurulu olan Rust olduğu gibi kalır. Rust olmayan bir makinede bu toolchain ayrıca
  varsayılan olur, `rustup default stable` bunu istediğin zaman değiştirir.
- `rusterpret` komutunu derler. Bu birkaç saniye sürer.

`rusterpret` ilk kez başlatıldığında standart kütüphaneyi yorumlama için hazırlar. Bu yaklaşık
15 saniye sürer, bir kereliğine yapılır ve ağ bağlantısı gerektirmez.

Mac'te betik önce, her Rust programının bağlama (linking) için ihtiyaç duyduğu Xcode Command Line
Tools'un kurulu olup olmadığını denetler. Eksikse hiçbir şey indirmeden durur ve onları kuran komutu
söyler. Linux'ta ise aynı şekilde bir C derleyicisinin (`cc`) olup olmadığını denetler, çünkü Rust onu
bağlayıcı olarak kullanır. Betik Rust'ı kurmak zorunda kaldıysa, `rusterpret` komutunun bulunması için
ardından yeni bir terminal aç.

Kendin yazmayı tercih edersen, Rust kurulduktan sonra betiğin çalıştırdığı iki komut şunlar:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.1
```

Rusterpret 0.1.1, x86_64 üzerinde Linux'ta test edilmiştir. 0.0.1, Apple Silicon üzerinde macOS'te
test edilmişti; o zamandan beri hiçbir sürüm bir Mac'te çalıştırılmadı. Windows henüz
desteklenmiyor.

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
rusterpret 0.1.1 serving hello.rs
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

Parametreler adlarıyla bulunur. `run`, 64 bite kadar herhangi bir tamsayı tipinde, `bool` tipinde ve
`&str` tipinde birden çok parametre alabilir:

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

Bir sayfa birkaç dosyaya bölünebilir. `examples/vorgaenge/` klasöründe `mod records;` bildiren bir
`vorgaenge.rs` sayfası ve üç kayıt ile bunları süzen bir fonksiyon içeren bir `records.rs` modülü
bulunur:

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

`records.rs` içinde A-103'ün durumunu değiştir ve kaydet. Sonraki istek yalnızca A-101'i listeler.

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

- `about.rs` ve `about.html` ikisi de varsa `/about` adresinde program yanıt verir. Yanıt, gizlenen
  dosyayı `X-Rusterpret-Hidden` başlığında belirtir ve sunucu günlüğü hangi dosyanın öncelikli olduğunu
  söyler. Dosyanın kendisi `/about.html` adresinde yine teslim edilir.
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

Bu, 0.1.1 sürümüdür. 0.0.1, dilin bilerek çok küçük tutulmuş bir bölümü için, gerçek bir `.rs`
dosyasından tarayıcıdaki bir yanıta giden ilk eksiksiz yoldu. 0.0.2 bu yolu doğru ve güvenilir
kıldı. 0.0.3 ilk kez sıradan Rust'ı çalıştırdı: kendi veri tiplerini, modülleri ve standart
kütüphaneyi. 0.1.0, kanıtlanmış bir kilometre taşına sahip ilk sürümdü: aritmetiği native Rust ile
25,456 uç durumda karşılaştırıldı ve hiçbir fark çıkmadı; ayrıca derleyicinin aritmetik için kendi
70 test dosyasında karşılaştırıldı: bunların 66'sı native programlar gibi biter, dördü desteklenmiyor
olarak bildirilir. 0.1.0'dan beri bir panic, native Rust'taki gibi yığını geri sarar: `catch_unwind`
onu yakalar ve yıkıcılar çalışır. 0.1.1 o sürümü sağlamlaştırır ve aynı Rust'ı çalıştırır. Hâlâ tek
bir makine için bir geliştirme aracıdır ve henüz çalıştıramadıklarının listesi aşağıdadır.

## 0.1.1 neleri çalıştırabilir

Rusterpret 0.1.1 sıradan Rust'ı yorumlar. Bir sayfa, bildirdiği modüllerle birlikte tek bir `.rs`
dosyasıdır.

| Alan | 0.1.1'de desteklenenler |
| --- | --- |
| Tipler | tüm tamsayı tipleri, `f32`, `f64`, `bool`, `char`, tuple'lar, diziler, slice'lar, `&str`, referanslar, ham işaretçiler, fonksiyon işaretçileri |
| Kendi tiplerin | struct'lar, veri taşıyan enum'lar, union'lar, `impl` blokları, varsayılan metotları olan trait'ler, ilişkili tipler ve sabitler, generic'ler, trait nesneleri (`dyn`), operatör aşırı yükleme, `Drop` |
| İfadeler | her operatör, `as` dönüşümleri, aralıklar, guard'lar ve bağlamalar içeren `match`, `if let`, `let else`, üç türün her birinden closure'lar, `?` |
| Kontrol akışı | `if`, `loop`, `while`, herhangi bir iterator üzerinde `for`, etiketli `break` ve `continue`, erken `return`, sayfanın içinde yazılmış bir executor ile `async fn` ve `.await` |
| Panic'ler | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` ve `take_hook`, geri sarma sırasındaki yıkıcılar, `std::thread::panicking()` |
| Standart kütüphane | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, iterator'lar ve adaptörleri, sıralama, arama, sayı ayrıştırma, `f64` ve `f32` tiplerinin matematik fonksiyonları, her seçeneğiyle `format!`, `println!` (sunucunun log'una), `Instant` ve `SystemTime`, static'ler, atomic'ler, tek bir thread üzerinde `Mutex` ve `OnceLock` |
| Unsafe kod | ham işaretçiler, `transmute`, union'lar, `Box::into_raw`. Tanımsız davranış algılanmaz |
| Birden çok dosya | sayfanın yanında `mod name;`, iç içe modül klasörleri (`outer/inner.rs` ile birlikte `outer.rs` ya da `tree/mod.rs`), `include_str!` |
| Giriş noktası | tamsayı tiplerinde, `bool` veya `&str` tipinde parametreler alan ve bir tamsayı, `String` veya `&'static str` döndüren `pub fn run` |
| Sonuçlar | bir tamsayı düz metin olarak, metin HTML olarak |

Sonuçlar, metin ve panic mesajları, testlerde native olarak derlenmiş aynı dosyalarla karşılaştırılır.
Bu tablonun her satırı böyle bir testle kapsanır.

Bir programın ulaştığı ve Rusterpret'ın çalıştıramadığı şey, yanlış çalıştırılmak yerine **açıkça
bildirilir**. Yanıt HTTP 501 olur ve o şeyi adıyla belirtir:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::linux_like::open64`, which is not supported yet
```

Henüz desteklenmeyenler: dosyalar, dizinler, ortam, süreçler ve soketler, thread'ler, `async`
closure'lar, standart kütüphane dışındaki crate'ler, yabancı fonksiyonlar, satır içi assembly, SIMD,
`f16`, `f128` ve fast-math intrinsic'leri.

## Nasıl çalışır

1. Rusterpret istenen sayfanın dosyasını okur ve içeriğinin anlık görüntüsünü saklar.
2. Rust derleyicisinin ön ucu, Rusterpret'ın başlatıp açık tuttuğu ayrı bir analiz sürecinde çalışır:
   ayrıştırma, tip denetimi, borrow denetimi. Rusterpret derleyiciyi bir kütüphane olarak bağlar
   (`rustc_driver`). Nesne kodu üretilmez.
3. Analiz süreci, `run` fonksiyonundan başlayarak sayfanın ulaşabildiği her fonksiyonun MIR'ini,
   generic argümanları yerine konmuş hâliyle derleyiciden ister. Buna, Rusterpret'ın ilk
   başlatılışında MIR'leriyle birlikte hazırladığı standart kütüphanenin fonksiyonları da dâhildir.
4. MIR, Rusterpret'a ait talimatlara çevrilir. Bunlar baytlar üzerinde çalışır: boyutlar, alan
   ofsetleri ve enum'ların yerleşimi derleyicinin kendisinden gelir. Analiz süreci, standart
   kütüphanenin çevrilmiş fonksiyonlarını aynı sayfanın bir sonraki hazırlaması için saklar,
   talimatları ve sabitleri de sunucuya geri gönderir.
5. Rusterpret'ın kendi yorumlayıcısı bunları sunucunun içinde, istek başına sabitler, bir yığın ve bir
   heap içeren tek bir bellek bloğunda yürütür.
6. Sonuç HTTP yanıtı olarak gönderilir: bir tamsayı düz metin olarak, metin HTML olarak.

Sunucu, kullanıcı kodu için asla `cargo run` çalıştırmaz, asla üretilmiş bir native program başlatmaz
ve asla Miri kullanmaz. Standart kütüphane de kullanıcı kodu gibi yorumlanır. Yorumlayıcının kendisinin
sağladıkları (bellek ayırma, bir panic'in mesajı ve ardından gelen geri sarma, intrinsic'ler, matematik
fonksiyonları, rastgele baytlar, standart çıktı, saat) değişiklik günlüğünde listelenmiştir.

### Canlı yenileme

Rusterpret her istekte sayfanın dosyasını okur ve içeriğini o dosya için en son hazırladığı içerikle
karşılaştırır. Yalnızca yeni içerik yeniden hazırlanır. Hazırlanmış talimatlar sonraki her istekte
yeniden kullanılır. Bozuk ya da desteklenmeyen bir dosya da aynı şekilde hatırlanır, böylece her
istekte yeniden analiz edilmez.

Her sayfa kendi başına hazırlanır. Bir sayfa analiz edilirken hazırlanmış sayfalar yanıt vermeye devam
eder, aynı yeni içerik için gelen istekler de tek bir ortak hazırlamayı bekler.

Bir sayfa, hangi dosyalardan oluşturulduğunu bilir: modülleri, dâhil ettiği dosyalar ve derleyicinin
arayıp bulamadığı modül dosyaları. Bunlardan biri değiştiğinde ya da ortaya çıktığında sayfa yeniden
hazırlanır, onu kullanan diğer her sayfa da öyle.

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
| Adres için sayfa veya dosya yok, bir `.rs` kaynağı, adı nokta ile başlayan bir dosya ya da klasör | 404 | hangi dosyaların arandığı |
| `GET` dışında bir metot | 405 | `Allow: GET` |
| İstek başlık bölümü başlamış ama 5 saniye sonra tamamlanmamış | 408 | kısa bir bildirim |
| İstek başlık bölümü 8 KiB'tan büyük | 431 | kısa bir bildirim |
| Dosya derlenmiyor | 500 | derleyicinin tanılama mesajı, değiştirilmeden |
| Hiçbir şeyin yakalamadığı bir panic (taşma, indeks, `unwrap`, `panic!`) ya da ulaşılan bir sınır | 500 | fonksiyon, konum ve native Rust'ın yazdıracağı mesaj |
| Program, Rusterpret'ın henüz çalıştıramadığı bir şeye ulaştı | 501 | neye ulaşıldığı |
| Dosya okunamıyor | 500 | nedeni |
| Desteklenen bölümün dışında kalan geçerli Rust | 501 | konum ve yapı |
| Analiz süreci başarısız oldu (derleyici panic'i, abort, sürecin öldürülmesi) | 503 | ne olduğu. Sonraki istek yeni bir analiz süreci başlatır |
| Analiz, sınırından uzun sürdü | 503 | sınır ve nasıl değiştirileceği. Sonraki istek yeni bir analiz süreci başlatır |

Hiçbir şey göndermeyen bir bağlantı yanıt verilmeden kapatılır. Tarayıcılar bu tür bağlantıları
önceden açar.

Düzeltmeden sonra aynı adres, yeniden başlatmaya gerek kalmadan tekrar çalışır. Analiz sürecinin
başarısız olması sunucuyu asla sonlandırmaz: hazırlanmış sayfalar yanıt vermeye devam eder ve
başarısız olan içerik sonraki istekle yeniden analiz edilir.

Bir analiz 30 saniye sürebilir. Analiz süreci o zamana kadar yanıt vermediyse Rusterpret onu durdurur.
Bekleyen istek ve onunla birlikte bekleyen her istek aynı 503 yanıtını alır, diğer sayfalar yanıt
vermeye devam eder ve sonraki istek yeni bir analiz başlatır. `--analysis-limit` başka bir sınır
belirler. 30 saniyenin dayandığı ölçümler [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

### Çalışma zamanı hataları ve sınırlar

Aritmetik, Rust'ın debug derlemesindekiyle birebir aynı şekilde denetlenir, çünkü denetimler aynı
koddur. Hiçbir şeyin yakalamadığı bir panic, yolu üzerindeki yıkıcılar çalıştıktan sonra, sunucuyu
değil, isteği sonlandırır:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Her istek en fazla 100,000,000 adım yürütebilir, en fazla 1,000 çağrıyı iç içe yapabilir, 4 MiB'lık
bir yığın ve 64 MiB'lık bir heap kullanabilir. Kontrolden çıkan bir program açık bir mesajla durdurulur
ve sunucu erişilebilir kalır. Linux test makinesinde adım sınırına yaklaşık 0.5 saniye sonra ulaşılır.

Bu bütçe çalışan sayfaya aittir ve adımlarla sayılır. Bir analizin sınırı ise sayfanın hazırlanmasına
aittir ve zamanla ölçülür.

## Komut satırı

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>]
```

Klasör veya dosya verilmezse geçerli klasör sunulur.

Sunucu yalnızca `127.0.0.1` üzerinde dinler. Varsayılan port `8787`. `--port 0` ile sistem boş bir
port seçer ve Rusterpret bunu yazdırır.

`--analysis-limit`, tek bir analizin sürebileceği süredir; 1 ile 3600 arasında tam saniye olarak
verilir. Varsayılan değer 30'dur.

## Ayrıntılı gereksinimler

Rusterpret derleyicinin iç yapısını kullanır, bu yüzden üç ek bileşen içeren, tam olarak belirli tek
bir nightly toolchain'e ihtiyaç duyar. Kurulum betiği bunu halleder. Ayrıntılar:

| Gereksinim | Değer |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Bileşenler | `rustc-dev` (kütüphane olarak derleyici), `llvm-tools` (o olmadan bağlama `ld: library 'LLVM' not found` hatasıyla başarısız olur), `rust-src` (standart kütüphanenin kaynakları, ilk başlatmada hazırlanır) |
| Disk alanı | toolchain için macOS'te 1.0 GB, Linux'ta 1.5 GB, hazırlanmış standart kütüphane için de 100 MB |
| Önbellek klasörü | Linux'ta `~/.cache/rusterpret`, macOS'te `~/Library/Caches/rusterpret` ya da `RUSTERPRET_CACHE` içinde belirtilen klasör |
| Bağlayıcı | sistemin bağlayıcısı: macOS'te Xcode Command Line Tools içinden (`xcode-select --install`), Linux'ta bir C derleyicisi olan `cc` (Debian ve Ubuntu'da `build-essential` paketinden) |
| Test edilen platform | 0.0.2 ila 0.1.1: x86_64 üzerinde Ubuntu 26.04 (`x86_64-unknown-linux-gnu`). 0.0.1: Apple Silicon üzerinde macOS 27 (`aarch64-apple-darwin`) |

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

Bu tablodaki her komut, yayımlanmasından önce 0.1.1'in son kodu üzerinde Linux test makinesinde
çalıştırıldı. O makine 8787 portunu başka işler için boş tutar, bu yüzden her `serve` orada `--port` ve
başka bir portla çalıştı ve her `curl` o porta istek gönderdi:

| Komut | Sonuç |
| --- | --- |
| çalışma kopyasında `rustup toolchain install` | `nightly-2026-11-14` toolchain'ini `rust-toolchain.toml` dosyasındaki bileşenlerle kurar |
| `cargo build --release` | temiz bir target dizininden 3.9 s, 934,160 baytlık çalıştırılabilir dosya |
| `cargo run --release -- serve ./examples/calculator.rs` | `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `./target/release/rusterpret serve ./examples/calculator.rs` | aynısı, cargo olmadan |
| `cargo install --path . --root <directory>`, ardından `rusterpret serve ./examples/calculator.rs` | kurulan komut `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `cargo package`, ardından çalışma kopyasının dışında `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | crate, yayımlandığı hâliyle kurulur ve hizmet verir |
| aynı kurulum, stable toolchain ile | yukarıda anlatıldığı gibi başarısız olur |
| kurulan komutun boş bir önbellek klasörüyle ilk başlatılışı | standart kütüphaneyi 14.15 ila 14.71 s içinde, 100 MB yer tutacak şekilde hazırlar, sonra hizmet verir |
| `rusterpret serve hello.rs`, ardından `curl http://127.0.0.1:8787/` | `42`, `6 * 7` ifadesi `6 * 8` yapıldıktan sonra `48` |
| `examples/calculator.rs` ile `curl http://127.0.0.1:8787/` | `16`, `let x = 8;` satırı `let x = 9;` yapıldıktan sonra `18` |
| `run(x: i32)` ile `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, `x` olmadan ve `?x=2000000000` ile | `14`, `0`, 400 durum koduyla eksik parametreyle ilgili cümle ve 500 durum koduyla taşma mesajı |
| üç parametre alan sayfayla `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` | `HOHOHO` |
| `rusterpret serve ./examples/site`, ardından `/`, `/about`, `/double?x=21` ve `/index.rs` üzerinde `curl` | `21 doubled is 42.` içeren başlangıç sayfası, HTML olarak statik sayfa, `42` ve kaynak için 404 durum kodu |
| `index.rs` içinde `let x = 21;` satırı `let x = 50;` yapıldı | sonraki istekte `50 doubled is 100.` |
| `rusterpret serve ./examples/vorgaenge`, ardından `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 ve A-103, `records.rs` içinde A-103'ün durumu değiştirildikten sonra yalnızca A-101 |
| bir dosya okuyan bir sayfa, ortamı okuyan bir sayfa ve bir thread başlatan bir sayfa | ulaşılan fonksiyonun adıyla birlikte 501 durum kodu |
| adresi tarayıcıda açmak, dosyayı düzenlemek, sayfayı yenilemek | 0.0.1'den beri tekrarlanmadı, çünkü test makinesinin tarayıcısının yerel adresleri açmasına izin verilmiyor. En son 0.0.1 ile bir Mac'te çalıştırıldı |
| `cargo test` | 46 test geçti |
| `uv run --no-project measure.py <results> <program of 0.1.0> <port> benchmarks pause starts written endurance`; bu, `cargo test --release --test acceptance benchmark -- --ignored --nocapture` komutunu dokuz kez, `endurance` ölçümünü üç kez çalıştırır | `BENCHMARKS.md` dosyasındaki ölçümler |
| `uv run --no-project testctl.py full` | biçimlendirme, lint, fuzz paketi, testler, derin rastgele çalıştırma, üç dakikalık fuzzing ve paketleme geçti |

Tek satırlık kurulum betiği ve crates.io'dan kurulum, ancak bir sürüm herkese açık olduğunda
çalıştırılabilir. Bu kontrol her sürüm yayınının son adımıdır ve sonucu değişiklik günlüğüne
kaydedilir. Rust olmayan bir makine için olan yol, test makinesinde hiçbir şey değişmesin diye boş bir
ev diziniyle çalıştırılır.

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

## 0.1.1 sürümünün bilinen sınırları

- Sayfa başına tek bir giriş noktası. Bir sayfa yalnızca `run` fonksiyonunun döndürdüğü değerle yanıt
  verir: kendi durum kodları, başlıkları veya çerezleri yok, form da yok, çünkü yalnızca `GET` kabul
  edilir.
- Bir panic'in backtrace'i yok. Varsayılan panic hook'unun metni, backtrace'lerle ilgili iki notu
  olmadan sunucunun log'una gider.
- Dosyalar, ortam, thread'ler, başka crate'ler ve yabancı fonksiyonlar henüz desteklenmiyor.
- Bir `static`, her istekte başlangıç değeriyle başlar. Bir sayfanın sakladığı hiçbir şey isteğin
  ötesinde yaşamaz.
- `unsafe` koddaki tanımsız davranış algılanmaz.
- Bir klasördeki her `.rs` dosyası bir sayfadır, modül dosyası da. Doğrudan istendiğinde bir modül,
  giriş noktasının eksik olduğu yanıtını verir.
- Bir dosya, bir istek geldiğinde kontrol edilir. Arka planda çalışan bir izleyici yok.
- Sınırında durdurulan bir analiz açıklanmaz. Yanıt, derleyicinin o sırada ne yaptığını söylemez.
- Her sayfanın yalnızca en yeni içeriği saklanır. Daha önceki bir içeriğe dönülürse o içerik yeniden
  hazırlanır.
- Bağlantı başına bir thread, keep-alive yok. Bu, tek bir makine için bir geliştirme sunucusudur.
- `Instant`, sistem saatinden yanıtlanır. Makinenin saati geri alındığında o da geri gider.
- Düzenlemeden sonraki ilk istek, Linux test makinesinde sayfaya göre 10 ila 41 ms sürer. Sunucunun
  başladığı anda gelen bir istek yaklaşık 34 ms, 0.2 saniye sonra gelen bir istek ise 26 ms sürer.
  Sayılar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.
- Kurulum için Rust'ın toolchain yöneticisi, sabitlenmiş toolchain için 1.0 ila 1.5 GB ve ilk
  başlatmada 15 saniye gerekir.
- Her sürüm kendi standart kütüphanesini hazırlar. Bir güncellemeden sonra eski sürümün klasörü, sen
  silene kadar önbellek klasöründe kalır.
- Sunucu, hazırlanmış her sayfa için yaklaşık 3 MiB bellek tutar. En fazla dört tane olan analiz
  süreçlerinin her biri, ilk hazırlamasından önce 30 MiB, sonrasında 98 ila 154 MiB yer kaplar.

## Lisans

Rusterpret, aşağıdaki lisanslardan biri kapsamında lisanslanmıştır:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

Hangisini seçeceğin sana bağlıdır.

Aksini açıkça belirtmediğin sürece, Apache-2.0 lisansında tanımlandığı şekliyle, Rusterpret'a dâhil
edilmek üzere bilerek gönderdiğin her katkı, hiçbir ek koşul veya şart olmaksızın yukarıdaki gibi çift
lisanslı olur.
