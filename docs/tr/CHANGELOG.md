# Değişiklik günlüğü

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · [Español](../es/CHANGELOG.md) · [Français](../fr/CHANGELOG.md) · **Türkçe** · [العربية](../ar/CHANGELOG.md)

Rusterpret'ın geliştirme hafızası. Her sürümün ne içerdiğini, ayrıca neden böyle inşa edildiğini
kaydeder: gerekçeleriyle kararlar, güvenlik önlemleri, yolda yapılan hatalar ve bunlardan çıkarılan
dersler. En yeni sürüm en üstte. Tarihler `YYYY-MM-DD` biçimindedir.

Ölçümlerin yeri [`BENCHMARKS.md`](BENCHMARKS.md) dosyasıdır.

---

## 0.0.3 (2026-11-28)

0.0.3 Linux üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te
çalıştırılmadı ve yayımlandığı günden beri projenin tek çalışma kopyası Linux makinesinde bulunuyor.

0.0.3, dilin çok küçük bir bölümünden sıradan Rust'a atılan adımdır. Kendi veri tipleri, modülleri ve
kütüphane kodu olan bir fonksiyon değiştirilmeden alınır: struct'lar, enum'lar, `match`, referanslar,
move'lar ve yıkıcılar, diziler, slice'lar, `Vec`, `String`, `Option`, `Result` ve `?`, generic'ler,
trait'ler ve trait nesneleri, closure'lar, iterator'lar ve `for`, `async fn` ve `.await`, tüm tamsayı
tipleri, kayan noktalı sayılar ve `char`, eksiksiz `format!`. 0.0.1 ve 0.0.2'nin yorumlayıcısı
genişletilmedi, yenisiyle değiştirildi.

### Yeni bir yorumlayıcı çekirdeği

0.0.2'nin yorumlayıcısı on tür tipli değer tanıyordu ve bir hata tam da buradan çıkmıştı: iki gösterimi
olan tek bir tip. Yeni çekirdekte tipli değer hiç yok. Bellek, istek başına tek bir bayt bloğudur ve
bir değer, derleyicinin o değer için söylediği baytlardır.

- **Yerleşimler derleyiciden gelir.** Boyut, hizalama, alan ofsetleri, bir enum'ın etiketi ve nişleri
  `layout_of` fonksiyonuna sorulur, asla Rusterpret tarafından kararlaştırılmaz. `Option<&T>`, native
  Rust'taki gibi tek bir işaretçidir, çünkü onu aynı kod hesaplar.
- **Fonksiyonlar örnek başına çevrilir.** `run` fonksiyonundan başlanarak ulaşılabilen her fonksiyon,
  native derlemenin yaptığı gibi generic argümanları yerine konmuş hâliyle çevrilir. Trait metotlarına
  yapılan çağrıları derleyici çözer. `dyn` üzerinden yapılan çağrılar fonksiyonu vtable'dan okur. Bu,
  derleyicinin kendi vtable'ıdır ve bellek imajına kopyalanmıştır.
- **Bellek düzdür.** Önce bir null sayfa, sonra sabitler, static'ler ve vtable'lar, sonra yığın, sonra
  heap. Bir işaretçi bu bloğun içindeki bir adrestir, yerel bir değişkene referans ise o değişkenin
  çerçevedeki yuvasının adresidir. Her erişim bloğun bütününe karşı denetlenir, bu yüzden hiçbir
  program sunucunun belleğine dokunamaz. Bloğun içinde başıboş bir işaretçi üzerinden yapılan erişim
  algılanmaz: tanımsız davranış teşhis edilmez.
- **Talimatlar yuvalar üzerinde çalışır.** Operandlar, geçerli çerçevenin ya da sabitlerin içindeki
  ofsetlerdir, bu yüzden çoğu işlem çalışma zamanında işaretçi aritmetiği gerektirmez.

### Standart kütüphane kendi MIR'inden çalışır

`Vec`, `String`, `format!`, iterator'lar, sıralama, `BTreeMap`, `HashMap`, `Rc`, `RefCell` ve sayı
ayrıştırma, yorumlayıcı için yapılmış kopyalar değildir. Bunlar standart kütüphanenin kendisidir,
yorumlanmış hâliyle.

Bir toolchain ile birlikte gelen standart kütüphane yalnızca generic ve inline fonksiyonlar için MIR
taşır. Bu yüzden Rusterpret kendi kütüphanesini bir kez hazırlar: ilk başlatmada standart kütüphaneyi
`rust-src` bileşeninden `cargo check -Zbuild-std` ile, her fonksiyon MIR'ini korusun diye
`-Zalways-encode-mir` ile ve kütüphane işlemciye özgü koddan kaçınsın diye `--cfg miri` ile derler.
Makine kodu üretilmez. Standart kütüphanenin bağımlılıkları `rust-src` içindeki kopyalardan alınır, bu
yüzden bu adım ağ bağlantısı gerektirmez. Linux test makinesinde yaklaşık 15 saniye sürer ve önbellek
klasöründe (`~/.cache/rusterpret` ya da `RUSTERPRET_CACHE`) 98 MB yer tutar. Sunucu ilk isteğini
yanıtlamadan önce yapılır, asla bir istek sırasında değil.

Yorumlayıcının kendisinin sağladıkları ve nedenleri:

| İşlem | Neden kütüphane MIR'inden gelemez | Native Rust ile şununla karşılaştırıldı |
| --- | --- | --- |
| Bellek ayırma (`__rust_alloc`, `__rust_dealloc`, `__rust_realloc`, sıfırlanmış) | ayırıcı, kütüphanenin arkasındaki yabancı bir fonksiyondur | `Vec` ya da `String` kullanan her test programı |
| Bir panic'in sonu (`panic_impl`) | işleyici runtime'a aittir. Mesajı yine kütüphane kodu üretir: yorumlayıcı, kütüphanenin kendi `PanicInfo` değeri üzerinde `to_string` çağırır | taşma, bölme, indeks, `unwrap`, `expect`, `assert_eq!`, `unreachable!` mesajları |
| Derleyici intrinsic'leri, yaklaşık 60 tane (boyutlar, işaretçi ofsetleri, bit sayma, doyumlu aritmetik, tek bir thread üzerinde atomic'ler, `write_bytes`, `copy`) | tanım gereği gövdeleri yoktur | `numbers.rs`, `collections.rs`, `shapes.rs` |
| Matematik fonksiyonları, 33 tane, her biri `f64` ve `f32` için (`sqrt`, `floor`, `pow`, `sin`, `mul_add`, `powi` ve diğerleri) | kütüphane bunlar için C kütüphanesini ya da derleyicinin bir rutinini çağırır | `math.rs`: her biri iki genişlik için de, bit bit karşılaştırılarak |
| `HashMap` için rastgele baytlar (`getrandom`) | bir işletim sistemi çağrısı | bir `HashMap` ve bir `HashSet` dolduran `system.rs` |
| Standart çıktıya ve standart hataya `write` | bir işletim sistemi çağrısı. `println!` metni sunucunun log'una gider | parametre testi log'u okur |
| `clock_gettime` | bir işletim sistemi çağrısı. Kütüphanenin iki saati de sistem saatinden yanıtlanır, bu yüzden makinenin saati geri alındığında `Instant` geri gider | `clock.rs` ve bir sayfanın okuduğu saniyeleri testin saatiyle karşılaştıran bir test |

Programın dışına çıkacak diğer her şey, örneğin bir dosya açmak, ortamı okumak ya da bir thread
başlatmak, isteği 501 durum koduyla sonlandırır ve ulaşılan fonksiyonun adını verir.

### Panic'ler kütüphanenin kendisinindir

Bir taşmanın artık Rusterpret'ın yazdığı bir mesajı yok. MIR'deki denetim, native bir debug
derlemesindekiyle aynı kütüphane fonksiyonunu çağırır ve istek o fonksiyonun söylediğiyle biter:

```console
$ curl 'http://127.0.0.1:8787/?x=2000000000'
rusterpret: runtime error in `double`: panicked at hello.rs:2:5:
attempt to multiply with overflow
```

Testler bu mesajı, native Rust'ın panic verdiği her girdi için native olarak derlenmiş programın
mesajıyla karşılaştırır. Bir panic isteği sonlandırır. Yığın geri sarılmaz: panic'ten sonra yıkıcılar
çalışmaz, `catch_unwind` ise closure'ını çalıştırır ama yakalayamaz.

### Ada göre parametreler

`run`, parametrelerini adresten adlarına göre alır. 64 bite kadar her genişlikte tamsayılar, `bool` ve
`&str` kabul edilir. Eksik bir parametre, tipinin aralığı dışındaki bir değer ve iki kez verilen bir
değer, 400 ile ve parametrenin adını veren bir cümleyle yanıtlanır. Eksik bir parametrede bu cümle,
sayfanın kendi adresini içeren bir örnek de verir. Sayfanın almadığı bir parametre yok sayılır. `run`
herhangi bir tamsayı tipi, `String` veya `&'static str` döndürebilir.

### Birden çok dosya

Bir sayfa modüller bildirebilir (`mod records;`) ve dosyalar dâhil edebilir (`include_str!`). Analiz
süreci bunları kendisi okur ve okuduğu her dosyayı, arayıp bulamadığı her dosyayı, her birini
içeriğinin bir hash'iyle birlikte bildirir. Hazırlanmış bir sayfa yeniden kullanılmadan önce bunlar
diskle karşılaştırılır. Böylece:

- paylaşılan bir modüldeki bir düzenleme, onu kullanan her sayfayı yeniden hazırlar, başka hiçbir
  sayfayı değil
- eksik olan ve artık var olan bir modül dosyası bulunur: derleyici `later.rs` ve `later/mod.rs`
  dosyalarını aramıştı, ikisi de eksik olarak hatırlanır ve biri ortaya çıktığında sayfa yeniden
  hazırlanır
- dâhil edilen bir metin dosyası da aynı şekilde izlenir

### İlk pratik kabul

`examples/vorgaenge/` küçük bir sitedir: `vorgaenge.rs` sayfası ve üç kayıt ile bir süzme fonksiyonu
içeren `records.rs` modülü. Test onu sunar, `/vorgaenge?status=offen` adresini ister ve tam olarak
A-101 ile A-103'ü bekler, native olarak derlenmiş sayfanın döndürdüğüyle karakter karakter aynı olacak
şekilde. Sonra sunucu çalışırken `records.rs` içinde A-103'ü tamamlandı yapar ve sonraki istek yalnızca
A-101'i gösterir. Sonra modüle bir tip hatası yazar, modül dosyasının adını içeren derleyici tanılama
mesajını bekler, hatayı onarır ve yeniden 200 bekler. Hepsi tek bir sunucu sürecine karşı yapılır.

### Bir logo

Rusterpret'in bir logosu var: R harfinin çevresinde kırmızı bir dişli çark, harfin içinde bir terminal
istemi. Dosya `docs/logo.png`, 512 × 512 piksel ve saydam arka planlı; altı dilin hepsinde README'nin
başında duruyor. GitHub onu depodan gösterir. crates.io'da bir crate için ayrı bir logo yok:
yayımlanmış bir sürümün README'sini gösterir ve resmi depodan yükler. 0.0.2'nin sayfası
değiştirilemez, bu yüzden logo crates.io'da 0.0.3 ile görünür.

### Yayından önceki testlerin buldukları

0.0.3'ün ilk eksiksiz hâli 32 testini geçti. Yayından önce yorumlayıcının kendisinin sağladığı her
işlem native Rust ile karşılaştırıldı, yalnızca bir test programının tesadüfen kullandıkları değil.
İstekler de yalnızca en küçük sayfayla değil, sıradan sayfalarla ölçüldü. Bu, beş hata ve bir yavaş
yol buldu. Hatalardan üçü 200 durum koduyla yanlış yanıt veriyordu.

- **`f64::powf` yanlıştı.** `2.0_f64.powf(10.0)`, `1024` yerine `2.000000473111868` yanıtını verdi.
  Derleyicinin işlemi her genişlik için `powf` adını taşır. Yorumlayıcı bu adın sonundaki `f` harfini
  `f32` işareti olarak okudu ve iki sayının da alt dört baytı üzerinde hesap yaptı.
- **`f32` üzerindeki matematik fonksiyonları yanlıştı.** `2.0_f32.sqrt()` ifadesi `0`,
  `(-2.0_f32).abs()` ifadesi `-2`, `2.0_f32.sin()` ifadesi de `2` yanıtını verdi. `sqrt`, `fabs`, `sin`
  ve diğer adlar genişlik taşımaz ve yorumlayıcı bunlar için sekiz bayt aldı.
- **`round_ties_even`, `mul_add`, `powi`, `acosh`, `asinh` ve `abs_sub` isteği 501 ile sonlandırdı.**
  Kütüphane bunlar için `roundeven`, `fma`, `__powidf2`, `acosh`, `asinh` ve `fdim` C fonksiyonlarına
  ulaşır ve yorumlayıcı bunları sağlamıyordu.
- **`u128` üzerinde `checked_ilog2` ve `checked_ilog10` isteği dahili bir hatayla sonlandırdı.**
  Bunlar, sıfır olamayan 128 bitlik bir sayının `Option` değerini kullanır. Boş durumu sayının
  kendisinde saklanır ve yorumlayıcı bu işareti en fazla sekiz baytla okudu.
- **`f16` ve `f128`, `f64` olarak hesaplanıyordu.** İki tip de kararsızdır (unstable) ve
  desteklenmeyenler arasında listelenir, ama bir sayfa onları `#![feature(f16, f128)]` ile açabilir.
  Böyle bir sayı üzerindeki bir matematik fonksiyonu, bir işaret değiştirme ya da bir dönüşüm o zaman
  200 durum koduyla yanlış bir sayı yanıtını veriyordu; oysa README, çalıştırılamayan şeyin
  bildirildiğini vaat eder.

**Düzeltme.** Bir matematik işleminin genişliği argümanının tipinden gelir, asla adından değil. Eksik
altı fonksiyon sağlanıyor. Boş bir durumun işareti tam genişliğiyle okunuyor. Bu son düzeltme önce
yorumlayıcının yeni bir talimatı olarak yazıldı ve benchmark, onunla her programın yüzde 10 yavaşladığını
gösterdi. Artık zaten var olan talimatlardan kuruluyor. `f16` ve `f128` üzerindeki matematik
fonksiyonları, işaret değiştirmeler ve dönüşümler, aritmetiklerinin zaten yaptığı gibi isteği 501 ile
sonlandırır.

**Testler.** Beş test programı ve altı test yeni; ilk dört programın her biri 128 sabit girdi ve 100
seed'li rastgele girdi için çalışır:

- `tests/programs/math.rs`, her matematik fonksiyonunu `f64` ve `f32` için çağırır ve genişlik başına
  96 sonucun bitlerini karşılaştırır; bunlarla birlikte kayan noktalı sayıların aritmetiğini,
  karşılaştırmalarını, dönüşümlerini, çıktısını ve ayrıştırılmasını da.
- `tests/programs/integers.rs`, on iki tamsayı tipinin her birinde 58 işlem, işaretli olanlarda 12
  işlem daha, işaretsiz olanlarda 8 işlem daha ve iki yarısı da kullanılan 128 bitlik sayılarda 23
  işlem çalıştırır. Fonksiyonlar sayfanın içinde `macro_rules!` ile üretilir.
- `tests/programs/details.rs`, dilin README'nin andığı ve hiçbir test programının kullanmadığı
  bölümlerini kapsar: `@` içeren desenler, slice desenleri, `while let`, `FnOnce` olarak geçirilen
  closure'lar, `where` koşulları, `isize`, `const fn`, `VecDeque` ve metin fonksiyonları.
- `tests/programs/clock.rs`, `Instant` ve `SystemTime` kullanır. Bir test ayrıca bir sayfadan
  saniyeleri okur ve bunların kendi saatinin iki okuması arasında olmasını bekler.
- `tests/programs/exotic.rs`, `f16` ve `f128` üzerinde 17 işlemi her biri yedi girdi için çalıştırır.
  Her yanıt ya 501 durum kodu ya da native Rust'ın hesapladığı sayı olmak zorundadır.
- Bir test, iç içe modül klasörlerini iki biçimde de ve bir alt klasörde kendi modülü olan bir sayfayı
  sunar ve her modülü düzenler.

### İstekler belleklerini saklar

Bir isteğin belleği tek bir bloktur ve 0.0.3, her seferinde sistemden yeni bir blok istemek yerine
biten blokları sonraki istek için saklar. Bunu gerekçelendiren ölçüm, hiç bellek ayırmayan 7 satırlık
sayfayı kullandı. Yayından önce benchmark'a eklenen bir sıradan sayfalar tablosu, bu sayfaların bundan
yararlanmadığını gösterdi: metin oluşturan bir sayfa bloğunu büyütür, büyümüş bir blok saklanamayacak
kadar büyük sayılıyordu ve sisteme geri veriliyordu. Böyle her istek yeni bir blok için yaklaşık
0.3 ms ödüyordu. Bir blokta artık baştan 1 MiB'lık heap için yer var ve daha fazla büyümüş bir blok
elden çıkarılmak yerine kısaltılıyor. Kabul örneğinin sayfası 0.58 ms'den 0.28 ila 0.30 ms'ye indi.
Önceki ve sonraki sayılar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasında.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, üçer çalıştırmalık serilerle ölçüldü ve yöntemleriyle
birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasında. Makine ölçüm günü yeni bir çekirdekle yeniden
başlatıldı ve aynı 0.0.2, bundan sonra bir hazırlama için öncekinden yüzde 19 ila 29 daha uzun süreye
ihtiyaç duydu. Bu yüzden 0.0.2 yeniden ölçüldü ve karşılaştırma, makinenin aynı başlatılışından sonraki
iki derleme arasındadır.

- **Yorumlama hızlandı.** `fib(27)`, 80.5 ila 80.9 ms yerine 34.1 ila 35.9 ms sürer: saniyede 95
  yerine 178 ila 187 milyon adım.
- **Hazırlama yavaşladı.** Düzenlemeden sonraki ilk istek, 7 satırlık bir sayfa için 5.8 ila 6.1 ms
  yerine 18.0 ila 18.3 ms, modülüyle birlikte kabul örneği için 32.4 ila 32.7 ms ve 196 satırlık bir
  program için 54.9 ila 55.4 ms sürer. Her hazırlama artık sayfanın ulaştığı kütüphane fonksiyonlarını
  da çevirir ve bunlar her seferinde yeniden çevrilir. Yol haritasının ilk hedefi, yani 15 ms'lik
  bir 95. yüzdelik dilim, tutturulamadı. Çevrilmiş kütüphane fonksiyonlarını saklamak bir sonraki
  iştir.
- **Hazırlanmış bir sayfa 0.13 ila 0.15 ms içinde yanıt verir**; bu, eskisi gibi, 7 satırlık sayfa
  için geçerlidir. Test programlarının sıradan sayfalarından biri ise 0.2 ila 1.0 ms içinde yanıt
  verir.
- **Native Rust'a göre** `fib(27)` 57 ila 66 kat, sıradan sayfalar ise yaklaşık 100 ila 250 kat daha
  yavaştır. Bu metnin ve benchmark'ların daha önceki bir hâli `fib(27)` için 29 ila 30 kat diyordu. O
  sayı, saat hızını düşürmüş bir işlemcide yapılan native bir ölçümden geliyordu ve yanlıştı.
- **İlk başlatma standart kütüphaneyi 14.4 ila 14.6 s içinde hazırlar,** kurulum başına bir kez.

### 0.0.3'ün doğrulanması

- `tests/acceptance.rs` içinde 38 test var, hepsi Linux'ta. Bunların 37'si gerçek HTTP üzerinden gerçek
  sunucuya karşı çalışır, biri altı dili ve kurulum betiğini eşgüdümlü tutar. On test programı teste
  native olarak derlenir ve yorumlanır (`numbers.rs`, `shapes.rs`, `collections.rs`,
  `abstractions.rs`, `system.rs`, `waiting.rs`, `details.rs`, `integers.rs`, `math.rs`, `clock.rs`).
  Her biri 128 sabit girdi ve 100 seed'li rastgele girdi için karşılaştırılır. Native Rust'ın panic
  verdiği girdiler de buna dâhildir: orada mesaj aynı olmak zorundadır. On birinci bir program,
  `exotic.rs`, `f16` ve `f128` üzerindeki işlemleri denetler.
- 0.0.2'ye göre yeni testler: yukarıdaki kabul, eksik bir modül dosyası ve dâhil edilen bir dosya
  içeren paylaşılan bir modül, iç içe modül klasörleri, yedi ret türüyle birlikte ada göre
  parametreler, log'daki `println!` metni, saat, alışılmadık genişlikte kayan noktalı sayılar ve on
  programın karşılaştırmaları.
- 0.0.2'nin önbellek ve başarısız olan bir derleyici süreci için yazılmış testleri değişmeden geçiyor.
- `uv run --no-project testctl.py full` son kod üzerinde geçti. Çalıştırılanlar: biçimlendirme, lint,
  38 test, yeni bir seed ile derin rastgele çalıştırma (native Rust ile karşılaştırmalar ve rastgele
  istekler için 20,000'er tur, bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir
  çalıştırmadan devralınanlar: yok. Atlananlar: Miri (programda `unsafe` yok ve program derleyici
  kütüphanesine, soketlere ve alt süreçlere ihtiyaç duyuyor), fuzzing (`cargo-fuzz` kurulu değil) ve
  Loom (elle yazılmış senkronizasyon yok). Tamamlanmayanlar: yok.
- Benchmark, makine sakinken üç kez, son değişiklikten sonra da yayımlanan çalıştırılabilir dosya
  üzerinde üç kez daha çalıştırıldı. Belgelerin 0.0.3 için verdiği her sayı bu altı çalıştırmadan
  gelir, 0.0.2 de aynı akşam yeniden ölçüldü.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, derleyicinin kendi test takımından
  hiçbir örnek, bu sürümün fuzzing'i (`cargo-fuzz` kurulu değil ve fuzzer bir sonraki sürüme ait) ve
  analiz süreçlerinin çok sayıda hazırlama boyunca ölçümü.

### 0.0.3'ün yayını

2026-11-28 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.0.3` etiketli `1b63aea` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.0.3 crate'i. Sahibinin ayrı bir onayı olmadan yayımlanan ilk sürümdür; sahibi bu adımı aynı gün kaldırdı. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, yeni bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.0.3'ü crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 4.5 saniye, derleme 3.7 saniye sürdü. Kurulan komutun ilk başlatılışı standart kütüphaneyi 14.6 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 758,008 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.0.3'ü kurdu. Toplam 27 saniye, derleme 3.9 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını bildirdi, ki taklidin yaptığı tam olarak budur, ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 38 testi geçti.

Makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.0.3'te henüz desteklenmeyenler

- Yığının geri sarılması (unwinding). Bir panic isteği sonlandırır, `catch_unwind` yakalayamaz,
  panic'ten sonra yıkıcılar çalışmaz.
- Dosyalar, dizinler, ortam, süreçler ve soketler. Bunlardan birine ulaşmak 501 ile yanıtlanır.
- Thread'ler. Atomic'ler, `Mutex`, `OnceLock` ve `Arc`, bir isteğin sahip olduğu tek thread üzerinde
  çalışır.
- `async` closure'lar ve bir crate'ten gelen bir runtime. `async fn`, `.await` ve elle yazılmış
  future'lar, `waiting.rs` dosyasının gösterdiği gibi, sayfanın içinde yazılmış bir executor ile
  çalışır.
- İstekler arasındaki durum. Her istek taze bellekle başlar, bu yüzden bir `static` yeniden başlangıç
  değerine sahip olur. Native bir sunucu onu korurdu.
- Standart kütüphane dışındaki crate'ler. Onlarla birlikte build script'leri ve procedural makrolar
  da.
- Yukarıdaki tablodakiler dışındaki yabancı fonksiyonlar, satır içi assembly, SIMD, `f16`, `f128`.
- Tanımsız davranışın algılanması. Kütüphanenin unsafe ön koşullar için kendi denetimleri kapalıdır.
- Bir isteğin sonunda satır sonu olmadan `print!` ile yazılan metin kaybolur.
- Hiç geri gitmeyen bir saat. `Instant`, sistem saatinden yanıtlanır.
- macOS. 0.0.3'ün hiçbir parçası bir Mac'te çalıştırılmadı.

### 0.0.3'teki bilinen hatalar

Bir klasör adresinin yönlendirmesindeki iki hata, 0.0.3'ün kodu ölçüldükten sonra, HTTP ayrıştırıcısına
fuzzing uygulayan bir sonraki sürüm üzerindeki çalışmada bulundu. Fuzzer 0.0.3'ün parçası değildir. İki
hata da 0.0.1'den beri var, ikisi de 0.0.3 ile yeniden üretildi ve bir sonraki sürüm onları düzeltir.
Sunucu yalnızca `127.0.0.1` üzerinde dinler.

- **Adresteki bir satır sonu karakteri `Location` başlığına ulaşır.** Sonundaki `/` olmayan bir
  klasöre gelen istek, adresi tekrarlayan bir yönlendirmeyle yanıtlanır. Adres ham bir satır sonu
  karakteri içeriyorsa geri kalanı kendi başına bir başlık satırı olur:
  `GET /blog?a<LF>Injected:1 HTTP/1.1` istek satırı, `Location: /blog/?a` ve onu izleyen bir
  `Injected:1` satırıyla yanıtlanır. Bir tarayıcı bu adresi gönderemez, çünkü bir satır sonu karakteri
  için `%0A` yazar. İsteği kendisi yazan bir program gönderebilir.
- **`//blog`, `//blog/` adresine yönlendirilir**; bu, `blog` sitenin bir klasörü olduğunda olur ve bir
  tarayıcı `//blog/` adresini bir host adı olarak okur.

### 0.0.3'teki hatalar ve öğrettikleri

- **Okunmak yerine hatırlanan bir ad.** `String`, `ToString` trait'i gibi bir diagnostic item olarak
  arandı. Oysa bir language item'dır. Her sayfa, standart kütüphanede `String::as_str` olmadığı
  yanıtını verdi. Kural zaten vardı: derleyici arayüzleri hatırlanmaz, okunur. Bu, kütüphanenin
  içindeki attribute'lar için de geçerlidir.
- **Aynı yanlış komut ikinci kez.** Geride kalmış bir sunucu, buna karşı kural yazıldıktan bir saat
  sonra yine komut satırının bir parçasıyla sonlandırıldı. Kural, daha keskin hâliyle: bir denetim
  için sunucu başlatan betikler onun süreç numarasını saklar ve tam olarak o süreci sonlandırır.
- **Yalnızca tek bir komut için ayarlanmış bir değişken.** Bir denetim sunucuyu testlerin önbellek
  klasörü olmadan başlattı ve sunucu standart kütüphaneyi ev dizininde hazırlamaya başladı. Kural: bir
  denetimin ortamında ihtiyaç duyduğu şey, bir önceki satırda değil, sunucuyu başlatan betikte
  ayarlanır.
- **Paylaşılması amaçlanan bir sabit.** `OnceLock` tipindeki bir `const` her kullanımda kopyalanır,
  yani hiçbir şey hiç paylaşılmadı. Derleyici uyarmıştı. Saat artık hiçbir paylaşılan duruma ihtiyaç
  duymuyor.
- **Bir addan okunan bir genişlik.** `powf` fonksiyonunun ve `f32` üzerindeki fonksiyonların yanlış
  sonuçları, bir sayının boyutunu işlemin adından alan tek bir satırdan çıktı. Kural yerleşimler için
  yazılmıştı ve burada uygulanmadı. Kural: bir boyut tipten gelir ve tipin söylediği bir şey için asla
  bir ad okunmaz.
- **Karşılaştırılmadı diye listelendi ve öyle bırakıldı.** Bu değişiklik günlüğü, `floor` ve `sqrt`
  dışındaki matematik fonksiyonlarının henüz native Rust ile karşılaştırılmadığını söylüyordu. Cümle
  doğruydu ve sürüm bu cümleyle yayımlanmayı bekliyordu. Onları karşılaştırmak bir saat sürdü ve üç
  hata buldu. Kural: yorumlayıcının kendisinin sağladığı şey, bir sürüm yayımlanmadan önce native Rust
  ile karşılaştırılır. Karşılaştırılmadığını söyleyen bir cümle bir betimleme değil, bir görevdir.
- **Testi olmayan bir vaat.** README, Rusterpret'ın çalıştıramadığı her şeyin bildirildiğini ve asla
  yanlış çalıştırılmadığını söyler. `f16` ve `f128` için hiçbir test bu cümleyi denetlemiyordu ve üç
  tür işlem yanlış sayılar hesapladı. Kural: README'nin bir davranış vaat eden her cümlesinin bir
  testi vardır.
- **Yalnızca uğruna yapıldığı durumda ölçülen bir optimizasyon.** İstek belleğinin yeniden kullanımı
  en küçük sayfayla denetlendi ve yalnızca o tür sayfa için işe yarıyordu. Kural: bir optimizasyonu
  gerekçelendiren ölçüm sıradan sayfalar kullanır.
- **Yavaş bir saat hızında ölçülmüş bir sayıyla karşılaştırma.** Benchmark, native `fib(27)`
  fonksiyonunun süresini sunucuyu bekledikten hemen sonra otuz kez ölçtü. İşlemci saat hızını
  düşürmüştü, native çalıştırma 0.6 ms yerine 1.1 ms sürdü ve native Rust'a göre çarpan 29 ila 30
  çıktı. Gerçekte 57 ila 66'dır. Kural: native kodun süresi, kod bir süre çalıştıktan sonra ölçülür ve
  iyi görünen türetilmiş bir sayı, türetildiği iki sayıyla karşılaştırılarak denetlenir.
- **Bir yeniden başlatmanın iki yanında karşılaştırılan iki sürüm.** Makine saat 17:40'ta yeni bir
  çekirdekle yeniden başlatıldı. Aynı 0.0.2, bundan sonra bir hazırlama için yeniden başlatmadan
  öncekine göre yüzde 19 ila 29 daha uzun süreye ihtiyaç duydu. Kural: iki sürüm yalnızca ikisi de
  makinenin aynı başlatılışından sonra ölçüldüyse karşılaştırılır ve eski olan yeniden ölçülür.
- **Projenin kendi ikinci oturumunun bozduğu ölçümler.** Üç benchmark çalıştırması, projenin başka bir
  oturumu kendi ölçümü için 32 işlemcinin hepsini yüklerken yapıldı. Bunlar atıldı. Kural: bir betik
  bir çalıştırmayı yalnızca yük düşükken başlatır ve yükü çalıştırmadan önce ve sonra kaydeder;
  oturumlar da ağır çalıştırmaları birbirine bildirir.
- **Sunucusunu geride bırakan bir denetim betiği.** README'deki komutlar için yazılmış bir betik
  sunucuyu başlattı ve aradaki bir adım başarısız olduğunda onu sonlandırmadan çıktı. Sonraki denetim
  eski sunucuyla konuşacaktı. Kural: böyle bir betik sunucusunu her çıkış yolunda sonlandırır.

## 0.0.2 (2026-11-28)

0.0.2, 0.0.1'in yolunu doğru ve güvenilir kılar. Yanlış bir yanıtı düzeltir, sayfaların birbirinden
bağımsız hazırlanmasını sağlar ve derleyiciyi kendi sürecine taşır; böylece başarısız olan bir derleyici
artık sunucuyu sonlandırmaz. Dilin desteklenen bölümü 0.0.1'dekiyle aynıdır. Dilin kendisi üzerindeki
çalışma bir sonraki sürümdür.

0.0.2 Linux üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). 0.0.1
yalnızca tek bir Mac'te çalıştırılmıştı, 0.0.2 ise henüz bir Mac'te çalıştırılmadı.

### Bir sayı ile bir bayraktan oluşan çiftin tek bir gösterimi var

0.0.1'in bir gözden geçirmesi somut bir şüpheyi dile getirdi: yorumlayıcı, `(i32, bool)` tipindeki
sıradan bir tuple'ı denetimli bir hesaplamanın dahili sonucuyla karıştırıyor olabilirdi. Şüphe
doğruydu. Bu program geçerli Rust'tır ve native derlendiğinde `x = 21` için `21` döndürür:

```rust
fn wert(paar: (i32, bool)) -> i32 {
    paar.0
}

pub fn run(x: i32) -> i32 {
    wert((x, true))
}
```

Rusterpret 0.0.1, `/?x=21` isteğini HTTP 500 ile yanıtlıyordu:

```console
$ curl 'http://127.0.0.1:8787/?x=21'
rusterpret: runtime error in `wert`: internal interpreter error: result read from a non-checked local
```

**Neden.** MIR'de denetimli bir `+`, `-` veya `*` işleminin tipi `(i32, bool)` olur: sonuç ve taşma
bayrağı. Yorumlayıcı böyle bir değeri kendine ait kompakt bir biçimde, diğer her tuple'ı ise heap'inde
bir grup olarak tutuyordu. Çeviri, bir alanın nasıl okunacağına yalnızca tipe bakarak karar veriyordu.
Bu yüzden bir `(i32, bool)` üzerindeki `paar.0` her zaman kompakt biçimi bekliyordu, oysa `(x, true)`
bir grup oluşturmuştu. Tek bir tipin iki gösterimi vardı ve okuyan taraf bunlardan yalnızca birini
biliyordu.

**Düzeltme.** Gösterime tip karar verir, başka hiçbir şey değil. Her `(i32, bool)`, onu ister bir
hesaplama ister sıradan bir tuple ifadesi üretmiş olsun, kompakt çifttir. Koddaki adlar da buna uyar:
değer bir `Pair` olur, alanları `Number` ve `Flag` olarak okunur.

**Test.** Yukarıdaki program, değiştirilmeden `tests/programs/pair.rs` dosyasıdır; hem native derlenir
hem yorumlanır. Üç program daha şunları kapsar: bir fonksiyon sınırının ötesinde `true`, `false` ve
hesaplanmış bir bayrakla ikinci alan; sıradan bir çiftin yanında gerçek bir denetimli `x + 1` (hem
native'de hem Rusterpret'ta `i32::MAX` değerinde taşar); yerel değişken, kopya ve dönüş değeri olarak,
bir referansın arkasında ve başka bir tuple'ın içine yerleştirilmiş çiftler. Test düzeltmeden önce
başarısız oluyordu, düzeltmeden sonra geçiyor. 0.0.1'in hiçbir testi `(i32, bool)` tipinde bir tuple
içermiyordu.

### Sayfalar artık birbirini beklemiyor

0.0.1'de tek bir kilit önbelleğin tamamını koruyordu ve derleyici bir dosyayı analiz ederken
tutuluyordu. `a.rs` analiz edilirken, çoktan hazırlanmış `b.rs` için gelen bir istek beklemek
zorundaydı.

- **Her sayfanın kendi yuvası var.** Önbelleğin tamamının kilidi yalnızca yuvayı bulmak için tutulur.
  Bir yuvanın kilidi yalnızca dosyayı okumak ve karşılaştırmak için tutulur. Analiz sırasında hiçbir
  kilit tutulmaz.
- **Aynı yeni içerik için gelen istekler tek bir hazırlamayı paylaşır.** İçeriğinin zaten
  hazırlanmakta olduğunu gören bir istek o hazırlamayı bekler ve onun sonucunu alır. Böyle bir yanıt
  `X-Rusterpret-Prepared: shared` taşır ve log, isteğin beklediği sürümü belirtir.
- **Daha eski bir sonuç asla daha yenisinin yerini almaz.** Her hazırlama numarasını, dosyanın
  okunduğu anda, sayfasının kilidi altında alır. Biten bir hazırlama, yalnızca numarası saklanan
  hazırlamanın numarasından büyükse saklanır. Geç biten daha eski bir hazırlama, kendisini bekleyen
  istekleri yine yanıtlar ve başka hiçbir şeyi değiştirmez.

**Nasıl test ediliyor.** Sabit bir bekleme süresi hiçbir şeyi kanıtlamazdı, bu yüzden testler analizi
kesin bir noktada durdurur. `RUSTERPRET_GATE` ortam değişkeni bir adres içerdiğinde her analiz, tip
denetiminden sonra o adrese bağlanır, hangi sayfayı analiz ettiğini söyler ve yanıtı bekler. Test
diğer uçtur: `a.rs` dosyasının derleyicinin içinde olduğunu bilir; `b.rs` sayfasına, statik bir
dosyaya, var olmayan bir sayfaya ve kendi analizine ihtiyaç duyan üçüncü bir sayfaya gerçek istekler
gönderir ve ancak ondan sonra `a.rs` analizinin devam etmesine izin verir. Sıralama testi daha eski
bir hazırlamayı bekletir, daha yenisinin bitmesine izin verir ve eskisini en son serbest bırakır.
Numaraların karşılaştırılması kaldırıldığında bu test başarısız olur, bu bir kez denendi. Kapı testler
için vardır ve değişken ayarlanmamışsa hiçbir şey yapmaz.

### Derleyici kendi sürecinde çalışıyor

0.0.1, derleyiciyi sunucu sürecinin içinde çalıştırıyor ve panic'lerini `catch_unwind` ile
yakalıyordu. Bu yalnızca yığını geri saran panic'leri yakalar. Bir abort, bir yığın taşması, başarısız
bir bellek ayırma ya da bir sinyal sunucunun tamamını sonlandırırdı.

Analiz artık ayrı, uzun ömürlü bir süreçte çalışıyor: sunucunun `--worker` ile başlattığı aynı
program. Sunucu bir dosyanın adını ve içeriğini gönderir, karşılığında ya çevrilmiş programı ya da bir
rapor alır. Bir analiz süreci sunucuyla birlikte başlatılır; birkaç sayfa aynı anda analiz edildiğinde
başkaları da başlatılır, en fazla dört. Yorumlayıcı sunucu sürecinde kalır, bu yüzden hazırlanmış bir
sayfaya gelen istek analiz sürecine hiç dokunmaz.

Testlerle kanıtlananlar, her biri gerçek isteklerle:

| Analiz sırasında ne olur | Bekleyen isteğe verilen yanıt | Sonrası |
| --- | --- | --- |
| Derleyici dosyada bir hata bildirir | tanılama mesajıyla 500, `X-Rusterpret-Error: diagnostic` | yanıt, dosya değişene kadar saklanır |
| Dosya, desteklenen bölümün dışında kalan geçerli Rust'tır | konum ve yapıyla 501, `X-Rusterpret-Error: unsupported` | yanıt, dosya değişene kadar saklanır |
| Derleyici panic verir ve yığını geri sarar | 503, `X-Rusterpret-Error: compiler` | o süreç kullanımdan kaldırılır, sonraki istek yeni bir süreç başlatır ve yanıtlanır |
| Analiz süreci derleyicinin içinde abort ile sonlanır (`abort`, sinyal 6) | çıkış durumuyla 503, `X-Rusterpret-Error: compiler` | sonraki istek yeni bir süreç başlatır ve yanıtlanır |
| Analiz süreci dışarıdan öldürülür (sinyal 9) | çıkış durumuyla 503, `X-Rusterpret-Error: compiler` | sonraki istek yeni bir süreç başlatır ve yanıtlanır |
| Analiz süreci boştayken ölür | en fazla bir istek 503 alır | sonraki istek yanıtlanır |
| Program çalışırken başarısız olur (taşma, bir sınır) | fonksiyon ve nedenle 500, `X-Rusterpret-Error: runtime` | onarılacak bir şey yok, hazırlanmış program saklanır |

Hazırlanmış sayfalar bütün bunlar boyunca yanıt vermeye devam eder. Derleyici sürecinin başarısızlığı
saklanmaz: aynı içerik sonraki istekle yeniden analiz edilir, çünkü başarısızlığın dosyayla hiçbir
ilgisi olmayabilir.

**Garanti edilmeyenler.** Hiç bitmeyen bir analiz durdurulmaz. Onu başlatan istek bekler, aynı içerik
için gelen istekler de bekler. Diğer sayfalar yanıtlanır. Yorumlayıcının kendi içindeki bir hata, o
tek isteğin thread'ini yanıt vermeden sonlandırırdı. Adım, çağrı derinliği ve bellek sınırları, bir
programın buna yol açamaması için vardır.

**Maliyet, ölçülmüş hâliyle.** Linux test makinesinde, 7 satırlık programın düzenlenmesinden sonraki
ilk istek, derleyici sunucunun içindeyken 6.1 ila 6.3 ms (300 örneğin medyanı, üç çalıştırma), ayrı
süreçle 4.7 ila 4.9 ms sürdü. Dosyayı göndermek ve programı almak, her bağlantı için yeni bir thread
yerine kalıcı bir thread üzerinde analiz yapmanın kazandırdığından daha azına mal olur. Sunucu
başladıktan sonraki en ilk istek yavaşladı: 8.4 ila 8.6 ms yerine 13.2 ila 14.0 ms, çünkü analiz süreci
o anda hâlâ derleyici kütüphanesini yüklüyor. Tüm sayılar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasında.

### Linux'ta kurulum betiği

0.0.1 yalnızca bir Mac'e kurulmuştu ve kurulum betiği sistem hakkında tek bir şey biliyordu: macOS'te
Xcode Command Line Tools eksikse herhangi bir indirmeden önce durur, çünkü onlar olmadan hiçbir şey
bağlanamaz. Linux'ta aynı sorunun başka bir adı var. Rust, C derleyicisi `cc` ile bağlar ve yeni
kurulmuş bir sistemde her zaman bir C derleyicisi bulunmaz. O zaman derleme, toolchain indirildikten
sonra başarısız olurdu. Kurulum betiği artık Linux'ta önce `cc` olup olmadığını denetler ve kurulacak
paketin adını söyler. Toolchain Linux'ta 1.4 GB, macOS'te 1.0 GB yer tutar; kurulum betiği de README
de bunu söyler.

### 0.0.2'nin doğrulanması

- `tests/acceptance.rs` içinde 29 test var, hepsi Linux'ta. Bunların 28'i gerçek HTTP üzerinden gerçek
  sunucuya karşı çalışır, biri altı dili ve kurulum betiğini eşgüdümlü tutar. Altı test yeni: native
  Rust ile karşılaştırılan çiftler, başka bir sayfa derleyicinin içindeyken yanıt veren hazırlanmış bir
  sayfa, birkaç istek için tek bir ortak hazırlama, daha yenisinden sonra biten daha eski bir
  hazırlama, bir analiz sürecinin başarısız olabileceği üç yol ve boştayken öldürülen bir analiz
  süreci.
- Saklanan ya da hemen yanıtlanan üç başarısızlık türü (`diagnostic`, `unsupported`, `runtime`), onlar
  için zaten var olan testlerde başlıklarına bakılarak denetlenir.
- `uv run --no-project testctl.py full` son kod üzerinde geçti: biçimlendirme, lint, testler, yeni bir
  seed ile derin rastgele çalıştırma (native Rust ile karşılaştırma ve rastgele istekler için 20,000'er
  tur, bu bütçede hiçbir şey bulunmadı) ve `cargo package`.
- Benchmark son kod üzerinde üç kez çalıştırıldı. Belgelerin 0.0.2 için verdiği her sayı bu
  çalıştırmalardan gelir.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu Linux makinesinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta da hiçbir şey.

### 0.0.2'nin yayını

2026-11-28 tarihinde sahibinin onayıyla yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.0.2` etiketli `c424a05` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.0.2 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, yeni bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.0.2'yi crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 2.9 saniye, derleme 2.4 saniye sürdü. Kurulan komut yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/site/` klasörünü de sundu: `21 doubled is 42.` içeren başlangıç sayfası ve `/double?x=21` için `42`.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3'ü, ardından rustup'ın varsayılan yaptığı araç zincirini (1.4 GB), sonra `rusterpret` 0.0.2'yi kurdu. Toplam 21 saniye, derleme 2.5 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını bildirdi, ki taklidin yaptığı tam olarak budur, ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Sürüm yayınından önce kurucu, yolunda hiçbir C derleyicisi olmadan da çalıştırıldı. Herhangi bir indirmeden önce durdu ve kurulacak paketin adını söyledi.
- Deponun yeni bir klonu `cargo test` ile 29 testi geçti.

Makinede hiçbir şey değiştirilmedi. Aynı denetim bir Mac'te henüz yapılmadı.

### 0.0.2 sürümünün bilinen sınırları

- Dil, 0.0.1'in dilidir. Aşağıda 0.0.1'in "Bilinen sınırlar" bölümündeki her şey hâlâ geçerlidir.
- Hiç bitmeyen bir analiz durdurulmaz.
- Her analiz süreci derleyiciyi bellekte tutar. Tek bir okuma bir süreç için 198 MiB gösterdi ve en
  fazla dört süreç olabilir. Bir sürecin çok sayıda hazırlama boyunca büyüyüp büyümediği ölçülmedi.
- `run` fonksiyonu `x` alan bir sayfa, `x` eksik olduğunda örnek olarak `/?x=7` adresini gösterir;
  sayfanın `/double` gibi başka bir adresi olsa bile.

### 0.0.2'deki hatalar ve öğrettikleri

- **Tek tip, iki gösterim.** Yukarıdaki çift hatası bir optimizasyondan doğdu: genel tuple'ın yanında,
  denetimli aritmetiğin sonucu için kompakt bir değer. Kural: bir değerin gösterimi yalnızca tipinden
  çıkar. Tek bir tipin iki gösteriminin yararlı göründüğü yerde, değeri okuyan her yerin ikisini de
  kabul ettiği bir testle gösterilmek zorundadır.
- **Bir test, hiç başlamayan bir analizi bekledi.** Başarısız olan bir derleyici
  süreci için yazılan testin ilk sürümü, turları arasında aynı dosya içeriğini geri yüklüyordu. Sunucu
  haklı olarak saklanan sonucu yeniden kullandı, hiçbir analiz başlamadı ve test bir analiz bekledi.
  Kural: taze bir hazırlamaya ihtiyaç duyan bir test içeriği değiştirmek zorundadır, çünkü önbellek
  içeriğe göre çalışır.
- **Süreçleri komut satırlarına göre sonlandıran bir komut, kendisini çalıştıran kabuğu da
  sonlandırdı.** Sürüm yayını denetlenirken, geride kalmış bir sunucu `pkill -f` ve yolunun bir
  parçasıyla sonlandırılacaktı. Komutu çalıştıran kabuk kendi komut satırında aynı metni taşıyordu ve
  o da sonlandırıldı. Kural: bir süreci, başlatıldığı andan itibaren bilinen numarasıyla sonlandır.
- **Arka plana atılan bir komut, başlattığı süreci gizledi.** `hello.rs` denetimi, sunucuyu `&&` ile
  birbirine bağlanmış bir komut zincirinin sonunda başlattı ve zincirin tamamını arka plana attı.
  Kabuğun geri verdiği numara sunucuya değil, zincire aitti. Sunucu portunda yaşamaya devam etti,
  sonraki denetim portu açamadı ve isteklerini eski sunucu eski dosyayla yanıtladı. Yanıtlar akla
  yatkın görünüyordu ve yanlıştı. Kural: yalnızca sunucuyu arka plana at ve her denetim, sunucunun
  hangi dosyayı sunduğunu görmek için sunucu log'unun ilk satırını okusun.

## 0.0.1 (2026-11-28)

İlk eksiksiz yol: gerçek bir `.rs` dosyası Rust derleyicisinin ön ucundan geçer, MIR'e dönüşür,
Rusterpret'ın kendi talimatlarına çevrilir, Rusterpret'ın kendi yorumlayıcısı tarafından yürütülür ve
HTTP üzerinden yanıt verir. Dosya, sunucu çalışırken düzenlenebilir. Bu tür dosyalardan oluşan bir
klasör küçük bir web sitesidir: sıradan dosyaların yanında, HTML ile yanıt veren ve Rust ile yazılmış
sayfalar.

Ad, Rust ile interpret (yorumlamak) sözcüklerini birleştirir. Seçimden önce crates.io ve GitHub kontrol
edildi: `rusti`, `irust` ve `rustint` alınmış, `rusterpret` ikisinde de boştu.

### Sayfalar ve siteler

- `rusterpret serve <folder>` bir klasörü web sitesi olarak sunar. Her `.rs` dosyası bir sayfadır: `/`
  `index.rs`, `/about` `about.rs`, `/blog/` `blog/index.rs` dosyasıdır. `.rs` dosyası olmayan yerde
  aynı adlı `.html` dosyası yanıt verir. Diğer her dosya, uzantısına göre belirlenen bir içerik tipiyle
  olduğu gibi teslim edilir. Hedef verilmezse geçerli klasör sunulur ve `serve` sözcüğü yazılmayabilir.
- `run`, `String` veya `&str` döndürebilir. Metin `text/html; charset=utf-8` olarak gönderilir, böylece
  Rust ile yazılmış bir sayfa HTML ile yanıt verir. Bir `i32` hâlâ düz metin olarak gönderilir.
- Desteklenen dil, metin ve sayfaların ihtiyaç duyduklarıyla büyüdü: `&str` ve `String`, `String::new`,
  `String::from`, `push_str`, `as_str`, `clone`, `to_owned`, `i32`, `bool` ve metin üzerinde
  `to_string`, `+ &str`, metin üzerinde `==` ve `!=`, `{}`, isimli (`{x}`) ve numaralı (`{0}`)
  argümanlar ve `{{ }}` ile `format!`, tuple'lar, yerel değişkenlere referanslar ve `*`.
- Her sayfa kendi başına hazırlanır ve önbelleğe alınır. Bir sayfanın düzenlenmesi diğerlerine
  dokunmaz.
- `examples/site/` küçük bir sitedir: `format!` ile oluşturulan Rust ile yazılmış bir başlangıç sayfası,
  bir sayı döndüren bir sayfa, statik bir HTML sayfası, bir simge ve bir web manifest.

**Adres sayfayı adlandırır, dosyayı değil.** `/about.rs` değil, `/about`. Bir `.rs` dosyası hiçbir
yazılışta (`.RS`, `.r%73`) dosya olarak teslim edilmez, bu yüzden bir sayfanın kaynağı sunucu
üzerinden okunamaz. `/about.rs` için verilen 404 doğru adresi söyler.

**Bir program, aynı adlı bir HTML dosyasına üstün gelir.** Statik bir sayfa Rust sayfasına
dönüşürken ikisi bir süre birlikte bulunur. Yanıt o zaman gizlenen dosyayla birlikte
`X-Rusterpret-Hidden` başlığını taşır ve log hangi dosyanın öncelikli olduğunu söyler. Böylece gölgeleme
görünür olur.

**Yalnızca görünür biçimde klasörün içinde bulunan şey teslim edilir.** Her yolun kodu çözülür,
`canonicalize` ile çözümlenir ve hâlâ klasörün içinde bulunmak zorundadır. Nokta ile başlayan adlar
(`.env`, `.git`) her düzeyde reddedilir, ters eğik çizgiler ve NUL baytları da öyle. Klasörün dışına
ya da bir `.rs` dosyasına götüren sembolik bir bağlantı izlenmez.

**Eğik çizgisiz bir klasör adresi yönlendirilir.** `/blog`, sorgu korunarak `/blog/` adresine 301 ile
yanıt verir. Böylece `blog/index.html` içindeki göreli bağlantılar klasörün içinde kalır.

**Dosyalar akış olarak gönderilir.** Bir dosya, açık tutamacından uzunluğuyla birlikte gönderilir ve
önce belleğe okunmaz. Bir test 24 MiB'lık bir dosya gönderir.

**HTML kendi içerik güvenliği politikasını alır.** Bir sayfadan gelen metin ve `.html` dosyaları
`default-src 'self'; frame-ancestors 'none'` ile gönderilir: bir sayfa stilleri, betikleri ve görselleri
aynı sunucudan yükleyebilir, başka hiçbir yerden yükleyemez ve başka hiçbir site onu bir çerçeve içine
alamaz. Diğer her yanıt `default-src 'none'` politikasını korur.

**`format!`, derleyicinin kendi şablonundan okunur.** Sabitlenen commit'te `format!`, bayt olarak
kodlanmış bir şablonla bir `Arguments::new` çağrısına dönüşür: uzunluklarıyla birlikte düz metin
parçaları (127'ye kadar bir bayt, ötesinde iki bayt), sonraki argüman ve numarasıyla belirtilen bir
argüman için işaretler ve bir bitiş baytı. Rusterpret bu şablonu dosya hazırlanırken bir kez çözer ve
çalışma zamanında doldurur. Geri kalan her şey (`{:?}`, `{:x}`, genişlik, kesinlik, hizalama) konumuyla
birlikte bildirilir.

**Metnin bir bellek sınırı var.** Bir isteğin metinleri ve tuple'ları, parça başına sabit bir maliyetle
birlikte 64 MiB'a sayılır. Sonsuz bir döngüde bir metni ikiye katlayan bir sayfa
`memory limit of 64 MiB for text and tuples exceeded` ile sona erer ve sunucu erişilebilir kalır.

### Tek komutla kurulum

README iki komut istiyordu: önce Rust'ın kurulum aracı, sonra Rusterpret'ınki. Proje sahibi tek bir satır istedi. `install.sh` artık ikisini birden yapıyor:

- `rustup` yoksa betik, rustup.rs adresindeki resmî kurulum aracını soru sormadan çalıştırır: `sh -s -- -y --default-toolchain none`. Varsayılan toolchain olmadığı için yalnızca sabitlenmiş nightly indirilir, ek bir stable indirilmez. rustup her zamanki gibi `~/.cargo/bin` dizinini yeni terminallerin PATH'ine ekler. rustup'ın varsayılan profiline dokunulmaz.
- macOS'te betik önce `xcode-select -p` ile denetler. Her Rust programı, Command Line Tools içindeki sistem bağlayıcısına ihtiyaç duyar. Onlar olmadan `cargo install` ancak 1 GB indirdikten sonra başarısız olurdu. Artık betik hemen durur ve `xcode-select --install` komutunu söyler.
- rustup kurulum aracı çalıştıktan sonra da bulunamazsa (örneğin ağ yoksa), betik daha sonra `rustup: not found` hatasıyla düşmek yerine açık bir mesajla durur.
- README tek komutla başlıyor. Elle yazmak için iki komut duruyor, sistem bağlayıcısı da gereksinimler arasında listeleniyor.

Yayından önce denetlenenler:

- Command Line Tools olmadan (başarısız olan bir `xcode-select` ile canlandırıldı): betik hiçbir şey indirmeden 1 çıkış koduyla durdu ve hiçbir dosya oluşturmadı.
- Rust olmadan, boş bir ev dizininde: rustup kendini kurdu, ardından sabitlenmiş toolchain'i (1.0 GB) kurdu ve varsayılan ayarlı olmadığında rustup'ın yaptığı gibi bu toolchain'i varsayılan yaptı. README bunu, değiştirmek için `rustup default stable` ile birlikte söylüyor. Bir kurulum aracının geride ne bıraktığına dair bir cümle, ancak kurulum aracı boş bir ev dizininde çalıştırıldıktan sonra yazılır.

Yayımlanan sürümün crates.io'dan çalıştırılması "Yayın" bölümünde kaydedilmiştir.

### 0.0.1 neler yapıyor

- `rusterpret serve <folder>` bir klasörü web sitesi olarak, `rusterpret serve <file.rs>` tek bir Rust
  kaynak dosyasını sunar; ikisi de `127.0.0.1` üzerinde, varsayılan olarak `8787` portunda. `--port 0`,
  boş bir portu sistemin seçmesini sağlar.
- Tek bir dosyayla `GET /`, o dosyanın `pub fn run()` fonksiyonunu çağırır. Bir klasörle sayfayı adres
  seçer. Döndürülen bir `i32` düz metin olarak, döndürülen metin HTML olarak gönderilir.
- Giriş noktası `pub fn run(x: i32)` ise değer adresten gelir: `GET /?x=7`. Tek bir dosyayla `/run`,
  `/` için ikinci bir addır.
- Ayrıştırmayı, tip denetimini ve borrow denetimini gerçek derleyici ön ucu yapar: aynı süreç içinde,
  `rustc_driver` üzerinden. Derleyicinin tanılama mesajları değiştirilmeden döndürülür.
- Desteklenen dil: fonksiyonlar (iç içe ve özyinelemeli olanlar da), `i32`, `bool`, literaller,
  `const` öğeleri, `mut` ve gölgeleme içeren yerel değişkenler, `+`, `-`, `*`, altı karşılaştırma,
  `&&`, `||`, `if`/`else`, erken `return`, aynı dosyadaki generic olmayan fonksiyonlara doğrudan
  çağrılar ve sayfalar için metin, tuple'lar, referanslar ve `format!` (bkz. "Sayfalar ve siteler").
- Aynı MIR işlemlerini ürettikleri için şunlar da çalışıyor ve test edildi: `while`, `break` içeren
  `loop`, `i32` ve `bool` üzerinde `match`, dönüş değeri olmayan fonksiyonlar.
- `i32` taşması; fonksiyonu, işlemi ve her iki operandı belirten bir çalışma zamanı hatasıdır.
- Bu bölümün dışında kalan geçerli Rust, yanlış yürütülmek yerine satır, sütun ve yapı belirtilerek
  bildirilir (HTTP 501).
- Bir sayfa dosyasının içeriği her istekte karşılaştırılır. Yalnızca yeni içerik hazırlanır.
  Hazırlanmış talimatlar sonraki tüm isteklerde yeniden kullanılır. Başarısızlıklar da aynı şekilde
  hatırlanır.
- Her istek 10,000,000 yorumlayıcı adımı, 1,000 iç içe çağrı ve 64 MiB metin ve tuple ile sınırlıdır.
- `X-Rusterpret-Version`, `X-Rusterpret-Prepared` (`fresh` veya `reused`), `X-Rusterpret-Steps` ve
  `X-Rusterpret-Hidden` yanıt başlıkları ne olduğunu gösterir.
- `install.sh`, sabitlenmiş toolchain'i ve `rusterpret` komutunu tek satırla kurar.
- README, değişiklik günlüğü ve benchmark'lar altı dilde mevcut: İngilizce, Almanca, İspanyolca,
  Fransızca, Türkçe ve Arapça.
- `MIT OR Apache-2.0` ile lisanslıdır.

### Kabul

Tüm maddeler, `cargo run --release -- serve ./examples/calculator.rs` ile başlatılan release
derlemesine yapılan gerçek HTTP çağrılarıyla gösterildi. Sunucu süreci ilk çağrıdan son çağrıya kadar
aynıydı. O sırada örnek, değerini adresten alıyordu (`run(x: i32)`, `x * 2`) ve `/run?x=` biçiminde
çağrılıyordu. O program `tests/programs/doubled.rs` olarak saklanıyor.

| Adım | İstek | Yanıt |
| --- | --- | --- |
| Özgün dosya, `x * 2` | `/run?x=7` | `14` |
| | `/run?x=-1` | `0` |
| Sunucu çalışırken dosya `x * 3` olarak değiştirildi | `/run?x=7` | `21`, sürüm 2, `fresh` |
| | `/run?x=8` | `24`, sürüm 2, `reused` |
| Dosya `x * true` olarak değiştirildi | `/run?x=7` | `error[E0277]: cannot multiply i32 by bool` içeren HTTP 500, sürüm 3 |
| Dosya `x * 2` olarak düzeltildi | `/run?x=7` | `14`, sürüm 4, yeniden başlatma yok |
| Geçersiz `x` | `/run?x=abc`, `/run?x=2147483648`, `/run?` | her biri HTTP 400 |

O oturumun sunucu log'u, her dosya içeriği için tek bir hazırlama gösteriyor: sürüm 1 için 6 ms,
sürüm 2 için 3 ms, sürüm 3 (reddedildi) için 8 ms, sürüm 4 için 3 ms.

### Tarayıcıda ilk kullanım ve değiştirdikleri

Rusterpret'ı tarayıcıda kullanan ilk kişi örneği `x * 4` olarak düzenledi ve `x=8` için `32` aldı. Bu
oturumdan iki sonuç çıktı.

**Adres `/` oldu ve değer dosyanın içine taşındı.** `/run?x=...` yazmak, Rusterpret'ın peşinde olduğu
ritim değil. Örnek artık içinde `let x = 8;` olan `pub fn run() -> i32` biçiminde, adres de yalın
hâliyle `http://127.0.0.1:8787/`. Gerçek çağrılarla gösterildi:

| Adım | İstek | Yanıt |
| --- | --- | --- |
| Örnek, geldiği hâliyle (`let x = 8;`, `x * 4`) | `/` | `32` |
| `let x = 8;` satırı `let x = 9;` yapıldı | `/` | `36` |
| Giriş noktası `run(x: i32)` olarak değiştirildi | `/?x=7`, `/?x=-1` | `28`, `0` |
| | `/` | HTTP 400, `Parameter x is missing: run takes x: i32` |
| | `/?x=2000000000` | HTTP 500, `i32 overflow: 2000000000 * 4 does not fit in i32` |
| | `/run?x=7` | `28` |

**Kullanılmayan tarayıcı bağlantıları bozuk istek sayılıyordu.** Aşağıdaki "Hatalar" bölümüne bak.

Ardından örnek yeniden `x * 2` yapıldı. Böylece depoyla gelen `examples/calculator.rs` `16` yanıtını
verir, `let x = 9;` ile ise `18`.

### Yayın öncesi kararlar

**Kurulum, betik dillerindeki kadar kolay olmalı.** Rusterpret, iki ek bileşen içeren belirli bir
nightly toolchain'e ihtiyaç duyar ve bunu kimsenin bilmesi gerekmemeli. `install.sh` bunu tek satırda
yapar: o toolchain'i, makinede hangi Rust varsa onun yanına kurar ve komutu derler. README iç yapıyla
değil, kurulumla ve ilk sayfayla başlar. Geriye dürüstçe söylenen tek bir ön koşul kalır: Rust'ın
kendi kurulum aracı `rustup` ve toolchain için yaklaşık 1 GB. Makinede hiç Rust gerektirmeyen bir
sürümün derleyici kütüphanelerini kendisinin dağıtması gerekirdi. Bu, 0.0.1'in parçası değil.

**Kurulum betiği sürümünü ve toolchain'ini adıyla belirtir.** `install.sh`, "en yenisini" değil,
`rusterpret@0.0.1` sürümünü `nightly-2026-11-14` ile kurar. Crate'in daha yeni bir sürümü daha yeni bir
toolchain gerektirebilir ve bu ikisi asla birbirinden kopmamalıdır. Bir test, her iki değeri
`Cargo.toml` ve `rust-toolchain.toml` ile karşılaştırır.

**Altı dil, bir testle eşgüdümlü tutulur.** Herkese açık belgeler İngilizce yazılır ve
`docs/<language>/` altında Almanca, İspanyolca, Fransızca, Türkçe ve Arapça olarak sürdürülür.
Çeviriler sessizce eskir, bu yüzden bir test her çeviriyi İngilizce aslıyla karşılaştırır: bayt bayt
aynı kod blokları, düzey ve sayı olarak aynı başlıklar, aynı sayıda tablo satırı. Tek bir dilde
yapılan düzenleme, diğerleri onu izleyene kadar testi başarısız kılar. Programın kendi mesajları
0.0.1'de İngilizce kalır, derleyicinin tanılama mesajları da öyle.

**Test etmek ya da katkıda bulunmak isteyen herkes için tek bir İngilizce belge.** İlk günün çalışma
notları (proje notları, test planı, görev listesi, dersler) `CONTRIBUTING.md` oldu. Hatalar ve
onlardan çıkan kurallar bu değişiklik günlüğünde kalır. Hiçbir şey yalnızca yazarın makinesinde
tutulmaz: depo ile çalışma klasörü aynıdır.

**Çift lisans `MIT OR Apache-2.0`.** Bu, Rust'ın kendisinin ve ekosisteminin büyük bölümünün
lisansıdır. Seçimi kullanıcı yapar: MIT kısadır ve neredeyse her şeyle uyumludur, Apache-2.0 ise açık
bir patent izni ekler.

**Örnekte İngilizce adlar.** Örnek klasörü, dosyası ve fonksiyonu ilk gün `beispiele/rechner.rs` ve `doppelt` adını taşıyordu; yayından önce `examples/calculator.rs` ve `double` olarak yeniden adlandırıldı. Bu değişiklik günlüğündeki komutlar ve çıktılar yeni adları gösterir. Cargo, `examples/` içindeki dosyaları ayrı programlar olarak ele alırdı; bu yüzden `autoexamples = false` ayarlandı.

### Mimari kararlar

**Derleyici ön ucu çağrılmaz, bağlanır.** Rusterpret bir `rustc_private` programıdır.
`rustc_driver::compiler_entrypoint` fonksiyonunu kendi `Callbacks` uygulamasıyla çağırır, derleyiciyi
analiz bitene kadar çalıştırır ve sonra durdurur (`Compilation::Stop`). Kod üretimi yok, linker yok,
çıktı dosyası yok. Bir hazırlamanın, derlemenin aldığı saniyeler yerine 2 ila 4 ms tutmasını sağlayan
budur.

**Borrow denetiminden sonraki MIR, optimizasyon olmadan.** Rusterpret, `-Zmir-opt-level=0` ile
`optimized_mir` okur. Bu MIR tip denetiminden ve borrow denetiminden geçmiştir ve hâlâ kaynağın
doğrudan bir yansımasıdır. Böylece yorumlayıcı her işlemi kendisi yapar ve derleyici hiçbir şeyi
katlayarak ortadan kaldırmaz. `-Coverflow-checks=on` sabittir, bu yüzden Rusterpret'ın kendisi nasıl
derlenmiş olursa olsun aritmetik bir debug derlemesinin semantiğine sahiptir.

**Kendine ait küçük bir gösterim.** MIR bir kez `Program`, `Function`, `Block`, `Assign`, `Rvalue`,
`Terminator` ve `Operand` tiplerine çevrilir. Bu gösterimde lifetime yoktur, derleyicinin içine uzanan
bir referans da yoktur. Bu sayede derleyici oturumundan uzun yaşar ve istekler arasında paylaşılır.
Tam olarak 0.0.1'in desteklediklerini bilir: `Use`, denetimli aritmetik, karşılaştırma, tuple'lar,
yerel değişkenlerin ödünç alınması, `Goto`, `Switch`, `Call`, `Assert`, `Return`, `Unreachable`. Bir
çağrı ya aynı dosyadaki bir fonksiyona ya da metin ve biçimlendirme için sabit bir kütüphane
fonksiyonları kümesinden birine gider. Literal metinler ve `format!` şablonları programın tablolarında
tutulur, çalışma zamanında oluşturulan metin ise isteğin makinesinde yaşar.

**Denetimli aritmetik MIR'i birebir izler.** Derleyici `x * 2` ifadesini, sonuç ve taşma bayrağından
oluşan bir çift üreten bir çarpmaya ve bunun ardından gelen, bayrak üzerindeki bir doğrulamaya
dönüştürür. Rusterpret bu biçimi korur: `Value::Checked(i32, bool)`, sonucu ya da bayrağı okuyan
operandlar ve hata mesajı için işlemi ve her iki operandı taşıyan bir `Assert` sonlandırıcısı. Bu
yüzden çalışma zamanı hatası, native Rust'ın panic vereceği yerle aynı yerde ortaya çıkar.

**Yorumlayıcının açıkça tutulan bir çağrı yığını var.** Çağrı başına bir `Frame`: fonksiyon, geçerli
blok, yerel değişkenlerinin taban konumu ve çağıranın sonucu istediği yer. Tüm çerçevelerin tüm yerel
değişkenleri tek bir vektörde durur. Bir çağrı vektörü uzatır, bir dönüş kısaltır. Böylece bir çağrı
yalnızca vektörün büyümesi gerektiğinde bellek ayırır. Yorumlayıcı host yığınında asla özyineleme
yapmaz, bu yüzden kullanıcı kodundaki derin özyineleme sunucunun yığınını taşıramaz.

**Sınırlar temel blok başına sayılır.** Bir adım, bir atama ya da bir sonlandırıcıdır. Sayaç, blok
başına bir kez, bloktaki atama sayısı artı bir kadar artırılır ve bir kez karşılaştırılır. Derinlik
sınırı, yığına bir çerçeve eklendiğinde denetlenir.

**Değişiklik algılama zaman damgalarını değil, içeriği karşılaştırır.** Her istek dosyayı okur ve
metni hazırlanmış metinle karşılaştırır. Zaman damgaları farklı içerikler için aynı, aynı içerikler
için farklı olabilir. Dosya küçüktür ve onu okumak bir istekten çok daha ucuzdur.

**Derleyici tam olarak karşılaştırılan metni alır.** Özel bir `FileLoader`, karşılaştırma için okunan
anlık görüntüyü derleyiciye verir. Aksi hâlde dosya karşılaştırma ile derleme arasında değişebilir ve
önbellek, hatırladığı metinle eşleşmeyen talimatlar tutardı.

**Sayfa başına tam olarak tek kaynak dosya olması varsayılmaz, zorunlu kılınır.** Aynı yükleyici diğer her dosyayı
reddeder. Bu yüzden `mod other;` ve `include!`, `rusterpret 0.0.1 reads exactly one source file`
mesajıyla başarısız olur. Bu olmasaydı ikinci bir dosya, sunucu fark etmeden değişebilirdi.

**Sayfa dosyası başına bir önbellek yuvası var ve başarısızlıklar da önbelleğe alınır.** `Workshop`,
her sayfa dosyasının en yeni hazırlanmış içeriğini tek bir mutex'in arkasında tutar. Derlenmeyen ya da desteklenmeyen bir dosya da bir
program gibi saklanır, böylece bozuk bir dosya her yenilemede yeniden analiz edilmez. Mutex hazırlama
boyunca tutulur, bu yüzden yeni içerik için gelen paralel istekler onu bir kez hazırlar. İstekler
yorumlamayı kilidin dışında yapar.

**Desteklenmeyen Rust çeviri sırasında bulunur.** Rusterpret'ın tanımadığı her MIR deyimi, değeri,
operandı, sonlandırıcısı ve yerel değişken tipi, kaynak konumu içeren bir bulgu üretir. Her bulgunun
bir ağırlığı vardır. Bir bölme, aynı konumda yardımcı denetimler üretir ve bunlar aksi hâlde ayrı,
kafa karıştırıcı bulgular olarak görünürdü. Daha ağır bulgu ("bölme"), aynı konumdaki daha hafif
olanları gizler. Bir makrodan ya da bir desugaring'den çıkan her şey, kullanıcının onu yazdığı yerde,
o makro ya da yapı olarak bir kez bildirilir.

**Öğe türleri de denetlenir.** Struct'lar, enum'lar, trait'ler, impl'ler, modüller, static'ler,
makrolar ve closure'lar, `run` onları hiç kullanmasa bile bildirilir. Böylece sürümün sınırları hemen
görünür.

**Adresin bir değer taşıyıp taşımayacağına giriş noktası karar verir.** `run()` hiçbir şeye ihtiyaç
duymaz, `run(x: i32)` ise `?x=` ister. Verilmiş bir `x` her zaman geçerli bir `i32` olmalıdır ve bu,
dosyaya bakılmadan önce denetlenir. Bu yüzden hatalı biçimli bir `x`, dosya bozukken bile 400
döndürür. Eksik bir `x` değerinin hata olup olmadığı ise ancak dosya hazırlandıktan sonra bilinir.
Parametresiz bir `run()` fonksiyonuna verilen `x` yok sayılır.

**HTTP, `std::net` üzerine elle yazıldı.** Rusterpret, hedefin gerektirdiği gibi HTTP'yi kendisi işler
ve crates.io'dan hiçbir bağımlılığı yoktur. Bağlantı başına bir thread, 5 saniyelik okuma ve yazma
zaman aşımları, en fazla 8 KiB'lık bir istek başlık bölümü, `Connection: close`. Sunucu yanıt
verdikten sonra gönderme tarafını kapatır ve istemcinin hâlâ gönderdiklerini okuyup boşaltır. Böylece
erken verilen bir hata yanıtı (örneğin 431) bağlantı sıfırlaması yüzünden kaybolmaz.

**Durum kodları nedenleri birbirinden ayırır.** Eğik çizgisiz bir klasör adresi için 301, hatalı bir
`x` için 400, sayfası veya dosyası olmayan bir adres için 404, derlenmeyen bir dosya ve çalışma zamanı
hataları için 500, bu sürümün çalıştıramadığı geçerli Rust için 501.

**Her sorumluluk için tek dosya.** Programın tamamı `src/main.rs`, test takımının tamamı
`tests/acceptance.rs` dosyasıdır. Yapıyı tipler sağlar: `Machine`, `Lowering`, `Frontend`, `Workshop`,
`Site`, `MediaType`, `Request`, `Response`, `Server`, `Cli`. Kodda yorum yoktur. Anlamı adlar taşır.

**Benchmark testlerin yanında durur.** Aynı sunucu düzeneğine ihtiyaç duyar. Ayrı bir benchmark
hedefi bu düzeneği yinelemiş olurdu. Benchmark, yok sayılan bir testtir ve yalnızca istendiğinde
çalışır.

### Toolchain

- `rust-toolchain.toml` içinde `nightly-2026-11-14` sürümüne sabitlendi (rustc 1.102.0-nightly,
  commit `5f4effd57`, 2026-11-13), profil `minimal`, bileşenler `rustc-dev`, `llvm-tools`, `rustfmt`,
  `clippy`.
- `rustc-dev`, derleyici crate'lerini sağlar. `llvm-tools` bileşeninin gerekli olduğu test edildi: o
  olmadan derleme, bağlama aşamasında `ld: library 'LLVM' not found` hatasıyla başarısız olur.
- `build.rs`, derleyiciye sysroot'unu sorar ve onun `lib` dizinini rpath olarak ekler. Böylece
  program, cargo olmadan başlatıldığında ve kurulduğunda da, ortam değişkenlerine gerek kalmadan
  `librustc_driver` kütüphanesini bulur.
- Derleyici arayüzleri ezberden değil, tam olarak sabitlenen commit'teki derleyici kaynaklarından
  okundu. Bu önemliydi: bu commit'te sürücünün giriş noktası `compiler_entrypoint` (`run_compiler`
  değil), `Rvalue::Use` ikinci bir alan taşıyor, `TerminatorKind::Goto` döngü ipuçları taşıyor,
  tanılama yayıcısı bir `AutoStream` içine yazan `AnnotateSnippetEmitter` ve `DefKind` içinde
  `InlineConst` yok.
- Derleyiciyi tek bir süreç içinde çok kez çağırmak çalışıyor. Art arda 2,000 hazırlama, sözü
  edilmeye değer bir bellek artışı göstermedi (bkz. `BENCHMARKS.md`).

### Güvenlik

- Sunucu yalnızca `127.0.0.1` adresine bağlanır.
- Tüm yanıtlar, tek bir yerde ayarlanan `X-Content-Type-Options: nosniff`, `Cache-Control: no-store`
  ve `Referrer-Policy: no-referrer` başlıklarını taşır. Sayılar, derleyicinin tanılama mesajları, hata
  mesajları ve geri yansıtılan girdi, `Content-Security-Policy: default-src 'none'; frame-ancestors
  'none'` ile `text/plain` türündedir, bu yüzden tarayıcı onları markup olarak yorumlayamaz. Yalnızca
  bir sayfanın döndürdüğü metin ve `.html` dosyaları, `default-src 'self'; frame-ancestors 'none'` ile
  HTML'dir.
- İstek başlık bölümleri boyut ve süre olarak sınırlıdır. İstek satırları log'a yazılmadan önce
  kontrol karakterlerinden arındırılır.
- Kullanıcı kodu sunucuyu bloke edemez: adım sınırı, derinlik sınırı, host yığınında özyineleme yok.
- Kullanıcı kodu sunucuya başka dosyalar okutamaz: sayfa başına tek dosyalık yükleyici.
- Sunucu yalnızca sunulan klasörün içinde bulunan dosyaları teslim eder; asla `.rs` kaynaklarını, asla
  nokta ile başlayan adları ve asla klasörün dışına giden bir bağlantının hedefini teslim etmez (bkz.
  "Sayfalar ve siteler").
- Derleyicinin içindeki bir çökme yakalanır ve hata olarak yanıtlanır, böylece sunucu çalışmaya devam
  eder. Bu yol uygulandı ama bir testle kapsanmıyor, çünkü derleyiciyi bilerek çökertmenin güvenilir
  bir yolu yok.
- Rusterpret `unsafe` kod içermez.

### Doğrulama

- `tests/acceptance.rs` içinde 23 test var. Bunların 22'si gerçek HTTP üzerinden gerçek sunucuya karşı
  çalışır, biri altı dili ve kurulum betiğini eşgüdümlü tutar.
- Sonuçlar native olarak çalıştırılan Rust ile karşılaştırılır. Örnek ve altı test programı, test
  programının içine derlenir (`#[path]` modülleri) ve aynı metinden Rusterpret tarafından yorumlanır.
  İkisi; -150 ile 150 arası için, `i32::MIN`, `i32::MAX` ve taşma sınırı çevresindeki uç değerler için
  ve seed'li rastgele girdiler için aynı sonucu vermek zorundadır. Native Rust'ın taşma yüzünden panic
  verdiği yerde Rusterpret bir taşma hatasıyla yanıt vermek zorundadır.
- Metin döndüren sayfalar native Rust ile karakter karakter karşılaştırılır: -20 ile 20 arası, uç
  değerler ve seed'li rastgele girdiler için `tests/programs/page.rs`, `format!` ile oluşturulan 20,000
  satırlık bir tablo, `&'static str` döndüren bir sayfa ve bellek sınırı.
- Klasörler: içerik tipleri ve politikalarıyla birlikte sayfaların, HTML dosyalarının ve diğer
  dosyaların adresleri, yönlendirmeler, 24 MiB'lık bir dosya, 404 ile yanıt vermesi gereken 18 adres
  (her yazılışta kaynaklar, gizli dosyalar, klasörün dışına giden bağlantılar, çeşitli biçimlerde
  kodlanmış `..`, NUL, ters eğik çizgi), ayrı ayrı önbelleğe alınan sayfalar, kaldırılıp geri getirilen
  bir sayfa, düzenlenmiş bir HTML dosyası ve tanılama mesajı klasörün diskteki konumunu açığa vurmayan
  bozuk bir sayfa.
- Diğer testler: parametreli ve parametresiz kök adres, canlı düzenleme ve yeniden kullanım, tip
  hatası ve toparlanma, borrow hatası, `x` için 18 geçersiz biçim, tam mesajlarıyla birlikte 22 çeşit
  desteklenmeyen Rust, ikinci kaynak dosyalar, her iki sınır, HTTP uç durumları, yavaş bir istemci,
  sessiz bir istemci, rastgele ve bozuk biçimli istekler, bir düzenlemeden önce ve sonra paralel
  istekler, okunamayan bir dosya, komut satırı.
- Her test önce, test edilen programın `src/main.rs` dosyasından eski olmadığını denetler.
- `cargo fmt --check` ve `cargo clippy --all-targets -- -D warnings` temiz geçiyor.
- `testctl.py`, hangi denetimlerin girdilerin hangi durumu üzerinde çalıştığını kaydeder. Bkz.
  `CONTRIBUTING.md`.

### Yayın

2026-11-28 tarihinde sahibinin onayıyla yayımlandı: `v0.0.1` etiketli https://github.com/LEVOGNE/rusterpret deposu ve crates.io üzerindeki `rusterpret` 0.0.1 crate'i.

Ardından kurulum, yeni bir kullanıcının yaptığı gibi, checkout dışında çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.0.1'i crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 7 saniye, derleme 5.4 saniye sürdü. Kurulan komut yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/site/` klasörünü de sundu: `21 doubled is 42.` içeren başlangıç sayfası ve `/double?x=21` için `42`.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3'ü, ardından rustup'ın varsayılan yaptığı araç zincirini (1.0 GB), sonra `rusterpret` 0.0.1'i kurdu. Toplam 113 saniye, çoğu indirme, derleme 6.1 saniye. O ana dizinde açılan yeni bir zsh `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Geçmişi bu sürümle başlayan deponun yeni bir klonu `cargo test` ile 23 testi geçti.

Makinede hiçbir şey değiştirilmedi.

### Hatalar ve öğrettikleri

- **Testler eski bir programa karşı çalıştı ve cargo hiçbir şey söylemedi.** `cargo package`, crate'i
  `target/package/` altında bir kopyasını derleyerek doğrular. Sabitlenmiş nightly'nin cargo'sunda bu
  derleme, target dizinindeki yerini programın normal derlemesiyle paylaşır. Sonrasında cargo,
  `src/main.rs` yerine dokunulmamış kopyayı izledi ve her düzenlemeden sonra programı `Fresh` olarak
  bildirdi. Bir sonraki test çalıştırması eski programı başlattı ve neredeyse her test eski sürümün
  yanıtlarıyla başarısız oldu. Düzenleme daha küçük olsaydı testler artık var olmayan koda karşı
  geçebilirdi. Durum bilerek yeniden üretildi: `cargo package`, `touch src/main.rs`, sonra
  `cargo build -v` `Fresh` yazdırır. `cargo package --target-dir target/verify` ile ise `Dirty`
  yazdırır ve yeniden derler. Kurallar: paket doğrulaması her zaman kendi target dizinini alır,
  `cargo publish` için de. Ayrıca her test, kaynağından eski bir programı başlatmayı reddeder.
- **Kullanılmayan tarayıcı bağlantıları bozuk istek sayılıyordu.** Tarayıcılar önceden ikinci bir
  bağlantı açar ve çoğu zaman onu hiç kullanmaz. Rusterpret 5 saniye sonra bu bağlantıyı 408 ile
  yanıtlıyor ve her sayfa yüklemesinde bir kez log'una `unreadable request -> 408 Request Timeout`
  yazıyordu. Hiçbir şey göndermeyen bir bağlantıyı kapsayan test yoktu, çünkü `curl` bunu asla yapmaz.
  Sorun ilk tarayıcı oturumunun log'unda bulundu, bir testle yeniden üretildi ve düzeltildi: tek bir
  bayt bile göndermeyen bağlantı sessizce kapatılır. Başlamış ama bitmemiş bir istek yine 408 alır.
  Kural: yalnızca `curl` ne yapıyorsa onu değil, tarayıcılar ne yapıyorsa onu test et.
- **Sessiz bağlantılar için yapılan düzeltme rastgele testin bir beklentisini bozdu ve bunu derin
  çalıştırma buldu.** Rastgele test, yeni bir seed ile 261. turda tamamen boş bir istek üretti.
  Yukarıdaki düzeltmeden beri böyle bir bağlantı yanıt verilmeden kapatılıyor, test ise hâlâ bir yanıt
  bekliyordu. Normal test çalıştırmasının sabit seed'iyle bu istek hiç oluşmaz, bu yüzden onu yalnızca
  yeni seed'lerle yapılan derin çalıştırma bulabilirdi. Beklenti düzeltildi ve çalıştırma aynı seed
  ile tekrarlandı.
- **Tek bir ölçümden sonra bir neden yazıldı.** Bir benchmark çalıştırması, test istemcisi
  düzeltildikten hemen sonra, yeniden kullanılan bir istek için sürenin yarısını gösterdi ve fark
  istemciye bağlandı. Sonraki beş çalıştırma bunu çürüttü. Kural: bir neden ancak yeniden üretildikten
  sonra yazılır ve bir benchmark iddiası birkaç çalıştırma gerektirir. Bkz. `BENCHMARKS.md`
  dosyasının son bölümü.
- **Test istemcisi bağlantıyı önce kendisi kapatıyordu.** İstekten hemen sonra gönderme tarafını
  kapatıyordu. Böylece her bağlantı, bir istemci portunu 30 saniye boyunca `TIME_WAIT` durumunda
  bıraktı. `testctl.py` ile yapılan ilk derin çalıştırma (80,000 istek) 16,384 geçici portun tamamını
  tüketti ve `Can't assign requested address` hatasıyla başarısız oldu. Kusur sunucuda değildi. Kural:
  bir test istemcisi tarayıcı gibi davranır ve önce sunucunun kapatmasına izin verir. Gönderme
  tarafını yalnızca bilerek eksik bırakılan isteklerde kapatır.
- **Rastgele istek testi doğru bir yanıtta başarısız olabilirdi.** Yalnızca 200, 400, 404, 405 ve 431
  kabul ediyordu. Rastgele bir sorgu geçerli, büyük bir sayı olabilir ve o zaman doğru yanıt bir taşma
  hatasıdır (500). Şimdiye kadarki çalıştırmalarda bu olmadı, test artık bunu da kabul ediyor.
- **Elle hesaplanan beklenen değerler yanlıştı.** Scope test programının ilk referans değerleri
  akıldan hesaplandı ve dördünden üçü yanlıştı, Rusterpret ise haklıydı. Kural: testlerdeki beklenen
  değerler native Rust'tan gelir, sabit referans değerleri de native Rust'a karşı doğrulanır.
- **`curl --retry`, HTTP 500 aldığında isteği tekrarlar.** Bir çalışma zamanı hatası bir dökümde altı
  kez göründü. Bu bir sunucu hatasına benziyordu, oysa yeniden deneyen istemciydi. Kural: beklenen
  yanıt bir hataysa `--retry` yok.
- **Bir bulgu satır 1, sütun 1'i gösterdi.** `assert!` içindeki string sabitinin kendine ait
  kullanılabilir bir konumu yoktur. Kural: bulgular, bir sabitte saklanan konumu asla kullanmaz,
  kendilerini çevreleyen deyimin konumunu kullanır.
- **Testler başka bir klasörde derlenmiş programlara karşı çalıştı.** Proje klasörü taşındıktan sonra
  `cargo test`, eski klasörde derlenmiş test programlarını yeniden kullandı. Bunlar eski yolun
  `CARGO_MANIFEST_DIR` ve `CARGO_TARGET_TMPDIR` değerlerini taşıyor; `README.md` dosyasını bulamadılar
  ve geçici dosyaları için eski klasörü yeniden oluşturdular. Kural: bir checkout taşındıktan sonra
  testlerden önce `cargo clean` çalıştır.
- **Derleyici arayüzleri nightly'den nightly'ye değişir.** Birkaç ad, derleyicinin önceki
  sürümlerindekinden farklıydı. Kural: bu arayüzlere karşı kod yazmadan önce sabitlenen commit'in
  kaynaklarını oku ve tam tarihi sabitle.
- **Bitmiş bir özellik hiçbir belgede yoktu.** Sayfalar ve siteler çalışma kopyasında bitmiş ve test edilmişti, ancak ne README ne de changelog bunlardan söz ediyordu; README hâlâ metinlerin desteklenmediğini söylüyordu. Bu ancak yayın hazırlanırken fark edildi. Kural: bir özellik, testleri geçtiğinde değil, changelog ve README onu altı dilde anlattığında bitmiştir.
- **Belgeler daha eski bir yorumlayıcının sayılarını veriyordu.** README ve bilinen sınırlar, metin ve demetler değerleri büyütmeden önce ölçülen 25 ile 28 ms arası adım sınırını ve yerel koddan 65 ile 75 kat arası yavaşlığı hâlâ gösteriyordu. Yeni çalıştırmalar 28 ms ve 75 ile 76 kat gösterdi. Kural: yorumlayıcı değiştiğinde benchmark yayından önce yeniden çalıştırılır ve belgelerdeki her sayı onunla karşılaştırılır.

### Bilinen sınırlar

- Sayfa başına, en fazla bir parametresi (`x: i32`) olan tek bir giriş noktası. Bir sayfa yalnızca
  `run` fonksiyonunun döndürdüğü değerle yanıt verir: kendi durum kodları, başlıkları veya çerezleri
  yok, form da yok, çünkü yalnızca `GET` kabul edilir.
- Arka planda çalışan bir izleyici yok. Bir dosya, bir istek geldiğinde kontrol edilir.
- Her sayfanın yalnızca en yeni içeriği önbelleğe alınır.
- Bağlantı başına bir thread, keep-alive yok, TLS yok. Tek bir makine için bir geliştirme sunucusu.
- Yalnızca Apple Silicon üzerinde macOS 27 ile test edildi.
- Kurulum, `rustc-dev` ve `llvm-tools` içeren belirli nightly toolchain'i gerektirir, yaklaşık 1.0 GB.
- Yorumlayıcı optimize edilmedi. `fib(27)`, optimize edilmiş native Rust'tan 75 ila 76 kat daha yavaş.
- Tüm ölçümler kullanımda olan bir makinede alındı. Sakin bir makinede bir çalıştırma henüz yapılmadı.
