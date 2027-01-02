<p align="center">
  <img src="../logo.png" alt="Rusterpret" width="200" height="200">
</p>

# Rusterpret

[English](../../README.md) · [Deutsch](../de/README.md) · [Español](../es/README.md) · [Français](../fr/README.md) · **Türkçe** · [العربية](../ar/README.md)

<p align="center">
  <img src="../demo.gif" alt="Rusterpret playground: derleyici önizlemede bir tür hatası bildirir, 2. satır düzeltilir ve sayfa Total: 42 gösterir" width="900">
</p>

## Codex veya Claude Code ile kullanmak

Bir asistan Rusterpret ile bir Rust sayfası yazabilir, derleyicinin onun hakkında söylediğini
okuyabilir, sayfayı düzeltip çalıştırabilir; sen de sonucu tarayıcında izlersin. Önce
[Rusterpret'i kur](#kurulum). Sonra boş bir klasörde bir terminal aç ve iki istemciden birini,
Rusterpret bu klasör için MCP sunucusu olacak şekilde başlat:

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
```

```console
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

İki komut da sunucuyu istemciye yalnızca bu oturum için verir; `codex mcp add` ve
`claude mcp add` onu istemcinin yapılandırmasına yazardı. Sunucu oturum sürdükçe yaşar ve klasörü
tarayıcına da sunar; bunu `127.0.0.1` üzerinde sistemin seçtiği boş bir portta yapar. Asistan
adresi Rusterpret'ten alır ve sana söyler. Ona şu prompt'u ver:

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

Bu, 2026-12-04 tarihinde Apple M5 Max ve macOS 27.0.1 olan bir MacBook'ta, bu sürümün koduyla,
Codex CLI 0.174.0 ve Claude Code 2.1.336'nın etkileşimli arayüzünde çalıştı. Her istemci
`index.rs` dosyasını yazdı, `index.rs:2:22` konumunda `error[E0308]: mismatched types` ile 500
durumunu aldı, 2. satırı değiştirdi, 200 durumunu aldı ve adresi söyledi. Oradaki bir tarayıcı önce
tanılama mesajını, sonra "Total: 42" metnini gösterdi. Çalıştırmanın kaydedicisi portu 29480
olarak ayarladı, çünkü makine bu çalıştırmaya yalnızca sabit bir port aralığı tanıyordu.

Codex, dosyaları değiştiren ya da bir sayfa çalıştıran bir aracın her çağrısından önce sordu; burada
`write` ve `get` ("Allow the rusterpret MCP server to run tool "write"?"), yalnızca okuyan
`about` öncesinde ise sormadı. Sunucu başlarken klasörü kendi kabuğuyla sormadan taradı. Claude
Code, senin ayarladığın izin moduna göre sorar: varsayılan modunda Rusterpret'in bir aracının her
çağrısından önce, `about` dâhil, "Do you want to proceed?" diye sordu; otomatik modunda ise hiçbir
şey sormadı.

İlk başlatma standart kütüphaneyi bir kez hazırlar. Boş bir önbellek klasörüyle araçlar o MacBook'ta
istemcinin başlamasından 14.9 s sonra Codex'e, 12.1 s sonra Claude Code'a ulaştı ve iki istemci de
onları bekledi. Codex 0.174.0 beklerken sunucuyu ikinci kez başlattı ve ikinci süreç, birincinin
hazırladığı kütüphaneyi hazır buldu. Linux'ta hazırlık yaklaşık 15 s sürer ve orada henüz hiçbir
istemci çalışmadı. İstemcilerin nasıl çalıştırıldığı
[`research/2026-12-04-clients/`](../../research/2026-12-04-clients/mac-acceptance.txt)
içinde yer alır.

**Kaydet. Yenile. Gör.** Dosyayı kaydettiğin anda tarayıcıda yanıt veren düz Rust.

Rusterpret, kendi HTTP sunucusu olan bir Rust yorumlayıcısıdır. Sıradan bir `.rs` dosyası yazarsın,
kaydedersin ve bir adres açarsın. Rusterpret dosyanın ayrıştırılmasını, tip denetimini ve borrow
denetimini gerçek Rust derleyicisinin ön ucuna bırakır, sonra sonucu kendisi çalıştırır ve yanıtı
geri gönderir. Dosyayı değiştirirsin, sayfayı yenilersin ve yanıtı yeni kod verir. Sunucu süreci hiç
yeniden başlamaz ve arada hiçbir şey derlenmez. Bu tür dosyalardan oluşan bir klasör bir web
sitesidir: sıradan dosyaların yanında, HTML ile yanıt veren ve Rust ile yazılmış sayfalar.

Elle yaptığını bir program da yapabilir: Rusterpret'ın asistanlar için bir MCP sunucusu, betikler için
de bir HTTP API'si vardır, bkz. [MCP ve API](#mcp-ve-api). `rusterpret playground` ise tarayıcıda bir
düzenleyiciyi ve bir sayfanın önizlemesini yan yana koyar, bkz.
[Tarayıcıda bir playground](#tarayıcıda-bir-playground).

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

`rusterpret` ilk kez başlatıldığında standart kütüphaneyi yorumlama için hazırlar. Bu yaklaşık 15
saniye sürer, bir kereliğine yapılır ve ağ bağlantısı gerektirmez. 0.1.29'dan beri her biri yaklaşık
101 MB olan iki hazırlanmış kütüphane vardır: biri arayüz olmadan `rusterpret serve` için, diğeri
ise dosyaları toolchain'i `<toolchain>` yer tutucusuyla adlandıran ve programlar için arayüze
(`--api`, `rusterpret mcp`, playground) ayrılan kütüphane. İki yolu da kullanan bir makine ikisini
de tutar ve ikinci yoldaki ilk başlatma ikincisini hazırlar, yine yaklaşık 15 saniye. Bu 15 saniye
ölçümlerin yapıldığı Linux makinesine aittir; Apple Silicon'lu bir Mac'te 0.1.42 ile art arda üç ilk
başlatma 7.4, 8.1 ve 8.5 saniye sürdü.

Mac'te betik önce, her Rust programının bağlama (linking) için ihtiyaç duyduğu Xcode Command Line
Tools'un kurulu olup olmadığını denetler. Eksikse hiçbir şey indirmeden durur ve onları kuran komutu
söyler. Linux'ta ise aynı şekilde bir C derleyicisinin (`cc`) olup olmadığını denetler, çünkü Rust onu
bağlayıcı olarak kullanır. Betik Rust'ı kurmak zorunda kaldıysa, `rusterpret` komutunun bulunması için
ardından yeni bir terminal aç.

Kendin yazmayı tercih edersen, Rust kurulduktan sonra betiğin çalıştırdığı iki komut şunlar:

```console
$ rustup toolchain install nightly-2026-11-14 --profile minimal --component rustc-dev --component llvm-tools --component rust-src
$ rustup run nightly-2026-11-14 cargo install rusterpret@0.1.49
```

`rusterpret --version` veya `-V` kurulu sürümü yazdırır, örneğin `rusterpret 0.1.49`; 0.1.17'ye
kadar bunun yerine kullanım yardımını yazdırıyordu.

Rusterpret 0.1.49, x86_64 üzerinde Linux'ta test edilmiştir. Testleri ayrıca Apple Silicon
üzerindeki macOS'in standart kütüphanesiyle, Linux'ta yorumlanarak çalışır. "Rusterpret Debugger"
ajanı, Apple M5 Max'li ve macOS 27.0.1 yüklü bir MacBook'ta 0.1.7'yi bu README'nin `v0.1.7`
etiketinden alınan kurulum betiğiyle kurdu, ilk sayfayı ve değişikliğini sundu ve testleri
çalıştırdı: bunların ikisi başarısız oldu. 0.1.8 ikisi için de sunucuyu ve testi değiştirir; aynı
MacBook'ta yayımlanan 0.1.8 aynı kurulum betiğiyle kuruldu, ilk sayfayı ve değişikliğini sundu ve 80
testin hepsini geçti. 0.1.9'un kodu ve testleri, 0.1.9 yayımlandıktan sonra aynı MacBook'ta 84
testin hepsini geçti; yayımlanan 0.1.10 da orada kurulumunu, ilk sayfasını ve değişikliğini, 88
testin hepsini ve saklama örneğini geçti. Yayımlanan 0.1.11 orada kurulumunu, ilk sayfasını ve
değişikliğini, 90 testinden 86'sını ve saklama örneğini geçti; ajan, bir çağrı çalışırken bir
klasörü değiştiren dört testi dışarıda bıraktı, bu yüzden bu testler bir Mac'te çalışmadı. 0.1.12
yayımlanmadan önce kodu, `714fb6c` aday sürümü olarak orada 93 testinden 86 tanesini geçti; bir
çağrı ya da bir okuma çalışırken bir klasörü değiştiren yedi test aynı şekilde dışarıda bırakıldı.
0.1.13 yayımlanmadan önce kodu, `aa1e014` aday sürümü olarak orada 106 testinden 94 tanesini geçti;
ajan aynı yedi testi ve sunulan klasörün dışından ya da başka bir ziyaretçinin oturumundan okumaya
çalışan üç testi dışarıda bıraktı, bir sanal makinenin arkasındaki oturumun iki testi ise yalnızca
Linux'ta çalışır. Playground'un sayfası orada Chromium 158'de denetlendi. 0.1.14 yayımlanmadan önce
asistanlar için bölüm, 0.1.13'ün playground'uyla birleştirilmeden önce, `45d925e` aday sürümü olarak
orada çalıştırmalarını ve 98 testinden 87 tanesini geçti; ajan aynı yedi testi, bir sayfanın sunulan
klasörün sınırını aşmaya çalıştığı iki testi ve o makinenin izin vermediği, sunucuyu sistemin
seçtiği bir portta başlatan iki testi dışarıda bıraktı. 0.1.14'ün birleştirilmiş kodu ile 0.1.15 ve
0.1.16'nın kodu yayımlanmalarından önce yalnızca Linux'ta çalıştı, çünkü denetim makinesi
kullanılamıyordu. Yayımlandıktan sonra 0.1.17 aynı MacBook'ta crates.io'dan `--locked` ile kuruldu,
ilk değişikliği `cargo run` gibi önce 1, sonra 3 verdi ve 226 testinden 217'si orada geçti: dördü
Linux'un yerel tarafını beklediği için başarısız oldu, 0.1.18 bunu platforma göre ele alıyor, 5'i
yok sayıldı. Yayımlanmasından sonra 0.1.18, arm64 üzerinde macOS 27.3 çalışan bir Mac'e
crates.io'dan `--locked` ile kuruldu: testlerinden 225'i orada geçti, 3'ü Linux'un yerel tarafını
beklediği için başarısız oldu ve Mac hedef olarak adlandırıldığında geçiyor, 5'i yok sayıldı ve 7'si
dışarıda bırakıldı. Yayımlanmasından sonra 0.1.19, arm64 üzerinde macOS 27.3 çalışan bir Mac'e
crates.io'dan `--locked` ile kuruldu: ilk değişikliğini aynı süreç sundu, eksik bir lockfile `cargo
run --offline` komutunun yazdığıyla baytı baytına aynı yazıldı ve önbellek klasörünün üstündeki bir
workspace üç biçimde aynı standart kütüphaneyi bıraktı. Orada hedef adlandırılmadan çalıştırılan 259
testinden 223'ü geçti, 3'ü Linux'un yerel tarafını aldığı için başarısız oldu ve Mac hedef olarak
adlandırıldığında geçiyor, 4'ü yok sayıldı ve 29'u dışarıda bırakıldı: adlandırılmış bir boruya ya
da yönlendirilmiş bir cargo kaynağına gerek duyanlar, bir çağrı sürerken bir klasörü değiştirenler
ve sunucunun belleğini `/proc` içinden okuyan test. Yayımlanmasından sonra 0.1.20, arm64 üzerinde
macOS 27.3 çalışan bir Mac'e crates.io'dan `--locked` ile kuruldu: ilk değişikliğini aynı süreç
sundu ve arayüz olmadan bir bayrak, bir lint düzeyi ve bir sayfadaki ve bir kütüphanedeki
`env!("CARGO_PKG_NAME")`, `cargo run` orada nasıl yanıt verdiyse öyle yanıt verdi. Orada hedef
adlandırılmadan çalıştırılan 270 testinden 231'i geçti, hiçbiri başarısız olmadı, 3'ü yok sayıldı ve
36'sı denetim makinesinin kuralları gereği dışarıda bırakıldı; hiçbiri macOS'in bir özelliği
yüzünden değil. Yayımlanmasından önce 0.1.21'in `0b3970f` commit'indeki kodu aynı Mac'te çalıştı:
Windows için adlandırılmış bir kütüphanesi olan bir proje ile Linux için adlandırılmış bir
kütüphanesi olan bir proje, her biri eksik, eski ve güncel bir lockfile ile, `cargo run` gibi yanıt
verdi ve lockfile bayt bayt cargo'nunkiyle aynıydı. O commit'in orada hedef adlandırılmadan
çalıştırılan 312 testinden 259'u geçti, hiçbiri başarısız olmadı, 3'ü yok sayıldı ve 50'si denetim
makinesinin kuralları gereği dışarıda bırakıldı. Yayımlandıktan sonra crates.io'dan kurulan 0.1.21
de orada çalıştı: bir sayfa tek bir sunucu süreci altında değişti ve önce de sonra da 200 yanıtını
verdi, etiketin 315 testinden 262'si geçti, hiçbiri başarısız olmadı, 3'ü yok sayıldı ve 50'si
dışarıda bırakıldı, yalnızca Windows için adlandırılmış bir kütüphane de `cargo run` gibi, onun
lockfile'ıyla bayt bayt aynı olarak yanıt verdi. Yayımlandıktan sonra crates.io'dan `--locked` ile
kurulan 0.1.22 de orada çalıştı: bir sayfa tek bir sunucu süreci altında değişti ve önce de sonra da
200 yanıtını verdi, etiketin 362 testinden 299'u geçti, hiçbiri başarısız olmadı, 13'ü yok sayıldı
ve 50'si denetim makinesinin kuralları gereği dışarıda bırakıldı, `members = ["crates/*"]` içeren
bir workspace de arayüz olmadan `cargo run` gibi yanıt verdi. Yayımlanmadan önce 0.1.23'ün kodu
orada iki kez çalıştı: bir taşma ve standart kütüphanenin içindeki bir panik, HTTP API ve MCP
üzerinden yerel Rust'ın mesajını ve yerini verdi ve bir sunucunun bıraktığı süreçler `/proc` olmadan
bulundu. Elle tutulan bir liste olmadan `cargo test` orada 0.1.23 için çalışmadı: denetleyen ajan
makinesinin kuralları gereği testleri dışarıda bırakır, ilk çalıştırmada 368'in 52'sini, ve 8 tanesi
daha `mkfifo` komutunu kapattığı için çalışmadı. Yayımlandıktan sonra, crates.io'dan `--locked` ile
kurulduğu haliyle 0.1.23 de orada çalıştı: bir sayfa tek bir sunucu süreci altında değişti ve önce
de sonra da 200 yanıtını verdi; `panic_any` ile fırlatılan bir değer, `pow` taşması ve yakalanmış
bir panikten sonraki bir abort MCP üzerinden yerel Rust'ın türünü, mesajını ve yerini verdi, abort
ise yerel Rust'ın yazdırmadığı çağrı yeriyle. Etiketin 372 testinden, orada hedef adlandırılmadan
çalıştırıldığında, 290'ı tam olarak geçti, 2'si `/proc` dosyasını ya da bellek tepe değerini okuyan
bölüm olmadan geçti, 8'i `mkfifo` değiştirildiği için çalışmadan ok bildirdi, hiçbiri başarısız
olmadı, 25'i yok sayıldı ve 47'si denetim makinesinin kuralları gereği dışarıda bırakıldı.
Yayımlanmadan önce 0.1.24'ün kodu orada çalıştı: arayüzün arkasında bir crate, ortamı boşaltılmış
bir derleyici tarafından derlendi ve yerel olarak olduğu gibi yanıt verdi; bir crate'in içindeki
bir panik de yanıtta, veride ve günlükte `<cargo-home>/vendor/…` adını verdi, cargo home iki
biçimde yazılmışken. 381 testinden 290'ı tam olarak geçti, 1'i bellek tepe değeri olmadan geçti,
8'i `mkfifo` değiştirildiği için çalışmadan ok bildirdi, hiçbiri başarısız olmadı, 25'i yok sayıldı
ve 57'si denetim makinesinin kuralları gereği dışarıda bırakıldı; bunların arasında yerlerin on yeni
testinden sekizi var. Yayımlandıktan sonra, crates.io'dan `--locked` ile kurulduğu haliyle 0.1.24
de orada çalıştı: arayüzün arkasında yerel bir crate boş bir önbellekten `42`, bir değişiklikten
sonra `43` yanıtını verdi, yerel olarak olduğu gibi; içindeki bir panik de her yanıtta ve günlükte
`<cargo-home>` adını verdi. Yayımlanmadan önce 0.1.25'in kodu orada çalıştı: sayfalar, modüller ve
yerel bir kütüphane arayüzle de arayüz olmadan da cargo gibi yanıt verdi, kullanılan ve
bildirilmeyen bir modül de arayüzün arkasında hiçbir ipucu almadı. Sunulan klasörün dışındaki bir
dosya, farklı durumlarıyla, orada denenmedi. Yayımlandıktan sonra, crates.io'dan `--locked` ile
kurulduğu haliyle 0.1.25 de orada çalıştı: bir sayfanın, bir modülün ve yerel bir kütüphanenin
`cargo run` ile 16 karşılaştırması, arayüzle de arayüz olmadan da örtüştü. Yayımlandıktan sonra,
crates.io'dan kurulduğu haliyle 0.1.26 da orada çalıştı: manifestinin yoluyla bir dosyayı içine alan
bir klasör kaynağı crate'i arayüzün arkasında cargo gibi yanıt verdi, mutlak bir yolla adlandırılan
bir modül de orada reddedildi. Bir crate'in ya da bir sayfanın klasörünün dışında okudukları bir
Mac'te denenmedi. Yayımlanmasından önce 0.1.27'nin kodu orada çalıştı: sayfaların, modüllerin, yerel bir
kütüphanenin ve bir crate'in 40 yanıtı, arayüzle ve arayüz olmadan cargo ile uyuştu ve testler
hiçbir hata olmadan geçti. Yayımlandıktan sonra crates.io'dan `--locked` ile kurulan 0.1.27 de
orada çalıştı: 36 yanıt arayüzle ve arayüz olmadan cargo ile uyuştu ve etiketin testleri hiçbir
hata olmadan geçti. Yayımlanmasından önce 0.1.28'in kodu orada çalıştı: yeniden derlenen bir crate
arayüzle ve arayüz olmadan cargo gibi yanıt verdi ve bir modülün yerindeki bir soket 501 ile
reddedildi. Yayımlandıktan sonra crates.io'dan `--locked` ile kurulan 0.1.28 de orada çalıştı: bir
sayfa, değişikliği ve yerel bir crate'in değişikliği arayüzle ve arayüz olmadan cargo gibi yanıt
verdi ve etiketin testleri hiçbir hata olmadan geçti, ilk kez elle tutulan bir dışarıda bırakılan
testler listesi olmadan. Yayımlanmadan önce 0.1.29'un kodu orada çalıştı: arayüz olmadan on yanıt,
kurulu haliyle 0.1.28'inkilerle aynı baytlardı, arayüzün arkasında kütüphane `/private/tmp`
karşısında `/tmp` üzerinden ve toolchain'in ikinci bir adı üzerinden de `<toolchain>` olarak
adlandırıldı ve testler hiçbiri başarısız olmadan ve hiçbiri elle dışarıda bırakılmadan geçti.
Yayımlandıktan sonra crates.io'dan `--locked` ile kurulan 0.1.29 da orada çalıştı: aynı süreçte bir
sayfa ve değişikliği, arayüzle bir başlatmadan sonra birincinin yanında ikinci hazırlanmış kütüphane
ve etiketin testleri, hiçbiri başarısız olmadan ve hiçbiri elle dışarıda bırakılmadan.
0.1.30 ile 0.1.35 arası sürümler yayımlanmadan önce orada çalıştı, crates.io'dan `--locked` ile
kurulmuş hâlleriyle de yayımlandıktan sonra; her etiketin testleri hiçbiri başarısız olmadan ve
hiçbiri elle dışarıda bırakılmadan geçti. 0.1.33 için paketinin bir hedefi olan bir sayfa, arayüzle
ve arayüz olmadan dört durumda, `cargo run` komutunun o hedefe verdiği adla yanıt verdi; tek bir
dosya ise `rusterpret_source` olarak kaldı.
0.0.1, Apple Silicon üzerinde macOS'te test edilmişti. Windows henüz desteklenmiyor.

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
rusterpret 0.1.49 serving hello.rs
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

Parametreler adlarıyla bulunur. `run`, 128 bite kadar herhangi bir tamsayı tipinde, `bool` tipinde,
`&str` tipinde ve değer eksik olduğunda `None` olan `Option<&str>` tipinde birden çok parametre
alabilir:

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
- Uzantısı olmayan bir dosya, aynı adlı bir programın adresini almaz: `about.rs` ve `about` adlı bir
  dosya ikisi de varsa `/about` adresinde program yanıt verir; yanıt ve günlük de `about` dosyasını
  aynı şekilde belirtir. O dosyanın başka bir adresi yoktur, bu yüzden program oradayken bir tarayıcı
  onu almaz. Programlar için arayüz onu yine okur.
- Her sayfa kendi başına hazırlanır ve önbelleğe alınır. `?x=`, `run` fonksiyonu `x` alan her sayfada
  çalışır.
- `.rs` dosyaları asla dosya olarak teslim edilmez, `/index.rs` olarak bile. Adı nokta ile başlayan
  dosyalar ve klasörler teslim edilmez; sembolik bir bağlantının klasörün dışında gösterdiği hiçbir
  şey de teslim edilmez.
- Bir adres bir dosyayı yalnızca adının klasördeki yazılışıyla bulur: `/About`, `about.rs` dosyasını
  bulmaz. Bu, bir Mac'inki gibi büyük harfi küçük harften ayırt etmeyen bir dosya sistemi için
  yapılmıştır; Linux'ta, ayrıca 0.1.8 ve 0.1.9 ile bir Mac'te denetlendi.
- İçerik tipi uzantıya göre belirlenir: HTML, CSS, JavaScript, JSON, web manifest, SVG, PNG, JPEG,
  GIF, WebP, AVIF, ICO, WebAssembly, WOFF, PDF, MP4, WebM, MP3, aksi hâlde `application/octet-stream`.
  Dosyalar belleğe yüklenmez, akış olarak gönderilir.
- HTML, `Content-Security-Policy: default-src 'self'; frame-ancestors 'none'` ile gönderilir: bir
  sayfa stilleri, betikleri ve görselleri aynı sunucudan yükleyebilir, başka hiçbir yerden yükleyemez.
  Diğer tüm yanıtlar `default-src 'none'` alır.

## Formlar

Bir sayfa bir forma yanıt verebilir. Bunun için `run` fonksiyonunun yanında `pub fn post` bildirir;
sunucu bu fonksiyonu sayfanın adresine gelen bir `POST` için çağırır. Parametreleri, `run`
fonksiyonununkilerin adresten okunması gibi, adlarıyla formdan okunur. Durum kodunu ve bir
`Location` başlığını kendisi seçmek isteyen bir fonksiyon, `status: u16`,
`location: Option<String>` ve `body: String` alanlarını içeren bir struct döndürür. Struct'ın adını
sen seçersin. `Option<&str>` tipindeki bir parametre, değer eksik olduğunda `None` olur.

`examples/formular/vorgang.rs`, "Erledigt" düğmesi olan bir kayıt gösterir. Düğme kaydın numarasını
aynı adrese gönderir, sayfa `303 See Other` ile yanıt verir ve tarayıcı yönlendirmeyi izleyerek bir
onay sayfasına gider:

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

`run(erledigt: Option<&str>)`, `erledigt` eksik olduğunda kaydı formuyla birlikte,
`/vorgang?erledigt=A-101` için ise onay sayfasını gösterir. `Antwort::seite` bir metni, verilen
durum koduyla bir HTML belgesine sarar.

```console
$ rusterpret serve ./examples/formular
```

Tarayıcında http://127.0.0.1:8787/vorgang adresini aç ve "Erledigt" düğmesine bas. Tarayıcı onay
sayfasını `/vorgang?erledigt=A-101` adresinde gösterir. Sayfayı yenilemek bu adresi yeniden ister ve
formu ikinci kez göndermez. `vorgang.rs` içinde bir metni değiştir, kaydet ve sayfayı yenile: hâlâ
çalışmakta olan sunucu yeni metni gösterir.

Aynısı `curl` ile; bu, durum kodunu ve `Location` başlığını gösterir:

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

Onay sayfası formun işlendiğini söyler. Bu sayfa hiçbir şey saklamaz, bu yüzden kayıt bir sonraki
ziyarette yine açıktır. Bir sayfanın kendisine gönderileni nasıl sakladığını bir sonraki bölüm,
[Veri saklamak](#veri-saklamak), gösterir.

Bir program aynı formu arayüz üzerinden, `run` ile ve alanları `form` içinde vererek gönderir.
`--api` ve `my-secret` token'ıyla başlatılan sunucu şöyle yanıt verir:

```console
$ curl -H 'Authorization: Bearer my-secret' -H 'Content-Type: application/json' -d '{"page":"/vorgang","form":{"id":"A-101"}}' http://127.0.0.1:8787/.rusterpret/api/run
{"status":303,"content_type":"text/html; charset=utf-8","headers":{"Location":"/vorgang?erledigt=A-101","X-Rusterpret-Steps":"960","X-Rusterpret-Version":"1","X-Rusterpret-Prepared":"fresh"},"body":"","encoding":"utf-8","bytes":0,"truncated":false,"printed":"","printed_bytes":0,"diagnostics":{"version":1,"items":[],"truncated":false,"omitted":0}}
```

MCP sunucusunun `run` aracı da aynı `form` değerini alır. Arayüz `Location` başlığındaki adrese
kendisi gitmez: program bu adresi okur ve `get` ile ister.

Sunucunun bir formla yaptıkları:

- Bir formu yalnızca kendi adresinden kabul eder. `Host`, `127.0.0.1:<port>` ya da
  `localhost:<port>` olmak zorundadır; tarayıcı bir `Origin` gönderiyorsa o da bu adresi belirtmek
  zorundadır; `Sec-Fetch-Site: cross-site` ya da `same-site` reddedilir. Aksi hâlde yanıt 403 olur;
  böylece aynı tarayıcıda açık olan başka bir web sitesi bir sayfaya form gönderemez.
- `application/x-www-form-urlencoded` okur; `+` bir boşluk, `%XX` de UTF-8'in bir baytı olarak
  okunur. `multipart/form-data` gibi diğer kodlamalar 415 ile yanıtlanır.
- En fazla 64 KiB okur. Daha büyük bir `Content-Length`, gövde okunmadan önce 413 ile yanıtlanır.
  `Content-Length` değerine ulaşmadan biten bir gövde 400 ile, 5 saniye boyunca gelmeyi kesen bir
  gövde 408 ile, `Transfer-Encoding` ise 400 ile yanıtlanır.
- Eksik bir alan, parametre bir `Option<&str>` değilse, 400 ve alanın adıyla yanıtlanır; aksi hâlde
  parametre `None` olur. İki kez verilen ya da geçerli bir yüzde kodlamalı UTF-8 olmayan bir alan,
  bir `Option<&str>` için de 400 ve alanın adıyla yanıtlanır.
- `pub fn post` içermeyen bir sayfa ve klasördeki bir dosya, bir forma 405 ve `Allow: GET` ile yanıt
  verir. Özel (private) bir `fn post`, sayfanın sıradan bir fonksiyonudur, giriş noktası değildir.
- Bir sayfa yanıtının durum kodu şunlardan biridir: 200, 201, 202, 301, 302, 303, 307, 308, 400,
  403, 404, 409, 410, 422, 429, 500 ve 503. Bir `Location`, bu sunucudaki bir yoldur: tek bir `/`
  ile başlar ve yalnızca görünür ASCII karakterleri içerir. 300 ile 399 arasındaki bir durum kodu
  için bir yönlendirme adresi zorunludur. Başka türlü yanıt veren bir sayfa, nedeniyle birlikte 500
  alır.
- Bir sayfa yanıtının gövdesi HTML olarak gönderilir.

## Veri saklamak

Bir sayfa verileri, her Rust programında olduğu gibi `std::fs` ile dosyalarda tutar. Yazdığı şey bir
sonraki istekte ve sunucu yeniden başlatıldıktan sonra da oradadır. `examples/ablage/` kayıtları
tamamlandı olarak işaretler ve onları `.daten/erledigt.txt` içinde tutar:

```console
$ cd examples/ablage
$ rusterpret serve
```

http://127.0.0.1:8787/vorgaenge adresini aç, A-101'in yanındaki "Erledigt" düğmesine bas, sunucuyu
Ctrl+C ile durdur, yeniden başlat ve sayfayı yenile: A-101 hâlâ tamamlanmış durumdadır.
`vorgaenge.rs` listeyi gösterir ve formu alır, `speicher.rs` bir kaydı saklar. Saklamak sıradan
Rust'tır:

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

Kilit, aynı anda saklayan iki isteğin ikisinin de eski listeyi okumasını önler: sunucu her isteği
kendi thread'inde çalıştırır. Listenin tamamı yeni bir dosyaya yazılır ve eskisinin üzerine yeniden
adlandırılır; böylece bir okuyucu ya eski listeyi ya da yenisini görür, başarısız olan bir yazma da
eski listeyi olduğu gibi bırakır. `post`, `303 See Other` yanıtını ancak bu işlem döndükten sonra
verir ve sunucu bir yanıtı ancak fonksiyon döndüğünde gönderir; böylece tarayıcı onayı kayıt
saklandıktan sonra alır. İki kez gönderilen bir form, kaydını bir kez saklar.

Aynısı `curl` ile, sunucu `examples/ablage` klasörünün bir kopyasında başlatılmışken:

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

500 sayfanın kendisinden gelir ve nedenini söyler; Rusterpret'ın kendi hatalarını işaretleyen
`X-Rusterpret-Error` başlığını taşımaz.

Bir sayfanın dosyalarla yapabildikleri:

- okuma ve yazma: `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`,
  `File::create_new`, `OpenOptions`, `Read`, `Write` ve `Seek`, `BufReader`, `BufWriter`,
  `set_len`, `try_clone`, `fs::copy`
- klasörler ve adlar: `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`,
  `fs::remove_dir_all`, `fs::rename`, `fs::metadata`, her girdinin adı, yolu, türü ve meta
  verileriyle `fs::read_dir`, `fs::canonicalize`, `std::env::current_dir`,
  `std::env::set_current_dir`, `std::path::absolute`
- bağlantılar, izinler ve zamanlar: `std::os::unix::fs::symlink`, `fs::read_link`,
  `fs::symlink_metadata`, `fs::hard_link`, `fs::set_permissions`, `File::set_permissions`,
  `File::set_times`, `File::set_modified`
- kalıcılık ve kilitler: `sync_all`, `sync_data`, `File::lock`, `lock_shared`, `try_lock`,
  `try_lock_shared`, `unlock`

Bir hata, native bir programda olduğu gibi sistemin verdiği kodu ve metni taşır; bir test de 35
durumu `rustc` ile derlenmiş aynı dosyayla, Linux'ta ve bir Mac'te karşılaştırır. Bir klasörün
girdilerinin sırası sistemin verdiği sıradır; native Rust da bir sıra garanti etmez, bu yüzden test
adları sıralanmış olarak karşılaştırır. Eğik çizgiyle biten bir yol her sistemin kurallarını izler:
macOS eğik çizgiden önceki bir bağlantıyı izler, Linux izlemez. Bir isteğin açtığı her dosya ve
klasör, istek bittiğinde kapatılır.

Bir sayfanın çalışma klasörü sunulan klasördür, sunucu tek bir dosya sunuyorsa da o dosyanın
klasörüdür: `std::env::current_dir` onu yanıtlar, `fs::canonicalize` ve `std::path::absolute` da onun
altındaki yolları verir; o klasörde başlatılmış native bir programda olduğu gibi.
`std::env::set_current_dir` onu, isteğin geri kalanı için, sunulan klasörün altındaki başka bir
klasörle değiştirir. Bir sonraki istek yeniden sunulan klasörde başlar.

Başka bir isteğin ya da başka bir programın tuttuğu bir kilidi bekleyen bir istek en fazla 30 saniye
bekler. Ardından 500, `X-Rusterpret-Error: runtime` ve dosyayı adlandıran bir mesajla sona erer;
sunucunun log'u da beklemekten vazgeçtiğini söyler. `--lock-limit` başka bir sınır ayarlar, bkz.
[Komut satırı](#komut-satırı). Kilidini başka bir `File` üzerinden zaten tuttuğu bir dosyayı
kilitleyen bir sayfa hemen 501 ile yanıtlanır; native bir program burada sonsuza kadar beklerdi.

**Bir sayfa yalnızca sunulan klasörün altındaki dosyalara ulaşır.** Göreli bir yol, alt klasördeki
bir sayfa için de sunucunun sunduğu klasörden, sunucu tek bir dosya sunuyorsa da o dosyanın
klasöründen başlar. Klasörün dışına çıkan bir yol, ister `..` ile, ister mutlak bir yol olarak,
ister sembolik bir bağlantı üzerinden olsun, isteği 501 ile sonlandırır ve yolu belirtir. Bir
programın sistemin yanıtı sanabileceği bir hatayla yanıtlanmaz. Bu, yukarıdaki her çağrı için
geçerlidir: bir sayfanın oluşturduğu bir bağlantı da oluşturulduğu anda klasörün içine götürmek
zorundadır; bir kopya, bir sabit bağlantı (hard link) ve izinlerin değiştirilmesi yalnızca klasörün
içindeki yolları alır; dışarı götüren bir bağlantıyı `fs::read_link` ya da `fs::symlink_metadata`
ile okumak da 501 ile sona erer. Bir sayfanın oluşturduğu bir bağlantının hedefi, içeri götürse
bile `..` da içeremez: böyle bir bağlantı, bir sayfa ya da arayüz onu veya üstündeki bir klasörü
taşıdığı anda başka bir yere götürürdü, bu yüzden istek 501 ile sona erer; bir sayfanın böyle bir
bağlantıdan oluşturduğu sabit bir bağlantı da öyle. `..` içermeyen göreli bir
hedef bağlantının klasöründen aşağı iner, mutlak bir hedef tek bir yeri adlandırır ve hiçbiri bir
taşımadan sonra dışarı götürmez. Kendin oluşturduğun bir bağlantı `..` içerebilir ve bir sayfanın
bağlantısı onun içinden geçebilir. Bir taşıma böyle bir bağlantıyı dışarı götürür hale getirdiğinde,
onun üzerinden her erişim, dışarı götüren diğer her yol gibi bir sayfa, arayüz ve derleyici
tarafından reddedilir. Klasörde çalışan, Rusterpret dışındaki bir program bağlantıyı sistemin
yaptığı gibi izler.
`fs::read_dir` bir klasörün adlarını, aralarında dışarı götüren bir bağlantı da olmak üzere,
sistemin verdiği gibi listeler. Sınır, bir yoldaki klasörler değişirken de geçerlidir: her yol,
sunulan klasörün açık bir tanımlayıcısından başlayarak klasör klasör yürünür ve son adını tutan açık
klasöre göreli olarak kullanılır; böylece bir çağrı çalışırken başka bir yere giden bir bağlantıyla
değiştirilen bir klasör, çağrıyı dışarı götüremez. Sunucu, teslim ettiği bir dosyayı ve bir sayfanın
kaynağını aynı şekilde okur; böylece sunucu bir adresi denetledikten sonra bir sayfanın oluşturduğu
bir bağlantı da yanıtı dışarı götüremez. Sunucu, yolunun bir parçası nokta ile başlayan hiçbir
dosyayı teslim etmez; bu yüzden `.daten` gibi bir klasördeki veriler bir tarayıcı tarafından
alınamaz.

Programlar için arayüz açıkken bir sayfa yalnızca arayüzün ulaştığı dosyalara ulaşır: sunucu tek
bir dosya sunuyorsa yalnızca sunulan dosyaya; aksi halde bir parçası nokta ile başlayan hiçbir yol
buna dahil değildir. Diğer yollar o sırada 501 ile yanıtlanır; `fs::read_dir` böyle bir ada
ulaştığında, onu içeren bir klasörün listelenmesi de öyle; böyle bir ada götüren bir bağlantı da
(bkz.
[Arayüz açıkken bir sayfa neleri okuyabilir](#arayüz-açıkken-bir-sayfa-neleri-okuyabilir)).
`examples/ablage`, `rusterpret serve` ile saklar. Arayüz üzerinden de saklayacak bir sayfa
verilerini adı nokta ile başlamayan bir klasörde tutar; sunucu bu klasörün dosyalarını bir tarayıcıya
da teslim eder.

## crates.io'dan bir kütüphane

Bir `Cargo.toml` ve bir `Cargo.lock` içeren bir klasör bir projedir ve sayfaları, projenin bağımlı
olduğu kütüphaneleri çağırabilir. `research/2026-12-04-first-crate/project/` böyle bir projedir; bu
deponun bir checkout'unda ilk harici crate'in testlerinin kullandığı projedir: `index.rs` sayfası
crates.io'dan `strsim` 0.11.1 kütüphanesini çağırır.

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

`"cafe"` yerine `"Kanu"` yaz, kaydet ve yeniden yükle: `3`. Aynı projenin `cargo run` komutu da `1`
ve `3` yazdırır.

**Sunucu bir projede başladığında, adresini yazdırmadan önce bağımlılıkları hazırlar.**
Rusterpret'in toolchain'indeki `cargo metadata` ve `cargo check` komutlarını, hazırladığı standart
kütüphaneye karşı çalıştırır; böylece derleyici bir bağımlılığın her fonksiyonunun MIR'ını saklar.
Hiçbir şey bağlanmaz ve bir bağımlılığın hiçbir kodu çalışmaz: yorumlayıcı onların MIR'ını
sayfanınkini çalıştırdığı gibi çalıştırır. Cargo senin cargo klasörünle çevrimdışı (`--frozen`)
çalışır: kendi `cargo build` ya da `cargo fetch` komutunun indirdiklerini kullanır ve **Rusterpret
hiçbir şey indirmez**. Bir kaynak eksik olduğunda sayfa, cargo'nun mesajı ve projede bir kez
`cargo fetch` çalıştırma tavsiyesiyle 500 yanıtını verir. 0.1.20'den beri bu hazırlık 0.1.19'un
süresinin yaklaşık üçte birini alır; tek crate'li bir projede sonraki bir başlatmada 310 ile 315 ms
yerine 115 ile 118 ms, çünkü cargo derleyicinin ona söylediklerini saklar; tablolar
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır. 0.1.19'dan beri Rusterpret, `Cargo.lock` dosyasını
`cargo run`'ın yazacağı yerde yazar: dosya eksikse ya da `Cargo.toml` ile uyuşmuyorsa ve yalnızca
bunun için ağ gerekmiyorsa. Günlük bunu belirtir ve `describe` dosyayı `dependencies.written`
altında adlandırır. 0.1.21'den beri bu, artık kimsenin gerek duymadığı bir paketi adlandıran bir
lockfile için de geçerlidir: `cargo run` onu nasıl çıkarıyorsa lockfile o paketi öyle yitirir ve
cargo'nun olduğu gibi bırakacağı bir lockfile'a dokunulmaz. Projede başka hiçbir şey yazılmaz ve
cargo'nun denetledikleri projenin `target` klasöründe değil, önbellek klasöründe kalır.

**Bir sayfanın değişikliği yalnızca sayfayı hazırlar.** `Cargo.toml`, `Cargo.lock` ya da bir cargo
yapılandırma dosyasının değişikliği bağımlılıkları yeniden hazırlar ve sonraki istek, bir analizin
sınırına (`--analysis-limit`) kadar bunu bekler. Sınırda 503 yanıtı gelir ve hazırlık sonraki bir
istek için sürer. Cargo başarısız olduğunda sayfa, cargo'nun mesajıyla 500 yanıtını verir ve sunucu
hizmet vermeyi sürdürür; bağımlılıklar bu dosyalardan biri değiştiğinde ya da sunucu başladığında
yeniden hazırlanır. Bir projenin sayfası, paketinin edition'ı ve paketinin açtığı feature'larla
derlenir. Arayüzün `describe` işlemi bağımlılıkların durumunu ve paketlerini adlandırır.

**Rusterpret'in `cargo check` çalışmadan önce reddettikleri.** Bir projenin ne istediğine cargo'nun
kendisi karar verir: Rusterpret `cargo metadata` grafiğini ve `cargo check` komutunun derleyeceği
her birimi hiçbirini derlemeden sıralayan `cargo check --unit-graph` planını okur, tek başına
`Cargo.toml` metnini asla okumaz. 501 ile şunları reddeder:

- bir build script'i, bir prosedürel makroyu ve senin makinende çalışmak üzere onun için derlenecek
  diğer her şeyi, çünkü `cargo check` bunları native olarak çalıştırırdı;
- crates.io ve kendi kütüphanelerin dışındaki bir kaynağı: git'ten ya da başka bir registry'den bir
  bağımlılığı, sunulan klasörün dışındaki bir yol bağımlılığını ve `[patch]` ya da `[replace]` ile
  bir klasörden alınan bir paketi, bkz. [Kendi kütüphanelerin](#kendi-kütüphanelerin);
- üst klasördeki bir workspace'in içindeki bir projeyi ve kökünde paket olmayan bir workspace'i.

Bir manifestte `cargo-features` ile istenen her kararsız özelliği, nasıl yazılırsa yazılsın,
cargo'nun kendisi reddeder, çünkü Rusterpret onu `-Zallow-features=` ile başlatır: böyle bir feature
aracılığıyla bir profil, derleyicinin yalnızca denetlerken native kod içeren bir kütüphane
yüklemesine yol açabilirdi. Cargo'nun kararlı hâle getirdiği bir özelliği, örneğin `edition2024`'ü,
native olarak olduğu gibi kabul eder, boş bir listeyi de. 0.1.44'ten beri cargo'nun böyle reddettiği
bir proje, bir tanılamanın 500'üyle değil 501 ile yanıtlanır ve yanıt dosyanın adını verir. Bunun
için iki şeyin tutması gerekir: Rusterpret, cargo'nun proje için okuduğu manifestleri (projenin
kendisininkini, yerel kütüphanelerininkileri, `package.workspace`'in gösterdiğini ya da ilk
workspace'e kadar üstteki klasörlerinkileri) `cargo-features` için ve yapılandırma dosyalarını bir
`unstable` tablosu için okuyarak yeri kendisi bulur; ve cargo, özelliğin izin verilen özellikler
listesinde olmadığını söyler. Böyle bir satırı olan ve cargo'su başka bir nedenle başarısız olan bir
proje 500'ünü ve mesajını korur. 0.1.45'ten beri kendi manifesti cargo'nun kararsız bir özelliğini
isteyen bir registry crate'i de bunun için okunur ve yanıtta adlandırılır, "the manifest of the
crate `…`", cargo home'un `registry/src` altında durduğu yerde de (0.1.44'e kadar cargo'nun
mesajıyla bir 500). Ve 0.1.45'ten beri bir profildeki `rustflags`, bir cargo yapılandırmasındaki
`[unstable] profile-rustflags = true` yanında, ki bu native olarak derlenir, dosyayı adlandıran bir
501 ile yanıtlanır; kilit açılmadan `cargo run` komutunun da verdiği 500 olarak kalır. Bir
profildeki `codegen-backend` ve `panic = "immediate-abort"`, bir yapılandırma kilitlerini açtığında
bir 500 olarak kalır: native olarak birincisi derleyicinin gerçek bir arka ucuna ihtiyaç duyar, ve
`cargo run` ikincisini onun için derlenmiş bir standart kütüphane olmadan reddeder. Cargo'nun aynı
şeyi yapabilecek ya da bağlayıcıyı değiştirebilecek kararsız ayarları,
ister bir yapılandırmadan ister ortamdan gelsin, her çağrıda kapatılır. Cargo, Rusterpret'in okuduğu
`Cargo.toml` ve `Cargo.lock` dosyalarının birebir özel bir kopyasını okur; böylece cargo çalışırken
yazılan bir dosya, cargo'nun denetlediği şey olmaz. Son katman olarak build script'lerin ve
prosedürel makroların bağlayıcısı var olmayan bir programdır ve bir yapılandırmadaki rustc wrapper'ı
kullanılmaz.

**Bu neye güvenir.** Programlar için arayüz kapalıyken Rusterpret bağımlılıkları kendi `cargo build`
komutunla aynı güvenle hazırlar: senin ortamınla ve hazırlık için hâlâ `[patch]`, `[source]`,
`paths` ve `include` ayarlayabilen cargo yapılandırmanla. Arayüz kapalıyken `[env]`
içindeki bir ad, onu `env!` ya da `option_env!` ile soran bir sayfaya ya da kütüphaneye, yerelde
olduğu gibi ulaşır. `RUSTERPRET_` ile başlayan bir ad Rusterpret'e ayrılmıştır: 0.1.27'den beri
`[env]` altında böyle bir ad ayarlayan bir yapılandırma, `force` olsun olmasın, arayüz açıkken de
kapalıyken de bu adla birlikte 501 alır. 0.1.41'den beri aynısı, programların yükleyicisinin, C
kütüphanesinin ya da bir kabuğun bir programa kod yüklediği bir değişken için de geçerlidir (`LD_*`,
`DYLD_*`, `GCONV_PATH`, `GETCONF_DIR`, `BASH_ENV`, `ENV`, `BASH_FUNC_*`, `SHELLOPTS`, `BASHOPTS`,
`PS4`, `IFS`): proje, arayüz açıkken de kapalıyken de 501
alır. 0.1.16'dan 0.1.40'a kadar `[env]` altındaki `LD_PRELOAD`, adını verdiği kütüphaneyi derleyiciye
ve Rusterpret'in süreçlerine yüklüyordu. Arayüz açıkken ise, proje için geçerli bir cargo yapılandırması `[env]`
ayarladığı anda, sayfa ne sorarsa sorsun proje 501 alır; yanıt hiçbir adı, hiçbir değeri ve hiçbir
dosyayı anmaz. Arayüz açıkken, onu yöneten bir programın ya da bir sayfanın yazabildiklerine, yani
sunulan klasörün noktasız dosyalarına karşı korur: bunlar `Cargo.toml` yazabilir ama hiçbir `.cargo`
klasörü yazamaz, cargo `PATH`, `HOME` ve `TMPDIR` dışında hiçbir ortam almaz ve `[unstable]` içinde
true ya da false olmayan bir ayar reddedilir. Cargo'nun mesajı o zaman ne yanıta ne de arayüzün
günlüğüne ulaşır, çünkü cargo okuduğu dosyalardan alıntı yapar; buna bir yol bağımlılığının adını
verdiği, sunulan klasörün dışındaki bir `Cargo.toml` da dahildir. Yanıt, hatanın türünü ve mesajı
bulacağın, önbellek klasöründeki dosyayı adlandırır. `--api` ya da `rusterpret mcp` ile sunucu,
sunulan klasör kendi önbellek klasörünün içindeyse ya da önbellek klasörü sunulan klasörün içinde
noktasız bir ilk adın altındaysa başlamaz; ev klasörünü sunduğunda `.cache` gibi noktalı bir ilk
adın altında önbellek, arayüzün ve bir sayfanın erişiminin dışında kalır. Önbellek klasörünün yolu
sunulan klasörün görünür kısmındaki bir klasörden ya da bağlantıdan geçiyorsa da başlamaz, çünkü o
zaman bir program sonraki başlatmanın önbelleği nereye koyacağını belirleyebilirdi. O zaman
`RUSTERPRET_CACHE` ayarla. Bir playground oturumu bağımlılık hazırlamaz ve bir `Cargo.toml`
dosyasına bunun orada desteklenmediğini yanıtlar. Tek bir dosya sunan bir sunucu hiçbir `Cargo.toml`
okumaz. Önbellek klasörü sunucuyu başlatan kullanıcıya aittir ve sunulan klasörün altında
olmamalıdır: hazırlanan standart kütüphaneyi ve cargo'nun bir proje için sakladıklarını, bunların
arasında derleyicinin yanıtlarını içerir; oraya yazabilen, bir sayfanın ne yanıt vereceğini
belirler. Arayüz kapalıyken, klasör sunulan klasörün altındaysa bir sayfa oraya senin haklarınla
yazar.

## Kendi kütüphanelerin

Birden çok Rust paketinden oluşan bir uygulama kendi kütüphanelerini bir `path` ile adlandırır. Bir
proje bunu kendi klasörünün altındaki kütüphaneler için yapabilir.
`research/2026-12-05-local-library/project/` böyle bir projedir: `Cargo.toml` dosyası
`mylib = { path = "mylib" }` adını verir ve sayfası onun bir fonksiyonunu çağırır.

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

`mylib/src/lib.rs` içinde `self.start + 1` ifadesini `self.start + 2` yap, sayfayı olduğu gibi
bırak, kaydet ve yeniden yükle: `2`. Aynı projenin `cargo run` komutu da `1` ve `2` yazdırır. Bir
program kütüphanenin dosyasını `write` ile yazıp `run` çağırdığında aynısı HTTP API, HTTP üzerinden
MCP ve standart girdi üzerinden MCP için de geçerlidir.
`describe`, her yerel kütüphaneyi `dependencies` içindeki `libraries` altında adı, yolu, derlendiği
argümanlar ve kullandığı kütüphanelerle birlikte, sayfanın ayarlarını da `page` altında adlandırır.

**Bir kütüphanenin değişikliği kütüphaneyi ve sayfayı cargo olmadan hazırlar.** Cargo yerel
kütüphaneleri sunucu başladığında ve `Cargo.toml`, `Cargo.lock` ya da cargo'nun bir yapılandırma
dosyası değiştiğinde planlar: `cargo check --unit-graph` planı her kütüphaneye edition'ını,
feature'larını, profilini ve bağımlılıklarını verir. Ardından analiz süreci kütüphaneyi kendisi
derler, `cargo check -v` komutunun aynı birim için `rustc`'ye verdiği argümanlarla; bunu bir test
karşılaştırır. Her derleme kütüphaneye derleyici için yeni bir ad verir; böylece aynı ad ve aynı imza
altında yalnızca bir fonksiyonun gövdesi değişmiş olsa bile önceki bir sürümün hiçbir çevirisi
çalışmaz. Cargo'nun kendisi bu ikisini ayırt etmezdi: bir yol paketini içeriğine göre değil, yerine
göre adlandırır. Kütüphanenin yeniden derlenip derlenmeyeceğine okuduğu dosyaların içeriği karar
verir; böylece zamanı geriye giden bir dosya da tanınır. Bir kütüphanenin okuduğu dosyalar bir sayfanın dosyaları gibi
izlenir; böylece modüllerinden birinin değişikliği ya da eksik olup sonradan yazılan bir modül
dosyası, onu bir sonraki istekte yeniden hazırlar.

Çalışanlar:

- projenin klasörünün altındaki, projenin `Cargo.toml` dosyasında göreli bir yolla adlandırılan
  kütüphaneler;
- başka bir yerel kütüphanenin kullandığı ve o kütüphanenin `Cargo.toml` dosyasında göreli bir
  yolla adlandırılan bir kütüphane;
- bunların crates.io'dan bağımlılıkları, projenin açtığı şekliyle feature'ları, 2021 ve 2024
  edition'ları ve projenin taşma denetimleriyle birlikte profili.

Bir test, biri edition 2021'den bir feature ve crates.io'dan `strsim` ile, diğeri edition 2024'ten
iki kütüphaneli bir projeyi sunucu üzerinden ve `cargo run` ile çalıştırır; feature açık ve kapalı,
bir taşma ve bir panic ile her yanıtı karşılaştırır. Her kütüphanede bir `if let` ifadesinin geçici
değeri, kendi edition'ının belirlediği şekilde bırakılır.

0.1.18'den beri bir kütüphane, programlar için arayüz kapalıyken, sunulan klasörün altında mutlak
bir yolla da adlandırılabilir. Projenin yalnızca `[dev-dependencies]` altında ya da, projenin build
script'i yokken, yalnızca `[build-dependencies]` altında adlandırdığı bir kütüphane sayfa üzerinde
etkili değildir ve `cargo run`'ın bıraktığı gibi ona dokunulmaz. 0.1.21'den beri yalnızca başka bir
hedef için adlandırılan bir kütüphaneye, örneğin `[target.'cfg(windows)'.dependencies]` altındakine,
aynı biçimde dokunulmaz; 0.1.19 ve 0.1.20 böyle bir proje için 500 yanıtını veriyordu. Bir
manifestte mutlak, bir başkasında göreli yolla adlandırılan bir kütüphane, 0.1.36'dan beri cargo'nun
kabul ettiği gibi tek bir pakettir; önceden 501 yanıtını veriyordu.

0.1.22'den beri sayfanın `Cargo.toml` dosyası kendi paketinin yanında bir workspace'in üyelerini
adlandırabilir: `members`, `crates/*` gibi bir kalıpla da; `exclude`; ve `[workspace.package]`,
`[workspace.dependencies]` ile `[workspace.lints]` tablolarının üyelere verdikleri. Bir üye,
diğerleri gibi yerel bir kütüphanedir; lockfile her üyeyi `cargo run` nasıl yazıyorsa öyle içerir;
bir kalıbın altına gelen ya da giden bir üye sonraki istekte izlenir. Kimsenin kullanmadığı bir üye
derlenmez ve build script'i çalışmaz. Programlar için arayüz açıkken, bir bölümü `*`, `?` ya da
noktayı içeren bir kümeyle başlayan bir kalıp 501 ile reddedilir: cargo'nun kalıpları noktayla
başlayan adlara rastlar, arayüz bu adlara ulaşmaz ve hiçbir yanıt bir programa böyle bir adın orada
olup olmadığını söyleyemez. Bu yüzden alışılmış `members = ["crates/*"]` arayüz açıkken 501 yanıtını
verir; arayüzle de arayüz olmadan da çalışan `members = ["crates/[a-z]*"]` yaz ya da üyeleri tek tek
adlandır.

501 ile yanıt verenler, henüz desteklenmiyor: kökünde paket olmayan ya da `default-members` tablosu sayfayı dışarıda bırakan bir workspace, sayfanın yanında birinin ikili hedefi olduğu ve `cargo run` komutunun da aralarında seçim yapamadığı `default-members` (0.1.36'dan beri sayfanın yanındaki diğer üyeler `cargo run` nasıl derliyorsa öyle derlenir ve feature'ları sayfanınkilerle birleşir), 16 MiB'den büyük bir yerel kütüphane `Cargo.toml` dosyası, sunulan klasörün içindeki
bir bağlantı üzerinden ulaşılan bir kütüphane, programlar için arayüz açıkken mutlak bir yolla
adlandırılan bir kütüphane ve daha önce olduğu gibi build script'i olan ya da prosedürel makro olan
bir kütüphane, çünkü cargo ya da derleyici onların kodunu native olarak çalıştırırdı. Doğrudan ya da
bir bağlantı üzerinden sunulan klasörün dışına götüren bir yol, cargo orada herhangi bir şeyi
açmadan önce reddedilir. Programlar için arayüz açıkken nokta ile başlayan bir adın altındaki bir
kütüphane de reddedilir ve bir ret, yerel bir kütüphanenin hiçbir paketini adlandırmaz. `env!` ya da
`option_env!` ile cargo'nun bir paket için ayarladığı bir değişkeni, örneğin `CARGO_PKG_NAME`'i
soran bir sayfa ya da kütüphane, `cargo run` komutunun ona verdiği değeri alır; arayüz kapalıyken
cargo yapılandırmasının `[env]` içindeki bir adı da öyle. Cargo'nun ve toolchain'in derlemenin
kendisi için ayarladığı bir değişken, örneğin `LD_LIBRARY_PATH`, onu adlandıran bir 501 alır (macOS'un adları
`DYLD_LIBRARY_PATH` ve `DYLD_FALLBACK_LIBRARY_PATH`'tir; ikincisi bir Mac'te 0.1.42 ile
çalıştırıldı, birincisi çalıştırılmadı). Rusterpret'in kendisi için ayarladığı ya da okuduğu bir
değişken için, `RUSTC_ICE` ya da programın okuduğu `RUSTERPRET_…` adlarından biri için bir soru,
analiz sürecinde değişken varsa onu adlandıran bir 501 ile, yoksa `None` ile yanıtlanır (0.1.45'ten
beri; 0.1.44'e kadar bir sayfa `RUSTC_ICE` için `Some("0")` alıyordu). 0.1.47'den beri aynısı
Linux'ta, Rusterpret onu analiz süreci için ayarladığında `MALLOC_ARENA_MAX` için de geçerlidir: soru
501'dir; sunucu için senin ayarladığın bir değer ise arayüz olmadan native olarak olduğu gibi okunur.
0.1.45'ten beri cargo'nun
proje için derlediği bir crate, `RUSTC_WRAPPER`, `RUSTC`, `CARGO_TARGET_DIR`,
`CARGO_ENCODED_RUSTFLAGS`, hedefin bağlayıcısı ve akrabalarını, Rusterpret'in cargo'ya verdiği
değerler olarak değil, `cargo run` sunucunun ortamında onları nasıl veriyorsa öyle okur. `PATH` ve
`RUST_RECURSION_COUNT` için ölçü, sabitlenmiş toolchain'in yoluyla başlatılan cargo'suyla,
Rusterpret'in başlattığı gibi çalıştırılan `cargo run`'dır; `PATH`'in önüne `$CARGO_HOME/bin` koyan
ve ikincisini bir artıran rustup proxy'si üzerinden değil; bir registry'den gelen
crate için `RUST_TARGET_PATH` Rusterpret'e ait boş bir klasördür, yerel bir kütüphane ise onu
Linux'ta native olarak okur (bkz. bilinen sınırlar).
0.1.20'den beri on derleyici bayrağı, `cargo run` nasıl alıyorsa öyle alınır; bir cargo
yapılandırmasındaki `build.rustflags` ya da `target.<…>.rustflags` ayarından ve sunucunun
ortamındaki `RUSTFLAGS` ile akrabalarından: `--cfg`, `--check-cfg`, lint düzeyleri `-A`, `-W`, `-D`,
`-F` ve `--force-warn`, `--cap-lints`, `-C overflow-checks` ve `-C debug-assertions`. Başka her
bayrak, ayarı ve bayrağı adlandıran bir 501 alır; başka bir makine için bir `build.target` ve arayüz
açıkken sunucunun ortamındaki her bayrak da öyle. Projenin ya da onun derlediği bir kütüphanenin
`Cargo.toml` dosyasındaki `[lints]` düzeyleri, `cargo run` nasıl uyguluyorsa öyle geçerlidir. Bir
`Cargo.toml` ya da bir cargo yapılandırmasındaki `[patch]` ve `[replace]`, cargo adlandırdıkları
yeri açmadan önce reddedilir.

Daha önce derlenip yeniden kullanılan bir kütüphane, uyarılarını her hazırlıkta `diagnostics`
içinde ve sunucunun günlüğünde getirir, `cargo run`'ın her seferinde gösterdiği gibi; tanılamaların
sınırları sayfa ve kütüphaneleri için birlikte geçerlidir. 0.1.18'den beri yerel bir kütüphane,
bir sayfanın yapabildiği gibi ve sabitlenmiş nightly ile native olarak olduğu gibi, kararsız bir
özelliği `#![feature]` ile açabilir. crates.io'dan bir crate için derleyici `E0725` ile yanıt verir,
ve 0.1.44'ten beri sayfa, özellik ne olursa olsun ve o crate başka ne bildirirse bildirsin, 501 ile
yanıt verir ve crate'in adını verir, ve native olarak derlenip derlenmediği hakkında hiçbir şey
söylemez; yanında başka bir crate'in hatası 500'ü korur. Önceden bu bir tanılamanın 500'üydü.

## Fikir

Bazı diller web'deki yerini, sonucu anında göstererek kazandı. Bir dosyayı sunucuya koyarsın, onu
istersin ve çalışır. Bir satırı değiştirirsin, sayfayı yenilersin ve değişiklik oradadır. Bazıları
ise bu yeri, ziyaretçiden tarayıcı dışında hiçbir şey istemeyerek kazandı. Rust hiç böyle
hissettirmedi: kaydetmekle görmek arasında hep bir derleme vardı.

Rusterpret, Rust'a bu ritmi kazandırma ve iki dünyanın en iyi yanlarını koruma denemesidir. Sıradan
Rust yazmaya devam edersin. Her istek gerçek ayrıştırıcıdan, gerçek tip denetleyicisinden ve gerçek
borrow checker'dan geçmiş kodu çalıştırır. Bir fikir ile görünür bir sonuç arasındaki mesafe de bir
kaydetmeye ve bir yenilemeye iner. Ziyaretçinin tarayıcıdan başka hiçbir şeye ihtiyacı yoktur.

Bu, 0.1.49 sürümüdür. 0.0.1, dilin bilerek çok küçük tutulmuş bir bölümü için, gerçek bir `.rs`
dosyasından tarayıcıdaki bir yanıta giden ilk eksiksiz yoldu. 0.0.2 bu yolu doğru ve güvenilir
kıldı. 0.0.3 ilk kez sıradan Rust'ı çalıştırdı: kendi veri tiplerini, modülleri ve standart
kütüphaneyi. 0.1.0, kanıtlanmış bir kilometre taşına sahip ilk sürümdü: aritmetiği native Rust ile
25,456 uç durumda karşılaştırıldı ve hiçbir fark çıkmadı; ayrıca derleyicinin aritmetik için kendi
70 test dosyasında karşılaştırıldı: bunların 66'sı native programlar gibi biter, dördü
desteklenmiyor olarak bildirilir. 0.1.0'dan beri bir panic, native Rust'taki gibi yığını geri sarar:
`catch_unwind` onu yakalar ve yıkıcılar çalışır. 0.1.1 o sürümü sağlamlaştırdı. 0.1.2 programlar
için bir arayüz ekledi: bir MCP sunucusu ve bir HTTP API'si. 0.1.3, yorumlayıcıyı fonksiyon
çağırdığı yerlerde düzeltir; düzeltilenlerin arasında yanlış sonuç döndüren hatalar da vardır ve
bunların en kötüleri fonksiyon işaretçisi olarak kullanılan bir closure'da ve ikinci supertrait'ine
dönüştürülen bir trait nesnesindeydi. Bir isteğin bir süreç gibi başlayıp bitmesini sağlar ve
0.1.2'nin reddettiği sıradan kütüphane çağrılarını çalıştırır; örneğin bir `Result` içine `collect`
ve uzun bir metinde arama. 0.1.4, bir sayfanın çevrilmiş kütüphane fonksiyonlarını sunucuya her
hazırlamada değil yalnızca bir kez gönderir, 22,400 çağrıyı native Rust ile karşılaştırır ve
`std::process::exit` çağrısına, süreç numarasına ve sistem hatalarının metinlerine yanıt verir.
0.1.5, bir sayfanın bir forma kendi durum koduyla ve bir yönlendirmeyle yanıt vermesini sağlar.
0.1.6, bir sayfanın verileri klasörünün altındaki dosyalarda tutmasını sağlar; böylece bir formun
gönderdiği şey, sunucu yeniden başlatıldıktan sonra da oradadır. 0.1.7 ikinci bir platformu
hazırlar: macOS'in standart kütüphanesinin sistemden istediklerini, aralarında dosyalar için yaptığı
çağrılar da olmak üzere, yanıtlar ve sıfırdan bir kurulumu adım adım ölçer. 0.1.8, bir Mac'teki bir
denetimin bulduklarına yönelik değişiklikler getirir: bir adres bir dosyayı yalnızca klasörünün
tuttuğu yazılışla bulur. 0.1.9, bir sayfanın bir klasörü listelemesini, bir dosyayı kopyalamasını,
çalışma klasörünü ve kanonik yolları sormasını, izinleri ayarlamasını, bağlantılar oluşturup
okumasını sağlar, hepsi sunulan klasörün altında; bir dosya kilidi için yapılan beklemeyi de bir
sınırdan sonra sonlandırır. 0.1.10, Rusterpret standart kütüphaneyi Miri için sahip olduğu biçimde
hazırladığı için kütüphanenin izlediği her dalı okur ve bir sayfanın hata olmadan gördüğü tek dalı
düzeltir: kütüphanenin bazı fonksiyonlarının içindeki bir panic'in adlandırdığı satır. Ayrıca bir
sayfanın yazdırdığı her satırı korur; 0.1.0'dan beri panic hook'unun bir notu gibi başlayan bir
satır kayboluyordu. macOS'te de bir klasör değiştirildiğinde `remove_dir_all` native sonucu verir.
0.1.11, bir sayfanın her yolunu denetlendiği yerde, açık klasörler üzerinden kullanır; böylece bir
çağrı çalışırken bir bağlantıyla değiştirilen bir klasör çağrıyı sunulan klasörün dışına götüremez;
0.1.10 ile böyle bir değiştirme 22 çağrının 20'sini dışarı çıkarıyordu. Bir sayfanın çalışma
klasörünü değiştirmesini ve bir dosyanın zamanlarını ayarlamasını sağlar. 0.1.12 aynısını programlar
için arayüzün işlemlerinde, sunucunun teslim ettiği dosyalarda, bir sayfanın kaynağında ve arayüz
açıkken bir sayfanın derlendiği dosyalarda yapar; böylece arayüz açıkken bir sayfa yeniden
bağlantılar oluşturup taşıyabilir. 0.1.13 bir playground ekler: tarayıcıda bir sayfanın
düzenleyicisi ve önizlemesi, her sekme için kendi oturumuyla, onu çalıştıran makinede. 0.1.14 ile
Codex ve Claude Code onu MCP üzerinden yönetebilir: nasıl yapılacağını bu README'nin başındaki bir
bölüm gösterir, depo da MCP Registry için bir kayıt ve Claude Code için bir eklenti içerir. 0.1.15,
crates.io'dan bir kütüphaneyi çağıran sayfaları çalıştırır: bir `Cargo.toml` ve bir `Cargo.lock`
içeren bir klasör bir projedir, cargo bağımlılıklarını kodlarından hiçbir şey çalıştırmadan hazırlar
ve yorumlayıcı onları çalıştırır. 0.1.16, bir asistana derleyicinin uyarılarını ve tanılama
mesajlarını veri olarak ve bir sayfanın parametre kuralını ilk sayfasından önce verir. 0.1.17,
projesi kendi kütüphanelerini bir yolla adlandıran sayfaları çalıştırır: böyle bir kütüphanenin bir
fonksiyonunun değişmesi bir sonraki istekte yeni sonucu verir. Ayrıca native bir programın çağırdığı
fonksiyonların dışında çalıştırdıklarını reddeder; örneğin `.init_array` içindeki bir fonksiyonu,
assembly'yi, sabit bir sembol adını ya da araç zincirinin adlandırmadığı native bir kütüphaneyi.
Hâlâ tek bir makine için bir geliştirme aracıdır ve henüz çalıştıramadıklarının listesi aşağıdadır.

## 0.1.49 neleri çalıştırabilir

Rusterpret 0.1.49 sıradan Rust'ı yorumlar. Bir sayfa, bildirdiği modüllerle birlikte tek bir `.rs`
dosyasıdır.

| Alan | 0.1.49'da desteklenenler |
| --- | --- |
| Tipler | tüm tamsayı tipleri, `f32`, `f64`, `bool`, `char`, tuple'lar, diziler, slice'lar, `&str`, referanslar, ham işaretçiler, fonksiyonlardan ve closure'lardan yapılan fonksiyon işaretçileri |
| Kendi tiplerin | struct'lar, veri taşıyan enum'lar, union'lar, `impl` blokları, varsayılan metotları olan trait'ler, ilişkili tipler ve sabitler, generic'ler, trait nesneleri (`dyn`), operatör aşırı yükleme, `Drop` |
| İfadeler | her operatör, `as` dönüşümleri, aralıklar, guard'lar ve bağlamalar içeren `match`, `if let`, `let else`, üç türün her birinden closure'lar, `?` |
| Kontrol akışı | `if`, `loop`, `while`, herhangi bir iterator üzerinde `for`, etiketli `break` ve `continue`, erken `return`, sayfanın içinde yazılmış bir executor ile `async fn` ve `.await` |
| Panic'ler | `panic!`, `catch_unwind`, `resume_unwind`, `panic_any`, `set_hook` ve `take_hook`, geri sarma sırasındaki yıkıcılar, `std::thread::panicking()`, `#[track_caller]` ve `Location::caller()` |
| Standart kütüphane | `String`, `Vec`, `VecDeque`, `Option`, `Result`, `Box`, `Rc`, `Arc`, trait nesneleri ve slice'lar için de, `Cell`, `RefCell`, `BTreeMap`, `HashMap`, `HashSet`, iterator'lar ve adaptörleri, `Result` ve `Option` içine `collect`, sıralama, uzun metinlerde de arama, sayı ayrıştırma, `f64` ve `f32` tiplerinin matematik fonksiyonları, her seçeneğiyle `format!`, `print!` ve `println!` (sunucunun log'una), hiç geri gitmeyen, kendine ait bir saatle `Instant`, `SystemTime`, static'ler, yıkıcılı ve yıkıcısız `thread_local!`, `std::thread::current()`, `std::alloc::System`, sayfanın, yerel bir kütüphanenin ya da crates.io'dan bir crate'in `#[global_allocator]` ayırıcısı, atomic'ler, tek bir thread üzerinde `Mutex` ve `OnceLock`, `std::process::exit` (500 ve çıkış koduyla yanıtlanır), `std::process::id()`, `is_terminal()`, bir sistem hatasının metniyle `io::Error` |
| Thread'ler | Linux'ta, 0.1.47'den itibaren: `std::thread::spawn`, adı ve yığın boyutuyla `Builder`, `scope`, `join`, `park` ve `unpark`, `yield_now`, thread'ler arasında zehirlenmeyle (poisoning) `Mutex` ve `RwLock`, `Condvar`, `Barrier`, `Once` ve `OnceLock`, `std::sync::mpsc` kanalları, atomic'ler ve her thread'in `thread_local!` değerleri. Bir isteğin thread'leri tek yorumlayıcıda sırayla çalışır, bkz. [Thread'ler](#threadler). 0.1.48'den itibaren thread'li ya da thread'siz, bir süre bekleyen şeyler de: `thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` ve `wait_timeout_while`, bir istekte en fazla 10 saniye bekleme, ve 1 yanıtını veren `available_parallelism`. macOS'te değil |
| Dosyalar | sunulan klasörün altında: okuma, yazma, sona ekleme, konum değiştirme (seek), kopyalama, dosya ve klasör oluşturma ve silme, klasörleri listeleme, yeniden adlandırma, meta veriler, kanonik yollar, çalışma klasörü ve onun değiştirilmesi, izinler, bir dosyanın zamanları, sembolik ve sabit bağlantılar (sayfanın oluşturduğu bir bağlantının, bir bağlantının sabit bağlantısı olarak da, hedefinde `..` bulunmaz), `sync_all`, beklemesi sınırlı `File::lock`, sistemin hatalarıyla birlikte, bkz. [Veri saklamak](#veri-saklamak). macOS'te bunlar bir Mac üzerinde saklama örneğiyle ve 0.1.8 ila 0.1.10'un testleriyle, 0.1.11'in de 90 testinden 86'sıyla, yayımlanmasından önce ve sonra denetlendi |
| Unsafe kod | ham işaretçiler, `transmute`, union'lar, `Box::into_raw`, `std::arch::x86_64` içinden SSE2 için 22 fonksiyon. Tanımsız davranış algılanmaz |
| Birden çok dosya | sayfanın yanında `mod name;`, iç içe modül klasörleri (`outer/inner.rs` ile birlikte `outer.rs` ya da `tree/mod.rs`), `include_str!` |
| Kütüphaneler | sunulan klasördeki bir `Cargo.toml` ve bir `Cargo.lock` dosyasının adını verdiği, crates.io'dan gelen ve cargo klasöründe zaten bulunan bağımlılıklar; build script'leri ve prosedürel makroları olmadan, bkz. [crates.io'dan bir kütüphane](#cratesiodan-bir-kütüphane), ve o klasörün altındaki kendi kütüphanelerin, bkz. [Kendi kütüphanelerin](#kendi-kütüphanelerin). `strsim` 0.11.1 ile ve 2021 ve 2024 edition'larından yerel kütüphanelerle çalıştırıldı. 501 ile reddedilenler: bir link üzerinden ulaşılan yerel bir kütüphane, üyeleri olan bir workspace, profildeki `panic = "abort"`; bir `Cargo.toml` içindeki `[lints]`, derleyici bayrakları, `[patch]` ve `[replace]`; crates.io'dan bir crate'te `#![feature]` `E0725` verir; `libc` crate'i ve onu kullanan her crate, build script'i yüzünden reddedilir |
| Giriş noktası | 128 bite kadar tamsayı tiplerinde, `bool`, `&str` veya `Option<&str>` tipinde parametreler alan ve bir tamsayı, `String`, `&'static str` ya da bir sayfa yanıtı, yani `status`, `location` ve `body` alanlarını içeren bir struct döndüren `pub fn run`. Bir form için aynı kurallarla `pub fn post` |
| Sonuçlar | bir tamsayı düz metin olarak, metin HTML olarak, bir sayfa yanıtı kendi durum kodu ve `Location` başlığıyla |

Sonuçlar, metin ve panic mesajları, testlerde native olarak derlenmiş aynı dosyalarla karşılaştırılır.
Bu tablonun her satırı, test programlarının kullandığı biçimleriyle, böyle bir testle kapsanır. Bu,
dilin sahip olduğu her biçim demek değildir: 0.1.3'ten önce fonksiyon işaretçileri fonksiyonlarla test
edilmiş, closure'larla ise hiç test edilmemişti ve fonksiyon işaretçisi olarak kullanılan bir closure
yanlış sonuçlar döndürüyordu; ikinci supertrait'ine dönüştürülen bir trait nesnesi de öyle (bkz.
[değişiklik günlüğü](CHANGELOG.md)). 0.1.4'ten beri çağrılar bir katalog olarak karşılaştırılır:
10 argüman listesi ve 28 tiple 20 çağrı türü.

Bir programın ulaştığı ve Rusterpret'ın çalıştıramadığı şey, yanlış çalıştırılmak yerine **açıkça
bildirilir**. Yanıt HTTP 501 olur ve o şeyi adıyla belirtir:

```console
$ curl http://127.0.0.1:8787/
rusterpret: runtime error in `run`: the program reached a call to the foreign function `libc::unix::chown`, which is not supported yet
```

Henüz desteklenmeyenler: sunulan klasörün dışındaki
dosyalar, bir dosyanın sahibi, ortam, süreçler ve soketler, macOS'te üç şey (thread'ler, bir
süre bekleyen her şey, yani `sleep`, `park_timeout`, `recv_timeout` ve `wait_timeout`, ve
`available_parallelism`), `async` closure'lar, build
script'i ya da prosedürel makrosu olan crate'ler, kökünde paket olmayan workspace'ler, git'ten ya da
crates.io dışındaki bir registry'den gelen crate'ler, yabancı fonksiyonlar, satır içi assembly,
kütüphanenin metin için kullandıklarının ötesindeki vektör işlemleri, `f16`, `f128` ve fast-math
intrinsic'leri. Sayfa hazırlanırken, sayfada, yerel bir kütüphanede ya da crates.io'dan bir crate'te
aynı şekilde reddedilenler: bir static onu `.preinit_array`, `.init_array` ya da `.fini_array` içine
koyduğu için (macOS'ta `__mod_init_func` ve `__mod_term_func`; bir Mac'te 0.1.42 ile bir sayfa ve yerel bir
kütüphane için çalıştırıldı, crates.io'dan bir crate için çalıştırılmadı) ya da 0.1.30'dan beri yalnızca bazı
bağlayıcıların çalıştırdığı `.ctors` veya `.dtors` içine koyduğu için sistemin yükleyicisinin
`main`'den önce ya da sonra çalıştırdığı bir fonksiyon, `global_asm!` ile assembly, çıplak bir
fonksiyon ve kodun herhangi bir yerindeki bir `asm!`, çünkü metni okunmaz, ve `#[no_mangle]` ya da
`#[export_name]` ile sabit bir sembol adı altında dışa aktarılan ve native olarak C kütüphanesinin
bir fonksiyonunun yerini alabilen bir fonksiyon ya da static, ve `#[link(name = …)]` ile
adlandırılan, araç zincirinin hiçbir crate'inin adlandırmadığı ve ya da araç zincirininkinden farklı
bir türde veya bir değiştiriciyle olan ve yükleyicinin başlatıcılarını çalıştıracağı native bir
kütüphane, ve `#[global_allocator]` dışında elle `#[rustc_std_internal_symbol]` ile işaretlenmiş bir
öğe. macOS'te `pthread` ve `dl`, Linux'ta olduğu gibi alınır; `util` ise cargo onu orada native olarak
bağladığı hâlde 501 ile reddedilir (bir Mac'te 0.1.42 ile çalıştırıldı).

## Nasıl çalışır

1. Rusterpret istenen sayfanın dosyasını okur ve içeriğinin anlık görüntüsünü saklar.
2. Rust derleyicisinin ön ucu, Rusterpret'ın başlatıp açık tuttuğu ayrı bir analiz sürecinde çalışır:
   ayrıştırma, tip denetimi, borrow denetimi. Rusterpret derleyiciyi bir kütüphane olarak bağlar
   (`rustc_driver`). Nesne kodu üretilmez.
3. Analiz süreci, `run` fonksiyonundan ve form alan bir sayfada `post` fonksiyonundan başlayarak
   sayfanın ulaşabildiği her fonksiyonun MIR'ini, generic argümanları yerine konmuş hâliyle
   derleyiciden ister. Buna, Rusterpret'ın ilk başlatılışında MIR'leriyle birlikte hazırladığı
   standart kütüphanenin fonksiyonları da dâhildir.
4. MIR, Rusterpret'a ait talimatlara çevrilir. Bunlar baytlar üzerinde çalışır: boyutlar, alan
   ofsetleri ve enum'ların yerleşimi derleyicinin kendisinden gelir. Analiz süreci, standart
   kütüphanenin çevrilmiş fonksiyonlarını aynı sayfanın bir sonraki hazırlaması için saklar,
   talimatları ve sabitleri de sunucuya geri gönderir. Saklanan kütüphane fonksiyonları bir kez
   taşınır: bir sayfanın ilk hazırlamasından sonra yalnızca yeni eklenenler gönderilir.
5. Rusterpret'ın kendi yorumlayıcısı bunları sunucunun içinde, istek başına sabitler, bir yığın ve bir
   heap içeren tek bir bellek bloğunda yürütür.
6. Sonuç HTTP yanıtı olarak gönderilir: bir tamsayı düz metin olarak, metin HTML olarak, bir sayfa
   yanıtı da durum koduyla, `Location` başlığıyla ve HTML olarak gövdesiyle.

Sunucu, kullanıcı kodu için asla `cargo run` çalıştırmaz, asla üretilmiş bir native program başlatmaz
ve asla Miri kullanmaz. Standart kütüphane de kullanıcı kodu gibi yorumlanır. Yorumlayıcının kendisinin
sağladıkları (bellek ayırma, C kütüphanesinin ayırıcısı için de, bir panic'in mesajı ve ardından gelen
geri sarma, intrinsic'ler, matematik fonksiyonları, rastgele baytlar, standart çıktı, saat, sunulan
klasörün altındaki dosyalar ve kütüphanenin runtime'ının `main` öncesinde ve sonrasında
yaptıkları) değişiklik günlüğünde listelenmiştir.

### Canlı yenileme

Rusterpret her istekte sayfanın dosyasını okur ve içeriğini o dosya için en son hazırladığı içerikle
karşılaştırır. Yalnızca yeni içerik yeniden hazırlanır. Hazırlanmış talimatlar sonraki her istekte
yeniden kullanılır. Bozuk ya da desteklenmeyen bir dosya da aynı şekilde hatırlanır, böylece her
istekte yeniden analiz edilmez.

Her sayfa kendi başına hazırlanır. Bir sayfa analiz edilirken hazırlanmış sayfalar yanıt vermeye devam
eder, aynı yeni içerik için gelen istekler de tek bir ortak hazırlamayı bekler.

Bir sayfa, hangi dosyalardan oluşturulduğunu bilir: modülleri, dâhil ettiği dosyalar ve derleyicinin
arayıp bulamadığı modül dosyaları. Bunlardan biri değiştiğinde ya da ortaya çıktığında sayfa yeniden
hazırlanır, onu kullanan diğer her sayfa da öyle. Sayfa hazırlanırken bunlardan biri değişirse,
hazırlığı başlatan istek onun sonucunu alır; onu bekleyen istekler ise tek bir yeni hazırlığı
paylaşır.

Altı yanıt başlığı bunu görünür kılar:

| Başlık | Anlamı |
| --- | --- |
| `X-Rusterpret-Version` | sunucu başladığından beri hazırlanan dosya içeriklerinin sayacı |
| `X-Rusterpret-Prepared` | içeriği bu istek hazırladıysa `fresh`, başka bir isteğin hazırlamasını beklediyse `shared`, aksi hâlde `reused` |
| `X-Rusterpret-Error` | başarısızlığın türü: `diagnostic`, `unsupported`, `runtime` veya `compiler`. Başarılı yanıtta bulunmaz |
| `X-Rusterpret-Error-Kind` | bir başarısızlıkta ne olduğu: `panic`, `overflow`, `index` ve `error` üyesinin öteki türleri, bkz. [İşlemler](#i̇şlemler). 0.1.23'ten beri |
| `X-Rusterpret-Steps` | bu istekte yürütülen yorumlayıcı adımları |
| `X-Rusterpret-Hidden` | aynı adlı bir `.rs` dosyasının gizlediği `.html` dosyası |

### Yanıtlar

| Durum | Durum kodu | Gövde |
| --- | --- | --- |
| Sayı | 200 | düz metin olarak sayı, örneğin `16` |
| Metin | 200 | HTML olarak metin |
| Sayfa yanıtı | kendi durum kodu | HTML olarak gövdesi, varsa `Location` ile |
| Bir klasörün diğer dosyası | 200 | dosya, uzantısının tipiyle |
| Sonunda `/` olmayan klasör | 301 | `/` eklenmiş hâliyle `Location` |
| `x` tekrarlanmış, bir `i32` değil ya da `run` onu aldığı hâlde eksik | 400 | `x` ile ilgili sorunun ne olduğu |
| Adres için sayfa veya dosya yok, bir `.rs` kaynağı, adı nokta ile başlayan bir dosya ya da klasör | 404 | hangi dosyaların arandığı |
| `GET` ve `POST` dışında bir metot | 405 | `Allow: GET, POST` |
| `pub fn post` içermeyen bir sayfa ya da bir dosya için bir form | 405 | `Allow: GET` |
| Başka bir host'tan ya da kökenden gelen bir form | 403 | kısa bir bildirim |
| `application/x-www-form-urlencoded` olmayan bir form | 415 | kısa bir bildirim |
| 64 KiB'tan büyük bir form | 413 | kısa bir bildirim |
| Eksik, tekrarlanmış ya da tipine uymayan bir form alanı | 400 | alanla ilgili sorunun ne olduğu |
| İstek başlık bölümü başlamış ama 5 saniye sonra tamamlanmamış | 408 | kısa bir bildirim |
| İstek başlık bölümü 8 KiB'tan büyük | 431 | kısa bir bildirim |
| Dosya derlenmiyor | 500 | derleyicinin tanılama mesajı, JSON'un saydığı biçimde 128 KiB'a kadar değiştirilmeden |
| Hiçbir şeyin yakalamadığı bir panic (taşma, indeks, `unwrap`, `panic!`) ya da ulaşılan bir sınır | 500 | fonksiyon, konum ve native Rust'ın yazdıracağı mesaj |
| Program, Rusterpret'ın henüz çalıştıramadığı bir şeye ulaştı | 501 | neye ulaşıldığı |
| Dosya okunamıyor | 500 | nedeni |
| crates.io'dan bir crate `#![feature]` açıyor ya da projenin derlendiği bir manifest veya yapılandırma cargo'nun kararsız bir özelliğini istiyor ve cargo başarısız oluyor (0.1.44'ten beri; önceden bir 500) | 501 | crate ya da isteyen dosya |
| Bir sayfa, bir modül ya da bir kütüphane adlandırılmış bir boruyu, bir soketi ya da bir aygıtı içine alıyor (0.1.28'den beri) | 501 | dosya. Derleyici onda bekler ya da onu sonsuza kadar okurdu |
| Desteklenen bölümün dışında kalan geçerli Rust | 501 | konum ve yapı |
| Analiz süreci başarısız oldu (derleyici panic'i, abort, sürecin öldürülmesi) | 503 | ne olduğu. Sonraki istek yeni bir analiz süreci başlatır |
| cargo'nun kendisinin okuyamadığı bir cargo dosyası: bir yapılandırmanın ya da `Cargo.lock`'un yerinde bir klasör, bir sözdizimi hatası, okuma hakkı olmayan bir dosya | 500 | yol ve cargo'nun gerekçesi, `cargo run` nasıl başarısız oluyorsa öyle |
| Rusterpret'in bilerek kabul etmediği bir cargo dosyası: adlandırılmış bir boru ya da başka bir özel dosya, 16 MiB'den büyük bir dosya, bir yapılandırmada `paths`, bir yapılandırmanın `include` ile aldığı ve boru olan ya da 16 MiB'den büyük bir dosya, bu türden 64'ten fazla dosya, arayüzün arkasında, sunulan klasördeki bir yapılandırmanın dahil ettiği ve sunulan klasörün dışında kalan bir dosya ile orada dahil edilen ve bir bağlantı üzerinden ulaşılan ya da ikinci bir adı olan bir dosya, bir yapılandırmanın satır sonu içeren bir değeri, `resolver.lockfile-path` ve `build.build-dir`, dosya olmayan bir şey içeren bir dizin kaynağı | 501 | dosya ya da ayar ve gerekçe |
| Önbellek klasörünün üstündeki bir cargo yapılandırması standart kütüphanenin hazırlanmasını engelliyor | 501 | dosya ya da anahtar ve çıkış yolu, bkz. [Bilinen sınırlar](#0149-sürümünün-bilinen-sınırları). Sonraki istek onu yeniden hazırlar |
| Önbellek klasöründe bir projenin klasöründeki bir şey bir bağlantı ya da Rusterpret'in oraya koyduğundan başka türde, ya da bir çalıştırmanın klasörüne ait yerde bir bağlantı ya da bir dosya duruyor (0.1.49'dan beri) | 503 | yol ve onu kaldırman gerektiği. Hiçbir şey yazılmaz, bkz. [Bilinen sınırlar](#0149-sürümünün-bilinen-sınırları) |
| Bir cargo çağrısı `--cargo-limit` değerinden uzun sürdü | 503 | sınır. Sonraki istek yeniden hazırlar |
| Başka bir süreç standart kütüphanenin hazırlığını `--cargo-limit` değerinden uzun tuttu (0.1.32'den beri) | 503 | sınır. Sonraki istek yeniden dener ve öteki sürecin hazırladığı kütüphaneyi alır |
| Standart kütüphane, onsuz bir başlatmadan sonra hâlâ hazırlanıyor ve istek `--analysis-limit` kadar bekledi (0.1.32'den beri) | 503 | sınır. Hazırlık sürer ve istekler onu paylaşır |
| Hazırlık, sınırından uzun sürdü | 503 | sınır, isteğin boş bir analiz sürecini ne kadar beklediği ve analizin ne kadar sürdüğü ya da hiçbir analiz sürecinin boşalmadığı, ve sınırın nasıl değiştirileceği. Durdurulan bir analiz süreci sonraki istek için yenisiyle değiştirilir |

Hiçbir şey göndermeyen bir bağlantı yanıt verilmeden kapatılır. Tarayıcılar bu tür bağlantıları
önceden açar.

Düzeltmeden sonra aynı adres, yeniden başlatmaya gerek kalmadan tekrar çalışır. Analiz sürecinin
başarısız olması sunucuyu asla sonlandırmaz: hazırlanmış sayfalar yanıt vermeye devam eder ve
başarısız olan içerik sonraki istekle yeniden analiz edilir.

Bir hazırlık 30 saniye sürebilir: boş bir analiz sürecini bekleme süresi (aynı anda en fazla dört
analiz süreci çalışır) ve analizin kendisi birlikte. Analiz süreci o zamana kadar yanıt vermediyse
Rusterpret onu durdurur. Bekleyen istek ve onunla birlikte bekleyen her istek aynı 503 yanıtını
alır; bu yanıt isteğin ne kadar beklediğini ve analizin ne kadar sürdüğünü söyler. Diğer sayfalar
yanıt vermeye devam eder ve sonraki istek yeni bir analiz başlatır. `--analysis-limit` başka bir
sınır belirler. 30 saniyenin dayandığı ölçümler [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

0.1.27'den beri bir analiz süreci, derleyici oturumunu kapatmadan önce yanıt verir. Bu süreci alan
sonraki istek önce bu kapanışı bekler, en fazla bir saniye; o zamana kadar bitmeyen süreç
durdurulur, sunucunun çıktısı kapanışı adlandırır ve istek yeni bir analiz sürecine gider.
`--analysis-limit` 1 saniye olduğunda bu bekleme isteği sınırın 503 yanıtına götürebilir.

0.1.28'den beri cargo'nun yeniden derlediği bir crate yeniden çevrilir: bir analiz süreci
derleyicinin her crate'e verdiği hash'i not eder ve bir crate'in başka bir hash'i olduğunda bir
sayfa için tuttuklarını bırakır. 0.1.15'ten 0.1.27'ye kadar böyle bir sayfa, sunucu yeniden
başlayana kadar crate'in eski koduyla yanıt veriyordu. Arayüz olmadan, adlandırılmış bir boruyu
içine alan bir crate cargo içinde, yerelde olduğu gibi, `--cargo-limit` sınırına kadar bekler ve 503
yanıtını alır.

### Çalışma zamanı hataları ve sınırlar

Aritmetik, Rust'ın debug derlemesindekiyle birebir aynı şekilde denetlenir, çünkü denetimler aynı
koddur. Hiçbir şeyin yakalamadığı bir panic, yolu üzerindeki yıkıcılar çalıştıktan sonra, sunucuyu
değil, isteği sonlandırır:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Arayüz üzerinden aynı hata veri olarak gelir; türü, yeri ve çağrı zinciriyle: `error` üyesi, bkz.
[İşlemler](#i̇şlemler).

Her istek en fazla 100,000,000 adım yürütebilir, en fazla 1,000 çağrıyı iç içe yapabilir, 4 MiB'lık
bir yığın ve 64 MiB'lık bir heap kullanabilir. Kontrolden çıkan bir program açık bir mesajla durdurulur
ve sunucu erişilebilir kalır. Linux test makinesinde adım sınırına yaklaşık 0.5 saniye sonra ulaşılır.

Bu bütçe çalışan sayfaya aittir ve adımlarla sayılır. Bir dosya kilidi için yapılan bekleme adım
saymaz, çünkü sayfa beklerken hiçbir iş yapmaz; onun zamanla ölçülen kendine ait bir sınırı vardır:
30 saniye ya da `--lock-limit`. Bir süre beklemek de adım saymaz ve sabit bir sınırı vardır: bir
istekte 10 saniye, bkz. [Thread'ler](#threadler). Bir analizin sınırı ise sayfanın hazırlanmasına
aittir ve zamanla ölçülür.

### Thread'ler

0.1.47'den itibaren bir sayfa Linux'ta thread başlatabilir. Bunlar sistemin değil, yorumlayıcının
thread'leridir: bir isteğin bütün thread'leri o isteğin tek makinesinde, birer birer çalışır. Bir
thread beklemeye geçene kadar (bir kilit, bir `Condvar`, bir kanal, bir `join`, `park` için), sırayı
bırakana kadar (`yield_now`, `spin_loop`) ya da bitene kadar çalışır; sonra çalışabilen bir sonraki
devam eder. Başka hiçbir yerde hiçbir thread kesilmez. Böylece aynı sayfa için aynı girdiyle yapılan
iki istek aynı yolu aynı sayıda adımla izler ve bir sayfanın hesapladığı şey bir yarışa bağlı olmaz.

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

Bütün thread'lerin adımları isteğin tek sınırına sayılır, bellekleri de öyle: başlatılan bir
thread'in yığını 2 MiB'dır ya da `Builder::stack_size` ne isterse odur ve heap'in 64 MiB'ından
alınır. Böylece varsayılan yığınla bir istek aynı anda 31 thread tutar ve yalnızca daha küçük
yığınlar isteyen bir sayfa öteki sınıra, bitmemiş 256 thread'e ulaşır. Bellek ya da bu sayı
tükendiğinde `spawn`, sınırındaki bir sistemde olduğu gibi `Os { code: 11, kind: WouldBlock, .. }`
ile başarısız olur. Bu hatayı ele alan bir program daha az thread'le devam eder, `thread::spawn`
kullanan bir program ise panik yapar: hepsi bekleyen 400 thread başlatan bir sayfa native olarak
400 başlatılmış thread sayar, burada 31. Sonuçlar, programın onları sabitlediği yerde native Rust
ile karşılaştırılır: bir thread'in `join`'e döndürdüğü, bir kilidin, bir kanalın ya da bir
atomic'in sonunda tuttuğu.

Beş şey native bir programdan farklıdır ve her biri bu sürümün bir sınırıdır:

1. **Bunu söylemeden bekleyen bir thread yanıtını hiç almaz.** Şöyle bir döngü:
   `while !flag.load(Ordering::SeqCst) {}`, başka bir thread'i bir sistem çağrısı olmadan,
   `yield_now` olmadan ve `spin_loop` olmadan bekler. Native olarak öteki thread bu arada bayrağı
   ayarlar. Burada o hiç çalışmaz ve istek adım sınırında 500 ile sona erer. Başarısız olur; asla
   yanlış bir değer hesaplamaz. Döngüde `std::hint::spin_loop()` ya da `thread::yield_now()` varken
   native olarak olduğu gibi çalışır.
2. **Bir yığın sınırı native olarak olduğundan daha erken gelebilir.** Bir thread'in yığını native
   olarak sahip olduğu boyuttadır, ama yorumlayıcının bir çerçevesi derlenmiş fonksiyonun çerçevesi
   değildir. Bir thread'deki derin bir özyineleme, native thread'in hâlâ yeri varken
   `stack limit of 2 MiB exceeded` ile sona erebilir; asla tersi olmaz.
3. **İlk thread bittiğinde ötekiler bırakılır.** `run` döndükten sonra başlatılmış thread'ler
   yalnızca isteğin sonu onlardan birini beklerken devam eder. Kimsenin join etmediği bir thread
   durduğu yerde kalır ve daha sonra yapacağı şey gerçekleşmez; native olarak ise çalışmaya devam
   edebilirdi. Herhangi bir thread'deki `exit`'ten ve ilk thread'deki bir hatadan sonra ötekiler
   hemen bırakılır ve yanıt o çıkış ya da o hatadır. `exit`'i çağıran thread native olarak olduğu
   gibi kapatılır: thread'e yerel değerleri bırakılır ve standart çıktının tamponunda duran şey
   yazılır. Bir isteğin sonunun, bırakılmış bir thread'in tuttuğu bir kilide ihtiyaç duyduğu yerde
   native program askıda kalır, çünkü o thread kilidi asla serbest bırakmaz. Burada dönen bir istek
   bir kilitlenme olarak biter, panik ya da `exit` ile biten bir istek ise o yanıtı korur.
4. **Aynı anda birkaç thread'in yazdığı çıktının sırası karşılaştırılmaz.** Yukarıdaki sırayı izler
   ve her çalıştırmada aynıdır, ama native bir programın gösterebileceği sıralardan biridir, onun
   gösterdiği sıra değil.
5. **Başlatılan bir thread, onu başlatan thread beklemeden ya da sırayı bırakmadan çalışmaz.** 40
   thread başlatan ve tutamaçlarını bırakan bir döngü aynı anda 40 yığın tutar ve 32'ncide
   `WouldBlock` ile başarısız olur; native olarak ise her thread bir sonraki başlamadan önce biter:

   ```rust
   for round in 0..40 {
       drop(thread::spawn(move || round));
   }
   ```

   Bir `join` ile ya da her başlatmadan sonra bir `thread::yield_now()` ile 40'ının hepsi çalışır.

Bütün thread'leri bekleyen ve bir başkasını uyandırabilecek hiçbiri kalmamış bir sayfa native olarak
askıda kalırdı. Burada hemen 500, `X-Rusterpret-Error: runtime` ve
`X-Rusterpret-Error-Kind: deadlock` ile sona erer:
`every thread of the page waits and none can wake another`. Bu bilerek, sonsuza dek bekleyen native
programın yaptığı şey değildir; `lock`, zaman sınırına ulaşan bir dosya kilidi beklemesinin türü
olarak kalır.

0.1.48'den itibaren bir sayfa Linux'ta, thread'li ya da thread'siz, bir süre bekler:
`thread::sleep`, `park_timeout`, `recv_timeout`, `Condvar::wait_timeout` ve `wait_timeout_while`.
Süre gerçekten, makinenin saatinde beklenir. Zamanında uyandırılan bir bekleme native olarak olduğu
gibi yanıt verir, uyandırılmayan da zamanı geldiğinde native olarak olduğu gibi yanıt verir. Aynı
anda uyuyan thread'ler birlikte bekler: her biri 6 saniye uyuyan iki thread isteğe 12 değil, 6
saniyeye mal olur ve makine yalnızca hiçbir thread çalışamazken uyur. Başka hiçbiri çalışamazken ve
en az biri uyurken sırayı art arda 128 kereden fazla bırakan (`yield_now`, `spin_loop`) bir thread
de makineyi bekletir; en erken zamana kadar ve en fazla 1 ms. Böylece uyuyan thread'lerin yanında
`while !handle.is_finished() { thread::yield_now() }` native olarak olduğu gibi yanıt verir. Bu
bekleme aşağıdaki sınıra sayılır ve böyle bir döngü ilk 128 turundan sonra saniyede yaklaşık 1,000
tur yapar; uyuyan bir thread olmadan hiçbir şey değişmedi. Tık, tek başına sırayı bırakan bir thread
gerektirir: iki ya da daha fazla thread bir uyuyanın yanında sırayı bıraktığında biri her zaman
çalışabilir ve bir zaman gelene ya da adım sınırı isteği sona erdirene kadar, böyle iki thread'in
native olarak döndüğü gibi, ara vermeden dönerler. Native Rust ile karşılaştırılanlar: bir sayfanın
en az istediği kadar uyuması, uyuyan thread'lerin hangi sırayla uyandığı ve zaman sınırlı bir
beklemenin ne döndürdüğü. Bir beklemenin istenenden ne kadar uzun sürdüğü karşılaştırılmaz, bir
zamanın ve bir uyandırmanın aynı anda geldiği yerdeki sıra da karşılaştırılmaz.

Burada iki şey bilerek native programın yaptığı şey değildir:

- **Bir istek en fazla 10 saniye bir süre bekler;** bütün istek boyunca makinenin saatinde sayılır.
  Sınır, adım sınırı gibi sabittir ve hiçbir seçenek onu değiştirmez. Makine asla onun ötesinde
  uyumaz: onu aşacak bir bekleme isteği hemen, o beklemeden önce 500,
  `X-Rusterpret-Error: runtime` ve `X-Rusterpret-Error-Kind: wait` ile sona erdirir. Böylece
  `thread::sleep(Duration::from_millis(10_000))` 10 saniye sonra döner, `10_001` ile ise istek
  milisaniyeler içinde biter; native program ise uyur ve devam eder. Bu, hiçbir thread'in
  çalışamadığı yerde geçerlidir. Sınırın ötesinde uyuyan bir thread'in yanında bir thread sırayı
  bıraktığında, tıklar sınıra kadar çalışır ve `wait` 10 saniye sonra gelir: sırayı bırakan thread
  uyuyanı beklemek zorunda değildir ve geride bıraktığı bir thread hâlâ uyurken dönen bir sayfa,
  native olarak olduğu gibi hemen yanıt verir. Bir kilit ya da bir kanal için süresiz bir bekleme
  sayılmaz; kimsenin bitiremediği yerde önceden olduğu gibi bir `deadlock`'tur.
- **`std::thread::available_parallelism()` makinede ne olursa olsun 1 yanıtını verir,** çünkü bir
  isteğin thread'leri tek bir yorumlayıcıda sırayla çalışır. Tek bir işlemciye bağlı native bir
  programla karşılaştırılır (`taskset -c 0`).

Bir sayfa uyurken sunucu başka isteklere yanıt verir. Bağlantıyı kapatan bir istemci isteğini sona
erdirmez: sayfa sonuna ya da sınıra kadar uyumaya devam eder. Playground'da da aynı 10 saniye
geçerlidir. Bir oturumun çağrıları birbiri ardına çalışır; böylece her biri uyuyan üç çağrı
birbirini bekler, bu sırada başka oturumlar ve playground'un kendisi yanıt verir; `--call-limit`
önceden olduğu gibi dışarıdan izlenir ve çağrısı daha uzun süren bir oturumu sona erdirir; bu, 10
saniyenin altında sayfanın sınırından önce gelir.

`clock_nanosleep` sistem çağrısını elle çağıran bir sayfa, `CLOCK_MONOTONIC` dışındaki her saat
için ve başka bayraklar için 501 alır ve `FUTEX_CLOCK_REALTIME` ile `futex` 501'dir. macOS'te
`available_parallelism` ve süreli her bekleme 501 ile yanıtlanır: `thread::sleep`,
`Condvar::wait_timeout`, ve beklemek zorunda kalacakları yerde `park_timeout` ve `recv_timeout`.
Sıfır süreli bir bekleme ve thread unpark edildiği ya da bir mesaj orada olduğu için beklemesi
gerekmeyen bir bekleme native olarak olduğu gibi yanıt verir. 0.1.47'ye kadar orada `park_timeout`
hemen dönüyordu ve `recv_timeout` süresi dolana ya da adım sınırına kadar bir işlemciyi meşgul
ediyordu. Bu ikisinin reddi bir Mac'te 20 ms, 3 s ve 15 s ile çalıştırıldı.
`futex` sistem çağrısını elle çağıran bir sayfa, `FUTEX_PRIVATE_FLAG`
olmayan her işlem için 501 alır, çünkü burada süreçler arasında paylaşılan bir futex yoktur.
macOS'te bir thread'in başlatılması, 0.1.47'den önce olduğu gibi, 501 `the start of a thread` ile
yanıtlanır.

0.1.48'den itibaren thread'ler ve bir süre beklemeler crates.io'dan bir crate'te ve
`--analysis-memory` altında da çalıştırılır. Henüz denetlenmedi: aarch64 üzerinde Linux, macOS ve
kararsız (unstable) olan `thread::sleep_until`.

## MCP ve API

Rusterpret ile elle yaptığın her şeyi bir program da yapabilir: sayfaları listelemek, kaynak
dosyalarını okuyup yazmak, bir sayfayı değerlerle çalıştırmak, derleyicinin uyarılarını ve tanılama
mesajlarını veri olarak okumak ve sunucunun log'a yazdıklarını okumak. İki giriş yolu vardır ve ikisi de aynı on bir işlemi sunar:

- Model Context Protocol konuşan asistanlar için bir MCP sunucusu,
- betikler ve editörler için JSON kullanan bir HTTP API'si.

### İşlemler

| İşlem | Ne yapar | Dosyaları değiştirir |
| --- | --- | --- |
| `about` | sürüm, toolchain, neyin sunulduğu, bir tarayıcının siteye hangi adresten ulaştığı, bir isteğin sınırları, kaç sayfanın hazırlanmış olarak tutulduğu | hayır |
| `pages` | klasörün her dosyası ve varsa onun için yanıt veren adres | hayır |
| `describe` | bir sayfayı bir isteğin yapacağı gibi hazırlar: `run` fonksiyonunun parametreleri ve bunların Rust tipleri, ne döndürdüğü, form kabul eden bir sayfa için `post` fonksiyonunun parametreleri, hangi dosyalardan oluşturulduğu ve derleyicinin uyarıları ya da tanılama mesajı | hayır |
| `run` | bir sayfayı adlarıyla verilen değerlerle çalıştırır, tam olarak bu parametreleri taşıyan bir `GET` isteğinin yaptığı gibi; ya da `form` ile bu alanları `POST` kullanarak bir form olarak gönderir ve buna sayfanın `pub fn post` fonksiyonu yanıt verir | çalıştırdığı sayfa üzerinden |
| `get` | herhangi bir adresi bir tarayıcının alacağı gibi yanıtlar, sayfa da olsa dosya da olsa | çalıştırdığı sayfa üzerinden |
| `evaluate` | `pub fn run` içeren bir kaynak metnini dosya yazmadan analiz eder ve çalıştırır; `form` ile ise metnin `pub fn post` fonksiyonunu çalıştırır | çalıştırdığı sayfa üzerinden |
| `read` | bir dosyanın içeriği, Rust kaynakları dâhil | hayır |
| `write` | bir dosyayı metinden ya da base64'ten oluşturur veya yenisiyle değiştirir, ona giden yoldaki klasörleri de oluşturur | evet |
| `move` | bir dosyayı ya da klasörü taşır veya yeniden adlandırır. Hiçbir şeyin üzerine yazmaz: yeni yol boş olmak zorundadır | evet |
| `remove` | tek bir dosyayı ya da tek bir boş klasörü siler | evet |
| `log` | sunucu log'unun satırları: hazırlamalar, istekler ve sayfaların yazdırdıkları, başarısız olan bir istekte de onun `error` üyesi | hayır |

`run`, `get` ve `evaluate` bir tarayıcının aldığını döndürür: `status`, `content_type`, `headers` ve
`body`, ayrıca `printed` içinde sayfanın standart çıktıya ve standart hataya yazdıkları. Derlenmeyen
bir sayfa başarısız bir işlem değildir. Tarayıcıdaki gibi, 500 durum kodunu ve `body` içinde tanılama
mesajını taşıyan bir yanıttır.

Bir sayfadan gelen bir yanıt ayrıca `diagnostics` taşır: derleyicinin çalışan kaynak hakkında
bildirdikleri, kabul ettiği bir sayfanın uyarıları ve kabul etmediği bir sayfanın hataları ve
uyarıları. Her girdide `level`, `code` (lint, örneğin `unused_variables`, ya da hatanın kodu, örneğin
`E0308`), `message`, `file`, `line`, `column`, `end_line`, `end_column` ve derleyicinin `notes`
alanı metin olarak bulunur. `version`, girdilerin ait olduğu hazırlanmış durumu, yani
`X-Rusterpret-Version` ve `describe` tarafından taşınan sayacı adlandırır; böylece yerine başkası
konmuş kaynak hakkındaki bir uyarı hiçbir zaman güncel sanılmaz. Sayfayı hazırlanmış bulan bir istek,
ikinci bir analiz olmadan aynı girdileri alır. `describe` aynısını taşır, `evaluate` ise girdileri
sürüm olmadan taşır. JSON'da kaçış dizileri dahil yazıldıkları biçimde toplamda en fazla 128 KiB ile
en fazla 1,000 girdi gelir; JSON'da 4,096 bayttan uzun bir mesaj ya da not kesilir ve atlanan bayt
sayısıyla biter; girdiler atlandığında `truncated`
bunu, `omitted` ise kaç tane atlandığını söyler. Girdiler derleyicinin onları bildirdiği sırayla
gelir; farklı fonksiyonlar arasında bu sıra, `rustc` ile de olduğu gibi, bir hazırlamadan diğerine
değişebilir, bu yüzden ona güvenme. Sunulan klasörün içindeki bir dosya oradaki yoluyla, dışarıdaki
bir dosya bir yer tutucuyla adlandırılır, standart kütüphane için `<toolchain>`; hiçbir alan bir
kaynak satırı içermez. Başka bir crate'in bir makrosunun içindeki bir hata için girdiler,
`rustc --error-format=json` gibi makronun içindeki yeri adlandırır; metin ise makronun çağrıldığı
yeri adlandırır. `body` içindeki ve tarayıcıdaki metin, JSON'un saydığı biçimde 128 KiB'a kadar
derleyicinin değiştirilmemiş metnidir: daha uzun bir metin kesilir ve son satırı kaç baytın
atlandığını söyler. Böylece ikisini birden taşıyan bir yanıt, sonucu iki kez yazan MCP üzerinden de
1 MiB'ın altında kalır. Bir gövdenin 1,048,576 baytlık sınırı, 0.1.2'den beri olduğu gibi baytları
oldukları gibi sayar.

0.1.23'ten beri, sayfanın kendi yanıtı olmayan bir yanıt ayrıca `error` taşır: nedeni, veri olarak.
`class`, `X-Rusterpret-Error` başlığının değeridir. `kind` ne olduğunu söyler: bir panik için
`panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` ve `unwrap_err`; bir isteğin
sınırı için `stack`, `steps`, `memory` ve `lock`; 0.1.47'den itibaren thread'lerinin hepsi bekleyen
bir sayfa için `deadlock`; 0.1.48'den itibaren 10 saniyeden uzun bir süre bekleyecek olan bir
istek için `wait`; bir son için `abort`, `exit` ve `access`; bir
sayfanın burada yapamadığı şey için `unsupported`, `outside` ve `hidden`; bir yanıtın taşıyamayacağı
durum kodu ya da hedef için `response`; çalıştırılmamış bir sayfa için de `diagnostic`,
`unsupported` ve `compiler`. Bir paniğin türü, mesajının metninden değil, onu başlatan standart
kütüphane işlevinden okunur; bu sürümün bilmediği bir yol `panic` olur ve bilmediği bir türle
karşılaşan istemci onu `panic` gibi ele alabilir. `message` yeri olmadan mesajdır, `location` içinde
`file`, `line` ve `column` vardır, bir panikte yerel Rust'ın adlandırdığı yer, `function` ise
gövdenin suçladığı işlevdir. `trace` çağrı zinciridir, en içteki önce: sayfanın ya da yerel bir
kütüphanenin işlevi durduğu yerle, standart kütüphanenin ya da bir bağımlılığın işlevi yalnızca
adıyla gelir. `version`, `diagnostics` içindeki gibi hazırlanmış durumdur. [Adresten gelen bir
değer](#adresten-gelen-bir-değer) bölümündeki sayfa ve `x=2000000000` için:

```json
{"version":1,"class":"runtime","kind":"overflow","status":500,"message":"attempt to multiply with overflow","function":"double","location":{"file":"hello.rs","line":2,"column":5},"trace":[{"function":"double","file":"hello.rs","line":2,"column":5},{"function":"run","file":"hello.rs","line":6,"column":27}],"truncated":false,"omitted":0}
```

`describe` aynı üyeyi reddedilen bir sayfa için taşır, `evaluate` onu sürüm olmadan taşır, `log` ise
isteğin satırında taşır; böylece günlüğü okuyan bir program, bir tarayıcının yaptığı isteğin
hatasını alır. Bir mesaj en fazla 4,096 bayt JSON tutar ve `diagnostics` içindeki gibi kesilir, bir
işlevin adı en fazla 256 bayt, `trace` ise en fazla 32 çağrı tutar: daha uzun bir zincirin en içteki
24 ve en dıştaki 8 çağrısı, `truncated` ile ve aralarında dışarıda bırakılan çağrılar için `omitted`
ile. Sunulan klasörün dışındaki bir dosya, `diagnostics` içindeki gibi bir yer tutucuyla
adlandırılır. Reddedilen bir sayfada `message` gövdenin metnidir, fazlası değil. Gövde ve öteki
başlıklar 0.1.22'de ne idiyse odur. Yorumlayıcının kendi hatası `error` taşımaz; bunu durum kodu,
başlığı ve gövdesi söyler. Tür, kaynaktaki niyeti değil, standart kütüphanenin izlediği yolu izler:
eksik bir anahtarla `map[key]`, kütüphane orada `expect` çağırdığı için `expect_none` olur. Arayüz
açıkken, bir çalışma zamanı hatasının gövdesi, `printed` ve günlük, sunulan klasörün dışındaki bir
dosyayı 0.1.23'ten beri aynı yer tutucularla adlandırır; daha önce cargo home içindeki bir crate'in
tüm yolunu adlandırıyorlardı. 0.1.24'ten beri yer tutucuyu programın kendisi taşır: bir sayfanın
yakaladığı bir paniğin yeri, bir crate'in `file!()` değeri ve manifestinin klasörü, bir sayfa onları
hangi biçimde dışarı verirse versin, daha değer olarak `<cargo-home>/…`, `<toolchain>/…` ya da
`<outside>/…` olur ve derleyicinin bir tanılamasının metni de onları böyle adlandırır; bkz.
[Arayüz açıkken bir sayfa neleri okuyabilir](#arayüz-açıkken-bir-sayfa-neleri-okuyabilir). Kendisi reddedilen bir
işlem, örneğin klasörün dışındaki bir yol için `read`, eskisi gibi kendi HTTP durum koduyla ve
`kind` ile `message` içeren bir `error` nesnesiyle yanıt verir: bu, işlemin yanıtıdır, bir sonucun
üyesi değildir.

MCP sunucusunun talimatları, `new-page` prompt'u ve `describe` ile `run` açıklamaları, `pub fn run`
ve `pub fn post` parametrelerinin hangi tiplere sahip olabileceğini, başka bir tipi reddeden 501
yanıtının sözleriyle söyler; böylece bir asistan kuralı ilk sayfasından önce öğrenir.

Bir sayfa sıradan Rust'tır ve sunulan klasörde dosya yazabilir, taşıyabilir ve silebilir; bu yüzden
sayfa çalıştıran `run`, `get` ve `evaluate` da dosyaları değiştirebilir. MCP bunları `write`, `move`
ve `remove` gibi bir şeyi değiştirebilen araçlar olarak işaretler (`readOnlyHint` false,
`destructiveHint` true) ve `GET /.rusterpret/api` bunları `runs_pages` ile listeler. Bir sayfa başka
hiçbir bilgisayara ulaşamaz: bir soket ve bir adın çözümlenmesi isteği 501 ile bitirir, çünkü
yorumlayıcı bu çağrıları çalıştırmaz. Bu yüzden her araç `openWorldHint` false der.

Bir dosya, sunulan klasörün içindeki yoluyla adlandırılır, örneğin `blog/post.rs`. Klasörden çıkan bir
yol, nokta ile başlayan bir ad ve dışarıya ya da böyle bir ada götüren bir bağlantı reddedilir.
Rusterpret bir klasör yerine tek bir dosya sunuyorsa yalnızca o dosya okunabilir ve yazılabilir.
`pages` ve `describe`, dosyaları `read` işleminin kabul ettiği biçimde adlandırır. `pages`, bağlantı
olan bir klasörün içine girmez. `remove` bir bağlantının kendisini siler, götürdüğü yeri asla silmez;
`move` ise bağlantıları taşımaz. Her işlem, bir sayfanın çağrıları gibi, yolunu sunulan klasörün açık
bir tanımlayıcısından başlayarak yürür ve son adı, onu tutan açık klasöre göreli olarak kullanır;
böylece bir yolun denetimi ile kullanımı arasında bir bağlantıyla değiştirilen bir klasör bir işlemi
dışarı götüremez.

Tek bir yanıt bir gövdeden, bir dosyadan ve bir sayfanın yazdırdıklarından en fazla 1,048,576 bayt
taşır. Daha uzun bir gövde kesilir ve bunu `truncated` söyler, daha uzun bir dosyayı `read` reddeder,
`printed_bytes` ise bir sayfanın toplamda ne kadar yazdırdığını söyler. `write`, `read` işleminin
döndürdüğü kadarını kabul eder. Metin, metin olarak gelir. UTF-8 olmayan ya da sekme, satır sonu ve
satır başı dışında kontrol karakterleri içeren içerik base64 olarak gelir; ikisinden hangisi olduğunu
`encoding` söyler. `write` ikisini de aynı şekilde kabul eder, böylece bir görsel bir yerden okunup
başka bir yere yazılabilir.

`pages` en fazla 5,000 dosya listeler ve daha fazlası varsa bunu `truncated` içinde söyler. `log`,
sunucunun sakladığı son 2,000 satırın en yeni 200 satırını, `after` ile de bir satır numarasını
izleyen satırları döndürür. Saklanan satırlar en fazla 512 KiB metin tutar; bu yüzden satırlar uzun
olduğunda sayıları daha az olur. 1,024 bayttan uzun bir satır orada kesilir ve sonuna tam uzunluğu
yazılır.

### Bir asistan için MCP

```console
$ rusterpret mcp ./site
```

Bu komut, standart girdi ve standart çıktı üzerinden MCP konuşur. Bir MCP istemcisi yerel bir sunucuyu
böyle başlatır; yani yukarıdaki satır, istemcine vereceğin komuttur. Çoğu istemci onu şu biçimde alır:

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

Claude Code için aynısı tek bir komuttur. Komut o istemcinin kendi yardım metnine göre yazıldı ve bu
sürüm için çalıştırılmadı:

```console
$ claude mcp add rusterpret -- rusterpret mcp /path/to/site
```

Depo aynı zamanda Claude Code için bir marketplace'tir. Eklentisi, Claude Code'un çalıştığı klasör
üzerinde, sistemin seçtiği bir portla `rusterpret mcp` başlatır:

```console
$ claude plugin marketplace add LEVOGNE/rusterpret
$ claude plugin install rusterpret@rusterpret
```

Eklenti hiçbir program içermez, bu yüzden `rusterpret` `PATH` üzerinde olmalıdır. 2026-12-04
tarihinde MacBook'taki Claude Code 2.1.336 onu bu iki komutla, `LEVOGNE/rusterpret` yerine bu
sürümün bir çalışma kopyasıyla kurdu. Bir klasör için `--scope local` ile kurulduğunda 11 aracını
`/mcp` içinde listeledi ve onun üzerinden bir sayfa oluşturdu. GitHub'dan henüz kurulmadı. Sayfa
önce 501 ile yanıt verdi, çünkü parametresi bir `Option<String>` idi; asistan onu mesaja bakarak
`Option<&str>` olarak düzeltti.

Bu modda hiçbir şey bir portta dinlemez ve token yoktur: Rusterpret ile yalnızca onu başlatan program
konuşabilir. Log standart hataya gider.

Bir port verildiğinde asistan ve sen aynı siteye bakarsınız. Asistan MCP üzerinden çalışır, sen de
sayfaları tarayıcıda açarsın. `about` asistana adresi söyler:

```console
$ rusterpret mcp ./site --port 8787
```

MCP sunucusunun sundukları:

| MCP'nin bölümü | Rusterpret'ın sunduğu |
| --- | --- |
| Araçlar (tools) | on bir işlem. Her birinin bir girdi şeması ve bir çıktı şeması vardır. Bir sonuç `structuredContent` olarak ve aynı JSON'u taşıyan bir metin bloğu olarak gelir |
| Kaynaklar (resources) | sunulan klasörün her dosyası kendi `file://` adresiyle, ayrıca yoluyla verilen bir dosya için tek bir şablon |
| Prompt'lar | `new-page`, `fix-page` ve `explain-page`: bir asistanı araçlar boyunca yönlendiren üç yönerge |
| Protokol revizyonları | el sıkışma olmadan `2026-07-28`, `initialize` ile `2025-11-25`, `2025-06-18`, `2025-03-26` ve `2024-11-05`. `2025-03-26` revizyonunun izin verdiği gibi tek bir JSON dizisinde gelen en fazla 16 mesaj, tek bir dizi içinde yanıtlanır |
| Aktarım yolları | standart girdi ve çıktı, ayrıca `--api` ve token ile `/.rusterpret/mcp` adresinde HTTP: her istek için tek bir JSON yanıtı, yanıt istemeyen bir mesaj için de gövdesiz 202 durum kodu |

Reddedilen bir işlem, örneğin klasörün dışındaki bir yol, `isError` ve nedeniyle birlikte gelen bir
araç sonucudur. Bilinmeyen bir araç ve bozuk biçimli bir istek ise protokol hatasıdır.

Rusterpret bildirim göndermez. Bir istemci, değişen bir dosyayı yeniden sorduğunda öğrenir. Örnekleme
(sampling), bilgi isteme (elicitation), tamamlama (completion) ve görevler (tasks) yoktur.

Resmî MCP Registry, bir kaydı bir crate'e o crate'in README dosyasındaki bir satırla bağlar.
Rusterpret için satır şudur:

`mcp-name: io.github.LEVOGNE/rusterpret`

Rusterpret ayrıca [Glama MCP dizininde](https://glama.ai/mcp/servers/LEVOGNE/rusterpret) yer alır. Orada araçlarına göz atabilir, kalite puanını görebilir ve kurmadan önce [MCP Inspector](https://glama.ai/mcp/inspector) ile deneyebilirsiniz.

### HTTP API'si

API, sen açana kadar kapalıdır:

```console
$ RUSTERPRET_TOKEN=my-secret rusterpret serve ./site --api
rusterpret 0.1.49 serving /home/you/site
http://127.0.0.1:8787/
api http://127.0.0.1:8787/.rusterpret/api and mcp http://127.0.0.1:8787/.rusterpret/mcp, token from RUSTERPRET_TOKEN
```

`RUSTERPRET_TOKEN` yoksa Rusterpret her başlatılışta, sistemin rastgele kaynağından aldığı 16 baytla
yeni bir token üretir ve onu o satırda yazdırır.

Kendisi hiçbir dosya yazmayan, taşımayan ya da silmeyen bir işlem, `run`, `get` ve `evaluate` dâhil,
bir sorguyla `GET` ya da bir JSON nesnesiyle `POST` kabul eder. Dosyaları kendisi değiştiren bir
işlem yalnızca `POST` kabul eder:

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

`GET /.rusterpret/api`, işlemleri şemalarıyla birlikte listeler.

| Durum | Durum kodu | Gövde |
| --- | --- | --- |
| İşlem gerçekleştirildi | 200 | JSON olarak sonucu |
| Bir argüman eksik ya da yanlış, ya da işlem `POST` gerektiriyor | 400 | `{"error":{"kind":"invalid","message":…}}` |
| Token yok ya da yanlış | 401 | `unauthorized` türü |
| Sunucunun dokunmasına izin verilmeyen bir yol ya da başka bir kökenden (origin) gelen bir istek | 403 | `denied` türü |
| Böyle bir dosya ya da işlem yok | 404 | `missing` türü |
| `GET` ve `POST` dışında bir metot | 405 | `invalid` türü |
| Token'ı taşıyan bir istekte 4 MiB'tan büyük bir gövde | 413 | kısa bir bildirim |
| `application/json` olarak bildirilmemiş bir `POST` gövdesi | 415 | `invalid` türü |
| Dosya sistemi reddetti | 500 | `failed` türü |

### Ona kim erişebilir

Sunucu, `--api` olsa da olmasa da yalnızca `127.0.0.1` üzerinde dinler. Arayüz bir isteği ancak
token'ı taşıyorsa, sunucunun portuyla birlikte `127.0.0.1` ya da `localhost` adresine gönderilmişse
ve başka bir köken belirtmiyorsa yanıtlar. Bu yüzden tarayıcında açık olan bir web sayfası, aynı
bilgisayarda çalıştığı hâlde onu çağıramaz.

Arayüz açıkken, `--api` ile ya da `rusterpret mcp --port` ile, sunucu bir sayfayı ve bir dosyayı da
ancak istek sunucunun portuyla birlikte `127.0.0.1` ya da `localhost` adresine gönderilmişse
yanıtlar. `Host` başlığında başka bir ad belirten istek 403 ve sorduğu adı alır. Bu, kendi adı
`127.0.0.1` adresine götürülecek şekilde ayarlanmış bir web sayfasını hedefler: onun istekleri hâlâ
o adı taşır. Bir tarayıcıya karşı denenmedi. `--host <name>`, isteğin `Host` başlığını yazdığı
biçimde tam olarak yazılmış bir ad ekler, örneğin `--host dev.example:8787`. Arayüzün kendisi hâlâ
yalnızca `127.0.0.1` ve `localhost` adlarına yanıt verir. Arayüz olmadan `rusterpret serve` eskisi
gibi her ada yanıt verir; böylece kendi sitenin önündeki bir tünel ya da proxy çalışmaya devam eder.

Token'a sahip olan herkes sunulan klasörün içindeki dosyaları yazabilir ve silebilir, klasörün
dışındaki hiçbir şeye dokunamaz. Rusterpret kendi ürettiği token'ı log'una yazdırır; bu yüzden o log'u
kendine sakla ya da `RUSTERPRET_TOKEN` değişkenini ayarla.

### Arayüz açıkken bir sayfa neleri okuyabilir

Bir sayfa Rust kaynağıdır ve Rust kaynağı derlenirken başka dosyaları ve ortamı içine alabilir:
`include_str!("../notes.txt")`, `#[path = "/somewhere/else.rs"]`, `option_env!("HOME")`. Kendi
yazdığın sayfalar için bu sıradan Rust'tır. Senin için sayfa yazan bir program ise bunu, ona hiç
göstermediğin şeyleri okumak için kullanabilir. Bu yüzden arayüz açıkken, yani `--api` ya da
`rusterpret mcp` ile:

- bir sayfa yalnızca arayüzün kendisinin okuyabildiği dosyalardan derlenir: sunulan klasörün
  içindeki, adı nokta ile başlamayan dosyalar; tek bir dosya sunuluyorsa da yalnızca o dosya. Bu
  yüzden bir sayfanın modülleri varsa klasörü sun. Başka her dosya için derleyici, klasörün içindeki
  bir bağlantı oraya götürse bile, onu okuyamadığını bildirir ve tanılama mesajı okunmayan dosyaların
  sayfanın yazdığı haliyle listesiyle biter. Standart kütüphanenin kaynakları okunabilir kalır, çünkü
  tanılama mesajları onlardan alıntı yapar,
- 0.1.25'ten beri derleyici, kendisine reddedilen hiçbir dosyayı kendisi okumaz. `include!` ve
  `#[path]` için onun yerine `compile_error!` içeren bir kaynak metin alır; dosya var olsa da,
  eksik olsa da, bir klasör olsa da, metin olmasa da aynısını; tanılama o dosyayı 1. satırda
  adlandırır. 0.1.24'e kadar derleyicinin ayrıştırıcısı reddedilen bir dosyayı kendiliğinden bir kez
  daha okuyor ve UTF-8 olmadığında ondan bir satır alıntılıyordu; göreli bir yolu da sunucunun
  başlatıldığı klasörden çözüyor ve bir ipucunda o klasörün dosyalarını adlandırıyordu. Analiz artık
  önbelleğin boş bir klasöründe çalışır; bu yüzden kullanılan ve bildirilmeyen bir modül için “use
  `mod x`” ipucu arayüz açıkken artık görünmez ve bir tanılamanın yeri, hiçbir zaman bir bağlantı
  izlenerek değil, adından oluşturulur,
- tek bir dosyanın analizi boş bir ortamla çalışır; bu yüzden `option_env!` hiçbir şey bulmaz ve
  `env!` derlenmez. Bir projede analiz, cargo'nun pakete verdiği `CARGO_PKG_NAME` gibi değişkenlerle
  çalışır, ortamdan başka hiçbir şeyle değil: `[env]` ayarlayan bir cargo yapılandırması projeyi 501
  ile reddeder,
- arayüz açıkken bir proje boş bir ortamda derlenir ve çalıştırılır; ölçü, sunucunun ortamındaki
  değil, boş bir ortamdaki `cargo run` sonucudur. Cargo'nun birim için kendisinin ayarladığı bir
  değişken yerelde olduğu gibi verilir ya da verilmiyorsa 501 ve adıyla reddedilir. Sunucunun
  ortamındaki bir cargo ayarı, sayfa ne sorarsa sorsun projeyi adsız bir 501 ile reddeder. Sunucunun
  başka her değişkeni, örneğin `HOME`, yoktur ve yanıt, sunucuda değişken olsa da olmasa da aynıdır;
  böylece hiçbir sayfa hangi adları ayarladığını öğrenemez,
- çalışan bir sayfa `std::fs` ile yalnızca aynı dosyalara ulaşır: tek bir dosya sunuluyorsa yalnızca
  sunulan dosyaya; aksi halde bir parçası nokta ile başlayan hiçbir yol buna dahil değildir. Başka
  bir yol, klasörün dışındaki bir yol gibi, isteği 501 ile sonlandırır; böyle bir ada ulaşan bir
  listeleme ve böyle bir ada götüren bir bağlantı da öyle. Bir sayfa bağlantıları native olarak
  olduğu gibi taşır, çünkü sunucunun, arayüzün ve derleyicinin denetlediği her yol denetlendiği yerde
  kullanılır; onları native olarak olduğu gibi oluşturur da, yalnızca `..` içeren bir hedef isteği
  501 ile sonlandırır.
- Bir `Cargo.toml` içeren bir projede cargo, projenin adını verdiği manifestleri okur ve bir yol
  bağımlılığı ya da `package.workspace` sunulan klasörün dışındaki bir klasörü adlandırabilir.
  Hiçbir yanıt ve hiçbir günlük satırı böyle bir dosyanın bir satırını ya da paketinin adını
  göstermez. Hatanın türü bir programa, seçtiği bir yolun cargo'nun okuyabildiği bir `Cargo.toml`,
  okuyamadığı birini ya da hiçbirini içerip içermediğini hâlâ söyler; bu böyle kalır, bkz.
  [crates.io'dan bir kütüphane](#cratesiodan-bir-kütüphane).
- Bir workspace'te `members = ["crates/*"]` arayüz açıkken 501 yanıtını verir; bir bölümü `*`, `?`
  ya da noktayı içeren bir kümeyle başlayan her kalıp da öyle. Böyle bir kalıp, cargo'da olduğu
  gibi noktayla başlayan adlara rastlar ve yanıtı bir programa `.env` gibi bir dosyanın orada olup
  olmadığını söylerdi. Arayüzle de arayüz olmadan da çalışan `members = ["crates/[a-z]*"]` yaz ya da
  üyeleri tek tek adlandır; bkz. [Kendi kütüphanelerin](#kendi-kütüphanelerin).
- 0.1.24'ten beri bir program kendi değerlerinden sunulan klasörün dışında hiçbir yer öğrenmez.
  Standart kütüphanenin içindeki bir paniğin yeri `<toolchain>/lib/rustlib/src/rust/library/…` olur
  ve bir crate, `file!()`, içindeki bir paniğin her yeri ve `env!("CARGO_MANIFEST_DIR")` cargo
  home'un altındaki bir crate için `<cargo-home>/` ile başlayacak, başka bir yerdeki bir kaynağın
  crate'i için `<outside>/` ve klasörünün adı olacak biçimde derlenir. Yanıt, cargo home nerede
  olursa olsun aynı baytlardır. Bir tanılamanın metni bu yerleri, daha önce alıntıladığı kaynak
  satırlarıyla birlikte, aynı yer tutucularla adlandırır; 0.1.16 ile 0.1.23 arasında bu metin
  toolchain'in ve cargo home'un yolunu taşıyordu, yanındaki veri ise yer tutucuları,
- 0.1.24'ten beri bir crate'in kodundaki `option_env!` ve `env!` sunucunun değişkenlerinden
  hiçbirini bulmaz: bir crate'in derleyicisi ortamdan `CARGO_PKG_…`, `CARGO_CRATE_NAME`,
  `CARGO_PRIMARY_PACKAGE` ve manifestinin iki yolunu yer tutucu olarak alır. 0.1.23'e kadar bir
  crate `option_env!` ile `PATH`, `HOME`, `TMPDIR` ve cargo'nun ile Rusterpret'in ayarladığı
  yolları okuyordu. Bir dosyayı `concat!(env!("CARGO_MANIFEST_DIR"), "/…")` ile
  içine alan bir crate 0.1.24 ve 0.1.25'te arayüzün arkasında derlenmiyordu; 0.1.26'dan beri
  derlenir, çünkü derleyici dosyayı yer tutucunun arkasında bulur,
- 0.1.26'dan beri arayüz açıkken bir crate, yalnızca kendi klasörünün dosyalarından Rusterpret'in
  içinde derlenir: manifestinin klasörü, dışarı götüren hiçbir bağlantıyı izlemeyen bir dolaşmayla,
  ve standart kütüphanenin kaynakları. Başka bir dosyayı mutlak bir yolla ya da `..` ile içine alan
  bir crate derlenmez, sayfa 500 yanıtını verir ve o dosyanın hiçbir baytı bir yanıta ya da
  günlüğe ulaşmaz. 0.1.25'e kadar gerçek derleyici bir crate'i senin haklarınla derliyordu ve bunun
  için yazılmış bir crate okuyabildiğin her dosyayı, `/proc` üzerinden sunucunun ortamını da,
  içine alabiliyordu. Klasörünün dışındaki bir dosyayı iyi niyetle içine alan bir crate arayüzün
  arkasında artık derlenmez; arayüz olmadan cargo ile olduğu gibi derlenir,
- 0.1.26'dan beri arayüz açıkken bir sayfa ve yerel bir kütüphane hiçbir dosyayı mutlak bir yolla
  içine almaz. Sunulan klasörün bir dosyasını göreli bir yolla, bir crate'in dosyasını da yer
  tutucusuyla, `<cargo-home>/…` ya da `<outside>/…` ile adlandır; ret bunu söyler. Yalnızca
  `include_str!` ve `include_bytes!` sunulan klasörün bir dosyasının mutlak yolunu hâlâ kabul
  eder. 0.1.25'e kadar mutlak bir yolla adlandırılan bir modül, derleyicinin senin koyduğun bir
  bağlantı üzerinden yanında sunulan klasörün dışındaki dosyaları aramasına yol açıyordu, bir
  crate'e giden gerçek bir yol da doğru bir tahmini yanlış olandan ayırıyordu,
- 0.1.26'dan beri bir sayfanın yazdırdıkları ve bir çalışma zamanı hatasının metni, programın
  yazdığı gibi geri gelir. 0.1.23 ile 0.1.25 arasında bu metindeki cargo home'un, toolchain'in ya
  da önbellek klasörünün bir yolu yer tutucusuyla değiştiriliyordu ve bu bir tahmini doğruluyordu,
- **sunulan klasörün yolu gizlenmez.** Arayüzün arkasındaki bir program klasörün nerede olduğunu
  bilir: sayfanın `env!("CARGO_MANIFEST_DIR")` değeri, `std::env::current_dir()`,
  `std::fs::canonicalize` ve `std::path::absolute` onun mutlak yolunu verir, proje hakkındaki bir
  mesaj da öyle,
- 0.1.31'den beri **arayüzün arkasında hiçbir metin değiştirilmez.** Bir programın kendisinin bir
  `compile_error!` içine, derleyicinin alıntıladığı bir satıra, derleyici için bir bayrağa ya da bir
  dosyanın adı olarak yazdığı, cargo home'un, önbellek klasörünün ya da toolchain'in bir yolu,
  doğru da olsa yanlış da olsa yazıldığı gibi geri gelir; bir sayfanın kendisinin adlandırdığı,
  sunulan klasörün dışındaki bir dosya da veride `<outside>` olur. `<cargo-home>/…`, `<cache>/…`,
  `<copy>/…` ve `<toolchain>/…` yer tutucuları yalnızca derleyicinin ya da Rusterpret'in kendine ait
  bir yolu adlandırdığı yerde durur: bir crate, derleyici `<cargo-home>/…` yazısını kendisi
  yazdıracak şekilde derlenir, Rusterpret'in bir mesajı da bir yolu onu yazdığı yerde adlandırır.
  0.1.30'a kadar bir tanılamanın metni cargo home ve önbellek klasörü için değiştiriliyordu ve bu
  doğru bir tahmini doğruluyordu; 0.1.28'e kadar toolchain için de. 0.1.29'dan beri arayüzün
  arkasındaki standart kütüphane, dosyaları `<toolchain>/…` olarak adlandırılacak şekilde
  hazırlanır ve derleyici bunu kendisi yazdırır. Bir sayfa standart kütüphanenin kaynaklarına,
  derleyici gibi, bu yer tutucuyla ulaşır; toolchain'in gerçek yoluyla `include!`,
  `#[path]`, `include_str!` ve `include_bytes!` her mutlak yol gibi reddedilir, böylece doğru bir
  tahmin yanlış bir tahmin gibi yanıtlanır. 0.1.28'e kadar bu kaynaklara giden tahmin edilmiş bir
  yolla `include!` ya da `#[path]` yalnızca tahmin doğruysa derleniyordu,
- **sunucunun sürecinin numarası bir program tarafından bilinir,** yerel olarak olduğu gibi:
  `std::process::id()` onu verir, kimsenin yakalamadığı bir paniğin metni de iş parçacığını
  adlandırır.

Arayüz olmadan hiçbir şey değişmez: `rusterpret serve`, yazdığını ona verdiğin dosyalar ve ortamla
derler; çalışan bir sayfa da klasörün altındaki her dosyaya, adı nokta ile başlayanlara da ulaşır.
Çalışan bir sayfa hiçbir modda ortama ulaşamaz, çünkü yorumlayıcı bu çağrıyı henüz çalıştırmıyor.

## Tarayıcıda bir playground

`rusterpret playground` bir düzenleyici ve bir önizleme sunar: solda `index.rs`, sağda sayfanın
verdiği yanıt. **Save** dosyayı yazar ve önizlemeyi yeniden yükler; derlenmeyen bir sayfa,
önizlemenin yerine derleyicinin tanısını gösterir. Tarayıcı yalnızca bunu gösterir. Derleyicinin
ön ucu ve yorumlayıcı, `serve` komutunda olduğu gibi, komutu çalıştıran makinede çalışır.

```console
$ rusterpret playground
rusterpret 0.1.49 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Adresi açan her sekme kendi oturumunu alır: içinde yeni bir `index.rs` dosyası bulunan bir klasör
ve yalnızca bu klasörü sunan bir Rusterpret. Bir oturumun başladığı sayfa, her biri bir düğmeye
sahip üç işten oluşan bir listedir:

- Bir işin yanındaki "Erledigt" düğmesine bas. Sayfa bunu oturumunun bir dosyasına kaydeder.
- `const KNOPF: &str = "Erledigt";` satırını başka bir etiketle değiştir ve kaydet. Düğmeler yeni
  etiketi taşır ve kapattığın iş kapalı kalır. Oturum devam etti, yalnızca sayfası yeni.
- Adresi ikinci bir sekmede aç. Bu sekme değiştirilmemiş sayfayla başlar ve ilk sekmeden hiçbir
  şey görmez.
- **Reset** oturumu sona erdirir ve yeni bir oturum başlatır.

Bir oturum, 600 saniye kullanılmadığında, en geç 3,600 saniye sonra ve kendisine yapılan bir çağrı
120 saniyeden uzun sürdüğünde kendiliğinden sona erer; klasörü de onunla birlikte silinir.
Playground aynı anda 8 oturum tutar ve dokuzuncu bir ziyaretçiye daha sonra gelmesini söyler. Bir
oturum ilk önizlemesinden sonra iki sürecinde yaklaşık 128 MiB bellek kullanır, bu yüzden 8 oturum
yaklaşık 1 GiB kullanır; sayılar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

Önizlemeler ikinci bir porttan gelir; böylece tarayıcı için düzenlediğin sayfanın kökeni (origin),
onu çevreleyen düzenleyicininkinden farklıdır ve bir önizlemenin her yanıtı `sandbox` içeren bir
`Content-Security-Policy` taşır. Bir sayfa orada `/` altında değil, `/.rusterpret/preview/<key>/`
altında yaşar; bu yüzden kendi adreslerine, örnekteki `<form method="post">` gibi, göreli
bağlantı verir. Bir sayfanın yanıtında verdiği `Location`, bu önekle iletilir.

Bir program bir oturuma, `--api` ile çalışan bir sunucuya ulaştığı gibi ulaşır: `/.rusterpret/api/`
altında aynı on bir işlem ve `/.rusterpret/mcp` altında MCP; token olarak oturum kullanılır:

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

Oturum ve bir önizlemenin anahtarı her biri 32 onaltılık basamaktan oluşur ve burada
kısaltılmıştır.

### Bir oturumu neyin ayırdığı, neyin ayırmadığı

Bir playground'u başka birine göstermeden önce bunu oku.

0.1.49 sürümünde **işletim sistemi hiçbir şeyi ayırmaz**. Her oturum, playground'u başlatan
kullanıcının bir sürecidir ve o kullanıcının haklarına sahiptir. Bir sayfayı oturumunun içinde
tutan, Rusterpret'ın kendisidir; bunu
[arayüzün](#arayüz-açıkken-bir-sayfa-neleri-okuyabilir) denetimleriyle yapar: bir sayfa yalnızca
kendi klasörünün dosyalarından ve boş bir ortamla derlenir, çalışan bir sayfa da klasörünün
altındaki dosyalara ulaşır; ne ortama, ne bir sokete, ne de başka bir sürece ulaşır. Bir test, bir
ziyaretçinin sayfasına bu türden on bir girişim yazar; aralarında derleme ve çalışma zamanında
dışarıdaki bir dosya, komşu oturumun kaynağı, dışarı çıkan bir bağlantı, giden bir bağlantı ve
sonu olmayan bir döngüyle bir bellek ayırma vardır. Test, hiçbirinin dışarıdan bir şey
alamadığını, komşunun ve dışarıdaki dosyanın dokunulmadan kaldığını denetler.

Bu denetimler, senin için sayfa yazan bir program için yapıldı. Bir yabancıya karşı bir sınır
değildirler. Yorumlayıcıdaki ya da derleyicideki bir hata, senin kullanıcının haklarıyla işleyen
bir hata olurdu; bir sayfanın çalışması adım ve bellek bakımından sınırlıyken, analizi yalnızca süre
bakımından sınırlıdır. Bu yüzden playground yalnızca `127.0.0.1` üzerinde dinler, yalnızca
portuyla birlikte `127.0.0.1` ya da `localhost` adresine veya `--host` ile verilen bir ada yönelik
istekleri yanıtlar ve **herkese açık bir playground da, ona giden bir bağlantı da yoktur**.

İkinci bir sınır yazıldı ve hiç çalışmadı. `--machine`, `--kernel` ve `--image` ile her oturum,
Firecracker tarafından ağ aygıtı olmadan, çalışma ortamının salt okunur bir görüntüsüyle ve
klasörü bellekte olacak şekilde başlatılan kendi sanal makinesidir. Linux test makinesi sanal
makine başlatamaz; bu yüzden yalnızca başlatma, Firecracker'ın yerine geçen bir nesneye karşı
denetlendi. Makinenin açılıp açılmadığı, neye mal olduğu ve dayanıp dayanmadığı açık; bkz.
[Bilinen sınırlar](#0149-sürümünün-bilinen-sınırları).

## Komut satırı

```
rusterpret [serve] [<folder> | <file.rs>] [--port <port>] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>] [--api [--host <name>]]
rusterpret mcp [<folder> | <file.rs>] [--port <port> [--api] [--host <name>]] [--analysis-limit <seconds>] [--analysis-memory <MiB>] [--cargo-limit <seconds>] [--lock-limit <seconds>]
rusterpret playground [--port <port>] [--preview-port <port> | --one-address] [--sessions <number>] [--idle <seconds>] [--lifetime <seconds>] [--call-limit <seconds>] [--host <name>] [--machine <program> --kernel <file> --image <file> [--memory <MiB>] [--processors <number>]]
rusterpret cache [prune [--all] [--dry-run]]
```

Klasör veya dosya verilmezse geçerli klasör sunulur. 0.1.35'ten beri klasör veya dosya seçeneklerden
önce, aralarında veya sonra yer alabilir: `rusterpret serve --api ./site --port 0`, `./site`
klasörünü sunar.

Bir seçenek ile değeri, aralarında `=` olan tek bir argüman olarak da yazılabilir: `--port=8787`,
`--port 8787` demektir. Değer almayan bir seçenek bu yolla da değer almaz; `--api=true` kullanım
yardımı ve 2 çıkış koduyla biter.

`serve` tarayıcılara yanıt verir. Sunucu yalnızca `127.0.0.1` üzerinde dinler. Varsayılan port `8787`.
`--port 0` ile sistem boş bir port seçer ve Rusterpret bunu yazdırır.

`mcp`, bir MCP istemcisine standart girdi ve standart çıktı üzerinden yanıt verir ve hiçbir portta
dinlemez. `--port` ile siteyi bir tarayıcıya da sunar.

`--api`, `/.rusterpret/` altında HTTP API'sini ve HTTP üzerinden MCP'yi açar, bkz.
[MCP ve API](#mcp-ve-api).

`--host`, arayüz açıkken sunucunun yanıt verdiği bir ad ekler, bkz.
[Ona kim erişebilir](#ona-kim-erişebilir).

`--analysis-limit`, boş bir analiz sürecini bekleme süresi dâhil, tek bir hazırlığın sürebileceği
süredir; 1 ile 3600 arasında tam saniye olarak verilir. Varsayılan değer 30'dur. 0.1.32'den beri bu,
standart kütüphane olmadan başlamış bir sunucu onu hazırlarken bir isteğin standart kütüphaneyi
bekleyeceği en uzun süredir de.

`--analysis-memory` (0.1.41'den beri), bir sayfanın tek bir analiz sürecinin alabileceği en fazla
adres alanıdır; 1024 ile 1048576 arasında MiB olarak verilir. Onsuz, önceden olduğu gibi böyle bir
sınır yoktur: derleyiciye devasa bir şey inşa ettiren kaynak, süre sınırına kadar sistemin verdiğini
alır. Onunla analiz süreci `/bin/sh` üzerinden `ulimit -v` ile başlatılır; sayı bir sayı olarak
denetlenir ve kabuğun metni olarak değil, her zaman bir argüman olarak aktarılır. Sınırın durdurduğu
kaynak, derleyicinin yanıtladığı gibi yanıtlanır: bir tanısı varsa onunla ("tried to allocate more
memory than available to compiler"), yoksa 503 ve analiz sürecinin sona erdiği ve sınırına ulaşmış
olabileceği cümlesiyle; sonraki isteğe yeni bir süreç yanıt verir. Sistem sınırı reddederse sunucu
başlamaz (çıkış kodu 2). Arayüzün `about` çağrısı onu `analysis_memory_mib` olarak gösterir. Yapmadığı
üç şey: kullanılan bellekten daha fazlası olan adres alanını sınırlar, bu yüzden yaklaşık 2048'in
altındaki bir sınır sıradan bir analizi durdurabilir; devasa büyüyen tek bir analize karşı korur,
bir analiz sürecinin birçok hazırlık boyunca tuttuğu belleğe karşı değil; bu bellek Linux'ta 196
satırlık bir sayfa için 37 ile 113 MiB arasında durdu ve bellek ayırıcısının arenalarına bağlıdır
([`BENCHMARKS.md`](BENCHMARKS.md) dosyasında 0.1.44'e bakın). 0.1.47'den beri sunucu analiz
sürecini Linux'ta, bu değişken kendi ortamında ayarlı değilse `MALLOC_ARENA_MAX=2` ile başlatır, ve
bir analiz süreci o zaman 100,000 hazırlık boyunca en fazla 56.9 MiB anonim bellek tuttu, onsuz ise
124.0 MiB'a kadar tutuyordu (0.1.46 ve elle ayarlanan değişkenle ölçüldü,
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasında 0.1.47'ye bakın); sunucu için kendin ayarladığın bir
değer analiz sürecine değişmeden ulaşır ve Rusterpret o zaman hiçbir şey ayarlamaz;
ve ayarlanacak bir adres alanı sınırı
olmayan macOS'ta seçenek kabul edilir ve hiçbir şeyi sınırlamaz; bunu başlangıç bir satırla,
arayüzün `about` çağrısı da `analysis_memory_enforced` olarak söyler (0.1.42 için bir Mac'te
çalıştırıldı, changelog'a bakın). 0.1.41'de bu söz verilmişti
ama öyle değildi: macOS'ta seçenek verildiğinde sunucu başlangıcında çıkış kodu 2 ile sona eriyordu
(0.1.42'de düzeltildi).

0.1.46'dan beri aynı sınır cargo'yu ve cargo'nun başlattığı her derleyiciyi de sınırlar; bir
projenin bağımlılıkları ve standart kütüphanenin hazırlığı için; önceden bunların bir süre sınırı
vardı, bellek sınırı yoktu. Değer, cargo'yu başlatan kabuğa da bir argüman olarak ulaşır. Seçenek
altında başarısız olan her cargo çağrısı yanıtını, cargo'nun mesajından sonra, "It may have reached
its limit of N MiB of address space (`--analysis-memory`)." cümlesiyle bitirir, ve arayüz sayıyı
`error` içinde `memory_limit_mib` olarak taşır. Cümle "may" der, çünkü sınıra takılan bir
derleyiciyi başka bir nedenle başarısız olandan hiçbir şey ayırt etmez: seçenek altında cargo'nun
her başarısızlığından sonra durur, bir crate'teki sıradan bir hatadan sonra da. Yanıtın türü bununla
değişmez; bu yüzden yerel olarak derlenen bir proje seçenek altında, 503'ün daha doğru olacağı yerde
derleyicinin bir tanısıyla 500 alabilir. Seçenek olmadan hiçbir yanıt değişmez. 32 işlemcili test
makinesinde standart kütüphane 2304 MiB ile hazırlandı, derleyicinin iş parçacıklarını başlatamadığı
2176 ile hazırlanmadı; bir crate 512 MiB ile denetlendi, 448 ile denetlenmedi. 2304'ün altında
başlangıç, standart kütüphane zaten hazırlanmış değilse, hazırlığının başarısız olabileceğini bir
satırla söyler, ve sunucu yine de başlar. Sayı o tek makinede ölçüldü ve işlemci sayısına bağlıdır.
Bu, seçeneğin cargo'yu sınırlamadığı 0.1.45'ten bir güncellemeyi değiştirir: 2304'ün altında bir
değerle ve boş bir önbellek klasörüyle başlatılan bir sunucu orada standart kütüphaneyi hazırladı
ve 200 yanıtını verdi; 0.1.46 ise kütüphane bir kez, daha yüksek bir sınırla ya da sınırsız
hazırlanana kadar 503 yanıtını verir. Yayından sonra 1024 ile çalıştırıldığında derleyici
"memory allocation of 22020112 bytes failed" ile sona erdi, ve aynı önbellek klasörü 4096 ile bir
başlatmadan sonra 200 yanıtını verdi.
Sınırın durdurduğu bir hazırlık, sonraki bir başlatmanın hazırlanmış sayacağı hiçbir şey bırakmaz:
daha yüksek bir sınırla ya da sınırsız sonraki başlatma standart kütüphaneyi hazırlar ve yanıt
verir. Build script'leri ve prosedürel makrolar cargo çalışmadan önce reddedilir, bu yüzden sınır
onlara ulaşmaz; çalıştıkları anda ulaşırdı.

`--cargo-limit`, bir cargo çağrısının sürebileceği süredir; bir projenin bağımlılıkları ve standart
kütüphane için geçerlidir, 1 ile 3600 arasında tam saniye olarak verilir. Varsayılan değer
600'dür. Sonrasında çağrı bitirilir, bekleyen istekler 503 alır ve sonraki istek yeniden hazırlar.
0.1.32'den beri bu, bir başlatmanın ya da bir isteğin, standart kütüphaneyi aynı önbellek klasöründe
hazırlayan başka bir süreci bekleyeceği en uzun süredir de.

`--lock-limit`, bir isteğin bir dosya kilidini bekleyebileceği süredir; 1 ile 3600 arasında tam
saniye olarak verilir. Varsayılan değer 30'dur.

`playground`, [Tarayıcıda bir playground](#tarayıcıda-bir-playground) bölümündeki düzenleyiciyi
`--port` üzerinde sunar ve klasör almaz: her oturum, sistemin geçici klasörünün altında kendi
klasörünü alır; aynı porttaki önceki bir playground'un klasörleri başlangıçta silinir.

`--preview-port`, önizlemelerin geldiği porttur. Verilmezse sistem boş bir port seçer ve
Rusterpret onu yazdırır. `--one-address` ise önizlemeleri düzenleyicinin portunda sunar; bu,
yalnızca tek bir port sunan bir yer içindir. O zaman bir önizlemeyi düzenleyiciden yalnızca
tarayıcının sandbox'ı ayırır ve günlük bunu söyler.

`--sessions`, aynı andaki oturum sayısıdır; 1 ile 1000 arasındadır. Varsayılan değer 8'dir.
`--idle`, kullanılmayan bir oturumun sona erdiği süre, `--lifetime` her durumda sona erdiği süre,
`--call-limit` ise bir oturuma yapılan bir çağrının, oturum sonlandırılmadan önce sürebileceği
süredir; her biri 1 ile 86400 arasında tam saniye olarak verilir. Varsayılan değerler 600, 3600 ve
120'dir.

`--host`, playground'un yanıt verdiği bir adres daha adlandırır; örneğin adı ileten bir proxy'nin
arkasında `play.example:8080`. Birkaç kez verilebilir. Playground yine de yalnızca `127.0.0.1`
üzerinde dinler.

`--machine`, `--kernel` ve `--image` her oturumu bir sanal makinede başlatır: Firecracker
programı, konuğun çekirdeği ve çalışma ortamını içeren görüntü; KVM'li Linux'ta. `--memory` bir
makinenin MiB cinsinden belleğidir, 128 ile 65536 arasında, varsayılanı 1024; `--processors` ise
işlemci sayısıdır, 1 ile 32 arasında, varsayılanı 1. Bu seçenekler hiçbir zaman gerçek bir makine
başlatmadı; bkz.
[Bir oturumu neyin ayırdığı, neyin ayırmadığı](#bir-oturumu-neyin-ayırdığı-neyin-ayırmadığı).

`cache`, önbellek klasöründeki hazırlanmış standart kütüphaneleri, her biri yukarıdaki gibi yaklaşık
100 MB, onları hazırlayan sürümle ve kullanımda olup olmadıklarıyla birlikte listeler. Her sürüm
kendi kütüphanesini hazırlar ve diğerlerini bırakır; 0.1.35'ten beri bir sunucunun başlatılması kaç
tane olduğunu ve kütüphanelerinin ne kadar yer kapladığını söyler, böyle bir klasörün içerdiği diğer
şeyler olmadan; onları `cache` toplar. `cache prune`, hiçbir sunucunun kullanmadığı ve hiçbir
başlatmanın hazırlamadığı diğer sürümlerin klasörlerini kaldırır:

```console
$ rusterpret cache prune --dry-run
would remove 0.1.33-2-nightly-2026-11-14-x86_64-unknown-linux-gnu (106 MB)
kept 0.1.34-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: another process holds its file in-use: a server of that version, or another prune
kept 0.1.49-2-nightly-2026-11-14-x86_64-unknown-linux-gnu: this version
would free 106 MB
```

Boyutları milyon bayt olarak sayar; bu yüzden bir kütüphane orada 106 MB olarak görünür. 0.1.48'den
beri bırakılan bir klasör boyutu olmadan adlandırılır: `cache prune` yalnızca kaldırdığını ya da
kaldıracağını toplar, `cache` ise hepsini toplar. `cache prune` yalnızca
önbellek klasöründe adı ve dosyaları Rusterpret'in oluşturduğu gibi olan klasörlere dokunur, hiçbir
bağlantıyı izlemez ve kendisini çalıştıran sürümün kütüphanesini bırakır. 0.1.35'ten beri her sunucu
ve her analiz süreci kullandığı kütüphanenin `in-use` dosyası üzerinde paylaşımlı bir kilit tutar;
bir kütüphane hazırlayan başlatma da `lock` dosyasını tutar. `prune` bir klasörü yalnızca ikisini
aynı anda yalnızca kendisi için alabildiğinde kaldırır ve dosya sistemi kilitlemiyorsa klasörü
bırakır. 0.1.35'ten önceki bir sürümün sunucusu böyle bir kilit tutmaz; bu yüzden klasörü bırakılır
ve bu gerekçeyle listelenir. `--all` onu da kaldırır; o sürümün hâlâ çalışan bir sunucusu bundan
sonra yeniden başlatılana kadar bir sayfanın hiçbir değişikliğini almaz. `--dry-run` neyin
kaldırılacağını gösterir ve hiçbir şeyi kaldırmaz. Kaldırdığı bir klasör önce gizli bir adla yeniden
adlandırılır, sonra kaldırılır; böylece aynı anda çalışan ikinci bir `prune` onu artık bulamaz. Bir
`prune` sert biçimde sona erdiğinde geride bıraktığı böyle gizli bir klasörü `cache` listeler ve bir
sonraki `prune` kaldırır. 0.1.48'den beri bir `removing` satırı bir klasörü toplanmadan ve
kaldırılmadan önce adlandırır, çünkü ikisi de klasörü son zamanlarda okumamış bir diskte uzun
sürebilir; boyut `removed` satırında durur. Orada yarıda kesilen bir `prune` böyle gizli bir klasör
bırakır.
0.1.37'den beri bir `prune` çalışırken kendine ait bir kilit tutar ve
başka bir `prune` komutunun o anda kaldırmakta olduğu gizli bir klasörü ona bırakır; 0.1.35 ve
0.1.36 onu alıp iki kez sayabiliyordu. `RUSTERPRET_CACHE` üzerinde çalıştığı klasörü belirtir: orada adı ve
dosyaları şemaya uyan bir klasör Rusterpret'e ait sayılır; bu yüzden başka bir şey içeren bir klasör
belirtme. Programlar için arayüzün böyle bir işlemi yoktur: bir program, sunucuyu çalıştıran
kullanıcının önbellek klasöründe hiçbir şeyi kaldırmaz.

0.1.35 veya sonraki bir sürümün sunucusu, çalışırken kütüphanesi kaldırılırsa onu bir sayfanın bir
sonraki değişikliğinde yeniden hazırlar; bu değişiklik o zaman bir kez yaklaşık 15 saniye sürer.
Değişmemiş bir sayfa önceki gibi yanıt verir.

## Ayrıntılı gereksinimler

Rusterpret derleyicinin iç yapısını kullanır, bu yüzden üç ek bileşen içeren, tam olarak belirli tek
bir nightly toolchain'e ihtiyaç duyar. Kurulum betiği bunu halleder. Ayrıntılar:

| Gereksinim | Değer |
| --- | --- |
| Toolchain | `nightly-2026-11-14` (rustc 1.102.0-nightly, commit `5f4effd57`) |
| Bileşenler | `rustc-dev` (kütüphane olarak derleyici), `llvm-tools` (o olmadan bağlama `ld: library 'LLVM' not found` hatasıyla başarısız olur), `rust-src` (standart kütüphanenin kaynakları, ilk başlatmada hazırlanır) |
| Disk alanı | toolchain için macOS'te 1.0 GB, Linux'ta 1.5 GB, hazırlanmış standart kütüphane için de 100 MB, hem arayüzsüz sunucu hem de programlar için arayüz kullanıldığında 200 MB (0.1.29'dan beri) |
| Önbellek klasörü | Linux'ta `~/.cache/rusterpret`, macOS'te `~/Library/Caches/rusterpret` ya da `RUSTERPRET_CACHE` içinde belirtilen klasör |
| Bağlayıcı | sistemin bağlayıcısı: macOS'te Xcode Command Line Tools içinden (`xcode-select --install`), Linux'ta bir C derleyicisi olan `cc` (Debian ve Ubuntu'da `build-essential` paketinden) |
| Test edilen platform | 0.0.2 ila 0.1.49: x86_64 üzerinde Ubuntu 26.04 (`x86_64-unknown-linux-gnu`). 0.1.7'den beri testler orada ayrıca `aarch64-apple-darwin` standart kütüphanesiyle, Linux'ta yorumlanarak çalışır. 0.1.7 ila 0.1.11, yayımlanmadan önce 0.1.12'nin ve 0.1.13'ün kodu ve playground'la birleştirilmeden önce 0.1.14'ün asistanlar için bölümü: Apple M5 Max üzerinde macOS 27.0.1'de elle denetlendi (`aarch64-apple-darwin`). 0.0.1: Apple Silicon üzerinde macOS 27 |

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

Bu tablonun komutları, 0.1.34 için, yayımlanmasından önce `b995b12` kodu üzerinde Linux test
makinesinde çalıştı (`research/2026-12-22-0.1.34/readme-table/`); derleme, kurulum, paket ve ilk
başlatma satırları, programı aynı olan `9980ad0` üzerinde, son dört satır ise `7a8e228` üzerinde
`testctl.py full` komutuyla ve sürümün ölçümüyle çalıştı. 0.1.35 için derleme, kurulum, paket ve ilk
başlatma satırları onun etiketinin kodu üzerinde yeniden, `testctl.py full` ise `169a037` üzerinde
çalıştı; diğer satırlar onun için yeniden çalıştırılmadı ve `rusterpret cache` komutları [Komut
satırı](#komut-satırı) bölümünde gösterilir. Release derlemesi tek bir birim olan 0.1.40 için
derleme, kurulum, paket ve ilk başlatma satırları `c674ffa8` üzerinde yeniden çalıştı, ilk başlatma
14.9 s içinde. 0.1.46 için derleme, kurulum, paket, ilk başlatma, `hello.rs`,
`examples/calculator.rs`, `run(x: i32)` içeren sayfa, `examples/site`, `examples/vorgaenge` ve
`examples/ablage` sayfasının ilk formu satırları `eef2dcd1` üzerinde yeniden çalıştı, ilk başlatma
14.6 s içinde. 0.1.47 için aynı satırlar `c394852e` üzerinde yeniden çalıştı, ilk başlatma başka
bir kullanıcının yükü altındaki bir makinede 16.9 s içinde, ve onlarla birlikte bir thread başlatıp
onu join eden ve `42` yanıtını veren bir sayfa. 0.1.48 için aynı satırlar `22dcf2f1` üzerinde
yeniden çalıştı, ilk başlatma aynı yük altında 17.3 s içinde, ve onlarla birlikte 50 ms uyuyan ve
78 ms sonra yanıt veren bir sayfa. 0.1.49 için aynı satırlar `189364d7` üzerinde yeniden çalıştı,
ilk başlatma makinenin bir denetimi diski tutarken 15.3 s içinde, ve onlarla birlikte önbellekteki
bir projenin klasöründe `calls` yerine konan ve 503 ile reddedilen bir bağlantı.
0.1.33'e kadar bu cümle her yeni sürümü anıyordu,
oysa değişiklik günlüğü bu komutların son çalıştırılışını 0.1.22 için kaydeder. O makine 8787
portunu başka işler için boş tutar, bu yüzden her `serve` ve port verilen her `mcp` orada başka bir
portla çalıştı ve her `curl` o porta istek gönderdi:

| Komut | Sonuç |
| --- | --- |
| çalışma kopyasında `rustup toolchain install` | `nightly-2026-11-14` toolchain'ini `rust-toolchain.toml` dosyasındaki bileşenlerle kurar |
| `cargo build --release` | temiz bir target dizininden 23.5 s, release derlemesi tek bir birim olan 0.1.40 için ölçüldü; 16 birime bölünen 0.1.39 için 16.9 s; 2,705,688 baytlık çalıştırılabilir dosya |
| `cargo run --release -- serve ./examples/calculator.rs` | `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `./target/release/rusterpret serve ./examples/calculator.rs` | aynısı, cargo olmadan |
| `cargo install --path . --root <directory>`, ardından `rusterpret serve ./examples/calculator.rs` | kurulan komut `127.0.0.1` üzerinde hizmet verir ve `16` yanıtını verir |
| `cargo package`, ardından çalışma kopyasının dışında `cargo +nightly-2026-11-14 install --path <packaged crate> --root <directory>` | crate, yayımlandığı hâliyle kurulur ve hizmet verir |
| aynı kurulum, stable toolchain ile | yukarıda anlatıldığı gibi başarısız olur |
| kurulan komutun boş bir önbellek klasörüyle ilk başlatılışı | standart kütüphaneyi 101 MB yer tutacak şekilde hazırlar, sonra hizmet verir: 0.1.24'ün ölçümünde 14.8 ila 19.2 s içinde, 0.1.35 için ise sistem dosyalarını denetlerken bir kez 31.8 s, sonra 14.7 ve 15.2 s içinde; sırayla çalıştırılan 0.1.34 ise 14.8 ve 15.1 s içinde |
| `rusterpret serve hello.rs`, ardından `curl http://127.0.0.1:8787/` | `42`, `6 * 7` ifadesi `6 * 8` yapıldıktan sonra `48` |
| `examples/calculator.rs` ile `curl http://127.0.0.1:8787/` | `16`, `let x = 8;` satırı `let x = 9;` yapıldıktan sonra `18` |
| `run(x: i32)` ile `curl 'http://127.0.0.1:8787/?x=7'`, `?x=-1`, `x` olmadan ve `?x=2000000000` ile | `14`, `0`, 400 durum koduyla eksik parametreyle ilgili cümle ve 500 durum koduyla taşma mesajı |
| üç parametre alan sayfayla `curl 'http://127.0.0.1:8787/?name=ho&times=3&loud=true'` | `HOHOHO` |
| `rusterpret serve ./examples/site`, ardından `/`, `/about`, `/double?x=21` ve `/index.rs` üzerinde `curl` | `21 doubled is 42.` içeren başlangıç sayfası, HTML olarak statik sayfa, `42` ve kaynak için 404 durum kodu |
| `index.rs` içinde `let x = 21;` satırı `let x = 50;` yapıldı | sonraki istekte `50 doubled is 100.` |
| `rusterpret serve ./examples/vorgaenge`, ardından `curl 'http://127.0.0.1:8787/vorgaenge?status=offen'` | A-101 ve A-103, `records.rs` içinde A-103'ün durumu değiştirildikten sonra yalnızca A-101 |
| `rusterpret serve ./examples/formular`, ardından `curl -i http://127.0.0.1:8787/vorgang` | 200 ve "Erledigt" düğmesini içeren form |
| `curl -i -d id=A-101 http://127.0.0.1:8787/vorgang`, ardından `Location` üzerinde iki kez `curl -i` | `Location: /vorgang?erledigt=A-101` ile `303 See Other`, ardından iki kez onay sayfası; log tek bir `POST` gösterir |
| aynı adres üzerinde `curl -i -d id=B-7`, `curl -i -X POST` ve `curl -i -H 'Origin: http://example.com' -d id=A-101` | sayfanın mesajıyla 400, `Form field id is missing` ile 400 ve 403 |
| sunucu çalışırken `vorgang.rs` içinde değiştirilen bir metin | sonraki istek yeni metni gösterir |
| `RUSTERPRET_TOKEN=my-secret` ile `rusterpret serve ./examples/formular --api`, ardından "Formlar" bölümündeki, formu HTTP API'si üzerinden gönderen `curl` satırı | 303 durum kodu ve `Location` başlığıyla birlikte orada gösterilen yanıt |
| `examples/ablage` kopyasında `rusterpret serve`, ardından `curl -i -d id=A-101 http://127.0.0.1:8787/vorgaenge`, ardından `GET /vorgaenge` | `Location: /vorgaenge?erledigt=A-101` ile `303 See Other`, `.daten/erledigt.txt` dosyası `A-101` içerir ve liste A-101'i tamamlanmış olarak gösterir |
| aynı sunucu Ctrl+C ile durduruldu ve yeniden başlatıldı, ardından `GET /vorgaenge` | A-101 hâlâ tamamlanmış durumdadır |
| `chmod 555 .daten`, ardından aynı adres üzerinde `curl -i -d id=A-102`, ardından `GET /vorgaenge` | `Nicht gespeichert` ve `Permission denied (os error 13)` ile 500, ardından liste önceki gibi |
| bir dosyanın sahibini değiştiren bir sayfa ve ortamı okuyan bir sayfa | ulaşılan fonksiyonun adıyla birlikte 501 durum kodu |
| bir dosyayı kopyalayan, klasörünü listeleyen ve çalışma klasörünü soran bir sayfa | kopyalanan baytların sayısı, klasörün sıralanmış adları ve çalışma klasörü olarak sunulan klasör |
| çalışma klasörünü değiştiren, orada bir dosyayı okuyan ve onun değiştirilme zamanını ayarlayan bir sayfa | `true`, dosyanın içeriği ve ayarladığı zaman |
| `../outside.txt` dosyasını okuyan bir sayfa | 501 durum kodu ve `which lies outside the served folder` |
| `about.rs` ve `about` adlı bir dosya içeren bir klasör, ardından `curl -i http://127.0.0.1:8787/about` | program `X-Rusterpret-Hidden: about` ile yanıt verir |
| `research/2026-12-04-first-crate/project` içinde, cargo klasöründe `strsim` varken `rusterpret serve`, ardından `curl http://127.0.0.1:8787/` | adresini yazdırmadan önce bağımlılıkları cargo ile dört başlatmada 235 ila 653 ms'de, 0.5 ila 1.4 yükte hazırlar, ardından `1`, `index-two.rs` dosyası `index.rs` üzerine kopyalandıktan sonra da yeniden başlatmadan `3`; aynı projedeki `cargo run` `1` ve `3` yazdırır |
| aynı proje `--api` ile, `RUSTERPRET_CACHE` önce kendi `cache/rusterpret` klasörüne, sonra `.cache/rusterpret` klasörüne ayarlı | ilki 2 çıkış koduyla biter ve sunulan klasörün içindeki önbellek klasörünü adlandırır; ikincisi `1` sunar ve `.cache` altındaki bir dosyanın `read` işlemi 403 yanıtını verir |
| `research/2026-12-05-local-library/project` kopyasında `rusterpret serve`, ardından `curl http://127.0.0.1:8787/`, ardından `mylib/src/lib.rs` içinde `self.start + 1` ifadesi `self.start + 2` yapıldı | `1`, bir sonraki istekte `2`, sayfaya dokunulmadan ve yeniden başlatmadan; aynı projede `cargo run` `1` ve `2` yazdırır |
| `RUSTERPRET_TOKEN=my-secret rusterpret serve <copy of examples/site> --api`, ardından "HTTP API'si" bölümündeki dört `curl` satırı | orada gösterilen yanıtlar: `/double` sayfasının açıklaması, `x=21` için `42`, yeni `triple.rs` dosyası ve `/triple?x=14` adresinden `42` |
| bu `curl` satırlarının ilki, bir kez token olmadan, bir kez de token ve `Origin: http://example.com` ile | 401 durum kodu ve 403 durum kodu |
| `--api` ile, klasördeki bir dosyaya sembolik bir bağlantı oluşturan ve onu taşıyan bir sayfa | ikisi için de `Ok(())` ve taşınan bağlantı üzerinden okunan dosya |
| `--api` ile, hedefi `x/../about.html` olan bir bağlantı oluşturan bir sayfa | bir bağlantının hedefindeki `..` hakkındaki cümleyle 501 ve hiçbir bağlantı oluşmadı |
| `--api` ile, kullanılmayan bir değişkeni olan bir sayfanın HTTP API üzerinden `describe` ve `run` çağrıları ve `GET` isteği | ikisi de `diagnostics` içinde sürüm 1'li hazırlamadan 2. satır, 9. sütundaki `unused_variables` uyarısını taşır, `run` ayrıca `42` gövdesini; `GET` yalnızca `42` yanıtını verir |
| `rusterpret mcp <copy of examples/site>`, MCP'nin resmî TypeScript istemcisiyle sorgulandı | on bir araç, üç prompt, MCP kaynağı olarak klasörün dosyaları ve `/double` için `x=21` ile `run` aracından `42` |
| `rusterpret mcp <copy of examples/site> --port 8787`, ardından istemci bağlıyken `curl 'http://127.0.0.1:8787/double?x=21'` | `42`; `about` aracı da o adresi bildirir |
| `rusterpret mcp <copy of examples/site> --port 0`, standart girdi üzerinden sorgulandı | `about` aracı sistemin seçtiği bir portu bildirir; `/double?x=21`, `Host` `127.0.0.1:<port>` ve `localhost:<port>` ile `42`, `Host: rebound.example` ile 403 yanıtını verir; `tools/list`, `run`, `get` ve `evaluate` için `readOnlyHint` false verir |
| aynısı `--port <port> --host rebound.example` ile | `Host: rebound.example` ile `42`, `Host: other.example` ile 403 |
| `rusterpret serve <copy of examples/site> --api`, ardından `Host: rebound.example` ile `GET /about.html` | 403; sunucunun adresiyle 200; `--api` olmadan her adla 200; `--api` olmadan `--host` kullanım yardımı ve 2 çıkış koduyla biter |
| Claude Code 2.1.332 ile `claude plugin validate ./claude-plugin` ve `claude plugin validate .` | ikisi için de `✔ Validation passed`, eklenti için "These checks found nothing to report" |
| MCP Registry'nin `mcp-publisher validate server.json` komutu, sürüm 1.8.33 | `server.json is valid` |
| MCP Registry kaydının komut satırı, standart girdi üzerinden soruldu: `rusterpret mcp <copy of examples/site> --port 0` ve o klasörde `rusterpret mcp . --port=0` | iki seferde de `about` klasörü ve sistemin seçtiği portlu bir adresi adlandırır, `/double?x=21` de `42` yanıtlar; `rusterpret serve <copy of examples/site> --api=true` kullanım yardımı ve 2 çıkış koduyla biter |
| "Codex veya Claude Code ile kullanmak" bölümünün iki komutu | Linux test makinesinde değil, çünkü orada iki istemcinin de oturumu yok. O bölümün söylediği gibi bir MacBook'ta çalıştılar |
| adresi tarayıcıda açmak, dosyayı düzenlemek, sayfayı yenilemek | 0.0.1'den beri tekrarlanmadı, çünkü test makinesinin tarayıcısının yerel adresleri açmasına izin verilmiyor. En son 0.0.1 ile bir Mac'te çalıştırıldı |
| `rusterpret playground`, ardından "Tarayıcıda bir playground" bölümündeki dört `curl` satırı | orada gösterilen yanıtlar: önizlemesiyle bir oturum, sayfasının açıklaması, önizlemenin adresiyle `303`, ve A-102 tamamlanmış olarak |
| bu oturumda API üzerinden `read` ve `write`, `"Erledigt"` yerine `"Abhaken"` yazılarak, ardından önizlemenin `GET` ile alınması | iki "Abhaken" düğmesi, hiç "Erledigt" yok, ve A-102 hâlâ tamamlanmış |
| `/.rusterpret/playground/session` adresine ikinci bir `POST`, ardından önizlemesinin `GET` ile alınması | üç "Erledigt" düğmesi ve tamamlanmış iş yok |
| ilk oturumla `POST /.rusterpret/playground/reset` | eski önizleme 404, eski oturum 401 yanıtını verir, yeni önizleme üç "Erledigt" düğmesi gösterir ve tamamlanmış iş yoktur |
| bir oturuma yazılmış, tür hatası içeren bir sayfa, ardından önizlemenin `GET` ile alınması | `X-Rusterpret-Error: diagnostic` ile 500 ve `error[E0308]: mismatched types` |
| önizlemelerin portunda `GET /` ve `GET /about`, ve düzenleyicinin portunda istenen bir önizleme | her biri 404 |
| `Origin: http://example.com` ile ve `Host: example.com` ile `/.rusterpret/playground/session` adresine `POST` | her biri 403 |
| `rusterpret playground --sessions 1`, ardından iki oturum | ikincisi `busy` türüyle 503 yanıtını verir |
| `rusterpret playground --idle 2`, bir oturum ve önizlemesi, hemen ve 3.5 saniye sonra | 200, ardından 404 |
| `rusterpret playground --one-address`, bir oturum ve önizlemesi | önizleme göreli adres `.rusterpret/preview/<key>/` olur ve yanıtı `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors 'self'` taşır |
| sayfanın betiğini iki gerçek playground'a ve belgenin yerine geçen bir nesneye karşı çalıştıran `node tests/playground/page.mjs` | 40 denetim geçti |
| playground'un sayfası bir tarayıcıda | Linux test makinesinde değil, çünkü orada bunun için bir tarayıcı yok. Denetleyen ajan sayfayı 0.1.13'ün koduyla, `aa1e014` commit'iyle, macOS 27.0.1 üzerinde Chromium 158'de açtı: bir ziyaretçinin 19 denetimi ve tarayıcı geçmişinin 2 denetimi geçti. Sayfanın dosyaları 0.1.13'ten sonra değişmedi |
| bir sanal makinede bir oturum (`--machine`, `--kernel`, `--image`) | çalıştırılmadı. Linux test makinesinin `/dev/kvm` erişimi yok. Bir test, playground'u Firecracker'ın yerine geçen bir nesneyle başlatır ve makinenin planını ve soketine giden yolu denetler |
| `cargo test` | 435 test geçti, 8'i yok sayıldı: benchmark, dayanıklılık çalıştırması, soğuk başlatmanın beş testi ve testlerin kendi süreci olarak başlattığı bir yardımcı |
| `RUSTERPRET_TARGET=aarch64-apple-darwin cargo test`; bu, her testi Apple Silicon üzerindeki macOS'in standart kütüphanesiyle, Linux'ta yorumlanarak çalıştırır | bilerek dışarıda bırakılan iki test dışında her test geçti: biri x86_64 vektör kodunu karşılaştırır, diğeri yerel bir kütüphanenin argümanlarını o hedef için `cargo check -v` ile karşılaştırır ve ana makinenin toolchain'inde o hedefin standart kütüphanesi yoktur |
| `uv run --no-project measure.py <results> <program of 0.1.33> <port> benchmarks crates`; bu, `cargo test --release --test acceptance benchmark -- --ignored --nocapture` komutunu altı kez çalıştırır; her aşaması en son 0.1.30 için çalıştı | `BENCHMARKS.md` dosyasındaki ölçümler |
| `RUSTERPRET_REFERENCE=<folder with the TypeScript SDK for MCP> uv run --no-project testctl.py full` | biçimlendirme, lint, fuzz paketi, testler, referans istemciyle yapılan denetim, derin rastgele çalıştırma, dört hedefin her biri için üç dakikalık fuzzing, soğuk başlatma ve paketleme geçti |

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

Programlar için arayüz de aynı şekilde test edilir. Aynı çağrılar HTTP API'sinden, HTTP üzerinden
MCP'den ve standart girdi üzerinden MCP'den geçer ve aynı sonucu döndürmek zorundadır; her sonuç da
aracının bildirdiği şemaya göre denetlenir.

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

## 0.1.49 sürümünün bilinen sınırları

- **0.1.49'dan itibaren: önbellek klasöründe bir projenin klasöründeki bir bağlantı reddedilir, ve
  üç şey açık kalır.** Bir hazırlık ilk erişiminden önce, var oldukları yerde, önbellek klasöründeki
  `crates/<project>`'in ve onun içindeki `calls`, `manifests`, `shared` ve
  `no-target-specifications`'ın klasör, `message-of-cargo.txt`'nin de dosya olduğunu, ve doğrudan
  `crates/<project>` içindeki ya da doğrudan onun `shared` klasöründeki hiçbir girdinin bağlantı
  olmadığını denetler. Her çalıştırmanın klasörü, `calls/<number>-<run>` ve `manifests` içindeki
  kopyalar, yeniden oluşturulur ve asla adının altında duran şey üzerinden oluşturulmaz: orada
  bırakılmış bir klasör önce kaldırılır, bir bağlantı ya da bir dosya ise isteği sona erdirir.
  Bunlardan herhangi biri isteği 503 ve yolla sona erdirir, ve hiçbir şey yazılmaz. 0.1.48'e kadar
  Rusterpret böyle bir bağlantıyı izliyordu: kendi dosyalarını onun arkasına yazıyor ve oradan
  kaldırıyordu, ve bir çalıştırmanın adı altındaki bir bağlantı üzerinden cargo yapılandırmasının,
  bir token içerebilen anlık görüntüsünü yazıyordu. Böyle bir bağlantıyı yalnızca senin önbellek
  klasörüne yazabilen biri koyabilir. Açık kalanlar: denetim ile kullanım arasındaki pencere, yani
  denetimden sonra, cargo çalışırken konan bir bağlantı fark edilmez; cargo'nun derleme klasöründe
  daha derinde oluşturduğu klasörler denetlenmez; ve `crates/<project>`'in üstündeki bir bağlantıya
  izin verilmeye devam eder, çünkü bir bağlantı üzerinden ulaşılan bir önbellek klasörü sıradan bir
  durumdur.
- **0.1.48'den itibaren: bir süre bekleyen istekleri yalnızca sistem sınırlar.** Sunucunun aynı
  anda bekleyebilecek istekler için bir sayısı yoktur: her biri 5 saniye uyuyan 300 istek onu 301
  thread'e ve 80 MiB'a getirdi; bunun 74 MiB'ı sonrasında kaldı (başka yük altında Linux'ta tek bir
  çalıştırma). İstemcisi bağlantıyı kapatmış bir istek sona erdirilmez; zamanına ya da 10 saniyelik
  sınıra kadar beklemeye devam eder. Birlikte, kısa bağlantılı bir istemci arkasında bekleyen birçok
  istek bırakabilir. Bu, adım sınırına kadar hesaplayan bir istekten daha kötü değildir, ama ona
  yol açmak daha ucuzdur. Uyuyan sayfaları güvenmediğin istemcilere sunma.
- **macOS'te `fs::copy` 0.1.43'ten beri sistemin kendisi tarafından, kendine ait bir klasör
  üzerinden yapılır;** böylece bir dosyanın genişletilmiş öznitelikleri, bayrakları ve kaynak çatalı
  (resource fork) native olarak olduğu gibi gelir. Bunun inşa ediliş biçiminden çıkanlar: macOS'te
  bir sayfa `.rusterpret-copy-` ile başlayan bir adı, harflerinin hiçbir büyük/küçük yazılışında
  kullanamaz (501). Sunucu bir kopyanın ortasında öldürülürse hedefin klasöründe bu adda bir klasör
  kalır; bir sayfa onu bir listede görür ama onu adlandıramaz ya da kaldıramaz, üstteki klasörün
  `fs::remove_dir_all` çağrısı 501 ile sona erer, ve onu elle kaldırırsın, çünkü Rusterpret bunu
  hiçbir zaman yapmaz. macOS'te farklı sürümlerden iki sunucunun aynı klasörü sunmasına izin verme:
  0.1.42 ya da daha eski bir sunucu sayfalarını o klasörden uzak tutmaz. Yorumlayıcı oluşturduğu
  klasörün sahibini karşılaştırmaz; klasörün açtığı klasör olduğunu ve boş olduğunu denetler. Dosya
  sisteminin hiçbir dosyayı kimliğiyle adlandırmadığı ya da sabit bağlantı kabul etmediği yerde bir
  kopya 501 ile yanıtlanır. Hiçbir sayfanın bir kopyanın klasörüne hiçbir adla ulaşmadığı, Linux'ta
  yorumlanan macOS standart kütüphanesiyle çalıştırıldı, macOS'te değil; bir birimden başka bir
  birime kopya ise yayından sonra bir Mac'te çalıştırıldı ve native kopyanın verdiğini verir. 32'den
  fazla sembolik bağlantı üzerinden giden ya da 1,024 bayt ve daha uzun bir yol, 0.1.43'ten beri
  macOS'te native olarak olduğu gibi sona erer (bir Mac'te çalıştırıldı).
- Arayüz açıkken bir crate yalnızca kendi klasörünün dosyalarından derlenir; bu yüzden onun
  dışındaki bir dosyayı içine alan bir crate orada derlenmez, bir sayfa ya da yerel bir kütüphane de
  bir dosyayı mutlak bir yolla değil, göreli bir yolla ya da bir crate'in yer tutucusuyla içine
  alır. Sunulan klasörün içinde duran bir cargo home, projenin bir klasörü olarak reddedilir; onun
  içindeki bir toolchain arayüzle denenmedi. Arayüzün arkasındaki bir program sunulan klasörün
  yolunu ve sunucunun sürecinin numarasını bilir; derleyicinin “use `mod x`” ipucu da orada
  görünmez, bkz.
  [Arayüz açıkken bir sayfa neleri okuyabilir](#arayüz-açıkken-bir-sayfa-neleri-okuyabilir).
- Geçerli UTF-8 olmayan bir argüman, örneğin başka baytlarla adlandırılmış bir klasör, başlangıçta 2
  çıkış koduyla reddedilir (0.1.34'ten beri; önceden atlanır ve başlatılan klasör sunulurdu). Böyle
  bir klasörün içinde, onu anmadan başlatılan bir sunucu onu sunar.
- Sayfa başına iki giriş noktası: `GET` için `run`, bir form için `post`. Bir sayfa durum kodunu ve
  bir `Location` başlığını seçer; başka başlıkları ve çerezleri seçemez. Bir form, dosyalar olmadan,
  en fazla 64 KiB'lık `application/x-www-form-urlencoded` olarak okunur.
- Bir panic'in backtrace'i yok. Varsayılan panic hook'unun metni, backtrace'lerle ilgili notu olmadan
  sunucunun log'una gider.
- Bir sayfanın oluşturduğu bir bağlantının hedefi, hedef klasörün içinde olsa bile `..` içeremez;
  bir sayfanın bir bağlantıdan oluşturduğu sabit bir bağlantınınki de içeremez: native Rust'ın
  bağlantıyı oluşturduğu yerde istek 501 ile sona erer. `..` içermeyen göreli bir
  hedef ve mutlak bir hedef her taşımadan sonra içeride kalır. Kendin oluşturduğun bir bağlantı `..`
  içerebilir ve onun üzerinden her erişim denetlenir.
- Bir tanılama mesajında Rusterpret tipleri tam yollarıyla adlandırır; `rustc` `String` yazarken
  Rusterpret `std::string::String` yazar ve `rustc`'nin bir dosyaya yazdığı uzun bir tipi tam olarak
  yazar. Bir hazırlamanın tanılama mesajlarının metni, JSON'un saydığı biçimde 128 KiB'tan sonra, ne
  kadarının atlandığını söyleyen bir satırla biter.
- `run` ya da `post` fonksiyonunun `&mut str` tipinde bir parametresi isteği 501 ile sonlandırır.
  128 bitlik tamsayılar 0.1.35'ten beri parametre olabilir.
- Önbellek klasörü önceki sürümlerin kütüphanelerini, `rusterpret cache prune` onları kaldırana
  kadar tutar; hiçbir şey onları kendiliğinden kaldırmaz.
- Bir projenin sayfasını ve yerel kütüphanelerini cargo değil Rusterpret derler; cargo'nun kendi
  derleyici çağrılarında onlara verdiği ayarlarla. Derleyici bayraklarından onu alınır, bkz. [Kendi
  kütüphanelerin](#kendi-kütüphanelerin); başka bir bayrak ayarlayan bir proje onu adlandıran bir
  501 alır, arayüz açıkken sunucunun ortamındaki her bayrak da öyle.
- Bir sayfa yalnızca sunulan klasörün altındaki dosyalara ulaşır; programlar için arayüz açıkken de
  yalnızca arayüzün ulaştığı dosyalara. Her yol, bir sayfanın çağrılarında, arayüzün işlemlerinde,
  bir dosyanın teslim edilmesinde ve arayüz açıkken derleyicide açık klasörler üzerinden kullanılır;
  böylece bir yolun denetimi ile kullanımı arasında bir bağlantıyla değiştirilen bir klasör onu
  dışarı götüremez. Yolu o anda değişen bir dosya teslim edilmez (404). Bir dosyayı açık bir klasöre
  göreli olarak adlandıramayan bir dosya sisteminde (`/proc/self/fd` yok ve `/.vol` yok) izinlerin
  değiştirilmesi, kipi (mode) belirtilen bir klasör, bağlantılar ve bir bağlantının üzerinden geçen
  bir yol 501 ile sona erer; arayüz de orada bir bağlantı üzerinden okumaz ve yazmaz. Bir sayfa
  içinde çalışırken başka bir programın sunulan klasörün dışına taşıdığı bir klasör, o istek için,
  native olarak olduğu gibi, altındaki adlarla kullanılabilir kalır; ama bir sayfa ondan yukarı
  çıkamaz. Bir dosyanın sahibi henüz değiştirilemez. macOS'te dosya erişimi bir Mac üzerinde saklama
  örneğiyle ve 0.1.8 ila 0.1.11'in testleriyle denetlendi; bir çağrı çalışırken bir klasörü
  değiştiren testler bir Mac'te çalışmadı.
- Bir dosya kilidini bekleyen bir istek her 1 ila 16 ms'de bir yeniden dener; bu yüzden bırakılmış bir
  kilidi alması native bir programdan 16 ms'ye kadar daha uzun sürebilir ve beklemesi `/proc/locks`
  içinde görünmez. 30 saniyeden ya da `--lock-limit` ile ayarlanan süreden sonra bir hatayla sona
  erer.
- Ortam ve yabancı fonksiyonlar henüz desteklenmiyor, standart girdi de desteklenmiyor. 0.1.47'den
  itibaren thread'ler Linux'ta, birer birer ve [Thread'ler](#threadler) altında sayılan beş sınırla
  çalışır; macOS'te bir thread'in başlatılması 501 ile yanıtlanır. İncelemesinin desteklenmediğini
  bulduğu diğer şeyleri 0.1.3'ün değişiklik günlüğü, bunlardan hangilerinin artık çalıştığını da
  0.1.4'ünki listeler.
- Birkaç yerde bir sayfa, native bir program olarak derlenmiş aynı dosyadan farklı bir şey gösterir:
  `std::any::type_name` ve `module_path!`, sayfa paketinin bir hedefinin dosyası olmadıkça
  (0.1.33'ten beri) bir sayfanın crate'ini `rusterpret_source` diye adlandırır: `src/lib.rs`,
  `src/main.rs`, `src/bin` altındaki bir dosya ya da bir `[[bin]]` veya `[lib]` tarafından
  adlandırılan bir dosya, cargo'nun o hedefe verdiği adı taşır. Rusterpret her sayfayı kendine ait
  bir crate'in kökü olarak derler; bu yüzden native olarak kütüphanenin bir modülü olan bir sayfa,
  örneğin `mod foo;` arkasındaki `src/foo.rs`, native programın `my_pack::foo` dediği yerde hâlâ
  `rusterpret_source` olur; cargo'nun kendiliğinden bulduğu `examples`, `tests` ya da `benches`
  altındaki ya da `src/bin` altında daha derin bir klasördeki bir dosya da öyle. İki hedef bir
  dosyayı paylaştığında sayfa kütüphanenin adını, değilse manifestin ilk adlandırdığı hedefin adını
  taşır. Kütüphanenin içindeki bir panic her zaman toolchain klasöründeki
  dosyayı gösterir, x86_64 üzerinde
  sabit bir hasher kullanan bir `HashMap` 100 girdiden itibaren başka bir sırayla dolaşılır ve
  1 ila 7 elemanlı bir `HashSet` 14 yerine 7 kapasiteye sahiptir (Rust ikisini de vaat etmez;
  kütüphane `--cfg miri` ile hazırlanır ve bu durumda tablo daha dar bir grup alır),
  `Backtrace::force_capture()` hiçbir şey yakalamaz,
  `is_x86_feature_detected!` ve `is_aarch64_feature_detected!` de yalnızca
  hedefin derleme sırasında açtığı özellikleri bildirir. Liste 0.1.3 ile 0.1.10'un değişiklik
  günlüklerindedir.
- Bir `static`, her istekte başlangıç değeriyle başlar. Bir sayfa, bir isteğin ötesinde tutmak
  istediği şeyi bir dosyaya yazar.
- `unsafe` koddaki tanımsız davranış algılanmaz.
- Bir klasördeki her `.rs` dosyası bir sayfadır, modül dosyası da. Doğrudan istendiğinde bir modül,
  giriş noktasının eksik olduğu yanıtını verir.
- Bir dosya, bir istek geldiğinde kontrol edilir. Arka planda çalışan bir izleyici yok.
- Sınırında durdurulan bir analiz açıklanmaz. Yanıt, derleyicinin o sırada ne yaptığını söylemez.
- Her sayfanın yalnızca en yeni içeriği saklanır. Daha önceki bir içeriğe dönülürse o içerik yeniden
  hazırlanır.
- Bağlantı başına bir thread, keep-alive yok. Bu, tek bir makine için bir geliştirme sunucusudur.
- Yorumlayıcı bir sayfayı kendisi durdurduğunda, bir sınırda ya da çalıştıramadığı bir şeyde,
  standart çıktının tamponunda hâlâ duran çıktı 0.1.41'den beri log'a yazılır; 0.1.40'a kadar son
  satır sonundan sonrası kayboluyordu. 0.1.45'ten beri bu, sayfa standart kütüphane o tampona
  yazarken ya da standart çıktının kilidini alırken durdurulduğunda da olur. Sayfa, tampon dışarı
  çıkarken durdurulduysa tampon dışarıda bırakılır ve mesaj bunu söyler, böylece hiçbir bayt iki
  kez yazılmaz. Çıktı, hiçbir sınırın programı durdurmadığı native çalıştırmadakinden kısa kalır.
  Sayfa bir yazmanın içinde durdurulmadıysa, standart kütüphanenin kapanışı da durdurmadan sonra
  1,000,000 adımlık bir payla çalışır. Sayfanın global bir ayırıcısı, tampon serbest bırakılırken
  bu payın içinde çalışabilir ve orada yaptığı gerçekleşir: sunulan klasörde bir dosya yazabilir ya
  da ikinci bir mesaj yazdırabilir. Yanıt, durdurmanın yanıtı olarak kalır.
- Bir sayfa aynı anda, aynı yumuşak sınır altında yerel program kadar dosya açabilir, en çok da
  1,021: 1,024'lük bir yumuşak sınırın üstünde yerel program kendi sınırına kadar devam eder (4,096
  altında 4,093) ve sayfa 1,021'de durur. Kendi tuttuğu tanımlayıcılar için sunucu, başlangıçta
  kendi sürecinin yumuşak sınırını katı sınır içinde 64 yükseltir; böylece bir sayfa tüm dosyalarını
  tutarken gelen bir istek her zamanki gibi yanıtlanır (Linux'ta 64, 256, 1,024, 4,096 ve 16,384
  yumuşak sınırları altında ölçüldü). Analiz süreçleri ve cargo bu sınırı, başlangıçtaki yumuşak
  sınır artı 64'ü, devralır. Katı sınırın sunucuya 64'ten az bıraktığı yerde sunucu bunu başlangıçta
  bir satırda söyler, ve bir sayfa o zaman önce sunucunun sınırına, yerel programdan daha erken
  takılır. Aynı anda çalışan sayfalar sürecin stoğunu paylaşır.
- MCP sunucusu bildirim göndermez. Bir istemci, değişen bir dosyayı yeniden sorduğunda öğrenir.
  Sunucu, MCP'nin resmî TypeScript istemcisiyle ve bir Mac'te Codex CLI 0.174.0 ile Claude Code
  2.1.336 ile denetlendi (0.1.14); Linux'ta hiçbir asistan onu kullanmadı.
- Arayüz bir sunucuyu başlatamaz ve durduramaz. Bir sayfaya gövdeyi yalnızca form olarak, `run` ve
  `evaluate` ile gönderir; tıpkı bir tarayıcının yaptığı gibi.
- Playground oturumlarını arayüzün denetimleriyle ayırır, işletim sisteminden hiçbir şeyle değil.
  Kendi makinen içindir ve yalnızca `127.0.0.1` üzerinde dinler. Her oturum için bir sanal makine
  yazıldı: seçenekler, konuğun ilk süreci ve görüntüyü oluşturan bir betik. Bunların hiçbiri bir
  makinede çalışmadı, çünkü Linux test makinesinin `/dev/kvm` erişimi yok: ne açılış, ne sınırlar,
  ne de ona karşı tek bir saldırı. Bir oturumdan çıkmaya yönelik on bir girişimin testi yalnızca
  Linux'ta çalıştı. Zorla sonlandırılan bir playground, oturumlarının klasörlerini o portta bir
  sonraki başlayana kadar geride bırakır. `about` bir oturuma klasörünün makinedeki yolunu
  söyler; `current_dir`, `canonicalize` ve `path::absolute` da o oturumun bir sayfasına aynı yolu
  söyler.
- Playground'un sayfası tek bir tarayıcıda, macOS üzerinde Chromium 158'de açıldı. Firefox ve
  Safari onu göstermedi. Düzenleyici, tek dosya olan `index.rs` için vurgulamasız ve
  tamamlamasız basit bir metin alanıdır; 1 MiB'tan büyük bir dosya kabul edilmez. Önizlemedeki
  sayfa, örneğin olduğu hâlidir, kendi stilleri yoktur.
- Bir önizlemedeki sayfa `/.rusterpret/preview/<key>/` altında yaşar. `href="/about"` gibi kökten
  bir adres veren bir bağlantı ya da form önizlemeden çıkar ve 404 alır.
- Düzenlemeden sonraki ilk istek, Linux test makinesinde sayfaya göre 6 ila 38 ms sürer. Sunucunun
  başladığı anda gelen bir istek yaklaşık 36 ms, 0.2 saniye sonra gelen bir istek ise 28 ms
  sürer. Sayılar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.
- Bir proje yalnızca crates.io'dan crate'lere ve kendi klasörünün altındaki kendi kütüphanelerine,
  build script'i ve prosedürel makro olmadan bağımlı olabilir. crates.io'dan bir crate
  `#![feature]` açamaz, çünkü Rusterpret cargo'yu `-Zallow-features=` ile başlatır; yanıt
  0.1.44'ten beri 501'dir ve crate'in adını verir. Bir bağlantı
  üzerinden ulaşılan yerel bir kütüphane, git'ten ya da başka bir registry'den bir crate ve kökünde paket olmayan bir workspace reddedilir, arayüz açıkken ayrıca
  `members = ["crates/*"]` da; orada `crates/[a-z]*` çalışır. Cargo çevrimdışı çalışır: cargo
  klasöründe olmayanı `cargo fetch` ile sen indirirsin. Başarısız olan bir hazırlık, `Cargo.toml`,
  `Cargo.lock` ya da bir cargo yapılandırma dosyası değişene ya da sunucu başlayana kadar saklanır.
  Tek bir dosya sunan bir sunucu hiçbir `Cargo.toml` okumaz. Arayüz açıkken, önbellek klasörü
  sunulan klasörün içinde noktasız bir ilk adın altındaysa sunucu başlamaz; örneğin macOS'te kişi
  kendi ev klasörünü sunduğunda `~/Library/Caches/rusterpret` böyledir (bir Mac'te 0.1.42 ile,
  denetim için oluşturulmuş bir ev klasörüyle çalıştırıldı) ve `RUSTERPRET_CACHE` o zaman
  başka bir klasörü adlandırır. Cargo'nun denetledikleri önbellek klasöründe, proje başına bir
  klasörde kalır.
- 0.1.20'den beri bir sayfa ve yerel bir kütüphane, cargo'nun bir pakete native olarak verdiklerini
  cargo'nun kendi derleyici çağrılarından alır: `Cargo.toml` içindeki `[lints]` düzeyleri, bir cargo
  yapılandırmasından ve ortamdan gelen on derleyici bayrağı ve cargo'nun bir paket için ayarladığı
  ortam, örneğin `CARGO_PKG_NAME`. Yapılandırmasının `[env]` içindeki bir ad, arayüz kapalıyken koda
  ulaşır; arayüz açıkken `[env]` ayarlayan bir yapılandırma projeyi 501 ile reddeder. Onun dışındaki
  bir bayrak projeyi 501 ve adıyla reddeder.
- `Cargo.lock` eksikse ya da `Cargo.toml` ile uyuşmuyorsa, örneğin yerel bir kütüphanenin sürümü
  değiştikten sonra, Rusterpret onu `cargo run` gibi, ağ olmadan yazar. Lockfile, cargo home'da
  bulunmayan bir pakete ihtiyaç duyduğunda 500 ile yanıt verir, `cargo generate-lockfile` komutunu
  adlandırır ve hiçbir şey yazmaz. Playground'un bir oturumu asla yazmaz. cargo'yu sunulan klasörün
  içinde tutan şeyler dosya yazılmadan önce denetlenir; sonradan Rusterpret'in henüz
  çalıştıramadığı bir şey yüzünden reddedilen bir proje yazılan lockfile'ı korur, çünkü `cargo run`
  da onu orada yazar. Bağlantı olan bir `Cargo.lock`'un içinden yazılmaz ve o değiştirilmez (501;
  cargo ise içinden yazar), yazma hakkı olmayan bir dosya da olduğu gibi bırakılır (500, yerelde
  olduğu gibi). Rusterpret yazarken paket kilidi tutmaz: `Cargo.lock` dosyasını aynı anda kaydeden
  bir düzenleyici değişikliğini kaybedebilir.
- Projenin, `[profile.dev.package.<name>]` ya da `[profile.release.package.<name>]` ile
  sayfadakinden başka bir `overflow-checks` ayarlanan bir paketi 0.1.38'den beri çalışır: her
  fonksiyon, onu çalıştıran kodun ait olduğu crate'i izler; cargo'nun derlediği programdaki gibi,
  `cargo run` ile karşılaştırıldı. 0.1.39'dan beri bu, farklı ayarlara sahip iki crate'in aynı
  fonksiyonu dışa aktardığı yerde de geçerlidir: Rusterpret, crate'lerin `cargo run` programındaki
  adlarını cargo'ya sorar ve rustc'nin aldığı kopyayı alır. Hâlâ 501 ile yanıtlananlar: farklı
  opt-level'ların yanında farklı taşma denetimleri; böyle bir projenin başka bir hedef için analiz
  edilmesi; paketler arasında bir crate'in iki sürümü ya da aynı adı taşıyan iki crate; standart
  kütüphanenin bir crate'inin ve projenin bir crate'inin farklı ayarlarla birlikte dışa aktardığı
  bir fonksiyon; ve cargo'nun o programın her crate'ini adlandırmadığı bir durum. Her pakete
  sayfanın ayarını vermek her zaman çalışır. Böyle bir proje bu sorunun bedelini öder:
  bağımlılıkların her hazırlığında, bir başlatmada ve `Cargo.toml` değişikliğinden sonra, yaklaşık
  113 ms daha fazla; 0.1.39 için tek bir bağımlılıkla ölçüldü (`BENCHMARKS.md`). Bir sayfanın
  değişikliği hiçbir bedel ödemez. 0.1.36'dan 0.1.37'ye kadar bu tür her proje 501 ile
  yanıtlanıyordu, 0.1.36'dan önce ise standart kütüphanenin fonksiyonları her sayfada
  denetleniyordu.
- 0.1.36'dan beri bir cargo yapılandırmasındaki `include`, cargo onu nasıl kabul ediyorsa öyle
  kabul edilir, iç içe ve `optional` ile de: Rusterpret, cargo çalışmadan önce dosyaları izler,
  onları gözetler ve bir yapılandırma için geçerli her kural onlarda da geçerlidir. 501 ile
  reddedilenler: adlandırılmış bir boru olan ya da 16 MiB'den büyük, içine alınan bir dosya, 64'ten
  fazla içine alınan dosya ve programlar için arayüz açıkken, sunulan klasördeki bir yapılandırmanın
  klasör dışından içine aldığı bir dosya ile klasör içinde bir bağlantı üzerinden ulaşılan ya da
  ikinci bir adı olan içine alınan bir dosya. 0.1.36'da arayüzün arkasında sunulan klasördeki ya da
  ona yönelen her `include` reddediliyordu; 0.1.37'den beri aşağıdaki anlık görüntü buna izin verir.
  İçine almaların bir döngüsü, cargo'nun bittiği gibi 500 ile biter.
- 0.1.37'den beri cargo bir projenin yapılandırmasını bir kez okur: Rusterpret
  `cargo config get` komutunun verdiğini bir anlık görüntüye alır, anlık görüntüyü denetler ve
  sonraki her cargo çağrısını onunla, kendine ait boş bir klasörde çalıştırır; böylece denetimden
  sonra değiştirilen bir yapılandırma hiçbir çağrıya ulaşmaz. Bundan dört şey çıkar. Satır sonu
  içeren bir yapılandırma değeri 501 ile yanıtlanır, çünkü anlık görüntü onu ayırt edemez; 0.1.36
  `cargo run` gibi yanıt veriyordu. Önbellek
  klasörünün üstünde olup projenin üstünde olmayan bir cargo yapılandırması 501 ile yanıtlanır,
  çünkü cargo onu orada alırdı; `RUSTERPRET_CACHE` değişkenini başka bir klasöre ayarla. Hem bir
  yapılandırmanın hem de sunucunun ortamının ayarladığı `build.rustflags` gibi bir liste, cargo'nun
  ikisini birleştirdiği yerde 501 ile yanıtlanır. Ve cargo home'un yapılandırmasını cargo her
  çağrıda hâlâ kendisi okur.
- Büyük ve küçük harfi ya da bir harfin iki Unicode biçimini birbirinden ayırmayan bir dosya
  sisteminde (APFS), adı klasöründen başka bir biçimde yazılmış bir üye ya da yerel kütüphane
  0.1.36'dan beri cargo'nun kabul ettiği gibi kabul edilir; önceden 501 ile yanıt veriyordu.
- Programlar için arayüz açıkken noktayla başlayan bir ad ondan gizlenir; 0.1.36'dan beri noktası
  bir boşluğun, yok sayılabilir bir karakterin, bir biçim karakterinin ya da birleştirici bir
  işaretin arkasında duran veya başka genişlikte bir nokta olan bir ad da. Bir ad için birden çok
  yazılışı bir sayan bir dosya sisteminde (macOS'te APFS) `.Cargo/config.toml` cargo'nun kendi yapılandırmasıdır. Orada cargo
  yapılandırmasının arayüzün arkasındaki korunması bir çalıştırmayla değil, yalnızca bu ad kuralıyla
  gösterilir: 23 yazılışın testi, yazılışların farklı adlar olduğu Linux'ta çalıştı ve bir
  Mac'te çalıştırılmadı.
- 0.1.37'den beri sunulan klasördeki `include` arayüzün arkasında kabul edilir ve cargo onu
  okumadan önce bir bağlantıyla değiştirilen bir yapılandırma dosyası reddedilir. Bu değiştirmenin
  testi
  (`behind_the_interface_an_included_file_swapped_for_a_link_before_cargo_reads_it_is_refused`)
  Linux'ta çalıştı ve macOS'te çalıştırılmadı: Mac'teki denetleyen ajan onu reddetti.
  Aynısı, bu aralıkta dışarıdaki bir dosyayı içine almaya başlayan içine alınmış bir dosyanın
  testi için de geçerlidir (`behind_the_interface_an_included_file_that_starts_to_include_outside_before_cargo_reads_it_is_refused`).
- 0.1.36'dan beri bir cargo yapılandırmasındaki `resolver.lockfile-path` ve `build.build-dir` ile
  sunucunun ortamındaki `CARGO_RESOLVER_LOCKFILE_PATH` ve `CARGO_BUILD_BUILD_DIR` 501 ile
  yanıtlanır ve cargo'nun her çağrısı Rusterpret'in ona verdiği lockfile'ı ve derleme klasörünü
  alır. Önceden cargo, böyle bir ayarın adlandırdığı yerde bir lockfile ya da derleme klasörü
  okuyup yazıyordu, sunulan klasörün dışında da ve programlar için arayüz açıkken de. Rusterpret'in
  denetlediği derleyici bayrakları cargo'ya `CARGO_ENCODED_RUSTFLAGS` olarak ulaşır; böylece
  denetimden sonra değiştirilen bir yapılandırma başka bayraklar getirmez ve Rusterpret'in wrapper'ı
  kendi toolchain'inin derleyicisinden başka hiçbir program başlatmaz. Adlandırılmış bir boru olan ya da 16 MiB'den büyük bir yapılandırma dosyası veya `Cargo.lock` da 501 ile
  yanıtlanır; paketleri dosya olmayan bir şey içeren bir dizin kaynağı da öyle. 0.1.22'den beri
  16 MiB'den büyük bir yerel kütüphane `Cargo.toml` dosyası da 501 ile yanıtlanır; 0.1.19 ile 0.1.21
  onu okuyor ve içindeki bir değişikliği görmüyordu.
- Standart kütüphane cargo ile önbellek klasöründe hazırlanır ve cargo, onun üstündeki bir
  klasörde bulunan her `.cargo/config.toml` dosyasını okur; önbellek alışılmış yerindeyken
  `~/.cargo/config.toml` dosyasını da. 0.1.19'dan beri böyle bir yapılandırmanın belirlediği şey
  kütüphaneye ulaşmaz: orada adı verilen bir wrapper ve bir bağlayıcı çalışmaz; bir profil,
  bayraklar, bir hedef klasörü ve crates.io'nun yerine geçen bir kaynak geçersiz kılınır, sunucunun
  ortam değişkenleri de öyle. Geçersiz kılınamayan şey hazırlığı 501 ile, dosya ya da anahtarla ve
  gerekçeyle reddeder: `[env]`, `paths`, `[patch]`, `include`, bir `target.'cfg(..)'`
  tablosundaki bağlayıcı, `[profile.release]` içindeki bir paket geçersiz kılması, Rusterpret'in
  tanımadığı bir tablo ve klasör, boru, 16 MiB'den büyük ya da geçerli TOML olmayan bir dosya.
  Sunucu yine de dinler ve dosya onarıldıktan sonra kütüphaneyi sonraki istekte hazırlar;
  playground başlangıcında gerekçeyle biter. Böyle bir ayarı korumak için `RUSTERPRET_CACHE`
  değişkenini, üstünde hiçbir cargo yapılandırması bulunmayan bir klasöre ayarla. Önbelleğin
  üstündeki bir `Cargo.toml` da söz sahibi değildir: hazırlığın yardımcı projesi kendi başına bir
  workspace'tir ve önbellekteki kopyasını üstteki bir workspace'in üye sayacağı bir proje 501 ile
  yanıtlanır.
- `[patch]` ve `[replace]`, bir kelime aramasıyla değil, her yazılışta `Cargo.toml` dosyasının tablo
  başlıkları ve anahtarlarıyla bulunur: kendisi `patch`, `replace` ya da `lints` adını taşıyan bir
  bağımlılık çalışır. Rusterpret'ın biçimini izleyemediği bir `Cargo.toml` reddedilir.
- Bir crate, `PATH` ve `RUST_RECURSION_COUNT` değerlerini, `PATH`'in önüne `$CARGO_HOME/bin` koyan
  ve bir artıran rustup proxy'si üzerinden `cargo run` gibi değil, sabitlenmiş toolchain'in yoluyla
  başlatılan cargo'sunun verdiği gibi okur; 0.1.47'den beri ölçü budur ve öyle karşılaştırılır.
  Bir registry'den gelen crate `RUST_TARGET_PATH`'i, `cargo run`'ın hiçbir şey okumadığı yerde
  Rusterpret'e ait boş bir klasör olarak okur, çünkü derleyici bir hedefin tanımını aramak için aynı
  adı kendisi okur ve o olmadan projenin kopyasında arardı; yerel bir kütüphane ise Linux'ta
  çalıştırıldığında onu native olarak okur. Linux'ta ve macOS'ta aynı; tüm ortamın `cargo run` ile
  karşılaştırılması yalnızca Linux'ta çalışır, çünkü `/proc` okur.
- `Cargo.toml` dosyası workspace'ini `package.workspace` ile adlandıran bir proje, native olarak
  çalıştığı yerde de 501 ile yanıtlanır, "a project that belongs to a workspace named so is not
  supported yet".
- macOS'ta release profilinde native olarak derlenen Rust, bir değerin `sin` ve `cos` değerlerini,
  tek başına sorulan aynı işlevlerden 1 ULP'ye kadar farklı yanıtlar, çünkü derleyici onları
  Apple'ın `__sincos_stret` işlevinde birleştirir. Rusterpret debug derlemesi gibi ve tek başına
  sorulan işlevler gibi yanıt verir.
- Bir profildeki `panic = "abort"` 501 ile yanıtlanır. Sayfa `overflow-checks` ve `debug-assertions`
  değerlerini, yerel bir kütüphane gibi, paketinin profilinden alır.
- Kurulum için Rust'ın toolchain yöneticisi, sabitlenmiş toolchain için 1.0 ila 1.5 GB ve ilk
  başlatmada 15 saniye gerekir.
- Her sürüm kendi standart kütüphanesini hazırlar. Bir güncellemeden sonra eski sürümün klasörü, sen
  silene kadar önbellek klasöründe kalır.
- Sunucu, hazırlanmış her sayfa için yaklaşık 1.3 MiB bellek tutar (0.1.26'ya kadar 3 MiB). En
  fazla dört tane olan analiz süreçlerinin her biri, ilk hazırlamasından önce 30 MiB, sonrasında
  98 ila 140 MiB yer kaplar.
- Sunucu sona erdiğinde analiz süreçlerine hiçbir sinyal göndermez. Her biri borusunun sonunu
  okuduğunda sona erer. 0.1.49'dan itibaren sunucu her birine süreç numarasını verir, ve sunucusu
  zaten gitmişken başlayan biri tohumunu almadan önce sona erer: release derlemesiyle 11 başlatmanın
  medyanında başlangıcından 0.015 s sonra, 0.1.48'in 0.021 s sürdüğü yerde, ve başlangıcında
  98.8 MB'ını bir kez okuyan geliştirme derlemesiyle 0.627 s yerine 0.014 s (başka yük altında
  Linux'ta tek bir çalıştırma; bir büyüklük mertebesi, sürümün bir ölçümü değil). Kalan: sunucusu
  tohumunu alırken ölen bir süreç ancak ondan sonra sona erer, ve yaşayan bir sunucunun başlattığı
  bir süreç, sunucusunun gittiğini görmeden önce başlangıcının süresine ihtiyaç duyar; hiçbir şey
  sistemin programı yüklemek için ihtiyaç duyduğu süreyi kısaltmaz. Yalnızca hesap yapan 700 döngü
  altında, 230 ila 725'lik bir yükte, böyle bir süreç geliştirme derlemesiyle 7 çalıştırmanın
  birinde sunucusundan 36.41 s sonra gitmişti, öteki 6 çalıştırmada ise 0.56 ila 1.70 s sonra hiçbiri
  kalmamıştı. macOS'ta çalıştırılmadı.

## Lisans

Rusterpret, aşağıdaki lisanslardan biri kapsamında lisanslanmıştır:

- Apache License, Version 2.0 ([`LICENSE-APACHE`](../../LICENSE-APACHE))
- MIT license ([`LICENSE-MIT`](../../LICENSE-MIT))

Hangisini seçeceğin sana bağlıdır.

Aksini açıkça belirtmediğin sürece, Apache-2.0 lisansında tanımlandığı şekliyle, Rusterpret'a dâhil
edilmek üzere bilerek gönderdiğin her katkı, hiçbir ek koşul veya şart olmaksızın yukarıdaki gibi çift
lisanslı olur.
