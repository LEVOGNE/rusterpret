# Değişiklik günlüğü

[English](../../CHANGELOG.md) · [Deutsch](../de/CHANGELOG.md) · [Español](../es/CHANGELOG.md) · [Français](../fr/CHANGELOG.md) · **Türkçe** · [العربية](../ar/CHANGELOG.md)

Rusterpret'ın geliştirme hafızası. Her sürümün ne içerdiğini, ayrıca neden böyle inşa edildiğini
kaydeder: gerekçeleriyle kararlar, güvenlik önlemleri, yolda yapılan hatalar ve bunlardan çıkarılan
dersler. En yeni sürüm en üstte. Tarihler `YYYY-MM-DD` biçimindedir.

Ölçümlerin yeri [`BENCHMARKS.md`](BENCHMARKS.md) dosyasıdır.

---

## 0.1.34 (2026-12-23)

0.1.34, 0.1.x için önerilen envanterin son yanlış sonucunu, W9'u, ve yeni bir denetimin bulduğu bir sonucu, W11'i kapatır, ayrıca yalnızca okunmuş kanıtları teste dönüştürür. 0.1.33 ile yanıt veren bir sayfa aynı yanıtı verir.

### Doğruluk: UTF-8 olmayan baytlarla adlandırılmış bir klasör reddedilir (W11)

`rusterpret serve` ve `rusterpret mcp`, geçerli UTF-8 olmayan her argümanı tek söz etmeden atıyordu. Bu yüzden böyle adlandırılmış bir klasör dışarıda kalıyor ve sunucu, arayüzle de arayüz olmadan da, başlatıldığı klasörü sunuyordu: istenenden daha geniş bir sınır. Bu satır 0.0.1'den beri kodda duruyor. Artık böyle bir argüman başlatmayı 2 çıkış koduyla ve geçerli UTF-8 olmadığı iletisiyle sonlandırır. P8 için UTF-8 olmayan yollar denenirken bulundu.

### Doğruluk: arayüzün arkasında derleyicinin kütüphaneye işaret eden bir notu (W9)

Arayüzün arkasında, standart kütüphaneye işaret eden bir tanı notu, örneğin `Some(1).unwrap(2)` için `method defined here`, sunulan klasörde bir `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs` dosyası bulunduğunda alıntılanan satırını kaybediyor ve `option.rs:1013:18` yerine `option.rs:613:0` adını veriyordu. Envanter bunu tersinden okumuştu, kütüphanenin bir satırı olarak alıntılanan sunulan klasörün bir satırı olarak; 0.1.33 ile bir kez çalıştırıldığında sunulan klasörün hiçbir satırı alıntılanmadı, ama derleyici o dosyayı aldı, uymadığını gördü ve alıntıyı bıraktı. Hiçbir değer değişmedi.

Bir sayfanın oturumu artık arayüzün arkasında `/<placeholder>` yolunu `<placeholder>` yoluna eşler. Derleyici, bir crate'in meta verilerinden okuduğu bir kaynağın adını bu kurala göre geri eşler, yani `/<toolchain>/…` ister; buna yalnızca kütüphanenin gerçek dosyası yanıt verir, sayfanın bir modülü, bir `#[path]` ya da bir `include_str!` ise, yerel derlemedeki gibi, göreli yolunu ve yer tutucu gibi adlandırılmış kendi klasörünü korur (0.1.29'un F5 maddesi). Aynısı `<cargo-home>` için de geçerlidir. `--remap-path-prefix` değerini kendisi ayarlayan bir proje eskisi gibi 501 ile reddedilir, `/<toolchain>/…` adını veren bir sayfa da 0.1.33'teki gibi kütüphanenin kaynaklarını okur, başka hiçbir şeyi değil (`research/2026-12-22-0.1.34/w9/`). Arayüz olmadan hiçbir şey değişmez.

### Bilerek değiştirilen davranış

- Arayüzün arkasında, bir sayfanın yer tutuculu mutlak bir yol olan `/<toolchain>/…` ile içine aldığı bir modül hakkındaki bir tanı, dosyasını `/<toolchain>/…` olarak andığı yerde artık `<toolchain>/…` olarak anar; bunu W9'un kuralı yapar ve denetim bunu buldu. Böyle bir yolun okuduğu şey değişmedi.

### Okunmuş ve artık test olan kanıtlar

`CONTRIBUTING.md` içindeki envanterden:

- **P5:** cargo home içinde, testin ağ olmadan yerleştirdiği, crates.io kayıt defterinin düzeninde bir crate: dizin önbelleği, arşiv ve açılmış kaynak. Sayfa yerel derlemedeki gibi yanıt verir ve crate'in içine işaret eden bir not arayüzün arkasında `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/…` adını verir.
- **P10:** yapılandırmanın, lockfile'ın, manifestin ve cargo home içindeki yapılandırmanın yerindeki bir soket 501 ile reddedilir ve soket kaldırılır kaldırılmaz sunucu yeniden yanıt verir; okunamayan bir lockfile adıyla bildirilir, ne eksik bir lockfile sayılır ne de değiştirilir. cargo'nun olduğu gibi bıraktığı bir lockfile'ın korunmasının 0.1.21'den beri bir testi var; envanter bunu gözden kaçırmıştı.
- **P12:** üyeler için bir desenin önündeki, sunulan klasörün dışına giden bir bağlantı olan klasör, adları listelenmeden önce reddedilir; bu denetim olmadan bağlantının arkasındaki bir değişiklik projeyi yeniden hazırlar.
- **P20:** `std::env::set_var` çağıran bir sayfa 501 ile reddedilir ve sunucu kendi ortamını korur.
- **P27:** arayüzün arkasındaki bir crate, standart giriş üzerinden `rusterpret mcp` aracılığıyla yer tutucusuyla yanıt verir ve playground'un bir oturumu bir `Cargo.toml` dosyasını reddeder.
- **P2:** cargo denetlemek için beklerken `[env]` altına yazılan bir Rusterpret adı, cargo'nun başlattığı hiçbir sürece ulaşmaz. 501'in arkasındaki ikinci katman, onsuz kırmızıya dönen bir testi olmadan önlem olarak kalır, çünkü 501 ve projenin kopyası onun önünde durur.
- **P7, kısmen:** sunulan klasörün içindeki bir cargo home, projenin bir klasörü olarak reddedilir.
- **P17:** README'deki "Gerçekte neler çalıştırıldı" tablosunun komutları bu kod üzerinde çalıştı (`research/2026-12-22-0.1.34/readme-table/`): 63 satırdan 45'i tablonun söylediğini verdi, 16'sı sürüm yayımına, macOS'a, bir tarayıcıya ve `full` komutuna ait satırlardır, ikisi de önceki bir sürümün sayısını içeriyordu: en az 0.1.32'den beri her sürümün `975` yanıtını verdiği yerde `"kept":973`; ilk crate'in hazırlanma süresi artık ölçülen süredir. 0.1.33'e kadar tablonun üstündeki cümle her yeni sürümü anıyordu, oysa değişiklik günlüğü bu komutların son çalıştırılışını 0.1.22 için kaydeder.

Okunan ve çalıştırılmayanlar, gerekçesi envanterde: takılıp kalan bir `cargo config get` (P15), sunulan klasörün içinde bir toolchain (P7), derleyici çalışırken değiştirilen bir dosya, bir crate'in klasöründeki sabit bağlantılar ve Linux'ta bir bağlantının arkasındaki bir toolchain (P8).

### 0.1.34'te henüz desteklenmeyenler

- 0.1.33'ün listeledikleri.

### Testler

- Paket, 0.1.33'ün 433 testine karşılık 443 test içerir: 435'i `quick` içinde çalışır, sekizi orada eskisi gibi yok sayılır. Yeni, on test: kütüphaneye ve sunulan klasörün dosya gibi adlandırılmış bir klasörünün yanındaki bir crate'e işaret eden not (W9); UTF-8 olmayan baytlarla adlandırılmış bir klasör (W11), bu test yine de başlayan bir sunucuyu 30 saniye sonra sonlandırır; ve P2, P5, P7, P10 (iki), P12, P20 ve P27 için birer test.
- Mutasyonlar, her biri derlenip kendi testine karşı çalıştırıldı: oturumun eşlemesinin çıkarılması (W9), argümanların eski okunuşu (W11), bir desenin önündeki klasör denetiminin çıkarılması (P12) ve cargo'nun olduğu gibi bıraktığı bir lockfile'ın korunmasının çıkarılması (P10, 0.1.21'in testinde kırmızı) bir testi kırmızıya çevirir. Ayrılmış adların arkasındaki ikinci katman (0.1.27'nin O5 maddesi), P2'nin dediği gibi yeşil kalır.

### Ölçülenler

Linux makinesinde, `measure.py` betiğinin `benchmarks` ve `crates` aşamaları crates.io'dan kurulduğu haliyle 0.1.33'e karşı, 2026-12-22'de 23:02'den 23:19'a kadar, `5571a8c` derlemesi üzerinde çalıştı (`BENCHMARKS.md`, `research/2026-12-22-0.1.34/`); sakin bir makine için 9 beklemenin tümü eşiğine ulaştı.

- **Her isteğin medyanı 0.1.33 ile olduğu gibidir,** yeniden kullanılan bir sürümdeki istek daha düşüktür: 0.147 ila 0.167 ms, 0.167 ila 0.184 ms'nin yanında. Bir p95 dışarıda kalır, 59 satırlık bir düzenlemeden sonraki istek: aynı medyanla 10.676 ila 11.305 ms, 8.862 ila 10.640 ms'nin yanında.
- **On bir örnek programdan ikisi yüzde birkaç daha uzun sürdü,** `collections.rs` ve `integers.rs`. Aynı şekilde derlenmiş ve sırayla karşılaştırılmış altı program, bunun derlemeyi izlediğini gösterir: yalnızca 0.1.34 numarasını taşıyan 0.1.33 kodu 0.1.34'ün durduğu yerde durur, arayüzün arkasındaki değişikliği olmayan 0.1.34 ise etiketinden derlenmiş 0.1.33'ün başladığı yerde durur. Bu, envanterin M5 maddesidir.

### 0.1.34'ün doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `7a8e228` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 8'i yok sayılan 435 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797979501 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. Testlerin kaydında hiçbir zamanlama kurulmamıştır. Program `5571a8c` programıdır: ondan sonraki commit'ler belgeleri ve kayıtları değiştirir. README komutları, programı ondan yalnızca numarasıyla ayrılan `b995b12` üzerinde çalıştı; derleme, çalışma kopyasından ve paketlenmiş crate'ten kurulum, boş bir önbellek klasörüyle ilk başlatma (14.9 s, 101 MB) ve stable toolchain ile başarısız kurulum ise `9980ad0` üzerinde çalıştı (`research/2026-12-22-0.1.34/readme-table/cargo.txt`); kurulan program, çalışma kopyasındaki derleme gibi 2,717,992 bayttır.

Ekipten kodu yazmamış bir ajan, programı `5571a8c` programı olan `531ff53` adayını 0.1.33'ün yanında denetledi (`review-0.1.34` dalı, `research/2026-12-23-0.1.34-review/`). W9 ve W11'de hiçbir şey bulmadı ve belgelerin testi etiketin commit'inde yeşil olur olmaz yayımlanmasını söyledi. W9 için: 54 sayfa arayüz olmadan, yanıtlarda ve sunucunun çıktısında, 0.1.33 ile olduğu gibi yanıt verdi; arayüzün arkasında biri farklıydı, yukarıda anılan tanı. Bir sayfanın `/<toolchain>/…` ile okuduğu şey 0.1.33'ün okuduğudur, mutlak yol olarak diğer yer tutucular ikisinde de reddedilir ve doğru bir ad yanlış bir ad gibi yanıtlanır. Sayfanın `<toolchain>` adlı bir klasörü iki sürümde de `file!()` içinde, bir panic'te ve bir tanıda aynı şeyi söyler, ve bir crate ile yerel bir kütüphanesi olan bir projenin 109 sayfası arayüzün arkasında 0.1.33 ile olduğu gibi yanıt verdi. W11 için: `serve` sonrasında, port olarak, tek başına, `mcp` sonrasında ve bir analiz süreci için UTF-8 olmayan bir argüman 2 çıkış koduyla sona erer; 0.1.33 ise başlatılan klasörü sunuyor ve `mcp` başlatıyordu. Böyle adlandırılmış bir önbellek klasörü iki sürümde de 503 yanıtı verir, çünkü cargo onu reddeder; onunla başlatılan bir analiz süreci, argüman olmadan çalıştığı yerde, artık iletiyle sona erer. Böyle bir sunucuya art arda on istek (`research/2026-12-22-0.1.34/w11/ten.txt`) 0.1.33 ile ve 0.1.34 ile, arayüzle ve arayüzsüz, her biri 15 ila 35 ms içinde 503 ile yanıtlandı; sunucunun çıktısı analiz sürecinin iletisini başlangıçtan bir kez ve eskisi gibi istek başına kütüphaneyi hazırlamak için bir deneme içerir, ve sunucu çalışmaya devam etti. Böyle adlandırılmış bir klasörün içinde, onu anmadan başlatılan bir sunucu iki sürümde de onu sunar. Eşlemeyi çıkaran mutasyonlar ve argümanların iki eski okunuşunun mutasyonları kırmızıydı; eşlemenin arayüz olmadan da uygulanması yeşil kaldı, yalnızca `/<toolchain>` ile başlayan bir yolu değiştirirdi. Onun `531ff53` üzerindeki takımında 434 geçen, 8 yok sayılan ve 1 başarısız test vardı, çevirileri bekleyen belgelerin testi. Onun tarafından çalıştırılmayanlar: aynı anda eşleşen iki eşleme kuralı, kendi `--remap-path-prefix` değeri olan bir proje (geliştiricinin çalıştırması 501 verdi) ve `<outside>` olarak gösterilen crate'ler; kanıtların yeni testleri onun takımında çalıştı ve tek tek saldırıya uğratılmadı; belgelerden yalnızca `"kept":975` değerini doğruladı. Onun denetiminden sonra Mac için iki test değişti, `f512660`, program değişmedi.

Apple Silicon'lu bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı iki kez çalıştırdı (`research/2026-12-22-0.1.34/mac-5571a8c7/`, `mac-f5126605/`). `5571a8c` üzerinde: arayüzün arkasında `Some(1).unwrap(2)` tanısı, sunulan klasörde `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs` konumunda 4,000 satırlık bir dosya varken de yokken de aynı 861 bayttı, `option.rs:1013:18` konumunda `method defined here` ve alıntılanan satırıyla; sayfanın `<toolchain>` adlı bir klasörünün altındaki bir modül, native program gibi `34` yanıtını verdi; ve `FF` baytını içeren bir argüman, arayüzlü ve arayüzsüz, hiçbir şey bağlanmadan önce başlatmayı 2 çıkış kodu ve iletiyle sonlandırdı. İki test o makineye uymadı: APFS böyle adlandırılmış bir klasör oluşturmayı reddeder (`EILSEQ`), W11'in testi bunu deniyordu, ve `set_var` testi bir tür taşımıyordu; ikisi de `f512660` içinde değiştirildi, program değişmedi. `f512660` üzerinde: W11'in testi klasörü oluşturmadan geçti, `set_var` testi türü nedeniyle dışarıda bırakıldı, ve 443 testin 303'ü tam olarak, 10'u kısmen geçti, 100'ü türleri nedeniyle dışarıda bırakıldı, 29'u orada yok sayılır ve 1'i başarısız oldu, yukarıdaki iki paragrafı ve bunu bekleyen belgelerin testi. İkinci bir başarısızlık denetleyicinin kendi başlatıcısının bir anahtarından geldi ve o olmadan geçti. 823 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı. On yeni testten beşi orada o takımda tam olarak geçti; sunulan klasörün dışına giden bağlantının, cargo beklerken yazılan `[env]` değerinin, `set_var` testinin ve soketin testleri türleri nedeniyle dışarıda bırakıldı, okunamayan lockfile'ın testi de öyle; o test `5571a8c` üzerinde, türü onun için açılarak, tek başına geçmişti.

### 0.1.34'ün yayını

2026-12-23'te yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.34` etiketiyle `3bf24a8` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.34 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu, `git status --short` komutunun listelediği de commit'ten önce okundu. Bu okuma ilk bir commit'i durdurdu: o commit, 0.1.34'ün dalı ondan ayrıldıktan sonra `main`'e ulaşan, yayımlanmış 0.1.33'ün bir Mac'teki ikinci denetimini silecekti; `main` dala birleştirildi ve `testctl.py quick`, ağacı etiketinkiyle aynı olan birleştirilmiş `3530046` durumunda 435 test ve 8 yok sayılanla geçti. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-22-0.1.34/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.34'ü crates.io'dan boş bir dizine (`--root`) 16.0 saniyede kurdu, derleme 15.2 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.2 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.33'ü içeren bir dizin için çalıştırıldığında onu 17.0 saniyede 0.1.34 ile değiştirdi. Öncesinde 0.1.33 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.34'ün standart kütüphanesini hazırladı ve adresini 15.0 saniye sonra yazdırdı, 0.1.34 de `42` sundu. 0.1.33'ün klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.34'ü 70.5 saniyede kurdu, derleme 20.4 saniye; aynı adım 0.1.33 için 35.5 saniye sürmüştü; makine bu çalıştırmadan önce yük altındaydı, sakin bir makinedeki ikinci bir çalıştırma ise 36.7 saniye sürdü, derleme 16.9 saniye (`bare-quiet.txt`). O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 15.7 saniye, ikinci çalıştırmada 14.7 saniye sürdü; komut ikisinde de `42` ve bir değişiklikten sonra `48` sundu.
- Deponun yeni bir klonu, `v0.1.34` etiketiyle `3bf24a8` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 435 geçen ve 8 yok sayılan testle 214.5 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: arayüzün arkasında `Some(1).unwrap(2)` tanısı, sunulan klasörde `<toolchain>/lib/rustlib/src/rust/library/core/src/option.rs` konumunda 4,000 satırlık bir dosya yokken de varken de aynı 791 bayttı, `option.rs:1013:18` konumundaki not ve alıntılanan satırıyla; ve argüman olarak verilen, `FF` baytıyla adlandırılmış bir klasör, arayüzlü ve arayüzsüz, başlatmayı 2 çıkış kodu, ileti ve standart çıktıda hiçbir şey olmadan sonlandırdı.
- Kurulan programlar tek satırlık kurucudan sonra 2,718,136 bayt, boş ev dizinli iki çalıştırmada 2,722,136 ve 2,722,272 bayt, checkout'taki derleme 2,717,992 bayt (`research/2026-12-22-0.1.34/readme-table/cargo.txt`); bir neden ileri sürülmüyor.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple Silicon'lu bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile yeni bir cargo home'a kurulan ve paketi `3bf24a8` etiketi olan yayımlanmış 0.1.34'ü denetledi (`research/2026-12-22-0.1.34/mac-published/`). Bir sayfa ve değişikliği aynı süreçte `34` ve `35` yanıtını verdi. Arayüzün arkasında `Some(1).unwrap(2)` tanısı, sunulan klasörde kütüphanenin `option.rs` dosyası gibi adlandırılmış bir dosya varken de yokken de aynı 861 bayttı, `option.rs:1013:18` konumundaki not ve alıntılanan satırıyla; UTF-8 olmayan bir argüman da, arayüzlü ve arayüzsüz, başlatmayı 2 çıkış kodu ve iletiyle sonlandırdı ve hiçbir şey bağlamadı. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 443 testinden 304'ü tamamen geçti, 10'u bir bölümü dışarıda bırakılarak, 100'ü türleri nedeniyle dışarıda bırakıldı, 29'u yok sayıldı ve hiçbiri başarısız olmadı; 824 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.34'teki hatalar ve öğrettikleri

- **Numarayla birlikte kayan bir cümle.** README'deki "Gerçekte neler çalıştırıldı" tablosunun üstündeki cümle, her yeni sürümü komutlarının üzerinde çalıştığı kod olarak anıyordu, oysa komutlar en son 0.1.22 için çalışmıştı; 0.1.33'ün doğrulanması bunu kendisi söylüyordu, cümle ise tersini. Tablonun iki sayısı eskimişti. Bir çalıştırmayı bildiren bir cümle artık üzerinde çalıştığı commit'i ve çıktısının nerede durduğunu anar.
- **Testsiz sayılan bir koruma.** Envanter, cargo'nun olduğu gibi bıraktığı bir lockfile'ın korunmasını testsiz olarak listeliyordu; 0.1.19'un mutasyonu 0.1.21'in bir testinde kırmızıdır. Envanterin bir satırı için test yazılmadan önce mutasyon bugünün paketine karşı çalışır.
- **Bir çalıştırma istendiği yerde yeniden oku.** Geliştirici koordinatöre, hiçbir analiz sürecinin UTF-8 olmayan bir argüman almadığını, sunucunun çıktısını kesen bir çalıştırmaya dayanarak söyledi; denetimin çalıştırması, böyle adlandırılmış bir önbellek klasörüyle, alan birini gösterdi. Yanıt aynıydı, ifade değildi. Hiç olmayan bir şey hakkındaki bir ifade bir çalıştırmanın tüm çıktısından yapılır ya da neye bakılmadığını söyler.
- **Reddedilmek yerine atılan bir argüman.** Argümanlar üzerindeki `filter_map`, UTF-8 olmayan bir adı hiçliğe dönüştürüyordu ve varsayılan klasör onun yerini alıyordu. Okunamayan girdi reddedilir, asla atlanmaz.

## 0.1.33 (2026-12-22)

0.1.33, 0.1.3'ten beri bilinen sınırlarda duran, native programdan sessiz bir farkı kapatır: Bir projenin sayfası, `cargo run` komutunun hedefi adlandırdığı yerde crate'ini `rusterpret_source` diye adlandırıyordu. Hiçbir paketin hedefi olmayan bir sayfa 0.1.32 ile olduğu gibi yanıt verir.

### Doğruluk: paketinin bir hedefi olan bir sayfa, cargo'nun ona verdiği adı taşır

`std::any::type_name`, `module_path!` ve onlardan yapılan her metin, bir panic'in metni de, bir sayfanın crate'ini `rusterpret_source` diye adlandırıyordu. Artık paketinin bir hedefinin dosyası olan bir sayfa, cargo'nun o hedefe verdiği adla derlenir; `-` yerine `_` yazılır:

- **`cargo metadata` komutunun adlandırdığı bir hedef,** kütüphane, bir `path` içeren bir `[[bin]]` ve yerel bir kütüphanenin ya da workspace'in bir üyesinin hedefleri: o hedefin adı.
- **Cargo'nun sunulan klasörün paketinde kendiliğinden bulduğu bir hedef:** `src/main.rs` paketin adını, `src/bin/x.rs` ve `src/bin/x/main.rs` ise `x` adını taşır. Rusterpret burada cargo'nun kuralını kendisi izler, çünkü projenin cargo'nun gördüğü kopyası onun bulabileceği hiçbir kaynak dosya içermez; test her türü `cargo run --bin` ile karşılaştırır. Manifest `autobins` adlandırdığında böyle bir ad verilmez.
- **Bir dosyayı paylaşan iki hedef** (Mac'te bulundu): Native olarak her çalıştırma istenen hedefin adını taşır ve bir sayfa dosyasıyla istenir. Hedeflerden biri kütüphaneyse sayfa kütüphanenin adını taşır, çünkü Rusterpret bir sayfayı kütüphane olarak derler; değilse manifestin ilk adlandırdığı hedefin adını taşır. `cargo metadata` onları ada göre sıralı listeler ve ilk aday buna uyuyordu.
- **Diğer her sayfa,** tek bir dosya, `Cargo.toml` içermeyen bir klasör ve hedef olmayan bir dosya, eskisi gibi `rusterpret_source` olur.

Rusterpret her sayfayı bir kütüphane olarak ve kendine ait bir crate'in kökü olarak derler, dosyanın native olarak bir program ya da bir modül olduğu yerde de.

### Bilerek değiştirilen davranış

- `src/bin` altında adı bir crate adı olmayan bir dosya, örneğin `a.b.rs`, `a b.rs` ya da `a=b.rs`, 200 ile yanıtlanıyordu ve artık derleyicinin tanısıyla, `invalid character '.' in crate name`, 500 ile yanıtlanır; tıpkı `cargo run` komutunun o hedef için başarısız olması gibi. Derleyicinin kabul ettiği bir ad, `1x`, `ä`, `std`, `self` ve `r#fn` olarak gösterilen `fn` de, native olarak olduğu gibi yanıt verir.

### Bedeli ve açık kalanlar

- **Kendine ait bir adı olan bir sayfanın bir başlatmadaki ilk isteği** bir kez 2 ila 4 ms daha uzun sürer: Bir sayfanın örneklediği kütüphanenin generic işlevleri, crate'in adını içeren bir anahtar altında tutulur ve tohum `rusterpret_source` altında oluşturulur; bu yüzden ölçülen sayfa için kütüphanenin 61 yerine 104 işlevi çevrildi. Bir değişiklikten sonraki istek eskisi kadar hızlıdır. Her ad için bir tohum oluşturulmadı.
- **Native olarak kütüphanenin bir modülü olan bir sayfa,** örneğin `mod foo;` arkasındaki `src/foo.rs`, native programın `my_pack::foo` dediği yerde hâlâ `rusterpret_source` olur; cargo'nun kendiliğinden bulduğu `examples`, `tests` ve `benches` altındaki ve `src/bin` altındaki daha derin klasörlerdeki dosyalar da öyle.
- Envanterin `CONTRIBUTING.md` içinde listeledikleri.

### 0.1.33'te henüz desteklenmeyenler

- 0.1.32'nin listeledikleri.

### Testler

- Paket, 0.1.32'nin 432 testine karşılık 433 test içerir: 425'i `quick` içinde çalışır, sekizi orada eskisi gibi yok sayılır. Yeni, bir test: `src/lib.rs`, `src/main.rs`, `src/bin/x-y.rs`, `src/bin/deep/main.rs` ve kendine ait bir yolu olan `named-bin` adlı bir `[[bin]]` içeren bir `my-pack` paketi; bir türün ve onun bir `Option`'ının `type_name` değeri, `module_path!` ve metninde adı taşıyan bir panic, her biri `cargo run --bin` yanında, arayüzle ve arayüz olmadan, tek bir sunucuda tüm sayfalar üzerinde sırayla iki tur, böylece farklı adlardaki sayfalar analiz süreçlerini paylaşır; hedef olmayan bir dosya ve tek bir dosya `rusterpret_source` olarak kalır; manifestte `autobins` varken hiçbir ad verilmez; bir kütüphane ve bir program içeren bir workspace üyesi; ve `src/bin` altında dokuz dosya adı, derleyicinin kabul ettiği altısı ve reddettiği üçü, her biri `cargo run` nasıl yanıt veriyorsa öyle; burada ad cargo'ya `--bin=<name>` olarak verilir, böylece başında `-` olan bir ad da istenebilir; ve bir dosyayı paylaşan iki program, manifestin iki sırasında da ve aynı dosya üzerinde bir kütüphaneyle.
- Mutasyon: derleyiciye verilmeyen ad testi kırmızıya çevirir.

### Ölçülenler

Linux makinesinde, `measure.py` betiğinin `benchmarks` ve `crates` aşamaları crates.io'dan kurulduğu haliyle 0.1.32'ye karşı, 2026-12-22'de 20:36'dan 20:53'e kadar, yayımlanan program üzerinde çalıştı (`BENCHMARKS.md`, `research/2026-12-22-0.1.33/`); sakin bir makine için 9 beklemenin tümü eşiğine ulaştı.

- **Her istek 0.1.32 ile olduğu kadar hızlıdır:** her satır örtüşür, aralarında 7 satırlık bir düzenlemeden sonraki istek de, medyanda 6.160 ila 6.319 ms, 6.194 ila 6.257 ms'nin yanında.
- **Kendine ait bir adı olan bir projenin sayfası,** kurulduğu haliyle ve etiketinden derlendiği haliyle 0.1.32 ile sırayla ölçüldü: bir düzenlemeden sonraki istek örtüşür ve bir başlatmadan sonraki ilk istek bir kez 2 ila 4 ms daha uzun sürer.

### 0.1.33'ün doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `4b847cf0` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 8'i yok sayılan 425 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797970151 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. README komutları bu sürüm için yeniden çalıştırılmadı.

Ekipten kodu yazmamış bir ajan adayı ve iki deltayı denetledi (`review-0.1.33` dalı). `14ccb56` üzerinde hiçbir şey bulmadı: her hedef türü `cargo run` gibi yanıt verdi, bir workspace'in üyeleri paketlerinin adlarını taşıyordu, tek bir sunucuda farklı adlı 24 sayfa birbirine karışmadı, `Cargo.toml` olmayan bir sayfa 0.1.32 ile olduğu gibi yanıt verdi ve 18 alışılmadık dosya adı native gibi yanıt verdi; altı mutasyon kırmızıydı. Tek bir dosya üzerindeki iki hedefin kuralı olan `76b38d8` üzerinde F9'u buldu: sıra, manifestteki herhangi bir `name = "…"` satırından okunuyordu, böylece paketin ya da bir örneğin adı karar veriyordu; hata `8c51c10` içinde kapatıldı, orada 14 varyant kurala uyar, manifestlerin 12 reddi `14ccb56` üzerindeki gibi yanıt verir ve sırayı `cargo metadata` çıktısından alan mutasyon kırmızıdır. `8c51c10` üzerinde yayımlanmasını söyledi. Takımında 424 geçen, 8 yok sayılan ve 1 başarısız test vardı, çevirileri bekleyen belgelerin testi. Okunan ama onun tarafından çalıştırılmayanlar: bir kayıt deposundan `src/main.rs` içeren bir crate; bir analiz sürecinin değiştirilmesi ve kendine ait adlı sayfalarla yeniden derlenen bir crate; tiplerin `type_name` ötesindeki debug çıktısı. Koordinatör, aynı adlı bir `[[example]]` ve bir `[[bin]]` dosyası üzerindeki bir sayfanın o adı taşıdığına karar verdi: bir hedef, her hedef türü demektir. Başında `-` olan bir ad, `cargo run` komutuna ayrı bir argüman olarak istenemez; testteki native değer `cargo run --bin=-lead` komutundan gelir.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı ve deltaları çalıştırdı (`research/2026-12-22-0.1.33/mac-c8d50295/`, `mac-f1-14ccb560/`, `mac-f2-76b38d8f/`, `mac-f9-8c51c100/`). `c8d5029` üzerinde her hedef türü arayüzlü ve arayüzsüz `cargo run` gibi yanıt verdi ve hiçbir test başarısız olmadı; kökten sunulan bir workspace üyesinin sayfasının hâlâ `rusterpret_source` olduğunu (geliştirici aynısını bulmuş ve `14ccb56` içinde kapatmıştı) ve tek bir dosya üzerindeki iki programın `cargo metadata` komutunun ilk listelediği adı aldığını buldu. `14ccb56` üzerinde üyenin sayfası, arayüzlü ve arayüzsüz, `my_pack::Kept`, modül yolu ve panic'iyle, üyede `cargo run` gibi yanıt verdi. `76b38d8` üzerinde tek bir dosya üzerindeki iki program, manifestin iki sırasında `second` ve `first`, aynı dosyada bir kütüphane varken kütüphanenin adıyla yanıt verdi, iki yoldan da; 433 testin 303'ü tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 90'ı türleri nedeniyle dışarıda bırakıldı, 29'u orada yok sayılır ve 1'i başarısız oldu, belgelerin testi. `8c51c10` üzerinde tek bir dosya üzerindeki iki hedefin beş durumunun hepsi, ikinci program gibi adlandırılmış bir paket ve bir örnekle de, kuralın dediği gibi yanıt verdi ve takım aynı sayıları verdi.

### 0.1.33'ün yayını

2026-12-22'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.33` etiketiyle `1fd1771` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.33 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu, `git status --short` komutunun listelediği de commit'ten önce okundu. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-22-0.1.33/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.33'ü crates.io'dan boş bir dizine (`--root`) 16.0 saniyede kurdu, derleme 15.3 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.8 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.32'yi içeren bir dizin için çalıştırıldığında onu 15.0 saniyede 0.1.33 ile değiştirdi. Öncesinde 0.1.32 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.33'ün standart kütüphanesini hazırladı ve adresini 14.6 saniye sonra yazdırdı, 0.1.33 de `42` sundu. 0.1.32'nin klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.33'ü 35.5 saniyede kurdu, derleme 15.2 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 16.4 saniye sürdü; komut `42` ve bir değişiklikten sonra `48` sundu.
- Deponun yeni bir klonu, `v0.1.33` etiketiyle `1fd1771` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 425 geçen ve 8 yok sayılan testle 205.6 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: bir kütüphane, `src/main.rs`, `src/bin/x.rs` ve kendi yolu olan `named-bin` adlı bir `[[bin]]` içeren `my-pack` paketinde her sayfa türünü ve modülünü `my_pack`, `my_pack`, `x` ve `named_bin` diye adlandırdı, `cargo run` komutunun üç program için adlandırdığı gibi; yanlarındaki tek bir dosya `rusterpret_source` adını korudu.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile yeni bir cargo home'a kurulan ve paketi `1fd1771` etiketi olan yayımlanmış 0.1.33'ü denetledi (`research/2026-12-22-0.1.33/mac-published/`). Bir `tag-check` paketinde `src/lib.rs` ve `src/main.rs` sayfaları `module_path!()` için `tag_check`, `src/bin/x.rs` ise `x` yanıtını verdi, her biri hedefi adlandırılmış `cargo run` gibi; sayfanın bir değişikliğinden sonra aynı sunucu `tag_check:edited` yanıtını verdi. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 433 testinden 304'ü tamamen geçti, 10'u bir bölümü dışarıda bırakılarak, 90'ı türleri nedeniyle dışarıda bırakıldı, 29'u yok sayıldı ve hiçbiri başarısız olmadı; 816 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.
- Yayımlandıktan sonra eklendi, Apple Silicon'lu bir Mac'te (macOS 27.3) ikinci bir denetim: crates.io'dan `--locked` ile kurulan ve paketi `1fd1771` etiketi olan yayımlanmış 0.1.33 (`research/2026-12-22-0.1.33/mac-published-names/`). Arayüzle ve arayüz olmadan, adında kısa çizgi bulunan bir paketin ana programı, bir workspace'in bir üyesi, bir dosya üzerindeki iki ikili hedeften ilki ve dosyasını bir ikili hedefin paylaştığı bir kütüphane `std::any::type_name` ve `module_path!` içinde `hyphen_pack`, `workspace_member`, `z_first` ve `named_lib` yanıtını verdi, her biri hedefi adlandırılmış `cargo run` gibi; tek bir dosya ise `rusterpret_source` yanıtını verdi. Her iki kipte de bir sayfanın değişikliğini aynı süreç sundu. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 433 testinden 299'u tamamen geçti, 10'u bir bölümü dışarıda bırakılarak, 95'i türleri nedeniyle dışarıda bırakıldı, 29'u yok sayıldı ve hiçbiri başarısız olmadı; 809 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.33'teki hatalar ve öğrettikleri

- **Her addan okunan bir sıra.** Bir dosya üzerindeki iki hedef için kuralın ilk biçimi, manifestte kütüphanenin adı olmayan ilk `name = "…"` girdisinin yerini alıyordu; böylece bir programın adının kastedildiği yerde paketin ya da bir örneğin adı karar veriyordu. İnceleme bunu programlarından biri gibi adlandırılmış bir paketle buldu. Yer artık hedefin türüne ait girdinin yeridir. Kural: Bir manifestten okunan bir değer kendi tablosunun altında okunur.
- **Taraf değiştiren bir fark.** Maliyet ölçümünün ilk iki çalıştırması her programa kendine ait bir site klasörü verdi: Bir değişiklikten sonraki istek 0.1.33 ile birincide 1.5 ms daha düşük, ikincide 1.2 ms daha yüksek çıktı. Programı değil, klasörü izliyordu. Geçerli olan çalıştırma, klasörleri programlar arasında döndürür. Kural: Sırayla yapılan bir karşılaştırmada bir kola programdan başka hiçbir şey ait değildir, klasörü de.

## 0.1.32 (2026-12-22)

0.1.32, envanterin kapatılabilen iki takılmasını kapatır: standart kütüphaneyi hazırlayan başka bir süreci sınırsız ve tek söz etmeden bekleyen bir başlatma ve başarısız olan bir hazırlığı her biri kendi başına, birbiri ardına yeniden deneyen istekler. Standart kütüphanesi hazırlanmış bir sunucu 0.1.31 ile olduğu gibi yanıt verir.

### Bir başlatma artık başka bir süreci sınırsız beklemez

Aynı önbellek klasörü üzerinde başlayan iki sunucu standart kütüphaneyi bir kez hazırlar: ikincisi klasörün kilidini tutulmuş bulur ve bekler. 0.1.31'e kadar kilit tutulduğu sürece bekliyor ve hiçbir şey yazmıyordu, bu yüzden bir süreçte asılı kalan bir cargo sonraki her başlatmayı alıkoyuyordu (envanterin H2 maddesi, 2026-12-04 tarihinde kodda okundu ve hiç çalıştırılmadı). Artık kilit denenir, sunucunun çıktısı bir kez `waiting for another process that prepares the standard library ...` der ve bekleme `--cargo-limit` sınırında, varsayılan olarak 600 saniyede, `another process has held its preparation for longer than the limit` nedeniyle sona erer. Sunucu, 0.1.19'dan beri olduğu gibi, yine de başlar ve sonraki istek yeniden dener.

### Standart kütüphane olmadan bir başlatmadan sonra istekler tek bir hazırlığı paylaşır

Hazırlığı başarısız olduğu için standart kütüphane olmadan başlamış bir sunucu onu bir istekte hazırlar. 0.1.31'e kadar her istek bunu kendisi deniyordu: cargo asılı kalırken istekler birbiri ardına, her biri `--cargo-limit` sınırına kadar bekliyordu, bu yüzden dört isteğin dördüncüsü dört sınır bekliyordu (H3, 0.1.19'un açık bıraktığı). Artık ilk istek arka planda tek bir deneme başlatır ve her istek onu paylaşır: bir istek en çok `--analysis-limit` kadar, varsayılan olarak 30 saniye bekler ve sonra, deneme sürerken, 503 ve `the standard library is still being prepared` ile yanıtlanır; deneme başarısız olduğunda onu paylaşan bütün istekler onun nedenini alır ve sonraki istek sonraki denemeyi başlatır. Sunucu standart kütüphane için hiçbir zaman birden fazla cargo çalıştırmaz ve o cargo sunucuyla birlikte biter. İlk deneme, başlatmada, eskisi gibi adres yazdırılmadan önce çalışır.

### İşletmeci için

- Standart kütüphanenin klasörü ya da kilidi oluşturulamadığında sunucunun çıktısı, yalnızca `Permission denied` dediği yerde, klasörü adlandırır (Mac'te 0.1.31 ile bulundu). Arayüzün arkasında yanıt yine yalnızca nedeni taşır.

### Bedeli ve açık kalanlar

- **Başka bir süreç standart kütüphaneyi hazırlarken başlayan, kısa bir `--cargo-limit` değerine sahip bir sunucu,** ötekinin bitmesini beklediği yerde, o sınırdan sonra 503 yanıtı verir ve sonraki istek öteki sürecin hazırladığı kütüphaneyi bulur. Bu, bir hazırlığın sürdüğü yaklaşık 15 saniyenin altında bir sınır koyan ve o sırada aynı önbellek klasörü üzerinde ikinci bir süreç başlatan kişiyi etkiler; `--cargo-limit` için varsayılan değer 600 saniyedir. Kilitteki bekleme kendine ait bir sınır almaz.
- **Standart kütüphane olmadan bir başlatmadan sonra bir istek en çok `--analysis-limit` kadar bekler,** hazırlık biraz sonra başarılı olacak olsa bile; yeniden sorar.
- **Arayüzün arkasında standart kütüphanenin kısa reddi beş nedeni birbirinden ayırır,** 0.1.31 ise dört nedeni ayırıyordu: yenisi, kütüphanenin hâlâ hazırlanıyor olmasıdır. Hiçbiri bir yer adlandırmaz.
- Envanterin `CONTRIBUTING.md` içinde listeledikleri.

### 0.1.32'de henüz desteklenmeyenler

- 0.1.31'in listeledikleri.

### Testler

- Paket, 0.1.31'in 428 testine karşılık 432 test içerir: 424'ü `quick` içinde çalışır, sekizi orada yok sayılır, eskisi gibi yedisi ve soğuk başlatmanın yeni bir testi. Yeni: standart kütüphanenin başka bir sürecin tuttuğu bir kilidi, arayüzle ve arayüz olmadan: başlatma ve istek 3 saniyelik sınırı bekler, 8 saniyeyi değil, çıktı beklemeyi ve nedeni adlandırır ve hiçbir cargo çalışmaz; bir isteğin sınırını aşan üç dalgada dokuz istek, asılı kalan bir cargo ile: ilk iki dalgaya kütüphanenin hâlâ hazırlandığı söylenir, üçüncüsü denemeyi paylaşır ve onun nedenini alır, sunucunun her bakışta en çok bir cargo'su vardır, deneme isteği gittikten sonra da sürer ve cargo sunucuyla birlikte biter; ve soğuk başlatmada, taze bir önbellek üzerinde aynı anda iki sunucu bir kez hazırlar ve bekleyen bunu bir kez söyler, kilidi 4 saniye boyunca tutulmuş bulan bir başlatma ise bekler ve sonra kütüphaneyi kendisi hazırlar. Koordinatörün istediği: testlerin bir kancasıyla paniğe sokulan, sonuç vermeden ölen arka plandaki bir hazırlık hemen 503 ve nedeniyle yanıtlanır ve sonraki istek yeniden dener, oysa durum sonsuza dek «hazırlanıyor» olarak kalırdı; iş parçacığındaki bir nesne, iş parçacığı nasıl biterse bitsin, durumu geri alır. İki test, bir makinenin çalıştıramayacağı bölümden önce `isolation-probe` türünü taşır, böylece Mac'teki kontrol onları artık elle dışarıda bırakmaz.
- Mutasyonlar: her isteğin kendi denemesini yapması (0.1.31'in kodu), bir isteğin sınırsız beklemesi, kilidin dört kat uzun bir sınırı ve durumu geri almadan biten bir iş parçacığı: her biri bir testi kırmızıya döndürür. Sonuncusu, test sınırı yukarıdan da tutana kadar yeşildi.

### Ölçülenler

Linux makinesinde, `measure.py` betiğinin `benchmarks`, `starts` ve `pause` aşamaları crates.io'dan kurulduğu haliyle 0.1.31'e karşı, 2026-12-22'de 16:54'ten 17:17'ye kadar, yayımlanan program üzerinde çalıştı (`BENCHMARKS.md`, `research/2026-12-22-0.1.32/`); sakin bir makine için 14 beklemenin tümü eşiğine ulaştı. 16:14'te başlayan ilk çalıştırma atıldı, çünkü inceleme bu sırada makinede derleme ve test yaptı.

- **Hiçbir istek 0.1.31 ile olduğundan daha yavaş değildir.** Bir satır daha yüksekti, 196 satırlık bir düzenlemeden sonraki istek, 0.02 ila 1.38 ms kadar; yalnızca bu satırda sırayla üç program, kurulduğu haliyle 0.1.31, etiketinden derlenen 0.1.31 ve 0.1.32, örtüşen medyanlar verdi.
- **İlk başlatma ve ilk isteği 0.1.31 ile olduğu gibidir:** sırayla ölçüldüğünde boş bir önbellek klasörüyle bir başlatma 14.923 ila 15.054 s'nin yanında 14.736 ila 14.785 s sürdü, ilk isteği de 117.2 ila 121.1 ms'nin yanında 116.9 ila 124.4 ms.
- **Kütüphane olmadan bir başlatmadan sonra kütüphaneyi hazırlayan bir istek** 14.807 ila 15.124 s sonra, bir hazırlığın süresinde, yanıt verir, sonraki istek ise yaklaşık yarım milisaniye sonra.

### 0.1.32'nin doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `91da44e9` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 8'i yok sayılan 424 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797960937 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. README komutları bu sürüm için yeniden çalıştırılmadı.

Ekipten kodu yazmamış bir ajan adayı ve deltasını 0.1.31 yanında denetledi (`review-0.1.32` dalı). `d2a08c3` üzerinde hiçbir şey bulmadı: aynı anda 50 istek tek bir hazırlığı paylaştı, bir isteğin sınırını aşan dalgalar 3.0 saniye sonra 503 ile yanıtlandı, arayüzlü ve arayüzsüz sunucuların tuttuğu kilit anlatıldığı gibi beklendi ve bırakıldı, ve hiçbir şeyin değişmemesi gereken yerde 57 yanıtın 23'ü ve sunucunun çıktısı 0.1.31 ile aynıydı; geri alınmayan bir durumun, eksik bir uyandırmanın, "hazırlanıyor" durumunda kalan bir durumun, sınırsız bir beklemenin, daha eski bir denemenin nedeninin ve bloke eden bir kilidin mutasyonları kırmızıydı. Takımında 423 geçen, 8 yok sayılan ve 1 başarısız test vardı, çevirileri bekleyen belgelerin testi. Yayımlanmasını söyledi. Okunan ama çalıştırılmayanlar: durumu geri alan nesnenin içinde bir panic ve durumun zehirlenmiş bir kilidi; bir yapılandırmanın `[env]` bölümüyle ayarlanan `RUSTERPRET_GATE_LARDER`, ki bu, böyle ayarları reddeden kurala girer; kilitsiz bir dosya sistemi. Çalıştırmasının bir bölümü geliştiricinin ölçümünün zamanına denk geldi, bunu kendisi bildirdi; o ölçüm atıldı ve yeniden çalıştırıldı.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı ve deltasını o sistemin kilitleriyle çalıştırdı (`research/2026-12-22-0.1.32/mac-8afb310b/`, `mac-d2a08c3c/`). `8afb310` üzerinde: yeni bir önbellek üzerindeki iki sunucu her biri `42` yanıtını verdi, aralarında tek bir hazırlık ve tek bir bekleme satırıyla; başka bir sürecin tuttuğu bir kilit, `--cargo-limit 3` ile sunucunun portunu 25 ila 28 ms sonra açmasına, başlangıcını 3.061 ila 3.074 saniye sonra yazdırmasına ve bir isteği 3.010 ila 3.056 saniye sonra 503 ile yanıtlamasına izin verdi, arayüzlü ve arayüzsüz, arayüzün arkasında da hiçbir özel yol olmadan; kilit geri verildikten sonra, daha uzun sınırlı bir sunucu kütüphaneyi hazırlar hazırlamaz iki sunucu da yeniden başlatılmadan `42` yanıtını verdi. 431 testin 299'u tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 90'ı türleri nedeniyle dışarıda bırakıldı, 29'u orada yok sayılır ve hiçbiri başarısız olmadı. `d2a08c3` üzerinde: ölen bir hazırlığın testi geçti, bir sunucuya giden üç isteğin her biri 4 saniye içinde 503 yanıtını aldı; kilidin ve iki sunucunun soğuk başlatmasının testleri geçti; 432 testin 302'si tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 90'ı dışarıda bırakıldı, 29'u orada yok sayılır ve 1'i başarısız oldu, belgelerin testi. Asılı kalan bir cargo ile üç dalga orada çalışmadı, adlandırılmış bir boru (named pipe) gerektirirler.

### 0.1.32'nin yayını

2026-12-22'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.32` etiketiyle `dda578c` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.32 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu, `git status --short` komutunun listelediği de commit'ten önce okundu. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-22-0.1.32/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.32'yi crates.io'dan boş bir dizine (`--root`) 20.1 saniyede kurdu, derleme 17.0 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.8 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.31'i içeren bir dizin için çalıştırıldığında onu 15.5 saniyede 0.1.32 ile değiştirdi. Öncesinde 0.1.31 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.32'nin standart kütüphanesini hazırladı ve adresini 14.7 saniye sonra yazdırdı, 0.1.32 de `42` sundu. 0.1.31'in klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.32'yi 36.1 saniyede kurdu, derleme 15.4 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 15.7 saniye sürdü; komut `42` ve bir değişiklikten sonra `48` sundu.
- Deponun yeni bir klonu, `v0.1.32` etiketiyle `dda578c` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 424 geçen ve 8 yok sayılan testle 200.3 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: boş bir önbellek klasörü üzerinde aynı anda başlatılan iki sunucu da `42` yanıtını verdi ve çıktıları birlikte standart kütüphanenin hazırlanmasına dair bir satır ve başka bir süreci beklemeye dair bir satır içeriyordu.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile yeni bir cargo home'a kurulan ve paketi `dda578c` etiketi olan yayımlanmış 0.1.32'yi denetledi (`research/2026-12-22-0.1.32/mac-published/`). Tek bir önbellek klasörü üzerindeki iki sunucu standart kütüphaneyi tek bir bekleme satırıyla bir kez hazırladı ve ikisi de `42` yanıtını verdi; sayfanın bir değişikliğinden sonra aynı sunucu `43` yanıtını verdi. Kilit başka bir süreç tarafından tutulurken ve `--cargo-limit 3` ile bir istek arayüz olmadan 3.057 saniye sonra, arayüzle 3.010 saniye sonra 503 ile yanıtlandı; yanıt yalnızca kısa nedeni taşıdı, sunucunun çıktısı ise kilidi adlandırdı; kilit geri verilip kütüphane hazırlandıktan sonra iki sunucu da yeniden başlatılmadan yanıt verdi. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 432 testinden 303'ü tamamen geçti, 10'u bir bölümü dışarıda bırakılarak, 90'ı türleri nedeniyle dışarıda bırakıldı, 29'u yok sayıldı ve hiçbiri başarısız olmadı; 805 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.32'deki hatalar ve öğrettikleri

- **Yalnızca tek bir hedef bilen iki test ve eski beklemeyi tutan bir test.** `full` komutunun ilk çalıştırması iki bölümde başarısız oldu: kilidin yeni testleri ana makinenin kütüphanesinin klasörünü adlandırıyordu, oysa `aarch64-apple-darwin` standart kütüphanesiyle yapılan çalıştırma başka bir klasör hazırlar; ve asılı kalan bir cargo ile soğuk başlatma, cargo'nun nedenini 40 saniye sonra soruyordu, oysa bir istek artık `--analysis-limit` kadar, varsayılan olarak 30 saniye bekler ve ona kütüphanenin hâlâ hazırlandığı söylenir. Testler artık hedefin klasörünü adlandırır ve o isteğe cargo'nunkinin üstünde bir sınır verir; program değişmedi. Kural: önbelleğin bir klasörünü adlandıran bir test, onu `full` komutunun çalıştırdığı her hedef için programın yaptığı gibi türetir.
- **Eklenen bir sınır, iki testin güvendiği şeyi değiştirdi.** İki test, bütün testlerin paylaştığı önbellek klasörü üzerinde `--cargo-limit` değeri 2 ve 3 saniye olan bir sunucu başlatır. Yeni bir sürüm numarasının hemen ardından başka bir test kütüphaneyi orada yaklaşık 15 saniye boyunca hazırlar ve kilitteki sınırla bu iki sunucu, eskiden bekledikleri yerde vazgeçti. Bu, numara değiştikten sonraki ilk çalıştırmada görüldü, ikincisinde görülmedi. Kural: kısa sınırlı bir test, paylaştığı şeyi sunucusunu başlatmadan önce hazırlar ve yeni bir numaradan sonraki ilk çalıştırma okunur, yeşil olana kadar tekrarlanmaz.

## 0.1.31 (2026-12-22)

0.1.31, programlar için arayüzün arkasında 0.1.24'ten beri açık duran bir sızıntıyı kapatır: bir program cargo home'un ya da önbellek klasörünün yolunun doğru bir tahminini yanlış bir tahminden ayırt edebiliyordu. Arayüzün arkasında artık hiçbir metin değiştirilmez. Arayüz olmadan hiçbir şey değişmez.

### Güvenlik: cargo home'un ya da önbellek klasörünün bir tahmini yanlış bir tahmin gibi yanıtlanır

0.1.30'a kadar bir tanılamanın ve bir mesajın metninde cargo home'un ve önbellek klasörünün gerçek yolları aranıyor ve her biri kendi yer tutucusuyla değiştiriliyordu. Bir tahmini bir `compile_error!` içine, derleyicinin alıntıladığı bir satıra, derleyici için bir bayrağa ya da bir dosyanın adı olarak yazan bir program, tahminin doğru olduğu yerde `<cargo-home>` ya da `<cache>` yazısını, yanlış olduğu yerde kendi metnini geri alıyordu, tek bir istekte birçok tahmin. Toolchain için bu 0.1.29'da kapatıldı. Artık bir yolun nasıl adlandırılacağına geldiği yer karar verir ve hiçbir metin aranmaz:

- **Derleyici** bir crate'in dosyasını kendisi `<cargo-home>/…` olarak adlandırır, çünkü crate böyle derlenir, standart kütüphanenin bir dosyasını da 0.1.29'dan beri `<toolchain>/…` olarak. Bir programın yazdığı, yazdığı gibi geri gelir.
- **Sunulan klasörün dışında, bir sayfanın kendisinin adlandırdığı bir dosya,** ki arayüzün arkasında reddedilir, bir tanılamanın verisinde, yol var olsun ya da olmasın, `<outside>` olur. 0.1.30'a kadar önbellek klasörünün doğru bir tahmini orada `<cache>/…` olarak geri geliyordu.
- **Rusterpret'in bağımlılıkların hazırlanmasına dair bir mesajı** önbellek klasörünün, cargo home'un ya da cargo için kopyanın bir yolunu, yazıldığı yerde kendi yer tutucusuyla adlandırır: `<cache>/…`, `<cargo-home>/…` ya da `<copy>/…`.
- **`describe` ile gösterilen derleyici argümanları** argüman argüman adlandırılır: bir yol olan ya da `=` işaretinden sonra bir yolla biten bir argüman yer tutucusuyla gösterilir; diğer her argüman olduğu gibi gösterilir, değerinde tahmin edilen bir yol bulunan bir `--cfg` de.
- **Yukarıdaki bir klasörün workspace'i içindeki bir proje** arayüzün arkasında, o klasörün yolunun durduğu yerde `a folder above the served folder` sözleriyle reddedilir; o yol bir programa yukarıdaki hangi klasörün bir workspace tuttuğunu söylüyordu. Arayüz olmadan yol önceki gibi adlandırılır.
- **Hazırlanamayan bir standart kütüphane,** bu sürüm denetlenirken bulundu; etkilenenler 0.1.19 ila 0.1.30, yalnızca 0.1.30 çalıştırıldı: ret, önbellek klasörünün yukarısında engel olan cargo yapılandırma dosyasını gerçek yoluyla adlandırıyordu, örneğin `…/.cargo/config.toml names include`, ya da bu konuda cargo'yu alıntılıyordu, ev klasörünün altındaki bir yapılandırma için de; metnin değiştirilmesi onu çıkarmıyordu. Arayüzün arkasında yanıt artık yalnızca nedeni taşır, örneğin `the standard library is not prepared, because a configuration of cargo above the folder of the cache would change it`, ve engel olanın sunucunun çıktısında adlandırıldığını söyler. Arayüz olmadan yanıt önceki gibidir.

### Bilerek değiştirilen davranış

Arayüzün arkasında bir program, önceden bir yer tutucu aldığı yerde kendi yazdığını geri alır: `describe` ile gösterilen argümanlarda içinde bir yol bulunan bir `--cfg` ya da `--check-cfg` değeri ve bir sayfanın ya da yerel bir kütüphanenin mutlak bir yolla içine aldığı bir dosyanın adı, onu reddeden tanılamanın metninde. O tanılamanın verisinde dosya `<outside>` olur.

### Bedeli ve açık kalanlar

- Bir sayfanın önbellek klasörünün mutlak bir yoluyla adlandırdığı bir dosyaya dair bir tanılama `<cache>/…` gösteriyordu ve artık yolu sayfanın yazdığı gibi, veride de `<outside>` gösterir.
- Arayüzün arkasında hazırlanamayan bir standart kütüphanenin reddi, hiçbir yol adlandırmadığı yerde de, artık hangi ayarın engel olduğunu söylemez. İşletmeci onu sunucunun çıktısında okur.
- **`about`, playground'un bir oturumuna klasörünün yolunu söyler** (envanterin L5 maddesi). Bu sürüm için incelendi ve küçük değil: playground'un kendisi o klasörü `about` üzerinden okur. Playground'un sınırıyla birlikte kalır.
- **Standart kütüphanenin kısa reddi hâlâ dört nedeni ve 501 ile 503'ü birbirinden ayırır,** arayüzün arkasında: kütüphaneyi değiştirecek bir yapılandırma, cargo'nun okuyamadığı bir yapılandırma, başka bir yerden bir paket ve diğer her şey. Bilerek böyle bırakıldı; hiçbiri bir yer adlandırmaz.
- Envanterin `CONTRIBUTING.md` içinde listeledikleri.

### 0.1.31'de henüz desteklenmeyenler

- 0.1.30'un listeledikleri.

### Testler

- Paket, 0.1.30'un 423 testine karşılık 428 test içerir: 421'i `quick` içinde çalışır, yedisi orada eskisi gibi yok sayılır. Doğru ve yanlış bir tahminin testi artık üç yerin hepsini, cargo home'u, toolchain'i ve önbellek klasörünü, bir tanılamanın metni olarak ve bir sayfanın adlandırdığı bir dosya olarak sorar; 0.1.30 ile cargo home için kırmızıydı. Yeni: derlenmeyen yerel bir kütüphanede, bir manifestte bir bağımlılığın yolu olarak ve bir not olarak ve derleyici için bir bayrakta doğru ve yanlış bir tahmin, gövdede, `describe` içinde, `about` içinde ve günlükte aynı yanıtlanır; 0.1.30 ile yerel kütüphane için kırmızıydı. Bir mesajdaki yolun testi, önbellek klasörünün bir sayfanın adlandırdığı bir dosyasını var olmayan bir dosyayla karşılaştırır. İncelemeden sonra yeni: `describe` ile gösterilen her argüman, bir sayfa ve yerel bir kütüphane için, bir yol bağımlılığı olarak ve boşluk içeren proje bayraklarıyla bir workspace üyesi olarak, bir yolu yalnızca bir yer tutucuyla ya da sunulan klasörün içinde adlandırır (listeler `research/2026-12-22-0.1.31/arguments-shown.txt` içindedir); cargo'nun tutulamayan bir mesajı yerini `<cache>/…` olarak ve hatayı yolsuz adlandırır, 16 MiB'yi aşan bir manifest de arayüzün arkasında yer adlandırılmadan reddedilir; önbelleğin yukarısındaki bir yapılandırmanın bir ayarıyla, cargo'nun okuyamadığı bir yapılandırmayla ve yazılamayan bir önbellek klasörüyle hazırlanamayan bir standart kütüphane, sunucunun çıktısı yeri adlandırırken 501 ya da 503 ile yer adlandırmadan yanıt verir; ve yukarıdaki bir klasörün workspace'i içindeki bir proje, reddin aldığı iki yolda da, uyan bir lockfile ile ve yeniden yazılması gereken bir lockfile ile. **Her testte arayüzün arkasındaki her yanıt okunur,** başlıklarıyla, HTTP, API, HTTP üzerinden MCP ve stdio üzerinden MCP yoluyla, ve onlarla birlikte arayüzün verdiği günlüğün her satırı: içindeki kopyalarla önbellek klasörünün, cargo home'un, toolchain'in, ev klasörünün ve sunucunun geçici klasörünün her yazılışı için, sunulan klasörün kendisi çıkarıldıktan sonra. Test takımının bir çalıştırmasında 4,973 yanıt okundu. Bir programın böyle bir yolu kendisinin yazdığı ve geri aldığı on bir test adlandırılmıştır; bir test bu listeyi tutar ve her birini, böyle bir yolu gerçekten geri aldığını görmek için tek başına çalıştırır.
- Mutasyonlar: derleyicinin bir argümanının yeniden metin olarak aranması, arayüzün arkasında önbellek klasörünün ya da sunulan klasörün yukarısındaki klasörün adlandırılması, kopyanın bir yolunun `<copy>` olmadan adlandırılması ve listede hiçbir yol yazmayan on ikinci bir test: her biri bir testi kırmızıya döndürür. İnceleme ilk adayda bunlardan ikisini yeşil buldu; yeni fonksiyonun, cargo home'un bir yolu için olan ve hiçbir şeyin ulaşmadığı bir dalı kaldırıldı.

### Ölçülenler

Linux makinesinde, `measure.py` betiğinin `install` dışındaki her aşaması crates.io'dan kurulduğu haliyle 0.1.30'a karşı, 2026-12-22'de 12:44'ten 14:27'ye kadar, yayımlanan program üzerinde çalıştı (`BENCHMARKS.md`, `research/2026-12-22-0.1.31/measurement/`); sakin bir makine için 35 beklemenin tümü eşiğine ulaştı ve üç çalıştırma tekrarlandı.

- **Bir düzenlemeden sonraki istek 0.1.30 ile olduğu kadar hızlıdır:** 7 satırlık medyanda 6.205 ila 6.283 ms'nin yanında 6.181 ila 6.295 ms, 196 satırlık 35.550 ila 36.546 ms'nin yanında 35.360 ila 36.137 ms. On bir örnek programdan onu aynı sayıda adım atar ve `system.rs` sayısı ikisinde de çalıştırmadan çalıştırmaya değişir.
- **Üç satır daha yüksektir ve çalıştırmaların aralıklarının dışındadır,** süreç başlangıcı, fib(27) ve adım sınırının durdurduğu istek; hiçbiri bu sürümün değiştirdiği bir satırı çalıştırmaz. Sırayla üç program, kurulduğu haliyle 0.1.30, bu makinede etiketinden derlenen 0.1.30 ve 0.1.31, üç satırın hepsinde örtüşen medyanlar verdi ve fib(27) için 0.1.31, 0.1.30'un iki derlemesinin arasındadır: koda değil, derlemeye bağlıdır.
- **Doğru bir tahmin yanlış bir tahmin kadar sürer,** ilk kez ölçüldü: önbellek klasörü, cargo home ve toolchain için, bir metin olarak ve bir dosya olarak, her biri 1,000 çift; medyanlar 4.689 ila 5.092 ms'dedir ve bir yönü olmadan -0.021 ila +0.013 ms farklıdır.
- **Bellek** 0.1.30'daki gibi: dört sayfada dört istemcinin 100,000 hazırlığından sonra analiz süreçleri 343.5 MiB anonim bellek tutar.

### 0.1.31'in doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `7cc029cb` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 7'si yok sayılan 421 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797947568 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. README komutları bu sürüm için yeniden çalıştırılmadı.

Ekipten kodu yazmamış bir ajan adayı ve iki deltayı 0.1.30 yanında denetledi (`review-0.1.31` dalı). `275b08e` üzerinde, 36 nedende ve doğru ve yanlış bir tahminden oluşan 40 çiftte, ki 0.1.30 bu çiftlerin 15'ini birbirinden ayırıyordu, arayüzün arkasında cargo home'un, önbellek klasörünün, toolchain'in ya da ev klasörünün, projenin kendisinin yazmadığı hiçbir gerçek yolunu bulmadı ve belgelerin testi yeşil olduğunda yayımlanmasını söyledi; testlerin yeşil bıraktığı iki mutasyon buldu, bunlar artık kırmızıdır. Koordinatör buna dayanarak yayımlamadı: sürüm, bir metindeki gerçek bir yolu yakalayan ağı kaldırır, bu yüzden hiçbir şeyin kalmadığının kanıtı asıl meseledir; her yanıtı okuyan bekçi testi, gösterilen her argümanı ve incelemenin çalıştırmadığı durumları istedi. `875168a` deltası üzerinde inceleyen programda hiçbir şey bulmadı; takımında 419 geçen, 7 yok sayılan ve 1 başarısız test vardı, çevirileri bekleyen belgelerin testi. Standart kütüphanenin reddinde geliştiricinin bulduğunu kapatan ikinci delta `bdb1562` üzerinde, arayüzün arkasında hazırlanamayan bir kütüphanenin sekiz durumunu çalıştırdı ve GET, `run`, `describe` ve MCP içinde hiçbir yol bulmadı, sunucunun çıktısında tam mesajı ve arayüz olmadan 0.1.30'daki gibi yanıtları buldu; takımda 420 geçen, 7 yok sayılan ve aynı 1 başarısız test vardı ve on ikinci bir adın mutasyonu kırmızıdır. Yayımlanmasını söyledi. İnceleyenin çalıştırmadıkları: eksik ya da taşınmış toolchain kaynakları, bir kilit, sunucunun bir bağlantı olan cargo home'u, arayüzün günlüğü, `write`, `list` ve `move`, `<copy>` ile bir workspace üyesi ve sürelerin karşılaştırması; başlıkları ve yeniden yazılan bir lockfile üzerinden giden yolu yalnızca test takımı üzerinden denetledi.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı ve ikinci deltayı çalıştırdı (`research/2026-12-22-0.1.31/mac-275b08e0/`, `mac-bdb15625/`, `mac-bdb15625-cargo/`). `275b08e` üzerinde: yolların iki düzeninde dokuz durumun kaydedilen 306 yanıtı, GET, `get`, `run`, `evaluate`, `describe` ve `log` ile API ve HTTP üzerinden ve stdio üzerinden MCP yoluyla, başlıklarıyla birlikte, önbellek klasörünün (`/tmp` altında ve `/private/tmp` altında) ve cargo home'un dört özel yazılışından hiçbirini içermedi; bir crate'li bir projenin `describe` yanıtı argümanlarında `<cache>/` adlandırdı; ve arayüz olmadan gövde, durum ve her başlık kurulduğu haliyle 0.1.30'unkilerdi. 424 testin 301'i tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 84'ü türleri nedeniyle dışarıda bırakıldı, 28'i orada yok sayılır ve 1'i başarısız oldu, belgelerin testi. Doğru ve yanlış bir tahminin iki testi orada çalışmadı, `isolation-probe` türüyle dışarıda bırakılırlar, ve ajan kendi tahminini çalıştırmadı. `bdb1562` üzerinde: yazılamayan bir önbellek klasörü arayüzün arkasında, başlıklarda ve gövdede önbelleğin yolu olmadan, iki yazılışta da 503 yanıtını verdi; hazırlanamayan standart kütüphanenin, yukarıdaki bir klasörün workspace'inin ve gösterilen argümanların testleri tek başına geçti ve bekçi testinin beklenmeyen hiçbir isabeti olmadı. 428 testin 297'si tam olarak geçti, 8'i bir bölümü dışarıda bırakılarak, 94'ü dışarıda bırakıldı, bunların üçü bir bölümü hiçbir tür taşımadığı için başlamadan önce elle, 28'i orada yok sayılır ve 1'i başarısız oldu, belgelerin testi; cargo ile 20 karşılaştırma, başlatıcısı düzeltildikten sonra yeniden çalıştırıldı ve geçti.

### 0.1.31'in yayını

2026-12-22'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.31` etiketiyle `38e089f` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.31 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu, `git status --short` komutunun listelediği de commit'ten önce okundu. MCP Registry kaydı koordinatörün adımıdır; 2026-12-22'de saat 15:45'te MCP Registry 0.1.16 ve 0.1.21'i listeliyordu, ne 0.1.30'u ne de 0.1.31'i.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-22-0.1.31/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.31'i crates.io'dan boş bir dizine (`--root`) 17.9 saniyede kurdu, derleme 17.0 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.4 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.30'u içeren bir dizin için çalıştırıldığında onu 15.6 saniyede 0.1.31 ile değiştirdi. Öncesinde 0.1.30 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.31'in standart kütüphanesini hazırladı ve adresini 14.9 saniye sonra yazdırdı, 0.1.31 de `42` sundu. 0.1.30'un klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.31'i 49.6 saniyede kurdu, derleme 17.4 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; komut `42` ve bir değişiklikten sonra `48` sundu. İlk başlatması, makineyi başka işler yüklerken 37.0 saniye, boş bir önbellek klasörüyle sakin bir makinede tekrarlandığında 14.7 saniye sürdü.
- Deponun yeni bir klonu, `v0.1.31` etiketiyle `38e089f` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 421 geçen ve 7 yok sayılan testle 203.7 saniyede geçti.
- Bu sürümde yeni olan, arayüzün arkasında kurulan komutla: önbellek klasörünün gerçek yolunu bir `compile_error!` içinde taşıyan bir sayfa bu yolu `error.message` içinde yazdığı gibi geri aldı, var olmayan bir yolu taşıyan bir sayfa da öyle; kurulduğu haliyle 0.1.30 ise doğru tahmini, yolun yerinde `<cache>` ile yanıtlar.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile yeni bir cargo home'a kurulan ve paketi `38e089f` etiketi olan yayımlanmış 0.1.31'i denetledi (`research/2026-12-22-0.1.31/mac-published/`). İlk sayfa ve değişikliği aynı süreçte `41` ve `42` yanıtını verdi. Arayüzün arkasında, önbellek klasörünün gerçek yolunu içeren bir `compile_error!` ve cargo home'un gerçek yolunu içeren bir başkası yazıldıkları gibi geri geldi, bir crate'i olan bir projenin `describe` çıktısı da argümanlarında `strsim=<cache>/…` ve `dependency=<cache>/…` gösterdi. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 428 testinden 298'i tamamen geçti, 8'i bir bölümü dışarıda bırakılarak, 94'ü türleri nedeniyle dışarıda bırakıldı, 28'i yok sayıldı ve hiçbiri başarısız olmadı; 794 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.31'deki hatalar ve öğrettikleri

- **Kimsenin çalıştırmadığı bir yol hakkında bir cümle.** Geliştirici, standart kütüphanesi hazırlanamayan bir sunucunun adresini yazdırmadan önce sona erdiğini, bu yüzden arayüzün arkasındaki hiçbir yanıtın bir yer adlandıramayacağını yazdı. Bu koddan okunmuştu ve yanlıştı: sunucu 0.1.19'dan beri başlar ve her sayfaya nedenle yanıt verir. Arayüzle çalıştırıldığında bu nedenin üç dalı önbellek klasörünün yukarısındaki bir dosyayı adlandırdı. Kural: olamayacak bir şey hakkındaki bir cümle, çalıştırılacak bir durumdur.
- **Bir metin değiştirmesi, metni kimin yazdığını ayırt edemez.** 0.1.23'ten beri bir yol, bir yanıtta aranarak gizleniyordu ve üç sürüm, bir programın oraya kendi metnini koyabildiği birer yolu kapattı (bir sayfanın yazdırdıkları için 0.1.26, toolchain için 0.1.29, geri kalanı için bu sürüm). Kural: söylenmemesi gereken, yazıldığı yerde, nereden geldiğini bilen tarafından adlandırılır ve bir yanıt asla aranmaz.

## 0.1.30 (2026-12-22)

0.1.30, 0.1.x'in sağlamlaştırılmasının sonunu başlatır. 0.1.x'in hâlâ açık bıraktığı her şeyin bir envanteri, türe göre 82 madde, `CONTRIBUTING.md` içinde durur ve bu sürüm, onun içindeki, kapatılabilen iki sessiz yanlış sonucu kapatır: bir crate'in içinde `panic_any` ile fırlatılan bir yükün artık yeri vardır ve `.ctors` ya da `.dtors` içindeki bir öğe, sessizce çalıştırılmamak yerine reddedilir. Bağımsız inceleme, 0.1.23'ten beri sürümlerde aynı türden üçüncü birini buldu: çağıranını izleyen bir fonksiyonda fırlatılan bir yük yanlış yeri adlandırıyordu. 0.1.29 ile yanıt veren bir sayfa, bu üç durum dışında, aynı yanıtı verir.

### Doğruluk: bir crate'in içinde fırlatılan bir yükün yeri

Bir crate'in ya da standart kütüphanenin içinde `std::panic::panic_any(7u8)`: yerel Rust `panicked at <file>:<line>:<column>:` ve altında `Box<dyn Any>` yazdırır. 0.1.23'ten beri Rusterpret `a panic without a message left the page` yanıtını veriyordu ve hatanın verisinde `location` yoktu, çünkü yer, yalnızca bir sayfa ve yerel bir kütüphane için satır içeren çağrı zincirinden alınıyordu. Artık yer, kütüphanenin hook'una verdiği yerdir: yorumlayıcı, `std::panicking::panic_with_hook` fonksiyonunun çağrıldığı `Location` değerini okur ve onu kütüphanenin yazmasına bırakır. Gövde, altında `Box<dyn Any>` ile `panicked at <cargo-home>/vendor/…/src/lib.rs:14:5:` olur, `error.location` bu yeri adlandırır ve satır ile sütun `cargo run` komutununkilerdir. `resume_unwind` ile aktarılan bir yükün yerel olarak yeri yoktur ve burada da yoktur. Bir metinli panik ve bir sayfada fırlatılan bir yük, önceki gibi, bayt bayt aynı yanıtı verir.

### Düzeltilen, 0.1.23'ten beri sürümlerde: çağıranın izlendiği yerde fırlatılan bir yük

Bağımsız inceleme buldu (F8) ve bir Mac'te doğrulandı, yayımlandığı haliyle 0.1.29'da da. `#[track_caller]` ile işaretlenmiş ve bir sayfada ya da yerel bir kütüphanede `panic_any` ile bir yük fırlatan bir fonksiyon: yerel Rust çağıranın satırını adlandırır, Rusterpret ise kendi yanıtında, gövdede ve `error.location` içinde `panic_any` satırını adlandırıyordu. Sayfadan çağrılan `#[track_caller] pub fn tracked() -> i32 { panic_any(1i32) }` içeren yerel bir kütüphane için `cargo run` `index.rs:26:14` der, Rusterpret ise `mylib/src/lib.rs:3:5` diyordu. Yer, çağıranın aşağı verdiğini değil, fonksiyonun durduğu yeri tutan çağrı zincirinden geliyordu. Standart kütüphanenin hook'una ve sayfanın bir hook'una verilen baştan beri doğruydu; yanlış olan yalnızca Rusterpret'in yanıtıydı. Artık fırlatılan her yükün yeri, bir sayfada, yerel bir kütüphanede ve bir crate'te aynı şekilde, kütüphanenin hook'una verdiği `Location` değeridir. Bir fonksiyon işaretçisi üzerinden çağrıldığında böyle bir fonksiyon, yerel olarak olduğu gibi, kendi ilk satırını adlandırır. Çağıranını izlemeyen bir fonksiyonda fırlatılan bir yük ve metinli her panik, önceki gibi, bayt bayt aynı yanıtı verir; çağıranını izleyen bir fonksiyonda fırlatılan bir metin önceden de doğruydu ve artık aynı test tarafından tutulur.

### Bilerek değiştirilen bir davranış: `.ctors` ya da `.dtors` içindeki bir öğe reddedilir

`.ctors` ya da `.dtors` bölümüne konan bir fonksiyon, GNU ld gibi bu eski bölümleri `.init_array` ve `.fini_array` içine alan bağlayıcılar altında `main`'den önce ya da sonra çalışır ve toolchain'in bağlayıcısı altında çalışmaz. Sabitlenen toolchain'le yerel olarak ölçüldü (`research/2026-12-22-0.1.30/linkers/`): `.ctors` içindeki bir fonksiyonda sayan bir program, toolchain'in bağlayıcısıyla `0`, `-Clink-arg=-fuse-ld=bfd` ile `1` yazdırır. Rusterpret hiçbir şey bağlamaz ve `linker`, `linker-flavor` ile `link-arg` ayarlarını bırakır; bu yüzden 0.1.29'a kadar böyle bir öğesi olan bir sayfa, başka bir bağlayıcı adlandıran bir proje için de, tek kelime etmeden toolchain'in bağlayıcısı altındaki gibi yanıt veriyordu. Artık böyle bir öğe, 0.1.17'den beri `.init_array` içindeki bir öğe gibi, bir sayfada, yerel bir kütüphanede ve bir crate'te 501 ile reddedilir. Bedeli: `.ctors` içindeki öğesi yerel olarak toolchain'in bağlayıcısı altında hiçbir şey yapmayan bir sayfa 200 ile yanıt veriyordu ve artık 501 ile yanıt verir.

### 0.1.x'in açık bıraktıklarının envanteri

`CONTRIBUTING.md` açık işlerine "What 0.1.x still leaves open (inventory of 2026-12-22)" ile başlar: her "Left open by", her "stays open", bir doğrulamanın her "not checked" ifadesi ve bilinen sınırlardan 82 madde; her biri kökeniyle, türüyle (10 yanlış sonuç, arayüzün arkasında 6 sızıntı, 6 takılma, 27 eksik kanıt, 22 kolaylık maddesi, ölçümde 11 boşluk), açık durumunu tutan testle ya da hiçbir testin tutmadığı notuyla ve bir öneriyle. İkinci bir okuma onu kaynaklarına karşı denetledi. Yol haritası, bundan çıkan sırayı adlandırır.

### Ölçüldükten sonra dışarıda bırakılanlar

- **Yerel programdaki gibi bir hash tablosu.** Standart kütüphane `--cfg miri` ile hazırlanır; bu durumda `hashbrown`, 16 baytlık SSE2 grubu yerine 8 baytlık grubunu alır; 1 ila 7 elemanlı bir kümenin yerel olanın 14 olduğu yerde 7 kapasiteye sahip olmasının ve sabit bir hasher'lı bir map'in dolaşılmasının 100 girdiden itibaren farklı olmasının nedeni budur. `hashbrown` kütüphanesini bu işaret olmadan hazırlayan bir kol yerel tabloyu verir ve hash tabloları dolduran bir sayfayı yüzde 42 ila 45 yavaşlatır (x = 1,000 ile kolun sayfası için 17.9 ms'nin yanında 12.3 ila 12.6 ms). Alınmadı: Rust `capacity()` değerini bir alt sınır olarak, bir `HashMap` sırasını da keyfi olarak vaat eder.
- **Bellek ayırıcısının dördüncü arenası,** bkz. 0.1.29'un benchmark'ları: son analizinin iş parçacıklarını bekleyen bir analiz süreci dördüncü bir arena almaz ve hâlâ 0.1.26'dan fazlasını tutar; alınmadı.

### Bedeli ve açık kalanlar

- `.ctors` ya da `.dtors` içinde bir öğesi olan bir sayfa, önceden yanıt verdiği yerde 501 alır.
- **`module_path!` ve `type_name`, bir sayfanın crate'ini `rusterpret_source` diye adlandırır,** manifesti crate'ini adlandıran bir projenin sayfası için de. Bu, 0.1.32'den sonra kendi sürümünü alır: başka bir adla bir sayfanın ilk hazırlığı 30 yerine 67 kütüphane fonksiyonu çevirir, çünkü sayfada yapılan generic örnekler, tutuldukları anahtarda bu adı taşır.
- Envanterin listeledikleri.

### 0.1.30'da henüz desteklenmeyenler

- `.ctors` ya da `.dtors` bölümündeki bir öğe.
- 0.1.29'un listeledikleri.

### Testler

- Paket, 0.1.29'un 418 testine karşılık 423 test içerir: 416'sı `quick` içinde çalışır, yedisi orada eskisi gibi yok sayılır. Yeni: hiçbir yere götürmeyen bir bağlantı, bir modül olarak ve içine alınan bir metin olarak, arayüzle ve arayüz olmadan, derleyicinin tanılamasıdır ve dosyası orada olduktan sonra yanıt verir; arayüz olmadan adlandırılmış bir boruyu içine alan bir crate `--cargo-limit` sınırında 503 alır ve aynı sunucu, boru artık içine alınmadıktan sonra yanıt verir. Değişen: bir crate'in içinde fırlatılan bir yükün testi, eksik yeri tuttuğu yerde gövdede ve veride `cargo run` komutunun yerini bekler; yükleyicinin çalıştırdığı bölümlerin testi, `.ctors` bölümünün izinli kaldığını tuttuğu yerde `.ctors` ve `.dtors` için 501 bekler. İncelemeden sonra yeni: çağıranın izlendiği yerde fırlatılan bir yük ve bir metin, sayfada ve yerel bir kütüphanede, doğrudan, ikinci bir fonksiyon üzerinden ve bir fonksiyon işaretçisi üzerinden ve sayfanın bir hook'uyla, her biri `cargo run` yanında, arayüzle ve arayüz olmadan; aynı testte, bir crate'in çağırdığı, `std::panicking::panic_with_hook` adlı bir sayfa fonksiyonu; en dıştaki böyle çerçeveyi okuyan bir okuma onu kütüphaneninki sanır (bu mutasyon artık kırmızıdır). Adım sınırında ve bellek sınırında fırlatılan bir yük, denenen her durumda sayfanın bir hatasıdır: yer ve `Box<dyn Any>`, ardından bir döngünün yaklaşık 20 sayımı için `a panic without a message left the page`, çünkü adımlar yükün metni okunurken biter, ardından adım sınırı; bellek sınırında yanıt yerden doğrudan sınıra geçer. Ve bir test `git ls-files` komutunun listelediklerini okur: hiçbir derleme klasörü yok, yalnızca büyük ve küçük harfle ayrılan iki ad yok, changelog'lar, benchmark'lar, testler ve program dışında 1 MiB'yi aşan dosya yok.
- Mutasyonlar (`research/2026-12-22-0.1.30/mutations.txt`): özel dosya olarak sayılan bir bağlantı yeni testle de yeşil kalır; bir yarış dışında eşdeğerdir, çünkü bir bağlantı türü sorulmadan önce çözülür.

### Ölçülenler

Linux makinesinde, `measure.py` betiğinin `install` dışındaki her aşaması crates.io'dan kurulduğu haliyle 0.1.29'a karşı, 2026-12-22'de 02:44'ten 04:26'ya kadar çalıştı (`BENCHMARKS.md`, `research/2026-12-22-0.1.30/measurement/`); sakin bir makine için 35 beklemenin tümü eşiğine ulaştı ve başkalarının 0.65 işlemci kullandığını gören bir çalıştırma tekrarlandı.

- **Hiçbir istek 0.1.29'dakinden yavaş değildir:** 7 satırlık bir düzenlemeden sonraki istek medyanda 6.187 ila 6.284 ms'nin yanında 6.151 ila 6.162 ms, 196 satırlık 35.294 ila 35.997 ms'nin yanında 35.295 ila 36.017 ms, değişmemiş bir istek 0.145 ila 0.171 ms'nin yanında 0.147 ila 0.171 ms. On bir örnek programdan onu aynı sayıda adım atar ve `system.rs` sayısı ikisinde de çalıştırmadan çalıştırmaya değişir.
- **Bellek:** dört sayfada dört istemcinin 100,000 hazırlığından sonra analiz süreçleri 361.6 MiB anonim bellek tutar (0.1.29 kendi ölçümünde: 379.1 MiB); 20,000'den sonra 339.5 MiB tutarlar, 0.1.29 ise aynı çalıştırmada 308.3 MiB tutar ve kendi ölçümünde 335.9 MiB tutuyordu. 0.1.27'den beri fazladan tuttukları değişmedi.
- **Ölçülen derleme** `9a0ad0c` commit'ininkidir, 0.1.29'un 2,682,048 baytının yanında 2,687,080 bayt; yayımlanan program ondan, ölçülen hiçbir isteğin geçmediği, çağıranın izlendiği yerde fırlatılan bir yükün yeriyle ve çıktı şemasının açıklamasındaki bir cümleyle ayrılır.
- **Son kod üzerinde** `benchmarks` aşaması 0.1.29 ile sırayla iki kez daha çalıştı, bir kez diskte yük altında ve bir kez sakin bir makinede, ve 59 satırlık bir düzenlemeden sonraki istek ikisinde de 0.003 ila 0.2 ms daha yüksekti; yalnızca o satırda sırayla üç program, 0.1.29, `9a0ad0c` derlemesi ve `dba962d` derlemesi, örtüşen medyanlar verdi (6.823 ila 6.968 ms). Bu, çalıştırmalar arasındaki yayılımdır, bir bedel değil (`BENCHMARKS.md`).

### 0.1.30'un doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `2415a1ff` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 7'si yok sayılan 416 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797921177 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. `8a106c97` üzerindeki bir `full` çalıştırması macOS standart kütüphanesiyle testlerde başarısız oldu, çünkü adım sınırında bir yükün yeni testi yalnızca x86_64 kütüphanesiyle doğru olan bir döngü sayısını sabit tutuyordu; test o zamandan beri sınırı kendisi arar ve iki kütüphaneyle de geçti. README komutları bu sürüm için yeniden çalıştırılmadı.

Ekipten kodu yazmamış bir ajan adayı ve bir deltayı yerel Rust yanında denetledi (`review-0.1.30` dalı). `45bba70` üzerinde 0.1.30'un değiştirdiklerinde hiçbir şey bulmadı ve belgelerin testi yeşil olduğunda yayımlanmasını söyledi; takımında 412 geçen, 7 yok sayılan ve 1 başarısız test vardı, çevirileri bekleyen belgelerin testi. Bu sürümden eski olan F8'i ve testlerin kırmızıya çevirmediği iki mutasyonu buldu: en dıştaki çerçeveyi kütüphanenin fonksiyonunun adıyla okuyan bir mutasyon ve `resume_unwind` ile aktarılan bir yük için de bir yer okuyan bir mutasyon. `dba962d` deltası üzerinde yayımlanmasını söyledi: F8 denediği her biçimde düzeltilmiştir, 28 durum `cargo run` gibi yanıt verir, kendi 61 ve 95 sayfası, kütüphaneden tutulan fonksiyonların sayısı dışında 0.1.29'daki gibi yanıt verir, 0.1.29'un 973 tuttuğu yerde 975, ve takımda 415 geçen, 7 yok sayılan ve aynı 1 başarısız test vardı. İlk mutasyon ve yeri çağrı zincirinden alan bir mutasyon artık kırmızıdır; ikincisi eşdeğerdir, kütüphane orada hiçbir yer vermez. İnceleyenin yalnızca test takımı üzerinden denetledikleri: bir workspace üyesi, hiçbir yere götürmeyen bağlantı, arayüz olmadan bir crate'teki boru, bir crate'te ve yerel bir kütüphanede `.ctors`, adım ve bellek sınırları. Onun yeniden çalıştırmadıkları: 20 ve daha fazla sayfa, bir analiz sürecinin değiştirilmesi ve yeniden derlenen bir crate.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı iki kez çalıştırdı (`research/2026-12-22-0.1.30/mac-45bba70e/`, `mac-f8-45bba70e/`, `mac-dba962d8/`). `45bba70` üzerinde: 420 testin 301'i tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 80'i türleri nedeniyle dışarıda bırakıldı, 28'i orada yok sayılır ve 1'i başarısız oldu, Linux'taki gibi belgelerin testi; bağlantının testi `fs-links` türüyle tamamen, bir crate'teki borunun testi `fifo` türüyle dışarıda bırakıldı. `cargo run` komutunun altı çalıştırması on iki yanıtın yanında, yerel bir kütüphanede ve bir crate'te fırlatılan bir metin, bir `u8` ve kendine ait bir tür, arayüzle ve arayüz olmadan: ileti, dosya, satır ve sütun on ikisinin hepsinde uyuştu. macOS'te `.ctors` tek başına bir bölüm adı değildir ve cargo ile sunucunun iki yolu derleyicinin aynı hatasıyla yanıt verir; `__DATA,.ctors` cargo ile ve iki yolla da önceki gibi 200 yanıtını verir. Bellek, crates.io'dan kurulduğu haliyle 0.1.29 ile sırayla, üç çift, 24 sayfa, 6,000 değişiklik: sunucu 0.1.29 ile 34.59 ila 34.67 MiB, 0.1.30 ile 34.64 ila 34.69 MiB yerleşik bellek tutar, analiz süreci 129.78 ila 130.38 MiB ve 128.34 ila 130.34 MiB, ve bir kayıttan sonraki isteğin p95 değeri 7.16 ila 7.21 ms ve 7.16 ila 7.26 ms. F8'i `45bba70` üzerinde ve yayımlandığı haliyle 0.1.29'da doğruladı ve adayda derleme klasörünü buldu. `dba962d` üzerinde, büyük ve küçük harfi ayırt etmeyen bir dosya sisteminde yeni bir checkout'tan, 7,065 dosyayla ve sonrasında hiçbir şey değişmeden: `cargo run` komutunun 15 durumu 30 yanıtın yanında, arayüzle ve arayüz olmadan, hook'un çıktısında, iletide, dosyada, satırda ve sütunda, gövdede ve `error.location` içinde uyuştu; 423 testin 302'si tam olarak geçti, 10'u bir bölümü dışarıda bırakılarak, 82'si türleri nedeniyle dışarıda bırakıldı, 28'i orada yok sayılır ve 1'i başarısız oldu, belgelerin testi.

### 0.1.30'un yayını

2026-12-22'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.30` etiketiyle `8919f1d` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.30 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu, `git status --short` komutunun listelediği de commit'ten önce okundu. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-22-0.1.30/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.30'u crates.io'dan boş bir dizine (`--root`) 15.6 saniyede kurdu, derleme 14.9 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.0 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.29'u içeren bir dizin için çalıştırıldığında onu 15.4 saniyede 0.1.30 ile değiştirdi. Öncesinde 0.1.29 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.30'un standart kütüphanesini hazırladı ve adresini 15.1 saniye sonra yazdırdı, 0.1.30 da `42` sundu. 0.1.29'un klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.30'u 43.9 saniyede kurdu, derleme 17.2 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; komut `42` ve bir değişiklikten sonra `48` sundu. İlk başlatması, makineyi başka işler yüklerken 41.2 saniye, boş bir önbellek klasörüyle sakin bir makinede tekrarlandığında 14.1 saniye sürdü.
- Deponun yeni bir klonu, `v0.1.30` etiketiyle `8919f1d` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 416 geçen ve 7 yok sayılan testle 201.1 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: bir sayfada, çağıranını izleyen bir fonksiyonda fırlatılan bir yük çağıranın satırını adlandırdı, `page.rs:10:14`; kurulduğu haliyle 0.1.29 ise `page.rs:3:5` adlandırır; çağıranını izlemeyen bir fonksiyonda fırlatılan bir yük, önceki gibi kendi satırını adlandırdı, `page.rs:8:14`.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile yeni bir cargo home'a kurulan ve paketi `8919f1d` etiketi olan yayımlanmış 0.1.30'u denetledi (`research/2026-12-22-0.1.30/mac-published/`). İlk sayfa ve değişikliği aynı süreçte `41` ve `42` yanıtını verdi. Çağıranın izlendiği yerde fırlatılan bir yükün ve bir metnin 15 durumu `cargo run` yanında çalıştı: arayüzle ve arayüz olmadan 30 yanıtın tümü durum kodunda, iletide ve yerde uyuştu. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 423 testinden 303'ü tamamen geçti, 10'u bir bölümü dışarıda bırakılarak, 82'si türleri nedeniyle dışarıda bırakıldı, aralarında adım ve bellek sınırlarının testi de `duration` türüyle, 28'i yok sayıldı ve hiçbiri başarısız olmadı; 801 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.30'daki hatalar ve öğrettikleri

- **Depodaki derleme klasörleri.** `v0.1.28` ve `v0.1.29` etiketleri, iki derleme klasörünün 27 ve 54 dosyasını taşır, `target-arm` ve `target-b01534`, 11.8 MB `v0.1.29` içinde: her biri yaklaşık 2.68 MB olan dört program ve cargo'nun yanlarında tuttuğu dosyalar, aralarında onları derleyen makinenin yolları (toolchain'in klasörü ve geçici bir klasör), hiçbir kimlik bilgisi yok. `target` dışında başka adlı bir hedef klasörle yapılan bir derleme `.gitignore` tarafından kapsanmıyordu ve `git add -A` onu içine aldı. 0.1.30 adayı üçüncü birini taşıyordu, `target-lab`, 25,138 dosyayla; Mac'teki denetim onu buldu, çünkü içindeki adlar büyük ve küçük harfi ayırt etmeyen bir dosya sisteminde çakışır, yeni bir checkout'tan sonra 19 dosya farklıydı. crates.io'daki paket bunların hiçbirini hiç içermedi: içerdiklerinin bir listesinden derlenir ve 0.1.28 ile 0.1.29 paketlerinin her biri 356 dosyaya sahiptir. Üç klasör de kaldırıldı, `.gitignore` `/target-*/` adını verir, etiketler yeniden yazılmaz ve bir test `git ls-files` okur. Kural: bir commit'ten önce `git status --short` okunur, orada okunmamış hiçbir şey `git add -A` ile eklenmez ve kendi klasörüyle yapılan bir derleme çalışma ağacının dışında durur.
- **Sessiz bir farkı izinli sayan bir test.** 0.1.17'den beri bir test `.ctors` bölümünün "izinli kaldığını" söylüyor ve tek bir bağlayıcı altındaki yerel programla karşılaştırıyordu. Başka bir bağlayıcı altındaki yerel program fonksiyonu çalıştırdı. Kural: yerel programla bir karşılaştırma, yapıldığı ayarı adlandırır ve projenin bir ayarının yerel sonucu değiştirdiği ve burada bırakıldığı yerde durum reddedilir.

## 0.1.29 (2026-12-21)

0.1.29, programlar için arayüzün arkasında standart kütüphaneyi bir yer tutucuyla adlandırır. Analizin orada kullandığı kütüphane, derleyicinin dosyaları için `<toolchain>/…` yazısını kendisi yazacağı şekilde hazırlanır ve bunun için bir tanılamanın hiçbir metni artık değiştirilmez; bir sayfa kaynaklarına yalnızca bu yer tutucuyla ulaşır. Arayüz olmadan hiçbir şey değişmez: sunucu 0.1.28'deki gibi hazırlanmış bir kütüphane kullanır, aynı baytlar, ve her yanıt 0.1.28'inkidir.

### Arayüzün arkasında standart kütüphane yer tutucusuyla adlandırılır

0.1.28'e kadar hazırlanmış standart kütüphane, dosyalarının adlarında toolchain'in gerçek yolunu taşıyordu ve arayüzün arkasında bir tanılamanın metni sonradan değiştiriliyordu: bu yolun her yazılışı `<toolchain>` oluyordu. Bu, toolchain'in tahmin edilen bir yolunu doğrulamanın iki yolunu veriyordu, ikisi de 0.1.26'da bulunmuştu: bir tahmini bir `compile_error!` içine koyan bir sayfa, tahminin doğru olduğu yerde yer tutucuyu geri alıyordu; kütüphanenin kaynaklarına giden tahmin edilmiş bir yolla `include!` ya da `#[path]` de yalnızca tahmin doğruysa derleniyordu, çünkü derleyici bu kaynakları o yolla okuyordu.

- **İki hazırlanmış kütüphane.** Arayüz olmadan kütüphane 0.1.28'deki gibi, aynı bayraklarla ve aynı tarifle hazırlanır; 0.1.29'un yeni bir klasörü, kurulduğu haliyle 0.1.28'in klasörüyle bayt bayt aynı 50 dosyayı içerir. Arayüzün arkasında, `--api`, `rusterpret mcp` ile ve playground'un her oturumunda, toolchain yolunun her yazılışı için `--remap-path-prefix` ile ikinci bir klasör hazırlanır; böylece derleyici kütüphanenin dosyalarını tanılamalarda, bir paniğin yerlerinde ve kütüphanenin `file!()` değerinde `<toolchain>/…` olarak adlandırır. Bu klasörün hiçbir dosyası gerçek yolu içermez.
- **Toolchain için hiçbir metin değiştirilmez.** Arayüzün arkasında bir tanılamanın metni ve değerlerdeki yerler derleyiciden oldukları gibi gelir. Kendi metnine, bir sabite, içine aldığı bir dosyaya, bir paniğe ya da bir `compile_error!` içine `<toolchain>/…` yazan bir sayfa, arayüzle de arayüz olmadan da onu yazdığı gibi geri alır.
- **Kütüphanenin kaynaklarına yer tutucuyla ulaşılır.** Yükleyici `<toolchain>/…` yazısını toolchain'in kütüphanesinin kaynaklarına götürür, başka hiçbir yere değil; böylece derleyici, arayüzün arkasındaki bir sayfa, yerel bir kütüphane ve bir crate için alıntıladığı kütüphane satırlarını göstermeye devam eder. Bu kaynakları yer tutucuyla adlandıran bir sayfa onları derleyicinin okuduğu gibi okur. Toolchain'in gerçek yolu, her mutlak yol gibi, `include!`, `#[path]`, `include_str!` ve `include_bytes!` ile reddedilir; böylece doğru bir tahmin yanlış bir tahmin gibi yanıtlanır.
- **Kütüphanenin Miri için işaretleri yer tutucu üzerinden okunur.** Rusterpret, kütüphanenin yalnızca Miri için işaretlediği yerlerde `#[track_caller]` niteliğini korur; bu işaretleri, yer tutucusuyla adlandırılan bir kütüphanenin artık vermediği dosya yolu üzerinden buluyordu ve şimdi yer tutucuyu dosyaya götürür.
- **Bedeli:** iki yolu da kullanan bir makine her biri yaklaşık 101 MB olan iki hazırlanmış kütüphane tutar ve ikinci yoldaki ilk başlatma ikincisini hazırlar: bir kez 14.6 ila 15.0 saniye, 0.1.28'in 0.01 saniye sürdüğü yerde, ve önbellek klasöründe 211 MB, 0.1.28'in 106 MB tuttuğu yerde. 0.1.28'den bir güncellemeden sonraki ilk başlatma, 0.1.29'un kütüphanesini kullanılan her yolda yeniden hazırlar: arayüz olmadan 14.2 ila 14.8 saniye ve arayüzle 14.3 ila 14.9 saniye.

### Mac'teki testler, elle tutulan bir liste olmadan

Yayımlanan 0.1.28'in Mac'teki çalıştırması kendi seçimiyle 66 testi dışarıda bıraktı; bunların 55'i zaten bir tür taşıyordu. Diğer 11'i artık bir tür taşır: 10'u `isolation-probe` türünü, sayfası konuğun içinde bir ağ çağrısı yapan biri de yeni `guest-network` türünü. Mac'teki bir sonraki çalıştırma türleri yalnızca `RUSTERPRET_TEST_SKIP` ile kapatır.

### Bedeli ve açık kalanlar

- **İki hazırlanmış kütüphane,** iki yol da kullanıldığında, bkz. yukarısı. Önceki sürümlerin klasörleri önbellek klasöründe kalır: bir güncellemeden sonra sürüm başına her biri yaklaşık 101 MB olan bir ya da iki klasör. Rusterpret bunların hiçbirini silmez; hangilerini kendiliğinden silebileceği açıktır.
- **Cargo home ve önbellek klasörü** arayüzün arkasında hâlâ bir metin değiştirmesiyle yer tutucularla adlandırılır ve bunların tahmin edilen bir yolu bir tanılamanın metni üzerinden doğrulanabilir.
- 0.1.28'in listeledikleri.

### 0.1.29'da henüz desteklenmeyenler

- 0.1.28'in listeledikleri.

### Testler

- Paket, 0.1.28'in 411 testine karşılık 418 test içerir: 411'u `quick` içinde çalışır, yedisi orada eskisi gibi yok sayılır. Yeni: bir sabitte, içine alınan bir dosyada, bir panikte ve bir `compile_error!` içinde kütüphanenin bir yerine benzeyen metin yazan bir sayfa, `alloc` içindeki bir paniğin ve `unwrap_or` üzerindeki bir tür hatasının yanında, arayüzle ve arayüz olmadan, yerler yerel programla karşılaştırılarak; arayüzün arkasındaki hazırlanmış kütüphane toolchain yolunun hiçbir yazılışını içermez; yerel bir kütüphane ve bir crate kütüphaneyi sayfa gibi adlandırır, arayüzle ve arayüz olmadan; arayüzlü her yol, standart girdi üzerinden MCP, arayüz üzerinden `run` ve `evaluate`, böyle bir sunucunun bir sayfası ve bir playground oturumu, kütüphaneyi yer tutucusuyla, arayüzsüz bir sunucu ise gerçek yoluyla adlandırır; `include!`, `#[path]`, `include_str!` ve `include_bytes!` içinde toolchain'in tahmin edilen gerçek bir yolu yanlış bir tahmin gibi yanıtlanır, bu 0.1.28 ile başarısız olur; sunulan klasörün `<toolchain>` adlı bir klasörü, arayüzle ve arayüz olmadan, sayfanın kendi klasörü olarak kalır ve sunulan klasörün dışındaki bu adda bir klasör hiçbir yanıtı değiştirmez; playground, oturumları ve `rusterpret mcp` kütüphaneyi yalnızca yer tutucuyla hazırlar ve alır. Değişen: bir `compile_error!` içinde toolchain'in tahmin edilen bir yolu yanlış bir tahmin gibi yanıtlanır, test burada 0.1.26'nın açık durumunu tutuyordu; bir sayfa kütüphanenin kaynaklarına yer tutucuyla ulaşır; kütüphanenin bir dosyasının gerçek yoluyla adlandırılan bir modül reddedilir.
- Mutasyonlar (`research/2026-12-21-0.1.29/mutations.txt`): arayüzün arkasındaki analize yer tutucusuz klasörün verilmesi, yükleyicinin yer tutucudan kaynaklara giden yol olmadan çalışması ve yeniden okunan bir metin için toolchain'in gerçek yolunun geçirilmesi: her biri bir testi kırmızıya döndürür. Arayüzün arkasında yer tutucusuz klasörü hazırlayan sunucu yalnızca yeni bir önbellek klasörüyle görünür; orada her sayfa `std` bulamadığını yanıtlar. İnceleyenin iki mutasyonu, `rusterpret mcp` ve yer tutucusuz playground, aday üzerinde yeşil kaldı, çünkü değerler sonrasında hâlâ perdeleniyordu; perde artık toolchain'i kapsamıyor ve ikisi de şimdi kırmızı.

### Ölçülenler

`measure.py` betiğinin `install` dışındaki her aşaması crates.io'dan kurulduğu haliyle 0.1.28'e karşı, bir AMD Ryzen 9 3950X'te çalıştı ve sakin bir makine için her bekleme eşiğine ulaştı; ikinci kütüphanenin maliyetleri ve arayüzün arkasındaki istekler bundan önce sırayla ölçüldü. Tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Bir düzenlemeden sonraki istek 0.1.28'deki kadar hızlıdır,** arayüz olmadan medyanda 6.245 ila 6.309 ms 7 satır için, 6.200 ila 6.276 ms'nin yanında, ve arayüzün arkasında 6.079 ms, 6.070 ms'nin yanında, 8 satır için, sırayla 1,800 istek; kütüphanenin bir satırını alıntılayan bir tip hatası 12.25 ila 12.43 ms, 12.26 ila 12.76 ms'nin yanında.
- **İkinci yol bir hazırlığa mal olur:** bir kez 14.6 ila 15.0 saniye ve önbellek klasöründe yaklaşık 105 MB daha fazla.
- **Yalnızca yorumlayan iki istek bu çalıştırmada daha yavaştı,** fib(27) yaklaşık 1 ms ve adım sınırının durdurduğu istek yaklaşık 10 ms, yorumlayıcıda bir değişiklik olmadan; 0.1.28'in ölçümünde adım sınırının durdurduğu istek, 0.1.28 için 0.1.27'nin yanında aynı şekilde daha yavaştı ve fib(27) örtüştü.
- **Program 4,928 bayt daha büyüktür:** 2,679,920 bayt, kurulduğu haliyle 0.1.28 için 2,674,992 baytın yanında.

### 0.1.29'un adaylarında incelemenin buldukları

Ekipten kodu yazmamış bir ajan `ff1499e` durumunu ve onun `01534a7`, `7ed0198` ve `5640826` farklarını denetledi (`review-0.1.29` dalı):

- **F5, sunulan klasörün `<toolchain>` adlı bir klasörüne arayüzün arkasında ulaşılamıyordu:** yükleyici yer tutucuyu her şeyden önce toolchain'e götürüyordu ve `include_str!("<toolchain>/own.txt")` ya da oradaki bir modül, yerelde ve arayüz olmadan yanıt verdikleri yerde 500 ile yanıt veriyordu. `01534a7` içinde kapatıldı: sunulan klasörden bir şeyi adlandıran bir yol sayfanın kendi yolu olarak kalır.
- **Koordinatörün bu düzeltmeye itirazı:** düzeltme dosya sistemine her yolu soruyordu, mutlak bir yolu ve sunulan klasörü `..` ile terk eden bir yolu da; böylece yanıt dışarıda ne bulunduğuna bağlı olabiliyordu. `01534a7` içinde düzeltildi: yalnızca biçimi gereği içeride kalan göreli bir yol sorulur.
- **F6, sunulan klasörün dışına çıkan bir bağlantı:** soru hâlâ sahibin bir bağlantısını klasörün dışına izliyordu ve `la/<toolchain>/…`, bağlantının hedefinin bu adda bir klasör içerip içermemesine göre farklı yanıt veriyordu. `7ed0198` içinde kapatıldı: soru, dışarıya hiçbir bağlantıyı izlemeyen sınırlı dolaşmadan geçer.
- **F7, sınırlı dolaşma her göreli okuma için çalışıyordu:** `7ed0198` içinde arayüzün arkasındaki her okuma yolu iki kez dolaşıyor ve testlerin kapısına iki kez bildiriliyordu, ve bir bağlantıyla değiştirilen bir klasörün testi kırmızıya döndü. `5640826` içinde kapatıldı: dolaşma yalnızca yer tutucuyu içeren bir yol için çalışır; göreli bir okuma önceki kadar hızlıdır, dönüşümlü 300'lük dört tur.
- **İki mutasyon aday üzerinde yeşil kaldı,** `rusterpret mcp` ve yer tutucusuz playground, çünkü değerlerin perdesi gerçek yolu hâlâ yer tutucuya çeviriyordu. Perde artık toolchain'i kapsamıyor ve bir test playground'u ve `rusterpret mcp` komutunu kendi klasörlerine bağlı tutuyor; iki mutasyon da şimdi kırmızı.
- Kodda okundu ve bırakıldı: sunulan klasörün `<toolchain>/lib/rustlib/src/rust/library/…` adlı bir dosyası derleyici tarafından kütüphanenin bir satırı olarak alıntılanırdı; bu, alıntılanan satırı değiştirir, hiçbir zaman bir değeri değil.

### 0.1.29'un doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `5640826` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 7'si yok sayılan 411 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797887994 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. `01534a7` üzerindeki bir `full` çalıştırması macOS standart kütüphanesiyle testlerde başarısız oldu, çünkü hazırlanmış kütüphanenin testi o hedefin klasörünü ana makinenin klasörünün yanında buldu; test o zamandan beri yer tutuculu her klasöre bakar. README komutları bu sürüm için yeniden çalıştırılmadı.

İnceleyen `5640826` sürümünün yayımlanmasını söyledi; bulguları yukarıdadır. Test takımını orada 411 geçen ve 7 yok sayılan testle, bir bağlantıyla değiştirilen bir klasörün testini üç çalıştırmanın üçünde, F6 durumlarını dört halin hepsinde aynı sonuçla çalıştırdı ve her göreli okuma için dolaşan mutasyonu kırmızıya çevirdi; arayüzün arkasındaki 80 göreli modül, `01534a7` ile 22 ms sürdüğü yerde 21 ms ve bu mutasyonla 24 ms sürdü; yani F6, F7 kapatılana kadar çok modüllü her kayıt için 2 ila 3 ms'ye mal oldu. Bir workspace üyesini, arayüzün arkasındaki crate'leri ve cargo iletilerini inceleyen yalnızca testler üzerinden denetledi.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı dört kez çalıştırdı (`research/2026-12-21-0.1.29/mac-ff1499e/`, `mac-01534a7/`, `mac-7ed0198/`, `mac-5640826/`). `ff1499e` üzerinde: arayüz olmadan on yanıt, kurulu haliyle 0.1.28'inkilerle aynı baytlardı, bir sayfa, yerel bir kütüphane ve bir crate aynı süreçte bir değişiklikten sonra cargo gibi yanıt verdi ve bir sayfanın `<toolchain>/…` metni yazıldığı gibi geri geldi; arayüzün arkasında kütüphanenin bir satırını içeren bir tanılama ile `core` ve `alloc` içindeki bir panic `<toolchain>/…` adını verdi, önbellek `/private/tmp` karşısında `/tmp` altındayken ve toolchain'in ikinci bir adıyla da, ve yer tutuculu klasörün 60 dosyasının hiçbiri gerçek toolchain'i adlandırmadı. `5640826` üzerinde, ilk kez elle dışarıda bırakılan hiçbir test olmadan, yalnızca `RUSTERPRET_TEST_SKIP` ile: 418 testin 303'ü tam olarak geçti, 9'u bir bölümü dışarıda bırakılarak, 78'i türleri nedeniyle dışarıda bırakıldı, 28'i yok sayıldı, hiçbiri başarısız olmadı; 807 dinleyicinin tümü o makineye atanan aralığın içinde kaldı. macOS'te denetlenmeyen: arkasında `<toolchain>` adlı bir klasör bulunan ya da bulunmayan, sunulan klasörün dışına çıkan bir bağlantı (F6); Linux'ta bunu inceleyen ve bir test denetler. Bir bağlantının arkasındaki bir toolchain Linux'ta çalıştırılmadı; Mac onun ikinci bir adını denetledi.

### 0.1.29'un yayını

2026-12-21'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.29` etiketiyle `04e5c9d` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.29 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-21-0.1.29/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.29'u crates.io'dan boş bir dizine (`--root`) 18.2 saniyede kurdu, derleme 16.4 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 16.5 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.28'i içeren bir dizin için çalıştırıldığında onu 15.6 saniyede 0.1.29 ile değiştirdi. Öncesinde 0.1.28 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma 0.1.29'un standart kütüphanesini hazırladı ve adresini 14.8 saniye sonra yazdırdı, 0.1.29 da `42` sundu. 0.1.28'in klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.29'u 38.4 saniyede kurdu, derleme 15.1 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 17.4 saniye sürdü; komut `42` ve bir değişiklikten sonra `48` sundu.
- Deponun yeni bir klonu, `v0.1.29` etiketiyle `04e5c9d` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 411 geçen ve 7 yok sayılan testle 179.2 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: `alloc` içinde paniğe düşen bir sayfa, arayüz olmadan toolchain'in gerçek yolunu, arayüzle `<toolchain>/lib/rustlib/src/rust/library/alloc/src/raw_vec/mod.rs:29:5` yolunu adlandırdı. Arayüzle ilk başlatma ikinci kütüphaneyi 14.4 saniyede hazırladı, aynı önbellek klasöründe arayüz olmadan hazırlananın yanında.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile kurulan ve paketi `04e5c9d` etiketi olan yayımlanmış 0.1.29'u denetledi (`research/2026-12-21-0.1.29/mac-published/`). İlk sayfa ve değişikliği aynı süreçte `41` ve `42` yanıtını verdi. Boş bir önbellek klasöründe arayüz olmadan bir başlatma `0.1.29-2-nightly-2026-11-14-aarch64-apple-darwin` klasörünü hazırladı, arayüzle bir başlatma da onun yanına aynı adın `-placed` ekli halini; bu başlatma ilk sayfasını 7.6 saniye sonra sundu, tek bir başlatmada. `alloc` içinde panic veren bir sayfa arayüz olmadan toolchain'in gerçek yolunu, arayüzle `<toolchain>/…` adını verdi. Elle tutulan bir test listesi olmadan ve yalnızca `RUSTERPRET_TEST_SKIP` ile: etiketin 418 testinden 303'ü tamamen geçti, 9'u bir bölümü dışarıda bırakılarak, 78'i türleri nedeniyle dışarıda bırakıldı, 28'i yok sayıldı ve hiçbiri başarısız olmadı; 807 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı.

### 0.1.29'daki hatalar ve öğrettikleri

- **Görünüşüne göre değiştirilen bir metin.** 0.1.29'un ilk biçimi, arayüz olmadan, kütüphanenin bir yeri gibi başlayan bir tanılamanın her satırına gerçek yolu geri koyuyordu. Mesajında böyle bir satır bulunan bir `compile_error!` de gerçek yolu aldı. Kural: bir metin yalnızca kökeninin bilindiği yerde değiştirilir, asla görünüşüne göre değil; kökenin bilinmediği yerde hiçbir şeyi değiştirme, bunun yerine gerekeni hazırla.
- **Cargo'nun metninin kökeni yoktur.** İkinci biçim yolu bir tanılamanın span'lerine göre geri koyuyordu. Gerçek derleyicinin arayüz olmadan cargo üzerinden derlediği bir crate, cargo üzerinden, span'siz bitmiş metin olarak bildirir; bu yüzden biçim orada tutunamadı; kütüphanenin iki klasörü onun yerini aldı.
- **Bütün sanılan bir parça.** Yayımlamadan sonra bellek üzerindeki çalışma, bellek ayırıcısının dördüncü arenasını analiz süreçlerinin 0.1.27'den beri fazladan tuttuğu bellek olarak okudu. Son analizin iş parçacıklarını beklemek dördüncü arenayı ve 0.1.26'ya göre yaklaşık 50 ila 80 MiB'lik bir farktan 20 ila 24 MiB'yi ortadan kaldırdı. Kural: bir neden, ölçümle açıkladığı gösterilen parça için adlandırılır ve geri kalanı büyüklüğüyle açık kalır.

## 0.1.28 (2026-12-21)

0.1.28, hızın ve belleğin sürümünden sonraki istikrar sürümüdür. Bir sayfanın bir crate'in eski koduyla yanıt vermesine yol açan eski bir hatayı düzeltir, 0.1.26'nın incelemesinin bulduklarını kapatır ve testlere, Mac'teki çalıştırmanın elle tuttuğu bir ad listesinin yerine türe göre anahtarlar verir. 0.1.27 ile yanıt veren bir sayfa aynı şekilde yanıt verir.

### Doğruluk: yeniden derlenen bir crate, sayfanın yanıt verdiği crate değildi, yayımlandığı haliyle sürümlerde

Crate'li ilk sürüm olan 0.1.15'ten 0.1.27'ye kadar. Bir analiz süreci, crate'lerin çevrilmiş işlevlerini bir sayfanın hazırlıkları arasında, her işlevin sembol adı altında tutar. Bu ad, crate'in adını ve cargo'nun onun paketinden, kaynağından, feature'larından ve profilinden çıkardığını taşır, içeriğinden ise hiçbir şey taşımaz. cargo bir crate'i aynı paket, aynı feature'lar ve aynı profil altında yeniden derlediğinde, sayfa sunucu yeniden başlayana kadar önceden çevrilmiş işlevlerle yanıt vermeyi sürdürüyordu ve hiçbir şey bunu söylemiyordu: gövdesi değişmiş bir işlev, sayfada örneklenen generic bir işlev, bir `#[inline]` işlevi, `env!` ile okunan bir değer ve kendisine bağımlı başka bir crate'in arkasındaki bir crate.

Commit'lerinden derlenen 0.1.15, 0.1.16, 0.1.17 ve 0.1.27 ile gösterildi; her yanıt aynı projenin `cargo run` çıktısıyla, arayüzle de arayüz olmadan da aynı biçimde karşılaştırıldı (`research/2026-12-21-0.1.28/recompiled/`):

- **Eski kod:** bir dizin kaynağından, yerinde değiştirilmiş ve cargo tarafından yeniden derlenmiş bir crate. cargo böyle bir crate'i yalnızca izlediği bir şey değiştiğinde yeniden derler, örneğin crate'in `env!` ile okuduğu bir değişken (manifestinin `description` değeri); yalnızca kaynak metnin değişmesini cargo ne yerelde ne burada fark eder.
- **Yeni kod, etkilenmeyen:** `Cargo.toml` ve `Cargo.lock` üzerinden bir crate'in başka bir sürümü; bir crate'in açılmış bir feature'ı; profilin kapatılmış `overflow-checks` ve `debug-assertions` ayarları. `opt-level` için sayfa hiçbir yönde fark göstermedi.
- **Ulaşılamayan:** bir git bağımlılığı, `[patch]` ve `paths`, herhangi bir şey hazırlanmadan önce 501 ile reddedilir.
- **Yerel bir kütüphane,** geldiği 0.1.17'den beri doğruydu: işlevleri hazırlıklar arasında tutulmaz.

Artık bir analiz süreci her crate için derleyicinin içeriğine verdiği hash'i hatırlar ve tanıdığı bir crate'in başka bir hash'i olduğunda o sayfa için tuttuklarını bırakır ve yeniden çevirir, boyutunun sınırında zaten yaptığı gibi. Tohum, standart kütüphanenin crate'lerinin hash'lerini aynı şekilde taşır.

### 0.1.26'nın incelemesinin buldukları, kapatıldı

- **Bir sayfanın içine aldığı adlandırılmış bir boru, bir soket ya da bir aygıt hemen 501 ile reddedilir,** dosyanın adıyla; oysa hazırlık sınırına kadar bekliyor ve diğer her sayfayı da kendisiyle birlikte tutuyordu. Bu, `include_str!` ve `include_bytes!` için, bir modül dosyası ve böyle bir dosyaya bağlantı olan bir modül dosyası için, bir sayfada, yerel bir kütüphanede ve bir workspace üyesinde, arayüzle de arayüz olmadan da, ve arayüzün arkasındaki bir crate için geçerlidir. Tür açılmış tanıtıcıda okunur, bu yüzden yolu denetlendikten sonra bir boruyla değiştirilen bir dosya da reddedilir; bir dosya beklemeden açılır (`O_NONBLOCK`), bu da sıradan bir dosya için hiçbir şeyi değiştirmez, çünkü sıradan bir dosyadan okuma hiçbir zaman bir yazarı beklemez. Bir dosya açılmadığında türü üst verilerinden gelir. Yalnızca kaynakların yanında duran bir boru hiçbir şeyi değiştirmez, bir dosyanın yerindeki bir klasör derleyicinin tanılamasını korur ve okunamayan sıradan bir dosya da tanılamasını korur.
- **`#![feature(…)]` içeren bir crate,** derleyicinin kararsız bir özelliğini isteyen crate olarak adlandırılır; oysa mesaj bir manifestten ve cargo'nun kararsız bir özelliğinden söz ediyordu.
- **Bir kez daha her şeyi istenen bir sayfanın uyarıları** bir kez yazdırılır.

### Testler: türe göre anahtarlar

Mac'teki çalıştırma 90 testi bir ad listesiyle dışarıda bırakmıştı; bazılarını platform yüzünden, birçoğunu ise onu başlatanın seçimiyle. Sıradan sayfalardan, HTTP'den ve MCP'den fazlasına ihtiyaç duyan testler artık türlerini taşır, 73 test üzerinde 17 tür, ve `RUSTERPRET_TEST_SKIP` türleri kapatır. Onu yalnızca testler okur, program asla okumaz. Kapatılmış ya da zemini bulunmayan bir test, türüyle birlikte bir satır yazar; `testctl.py` bunları türe göre ve toplamda atlanmış olarak bildirir, başka anahtarlarla yapılan bir çalıştırmaya önceki hiçbir sonucu aktarmaz ve değişken var olmayan bir türü adlandırdığında hiçbir şey başlatmaz.

`measure.py`, ölçümünün bir işaretini `RUSTERPRET_MEASURE_MARKS` değişkeninin adlandırdığı klasöre koyar ve başka bir ölçümün işareti hâlâ çalışan bir süreci adlandırdığı sürece bekler; aynı makinede ölçüm yapan başka bir proje bunu istedi.

### Bedeli ve açık kalanlar

- **Bir crate yeniden derlendikten sonra bir sayfa yeniden çevrilir,** tohumla, bir kez: değişiklikten sonra sayfanın hazırlığı için 93 ila 120 ms, 0.1.27 ise eski kodla 18 ila 23 ms sürüyordu, her biri beş başlatma, ve ikisinde de cargo'nun crate için harcadığı süre buna eklenir..
- **Arayüz olmadan bir crate'i cargo kendisi derler,** ve adlandırılmış bir boruyu içine alan bir crate orada, yerelde olduğu gibi, `--cargo-limit` sınırına kadar bekler ve 503 ile yanıtlanır.
- **Dört sayfada dört istemci, analiz süreçlerinde 0.1.26'dakinden daha fazla bellek tutar, yalnızca daha erken de değil:** her biri sırayla 100,000 hazırlık boyunca, son 50,000 hazırlığın medyanında 348.2 ila 359.2 MiB anonim bellek; 0.1.26 ise 287.9 ila 301.4 MiB tutar, yüzde 19 ila 21 daha fazla. 0.1.27'nin dört analiz sürecinden ikisinde ya da üçünde glibc'nin bellek ayırıcısı, 0.1.26'nın hiçbir sürecinde olmayan dördüncü bir iş parçacığı arenası tutar. 0.1.27 nedenin bulunamadığını söylemiş ve 20,000 hazırlıktan sonraki yüzde 15'i adlandırmıştı; plato daha yüksektir. Analiz süreci için iki arenalık bir sınır (`MALLOC_ARENA_MAX=2`) adaya karşı sırayla ölçüldü: 182.1 ve 194.1 MiB, aday ise 320.5 ve 295.7 MiB, 0.1.26 da 308.4 ve 264.9 MiB tutuyordu, her biri 50,000 hazırlık boyunca, ve bir kaydetmeden sonraki istek duraklamasız medyanda 0.14 ila 0.20 ms daha yavaştı, her turda; alınmadı (`research/2026-12-21-0.1.28/arena/`). Arayüz olmadan bir analiz süreci sunucunun ortamına sahiptir, bu yüzden sunucuyu `MALLOC_ARENA_MAX=2` ile başlatan bir işletmeci orada bu sınırı alır; arayüzün arkasında analiz süreci boşaltılmış bir ortamla başlar ve onu almaz.
- Hiçbir yere götürmeyen bir bağlantı, arayüzün arkasında derleyicinin tanılamasıyla (500) yanıtlanır ve hiçbir test bunu sormaz.

### 0.1.28'de henüz desteklenmeyenler

- 0.1.27'nin listeledikleri.

### Testler

- Test takımında 411 test var; 0.1.27'de 402 vardı: 404 tanesi `quick` içinde çalışır ve yedisi orada eskisi gibi yok sayılır. Yeni olanlar: yeniden derlenen bir crate, `cargo run` ile karşılaştırılarak arayüz olmadan, arayüzle ve bir workspace üyesiyle, ki bu 0.1.27 ile eski kodla yanıt verir; adlandırılmış bir boruyu, bir soketi, `/dev/full`, `/dev/zero` ya da okuma hakkı olmayan bir boruyu içine alan bir sayfa, bir modül, bir modüle bağlantı, yerel bir kütüphane ve bir üye, arayüzle de arayüz olmadan da, her biri 5 saniye içinde; yolu denetlendikten sonra bir boruyla değiştirilen bir dosya; arayüzün arkasında bir boruyu içine alan bir crate ve onu yalnızca yanında bulunduran bir crate; `#![feature]` içeren bir crate'in adı; bir kez daha istenen bir sayfanın uyarıları; ve türe göre anahtarların bekçisi.
- Mutasyonlar: stokun sıfırlanması çıkarıldığında yeniden derlenen bir crate'in testi kırmızıya döner; türün tanıtıcıda denetlenmesi çıkarıldığında değiştirme testi kırmızıya döner; `testctl.py` içinde türlerin denetimi çıkarıldığında bekçi testi kırmızıya döner. İnceleyenin engelleyici açma, `told` ve `#![feature]` üzerindeki mutasyonları da kırmızıdır; inceleyenin bir mutasyonu, özel dosya olarak sayılan bir bağlantı, yeşil kalır, çünkü hiçbir test arayüzün arkasında hiçbir yere götürmeyen bir bağlantıyı sormaz.

### Ölçülenler

`measure.py` betiğinin her aşaması crates.io'dan kurulduğu haliyle 0.1.27'ye karşı, `d3e909d` programı üzerinde, bir AMD Ryzen 9 3950X'te çalıştı ve sakin bir makine için her bekleme eşiğine ulaştı. Tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Bir düzenlemeden sonraki istek 0.1.27'deki kadar hızlıdır:** medyanda 7 satır için 6.110 ila 6.256 ms, 6.109 ila 6.205 ms'nin yanında, 196 satır için 35.573 ila 35.818 ms, 35.719 ila 35.914 ms'nin yanında, her biri üç çalıştırma; 101 satırlık bir modül için 0.1 ila 0.2 ms daha yüksek.
- **Bir crate yeniden derlendikten sonra bir sayfa** 93 ila 120 ms'de hazırlanır; 0.1.27 ise 18 ila 23 ms sürüyor ve eski kodla yanıt veriyordu.
- **Dört sayfada dört istemcinin 100,000 hazırlık boyunca belleği,** 0.1.26 ve 0.1.27 için sırayla ölçüldü, 0.1.27 ile yüzde 19 ila 21 daha yüksektir; 0.1.28 yaklaşık 0.1.27 kadar tutar.
- **İki arenalık bir sınır** yaklaşık yüzde 40 daha az tutardı ve bir kaydetmeden sonraki isteği medyanda 0.1 ila 0.2 ms yavaşlattı; dışarıda bırakıldı.
- **Program 22,280 bayt daha büyüktür:** 2,674,800 bayt, kurulduğu haliyle 0.1.27 için 2,652,520 baytın yanında.

### 0.1.28'in adaylarında incelemenin buldukları

Ekipten kodu yazmamış bir ajan `8cb73fa` durumunu ve onun `d3e909d` farkını denetledi (`review-0.1.28` dalı, orada `research/2026-12-21-0.1.28-review/`):

- **F4, adlandırılmış bir boru ya da bir aygıt olan bir modül dosyası arayüz olmadan** sınıra kadar bekliyordu, 8 ve 11.7 saniye sonra 503; `#[path = "pipe"] mod inner;`, bir boruya bağlantıyla `mod link;` ve derleyicinin sonsuza kadar okuduğu `/dev/full` dosyasına bir bağlantıyla. Yükleyici derleyiciye böyle bir dosya için bir hata veriyordu ve derleyicinin ayrıştırıcısı da tanılamasını yazmak için dosyayı `std::fs::read` ile kendisi okuyordu. 0.1.27'den beri böyleydi, yeni değildi; arayüzün arkasında yükleyici zaten `compile_error!` içeren bir metin veriyordu. `d3e909d` içinde kapatıldı: yükleyici bu metni arayüz olmadan da verir.
- **Açılamayan bir dosya hata numarasına göre değerlendiriliyordu.** Linux'ta bir soket `ENXIO` ile başarısız olur, bu biliniyordu; macOS'ta `EOPNOTSUPP` (102) ile, ve bir modülün yerindeki bir soket orada 500 ile yanıt veriyordu; bunu Mac'teki çalıştırma buldu. Okuma hakkı olmayan bir aygıt ya da boru Linux'ta 500 ile yanıt veriyordu. `d3e909d` içinde kapatıldı: tür aynı yolun üst verilerinden gelir.
- Kodda okundu ve bırakıldı: başarısız bir açma ile üst verilerin okunması arasındaki, başka bir dosyanın yerini alabileceği yarış, yalnızca reddin ifadesini değiştirebilir.

### 0.1.28'in doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `3f7c208` üzerinde geçti; programı 0.1.28 numarasıyla `d3e909d` programıdır. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 7'si yok sayılan 404 test, playground sayfası, iki taşıma üzerinden TypeScript SDK 1.32.2 ile referans istemci, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797861943 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: testlerde ve macOS standart kütüphanesiyle olanlarda `case-folding` türündeki iki testin iki bölümü, çünkü bu makinenin dosya sistemi büyük ve küçük harfi ayırt eder; ve denetleyecek bir şeyi olmayan Miri ile Loom. Eksik kalan: hiçbir şey. `quick`, `ad49497` ve `d3e909d` üzerinde geçti. README komutları bu sürüm için yeniden çalıştırılmadı.

Kodu yazmamış bir ekip ajanı `8cb73fa` ve `d3e909d` deltasını denetledi (`review-0.1.28` dalı) ve `d3e909d` sürümünün yayımlanmasını söyledi; bulguları yukarıdadır. Test takımını `d3e909d` üzerinde 404 geçen ve 7 yok sayılan testle çalıştırdı, yeniden derlenen bir crate'in 12 durumunun 12'sinde 0.1.27'nin eski kodunu ve adayı arayüzle de arayüz olmadan da doğru gösterdi ve istediği mutasyonları kırmızıya çevirdi: stokun sıfırlanması çıkarılmış, engelleyici bir açma, türün denetimi, `told` ve `#![feature]` iletisi. Bir mutasyon yeşil kalır: özel dosya olarak sayılan bir bağlantı, çünkü hiçbir test arayüzün arkasında hiçbir yere götürmeyen bir bağlantıyı sormaz; böyle bir bağlantı orada 500 ile yanıtlanır. Crate'lerin hash'lerini tohumun dışında bırakan mutasyonu eşdeğerdir. Raporuna göre açık olanlar: açma ile stat arasındaki yarış yalnızca kodda okunmuştur; reddedilen bir dosyanın adı bir kez `pipe`, bir kez `sub/../pipe` olarak yazılır.

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı adayı iki kez çalıştırdı (`research/2026-12-21-0.1.28/mac-8cb73fa/`, `mac-d3e909d/`), ilk kez elle tutulan bir dışarıda bırakılan testler listesi olmadan ve `RUSTERPRET_TEST_SKIP` olmadan. `8cb73fa` üzerinde: yeniden derlenen bir crate iki yolda da ve workspace içinde cargo gibi yanıt verdi, listelenen 410 testin 340'ı tam olarak geçti, başlatıcısının daha önce dışarıda bıraktığı adlandırılmış boru içeren 8 testin 7'si geçti ve biri başarısız oldu: bir modülün yerindeki bir soket 500 ile yanıt verdi, bunu `d3e909d` düzeltir. `d3e909d` üzerinde: bu soket arayüz olmadan 3.76 ms'de ve arayüzle 3.72 ms'de 501 ile yanıt verdi ve modül geri geldikten sonra aynı sunucuda yeni değerle 200 ile; listelenen 411 testin 313'ü tam olarak geçti, 2'si `/proc` ile ilgili bir bölümü dışarıda bırakılarak, hiçbiri başarısız olmadı, 28'i yok sayıldı, 68'i seçimi tarafından bir gerekçeyle denetlenmeden bırakıldı, aralarında boru, soket ya da aygıt olan modüllerin testi de var; 815 dinleyicinin tümü o makineye atanan aralığın içinde kaldı. Arayüz olmadan adlandırılmış bir boru olan bir modül dosyası bir Mac'te denenmedi.

### 0.1.28'in yayını

2026-12-21'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.28` etiketiyle `bbc9418` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.28 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu. MCP Registry kaydı koordinatörün adımıdır.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-21-0.1.28/publication/`). Tek tek çalıştırmalar, ölçüm değil:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.28'i crates.io'dan boş bir dizine (`--root`) 19.4 saniyede kurdu, derleme 17.2 saniye. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.0 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve bir değişiklikten sonra `48`.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.27'yi içeren bir dizin için çalıştırıldığında onu 15.0 saniyede 0.1.28 ile değiştirdi. Öncesinde 0.1.27 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 16.0 saniye sonra yazdırdı, 0.1.28 de `42` sundu. 0.1.27'nin klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB) ve `rusterpret` 0.1.28'i 36.9 saniyede kurdu, derleme 15.0 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 17.6 saniye sürdü; komut `42` ve bir değişiklikten sonra `48` sundu.
- Deponun yeni bir klonu, `v0.1.28` etiketiyle `bbc9418` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 404 geçen ve 7 yok sayılan testle 164.1 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: adlandırılmış bir boruyu `include_str!` ile içine alan bir sayfa, arayüz olmadan 0.024 saniye sonra 501 ve dosyanın adıyla yanıtlandı.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile kurulan ve paketi `bbc9418` etiketi olan yayımlanmış 0.1.28'i denetledi (`research/2026-12-21-0.1.28/mac-published/`). Arayüzle ve arayüz olmadan ilk sayfa, değişikliği ve yerel bir crate'in değişikliği aynı süreçte cargo'nun yaptığı gibi `41`, `42` ve `43` yanıtını verdi. Yeniden derlenen bir crate'in testi, belgelerin testi ve kurucunun testi geçti. `RUSTERPRET_TEST_SKIP` olmadan ve elle tutulan bir test listesi olmadan: etiketin 411 testinden 315'i tamamen geçti, 2'si `/proc` ile ilgili bir bölümü dışarıda bırakılarak geçti, 28'i yok sayıldı, 66'sı kaynakları okunduktan sonra denetim makinesinin seçimiyle dışarıda bırakıldı ve hiçbiri başarısız olmadı; 841 dinleyicinin tümü o makineye ayrılan aralığın içinde kaldı. macOS'te denetlenmeyenler: boru, soket ya da aygıt olan modüllerin testi ve arayüz olmadan adlandırılmış boru olan bir modül dosyası. Dışarıda bırakılan 66 test bir sonraki çalıştırmanın konusudur: 55'i zaten bir tür taşıyor, 0.1.29 da diğer 11'ine bir tür veriyor.

### 0.1.28'deki hatalar ve öğrettikleri

- **Bellek hakkında bir tahmin, bir bulgu olarak yazıldı.** 20,000 hazırlıklık bir çalıştırmadan sonra 0.1.28 üzerindeki çalışma, 0.1.27'nin aynı platoya daha erken ulaştığını söyledi. Sırayla 100,000 hazırlık, bellek ayırıcının dördüncü bir arenasıyla daha yüksek bir plato gösterir. Kural: belleğin nerede durduğuna dair bir ifade, iki sürümün de sırayla durağanlaşacağı kadar uzun bir çalıştırma gerektirir.
- **Bir platformun hata numarası, bir dosya türünün testi olarak.** `ENXIO`, Linux'un bir soket için verdiğidir; Darwin başka bir numara verir. Kural: bir dosyanın türü, ona uygulanan bir işlemin nasıl başarısız olduğundan değil, dosyanın kendisinden okunur.

## 0.1.27 (2026-12-21)

0.1.27, yol haritasında hızın ve belleğin sürümüdür. İçindeki her değişiklik, alınmadan önce kendinden önceki sürüme karşı sırayla ölçüldü ve ölçümün taşımadığı iki kol dışarıda bırakıldı. Üç değişiklik içeride: bir analiz süreci, derleyici oturumunu sökmeden önce yanıt verir, sunucu tohumun kütüphane işlevlerini sayfa başına bir kez değil, analiz süreci başına bir kez tutar ve son analizin sökümü için bekleme sınırlıdır. Bunlarla birlikte eski bir zayıflığın düzeltilmesi gelir: cargo'nun bir yapılandırması, Rusterpret'ın ayarlarını başlattığı süreçlere aktarabiliyordu. Bir sayfa 0.1.26'daki gibi yanıt verir ve sunucunun çıktısı metnini ve sırasını korur.

### Bir analiz süreci, derleyici oturumunu sökmeden önce yanıt verir

Temiz bir analizden sonra worker hazırlanmış programı `after_analysis` içinden gönderir; derleyici küresel bağlamını bırakmadan, tanılamalarını bitirmeden ve iş parçacığını sonlandırmadan önce, ki bu her hazırlığın 0.6 ila 0.9 ms'sini alıyordu. Erken yanıtı yalnızca sayfa ortamın hiçbir değişkenini sormadığında, çeviri başarılı olduğunda, derleyici saklanmış hiçbir tanılama ve hiçbir hata ya da gecikmiş hata tutmadığında verir; aksi halde eskisi gibi yanıt verir. Tanılamaları kapanış sayılarıyla (`warning: 1 warning emitted`) yanıtı göndermeden önce yazdırır, böylece sunucunun çıktısı 0.1.26'nın metnine ve sırasına sahiptir; derleyicinin sökümde yazdıkları, kaynağına göre, yalnızca o sayının bir kez daha yazılması olabilir ve yazdırılmaz. Sökümden sonra worker bir kapanış yanıtı gönderir. Sunucu worker'ı hemen geri verir ve ona sonraki sayfasını vermeden önce o kapanış yanıtını okur; o sayfa, boruda bekleyeceği kadar bekler.

- **Sökümde sona eren bir worker başka hiçbir sayfaya bir hataya mal olmaz.** Kapanış yanıtı gelmezse ya da worker'ın vazgeçtiğini söylerse, sunucu onu sonlandırır, çıktısına `the analysis process ended after its last answer (<status>)` yazar ve başka birini alır ya da başlatır; sonraki sayfa her zamanki gibi sunulur.
- **Söküm için bekleme en fazla bir saniyedir** (`Worker::TEARDOWN`). Bitmeyen bir söküm artık sonraki sayfaya, hiçbir analiz sürecinin serbest kalmadığı mesajıyla bütün sınırına mal olmaz; süreç durdurulur, çıktı sökümü adlandırır ve sayfa yeni bir analiz süreci alır. `--analysis-limit 1` ile sayfa o beklemeden sonra yine de sınırın 503 yanıtına ulaşabilir. İlk adayın incelemesi tarafından bulundu.

### Sunucu tohumu analiz süreci başına bir kez tutar

Bir analiz süreci her sayfaya tohumundan, standart kütüphanenin yaklaşık 973 işlevinden başlar. 0.1.26'ya kadar bunların hepsini kendisi için yeni olan her sayfayla gönderiyordu ve sunucu onları her sayfa için kendi işlevleri olarak, derinlemesine kopyalanmış halde tutuyordu, sayfa başına yaklaşık 2.2 MiB; bir sayfa kütüphanenin bir işleviyle büyüdüğünde sunucu hepsini yeniden kopyalıyordu. Bir analiz süreci 16 sayfanın stokunu tutar, bu yüzden sırayla daha fazla sayfayla her hazırlık tohumu yeniden gönderiyordu. Artık sunucu her analiz sürecinin tohumunu bir kez tutar; tohum o sürece numarasıyla ve uzunluğundan ve işlevlerinin adları, çerçeveleri, parametreleri, sonuçları ve kod uzunlukları üzerinden bir hash'ten oluşan bir mühürle bağlıdır, sunucu bu mührü tohumu aldığında kendisi yeniden hesaplar. Bir sayfa yalnızca tohumun ötesine geçeni gönderir, süreç için yeni olduğunda ya da onun stokundan itildiğinde de, ve bir çağrının işlevini bulma biçimi değişmedi. Sunucunun tuttuklarına uymayan bir program alınmaz: sunucu onu unutur, `did not fit those the server holds` yazar ve aynı süreçten bir kez daha her şeyi ister; o da uymazsa sayfa bir 503 alır ve süreç sonlandırılır. Testler için hook'lar, kapının örneğine göre, yeni bir sürecin hangi tohumu aldığına ve bir stokun ne kadar büyüyebileceğine karar verir; yalnızca sunucunun kendisi onlarla başlatıldığında çalışırlar.

### Güvenlik ve doğruluk: bir projenin yapılandırmasından Rusterpret ayarları, yayımlandığı haliyle sürümlerde

Bu sürümün hook'ları test edilirken bulundu ve kurulduğu haliyle 0.1.26 ile gösterildi; koda göre 0.1.20'den beri, cargo'nun bir sayfaya verdiği ortamın analiz sürecine aktarıldığı yerde. Arayüz olmadan, proje için geçerli olan bir cargo yapılandırması, örneğin sunulan klasörde ya da onun üstünde `.cargo/config.toml`, `[env]` altında Rusterpret'ın ayarlarını koyabiliyordu: testlerin kapısının adresini anahtarlarından biriyle, ve analiz süreci ile bir crate'in derleyicisi o adrese bağlanıp her analizde sınıra kadar bekliyordu (30 s sonra 503); `RUSTERPRET_TARGET`, ve sayfa başka bir hedef için analiz ediliyordu; cargo'nun çağırdığı sarmalayıcının anahtarları, ve sarmalayıcı arayüzün arkasındaymış gibi ya da kendine ait başka klasörlerle çalışıyordu. Başka bir yerden klonlanan bir proje yapılandırmasını beraberinde getirir. Arayüzün arkasında `[env]` zaten reddediliyordu. Artık `[env]` altında `RUSTERPRET_` ile başlayan bir ad koyan bir cargo yapılandırması, `force = true` ile ya da onsuz, 501 ve adla, `a name reserved for Rusterpret`, arayüzle de arayüz olmadan da, cargo projeyi denetlemeden önce reddedilir. Bunun altında Rusterpret'ın her ayarı yalnızca boş olmadığında geçerlidir, sunucu onları cargo için kendisi koyar, kendi değerini ya da boş bir değeri, ve analiz süreci onları yalnızca sunucudan alır.

### Bedeli ve açık kalanlar

- **Bir sayfanın analiz süreci ara sıra bir iş parçacığını daha düşük bir saat hızında tutar.** Ölçümlerin Ryzen 9 3950X'inde, `schedutil` governor'ıyla, derleyicinin bir analiz için başlattığı yeni iş parçacığı bazen 4.3 GHz yerine 2.2 ila 2.4 GHz'deki bir çekirdeğe düşer ve orada kalır; 190 satırlık bir sayfa için yaklaşık 4.5 ms daha uzun. Yanıt sökümden önce çıktığından beri daha sık olur; nedeni bulunamadı.
- **Çok dosyalı bir crate ile ilk başlatma** `base64` (21 dosya) için 0.1.25'e göre 12 ila 15 ms daha uzun sürer; bu, 0.1.26'dan beri onu Rusterpret'ın kendine ait bir sürecinde derlemenin bedelidir. Başka bir bellek ayırıcı bunun yarısını kapatır ve bir kaydetmeden sonraki isteği yavaşlatır; kalır.
- **Bitmeyen bir söküm sonraki sayfaya yaklaşık bir saniyeye** ve yeni bir analiz sürecine mal olur.
- **Dört sayfada dört istemci, analiz süreçlerinde daha fazla bellek tutar,** 20,000 hazırlıktan sonra yaklaşık yüzde 15, kısmen yeniden düşen yaklaşık 19 MiB'lık adımlarla; nedeni bulunamadı.
- **Her şeyi bir kez daha isteme yolunda,** hatası olmayan hiçbir analiz sürecinin ulaşmadığı, bir sayfanın uyarıları iki kez yazdırılır.
- 0.1.26'nın açık bıraktıkları açık kalır: adlandırılmış boru, bir crate'in bayat `description` değeri, `#![feature]` hakkındaki mesaj.

### Ölçüldükten sonra dışarıda bırakılanlar

- **Analiz başına tek bir kanonik yol ve bir crate'in yükleyicisinde hiç işaret olmaması:** 0.1.26 ile sırayla ölçülebilir bir kazanç yok.
- **Bir laboratuvar kopyasında ölçülen başka bir bellek ayırıcı (jemalloc):** bir crate'in derleyicisi `strsim` için gerçeği kadar hızlı ve `base64` için yolun yarısında, analiz süreci yüzde 47 daha az bellekle, ve bir kaydetmeden sonraki istek 1.5 ila 1.8 ms daha yavaş.
- **Belirli sayıda analizden sonra ya da bir boyuttan itibaren yeni bir analiz süreci:** analiz süreci 3,000 hazırlık boyunca büyümez, bu yüzden yaklaşık 11 MiB geri verir ve sonraki isteği soğuk bir istek yapardı.
- **glibc'nin bellek ayırıcısının ayarları:** bellek tasarrufu sağlayan her biri, 24 sayfayla bir kaydetmeden sonraki isteği 1 ila 6 ms yavaşlattı.

### 0.1.27'nin adaylarında incelemenin buldukları

Ekipten kodu yazmamış bir ajan `8301d98` durumunu, onun `6480c9c` farkını, ardından `6992aa6` durumunu ve onun `3da49fa` farkını denetledi (`review-0.1.27` dalı, `research/2026-12-21-0.1.27-review/`):

- **F1, bitmeyen bir söküm başka bir sayfaya bütün sınırına mal oluyordu,** ilk adayda: sonraki istek kapanış yanıtını sahip olduğu bütün süre boyunca bekledi ve ardından `no analysis process became free` aldı. `6480c9c` içinde bir saniyelik sınırla ve sökümü adlandıran bir satırla kapatıldı.
- **Eşdeğer bir mutant:** `Frontend::answer` içinde bir sayfanın ortamın bir değişkenini sorup sormadığının denetimi hiçbir zaman tetiklenemezdi, çünkü derleme daha önce durur. Çıkarıldı.
- **F2, yaşayan bir analiz sürecinin tohumu itiliyordu,** ikinci adayda: ölü bulunan bir süreç tohumu bırakılmadan sonlandırılıyordu, ölü girdiler kalıyordu ve onların yerine en eskisi, hâlâ yaşayan bir sürecinki, bırakılıyordu. O sürecin sonraki sayfası için, yanlış hiçbir şey gönderilmemiş olsa da, çıktıda bir satırla her şey isteniyordu; yanıt doğruydu. `3da49fa` içinde kapatıldı: bir süreç nerede sonlandırılırsa tohum da gider.
- **F3, bir kez daha istenen bir sayfa, ilk yanıtının sökümü başarısız olduğunda bir 503 alıyordu,** ikinci adayda. `3da49fa` içinde kapatıldı: o yol her istek gibi en fazla bir saniye bekler ve ardından yeni bir süreç alır.
- Kodda okundu ve bırakıldı: bir kez daha isteme yolunda sayfanın uyarıları iki kez yazdırılır. Bir analiz sürecinde hata olmadan bu yola ulaşılmaz.

### 0.1.27'de henüz desteklenmeyenler

- `[env]` altında `RUSTERPRET_` ile başlayan bir ad koyan bir cargo yapılandırması reddedilir; bu tür adlar ayrılmıştır.
- `--analysis-limit 1` ile bitmeyen bir sökümün ardından gelen bir sayfa sınırın 503 yanıtına ulaşabilir.
- 0.1.26'nın listeledikleri.

### Testler

- Test takımında 402 test var; 0.1.26'da 389 vardı: 395 tanesi `quick` içinde çalışır ve yedisi orada eskisi gibi yok sayılır. Sökümden önceki yanıt için yeni olanlar: sunucunun bütün çıktısı, standart çıktı ve standart hata tek bir boruda, uyarılı bir sayfa ve uyarısız bir sayfa için, art arda iki istek, bir kaydetme ve iki istek daha, satır satır 0.1.26'nınkiyle aynı, ki test yayımlandığı haliyle 0.1.26 ile geçer; kapının yanıtından sonra `abort` ile ve bir panikle sonlandırdığı bir analiz süreci, ardından sonraki isteği yeni bir süreç sunar; ve kapının hiç bitmesine izin vermediği bir söküm, ardından başka bir sayfa yaklaşık bir saniye içinde yanıt verir ve çıktı sökümü adlandırır.
- Tohum için yeni olanlar: üç turda 20 sayfa, bir analiz sürecinin tuttuğundan fazla, arayüz olmadan ve arayüzle, her yanıt yerel olarak çalıştırılan aynı dosyayla karşılaştırılarak ve tohum bir kez gönderilerek; farklı tohumlu iki analiz süreci, her biri bir kez gönderilen ve hiç karışmayan; sunucunun kendisi için tutmadığı bir tohuma karşı gönderen ve bir kez daha her şeyi istenen bir süreç; tohumunu değiştiren ve bunu söyleyen, bir daha hiç istenmeyen bir süreç; mührü işlevlerine uymayan, hiç alınmayan bir tohum; tohum olmadan yeniden başlayan bir stok; diğer beşi dışarıdan öldürülürken yaşayan bir sürecin tohumu; ve ilk sökümü çöken ya da asılı kalan, bir kez daha istenen bir sayfa. 0.1.3'ün "bir analiz süreci için yeni olan bir sayfa tutulan her işlevi alır" ilkesini tutan testi, yeni sözleşmeyi yeni bir adla tutar.
- Ayarlar için yeni olanlar: yapılandırması `[env]` altında kapının adresini ve Rusterpret'ın dokuz ayarından birini koyan bir proje, `force = true` ile ve onsuz, arayüzle ve arayüz olmadan: iki adla 501, bağımlılıklar hazırlanmamış, kapıyla hiçbir temas yok; yalnızca ayrılmış adlar gibi başlayan bir ad projenin olarak kalır. Yayımlandığı haliyle 0.1.26 ile ilk durum bir 503 için 30 s bekler.
- Bir test, toolchain'in yolunu çalışma klasöründe `rustc` komutuna soruyordu ve bu yüzden nereden başlatıldığına bağlıydı; artık deponun klasöründe sorar.
- Yeni kodun mutasyonları (`research/2026-12-21-0.1.27/seed/mutate-seed.py` ve inceleyeninkiler `research/2026-12-21-0.1.27-review/` içinde): geliştiricinin altısından beşi bir testi kırmızıya çevirir. Altıncısı ve inceleyenin ikisi yeşildir: ayrılmış adların reddinin arkasındaki ikinci katmanı çıkarırlar, o ret var olduğundan beri hiçbir test bu katmana ulaşmaz. Katman bir önlem olarak kalır ve bir testle kapsanmaz.

### Ölçülenler

`measure.py` betiğinin her aşaması, crates.io'dan kurulduğu haliyle 0.1.26'ya karşı, `3da49fa` programı üzerinde, bir AMD Ryzen 9 3950X üzerinde çalıştı; her değişiklik alınmadan önce sırayla ölçüldü. Tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Bir düzenlemeden sonraki istek medyanda 0.4 ila 1.3 ms daha hızlıdır:** 0.1.26'nın 6.515 ila 6.869 ms sürdüğü yerde 7 satır için 6.123 ila 6.320 ms ve 36.825 ila 37.214 ms'nin yanında 196 satır için 35.560 ila 35.962 ms, her biri üç çalıştırma. Bir geliştirici okurken olduğu gibi her kaydetmeden önce bir duraklamayla sırayla ölçüldüğünde, 190 satırın p95 değeri yaklaşık 19.1'den 12.7 ms'ye düştü.
- **Bir analiz süreci için yeni olan bir sayfa,** 19.0 ms sürdüğü yerde medyanda 15.1 ms'de yanıtlanır ve sırayla kaydedilen 24 sayfayla bir hazırlık 16.9 ila 17.9 ms'nin yanında 13.3 ila 15.3 ms sürer; tek bir sayfayla hiçbir şey değişmez.
- **Sunucu çok sayfayla belleğin sekizde birini tutar:** sırayla kaydedilen 24 sayfayla, 0.1.26'nın 60.4 ila 110.0 MiB tuttuğu yerde 9.8 ila 13.0 MiB anonim bellek; her biri iki kez düzenlenen 24 sayfadan sonra 82.7 MiB'nin yanında 43.4 MiB.
- **Dört sayfada dört istemci analiz süreçlerinde daha fazla bellek tutar:** 0.1.26'nın aynı çalıştırmada 279.0 MiB tuttuğu yerde 20,000 hazırlıktan sonra 322.1 MiB anonim bellek, her seferinde tek bir süreçte yaklaşık 19 MiB'lık adımlarla; 100,000 boyunca 277.4 ile 387.8 MiB arasında. Nedeni bulunamadı.
- **Bitmeyen bir sökümden sonraki bir sayfa** 1,039 ila 1,056 ms sonra yanıt verir.
- Apple M5 Max'li bir Mac'te sırayla yapılan ölçümün her satırında medyan daha düşüktür, yeni bir sayfanın ilk isteği 8.06 → 6.68 ms ve sırayla 24 sayfa 8.54 → 7.07 ms, ve sunucu 0.1.26'nın 86.0 ila 87.2 MiB tuttuğu yerde 34.8 ila 34.9 MiB tutar. Duraklamasız 190 satırın p95 değeri orada daha yüksektir, 5.23 → 5.59 ms.
- **Bir kez görülen ve bir daha görülmeyen:** 1,800 istek arasında 315 ms'lik bir istek, 3,600 istek daha boyunca yinelenmedi.
- **Program 41,688 bayt daha büyüktür:** kurulduğu haliyle 0.1.26 için 2,610,768 baytın yanında 2,652,456 bayt.

### 0.1.27'nin doğrulanması

`testctl.py full`, yalıtılmış bir kopyada `18eaea5` üzerinde geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun format ve lint denetimi, 7'si yok sayılan 395 test, playground sayfası, ikisi önceden olduğu gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797830907 tohumuyla 20,000 turluk derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing (hiçbirinde bütçe içinde bir şey bulunmadı), soğuk başlatma ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlananlar: makinede kurulu olmayan referans istemciyle denetim (programlar için arayüz değişmedi) ile denetleyecek bir şeyi olmayan Miri ve Loom. Eksik kalan: hiçbir şey. Ayrılmış adların reddinden önceki `dd65886` üzerindeki önceki bir çalıştırma da geçti. `18eaea5`'ten sonraki commit'ler belgeleri ve kayıtları değiştirir; program `3da49fa`'nınkidir. README komutları `786a9b9`'un release derlemesinde çalıştı (`research/2026-12-21-0.1.27/readme/`).

Ekipten kodu yazmamış bir ajan adayları iki turda denetledi (`review-0.1.27` dalı, `research/2026-12-21-0.1.27-review/`) ve önce `6480c9c`, ardından `3da49fa` durumunun yayımlanmasını söyledi; bulguları yukarıdadır. Tutanlar: geliştiricinin on bir durumunda ve kendi durumlarında 0.1.26'nın ve adayın HTTP ve arayüz üzerinden yanıtları, bir paniğin metnindeki bir iş parçacığının numarası dışında aynı; sunucunun çıktısı, metin ve sıra olarak; bir analiz sürecine yanıtı ile sökümünün sonu arasında gönderilen sinyaller ve her yanıttan sonra bir abort ile 360 isteklik bir fırtına; 2. turda, aralarında 0, 150,000, 300,000 ve 500,000 bayta sınırlanmış stokların bulunduğu altı kolda 485 yanıt, 0.1.26'dan hiçbir fark olmadan; ve denediği her varyantta ayrılmış adların reddi. Takımı `3da49fa` üzerinde 395 geçen ve 7 yok sayılan testle çalıştırdı. Raporuna göre açık olanlar, kendi sözleriyle: "Zaman ya da bellek ölçümü yok. Başarısız olan ya da yavaş olan cargo config get denenmedi. 501'in arkasındaki ikinci katmanın (M5, O5, O6) testi yok. Mixed yolunda bir sayfanın uyarıları iki kez yazdırılır (okundu, çalıştırılmadı; geliştirici bunu changelog'da adlandırıyor). Mac, debugger'ındır." O rapordan sonra geliştirici başarısız olan `cargo config get` durumunu denedi (`research/2026-12-21-0.1.27/seed/config/`): Rusterpret sabitlenmiş toolchain'in cargo'sunu yoluyla başlatır, bu yüzden `PATH` içindeki bir yedek hiçbir zaman çalışmaz, ve cargo'nun okuyamadığı bir yapılandırma dosyası hiçbir şey hazırlanmadan bir 500 ile biter; orada asılı kalan bir cargo çalıştırılmadı. Ayrılmış adların reddinin arkasındaki ikinci katman bir testle kapsanmaz.

İnceleyenin bir gözlemi sonradan açıklandı: bir test, mutant derlemelerinin her birinde, mutasyonun ona dokunamadığı yerlerde de başarısız oldu. Test toolchain'i çalışma klasöründe `rustc` komutuna soruyordu ve mutantlar deponun dışında başlatılmıştı, orada `rustc` başka bir toolchain'dir; değiştirilmemiş derleme de oradan aynı şekilde başarısız olur. Bir analiz sürecinin tohumunu tuttuğu dosyanın anahtarı programın baytları üzerinden bir hash'tir, bu yüzden aynı sürüm numarasına sahip iki program o dosyayı hiçbir zaman paylaşmaz: kendilerini 0.1.26 olarak adlandıran üç program tek bir önbellekte üç dosya yazdı (`research/2026-12-21-0.1.27/seed/key.txt`).

Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı üç denetim çalıştırdı (`research/2026-12-21-0.1.27/mac-6480c9c/`, `mac-6992aa6/`, `mac-3da49fa/`). `6480c9c` üzerinde: erken yanıtın iki testi, cargo ve 0.1.26'nın verdiği gibi 56 yanıt, önce eksik olup sonra oluşturulan bir modül dosyası aynı süreçte önce 500, sonra 200 yanıtını verdi, ve takım, listelenen 392 testten 271'i tümüyle geçerek. `6992aa6` üzerinde: cargo gibi 40 yanıt, dokuz yeni test tek tek, ve crates.io'dan kurulduğu haliyle 0.1.26'ya karşı sırayla yapılan, benchmark'larda yer alan ölçüm; takımı çalıştırması bir kabul sayılmaz, çünkü testlerin portlarını o makineye verilen aralığın içinde tutan başlatıcı `/bin/bash` üzerinden geçerken kayboldu ve iki yardımcı aralığın dışında dinledi. `3da49fa` üzerinde: 780 dinleyicinin her biri aralığın içindeyken yeniden takım: 402 listelendi, 281'i tümüyle geçti, 1'i bir kısmı dışarıda bırakılarak geçti, 2'si `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, 28'i yok sayıldı, 90'ı denetim makinesinin kuralları gereği dışarıda bırakıldı, hiçbiri başarısız olmadı; ve farkın iki testi geçti. Son durum `3da49fa` sonrasında bir testin oracle'ını değiştirir ve bir Mac'te çalıştırılmadı.

### 0.1.27'nin yayını

2026-12-21'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.27` etiketiyle `355c065` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.27 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce `main` ve etiket gönderildi ve sunucudan geri okundu. Release commit'inin ağacı `c20f006` commit'inin ağacıdır; `quick` etiketten önce bunun üzerinde eksiksiz çalıştı, 395 test geçti ve 7'si yok sayıldı; `full` ise ondan yalnızca belgelerde ayrılan `18eaea5` üzerinde çalıştı.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-21-0.1.27/publication/`). AIDE'nin günlük denetimi bütün bu süre boyunca diski okudu, bu yüzden süreler tek tek çalıştırmalardır, ölçüm değildir:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.27'yi crates.io'dan boş bir dizine (`--root`) 17.1 saniyede kurdu, derleme 15.4 saniye; başladığında yük 5.6 idi. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.2 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,652,520 bayttır, checkout'taki derlemeden 64 fazla; bu incelenmedi.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.26'yı içeren bir dizin için çalıştırıldığında onu 15.8 saniyede 0.1.27 ile değiştirdi, derleme 15.0 saniye. Öncesinde 0.1.26 `hello.rs` dosyasını `42` ile sundu; sonrasında ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.6 saniye sonra yazdırdı, 0.1.27 de `42` sundu. 0.1.26'nın klasörü önbellek klasöründe yenisinin yanında kaldı, her biri 101 MB.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, ardından standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB), ardından `rusterpret` 0.1.27'yi toplam 76.3 saniyede kurdu, derleme 28.5 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 52.2 saniye sürdü, oysa aynı adım 0.1.26'da 18.0 saniye sürmüştü; toolchain, AIDE'nin okuduğu diske henüz yazılmıştı ve nedeni incelenmedi. `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,656,616 bayttır.
- Deponun yeni bir klonu, `v0.1.27` etiketiyle `355c065` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 395 geçen ve 7 yok sayılan testle 189.0 saniyede geçti.
- Bu sürümde yeni olan, kurulan komutla: cargo yapılandırması `[env]` altında `RUSTERPRET_TARGET` koyan bir proje ve `RUSTERPRET_GATE_STOCK` değerini `force = true` ile koyan bir başkası, arayüz olmadan 501 ve ayrılmış adla yanıtlandı; kendine ait bir ad koyan bir proje 200 ile yanıtlandı. `--api` ile üçü de orada eskiden beri geçerli olan `[env]` için 501'i aldı. Analiz süreci için yeni olan yirmi sayfa art arda hazırlandı ve tohumun kütüphane işlevlerini yalnızca ilki gönderdi: 1,002 işlev, diğerlerinin her birinde ise 29.
- Yayımlandıktan sonra eklendi: `RUSTERPRET_REFERENCE` o çalıştırma için ayarlanmadığından `full`'un atladığı `mcp-client` alanı, 2026-12-21'de saat 07:28'de yayımlanmış 0.1.27'ye karşı TypeScript SDK 1.32.2 ile çalıştı: iki taşıma yolunun her birinde 36 denetim, hepsi geçti (`research/2026-12-21-0.1.27/publication/mcp-client.txt`). SDK kaybolmamıştı: önceki çalıştırmalar bu değişkende başka bir iş parçacığının klasörünü veriyordu, bu çalıştırma ise onu ayarlamadı.
- Yayımlandıktan sonra eklendi: Rust'sız bir makinede kurulum, AIDE bittikten sonra 2026-12-21'de saat 09:12'de yeniden çalıştı; başka hiçbir süreç bir işlemcinin yüzde 16'sının üzerinde değildi ve yük önceki çalıştırmadan düşerek 4.0'dı (`publication/bare-quiet.txt`). 40.6 saniye sürdü, derleme 15.9 saniye, ilk başlatma 18.2 saniye; 0.1.26'daki gibi (18.0 saniye). Yukarıdaki 52.2 saniye AIDE'nin okuduğu diske aittir. Orada kurulan komut 2,656,792 bayttır.
- Yayımlandıktan sonra eklendi: Apple M5 Max'li bir Mac'te (macOS 27.3) "Rusterpret Debugger" ajanı, crates.io'dan `--locked` ile kurulan ve paketi `355c065` etiketi olan yayımlanmış 0.1.27'yi denetledi (`research/2026-12-21-0.1.27/mac-published/`). Testlerin her dinleyicisi o makineye ayrılan aralıkta olmak üzere: etiketin 402 testinden 281'i tamamen geçti (aralarında tek tek 13 yeni test ve belgelerin testi), 1'i bir bölümü dışarıda bırakılarak geçti, 2'si `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, 28'i yok sayıldı ve 90'ı denetim makinesinin kurallarıyla dışarıda bırakıldı, hiçbiri başarısız olmadı. 36 yanıt arayüzle ve arayüz olmadan cargo ile uyuştu, bir sayfa aynı süreçte bir değişiklikten sonra önce `20` sonra `31` yanıtını verdi, eksik bir modül dosyası E0583 verdi ve oluşturulduktan sonraki istek yanıtlandı, uyarılar eksiksiz ve sırasıyla geldi.
- MCP Registry koordinatörün adımıdır: 2026-12-21'de saat 07:30'da 0.1.27 orada kayıtlı değildi; kayıtlı olduğunda bu kaydedilir.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.27'deki hatalar ve öğrettikleri

- **On başlatma aykırı değerler hakkında hiçbir şey söylemez.** 0.1.26'nın benchmark'ları, `Cargo.toml` değişikliğinden sonraki üç yavaş hazırlık için 0.1.25'in "on başlatması arasında böyle bir başlatma yoktur" diyordu. Sırayla ölçüldüğünde iki sürümde de bunlar var; makineye aittirler. Kural: iki sürüm arasındaki bir fark yalnızca sırayla yapılan bir ölçümden ifade edilir.
- **Sınadığı şeyi hiçbir zaman tetiklemeyen bir test.** F3 testinin ilk biçimi hatayı kapının ilk olayında gerçekleşmiş olarak işaretledi, bu yüzden abort hiç gönderilmedi ve test hatalı kodda geçti. Düzeltmeden önceki programa karşı çalıştırma bunu gösterdi. Kural: bir hata için yeni bir test, hatayı içeren programa karşı bir kez çalışır ve orada hatanın kendi mesajıyla başarısız olmalıdır.
- **Kimsenin göremediği bir katman, bir test onu gösterene kadar tutuldu.** Tohumun iki denetimi mutasyon altında yeşil kaldı, çünkü her birinin arkasında başka bir denetim duruyordu. Her biri öteki katmanı kapatan bir hook ve kendine ait bir test aldı.

## 0.1.26 (2026-12-20)

0.1.26, 0.1.24 ve 0.1.25'in ilk açık nokta olarak adlandırdığını kapatır: arayüzün arkasında bir crate, kullanıcının okuyabildiği her dosyayı okuyan gerçek derleyici tarafından derleniyordu. Artık orada bir crate'i Rusterpret kendisi derler, kendine ait bir süreçte, yalnızca o crate'in klasörünün dosyalarından. Bununla birlikte arayüzün arkasında üç küçük şey gelir: bir crate artık her hazırlıkta yeniden derlenmez, bir programın çalışma zamanında yazdığı metin artık değiştirilmez ve bir sayfa hiçbir dosyayı mutlak bir yolla içine almaz. Arayüz olmadan hiçbir şey değişmedi: orada bir sayfa 0.1.25'teki gibi bayt bayt yanıt verir ve bir crate, cargo'nun yaptığı gibi gerçek derleyici tarafından derlenir.

### Arayüzün arkasında bir crate Rusterpret'ın içinde derlenir

- **Sarmalayıcı artık derleyiciye dönüşmez.** Bir crate için, yani projenin üyesi olmayan bir birim için, cargo'nun çağırdığı sarmalayıcı Rusterpret'ın kendisini 0.1.24'ün boşaltılmış ortamıyla ve fazladan hiçbir değişken olmadan bir kez daha başlatır ve bu süreç, içinde taşıdığı derleyiciyi cargo'nun argümanlarıyla ve crate'in klasörüne bağlı bir yükleyiciyle çalıştırır. Yükleyici, o klasörün altındaki dosyaları, dışarı götüren hiçbir bağlantıyı izlemeyen bir dolaşmayla, ve standart kütüphanenin kaynaklarını dışarı verir; diğer her dosya için derleyici 0.1.25'in reddini alır. Derleyicinin yazdıklarını, meta verileri ve cargo için notları, eskisi gibi cargo'nun ona söylediği yere yazar.
- **Bir dosyayı manifestinin yoluyla içine alan bir crate yeniden derlenir:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))`. Crate 0.1.24'ten beri bu yol için bir yer tutucu taşır ve yükleyici artık dosyayı onun arkasında bulur; derleyicinin içine alan dosyanın klasörünü yer tutucunun önüne koyduğu yerde de. Bir sayfa ve yerel bir kütüphane için bu, 0.1.24'ün adlandırdığı sınırı kaldırır: sunulan klasörün altındaki bir dosya, yer tutucusunun arkasındaki bir crate'e, içindeki bir dosyanın ulaştığı gibi ulaşır.
- **Hiçbir zaman almadığı bir değişkeni soran bir crate yeniden derlenmez.** Bir crate'te `option_env!("HOME")`, `PATH`, `TMPDIR` ya da `CARGO_HOME` varken 0.1.24 ve 0.1.25 o crate'i ve üstündeki her crate'i arayüzün arkasında her hazırlıkta derliyordu, çünkü derleyici cargo için değişkenin ayarlı olmadığını not ediyordu ve cargo'da o değişken vardır. Rusterpret'ın içindeki derleyici, değişken kendisine verilenlerden (`CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` ve manifestin iki yolu) hiçbiri olmadığında böyle bir notu çıkarır; değeri olan bir not ve bu adlardan biri için bir not kalır, bu yüzden `description` değeri değişen bir crate, `CARGO_PKG_DESCRIPTION` sorduğunda yeniden derlenir. Sayfa, sunucu yeniden başlayana kadar eski değerle yanıt verir; arayüzle de arayüz olmadan da, 0.1.25'te de aynı şekilde. Bu açık bir iştir.

### Güvenlik ve doğruluk: bir crate'in arayüzün arkasında okudukları, yayımlandığı haliyle sürümlerde

0.1.24'ün bağımsız incelemesi tarafından bulundu ve orada kurulduğu haliyle 0.1.23 ve 0.1.24 ile gösterildi; yani 0.1.15'ten beri, ve bu sürümün testleriyle kurulduğu haliyle 0.1.25 ile yeniden gösterildi. Arayüzün arkasında cargo home'un ya da yapılandırılmış bir kaynağın bir crate'i, `include_str!` ya da `include_bytes!` ve mutlak bir yol ya da `..` ile, derleyicinin komut satırını gerçek yollarla, `/proc` üzerinden sunucunun ortamını sırlarıyla ve arayüzün token'ıyla, cargo home içindeki bir kimlik bilgileri dosyasını ve `/etc/hostname` dosyasını içine alıyordu ve sayfa değeri soran herkese veriyordu. Bunun için yazılmış bir crate gerekiyordu; arayüzün arkasındaki bir programın kaynağa böyle bir crate getirebileceği bilinen bir yol yoktu. Artık bunların her biri derlenmez, sayfa 500 yanıtını verir ve dosyanın hiçbir baytı bir yanıtta ya da günlükte bulunmaz; yanıt, dosya orada olsa da olmasa da aynıdır.

### Arayüzün arkasında bir programın çalışma zamanındaki metni artık değiştirilmez

0.1.23'ten beri yolların değiştirilmesi bir sayfanın yazdırdıkları ve bir çalışma zamanı hatasının metni üzerinden geçiyordu; cargo home'un, toolchain'in ya da önbellek klasörünün tahmin edilen bir yolunu yazdıran bir sayfa, tahminin doğru olduğu yerde yer tutucuyu geri alıyordu. 0.1.24'ten beri bir programın hiçbir değeri böyle bir yol tutmaz; bu yüzden bu değiştirme hiçbir şeyi gizlemiyor, yalnızca bir tahmini doğruluyordu. Artık bir sayfanın yazdırdıkları, bir çalışma zamanı hatasının metni ve onun `error.message` değeri, programın yazdığı gibi geri gelir; mesajın yolu adlandırdığı, reddedilen bir dosya erişiminde de: doğru bir tahmin ve yanlış bir tahmin `run`, bir `GET` ve günlük üzerinden aynı baytları verir. 0.1.24 envanterinin 60 durumu arayüzün arkasında hâlâ hiçbir gerçek yol tutmaz ve 64 satırı bayt bayt 0.1.25'tekilerdir.

### Arayüzün arkasında bir sayfa hiçbir dosyayı mutlak bir yolla içine almaz

Arayüz açıkken bir sayfa ve yerel bir kütüphane için bilerek yapılmış bir davranış değişikliği. Bunların her biri 0.1.18 ile 0.1.25 arasında çalışıyordu ve artık, çıkış yolunu adlandıran bir metinle reddedilir; her birinin testi tersine çevrildi:

- **Sunulan klasörün bir dosyasının mutlak yoluyla bir modül ya da bir `include!`,** `#[path = "/…/site/helper/part.rs"]`. Onu göreli bir yolla adlandır. Bu, 0.1.25'in açık bıraktığı noktayı kapatır: derleyici bildirilmemiş bir modülü bir dosyanın yanında, dosyanın taşıdığı adla arar ve mutlak olarak adlandırılmış bir dosyanın yanında sahibin bir bağlantısını sunulan klasörün dışına doğru izliyordu; bir klasöre giden bir bağlantı ve `..` üzerinden hedefinin iki klasör üstündeki herhangi bir ada kadar. Göreli olarak adlandırılmış bir dosyayı 0.1.25'in boş klasöründen arar ve hiçbir şey bulmaz.
- **Bir crate'in bir dosyası gerçek yoluyla,** `include!`, `#[path]`, `include_str!` ya da `include_bytes!` ile, yerel bir kütüphanede de. Onu yer tutucusuyla, `<cargo-home>/…` ya da `<outside>/…` ile adlandır; bu, projenin kullandığı crate'lere ulaşır. Cargo home'un gerçek bir yolunu deneyen bir sayfa, tahminin doğru olup olmadığını yanıttan öğreniyordu; artık doğru ve yanlış bir yol aynı reddi alır.
- **Sunulan klasörün dışındaki bir dosya mutlak bir yolla,** ve standart kütüphanenin bir kaynağının gerçek yoluyla `include_str!` ya da `include_bytes!` de bu reddi alır; var olan bir dosya için de olmayan bir dosya için de aynısını.
- Sunulan klasörün bir dosyasının mutlak yoluyla `include_str!` ve `include_bytes!` eskisi gibi çalışır.

Ret, dosya sistemine herhangi bir bakıştan önce, yolun yazıldığı haliyle verilir.

### Bedeli ve açık kalanlar

- **Bir tanılamanın metni hâlâ değiştirilir, bu yüzden içindeki tahmin edilen bir yol doğrulanır.** Toolchain'in, cargo home'un ya da önbellek klasörünün tahmin edilen bir yolunu bir `compile_error!` içine ya da derleyicinin bir hatanın yanında alıntıladığı bir satıra koyan bir sayfa, tahminin doğru olduğu yerde yer tutucuyu geri alır. Metnin değiştirilmesi gerekir, çünkü hazırlanmış standart kütüphane toolchain'in gerçek yolunu dosyalarının adları olarak taşır ve derleyici onları yazdırır. Açık durumu bir test tutar.
- **Toolchain'in yolu `include!` ya da `#[path]` ile doğrulanabilir;** standart kütüphanenin kaynaklarına giden tahmin edilmiş mutlak bir yolla, derleyicinin kendisi bir tanılama onları alıntıladığında bu kaynakları o yolla okur. İki noktanın tek bir kökü ve onları kapatmanın tek bir yolu vardır: dosyaları yer tutucuyla adlandırılan, arayüzün kapalı olduğu yerde gerçek yolun geri konduğu, hazırlanmış bir standart kütüphane. Bu, kütüphanenin nasıl hazırlandığını yeniden kurar ve kendine ait bir ölçüm ister; yol haritasında hız ve bellekten sonra yer alır.
- **Sunucunun sürecinin numarası bir program tarafından bilinir,** yerel olarak olduğu gibi: `std::process::id()` onu verir, kimsenin yakalamadığı bir paniğin metni de iş parçacığını adlandırır. Bu değiştirilmedi. Bir crate artık `/proc` okumadığından, arayüzün arkasında bu numarayla bir dosya okuyan bilinen hiçbir şey yoktur.
- **cargo'nun derlenmeyen bir crate hakkındaki mesajı sunucunun makinesinde kalır,** eskisi gibi; crate'in istediği bir dosyanın gerçek yolunu adlandırır.
- **Yazıldığı haliyle dosyalardan oluşan bir klasör olmayan bir kaynaktan, git'ten gelen bir crate,** ve bir build betiği ya da bir procedural macro eskisi gibi reddedilmeye devam eder.
- Sunulan klasörün yolu, 0.1.24'ün söylediği gibi, gizlenmez.

### 0.1.26'nın adaylarında incelemenin buldukları

Ekipten kodu yazmamış bir ajan `881fac0` durumunu, ardından `5d5ea17` durumuna kadarki farkı denetledi (`review-0.1.26` dalı, `research/2026-12-20-0.1.26-review/`) ve ilkinin değil, ikincisinin yayımlanmasını söyledi:

- **Bir hatanın mesajı tahmin edilen bir yolu hâlâ doğruluyordu,** ilk adayda: çalışma zamanında `<guess>/q.txt` okuyan bir sayfa, tahmin olarak gerçek cargo home ile, tek bir yanıtta gövdede kendi metnini, `error.message` içinde ise `<cargo-home>/q.txt` alıyordu. İlk biçim bir çalışma zamanı hatasını sınıfından tanıyordu, reddedilen bir dosya erişiminin ise başka bir sınıfı vardır. Kaynağın karar verdiği `5d5ea17` içinde kapatıldı; inceleyen ardından 12 işlem üzerinde doğru ve yanlış bir tahminden oluşan 96 çift çalıştırdı ve tahmin dışında aynı baytları buldu.
- **Bir crate `RUSTC_ICE` okuyordu;** ilk aday bu değişkeni derleyicisine veriyordu ve crate bu yüzden her hazırlıkta yeniden derleniyordu. Değişken kaldırıldı; önlemesi gereken dosyayı, derleyiciye giden bu yolun kurmadığı bir hook yazar.
- **Arayüzün 53 testinde bir mutasyon yeşil kaldı:** `/etc/<cargo-home>/vendor/…` gibi içinde bir yer tutucu bulunan mutlak bir yol crate'in dosyasına ulaşır ve bunu hiçbir test söylemiyordu. Artık bir test söyler.
- Bu sürümden değil, dolayısıyla 0.1.25'te de: bir crate'in klasöründe ya da sunulan klasörde adlandırılmış bir boru, bağımlılıkların hazırlanmasını kalıcı olarak durdurur; bir crate'in `description` değeri değiştikten sonra sayfa, sunucu yeniden başlayana kadar eskisiyle yanıt verir; `#![feature]` içeren bir crate, cargo'nun kararsız bir özelliğini isteyen bir manifest olarak bildirilir. Bunlar açık işlerdir.

### 0.1.26'da henüz desteklenmeyenler

- Arayüzün arkasında bir sayfa ve yerel bir kütüphane bir dosyayı mutlak bir yolla değil, göreli bir yolla ya da bir crate'in yer tutucusuyla içine alır.
- Arayüzün arkasında toolchain'in, cargo home'un ya da önbellek klasörünün tahmin edilen bir yolu bir tanılamanın metniyle, toolchain'in yolu da `include!` ya da `#[path]` ile doğrulanır.
- 0.1.25'in listeledikleri, ilk noktası olmadan.

### Testler

- Test takımında 389 test var; 0.1.25'te 385 vardı: 382 tanesi `quick` içinde çalışır ve yedisi orada eskisi gibi yok sayılır. Yeni olanlar: arayüzün arkasında klasörünün dışında kalanı içine alan bir crate, on durum (`/proc` üzerinden derleyicinin komut satırı ve ortamı, iki yazılışla, cargo home'un bir dosyası `..` ile ve yer tutucunun arkasında, `/etc/hostname`, bağımlılık olmayan bir crate yoluyla ve yer tutucunun arkasında, crate içinde dışarı götüren bir bağlantı ve ayrıştırıcı için metin olmayan bir dosya), her biri dosya varken ve yokken, bir `GET`, `describe` ve `run` yanıtının tamamı ve günlük karşılaştırılarak; kendi klasörünün bir dosyasını üç biçimde içine alan bir crate, arayüzle ve arayüz olmadan, `cargo run` yanında; kendisine bağlı bir crate'in altında `HOME`, `PATH` ve `TMPDIR` soran bir crate, sayfanın manifestinin iki değişikliği boyunca yeniden derlenmeyen, derleyicinin cargo için not ettikleri okunarak; ve bir sayfanın yazdırdıklarında, bir panikte, yanıtında ve okuduğu, sorguladığı ya da oluşturduğu bir dosyanın yolunda cargo home'un, toolchain'in ve önbellek klasörünün doğru ve yanlış bir tahmini, `include_str!`, `include_bytes!` ve `include!` içinde de bir crate'in yolunun.
- Davranış bilerek değiştiği için tersine çevrilenler: artık derlenen, bir dosyayı manifestinin yoluyla içine alan crate; artık reddedilen, sunulan klasörün mutlak yoluyla adlandırılan modül, bir crate'in bir dosyasını mutlak yoluyla içine alan yerel kütüphane, böyle bir dosyayı içine alan sayfa ve standart kütüphanenin bir kaynağının `include_bytes!` ile alınması; ve 0.1.25'in testinde, açık durumu tutan ve artık kapalı durumu tutan, bir bağlantının yanında mutlak bir yolla adlandırılan modül; bir klasöre giden bir bağlantı ve `..` üzerinden durum eklendi.
- Bir crate'in sınırının testi, 0.1.25'in iki testi gibi, Linux dışında yok sayılır.
- 0.1.25'te yük altında bir kez başarısız olan test, sormadan önce bağımlılıkları bekler; 3 s tutulan bir kapıyla eski biçim daha önceki gibi başarısız oldu, yenisi geçer.
- Yeni kodun mutasyonları, her biri oluşturulup on bir teste karşı çalıştırıldı (`research/2026-12-20-0.1.26/mutations.txt`): on, dokuzu kırmızı. Yeşil olan, bir crate'in derleyicisinin boş klasöre taşınıp taşınmaması, bir durumun ulaşabileceği hiçbir şeyi değiştirmez ve kodu çıkarıldı.
- 0.1.24'ün envanteri yeniden çalıştı (`research/2026-12-20-0.1.26/inventory.txt`): arayüzün arkasında hiçbir satır cargo home'u, toolchain'i ya da önbellek klasörünü tutmaz ve bir çalıştırmanın metni artık değiştirilmese de 64 satırın tümü 0.1.25 ile aynı baytlardır; arayüz olmadan 62 satırın 61'i aynıdır, farklı olan satır bir sürecin numarasını tutar. Çalışma zamanında 13 değerin daha yoklaması da, aralarında manifestin klasörü ile bir sayfanın, yerel bir kütüphanenin ve bir crate'in `file!()` değeri, standart kütüphanenin içinde üç panik, `current_dir`, `current_exe` ve `temp_dir` var, hiçbirini tutmaz (`research/2026-12-20-0.1.26/probes/`).

### Ölçülenler

Arayüzün arkasındaki analize ulaşan iki aşamada `measure.py` ile ve crate'li bir proje için iki betikle, bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir. Benchmark ve diğer aşamalar çalıştırılmadı.

- **Rusterpret'ın kendisinin derlediği bir crate, gerçek derleyicinin tuttuğu kadar tutar:** bir crate için dağılımın içinde aynı, daha büyük bir crate için iki uçta da 12 ila 15 ms fazla. Arayüzün arkasında, projeden hiçbir şey derlenmemişken, `strsim` 0.11.1 kullanan bir projenin bağımlılıklarının hazırlanması, kurulduğu haliyle 0.1.25'in 237 ila 266 ms sürdüğü yerde 246 ila 257 ms, 6,967 satırlık `base64` 0.22.1 ile 252 ila 273 ms'nin yanında 264 ila 288 ms sürer; program başına sırayla beş başlatma. `Cargo.toml` değiştikten sonra her projede on beş durumun on ikisinde, 0.1.25'teki gibi (98 ila 107 ms), 98 ila 105 ms sürer; her projenin bir başlatmasında art arda üç değişiklik 135, 432 ve 172 ms ile 130, 163 ve 133 ms sürdü ve onları neyin bozduğu bulunamadı.
- **`HOME` soran bir crate artık her başlatmada denetiminin bedelini ödetmez:** arayüzün arkasında ilkinden sonraki yedi başlatmada 99 ila 114 ms, 0.1.25'in 195 ila 416 ms sürdüğü yerde; arayüz olmadan 99 ila 103 ms'nin yanında 101 ila 102 ms. Tek geçiş.
- **Arayüz üzerinden** 0.1.26, 0.1.25 gibi tek başına ve üç çalıştırmayla, ondan üç buçuk saat sonra ölçüldü; sırayla yapılmış bir karşılaştırma yok. HTTP API üzerinden bir kaydetmeden sonraki istek, 8 satırlık bir sayfada 0.1.25'in geçişinin 7.078 ila 7.168 ms bulduğu yerde 7.237 ila 7.622 ms, 196 satırda 36.717 ila 37.361 ms bulduğu yerde 37.044 ila 37.541 ms sürer; her yolun en düşük medyanı 0.16 ila 0.65 ms daha yüksektir. Bunun programdan gelip gelmediği ölçülmedi; bu, 0.1.27'nin bir konusudur.
- **24 sayfayla bellek, 0.1.25 ile sırayla:** her sayfanın ikinci düzenlemesinden sonra sunucu ikisinde de 82.7 MiB, analiz süreci 137.4 MiB'nin yanında 133.8 MiB tutar.
- **Program, kurulduğu haliyle 0.1.25'ten 14,944 bayt daha büyüktür:** 2,595,656 baytın yanında 2,610,600 bayt.
- 0.1.26'nın hiçbir şeyi bir Mac'te ölçülmedi.

### 0.1.26'nın doğrulanması

`testctl.py full`, `f12c34e` üzerinde, yalıtılmış bir kopyada, referans istemcisiyle geçti (`research/2026-12-20-0.1.26/full-f12c34e.txt`). Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçimi ve lint'i, 7'si yok sayılan 382 test, playground'un sayfası, TypeScript SDK 1.32.2 ile denetim, ikisi eskisi gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797802453 tohumuyla 20,000 tur boyunca derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing, hiçbirinde bütçe içinde bir şey bulunmadı, 4 testle 530 s süren soğuk başlangıç ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmamış: hiçbir şey. Kurulu bir zamanlama yok. `c1611cb` üzerindeki ilk çalıştırma yalnızca bir testte, belgelerin testinde, iki alanda başarısız oldu, çünkü çevirilerin ikinci turu o commit'ten sonra geldi (`full-c1611cb.txt`); yukarıdaki çalıştırma, çevirileri içeren durumdakidir. README'nin komutları `611725d` release derlemesinde çalıştı (`research/2026-12-20-0.1.26/readme/`). Bütün bunlarda program `5d5ea17` programıdır: sonraki commit'ler testleri, belgeleri ve kayıtları değiştirir.

Ekipten kodu yazmamış bir ajan `881fac0` durumunu, ardından `5d5ea17` durumuna kadarki farkı denetledi (`review-0.1.26` dalı, `research/2026-12-20-0.1.26-review/`) ve `5d5ea17` durumunun yayımlanmasını söyledi; bulguları yukarıdadır. Arayüzün arkasında tutanlar: bir crate'in okuduklarının 172 durumu, sekiz yol çarpı yedi yazılış çarpı hedefin dört durumu, içeriksiz ve her durumda aynı baytlarla, ve aralarında `/proc/self/environ`, `/proc/<server>/environ`, `/etc/hostname`, `credentials.toml` ve başka bir crate bulunan sabit hedefler reddedildi; 0.1.25 ise bu durumların 30'unda içeriği veriyordu; sunucunun ve alt süreçlerinin başlattığı her program, `strace` ile kaydedildi, sır ve token yalnızca sunucunun ortamındaydı; bir sayfanın ve yerel bir kütüphanenin içine aldıklarının 90 grubu, her durumda aynı baytlarla; gerçek yol içermeyen 30 panik ve konum ile çalışma zamanında 25 değişken; üç başlatma ve iki değişiklik boyunca bir değişken için yeniden derlenen hiçbir crate; üç profilde `cargo run` yanında bir crate'in 76 durumu; arayüz olmadan 107 yanıtın 106'sı bayt bayt 0.1.25'inkiler, diğeri önbelleğin yolundaki sürüm numarasıyla farklı. `5d5ea17` üzerindeki 13 mutasyonundan on ikisi bir testi kırmızıya çevirdi; on üçüncüsünün artık bir testi var. Bütün takımı `cba37fd` üzerinde çalıştırdı: 382 geçti, 7 yok sayıldı. Bu ajanın denetlemedikleri: macOS ve sabitlenmiş olanın dışındaki her toolchain; crates.io'dan kurulduğu haliyle 0.1.25, çünkü etiketin bir derlemesiyle karşılaştırdı; bir kayıt düzenine sahip bir cargo home ve git'ten kaynaklar, çünkü bütün yoklamaları klasör kaynakları kullanır; bir bağlantının arkasındaki bir toolchain; Rusterpret'ın içinde derleyicinin gerçek bir iç hatası, yalnızca kaynakta okundu; derleyici çalışırken değiştirilen bir dosya, sabit bağlantılar, UTF-8 olmayan yollar; standart girdi üzerinden `rusterpret mcp`, playground ve ölçümler.

Apple Silicon'lu bir Mac'te (macOS 27.3) “Rusterpret Debugger” ajanı ilk aday `38c378e` durumunu savunmacı biçimde çalıştırdı (`research/2026-12-20-0.1.26/mac/`): manifestinin yoluyla bir dosyayı içine alan bir klasör kaynağı crate'i, önce boş bir önbellekten derlenip sonra yeniden kullanılarak, cargo gibi `42` yanıtını verdi; içindeki bir panik HTTP ve arayüz üzerinden, yerel Rust'ın metniyle, `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` olarak adlandırıldı; bir sayfa, bir modül, göreli bir `#[path]` ile adlandırılan bir modül ve yerel bir kütüphane, arayüzle ve arayüzsüz, aynı süreçte bir değişiklikten sonra `42` ve `43` yanıtını verdi; ve mutlak bir yolla adlandırılan bir modül, amaçlandığı gibi arayüzün arkasında reddedildi, arayüz olmadan çalıştı. 389 testten 278'i tümüyle geçti, 1'i bellek tepe değeri olmadan geçti, 2'si gövdesi dışarıda bırakılarak ok bildirdi, 28'i yok sayıldı ve 79'u denetim makinesinin kuralları gereği dışarıda bırakıldı; biri, belgelerin testi, çeviriler henüz o commit'te olmadığı için başarısız oldu. Bir Mac'te çalıştırılmayanlar: `5d5ea17` farkı, sunulan klasörün dışındaki bir dosya ya da durumlarıyla bir crate ve orada yok sayılan sınır testleri.

Yayından sonra eklendi: aynı ajan ardından yayımlanan 0.1.26'yı o Mac'te denetledi; crates.io'dan `--locked` ile kuruldu, paketi `7470c3c` etiketidir ve bu yüzden `5d5ea17` farkını içerir (`research/2026-12-20-0.1.26/mac-published/`). Bir değişiklikten önceki ve sonraki birer yanıttan oluşan dokuz çift `cargo run` ile örtüştü, arayüzle aynı süreçte `42` ve `43`. Manifestinin yoluyla bir dosyayı içine alan bir klasör kaynağı crate'i cargo gibi yanıt verdi; içindeki bir panik de yerel olarak olduğu gibi `<cargo-home>/vendor/macprobe-0.1.0/src/lib.rs:2:15` olarak adlandırıldı, bir `GET` için 500 durumuyla ve arayüzün yanıtının içinde. Bir sayfa, bir modül, göreli bir `#[path]` ile adlandırılan bir modül ve yerel bir kütüphane arayüzle de arayüz olmadan da geçti; mutlak bir yolla adlandırılan bir modül arayüzle reddedildi, arayüz olmadan çalıştı. Etiketin 389 testinden 279'u tam olarak geçti, 1'i `/proc` okuyan kısmı olmadan geçti, 2'si `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, hiçbiri başarısız olmadı, 28'i yok sayıldı ve 79'u denetim makinesinin kuralları gereği dışarıda bırakıldı; belgelerin testi geçti. Bir Mac'te hâlâ denetlenmeyen: bir crate'in ya da bir sayfanın bu savunmacı kapsamın ötesinde okudukları.

### 0.1.26'nın yayını

2026-12-20'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.26` etiketiyle `7470c3c` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.26 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce etiket ve `main` gönderildi ve sunucudan geri okundu.

Etiketten önce `quick`, hiçbir şey devralınmadan son durum üzerinde çalıştı: biçim ve lint geçti ve 382 test, 7'si yok sayılarak geçti; başka ajanlar derleme yaparken 12 yükte 285 s sürdü, bu da playground'un sayfası için 300 s'lik bütçeden 6 s bıraktı ve bu alan yarıda kesildi. İkinci bir çalıştırma geçen alanları devraldı ve playground'un sayfasını tek başına çalıştırdı; 7.8 s'de geçti.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-20-0.1.26/publication/`); bu sırada başka ajanlar makinede derleme yapıyordu:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.26'yı crates.io'dan boş bir dizine kurdu (`--root`). Toolchain zaten makinedeydi. Tüm çalıştırma 16.4 saniye, derleme 14.8 saniye sürdü; başladığında yük 1.8 idi. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.1 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,610,768 bayttır, checkout'taki derlemeden 168 fazla; bu incelenmedi.
- Bu sürümde yeni olan, kurulan komutla, klasör kaynağından bir crate içeren bir projede. `--api` ile: manifestinin yoluyla bir dosyayı içine alan bir crate, dosyayla birlikte 200 yanıtını verdi; cargo home'un `credentials.toml` dosyasını `..` ile içine alan bir crate ve `/proc/self/environ` dosyasını içine alan bir başkası 500 yanıtını verdi; ne o dosyanın satırı ne de sunucunun ortamındaki bir sır yanıtta ya da sunucunun çıktısında vardı. Aynı üçü `--api` olmadan: her biri 200, crate'in dosyasıyla, cargo home'un satırıyla ve sunucunun sırrıyla, gerçek derleyicinin onları derlediği gibi. Ve `--api` ile, cargo home'un doğru yolunu yazdıran ve yanıt olarak veren bir sayfa onu yazdığı haliyle geri aldı; yanlış bir yolu da öyle geri aldı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.25'i içeren bir dizin için çalıştırıldığında onu 15.5 saniyede 0.1.26 ile değiştirdi, derleme 14.2 saniye, 22.8 yükte. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.0 saniye sonra yazdırdı, `hello.rs` dosyasını `42` ile sundu. 0.1.25'in klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,610,768 bayttır.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB), ardından `rusterpret` 0.1.26'yı kurdu. Toplam 38.2 saniye, derleme için 14.9 saniye, 12.3 yükte. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 18.0 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,614,896 bayttır, boş bir dizine kurulandan 4,128 fazla; bu incelenmedi.
- Deponun yeni bir klonu, `v0.1.26` etiketiyle `7470c3c` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 382 geçen ve 7 yok sayılan testle 166.2 saniyede geçti. Bir kez çalıştı.
- Koordinatör yayımlanan durumu okudu: etiket `main` dalının ucudur, crate 0.1.26'dır, `server.json` hem en üstte hem pakette 0.1.26'yı adlandırır ve README `mcp-name: io.github.LEVOGNE/rusterpret` satırını içerir. MCP Registry güncellenmedi: 2026-12-20'de saat 23:30'da 0.1.16 ve 0.1.21'i listeliyordu; 0.1.22'den 0.1.26'ya kadar olanlar orada kayıtlı değil. Kayıt koordinatörün adımıdır ve orada olduğunda kaydedilir.
- Bu yazıldığında yayımlanan 0.1.26'nın hiçbir parçası bir Mac'te çalışmamıştı; ardından yapılan denetim “0.1.26'nın doğrulanması” bölümünün sonundadır.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.26'daki hatalar ve öğrettikleri

- **Bir reddin iki ifadesi vardı ve ifade durumu söylüyordu.** Mutlak yollar için kuralın ilk biçimi, bir crate'in klasörüne giden bir yola bir metinle, dışarıdaki diğer her yola başka bir metinle yanıt veriyordu; böylece metin doğru bir tahmini yanlış olandan ayırıyordu. Doğru ve yanlış bir tahmini karşılaştıran test bunu ilk çalıştığında buldu. Kural: bir yolun nereye götürdüğüne bağlı olan bir ret, yolun yazıldığı haliyle verilir ve kendi türündeki her yol için tek bir metne sahiptir.
- **Hiçbir şeyin gözlemleyemediği bir değişiklik kuruldu ve yeniden çıkarıldı.** Bir crate'in derleyicisi önce, bir sayfanın analizi gibi, 0.1.25'in boş klasörüne taşındı. cargo bir crate'in her dosyasını mutlak yoluyla adlandırır; bu yüzden derleyici orada çalışma klasöründen hiçbir şey aramaz ve taşıma olmadan yapılan mutasyon yeşil kaldı. Taşıma kaldırıldı.
- **Yanıtını koruyan bir sayfa, yeniden derlenmeyen bir crate olarak okundu.** Yeniden derlenmeyen crate'in testi, crate'in aldığı değişmiş bir değişkenin onu yeniden derlettiğini de tutacaktı. Geliştirici bir crate'in `description` değerini değiştirdi, sayfanın arayüzle de arayüz olmadan da eskisiyle yanıt verdiğini gördü ve cargo'nun böyle bir crate'i yeniden derlemediğini yazdı. İnceleyen dosyalara baktı: crate yeniden derlenir ve sayfa, sunucu yeniden başlayana kadar sahip olduğu crate'i korur. Test, derleyicinin cargo için not ettiklerini tutar; bayat yanıt açık bir iştir. Kural: bir testin bakmadığı şey, gördüğünden çıkarılmaz.

## 0.1.25 (2026-12-20)

0.1.25, arayüzün arkasındaki bir sayfanın bir crate olmadan kendiliğinden açtığı bir yolu kapatır: yükleyici bir sayfanın `include!` ya da `#[path]` ile adlandırdığı bir dosyayı reddettiğinde, derleyicinin ayrıştırıcısı o dosyayı kendiliğinden bir kez daha okuyor ve tanılamada ondan bir satır alıntılıyordu. Bu numaraya ayrılmış olan crate'ler üzerindeki çalışma başlarken derleyicinin kaynağında bulundu; Rusterpret'ın içindeki bir derleyicide kapalı tutulan crate'ler 0.1.26'ya, hız ve bellek 0.1.27'ye kayar. Arayüz olmadan hiçbir şey değişmedi: orada bir sayfa 0.1.24'teki gibi bayt bayt yanıt verir.

### Güvenlik ve doğruluk: derleyicinin arayüzün arkasında kendiliğinden okudukları, yayımlandığı haliyle sürümlerde

Kurulduğu haliyle 0.1.16, 0.1.20 ve 0.1.24 ile gösterildi (`research/2026-12-20-0.1.25/probes/`); koda göre bir dosyayı reddeden yükleyicinin geldiği 0.1.2'den beri böyle, daha eski sürümlerle çalıştırılmadı.

- **Sunulan klasörün dışındaki bir dosyanın bir satırı.** Dışarıdaki bir dosyayı mutlak yoluyla, `include!("/…/file")` ya da `#[path = "/…/file"] mod x;` ile adlandıran bir sayfa yükleyicinin reddini alıyordu, ardından ayrıştırıcı dosyayı kendisi okuyordu (yükleyicinin her hatasından sonra `std::fs::read`) ve dosya UTF-8 olmadığında satırını, öyle olmayan ilk bayta kadar, satırın numarası ve sütunla birlikte gövdede, `describe` içinde, `run` içinde ve `evaluate` içinde alıntılıyordu. Böyle her dosya için bir satır, ve onunla birlikte böyle bir dosyanın var olup olmadığı. Günlükte değil.
- **Sunucunun başlatıldığı klasör.** Ayrıştırıcı ve derleyicinin bir ipucu göreli bir yolu analiz sürecinin çalıştığı klasörden çözer ve bu, sunucunun başlatıldığı klasördü. Üstteki klasörden `rusterpret serve site --api` ile başlatılan bir sunucu, `include!("outside/bad.rs")` için üstteki klasörün o dosyasının satırını, `include!("outside/names/statemenx.rs")` için de “you might have meant to open `outside/names/statement.rs`” ipucunu, yani sunulmayan bir klasörün dosyalarının adlarını gösterdi. Sunucuyu sunulan klasörün kendisinde başlatan bununla yalnızca o klasör için karşılaştı.
- **Sahibin sunulan klasöre koyduğu bir bağlantı.** Kullanılan ve bildirilmeyen bir modül, derleyici dosyanın yanında `x.rs` bulduğunda “use `mod x`” ipucunu alır. Sunulan klasörden bu, dışarı götüren bir bağlantıyı buluyordu; böylece ipucu hedefinin var olup olmadığını söylüyordu. Sunulan klasörde başlatılan 0.1.24 ile gösterildi.
- **Verideki bir tanılamanın yeri.** 0.1.16'dan beri `diagnostics` ve `error.location` bir tanılamanın dosyasını adlandırır ve bu dosya, bir bağlantıyı izleyen `canonicalize` ile çözülüyordu. Sunulan klasörün içindeki, dışarıdaki bir klasöre giden bir bağlantı üzerinden adlandırılan bir dosya, `#[path = "a/dl/../../present.rs"]` örneğinde olduğu gibi, dışarıda ne bulunduğuna göre `present.rs` ya da `<outside>` olarak yerleştiriliyordu. Bağımsız inceleme tarafından bulundu, 0.1.24 ile gösterildi.

Artık, arayüzün arkasında:

- yükleyici ayrıştırıcıya hiçbir zaman bir hatayla yanıt vermez. Dışarı vermediği bir dosya için bir kaynak metin verir, `compile_error! { "rusterpret: …" }`; dosya var olsa da, eksik olsa da, bir klasör olsa da, metin olmasa da aynısını; böylece ayrıştırıcı hiçbir zaman kendiliğinden okumaz. `include_str!` ve `include_bytes!` için böyle ikinci bir okuma yoktur ve eskisi gibi yanıt verirler;
- analiz önbelleğin boş bir klasöründe, `locals` yanındaki `apart` içinde çalışır; böylece derleyici göreli bir yolla hiçbir şey bulmaz. Oluşturulamayan, içine girilemeyen ya da boş olmayan bir klasör hazırlığı 503 ve hiçbir yolu adlandırmayan nedeniyle bitirir, sonraki istek yeniden dener;
- bir tanılamanın yeri yalnızca adından oluşturulur, hiçbir zaman bir bağlantı izlenerek değil;
- bir reddin kapanış satırı, “It was not shown: …”, yolu çözüldüğü yerle değil, sayfanın yazdığı haliyle adlandırır.

Bir crate için ayrıştırıcı eskisi gibi okur, çünkü bir crate'i hâlâ gerçek derleyici derler; bkz. “Bedeli ve açık kalanlar”.

### Bedeli ve açık kalanlar

- **Reddedilen bir dosya hakkındaki bir tanılama o dosyayı satır 1, sütun 1 olarak adlandırır,** `compile_error!` satırıyla; önceden sayfanın satırını adlandırıyordu. Sunulan klasörün UTF-8 olmayan bir dosyası, derleyicinin alıntılayacağı satır olmadan, bozulduğu baytla adlandırılır: yerel olarak ve arayüz olmadan derleyici onu alıntılar.
- **“use `mod x`” ipucu, kullanılan ve bildirilmeyen bir modül için arayüzün arkasında artık görünmez.** Arayüz olmadan cargo'daki gibi görünür.
- **Mutlak bir yolla adlandırılan bir modül, yanında bir dosyanın var olup olmadığını söyler.** Bir sayfa bir modülü sunulan klasörün bir dosyasının mutlak yoluyla, `#[path = "/…/site/blog/part.rs"]` ile adlandırdığında ve o dosya `linked::x()` çağrısını onu bildirmeden kullandığında, derleyici kendisi yanında `linked.rs` ve `linked/mod.rs` arar. Sahibin koyduğu ve dışarı götüren bir bağlantı üzerinden ipucu, hedefinin var olup olmadığını söyler; bir klasöre giden bir bağlantı ve `..` üzerinden, `#[path = "/…/site/a/dl/../../x/part.rs"]`, sayfanın yazdığı herhangi bir ad için `<two folders above the target of the link>/x/<name>.rs` dosyasının var olup olmadığını söyler. Hiçbir içerik ve hiçbir dosya adı yok. 0.1.24'te de böyle. Açık durumu bir test tutar; 0.1.24'ün tahmin edilen yoluyla birlikte tek bir konu olarak 0.1.26'ya ayrılmıştır: arayüzün arkasında mutlak bir yolla kaynak metin.
- **Bir crate'e hâlâ güvenilir.** 0.1.24'ün bu ad altında söylediği her şey geçerlidir: cargo home'un ya da yapılandırılmış bir kaynağın bir crate'i gerçek derleyici tarafından kullanıcının haklarıyla derlenir ve o kullanıcının okuyabildiği her dosyayı içine alabilir. Onu Rusterpret'ın içinde derlemek 0.1.26'dır.
- `rusterpret serve --api <folder>` kullanımı yazdırır ve 2 ile biter; kullanım satırının dediği gibi klasör önce gelir. 0.1.24'te de böyle ve hiçbir belge öbür sırayı göstermez.

### 0.1.25'in adaylarında incelemenin buldukları

Ekipten kodu yazmamış bir ajan `7ae7a8c` durumunu denetledi (`review-0.1.25` dalı, `research/2026-12-20-0.1.25-review/`) ve bir bulgu açık kaldıkça yayımlanmamasını söyledi:

- **Bir tanılamanın dosyası dışarıdaki bir yolun var olup olmadığını söylüyordu,** adayla yeni: reddin metni her durumda aynıydı, ama `diagnostics.items[].file` ve `error.location.file`, sahibin bir bağlantısının hedefi eksikken `"l.rs"`, var olduğu anda `"<outside>"` idi; bir klasöre giden bir bağlantı ve `..` üzerinden bu, hedefin atalarının yanındaki herhangi bir yolu soruyordu. Nedeni, değiştirme metninin ulaşılabilir kıldığı yerin `canonicalize` ile çözülmesiydi; yukarıdaki daha dar biçim 0.1.24'te de böyleydi. Testler yalnızca gövdeyi karşılaştırıyordu, bu yüzden onu görmediler. `60769f1` içinde kapatıldı; testler artık yanıtın tamamını karşılaştırır.
- **Açık nokta geliştiricinin yazdığından daha geniştir:** uygun adlı her bağlantı için bir bit, geliştiricinin sözüydü; bir klasöre giden bir bağlantıyla bu, yukarıda yazıldığı gibi herhangi bir adda bir dosyadır.
- Bir test yeni bir çalışma ağacında tek başına başarısız oluyordu, çünkü önbellek klasörünü başka bir test oluşturmadan önce istiyordu; 0.1.24'te de böyle. Artık klasörü kendisi oluşturur.

Farkı okuyan koordinatör, incelemeden önce ilk adayın iki satırını reddetti: klasör değişikliği hatasını düşürüyordu ve koşulu ölüydü. İkinci aday klasörü sunulan klasöre değiştiriyordu ve orada bir bağlantıyla yaptığı kendi yoklaması kararı boş klasöre çevirdi.

### 0.1.25'te henüz desteklenmeyenler

- Arayüzün arkasında bir crate, kullanıcının okuyabildiği her dosyayı okuyan gerçek derleyici tarafından derlenir.
- Arayüzün arkasında bildirilmeyen bir modül için “use `mod x`” ipucu görünmez.
- 0.1.24'ün listeledikleri.

### Testler

- Test takımında 385 test var; 0.1.24'te 382 vardı: 378 tanesi `quick` içinde çalışır ve yedisi orada eskisi gibi yok sayılır. Yeni olanlar: derleyicinin arayüzün arkasında kendiliğinden okudukları, 26 durumla, her biri dışarıdaki dosyanın dört durumuyla (eksik, geçerli bir dosya, gizli bir sözcük içeren UTF-8 olmayan bir dosya, bir klasör), yanıtın tamamı üzerinden `evaluate`, MCP, bir `GET`, `describe`, `run` ve günlük yoluyla karşılaştırılır; üstteki klasörden ve sunulan klasörde başlatılarak; dışarı götüren bir dosyanın ve bir klasörün bağlantıları; yerel bir kütüphane için de aynısı; ve içinde bir dosya varken reddedilen, analizin boş klasörü. Bir mesajdaki bir yolun testi yeni yeri okur.
- Sınırın iki testi, 0.1.23'ün on beş testi gibi, Linux dışında yok sayılır.
- Yeni kodun mutasyonları, her biri oluşturulup yeni testlere karşı çalıştırıldı: on, dokuzu kırmızı (`research/2026-12-20-0.1.25/mutations.txt`): değiştirme metni yok; klasör değişikliği yok, iki biçimde; klasörün boş olup olmadığı denetlenmiyor; boş klasör yerine sunulan klasöre değişiklik; değişikliğin hatası düşürülüyor; çözülmüş yolla kapanış satırı; `canonicalize` ile çözülen yer, bir sayfa için ve inceleyenin bulduğu üzere derlenmeyen yerel bir kütüphane için. Yeşil: reddin sistemin hatasıyla birlikte adlandırılması; bu, bir durumun ulaştığı hiçbir şeyi değiştirmez, çünkü dışarıda metin her iki biçimde de her durumda aynıdır. İnceleyen `7ae7a8c` üzerinde sekiz tane daha oluşturdu, hepsi kırmızı, `60769f1` üzerinde de üç tane; bunlardan yerel kütüphaneninki, durumu teste girene kadar yeşil kaldı.
- 0.1.24'ün envanteri, bir yeri ya da değişkeni soran 60 durum ve iki tanılama, aday üzerinde yeniden çalıştırıldı (`research/2026-12-20-0.1.25/inventory.txt`): arayüzün arkasında hiçbir satır cargo home'u, toolchain'i ya da önbellek klasörünü tutmaz, 0.1.24'teki gibi; arayüz olmadan 62 satırın 61'i 0.1.24 ile aynı baytlardır, farklı olan satır bir sürecin numarasını tutar.

### Ölçülenler

Arayüzün arkasındaki analize ulaşan iki aşamada `measure.py` ile, bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir. Benchmark ve diğer aşamalar çalıştırılmadı, çünkü başka hiçbir şey değişmedi.

- **Arayüz üzerinden,** yeni kodun çalıştığı yerde, 0.1.25, 0.1.24 gibi tek başına ve üç çalıştırmayla ölçüldü; iki geçiş arasında üç saat var ve sırayla yapılmış bir karşılaştırma değildir. HTTP API üzerinden 8 satırlık bir sayfanın kaydedilmesinden sonraki istek, 0.1.24'ün geçişinin 7.005 ila 7.103 ms bulduğu yerde 7.078 ila 7.168 ms, 196 satırlık sayfada 36.090 ila 36.628 ms bulduğu yerde 36.717 ila 37.361 ms, standart girdi üzerinden de 37.389 ila 39.914 ms bulduğu yerde 36.230 ila 36.432 ms sürer. Bir hazırlamanın fazladan yaptığı, bir klasör değişikliği ve boş bir klasöre bir bakıştır; farkların bundan gelip gelmediği ölçülmedi.
- **24 sayfayla bellek, 0.1.24 ile sırayla:** her sayfanın ikinci düzenlemesinden sonra sunucu ikisinde de 82.7 MiB, analiz süreci 134.4 MiB'nin yanında 136.3 MiB tutar. Aşama 5.8 ila 6.4'lük bir yükte çalıştı.
- **Program 3,320 bayt daha büyüktür:** 2,592,016 baytın yanında 2,595,336 bayt.
- 0.1.25'in hiçbir şeyi bir Mac'te ölçülmedi.

### 0.1.25'in doğrulanması

`testctl.py full`, `1898f95` üzerinde, yalıtılmış bir kopyada, referans istemcisiyle geçti (`research/2026-12-20-0.1.25/full-1898f95.txt`). Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçimi ve lint'i, 7'si yok sayılan 378 test, playground'un sayfası, TypeScript SDK 1.32.2 ile denetim, ikisi eskisi gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797787563 tohumuyla 20,000 tur boyunca derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing, hiçbirinde bütçe içinde bir şey bulunmadı, 4 testle 560 s süren soğuk başlangıç ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmamış: hiçbir şey. Kurulu bir zamanlama yok. README'nin komutları `55f4e1f` release derlemesinde çalıştı (`research/2026-12-20-0.1.25/readme/`). Bütün bunlarda program `60769f1` programıdır: sonraki commit'ler testleri, belgeleri ve kayıtları değiştirir.

Bu çalıştırmadan önce `quick`, başka ajanlar derleme yaparken 22'lik bir yükte, ikinci adayda bir kez başarısız oldu: arayüzsüz bir test olan `the_folder_of_the_local_libraries_of_a_stopped_analysis_process_is_removed`, cargo'nun 4.1 s sonra henüz ulaşmadığı bir analizi bekledi (`research/2026-12-20-0.1.25/red/`). Tek başına üç kez geçti, ardından `quick` geçti, `full` de öyle; testin sağlamlaştırılması gerekiyor, bkz. `CONTRIBUTING.md`. `full` sonrasında yalnızca belgeler değişti; `quick` son durumda 378 testle geçti.

Kodu yazmamış bir ekip ajanı adayları denetledi (`review-0.1.25` dalı, `research/2026-12-20-0.1.25-review/`): önce `7ae7a8c` adayını, tek bulgusu açık kaldıkça yayımlanmaması kararıyla, ardından `60769f1` durumuna kadar olan farkı, yayımlanması kararıyla. `7ae7a8c` üzerinde, arayüzün arkasında, o bulgu dışında tutanlar: bir dosyayı içine almanın 25 biçimi, ifade, öğe, tür ve desen olarak `include!` ile başlayıp `include_str!`, `include_bytes!`, `#[path]`, `#[doc = include_str!]`, `include!` üreten bir makro ve `debugger_visualizer` üzerinden `global_asm!` ile biten, dışarıdaki bir yolun beş yazılışı ve dosyanın sekiz durumuyla, `evaluate`, bir `GET`, `describe` ve MCP üzerinden aynı baytları verdi ve hiçbir yanıtta ya da günlükte gizli bir sözcük yoktu; sunucu üst klasörden, klasörün kendisinde, mutlak bir yolla ve sunulan klasör olarak bir bağlantıyla başlatıldığında da aynısı; her başlatmada 19 özel durum; yerel bir kütüphanenin 13 durumu; standart girdi üzerinden `rusterpret mcp`; playground'un bir oturumu; analizin boş klasörü haklar olmadan, dosya olarak, bağlantı olarak ve içinde bir dosyayla, her biri yolsuz 503 ile ve neden ortadan kalkar kalkmaz 200 ile yanıtlandı; ve arayüz olmadan 1,771 yanıt bayt bayt 0.1.24'ünkilerdi. Sekiz mutasyonunun hepsi bir testi kırmızıya çevirdi, `60769f1` üzerindeki üç ek mutasyondan ikisi de; üçüncüsünün artık bir testi var. Bu ajanın denetlemedikleri: macOS, bütün takım, `full` ve ölçümler, arayüzün arkasındaki crate'ler, boş klasöre denetimi ile kullanımı arasında konulan bir dosya (bunu yalnızca sahibi yapabilir), arayüz olmadan yanıtların durum dışındaki başlıkları ve playground'un sanal makinesi.

Apple Silicon'lu bir Mac'te (macOS 27.3) “Rusterpret Debugger” ajanı üç adayı çalıştırdı: `b359673`, `7ae7a8c` ve `60769f1` (`research/2026-12-20-0.1.25/mac/`). Her birinde bir sayfa, bir modül, proje içinde `#[path]` ile adlandırılan bir modül ve yerel bir kütüphane, arayüzle ve arayüzsüz, `cargo run` nasıl yanıtladıysa öyle yanıtladı, 16 karşılaştırma, ve aynı sunucu sürecinde bir değişiklikten sonra `41` değeri `52` oldu. `7ae7a8c` üzerinde ayrıca: tek bir önbellekte arayüzlü iki sunucu birbirini rahatsız etmedi, üst klasörden göreli bir yolla başlatılan bir sunucu yanıt verdi ve kullanılan ama bildirilmeyen bir modül arayüz olmadan cargo'nun ipucunu aldı, arayüzle hiçbirini almadı. `60769f1` üzerinde: bir paniğin ve bir tanılamanın `error.location` ve `diagnostics` içindeki yeri, yerel Rust'ın satırı ve sütunuyla `index.rs` idi ve aynı klasördeki bir dosyaya bağlantı olan bir sayfa yerel olarak olduğu gibi yanıt verdi. `60769f1` üzerindeki 385 testten, hepsi yeniden çalıştırılarak, 288'i tümüyle geçti, 1'i bellek tepe değeri olmadan geçti, 6'sı `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, hiçbiri başarısız olmadı, 27'si yok sayıldı ve 63'ü denetim makinesinin kuralları gereği dışarıda bırakıldı. Bir Mac'te çalıştırılmayanlar: sunulan klasörün dışındaki bir dosya durumlarıyla, dışarı çıkan bir bağlantı, orada yok sayılan iki sınır testi ve dışarıda bırakılan, analizin boş klasörünün testi.

### 0.1.25'in yayını

2026-12-20'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.25` etiketiyle `9861189` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.25 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce etiket ve `main` gönderildi ve sunucudan geri okundu.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-20-0.1.25/publication/`); bu sırada başka ajanlar makinede derleme yapıyordu:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.25'i crates.io'dan boş bir dizine kurdu (`--root`). Toolchain zaten makinedeydi. Tüm çalıştırma 16.9 saniye, derleme 14.9 saniye sürdü; başladığında yük 4.3 idi. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.6 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,595,656 bayttır, checkout'taki derlemeden 320 fazla; bu incelenmedi.
- Bu sürümde yeni olan, kurulan komutla, sunulan klasörün üst klasöründe başlatılan bir sunucuyla. `--api` ile: dışarıdaki, UTF-8 olmayan bir dosyanın mutlak yoluyla `include!` edilmesi, reddin tek metniyle ve 1. satırdaki dosyayla yanıtlandı; sunucunun başlatıldığı klasörden var olan bir yolla ve orada benzer adlı bir dosyanın yanında `include!`, dosyanın okunamadığı yanıtını verdi, satır ve dosya adı olmadan; o klasörde duran, kullanılan ama bildirilmeyen bir modül hiçbir ipucu almadı; ve sayfa ardından yeniden `1` yanıtını verdi. Aynı sunucu `--api` olmadan dosyanın satırını alıntıladı, `outside/names/statement.rs` adını verdi ve derleyicinin cargo için yaptığı gibi “use `mod hidden`” ipucunu verdi.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.24'ü içeren bir dizin için çalıştırıldığında onu 15.9 saniyede 0.1.25 ile değiştirdi, derleme 14.5 saniye, 24.0 yükte. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.3 saniye sonra yazdırdı, `hello.rs` dosyasını `42` ile sundu. 0.1.24'ün klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,595,656 bayttır.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB), ardından `rusterpret` 0.1.25'i kurdu. Toplam 48.7 saniye, derleme için 19.3 saniye, 13.9 yükte. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 17.1 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,599,600 bayttır, boş bir dizine kurulandan 3,944 fazla; bu incelenmedi.
- Deponun yeni bir klonu, `v0.1.25` etiketiyle `9861189` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 378 geçen ve 7 yok sayılan testle 191.1 saniyede geçti. Bir kez çalıştı.
- Koordinatör, crate'in crates.io'daki sayfasını okudu: 0.1.25 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. Bu yazıldığında MCP Registry en yeni sürüm olarak 0.1.21'i listeliyordu; 0.1.22'den 0.1.25'e kadar olanlar orada kayıtlı değil. Kayıt koordinatörün adımıdır ve orada olduğunda kaydedilir.
- Release commit'inin içermediği bağımsız incelemenin raporu, ondan sonraki commit'ten beri depodadır (`research/2026-12-20-0.1.25-review/`).
- Bu yazıldığında yayımlanan 0.1.25'in hiçbir parçası bir Mac'te çalışmamıştı.
- Ardından, Apple Silicon'lu bir Mac'te (macOS 27.3) “Rusterpret Debugger” ajanı 0.1.25'i crates.io'dan `--locked` ile kurdu; paket `9861189` etiketinin paketidir. Bir sayfa, bir modül, proje içinde `#[path]` ile adlandırılan bir modül ve yerel bir kütüphane, arayüzle ve arayüzsüz, `cargo run` nasıl yanıtladıysa öyle yanıtladı, 16 karşılaştırma, ve aynı sunucu sürecinde bir değişiklikten sonra `41` değeri `52` oldu, sekiz kez. Bir panik, cargo'nun yaptığı gibi `index.rs:2:5` adını verdi, bildirilmeyen bir modül de `index.rs:1:21` adını, `error.location` ve `diagnostics` içinde de. Etiketin 385 testinden 288'i tümüyle geçti, 1'i bellek tepe değeri olmadan geçti, 6'sı `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, hiçbiri başarısız olmadı, 27'si yok sayıldı ve 63'ü denetim makinesinin kuralları gereği dışarıda bırakıldı. Orada denetlenmeyen: sunulan klasörün dışındaki bir yol.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.25'teki hatalar ve öğrettikleri

- **Bir test yanıtın bir bölümünü karşılaştırdı ve değişen bölümü kaçırdı.** Reddedilen dosyanın testi, dosyanın dört durumunda yanıtın gövdesini karşılaştırıyordu; yanındaki veri, `diagnostics` ve `error.location`, yeri tutuyordu ve yer durumu söylüyordu. İnceleyen yanıtın tamamını karşılaştırdı. Kural: “her durumda aynı” olduğunu tutan bir test, bir istemcinin okuduğu her şeyi, her yoldan karşılaştırır.
- **İlk bir yoklama, durumun olmadığı yerde duruyordu.** Ayrıştırıcının ilk yoklaması sunucuyu mutlak bir yolla başlattı ve bir dosyayı adlandıran hiçbir ipucu görmedi; üstteki klasörden başlatılan aynı yoklama adları gösterdi. Bir yolun yoklaması, sunucunun başlatılabileceği her klasörden çalıştırılır.
- **Bir düzeltme erişimi taşıdı ve bitirmedi.** İkinci aday analizi sunulan klasörde çalıştırıyordu; koordinatörün bir sorusu ardından bunun sahibin bir bağlantısını izlediğini gösterdi. Derleyicinin çözdüğü klasörün bir değişikliği, yalnızca bıraktığı klasöre karşı değil, bağlantılara karşı da denetlenir.

## 0.1.24 (2026-12-20)

0.1.24, 0.1.23'ün ilk madde olarak açık bıraktığını kapatır: arayüzün arkasında bir program, cargo home'un ve toolchain'in yolunu okuyabiliyordu; bu yollar kullanıcının adını içerir. Artık böyle bir yolun durduğu yerde programın kendisi bir yer tutucu taşır ve bir crate'teki `option_env!` sunucunun ortamından hiçbir şey bulmaz. Bu bir sayfa, yerel kütüphaneler ve olduğu haliyle crate'ler için geçerlidir; daha fazlasını okumak üzere yazılmış bir crate bunu hâlâ yapabilir, bkz. “Bedeli ve açık kalanlar”. Arayüz olmadan hiçbir şey değişmedi: orada bir sayfa 0.1.23'teki gibi ve `cargo run` gibi bayt bayt yanıt verir. 2026-12-15 planının bu numara için adlandırdığı hız ve bellek 0.1.26'ya kayar, çünkü yayımlanmış sürümlerde açık olan bir yol beklemez ve 0.1.25 crate'lere ayrılmıştır, aşağıya bakın.

### Arayüzün arkasında bir program sunulan klasörün dışında hiçbir yer tutmaz

- **Standart kütüphanenin içindeki bir paniğin yeri `<toolchain>/lib/rustlib/src/rust/library/…` olur,** daha programın bir değeri olarak: paniği kendi hook'uyla yakalayıp `Location::file()` okuyan bir sayfa yer tutucuyu alır, onu dışarı verdiği her biçim de öyle. Yer tutucuyu analiz, yeri çevirirken yazar.
- **Bir crate, yerleri yer tutucuyu taşıyacak biçimde derlenir.** `file!()`, crate'teki bir paniğin yeri, genel bir işlevde de, `Location::caller()`, bunlardan kurulan bir sabit ve bir statik, cargo home'un altındaki bir crate için `<cargo-home>/` ile başlar; o klasörün iki yazılışında da, verilen yazılışta ve bir bağlantının arkasındakinde. Başka bir yerdeki bir kaynağın crate'i `<outside>/` ve klasörünün adıyla adlandırılır. Yanıt, cargo home nerede olursa olsun aynı baytlardır; bunu, adlarının uzunluğu farklı iki home ile bir test tutar.
- **cargo'nun klasörü ve tutulan kütüphane işlevlerinin dosyası her mod için birdir.** Arayüzlü bir sunucu ile aynı önbellekteki arayüzsüz bir sunucu birbirinin sonuçlarını okumaz, aynı anda da; modun bir değişikliğinden sonraki ilk başlatma projenin crate'lerini bir kez daha derler.
- **Bir tanılama kaynak satırlarını korur.** Derleyici bir crate'in kaynağını artık taşıdığı adla ister ve analiz `<cargo-home>` ile `<outside>` arkasındaki dosyayı bulur; projenin kullandığı crate'lerin klasörleri için, başka hiçbir şey için değil.

### Güvenlik ve doğruluk: arayüzün arkasında bir crate'in ve bir tanılamanın dışarı verdikleri, yayımlandığı haliyle sürümlerde

- **Bir crate, derleme zamanında sunucunun değişkenlerini `option_env!` ile okuyordu.** Arayüzün arkasında bir sayfa 0.1.15'ten beri sunucunun hiçbir değişkenini almaz, ama derleyici bir crate için cargo'nun çalıştığı ortamla çalışıyordu: `option_env!("HOME")`, `PATH`, `TMPDIR` ve cargo'nun ile Rusterpret'in ayarladığı yollar, örneğin `CARGO_HOME` ve önbellek klasörü, programın değerleriydi. Kurulduğu haliyle 0.1.23 ile gösterildi (`research/2026-12-20-0.1.24/inventory/`); 0.1.15'ten itibaren kodla, çalıştırılmadan. `option_env!` üzerinden başka hiçbir değişken gelmedi: kendine ait bir değişkende bir sırla ve `RUSTERPRET_TOKEN` ile başlatılan bir sunucu, o zaman da şimdi de bir crate'e ikisi için de `None` verdi. Bir sır yalnızca bu değerlerden birinde duruyorsa okunabilirdi. Artık bir crate'in derleyicisi `CARGO_PKG_…`, `CARGO_CRATE_NAME`, `CARGO_PRIMARY_PACKAGE` ve manifestin iki yolunu yer tutucu olarak alır, başka hiçbir şeyi; Rusterpret'in çağrıyı yönlendirdiği değişkenler de ondan kaldırıldı.
- **Bir tanılamanın metni toolchain'in ve cargo home'un yolunu adlandırıyordu,** `describe` yanıtının `report` üyesinde, `run` ve `evaluate` yanıtlarının gövdesinde ve bir tarayıcıya verilen yanıtta; yanındaki veri, `diagnostics`, ise yer tutucuları taşıyordu. Bu 0.1.16'da, 0.1.15'in metnini korumak için böyle düşünülmüştü. Bir program yolu bilerek yapılmış bir tür hatasıyla okuyabiliyordu. 0.1.16, 0.1.20 ve 0.1.23 ile, her biri kurulduğu haliyle gösterildi (`research/2026-12-20-0.1.24/text.txt`). Artık arayüz açıkken metin 0.1.23'ün değiştirmesinden geçer ve `<toolchain>`, `<cargo-home>` ve `<cache>` adlarını verir; metin ve veri aynı dosyayı, satırı ve sütunu adlandırır. Arayüz olmadan metin bayt bayt derleyicininkidir. Bu bilerek yapılmış bir davranış değişikliğidir: o metinden gerçek bir yol okuyan bir program yer tutucuyu bulur.
- **Bir crate'in yolu bir değer olarak,** 0.1.23'ün açık olarak adlandırdığı madde: yukarıda anlatıldığı gibi kapatıldı. Açık durumu tutan test tersine çevrildi.

### Bedeli ve açık kalanlar

- **Bir crate'e güvenilir ve bu sürüm bunu değiştirmez.** Aday üzerinde bağımsız incelemenin bulduğu, dolayısıyla 0.1.15'ten beri her sürümde böyle: cargo home'un ya da yapılandırılmış bir kaynağın bir crate'i, sunucuyu çalıştıran kullanıcının haklarıyla gerçek derleyici tarafından derlenir ve o derleyicinin okuduğu dosyaları hiçbir şey sınırlamaz. Bunun için yazılmış bir crate, `include_str!` ya da `include_bytes!` ile ve mutlak bir yolla ya da `..` ile, cargo home'un bir dosyasını, `/etc/hostname` dosyasını ve `/proc` üzerinden derleyicinin komut satırını, gerçek yollarla, ve sunucunun ortamını, sırlarıyla ve arayüzün token'ıyla birlikte içine alır; değer, sayfayı soran herkese ulaşır. Bunun için sunucunun sürecinin numarasının tahmin edilmesi gerekmez: kimsenin yakalamadığı bir paniğin metni, yerel olarak olduğu gibi, onu adlandırır. Bu sürümün boşaltılmış ortamı `option_env!` yolunu kapatır, fazlasını değil. Arayüzün arkasında kapalı tutulan, sayfa ve yerel kütüphanelerdir. Arayüzün arkasındaki bir programın kaynağa kendine ait bir crate getirebileceği bilinen bir yol yok; inceleme böyle bir yol aradı. Arayüzü güvenmediğin bir programa vermek, kaynağındaki her crate'e güvenmek demektir. Bir crate'i Rusterpret'in içinde, yalnızca onun klasörüne ulaşan bir yükleyiciyle derlemek 0.1.25'tir; yalnızca bunun için bir sürüm.
- **Bir dosyayı manifestinin yoluyla içine alan bir crate arayüzün arkasında derlenmez:** `include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/data.txt"))` dosyayı yer tutucunun altında arar. Sayfa 500 yanıtını verir ve cargo'nun mesajı, sunucunun makinesinde, dosyayı adlandırır. Arayüz olmadan `cargo run` ile olduğu gibi çalışır. Bir test ikisini de tutar.
- **Sunulan klasörün yolu arayüzün arkasındaki bir programdan gizlenmez:** sayfanın `env!("CARGO_MANIFEST_DIR")` değeri, `current_dir`, `canonicalize` ve `path::absolute` onu verir. Bu bir karardır ve README'de söylenir.
- **Tahmin edilen bir yol doğrulanabilir.** Derleyici, bir projenin kullandığı crate'lerin klasörlerini ve standart kütüphanenin kaynaklarını gerçek yollarıyla da okuyabilir; bu yüzden orada bir dosyayı tahmin edilen mutlak bir yolla içine alan bir sayfa yalnızca tahmin doğruysa derlenir. Bu klasörlerin dışındaki hiçbir içeriğe ulaşmaz. Değiştirmenin kendisi de bir tahmini doğrular; bunu bağımsız inceleme buldu: cargo home'un, toolchain'in ya da önbellek klasörünün tahmin edilen bir yolunu yazdıran ya da onu bir `compile_error!` içine koyan bir sayfa, tahminin doğru olduğu yerde yer tutucuyu, yanlış olduğu yerde kendi metnini geri alır; tek bir istekte birçok tahmin. Bir sayfanın yazdırdığında, günlükte ve bir tanılamanın verisinde bu 0.1.23'ten beri böyledir; bir tanılamanın metninde, önceden gerçek yolun durduğu yerde, yenidir. İkisi de 0.1.24'ten önce de böyleydi ya da orada duranından daha zayıftır ve ondan sonra açık maddelerdir; `CONTRIBUTING.md` onu kapatmanın neyi gerektirdiğini ve neyi bozacağını söyler.
- **`HOME`, `PATH`, `TMPDIR` ya da `CARGO_HOME` isteyen bir crate, arayüzün arkasında bağımlılıkların her hazırlanışında yeniden derlenir,** ona bağlı olan her crate de öyle, çünkü cargo değişkene sahiptir ve derleyiciye o verilmedi. Birbirine bağlı olmayan üç küçük crate ile bir hazırlanış, bununla da onsuz da 139 ila 150 ms sürer (`research/2026-12-20-0.1.24/recompiled.txt`); bağımsız inceleme, soran crate'e bağlı çok küçük crate'lerle, başka durumda 140 ms olan yerde 200 ms gördü, üç çalıştırmanın üçünde. Bir ağacın derinlerindeki bir crate için bu, onun üstündeki bütün ağaçtır. 0.1.25'te kaldırılacak.

### 0.1.24'ün adayında incelemenin buldukları

`50f6ad9` durumunda; onun programı yayımlanan programdır. İnceleyen kodun hiçbirini yazmadı, cargo home'un dokuz yazılışının yanına bir crate'te, bir sayfada ve yerel bir kütüphanede bir yerin 42 kaynağını koydu ve yayımlanmasını söyledi. Üç bulgu, hiçbiri bir engel değil, hepsi artık belgelerde, ve yeşil kalan bir mutasyon:

- **Bir crate her dosyayı okur,** “Bedeli ve açık kalanlar” altındaki ilk madde. İnceleyen `run` üzerinden derleyicinin komut satırını, bir sır ve token ile sunucunun ortamını, cargo home'un bir dosyasını ve `/etc/hostname` dosyasını aldı, her birini 200 durumuyla, 0.1.23 ile de aynısını. Arayüzün arkasındaki bir programın kaynağa kendine ait bir crate getirmesi için hiçbir yol bulunmadı: sunulan klasörün içindeki bir dizin kaynağı, dışarıdaki bir klasöre bir yol bağımlılığı ve arayüz üzerinden noktalı bir dosya reddedildi.
- **Yeniden derlenen crate, üstündeki her crate'i de beraberinde götürür;** geliştirici bunu yalnızca tek crate için görmüştü.
- **Değiştirme bir tahmini doğrular,** yukarıya bakın.
- **Bir mutasyon bütün takımda yeşil kaldı:** sunulan klasörü yerler arasında adlandıran satır olmadan hiçbir test başarısız olmadı. Bu satıra, bir sayfanın sunulan klasörün bir dosyasının mutlak yoluyla içine aldığı bir modül ulaşır; artık onu bir test tutar.

### 0.1.24'te henüz desteklenmeyenler

- Sunulan klasörün içinde duran bir toolchain ya da cargo home arayüzle denenmedi.
- Arayüzün arkasında `option_env!` ile `HOME`, `PATH`, `TMPDIR` ya da `CARGO_HOME` soran bir crate ve ona bağlı olan her crate, bağımlılıkların her hazırlanışında yeniden derlenir.
- Bir sayfanın kendisinin yazdığı bir yoldaki yer tutucu yalnızca sayfanın klasöründeki bir dosyada çözülür; onun altında `<outside>` bir klasörün adıdır.
- 0.1.23'ün listeledikleri.

### Testler

- Test takımında 382 test var; 0.1.23'te 372 vardı: 375'i `quick` içinde çalışır ve yedisi orada eskisi gibi yok sayılır. Yeni olanlar: bir crate'in okuyabildiği yerler ve değişkenler, iki cargo home ile `run` üzerinden 19 durum, gövdede dört yazılışta, sayfanın yazdırdığında ve günlükte; aynı proje arayüz olmadan `cargo run` yanında ve aynı önbellekte arayüzlü bir sunucunun yanında; cargo home'un dışındaki bir crate kaynağı; bir bağlantı üzerinden adlandırılan bir cargo home; her mod için tutulan işlevlerin tek dosyası; kendi ayırıcısı olan bir sayfa için ve bir sayfanın tutulan işlevleri sınırlarını aştıktan sonra standart kütüphanedeki bir yer; tarayıcının yolu, `describe`, `evaluate`, günlük ve yerel bir kütüphane üzerinden bir tanılamanın metni; bir sayfanın ya da yerel bir kütüphanenin kendisinin yazdığı dokuz yolda bir yer tutucu; bir sayfanın sunulan klasörün mutlak yoluyla adlandırdığı bir modül; ve bir dosyayı manifestinin yoluyla içine alan crate. 0.1.16'nın, bir tanılamanın metninde gerçek yolu isteyen üç testi artık yer tutucuyu ister.
- Testler için iki yeni crate: her yeri ve değişkeni dışarı veren `rusterpret-test-places` ve bir dosyayı manifestinin yoluyla içine alan `rusterpret-test-carried`.
- Yeni kodun 25 mutasyonu oluşturuldu (`research/2026-12-20-0.1.24/mutations.txt`): 22'si testlerini kırmızıya çevirir. Üçü yeşil kalır, her biri `CONTRIBUTING.md` içinde yazılı bir nedenle: kimsenin bilmediği bir dosya için hiçbir şeyin ulaşmadığı bir yer tutucu; yalnızca sunulan klasörün içindeki bir toolchain ile önem taşıyan yer tutucuların sırası; ve sarmalayıcının bir üyeyi kendi haline bırakması, ki hiçbir şeyi değiştirmez. İki tane daha önce yeşildi ve testleri keskinleştirildiğinden beri kırmızıdır: iki mod için tek bir cargo klasörü, ki crate'i zaten yeniden derlendiği için test onu görmüyordu, ve sınırlarında atılan tutulan işlevler, ki test oraya ulaşmıyordu.
- 0.1.23'ün envanteri aday üzerinde yeniden çalıştırıldı (`research/2026-12-20-0.1.24/inventory/`): bulunan her yoldan bir yeri ya da değişkeni soran 60 durum ve iki tanılama. Arayüzün arkasında kurulduğu haliyle 0.1.23, yanıtlarının 12 satırında cargo home'u, 6 satırında toolchain'i ve 1 satırında önbellek klasörünü tutar; aday bunların hiçbirini tutmaz: ne ham, ne onaltılık, ne tersten, ne de parçalar arasında başka bir işaretle. Arayüz olmadan 62 satırın 61'i iki programla aynı baytlardır; farklı olan satır, bir klasörün adında bir sürecin numarasını tutar.

### Ölçülenler

crates.io'dan kurulduğu haliyle 0.1.23'e karşı, iki program sırayla, başka bir kullanıcının bir süreci bir işlemciyi tutarken bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Arayüz olmadan bir istek, eskiden neye mal oluyorsa ona mal olur.** 7 satırlık bir sayfanın değişikliğinden sonraki ilk istek 0.1.23 ile 6.550 ila 6.671 ms'nin yanında 6.484 ila 6.771 ms, 196 satırlık sayfada 36.644 ila 38.472 ms'nin yanında 37.075 ila 39.309 ms, en küçük sayfanın değişmemiş bir isteği 0.164 ila 0.203 ms'nin yanında 0.153 ila 0.203 ms sürer. Benchmark'ın hiçbir satırı, çalıştırmalarının yayılımının ötesinde daha yavaş değildir.
- **Sekiz satır daha hızlıdır ve incelenmedi:** bir tür hatasının tanılaması 10.459 ila 10.558 ms'nin yanında 10.365 ila 10.398 ms, `fib(27)` 31.796 ila 32.547 ms'nin yanında 31.268 ila 31.491 ms, adım sınırının durdurduğu bir istek 490.6 ila 497.6 ms'nin yanında 483.3 ila 484.5 ms ve sıradan sayfalardan `collections.rs` 1.024 ila 1.040 ms'nin yanında 0.987 ila 1.007 ms, `abstractions.rs` 0.384 ila 0.417 ms'nin yanında 0.365 ila 0.378 ms, `details.rs` 0.827 ila 0.839 ms'nin yanında 0.788 ila 0.817 ms, `math.rs` 3.221 ila 3.346 ms'nin yanında 3.117 ila 3.214 ms ve `integers.rs` 8.646 ila 8.713 ms'nin yanında 8.373 ila 8.431 ms. Bu sürümde hiçbir şey hız için yazılmadı.
- **Arayüz üzerinden,** yeni kodun çalıştığı yerde, 0.1.24 tek başına ölçüldü; 0.1.23'ün tablosu kendi geçişinden gelir, bu yüzden ikisi sırayla yapılmış bir karşılaştırma değildir. HTTP API üzerinden 8 satırlık bir sayfanın değişikliğinden sonraki ilk istek, 0.1.23'ün geçişinin 7.043 ila 7.117 ms bulduğu yerde 7.005 ila 7.103 ms, 196 satırlık sayfada 36.424 ila 36.673 ms bulduğu yerde 36.090 ila 36.628 ms sürer.
- **Yeniden derlenen bir crate her başlatmada denetimine mal olur.** `HOME` isteyen bir crate'in üstündeki 1,311 satırlık bir crate ile bağımlılıkların hazırlanışı, arayüzün arkasında yedi başlatmanın her birinde 197 ila 213 ms, arayüz olmadan 100 ila 108 ms sürer; 0.1.23 iki modda da 99 ila 103 ms sürer. Tek geçiş.
- **Mod değiştikten sonraki ilk başlatma crate'leri bir kez daha derler:** iki mod için tek bir cargo klasörü olan 0.1.23'ün 101 ms sürdüğü yerde o projenin hazırlanışı için 279 ms.
- **24 sayfayla bellek:** her sayfanın ikinci düzenlemesinden sonra sunucu 82.8 MiB'nin yanında 82.7 MiB, analiz süreci 138.2 MiB'nin yanında 135.4 MiB tutar.
- **Program yüzde 2.5 daha büyüktür:** 2,528,600 baytın yanında 2,592,016 bayt.
- 0.1.24'ün hiçbir şeyi bir Mac'te ölçülmedi.

### 0.1.24'ün doğrulanması

`testctl.py full`, `fceca18` üzerinde, yalıtılmış bir kopyada, referans istemcisiyle geçti. Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçimi ve lint'i, 7'si yok sayılan 375 test, playground'un sayfası, TypeScript SDK 1.32.2 ile denetim, ikisi eskisi gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797776577 tohumuyla 20,000 tur boyunca derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing, hiçbirinde bütçe içinde bir şey bulunmadı, 4 testle 552 s süren soğuk başlangıç ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmamış: hiçbir şey. Kurulu bir zamanlama yok. README'nin komutları `d25421b` release derlemesinde çalıştı. Bütün bunlarda program `d25421b` programıdır: sonraki commit'ler belgeleri ve kayıtları değiştirir.

Bu çalıştırmadan sonra yalnızca belgeler değişti; `quick` son durumda 375 testle geçti.

Kodu yazmamış bir ekip ajanı, `50f6ad9` adayını 0.1.23'ün yanında denetledi (`review-0.1.24` dalı, `research/2026-12-20-0.1.24-review/`) ve yayımlanmasını söyledi. Tutanlar: bir crate'te, bir sayfada ve yerel bir kütüphanede bir yerin 42 kaynağı, cargo home'un dokuz yazılışıyla, yanıtlarda, bir sayfanın yazdırdığında, `describe` içinde, günlükte ya da sunucunun çıktısında hiçbir gerçek cargo home, toolchain, önbellek klasörü ya da sır vermedi: ne ham, ne onaltılık, ne tersten, ne de kaçışlı; bir yer tutucunun arkasındaki bir yolun 30 durumu, projenin kullandığı bir crate'in dosyalarına ulaştı ve başka hiçbir şeye, dışarıdaki bir dosya da var olsun ya da olmasın aynı reddi aldı; arayüz olmadan 41 durum, bir sürecin numarası ve programın adı dışında bayt bayt 0.1.23'ünkilerdi; ve kaynağa kendine ait bir crate getirmek için denediği yollar reddedildi. On bir mutasyonundan dokuzu bir testi kırmızıya çevirdi; yeşil kalan ikisinden birinin artık bir testi var, öteki ise bir durumun ulaştığı hiçbir şeyi değiştirmez. Üç bulgusu yukarıdadır. Bütün takımı `50f6ad9` üzerinde çalıştırdı, 374 geçen ve 7 yok sayılan testle, ve `e5fca67` durumuna kadar olan farkı okudu. Bu ajanın denetlemedikleri: macOS, crates.io kayıt deposunun düzenine sahip bir cargo home, sunulan klasörün içindeki bir toolchain ya da cargo home, UTF-8 olmayan yollar, standart girdi üzerinden `rusterpret mcp`, playground, git'ten crate'ler ve doğru bir tahmini yanlış olandan ayırmanın bir yolu olarak zaman. Kayıt deposunun düzeni ardından geliştirici tarafından bir kez çalıştırıldı, makinenin gerçek cargo home'undan `adler2` 2.0.1 ile: tanılama `<cargo-home>/registry/src/…/adler2-2.0.1/src/lib.rs` dosyasını kaynak satırıyla adlandırır ve hiçbir yanıt gerçek yolu tutmaz (`research/2026-12-20-0.1.24/registry.txt`).

Apple Silicon'lu bir Mac'te (macOS 27.3, APFS) “Rusterpret Debugger” ajanı `50f6ad9` durumunu çalıştırdı (`research/2026-12-20-0.1.24/mac-50f6ad9/`). Arayüzün arkasında bir dizin kaynağının bir crate'i, boşaltılmış ortamla, `PATH` olmadan ve `DYLD_…` olmadan, boş bir önbellekten derleyici tarafından derlendi ve sayfa yerel programın verdiği gibi `42` yanıtını verdi, önce hazırlanarak, sonra yeniden kullanılarak. O crate'in içindeki bir panik yanıtta, veride, günlükte ve sunucunun çıktısında `<cargo-home>/vendor/rusterpret-test-faulty-0.1.0/src/lib.rs:2:5` konumunda `index` idi; sunucunun cargo home'u `/tmp` üzerinden, kaynak ise `/private/tmp` üzerinden adlandırılmıştı ve iki yazılıştan hiçbiri hiçbir yerde durmadı. 381 testten 290'ı tümüyle geçti, 1'i bellek tepe değeri olmadan geçti, 8'i ajan `mkfifo` komutunu değiştirdiği için bütün gövdesi dışarıda bırakılarak ok bildirdi, hiçbiri başarısız olmadı, 25'i yok sayıldı ve 57'si denetim makinesinin kuralları gereği dışarıda bırakıldı. Dışarıda bırakılanlar arasında yerlerin on yeni testinden sekizi var, çünkü sayfaları bilerek bir yeri ya da bir yolu okur; bir tanılamanın metninin testi ve bir dosyayı manifestinin yoluyla içine alan crate'in testi çalıştı ve geçti. Bir Mac'te çalıştırılmayanlar: tahmin edilen bir yolun doğrulanması ve o durumdan sonra eklenen test.

### 0.1.24'ün yayını

2026-12-20'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.24` etiketiyle `79e0bb7` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.24 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı, yöntemin her adımı ayrı bir komut olarak: crate yayımlanmadan önce etiket ve `main` gönderildi ve sunucudan geri okundu.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-20-0.1.24/publication/`); bu sırada başka ajanlar makinede derleme yapıyordu:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.24'ü crates.io'dan boş bir dizine kurdu (`--root`). Toolchain zaten makinedeydi. Tüm çalıştırma 20.7 saniye, derleme 16.9 saniye sürdü; başladığında yük 9.8 idi. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.4 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,592,232 bayttır, checkout'taki derlemeden 216 fazla; bu incelenmedi.
- Bu sürümde yeni olan, kurulan komutla. `--api` ile, notu standart kütüphanenin içini gösteren tür hatalı bir sayfa, `describe` yanıtının `report` üyesinde, `run` yanıtının gövdesinde ve bir tarayıcıya verilen yanıtta `<toolchain>/lib/rustlib/src/rust/library/alloc/src/vec/mod.rs:965:12` yolunu adlandırdı; aynı sayfa `--api` olmadan toolchain'in gerçek yolunu adlandırdı. Makinenin cargo home'undaki kayıt deposu klasöründen `adler2` 2.0.1 kullanan bir proje, `--api` ile: yanlış bir çağrının tanılaması `<cargo-home>/registry/src/index.crates.io-1949cf8c6b5b557f/adler2-2.0.1/src/lib.rs:170:8` yolunu adlandırdı, düzeltilen sayfa `38600999` ile 200 yanıtını verdi ve log'un hiçbir satırı gerçek cargo home'u tutmadı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.23'ü içeren bir dizin için çalıştırıldığında onu 15.3 saniyede 0.1.24 ile değiştirdi, derleme 14.7 saniye. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.0 saniye sonra yazdırdı, `hello.rs` dosyasını `42` ile sundu. 0.1.23'ün klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,592,232 bayttır.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB), ardından `rusterpret` 0.1.24'ü kurdu. Toplam 45.9 saniye, derleme için 19.9 saniye, 7.4 yükte. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 14.8 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,596,272 bayttır, boş bir dizine kurulandan 4,040 fazla; bu incelenmedi.
- Deponun yeni bir klonu, `v0.1.24` etiketiyle `79e0bb7` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 375 geçen ve 7 yok sayılan testle 188.7 saniyede geçti. Bir kez çalıştı.
- crates.io'nun 0.1.24 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. Bu yazıldığında MCP Registry en yeni sürüm olarak 0.1.21'i listeliyordu; 0.1.22, 0.1.23 ve 0.1.24 orada kayıtlı değil. Kayıt koordinatörün adımıdır ve orada olduğunda kaydedilir.
- Bu yazıldığında yayımlanan 0.1.24'ün hiçbir parçası bir Mac'te çalışmamıştı.
- Ardından, Apple Silicon'lu bir Mac'te (macOS 27.3), “Rusterpret Debugger” ajanı 0.1.24'ü crates.io'dan `--locked` ile kurdu; paket `79e0bb7` etiketidir (`research/2026-12-20-0.1.24/mac-published/`). Arayüzün arkasında yerel bir crate boş bir önbellekten iki kez `42`, aynı süreçte sayfanın bir değişikliğinden sonra `43` yanıtını verdi, yerel olarak olduğu gibi. İçindeki bir panik yanıtın gövdesinde, `run` yanıtının `body` ve `printed` üyelerinde, arayüzün günlüğünde ve sunucunun çıktısında `<cargo-home>` adını verdi; cargo home'unun iki yazılışı olan `/tmp` ve `/private/tmp` hiçbir yerde geçmiyordu. Etiketin 382 testinden, hedef adlandırılmadan çalıştırıldığında, 290'ı tam olarak geçti, 1'i bellek tepe değeri olmadan geçti, 8'i `mkfifo` değiştirildiği için gövdesi dışarıda bırakılarak ok bildirdi, hiçbiri başarısız olmadı, 25'i yok sayıldı ve 58'i denetim makinesinin kuralları gereği dışarıda bırakıldı.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.24'teki hatalar ve öğrettikleri

- **Sürüm 18 saat durdu, çünkü bir tur, kendi çalıştırması arka plandayken bitti.** 0.1.24'e başlayan iş parçacığı `quick` başlattı, çalıştırmanın sonunun onu uyandıracağını yazdı ve turunu bitirdi. Onu hiçbir şey uyandırmadı. Bir iş parçacığının bu şekilde durması üçüncü kezdi. Kural, artık yayın yönteminde: kendine ait bir çalıştırma arka plandayken bir tur bitmez; bekleyen, turun içinde bekler. Ve durum bir tur bitmeden önce, bitmemiş olsa da gönderilir: o iş parçacığının çalışması yalnızca çalışma ağacındaydı.
- **Bir komut, makinenin sahibinin ev klasörünü okudu, çünkü bir değişken boştu.** 0.1.23 sırasında `cd $R && grep -rL …` biçiminde bir komut `R` boşken çalıştı; argümansız `cd` ev klasörüne gitti ve `grep` orada özyinelemeli olarak okudu. Komut durduruldu ve hiçbir şey değiştirilmedi. Kural: özyinelemeli okuyan ya da yazan bir komuttaki değişken `${name:?}` olarak yazılır ya da yol açıkça yazılır.
- **Bir test, yazıldığı nedenin yanındaki başka bir nedenle geçti.** Arayüzsüz bir sunucunun arayüzlü bir sunucunun sonuçlarını almadığını denetleyen test, cargo'nun zaten her başlatmada yeniden derlediği bir crate kullanıyordu; iki mod için tek bir klasörle yeşil kaldı. Bunu bir mutasyon buldu. O testin projesinde artık hiçbir şey istemeyen ikinci bir crate var.
- **Kaynak, üzerinde uzun bir test çalışırken düzenlendi.** Soğuk başlangıcın ilk çalıştırması sekiz dakika sonra dört testinden üçünde başarısız oldu: cargo'nun derlediği programı başlatırlar ve `src/main.rs` dosyasından eski olanı reddederler; geliştirici ise yazmaya devam etmişti. Koruma haklıydı. Çalıştırma bitmiş durum üzerinde yinelendi.
- **Ölçümün ilk geçişi iki programı tek bir sürüm numarasıyla karşılaştırdı.** Aday, kurulu eski program gibi hâlâ 0.1.23 diyordu ve ikisi, ölçümün sürüme göre ayrı tuttuğu tek bir önbellek klasörünü paylaşacaktı. Geçişin günlüğü bunu ikinci satırında, ilk çalıştırmadan önce gösterdi ve geçiş durduruldu; numara, yayın yönteminin zaten yaptığı gibi önce yükseltildi ve geçiş yeniden çalıştı.
- **Tutulan sonuçların bir dosyası, onun için önemli olmayan bir şeye bağlıydı.** Arayüzün arkasındaki tutulan kütüphane işlevleri önce her cargo home için bir dosyaydı, oysa yalnızca standart kütüphanenin yerlerini tutarlar, ve dosya gerçek yolların tablosunu tutuyordu. Testler 80 saniye yavaşladı; işaret buydu. Artık dosya her mod için birdir ve hiçbir yol tutmaz; bir test de toolchain'in yolu için onu okur.

## 0.1.23 (2026-12-19)

0.1.23, Rusterpret'i yöneten bir program için bir sayfanın hatalarıyla ilgilidir. Şimdiye kadar bir panik, ulaşılan bir sınır ve bir ret gövdede tek bir metin olarak geliyordu ve tek veri, dört değerli `X-Rusterpret-Error` başlığıydı. Artık aynı yanıt ne olduğunu, nerede olduğunu ve hangi çağrılar üzerinden olduğunu veri olarak da söylüyor; HTTP API üzerinden ve MCP'nin iki yolundan. Var olan hiçbir şey değişmedi: 0.1.22'nin metnini okuyan bir program aynı metni okur. Testler ayrıca, bir Mac'in onları elle tutulan bir liste olmadan çalıştırabileceği biçimde düzenlendi.

### Bir sayfanın hatası veri olarak

- **Yeni bir üye, `error`,** `run`, `get` ve `evaluate` yanıtlarında, reddedilen bir sayfa için `describe` içinde ve `log` içinde isteğin satırında: `X-Rusterpret-Error` değerini taşıyan `class`, `kind`, `status`, `message`, `function`, dosya, satır ve sütunla `location` ve çağrı zinciri olan `trace`. Tarayıcının yolu bir başlık daha alır: `X-Rusterpret-Error-Kind`. README her parçayı “İşlemler” başlığı altında anlatır.
- **Yirmi tür, her biri bir testin ürettiği:** bir panik için `panic`, `overflow`, `division`, `index`, `unwrap_none`, `expect_none` ve `unwrap_err`; bir sınır için `stack`, `steps`, `memory` ve `lock`; `abort`, `exit` ve `access`; `unsupported`, `outside` ve `hidden`; `response`; `diagnostic` ve `compiler`. Bir paniğin türü, mesajın metninden değil, paniğin içinden geçtiği standart kütüphane işlevinden gelir; bu işlevler sabitlenmiş toolchain'in kaynağında okundu. Listede olmayan bir yol `panic` olur, asla başka bir tür olmaz.
- **Mesaj ve yer, yerel Rust'ınkidir.** Başarısız olmanın ya da bitmenin 54 yolunu içeren tek bir dosya, `tests/programs/errors.rs`, yerel olarak derlenir ve sunulur. Yerel olarak paniğe giren 46 yol için `error` içindeki mesaj, dosya, satır ve sütun yerel çıktınınkilerdir; HTTP API, HTTP üzerinden MCP ve standart girdi üzerinden MCP ile, ve üç yol aynı veriyi verir. Bunların arasında bir closure içindeki, genel bir işlevdeki, kendi yerini adlandıran bir standart kütüphane işlevindeki (klasörü için `<toolchain>` ile verilir) panik, `catch_unwind` ile yakalanan ve hata olmayan panik, `resume_unwind`, bir başkası geri sarılırken bir yıkıcıda oluşan ve `abort` olan panik ve `std::process::exit` vardır.
- **Yerel bir kütüphane ve bir kayıt defterinin crate'i.** Bir yol bağımlılığındaki panik, `mylib/src/lib.rs` dosyasını `cargo run` komutunun adlandırdığı satır ve sütunla adlandırır ve çağrı zinciri kütüphanenin işlevlerini yerleriyle adlandırır. Cargo home içindeki bir crate'in içindeki panik, `<cargo-home>` ile yolun kalanını `cargo run` komutunun satır ve sütunuyla adlandırır.
- **Çağrı zincirinde en fazla 32 giriş vardır,** en içteki önce. Sayfanın ya da yerel bir kütüphanenin işlevi, içinde bulunduğu çağrının dosyası, satırı ve sütunuyla, standart kütüphanenin ya da bir bağımlılığın işlevi adıyla gelir. Daha uzun bir zincirden en içteki 24 ve en dıştaki 8 giriş kalır, böylece giriş noktası her zaman oradadır: 1,000 çağrı sınırına ulaşan bir özyineleme 32 girişle ve `omitted` 968 ile yanıt verir.
- **Sınırlar ve klasörden çıkmayanlar:** en fazla 4,096 bayt JSON tutan bir mesaj ve en fazla 256 baytlık bir ad; sunulan klasörün dışındaki bir dosya yalnızca yer tutucu olarak; bilerek hiçbir şey adlandırmayan bir rette `error` de hiçbir şey adlandırmaz, bunu arayüzün arkasındaki `[env]` testi yeni üye için de tutar. Playground'un sayfası bir sunucunun yanıtladığını yalnızca metin olarak yerleştirir, bunu bir test tutar.

### Bir Mac'te testler, elle tutulan bir liste olmadan

Mac'teki denetleyen ajan, 0.1.22'nin 50 testini bir ad listesiyle dışarıda bıraktı. Onun 2026-12-17 tarihli listesine göre testler artık kendileri karar veriyor:

- **Bir yetenek, bir test onu kullanmadan önce gösterilir.** Testlerdeki `Ground` bir sembolik bağ, bir sabit bağ ve bir bağın sabit bağını, adlandırılmış bir boru ve açıkken bir bağla değiştirilen bir klasör oluşturur ve başka bir hedefin standart kütüphanesinin kurulu olup olmadığına bakar. 24 test önce ona sorar ve eksik olanla birlikte `not run on this platform` yazar; bir test neyin gösterildiğini yazar.
- **Bir sunucunun bıraktığı süreçler, `/proc` olmayan yerde `ps` ile bulunur:** sunucunun altındakiler üst süreçlerine göre, o çalışırken not edilir, onların önderlik ettiği süreç gruplarındakiler de; her biri numarası ve başlama anıyla bilinir. İlk biçim `ps` komutuna yalnızca ortamı soruyordu ve denetimin Mac'inde hiçbir şey bulamadı; orada `ps`, `/bin/sleep` gibi bir sistem programının ortamını göstermez; boş bir liste, geride hiçbir şey kalmadığına dair her denetimi geçerdi. Bu yüzden `ps` çıktısının okunamayan bir satırı testi bitirir, her test geride süreç kalmadığını denetlemeden önce çalışan sunucunun altında rastlamış olması gereken süreç türünü adlandırır, kontrol süreci testlerin programının kendisidir ve bir test, işaretsiz çocukların üst süreçlerinin altında ve ondan sonra bulunduğunu tutar. Linux dışında `/proc` yüzünden yok sayılan üç test, adlandırılmış bir borunun oluşturulabildiği yerde çalışır. `RUSTERPRET_TEST_PS` ayarlıyken Linux makinesi de `ps` yolunu kullanır ve süreç testleri onunla geçer.
- **Bir testin çalıştırılmayan parçası yazılır.** Geçen bir test hiçbir şey yazdırmaz, bu yüzden `not run on this platform` satırı kayboluyordu. Böyle her parça artık bir dosyaya test ve gerekçeyle bir satır ekler, her çalıştırma için bir dosya, ve `testctl.py` bunların sayısını bildirir: Linux makinesinde iki, biçimleri ayırt eden bir dosya sisteminde başka biçimdeki bir adın iki durumu.
- **On beş test Linux dışında yok sayılır, her biri özniteliğindeki gerekçesiyle:** bilerek sunulan klasörün ya da bir oturumun sınırını zorlarlar, derleyicinin çalışmasını başka yere yöneltirler ya da cargo beklerken bir manifesti değiştirirler; denetim makinesi buna izin vermez. `CONTRIBUTING.md` onları listeler. `cargo test -- --ignored` onları çalıştırır.
- **Bunların hiçbiri yazıldığı sırada bir Mac'te çalışmamıştı.** Denetleyen ajanın orada bulduğu, “0.1.23'ün doğrulanması” başlığı altındadır.

### Güvenlik ve doğruluk: arayüzün arkasında sunulan klasörün dışındaki bir yer, yayımlandığı haliyle 0.1.15 ile 0.1.22'de

- **Arayüzün arkasında, bir çalışma zamanı hatasının gövdesi, bir sayfanın yazdırdıkları ve günlük, cargo home'un mutlak yolunu adlandırıyordu;** oradaki bir crate paniğe girdiğinde: `panicked at` ve kaynağının tüm yolu, sunulan klasörün dışında, kullanıcının adını içeren bir yer. Bağımsız inceleme bunu, yolu maskeleyen yeni üyeyi maskelemeyen gövdenin yanına koyarken buldu. Bir crate çalıştıran ilk sürüm olan 0.1.15'ten 0.1.22'ye kadar her sürümle, her biri kurulduğu haliyle gösterildi (`research/2026-12-19-0.1.23/place.txt`); toolchain'in bir yolu da aynı yoldan geliyordu.
- **Artık arayüz açıkken bu üçü tanılamaların yer tutucularını taşır:** `<cargo-home>`, `<toolchain>` ve `<cache>`. Arayüz olmadan yol, `cargo run` nasıl yazdırıyorsa öyle kalır. Bir sayfanın yazdırdığı, programın metnidir ve değiştirme orada böyle bir yol içeren her metne dokunur, sayfanın kendi yazdırdığına da. Yanıt veren bir sayfanın gövdesine dokunulmaz.
- **Açık: arayüzün arkasındaki bir program yolu hâlâ okuyup dışarı verebilir.** Değiştirme, Rusterpret'in kendi yazdığını kapatır: bir hatanın metni, çıktı ve günlük; yol orada cargo'nun ve derleyicinin yazdığı biçimde durur. Bir sayfa aynı yolu veri olarak okuyabilir, yakaladığı bir paniğin yeri olarak ya da bir crate'in `file!()` değeri olarak, ve onu döndürebilir ya da değiştirmenin bilmediği bir biçimde yazdırabilir; inceleyen bunu onaltılık ve tersten yaptı. `left_open_by_0_1_23_a_page_behind_the_interface_reads_the_place_of_a_crate_and_gives_it_out` testi bu durumu tutar. Bunu kaynağında kapatmak 0.1.24'ün ilk maddesidir.
- **Yakalanan bir panikten sonra bir iptal, yakalanan paniğin işlevini adlandırıyordu.** `nested` içindeki bir taşmanın çevresinde `catch_unwind`, ardından `run` içinde `std::process::abort()`, 0.1.22'de ``runtime error in `nested`: the program aborted`` yanıtını veriyordu. Makine son paniği yakalandıktan sonra da tutuyordu. Artık yakalanan bir panik unutulur ve gövde `run` der.

### 0.1.23'ün adayında incelemenin buldukları

`acdd58b` durumunda, hiçbiri yayımlanmadı. İnceleyen, yerel programın yanına kendi 71 durumunu koydu; bunların 61'i uyuştu:

- **Yakalanan bir panikten sonraki iptal ya da çıkış, yakalananın yerini ve zincirini alıyordu;** yukarıdaki gövdeyle aynı nedenden.
- **`std::panic::panic_any` ne mesaj, ne yer, ne zincir veriyordu,** çünkü üyenin okunduğu işleyiciden geçmez. Artık mesaj, standart kütüphanenin yükten kendisinin çıkardığı şeydir, `Box<dyn Any>` ya da bir `&str` veya `String` metni; yer ve zincir de yerel Rust'ın yazdırdığı gibi çağrınınkilerdir; gövde artık aynı satırı taşır, eskiden `a panic without a message left the page` diyordu. `resume_unwind` yerel olarak hiçbir şey yazdırmaz ve burada yer taşımaz.
- **`pow` ile `strict_` yöntemlerinin taşması `panic` idi,** çünkü kendi işlevleri üzerinden paniğe girerler. Artık `overflow` olurlar, her biri yerel programın yanında bir durumla; `strict_div` olağan bölmeden geçer, sıfıra bölmede `division`, ötekinde `overflow`.
- **İlk düzeltme iki boşluk bıraktı; bunları onda koordinatör ve inceleyen buldu.** Arayüzün arkasında bir yerin değiştirilmesi, bir sayfanın yazdırdığını yalnızca tümü metin olduğunda alıyordu: panikten önce UTF-8 olmayan tek bir bayt, ve yol geri geliyordu. Artık baytlar üzerinde çalışır. Bir crate'in içinde fırlatılan bir yük de sayfadaki çağrının yerini alıyordu, oysa yerel Rust crate'teki yeri adlandırır; artık yer almaz.
- **Mac'te `ps` üzerinden ilk yol hiçbir şey bulmadı ve çalıştırılmayan parçaların satırları yutuluyordu,** bir Mac'teki testlerle ilgili bölüme bakın.

### 0.1.23'te henüz desteklenmeyenler

- Yorumlayıcının kendi hatası `error` taşımaz; bunu durum kodu, başlığı ve gövdesi söyler.
- Bir crate'in ya da standart kütüphanenin içinde `panic_any` ile fırlatılan bir yük, mesajı ve çağrı zinciriyle, yersiz gelir: yerel olarak yer crate'in içindekidir ve onu `printed` taşır. Gövde bunun için 0.1.22'deki gibi `a panic without a message left the page` der.
- Bir isteğin belleğinin dışındaki okuma ya da yazma (`access`) ve sayfanın bir işlevi içinde ulaşılan adım ya da bellek sınırı, işlevle ve satırsız gelir.
- Bir üyenin ya da bir yol bağımlılığının, ikisini bir sayan bir dosya sisteminde, klasörününkinden başka bir Unicode biçimindeki adı 501 olarak kalır. Aynı ad için aynı klasörü almak üzere, bir üyenin her denetiminin klasörün taşıdığı adla çalışması, cargo için kopyanın ise yazılan adı tutması gerekirdi ve Linux makinesinin hiçbir dosya sistemi bu durumu gösteremez; bir Mac'teki bir tura bırakıldı.
- 0.1.22'nin listeledikleri: kökünde paket olmayan workspace'ler, sayfanın yanında `default-members`, arayüzün arkasındaki desenler, build betikleri ve prosedürel makrolar.

### Testler

- Test takımında 372 test var; 0.1.22'de 362 vardı: 365'i `quick` içinde çalışır, yedisi orada yok sayılır; bunlar benchmark, dayanıklılık koşusu, soğuk başlangıcın dört testi ve testlerin kendi süreci olarak başlattığı bir yardımcıdır. Bir test, README'deki `error` örneğinin, sunucunun README'deki sayfa için verdiği şey olduğunu tutar. Yeni olanlar: üç yoldan yerel programın yanında hata kataloğu, 1,000 ve 100 çağrılık zincirle birlikte tür olarak bir isteğin sınırları ve kenarları, günlük ve `evaluate`, `cargo run` yanında yerel kütüphane ve crate, `/proc` yanında `ps` yolu ve gösterilen yetenekler. Önceki sürümlerin altı testi de yeni başlığa ya da yeni üyeye bakar: sınırına ulaşan kilit, başarısız olan analiz, `panic = "abort"`, arayüzün arkasındaki `[env]`, playground'daki tanılama ve üç denetim daha yapan referans istemcisi.
- Testler için yeni bir crate, `rusterpret-test-faulty`, kendi kodunun içinde paniğe girer.
- Yeni kodun ve testlerdeki süreç denetiminin 25 mutasyonu oluşturuldu (`research/2026-12-19-0.1.23/mutations.txt`): 25'i de testlerini kırmızıya çevirir. İnceleme, aday üzerinde kendi 14 mutasyonunu oluşturdu, bunlardan ikisi yeşil kaldı; süreç denetimi üzerinde de üç tane, hepsi yeşil kaldı; beşinin her biri için test yazıldı.

### Ölçülenler

crates.io'dan kurulduğu haliyle 0.1.22'ye karşı, iki program sırayla, başka bir kullanıcının bir süreci bir işlemciyi tutarken bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Yanıt veren bir istek, eskiden neye mal oluyorsa ona mal olur.** 7 satırlık bir sayfanın değişikliğinden sonraki ilk istek 0.1.22 ile 6.44 ila 6.69 ms'nin yanında 6.52 ila 6.65 ms, 196 satırlık sayfada 37.49 ila 39.03 ms'nin yanında 36.38 ila 36.72 ms sürer ve benchmark'ın öteki her satırı biri dışında örtüşür: en küçük sayfanın değişmemiş bir isteği iki düzeyde durur, 0.145 ila 0.158 ms ve 0.168 ila 0.196 ms, iki geçiş boyunca iki programın çalıştırmalarında aynı biçimde. Neden belirlenmedi.
- **Başarısız olan bir istek arayüz üzerinden daha fazlasını taşır.** `run` işlevinin bir çağrı altındaki bir taşma için `run` yanıtı 496 baytın yanında 873 bayt tutar ve 0.372 ila 0.431 ms'nin yanında 0.444 ila 0.501 ms sürer; 100 çağrının altında 501 baytın yanında 2,697 bayt ve 0.434 ila 0.503 ms'nin yanında 0.435 ila 0.552 ms; 1,000 çağrı sınırına kadar bir özyineleme 388 baytın yanında 2,468 bayt ve 0.334 ila 0.397 ms'nin yanında 0.358 ila 0.461 ms. Tarayıcının yolundan baytlar aynıdır ve süreler örtüşür. Bu üç geçiş, başka bir ajan makinede derleme yaparken bir kez çalıştı.
- **24 sayfayla bellek:** her sayfanın ikinci düzenlemesinden sonra sunucu 82.3 MiB'nin yanında 82.8 MiB, analiz süreci 134.1 MiB'nin yanında 135.0 MiB tutar. Komutların yerleri yalnızca bir sayfanın ve yerel bir kütüphanenin işlevleri için tutulur.
- **Bu ölçümün bulduğu ve yinelenmeden önce düzeltilen:** bir sayfanın her hazırlanışı 0.1.22'ye göre 2.6 ms daha uzun sürüyordu, aşağıdaki hatalara bakın.
- **Üç satır daha hızlıdır ve incelenmedi:** `math.rs` 3.374 ila 3.404 ms'nin yanında 3.115 ila 3.198 ms, `integers.rs` 8.911 ila 9.426 ms'nin yanında 8.305 ila 8.394 ms ve adım sınırının durdurduğu bir istek 517.1 ila 524.4 ms'nin yanında 488.8 ila 491.4 ms.
- **Program yüzde 2.3 daha büyüktür:** 2,471,544 baytın yanında 2,528,600 bayt.
- 0.1.23'ün hiçbir şeyi bir Mac'te ölçülmedi.

### 0.1.23'ün doğrulanması

`testctl.py full`, `bdcfc51` üzerinde, yalıtılmış bir kopyada, referans istemcisiyle geçti. Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçimi ve lint'i, 7'si yok sayılan 365 test, playground'un sayfası, TypeScript SDK 1.32.2 ile denetim, ikisi eskisi gibi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797694880 tohumuyla 20,000 tur boyunca derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing, hiçbirinde bütçe içinde bir şey bulunmadı, 4 testle 540 s süren soğuk başlangıç ve paket. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmamış: hiçbir şey. Kurulu bir zamanlama yok. Ondan önceki bir çalıştırma, `bfd29dd` üzerinde, 1797690842 tohumuyla derin rastgele çalıştırmada başarısız oldu ve öteki on altı alanda geçti (`research/2026-12-19-0.1.23/full/`); bulduğu şey aşağıdaki hatalar arasındadır. README'nin komutları `873a999` release derlemesinde çalıştı. Bütün bunlarda program `873a999` programıdır: sonraki commit'ler testleri, belgeleri ve kayıtları değiştirir.

Bu çalıştırmadan sonra yalnızca belgeler değişti; `quick` son durumda 365 testle geçti.

Kodu yazmamış bir ekip ajanı, adayı yerel Rust'ın yanında üç turda denetledi (`review-0.1.23` dalı, `research/2026-12-19-0.1.23-review/`). `acdd58b` üzerinde, kendi 71 durumuyla, yukarıda adı geçen üç hatayı buldu (yakalanan bir panikten sonraki iptal, `panic_any`, `pow` taşması) ve yayımlanmamasını söyledi. `a916e90` üzerinde bunlar düzeltilmişti ve UTF-8 olmayan çıktıyı ve bir crate'in içinde fırlatılan yükü buldu. `0fd5a12` üzerinde beşinin de düzeltildiğini ve bir sayfanın bir crate'in yolunu kendisinin okuyabildiğini buldu; bu, koordinatörün kararıyla açık ve belgelenmiş durumda. `873a999` ile olan farkı ve testlerdeki `bdcfc51` üç satırını okudu, çalıştırmadı. Arayüz olmadan 106 yanıt ve sunucunun çıktısı, yukarıda adı geçen gövdeler ve günlüğün bir satırının yeni alanı dışında bayt bayt 0.1.22'ninkilerdi. Ürün üzerindeki 11 mutasyonunun hepsi sonunda bir testi kırmızıya çevirdi. Bu ajanın denetlemedikleri: macOS, bütün olarak `quick` ve `full`, ve bir tarayıcıda playground.

Apple Silicon'lu bir Mac'te (macOS 27.3, APFS) “Rusterpret Debugger” ajanı `a07c2e6`, `4fb184c` ve `a916e90` durumlarını çalıştırdı (`research/2026-12-19-0.1.23/mac-a07c2e6/`, `mac-4fb184c/`, `mac-a916e90/`). `a07c2e6` üzerinde: bir taşma ve standart kütüphanenin içindeki bir panik, HTTP API ve MCP üzerinden yerel Rust'ın mesajını, dosyasını, satırını ve sütununu verdi; `ps` yolu ise `/bin/sleep` için hiçbir şey bulmadı, bu da süreçlerin nasıl bulunduğunu değiştirdi. 368 testten 283'ü çalıştı ve geçti, 8'i daha onun kapattığı adlandırılmış boru sondasında geri döndü, 1'i başarısız oldu, 24'ü bir öznitelikle yok sayıldı ve 52'si makinesinin kuralları gereği dışarıda bırakıldı. `4fb184c` üzerinde: işaretsiz iki çocuk, kabuklarının altında ve ondan sonra numara, başlangıç ve grupla bulundu; bunun testi, hâlâ `/bin/sleep` işaretini isteyen bir parçada bir kez daha başarısız oldu; `a916e90` bu parçayı testlerin yardımcısıyla değiştirdi. Elle tutulan bir liste olmadan `cargo test` orada 0.1.23 için çalışmadı. `a916e90` üzerinde hiçbir şey başarısız olmadı: 371 testten 292'si tümüyle geçti, 2'si `/proc` karşılaştırması olmadan geçti, 8'i adlandırılmış boru sondasında geri döndü, 25'i bir öznitelikle yok sayıldı ve 44'ü makinesinin kuralları gereği dışarıda bırakıldı; iki süreç testi de geçti ve MCP üzerinden `panic_any`, `pow` taşması ve yakalanan bir panikten sonraki iptal, incelemenin istediği gibi yanıt verdi. Programı yayımlanandan yalnızca `873a999` içinde düzeltilen uzunlukla ayrılan `0fd5a12` üzerinde de hiçbir şey başarısız olmadı: klasöründen başka büyük-küçük harfle yazılmış bir cargo home ile gövde, `printed` ve günlük oradaki bir crate'i baştan sona `<cargo-home>/vendor/…` olarak adlandırdı; 371 testten 290'ı tümüyle, 2'si kısmen geçti, 8'i adlandırılmış boru sondasında geri döndü, 25'i yok sayıldı ve 46'sı dışarıda bırakıldı. Bu yazıldığında bir Mac'te çalıştırılmamış olanlar: adlandırılmış boru gerektiren süreç testleri, yalnızca kaynağında okunan tarayıcıdaki playground ve bir yolu kendisi okuyan bir sayfa.

### 0.1.23'ün yayını

2026-12-19'da yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.23` etiketiyle `aa8f23b` commit'i, bu etiketin release'i ve crates.io'da `rusterpret` 0.1.23 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı. Crate, yayın yönteminin sırasına aykırı olarak etiket gönderilmeden yaklaşık bir dakika önce yayımlandı: ilk gönderim başarısız oldu ve başarısızlığı bir sonraki komutu durdurmadı. İkisi de aynı commit'ten gelir; aşağıdaki hatalara bakın.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-19-0.1.23/publication/`); bu sırada başka bir ajan makinede derleme yapıyordu:

- README'deki tek satırlık kurucu, GitHub'dan alınarak `rusterpret` 0.1.23'ü crates.io'dan boş bir dizine kurdu (`--root`). Toolchain zaten makinedeydi. Tüm çalıştırma 16.9 saniye, derleme 14.6 saniye sürdü; başladığında yük 7.1 idi. Kurulan komutun ilk başlatması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.9 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,528,664 bayttır, checkout'taki derlemeden 64 fazla; bu incelenmedi.
- Bu sürümde yeni olan, kurulan komut ve `--api` ile. README'deki sayfa `x=2000000000` ile tarayıcıya 500, `X-Rusterpret-Error: runtime`, `X-Rusterpret-Error-Kind: overflow` ve 0.1.22'nin metniyle yanıt verdi; `run` ise README'nin gösterdiği `error` üyesiyle: `overflow`, `attempt to multiply with overflow`, `hello.rs` satır 2 sütun 5 ve iki çağrı. `x=7` ile `error` olmadan 200 yanıtını verdi. Sonu olmayan bir özyineleme `stack` ile yanıt verdi: 1,000 çağrının 32'si, `truncated` ve `omitted` 968, en içteki `down` ve en dıştaki `run`. Tür hatası olan bir sayfanın `describe` yanıtı, `mismatched types` ve yeriyle `diagnostic` taşıdı. `log`, başarısız olan üç isteğin satırlarında hatayı taşıdı.
- Bir güncelleme: aynı satır, kurucunun `rusterpret` 0.1.22'yi koyduğu bir dizin için çalıştırıldığında onu 15.0 saniyede 0.1.23 ile değiştirdi, derleme 14.3 saniye. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 16.2 saniye sonra yazdırdı, `hello.rs` dosyasını `42` ile sundu. 0.1.22'nin klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,528,664 bayttır.
- Boş bir ev dizini ve asgari bir ortamla taklit edilen, Rust olmayan bir makinede: aynı satır rustup'ı, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB), ardından `rusterpret` 0.1.23'ü kurdu. Toplam 64.7 saniye, derleme için 21.7 saniye, 7.7 yükte. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 20'nin üzerindeki bir yükte 32.9 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Bu başlatma kurulumdan birkaç dakika sonra çalıştı, çünkü ilk çağrıda denetimin bir betiği eksikti. Orada kurulan komut 2,532,928 bayttır, boş bir dizine kurulandan 4,264 fazla; bu incelenmedi.
- Deponun yeni bir klonu, `v0.1.23` etiketiyle `aa8f23b` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında 365 geçen ve 7 yok sayılan testle 188.5 saniyede geçti. Bir kez çalıştı.
- Apple Silicon'lu bir Mac'te (macOS 27.3, arm64) “Rusterpret Debugger” ajanı 0.1.23'ü crates.io'dan `--locked` ile yeni bir cargo home'a kurdu (`research/2026-12-19-0.1.23/mac-published/`). Paket, etiketin commit'ini adlandırır: `aa8f23b`. Tek bir sunucu süreci bir sayfayı 200 ve `113` ile, sayfanın üzerine yazıldıktan sonra 200 ve `227` ile yanıtladı. Kurulan komut MCP üzerinden `tests/programs/errors.rs` dosyasının üç durumu için yerel Rust'ın orada verdiğini verdi: `panic_any` ile fırlatılan bir değer için `errors.rs:101:15` yerinde `Box<dyn Any>`, `<toolchain>/lib/rustlib/src/rust/library/core/src/num/mod.rs:437:5` yerinde `attempt to exponentiate with overflow`, ve yakalanmış bir panikten sonraki bir abort için `errors.rs:90:25` yerinde `abort` türü; yerel Rust burada SIGABRT ile biter ve yer adlandırmaz. Büyük-küçük harfi farklı yazılmış bir cargo home ile gövde, `printed` ve log yolu değil `<cargo-home>` adını verdi. Etiketin 372 testinden, her biri tek başına ve hedef adlandırılmadan çalıştırıldığında, 290'ı tam olarak geçti, 2'si bir bölümü olmadan geçti (bellek tepe değeri, `/proc` üzerinden karşılaştırma), 8'i ajan `mkfifo` komutunu değiştirdiği için tüm gövdesi atlanmış olarak ok bildirdi, hiçbiri başarısız olmadı, 25'i yok sayıldı ve 47'si denetim makinesinin kuralları gereği dışarıda bırakıldı. İlk checkout'u etiket yerine aynı adlı dalı almıştı; sayılan çalıştırma etiketin tam adını kullandı.
- Yayından önce aynı ajan orada `0fd5a12` commit'ini çalıştırmıştı (`research/2026-12-19-0.1.23/mac-0fd5a12/`); yukarıdaki doğrulama bu çalıştırmayı adlandırmaz: 371 testinden 290'ı tam olarak geçti, 2'si bir bölümü olmadan, 8'i tüm gövdesi atlanmış olarak ok bildirdi, hiçbiri başarısız olmadı, 25'i yok sayıldı ve 46'sı dışarıda bırakıldı.
- crates.io'nun 0.1.23 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. Bu yazıldığında MCP Registry en yeni sürüm olarak 0.1.21'i listeliyordu; ne 0.1.22 ne de 0.1.23 orada kayıtlı. Kayıt koordinatörün adımıdır ve orada olduğunda kaydedilir.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.23'teki hatalar ve öğrettikleri

- **İlk ölçümü, ölçen kişi bozdu.** `measure.py` çalışırken geliştirici, Mac'in istediği düzeltme için aynı iş parçacığında derleme yaptı ve test çalıştırdı; bozulan bir koşuyu betiğin yineleyeceğine güvendi. Betik yalnızca eşiğini aşanı fark eder. Ölçüm durduruldu ve atıldı; kod ve testler dinlenirken baştan bir kez daha çalıştı. Kural: bir ölçüm çalışırken, ölçen iş parçacığı belge yazar, başka hiçbir şey yapmaz.
- **Durum sabit olarak bildirildikten sonra ürün kodu değişti.** Üç araç açıklaması, inceleyenin ve Mac'in aldığı commit'ten sonra programa yazıldı. Yalnızca sözcükler, ama yayımlanıyorlar ve bir denetim okuduğu durum için geçerlidir. Kural 0.1.21'den beri vardı; eksik olan, bir açıklamayı kod saymaktı. Sabit durum, farkı gösteren komutla birlikte yeniden adlandırıldı.
- **Geride hiçbir şey kalmadığına dair bir denetim, yazıldığı platformda hiçbir şeyi tutmuyordu.** `ps` yolu Linux'ta, orada zorlanarak denendi; orada `ps` kullanıcının her sürecinin ortamını gösterir. macOS'te bir sistem programınınkini göstermez ve liste tam da testlerin aradığı yardımcılar için boştu. Bir yolu başka bir platformda zorlamak kodun çalıştığını gösterir, zemininin orada taşıdığını değil. Kural: boş bir liste bekleyen bir denetim önce aradığını bulmalıdır; aynı makinede, aynı koşuda.
- **Arayüzün arkasında görünen şeydeki bir değişiklik, `full` öncesinde derin çalıştırmadan geçirilmedi.** Bir yerin değiştirilmesi, bir sayfanın yazdırdığındaki toolchain yolunu da yakaladı ve incelemenin 172 sayfasının testi bu çıktıyı yerel programla bayt bayt karşılaştırır. `quick` girdilerinin bir örneklemini çalıştırır ve geçti; `full` hepsini çalıştırdı ve 45 dakika sonra `random-deep` alanında başarısız oldu. Karşılaştırma artık toolchain klasörü için yer tutucuyu okur, başka hiçbir şeyi değil; çıktının bir satırını değiştiren bir mutasyon onu hâlâ kırmızıya çevirir ve `full` yeniden çalıştı. Kural: arayüzün arkasındaki bir yanıtın içerdiği şeydeki bir değişiklik, `full` öncesinde derin karşılaştırmayı çalıştırır.
- **Geri alınamayan bir adım, başarısızlığını bir borunun yuttuğu bir komutun arkasında çalıştı.** `main` ile etiketin gönderimi, çıktısı `tail` içinden geçirilerek `cargo publish` ile tek bir zincirde yazılmıştı. Gönderim başarısız oldu, çünkü sunucudaki çalışma dalı etiketin adını taşıyordu, `v0.1.23`; zincir `tail` komutunun başarısını gördü ve crate'i yayımladı. Gönderim hemen tam adlarla yinelendi; etiket ve crate aynı commit'tir. Kurallar, artık yayın yönteminde: her adım, çıkış kodu bir sonrakinden önce okunan ayrı bir komuttur ve bir çalışma dalı asla bir etiketin adını taşımaz.
- **Bir uzunluk, saydığı listenin yanında duruyordu ve bir düzeltme yalnızca listeyi değiştirdi.** `panic_any` düzeltmesi, bir isteğin çevresindeki işlevlere yedincisini ekledi; bunların tutulan bir listesinin yeniden alınmak için sahip olması gereken sayı altı kaldı. Hiçbir şey yanlış yanıt vermedi: bir sayfanın her hazırlanışı işlevleri yeniden arıyor ve 0.1.22'ye göre 2.6 ms daha uzun sürüyordu. Ölçüm bunu üç çiftin hepsinde buldu. Geliştirici ilk çifti görmüş, geçişi durdurmuş, sonra betik bir dosyayı yeniden yazarken onu okumuş, farkı makinenin yayılımı sanmış ve bunu bildirmişti; bittikten sonra okunan tüm aşama başka bir şey söylüyordu. Liste artık o uzunlukta bir dizidir, böylece derleyici ikisini bir arada tutar. Kural: bir ölçümün dosyası ancak çalıştırma onu yazmayı bitirdiğinde okunur ve üçte birlik bir fark, aynı programın iki çalıştırması onu göstermedikçe yayılım değildir.
- **Bir parçanın çalışmadığını söyleyen satır, kimsenin okumadığı yere yazdırılıyordu.** Test düzeneği bir testin çıktısını yalnızca başarısız olduğunda gösterir. İnceleyen bunu okuyarak buldu; satırlar artık sayılan bir dosyaya gidiyor.

## 0.1.22 (2026-12-19)

0.1.22'nin konusu workspace'ler. `Cargo.toml` dosyası kendi paketinin yanında üyeler adlandıran bir proje şimdiye kadar 501 yanıtını veriyordu. Önce böyle 41 projeden oluşan bir matris `cargo run` yanına kondu; kurulu 0.1.21 ile ve yalnızca bu reddin kapatıldığı bir derlemeyle: hiçbir proje `cargo run` çıktısından başka bir değerle yanıt vermedi, bir kalıpla adlandırılan üyeler `cargo run` çalışırken 500 yanıtını verdi ve bir biçim `cargo run` başarısız olurken yanıt verdi. Ret kalktı, kalıplar izleniyor ve artık 49 proje olan matris testlerin bir parçası. Sürümden önce, kodu yazmamış bir ajan ve bir Mac'teki denetleyen ajan yanlış bir yanıta, bekleyen bir sunucuya ve arayüzün arkasındaki bir programın gizli dosyalar hakkında sorabileceği bir soruya giden yollar buldu; biri yayımlanmış 0.1.19 ile 0.1.21 arasındaki sürümlerdeydi. Bunlar kapatıldı ve aşağıda anlatılıyor. 0.1.22, 0.1.21 üzerine, Linux'ta (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) geliştirilir ve test edilir.

### Workspace'ler

- **Üyeleri olan bir workspace çalışır.** Sayfa, eskisi gibi, workspace'in kökündeki pakettir ve üyeleri her yol bağımlılığı gibi yerel kütüphanelerdir: sayfa onları kullanır, birindeki değişiklik sonraki istekte yeni sonucu verir ve lockfile, kimsenin kullanmadığı üye de dahil her üyeyle birlikte, `cargo run` tarafından yazılanın aynısıdır. Bir yol bağımlılığının yanındaki boş bir `[workspace]`, yani o kütüphaneyi kendiliğinden üye yapan biçim de reddediliyordu; artık çalışır.
- **Bir workspace'in üyelerine verdikleri, cargo nasıl alıyorsa öyle alınır:** sürüm ve sürüm yılıyla (edition) `[workspace.package]`; bir yolla, feature'larla ve isteğe bağlı olarak alınan, dev ve build bağımlılıklarında da geçerli `[workspace.dependencies]`; isteyen üyeler ve sayfa için `[workspace.lints]`; `[workspace.metadata]`; kökün profilleri ve `resolver` ayarı, tek bir paket için profil de dahil. Bir üyenin manifestindeki profile, cargo'da olduğu gibi, bakılmaz.
- **Kimsenin kullanmadığı bir üye yoldan çekilir.** İstediği hiçbir feature, sayfayla paylaştığı bir üyeye ulaşmaz; resolver 1, 2 ve 3 ile. Build script'i ve prosedürel makrosu hiçbir yerde çalışmaz; bunu, böyle bir script'in bırakacağı bir işaretle bir test güvence altına alır. Kaynağı okunmaz; bu yüzden derlenmeyen bir kaynak hiçbir şeyi durdurmaz. Sayfanın kullandığı ve build script'i olan bir üye, her yerel kütüphane gibi, 501 ve adıyla reddedilir.
- **Bir kalıpla üyeler.** `members = ["crates/*"]`; `*`, `?` ve köşeli ayraç içindeki bir kümeyle, yolun herhangi bir bölümünde izlenir ve `exclude`, cargo'daki gibi klasörleri dışarıda bırakır. Bir testte 18 kalıp `cargo run` yanında durur: noktayla başlayan bir ad bulunur, `[!ab]` dışlar ama `[^ab]` dışlamaz, bir dosyaya rastlayan kalıp ondan üye almaz ve hiçbir şeye rastlamayan kalıp cargo nasıl başarısız oluyorsa öyle başarısız olur. `members` ve `exclude` içinde bir yolun önündeki `./`, cargo nasıl alıyorsa öyle alınır. `**` içeren bir kalıp 501 ile reddedilir; 256'dan fazla klasöre rastlayan, uğruna 4096'dan fazla klasör girdisi okunacak olan ve 255 karakterden uzun ya da 16'dan fazla `*` içeren bir bölümü olan kalıp da öyle.
- **Programlar için arayüz açıkken `members = ["crates/*"]` 501 yanıtını verir.** cargo'nun bir kalıbı noktayla başlayan adlara rastlar; bu yüzden yanıtı, arayüzün arkasındaki bir programa böyle bir adın orada olup olmadığını söylerdi. Orada bir bölümü `*`, `?` ya da noktayı içeren bir kümeyle başlayan bir kalıp reddedilir ve yanıt çıkış yolunu adlandırır: arayüzle de arayüz olmadan da çalışan `members = ["crates/[a-z]*"]` ya da üyeleri tek tek adlandırmak. Arayüz olmadan `crates/*`, cargo'daki gibi çalışır.
- **Bir kalıbın altındaki klasör izlenir.** Oraya gelen bir klasör, manifestini sonradan alan bir klasör ve giden bir klasör, yeniden başlatma olmadan ve daha önce okunmuş hiçbir dosya değişmeden, sonraki istekte workspace'i değiştirir; lockfile bunu izler. Klasör içindeki adlarla izlenir; bu yüzden gelen bir üye, klasörün zamanı `tar` ve `rsync -t` gibi geriye alındığında da görülür. Aynısı, bir ajanın arayüzün `write` işlemiyle yazdığı bir üye için de geçerlidir.
- **Bir üye, manifesti okunmadan önce bir yol bağımlılığının denetimlerinden geçer:** bir bağlantı üzerinden ya da sunulan klasörün dışında ulaşılan bir üye ile manifesti olağan bir dosya olmayan bir üye 501 ile reddedilir; arayüz açıkken noktayla başlayan bir adın altındaki üye de reddedilir. `.m/*` altındaki bir üyenin manifesti yerindeki adlandırılmış bir boru, arayüz açıkken hemen 501 ile yanıtlanır. `exclude` ile adlandırılan bir klasör, cargo'da olduğu gibi, ne denetlenir ne okunur: manifesti yerindeki adlandırılmış bir boru hiçbir şeyi durdurmaz. Mutlak bir yolla adlandırılan bir üye, cargo'ya sorulmadan önce reddedilir.

### `cargo run` komutunun sayfayı çalıştırmadığı yerler

- **Kökteki paketi içermeyen `default-members` 501 ile reddedilir.** Böyle bir klasörde `cargo run` varsayılan üyeler arasında bir ikili arar ve sayfayı almaz; deneme derlemesi orada sayfayla birlikte 200 yanıtını veriyordu. Gerekçe `default-members` ile `cargo run -p` komutunu adlandırır.
- **Kökteki paketin yanında bir üyeyi adlandıran `default-members` da 501 ile reddedilir.** Böyle bir klasörde `cargo run` her varsayılan üyeyi derler ve onların feature'larını sayfanınkilerle birleştirir. Sayfanın kullandığı bir kütüphanenin bir feature'ını açan bir varsayılan üyeyle `cargo run`, sayfa tek başına `1` yazdırırken `100` yazdırdı; resolver 1, 2 ve 3 ile. Derlenmeyen bir varsayılan üye `cargo run` komutunu durdurur; kendi ikilisi olan bir varsayılan üye ise cargo'yu hangi ikiliyi çalıştıracağını bilemez durumda bırakır. İlk aday yalnızca son biçimi reddediyor, diğerleri için `1` ile 200 yanıtını veriyordu; bunu bağımsız inceleme buldu. `default-members = ["."]` ile ya da bu anahtar olmadan sayfa eskisi gibi çalışır.
- **Workspace'in biçimi yüzünden verilen bir ret lockfile yazmaz.** Denetleyen ajan Mac'te, 0.1.21'in sonradan reddettiği bir projenin başlangıcında `Cargo.lock` yazdığını buldu; oysa `cargo run` orada bir tane yazmadan önce başarısız olur. Kökünde paket olmayan bir workspace, yukarıdaki iki `default-members` biçimi, `**` içeren bir kalıp ve fazla büyük bir manifest için ret artık lockfile'dan önce gelir; bunu testler güvence altına alır.
- **Sunulan klasörün üstteki bir workspace'in üyesi olması reddedilmeye devam eder;** arayüz kapalıyken artık bu gerekçeyle: böyle bir projenin lockfile'ı, profilleri ve `[patch]` tablosu sunulan klasörün dışındadır. Ne sunulan klasöre ne de üstüne bir şey yazılır.

### Güvenlik ve doğruluk: 16 MiB'den büyük bir yerel kütüphane manifesti, yayımlandığı haliyle 0.1.19 ile 0.1.21'de

- **16 MiB'den büyük bir yerel kütüphanenin `Cargo.toml` dosyasındaki bir değişiklik görülmüyordu ve sayfa eski değerle yanıt vermeyi sürdürüyordu.** Bağımsız inceleme tarafından, manifesti 18 MB olan ve varsayılan feature'ı aynı uzunlukta başka biriyle değiştirilen bir yol bağımlılığıyla bulundu: `cargo run` önce `100`, sonra `1` yazdırır; crates.io'dan kurulduğu haliyle 0.1.19, 0.1.20 ve 0.1.21 iki seferde de `100` ile 200 yanıtını verdi. 0.1.18 böyle bir proje için 500 yanıtını veriyordu. Manifest cargo için bütünüyle okunuyordu, ama değişiklikler için yalnızca 16 MiB'ye kadar izleniyordu, ötesinde yalnızca “büyük bir dosya” olarak. 0.1.21, 17 MiB'lik bir kütüphane manifestinin kabul edildiğini yazmıştı; hata buydu.
- **Artık böyle bir manifest okunmadan, 501 ve gerekçeyle reddedilir ve hiçbir lockfile yazılmaz;** kullanılsın ya da kullanılmasın bir workspace üyesi için de, bir yol bağımlılığı için de. `cargo run` bu boyutta bir manifesti okur; böyle bir manifesti olan bir projenin burada çalışması için onu küçültmesi gerekir. Bir test üç biçimi arayüz olmadan ve arayüzle kurar, her birini küçükten büyüğe ve geri götürür ve büyük bir manifesti aynı uzunlukta değiştirir.

### 0.1.22'nin ilk adayında incelemenin buldukları

Yukarıdaki iki noktanın (kökün yanındaki `default-members` ve fazla büyük manifest) yanı sıra, `2dc276b` durumunda; hiçbiri yayımlanmadı:

- **Çok sayıda `*` içeren bir kalıp hazırlığı sonsuza dek tutabiliyordu.** Bir kalıbın bir adla karşılaştırılması, adı bölmenin her yolunu deniyordu; `*a*a*a*a*a*a*a*a*b`, 60 `a` harfinden oluşan bir ada karşı, `cargo run` hemen yanıt verirken 30 saniyeden fazla bekledi ve bir ajan böyle bir manifesti arayüz üzerinden yazabilirdi. Karşılaştırma artık yalnızca son `*` işaretine geri döner; 16'dan fazla `*` ya da 255'ten fazla karakter içeren bir bölüm reddedilir.
- **Bir bağlantının arkasındaki bir üyenin manifesti, üye reddedildiği halde açılıp okunuyordu.** Yanıt 501'di ve dosyadan hiçbir şey bir yanıta ya da günlüğe ulaşmadı; ama bağlantının arkasındaki dosya, sunulan klasörün dışındaki biri de, değişip değişmediğini görmek için her istekte açılıyordu. Bir üye artık ancak denetimlerinden geçtikten sonra izlenir; reddedilen bir üye bir bağlantıdan geçmeden izlenir, böylece bağlantı kalktığında proje sonraki istekte çalışır. Böyle bir bağlantının arkasında adlandırılmış bir boru varken ilk yanıt arayüz olmadan 30 saniye sürdü, çünkü gerekçe için cargo'ya gerçek klasörde soruluyordu; bir üye reddedildikten sonra bu soru artık sorulmaz.
- **Arayüzün arkasında bir kalıp, bir programa noktayla başlayan bir adın var olup olmadığını söylüyordu.** cargo'nun kalıpları böyle adlara rastlar ve `members = ["?env"]` için yanıt, orada ne bulunduğuna göre 200, 500 ya da 501'di; `[.]hid/secret` böyle bir adın altında tahmin edilen bir yol hakkında aynısını söylüyordu. Arayüz açıkken, bir kalıbın `*`, `?` ya da noktayı içeren bir kümeyle başlayan bir bölümü ve başında noktayla yazılmış bir bölümü artık herhangi bir klasör listelenmeden önce 501 ile reddedilir. `crates/[a-z]*` ve `crates/lib-*` arayüzün arkasında çalışır; `crates/*` yalnızca arayüz olmadan çalışır. Bir test on bir biçimi, her biri için böyle bir adın altı durumuyla kurar ve yanıtın, arayüzün tarif ettiği durumun, lockfile'ın ve günlüğün aynı olduğunu güvence altına alır.
- **`exclude = ["./m/out"]` dışarıda bırakmıyordu ve `members = ["./m/*"]`, `cargo run` çalışırken 500 yanıtını veriyordu.** İkisi de artık cargo nasıl alıyorsa öyle alınır.
- **Bir Mac'te, `members` içinde klasörünkinden farklı büyük/küçük harfle yazılmış bir ad “bir bağlantı üzerinden ulaşılan” olarak reddediliyordu.** Oradaki alışılmış dosya sistemi büyük ve küçük harfi birbirinden ayırmaz; bu yüzden `m/A`, `m/a` klasörüne ulaşır ve cargo onu alır. Hâlâ 501 ile reddedilir, artık adın klasörün taşıdığı ad olmadığı gerekçesiyle ve bir lockfile yazılmadan önce; “Rusterpret Debugger” ajanı tarafından bulundu. Linux'ta buna ulaşılamaz, bu yüzden yalnızca Mac'te denetlenir.

### 0.1.22'de henüz desteklenmeyenler

- Kökünde paket olmayan bir workspace, sunulan klasörün üstteki bir workspace'in üyesi olması, sayfayı dışarıda bırakan ya da onun yanında bir üyeyi adlandıran `default-members`, `**` içeren, 256'dan fazla klasöre rastlayan ya da bir bölümünde 16'dan fazla `*` bulunan bir üye kalıbı, mutlak bir yolla adlandırılan bir üye ve büyük ve küçük harfi ya da bir harfin iki Unicode biçimini birbirinden ayırmayan bir dosya sisteminde (APFS) `members` ya da `path` içinde klasördeki gibi yazılmamış bir ad.
- Bir üyenin ya da bir yol bağımlılığının 16 MiB'den büyük `Cargo.toml` dosyası.
- Arayüz açıkken, bir bölümü `*`, `?` ya da noktayı içeren bir kümeyle başlayan, `crates/*` gibi bir üye kalıbı. Arayüz olmadan çalışır.
- Bir bağlantı üzerinden, sunulan klasörün dışında ya da arayüz açıkken noktayla başlayan bir adın altında bulunan bir üye.
- `[patch]` ve `[replace]`, build script'i ya da prosedürel makrosu olan bağımlılıklar, `links` ve 0.1.21'in bunların ötesinde saydıkları.

### Testler

- Pakette 362 test var; 0.1.21'de 315 vardı: 356'sı `quick` içinde çalışır, altısı orada yok
  sayılır; bunlar benchmark, dayanıklılık koşusu ve soğuk başlangıcın dört testidir. Yenilerin 28'i
  matrisin durumlarıdır, her biri projesinin bir ikizinin `cargo run` sonucunun yanında; beşi
  yalnızca arayüz olmadan, çünkü üyelerini `crates/*` ile adlandırırlar. 20'si elle yazıldı: cargo
  yanındaki kalıplar, manifesti okunmadan önce bir üyenin denetimleri, lockfile yazmayan retler,
  klasörünün zamanı geriye alınmışken de gelen ve giden üye, kimsenin kullanmadığı bir üyenin build
  script'i, manifestinden sonra gelen kaynak, aynı uzunluktaki manifest, 16 MiB'den büyük manifest,
  kökün yanındaki `default-members`, bağlantının arkasındaki üye ve bağlantıya dönüşen manifest, bir
  harfin başka bir biçimiyle yazılmış ad, çok sayıda `*` içeren kalıp, bir yolun önündeki `./`,
  `exclude`, bir workspace'in altındaki sunulan klasör ve arayüzün arkasındaki hiçbir yanıtın
  noktayla başlayan bir ada bağlı olmadığını gösteren test. 0.1.21'in üyelerin reddini güvence
  altına alan bir testi kalktı.
- İlk adayda test olan matrisin iki durumu yukarıdaki kararlarla kalktı:
  `default-members = [".", "u"]` ve kimsenin kullanmadığı, 17 MiB'lik manifesti olan üye orada 200
  yanıtını veriyordu, artık 501 yanıtını veriyor; bunu yeni testler güvence altına alır.
- Yeni kodun 40 mutasyonu derlendi (`research/2026-12-17-0.1.22/mutations.txt`): 33'ü testlerini
  kırmızıya çevirir. Yeşil kalan yedisinden ikisi yalnızca bir başlatmanın ve bir isteğin süresini
  değiştirir; onu ölçüm gösterir. Biri, kökünde paket olmayan bir workspace'in ikinci bir reddini
  çıkarır; onu daha önceki bir ret kapsar. Biri, hiçbir şeyin bulunmadığı yerde bir kalıbın bir
  bölümünü tutar, biri de `exclude` ayarının kendisiyle adlandırılmış bir üyeyi çıkarmasına izin
  verir; cargo ikisi için de aynı yanıtı verir. Kalan ikisi, başka bir büyük/küçük harfle yazılmış
  adla ilgilidir; bunu yalnızca büyük ve küçük harfi birleştiren bir dosya sistemi gösterebilir.

### Ölçülenler

crates.io'dan kurulduğu haliyle 0.1.21'e karşı, iki program sırayla çalıştırılarak, başka bir
kullanıcının bir süreci bir işlemciyi tutarken bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar
[`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Her manifesti baytlarıyla izlemek, çok üyeli bir workspace'in her isteğine mal olur.** Üye
  olarak beş yerel kütüphanesi olan bir sayfa, değişmemiş bir isteğe 0.72 ms'de yanıt verir, 20
  turun medyanı. Bir kalıbın altında 200 üye daha olunca 5.02 ms sürer: sunucu her istekten önce her
  üyenin manifestini ve kalıbın klasöründeki adları okur, üye başına yaklaşık 0.02 ms. Orada bir
  başlatma beş üyeli 262.75 ms'ye karşı 627.76 ms, bir üye geldikten sonraki ilk istek 387.24 ms'ye
  karşı 932.80 ms sürer. Bu, bir dosyanın zamanına güvenmemenin bedelidir; onu yalnızca bir şey
  değiştiğinde ödemenin bir yolu açık iştir.
- **Üye olarak beş yerel kütüphane, yol bağımlılığı olarak olduğundan daha hızlı başlar:** 312.62
  ms'ye karşı 262.75 ms, çünkü cargo'ya her manifest için bir kez değil, tüm üyeler için bir kez
  sorulur. Yapraktaki bir değişiklikten sonraki ilk istek 43.21 ms'ye karşı 45.39 ms sürer.
- **Workspace'siz aynı proje, istek başına 0.02 ms dışında, 0.1.21'deki gibi yanıt verir:** bir
  başlatma 313.30 ms'ye karşı 312.62 ms, değişmemiş bir istek 0.61 ms'ye karşı 0.63 ms, yapraktaki
  bir değişiklikten sonraki ilk istek 41.87 ms'ye karşı 43.21 ms. Bu 0.02 ms, yerel bir kütüphanenin
  manifestinin bir bağlantı olup olmadığı sorusudur; manifest okunmadan önce sorulur.
- **İlk crate'in projesi, üçer koşu:** sonraki bir başlatma 115.96 ila 125.19 ms'ye karşı 118.69 ila
  130.03 ms, `Cargo.toml` değişikliğinden sonraki ilk istek 115.45 ila 116.24 ms'ye karşı 115.19 ila
  116.92 ms.
- **Sayfalar 0.1.21'deki gibi yanıt verir:** benchmark'ın her satırı örtüşür; değişmemiş bir istek
  0.158 ila 0.199 ms'ye karşı 0.161 ila 0.192 ms, 196 satırlık bir sayfanın değişmesinden sonraki
  ilk istek 36.75 ila 40.40 ms'ye karşı 36.29 ila 37.04 ms, adım sınırının durdurduğu bir istek
  518.00 ila 525.34 ms'ye karşı 524.94 ila 528.72 ms. Testlerin 2,000 kez sorulan on bir sayfasından
  `system.rs` 0.1.21'in gösterdiğinin üstünde kalır, 0.498 ila 0.506 ms'ye karşı 0.520 ila 0.535 ms,
  `doubled.rs` ise altında; nedenine bakılmadı.
- **Program yüzde 2.7 daha büyük:** 0.1.21 derlemesinin 2,407,392 baytına karşı 2,471,544 bayt.
- 0.1.22'den hiçbir şey bir Mac'te ölçülmedi.

### 0.1.22'nin doğrulanması

`testctl.py full`, `79599a0` üzerinde, yalıtılmış bir kopyada, referans istemciyle geçti.
Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçim ve lint denetimi, 6'sı
yok sayılan 356 test, playground sayfası, TypeScript SDK 1.32.2 ile denetim, `aarch64-apple-darwin`
standart kütüphanesiyle testler (ikisi eskisi gibi dışarıda bırakılır), 1797668035 tohumuyla 20,000
turluk derin rastgele koşu, dört hedefin her biri için 181 sn fuzzing (hiçbirinde bütçe içinde bir
şey bulunmadı), 4 testle 541 sn süren soğuk başlangıç ve paket. Önceki bir koşudan devralınan: yok.
Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmayan: yok. Kurulu bir zamanlama yok.
Soğuk başlangıç ayrıca tek başına, cargo'ya giden yola dokunan her push'tan önce, `81a84aa` ve
`8886800` olan durumlarda geçti. README komutları `8886800` durumunun release derlemesinde çalıştı.
Bütün bunlarda program `8886800` programıdır: ondan sonraki commit'ler testleri, belgeleri ve
kayıtları değiştirir.

Bu koşudan sonra yalnızca belgeler değişti; `quick` son durumda 356 testle geçti.

Kodu yazmamış olan bir ekip ajanı, adayı `cargo run` yanında üç turda denetledi (`review-0.1.22`
dalı, `7c8cf03`, `research/2026-12-19-0.1.22-review/`). İlk aday `2dc276b` üzerinde 39 yoklamayla
şunları buldu: kökün yanındaki `default-members` ile yanlış değeri, yayımlanan 0.1.21'de de
görülmeyen 16 MiB üstündeki değişikliği, hazırlığı tutan kalıbı, bir bağlantının arkasından okunan
manifesti, bir yolun önündeki `./` işaretini ve klasörünün zamanı geriye alınırken gelen bir üyeyi.
`2eb8059` üzerinde bunların hepsi düzeltilmişti; arayüzün arkasındaki bir kalıbın, noktalı bir adın
altında tahmin edilen bir yol hakkında bilgi verdiğini buldu. `8886800` üzerinde hiçbir şey bulmadı:
her biri `members`, `exclude` ve `default-members` olarak kurulan bir kalıbın 27 biçimi, noktalı bir
adın yedi durumuna karşı, arayüzlü bir sunucunun 567 başlatmasında durum, gövde ve lockfile ile
biçim başına tek bir yanıt verdi; noktalı bir adın altında açıkça adlandırılan bir üye bir `stat`
çağrısına yol açar, hiçbir açmaya ve listelemeye yol açmaz; umlaut ve boşluk içeren bir ad ile `//`,
`./` ve `x/..` içeren yollar yanlışlıkla reddedilmez; ve 39 yoklama `cargo run` gibi yanıt verir. O
ajanın `8886800` üzerinde denetlemedikleri: test paketi, mutasyonlar, `full`, macOS, `34242eb`
içinde eklenen test ve okuyup çalıştırmadığı, bağlantıya dönüşen manifest.

Apple Silicon'lu bir Mac'te (macOS 27.3, APFS) “Rusterpret Debugger” ajanı `2dc276b`, `2eb8059` ve
`8886800` durumlarını çalıştırdı (`research/2026-12-17-0.1.22/mac-8886800/`). `2dc276b` üzerinde,
200 yanıtını veren 17 MiB'lik manifesti ve bağlantı diye adlandırılan, başka bir büyük/küçük harfle
yazılmış adı buldu. `8886800` üzerinde, hedef adlandırmadan: 361 testten 298'i geçti, hiçbiri
başarısız olmadı, 13'ü yok sayıldı ve 50'si denetim makinesinin kuralları gereği dışarıda bırakıldı.
327 istekli 36 durumluk workspace matrisi: `cargo run` değeriyle 221 yanıt, aynı türde
başarısızlıkla 33, 501 ile 73 ve başka bir değerle hiçbiri. Başka bir büyük/küçük harfle yazılmış
bir ad, üye olarak da yol bağımlılığı olarak da, iki kipte de adın gerekçesiyle 501 yanıtını verdi
ve ne başlatmadan önce, ne yanıttan sonra, ne de sonunda bir lockfile vardı. Orada yeni: Unicode
biçimi klasörünkinden farklı olan bir ad, cargo'nun çalıştığı sekiz birleşimin hepsinde reddedilir;
bu, bu sürümün bir sınırıdır. `2eb8059` üzerinde lockfile, onu değiştiren iki durumun 28 hâlinin
hepsinde bayt bayt cargo'nunkiydi. `8886800` sonrasında eklenen test bir Mac'te çalışmadı ve orada
hiçbir şey ölçülmedi.

Yayından sonra, 2026-12-19'da eklendi: “Rusterpret Debugger” ajanı yayımlanan sürümü Mac'te
denetledi (arm64 üzerinde macOS 27.3, APFS; `research/2026-12-17-0.1.22/mac-v0.1.22/`).
crates.io'nun `--locked` ile kurulan paketi, etiketin commit'ini, `20153e5`'i adlandırır. Bir sayfa
tek bir sunucu süreci altında değişti ve önce de sonra da 200 yanıtını verdi. Etiketin test takımı,
hedef adlandırılmadan çalıştırıldı: 362 testten 299'u geçti, hiçbiri başarısız olmadı, 13'ü yok
sayıldı ve 50'si dışarıda bırakıldı, `8886800` üzerindeki aynı 50 test; `8886800`'den sonra eklenen,
bir harfin başka bir biçimiyle adlandırılmış üyenin testi orada geçti. `members = ["crates/*"]`
içeren bir workspace arayüz olmadan `cargo run` değeriyle 200, `--api` ile ipucuyla birlikte 501
yanıtını verdi, `crates/[a-z]*` ise `--api` ile o değerle 200 yanıtını verdi. Klasörünün öteki
Unicode biçimiyle adlandırılmış bir üye, cargo'nun çalıştığı yerde, iki kipte de adın gerekçesiyle
501 yanıtını verdi ve başlamadan önce, sunucu hazır olduğunda, yanıttan sonra ve sonda lockfile
yoktu.

### 0.1.22'nin yayını

2026-12-19'da yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.22` etiketli `20153e5` commit'i, bu etiketin sürümü ve crates.io'da `rusterpret` 0.1.22 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-17-0.1.22/publication/`):

- README'deki tek satırlık kurucu, GitHub'dan alınarak, `rusterpret` 0.1.22 sürümünü crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Bütün çalıştırma 16.0 saniye, derleme 14.4 saniye sürdü; başlangıçta yük 5.4 idi. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.1 saniye sürdü. Sonra yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,471,544 bayttır, checkout'taki derlemeyle aynı.
- Bu sürümde yeni olanlar, kurulan komutla, bunun için kurulan projelerde, her biri bir ikizdeki `cargo run` sonucunun yanında. `members = ["crates/*"]` içeren, sayfanın kullandığı bir üyesi ve kimsenin kullanmadığı bir üyesi olan bir proje, `cargo run` nasıl yazdırdıysa öyle 200 ve `1` yanıtını verdi, üyedeki bir değişiklikten sonra `2` yanıtını verdi; kalıbın altına üçüncü bir üye geldikten sonra projenin lockfile'ı onu adlandırıyordu ve bayt bayt `cargo run` tarafından yazılanın aynısıydı. Aynı proje `--api` ile, `crates/[a-z]*` kalıbını adlandıran gerekçeyle 501 yanıtını verdi ve lockfile yazmadı; `members = ["crates/[a-z]*"]` ve `--api` ile `1` ve cargo'nun lockfile'ıyla 200 yanıtını verdi. `default-members` ayarı kökün yanında bir feature açan bir üyeyi adlandıran bir proje, `cargo run` `100` yazdırırken lockfile olmadan 501 yanıtını verdi. Manifesti 18,480,072 bayt olan bir üye, `cargo run` `1` yazdırırken 501 yanıtını verdi; manifest küçültülünce `1` ile 200 yanıtını verdi.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.21 sürümünün crates.io'dan kurulmuş olduğu bir dizin için çalıştırıldığında, onu 15.4 saniyede 0.1.22 ile değiştirdi; derleme 14.1 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.0 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.21'in klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Kurduğu komut 2,471,544 bayttır. Bu denetimin ilk denemesi kurucuya ulaşmadan başarısız oldu: denetimin script'i 0.1.21 sürümünü, çağrıldığı klasörün stable toolchain'iyle kurdu; ardından 0.1.21 sabitlenmiş toolchain ile kuruldu ve denetim yeniden çalıştırıldı.
- Rust olmayan bir makinede, boş bir ev diziniyle ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup'ı, sonra standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB; rustup onu varsayılan yaptı), sonra `rusterpret` 0.1.22 sürümünü kurdu. Toplam 38.1 saniye, derleme için 14.5 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatılışı 17.9 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,475,512 bayttır, boş bir dizine kurulandan 3,968 fazla; bunun nedeni araştırılmadı.
- Deponun taze bir klonu, `v0.1.22` etiketli `20153e5` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmada geçti: 356 geçti, 6 yok sayıldı, 151.1 saniyede. Bir kez çalıştı.
- crates.io'nun 0.1.22 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. Bu yazıldığında MCP Registry en yeni sürüm olarak 0.1.21'i listeliyordu; 0.1.22'nin kaydı koordinatörün adımıdır ve orada olduğunda kaydedilir.
- 2026-12-19'da eklendi: 0.1.22 MCP Registry'ye kaydedilmedi. Oturum açmanın iki cihaz kodu, 2026-12-19'da 09:11 ve 09:28 UTC kodları, onaylanmadan süresi doldu. Kayıt defteri en yeni sürüm olarak 2026-12-19, 05:04 UTC'den beri 0.1.21'i ve 0.1.16'yı listeliyor.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.22'deki hatalar ve öğrettikleri

- **Bir sınır, bir dosyanın okunduğu yerde değil, izlendiği yerde uygulandı.** 0.1.19'dan beri
  cargo'nun 16 MiB'den büyük bir dosyası okunmaz. Yerel bir kütüphanenin manifesti bu sınır olmadan
  okunuyor, sınırla izleniyordu ve iki yarı birlikte eski bir değeri tutan bir sayfa verdi. 0.1.21
  böyle bir manifestin kabul edildiğini bir karar olarak bile yazdı ve bir test 200'ü güvence altına
  aldı. Bir sınır okumaya aittir ve izleme, okumanın aldığından asla daha azını görmemelidir.
- **Soru “cargo hangi ikiliyi çalıştırırdı” idi, oysa “cargo neyi derler” olmalıydı.** İlk aday
  ikilisi olan bir varsayılan üyeyi reddetti ve sayfayı başka her varsayılan üyenin yanında sundu.
  `cargo run` hepsini derler ve feature'larını birleştirir; bu yüzden sayfa native çalışmadakinden
  başka bir değerle yanıt verdi. Matriste bu durum, hiçbir şeyi değiştirmeyen bir üyeyle vardı ve
  sonuçlar uyuştu.
- **Kalıpların karşılaştırması özyinelemeyle yazıldı ve kimse en kötü durumunun süresini ölçmedi.**
  18 kalıp neye rastladıkları için cargo yanına kondu, ne kadar sürdükleri için hiçbiri.
- **Bir üye, denetlenmeden önce izlenenlerin listesine kondu.** Denetim onu reddetti, izleme ise onu
  yine de bir bağlantı üzerinden okudu.
- **Bir oracle önce bilinen bir sınır olarak adlandırıldı.** Arayüzün arkasındaki bir kalıp, noktalı
  bir adın var olup olmadığını söylüyordu. İlk yanıt bunu sonraki bir sürüm için yazmaktı; inceleyen
  sonra bunun böyle bir adın altındaki her tahmin edilen yola ulaştığını gösterdi. Artık bütün
  biçimler için kapalı; bedeli, `crates/*` kalıbının arayüzün arkasında çalışmaması.
- **Geliştirme, yalnızca yerel olan bir commit yüzünden 33 saat durdu.** İlk adayı oluşturan thread
  bir ölçümün ortasında bitti ve son commit'i kendi çalışma ağacında kaldı. Koordinatör onu oradan
  push etti. Artık her tur bir push ile biter; durum hazır değilse `wip/` ile başlayan bir dala.
- **Bir ölçüm, sonradan değişen kod üzerinde iki kez başlatıldı.** Bir kez ilk thread'de, bir kez
  daha `2dc276b` üzerinde, incelemenin bulguları gelmeden on dakika önce. İkisinden de hiçbir şey
  kullanılmıyor. Sürüm ölçümü incelemenin kararından sonra çalışır.

## 0.1.21 (2026-12-17)

0.1.21, birbirine bağımlı birkaç crate'ten oluşan projelerle ilgilidir. Herhangi bir şey
değiştirilmeden önce böyle 37 projeden oluşan bir matris `cargo run` ile yan yana kondu: hiçbiri
başka bir değerle yanıt vermedi, ikisi `cargo run` çalışırken 500 yanıtını verdi ve lockfile iki
biçimde `cargo run` tarafından yazılandan farklıydı. Bunlar düzeltildi ve matris artık testlerin bir
parçası. 0.1.20 üzerindeki çalışma sırasında başkalarının yükü altında birer kez başarısız olan iki
test artık zamanlamaya bağlı değil. 0.1.21, 0.1.20'nin üzerine Linux'ta (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04) geliştirilir ve test edilir.

### Birbirine bağımlı crate'ler

- **Yalnızca başka bir hedef için adlandırılan bir yerel kütüphane artık projeyi durdurmuyor.**
  `[target.'cfg(windows)'.dependencies]` altındaki ya da Linux'ta `cfg(target_os = "macos")`
  altındaki bir kütüphane derlenmez ve `cargo run` çalışır. 0.1.19 ve 0.1.20, “no matching package
  named ... found” iletisiyle 500 yanıtını veriyordu (ikisi de kurulduğu haliyle gösterildi; daha
  eski sürümler yeniden çalıştırılmadı): cargo'nun üzerinde çalıştığı proje kopyası bu kütüphanenin
  manifestini içermiyordu. Kopya artık manifestlerin adlandırdığı her yol bağımlılığının
  manifestini, derlenmeyeninkini de, ve böyle bir kütüphanenin kendisinin adlandırdığı
  kütüphanelerinkini de içerir. Derlenen bir kütüphaneyle aynı denetimlerden cargo'dan önce geçer:
  sunulan klasörün dışına çıkan bir yol ve düzenli dosya olmayan bir manifest 501 ile reddedilir.
  Manifestindeki bir değişiklik, başka her manifestteki gibi izlenir. Arayüz açıkken, noktayla
  başlayan bir adın altındaki böyle bir kütüphane, derlenen bir kütüphane gibi reddedilir; ilk aday
  orada 200 yanıtını veriyordu ve bunu bağımsız inceleme buldu.
- **Bir manifestte mutlak, bir başkasında göreli yolla adlandırılan bir kütüphane 501 ve nedeniyle
  reddedilir.** Arayüz olmadan 0.1.19 ve 0.1.20, cargo'nun “package collision in the lockfile”
  iletisiyle 500 yanıtını veriyordu: mutlak yol cargo'yu sunulan klasöre, göreli yol ise kopyasına
  götürür ve cargo ikisini farklı paketler sayar. `cargo run` böyle bir projeyi çalıştırır; burada
  projenin kütüphaneyi iki manifestte de göreli yolla adlandırması gerekir. Arayüz açıkken mutlak
  yol eskisi gibi reddedilmeye devam eder.
- **Matrise göre `cargo run` gibi yanıt verenler,** her biri arayüzle ve arayüzsüz, birinci ve
  ikinci başlatmada, art arda iki istekte ve dosyalar yeniden başlatma olmadan değiştirildikten
  sonra: iki başka kütüphanenin paylaştığı, tek bir `static` içeren bir kütüphane, üçlü bir zincir,
  `package` ile yeniden adlandırılan bir kütüphane, bir kütüphanenin ve bir crate'in iki sürümü, iki
  crate'te iki farklı kütüphane için tek bir ad, birkaç kullanıcı arasında birleştirilen
  feature'lar, feature'ı açık ve kapalı olan isteğe bağlı bir kütüphane, kapatılmış varsayılan
  feature'lar, kendi crate'i olan bir crate, bir kütüphaneyi ve sayfayı aşan bir crate türü, bir
  kütüphanenin dev ve build bağımlılığı, bir dev bağımlılığı üzerinden bir döngü, yalnızca kendi
  paketi için geçerli `[lints]`, ortamdan ve bir yapılandırmadan gelen `--cfg` değerinin sayfada,
  bir kütüphanede ve bir crate'te etkisi, bir crate için sınırlanan reddedilmiş bir lint, tek bir
  paket ve `"*"` için bir profil, üçüncü bir kütüphanenin `static` değerine yazan iki kütüphanenin
  yıkıcıları, üçüncü bir kütüphanenin genel olarak, `dyn` üzerinden ve `TypeId` ile kullanılan bir
  trait'i, düzeni yaprakta değişen ve geri dönen bir tür, iki kütüphanede aynı adlı modüller,
  paketten farklı bir crate adı ve kaynak yolu, başka bir kütüphanenin klasörü içindeki bir
  kütüphane ve yaprağın sürümünün ve edition'ının değişmesi.

### Lockfile

- **Bir lockfile, `cargo run` ondan neyi çıkarıyorsa onu yitirir.** Bir kütüphane bir başkasını
  kullanmayı bıraktığında `cargo run` lockfile'ı bu kenar ve artık kimsenin gerek duymadığı paket
  olmadan yazar. 0.1.19 ve 0.1.20 böyle bir lockfile'ı olduğu gibi bırakıyordu, çünkü cargo onu
  `--locked` ile kabul eder; her yanıt doğruydu, dosya ise `cargo run` tarafından yazılan değildi.
  Artık cargo'nun planında bulunmayan yerel bir paketi adlandıran bir lockfile kopyada cargo'ya
  verilir ve cargo onu orada değiştirdiğinde, yalnızca o zaman yeniden yazılır: başka bir hedef için
  paket içeren bir lockfile'a dokunulmaz, ne baytlarına ne zamanına.
- **cargo'nun başarısız olmadan önce yazdığı bir lockfile burada da yazılır.** cargo'nun
  bağımlılıkları çözdükten sonra reddettiği bir proje için, örneğin iki ad altındaki tek bir paket
  için, `cargo run` yeni bir lockfile bırakır ve başarısız olur. 0.1.19 ve 0.1.20 cargo gibi
  başarısız oluyor ve hiçbirini yazmıyordu.
- **Değişmesi gereken ve yazılamayan bir lockfile,** `cargo run` onda nasıl başarısız oluyorsa öyle,
  nedeniyle birlikte 500 yanıtını verir; yalnızca bir paket fazla adlandırdığında da.

### Yanlış şeyi bekleyen testler

- **Testler sunucunun günlüğünü ancak okudukları her yanıtın satırını içerdiğinde okur.** Testlerin
  bir iş parçacığı günlüğü saklar; bir test, o iş parçacığı sunucunun yanıttan önce yazdığı
  satırları almadan günlüğe bakabiliyordu. Bu iş parçacığı satır başına 5 ms yavaşlatıldığında eski
  biçim paketin üç koşusunun üçünde başarısız oldu, yenisi üçte üç geçti.
- **Daha yeni bir durumun sonlandırdığı cargo'nun testi, takılı kalan çağrıyı bekler.** Kısa bir
  cargo çağrısını bekleyen çağrı sanıyor ve iki çağrı arasında yeniden sayıyordu. 400 hesap döngüsü
  altında eski test, hiçbirinde başarısız olmayan yenisinin yanında 10 koşunun 5'inde başarısız
  oldu; bilerek yanlış kurulmuş iki sunucu yeni testi kırmızıya çevirir.

### 0.1.21'de henüz desteklenmeyenler

- Üyeleri olan bir workspace, derleme betiği ya da prosedürel makro içeren bağımlılıklar, `links`.
- Aynı anda hem mutlak hem göreli yolla adlandırılan bir yerel kütüphane ve arayüz açıkken mutlak
  bir yol.
- 0.1.20'nin on bayrağı dışındaki bir derleyici bayrağı, `profile.rustflags`, `panic = "abort"`.
- Arayüz açıkken bir derleme betiği nedeniyle verilen ret, 0.1.18'den beri olduğu gibi, yerel bir
  kütüphanenin hiçbir paketini anmaz; arayüz olmadan yanıt paketi anar, bir zincirin yaprağında da.

### Testler

- Pakette 315 test var; 0.1.20'de 270 vardı: 309'si `quick` içinde çalışır, altısı orada yok
  sayılır; bunlar benchmark, dayanıklılık koşusu ve soğuk başlangıcın dört testidir. Yenilerin 40'ı
  matristir, her biri projesinin bir ikizinin `cargo run` sonucunun yanında; üçü daha, olduğu gibi
  bırakılan lockfile'ı, yazılamayan lockfile'ı ve derlenmeyen bir kütüphanenin denetimlerini
  sabitler. Sakin makinede `quick` onlar için yaklaşık 23 saniye daha uzun sürer. Bir test daha,
  derlenmeyen bir kütüphanenin derleme betiğinin hiçbir yerde çalışmadığını sabitler.
- Dokuz mutasyon, her biri derlenip kendi testlerine karşı çalıştırıldı
  (`research/2026-12-17-0.1.21/mutations.txt`): sekizi testlerini kırmızıya çevirdi. Dokuzuncusu,
  planın içermediği bir kayıt deposu crate'i için de cargo'ya sormak, hiçbir yanıtı ve hiçbir
  dosyayı değiştirmez, yalnızca bir başlatmanın süresini; onu ölçüm gösterir.

### Ölçülenler

crates.io'dan kurulduğu haliyle 0.1.20'ye karşı, iki program sırayla çalıştırılarak, başka bir
kullanıcının bir süreci bir işlemciyi tutarken bir AMD Ryzen 9 3950X üzerinde ölçüldü; tablolar
[`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Birkaç crate'ten oluşan bir proje 0.1.20'deki gibi başlar ve yanıt verir.** Zincir halinde beş
  yerel kütüphanesi olan bir sayfa, 20 turun medyanları: bir başlatma 310.08 ms'ye karşı 310.19 ms,
  değişmemiş bir istek 0.61 ms'ye karşı 0.61 ms. Yapraktaki bir değişiklikten sonraki ilk isteğin
  medyanı üç geçişte 42.03 ila 45.05 ms'ye karşı 41.88 ila 45.29 ms oldu.
- **Başka bir hedef için bir crate adlandıran bir lockfile artık fazladan bir şeye mal olmuyor:**
  bir başlatma 317.98 ms'ye karşı 316.98 ms. Düzeltmenin daha önceki bir biçimi orada 317.11 ms'ye
  karşı 344.11 ms sürüyordu.
- **İlk crate'in projesi, üçer koşu:** sonraki bir başlatma 115.45 ila 124.78 ms'ye karşı 117.75 ila
  127.34 ms, `Cargo.toml` değişikliğinden sonraki ilk istek 114.77 ila 115.42 ms'ye karşı 115.17 ila
  115.94 ms. Projeden hiçbir şey içermeyen bir önbellek klasörü ve cargo home ile ilk başlatma:
  384.66 ms'ye karşı 372.03 ms, 10 başlatmanın medyanları.
- **Sayfalar 0.1.20'deki gibi yanıt verir:** değişmemiş bir istek 0.162 ila 0.189 ms'ye karşı 0.172
  ila 0.193 ms, 196 satırlık bir sayfanın değişmesinden sonraki ilk istek 36.14 ila 40.52 ms'ye
  karşı 36.72 ila 37.00 ms. Adım sınırının durdurduğu bir istek yaklaşık yüzde bir daha uzun sürdü,
  519.88 ila 522.57 ms'ye karşı 525.09 ila 529.08 ms; dört programla sırayla yeniden ölçüldüğünde,
  0.1.20'nin checkout'taki bir derlemesi 0.1.21 kadar yavaştır ve yalnızca `cargo install`
  uygulamasının derlediği program daha hızlıdır: aynı kaynak, başka bir program. Bunun o derlemenin
  hangi özelliği olduğu belirlenmedi.
- **Program yüzde 0.5 daha büyük:** 0.1.20 derlemesinin 2,395,616 baytına karşı 2,407,392 bayt.
- **Bir Mac'te de aynısı geçerli,** “Rusterpret Debugger” ajanı tarafından pille çalışan bir Apple
  M5 Max üzerinde, `0b3970f` üzerinde sırayla 20 çiftle ölçüldü: beş yerel kütüphaneli sayfanın ilk
  yanıta kadar başlatılması 0.1.20'nin 1068.33 ms'sine karşı 1068.28 ms, yapraktaki bir
  değişiklikten sonraki ilk istek 20.71 ms'ye karşı 20.21 ms.

### 0.1.21'in doğrulanması

`testctl.py full`, `8f303d8` üzerinde, yalıtılmış bir kopyada, referans istemciyle geçti.
Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçim ve lint denetimi, 6'sı
yok sayılan 309 test, playground sayfası, TypeScript SDK 1.32.2 ile denetim, `aarch64-apple-darwin`
standart kütüphanesiyle testler (ikisi eskisi gibi dışarıda bırakılır), 1797527510 tohumuyla 20.000
turluk derin rastgele koşu, dört hedefin her biri için 181 sn fuzzing (hiçbirinde bütçe içinde bir
şey bulunmadı), 4 testle 538 sn süren soğuk başlangıç ve paket. Önceki bir koşudan devralınan: yok.
Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmayan: yok. Kurulu bir zamanlama yok.
Soğuk başlangıç ayrıca tek başına `a7db76f`, `7545975`, `1af4d44`, `52dc7f1`, `bbd8b4e` ve `8f303d8`
üzerinde, cargo'ya giden yola dokunan her push'tan önce geçti. README komutları `8f303d8`
durumunun release derlemesinde çalıştı.

Bu koşudan sonra yalnızca belgeler değişti; `quick` son durumda 309 testle geçti.

Kodu yazmamış olan bir ekip ajanı, `32dc70b` adayını `cargo run` ile yan yana denetledi: derlenmeyen
bir kütüphanenin 20 biçimi (aralarında derleme betiği, `links`, prosedürel makro, `[patch]`,
`[replace]`, workspace tablosu, `[lints]` ve 17 MiB'lik bir manifest olanlar), bir lockfile'ın 24
çeşidi, bağlantı, sabit bağlantı ya da klasör olan bir lockfile ve okunurken değişen bir manifest,
yol başına 25 istekle. Tek söz etmeden yanlış bir değer, yerel bir program ya da dışarıya yazılmış
bir şey bulmadı. Başka bir hedef için olan ve noktalı bir adın altındaki bir kütüphanenin arayüzün
arkasında reddedilmediğini buldu, bu düzeltildi; ayrıca hiçbir testin kırmızıya çevirmediği beş
mutasyon buldu. Bunlardan biri o zamandan beri kırmızı (lockfile'ın okunamayan bir girdisi). Dördünü
hiçbir test sabitlemiyor: planın ad ve sürümle sorulması (cargo bu durumu kendisi reddeder); cargo
bir lockfile yazdıktan sonraki bir başarısızlığın sözleri; derlenmeyen bir kütüphanenin manifestinin
bağlı dosya üzerinden okunması (yalnızca bir yarışta sayılan ikinci bir duvar); ve cargo'nun
lockfile'ı olduğu gibi bırakan bir başarısızlığı. İnceleme sürüm 1 bir lockfile'ı denetlemedi. Ondan
sonra yapılan iki düzeltme, ikisi de noktalı ad için, o ajan tarafından yeniden denetlenmedi; ilkini
koordinatör okudu.

Apple Silicon'lu bir Mac'te “Rusterpret Debugger” ajanı `0b3970f` durumunu hedef adlandırmadan
çalıştırdı: 312 testinden 259'u geçti, hiçbiri başarısız olmadı, 3'ü yok sayıldı ve 50'si denetim
makinesinin kuralları gereği dışarıda bırakıldı (`research/2026-12-17-0.1.21/mac-0b3970f/`). Windows
için kütüphanesi olan bir proje ile Linux için kütüphanesi olan bir proje, lockfile'ın üçer
durumunda `cargo run` gibi yanıt verdi, lockfile bayt bayt cargo'nunkiydi; matrisin macOS için
kütüphaneli durumu da arayüzle ve arayüzsüz o kütüphaneyle yanıt verdi. Bu durumda, aşağıda
anlatılan bir hata yüzünden matrisin üç testi eksikti; ondan sonraki değişiklik, yani manifesti
okunmadan reddedilen noktalı ad, bir Mac'te çalışmadı; etiket de çalışmadı.

Yayından sonra, 2026-12-17'de eklendi: nokta içeren bir adın denetimi, bağımsız incelemenin
kararından ve Mac'teki koşudan sonra manifestin okunmasının önüne alındı; bu yüzden etikette bu
satırları geliştiriciden başka kimse okumamıştı. İnceleyen bunun ardından `c7f0f75` etiketinin
kendisini denetledi ve bir şey bulmadı (`review-0.1.21` dalında, `80940a0`,
`research/2026-12-17-0.1.21-review/delta-v0.1.21.txt`): noktayla başlayan bir adın altındaki bir
kütüphanenin 15 biçimi, her biri `--api` olmadan ve onunla, `cargo run` yanında; denetimi
`Crates::traced` içinden çıkaran mutasyon bir testi kırmızıya çevirir; `.w/Cargo.toml` yerindeki
adlandırılmış bir boru 42 ms içinde 501 ile yanıtlanır; eksik bir `.w` klasörü ile var olan bir
klasör aynı 501 yanıtını verir. Karardan sonra yazılan kod bundan böyle etiketten önce bir delta
turu alır (`CONTRIBUTING.md`, yayın yöntemi).

Yayından sonra, 2026-12-17'de eklendi: “Rusterpret Debugger” ajanı yayımlanan sürümü Mac'te
denetledi (macOS 27.3, Apple M5 Max; `research/2026-12-17-0.1.21/mac-v0.1.21/`). crates.io paketinin
`--locked` ile kurulan hâli etiketin commit'ini, `c7f0f75`, adlandırır. Bir sayfa tek bir sunucu
süreci altında değişti ve önce de sonra da 200 yanıtını verdi. Etiketin hedef adlandırılmadan
çalıştırılan paketi: 315 testten 262'si geçti, hiçbiri başarısız olmadı, 3'ü yok sayıldı ve 50'si
dışarıda bırakıldı; bunlar `0b3970f` üzerindeki 50 testin aynısıdır; o durumda eksik olan üç test
geçti. Yalnızca Windows için adlandırılmış bir kütüphane `cargo run` gibi, aynı lockfile ile bayt
bayt yanıt verdi. `.w` altındaki bir kütüphane, hem yalnızca Windows için adlandırılmışken hem
derlenirken, arayüz olmadan `cargo run` gibi, `--api` ile nokta içeren adın gerekçesiyle 501
yanıtını verdi. Böylece `0b3970f` sonrasındaki değişiklik ve etiket bir Mac'te çalışmış oldu.

### 0.1.21'in yayını

2026-12-17'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.21` etiketli `c7f0f75` commit'i, bu etiketin sürümü ve crates.io'da `rusterpret` 0.1.21 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-17-0.1.21/publication/`):

- README'deki tek satırlık kurucu, GitHub'dan alınarak, `rusterpret` 0.1.21 sürümünü crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Bütün çalıştırma 14.9 saniye, derleme 14.1 saniye sürdü; başlangıçta yük 4.2 idi. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.0 saniye sürdü. Sonra yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,407,208 bayttır, checkout'taki derlemeden 184 az. Bunun nedeni araştırılmadı.
- Bu sürümde yeni olanlar, kurulan komutla, bunun için kurulan projelerde, her biri bir ikizdeki `cargo run` sonucunun yanında. Yalnızca `[target.'cfg(windows)'.dependencies]` altında adlandırılmış bir kütüphanesi olan ve lockfile'ı olmayan bir proje, `cargo run` nasıl yazdırdıysa öyle 200 ve `1` yanıtını verdi; lockfile'ı, içinde Windows paketiyle birlikte, `cargo run` tarafından yazılanla bayt bayt aynıydı; ikinci bir başlatma bu dosyayı olduğu gibi bıraktı, aynı dosya ve aynı zaman. Kütüphane `.w` altındayken proje arayüz olmadan 200, `--api` ile 501 yanıtını verdi. Bir kütüphanenin bir başkasını kullandığı bir proje `11` yanıtını verdi; kütüphane onu kullanmayı bıraktığında aynı sunucu `1` yanıtını verdi, lockfile artık paketi adlandırmıyordu ve bayt bayt cargo'nunkiydi. Sayfada mutlak, bir kütüphanede göreli yolla adlandırılan bir kütüphane, `cargo run` `1` yazdırırken 501 yanıtını verdi. Sunucular bittikten sonra hiçbir cargo süreci kalmadı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.20 sürümünün crates.io'dan kurulmuş olduğu bir dizinin kopyası için çalıştırıldığında, onu 14.2 saniyede 0.1.21 ile değiştirdi; derleme 13.6 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.2 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.20'nin klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Kurduğu komut 2,407,208 bayttır, boş bir dizine kurulanla aynı.
- Rust olmayan bir makinede, boş bir ev diziniyle ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup'ı, sonra standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB; rustup onu varsayılan yaptı), sonra `rusterpret` 0.1.21 sürümünü kurdu. Toplam 36.8 saniye, derleme için 14.0 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatılışı 18.4 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,411,528 bayttır, boş bir dizine kurulandan 4,320 fazla; bunun nedeni de araştırılmadı.
- Deponun taze bir klonu, `v0.1.21` etiketli `c7f0f75` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmada geçti: 309 geçti, 6 yok sayıldı, 131.1 saniyede. Bir kez çalıştı.
- crates.io'nun 0.1.21 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. MCP Registry 0.1.16'yı listeler: 0.1.17 ile 0.1.21 arasındaki sürümler orada kayıtlı değildir.
- 2026-12-19'da eklendi: 2026-12-19, 05:04 UTC'den beri MCP Registry `io.github.LEVOGNE/rusterpret` 0.1.21 sürümünü en yeni sürüm olarak, etkin ve `mcp`, klasör ve `--port` olmak üzere üç argümanla listeler. Koordinatör onu `mcp-publisher` 1.8.33 ile, `v0.1.21` etiketinin `server.json` dosyasından girdi; sahibin onayladığı bir cihaz koduyla oturum açtı. 0.1.16 orada daha eski bir sürüm olarak kalır; 0.1.17 ile 0.1.20 arasındaki sürümler hiç girilmedi.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.21'deki hatalar ve öğrettikleri

- **Bir düzeltmenin bedeli neredeyse onun bedeli olarak yazılacaktı.** Lockfile düzeltmesinin ilk
  biçimi, planın içermediği bir paketi adlandıran her lockfile için cargo'ya bir kez daha soruyordu;
  birçok projede bulunan, başka bir hedef için bir crate için de. Böyle bir projede bir başlatma,
  0.1.20'nin 317.11 ms'sine karşı 344.11 ms sürüyordu. Bu, yalnızca ölçümde alışılmış projenin
  yanında ikinci bir proje olduğu için görüldü. O zamandan beri cargo'ya yalnızca yerel bir paket
  için sorulur.
- **Hiçbir testin gösteremediği bir denetim yazıldı.** İkinci biçim lockfile'ın her kenarına
  bakıyordu. Bunun iki mutasyonu, onlar için yazılan iki teste karşı da yeşil kaldı: cargo böyle bir
  lockfile'ı `--locked` ile kendisi reddeder ve uymayan bir lockfile'ın yolu devreye girer. Denetim
  yeniden çıkarıldı. Yeni bir dal, kalmadan önce mutasyona uğratılır.
- **Bir ölçüm, kendini eski numarayla adlandıran bir programda başladı.** Sürüm dosyaları ölçümden
  sonra, belgelerle birlikte değişecekti. Bir geçiş atıldı, biri de dakikalar sonra durduruldu.
  Sürüm dosyaları herhangi bir şey ölçülmeden önce değişir.
- **Soğuk başlangıcın bir koşusu orada çalışırken bir çalışma ağacına bir test eklendi.** Koşu
  yüklediği programı kullandı ve `src/` değişmedi; bu yüzden önünde durduğu push için sayılır, başka
  hiçbir şey için sayılmaz; soğuk başlangıç `full` içinde yeniden çalıştı. Eski ve yeni bir testin
  yük altındaki bir karşılaştırması da bir kez atıldı: eski testin çalışma ağacı turlar sırasında
  standart kütüphanesini hazırladı ve yük bittikten sonra çalıştı.
- **0.1.19'dan beri üç test, bir Mac'te süreç bölümünü denetlemeden geçerdi.** Bir sunucunun
  bıraktığı süreçleri `/proc` üzerinden ararlar; `/proc` olmayan yerde hiçbirini bulamadılar ve bunu
  “hiçbiri kalmadı” saydılar. Yayımlanmış hiçbir Mac koşusu onları geçti diye saymadı, çünkü
  denetleyen ajan onları başka bir nedenle dışarıda bırakmıştı; onları bir Mac'te çalıştıran bir
  geliştirici kanıt olmadan yeşil görürdü. Bunu o ajan, dışarıda bıraktıklarını testlere karşı
  okurken buldu. Artık böyle bir denetim bakamadığı yerde yüksek sesle başarısız olur ve bir testin
  bir platformda çalışmayan bölümü bunu söyler.
- **Testlerde yapılan bir düzenleme üç testi kesip çıkardı ve tam bir koşu onlarsız geçti.**
  Denetimlerin testi dosyadaki iki ad arasında değiştirildi ve matrisin üç testi o ikisinin
  arasındaydı. `full`, 309 beklenirken 306 testle geçti ve Mac'teki koşu bu durumu çalıştırdı. Bu,
  rapordaki sayı beklenen sayıya karşı okunduğunda görüldü. Üçü geri geldi ve daha önceki her
  durumun test adları son durumunkilerin yanına kondu: hiçbiri eksik değil. Beklenen bir sayı
  koşudan önce yazılır, koşudan okunmaz.

## 0.1.20 (2026-12-17)

0.1.20, bir sayfanın ve her yerel kütüphanenin ayarlarını cargo'nun kendisinin yaptığı derleyici
çağrılarından alır. Rusterpret bu çağrıların her birinde `RUSTC_WRAPPER` olarak durur, cargo'nun
projenin birimlerine verdiklerini kaydeder ve analiz, sayfayı ve kütüphaneleri tam olarak bununla
derler. Böylece 0.1.18'in üç reddi, bir testin `cargo run` sonucunu gösterdiği yerde sona erer:
derleyici bayrakları, `[lints]` ve cargo'nun bir pakete verdiği ortam. Gösterilmemiş olan, adıyla
reddedilmeye devam eder. Taslak 0.1.18 için yazılmıştı ve sahibin 2026-12-15 tarihli planıyla buraya
taşındı. 0.1.20, 0.1.19'un üzerine Linux'ta (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) geliştirilir
ve test edilir.

### cargo'nun derleyici çağrıları Rusterpret'ten geçer

- **Wrapper ne yapar.** cargo her derleyici çağrısı için Rusterpret'i başlatır; Rusterpret,
  derleyici çalışmadan önce argümanları okur. Projenin bir birimi için yapılan çağrı, yani sayfanın
  paketi ya da bir yerel kütüphane için, argümanları ve ortamıyla kaydedilir ve ardından boş bir
  kaynak alır; böylece cargo beklediği üst veriyi elde eder ve projenin hiçbir kodunu derlemez.
  Analiz süreci sayfayı ve kütüphaneleri kayıttan derler. crates.io'dan bir crate için yapılan
  çağrı, derleyiciyi eskisi gibi, yalnızca üst veri için çalıştırır.
- **Wrapper'ın, derleyici başlamadan önce reddettikleri:** iki listenin dışındaki her ayar, bir
  prosedürel makro, üst veriden fazlasını üreten bir çağrı (bir program, bir derleme betiği,
  bağlanan herhangi bir şey) ve tek bir kaynak dosyadan başkasıyla yapılan bir çağrı. Birinci liste
  analizin devraldıklarını içerir: sürüm (edition), crate'in adı ve türü, `--cfg`, `--check-cfg`,
  lint düzeyleri, `--cap-lints`, `--extern`, `-L`, `-O` ve `overflow-checks`, `debug-assertions`,
  `panic` ile `opt-level` için `-C`. İkincisi analiz üzerinde etkisi olmayanları içerir; bunların
  arasında cargo'nun kendisinin verdiği ayarlar da vardır, örneğin `-C debuginfo`, `-C metadata`,
  `-C incremental` ve `-C codegen-units`. İki liste de `CONTRIBUTING.md` içindedir.
- **Rusterpret'in derleyici için kendi iki ayarı,** `-Zalways-encode-mir` ve hazırladığı standart
  kütüphane, wrapper içinde hedef için yapılan çağrılara eklenir. 0.1.19'a kadar
  `CARGO_ENCODED_RUSTFLAGS` üzerinden gidiyorlardı; bu da projenin her bayrağının yerini alıyordu.
- **Mutlak yolla adlandırılan bir kütüphane,** 0.1.18'den beri arayüz kapalıyken çalışır; wrapper
  onu gerçek klasöründen tanır.

### Derleyici bayrakları

- **On bayrak, `cargo run` nasıl alıyorsa öyle alınır:** `--cfg`, `--check-cfg`, `-A`, `-W`, `-D`,
  `-F`, `--force-warn`, `--cap-lints`, `-C overflow-checks` ve `-C debug-assertions`. Sunucunun
  ortamındaki `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` ve
  `CARGO_TARGET_<TRIPLE>_RUSTFLAGS` değişkenlerinden ve bir cargo yapılandırmasındaki
  `build.rustflags`, `target.<triple>.rustflags` ve `target.<cfg>.rustflags` ayarlarından alınırlar.
  Testler her kaynak için sayfayı ve bir yerel kütüphaneyi `cargo run` ile, her bayrağı da bayraklı
  ve bayraksız karşılaştırır. Bir yapılandırmadaki bayrakların değişmesi, yeniden başlatma olmadan
  sonraki istekte görülür.
- **Başka her bayrak 501 ile reddedilmeye devam eder,** kaynağı ve adıyla, cargo onunla bir
  derleyici başlatmadan önce: bunların arasında `-C target-cpu`, `-C link-arg`, `-C linker`, `-C
  panic`, `-C opt-level`, `-C codegen-units`, her `-Z`, `--emit` ve `-g` vardır. Bunlar yerel kodla
  ya da programlarla ilgilidir ve hiçbir test yorumlayıcıdaki etkilerini göstermez. Başka bir makine
  için `build.target` ve `profile.rustflags` eskisi gibi reddedilir. Rusterpret bu makineden başka
  bir hedef için hazırlık yaptığında bir hedefin her bayrağı da reddedilir, çünkü `cargo run` bu
  bayrakları bu makineye göre seçer; `testctl.py full`, `cargo run` `110` yazdırırken 200 ve `1`
  yanıtını veren bir sayfa buldu.
- **Programlar için arayüz açıkken sunucunun ortamındaki bayraklar reddedilmeye devam eder.** cargo
  orada sunucunun ortamı olmadan çalışır, dolayısıyla böyle bir bayrak uygulanmazdı. Bunu geliştirme
  sırasında bir test buldu: `cargo run` `110` yazdırırken sayfa 200 ve `1` yanıtını verdi. Bir cargo
  yapılandırmasındaki bayraklar orada da alınır.

### `[lints]`

Projenin ve bir yerel kütüphanenin `Cargo.toml` dosyasındaki `[lints]` düzeyleri, `cargo run` nasıl
uyguluyorsa öyle geçerlidir: cargo onları paketin birimine verir, analiz de kaydedilen çağrıdan
alır. Testler tablonun beş biçimini, aralarında öncelikli bir düzey ve clippy için bir tablo olmak
üzere, iki manifestte de, arayüzle ve arayüzsüz karşılaştırır. Bir workspace'in `[lints]` tablosu,
workspace'in kendisiyle birlikte reddedilmeye devam eder.

### cargo'nun bir pakete verdiği ortam

- **`env!` ve `option_env!` yerelde olduğu gibi yanıt verir:** cargo'nun bir paket için ayarladığı
  `CARGO_PKG_NAME`, `CARGO_PKG_VERSION` ve `CARGO_PRIMARY_PACKAGE` gibi değişkenler için, bir
  sayfada ve bir yerel kütüphanede, arayüzle ve arayüzsüz. 0.1.19'a kadar böyle bir soru 501 ile
  yanıtlanıyordu.
- **`CARGO_MANIFEST_DIR` sunulan klasördür,** cargo'nun üzerinde çalıştığı kopya değil.
- **Bir cargo yapılandırmasının `[env]` tablosundaki bir ad,** arayüz olmadan, yerelde olduğu gibi
  koda ulaşır. Arayüz açıkken `[env]` ayarlayan bir cargo yapılandırması, sayfa ne sorarsa sorsun
  projeyi 501 ile reddeder; yanıt hiçbir adı, hiçbir değeri ve hiçbir dosyayı anmaz. 0.1.17'den
  0.1.19'a kadar ad orada yoktu ve sayfa, `cargo run` değeri verirken 200 ve `None` yanıtını
  veriyordu: tek söz etmeden yanlış bir değer; 0.1.19'un testi bunu amaçlanmış olarak sabitliyordu.
- **Arayüzün arkasında bir proje boş bir ortamda derlenir ve çalıştırılır;** oradaki ölçü, sunucunun
  ortamındaki değil, boş bir ortamdaki `cargo run` sonucudur. Sunucunun ortamındaki başka bir
  değişkeni, örneğin `HOME` değişkenini, ya da cargo'nun bu birim için ayarlamadığı
  `CARGO_FEATURE_<NAME>`, `CARGO_CFG_<NAME>` ya da `CARGO_BIN_NAME` gibi bir adı `env!` ya da
  `option_env!` ile soran bir sayfa ya da kütüphane, sunucuda değişken olsa da olmasa da hiçbir şey
  bulmaz. Böyle bir soruya verilen 501, sayfa yazan bir programa işletmecinin hangi adları
  ayarladığını, kimlik bilgilerinin adlarını da, söylerdi. Bir test, biri adlarla biri adlar olmadan
  iki sunucuya sorar ve aynı baytları alır.
- **Paketinin, sayfanın paketinden farklı ayarladığı bir değişkeni soran bir kütüphane,** cargo'nun
  ona verdiği değeri alır; kendi sürecinde derlenir.
- **501 ve adıyla reddedilir:** cargo'nun ve toolchain'in derlemenin kendisi için ayarladığı bir
  değişkene yönelik soru; bunlar `PATH`, `LD_LIBRARY_PATH`, `DYLD` ile başlayan ikisi,
  `CARGO_MAKEFLAGS`, `MAKEFLAGS`, `MFLAGS` ve `CARGO_TARGET_DIR` değişkenleridir.

### Güvenlik

- **Ortamdaki bir bayrak, reddedilmeden önce hiçbir derleyiciye ulaşmaz.** Wrapper'dan beri
  `RUSTFLAGS` cargo'nun ortamında kalır; 0.1.19 onu oradan çıkarıyordu. Bir test dört değişkenin her
  birine derleyicinin tanımadığı bir bayrak koyar ve değişkenin adıyla reddi alır; ret
  çıkarıldığında `cargo metadata` derleyiciyi o bayrakla başlatır ve test başarısız olur. İlk
  denetimin geçirdiği bir bayrak yine de wrapper ile karşılaşırdı; wrapper onu derleyici başlamadan
  önce reddeder.
- **Standart kütüphane 0.1.19'daki gibi hazırlanır:** onun cargo'su boşaltılmış bir ortamla ve
  boşaltılmış wrapper'larla çalışır; `cold-start` alanının `environment` durumu artık `RUSTFLAGS`
  değişkenini de ayarlar.
- **cargo'dan önceki her denetim olduğu yerde durur:** bir cargo dosyasının yerinde ne durduğu,
  `include`, `paths`, `[patch]`, `[replace]`, boyut, bekçi ve sınır.

### Düzeltmeler

- **Önbelleğin üstünde, üyelerini cargo'nun yükleyemediği bir workspace,** önbellek durumunun
  iletisiyle ve `RUSTERPRET_CACHE` ayarlama önerisiyle reddedilir. 0.1.19, sunulan klasörün dışında,
  projede bulunmayan bir üyeyi anıyordu. 0.1.19'un bağımsız incelemesi buldu.
- **`cargo test` bir Mac'te `RUSTERPRET_TARGET` gerektirmez.** Üç test, hedef adlandırılmadığında
  Linux'un yerel tarafını alıyordu; artık hedefi sunucu gibi ana makineden alıyorlar ve boyut sınırı
  testi belleği yalnızca Linux'ta `/proc` içinden okuyor.

- **Arayüzün arkasında, cargo'nun derleyici için ayarladığı bir değişken, bir sayfa onu sorduğunda
  reddedilir.** İlk adayda `option_env!("CARGO")` orada 200 ve `None` yanıtını veriyordu; `cargo
  run` ise cargo'nun yolunu verir. Yanıt artık adıyla birlikte 501'dir. Bağımsız inceleme buldu.
- **Arayüzün arkasında, sunucunun ortamındaki bir cargo ayarı projeyi reddeder. 0.1.15 ile 0.1.19
  arası etkilenir.** cargo orada sunucunun ortamı olmadan çalışır; bu yüzden
  `CARGO_PROFILE_DEV_DEBUG_ASSERTIONS=false` tek söz etmeden düşüyordu: yayımlanmış 0.1.19, `cargo
  run` `false` yazdırırken 200 ve `true` yanıtını verir. Adı `CARGO_` ile başlayan, ayarlanmış her
  değişken, boş olsa da, artık 501 alır; cargo'nun kendisinin ayarladığı adlar ve `CARGO_HOME`
  dışında; bunların yanında `RUSTFLAGS` ve `RUSTC_BOOTSTRAP` da. Yanıt adı değil türü verir; adı
  sunucu kendi çıktısına yazar. Arayüz olmadan bu değişkenler cargo'ya eskisi gibi ulaşır. Bağımsız
  inceleme buldu.
- **İki kez verilen bir derleyici ayarından sonuncusu geçerlidir,** `cargo run` için olduğu gibi;
  incelemeden beri bir testle. Alt çizgili `-C overflow_checks` da derleyicinin aldığı gibi alınır.

### 0.1.20'de henüz desteklenmeyenler

- On bayrağın dışındaki bir derleyici bayrağı, hangi kaynaktan gelirse gelsin, ve arayüz açıkken
  sunucunun ortamındaki her bayrak.
- `profile.rustflags`, bir workspace'in `[lints]` tablosu, `panic = "abort"` ve başka bir makine
  için `build.target`.
- Derleme betiği ya da prosedürel makro içeren bağımlılıklar ve üyeleri olan bir workspace.
- `--cfg`, yerelde olduğu gibi sayfaya, kütüphanelere ve crates.io'dan gelen crate'lere verilir;
  standart kütüphanenin okuduğu bir ad yerelde yalnızca onun için derlenmiş bir standart
  kütüphaneyle etki ederdi ve buna bakılmadı.
- Kütüphanelerin yolu (`LD_LIBRARY_PATH`, macOS'te `DYLD_FALLBACK_LIBRARY_PATH`) ya da
  `CARGO_MAKEFLAGS` için `env!` ya da `option_env!` ile sorulan bir soru, arayüz olmadan da 501
  yanıtını verir; `cargo run` ise bir değer verir: o değer cargo'nun gerçek projedeki klasörünü
  adlandırır, Rusterpret ise bir kopyada hazırlar; bir 200, tek söz etmeden başka bir yol taşırdı.
- Arayüz açıkken sunucunun ortamındaki bir değişken hiçbir sayfaya ve hiçbir kütüphaneye ulaşmaz: o
  ortamdaki `cargo run` değeri verirken `option_env!` `None` verir. Fark bilerek korunur: yanıt,
  işletmecinin ne ayarladığına bağlı olmamalıdır.

### Testler

- Pakette 270 test var; 0.1.19'da 259 vardı: 264'ü `quick` içinde çalışır, altısı orada yok sayılır;
  bunlar benchmark, dayanıklılık koşusu ve soğuk başlangıcın dört testidir. Bayrakların ve `[lints]`
  tablosunun retleri `cargo run` ile karşılaştırmalara dönüştü, ortama yönelik sorular yerelde
  olduğu gibi yanıt veriyor ve yeni testler arayüzün arkasındaki retleri, rustc wrapper'larını,
  cargo'nun önbelleğini ve boş ortamı sabitliyor.
- On yedi mutasyon, her biri derlenip kendi testine karşı çalıştırıldı
  (`research/2026-12-17-0.1.20/mutations.txt`): bitmiş kod üzerindeki on dördü testlerini kırmızıya
  çevirdi, üçü daha, commit'lerinin taşıdığı düzeltmeden önce kırmızı görüldü.

### Ölçülenler

0.1.20, crates.io'dan kurulduğu haliyle 0.1.19'a karşı, sırayla; tablolar
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **`Cargo.toml` içeren bir proje bağımlılıklarını sürenin yaklaşık üçte birinde hazırlar.** Sonraki
  bir başlatma 0.1.19 ile 310 ile 315 ms'nin yanında 115 ile 118 ms, ilk başlatma 473 ile 513 ms'nin
  yanında 358 ile 375 ms, `Cargo.toml` değişikliğinden sonraki ilk istek 298 ile 299 ms'nin yanında
  113 ile 114 ms sürer; iki program sırayla çalıştırıldı. Oraya giden yol: 0.1.20'nin ilk adayı
  0.1.19'dan yaklaşık 190 ms yavaştı, çünkü cargo'nun yaptığı her derleyici çağrısı önce
  Rusterpret'i başlatır, `rustc -vV` için 9,3 ms yerine 16,3 ms, ve cargo bir hazırlık için yaklaşık
  27 böyle çağrı yapıyordu. Bunları yapıyordu, çünkü Rusterpret 0.1.15'ten beri
  `RUSTC_WORKSPACE_WRAPPER` değişkenini boş bir değere ayarlıyordu; bu da cargo'nun derleyicinin
  söylediklerini tuttuğu önbelleği istemeden kapatır. 0.1.20 değişkeni yalnızca bir yapılandırmanın
  ya da ortamın böyle bir wrapper adlandırdığı yerde boşaltır ve hiçbir durumda bir wrapper
  çalışmaz.
- **Sayfalar değişmedi,** bir programın çalıştırmalarının kendi aralarındaki farkın ötesinde:
  değişmemiş bir istek 0.1.19 ile 0,168 ile 0,204 ms'nin yanında 0,155 ile 0,207 ms, 196 satırlık
  bir sayfanın düzenlenmesinden sonraki ilk istek 36,4 ile 37,5 ms'nin yanında 36,6 ile 40,0 ms. Bir
  projede değişmemiş bir istek 0,42 ile 0,44 ms'nin yanında 0,41 ile 0,50 ms, sayfa değişikliğinden
  sonraki ilk istek 7,3 ile 7,3 ms'nin yanında 6,8 ile 7,2 ms sürer.
- **Güncellemeden sonraki ilk başlatma standart kütüphaneyi yeniden hazırlar,** her güncellemeden
  sonra olduğu gibi: 0.1.19 için 14,83 sn'nin yanında 15,11 sn, her biri için bir başlatma.
- **Program yüzde 4,5 daha büyük:** 2.291.880 baytın yanında 2.395.616 bayt.
- **Bir Mac'te de aynısı geçerli;** "Rusterpret Debugger" ajanı pille çalışan bir Apple M5 Max
  üzerinde ölçtü, sırayla 20 çalıştırmanın medyanları: sonraki bir başlatma 0.1.19 ile 453 ms'nin
  yanında 153 ms, `Cargo.toml` değişikliğinden sonraki ilk istek 295 ms'nin yanında 114 ms. İlk aday
  orada 0.1.19'dan 360 ile 370 ms yavaştı.

### 0.1.20'nin doğrulanması

`testctl.py full`, `d66810a` üzerinde, yalıtılmış bir kopyada, referans istemciyle geçti.
Çalıştırılan, on yedi alanın tümü: programın, fuzz paketinin ve konuğun biçim ve lint denetimi, 6'sı
yok sayılan 264 test, playground sayfası, TypeScript SDK 1.32.2 ile denetim, `aarch64-apple-darwin`
standart kütüphanesiyle testler (ikisi eskisi gibi dışarıda bırakılır), 1797499484 tohumuyla 20.000
turluk derin rastgele koşu, dört hedefin her biri için 181 sn fuzzing (hiçbirinde bütçe içinde bir
şey bulunmadı), 4 testle 552 sn süren soğuk başlangıç ve paket. Önceki bir koşudan devralınan: yok.
Atlanan: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmayan: yok. Kurulu bir zamanlama yok.
Önceki üç koşu yanında, `research/2026-12-17-0.1.20/full/` içinde saklanır: `41f3794` üzerindeki
koşu, macOS standart kütüphanesiyle testlerde, yukarıda anlatılan bir hedefin bayrakları hatasıyla
başarısız oldu; `4ba1b91` üzerindeki geçti; `cf2e7b1` üzerindeki on altı alanı geçti ve soğuk
başlangıçta, aşağıdaki hataların anlattığı sınır testinde başarısız oldu; program `cf2e7b1` ile
`d66810a` durumlarında aynıdır, yalnızca testler ve belgeler farklıdır. Yolda `quick` iki kez birer
testle başarısız oldu, bir kez aşağıda anlatılan günlük okuması yüzünden ve bir kez başka bir ajanın
derlemesi altında; sakin makinede geçti. README komutları `d66810a` durumunun release derlemesinde
çalıştı.

Kodu yazmamış olan bir ekip ajanı, `ac2c7d2` adayını aynı projelerin `cargo run` sonucuna karşı
denetledi: 114 karşılaştırma, wrapper'ın elle yapılan on çağrısı ve üç mutasyon. “Düzeltmeler”
bölümünün anlattığı, arayüzün arkasındaki tek söz etmeden yanlış iki değeri ve hiçbir testin
kırmızıya çevirmediği bir mutasyonu buldu. Düzeltmelerden sonra, kodu yayımlanan kod olan `a379021`
durumunu denetledi: 11 sondada 171 karşılaştırma, her biri sunucunun birinci ve ikinci
başlatılışıyla, ikincisi cargo'nun önbelleği doluyken. İki bulgu da kapandı, reddedilen bir
değişkenin adı hiçbir yanıtta, başlıkta, arayüz işleminde ya da MCP açıklamasında yer almıyor, sekiz
durumda hiçbir rustc wrapper'ı çalışmadı ve dört mutasyon kırmızı oldu. Sunucunun ortamındaki
değişkenlere ilişkin maddesi, boş ortam kuralına ve onun testine yol açtı. İnceleme şunları
denetlemedi: `CARGO_HOME` içindeki bir yapılandırmadan gelen bir workspace wrapper'ı ile soğuk ve
sıcak başlangıcın ayrı ayrı durumu (bunları bu sürümün testleri sabitler), yabancı bir hedef, macOS
ve ölçüm. Yarışları, wrapper'ın eksik bir kaydını ve standart kütüphanede `--cfg` kullanımını okudu,
çalıştırmadı. Tahrif edilmiş bir `.rustc_info.json`, onun dört durumunda hiçbir yanıtı değiştirmedi;
etkiyi yalnızca geliştirmenin tek koşusu gösterir, 0'dan 100'e.

Apple Silicon'lu bir Mac'te “Rusterpret Debugger” ajanı testleri `a379021` üzerinde hedef
adlandırmadan çalıştırdı: 231 geçti, hiçbiri başarısız olmadı, 4'ü yok sayıldı ve 34'ü denetim
makinesinin kuralları gereği dışarıda bırakıldı; hiçbiri macOS'in bir özelliği yüzünden değil
(`research/2026-12-17-0.1.20/mac-a379021/`). Bu durumdan sonra eklenen test ve değiştirilen iki test
bir Mac'te çalışmadı.

### 0.1.20'nin yayını

2026-12-17'de yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.20` etiketli `b128700` commit'i, bu etiketin sürümü ve crates.io'da `rusterpret` 0.1.20 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout'un dışında, Linux'ta çalıştırıldı (`research/2026-12-17-0.1.20/publication/`):

- README'deki tek satırlık kurucu, GitHub'dan alınarak, `rusterpret` 0.1.20 sürümünü crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Bütün çalıştırma 15.9 saniye, derleme 13.9 saniye sürdü; başlangıçta yük 2.8 idi. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.4 saniye sürdü. Sonra yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,395,712 bayttır, checkout'taki derlemeden 96 fazla. Bunun nedeni araştırılmadı.
- Bu sürümde yeni olanlar, kurulan komutla, aşağıdaki taze klondan alınan yerel kütüphaneli projenin kopyaları üzerinde, her biri aynı projenin `cargo run` sonucunun yanında. `cfg!(fast)` soran bir sayfa bayraksız 200 ve `1`, sunucunun ortamındaki `RUSTFLAGS=--cfg fast` ile ve `.cargo/config.toml` içindeki `build.rustflags` ile `101` yanıtını verdi; `cargo run` `1` ve `101` yazdırdı. O dosyada `-C target-cpu=native` varken aynı sunucu kaynağı ve bayrağıyla 501, dosya kaldırıldıktan sonra yine `1` yanıtını verdi. `Cargo.toml` dosyasına `[lints.rust] unused_variables = "deny"` eklenince, kullanılmayan bir değişkeni olan sayfa aynı sunucuda 200'den tanılamalı 500'e geçti ve `cargo run` onu derlemedi. `env!("CARGO_PKG_NAME")`, `env!("CARGO_PKG_VERSION")` ve `option_env!("HOME")` içeren bir sayfa, `cargo run` nasıl yazdırdıysa öyle `local-page 0.1.0 true 1`, `--api` ile ise `local-page 0.1.0 false 1` yanıtını verdi; bu boş ortamdır. `--api` ile, sunucunun ortamındaki `RUSTFLAGS` ve `CARGO_BUILD_JOBS=2` ayrı ayrı 501 yanıtını aldı ve yanıt değişkeni anmadı. Proje üzerinde üç başlatma, adres yazdırılana kadar 0.25, 0.18 ve 0.16 saniye sürdü. Sunucular bittikten sonra hiçbir cargo süreci kalmadı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.19 sürümünün crates.io'dan kurulmuş olduğu bir dizinin kopyası için çalıştırıldığında, onu 14.5 saniyede 0.1.20 ile değiştirdi; derleme 13.4 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.0 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.19'un klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Kurduğu komut 2,395,712 bayttır, boş bir dizine kurulanla aynı.
- Rust olmayan bir makinede, boş bir ev diziniyle ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup'ı, sonra standart kütüphanenin kaynaklarıyla birlikte toolchain'i (1.5 GB; rustup onu varsayılan yaptı), sonra `rusterpret` 0.1.20 sürümünü kurdu. Toplam 34.9 saniye, derleme için 13.8 saniye. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatılışı 16.3 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,399,912 bayttır, boş bir dizine kurulandan 4,200 fazla; bunun nedeni de araştırılmadı.
- Deponun taze bir klonu, `v0.1.20` etiketli `b128700` üzerinde: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmada geçti: 264 geçti, 6 yok sayıldı, 115.8 saniyede. Bir kez çalıştı.
- crates.io'nun 0.1.20 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. MCP Registry 0.1.16'yı listeler: 0.1.17 ile 0.1.20 arasındaki sürümler orada kayıtlı değildir.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.20'deki hatalar ve öğrettikleri

- **Ölçümün üç aşaması başkalarının yükü altında çalıştı.** Geçiş, `playground`, `crates` ve
  `install` aşamalarında eşiğine ulaşmadı ve yine de ölçtü. Bunlardan hiçbir şey kullanılmıyor; üç
  saat sonra sakin bir makinede yinelendiler ve projenin karşılaştırması iki programla sırayla
  çalıştırıldı.
- **0.1.19 changelog'unun bir cümlesi iki programı yanlış sırayla anıyor.** "Ölçülenler" altında
  değişmemiş bir isteği 0,145 ile 0,172 ms'ye karşı 0,162 ile 0,174 ms, 196 satırlık bir sayfanın
  düzenlenmesini 36,4 ile 39,0 ms'ye karşı 36,7 ile 39,3 ms olarak, 0.1.18'e karşı 0.1.19 diye
  okunan bir cümlede veriyor; 0,162 ile 0,174 ve 36,7 ile 39,3 değerleri 0.1.18'e aittir. Benchmark
  tabloları doğrudur ve sayfaların değişmediği saptaması geçerlidir. Aynı rapor 0.1.20 için
  okunurken bulundu. Cümle yerinde, altı dilin hepsinde düzeltildi; o bölümde başka hiçbir şey
  değişmedi.
- **Beş sürüm boyunca cargo önbelleği olmadan çalıştı.** 0.1.15'ten beri `RUSTC_WORKSPACE_WRAPPER`,
  bir yapılandırmanın wrapper'ını geçersiz kılmak için boş bir değere ayarlanıyordu ve bunun neye
  mal olduğunu kimse ölçmedi. 0.1.20'nin wrapper'ı derleyicinin her başlatılmasını
  pahalılaştırdığında ve bir Mac'teki denetim başlatmayı neredeyse iki kat yavaş bulduğunda ortaya
  çıktı. O zamandan beri bir şeyi geçersiz kılan bir ayar yalnızca geçersiz kılınacak bir şey
  olduğunda konur ve daha yavaş bir sayı, bedel olarak yazılmadan önce nedenine kadar izlenir.
- **Sınırın bir testi, yavaş bir makineyi hata sandı.**
  `cold_start_ends_a_cargo_that_hangs_at_its_limit_and_the_next_request_prepares_again` cargo'ya 40
  sn verir ve boru kaldırıldıktan sonraki ilk istekten 200 bekliyordu. `cf2e7b1` üzerindeki `full`
  koşusunda, sakin bir makinede 16 sn süren bu hazırlık başkalarının yükü altında 40 sn'den uzun
  sürdü ve sınırın dediği gibi sonlandırıldı; `cold-start` alanı başarısız oldu. 64 hesap döngüsü
  altında eski test üçte üç aynı iletiyle başarısız oldu, yenisi üçte üç geçti: en çok dört kez
  sorar ve her istek hazırlığı yeniden başlatmak zorundadır. İlk başarısızlığı saklayan bir sunucu
  onu kırmızıya çevirir (`research/2026-12-17-0.1.20/cold-start-limit-under-load.txt`). Bir testteki
  zaman penceresi, sakin bir koşuya göre değil, sunucunun verebileceği yanıtlara göre ölçülür.
- **Bir test, sunucu günlüğünün satırlarını onlar gelmeden saydı.**
  `every_change_of_what_stands_in_the_place_of_a_configuration_of_cargo_is_a_new_state` `quick`
  içinde bir kez başarısız oldu: yanıt gelmişti, testin günlüğü okuyan iş parçacığı ise sunucunun
  yanıttan önce yazdığı satırları henüz saklamamıştı
  (`research/2026-12-17-0.1.20/log-read-before-it-arrived.txt`). Yük altında hata 17 koşuda yeniden
  görülmedi; neden, koddan ve o tek çıktıdan okundu. Bu test ve sınırın testi artık saymadan önce
  kendi isteklerinin satırını bekliyor. Günlüğü bir yanıtın hemen ardından okuyan öteki testler
  gözden geçirilmedi.
- **README'nin bir satırı önceki bir sürümün sayılarını korudu.** Gerçekte çalıştırılanların
  tablosu, boş önbellekle ilk başlangıcı ölçümde 14.4 ila 14.6 s, tablonun çalıştırılmasında 14.1 s
  olarak veriyordu; çalıştırılması 17.2 s süren 0.1.19'un README'sinde de öyleydi. 0.1.20 için ölçüm
  14.6 ila 15.0 s, tablonun çalıştırılması ise yanında bir `full` koşusu çalışırken 15.1 s verdi.
  Tablonun sayıları, çalıştırmasının çıktısına karşı satır satır okunurken bulundu.

## 0.1.19 (2026-12-17)

0.1.19, cargo'nun bir proje için okuduğu dosyalarla ilgilidir: lockfile, cargo yapılandırmaları ve
bir yapılandırmanın adını verdiği kaynaklar. Kuralı 0.1.18'in kuralıdır: desteklenen bir durum
`cargo run`'ın sonucunu verir, desteklenmeyen bir durum ise gerekçesiyle 501 verir. Bulgular,
0.1.18'in bağımsız incelemesinden ve "Rusterpret Debugger" ajanının 2026-12-16 tarihinde bir Mac'te
yaptığı denetimlerden gelir. 0.1.19, Linux üzerinde (`x86_64-unknown-linux-gnu`, Ubuntu 26.04),
0.1.18'in üzerine geliştirilir ve test edilir.

### `Cargo.lock`, `cargo run`'ın yazdığı gibi yazılır

0.1.18'e kadar, `Cargo.lock` dosyası `Cargo.toml` ile uyuşmayan bir proje, biri cargo'yu elle
çalıştırana kadar 500 yanıtı veriyordu, örneğin yerel bir kütüphanenin sürümü değiştikten sonra;
lockfile'ı olmayan bir proje de 500 yanıtı veriyordu. `cargo run` her iki durumda da dosyayı yazar.
0.1.19 aynısını yapar.

- **Nasıl:** cargo, Rusterpret'in manifestlerin özel kopyasında, cargo'dan önce gelen her retten
  sonra çevrimdışı çözümler. Yalnızca farklı olan bir sonuç yazılır, sunulan klasördeki geçici bir
  dosya ve bir yeniden adlandırma ile.
- **Aynı dosya:** projenin bir ikizinde `cargo run --offline`, testin bayt bayt karşılaştırdığı
  lockfile'ı yazar; bağımlılığı olmayan bir proje, yerel bir kütüphanesi olan, kaynağı kendi
  yerinde duran bir kütüphanesi olan ve bir dizin kaynağından bir crate'i olan proje için.
- **Aynı sunucu yanıt verir,** yeniden başlatma olmadan. Uyan bir lockfile'a dokunulmaz.
- **Söylenir:** günlük, dosyayı Rusterpret'in yazdığını belirtir ve `describe` onu
  `dependencies.written` altında adlandırır.
- **Ağ olmadan.** Lockfile, cargo home'da bulunmayan bir pakete ihtiyaç duyduğunda yanıt yüksek
  sesli olan olarak kalır, çıkış yolu olarak `cargo generate-lockfile` ile, ve hiçbir dosya oluşmaz.
- **Playground'da asla,** çünkü orada bir oturum için cargo çalışmaz.
- **cargo'yu içeride tutan bir retten önce değil.** cargo'nun sunulan klasörün dışında okumasını
  ya da yazmasını veya bir program başlatmasını engelleyen her şey önce denetlenir: dosyaların türü
  ve boyutu, bayraklar, `paths`, `include`, klasörden dışarı giden bir yol ve üstteki bir klasördeki
  workspace; onun için cargo lockfile'ı oraya yazardı, Rusterpret ise hiç yazmaz.
- **Proje sonradan reddedilse de kalır.** Rusterpret'in henüz çalıştıramadığı, derleme betiği ya da
  `[lints]` içeren bir proje 501 yanıtı verir ve lockfile yine de yazılır: `cargo run` onu tam bu
  projede derlemeden önce yazar. `describe` onu retle birlikte adlandırır.
- **Bir bağlantının içinden değil, dosyanın haklarına karşı da değil.** Bağlantı olan bir
  `Cargo.lock`, yazılması gerektiğinde 501 yanıtı verir; cargo ise bağlantının içinden yazar. Yazma
  hakkı olmayan ya da okunamayan bir dosya 500 yanıtı verir, `cargo run` orada nasıl başarısız
  oluyorsa öyle, ve değiştirilmez. Yazılıp yazılamayacağı cargo'nun denediği gibi, yazmak için
  açılarak denenir, kipinden okunmaz; başka bir sahibin lockfile'ı çalıştırılmadı.
- **Paket kilidi yok.** cargo yazarken bir kilit tutar. Rusterpret yeniden adlandırmadan önce
  dosyayı bir kez daha karşılaştırır ve değişmişse hiçbir şey yazmaz; karşılaştırma ile yeniden
  adlandırma arasında kaydeden bir düzenleyici değişikliğini kaybeder.
- **Bir korumanın testi yok:** cargo, lockfile'ı eskimiş saydıktan sonra olduğu gibi bırakırsa
  hiçbir şey yazılmaz. Bu durum üretilemedi.

### cargo için kendine ait bir sınır

`--analysis-limit` bir isteğin beklemesini bitirir, cargo'yu değil; bu yüzden takılan bir cargo
sunucunun sonuna kadar kalıyordu. `--cargo-limit <seconds>` bir cargo çağrısını bitirir, başka bir
değer verilmediyse 600 sn sonra. Bekleyen istekler gerekçesiyle 503 alır, sonuç saklanmaz ve
sonraki istek bağımlılıkları yeniden hazırlar. Standart kütüphaneyi hazırlayan cargo çağrıları da
aynı sınırın altındadır.

### Bir cargo dosyasının yerinde ne duruyor

- **Her tür ayrı bir durumdur.** Eksik, bir dosya, bir klasör, özel bir dosya, 16 MiB'den büyük,
  okunamaz, hiçbir yere götürmeyen bir bağlantı: birinden ötekine geçişi aynı sunucu izler. 0.1.18
  bir klasörü eksik dosya sayıyordu; bu yüzden `.cargo/config.toml` yerindeki bir klasör 500 yanıtı
  veriyor ve kaldırıldıktan sonra da 500 vermeye devam ediyordu (hata ayıklayıcı tarafından bir
  Mac'te bulundu).
- **cargo'nun yerel olarak başarısız olduğu şey, cargo'nun gerekçesiyle 500'dür,** sayfanın
  `cargo run`'ı nasıl başarısız oluyorsa öyle: bir yapılandırmanın ya da `Cargo.lock`'un yerinde
  bir klasör, bir sözdizimi hatası, okunamayan bir dosya.
- **16 MiB'den büyük bir dosya 501 ile reddedilir** ve okunmaz. 400 MiB'lik bir yapılandırmayla
  0.1.18'in sunucusu yaklaşık 1.258 MB kullanıyor ve her istek için 1,2 ile 1,4 sn harcıyordu;
  0.1.19 yaklaşık 31 MB kullanır ve 1 ms'den az harcar (release derlemeleri, her biri üç çalıştırma,
  `research/2026-12-16-0.1.19/large.txt`; çalıştırmalar sırasında makinenin başkalarından gelen
  yükü arttı, bellek buna bağlı değildir).

### Yeni retler

- **Bir cargo yapılandırmasındaki `include` 501 yanıtı verir.** cargo yerel olarak adını verdiği
  dosyaları alır. Rusterpret bunu şimdilik reddeder, çünkü cargo o dosyaları Rusterpret onlara
  bakmadan önce okurdu: oradaki adlandırılmış bir boru cargo'yu tutuyordu. `include`'u kabul etmek
  açık iştir.
- **Dosya olmayan bir şey içeren bir dizin kaynağı 501 yanıtı verir:** yapılandırmanın adını
  verdiği bir dizin kaynağındaki her paketin manifesti ve sağlama toplamları listesi, cargo onları
  okumadan önce incelenir.

### Güvenlik ve doğruluk: standart kütüphane ve kendi cargo yapılandırman

Rusterpret standart kütüphaneyi sürüm başına bir kez, cargo ile, önbelleğinin klasöründe hazırlar.
cargo, çalıştığı klasörün üstündeki bir klasörde bulunan her `.cargo/config.toml` dosyasını okur ve
önbellek alışılmış yerindeyken bu `~/.cargo/config.toml` dosyasını da kapsar. 0.1.18'e kadar bunun
dört etkisi vardı; yayımlanmış 0.1.18 ile gösterildi
(`research/2026-12-16-0.1.19/cold-0.1.18-*.txt`):

- Orada adı verilen bir `rustc-wrapper` çalışıyordu, çalıştırmada 40 kez, ve ana makinenin bir
  bağlayıcısı 5 kez.
- Oradaki bir `[profile.release]` başka bir standart kütüphane derliyordu ve o önbellekte
  kalıyordu. Böyle bir kütüphaneyle farklı yanıt veren bir sayfa 19 durumda arandı ve bulunmadı.
- Eksik bir klasöre giden `paths`, eksik bir dosyanın `include`'u ya da dosyanın yerinde bir
  klasör, sunucuyu dinlemeye başlamadan bitiriyordu.
- Önbelleğin üstündeki bir klasörde bulunan ve hazırlığın yardımcı projesini workspace'inin üyesi
  olarak adlandıran bir `Cargo.toml`, kütüphanenin nasıl derleneceğine karar veriyordu: release
  profilindeki bir paket geçersiz kılmasıyla sayfa başka bir kütüphaneyle 200 yanıtı veriyor ve
  cargo o klasöre bir `Cargo.lock` yazıyordu. 0.1.19'un bağımsız incelemesi tarafından bulundu ve
  yayımlanmış 0.1.18 ile gösterildi.

Projenin kendi yapılandırmasının bir etkisi yoktu ve programlar için arayüz açıkken bir program
böyle bir dosya yazamaz: `.cargo/config.toml` için `write` ve `move` reddedilir ve `.cargo`'ya
ulaşan bir sayfa durdurulur. Arayüz olmadan bir sayfa geliştiricinin haklarıyla yazar ve önbellek
sunulan klasörün altındayken onun üstüne bir yapılandırma bırakabiliyordu.

0.1.19'dan beri:

- **Yapılandırma ve ortam ne derse desin aynı kütüphane.** cargo, `PATH`, `HOME`, `TMPDIR`,
  `SDKROOT` ve `DEVELOPER_DIR` değişkenlerini koruyan boşaltılmış bir ortamla çalışır. Wrapper'lar
  boşaltılır, ana makinenin bağlayıcısı ve release profilinin on değeri çağrıyla birlikte belirlenir
  ve kaynağın, hiçbir yapılandırmanın adını veremeyeceği kendine ait bir adı vardır. Test,
  kütüphaneyi bu ayarların her biriyle hazırlar ve her dosyayı yapılandırmasız bir çalıştırmanın
  kütüphanesiyle karşılaştırır. Bir yapılandırmanın hiçbir programı çalışmaz.
- **Önbelleğin üstündeki hiçbir şey workspace sayılmaz.** Hazırlığın yardımcı projesi kendi
  başına bir workspace'tir; bu yüzden cargo daha yukarı bakmaz ve oraya lockfile yazmaz. Test,
  kütüphaneyi ve önbelleğin üstündeki dosyaların listesini öncesi ve sonrasıyla karşılaştırır. Bir
  projenin özel kopyası da aynı şekilde korunur: önbelleğin üstündeki bir workspace onu üye olarak
  adlandırırsa proje 501 yanıtı verir ve cargo hiçbir şey yazmaz.
- **Geçersiz kılınamayan şey hazırlığı reddeder,** dosya ya da anahtarla ve çıkış yoluyla:
  `[env]`, `paths`, `[patch]`, `include`, bir `target.'cfg(..)'` tablosundaki bağlayıcı,
  profildeki bir paket geçersiz kılması, Rusterpret'in tanımadığı bir tablo, normal dosya olmayan
  ya da 16 MiB'den büyük bir dosya, bir klasör, bir sözdizimi hatası. Yanıt 501'dir. Herhangi bir
  şey derlenmeden önce cargo'nun planı okunur ve standart kütüphanenin, toolchain'in kaynakları
  dışında bir yerden gelecek bir paketi de hazırlığı reddeder; yollar önce çözümlenir, çünkü cargo
  onlardaki `..` bileşenini korur.
- **Sunucu yine de dinler.** Her sayfa gerekçeyle yanıt verir ve yapılandırma onarılınca sonraki
  istek kütüphaneyi hazırlar, yeniden başlatma olmadan. Playground başlangıcında gerekçeyle ve
  0'dan farklı bir çıkış koduyla biter.
- **Kütüphane 0.1.19 için yeniden derlenir,** her sürümde olduğu gibi: önbelleğin klasörü sürümü
  taşır, bu yüzden 0.1.18'in bir kütüphanesi devralınmaz.
- **0.1.18'e göre derleyici çağrıları iki eklemeyle ayrılır,** `-C linker=cc` ve
  `-C codegen-units=16`, 31 birimin hepsinde (oradaki `units.txt`).

### 0.1.19'da henüz desteklenmeyenler

- Bir cargo yapılandırmasındaki `include` ve önbellek klasörünün üstündeki bir
  `target.'cfg(..)'` tablosundaki bağlayıcı.
- Bir yapılandırmanın cargo'yu götürdüğü, dizin kaynağı dışındaki kaynaklar incelenmez; cargo
  sınırı orada takılan bir cargo'yu bitirir.
- Önbellek klasörünün altındaki, Rusterpret'in kendi cargo home'undaki yapılandırma, cargo
  çalışmadan önce incelenmez: oraya yazabilen, hazırlanmış kütüphaneyi de değiştirebilir. Ayrıca
  cargo, standart kütüphane hazırlanırken yapılandırmayı üç kez okur: ayarlar, plan ve derleme
  için; aradaki bir değişiklik fark edilmez.
- 0.1.18'in saydıkları kalır: derleyici bayrakları, `[lints]`, `[patch]` ve `[replace]`, üyeleri
  olan bir workspace, bir bağlantı üzerinden ulaşılan bir kütüphane.

### Testler

- `quick` içinde 14 yeni test ve `full`'un yeni `cold-start` alanında dört test; bu alan standart
  kütüphaneyi kendine ait boş bir önbellekle 29 kez hazırlar (yaklaşık 9 dakika).
- Mutasyonlar, her biri derlenip kendi testlerine karşı çalıştırıldı
  (`research/2026-12-16-0.1.19/`): lockfile, sınır, `include`, boyut ve dizin kaynağı için 10'dan
  9'u kırmızı oldu, onuncusu yukarıda adı geçen testsiz korumadır; bir klasörü eksik dosya sayan
  mutasyon iki testini de kırmızı yaptı; standart kütüphane için 7'den 7'si kırmızı oldu.

### Ölçülenler

0.1.19, crates.io'dan kurulduğu haliyle 0.1.18'e karşı, sırayla, kendi worktree'sinden `266200d`
commit'i üzerinde; `install` aşaması `64273bf` üzerinde, `crates` aşaması ise bir kez daha, kodu son
kod olan `e40c674` üzerinde ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Sayfalar değişmedi,** bir programın çalıştırmalarının kendi aralarındaki farkın ötesinde:
  değişmemiş bir istek 0,162 ile 0,174 ms'ye karşı 0,145 ile 0,172 ms, 196 satırlık bir sayfanın
  düzenlenmesinden sonraki ilk istek 36,7 ile 39,3 ms'ye karşı 36,4 ile 39,0 ms. Zaten kayıtlı bir
  vakanın formu üç çalıştırmanın hepsinde 0,02 ms daha düşük.
- **`Cargo.toml` içeren bir proje 0.1.18'deki kadar sürer:** sonraki bir başlatma 296 ile 309 ms,
  `Cargo.toml` değişikliğinden sonraki ilk istek 297 ile 298 ms, değişmemiş bir istek 0,39 ile
  0,49 ms.
- **Güncellemeden sonraki ilk başlatma standart kütüphaneyi yeniden hazırlar,** her güncellemeden
  sonra olduğu gibi: boş önbellekle 15,34 sn ve 15,18 sn, 0.1.18 için 15,09 sn ve 14,94 sn'nin
  yanında, her biri için bir başlatma. Yeni kurulumda üç çalıştırmada 14,7 ile 15,1 sn sürdü.
  Derleyici çağrılarının artık `-C linker=cc` ve `-C codegen-units=16` taşıması sayfaların hiçbir
  satırında görünmüyor.
- **400 MiB'lik bir cargo yapılandırması** yukarıda, cargo dosyalarıyla ilgili kısımdadır.

### 0.1.19'un doğrulanması

Bir Mac'te tek tek durumlar elle çalıştırıldı, adı verilen commit'ler üzerinde, arm64 üzerinde
macOS 27.3 ile; 0.1.19'un testleri orada bütün olarak çalışmadı.

- `46f26fe` üzerinde: sunulan klasörde ve üstündeki klasörde `.cargo/config.toml` ve
  `.cargo/config` yerindeki bir klasör, yol ve `Is a directory` ile 500 yanıtı verir ve
  kaldırıldıktan sonra aynı süreçten yerel değerle 200 verir.
- `1f03ad5` üzerinde: boş bir önbellek ve önbelleğin üstünde bir yapılandırmayla bir wrapper ve
  bir bağlayıcı 200 yanıtı verir ve işaretleri yazılmaz, `overflow-checks` 200 yanıtı verir,
  `[env]` ve `paths` anahtarla 501 yanıtı verir, bir klasör ise 501 ve ardından aynı süreçten 200
  verir.
- İlk adayın kodu olan `64273bf` üzerinde: boş önbellekle ilk başlatma `SDKROOT` ve `DEVELOPER_DIR`
  ile de onlarsız da 200 yanıtı verir, yani `cc` araçları boşaltılmış ortamda bulur;
  yapılandırmadaki ve sunucunun ortamındaki bir wrapper işaret bırakmaz; `[env]`, `paths`, bir
  `source.rusterpret-std` tablosu ve bir klasör 501 ve sonrasında 200 yanıtı verir. Eksik bir
  lockfile cargo'nun yazdığı gibi yazılır, yazma hakkı olmayan bir dosya cargo'nun başarısız olduğu
  gibi 500 yanıtı verir, bir bağlantı reddedilir ve bağlantı ile hedefi değişmeden kalır, üstteki
  bir workspace'in üyesi ise hiçbirini almaz. `cold-start` alanının durumlarından 17'si ve
  önbelleğin sunulan klasörün altında olduğu durum geçti. Orada çalıştırılmayanlar: yabancı bir
  kaynak ve derleme betiği içeren durumlar, hiçbir yere götürmeyen bağlantı, adlandırılmış boru ve
  takılan bir cargo için sınır.
- Yine `64273bf` üzerinde: `~/.cargo/config.toml` olarak hiçbir yere götürmeyen bir bağlantı, boş
  ve dolu önbellekle, yerelde olduğu gibi 200 yanıtı verir; `paths` ve bir `source.rusterpret-std`
  tablosu 501 ve sonrasında 200 yanıtı verir; SIGTERM ile bitirilen altı sunucu geride hiçbir şey
  bırakmaz. Bekçi orada macOS'un `/bin/sh` kabuğu olan Bash 3.2.57 altında, cargo yerine geçen bir
  süreçle çalıştı: `--cargo-limit 2` ile yanıt 2,013 sn sonra gerekçesiyle 503 olur ve bu sırada
  durağan bir sayfa 200 yanıtı verir; sunucuya SIGTERM ve SIGKILL gönderildikten sonra iki süreç
  grubu da yaklaşık 40 ms sonra boşalır; 42 çıkış kodu, 3.145.728 baytlık standart çıktı ve
  4.194.304 baytlık standart hata değişmeden geçer. macOS'ta çalıştırılmayanlar: derleme betiğinde
  işaret bulunan ve başka yere yönlendirilen bir kaynak, engelleyen bir boru ve takılan gerçek bir
  cargo ile SIGKILL; Linux'ta bunları `cold-start` alanı ve bekçinin testleri gösterir.

`f4f4e5c` adayının, kodu yazmamış olan başka bir geliştirici thread'i tarafından bağımsız incelemesi
(`research/2026-12-16-0.1.19-review-2/`): sondaları, standart kütüphanenin dört yazımla adlandırılan
kaynağı için, hiçbir şeyi değiştirmeyen sunucu ortamı ve `[alias]` için ve lockfile'ın her durumu
için, her biri `cargo run` yanında, tuttu. Bir hata buldu: önbellek klasörünün üstünde, yardımcı
projeyi kendi workspace'inin üyesi sayan bir `Cargo.toml` başka bir standart kütüphane veriyor ve
kendi yanına bir `Cargo.lock` yazıyordu; 0.1.18'de de öyle. Ayrıca şunları gösterdi: cargo'nun
planının denetimi tek başına, toolchain kaynaklarının içinden geçen bir yolla aşılabiliyordu; bir
lockfile'ın yazma hakkı dosya açılarak değil kipinden okunuyordu; iki sınır da anlatılmamıştı.
`e40c674` dördünü de yukarıda anlatıldığı gibi düzeltir. Yayımlanmış 0.1.18 ile yapılan karşı deneme
orada aynı hatayı gösterir: başka bir kütüphane ve önbelleğin üstündeki klasöre yazılan bir
`Cargo.lock` (`research/2026-12-16-0.1.19/workspace-0.1.18.txt`). İkinci turunda, `e40c674` koduyla
`21dcc50` üzerinde on bir sonda çalıştı: ilk turun onu değişmeden geçti, önbelleğin üstünde dört
biçimde bir workspace aynı kütüphaneyi bırakır ve üstünde `Cargo.lock` oluşmaz, sayfası taşan bir
proje ise önbelleğin üstünde kendi profili olan bir workspace altında 501 yanıtı verir; yanlış
değerle bir 200 hata olurdu. Kaynağın reddi olmadan planın denetimi tek başına düz yolu ve `..`
içeren yolu 501 ile reddetti ve hiçbir derleme betiği çalışmadı. Kararı yayımlamaktı. Yalnızca
okunan, çalıştırılmayan: başka bir sahibin lockfile'ı, bir denetim ile onu izleyen cargo çağrısı
arasındaki iki an ve cargo'nun olduğu gibi bıraktığı bir lockfile. Bir ileti açık iş olarak kalır:
önbelleğin üstünde, üyelerini cargo'nun yükleyemediği bir workspace, sunulan klasörün dışındaki bir
üye gerekçesiyle 501 ile reddedilir; oysa oraya önbelleği taşıma önerisi yakışır; yerelde proje
orada çalışır.

Geliştiricinin Linux'taki kendi denetimleri, çıktılarıyla birlikte `research/2026-12-16-0.1.19/`
klasöründe: kodun mutasyonları, her biri derlenip kendi testlerine karşı çalıştırıldı; bunlardan
10'da 9, 1'de 1, 7'de 7, 9'da 7 ve incelemeden sonraki düzeltmeler için 4'te 4'ü bir testi kırmızı
yaptı. Yeşil kalan ikisi, kendi testi olmayan korumalardır: cargo'nun olduğu gibi bıraktığı bir
lockfile ve okunamayan bir lockfile'ın eksik sayılması, ki bunu hakların denetimi yakalar. Yeşil
kalan üçüncüsünün, cargo'nun planının okunmasının, incelemeden beri bir testi var: kaynağın reddi
olmadan plan tek başına yabancı klasörü yine reddeder, yolları da çözümlenmeden bırakılırsa soğuk
başlatma kırmızı olur. Bir tanesi daha kendisini ölçen çalıştırmayı bitirdi ve sayılmaz. Sunucunun
ortamındaki bir derleyici bayrağı standart kütüphaneyi olduğu gibi bırakır ve 0.1.18'den beri olduğu
gibi bir projeyi 501 ile reddeder, tek bir dosya ise 200 yanıtı verir; `cold-start` alanının
`environment` durumu ve bayrakların testi bunu sabitler.

`testctl.py full`, `21dcc50` üzerinde, yalıtılmış bir kopyada, referans istemciyle geçti.
Çalıştırılanlar, on yedi alanın hepsi: programın, fuzz paketinin ve konuğun biçimlendirmesi ve
lint'i, 6'i yok sayılan 253 test (benchmark, dayanıklılık çalıştırması ve soğuk başlatmanın dördü),
playground sayfası, TypeScript SDK 1.32.2 ile yapılan denetim, `aarch64-apple-darwin` standart
kütüphanesiyle yapılan testler, bunlardan ikisi önceki gibi dışarıda bırakıldı, 1797464046 tohumuyla
20.000 tur boyunca derin rastgele çalıştırma, dört hedefin her biri için 181 sn fuzzing, hiçbirinde
bütçe içinde bir şey bulunmadı, 541 sn'de 4 testle soğuk başlatma ve paket. Önceki bir çalıştırmadan
devralınan: yok. Atlananlar: denetleyecek bir şeyi olmayan Miri ve Loom. Eksik kalan: yok. Kurulu
bir zamanlama yok. Bu commit'ten sonra yalnızca belgeler değişti. README komutları `e40c674` release
derlemesi üzerinde çalıştırıldı.

### 0.1.19'un yayını

2026-12-17 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.19` etiketli `d3e9f2f` commit'i, o etiketin release'i ve crates.io üzerinde `rusterpret` 0.1.19 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-16-0.1.19/publication/`):

- README'deki tek satırlık kurucu, GitHub'dan alınarak, `rusterpret` 0.1.19 sürümünü crates.io'dan boş bir dizine kurdu (`--root`). Toolchain makinede zaten vardı. Tüm çalıştırma 14.1 saniye, derleme 13.2 saniye sürdü; başladığında yük 2.0 idi. Kurulan komutun ilk başlatılması, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.1 saniye sürdü. Sonra yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,291,880 bayttır, checkout içindeki derlemeden 40 az. Bunun nedenine bakılmadı.
- Bu sürümde yeni olanlar, kurulan komutla, aşağıdaki yeni klondan alınan ilk crate projesinin bir kopyasında, `strsim` bir dizin kaynağından gelirken: sayfa 200 ve `1` yanıtını verdi. `Cargo.lock` kaldırıldığında 200 ve `1` yanıtını verdi ve lockfile yeniden oradaydı, baytı baytına özgün hali. `Cargo.toml` içinde paketin sürümü 0.2.0 yapıldığında 200 ve `1` yanıtını verdi ve lockfile, projenin bir ikizinde `cargo run --offline` komutunun yazdığıyla aynıydı; günlük iki yazmayı da nedeniyle andı. `.cargo/config.toml` içinde `include` varken adıyla birlikte 501, o dosyanın yerinde bir klasör varken cargo'nun orada başarısız olduğu gibi 500 yanıtını verdi; her biri geri alındıktan sonra da yeniden başlatma olmadan yine 200 ve `1`. Sunucu sona erdikten sonra hiçbir cargo süreci kalmadı. `--cargo-limit` kurulan komutla çalıştırılmadı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.18 sürümünün crates.io'dan kurulmuş olduğu bir dizinin kopyası için çalıştırıldığında onu 13.6 saniyede 0.1.19 ile değiştirdi, derleme 13.1 saniye. Ardından ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 14.9 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.18'in klasörü, önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,291,880 bayttır, boş bir dizine kurulanla aynı.
- Rust bulunmayan bir makinede, boş bir ev diziniyle ve en küçük ortamla benzetilerek: aynı satır önce rustup'ı, sonra rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını içeren toolchain'i (1.5 GB), sonra `rusterpret` 0.1.19 sürümünü kurdu. Toplam 35.7 saniye, derleme için 13.3 saniye. O ev dizinindeki yeni bir bash, `rusterpret` komutunu buldu; ilk başlatılması 14.3 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,295,968 bayttır, boş bir dizine kurulandan 4,088 fazla; buna da bakılmadı.
- Deponun `v0.1.19` etiketli `d3e9f2f` üzerindeki yeni bir klonu: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında, 253 geçen ve 6 yok sayılan testle, 114.3 saniyede geçti. Bir kez çalıştı.
- crates.io'nun 0.1.19 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. MCP Registry 0.1.16 sürümünü listeliyor: 0.1.17, 0.1.18 ve 0.1.19 oraya girilmedi.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.19'daki hatalar ve öğrettikleri

- **Her ilk başlatmayı reddeden bir commit gönderildi.** cargo'nun planının denetimi bir paketin
  kimliğini okuyordu ve cargo, toolchain ile gelen paketleri crates.io kimliğiyle adlandırır.
  `quick` geçti, çünkü önbelleği sıcaktır ve standart kütüphaneyi hiç hazırlamaz; `cold-start`
  alanı bunu dakikalar sonra gösterdi. O zamandan beri bu hazırlıktaki bir değişiklik göndermeden
  önce `cold-start` çalıştırır ve test planı bunu tetikleyici olarak adlandırır.
- **Bir commit iletisi, kırmızı olan bir çalıştırmayı yeşil olarak andı.** Commit'ten önceki
  `quick` çalıştırmasında bir başarısızlık vardı; sunucunun günlüğünü son satırı gelmeden okuyan bir
  testten. İleti daha önceki bir çalıştırmanın sayısını taşıyordu. O zamandan beri bir iletideki
  sayı, tam o durumun çalıştırmasının çıktısından okunur. Test artık satırını bekliyor.
- **Bir betik programı değiştirdi ve testi değiştirmeden durdu.** Altı dakikalık bir çalıştırma,
  düzeltildiği sanılan bir başarısızlığı iki kez tekrarladı, çünkü betiğin çıktısı süzülmüştü. O
  zamandan beri böyle bir betik tek bir dosyayı değiştirir ya da neyi değiştirdiğini yazdırır ve
  çıktısı bütünüyle okunur.
- **Bir çalıştırma kullanırken kaynaklar düzenlendi.** Bir `quick` çalıştırması, değişiklikle
  ilgisi olmayan yirmi kırmızı testle döndü. O zamandan beri bir çalıştırmanın derlediği klasörde,
  çalıştırma bitene kadar hiçbir şey düzenlenmez.
- **Bir mutasyon, kendisini ölçen çalıştırmayı bitirdi.** Kendi süreç grubu olmadan cargo'nun
  bekçisi sunucunun grubunu öldürür; bir testin altında bu, test çalıştırması ve çevresindeki
  betiktir. Sonuç elde edilmemiş sayılır ve öyle bildirilir.
- **Sürüm numarasının değiştirilmesi yeni bir cümleye isabet etti.** Beş dilde, 0.1.18'in bir
  Mac'teki çalıştırmasıyla ilgili cümle 0.1.19 hakkında bir cümleye dönüştü. Her sürümün dil
  başına, İngilizce dosyaya karşı sayımı bunu commit'ten önce buldu.

## 0.1.18 (2026-12-16)

0.1.18, 0.1.17'deki bir projenin kütüphanelerini sağlamlaştırır. Kuralı şudur: desteklenen bir
durum `cargo run`'ın sonucunu verir, desteklenmeyen bir durum ise gerekçesiyle 501 verir, hiçbir
zaman başka bir değerle 200 vermez. Bulgular, "Rusterpret Debugger" ajanının 0.1.17 adayı üzerinde,
Linux'ta ve bir Mac'te, 2026-12-15 tarihinde yaptığı denetimlerden gelir. 0.1.18, Linux üzerinde
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), 0.1.17'nin üzerine geliştirilir ve test edilir.

### Derleyici bayrakları adlarıyla reddedilir

0.1.17, bir cargo yapılandırmasının ve ortamın rustflags değerlerini tek söz etmeden dışarıda
bırakıyordu: `[build]` altında `rustflags = ["--cfg", "fast"]` varken `cfg!(fast)` döndüren bir
sayfa, `cargo run` `true` yazdırırken 200 ile `false` yanıtını verdi. Bu yanlış bir yanıttır.
0.1.18 böyle bir projeyi 501 ile yanıtlar ve ayarı adlandırır; bu, sonraki bir sürüm bayrakları
cargo'nun derleyiciyi kendi çağırışlarından alana kadar sürer.

- **Reddedilenler:** bir cargo yapılandırmasında liste ya da tek metin olarak `build.rustflags` ve
  `target.<triple>.rustflags` ya da `target.<cfg>.rustflags`; sunucunun ortamında `RUSTFLAGS`,
  `CARGO_ENCODED_RUSTFLAGS`, `CARGO_BUILD_RUSTFLAGS` ve `CARGO_TARGET_<TRIPLE>_RUSTFLAGS`; ve
  Rusterpret'ın hazırladığı hedeften başka bir hedefi adlandıran `build.target` ya da
  `CARGO_BUILD_TARGET`.
- **Yeniden başlatma olmadan.** Yapılandırma dosyası kalktığında sonraki istek yeniden yanıt verir.
- **Bir `target.<cfg>` tablosu, `cfg` ifadesi değerlendirilmeden reddedilir.** Bayrakları bu
  makinede geçerli olmayacak bir projeyi de reddedebilir: yanlış değil, açıkça.
- **İki çağrı yerine bir çağrı.** Ayarlar, tüm yapılandırmayı cargo'nun birleştirdiği şekliyle
  veren tek bir `cargo config get` çağrısından gelir. Aynı yanıt, 0.1.17'nin her biri için cargo'yu
  bir kez çağırdığı `[env]` adlarını ve `unstable` tablosunu da verir.

### Yol bağımlılıkları, cargo herhangi bir şeyi çözümlemeden önce denetlenir

Sunulan klasörün dışına götüren bir bağlantı üzerinden ulaşılan bir kütüphane için 0.1.17 501 ile
yanıt veriyordu, ancak debugger ajanının aldığı bir sistem çağrısı izi, cargo'nun dışarıdaki
`Cargo.toml` dosyasını çoktan açtığını ve onun `src/lib.rs` dosyasına baktığını gösterdi. 0.1.18
önce cargo'ya yalnızca manifestin özel bir kopyasının yol bağımlılıklarını sorar
(`cargo metadata --no-deps`, bunların hiçbirini açmaz), her birinin manifestini sunulan klasörün
altında ve hiçbir bağlantıdan geçmeden kendisi açar, onu kopyaya yerleştirir ve yeni bir yol
çıkmayana kadar yeniden sorar. Klasörden çıkan bir yol ya da yolu üzerindeki bir bağlantı orada
reddedilir.

- **Bir izle denetlendi:** bağlantı dışarıyı gösterirken sunucunun hiçbir süreci dışarıdaki
  klasörün altında bir dosya açmaz; geriye o klasörün tek bir `readlink` çağrısı kalır, Rusterpret
  bununla içerideki bir bağlantıyı dışarı götüren bir bağlantıdan ayırt eder.
- **Manifestin yerinde bir tuzak:** dışarıda geçerli olmayan bir manifest ya da onun yerinde, bir
  okuyucuyu bekletecek adlandırılmış bir kanal (named pipe) hiçbir şeyi değiştirmez: yanıt 501'dir
  ve cargo'nun dosya hakkındaki mesajı görünmez.
- **Sunulan klasörün dışındaki bir workspace'i ya da üyeyi adlandıran bir manifest** 501 ile
  reddedilir; 0.1.17 burada cargo'nun dışarıdaki dosya hakkındaki mesajıyla 500 yanıtını veriyordu.
- **`[patch]` ve `[replace]`, cargo çözümlemeden önce reddedilir.** Bunların bir yoldan aldığı bir
  paket, cargo'nun adlandırdığı yol bağımlılıkları arasında yer almaz ve cargo, 0.1.17 onu
  reddetmeden önce, sunulan klasörün dışında da olsa, onun manifestini açıyordu. Artık `patch` ya da
  `replace` adını geçiren bir `Cargo.toml` ve bunlardan birini ayarlayan bir cargo yapılandırması,
  cargo'nun o çalıştırmasından önce 501 ile yanıtlanır. 0.1.17 bir klasörden alınan böyle her paketi
  zaten reddediyordu; bu yüzden çalışmış hiçbir proje reddedilmez.
- **Tabloların başlıkları ve anahtarlarla bulunur.** Rusterpret, cargo dosyayı kabul ettikten sonra,
  tırnak içindeki adlar ve onların kaçış dizileri çözülmüş olarak, manifestin tablo başlıklarını,
  noktalı anahtarlarını ve satır içi tablolarını izler ve en üst düzeyde bir anahtar `patch` ya da
  `replace` ile başladığında reddeder. Kendisi `patch`, `replace` ya da `lints` adını taşıyan bir
  bağımlılık, bir testin `cargo run` karşısında gösterdiği gibi çalışır. Biçimini izleyemediği bir
  dosya reddedilir.
- **Kapanmayan:** sunulan klasörün üstündeki bir klasörde bulunan bir `Cargo.toml` dosyası,
  cargo'nun kendi workspace aramasıyla okunur. Okunamadığında yanıt, arızanın bu türünü adlandırır.

### `[lints]` adıyla reddedilir

Bir `Cargo.toml` içindeki `[lints]` düzeyleri Rusterpret tarafından uygulanmaz ve 0.1.17 bunu
bilinen bir sınır olarak söylüyordu: `dead_code = "deny"` ve kimsenin çağırmadığı bir fonksiyonla
`cargo run` hatayla durur, sayfa ise 200 ile yanıt veriyordu. 0.1.18, projenin ya da sayfa için
derlenen yerel bir kütüphanenin `Cargo.toml` dosyası `lints` adını, `lints.workspace = true` olarak
da, geçirdiğinde 501 ile yanıt verir ve dosyayı adlandırır. Tablo olmadan sonraki istek, yeniden
başlatma olmadan, yeniden yanıt verir. Derlenmeyen bir kütüphane, yalnızca testler için olan bir
kütüphane, ret getirmez. Bir cargo yapılandırmasındaki bir `[lints]` tablosunun sabitlenmiş cargo
ile etkisi yoktur: denendiğinde uyarıyı verir, hata vermez; bu yüzden reddedilmez. Arayüz üzerinden
ret, aynı metinle `run` işleminin 501 durumu olarak gelir.

### Kendi kütüphanelerin

- **Yalnızca testler ya da yalnızca bir derleme için olan bir kütüphaneye dokunulmaz.** Yalnızca
  `[dev-dependencies]` altındaki yerel bir kütüphane 0.1.17'de 500 ile ("no matching package"),
  build script'i olmayan bir paketin `[build-dependencies]` altındaki bir kütüphane ise 501 ile
  yanıt veriyordu. İkisi de `cargo run` üzerinde etkili değildir ve iki proje de artık native olarak
  olduğu gibi yanıt verir. Bir build script'i varsa 501 kalır.
- **Yerel bir kütüphanede `#![feature]`.** Yerel bir kütüphane, bir sayfanın yapabildiği gibi ve
  native olarak olduğu gibi, sabitlenmiş nightly'nin kararsız bir özelliğini açabilir; 0.1.17
  `E0725` ile yanıt veriyordu. Bir test, `#![feature(specialization)]` içeren bir kütüphaneyi
  `cargo run` karşısında çalıştırır. crates.io'dan bir crate `E0725` hatasını korur.
- **Sunulan klasörün altında mutlak bir yolla adlandırılan bir kütüphane**, programlar için arayüz
  kapalıyken çalışır ve onun bir değişikliği sonraki istekte yeni sonucu verir. Arayüz açıkken 501
  ile reddedilmeye devam eder.
- **Yerel bir kütüphanenin yeni bir sürümü.** Bir kütüphanenin `Cargo.toml` dosyasındaki sürüm
  değiştiğinde `cargo run` yeni `Cargo.lock` dosyasını kendisi yazar; hiçbir zaman kilit dosyası
  yazmayan Rusterpret ise 500 ile yanıt verir. Yanıt artık arızanın türünü arayüz olmadan da
  adlandırır: `Cargo.lock`, `Cargo.toml` ile uyuşmaz; onu yazan komutla birlikte. Cargo onu
  yazdıktan sonra sonraki istek yeniden başlatma olmadan yanıt verir. Kilit dosyasını yazmak sonraki
  bir sürümün işidir.
- **Bir Mac'te `pthread` ve `dl`.** macOS'in sistem kütüphanesi ikisini de taşır; bu yüzden bir
  Apple hedefi için bunları `#[link]` ile adlandıran bir crate artık reddedilmez. `util` orada
  reddedilmeye devam eder. Linux'ta yorumlanan macOS standart kütüphanesiyle denetlendi; debugger
  ajanı 0.1.17'nin üç retini bir Mac'te gördü.

### Güvenlik

- **Bir cargo yapılandırmasındaki `paths`, cargo çalışmadan önce reddedilir.** `b1662c5` adayının
  bağımsız denetimi, cargo klasörünün ya da projenin yapılandırmasındaki `paths = [...]` ifadesinin,
  ret gelmeden önce ilk `cargo metadata` çağrısına sunulan klasörün dışındaki bir manifesti
  açtırdığını buldu: orada geçerli olmayan bir manifestle yanıt cargo'nun mesajıyla birlikte 500
  oldu, onun yerine konmuş adlandırılmış bir kanalla 74 s sonra 503 oldu ve sunucu sona erdikten
  sonra cargo'nun bir süreci canlı kaldı. 0.1.17 ve önceki sürümler etkilenir; bu, durumla
  gösterildi: kurulu 0.1.17'ye karşı kanal 75 s sonra 503 verdi ve geride cargo bıraktı. 0.1.18,
  `paths` ifadesini `[patch]` ve `[replace]` gibi, cargo'nun başka herhangi bir çağrısından önce 501
  ile ve `cargo config get` yanıtından aldığı adıyla reddeder.
- **Cargo'nun okuduğu bir dosyanın yerindeki adlandırılmış kanal artık sunucuyu tutmuyor.**
  İncelemenin deltası, sunulan klasörde ya da onun üstündeki bir klasörde `.cargo/config.toml`
  olarak duran adlandırılmış bir kanalın sunucunun kendisini beklettiğini buldu: port açık, yanıt
  yok, günlükte satır yok ve `--analysis-limit` etki etmiyordu, bir durumda 14 dakika boyunca.
  Sunucu bu dosyaları, projenin işareti için, kendisi ve süre sınırı olmadan okuyordu. 0.1.17 ve
  önceki sürümler etkilenir; bu, sunulan klasördeki durumla gösterildi. Artık sunucu `Cargo.toml`,
  `Cargo.lock` ve cargo'nun yapılandırma dosyalarını yalnızca olağan dosyalarsa okur ve cargo'nun
  her çağrısından önce sunulan klasörden köke kadar `Cargo.toml`, `.cargo/config` ve
  `.cargo/config.toml` dosyalarına, `Cargo.lock` dosyasına ve cargo klasörüne bakar: bunlardan biri
  kanal, aygıt ya da soket ise 501 ve nedeniyle yanıt verilir ve cargo çalışmaz. Sunulan klasörün
  üstündeki bir `Cargo.toml` da artık sunucunun izlediklerine dahildir; böylece değişmesi projeyi
  yeniden hazırlar. Bir test, arayüzle ve arayüzsüz, sekiz yere bir kanal koyar: saniyeler içinde
  501, bu sırada klasörün bir dosyası teslim edilir ve kanal kalkınca sayfa yeniden başlatma olmadan
  yine yanıt verir. Bakma ile okuma arasında bir dosya hâlâ değiştirilebilir; bu durum için
  aşağıdaki bekçi cargo'yu sunucuyla birlikte sonlandırır.
- **Cargo'nun hiçbir süreci sunucudan uzun yaşamaz.** Şimdiye kadar cargo'nun eski bir çağrısını
  yalnızca projenin daha yeni bir durumu sonlandırıyordu. Artık cargo'nun her çağrısını bir bekçi
  başlatır: `/bin/sh`, yeni bir süreç grubunun lideri olarak cargo'yu o grupta başlatır ve sunucudan
  gelen bir boruda bekler; boru kapandığında, sunucu öldürüldüğü için de olsa, kendi grubunu
  öldürür, başka hiçbir şeyi değil. Bekçi cargo'dan önce oradadır, hiçbir süreci bir numarayla
  öldürmez ve yalnızca kabuğun yerleşik komutlarını kullanır; böylece sunucunun `PATH`
  değişkenindeki hiçbir program çalışmaz. Daha yeni bir durum, eski bir çağrıyı bu boruyu kapatarak
  sonlandırır. Testler cargo'yu, projenin üstünde bir workspace aradığı yerde adlandırılmış bir
  kanalda tutar, arayüzle ve arayüzsüz ve `cat`, `kill`, `sleep` ve `sh` programları iz bırakacak
  bir `PATH` ile, sunucuyu SIGKILL ile sonlandırır ve onun başlattığı hiçbir süreç bulmaz; daha yeni
  bir durum iki değil, bir cargo'yu bekler bırakır. Bekçinin beş mutasyonundan dördü bir testi
  başarısız kılar, cargo'nun borunun okuma ucunu devraldığı biri ise hiçbir şeyi değiştirmez.

### 0.1.18'de henüz desteklenmeyenler

0.1.17 için listelenen her şey, bu sürümün düzelttikleri dışında geçerliliğini korur. Üyeleri olan
bir workspace, sunulan klasörün içindeki bir bağlantı üzerinden ulaşılan bir kütüphane ve arayüz
açıkken mutlak bir yolla adlandırılan bir kütüphane 501 ile yanıt verir. `[lints]`, derleyici
bayrakları ve cargo'nun bir paket için ayarladığı ortam uygulanmaz ve adlarıyla 501 yanıtını verir.
Bir projenin, `cargo run`'ın başka bir değer verdiği yerde 200 ile yanıt verdiği bilinen bir durum
vardır: programlar için arayüz açıkken, bir cargo yapılandırmasının `[env]` tablosunun ayarladığı
bir ad `option_env!` için yoktur; 0.1.17 böyle karar vermişti, çünkü ret bir programa
yapılandırmanın ne içerdiğini söylerdi.

Delta incelemesinin bulduğu üç şey bir sonraki sürüme açık kalıyor ve hiçbiri yeni değil. Bir cargo
yapılandırmasındaki `include`, cargo'yu Rusterpret'in bakmadığı bir dosyaya götürür: orada bir kanal
ya da aygıt varsa cargo bekler, sayfa 503 yanıtını verir, sunucu yanıt vermeyi sürdürür ve sona
erdikten sonra geriye hiçbir şey kalmaz; `/dev/zero` ile cargo sonsuza dek okur ve belleği
ölçülmedi. Çok büyük bir izlenen dosya: `.cargo/config.toml` olarak 400 MB ile ilk yanıt, sınıra
rağmen 50 s sonra 500 oldu, sonraki her yanıt 2.5 s sürdü ve sunucu 1,230 MB boyutuna büyüdü, çünkü
o dosyayı her istekte okuyup özetini çıkarır; bu, 0.1.17 ile çalıştırılmadı. Bir de bir dizin
kaynağının klasörleri: orada bir paketin `Cargo.toml` dosyası olarak duran bir kanal cargo'yu tutar.

### Testler

Her biri aynı projenin `cargo run` çalıştırmasıyla karşılaştırılan yeni testler:

- bir yapılandırmadaki bayraklar, dört yazılışta, arayüzle ve arayüz olmadan, her biri adıyla
  reddedilen ve dosya kaldırıldıktan sonra yeniden yanıtlanan, ve başka bir makine için
  `build.target`;
- sunucunun ortamındaki bayraklar, dört değişkende, arayüzle ve arayüz olmadan, ve
  `CARGO_BUILD_TARGET`;
- dışarıdaki bir kütüphaneye bir bağlantı, geçersiz bir manifestle ve yerinde adlandırılmış bir
  kanalla;
- manifesti geçerli olmayan dışarıdaki bir yol bağımlılığı, arayüzle ve arayüz olmadan: 501 ve
  yanıtta, günlükte ya da cargo'nun mesajında dosyadan tek söz yok;
- yalnızca `[dev-dependencies]` altında bir kütüphane ve yalnızca `[build-dependencies]` altında
  bir kütüphane;
- `#![feature(specialization)]` içeren bir kütüphane ve `#![feature(rustc_attrs)]` içeren bir
  kütüphane;
- mutlak bir yolla adlandırılan, iki kez değiştirilen, arayüz açıkken reddedilen ve yol dışarı
  götürdüğünde reddedilen bir kütüphane;
- sürümü değişen bir kütüphane, cargo kilit dosyasını yazana kadar ve yazdıktan sonra;
- `[lints]`, sayfanın ve bir kütüphanenin `Cargo.toml` dosyasında, lint ile duran `cargo run`
  karşısında: HTTP üzerinden ve arayüzün `run` işlemiyle reddedilen, tablo olmadan yeniden
  yanıtlanan ve yalnızca testler için olan bir kütüphanede reddedilmeyen;
- iki yazılışta `[patch]`, biri adında bir kaçış dizisiyle, ve `[replace]`, her biri dışarıda
  geçerli olmayan bir manifesti adlandıran, arayüzle ve arayüz olmadan, ve bir cargo
  yapılandırmasında `[patch]`, yamayı alan `cargo run` karşısında;
- `patch`, `replace` ve `lints` adlı üç yerel kütüphanesi olan, üç kelimenin anahtar sözcük olarak
  da, birkaç satırlık bir metinde ve `[package.metadata]` altında geçtiği, `cargo run` gibi yanıt
  veren bir proje; ve 14 yazılışta, başlık, noktalı anahtar ve satır içi tablo olarak üç tablo, her
  biri reddedilen, üçü üyeleri olan bir workspace olarak;
- bir sayfanın adlandırdığı `pthread`, `dl` ve `util`, Linux için ve macOS standart kütüphanesi
  için;
- projenin ve cargo klasörünün yapılandırmasında, her biri dışarıdaki adlandırılmış bir kanalı
  manifest olarak adlandıran `paths`: saniyeler içinde 501 ve sunucunun bitiminden sonra cargo'nun
  hiçbir süreci kalmaz; ayrıca projenin üstündeki bir kanalda takılan ve sunucuyla birlikte sona
  eren bir cargo;
- `rusterpret` ile sürümü yazdıran ve 0 ile biten `rusterpret --version` ve `-V`. 0.1.17'ye kadar
  ikisi de kullanım yardımını yazdırıyordu.

0.1.17'nin artık native tarafı da belirten, debugger ajanının yazdığı testleri: iki kez bulunan bir
modül (`E0761`) cargo'nun çalıştırmasıyla, sayfanın paketinde cargo'nun çalıştırdığı bir build
script'i, cargo'nun `CARGO_PKG_NAME`, `CARGO_PRIMARY_PACKAGE` ve `CARGO_PKG_VERSION` için verdiği
değerler ve profil altında `cfg!(panic = "abort")`. Mac'teki çalıştırmadan beri iki beklenti
platforma göre geçerlidir: `+verbatim` ile adlandırılan bir kütüphane native olarak macOS'te
bağlanır ve Linux'ta başarısız olur, ve cargo macOS'te `-C split-debuginfo` geçirir, bu da bir
analiz üzerinde etkili değildir. Yayımlanmış 0.1.17'nin Mac'teki ikinci çalıştırması iki beklenti
daha ekledi: macOS'in bağlayıcısı ikinci bir `__rust_dealloc` için yalnızca uyarır ve program 11
yazdırır, oysa Linux'ta bağlanmaz; ve cargo orada `LD_LIBRARY_PATH` yerine
`DYLD_FALLBACK_LIBRARY_PATH` adını verir. İkisinde de Rusterpret önceden olduğu gibi yanıt verir,
ilkinde 501 ile. Bu dördü Linux'ta, macOS standart kütüphanesi yorumlanarak da çalıştı, bir Mac'te
çalışmadı: `+verbatim` ve `-C split-debuginfo=unpacked` orada geçiyor mu, bunu debugger ajanı
yayından sonra denetler.

### Ölçülenler

0.1.18, crates.io'dan kurulduğu haliyle 0.1.17'ye karşı, sırayla, `4f539ea` commit'i üzerinde kendi
worktree'sinden ölçüldü; tablolar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Projesiz sayfalar**, bir programın çalıştırmalarının ayrıştığından öteye değişmedi: değişmemiş
  bir istek 0.159 ila 0.187 ms, 0.1.17'de 0.158 ila 0.189 ms; 196 satırlık bir sayfanın
  düzenlenmesinden sonraki ilk istek 36.6 ila 37.2 ms, 0.1.17'de 36.0 ila 37.3 ms.
- **`Cargo.toml` dosyası olan bir proje 10 ila 20 ms daha geç başlar** ve `Cargo.toml`
  değişikliğinden sonra da o kadar uzun sürer: sonraki bir başlatma 283 ila 298 ms sürüyordu, şimdi
  300 ila 310 ms sürüyor. Fazladan bir cargo çağrısı, herhangi bir şey çözümlenmeden önce yol
  bağımlılıklarını adlandırır ve her çağrının çevresinde bir kabuk durur.
- **Bir projeye yapılan değişmemiş bir istek**, 0.38 ms yanında 0.45 ila 0.51 ms sürdü, çünkü sunucu
  eksik olan her izlenen dosya için sisteme iki kez soruyordu. `058c277` commit'i bir kez sorar.
  Yalnızca başka bir ajan derleme yaparken ölçüldü: 0.1.17'nin 0.39 ila 0.49 ms değerinin yanında
  0.39 ila 0.42 ms; bu bir karşılaştırma değil, bir gözlemdir.
- **Zaten kaydedilmiş bir vaka için form**, üç çalıştırmanın hepsinde 0.03 ms fazla ölçtü: 0.390 ila
  0.411 ms yerine 0.425 ila 0.432 ms. Nedeni aranmadı.

### 0.1.18'in doğrulanması

Kodu yazmamış olan, geliştiricinin başka bir thread'inin `b1662c5` adayı üzerindeki bağımsız
denetimi (`research/2026-12-15-0.1.18-review/`): sunulan klasörün dışına çıkan yollara, profile,
bayraklara, `[env]` tablosuna, bir yapılandırmada adlandırılan programlara, git'e ve çevrimdışı
başka bir registry'ye ve 18 yazılışta `[lints]` tablosuna yönelik yoklamaları dayandı ve koddaki 11
mutasyonundan 9'u bir testi başarısız kıldı. Geçen ikisinden Apple'daki adlarla ilgili olanı,
`testctl.py full` içindeki `foreign-target` alanının çalıştırdığı gibi macOS standart kütüphanesiyle
çalıştığında testi başarısız kılar; diğeri cargo'nun `-Zallow-features=` ayarını
`-Zallow-features=x` yapar, bu da bir manifestin istediği hiçbir özelliğe hâlâ izin vermez,
dolayısıyla bir testin görebileceği hiçbir şey değişmez. Kararı, `paths` durumundan önce
yayımlamamaktı; 0.1.18 bu durumu yukarıdaki gibi düzeltir.

Aynı thread ardından her düzeltmeyi inceledi. `bd42a22` üzerinde ilk bekçiyi okudu ve cargo'nun
bekçisiz kaldığı iki anı ve `PATH` değişkeninden alınan programları belirtti. Bekçinin şimdiki
haliyle `fbe5b2c` üzerinde 17 yoklama tuttu: sunucu KILL, TERM ya da INT ile sonlandırıldıktan sonra
hiçbir süreç kalmadı, boruyu yalnızca sunucu ve kabuk tutuyordu, cargo'nun çıkış kodu ve 70 MB
çıktısı aktarıldı. Aynı tur, bir yapılandırma dosyasının yerinde duran ve sunucunun kendisini tutan
adlandırılmış kanalı buldu. Bunu düzelten `ce9734a` üzerinde dokuz yoklama tuttu, düzeltmelerin altı
mutasyonunun her biri bir testi başarısız kıldı ve kararı yayımlamak oldu
(`research/2026-12-16-0.1.18-delta/`). Denetlenmeyenler: böyle bir dosyanın yerinde bir soket,
incelemenin kendisince bir kanallı dizin kaynağı, sunulan klasörün üstündeki durumun 0.1.17'ye karşı
denenmesi, bir Mac'te `-C split-debuginfo` ve `+verbatim`, ve bir dosyaya bakma ile onu okuma
arasındaki an.

`testctl.py full`, `a4c6fd6` üzerinde, yalıtılmış bir kopyada, referans istemciyle geçti.
Çalıştırılanlar, on altı alanın hepsi: programın, fuzz paketinin ve konuğun biçimi ve lint denetimi,
2'si yok sayılan 238 test, playground'un sayfası, TypeScript SDK 1.32.2 ile denetim, eskisi gibi
ikisi dışarıda bırakılan `aarch64-apple-darwin` standart kütüphanesiyle testler, 1797446525
tohumuyla 20,000 tur süren derin rastgele çalıştırma, dört hedefin her biri için 181 s fuzzing,
hiçbirinde bütçe içinde bir şey bulunmadı, ve paket. Önceki bir çalıştırmadan alınan: yok.
Atlananlar: denetleyecek bir şeyi olmayan Miri ve Loom. Tamamlanmayan: yok. Kurulu bir zamanlama
yok. README'nin komutları `058c277` üzerinde çalıştı; o commit'ten sonra yalnızca belgeler değişti.
`mcp-publisher` 1.8.33, `server.json` dosyasını geçerli saydı. MCP Registry hâlâ 0.1.16 sürümünü
listeliyor: 0.1.17 oraya girilmedi, çünkü bunun için yapılan oturum açma onaylanmadan süresi doldu.

### 0.1.18'in yayını

2026-12-16 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposunda `v0.1.18` etiketli `c22b783` commit'i, o etiketin release'i ve crates.io üzerinde `rusterpret` 0.1.18 crate'i. Her şey Linux makinesinden gönderildi ve yayımlandı.

Ardından kurulum, bir kullanıcının çalıştırdığı biçimde, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-16-0.1.18/publication/`):

- README'deki tek satırlık kurucu, GitHub'dan alınarak, `rusterpret` 0.1.18 sürümünü crates.io'dan boş bir dizine kurdu (`--root`). Toolchain makinede zaten vardı. Tüm çalıştırma 15.4 saniye, derleme 13.9 saniye sürdü; başladığında yük, başkalarının işi yüzünden 48 idi. Kurulan komutun ilk başlatılması, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.2 saniye sürdü. Sonra yeni bir `hello.rs` sundu: `42`, ve `6 * 7` yerine `6 * 8` yazıldıktan sonra `48`. Kurulan komut 2,211,616 bayttır, checkout içindeki derlemeden 184 fazla. Bunun nedenine bakılmadı.
- Bu sürümde yeni olanlar, kurulan komutla: `rusterpret --version` ve `-V`, `rusterpret 0.1.18` yazdırdı. Aşağıdaki yeni klondan alınan yerel kütüphane projesinin, sayfası `cfg!(fast)` döndüren bir kopyası 200 ve `false` yanıtını verdi. Yapılandırmasının `[build]` bölümünde `rustflags = ["--cfg", "fast"]` varken 501 yanıtını verdi ve `build.rustflags` adını andı; aynı projenin `cargo run` komutu ise `true` yazdırdı. Yapılandırmada `paths` ile, `Cargo.toml` içinde `[lints]` ile ve `.cargo/config.toml` olarak adlandırılmış bir kanalla her seferinde nedeniyle birlikte 501 yanıtını verdi; her biri geri alındıktan sonra da yeniden başlatma olmadan yine 200 ve `false`. Sunucu sona erdikten sonra hiçbir cargo süreci kalmadı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.17 içeren bir dizin için çalıştırıldığında onu 13.2 saniyede 0.1.18 ile değiştirdi, derleme 12.5 saniye. Ardından ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 15.0 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.17'nin klasörü, önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB. Kurduğu komut 2,211,616 bayttır, boş bir dizine kurulanla aynı. Bu denetimin ilk denemesi kendi kurulumu yüzünden başarısız oldu: 0.1.17 sürümünü sabitlenmiş toolchain yerine makinenin varsayılan toolchain'iyle kuruyordu.
- Rust bulunmayan bir makinede, boş bir ev diziniyle ve en küçük ortamla benzetilerek: aynı satır önce rustup'ı, sonra rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını içeren toolchain'i (1.5 GB), sonra `rusterpret` 0.1.18 sürümünü kurdu. Toplam 34.9 saniye, derleme için 13.0 saniye. O ev dizinindeki yeni bir bash, `rusterpret` komutunu buldu; ilk başlatılması 15.9 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,215,112 bayttır, boş bir dizine kurulandan 3,496 fazla; buna da bakılmadı.
- Deponun `v0.1.18` etiketli `c22b783` üzerindeki yeni bir klonu: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu ve `cargo test` ilk çalıştırmasında, 238 geçen ve 2 yok sayılan testle, 102.8 saniyede geçti. Bir kez çalıştı.
- crates.io'nun 0.1.18 için gösterdiği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir. MCP Registry 0.1.16 sürümünü listeliyor: ne 0.1.17 ne de 0.1.18 oraya girildi, çünkü cihaz koduyla oturum açma onaylanmadan süresi doldu ve deponun belirteci, girdiyi yayımlayacak workflow'u ekleyemiyor.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışında hiçbir şey değiştirilmedi.

### 0.1.18'deki hatalar ve öğrettikleri

- **Altında değişen kod üzerinde bir ölçüm.** Benchmark her çalıştırmadan önce programı derler ve
  bekçi, ölçüm sürerken aynı checkout içinde yeniden yazıldı. İkinci çalıştırmasından itibaren
  hiçbir testin çalıştırmadığı kodu ölçtü ve `crates` aşamasında durdu, çünkü o bekçi cargo'yu hemen
  öldürüyordu: bir kabuğun arka plan işi boruyu değil `/dev/null` dosyasını okur. O geçişten hiçbir
  şey kullanılmıyor. O zamandan beri bir ölçüm, içinde hiçbir şeyin düzenlenmediği, sabit bir commit
  üzerindeki kendi worktree'sinden çalışır ve notu o commit'i adlandırır.
- **Kimsenin beklemediği bir çalıştırma.** Ölçüm, oturumdan uzun yaşasın diye bağımsız başlatıldı.
  46 dakika sonra durdu, geliştiriciyi hiçbir şey uyandırmadı ve durdurulan çalıştırmanın bir
  sunucusu hâlâ dinlerken iş 16 saat durdu. O zamandan beri uzun bir çalıştırma, sonu bildirilen bir
  arka plan komutudur ve bir kesintiden sonra ilk adım kendi çalıştırmalarına ve süreçlerine
  bakmaktır.

## 0.1.17 (2026-12-15)

0.1.17, projesi kendi kütüphanelerini `path` ile adlandıran sayfaları çalıştırır; bu, sahibin
2026-12-05 tarihli talimatıdır: kendi kütüphanende yalnızca bir fonksiyonu değiştir, sayfaya
dokunma, yeniden yükle ve yeni sonucu gör. 0.1.17, Linux üzerinde (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04), 0.1.16'nın üzerine geliştirilir ve test edilir.

### Kendi kütüphanelerin

Bir proje kendi klasörünün altındaki kütüphaneleri göreli bir `path` ile adlandırabilir ve böyle bir
kütüphane aynı şekilde başka birini kullanabilir. Bir kütüphanenin bir fonksiyonunun, modüllerinden
birinin ya da eksik olan bir modül dosyasının değişikliği bir sonraki istekte yeni sonucu verir ve
cargo çalıştırmaz; bkz. [Kendi kütüphanelerin](README.md#kendi-kütüphanelerin).

- **Cargo planlar, analiz süreci derler.** Sunucu başladığında ve `Cargo.toml`, `Cargo.lock` ya da
  cargo'nun bir yapılandırma dosyası değiştiğinde, özel kopya üzerindeki
  `cargo check --unit-graph` planı her yerel kütüphaneye edition'ını, feature'larını, profilini ve
  bağımlılıklarını verir ve `cargo check` yalnızca crates.io'dan gelen crate'leri hazırlar. Ardından
  analiz süreci her yerel kütüphaneyi, kullanımlarının sırasıyla, sayfayla aynı dosya okuyucusu
  üzerinden kendisi derler ve sayfaya `--extern` ile verir.
- **Bir kütüphane her derlemede yeni bir ad alır.** Analiz süreci `-C metadata` olarak kendine ait
  rastgele bir değer ve bir sayaç verir; böylece yerel bir kütüphanenin bir sembol adı hiçbir zaman
  iki farklı içeriği temsil etmez ve analiz sürecinin önceki bir derlemeden sakladığı hiçbir çeviri
  çalışamaz. Bir kütüphanenin yeniden derlenip derlenmeyeceğine bir sayfada olduğu gibi derleyicinin
  okuduğu dosyalar ve boşuna aradıkları karar verir: bir kütüphane, argümanları, bu dosyalardan
  biri, kullandığı bir kütüphanenin derlenmesi ya da `[env]` ile ayarlanan adlar, yani sonucuna
  giren her şey değiştiğinde yeniden derlenir. Kullandığı bir kütüphanenin derlenmesi, dosyasının
  adıyla değil numarasıyla karşılaştırılır.
- **Bir analiz sürecinin sakladıkları.** Yerel bir kütüphanenin fonksiyonları ve static'leri ile
  başka crate'lerin onun tipleriyle örneklenen fonksiyonları sayfayla birlikte çevrilir ve sayfanın
  fonksiyonları gibi hazırlıklar arasında saklanmaz. Bir analiz sürecinin sakladığı kütüphane
  fonksiyonları bir kütüphanenin değişiklikleriyle büyümez.
- **Neden kütüphanenin `cargo check` ile değil.** Her koddan önceki yoklama
  (`research/2026-12-05-local-library/probe.txt`) bu yolda iki hata buldu. Cargo bir yol paketini
  içeriğine göre değil, yerine göre adlandırır; bu yüzden bir fonksiyonun yalnızca gövdesi
  değiştikten sonra sembol adları aynı kalır ve yoklamada eski gövdenin saklanan çevirisi 2 durumun
  2'sinde çalıştı (bulgu A). Ayrıca cargo bir dosyayı yeniden denetleyip denetlemeyeceğine dosyanın
  zamanına göre karar verir; bu yüzden zamanı geriye giden bir dosya denetlenmedi (bulgu B). İkisinin
  de artık bir testi var.
- **Argümanlar cargo'nunkilerdir.** Bir test her kütüphanenin argümanlarını `cargo check -v`
  komutunun aynı birim için `rustc`'ye verdikleriyle karşılaştırır: bir feature açık ve kapalıyken,
  2021 ve 2024 edition'larıyla ve başka bir yerel kütüphanenin kullandığı bir kütüphaneyle.
  `-C metadata`, `-C extra-filename`, `-C incremental`, çıktının ve `-L`'nin yolları, kaynağın yolu
  ve mesajların biçimi, bir analize etki etmeyen `-C linker=` ve `-C strip=` ile Rusterpret'in kendi
  ayarları olan `--sysroot`, `-Zalways-encode-mir` ve `-Zallow-features=` dışında her fark testi
  başarısız kılar: crates.io'dan bir crate için olduğu gibi `-Zalways-encode-mir` ayarını ve
  hazırladığı standart kütüphanenin `--sysroot` değerini ekler, `-Zallow-features=` ise cargo'yu
  başlatma biçiminden gelir.
- **Sayfa, paketinin ayarlarını alır.** Sayfanın ayarları aynı plandaki paketinin biriminden, bir
  kütüphanedekiyle aynı fonksiyon üzerinden gelir: özelliklerinin `--cfg` değerleri, `--check-cfg`,
  `-C overflow-checks`, `-C debug-assertions` ve crates.io'dan gelen kütüphaneler. Yukarıdaki test
  bunları da taşma denetimlerini, hata ayıklama doğrulamalarını ve hata ayıklama bilgisini kapatan bir
  profille `cargo check -v` karşısında karşılaştırır. Şimdiye kadar bir sayfa, profil ne derse desin
  taşma denetimleri ve hata ayıklama doğrulamalarıyla çalışıyordu; bu yüzden
  `[profile.dev] overflow-checks = false`, `cargo run` komutunun sarmalanmış değeri verdiği yerde bir
  panic veriyordu; bu, sayfalar için 0.1.15'ten beri geçerlidir.
- **`panic = "abort"` reddedilir.** `panic = "abort"` içeren bir profil, bir sayfa ve yerel bir
  kütüphane için 501 ile yanıtlanır. Native olarak bir panic o zaman süreci geri sarmadan sonlandırır
  ve hiçbir test yorumlayıcının aynısını yaptığını göstermez. Şimdiye kadar bir kütüphane
  `-C panic=abort` alıyordu, sayfa almıyordu; bu yüzden `cfg!(panic = "abort")` aralarında
  farklıydı.
- **Kullanılmayan bir bağımlılık, cargo'nun ele aldığı gibi.** Cargo her birime
  `--force-warn=unused_crate_dependencies` ile birlikte `--json=unused-externs-silent` verir. Bu
  JSON ayarıyla derleyici böyle bir lint'i hiç bildirmez; bu, sabitlenmiş derleyicinin
  `report_unused_deps_in_crate` kodunda okundu. Bu yüzden `#![deny(unused_crate_dependencies)]`
  taşıyan ve kullanmadığı bir bağımlılığı olan bir kütüphane ya da sayfa native olarak derlenir.
  Rusterpret mesajlarını metin olarak yazar ve bu ayarı alamaz; bunun yerine lint'i derleyicide
  `allow` ile sınırlar, sayfalar ve yerel kütüphaneler için aynı şekilde; bu, `deny` ve `forbid`
  altında `cargo run` ile aynı yanıtı verir. Cargo'nun bu iki ayarı yukarıdaki karşılaştırmanın
  dışında kalır. Düzeltme crates.io'dan bağımlılıkları olan sayfalar için de geçerlidir: 0.1.15'ten
  beri böyle bir sayfa 500 ile yanıt veriyordu.
- **`describe`** yerel kütüphaneleri `dependencies.libraries` altında adlandırır; her birini crate
  adı, klasörü, argümanları ve kullandığı yerel kütüphanelerle, aracın duyurduğu şemada da. Arayüz
  açıkken argümanlardaki yollar cargo'nun mesajlarındaki gibi maskelenir.
- **Bir dosya hakkındaki her yanıt sayılır.** Derleyici bir dosyanın var olup olmadığını sorup
  okumadan evet yanıtını aldığında, örneğin `a.rs` ve `a/mod.rs` ile `mod a;` için, o dosya artık
  sayfanın ya da kütüphanenin kaynaklarından biridir. Şimdiye kadar bir sayfa, `a/mod.rs`
  kaldırıldıktan sonra başka bir dosya değişene kadar `E0761` hatasını koruyordu; bu, sayfalar için
  0.1.15'ten önceden beri geçerlidir. Bir yanıt, ister sonuç ister tanılama olsun, onun için
  derlenen her kütüphanenin dosyalarına bağlıdır; bu yüzden bir kütüphanenin tanılaması, ondan önce
  derlenen bir kütüphanenin bir dosyası değiştiğinde kaybolur. Bir klasör, derleyicinin saydığı gibi
  sayılır: derleyicinin dosya okuyucusu `path.exists()` sorar ve bir klasör buna evet der; bu yüzden
  `part/mod.rs` yanındaki bir `part.rs` klasörü native olarak olduğu gibi `E0761` verir, oysa yanıt
  şimdiye kadar 200 idi, sayfalar için de 0.1.16'dan beri; bu klasörün kaldırılması da görülür.
  Cargo'nun kendisi böyle bir klasörü görmez, çünkü parmak izlerinin dosyaları dosyalardır: daha
  önce derlenmiş bir hedef üzerinde `cargo run` eski programı korur, yeni bir derleme ise `E0761`
  verir.
- **Sonradan beliren bir build script'i.** Sayfanın paketinin ve her yerel kütüphanenin klasöründe
  `build.rs` ve `src/lib.rs` dosyalarının varlığı manifestler gibi izlenir, çünkü cargo onları bir
  manifestte bir satır olmadan bulur. Sunucu çalışırken yazılan bir `build.rs` bağımlılıkları
  yeniden hazırlatır ve 501 ile reddedilir; ondan hiçbir şey çalışmaz.
- **Durdurulan bir analiz süreci geride bir şey bırakmaz.** Bir analiz sürecinin derlenmiş
  kütüphaneleri önbellekte ona ait bir klasörde durur ve sunucu süreci durdurduğunda bu klasörü
  kaldırır. Her derleme orada bir kütüphane ve bir bağımlılık dosyası bırakır; şimdiye kadar her
  önceki derlemenin bağımlılık dosyası kalıyordu, çünkü derleyici onu `mylib-<name>.d` diye
  adlandırır ve kaldırma işlemi `libmylib-<name>.d` arıyordu.
- **Programın herhangi bir yerinde global bir ayırıcı.** Programın bir `#[global_allocator]`
  ayırıcısı olup olmadığı, derleyicinin sorduğu gibi programın her crate'ine sorulur (her crate'in
  `has_global_allocator` değeri, sabitlenmiş derleyicinin `inject_allocator_crate` kısmında
  okundu), artık yalnızca sayfaya değil. Yerel bir kütüphanede ya da crates.io'dan bir crate'te
  sayan bir ayırıcı artık sayfadaki bir ayırıcı gibi çalışır. Şimdiye kadar sessizce atlanıyordu:
  sayfa, `cargo run` `12345 1` verirken `12345 0` yanıtını veriyordu, crates.io'dan bir crate için
  bu 0.1.15'ten beri geçerliydi. Programda iki global ayırıcı ya da standart kütüphanenin
  ayırıcısının yanında bir `#[alloc_error_handler]`, derleyicinin hatasını onun sözleriyle verir;
  derleyici bu hatayı yalnızca bir programı bağladığı yerde bildirir, yani bir kütüphaneyi
  derlerken bildirmez. Fonksiyonları MIR olmadan gelen başka bir crate'in ayırıcısı, crate'i
  adlandıran bir 501 ile yanıtlanır.
- **Yükleyicinin `main`'den önce ya da sonra çalıştırdığı bir fonksiyon reddedilir.** Bir fonksiyonu
  sistemin yükleyicisinin çalıştırdığı bir bölüme koyan bir static, örneğin `ctor` crate'inin
  yazdığı gibi `#[used] #[link_section = ".init_array"]`, fonksiyonu native olarak `main`'den önce,
  `.fini_array` için de sonra çalıştırır. Rusterpret onu hiç çalıştırmadı: bir deneme, `cargo run`
  `5` yazarken `0` yanıtını verdi, sessizce, 0.1.0'dan beri. Artık sayfada, yerel bir kütüphanede ya
  da crates.io'dan bir crate'te böyle bir static, sayfa hazırlanırken bölümü, static'i ve crate'i
  adlandıran bir 501 ile yanıtlanır. Derleyiciye metin değil öznitelik sorulur (`codegen_fn_attrs`
  içindeki `link_section`). Bölümler, sabitlenmiş araç zincirinin native bir programının
  çalıştırdıklarıdır, `cargo run`'a karşı tek tek denendi: `main`'den önce `.preinit_array`,
  `.init_array` ve `.init_array.<n>`, sonra `.fini_array` ve `.fini_array.<n>`; bunlar yükleyicinin
  okuduğu dizilerdir (`elf.h` içinde `DT_PREINIT_ARRAY`, `DT_INIT_ARRAY`, `DT_FINI_ARRAY`). `.ctors`
  ve `.dtors` araç zincirinin bağlayıcısıyla (`rust-lld`) çalışmaz; bu yüzden izinli kalırlar ve
  `.data.mine` gibi başka her bölüm gibi native olarak olduğu gibi yanıt verirler. macOS'ta
  `__mod_init_func` ve `__mod_term_func` reddedilir; bu liste henüz bir Mac'te denetlenmedi. Araç
  zincirinin crate'leri hariç tutulur, çünkü standart kütüphanenin kendisi Linux'ta sürecin
  argümanlarını okumak için `.init_array` içine bir fonksiyon koyar.
- **Assembly, çıplak fonksiyonlar ve sabit sembol adları reddedilir.** Sayfanın, yerel bir
  kütüphanenin ya da crates.io'dan bir crate'in kodunun herhangi bir yerindeki bir `global_asm!`,
  çıplak bir fonksiyon (`naked_asm!` ile `#[unsafe(naked)]`) ve bir `asm!`, sayfa hazırlanırken 501
  ile yanıtlanır; `#[no_mangle]` ya da `#[export_name]` ile sabit bir sembol adı altında dışa
  aktarılan bir fonksiyon ya da static de öyle. Assembly metni okunmaz: `.pushsection .init_array`
  ile bir static'in yaptığı gibi bir fonksiyonu `main`'in önüne koyar ve derleyici onu kodun hiç
  çağrılmadığı yerde de derler; delta incelemesi, `cargo run` `51` yazarken `1` yanıtını veren bir
  sayfa buldu. Sabit bir sembol adı native olarak C kütüphanesinin bir fonksiyonunun yerini alır:
  `#[no_mangle] pub extern "C" fn getpid() -> i32 { 4242 }`, `cargo run` altında
  `std::process::id()` çağrısına `4242` verdirir, Rusterpret ise kendi sürecinin numarasıyla yanıt
  veriyordu; `_init`, `_fini` ya da `main` hiç bağlanmaz. Hiçbir sembol listesi karar vermez, çünkü
  böyle bir liste her platform ve her C kütüphanesi için farklı olurdu. Derleyiciye sorulur: bir
  tanımın `GlobalAsm` türü, `codegen_fn_attrs` içindeki çıplak fonksiyon işareti ve sembol adı, ve
  her fonksiyonun MIR'ındaki satır içi assembly; araç zincirinin crate'leri hariç tutulur. Sayfanın
  ulaştığı bir `asm!`, eskisi gibi satırıyla adlandırılır. Bütün bunlar muhtemelen 0.1.0'dan beri
  böyleydi; daha eski bir sürüme karşı yeniden üretilmedi. Aynısı, elle
  `#[rustc_std_internal_symbol]` ile işaretlenmiş bir fonksiyon ya da static için de geçerlidir;
  örneğin tek başına `__rust_dealloc`, native olarak bağlayıcıyı çift sembolle durdurur ve
  yorumlayıcı onu ayırıcının bir fonksiyonu sanıyordu; `#[global_allocator]`'ın bu işaretle
  oluşturduğu fonksiyonlar genişletmelerinden tanınır ve izinli kalır.
- **Araç zincirinin adlandırmadığı native bir kütüphane reddedilir.** Sayfanın, yerel bir
  kütüphanenin ya da crates.io'dan bir crate'in `#[link(name = …)]` ile adlandırdığı bir kütüphane
  native olarak yüklenir ve yükleyici onun başlatıcılarını `main`'den önce çalıştırır; Rusterpret
  bunu hiç yapmadı. Aynı çalıştırmada araç zincirinin bir crate'i aynı kütüphaneyi adlandırmıyorsa
  (derleyicinin `native_libraries` sorgusu), sayfa hazırlanırken kütüphaneyi ve crate'i adlandıran
  bir 501 ile yanıtlanır; bu sürümün araç zinciri Linux'ta `gcc_s`, `util`, `rt`, `pthread`, `m`,
  `dl` ve `c` adlarını verir (`rustc --print native-static-libs`), bu da `libc` crate'inin orada
  adlandırdığı altısını kapsar. `libc` crate'inin kendisinin bir build script'i vardır ve bu yüzden
  0.1.15'ten beri reddedilir.
  Yalnızca araç zincirinin kullandığı tür izinlidir: tür yok ya da `dylib`, Apple'da araç zinciri
  aynı framework'ü adlandırıyorsa `framework` da, ve hiçbir değiştirici yok. `kind = "static"`,
  `raw-dylib`, `link-arg` ve `+whole-archive` ya da `+verbatim` gibi her değiştirici, `c` için de,
  ad ve türle reddedilir: native olarak `cargo run` "could not find native static library `c`" ile
  durur.
- **macOS'te bu kural native programdan daha katıdır.** macOS toolchain'i, bir Mac'in sistem
  kütüphanesi üzerinden bağladığı `util`, `pthread` ve `dl` kütüphanelerini adlandırmaz; bu yüzden
  bunlardan birini adlandıran bir crate orada 501 ile yanıtlanır; `rt` ise bir Mac'te hiç yoktur.
  Bu, Linux'ta yorumlanan macOS standart kütüphanesiyle görüldü, bir Mac'te değil.
- **Yeniden kullanılan bir kütüphanenin uyarıları.** Daha önce derlenip yeniden kullanılan bir
  kütüphane uyarılarını her hazırlıkta getirir: yanıtın ve `describe` çıktısının `diagnostics`
  alanında ve sunucunun günlüğünde, `cargo run`'ın her seferinde gösterdiği gibi. Şimdiye kadar
  yalnızca derlemeyle geliyorlardı. 0.1.16'nın tanılamalar için sınırları, 1,000 girdi ve 128 KiB
  JSON, sayfa ve kütüphaneleri için birlikte geçerlidir; 128 KiB şimdiye kadar her derleme için ayrı
  ayrı geçerliydi.

501 ile yanıt verenler, henüz desteklenmiyor: üyeleri olan bir workspace, mutlak bir yolla
adlandırılan bir kütüphane, sunulan klasörün içindeki bir bağlantı üzerinden ulaşılan bir kütüphane
ve ne projenin ne de başka bir yerel kütüphanenin normal bağımlılık olarak kullandığı bir kütüphane.

### Cargo'nun bir pakete verdiği ortam

Cargo bir paketi derlerken `CARGO_PKG_NAME`, `CARGO_PKG_VERSION`, `CARGO_MANIFEST_DIR` ve
`CARGO_CRATE_NAME` gibi değişkenler (sabitlenmiş cargo'nun kaynağında `fill_env`) ve
yapılandırmasının `[env]` değişkenlerini ayarlar. Şimdiye
kadar bir projenin bir sayfası ya da yerel bir kütüphane bunlardan birini `option_env!` ile
sorduğunda `None`, `env!` ile bir tanılama alıyordu; `cargo run` ise değeri verir. `cargo test`
altında sunucu bunları cargo'dan miras alıyordu, bu yüzden testler bunu görmedi. Artık analiz,
makroların genişletilmesinden sonra sayfanın ya da kütüphanenin hangi değişkenleri sorduğuna bakar
ve bu listedeki bir değişken ya da `cargo config get env` komutunun geçerli yapılandırma için
verdiği bir ad, onu adlandıran bir 501 ile yanıtlanır. Liste, `cargo check -vv` komutunun bir
kütüphane birimi için gösterdiği her değişkeni içerir; aralarında dinamik kütüphanelerin arama yolu
(Linux'ta `LD_LIBRARY_PATH`, cargo'daki `dylib_path_envvar` adı) ve cargo'nun jobserver'ının
ayarladığı `CARGO_MAKEFLAGS` vardır; bir test değişkenleri `cargo check -vv` çıktısından okur ve 501
ile yanıtlanmayan her birinde başarısız olur. Şimdiye kadar bu ikisi sunucunun değeriyle yanıt
veriyordu. `Cargo.toml` olmayan bir sayfa,
yalnızca `rustc` ile olduğu gibi `None` alır. Programlar için arayüz açıkken `[env]` adları sorulmaz
ve böyle bir değişken yalnızca `rustc` ile olduğu gibi yoktur: bir 501, bir programa geliştiricinin
yapılandırmasının hangi adları ayarladığını söylerdi. Testlerin sunucuları cargo'dan miras kalan
hiçbir değişken olmadan başlar. Bu, sayfalar için 0.1.15'ten beri geçerlidir.

### MCP Registry kaydının argümanları

Sahibi 2026-12-05 tarihinde Rusterpret'in resmi MCP Registry'ye, kendi belirlediği argümanlarla
kaydedilmesini istedi. `server.json` artık programa üç argüman veriyor: sabit sözcük `mcp`,
varsayılanı `.` olan konumsal argüman olarak klasör, yani istemcinin sunucuyu başlattığı klasör, ve
değeri `0` olan adlandırılmış argüman `--port` olarak port. 0.1.16'ya kadar port iki konumsal
argümandı.

- **Bir seçenek ile değeri tek bir argüman olabilir.** Registry'nin şeması adlandırılmış bir
  argümanı `--flag={value}` olarak tanımlar, VS Code gibi bir istemci adı ve değeri iki argüman
  olarak geçirir ve Registry'nin belgeleri `--port 8080` yazar. Bu yüzden Rusterpret ikisini de
  kabul eder: `--` ile başlayan ve bir `=` içeren her argüman ilk `=` işaretinde ad ve değer olarak
  bölünür; `serve`, `mcp` ve `playground` için aynı şekilde. Şimdiye kadar `--port=0` kullanım
  yardımı ve 2 çıkış koduyla bitiyordu. Değer almayan bir seçenek değer almaz: `--api=true` yine
  kullanım yardımıyla biter.
- **Test programı kaydın söylediği gibi başlatır.** `registry_entry_and_plugin_stay_in_step` üç
  argümanın biçimini ve kaydın hiçbir `runtimeHint` adlandırmadığını denetler ve gerçek programı
  kayıttan kurulan komut satırıyla iki kez başlatır: mutlak bir klasör ile iki argüman olarak
  `--port` ve `0` ile, ve sitenin klasöründe varsayılan `.` ile tek argüman olarak `--port=0` ile.
  Her seferinde `about` aracına klasörü ve adresi sorar, bir sayfa yazar ve onu alır.
  `an_option_and_its_value_may_be_one_argument` bölmeyi `--analysis-limit=30` için, bir `=` içeren
  bir değer için (`--host=first=second`), adında bir `=` bulunan ve tek argüman kalan bir klasör
  için ve `playground --sessions=1` için gösterir.
- **Bekçinin her parçası bir kez çıkarıldı:** kaydın üstündeki sürüm ve paketteki sürüm
  değiştirildi, bir README'de `mcp-name:` satırı değiştirildi, kayıtta `--port` yeniden
  adlandırıldı, klasörün varsayılanı kaldırıldı, bir `runtimeHint` eklendi ve bölme ayrıştırıcıdan
  çıkarıldı, son `=` işaretinde yapıldı ya da her argüman için yapıldı. Her seferinde bir test
  başarısız oldu (`research/2026-12-05-0.1.17/registry/mutations.txt`).
- **Denetlendi, gönderilmedi.** `server.json`, adını verdiği şemaya, 2025-12-11, karşı `jsonschema`
  4.25.1 ile hatasızdır ve Registry'nin `mcp-publisher validate` 1.8.21 aracı geçerli olduğunu
  yanıtladı (`research/2026-12-05-0.1.17/registry/validate.txt`). 0.1.17 için yayından önce hiçbir
  şey gönderilmedi: bir kayıt yayımlanmış bir sürümü tanımlar. Sahibi 0.1.16 sürümünü, o sürümün
  argümanlarıyla, 2026-12-06 tarihinde kendisi kaydetti.
- **Her sürüm için bir kural.** `server.json` içindeki `version` her sürümle birlikte ilerler ve
  `cargo publish` komutundan sonra `mcp-publisher publish` ile Registry'nin yeni sürümü
  gösterdiğinin denetimi gelir. `CONTRIBUTING.md` içindeki yayın yordamında artık bu adım var.

### 0.1.17'de henüz desteklenmeyenler

0.1.16 için listelenen her şey, bu sürümün düzelttikleri dışında geçerliliğini korur. Cargo'nun bir
pakete native olarak verdiği üç şey henüz bir sayfaya ya da yerel bir kütüphaneye ulaşmaz ve sonraki
sürüm üçünü de cargo'nun derleyiciyi kendi çağırışlarından alır:

- **`Cargo.toml` içindeki `[lints]`.** Düzeyler uygulanmaz: `dead_code = "deny"` native olarak bir
  hata, burada bir yanıt verir.
- **Bir yapılandırmanın ve ortamın rustflags değerleri** sessizce dışarıda bırakılır. `[build]`
  rustflags içindeki bir `--cfg fast` native olarak her birim için, burada hiçbiri için geçerlidir;
  bu yüzden `cfg!(fast)` yanlıştır, 0.1.15'te olduğu gibi.
- **Cargo'nun bir paket için ayarladığı ortam,** artık yukarıdaki gibi 501 ile yanıtlanır.

Yerel bir kütüphane derleyicinin kararsız bir özelliğini `#![feature]` ile açamaz: derleyici,
crates.io'dan bir crate'te olduğu gibi `E0725` ile yanıt verir, çünkü ikisi de `-Zallow-features=`
ile derlenir. Bir sayfa, sabitlenmiş nightly ile native olarak olduğu gibi açabilir.

`libc` crate'inin bir build script'i vardır ve reddedilir; ona bağlı her crate de onunla birlikte
reddedilir ve bunlar çoktur. 0.1.18 bunu değiştirmez, çünkü orada build script'ler kapalı kalır;
onları beyan edilmiş native kod olarak çalıştırmak 0.4.x serisine aittir.

### Güvenlik

0.1.15'in retleri yerel kütüphaneler için de geçerlidir: bir build script'i, bir prosedürel makro,
yerel bir kütüphanenin `Cargo.toml` dosyasındakiler dahil `cargo-features` ile istenen kararsız bir
cargo özelliği, derleyicinin `#![feature]` ile açılan kararsız bir özelliği ve crates.io ile sunulan
klasörün altındaki göreli bir yol dışındaki her kaynak. 0.1.15, cargo'nun her `cargo-features`
ifadesini reddettiğini söylüyordu; yalnızca kararsız olanları reddeder ve kararlı hâle getirdiği
birini, örneğin `edition2024`'ü, native olarak olduğu gibi kabul eder. Bir kütüphanenin yolu
bağlantıları üzerinden çözülür ve sunulan klasörün içinde olmalıdır; sunulan klasörün içindeki bir
bağlantının götürdüğü bir kütüphane, cargo çalışmadan önce reddedilir. Programlar için arayüz açıkken nokta ile
başlayan bir adın altındaki bir kütüphane reddedilir, derleyici bir kütüphanenin dosyalarını yalnızca
arayüzün eriştiği yerde okur ve bir ret, yerel bir kütüphanenin hiçbir paketini adlandırmaz.
`[patch]` ya da `[replace]` ile bir klasörden alınan bir paket, sunulan klasörün içinde olsa bile
önceden olduğu gibi reddedilir: yerel bir kütüphane yalnızca projenin bir manifestinin `path` ile
adlandırdığı bir pakettir.

### Testler

54 yeni test:

- `=` ile tek argüman olarak bir seçenek ve değeri, yukarıdaki gibi;
- sahibin kabulü: `Counter::next` fonksiyonunun yalnızca gövdesi, aynı ad ve imza altında üç kez
  değişir ve her yanıt `cargo run` ile aynıdır; sayfaya dokunulmaz ve cargo bir kez çalışır;
- aynısı HTTP API, HTTP üzerinden MCP ve standart girdi üzerinden MCP ile, kütüphanenin `write` ile
  yazılması ve `run` ile;
- içeriği değişen ve zamanı 2000 yılına geri giden bir kütüphane dosyası;
- sunucu ve `cargo run` üzerinden iki kütüphane: `loud` ve `quiet` feature'ları ve crates.io'dan
  `strsim` ile edition 2021, edition 2024, feature açık ve kapalı, bir taşma, bir panic ve iki
  edition'ın farklı zamanlarda bıraktığı bir `if let` geçici değeri (`213` ve `123`), her biri on
  girdiyle;
- her kütüphanenin argümanları ve sayfanın ayarları `cargo check -v` karşısında, yukarıdaki gibi;
- başka bir yerel kütüphanenin bir feature ve `strsim` ile kullandığı, tek başına üç kez değiştirilen
  bir kütüphane, `cargo run` karşısında, ve iç kütüphaneyi bildirmeden adlandıran, native olarak
  olduğu gibi `E0433` ile başarısız olan bir sayfa;
- ilk istekte eksik olan ve sonradan yazılan bir kütüphane modülü;
- tanılaması içteki kütüphanede eksik olan bir fonksiyonu adlandıran dıştaki bir kütüphane ve
  ardından yalnızca içtekinin düzeltilmesi, `cargo run` karşısında;
- bir yapılandırma sorduğu bir `[env]` adını ayarlamadan önce derlenmiş bir kütüphane; yeniden
  derlenir ve 501 ile yanıt verir;
- üyeleri olan bir workspace ve paketi olmayan bir workspace, arayüzle ve arayüz olmadan;
- prosedürel makro olan, denetimi `cargo check` komutunun onu çalıştırdığını gösteren yerel bir
  kütüphane ve manifesti `cargo-features` isteyen bir kütüphane;
- arayüz açıkken nokta ile başlayan bir adın altındaki bir kütüphane ve sunulan klasörün dışına
  çıkan bir bağlantının arkasındaki bir kütüphane;
- nokta ile başlayan bir dosyayı içeri alan bir kütüphane: arayüz olmadan `cargo run` gibi yanıt
  verir, arayüzle derleyiciye dosya gösterilmez ve yanıt ondan hiçbir şey içermez;
- mutlak bir yolla adlandırılan bir kütüphane;
- `-Zallow-features=` ayarının reddettiği `#![feature(rustc_attrs)]` özelliğini açan bir kütüphane;
- `#![deny(unused_crate_dependencies)]` altındaki bir sayfa ve aynı lint'in `#![forbid(...)]`
  altındaki bir kütüphane, her biri kullanmadığı bir bağımlılıkla, `cargo run` karşısında, yanıtta
  tanılama ve günlükte uyarı olmadan;
- tutulan bir kapı onu bekletirken sunucunun bir analizin sınırında durdurduğu bir analiz sürecinin
  kütüphane klasörü;
- bir modülü ekleyen, çıkaran ve başka bir gövdeyle yeniden ekleyen bir kütüphane, bağımsız
  incelemenin durumu, ardından aynısı `#[path]` ile, `include_str!` ile, önce eksik olan bir modül
  dosyasıyla ve dıştaki bir kütüphanenin altındaki içteki bir kütüphanede, her adım `cargo run`
  karşısında;
- bir kütüphanenin üç modülünde rastgele değişiklikler (bir gövde, eklenen ya da çıkarılan bir
  modül, kaldırılan ya da yazılan bir dosya, yeniden önceki bir durum), `quick` içinde sabit bir
  tohumla ve `full` içinde yeni bir tohumla, her adım `cargo run` karşısında;
- bir kütüphanenin altı değişikliği; ardından analiz süreci ikinci hazırlıktan sonraki kadar
  kütüphane fonksiyonu saklar;
- `a.rs` ve `a/mod.rs` ile `mod a;`, ardından `a/mod.rs` kaldırılmış hâlde, bir kütüphanede ve bir
  sayfanın yanında;
- bir kütüphanede ve sayfanın paketinde sonradan yazılan, işaret dosyası oluşmayan bir `build.rs`
  ve `cargo check` komutunun onu çalıştırdığını gösteren denetim;
- sunulan klasörün içindeki bir bağlantı üzerinden ulaşılan bir kütüphane, arayüzle ve arayüz
  olmadan;
- cargo'nun kabul ettiği `cargo-features = ["edition2024"]`;
- bir sayfada ve bir kütüphanede cargo değişkenleri için `env!` ve `option_env!`, arayüzle ve arayüz
  olmadan, ve bunların hiçbirini görmeyen `Cargo.toml` içermeyen bir sayfa;
- bu sürümün bilinen sınırları: `dead_code = "deny"` ile `[lints]` ve `[build]` rustflags içindeki
  `--cfg fast`, her biri native olarak etkili, burada değil;
- profilde `overflow-checks = false` altında bir sayfa ve `debug-assertions = false` altında bir
  sayfa ile cargo'nun bir ayarı düzeyin varsayılanına bıraktığı ve sayfanın onu açıkça aldığı
  `opt-level` içeren bir profil altında iki sayfa, `cargo run` karşısında; yukarıdaki testin iki
  kütüphanesi taşma denetimleri olmadan `opt-level = 2` altında bir kez daha çalışır;
- yalnızca bir sayfası olan bir projenin ve yerel bir kütüphanesi olan bir projenin profilinde
  `panic = "abort"`;
- bir sayfanın ve bir kütüphanenin sorduğu, cargo klasörünün yapılandırmasının `[env]` içindeki bir
  ad: arayüz olmadan 501, arayüzle yok;
- paketi kütüphanesini `cdylib` olarak adlandıran, o birimin feature'larıyla çalışan bir sayfa ve
  aynı paketin prosedürel makro olarak reddedilmesi;
- arayüz açıkken, bir sayfada ve bir kütüphanede `[env]` ile ayarlanan bir ad ve hiçbir şeyin
  ayarlamadığı bir ad için `env!` ve `option_env!`: durum, gövde ve tanılamalar ad dışında bayt bayt
  aynıdır;
- kapıda birlikte tutulan iki analiz sürecindeki iki sayfa ve kütüphanelerinin iki değişikliği;
  her birinin ardından ikisi de yeniden yanıt verir;
- bir kütüphanenin genel bir fonksiyonu, genel bir metodu, bir const'u, iki static'i ve `Drop`
  içeren bir tipi, her biri tek başına değiştirilip sonra geri alınarak, `cargo run` karşısında;
- sayfanın paketinin, `..` içeren bir yolun klasörünün dışına koyduğu bir kütüphane hedefi; 501 ile
  yanıt verir ve dışarıya hiçbir şey yazmaz;
- yerel bir kütüphanede ve dizin kaynağının bir test crate'inde sayan bir global ayırıcı,
  `cargo run`'a karşı, ve programda iki global ayırıcı, sayfanın ve bir kütüphanenin, bir
  kütüphanenin ve crates.io'dan bir crate'in, ve bir sayfada bir `#[alloc_error_handler]`; her biri
  native olarak olduğu gibi derleyicinin hatasını verir;
- `cargo check -vv` komutunun bir kütüphane birimi için gösterdiği her değişken ve
  `CARGO_MAKEFLAGS`; her birini bir sayfa sorar ve 501 ile yanıtlanır;
- bir kütüphanenin, biri hatalı beş derlemesi; ardından klasöründe bir kütüphane ve bir bağımlılık
  dosyası bulunur;
- bir kütüphanede ve bir sayfanın yanında `part/mod.rs` yanındaki bir `part.rs` klasörü, yeni
  başlatılmış bir derleyiciye karşı, ve klasörün yeniden kaldırılması;
- uyarılı bir kütüphane ve yalnızca sayfanın üç değişikliği, her biri `cargo run`'a karşı, her
  seferinde `run` ve `describe` içinde aynı girdi ve günlükte uyarı; aynısı uyarısız bir dış
  kütüphanenin altındaki uyarılı bir iç kütüphaneyle;
- bir kütüphanenin 400 ve sayfanın 400 uyarısı; 128 KiB alanını paylaşırlar;
- sayfanın `.init_array` bölümünde, yerel bir kütüphanenin `.preinit_array` bölümünde, dizin
  kaynağının bir test crate'inin `.init_array.00200` bölümünde ve sayfanın `.fini_array` bölümünde
  birer fonksiyon; her biri native olarak çalışır ve burada reddedilir; ayrıca `.data.mine` ve
  `.ctors` içinde birer static, bunlar `cargo run` gibi yanıt verir;
- bir fonksiyonu `.init_array` içine koyan bir `global_asm!`, aynısını `naked_asm!` ile yapan çıplak
  bir fonksiyon ve kimsenin çağırmadığı bir fonksiyondaki bir `asm!`, her biri sayfada ve yerel bir
  kütüphanede, ilk ikisi dizin kaynağının test crate'lerinde de, sayfada boş bölümlü bir
  `global_asm!`, ve sayfada, yerel bir kütüphanede ve bir test crate'inde `#[no_mangle]` altında
  `getpid`, her biri `cargo run`'a karşı, ve bir sayfada `#[no_mangle]` ve `#[export_name]` altında
  `_init`, bunlar native olarak bağlanmaz; hepsi 501 ile yanıtlanır;
- sayfada ve yerel bir kütüphanede `#[link(name = "z")]`, 501 ile yanıtlanır, ve Linux'ta `libc`'nin
  altı kütüphanesini adlandıran ve `cargo run` gibi yanıt veren, dizin kaynağının bir test crate'i;
- bir sayfada `+whole-archive` ile ve onsuz `static` türünde `c` ve `+verbatim` ile `c`, ve yerel
  bir kütüphanede `static` türünde `m`, her biri reddedilir, ve `cargo run` gibi yanıt veren `dylib`
  olarak ve türsüz `c`;
- bir sayfada `#[rustc_std_internal_symbol]` altında tek başına `__rust_dealloc`; native olarak çift
  semboldür ve burada reddedilir;
- yerel bir kütüphanede ortaya çıkan, sayfanın bir değişikliği boyunca kalan ve yeniden kaybolan
  sabit bir sembol adı, ve crates.io'dan bir crate'te, sayfanın üç değişikliği boyunca, o crate'in
  saklanan denetiminin her seferinde yeniden bulduğu bir sabit sembol adı;
- standart kütüphanenin `__rust_alloc` fonksiyonunu `#[rustc_std_internal_symbol]` altında kendisi
  yazan bir sayfa; native olarak bağlanmaz ve 501 ile yanıtlanır;
- arayüz açıkken, crates.io'dan bir crate'in bir dosyasını yoluyla dahil eden bir kütüphane;
  ardından yapılandırma bu crate'i dizin kaynağının bir kopyasından alır: ilk klasör artık
  kaynakları gösterilebilecek bir klasör değildir, kütüphanenin argümanları ise aynı kalır; bu
  yüzden kütüphane yalnızca bu karşılaştırma yüzünden yeniden derlenir ve dosya ona gösterilmez;
- adı her derlemede aynı kalan bir iç kütüphanenin üstündeki bir dış kütüphane, testlerin bir
  anahtarıyla, iç kütüphanenin üç değişikliğiyle, `cargo run`'a karşı;
- delta incelemesinin on üç sayfası (diziler ve dilimler, fonksiyon işaretçileri ve ham işaretçiler,
  `dyn`, closure'lar, sabitler, static'ler, thread'e yerel bir değer, `#[track_caller]`, `Drop`,
  `Clone`, crates.io'dan bir crate, bir enum), tipleri boyutunu ve yerleşimini değiştiren bir
  kütüphanenin durumları üzerinde, her sayfa `cargo run`'a karşı, bir kez her derlemede yeni bir
  adla ve bir kez sabit bir adla: `quick` içinde altı durum, `full` içinde on birinin hepsi.

Değişen: sunulan klasörün içindeki bir yol bağımlılığının iki testi artık kütüphanelerinin build
script'inin reddine çarpar ve onu adlandırır; bir klasörden `[patch]` testi yeni mesajı bekler.
Korumaları olmadan kullanılmayan bağımlılığın testi başarısız olur (yanıt 500), durdurulan analiz
sürecinin testi başarısız olur (klasör kalır) ve A ile B bulgularının testleri, kütüphaneyi reddeden
0.1.16'da başarısız olur. `cargo check -v` ile karşılaştırma, kullanılmayan bağımlılıklar için
cargo'nun iki ayarını buldu. Bağımsız incelemeden sonraki düzeltmelerin her biri ayrı bir derlemede
çıkarıldı ve her birinin testi başarısız oldu: on koruma
`research/2026-12-05-local-library/results/mutations-delta.txt` içinde, yeni adın iki koruması da
yanındaki `mutations-f1.txt` içinde. Orada eski adlandırma tek başına hiçbir yanıtı değiştirmez,
çünkü bir kütüphaneden hiçbir şey saklanmaz; iki koruma da olmadan beş testin hepsi başarısız olur,
bunların dördü yanıt testidir ve yalnızca ikincisi eksik olduğunda saklanan fonksiyonların sayımı
başarısız olur. Delta incelemesinin düzeltmeleri de aynı şekilde, her biri kendi derlemesinde
dışarıda bırakıldı: `research/2026-12-05-local-library/results/mutations-delta2.txt`.

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile 2026-12-05'te 21:27'den 22:11'e, `14eee82` commit'i
üzerinde, 0.12 ila 1.96 yükte, makinenin o gün 05:31'deki yeniden başlatılmasından sonra ölçüldü;
sakin bir makine için her bekleme eşiğine ulaştı. Benchmark, ilk başlatmalar ve `pause` ile `pages`
fazları, crates.io'dan kurulduğu haliyle `rusterpret` 0.1.16'ya karşı sırayla çalıştı, `interface`
ve `crates` fazları da sonradan ona karşı sırayla çalıştı. Ölçümden sonra `1ab95cf` commit'i komut
satırının nasıl okunduğunu değiştirdi, programın başlangıcında bir kez; bunun için hiçbir faz
tekrarlanmadı. Sayılar yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) içinde, ham çıktı
`research/2026-12-05-0.1.17/measurement/` içindedir.

- **Sayfalar 0.1.16'daki gibi yanıt verir.** Benchmark'ın ikisi dışında her satırı 0.1.16'nın
  aralığıyla örtüştü: tanılama mesajlı yanıt hemen altında kaldı, 10.36 ila 10.56 ms'ye karşı 10.29
  ila 10.35 ms, test sürecinin native karşılaştırması ise hemen üstünde. On bir test programının
  beşi hazırlanmış sayfa olarak 0.1.16'nın aralığının altında yanıt verdi, diğer altısı onunla
  örtüştü.
- **Küçük bir sayfanın değişikliğinden sonraki ilk istek 0.1 ila 0.2 ms daha uzun sürer,** arayüzün
  dört yolu üzerinden 6.650 ila 7.231 ms'ye karşı 6.805 ila 7.335 ms, iki program sırayla
  çalıştırılarak: her hazırlık artık sayfayı, yorumlayıcının native programın yaptığı gibi
  çalıştırmayacağı şeyler için denetler. 196 satırlık bir sayfa her yoldan 0.1.16'nın aralığıyla
  örtüştü.
- **`strsim` içeren bir proje üzerinde bir başlatma ve onun `Cargo.toml` dosyasının bir değişikliği
  yaklaşık 10 ms daha uzun sürer,** yüzde 3 ila 4: sonraki bir başlatma için 267.21 ila 272.82 ms'ye
  karşı 273.82 ila 285.10 ms, `Cargo.toml` değişikliği için 263.63 ila 264.40 ms'ye karşı 273.18 ila
  276.23 ms, 2026-12-06'da 04:21'de üç programla sırayla. Arayüzü olmayan bir sunucu artık cargo'ya
  yapılandırmasının `env` tablosunu sorar; bu, bağımlılıkların her hazırlığında cargo'nun bir süreci
  daha demektir. Aynı kodun bu çağrı olmayan bir derlemesi 263.32 ila 271.56 ms ve 262.06 ila 265.42
  ms sürdü (`measurement/crates-three-04-21/`). Çağrı 0.1.17'de kalır, çünkü o olmadan `[env]`
  içindeki bir adı soran sayfa `cargo run` ile olandan başka bir değer alırdı; sayfanın bir
  değişikliği onu ödemez.
- **Linux'ta sıfırdan bir kurulum** tek seferlik kurulum olarak 45.8 ila 48.2 saniye sürdü, 0.1.16
  için 46.0 ila 48.4 saniyeye karşı; bunun 19.4 ila 21.0 s'si toolchain'in indirilmesidir; ilk
  başlatma 14.4 ila 14.6 s sürdü. Bu, o fazın üçüncü geçişidir, 2026-12-06'da 04:12'den 04:16'ya:
  birincisi yavaş bir indirmeyle karşılaştı ve sonuç klasörü checkout'un içindeydi, orada toolchain
  24.7 MB daha büyük çıktı; ikincisi başka bir projenin derlemesinin yanında, 7.46'ya varan yükte
  çalıştı. `measure.py` artık sonuç klasörü checkout'un içindeyse durur.
- **Program 201,040 bayt daha büyük,** kurulduğu haliyle 0.1.16'nın 1,945,224 baytına karşı
  2,146,264 bayt, yüzde 10.3; ölçülen derleme, kodun son değişikliğinden önce, 2,141,872 bayttı.

0.1.16'nın sunmadığı yerel kütüphane ayrıca ölçüldü. Linux makinesinde (AMD Ryzen 9 3950X, 16
çekirdek, 32 thread, 60 GiB bellek) 2026-12-05 tarihinde 21:14 ile 21:16 arasında, 0.7 ile 1.2 arası
yükte, release derlemeleri, her türden 40 istek, art arda, her değişiklik isteğinden hemen önce
yazıldı, `research/2026-12-05-local-library/probe.py` ile. 0.1.17'nin ölçülen kodu, aynı sürümün
assembly, sabit sembol adları, native kütüphaneler ve standart kütüphanenin işaretleri reddedilmeden
önceki hâli olan `e8ab26d` ile yan yana konur (`results/*-0.1.17.txt` ve `results/*-e8ab26d.txt`):

| Değişiklikten yanıta | 0.1.17 medyan | p95 | `e8ab26d` medyan | p95 |
| --- | ---: | ---: | ---: | ---: |
| `project/`, değişmemiş istek | 0.5 ms | 0.7 ms | 0.4 ms | 0.6 ms |
| `project/`, kütüphanenin bir fonksiyonunun değişmesi | 16.3 ms | 18.3 ms | 16.4 ms | 20.2 ms |
| `project/`, sayfanın değişmesi | 10.0 ms | 10.3 ms | 9.8 ms | 10.3 ms |
| `project/`, `Cargo.toml` değişikliği, cargo ile | 202.0 ms | 210.6 ms | 202.2 ms | 208.0 ms |
| 400 fonksiyonlu bir kütüphane, sayfa 200'ünü çağırır: bir fonksiyonun değişmesi | 100.6 ms | 112.5 ms | 100.1 ms | 111.1 ms |
| aynısı, sayfanın değişmesi | 18.5 ms | 19.2 ms | 18.5 ms | 19.6 ms |
| `pxfm` 0.1.30 (3,715 KiB Rust) içeren bir sayfa, sayfanın değişmesi | 9.0 ms | 12.7 ms | 8.9 ms | 9.9 ms |
| `linux-raw-sys` 0.12.1 (16,495 KiB) içeren bir sayfa, sayfanın değişmesi | 8.4 ms | 9.3 ms | 9.1 ms | 9.9 ms |

- **F1 öncesindeki ölçümden bu yana ne değişti.** `9c837b1` üzerinde ölçüldüğünde kütüphanenin bir
  değişikliği 12.5 ms, sayfanın bir değişikliği 5.2 ms sürüyordu. Şimdi yaklaşık 16 ve 10 ms
  sürüyorlar, çünkü F1'in düzeltmesinden beri yerel bir kütüphaneden hiçbir şey saklanmaz: her
  hazırlık, yalnızca sayfa değiştiğinde de, sayfanın kütüphaneden kullandığını yeniden çevirir.
  Sayfanın 200'ünü çağırdığı 400 fonksiyonlu bir kütüphanede bu, kütüphanenin bir değişikliği için
  yaklaşık 100 ms, sayfanın bir değişikliği için 18.5 ms eder. `e8ab26d` bu sayıları zaten verir;
  yani sonradan eklenen denetimler ölçülebilir bir maliyet getirmez.
- **Her crate'in denetimi crate başına saklanır.** Denetimlerin ilk sürümü, her hazırlıkta araç
  zinciri dışındaki her crate'in her fonksiyonunun MIR'ını soruyordu: `pxfm` içeren bir sayfanın
  değişikliği 9.0 ms yerine 39.6 ms, `linux-raw-sys` ile 8.9 ms yerine 18.0 ms sürdü
  (`results/check-without-cache.txt`). O zamandan beri analiz süreci her crate'in sonucunu crate
  hash'i altında saklar ve bir crate'i yalnızca hash değiştiğinde yeniden denetler; yerel bir
  kütüphanenin hash'i her derlemede değişir; sayfa her seferinde denetlenir. `pxfm` ve
  `linux-raw-sys`, yerel cargo önbelleğindeki build script'i ve bağımlılığı olmayan en büyük
  crate'lerdir.
- **Bir başlatmadan sonraki ilk istek bu denetimi bir kez öder.** `pxfm` ile, denetimlerden önceki
  276.9 ve 277.4 ms'ye karşı 315.8 ve 317.3 ms sürdü, iki turda 15 başlatmanın medyanı;
  `linux-raw-sys` ile 260.6 ve 260.0 ms'ye karşı 265.7 ve 265.9 ms (`results/start-*.txt`).
- **Bellek**, 400 fonksiyonlu kütüphanenin bir fonksiyonunun 1,000 değişikliği boyunca, aynı
  derlemede (`results/memory.txt`): sunucu 33,780 KiB'tan 34,756 KiB'a, analiz süreci 105,348
  KiB'tan 100 değişiklikten sonra 133,768 KiB'a ve 1,000 değişiklikten sonra 135,212 KiB'a büyüdü.
  İlk 100 değişiklikte yaklaşık 28 MB büyür, sonrasında neredeyse hiç; bu artışın nedeni
  incelenmedi. Analiz sürecinin sakladığı kütüphane fonksiyonları 980'de kaldı ve hiçbir yanıt
  yanlış değildi. Aynı senaryo 100 değişiklik boyunca, art arda, delta incelemesinin
  denetimlerinden önceki durum olan `e8ab26d`'nin release derlemesiyle ve 0.1.17 ile çalıştırıldı
  (`results/memory-e8ab26d.txt`, `results/memory-0.1.17.txt`, yük 0.4 ile 1.1 arası): analiz süreci
  `e8ab26d` ile 104,264 KiB'tan 135,296 KiB'a, 0.1.17 ile 98,492 KiB'tan 134,236 KiB'a büyüdü. Artış
  denetimlerden ve onların önbelleğinden önce de vardı ve 0.1.17 onu değiştirmez.

### 0.1.17'nin doğrulanması

- `tests/acceptance.rs` içinde 224 test, hepsi Linux'ta, ve orada yok sayılıp `measure.py`
  tarafından çalıştırılan 2 test: benchmark ve dayanıklılık çalıştırması. 224 testin 54'ü yenidir.
- `uv run --no-project testctl.py full`, `RUSTERPRET_REFERENCE` ayarlı olarak ve kopyanın önbellek
  klasörü önceden boşaltılarak, `b5f6c3d` commit'inin yalıtılmış bir kopyasında geçti; böylece her
  test bir ilk başlatmayla karşılaştı. Çalıştırılanlar: programın, fuzz paketinin ve konuk paketinin
  biçim ve lint denetimi, 224 test, aynı testler macOS standart kütüphanesi Linux'ta yorumlanarak
  (222 geçti, 2 gerekçesiyle dışarıda bırakıldı), sayfanın Node'daki testi (40 denetim), MCP için
  resmî TypeScript istemcisiyle denetim (her taşıma üzerinden 33 denetim), yeni 1797364875 seed'i ve
  20,000 turla derin rastgele çalıştırma, bunda delta incelemesinin on üç sayfası on bir durumda
  çalıştı, dört hedefin her biri için üç dakika fuzzing (bu bütçede hiçbir şey bulunmadı) ve
  `cargo package`. Önceki bir çalıştırmadan devralınan: hiçbir şey. Atlanan: Miri ve Loom, çünkü
  betik `src/` içinde hiçbir `unsafe`, hiçbir atomik ve hiçbir `UnsafeCell` bulmadı. Eksik: hiçbir
  şey. Kurulu bir zamanlama yok ve çalıştırma bunu söylüyor. Sahibinin playground kaydını içeren
  `main` birleştirildikten sonra, 2026-12-15 tarihinde çalıştı; `30823ad` üzerindeki bir çalıştırma
  2026-12-06 tarihinde geçmişti. `b5f6c3d` commit'inden beri yalnızca changelog'lar ve `research/`
  içindeki rapor değişti.
- `full` profilinin `9e20259` üzerindeki ilk çalıştırması macOS standart kütüphanesi alanında
  başarısız oldu: yeni testlerin üçü yalnızca Linux için geçerliydi. İkisi artık orada macOS için
  bir karşılığını çalıştırır: reddedilen, `__DATA,__mod_init_func` ya da `__DATA,__mod_term_func`
  içindeki bir static ve macOS toolchain'inin adlandırmadığı `rt` kütüphanesi; üçüncüsü hedef için
  `cargo check -v` ile karşılaştırır ve orada gerekçesiyle dışarıda bırakılır. macOS bölümlerinin
  kuralı programdan çıkarıldığında bunların ilki başarısız olur. O çalıştırmanın diğer bütün
  alanları geçti.
- Bağımsız bir inceleme yerel kütüphanenin adaylarını birkaç turda, kendi durumlarıyla ve kodu
  değiştirmeden okudu, koordine eden iş parçacığı da ondan sonra her düzeltmeyi okudu; buldukları
  yukarıdaki bölümlerde, her biri testiyle birlikte adlandırılır. Delta incelemesinin on üç sayfası
  `tests/lab/` içinde test olarak tutulur.
- "Testler" bölümünün ve MCP Registry kaydı bölümünün adlandırdığı her koruma bir kez elle çıkarıldı
  ve her seferinde bir test başarısız oldu (`research/2026-12-05-local-library/results/` içindeki
  `mutations-*.txt` ve `research/2026-12-05-0.1.17/registry/`).
- Ölçüm yukarıda anlatıldığı gibi çalıştı; tüm çalıştırmaları
  `research/2026-12-05-0.1.17/measurement/` ve `research/2026-12-05-local-library/results/`
  içindedir.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu, 2026-12-06'da, kodu son kod olan
  `e222cae` commit'inin programıyla çalıştırıldı ve tablonun adlandırdığı sonucu verdi
  (`research/2026-12-05-0.1.17/readme/`). `describe`'ın artık taşıdığı `libraries` ve `page`
  alanları dışında, sayfaların, formların, arayüzün ve playground'un yanıtları 0.1.16'nınkilerle
  aynıdır.
- Koordine eden iş parçacığı, son kodun release derlemesini 2026-12-06'da MCP üzerinden elle
  başlattı; kaydın komut satırını iki yazımıyla ve `0` yerine kendi portlarıyla kullandı:
  `mcp <folder> --port <port>` ve sitenin klasöründe `mcp . --port=<port>`. Her seferinde sunucu
  0.1.17 adını verdi, `about` klasörü adlandırdı, `write` bir sayfa oluşturdu ve `GET /?x=21` 200
  ile `42` yanıtladı; `mcp . --api=true` kullanım yardımı ve 2 çıkış koduyla bitti.
- Çalıştırılmayanlar: Mac'teki her şey, bunların arasında 2026-12-05 sıralamasının en öne koyduğu,
  ilk dış crate'in orada kabulü; Linux'ta bir istemci; GitHub'dan kurulan eklenti.
- Sahibi 2026-12-15 tarihinde hiçbir sürümün artık onayını beklemediğini yazdı. 0.1.17, 2026-12-05
  tarihinden beri bunu bekliyordu ve o gün yayımlandı; MCP Registry kaydı yayının ardından gelir.

### 0.1.17'nin yayını

2026-12-15 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.17` etiketli `58c0f9d` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.17 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-05-0.1.17/publication/`):

- README'deki tek satırlık yükleyici, GitHub'dan alınarak `rusterpret` 0.1.17'yi crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Tüm çalıştırma 13.4 saniye, derleme 12.5 saniye sürdü. Kurulan komutun ilk başlatılması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 15.3 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra da `48`. Kurulan komut 2,146,520 bayttır, checkout'taki derlemeden 256 bayt fazla. Bu incelenmedi.
- Kurulan komutla yerel bir kütüphane: aşağıdaki yeni klondan `research/2026-12-05-local-library/project/` klasörünün bir kopyası. `rusterpret serve` adresini yazdırmadan önce bağımlılıkları 214 ms'de hazırladı ve `1` yanıtını verdi; `mylib/src/lib.rs` içinde `self.start + 1` ifadesi `self.start + 2` olduktan sonra, sayfaya dokunulmadan ve yeniden başlatmadan `2` yanıtını verdi. Aynı projenin `cargo run` komutu `2`, kütüphane eski hâlindeyken `1` yazdırdı.
- Kurulan komutla MCP Registry kaydının komut satırı: o projede `rusterpret mcp . --port=0`, standart girdisi üzerinden sorulduğunda 0.1.17 sürümünü adlandırdı, `about` da klasörü ve sistemin seçtiği portlu bir adresi adlandırdı. `/` için `run` 200 ile `1` yanıtını verdi; `mylib/src/lib.rs` dosyası `self.start + 2` ile `write` edildikten sonra `run` 200 ile `2` yanıtını verdi, `describe` bağımlılıkları `mylib` kütüphanesiyle `ready` olarak adlandırdı ve `about` adresine yapılan bir `GET` `2` yanıtını verdi. `--api=true` ile `rusterpret serve` kullanım yardımı ve 2 çıkış koduyla bitti.
- Kurulan komutun sunduğu, `.init_array` içinde bir static bulunan bir sayfa: 501 ve "a function the loader runs before main (`.init_array`), placed there by the static `START` of the page".
- Bir güncelleme: aynı satır, `rusterpret` 0.1.16 içeren bir dizin için çalıştırıldığında onu 15.1 saniyede 0.1.17 ile değiştirdi, derleme 14.1 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini, makine 18'e varan yükteyken, 23.0 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.16'nın klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Bu şekilde kurulan komut 2,146,520 bayttır, boş bir dizine kurulanla aynı.
- Rust olmayan bir makinede, boş bir ev dizini ve asgari bir ortamla taklit edilerek: aynı satır rustup 1.29.3'ü, ardından standart kütüphanenin kaynaklarıyla toolchain'i (1.5 GB) kurdu, rustup onu varsayılan yaptı, sonra `rusterpret` 0.1.17'yi kurdu. Toplam 58.4 saniye, derleme için 12.6 saniye. rustup'ın yükleyicisi ev dizininin kullanıcınınki olmadığını yine bildirdi ve devam etti. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 14.7 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 2,150,344 bayttır, boş bir dizine kurulandan 3,824 bayt fazla; bu da incelenmedi.
- Deponun yeni bir klonu, `v0.1.17` etiketli `58c0f9d` noktasında: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu, `cargo test` de ilk çalıştırmasında 224 geçen ve 2 yok sayılan testle 102.9 saniyede geçti. Bir kez çalıştı.
- crates.io'nun 0.1.17 için işlediği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez içerir, ardından `<` gelir.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.17'deki hatalar ve öğrettikleri

- **Bir önceki seferde okunandan oluşturulan bir işaret bir tahmindir.** İlk aday bir kütüphaneyi
  argümanlarına, ilk dosyasına ve bir önceki derlemede okuduğu dosyalara göre adlandırıyordu.
  Bağımsız inceleme bir modülü ekledi, çıkardı ve başka bir gövdeyle yeniden ekledi: üçüncü derleme
  modülü okumamıştı, bu yüzden dördüncüsü ikincinin adını aldı ve sayfa, `cargo run` komutunun `20`
  verdiği yerde `10` yanıtını verdi. Kural: bir içeriği temsil etmesi gereken bir ad hiçbir zaman
  neyin okunacağına dair bir tahminden türetilmez; her derlemede yenidir ve okunanlar yalnızca
  derlenip derlenmeyeceğine karar verir.
- **Kimlik sanılan bir ad.** Bir analiz sürecinin sakladığı çeviriler sembol adıyla bulunur ve bir
  yol paketinin sembol adı içeriğiyle değişmez. crates.io'dan bir kütüphane bunu gösteremezdi, çünkü
  başka bir sürüm adını değiştirir. Kural: bir önbelleğin adla bulduğu şeyin, içerdiğiyle birlikte
  değişen bir adı olmalıdır.
- **Biçime sayılan ama yalnızca biçim olmayan bir ayar.** `cargo check -v` ile ilk karşılaştırma,
  `--force-warn=unused_crate_dependencies` ayarını mesajların biçiminin bir parçası olarak dışarıda
  bıraktı. Bağımsız inceleme `#![deny(unused_crate_dependencies)]` ile bir test istedi ve test
  başarısız oldu: ayar bir crate'in derlenip derlenmeyeceğine karar verir ve 0.1.15'ten beri sayfalar
  için de bunu yapıyordu. Kural: cargo'nun derleyiciye verdiği şey, çıktının bir biçimi gibi
  göründüğü yerde de davranışı değiştirebilir; bu yüzden bir ayar, ancak bir test onu dışarıda
  bırakmanın gözlemlenebilir hiçbir şeyi değiştirmediğini gösterirse bir karşılaştırmanın dışında
  kalır.
- **"Bir klasörden" demek "`path` ile adlandırılmış" demek değildir.** İlk sürüm, `cargo metadata`
  içinde kaynağı olmayan her paketi, `[patch]` ile bir klasörden alınanı da yerel bir kütüphane
  saydı ve `[patch]` testi yamalanmış kodla yanıt verdi. Kural: karar veren, projenin bildirdiğidir,
  meta verilerde eksik olan değil.
- **Programa ait bir soru sayfaya soruldu.** Programın kendi ayırıcısı olup olmadığı yalnızca
  sayfanın fonksiyonlarına soruldu, bu yüzden bir kütüphanenin ayırıcısı sessizce atlandı. Kural:
  bütün programın bir özelliği, derleyicinin sorduğu gibi programın her crate'ine sorulur.
- **Bir adımın verdiğini, sonucu yeniden kullanıldığında da verir.** Yeniden kullanılan bir
  kütüphane dosyasını ve kaynaklarını geri veriyordu ama uyarılarını vermiyordu; bu yüzden bir
  programın kodu hakkında öğrendikleri, bir kütüphanenin yeniden derlenip derlenmediğine bağlıydı.
  Kural: yeniden kullanılan bir sonuç, ilk derlemenin getirdiği her şeyi, iletilerini de getirir.
- **`main`'den önce neyin çalıştığı hiç sorulmadı.** 0.1.0'dan beri bir sayfa giriş noktasından
  çalışır ve kimse native bir programın `main`'den önce ya da sonra neyi çalıştırdığını sormadı.
  `.init_array` içindeki bir static, bir sayfada da bir kütüphanede de sessizce yanlış bir yanıt
  verdi. Kural: native bir programın çağrılan fonksiyonların dışında yaptığı her şey, yeni türde bir
  kodun sorularına aittir, yükleyici de ayırıcı da.
- **Bir yol kapatıldı, soru yanıtlanmadı.** `.init_array` içindeki fonksiyon için `main`'den önce
  kod çalıştırmanın bilinen tek yolu, bir static, reddedildi; oraya başka neyin kod koyabileceği
  sorusu yanıtsız kaldı: delta incelemesi bir saat içinde `global_asm!`, çıplak fonksiyonlar ve
  sabit sembol adları buldu. Kural: bir tür sessiz farklılık bulunduğunda, ilki kapatılmadan önce
  ona giden bütün yollar kaynaktan sayılır.
- **Başarısız bir `cd` sonrasındaki deneme ortak klasörde çalışır.** Üç kez bir deneme kendi klasörü
  yerine thread'lerin paylaştığı klasörde çalıştı: inceleme thread'inin bir sayfası, `rustc -Zls`
  çöktüğünde yazdığı dosya ve orada projeyi derleyen bir `cargo run`. Her seferinde önündeki bir
  `cd` başarısız olmuştu ve kabuk her komutu ortak klasörde başlatır. Kural: bir deneme her yolu
  mutlak olarak verir ve cargo'ya `--manifest-path` geçer, önüne asla `cd` koymaz.
- **Sonuç klasörü checkout'un içindeydi.** `CONTRIBUTING.md`, `measure.py` sonuçlarının onun dışına
  gittiğini söyler; 0.1.17 geçişi onları doğrudan `research/` içine yazdı. Oradaki sıfırdan kurulum
  iki bileşen fazlasıyla çıktı, 24.7 MB, ve `install` ile `crates` fazları yeniden çalıştırıldı.
  Kural: `measure.py` sonuç klasörü checkout'un içindeyse durur ve ham çıktı sonradan `research/`
  içine kopyalanır.
- **Yeni bir test `full` profilinden önce macOS için hiç çalışmadı.** `quick` testleri yalnızca
  Linux için çalıştırır; bu yüzden bir ELF bölümünü, Linux kütüphanelerini ya da native bir kontrolü
  adlandıran üç test, macOS standart kütüphanesiyle ilk kez adayın üzerindeki `full` çalıştırmasında
  karşılaştı ve macOS bölümlerinin kuralının hiç testi yoktu. Kural: platforma ait bir şeyi, bir
  bölümü, native bir kütüphaneyi ya da native bir kontrolü adlandıran bir test, yazıldığında bir kez
  `RUSTERPRET_TARGET=aarch64-apple-darwin` ile çalıştırılır.
- **Bir koruma başka birinin kaybını gizledi.** Her derlemede yeni adla, bir analiz sürecinin
  sakladıklarında tip argümanları kuralı geri alındığında bütün testler yeşil kaldı; yalnızca sabit
  bir adla delta incelemesinin 143 karşılaştırmasından 17'si başarısız oldu. Kural: bir savunmanın
  her katmanı, onu tek başına çalıştıran bir test alır.

## 0.1.16 (2026-12-05)

0.1.16, bir ajanın Rusterpret'i arayüz üzerinden yönetmek için ihtiyaç duyduğu üç şeyi verir; bu,
sahibin 2026-12-04'te belirlediği ilk önceliktir. Derleyicinin uyarıları ve tanılama mesajları veri
olarak gelir, her biri dosyası, satırı, sütunu, düzeyi, kodu ve metniyle ve ait olduğu sayfanın
hazırlanmış sürümüyle. Bir sayfanın bir parametresinin hangi tiplere sahip olabileceği ilk sayfadan
önce söylenir: MCP sunucusunun talimatlarında, `new-page` prompt'unda ve `describe` ile `run`
açıklamalarında. Ve bir sayfanın oluşturduğu bir bağlantının hedefinde `..` bulunmaz, böylece hiçbir
taşıma onu sunulan klasörün dışına çıkarmaz; bu, 0.1.15 incelemesinin S3 durumunu kapatır. İlk
adayın bağımsız bir incelemesi dört şey daha buldu ve bunlar burada düzeltildi: bir sayfanın bir
bağlantıdan oluşturduğu sabit bir bağlantı `..` içerebiliyordu, parametre kuralı giriş noktasının
reddettiği 128 bit tamsayılar vaat ediyordu, derleyici uzun bir tip için çalışma klasörüne bir dosya
yazıyordu, 0.1.15'te de, ve verilerin sayı sınırı vardı ama boyut sınırı yoktu. 0.1.16, 0.1.15'in
üzerine Linux'ta (`x86_64-unknown-linux-gnu`, Ubuntu 26.04) geliştirildi ve test edildi.

### Veri olarak uyarılar ve tanılama mesajları

0.1.15'e kadar derleyicinin kabul ettiği bir sayfanın uyarıları sunucunun standart hatasına gidiyor
ve hiçbir yanıta ulaşmıyordu; derlenmeyen bir sayfanın tanılama mesajı ise tek bir metindi. Artık
`run`, `get` ve `evaluate`, `body` yanında bir `diagnostics` üyesi taşır, `describe` de onu taşır;
HTTP API, HTTP üzerinden MCP ve standart girdi üzerinden MCP aynı biçimde:

```json
{"version":1,"items":[{"level":"warning","code":"unused_variables","message":"unused variable: `unused`","file":"index.rs","line":2,"column":9,"end_line":2,"end_column":15,"notes":[{"level":"note","message":"`#[warn(unused_variables)]` (part of `#[warn(unused)]`) on by default"},{"level":"help","message":"if this is intentional, prefix it with an underscore"}]}],"truncated":false,"omitted":0}
```

- **Bir girdinin içerdikleri:** düzey (`error` ya da `warning`), kod (lint, örneğin
  `unused_variables`, ya da hatanın kodu, örneğin `E0308`), mesaj, ilk birincil aralığın yeri,
  satır ve sütun `rustc --error-format=json` gibi 1'den sayılarak, ve derleyicinin notları ile
  yardımı metin olarak. Hiçbir alan bir kaynak satırı içermez.
- **Hangi sürüm:** `version`, `X-Rusterpret-Version` ve `describe` içindeki `version` tarafından
  taşınan sayaçtır. Sayfayı hazırlanmış bulan ya da başka bir isteğin başlattığı bir hazırlamayı
  bekleyen bir istek, ikinci bir analiz olmadan aynı girdileri alır. `evaluate` hazırlanmış bir
  duruma sahip değildir, bu yüzden girdileri sürüm olmadan gelir.
- **Kaç tane:** JSON'da yazıldıkları biçimde, yanıtı yazan kodlayıcıyla sayılarak toplamda en fazla
  128 KiB ile en fazla 1,000; her mesaj ve her not JSON'da en fazla 4,096 bayt, bir karakterde kesilir
  ve sonunda atlanan bayt sayısı yer alır. Sonra `truncated`, ve `omitted` atlanan girdileri sayar.
  10,000 uyarılı bir sayfa ilk uyarılarla, 1 MB'tan az bir yanıtla yanıt verir; incelemenin yazdığı
  ve ilk adayda tek bir yanıtta 100 MB veren, her biri 100,000 karakterlik 1,000 uyarılı bir sayfa
  127,879 baytla yanıt verir. Harflerin yerine JSON'un daha uzun yazdığı `"`, `\`, bir kontrol
  karakteri ya da `é` ile HTTP API'nin bir yanıtı en fazla 259,050 bayt, sonucu iki kez yazan HTTP
  üzerinden MCP'nin bir yanıtı en fazla 772,073 bayt tuttu. Sınırlar girdilerin oluştuğu yerde, analiz
  sürecinde uygulanır. İlk düzeltme metnin baytlarını sayıyordu ve yeni inceleme kontrol
  karakterleriyle HTTP API üzerinden 1.8 MB, MCP üzerinden 3.8 MB'lık yanıtlar aldı.
- **Sunulan klasörün dışındaki yerler:** klasörün içindeki bir dosya oradaki yoluyla adlandırılır.
  Dışarıdaki bir dosya bir yer tutucuyla adlandırılır: standart kütüphanenin kaynakları için
  `<toolchain>`, 0.1.15'ten beri cargo mesajlarında olduğu gibi `<cache>`, `<copy>` ve
  `<cargo-home>`, diğer her biri için `<outside>`.
- **Metin kalır.** Derleyici metnini eskisi gibi yazar ve `body` içindeki, tarayıcıdaki ve
  sunucunun standart hatasındaki metin, 256 KiB'ı aşan bir metin ve uzun bir tip dışında (aşağıda),
  bayt bayt 0.1.15'in metnidir. Analiz süreci her tanılama
  mesajını önceki yayıcıya verir ve verileri yanında kaydeder, böylece derleyici bir kez çalışır.
- **Sıra**, derleyicinin girdileri bildirdiği sıradır. Farklı fonksiyonlar arasında, native olarak
  da olduğu gibi, bir hazırlamadan diğerine değişebilir: aynı iki dosya üzerinde `rustc`'nin altı
  çalıştırmasından biri iki fonksiyonun uyarılarını başka bir sırayla verdi.
- **Başka bir crate'in bir makrosu:** içindeki bir hata için girdiler, `rustc --error-format=json`
  gibi makronun içindeki yeri, metin ise çağrının yerini adlandırır.

### Bir tanılama mesajının metni

- **JSON'un saydığı biçimde en fazla 128 KiB.** Analiz süreci bir hazırlamanın tanılama mesajları
  metnini, JSON'un kaçış dizileri dahil yazdığı biçimde 128 KiB'a kadar tutar ve onu kaç baytın
  atlandığını söyleyen bir satırla bitirir. Bu, `body`, `report` ve
  sunucunun standart hatası için geçerlidir. 0.1.15'e kadar metnin sınırı yoktu: incelemenin sayfası
  100 MB yazıyordu. Girdileri de boyut sınırı olmadan veren ilk adayla inceleme, sunucu ve analiz
  süreçleri için 805 MB'a kadar bellek ölçtü; iki sınırla aynı sayfa bir debug derlemesinde en fazla
  141 MB kullandı.
- **Uzun bir tip için dosya yok.** Bir tip bir satır için fazla uzun olduğunda derleyici onu tam
  olarak, analiz sürecinin çalışma klasöründeki bir `rusterpret_source.long-type-<hash>.txt`
  dosyasına yazıyordu; sunucu orada başlatıldığında bu klasör, arayüz açıkken de, sunulan klasördür.
  Derleyici dosyayı bir notta adlandırıyordu. 0.1.15'te durum buydu. Analiz artık
  `-Zwrite-long-types-to-disk=no` ile çalışır, hiçbir dosya yazmaz ve tanılama mesajı tipi tam
  olarak verir. Derleyicinin kendi iç hatası hakkında yazdığı rapor, `rustc-ice-<time>-<process>.txt`:
  derleyicinin bir panic'inde onu yazan kancayı yalnızca Rusterpret'in çağırmadığı
  `rustc_driver::main` kurar; ama ertelenmiş hataların raporu yolunu Rusterpret'in çağırdığı
  `compiler_entrypoint` içinde, `RUSTC_ICE=0` ayarlı değilse çalışma klasöründen alır. Analiz süreci
  bununla başlar. Kaynakta okundu ve hiçbir iç hata tetiklenmedi.

Lint'ler, Rusterpret programı almadan önce derleyicinin `analysis` sorgusunun içinde çalışır; bu,
sabitlenmiş derleyicinin kaynağından, `5f4effd57` commit'inden okunmuştur. Bir lint'in adı,
derleyicinin tanılama mesajlarını tutan crate'ine özeldir; Rusterpret onu derleyicinin tanılama
mesajı için ürettiği kendi JSON biçiminden alır.

### İlk sayfadan önce parametrelerin tipleri

`run` ve `post` 64 bite kadar tamsayıları, `bool`, `&str` ve `Option<&str>` alır. 0.1.15'e kadar bir
ajan bunu
başka bir tiple yazdığı ilk sayfasının 501'inden öğreniyordu: 2026-12-04 kabulünde Claude Code
`Option<String>` yazdı ve yanıttan sonra düzeltti. Artık MCP sunucusunun talimatları, `new-page`
prompt'u ve `describe` ile `run` açıklamaları kuralı taşır; kural, 501 yanıtıyla aynı metinden
yapılır, böylece ikisi birbirinden farklı olamaz. Eklentinin skill'i kuralı tekrarlamaz, çünkü
yalnızca eklentili Claude Code'a ulaşır. İlk aday "integer types" diyordu ve inceleme `u128` ile
`i128`'in 501 ile yanıtlandığını buldu; kural artık "up to 64 bits" der ve bir test her sınırı
dener: 64 bite kadar tamsayı tipleri, `bool`, `&str`, `&'static str` ve `Option<&str>` çalışır;
`u128`, `i128`, `String`, `Option<String>`, `Option<u8>`, `char`, `f64` ve `&mut str` ise 501 ile
yanıtlanır. `&mut str` daha önce kabul ediliyordu ve hiçbir şey argümanın değiştirilmesinin native
olarak olduğu gibi çalıştığını göstermiyordu.

### Bir sayfanın oluşturduğu bir bağlantıda `..` bulunmaz

Bir sayfanın oluşturduğu bir bağlantı, oluşturulduğu anda sunulan klasörün içine götürmek zorundadır.
Hedefi `..` içeren bir bağlantı, sayfa bağlantıyı taşıdığı ya da bir sayfa veya arayüz onu içeren
klasörü taşıdığı anda dışarı götürüyordu ve dışarıda olanı yalnızca her erişimdeki duvar
reddediyordu. Artık bir sayfa, hedefi `..` içeren bir bağlantıyı, sistemin aynı okuduğu hiçbir
yazılışta oluşturamaz: `x/../y`, `./..`, sonda `..`, birden çok eğik çizgi. Native Rust'ın bağlantıyı
oluşturduğu yerde istek 501 ile sona erer. `..` içermeyen göreli bir hedef bağlantının klasöründen
aşağı iner ve mutlak bir hedef tek bir yeri adlandırır; böylece bir sayfanın bağlantısı hiçbir
taşımadan sonra sunulan klasörün dışına götürmez. Bir sayfanın bir bağlantıdan oluşturduğu sabit bir
bağlantı aynı denetimi alır, çünkü bağlantıyı hedefiyle birlikte kopyalar: inceleme, geliştiricinin
`a/up → ../c` bağlantısının sabit bir bağlantısını klasörün en üstünde oluşturdu ve orada hemen
dışarı götürdü. Rusterpret, var olan bir adı native Rust gibi hiçbir şey bağlamadan önce `EEXIST` ile
reddeder. Kaynak bir bağlantıysa, hiçbir şey oluşturmadan önce hedefini okuyup denetler; böylece
`..` içeren bir bağlantı hiç girdi bırakmaz. Sonra kaynağı aynı klasörde, nokta ile başlayan ve arayüz açıkken ne bir sayfanın ne de
arayüzün ulaştığı kendine ait bir adla bağlar, hedefi değişemeyen bu girdiyi denetler ve ancak ondan
sonra onu sayfanın istediği adla bağlar. İlk düzeltme girdiyi oluşturduktan sonra son adıyla
denetliyordu ve yeni inceleme onu tam o anda bir sayfaya yeniden adlandırttı: 1,000 denemeden biri
denetimi geçti. Bu incelemenin ikinci turu klasörün izinlerini bir döngüde değiştirdi; böylece
noktalı ad oluşturulabiliyor ama silinemiyordu ve geride kalmış 92 ile 108 arasında böyle ad buldu,
aralarında `..` içeren bağlantılar da vardı; artık böyle bir bağlantı oluşturulmaz ve silinemeyen
noktalı bir ad, sistemin hatasıyla birlikte sunucunun log'unda adlandırılır. Bir sayfanın taşıdığı, geliştiriciye ait bir bağlantı sonra dışarı götürebilir ve
duvar onun üzerinden her erişimi reddeder.

- **Bu da kapandı:** henüz var olmayan bir klasör üzerinden `..` içeren bir hedef. Bir sayfa, `x` var
  olmadan önce `x/../..` oluşturuyordu; hedef hiçbir yere götürmediği için bu denetimi geçiyordu.
  Sonra `x`'i oluşturuyordu ve bağlantı hiçbir taşıma olmadan dışarı götürüyordu. 0.1.15'in bir
  testi tam olarak bunu yapıyor ve bekliyordu.
- **Kalanlar:** geliştiricinin ya da başka bir programın oluşturduğu bir bağlantı `..` içerebilir ve
  bir sayfanın bağlantısı onun içinden geçebilir. Bir test `a/b/d → ../../c` oluşturur, bir sayfaya
  `a/b/p → d/x.txt` oluşturtur ve `a/b`'yi klasörün en üstüne taşıtır; `p` sonra `d` üzerinden dışarı
  götürür ve onun üzerinden her erişim, eskisi gibi, sayfa, arayüz ve bir istek tarafından
  reddedilir.
- **Alınmayan:** arayüzün `move` işleminin yaptığı gibi, bir sayfanın bir bağlantıyı taşımasını
  reddetmek. Kuralla birlikte bu fazladan hiçbir şeyi korumaz ve native olarak çalışanı bozardı:
  `fs::rename` ile tek seferde değiştirilen bir bağlantı. `..` içeren bir bağlantıyı tutan bir
  klasörün taşınmasını da reddetmek, her taşımadan önce bütün klasörün aranmasını gerektirirdi ve
  ikinci bir istek arama ile taşıma arasında yine de içine bir bağlantı oluşturabilirdi.

### Arayüz üzerinden ilk crate

İlk dış crate'in arayüz üzerinden kabulü, yani değiştirilmiş sayfanın `write` ile yazılması ve
HTTP API, HTTP üzerinden MCP ve standart girdi üzerinden MCP ile `1` ve sonra `3` veren `run`,
0.1.15'ten beri bir test olarak çalışır. Onun `describe` adımı artık hazırlanmış sürümün tanılama
mesajlarını da denetler.

### Testler

170 test. Yeni:

- HTTP API, HTTP üzerinden MCP ve standart girdi üzerinden MCP ile veri olarak uyarılar ve tanılama
  mesajları; her biri aynı dosyaların `rustc --error-format=json` çıktısıyla karşılaştırılır: bir
  uyarı, bir değişiklikten sonra iki dosyada üç uyarı, hazırlamayı aynı girdiler ve aynı sürümle
  yeniden kullanan iki çalıştırma ve bir `get`, bir tip hatası, standart kütüphane hakkında notları
  olan iki hata ve sürümsüz `evaluate`;
- birincinin başlattığı hazırlamayı bekleyen, aynı girdileri ve aynı sürümü alan ikinci bir istek;
- bir tanılama mesajının ve bir uyarının metni, 0.1.15'in aynı dosyalar için verdiği metne karşı;
- 10,000 uyarılı bir sayfa;
- standart kütüphanenin bir kaynağından `#[path]` ile alınan ve yerleri `<toolchain>` ile
  adlandırılan bir modül, ve bir bağımlılığın kaynağının testinde `strsim`'den alınan, 25 uyarısı
  `<outside>` adını veren bir modül;
- talimatlardaki, `new-page` prompt'undaki ve `describe` ile `run` açıklamalarındaki parametre
  kuralı, üç yolun hepsi üzerinden, 501 yanıtının metnine karşı;
- sekiz yazılışta `..` içeren bağlantılar, iki noktayla biten iki ad ve bir taşımanın dışarı
  çevirdiği, geliştiriciye ait bir bağlantının içinden geçen bir sayfa bağlantısı;
- bir sayfanın geliştiricinin bağlantılarından oluşturduğu sabit bağlantılar: klasörün en üstünde ve
  bir alt klasörde `..` ile, dışarıda mutlak bir hedefle ve içeride `..` olmayan, çalışan bir hedefle;
- kuralın adlandırdığı ya da hemen ötesinde kalan her parametre tipi, her biri çalıştırılmış ya da
  reddedilmiş olarak;
- arayüzle ve arayüz olmadan, bir tanılama mesajında uzun bir tip; sonrasında sunulan klasörde yeni
  bir dosya yoktur;
- incelemenin, 100,000 karakterlik 1,000 uyarılı sayfası üç yolun hepsi üzerinden ve 400,000
  karakterlik bir hata; her yanıt 1 MiB'ın altında;
- önbellek klasöründeki bir dosyayı adlandıran ve verilerin `<cache>/…` olarak verdiği bir mesaj;
- 30,000 karakterlik bir notta `"`, `\`, bir kontrol karakteri ve `é`, 300 kez, üç yolun hepsi
  üzerinden; her yanıt girdileri sayılmış olarak 1 MiB'ın altında;
- bir sayfa adlarını bir döngüde yeniden adlandırırken `..` içeren bir bağlantının 1,000 sabit
  bağlantısı, hiçbiri oluşturulmaz, ve var olan ya da olmayan adlara yedi sabit bağlantı, native
  gibi yanıtlanır;
- bir bağlantıyı izleyen (`AT_SYMLINK_FOLLOW`) ve dosyayı bağlayan bir sabit bağlantı, native Rust
  ile karşılaştırılarak;
- bir sayfa klasörlerinin izinlerini bir döngüde değiştirirken `..` içeren bir bağlantının 300 ve bir
  dosyanın 300 sabit bağlantısı; sonrasında hiçbir noktalı ad bir bağlantı değildir ve geride kalan
  her biri log'dadır.

Değişen: 0.1.15'teki S3 testi bağlantılarını geliştirici olarak oluşturur ve bir sayfanın onlar için
501 aldığını denetler; bir okuma bekletilirken bir sayfanın oluşturduğu bir bağlantının testi 501
bekler; `files.rs`, 27. durumundaki yukarı giden bağlantıyı testten, geliştiricinin bağlantısı olarak
alır ve 28. durumunda mutlak hedefler kullanır. Oluşturulan, değiştirilen ve silinen bir
`Cargo.toml` testi, log satırlarını bir yanıttan hemen sonra sayıyordu; oysa saydığı satır durum
serbest bırakıldıktan sonra yazılır. Artık o satırı bekler. Test, 0.1.16 geliştirilirken denetlediği
kodda bir değişiklik olmadan `quick` içinde bir kez başarısız oldu.

Her yeni test, koruması çıkarılmış bir derlemeye karşı başarısız olur: yalnızca hazırlayan isteğe
verilen girdiler, sürüm yok, sınır yok, yer tutucular yok, `<outside>` yerine dışarıdaki bir
dosyanın yolu, bir mesajda yer tutucu yok, `--explain` satırını atlayan bir metin yayıcısı,
talimatlarda kuralın eski bir kopyası, prompt'ta kural yok, `..` denetimi yalnızca hedefin ilk
parçasında, sabit bağlantı denetimi yok, `&mut str` kabul ediliyor, 128 bit tamsayılar kabul
ediliyor, uzun tipler bir dosyaya yazılıyor, bayt cinsinden üç sınırın her biri yükseltilmiş,
sınırlar JSON yerine metnin baytlarıyla sayılıyor, bir sabit bağlantı adını aldıktan sonra
denetleniyor, bir sabit bağlantının kaynağı hiçbir şey oluşturulmadan önce denetlenmiyor ve bir
artık için log satırı yok.

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile 2026-12-05'te 16:42'den 17:34'e, programı yayımlanan
program olan `a97e2db` commit'i üzerinde, 1.17 ila 4.47 yükte, makinenin o gün 05:31'de yeniden
başlatılmasından sonra ölçüldü. Benchmark, ilk başlatmalar ve `pause` ile `pages` fazları,
crates.io'dan kurulduğu haliyle `rusterpret` 0.1.15'e karşı sırayla çalıştı. Benchmark sırasında
başka bir ajanın bir Miri çalıştırması yaklaşık bir işlemci aldı. Sayılar yöntemleriyle birlikte
[`BENCHMARKS.md`](BENCHMARKS.md) içinde, ham çıktı `research/2026-12-05-0.1.16/measurement/`
içindedir.

- **Sayfalar 0.1.15'teki gibi yanıt verir.** Benchmark'ın her satırı 0.1.15'in aralığıyla örtüştü;
  tanılama mesajlı yanıt onun üst ucunda kaldı, 10.34 ila 10.47 ms'ye karşı 10.45 ila 10.64 ms.
- **Arayüzün dört yolu:** geçişte, 17:15'ten 17:20'ye, küçük sayfanın bir değişikliğinden sonraki ilk
  istek 20.3 ila 25.8 ms sürdü; ondan sonraki her çalıştırma ve yan yana iki program yaklaşık 7 ms
  sürdü. Faz kaydetmeyi ve isteği birlikte ölçtü. Aynı geçişin `install` fazında küçük bir dosyanın
  kaydedilmesi ilk çalıştırmasında medyanda 19.7 ms, ondan sonraki ikisinde 0.15 ms sürdü;
  `interface` fazının kendisi bunları ayırmadı. Artık ayırıyor ve ayırmalı bir çalıştırma küçük sayfa
  için 6.7 ila 7.6 ms verdi, bunun 0.1 ila 0.5 ms'si kaydetme için. Bir kaydetmenin o zaman diliminde
  neden yaklaşık 20 ms sürdüğü belirlenmedi.
- **`strsim` ile bir proje:** fazın 19:20'deki tek başına bir çalıştırmasında sonraki başlatmalar
  259 ila 265 ms, bir `Cargo.toml` değişikliği 260 ila 263 ms sürdü, 0.1.15'teki gibi, sayfanın bir
  değişikliği ise 7.03 ila 7.08 ms'ye karşı 6.88 ila 7.23 ms. Geçişte, yavaş kaydetmenin zaman
  diliminde, sayfanın bir değişikliği 22.0 ila 24.8 ms sürdü.
- **Linux'ta sıfırdan bir kurulum** 0.1.15'in 42.9 ila 44.3 saniyesine karşı 46.0 ila 48.4 saniyelik
  tek seferlik kurulum sürdü, bunun 20.6 ila 22.6 s'si toolchain'in indirilmesi; ilk başlatma 14.3 ila
  14.6 s sürdü.
- **Program 63,760 bayt daha büyüktür,** kurulduğu haliyle 0.1.15'in 1,881,296 baytına karşı
  1,945,056 bayt, yüzde 3.4.

### 0.1.16'nın doğrulanması

- `tests/acceptance.rs` içinde 170 test, hepsi Linux'ta, ve orada yok sayılıp `measure.py` tarafından
  çalıştırılan 2 test: benchmark ve dayanıklılık çalıştırması.
- `uv run --no-project testctl.py full`, `RUSTERPRET_REFERENCE` ayarlı olarak ve kopyanın önbellek
  klasörü önceden boşaltılarak, `2c629d6` commit'inin yalıtılmış bir kopyasında geçti; böylece her
  test bir ilk başlatmayla karşılaştı. Çalıştırılanlar: programın, fuzz paketinin ve konuk paketinin
  biçim ve lint denetimi, 170 test, aynı testler macOS standart kütüphanesi Linux'ta yorumlanarak
  (169 geçti, biri gerekçesiyle dışarıda bırakıldı), sayfanın Node'daki testi (40 denetim), MCP için
  resmî TypeScript istemcisiyle denetim (her taşıma üzerinden 33 denetim), yeni 1796492104 seed'i ve
  20,000 turla derin rastgele çalıştırma, dört hedefin her biri için üç dakika fuzzing (bu bütçede
  hiçbir şey bulunmadı) ve `cargo package`. Önceki bir çalıştırmadan devralınan: hiçbir şey.
  Atlanan: Miri ve Loom, çünkü betik `src/` içinde hiçbir `unsafe`, hiçbir atomik ve hiçbir
  `UnsafeCell` bulmadı. Eksik: hiçbir şey. Kurulu bir zamanlama yok ve çalıştırma bunu söylüyor.
  `2c629d6`'dan beri yalnızca belgeler ve `research/` içindeki ham veriler değişti.
- Bağımsız bir inceleme ilk aday `d3216c1`'i kendi durumlarıyla okudu ve bu bölümün incelemenin
  bulguları olarak adlandırdığı dört şeyi buldu; ikinci bir tur `92bf313`'ü okudu ve sınırların
  metnin baytlarını saydığını ve bir sabit bağlantının denetiminden önce yeniden adlandırılabildiğini
  buldu; üçüncü bir tur `79098f4`'ü okudu ve bir klasörün izinleri değişirken geride kalan noktalı
  adları buldu. Her biri bir testle düzeltildi; koordine eden iş parçacığı son düzeltmeyi, `9c4356e`'yi
  okudu. İncelemenin durumları testlere örnek oldu.
- "Testler" bölümünün adlandırdığı her koruma bir kez elle çıkarıldı ve testi her seferinde
  başarısız oldu.
- README'nin adlandırdığı, cargo'nun bir crate'e verdiklerinin sınırları, aynı projelerin
  `cargo run` çıktısına karşı 0.1.16 programıyla ve kurulduğu haliyle 0.1.15 ile çalıştırıldı; ikisinde
  de yanıtlar aynıydı (`research/2026-12-05-0.1.16/probes/`).
- Ölçüm `measure.py` ile 2026-12-05'te 16:42'den 17:34'e, yukarıda anlatıldığı gibi çalıştı ve
  `interface` fazı, onu neyin yavaşlattığını bulmak için 18:31'e kadar dört kez daha çalıştı,
  `crates` fazı da 19:20'de bir kez daha tek başına; tüm çalıştırmalar
  `research/2026-12-05-0.1.16/measurement/` içindedir.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu, kodu son kod olan `a97e2db`
  commit'inin programıyla çalıştırıldı ve tablonun adlandırdığı sonucu verdi; `cargo package` ve
  paketlenen crate'in kurulumu son adayın belgeleri üzerinde çalıştı. Tablodaki süreler, yükün
  yüksek olduğu yerde yükü belirtir. Linux makinesinde tekrarlanmayanlar: bir sayfayı tarayıcıda
  açmak, çünkü orada bunun için tarayıcı yok, ve asistanlar bölümünün iki komutu, çünkü orada iki
  istemcide de oturum açık değil.
- Mac'te 0.1.16'nın hiçbir şeyi çalışmadı, çünkü denetim makinesi kullanılamıyordu. Orada
  denetlenecekler: 170 test, aralarında sayfası macOS sabitlerini kullanan, bir bağlantıyı izleyen
  sabit bağlantı ve macOS'in kaynağı bir eğik çizgiyle bittiğinde izlediği, bağlantıların sabit
  bağlantıları; üç yoldan veri olarak tanılama mesajları; tek satırlık kurucu ve ilk başlatma.
  0.1.13'ten 0.1.15'e kadar sürümlerin Mac'te bir kullanıcının kurduğu gibi denetlenmesi ve ilk dış
  crate'in orada kabulü hâlâ sırada bekliyor; ikincisi 2026-12-05 sıralamasına göre önce.
- Çalıştırılmayanlar: Linux'ta bir istemci, GitHub'dan kurulan eklenti, bir dizine başvuru ve Mac'teki
  her şey.

### 0.1.16'nın yayını

2026-12-05 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.16` etiketli `379af67` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.16 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-05-0.1.16/publication/`):

- README'deki tek satırlık yükleyici, GitHub'dan alınarak `rusterpret` 0.1.16'yı crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Tüm çalıştırma 12.2 saniye, derleme 10.9 saniye sürdü. Kurulan komutun ilk başlatılması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.8 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra da `48`. Kurulan komut 1,945,224 bayttır, checkout'taki derlemeden 168 bayt fazla. Bu incelenmedi.
- Kurulan komutla `strsim` içeren proje: aşağıdaki yeni klondan `research/2026-12-04-first-crate/project/` klasörünün bir kopyası, crates.io'yu klonun `tests/crates/` klasöründen alan bir cargo klasörüyle. `rusterpret serve` adresini yazdırmadan önce bağımlılıkları 473 ms'de hazırladı, `1` yanıtını verdi ve `index-two.rs` dosyası `index.rs` üzerine kopyalandıktan sonra yeniden başlatmadan `3` yanıtını verdi. Aynı proje üzerinde standart girdisi üzerinden `rusterpret mcp`: `/` için `run` 200 ve `1` ile yanıt verdi; `index.rs` dosyasına `index-two.rs` içeriğiyle `write` yapıldıktan sonra `run` 200 ve `3` ile yanıt verdi, `describe` de bağımlılıkları `strsim 0.11.1` ile `ready` olarak adlandırdı ve sayfanın 2. sürümü için girdisiz `diagnostics` taşıdı.
- Kurulan komutun `--api` ile sunduğu, kullanılmayan bir değişkeni olan bir sayfa: HTTP API üzerinden `run`, 200, `42` gövdesi ve `diagnostics` içinde bir girdiyle yanıt verdi, `warn.rs` içinde 2. satır, 9. sütundaki `unused_variables` uyarısıyla; `GET` de `42` yanıtını verdi. Kurulan 0.1.15 aynı `run` çağrısına `42` gövdesiyle ve `diagnostics` olmadan yanıt verdi.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.15 içeren bir dizin için çalıştırıldığında onu 11.1 saniyede 0.1.16 ile değiştirdi, derleme 10.5 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 14.6 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.15'in klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Bu şekilde kurulan komut 1,945,224 bayttır, boş bir dizine kurulanla aynı.
- Rust olmayan bir makinede, boş bir ev dizini ve asgari bir ortamla taklit edilerek: aynı satır rustup 1.29.3'ü, ardından standart kütüphanenin kaynaklarıyla toolchain'i (1.5 GB) kurdu, rustup onu varsayılan yaptı, sonra `rusterpret` 0.1.16'yı kurdu. Toplam 32.3 saniye, derleme için 11.0 saniye. rustup'ın yükleyicisi ev dizininin kullanıcınınki olmadığını yine bildirdi ve devam etti. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 14.5 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi. Orada kurulan komut 1,949,112 bayttır, boş bir dizine kurulandan 3,888 bayt fazla; bu da incelenmedi.
- Deponun yeni bir klonu, `v0.1.16` etiketli `379af67` noktasında: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu, `cargo test` de ilk çalıştırmasında 170 geçen ve 2 yok sayılan testle 83.8 saniyede geçti. Bir kez çalıştı.
- MCP Registry kaydı gönderilmeden önce: crates.io'nun 0.1.16 için işlediği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez ve ardından `<` ile içerir; `mcp-publisher validate` 1.8.21 de `v0.1.16` etiketinin `server.json` dosyasını 0.1.16 sürümüyle geçerli buldu. Hiçbir şey gönderilmedi.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.16'da henüz desteklenmeyenler

0.1.15 için listelenen her şey hâlâ geçerlidir. Ayrıca:

- **Bir sayfanın oluşturduğu, hedefinde `..` bulunan bir bağlantı,** bir bağlantının sabit
  bağlantısı olarak da. 501 ile yanıtlanır.
- **128 bit tamsayı tiplerinde ve `&mut str` tipinde parametreler.** 501 ile yanıtlanır.
- **cargo'nun bir crate'e verip sayfanın almadıkları,** 0.1.15'teki gibi: cargo'nun değişkenleri,
  bir yapılandırmanın `rustflags` ve `[env]` ayarları, bir profil ve `[lints]`; bunlardan üçü
  `cargo run`'dan farklı bir değerle 200 yanıtını verir. Ayrıca iki kez bulunan bir modülden sonra
  kalan bir tanılama mesajı, başlatmadan sonra ortaya çıkan bir `build.rs` ve
  `unused_crate_dependencies` lint'ini yasaklayan bir crate. README bunları sıralar.
- **Bir bağımlılığın bildirdiği `#[global_allocator]`,** 0.1.15'teki gibi: sayfa `cargo run`'dan
  farklı bir değerle 200 yanıtını verir.
- **Tarayıcı bir uyarıdan hiçbir şey göstermez.** Ne göstermesi gerektiğine karar verilmedi.
- **Bir 501'in bulguları** (yorumlayıcının çalıştıramadığı, satırı ve sütunuyla bir yapı) veri
  değil, bir metindir.
- **Tanılama mesajlarında kısaltılmış tip adları.** Rusterpret, `rustc`'nin `String` yazdığı yerde
  `std::string::String` yazar; çünkü derleyicisi onları kısaltan ayar olmadan başlatılır ve bunu
  değiştirmek metni değiştirirdi.

### 0.1.16'daki hatalar ve öğrettikleri

- **Bir bağlantının oluşturulduğu andaki denetim o an için geçerliydi.** Hiçbir yere götürmeyen bir
  hedef denetimi geçiyordu ve `x/../..`, sayfa `x`'i oluşturduğu anda dışarı götürüyordu; 0.1.15'in
  bir testi bunu native davranış olarak bekliyordu bile. Kural: bir bağlantının daha sonra da geçerli
  olması gereken bir özelliği, oluşturulduğunda nereye götürdüğünün değil, metninin bir özelliğidir;
  burada hiç `..` olmaması.
- **Yapılmış olan açık bir madde.** "Open work", 0.1.15 testini teslim etmiş olmasına rağmen ilk
  crate'in arayüz üzerinden ikinci kabulünü açık olarak gösteriyordu; iş testleri okuyarak başladı
  ve onu buldu. Kural: açık bir madde inşa edilmeden önce testlerde aranır.
- **Bir test başka bir iş parçacığının log'unu hemen okudu.** `Cargo.toml` testi, cargo iş
  parçacığının yeni durumu serbest bıraktıktan sonra yazdığı bir satırı sayıyordu; böylece bir istek,
  satır log'da yer almadan önce yanıtını alabiliyordu. Kural: başka bir iş parçacığının yazdığını
  okuyan bir test onu bir sınırla bekler.
- **Native Rust ile karşılaştırma kendi sürücümüzün bir ayarını gösterdi.** Rusterpret'in tanılama
  mesajları tipleri tam yollarıyla adlandırır, çünkü geri çağrıları `rustc` sürücüsünün yaptığı gibi
  `trimmed_def_paths` ayarını yapmaz; bu ancak veriler `rustc --error-format=json` ile
  karşılaştırıldığında fark edildi. Kural: derleyicinin ürettiği bir biçim, `rustc`'nin aynı biçimiyle
  alan alan karşılaştırılır.
- **Sabit sanılan bir sıra.** İlk karşılaştırma başarısız oldu, çünkü `rustc`'nin kendisi iki
  fonksiyonun uyarılarını başka bir çalıştırmada başka bir sırayla verdi. Kural: derleyicinin söz
  vermediğini bir test karşılaştırmaz.
- **İki kapıdan birindeki bir kural.** `..` denetimi `symlink` içindeydi ve `hard_link` de kaynağı
  bir bağlantı olduğunda bir bağlantı oluşturur; inceleme hemen oradan geçti. Kural: neyin var
  olabileceğine dair bir kural, onu oluşturabilen her çağrıda, tek bir fonksiyonla, oluşturulan şey
  üzerinde denetlenir.
- **Bir metin denetimin kabul ettiğinden fazlasını vaat ediyordu.** Kural "integer types" diyordu,
  giriş noktası en fazla 64 bit kabul ediyordu ve `&mut str` tek kelime edilmeden kabul ediliyordu.
  Kural: bir kuralın metni ve denetimi tek bir yerden gelir ve bir test ikisinin de sınırlarını
  dener.
- **Derleyici, yayımlanmış bir sürümde sunulan klasöre yazıyordu.** Uzun bir tip analiz sürecinin
  çalışma klasöründeki bir dosyaya gidiyordu; 0.1.15 ve önceki sürümler bunu yapıyordu, inceleme
  buldu. Kural: sunucunun başlattığı bir aracın yazabileceği her dosya aracın kaynağında aranır ve
  bir test çalıştırmadan sonra klasörü listeler.
- **Sayı sınırı boyut sınırı değildir.** İlk aday en fazla 1,000 girdi veriyordu, her biri
  derleyicinin yaptığı kadar uzundu ve inceleme tek bir yanıta 100 MB koydu. Kural: bir program için
  sınırlanan şey, oluştuğu yerde bayt cinsinden sınırlanır.
- **Yanıttan başka baytlarla sayılan bir sınır.** İlk düzeltme metnin baytlarını sayıyordu; oysa yanıt
  onları kaçışlı yazar, MCP ise iki kez; tırnak işaretleri ve kontrol karakterleri bir yanıtı sınırın
  üç katı uzunluğa getirdi. Kural: bir yanıtın sınırı, yanıtı yazan kodlayıcıyla, aldığı her yol için
  sayılır.
- **Oluşturmadan sonra, son adla yapılan bir denetim.** İlk düzeltme sabit bağlantıyı sayfanın
  istediği adla oluşturuyor ve orada denetliyordu; ikinci bir sayfa onu tam o anda yeniden
  adlandırdı. Kural: bir sayfanın ulaşabileceği şey, sayfanın ulaşabileceği bir ad almadan önce
  denetlenir.

## 0.1.15 (2026-12-04)

0.1.15, crates.io'dan bir kütüphaneyi çağıran sayfaları çalıştırır. Bir `Cargo.toml` ve bir
`Cargo.lock` içeren sunulan bir klasör bir projedir: cargo bağımlılıklarını MIR'larıyla, çevrimdışı
ve kodlarından hiçbir şey çalıştırmadan hazırlar, yorumlayıcı da onları sayfayı çalıştırdığı gibi
çalıştırır. "Rusterpret Debugger" ajanının projesindeki sayfa `strsim` 0.11.1'i çağırır, `1`
yanıtını, bir değişiklikten sonra da `3` yanıtını verir; aynı projenin native çalışması gibi ve
yeniden başlatmadan. İlk adayın bağımsız bir incelemesi, denetimlerini atlatmanın beş yolunu buldu;
bunlardan ikisi `Cargo.toml` ve `Cargo.lock` dosyalarının yazılışı üzerindendi. Metin denetimleri
kaldırıldı ve derlenen şey artık cargo'nun kendisinin planladığı şeydir. İncelemenin iki turu daha
düzeltmeleri okudu ve bunlardan ilkinin önbellek klasörünün dışına yazdığını buldu. 0.1.15, Linux'ta
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04), 0.1.14'ün üzerine geliştirildi ve test edildi.

### crates.io'dan bir kütüphane

Sahibinin 2026-12-04 tarihli görevi testi adlandırıyordu: bir `Cargo.toml`, bir `Cargo.lock` ve
sıradan bir kütüphane içeren, bir kez sunulan bir proje, kütüphaneyi çağıran bir sayfa, bir
değişiklik, bir yeniden yükleme ve yeniden başlatmadan kütüphanenin ikinci değeri. Proje,
"Rusterpret Debugger" ajanının `research/2026-12-04-first-crate/project/` içindeki projesidir ve
değiştirilmedi. Sayfası `strsim::hamming("café", "cafe")` değerini `i32` olarak, yani `1` döndürür,
değişiklikten sonra da `strsim::hamming("café", "Kanu")`, yani `3`. Bir test aynı projeyi
`cargo run` ile native olarak çalıştırır ve HTTP üzerinden, HTTP API üzerinden, HTTP üzerinden MCP
ile ve standart girdi üzerinden MCP ile (`write` ve `run`) karşılaştırır.

- **Sunucu bir projede başladığında** bağımlılıkları, portu açtıktan sonra ve adresini yazdırmadan
  önce, standart kütüphaneyi hazırladığı gibi hazırlar. İlk istek onları beklemez.
- **Cargo'nun yaptıkları:** Rusterpret'in toolchain'indeki `cargo metadata`,
  `cargo check --unit-graph` ve `cargo check`, `-Zalways-encode-mir` ve hazırlanmış standart
  kütüphanenin `--sysroot` değeriyle; böylece her bağımlılığın `.rmeta` dosyası fonksiyonlarının
  MIR'ını taşır. Bir sayfa her doğrudan bağımlılık için `--extern`, onların bağımlılıkları için
  `-L dependency=`, paketinin edition'ı ve feature'larıyla analiz edilir. Yorumlayıcı bir
  bağımlılığın fonksiyonlarını kütüphane fonksiyonları gibi ele alır, onları standart
  kütüphaneninkiler gibi sonraki hazırlık için saklar ve MIR'larını olduğu gibi çalıştırır: dev
  profili onları inlining olmadan `mir-opt-level` 1 ile, bir sayfanın biçiminde, native bir
  `cargo run` komutunun taşma denetimleriyle derler.
- **Bir sayfanın değişikliği yalnızca sayfayı hazırlar;** cargo çalışmaz. `Cargo.toml`, `Cargo.lock`
  ya da bir cargo yapılandırma dosyasının değişikliği bağımlılıkları yeniden hazırlar ve sonraki
  istek onları bir analizin sınırı (`--analysis-limit`) içinde bekler; sınırda nedeniyle birlikte
  503 alır ve hazırlık sonraki bir istek için sürer. Silinen bir `Cargo.toml` klasörü yeniden
  bağımlılıksız bir klasör yapar. Başarısız olan bir hazırlık, bu dosyalardan biri değişene ya da
  sunucu başlayana kadar saklanır ve mesajı bunu söyler.
- **`describe`** bağımlılıkların durumunu (`none`, `preparing`, `ready` ya da sorunun türü) ve
  paketlerini adlandırır.
- **Çevrimdışı.** Her cargo çağrısı `--frozen` ile çalışır. Rusterpret hiçbir şey indirmez; cargo
  klasöründe eksik olan bir kaynak, 500 ve `cargo fetch` çalıştırma tavsiyesini alır.

### Neyin derleneceğini ne belirler

Cargo yalnızca, Rusterpret'in okuduğu `Cargo.toml` ve `Cargo.lock` dosyalarının birebir özel bir
kopyası üzerinde, önbellek klasöründe, sabit bir yoldaki boş bir `src/lib.rs` dışında başka dosya
olmadan çalışır ve sonuç bu baytların bir işareti altında saklanır. Bir proje için en fazla bir
cargo çalışır; daha yeni bir durum, daha eski bir çalışmanın süreç grubunu durdurur. `cargo check`
öncesinde, aynı kopya üzerindeki `cargo check --unit-graph` derleyeceği her birimi hiçbirini
derlemeden sıralar ve Rusterpret 501 ile şunları reddeder:

- bir build script'i çalıştıran bir birimi, bir prosedürel makroyu ve makinenin kendisi için
  derlenen her birimi, çünkü `cargo check` bunları native olarak çalıştırırdı;
- crates.io dışındaki bir kaynağı: git, başka bir registry, sunulan klasörün içindekiler dahil bir
  yol bağımlılığı ve `[patch]` ya da `[replace]` ile bir klasörden alınan bir paket;
- üst klasördeki bir workspace'in içindeki bir projeyi ve başka üyeleri olan bir workspace'i.

Her çağrı `-Zallow-features=` ile başlar; böylece cargo bir manifestteki her `cargo-features`
ifadesini nasıl yazılırsa yazılsın reddeder ve rustc'ye boş listeyi geçirir. Ayrıca bir
yapılandırmanın aksi halde açabileceği, aralarında `codegen-backend`, `profile-rustflags`,
`host-config` ve `target-applies-to-host` bulunan on üç `[unstable]` alanını `--config` ile false
yapar: bir profil, rustc'nin yalnızca denetlerken native kod içeren bir kütüphane yüklemesine yol
açabilirdi ve bir host başka bir bağlayıcı alabilirdi. `RUSTC_WRAPPER` ve `RUSTC_WORKSPACE_WRAPPER`
boştur, `RUST_TARGET_PATH` Rusterpret'in boş bir klasörünü adlandırır ve host'un bağlayıcısı var
olmayan bir programdır; böylece bir denetim birini kaçırsa bile hiçbir build script ve hiçbir
prosedürel makro bağlanamaz. Arayüz açıkken cargo `PATH`, `HOME` ve `TMPDIR` dışında hiçbir ortam
almaz ve `cargo config get unstable`, `build-std` gibi true ya da false olmayan bir ayarı reddeder.
Bunların her biri için cargo `ede6cefea` ve rustc `5f4effd57` içindeki kaynaklar, `CONTRIBUTING.md`
dosyasında "Decisions so far" altındadır.

Arayüz kapalıyken Rusterpret geliştiricinin yapılandırmasına ve ortamına, onun kendi `cargo build`
komutu gibi güvenir. Arayüz açıkken bir programın ya da bir sayfanın yazabildiklerine karşı korur:
sunulan klasörün noktasız dosyalarına. O zaman cargo'nun mesajı ne yanıta ne de arayüzün verdiği
günlüğe ulaşır, çünkü cargo okuduğu dosyalardan alıntı yapar ve bir yol bağımlılığı onun sunulan
klasörün dışındaki bir `Cargo.toml` dosyasını okumasına yol açabilir; yanıt hatanın türünü,
tavsiyeyi ve mesajı içeren, önbellek klasöründeki dosyayı adlandırır. Sunucu, sunulan klasör
önbellek klasörünün içindeyse ya da önbellek klasörü sunulan klasörün içinde noktasız bir ilk adın
altındaysa başlamaz; ev klasörü sunulduğunda `~/.cache/rusterpret` gibi noktalı bir ilk adın altında
ona ne arayüz ne de bir sayfa ulaşır. Kural, bağlantıları çözülmüş yol için geçerlidir; yoldaki bir
bağlantı henüz hiçbir yere götürmüyorsa ya da `..` henüz var olmayan bir klasörün ardından geliyorsa
sunucu başlamaz ve önbellek klasörü oluşturulunca yeniden karşılaştırır. Denetim yoluna bakarken
başka bir sunucu önbellek klasörünü oluşturursa denetim yeniden bakar; son bakışında hâlâ değişen
bir yol, başlatmayı 1 çıkış koduyla ve yeniden başlatma tavsiyesiyle bitirir. Denetlenen önbellek
klasörü, kullanılan klasördür: denetimden sonra yolu bir kez çözülür ve süreç yalnızca bu yolu
kullanır. Sunulan klasörün görünür kısmındaki bir klasörden ya da bağlantıdan geçen yazılmış bir yol
reddedilir, çünkü aksi halde bir program sonraki başlatmanın önbelleği nereye koyacağını
belirleyebilirdi. Yoldaki bir bağlantı, hedefinin her durağı üzerinden izlenir ve birbirine götüren
bağlantılar başlatmayı bitirir. Bir yanıt ve arayüzün günlüğü önbelleği, kopyayı ve cargo klasörünü
yer tutucularla adlandırır ve bir ret, sunulan klasörün içinde ya da dışında olsun, yol bağımlılığı
olan hiçbir paketi adlandırmaz. Bir hatanın türü bir programa, seçtiği bir yolun cargo'nun
okuyabildiği bir `Cargo.toml`, okuyamadığı birini ya da hiçbirini içerip içermediğini hâlâ söyler.

### Playground ve tek bir dosya

Bir playground oturumu bağımlılık hazırlamaz, çünkü cargo playground'un makinesinde çalışırdı, ve
bir `Cargo.toml` dosyasına 501 ile yanıt verir. Tek bir dosya sunan bir sunucu hiçbir `Cargo.toml`
okumaz. Bir oturumun sanal makinesindeki konuk aynı oturum işaretini (`RUSTERPRET_SESSION`) ayarlar.

### Belgeler

Arapça README artık `mcp-name: io.github.LEVOGNE/rusterpret` çevresinde de, diğer her satır içi
kodda olduğu gibi yön işaretlerini taşır. 0.1.14'ün İngilizce değişiklik günlüğündeki bir satır bir
sayı ve bir noktayla başlıyordu ve çevirilerin denetimi onu bir liste öğesi olarak sayıyordu; satır
artık farklı bölünüyor.

README, bir sayfanın oluşturduğu bir bağlantının klasörün içine götürmek zorunda olduğunu
söylüyordu. Bu, bağlantının oluşturulduğu an için geçerlidir: hedefi `..` içeren bir bağlantı, bir
sayfa onu taşıdığında ya da bir sayfa veya arayüz onu içeren klasörü taşıdığında dışarı götürür;
inceleme bunu gösterdi, 0.1.14'te de böyledir. Böyle bir bağlantı üzerinden her erişim reddedilir;
bunu artık bir test kaydeder ve README de böyle söyler.

### Testler

153 test. İlk harici crate için yeni olanlar, hepsi `tests/acceptance.rs` içinde; crates.io'dan
değiştirilmemiş `strsim` 0.11.1 ve `tests/crates/` içinde cargo'nun dizin kaynağı olarak testlerin
beş paketiyle, böylece hiçbir test ağa ihtiyaç duymaz:

- HTTP üzerinden ve arayüz üzerinden kabul, her biri aynı projenin `cargo run` çalışmasına karşı;
- bir build script, bir prosedürel makro, klasörün dışında ve içinde bir yol bağımlılığı ve bir
  klasör üzerinden bir patch; her biri reddedilir ve her birinin, cargo'nun kendisinin build
  script'i ya da makroyu çalıştırıp bir dosya yazdığı bir kontrolü vardır;
- `cargo-features` ifadesinin beş yazılışı ve bir cargo klasörünün bir backend'i ya da `rustflags`
  ayarını açan `[unstable]` tablosu; her biri rustc hiçbir şey yüklemeden, cargo'nun rustc'nin
  dosyayı yüklemeyi denemesine yol açtığı bir kontrolle;
- kaçışlı bir anahtar üzerinden git ve iki başka registry; her biri hiçbir bağlantının ulaşmadığı
  bir yedek sunucuya karşı, `--frozen` olmadan `cargo metadata` komutunun ona ulaştığı bir
  kontrolle; cargo klasörünün zaten içerdiği, kaynağı yüzünden reddedilen bir git bağımlılığı; cargo
  klasöründe eksik olan bir kaynak;
- arayüz açıkken cargo'nun ortamı, bir yapılandırmadaki rustc wrapper'ı, arayüz açıkken ve
  kapalıyken bir yapılandırmanın `build-std` ayarı, iki şekilde üst klasördeki bir workspace;
- yeniden başlatmadan oluşturulan, değiştirilen ve silinen bir `Cargo.toml`, sınırdaki 503, bir
  bağımlılığın kodundaki bir hata, arayüz açıkken bir tanılamadaki bir bağımlılığın kaynağı ve bir
  playground oturumu;
- bir hazırlığın işareti ve cargo `cargo check` öncesinde bir kapıda beklerken arayüzün ya da
  çalışan bir sayfanın bir manifest yazdığı, build script'li bir bağımlılığı getirecek bir feature
  içeren iki yarış; ve Rusterpret'in verdiği bağlayıcıyla hiçbir build script çalıştırmayan
  `cargo check`;
- hedefleri sunulan klasörün dışındaki yolları adlandıran ve orada hiçbir dosyayı değiştirmeyen bir
  manifest; arayüz açık sunucunun yalnızca noktalı bir ilk adın altında başladığı ve arayüzün o
  zaman ona ulaşmadığı, incelemenin bağlantılı, `..` içeren ve hiçbir yere götürmeyen bir bağlantılı
  başlatma vakalarında da, sunulan klasörün içindeki önbellek klasörü ve sunucunun başlamadığı,
  önbellek klasörünün içindeki sunulan klasör; yanıttaki yer tutucularla bir workspace altındaki
  önbellek klasörü; dışarıdaki `Cargo.toml` dosyası geçerli TOML olmayan ve satırı arayüz açıkken ne
  yanıta ne de günlüğe ulaşan bir yol bağımlılığı; ve adını ve sürümünü hiçbir reddin
  adlandırmadığı, build script'li dışarıdaki bir yol bağımlılığı.
- arayüz açıkken, önbellek klasörü denetiminin iki bakışı arasındaki bir kapıda bekletilen ve o
  sırada klasörün, aynı anda başlayan ikinci bir sunucunun oluşturacağı gibi oluşturulduğu bir
  başlatma. Testlerin dışında: henüz var olmayan bir önbellek klasörü üzerinde aynı anda başlatılan
  32 sunucu, 300 turda hiçbiri başlatmada bitmedi; `e1536ad` programı ise 100 turun 2'sinde birini
  bitirmişti (`research/2026-12-04-first-crate/review/start-race/`).
- sunulan klasörün görünür bir klasöründen ya da bir bağlantısından geçen bir önbellek yoluyla
  başlatma, reddedilir; başlatmadan sonra önbelleğin yazılmış yolunda değiştirilen bir klasör,
  önbelleği taşımaz; sistemin izleyemediği bir önbellek yolu, sistemin hatasıyla yanıtlanır; dışarı
  götüren bir bağlantı üzerinden bir yol bağımlılığı, paketini hiçbir ret adlandırmaz; ve kendisi ya
  da klasörü taşındıktan sonra dışarı götüren bir bağlantı, her erişimde reddedilir.
- hedefi görünür bir klasörden geçen bir bağlantı üzerinden bir önbellek yolu; sunulan klasörün
  dışından, noktalı bir ad üzerinden ve iki bağlantılık bir zincir üzerinden, her biri reddedilir;
  ayrıca birbirine götüren bağlantılar; ve arayüz açıkken paketini hiçbir reddin adlandırmadığı,
  sunulan klasörün içindeki bir yol bağımlılığı.

Yeni testlerden on tanesi, incelemenin okuduğu ilk aday olan `ca998c4` programına karşı, her biri
kendi bulgusunda başarısız olur
(`research/2026-12-04-first-crate/review/new-tests-with-ca998c4.txt`); hedef yolları testi `d5ff16a`
programıyla dışarıdaki dosyayı boşaltır ve cargo mesajı testi `27971df` programıyla dışarıdaki
satırı gösterir. Bir katmanı eksik olan derlemeler kendi testlerini başarısız kılar: kopya ve
bağlayıcı birlikte olmadan yarışın build script'i çalışır ve `cargo metadata` grafiğinin retleri
olmadan birim planı bir build script'i, bir prosedürel makroyu ve git'i yine reddeder
(`review/race-mutants-*.txt`, `review/layers-*.txt`). Son düzeltmelerin üç testi de kendi
düzeltmeleri olmadan aynı şekilde başarısız olur.

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile 2026-12-04 tarihinde 21:49'dan 22:30'a ölçüldü;
0.1.1'den 0.1.14'e kadarki sayılarla makinenin aynı başlatılmasından sonra, programı `7d48808`
önbellek klasörü başlangıç denetimi dışında yayımlanan program olan `cf1472e` commit'inde, 0.07 ila
3.26 yükte, tutulan çalıştırmalarda başka süreçlerin 0.02 ila 0.09 işlemcisiyle. Benchmark, ilk
başlatmalar ve `pause` ile `pages` aşamaları, crates.io'dan kurulduğu haliyle `rusterpret` 0.1.14'e
karşı dönüşümlü çalıştı. Sayılar yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) içinde, ham
çıktı ise `research/2026-12-04-first-crate/measurement/` içindedir.

- **`strsim` ile bir proje:** sayfanın bir değişikliği, `Cargo.toml` içermeyen bir klasördeki gibi
  kaydetmeden yanıta 7.03 ila 7.08 ms sürdü. Proje üzerinde sonraki bir başlatma adrese kadar 265
  ila 279 ms sürdü, bunun 257 ila 261 ms'si bağımlılıkların hazırlanmasıydı; `Cargo.toml`
  değişikliği yanıta kadar 262 ila 265 ms sürdü.
- **Sayfalar 0.1.14'teki gibi yanıt verir.** Benchmark'ın her satırı, native Rust'taki `fib(27)`
  dışında 0.1.14'ün aralığıyla örtüştü; 0.1.15'in üçüncü çalıştırmasında `fib(27)` ve adım sınırı
  daha yüksek kaldı, bu incelenmedi. `collections.rs` her çalıştırmada aynı adımlarla 1.045 ila
  1.055 ms yerine 1.056 ila 1.065 ms ile daha yüksek yanıt verdi.
- **Arayüzün dört yolu:** bir değişiklikten sonraki ilk istek her satırda 0.1.14'ün aralığıyla
  örtüştü. Değişmemiş bir sayfa için HTTP API ve HTTP üzerinden MCP büyük sayfada 0.003 ila 0.007 ms
  daha yüksek kaldı.
- **Playground,** 0.1.13'ten beri ilk kez ölçüldü: bir oturum 7.7 ila 8.4 ms'de başladı ve ilk
  önizlemesi 0.1.13'teki gibi 72.4 ila 73.4 ms sürdü.
- **Linux'ta sıfırdan bir kurulum** tek seferlik kurulum için 0.1.14'teki 43.9 ila 44.7 saniye
  yerine 42.9 ila 44.3 saniye, ilk başlatma 14.3 ila 14.6 s sürdü. 0.1.14 ile dönüşümlü ilk
  başlatmalar örtüşür: 14.03 ila 14.71 s yerine 14.64 ila 14.83 s.
- **Program 130,216 bayt daha büyüktür,** kurulduğu haliyle 0.1.14'ün 1,733,984 baytı yerine
  1,864,200 bayt, yüzde 7.5; başlangıç denetimiyle yayımlanan program 1,881,248 bayttır.
- **`measure.py`'nin port denetimi `crates` aşamasını iki kez durdurdu:** sonlandırılıp beklenen bir
  sunucu portunu bir milisaniyeden kısa süre bağlı bırakabilir. `crates` ve `install` aşamaları,
  denetimi 2 saniyeye kadar bekleyen bir sarmalayıcı üzerinden çalıştı; `measure.py` de
  `e1536ad`'den beri aynısını yapar.
- **Başlangıç denetimi ölçümden sonra değişti ve 2026-12-05 tarihinde `7d48808` üzerinde yeniden
  ölçüldü;** `interface` ve `playground` aşamalarıyla, makinenin yeniden başlatılmasından sonra:
  hiçbir istek tablolardakinden daha yavaş değildi ve bir oturumun başlatılması 7.72 ila 8.35 ms
  yerine 8.37 ila 8.42 ms sürdü.

### 0.1.15'in doğrulanması

- `tests/acceptance.rs` içinde 153 test, hepsi Linux'ta, ve orada yok sayılan ve `measure.py`
  tarafından çalıştırılan 2 test: benchmark ve dayanıklılık çalıştırması.
- `uv run --no-project testctl.py full`, `0666975` commit'inin yalıtılmış bir kopyasında,
  `RUSTERPRET_REFERENCE` ayarlıyken ve kopyanın önbellek klasörü önceden boşaltılmışken geçti;
  böylece her test bir ilk başlatmayla karşılaştı. Çalıştırılanlar: programın, fuzzing paketinin ve
  konuk paketinin biçim ve lint denetimi, 153 test, aynı testler macOS'un standart kütüphanesiyle
  Linux'ta yorumlanarak (152 geçti, biri gerekçesiyle dışarıda bırakıldı), sayfanın Node'daki testi
  (40 denetim), MCP için resmi TypeScript istemcisiyle denetim (her aktarım üzerinden 33 denetim),
  yeni 1796474365 seed'i ve 20,000 turla derin rastgele çalıştırma, dört hedefin her biri için üç
  dakika fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Önceki bir çalıştırmadan
  devralınan: hiçbir şey. Atlanan: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da
  `UnsafeCell` bulmadı. Eksik: hiçbir şey. Kurulu bir zamanlama yok ve çalıştırma bunu söylüyor.
- Bağımsız inceleme ilk aday `ca998c4`'ü ve ondan sonraki her düzeltmeyi okudu ve `e1536ad`,
  `cd608a3`, `5f3eec3` ile `7d48808`'i denetledi. Orada bulduğu şeyler düzeltildi ve yukarıda
  anlatıldı: yazılmış yoluyla kullanılan önbellek klasörü, bir bağlantı üzerinden adlandırılan paket
  ve önbellek yolundaki bağlantıların tek seferde izlenmesi. `7d48808` üzerindeki son denetimi
  hiçbir şey bulmadı (`research/2026-12-04-first-crate/review/7d48808/`).
- Katmanlar, bir katmanı eksik derlemelerle denetlendi
  (`research/2026-12-04-first-crate/review/layers-*.txt`); önbellek klasörünün başlangıç denetimi ve
  bir paketin yeri de on ikisi bir testi başarısız kılan on üç mutantla; önbellek klasörü
  oluşturulduktan sonraki ikinci karşılaştırma olmadan hiçbir test başarısız olmaz
  (`research/2026-12-04-first-crate/review/dot-mutants.txt`).
- Henüz var olmayan bir önbellek klasörü üzerinde arayüz açıkken aynı anda başlatılan 32 sunucu: 300
  turda hiçbiri başlatmada bitmedi, `e1536ad` programı ise 100 turun 2'sinde birini bitirmişti;
  sonuna kadar süren 3 turda da 32 sunucu standart kütüphaneyi kilidinin arkasında hazırladı ve her
  biri `1` yanıtını verdi (`research/2026-12-04-first-crate/review/start-race/`).
- Mac'te 0.1.15'e ait hiçbir şey çalışmadı, çünkü denetim makinesi kullanılamıyordu. Orada
  denetlenecekler: 153 test; `serve` ve arayüz üzerinden `strsim` içeren proje; büyük ve küçük harfi
  ayırt etmeyen bir dosya sisteminde önbellek klasörünün başlangıç denetimi; tek satırlık yükleyici
  ve ilk başlatma. 0.1.13 ve 0.1.14'ün Mac'te bir kullanıcının kurduğu gibi denetimi hâlâ sırada
  bekliyor.
- Ölçümler `measure.py` ile 2026-12-04 tarihinde 21:49'dan 22:30'a, `interface` ve `playground`
  aşamaları da 2026-12-05 tarihinde 13:27'den 13:31'e `7d48808` üzerinde yeniden, yukarıda
  anlatıldığı gibi çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu, programı son program olan
  `0666975` commit'inde çalıştırıldı ve tablonun belirttiği sonucu verdi. Linux makinesinde
  yinelenmeyenler: bir sayfayı tarayıcıda açmak, çünkü bunun için orada tarayıcı yok, ve asistanlar
  bölümündeki iki komut, çünkü iki istemcinin de orada oturumu yok.
- Çalıştırılmayanlar: Linux'ta bir istemci, GitHub'dan kurulan eklenti, bir dizine başvuru ve
  Mac'teki her şey.

### 0.1.15'in yayını

2026-12-05 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.15` etiketli `bf6f54f` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.15 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-04-first-crate/publication/`):

- README'deki tek satırlık yükleyici, GitHub'dan alınarak `rusterpret` 0.1.15'i crates.io'dan boş bir dizine (`--root`) kurdu. Toolchain makinede zaten vardı. Tüm çalıştırma 13.2 saniye, derleme 11.8 saniye sürdü. Kurulan komutun ilk başlatılması, standart kütüphanenin hazırlanmasıyla birlikte adres yazdırılana kadar 14.8 saniye sürdü. Ardından yeni bir `hello.rs` sundu: `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra da `48`. Kurulan komut 1,881,296 bayttır, checkout'taki derlemeden 48 bayt fazla. Bu incelenmedi.
- Kurulan komutla `strsim` içeren proje: aşağıdaki yeni klondan `research/2026-12-04-first-crate/project/` klasörünün bir kopyası, crates.io'yu klonun `tests/crates/` klasöründen alan bir cargo klasörüyle. `rusterpret serve` adresini yazdırmadan önce bağımlılıkları 457 ms'de hazırladı, `1` yanıtını verdi ve `index-two.rs` dosyası `index.rs` üzerine kopyalandıktan sonra yeniden başlatmadan `3` yanıtını verdi. Aynı proje üzerinde standart girdisi üzerinden `rusterpret mcp`: `/` için `run` 200 ve `1` ile yanıt verdi; `index.rs` dosyasına `index-two.rs` içeriğiyle `write` yapıldıktan sonra `run` 200 ve `3` ile yanıt verdi, `describe` de bağımlılıkları `strsim 0.11.1` ile `ready` olarak adlandırdı.
- Bir güncelleme: aynı satır, `rusterpret` 0.1.14 içeren bir dizin için çalıştırıldığında onu 10.3 saniyede 0.1.15 ile değiştirdi, derleme 9.7 saniye sürdü. Sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı ve adresini 14.7 saniye sonra yazdırdı; `hello.rs` dosyasını `42` ile sundu. 0.1.14'ün klasörü önbellek klasöründe yenisinin yanında kaldı, 101 MB ve 101 MB ile. Bu şekilde kurulan komut 1,885,408 bayttır, boş bir dizine kurulandan 4,112 bayt fazla; bu da incelenmedi.
- Rust olmayan bir makinede, boş bir ev dizini ve asgari bir ortamla taklit edilerek: aynı satır rustup 1.29.3'ü, ardından standart kütüphanenin kaynaklarıyla toolchain'i (1.5 GB) kurdu, rustup onu varsayılan yaptı, sonra `rusterpret` 0.1.15'i kurdu. Toplam 33.5 saniye, derleme için 11.9 saniye. rustup'ın yükleyicisi ev dizininin kullanıcınınki olmadığını yine bildirdi ve devam etti. O ev dizinindeki yeni bir bash `rusterpret` komutunu buldu; ilk başlatması 18.3 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu, `v0.1.15` etiketli `bf6f54f` noktasında: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu, `cargo test` de ilk çalıştırmasında 153 geçen ve 2 yok sayılan testle 85.8 saniyede geçti. Bir kez çalıştı.
- MCP Registry kaydı gönderilmeden önce: crates.io'nun 0.1.15 için işlediği README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez ve ardından `<` ile içerir; `mcp-publisher validate` 1.8.21 de `v0.1.15` etiketinin `server.json` dosyasını 0.1.15 sürümüyle geçerli buldu. Hiçbir şey gönderilmedi.

cargo'nun indirilen crate'ler için kendi deposu dışında, makinede bu denetimin dizinleri dışındaki hiçbir şey değiştirilmedi.

### 0.1.15'te henüz desteklenmeyenler

0.1.14 için listelenen her şey geçerliliğini korur. Ayrıca:

- **Build script'i ya da prosedürel makrosu olan bir bağımlılık.** Birini çalıştırmak native
  çalıştırmadır ve ayrı bir adım olarak gelecek.
- **Yerel bir kütüphane, git'ten ya da başka bir registry'den bir crate** ve üyeleri olan bir
  workspace.
- **Bir bağımlılıkta `#![feature]`;** cargo rustc'ye `-Zallow-features=` ile boş listeyi geçirdiği
  için rustc bunu reddeder.
- **İndirme.** Rusterpret cargo'yu çevrimdışı çalıştırır; `cargo fetch` senin işin.
- **Arayüz açıkken sunulan klasörün içinde noktasız bir ilk adın altındaki önbellek klasörü,**
  örneğin macOS'te ev klasörü sunulduğunda `~/Library/Caches/rusterpret`: sunucu başlamaz ve
  `RUSTERPRET_CACHE` başka bir klasörü adlandırır.
- **Bir Mac'te bir proje.** İlk harici crate'e ait hiçbir şey orada çalışmadı.

### 0.1.15'teki hatalar ve öğrettikleri

- **Bir dosyayı okuyan aracın denetimi yerine dosyanın metninin denetimi.** İlk aday
  `cargo-features` ile başlayan ya da `git` adını veren satırları arıyordu. Cargo bir bayt sırası
  işaretini, tırnak içindeki bir anahtarı ve kaçışlı bir anahtarı da okur ve inceleme her iki
  denetimi de atlattı. Kural: bir güvenlik kararı, aracın kendisinin bildirdiğine ya da zorladığına
  dayanır, burada `-Zallow-features=`, `--frozen` ve `cargo check --unit-graph` planına; asla onun
  girdi biçiminin elle okunmasına dayanmaz.
- **Ağdan sonra etkili olan bir ağ koruması.** `--locked` kilit dosyasını cargo çözümledikten sonra
  karşılaştırır ve `cargo metadata` daha önce bir git kaynağını ve başka bir registry'nin dizinini
  indiriyordu. Kural: bir ağ koruması cargo'yu çevrimdışı tutan anahtardır ve testi bağlantıyı
  dinler.
- **Denetlenen ile derlenen farklı zamanlarda okunuyordu.** Grafik `cargo metadata` komutundan
  geliyordu ve `cargo check` `Cargo.toml` ile `Cargo.lock` dosyalarını yeniden okuyordu; arada
  arayüzün ya da çalışan bir sayfanın yazdığı bir manifest denetlenmeden derlenirdi. Sonuç da
  derlendiği baytlardan farklı baytların bir işareti altında saklanıyordu. Kural: denetlenen ile
  kullanılan aynı baytlardır, bir kez okunur ve saklanan bir sonucun anahtarı tam olarak bu
  baytlardan alınır.
- **Bir anahtara sahip olduğundan fazla kapsam yüklendi.** Plan, `-Zallow-features=` anahtarının bir
  yapılandırmanın `[unstable]` tablosunu da durdurmasını bekliyordu; kaynak, cargo'nun bu tabloyu
  bütünüyle okuduğunu ve yalnızca komut satırını ve manifestleri denetlediğini gösteriyor. Kural:
  bir anahtarı koruma olarak adlandırmadan önce kapsamı kaynakta okunur ve ulaşmadığı şey kapatılır
  ya da adlandırılır.
- **Başarısız olamayan bir yarış testi.** İlk yarış testi `[replace]` kullanıyordu ve hiçbir koruma
  olmadan cargo hiçbir şey derlemeden önce kendi panic'iyle duruyordu; bu yüzden test hiçbir şey
  kanıtlamıyordu. Arayüz açık bir test ayrıca kanıtını kaybediyordu, çünkü build script, arayüzün
  kaldırdığı bir ortam değişkeni üzerinden bildiriyordu. Kural: bir korumanın testi ancak korumasız
  bir derleme onu, korumanın karşı koruduğu etkiyle başarısız kıldıktan sonra sayılır ve kanıtı
  korumanın ortamında da kalır.
- **Bir aracın çıktısındaki bir yol, ajanın bir girdisidir.** `d5ff16a` yeniden yapımı, kopyaya
  paketin hedefleri için, `cargo metadata` komutunun adlandırdığı yollarda boş yer tutucular
  koyuyordu. Cargo bir hedefin yolunda baştaki bir `..` öğesini korur; bu yüzden arayüzün
  `[[bin]] path = "../../…"` ile yazdığı bir manifest, Rusterpret'in sunucunun kullanıcısının
  yazabildiği herhangi bir dosyayı boşaltmasına ya da oluşturmasına yol açıyordu; inceleme bunu bir
  vakayla buldu. Kopya artık yalnızca `Cargo.toml`, `Cargo.lock` ve sabit `src/lib.rs` yolunda boş
  bir dosya içerir ve içine yazılan her yolun düz adlardan oluştuğu denetlenir. Kural: ajanın
  dosyalarını okumuş bir aracın çıktısından gelen bir yol ajanın girdisi gibi ele alınır ve onu
  içeride tutan bir denetim olmadan asla yazılmaz ya da okunmaz.
- **Bir aracın mesajı, aracın okuduğundan alıntı yapar.** İlk yeniden yapım cargo'nun mesajını
  yanıta ve günlüğe aktarıyordu ve cargo bir yol bağımlılığının `Cargo.toml` dosyasını Rusterpret
  yolu reddedemeden önce okur; arayüzün yazdığı bir manifest böylece sunulan klasörün dışındaki bir
  dosyanın bir satırını gösteriyordu. Kural: arayüz açıkken, ajanın seçtiği yolları okumuş bir
  aracın çıktısı geliştiricinin bir dosyasına gider ve yanıt onun türünü adlandırır.
- **Bir ret, reddettiğini adlandırıyordu.** Bir build script'in reddi, paket sunulan klasörün
  dışındaki bir yoldan geldiğinde de paketi adlandırıyordu; `Cargo.lock` içinde bir ad ve sürüm
  tahmin etmiş bir program bunların doğrulandığını görüyordu. Kural: bir ret yalnızca soranın
  bilebileceğini adlandırır ve bir şeyin kaynağı, onun hakkında başka bir şey söylenmeden önce
  denetlenir.
- **İncelemedeki bir aday üzerinde başlatılan bir ölçüm.** 0.1.15'in ölçümü incelemeden önce başladı
  ve kodun yeniden yapımı onu sekiz dakika sonra geçersiz kıldı. Kural: bir sürümün ölçümü, kodunun
  incelemesinden sonra başlar.
- **Bir yardımcı betik ölçülen çalışma kopyasına yazdı.** `measure.py` çevresindeki sarmalayıcı onu
  çalışma kopyasından içe aktardı ve Python orada bir `__pycache__` klasörü bıraktı; `install`
  aşaması bunu commit edilmemiş değişiklikler olarak kaydetti ve aşama yeniden çalıştı. Kural:
  çalışma kopyasından bir betik yükleyen yardımcı betik `PYTHONDONTWRITEBYTECODE=1` ile çalışır ve
  çalışma kopyasının durumu, onu kaydeden bir çalıştırmadan önce incelenir.
- **İki kez bakan bir denetim komşusunu saldırı sandı.** Önbellek klasörünün başlangıç denetimi
  yolun var olan kısmını çözüyor, ardından hiçbir yere götürmeyen bir bağlantıyı tanımak için ilk
  eksik kısmın gerçekten eksik olup olmadığına bakıyordu. Klasörü iki bakış arasında oluşturan
  ikinci bir sunucu böyle bir bağlantı sanılıyor ve onun başlatması 2 çıkış koduyla ve bağlantılar
  hakkında bir tavsiyeyle bitiyordu. `testctl.py full` buna, her testin boş bir önbellek üzerinde
  başladığı yeni bir kopyada rastladı. Denetim artık ikinci bakışta kısım oradaysa yeniden bakar.
  Kural: dosya sistemine iki kez bakan bir denetim, olağan kullanımın onu arada değiştirmiş
  olabileceğini hesaba katar ve öyleyse bunu söyler.
- **Testler yalnızca hazırlanmış bir önbellek üzerinde çalışmıştı.** `quick`, önbellek klasörü
  standart kütüphaneyi içeren çalışma klasöründe çalışır; bu yüzden aday, boş bir önbellek üzerinde
  hiç başlamamış testlerle incelemeye ve ölçüme gitti ve `full` profilinin yeni kopyası bunu
  yaptıkları ilk yer oldu. Kural: bir aday incelemeye gitmeden önce testleri, ilk başlatmanın
  bulduğu gibi boş bir önbellek klasörüyle bir kez çalışır.
- **Testlerin bir yardımcısı başka testlerin hazırladıklarına yaslanıyor ve bir sunucunun
  yazdıklarını bağlıyordu.** Bir önbellek klasörünü seçilen bir yere koyan yardımcı, testlerin
  önbelleğinden sürümün ilk klasörünü kopyalıyordu. Boş bir önbellekte hiç klasör yoktu, başka bir
  hedefin standart kütüphanesiyle de host'un klasörünü alıyordu; böylece sunucu kütüphanesini testin
  oluşturduğu workspace'in altında hazırlıyor ve cargo bunu reddediyordu. Ayrıca paylaşılan
  önbelleğin bir sunucunun yazdığı dosyalarına, kilidine ve saklanan fonksiyonlarına sabit
  bağlantılar oluşturuyordu. Kural: bir test ihtiyaç duyduğunu kendisi hazırlar ve başka testlerle
  yalnızca hiçbir şeyin yazmadığını paylaşır.
- **Başlatma sırasında biten bir sunucu hiçbir şey söylemiyordu.** Testler sunucunun hata çıktısını
  kimseye vermiyordu; bu yüzden `full` içindeki başarısızlık "rusterpret ended during startup"
  diyordu ve nedeninin yeniden üretimle bulunması gerekti. Kural: bir program başlatan bir test onun
  çıktısını saklar ve başlatma başarısız olduğunda çıkış durumuyla birlikte gösterir.
- **Kendi turundan uzun yaşayan bir çalıştırma.** `testctl.py full`, ajanın bir çalışma turunun
  sonunda başlatıldı ve onunla birlikte, günlüklerinde üç başarısız testle bitti; yarım gün boyunca
  fark edilmedi. Aynısı daha önce, 2026-12-04 tarihinde bir ölçümün başına gelmişti. Kural: ajan,
  kendisine ait bir çalıştırma beklerken hiçbir turu bitirmez ve onu turun içinde bekler.
- **Denetim yolun nerede bittiğine bakıyordu, kullanılan ise yolun kendisiydi.** Başlangıç denetimi,
  önbellek klasörünün yolunun bağlantıları çözülmüş haliyle nereye götürdüğüne göre karar veriyor,
  önbellek ise sonra yazıldığı haliyle yol üzerinden kullanılıyordu. `RUSTERPRET_CACHE` sunulan
  klasörün görünür bir klasörü üzerinden yazıldığında, bir sayfa bu klasörü kenara çekip yerine
  başkasını koyuyor ve cargo'nun mesajı arayüzün okuduğu yere düşüyordu; inceleme bunu bir vakayla
  buldu. Artık yol denetimden sonra bir kez çözülür ve yalnızca bu yol kullanılır; bir programın
  değiştirebildiği kısımdan geçen yazılmış bir yol da reddedilir. Kural: bir denetimin çözdüğü şey,
  sonra kullanılan şeydir ve karşı tarafın yol üzerinde değiştirebildiği bir yol kabul edilmez.
- **Bir yer, aracın yazdığı haliyle karşılaştırılıyordu.** Sunulan klasörün dışındaki bir yol
  bağımlılığının reddi, manifestinin klasörünü cargo'nun adlandırdığı haliyle karşılaştırıyordu; bu
  yüzden dışarı götüren bir bağlantı üzerinden gelen bir bağımlılık içeride sayılıyor ve ret onun
  paketini adlandırıyordu. Kural: bir yol, bir sınırla karşılaştırılmadan önce çözülür.
- **README'nin bir cümlesi yalnızca bir an için geçerliydi.** Bir sayfanın oluşturduğu bir
  bağlantının klasörün içine götürmek zorunda olduğunu söylüyordu ve testler bunu bağlantının
  oluşturulduğu an için gösteriyordu; sonradan taşınan bir bağlantı dışarı götürebilir. Onun
  üzerinden her erişim reddedilir, ama cümle daha fazlasını söylüyordu. Kural: bir sınır hakkındaki
  bir cümle geçerli olduğu anı adlandırır ve bir test diğer anlardan sonraki durumu kaydeder.
- **Adım denetimi, sistemin gittiği yolu değil, yazıldığı haliyle parçaları izliyordu.** Önbellek
  klasörünün yazılmış yolunun denetimi, yazılmış her parçayı tek seferde çözüyor ve bu yüzden bir
  bağlantı ile götürdüğü yer arasındaki durakları görmüyordu: sunulan klasörün dışında olup görünür
  bir klasördeki bir bağlantıya götüren bir bağlantı geçiyordu ve görünür bağlantıyı değiştiren bir
  program, sonraki başlatmanın önbelleği nereye koyacağını seçiyordu. İnceleme bunu bir vakayla
  buldu. Denetim artık her bağlantıyı elle açar ve her durağa bakar. Kural: bir yolun denetimi, onu
  sistemin yaptığı gibi yürür; her seferinde bir ad ve bir bağlantı.

## 0.1.14 (2026-12-04)

0.1.14, README'nin en başına asistanlar için bir bölüm koyar: Codex'i ya da Claude Code'u
Rusterpret'i MCP sunucusu olarak kullanarak başlatan komutlar, tür hatası olan bir sayfa oluşturup
onu düzelten bir prompt ve iki istemcinin tam bu komutlar ve bu prompt ile bir Mac'te ne yaptığı.
Resmî MCP Registry için bir kayıt ve Claude Code için bir eklenti getirir; ayrıca bunlar üzerinde
çalışırken bulunan, programlar için arayüzün iki hatasını düzeltir: 0.1.2'den 0.1.13'e kadar MCP,
bir sayfayı çalıştıran araçları yalnızca okuyan araçlar olarak tanımlıyordu ve arayüzü açık bir
sunucu bir sayfa ya da dosya isteğini herhangi bir host adı altında yanıtlıyordu. 0.1.14, Linux'ta
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04) 0.1.13'ün üzerine geliştirildi ve test edildi; istemciler
sahibin MacBook'unda, bu sürümün kodunun 0.1.13'ün playground'u ona birleştirilmeden önceki hâliyle
çalıştı.

### Asistanlar için bir bölüm

README, "Codex veya Claude Code ile kullanmak" ile başlar. Her istemci için bir komut basar,

```console
$ codex -c 'mcp_servers.rusterpret={command="rusterpret",args=["mcp",".","--port","0"]}'
$ claude --mcp-config '{"mcpServers":{"rusterpret":{"command":"rusterpret","args":["mcp",".","--port","0"]}}}'
```

bu komutlar sunucuyu istemciye bir oturum için verir ve yapılandırmasına hiçbir şey yazmaz; ayrıca
bir prompt basar: `index.rs` dosyasını satır 2'de `let total: i32 = "42";` olacak şekilde yaz, `/`
adresini iste, tanılama mesajını göster, satırı `6 * 7` olarak değiştir, yeniden iste ve tarayıcı
için adresi söyle. Port 0'dır, yani sistem boş bir port seçer ve asistan adresi `about` aracından
alır. Sabit bir port bir kullanıcının makinesinde dolu olabilir; o zaman sunucu başlamaz.

Bir test, `the_steps_of_the_section_for_assistants_run_through_every_way`, prompt'un adımlarını
standart girdi üzerinden MCP, HTTP üzerinden MCP ve HTTP API ile, her durumdan sonra HTTP üzerinden
bir istekle yürütür ve son yanıtı yerel olarak derlenmiş sayfayla karşılaştırır. Bir başkası,
`the_commands_of_the_section_start_the_server_on_a_free_port`, iki komutu sabit tutar, sunucuyu
onların argümanlarıyla başlatır ve altı README'nin onları aynı biçimde bastığını denetler.

### Bir Mac'te Codex ve Claude Code

"Rusterpret Debugger" ajanı komutları ve prompt'u MacBook'ta (Mac17,6, Apple M5 Max, macOS 27.0.1)
elle, Codex CLI 0.174.0 ve Claude Code 2.1.336'nın etkileşimli arayüzünde, adayın bir derlemesiyle
çalıştırdı (`research/2026-12-04-clients/mac-acceptance.txt`). Programın yerinde duran kaydedici
portu 29480 olarak ayarladı, çünkü makine bu çalıştırmaya yalnızca sabit bir port aralığı tanıyordu.
Her istemci `index.rs` dosyasını yazdı, `index.rs:2:22` konumunda `error[E0308]: mismatched types`
ile 500 aldı, satır 2'yi değiştirdi, 200 aldı ve adresi söyledi; Chromium orada önce tanılama
mesajını, sonra "Total: 42" metnini gösterdi.

İstemcilerin sorduğu şeyler farklıdır ve bölüm bunu her biri için ayrı söyler:

- Codex, `write` ve `get` çağrılarının her birinden önce "Allow the rusterpret MCP server to run
  tool "write"?" diye sordu, `about` öncesinde sormadı. Sunucu başlarken klasörü kendi kabuğuyla,
  sormadan taradı.
- Claude Code, kullanıcısının ayarladığı izin moduna göre sorar. Otomatik modunda hiçbir şey
  sormadı. Bu çalıştırma için basılan komuta eklenen `--permission-mode default` ile beş çağrının
  her birinden önce, `about` dâhil, "Do you want to proceed?" diye sordu.

Boş bir önbellek klasörüyle araçlar istemcinin başlamasından 14.9 s sonra Codex'e, 12.1 s sonra
Claude Code'a ulaştı ve iki istemci de onları bekledi. İki istemci de `server/discover` ile açar ve
yanıt gelmediğinde ayrıca `initialize` gönderir. Codex 0.174.0 ardından sunucunun ilk sürecini
sonlandırdı ve ikinci bir süreç başlattı; bu süreç, birincinin hazırladığı kütüphaneyi hazır buldu.
Sunucunun her yanıtını, Linux'ta hazırlığın sürdüğü kadar, 15 s geri tutan bir modelde iki istemci
de bekledi ve Codex araçları ikinci sürecinden aldı. Linux'ta henüz hiçbir istemci çalışmadı.

Yayımlanmış 0.1.12, Codex 0.172.0 ve Claude Code 2.1.336 ile yapılan erken bir çalıştırma, boş
önbellekle aynı beklemeyi göstermişti (`research/2026-12-04-clients/mac-0.1.12-start.txt`). Bu
yüzden sunucunun başlatılması olduğu gibi kalır: standart kütüphane hazırlanmadan önce hiçbir şeye
yanıt vermez.

Bir çalışma kopyasından `--scope local` ile kurulan eklenti, Claude Code'a 11 aracı verdi. "Create a
page that greets a visitor by the name in the address" isteğine Claude Code
`pub fn run(name: Option<String>) -> String` yazdı, bir parametrenin sahip olabileceği türleri
adlandıran bulguyla 501 aldı, parametreyi `Option<&str>` olarak değiştirdi ve adresi söyledi;
Chromium orada "Hallo, Lena!" gösterdi. Sonrasında profil, öncekiyle aynı eklentileri ve
marketplace'leri listeledi.

Adayın Mac'teki testleri: 87 geçti, hiçbiri başarısız olmadı, 2 yok sayıldı ve 11 dışarıda
bırakıldı: bir çağrı ya da okuma sürerken bir klasörü değiştiren yedi test, arayüz açıkken bir
sayfanın sunulan klasörün sınırını aşmaya çalıştığı iki test ve sunucuyu sistemin seçtiği bir portta
başlatan, o makinenin izin vermediği iki test.

### Bir sayfayı çalıştıran araçlar dosyaları değiştirebilir

Bir sayfa sıradan Rust'tır ve sunulan klasörde dosya yazabilir, taşıyabilir ve silebilir. 0.1.2'den
0.1.13'e kadar MCP, bir sayfayı çalıştıran `run`, `get` ve `evaluate` araçlarını `readOnlyHint` true
ve `destructiveHint` false ile işaretliyordu, çünkü ipuçları işlemin kendisinin dosyaları değiştirip
değiştirmediğinden çıkarılıyordu. Bir istemci bir kişiye sorup sormayacağına bu ipuçlarına göre
karar verir: 0.1.12 ile Codex `get` aracını sormadan çalıştırdı. Bu üç araç artık `readOnlyHint`
false ve `destructiveHint` true der ve `GET /.rusterpret/api` onları `runs_pages` ile listeler. HTTP
API'sindeki bir işlemin `GET` kabul edip etmediği hâlâ kendisinin ne yaptığına bağlıdır
(`changes_files`); yani bir betik için hiçbir şey değişmez. Her araç `openWorldHint` false der,
çünkü bir sayfa başka hiçbir bilgisayara ulaşamaz: `TcpStream`, `UdpSocket` ve bir adın çözümlenmesi
isteği 501 ile bitirir. `tools_say_that_running_a_page_can_change_files`, `get` üzerinden bir dosya
yazıp silen bir sayfayı, üç ağ çağrısının 501 yanıtını ve ipuçlarını MCP'nin iki yolu üzerinden ve
HTTP API'sinin listesinde gösterir.

### Arayüzü açık bir sunucu yalnızca kendi adlarına yanıt verir

0.1.13'e kadar bir isteğin gönderildiği adı yalnızca arayüz ve formlar denetliyordu. Bir sayfa ya da
adı nokta ile başlamayan herhangi bir dosya için bir `GET`, `Host` başlığındaki her ad altında
yanıtlanıyordu (`research/2026-12-04-clients/tower/expose/result.txt`). Bir asistanın ya da
eklentinin bir portla başlattığı sunucu, kimsenin yayımlamayı seçmediği bir klasörü sunar; kendi adı
`127.0.0.1` adresine götürülecek şekilde ayarlanmış bir web sayfası da o adı gönderir. Artık arayüzü
açık bir sunucu, `--api` ya da `rusterpret mcp --port` ile, ağdan gelen bir isteği ancak `Host`
başlığı sunucunun portuyla birlikte `127.0.0.1` ya da `localhost` ise veya `--host` ile verilmiş bir
adsa yanıtlar; ad, playground'un yaptığı gibi başlığın tamamıyla karşılaştırılır. Diğer her istek,
sorduğu adla ve buna izin verecek seçenekle birlikte 403 alır. Bir tarayıcıya karşı denenmedi.
Arayüz olmadan `rusterpret serve` eskisi gibi her ada yanıt verir, çünkü orada bir geliştirici kendi
sitesini, bir tünel üzerinden de, sunar. Arayüzün kendisi `--host` ile de hâlâ yalnızca `127.0.0.1`
ve `localhost` adlarına yanıt verir. İşlemler sayfalara ağ olmadan ulaşır ve etkilenmez.
`a_server_with_the_interface_answers_only_its_own_names` bunu bir dosya ve bir sayfa için, `--host`
ile ve olmadan, `rusterpret mcp --port` üzerinden ve `--api` ile gösterir; ayrıca `serve`
davranışının değişmediğini de gösterir.

### MCP Registry için bir kayıt

Kök klasördeki `server.json`, Rusterpret'in resmî MCP Registry için kaydıdır,
`io.github.LEVOGNE/rusterpret`: crates.io'da `cargo` türünde, `rusterpret mcp <folder> --port 0`
başlatan bir paket. Registry, kaydı crate'e crates.io'nun gösterdiği README'deki
`mcp-name: io.github.LEVOGNE/rusterpret` satırıyla bağlar; README bu satırı artık altı dilde taşır.
Registry'nin kaynak kodunda `0a04a16` commit'inde okunan denetimi, adın hemen ardından hiçbir harf,
rakam, `.`, `_`, `/` ya da `-` gelmemesini ister; bu yüzden satır kendi başına kod olarak durur.
Port iki konumsal argümandır, çünkü şema adlandırılmış bir argümanı `--flag={value}` olarak tanımlar
ve `rusterpret` `--port=8787` kabul etmez. `server.json`, adını verdiği 2025-12-11 şemasına karşı
`jsonschema` 4.25.1 ile ve Registry'nin `mcp-publisher validate` 1.8.21 aracıyla denetlendi: hata
yok. `registry_entry_and_plugin_stay_in_step`, adını, iki sürümü, paketi, depoyu ve altı README'deki
satırı `Cargo.toml` ile uyumlu tutar ve sunucuyu tam olarak onun argümanlarıyla başlatır. Hiçbir şey
gönderilmedi: bir kayıt yayımlanmış bir sürümü tanımlar ve Registry'de oturumu sahip açar.

### Claude Code için bir eklenti

`claude-plugin/`, Claude Code ve Anthropic'in dizini için bir eklenti içerir;
`.claude-plugin/marketplace.json` da depoyu onun için bir marketplace yapar. Eklenti, Claude Code'un
çalıştığı klasör üzerinde `--port 0` ile `rusterpret mcp` başlatır, hiçbir şey sormaz ve bir
asistanı `about`, `pages`, `write` ve `get` üzerinden yönlendiren bir skill içerir. Hiçbir program
içermez, bu yüzden `rusterpret` `PATH` üzerinde olmalıdır. Anthropic'in dizini yerel bir sunucuyu
yalnızca böyle bir eklentinin içinde, bir GitHub deposunun bir klasöründen okunmuş olarak kabul
eder. `claude plugin validate`, eklenti ve marketplace için Linux'ta Claude Code 2.1.332 ve Mac'te
2.1.336 ile geçti. Aynı test eklentinin adını, sürümünü, deposunu ve lisansını `Cargo.toml` ile
uyumlu tutar ve sunucuyu onun argümanlarıyla başlatır. OpenAI için hiçbir şey yapılmadı: masaüstü
için bir eklenti programın paketin içinde olmasını ister ve Rusterpret'in taşınabilen bir programı
yoktur.

### Testler

111 test, 0.1.13'tekinden beş fazla: yukarıda adı geçen beş test.
`command_line_rejects_bad_invocations` ayrıca `--host` seçeneğini arayüz olmadan, değersiz, boş ve
bir boşlukla denetler. Bölümün sayfası `tests/programs/total.rs` dosyasıdır ve test programına yerel
olarak derlenir.

- **Bir oturumun en uzun ömrünün testi,** yayımlanmış 0.1.13'ün yeni bir klonunda `cargo test`'in
  altı çalıştırmasından birinde başarısız oldu. Yanında 64 kabuk döngüsü çalışırken, 2 saniyelik
  ömrü olan bir oturumun ilk önizlemesi 2 saniyeden uzun sürdü ve oturum, olması gerektiği gibi, bu
  sırada 500 ve "the session has ended" ile sona erdi. Bu şekilde 0.1.13'ün testi 64 kezin 64'ünde
  başarısız oldu, yenisi 64 kezin 64'ünde geçti, bunların 24'ü son biçimindeydi. Test bu yanıtı ya
  da sona ermiş bir önizlemenin 404'ünü artık yalnızca önizleme ömrün tamamını aldıysa kabul eder ve
  sonu iki taraftan sınırlar: oturum istendikten sonraki 2 saniyeden önce değil, açıldıktan sonraki
  3.5 saniyeden geç değil. Denetim için yapılmış, bir oturumu ömrünün yarısında ve iki katında
  sonlandıran iki sunucuya karşı 0.1.13'ün testi 6 çalıştırmanın 6'sında geçti, yenisi 6
  çalıştırmanın 6'sında başarısız oldu. Başarısız olan bir test artık başlattığı sunucunun log'unun
  tamamını yazdırır.
  `src/` değişmedi (`research/2026-12-04-playground/lifetime/`).

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile 2026-12-04 tarihinde 18:27 ila 18:55 arasında,
0.1.1'den 0.1.13'e kadarki sayılarla makinenin aynı başlatılmasından sonra, programı sürüm numarası
dışında yayımlanan program olan `9311720` commit'inde, 0.40 ila 2.30 arası bir yükte ve tutulan
çalıştırmalarda başka süreçlerin 0.02 ila 0.06 arası işlemcisiyle ölçüldü. Benchmark, ilk
başlatmalar ve `pause` ile `pages` aşamaları crates.io'dan kurulan `rusterpret` 0.1.13'e karşı
dönüşümlü çalıştı. Sayılar yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) içinde, ham çıktı
`research/2026-12-04-clients/measure/` içindedir.

- **Sayfalar 0.1.13'teki gibi yanıt verir.** Benchmark'ın her satırı 0.1.13'ün aralığıyla örtüştü,
  yalnızca `fib(27)` 0.02 ila 0.28 ms daha düşük kaldı; `waiting.rs` ve `details.rs` her
  çalıştırmada aynı adımlarla daha hızlı yanıt verdi. Yorumlayıcı değişmedi ve nedeni incelenmedi.
- **`Host` başlığının karşılaştırmasıyla arayüzün dört yolu:** bir değişiklikten sonraki ilk istek
  küçük sayfa için 6.66 ila 7.49 ms, büyük sayfa için 36.46 ila 37.78 ms sürdü ve her satır
  0.1.13'ün aralığıyla örtüştü ya da onun altında kaldı. Değişmemiş bir sayfa için üç çalıştırmanın
  ilki bir `GET` ve HTTP üzerinden MCP için medyanda 0.066 ms'ye kadar daha yüksekti.
- **Linux'ta sıfırdan bir kurulum** tek seferlik kurulum için 43.9 ila 44.7 saniye sürdü, yoğun bir
  makinedeki 0.1.13'ün 52.2 ila 62.2 saniyesine karşı; ilk başlatma 13.9 ila 14.4 s sürdü. 0.1.13
  ile dönüşümlü yapılan ilk başlatmalar örtüşür: 14.61 ila 14.77 s yerine 14.32 ila 14.89 s.
- **Program 6,432 bayt daha büyüktür,** kurulu 0.1.13'ün 1,727,488 baytına karşı 1,733,920 bayt.

### 0.1.14'ün doğrulanması

- `tests/acceptance.rs` içinde 111 test var, hepsi Linux'ta; ayrıca orada yok sayılan ve
  `measure.py`'ın çalıştırdığı 2 test: benchmark ve dayanıklılık çalıştırması. Bunların 110'u gerçek
  programı başlatır ve onunla HTTP üzerinden, standart girdisi üzerinden ya da bir playground
  üzerinden konuşur, biri altı dili ve kurulum betiğini uyumlu tutar.
- Yeni testler 0.1.13'ün koduna karşı çalıştırıldı: onun `src/` klasörü, bu sürümün testleriyle
  birlikte `593c101` commit'inin bir kopyasında
  (`research/2026-12-04-clients/tests-against-0.1.13.txt`). İpuçlarının testi başarısız oldu, çünkü
  0.1.13 `run` aracını yalnızca okuyan olarak işaretler. Bölümün komutlarının testi başarısız oldu,
  çünkü 0.1.13 `rebound.example` için gelen bir isteğe 200 ve sayfayla yanıt verdi. Host kuralının
  testi kurala ulaşmadan başarısız oldu, çünkü 0.1.13 `mcp` için `--host` seçeneğini tanımaz.
  Registry kaydının ve eklentinin testi, bölümün adımlarının testi ve
  `command_line_rejects_bad_invocations` orada geçti.
- Bölümün sahibin MacBook'undaki kabulü yukarıda anlatılmıştır
  (`research/2026-12-04-clients/mac-acceptance.txt`). Kodu ve testleri `62d6de6` ile aynı olan
  `45d925e` derlemesiyle yapıldı; 0.1.13'ün playground'u dala ondan sonra katıldı.
- `e033f8b`, asistanlar için bölümü 0.1.13'ün playground'uyla birleştiren sürüm adayı: yalnızca
  Linux'ta, `quick` ve `full` içinde. Mac'teki denetimi yapılmadı, çünkü denetim makinesi
  kullanılamıyordu. Mac'te iki parça ayrı ayrı denetlendi: bölüm yukarıdaki `45d925e` üzerinde,
  playground'un kodu ise 0.1.13'ün kodu olan `aa1e014` üzerinde. Bir oturumun en uzun ömrünün testi
  Mac'te henüz çalışmadı. 0.1.13 ve 0.1.14'ün Mac'te bir kullanıcının kurduğu gibi denetlenmesi
  sırada; sonucu daha sonraki bir sürüme girecek.
- `uv run --no-project testctl.py full`, `e033f8b` commit'inin yalıtılmış bir kopyasında,
  `RUSTERPRET_REFERENCE` ayarlı olarak geçti. Çalıştırılanlar: programın, fuzz paketinin ve konuğun
  paketinin biçim ve lint denetimi, 111 test, macOS'in standart kütüphanesi Linux'ta yorumlanarak
  aynı testler (110 geçti, biri nedeniyle dışarıda bırakıldı), Node içindeki sayfa testi (40
  denetim), MCP için resmi TypeScript istemcisiyle denetim (her taşıma üzerinden 33 denetim), yeni
  tohum 1796408727 ve 20,000 turla derin rastgele çalıştırma, dört hedefin her biri için üç dakika
  fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan
  alınan: hiçbir şey. Atlanan: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomik ya da
  `UnsafeCell` bulmadı. Eksik: hiçbir şey. Kurulu bir zamanlama yok ve çalıştırma bunu söylüyor.
- Ölçümler `measure.py` ile 18:27 ila 18:55 arasında, yukarıda anlatıldığı gibi yapıldı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun söylediği sonucu verdi. Linux makinesinde tekrarlanmayanlar: bir sayfanın tarayıcıda
  açılması, çünkü o makinede bunun için tarayıcı yok, ve bölümün iki komutu, çünkü orada iki
  istemcinin de oturumu yok.
- Çalıştırılmayanlar: Linux'ta bir istemci, standart kütüphanenin aynı anda iki hazırlığı,
  GitHub'dan kurulan eklenti, bir dizine başvuru, Mac'te ise yukarıda adı geçen ve Linux'ta çalışan
  11 test.

### 0.1.14'ün yayını

2026-12-04 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.14` etiketli `72ba3d5` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.14 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı (`research/2026-12-04-clients/publication/`):

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.14'ü crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 10.5 saniye, derleme 9.3 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 14.7 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Kurulan komut 1,733,984 bayttır, checkout içindeki derlemeden 88 bayt fazla. Bu konu incelenmedi.
- Asistanlar için bölümün adımları, kurulan komutla, standart girdisi üzerinden: boş bir klasörde, o ilk başlatmanın önbelleğiyle `rusterpret mcp . --port 0`. `initialize` isteğine hemen 0.1.14 olarak yanıt verdi ve 11 aracı listeledi; `run`, `get` ve `evaluate` yalnızca okumayanlar arasındaydı, `about` ise sistemin seçtiği bir porttaki bir adresi bildirdi. `index.rs` dosyasının `let total: i32 = "42";` ile `write` edilmesinden sonra `/` için `get`, `index.rs:2:22` konumunda `error[E0308]: mismatched types` ile 500 yanıtını verdi; HTTP üzerinden bir istek de aynısını aldı. Düzeltilmiş `write` sonrasında ikisi de `<h1>Rusterpret</h1><p>Total: 42</p>` ile 200 yanıtını verdi, `Host: rebound.example` içeren bir istek ise 403 aldı.
- Bir güncelleme: `rusterpret` 0.1.13'ü içeren bir dizin için çalıştırılan aynı satır, onu 9.6 saniyede 0.1.14 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 14.9 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.13'ün klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ev dizini ve asgari bir ortamla canlandırılarak: aynı satır rustup 1.29.3'ü, ardından standart kütüphanenin kaynaklarıyla birlikte araç zincirini (1.5 GB) kurdu, rustup bunu varsayılan yaptı, sonra `rusterpret` 0.1.14 kuruldu. Toplam 29.3 saniye, derleme için 9.3 saniye. rustup'ın kurucusu ev dizininin kullanıcınınki olmadığını yine bildirdi ve devam etti. O ev dizininde açılan yeni bir bash `rusterpret` komutunu buldu; ilk başlatılışı 14.6 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.14` etiketli `72ba3d5` üzerindeki yeni bir klonu: kurulan komut onun `examples/vorgaenge/` klasörünü `/vorgaenge?status=offen` için A-101 ve A-103 ile sundu, `cargo test` ise ilk çalıştırmasında 111 geçen ve 2 yok sayılan testle, 87.3 saniyede geçti; bir oturumun en uzun ömrünün testi de bunlar arasındaydı. Bir kez çalıştı.
- MCP Registry için kayıt gönderilmeden önce: crates.io'nun 0.1.14 için oluşturduğu README, `mcp-name: io.github.LEVOGNE/rusterpret` satırını bir kez ve ardından `<` ile içeriyor; `mcp-publisher validate` 1.8.21 de `v0.1.14` etiketinin `server.json` dosyasını geçerli buldu. Hiçbir şey gönderilmedi.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.14'te henüz desteklenmeyenler

0.1.13 için listelenen her şey geçerliliğini korur. Ayrıca:

- **Bir ajan, bir parametrenin sahip olabileceği türleri ancak bir 501'den öğrenir.** MCP'nin
  yönergeleri, `new-page` prompt'u ve araçların açıklamaları onları adlandırmaz.
- **Başka bir sürecin hazırlığını bekleyen bir başlatma sınırsız bekler** ve kilidi alana kadar
  log'una hiçbir şey yazmaz.
- **Linux'ta henüz hiçbir istemci çalışmadı;** orada hazırlık yaklaşık 15 s sürer ve Mac'te Codex
  0.174.0 ilk sürecini `initialize` mesajından 2.7 s sonra sonlandırdı.
- **Eklenti GitHub'dan ya da Cowork'te kurulmadı** ve hiçbir dizine bir şey gönderilmedi.
- **Bir Mac'te** yukarıdaki on bir test çalışmadı ve macOS'un seçtiği bir port denenmedi.

### 0.1.14'teki hatalar ve öğrettikleri

- **Bir ipucu işlemi tanımladı, neye yol açtığını değil.** 0.1.2'den beri `readOnlyHint`, kendisi
  hiçbir dosya yazmayan her işlem için true idi; yazabilen bir sayfayı çalıştıran `run`, `get` ve
  `evaluate` için de. Bir istemci ipucuna göre karar verip `get` aracını bir kişiye sormadan
  çalıştırana kadar hiçbir şey bunu göstermedi. Kural: bir istemci için ipucu, çalıştırdığı kod
  dâhil, bir çağrının neye yol açabileceğini söyler ve gerçek bir istemciyle denetlenir.
- **Adın denetimi arayüzü ve formları korudu, gerisini korumadı.** Arayüz 0.1.2 ile geldiğinden
  beri, arayüzü açık bir sunucunun sıradan istekleri her ad altında yanıtlandı. Bu, Registry ve
  eklenti için varsayılan bir port düşünüldüğünde ortaya çıktı: bir varsayılan, klasörü porta ulaşan
  herkese açardı. Kural: bir varsayılan kimsenin seçmediği bir şeyi açmadan önce, ona kimin, hangi
  adla ve her giriş yolundan ulaşabileceği denetlenir.
- **Bir istemci hakkında, istemci çalışmadan önce yazılmış bir cümle.** Bölümün ilk taslağı
  okuyucudan, sorulduğunda yazma işlemlerine izin vermesini istiyordu. Claude Code otomatik modunda
  hiçbir şey sormadı. Kural: bir istemcinin ne yaptığı yalnızca o istemcinin kaydedilmiş bir
  çalıştırmasından, çalıştığı modda ve her istemci için ayrı yazılır.
- **Başkaları için basılan bir komutta sabit bir port.** Taslak 8787 kullanıyordu; bu port dolu
  olabilir ve kabul testinin makinesi ona izin vermiyordu. Kural: başkaları için basılan bir komut
  makinenin hiçbir sabit kaynağını almaz.
- **Yavaş bir başlangıcın tek bir mesajı geri tutan modeli.** İlk model yalnızca `initialize`
  yanıtını geciktiriyordu; Claude Code ise `server/discover` ile açar, bu yüzden hiçbir gecikme
  görmedi. Kural: yavaş bir sunucunun modeli, istemcinin ilk mesajından itibaren her yanıtı,
  istemcinin başlattığı her süreç üzerinde geri tutar.
- **Kullanımdaki bir profilden alınan kayıtlar o profili taşır.** Kabul testinin dosyaları sahibin
  Claude Code profilinden geliyordu ve profilin kendi yönergeleri asistanın yanıtında, sayfanın
  kaynağında ve HTML'inde ve resminde görünüyordu. Adlar ve yollar için yapılan bir arama bunu
  bulmadı. Kural: kullanımdaki bir profilden alınan bir kayıt, depoya girmeden önce yalnızca adlar
  için aranmaz, gösterdiği şey için okunur.
- **Yalnızca sınıra ulaşıldığını denetleyen bir zaman sınırı testi.** Bir oturumun en uzun ömrünün
  testi, oturumun sona erdiğini bildiren satırı bekliyor ve oturumun gittiğini denetliyordu. Ne
  zaman sona erdiğini denetlemiyordu; bu yüzden bir oturumu ömrünün yarısında ya da iki katında
  sonlandıran sunucular testi geçti; üstelik ilk önizlemeyi ömür içinde bekliyordu, ki yoğun bir
  makine bunu sağlamaz. Kural: bir zaman sınırı testi olayın anını iki taraftan sınırlar ve sınır
  işlerken sınırın izin verdiği her yanıtı kabul eder.

## 0.1.13 (2026-12-04)

0.1.13 playground'u getiriyor: `rusterpret playground`, `index.rs` için bir düzenleyici, bir
önizleme ve derleyicinin tanısını içeren bir sayfa sunar ve her ziyaretçiye kendi oturumunu verir.
Proje sahibi bunu 2026-12-04'te, açık olan diğer tüm siparişlerden önce, bir bağlantının ulaştığı
bir playground olarak sipariş etti. Bu sürüm, o siparişin bugün doğru olduğu gösterilebilen
kısmıdır: playground, onu başlatan kişinin makinesinde. Yalnızca `127.0.0.1` üzerinde dinler,
işletim sistemi hiçbir oturumu diğerinden ayırmaz ve **herkese açık bir playground da, bir bağlantı
da yoktur**. Her oturum için bir sanal makine yazıldı ve hiç çalışmadı, çünkü Linux test makinesi
sanal makine başlatamıyor. Linux'ta geliştirildi ve test
edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Playground

```console
$ rusterpret playground
rusterpret 0.1.13 playground, at most 8 sessions, each ends after 600 s without use, after 3600 s at the latest and when a call to it takes longer than 120 s, kept in /tmp/rusterpret-playground-8787
http://127.0.0.1:8787/
previews at http://127.0.0.1:41873/.rusterpret/preview/
isolation: none. Every session is a process of this user, so this is for development only
```

Bu adresteki sayfada solda `index.rs` kaynağı, sağda önizleme vardır. **Save** ya da Ctrl+S
(Mac'te Cmd+S) dosyayı yazar ve önizlemeyi yeniden yükler. Derlenmeyen, Rusterpret'ın
çalıştıramadığı bir şeye ulaşan ya da çalışma zamanında başarısız olan bir sayfa, önizlemenin
yerinde, dört başlıktan birinin altında sunucunun verdiği yanıtı gösterir. **Reset** bir kez sorar,
sonra oturumu sona erdirir ve yeni bir oturum başlatır. Sona ermiş bir oturum bir sonraki
kaydetmede, ziyaretçinin ekranındaki kaynakla değiştirilir ve sayfa, oturumun sona ermiş olduğunu
ve kaydedilmiş olanın gittiğini söyler. Bir neden söylemez, çünkü yalnızca oturumun artık olmadığını
öğrenir; nedeni playground kendi günlüğüne yazar.

Bir oturumun başladığı sayfa `examples/playground/index.rs` dosyasıdır: her biri bir form
üzerinden onu tamamlanmış olarak işaretleyen bir düğmeye sahip, oturumun bir dosyasında tutulan üç
iş. Düğmenin etiketi sayfanın bir sabitidir. Bir test ve README, 2026-12-04 siparişini bununla
adım adım izler: bir oturumda kapatılan bir iş, etiket değiştirilip kaydedildiğinde kapalı kalır ve
ikinci bir ziyaretçi hiçbir şey kapatılmamış olarak başlar.

Sayfa, proje sahibinin her projesinin başladığı dosyalardan kurulmuştur ve dışarıdan hiçbir şey
getirmez: ne bir kütüphane, ne bir yazı tipi, ne de başka bir makineye bir istek. Betiği ve stil
sayfası bu sayfanın kullandığı kadarına indirildi.

### Bir oturum kendi başına bir Rusterpret'tır

- **Bir oturum bir süreçtir: kendi klasörü üzerinde `rusterpret mcp`.** Playground onu başlatır ve
  işlemlerini standart girdi ve çıktısı üzerinden `tools/call` ile çağırır. Diğer seçenek, her
  oturum için bir portu ve bir token'ı olan bir sunucuydu. Standart girdi ikisine de ihtiyaç duymaz,
  oturum playground sona erdiğinde sona erer, çünkü girdisi kapanır, ve playground'dan bir oturuma
  geçen şey bir çift bayt akışıdır. Bir alt süreç böyle bir çifttir, bir sanal makineye giden bir
  bağlantı da öyle; bu yüzden aynı kod ikisiyle de konuşur. Bir oturum aynı anda bir çağrıyı
  yanıtlar.
- **Playground her yanıtı kendisi kurar.** Bir oturumdan veri alır, bir işlemin sonucunu, asla
  hazır bir yanıt almaz. Durumu, gövdeyi, yalnızca sunucunun kendisinin kullandığı listede bulunan
  bir medya türünü ve adıyla yedi başlığı iletir: `Location`, `Allow` ve beş `X-Rusterpret-`
  başlığı. Bir `Location`, yalnızca oturum üzerinde bir yolsa, önüne önizlemenin öneki konarak
  iletilir. Birinin ele geçirdiği bir oturum bu yüzden düzenleyicinin adresine kendi seçtiği bir
  başlığı ya da bir betiği gönderemez.
- **Bir ziyaretçi, bir başlıktaki bir token'dır.** `POST /.rusterpret/playground/session` bir
  oturum açar ve sistemin rastgelelik kaynağından 16 bayt olan token'ını döndürür;
  `POST /.rusterpret/playground/reset` onu sona erdirir ve yeni bir oturum açar. Sayfa token'ı
  sekmesinin oturum depolamasında tutar ve `Authorization: Bearer` olarak gönderir. Çerez yoktur,
  bu yüzden hiçbir istek bir oturumu onu bilmeden taşımaz ve ikinci bir sekme ikinci bir
  ziyaretçidir.
- **Bir oturumun işlemleri, var olan arayüzdür.** Token ile `/.rusterpret/api/<operation>`, bir
  sunucunun HTTP API'si gibi, aynı on bir işlemle, argümanlarla, sonuçlarla ve hata türleriyle
  yanıt verir; `/.rusterpret/mcp` de oturum için HTTP üzerinden MCP konuşur. Playground'un sayfası
  `read`, `write` ve `describe` işlemlerini bu yoldan kullanır ve kendine ait bir girişi yoktur.
  Programın içinde MCP sunucusu artık bir sunucu tutmuyor: bir işlemi yanıtlayan ve sunulan klasörü
  adlandıran bir şey tutuyor; bir sunucu da bir oturum da böyle birer şeydir.

### Önizleme

- **Bir önizleme, token ile değil, kendine ait bir anahtarla adlandırılır:**
  `/.rusterpret/preview/<key>/<address of the page>`. Bir önizlemenin adresini bir günlükte ya da
  bir `Referer` içinde gören kişi oturuma sahip olmaz. Playground'un günlüğü bir anahtarın dört
  karakterini gösterir.
- **Bir önizlemenin her yanıtı sandbox içindedir.** Yanıt
  `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'` ve düzenleyiciyi
  adlandıran bir `frame-ancestors` taşır; sayfanın çerçevesinde de aynı `sandbox` vardır. Tarayıcı
  böyle bir belgeye, hangi adresten gelirse gelsin, kendine ait bir köken verir; bu yüzden bir
  ziyaretçinin sayfasındaki betik, token'ın bulunduğu düzenleyicinin depolamasını okuyamaz.
  Önizlemelerin portunun her yanıtı bunu taşır; önizlemelerin dışındaki bir 404 ve okunamayan bir
  isteğe verilen yanıt da, örneğin 64 KiB'tan büyük bir form (413) ya da fazla büyük bir başlık
  (431). Tek adreste ise istek satırı ulaştığı ölçüde `/.rusterpret/preview/` altındaki bir yol bunu
  alır.
- **İki köken ya da tek adres.** Varsayılan olarak önizlemeler ikinci bir porttan, ikinci bir
  kökenden gelir: düzenleyicinin portu hiçbir önizlemeyi yanıtlamaz, önizlemelerin portu da başka
  hiçbir şeyi yanıtlamaz. `--one-address` ikisini tek bir portta sunar; bu, yalnızca tek port sunan
  bir yer içindir. O zaman bir önizlemeyi düzenleyiciden yalnızca sandbox ayırır ve playground
  bunu başlarken söyler.
- **Bir önizlemedeki sayfa göreli bağlantı verir.** Önizleme bir önekin altında durur, bu yüzden
  `href="/x"` onun dışına çıkar ve 404 alır. Playground bir `Location` değerini yeniden yazar,
  gövdede ise hiçbir şeyi. Her oturum için bir ana makine adı, bir sayfanın dilediği gibi bağlantı
  vermesine izin verirdi. Bu bir joker ad ve sertifika gerektirir ve bir barındırıcıyla birlikte
  kararlaştırılır.

### Kime ve ne kadar süre yanıt verilir

- **Playground `127.0.0.1` üzerinde dinler ve başka bir adres için seçeneği yoktur.** `Host`,
  portuyla birlikte `127.0.0.1` ya da `localhost` olmalı veya aynı makinedeki bir proxy için
  düşünülmüş, `--host` ile verilmiş bir ad olmalıdır. Başka bir ad 403 ve `--host` seçeneğini anan
  bir cümle alır.
- **Bir oturumu açan, sıfırlayan ya da kullanan bir istek yabancı bir köken adlandırmaz:** hiç
  `Origin` yok, bilinen adlardan biri ya da tarayıcının kendisi isteğin aynı kökenden olduğunu
  söylediğinde (`Sec-Fetch-Site: same-origin`) herhangi bir köken; `Host` başlığını yeniden yazan
  bir proxy'nin ziyaretçinin yazdığı adresten geriye bıraktığı budur. `cross-site` ve `same-site`
  reddedilir. Bir önizleme yalnızca anahtarıyla yanıtlanır, çünkü sandbox içindeki bir belgenin
  adlandıracak bir kökeni yoktur.
- **Sınırlar:** aynı anda 8 oturum (`--sessions`); bunların ötesindeki bir ziyaretçi `busy`
  türüyle 503 alır. Bir oturum 600 saniye kullanılmadığında (`--idle`), her durumda 3,600 saniye
  sonra (`--lifetime`) ve kendisine yapılan bir çağrı 120 saniyeden uzun sürdüğünde
  (`--call-limit`) sona erer; bu süre, bir analizin ve bir kilit beklemesinin birlikte
  sürebileceğinden fazladır. Bir oturumu sona erdirmek için playground sürecini öldürür, ona olan
  bağlantıyı kendisi kapatır ve klasörünü siler; bu yüzden kendi ucunu açık tutan bir oturum bir
  isteği bekletemez. Oturumları tek bir iş parçacığı sona erdirir. Bu iş parçacığı bildiği en
  erken son tarihe kadar ve asla çağrı sınırından uzun olmamak üzere uyur; böylece o uyurken
  başlayan bir çağrı kendi son tarihinde sona erdirilir.
- **Bir oturumun içinde bir isteğin ve bir analizin sınırları geçerlidir,** arayüzü açık her
  Rusterpret'ta olduğu gibi: bir çalışma için 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB yığın ve
  64 MiB heap, bir analiz için 30 saniye, yalnızca oturum klasörünün altındaki dosyalar, derleyici
  için boş bir ortam. Bir test, ikinci bir ziyaretçi ve dışarıda bir dosya varken bir ziyaretçinin
  sayfasına dışarı çıkmaya yönelik on bir girişim yazar: dışarıdaki bir dosya ve komşunun kaynağı,
  her biri derleme ve çalışma zamanında, dışarıdaki bir modül, dışarı çıkan bir bağlantı, derleme ve
  çalışma zamanında ortam, giden bir bağlantı, sonu olmayan bir döngü ve sonu olmayan bellek. On
  tanesi, `--api` ile çalışan bir sunucuda aldıkları durum ve hata türüyle yanıtlanır,
  `option_env!("HOME")` hiçbir şey bulmaz; ardından iki oturum da dokunulmamış örneği gösterir ve
  dışarıdaki dosya değişmemiştir.

### Yazılmış ve çalışmamış sınır

Sipariş, bir bağlantının arkasındaki bir playground'un neye ihtiyaç duyduğunu adlandırır: işletim
sistemi tarafından yalıtım, hazırlanmış ve salt okunur bir çalışma ortamı, bellekte bir oturum,
sınırlı kaynaklar ve giden ağın olmaması. Yukarıdaki denetimler bunların hiçbiri değildir. Senin
için sayfa yazan bir programın, ona göstermediğin şeyi okuyamaması için yapıldılar; yorumlayıcıdaki
ya da derleyicinin ön ucundaki bir hata, playground'u başlatan kullanıcının haklarıyla işleyen bir
hata olurdu. Bir sayfanın analizi süre bakımından sınırlıdır, başka hiçbir bakımdan değil.

Bu yüzden ikinci bir sınır yazıldı. `--machine`, `--kernel` ve `--image` ile, ayrıca `--memory` ve
`--processors` ile, her oturum bir sanal makinedir: playground Firecracker için çekirdeği, salt
okunur kök aygıt olarak görüntüyü, belleğin boyutunu, işlemci sayısını, bir vsock aygıtını ve hiç
ağ aygıtı içermeyen bir plan yazar, her oturum için `--no-api` ve bu planla bir Firecracker başlatır
ve makinenin Unix soketine bağlanıp `CONNECT 1024` göndererek oturuma ulaşır. Arayüzü Firecracker
1.18.0 belgelerinde okundu, bellekten yazılmadı. Konukta 79 satırlık bir ilk süreç (`guest/`;
`vsock` ve `nix` crate'lerini kullanan kendine ait bir paket, çünkü standart kütüphanede ne vsock
soketi ne de `mount` var) `/proc` ile her biri 64 MiB olan iki bellek içi dosya sistemini bağlar,
tek bağlantıyı bekler ve onu, hakları olmayan bir kullanıcı olarak, `rusterpret mcp` sürecine
standart girdi ve çıktısı olarak verir. Oturum sona erdiğinde makineyi sona erdirir. `guest/image.py` görüntüyü
programdan, onun bağlandığı kütüphanelerden, standart kütüphanenin kaynaklarından ve hazırlanmış
kütüphaneden oluşturur: 167 MB'lık bir squashfs içinde 559 MB dosya, 12 saniyede oluşturuldu.

**Bunların hiçbiri bir sanal makinede çalışmadı.** Ajanların Linux test makinesinde çalıştığı
kullanıcı `/dev/kvm` açamaz. Çalışanlar: ilk süreç derlendi, görüntü oluşturuldu ve listelendi; bir
test de playground'u Firecracker'ın yerine geçen bir nesneyle, yalnızca canlı kalan bir betikle
başlatır, bu sırada test Firecracker'ın dinleyeceği yerde dinler, `OK` yanıtını verir ve baytları
gerçek bir oturuma iletir. Bu, planın, bağlantının ve bir oturumun sonunun birbirine uyduğunu
gösterir. Firecracker'ın belgelerinin söylediğini yaptığını, konuğun açıldığını, bir makinenin neye
mal olduğunu ya da onun tek bir saldırıyı bile durdurduğunu göstermez.
`research/2026-12-04-playground/border.txt`, indirilen her dosyayı sağlama toplamıyla, neyin
okunduğunu ve neyin denetlenmediğini içerir.

### Testler

106 test, 0.1.12'dekinden on üç fazla:

- `a_session_of_the_playground_keeps_what_its_page_stored_and_runs_a_changed_page` siparişi adım
  adım izler: formla kapatılan bir iş, düğmenin değiştirilen etiketi, hâlâ kapalı olan iş,
  dokunulmamış sayfayla ikinci bir ziyaretçi. Örneğin işlevleri teste de derlenir ve yerel olarak
  aynı yanıtı verir.
- `the_playground_shows_the_diagnostic_of_a_page_and_runs_it_again_after_the_correction`.
- `a_reset_ends_a_session_and_starts_a_fresh_one`,
  `a_session_ends_when_it_was_not_used_for_the_idle_time`, `a_session_ends_at_its_longest_lifetime`
  ve `the_playground_takes_no_more_sessions_than_it_was_started_for`.
- `the_playground_keeps_the_application_and_the_previews_apart` ve
  `a_playground_at_one_address_serves_the_previews_there_and_sandboxes_them`: hangi portun neyi
  yanıtladığı, her tür yanıtın başlıkları, reddedilen adlar ve kökenler.
- `an_agent_drives_a_session_of_the_playground_through_the_api_and_both_ways_of_mcp`.
- `a_request_that_cannot_be_read_gets_the_headers_of_the_door_it_reached`: sunucunun okuyamadığı
  40 istek, iki portta ve tek adreste; her biri durumu ve `Content-Security-Policy` başlığının
  tamamı bakımından denetlenir.
- `a_session_behind_a_machine_starts_from_a_plan_without_a_network_device_and_is_reached_over_its_socket`
  ve `a_call_that_hangs_ends_its_session_at_the_call_limit_also_when_the_idle_time_is_longer`,
  yukarıda anlatılan yerine geçen nesneyle. Linux dışındaki her sistemde yok sayılırlar. İkincisi,
  60 saniyelik bir kullanılmama süresi ve 2 saniyelik bir çağrı sınırıyla iki oturuma yanıt vermeyi
  bırakan bir konuk verir ve her oturumun çağrı sınırı ile ondan 1.5 saniye sonrası arasında sona
  ermesini ister; bir kez bir oturumun ilk çağrısı için, bir kez de oturumları sona erdiren iş
  parçacığı uykuya daldıktan sonra başlayan bir çağrı için.
- `a_page_of_a_visitor_reaches_nothing_outside_its_session`, yukarıda anlatılan on bir girişim.

`command_line_rejects_bad_invocations` playground'un seçeneklerini aldı. Test denetiminin yeni bir
alanı olan `playground-page`, sayfanın betiğini Node içinde gerçek bir playground'a ve sekmenin
geçmişindeki kayıtları sayan, belgenin yerine geçen bir nesneye karşı, ayrıca 3 saniyelik ömre sahip
ikinci bir playground'da çalıştırır: 40 denetim. İlk modelin betiğiyle o zamanki 35 denetimden 9'u,
`d8a8cfd` betiğiyle ise bir oturumun sonundan sonraki bildirimin metnini denetleyen 2'si başarısız
olur; aşağıdaki hatalarda anlatıldığı gibi. İki alan daha konuğun paketinin biçimini ve lint'ini
denetler.

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile 2026-12-04 tarihinde, 0.1.1 ila 0.1.12 sayılarıyla
makinenin aynı başlatılışından sonra, `aa1e014` commit'i üzerinde ölçüldü; bu commit'in kodu sürüm
numarası dışında yayımlanan koddur. Ölçüm iki turda yapıldı: 14:08 ile 15:27 arasında, makinenin
başka bir projesi 54'e kadar yükle derleme ve test yaparken, ve 15:40 ile 16:15 arasında, 0.4 ila
3.5 yükte, ilk çalıştırmaları bir karşılaştırmayı taşımayan dört aşama için. Benchmark, ilk
başlatmalar ve `pause` ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.12'ye
karşı dönüşümlü çalıştı. Sayılar yöntemleri ve iki turla birlikte [`BENCHMARKS.md`](BENCHMARKS.md)
içindedir, iki turun ham çıktısı ise `research/2026-12-04-playground/measure/` içindedir.

- **Playground:** bir oturum yaklaşık 8 ms'de başlar ve sayfayı oturumun yeni bir analiz sürecinde
  hazırlayan ilk önizlemesi 71 ila 74 ms sürer. Değişmemiş bir önizleme medyanda 0.51 ms sürer,
  `serve` ile aynı sayfadan 0.12 ila 0.13 ms fazla; önizleme gösterene kadar bir kaydetme 24.2 ila
  29.5 ms sürer, aynı çalıştırmada bir kaydetme ve `serve` ile bir `GET`'ten 0.6 ila 2.3 ms fazla.
  Bir oturum ilk önizlemesinden sonra iki sürecinde 128 MiB, 200 kaydetmeden sonra 142 MiB tutar;
  bu yüzden bir playground'un varsayılan olarak tuttuğu 8 oturum yaklaşık 1.0 GiB tutar.
- **Sayfalar 0.1.12'deki gibi yanıt verir.** Benchmark'ın her satırı 0.1.12'nin aralığıyla örtüştü;
  0.1.13'ün bir çalıştırmasında, diğer süreçlerin 0.75 işlemcisiyle, bir düzenlemeden sonraki üç
  satır daha yüksekti. `examples/vorgaenge`, `collections.rs` ve `integers.rs` aynı adımlarla her
  çalıştırmada daha düşüktü; bu incelenmedi. Arayüzün dört yolu 0.1.12 bölümünün aralıkları içinde
  ya da altındaydı.
- **Linux'ta sıfırdan bir kurulum** 52.2 ila 62.2 saniye tek seferlik kurulum sürdü, 0.1.12'nin iki
  çalıştırmasındaki 44.9 ve 47.5 saniyeye karşılık; toolchain için 25.0 ila 30.1 s, ilk başlatma
  için 16.6 ila 16.9 s. İkinci turun, 0.1.12 ile dönüşümlü ilk başlatmaları örtüşür: 14.41 ila
  14.77 s'ye karşılık 13.85 ila 14.62 s.
- **Program yüzde 13.9 daha büyüktür:** kurulduğu hâliyle 0.1.12'nin 1,516,368 baytına karşılık
  1,727,504 bayt. Playground sayfasının ve örneğinin dosyaları bunun 58,721 baytıdır.
- **İlk turda arayüzün küçük sayfasının bir değişikliğinden sonraki ilk istek medyanda 22.7 ila
  33.2 ms sürdü,** yaklaşık 7 ms yerine, üç çalıştırmanın hepsinde ve dört yolun hepsinde. Yan yana
  iki program da 7.0 ila 7.6 ms sürdü ve ikinci tur 6.8 ila 7.6 ms verdi. İlk turu neyin
  yavaşlattığı bulunamadı.

### 0.1.13'ün doğrulanması

- `tests/acceptance.rs` içinde 106 test var, hepsi Linux'ta; ayrıca orada yok sayılan ve
  `measure.py`'ın çalıştırdığı 2 test: benchmark ve dayanıklılık çalıştırması. Bunların 105'i
  gerçek programı başlatır ve onunla HTTP üzerinden, standart girdisi üzerinden ya da bir
  playground üzerinden konuşur, biri altı dili ve kurulum betiğini uyumlu tutar.
- Her yeni test düzelttiği koda karşı çalıştırıldı: Node içindeki sayfa testi, 35 denetiminden 9'unun
  başarısız olduğu ilk model `b2edcb2` betiğiyle ve bildirimin 2 denetiminin başarısız olduğu
  `d8a8cfd` betiğiyle; okunamayan isteklerin testi ve takılan bir çağrının testi `d8a8cfd` koduna
  karşı, ikisi de başarısız oldu, ikincisi 4 çalıştırmanın 4'ünde
  (`research/2026-12-04-playground/corrections-with-d8a8cfd.txt`).
- "Rusterpret Debugger" ajanının Apple M5 Max ve macOS 27.0.1 olan MacBook üzerinde, Chromium
  158.0.8127.108 ile, dışarıdan bir ziyaretçi olarak ve kodu okuyarak yaptığı bağımsız denetimler
  (`research/2026-12-04-playground/probe.txt` ve `mac/`):
  - İlk model `b2edcb2`: bir ziyaretçinin 19 denetiminden 18'i geçti; çerçeve bir sıfırlamadan ve
    bir geri adımdan sonra sona ermiş bir önizlemeye döndü (aşağıdaki ilk hata).
  - Düzeltme `fba5524`: 19 denetimin 19'u ve geçmişin iki testi geçti.
  - İlk aday `d8a8cfd`: 19 denetimin 19'u ve geçmişin iki testi, `fba5524`'e karşı on iki görüntü
    çifti, ziyaretçi olarak sınırlar, düzenleyici üzerinden bir sayfanın üç tür hatası ve bir
    sunucunun arayüzünün `v0.1.12`'ninkilerle aynı 18 yanıtı. Test takımı: 94 geçti, 0 başarısız, 2
    yok sayıldı ve ajanın çalıştırmadığı 10 test adıyla dışarıda bırakıldı: bir çağrı ya da bir
    okuma çalışırken bir klasörü değiştiren yedi test ve sunulan klasörün dışından ya da başka bir
    ziyaretçinin oturumundan okumaya çalışan üç test, aralarında bir ziyaretçinin saldırıları. Ajan,
    `aa1e014`'ün düzelttiği aşağıdaki üç hatayı buldu.
  - Bu düzeltmelerin denetimi `aa1e014`: 19 denetimin 19'u ve geçmişin iki testi, iki kapıda ve tek
    adreste sandbox ile 413 yanıtı alan 65,537 baytlık bir form, en uzun ömürden sonra nedensiz
    bildirim, zamanların bir modelinde bekçi, 40 denetimli Node sayfa testi ve test takımı: 94
    geçti, 0 başarısız, 4 yok sayıldı, aynı 10 test dışarıda bırakıldı.
  - Kodu yayımlanan kod olan sürüm adayı `6a6f779`: Mac'te denetlenmedi, çünkü denetim
    makinesi yayından önce kullanılabilir değildi. Orada en son denetlenen durum yukarıdaki
    `aa1e014`'tür ve kodu yalnızca sürüm numarasında farklıdır; belgelerin testi Linux'ta `full`
    içinde çalıştı.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `6a6f779` commit'inin yalıtılmış
  bir kopyasında, `RUSTERPRET_REFERENCE` ayarlı olarak geçti. Çalıştırılanlar: programın, fuzz
  paketinin ve konuğun paketinin biçim ve lint denetimi, 106 test, macOS'in standart kütüphanesi
  Linux'ta yorumlanarak aynı testler (105 geçti, biri nedeniyle dışarıda bırakıldı), Node içindeki
  sayfa testi (40 denetim), MCP için resmi TypeScript istemcisiyle denetim (her taşıma üzerinden 33
  denetim), yeni tohum 1796398725 ve 20,000 turla derin rastgele çalıştırma, dört hedefin her biri
  için üç dakika fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir
  çalıştırmadan alınan: hiçbir şey. Atlanan: Miri ve Loom, çünkü betik `src/` içinde `unsafe`,
  atomik ya da `UnsafeCell` bulmadı. Eksik: hiçbir şey. Kurulu bir zamanlama yok ve çalıştırma
  bunu söylüyor.
- Ölçümler `measure.py` ile, yukarıda anlatıldığı gibi iki turda yapıldı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun söylediği sonucu verdi; aralarında playground'un 13 satırı da var. Tekrarlanmayan: Linux
  makinesinde bir sayfanın tarayıcıda açılması, çünkü o makinede bunun için tarayıcı yok.
- Çalıştırılmayan: hiçbir makinede bir sanal makinedeki oturum, Mac'te ise yukarıda adı geçen ve
  Linux'ta çalışan 10 test.

### 0.1.13'ün yayını

2026-12-04 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.13` etiketli `f11be59` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.13 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.13'ü crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 10.4 saniye, derleme 9.1 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 14.8 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,727,488 bayttır, checkout içindeki derlemeden 256 bayt fazla. Bu konu incelenmedi.
- Kurulan komutun playground'u, iki portla ve o ilk başlatmanın önbelleğiyle: sayfası 200 yanıtını verdi. Yeni bir oturum önizlemesinde `Erledigt` düğmeli örneği gösterdi; yanıtı `Content-Security-Policy: sandbox allow-forms allow-scripts; default-src 'self'; frame-ancestors http://127.0.0.1:20015 http://localhost:20015` taşıyordu ve günlük, sayfanın oturumdaki ilk hazırlanması için 76 ms yazdı. Oturumun arayüzü üzerinden düğmenin etiketini `Abhaken` olarak değiştiren bir kaydetmeden sonra önizleme `Abhaken` gösterdi. Tür hatası içeren bir kaydetmeden sonra `error[E0308]: mismatched types` ile 500 yanıtını verdi, hatayı düzelten kaydetmeden sonra yine 200. İkinci bir oturum `Erledigt` gösterdi. Bir sıfırlama oturuma yeni bir token verdi ve eski önizlemesi 404 yanıtını verdi.
- Bir güncelleme: `rusterpret` 0.1.12'yi içeren bir dizin için çalıştırılan aynı satır, onu 9.5 saniyede 0.1.13 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 14.5 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.12'nin klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.13'ü kurdu. Toplam 31.7 saniye, derleme 9.4 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 14.7 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.13` etiketli `f11be59` commit'indeki yeni bir klonu ilk çalıştırmasında `cargo test`'i geçemedi: 105 geçti, 1 başarısız oldu, 2'si yok sayıldı, 80.6 saniyede. Başarısız olan test, `a_session_ends_at_its_longest_lifetime`, oturumları 2 saniye süren bir playground başlatır ve bir oturumun ilk önizlemesinin bu süre içinde 200 yanıtını vermesini bekler; önizleme başka bir yanıt verdi. Ne yanıt verdiği bilinmiyor, çünkü test klasörünü günlüğüyle birlikte siler ve bu denetimin betiği yalnızca başarısızlığı adlandıran satırları tuttu. Aynı test ardından tek başına 5 denemenin 5'inde geçti ve tüm takım 5 ek denemenin 5'inde de, 106 geçen ve 2 yok sayılan testle, 64.3 ila 64.5 saniyede geçti. `cargo test`'in kullandığı debug derlemesinde, bir oturumun sayfasının ilk hazırlanması tek başına başlatılan bir playground'da 408 ila 571 ms sürdü. Test 0.1.14'te ilk sırada gelir.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.13'te henüz desteklenmeyenler

0.1.12 için listelenen her şey hâlâ geçerli. Ek olarak:

- **Başkaları için bir playground.** İşletim sisteminin hiçbir sınırı çalışmadı, bu yüzden herkese
  açık bir playground yok ve program `127.0.0.1` dışında bir adreste dinleyemez.
- **Bir sanal makinedeki oturum** yukarıda anlatıldığı gibi yazıldı ve denetlenmedi. Hiçbir yerde
  çalıştırılmayan bir şey daha: analizin sonsuz bellek ya da süre kullanmasına yol açan kaynak kod,
  çünkü bir sınır olmadan bunları makinenin kendisinden alırdı. Ana makinede işlemci süresi için bir
  sınır ve haklar gerektiren Firecracker jailer'ı eksik.
- **Tarayıcılar.** Sayfa macOS üzerinde Chromium 158'de açıldı. Firefox ve Safari onu göstermedi.
- **Düzenleyici**, tek dosya olan `index.rs` için vurgulamasız bir metin alanıdır. Sekme tuşuyla
  yapılan bir girinti, tarayıcının geri alma işlemiyle her tarayıcıda geri alınmaz.
- **Bir önizlemede kökten bağlantı veren bir sayfa** önizlemeden çıkar.
- **Zorla sonlandırılan bir playground**, oturumlarının klasörlerini aynı portta bir sonraki
  başlayana kadar geride bırakır. Oturumların kendisi sona erer, çünkü girdileri kapanır.
- **`about` bir oturuma klasörünün yolunu söyler**, playground'un makinesindeki yolu.

### 0.1.13'teki hatalar ve öğrettikleri

- **Bir iletişim kutusu ile bir çerçeve sekmenin geçmişini paylaşıyordu.** Playground'un sayfası
  bir iletişim kutusunu geçmişte bir adım geri giderek kapatıyordu; sayfanın yola çıktığı sayfa,
  geri hareketinin bir iletişim kutusunu kapatmasını böyle sağlar. Yeni bir önizlemeyi ise
  çerçevesine yeni bir adres vererek gösteriyordu. Gezinen bir çerçeve, sekmesinin geçmişine bir
  kayıt ekler. Bir sıfırlamadan sonra iletişim kutusunun geri adımı kendi kaydı yerine bu kaydı
  aldı ve çerçeve az önce sona ermiş önizlemeye döndü. Bir oturum boşta kaldığı için sona
  erdikten sonra tarayıcının geri düğmesi de aynısını yaptı. Linux makinesinde tarayıcı yok; bu
  yüzden sayfa HTTP üzerinden ve betiği Node içinde belgenin yerine geçen bir nesneye karşı
  çalıştırılarak denetlenmişti ve bu nesnenin geçmişi yoktu. "Rusterpret Debugger" ajanı ikisini
  de ilk ziyarette bir Mac'te Chromium'da buldu. Kural: başkalarının belgelerini içeren bir
  çerçeve barındıran sayfa, sekmenin geçmişi üzerine hiçbir şey kurmaz. Bir önizleme her adres
  için yeni bir çerçeve alır, bir iletişim kutusu kayıt eklemez ve belgenin yerine geçen nesne
  geçmişin kayıtlarını sayar; böylece test, betiğin eski haliyle başarısız olur. Bir sayfanın
  geçmişle, odakla veya bir çerçeveyle yaptığı şey, kimseye gösterilmeden önce bir tarayıcıda
  görülür. Düzeltilmiş sayfa aynı ziyareti macOS üzerinde Chromium 158'de geçti; bir formun
  değiştirilmiş bir çerçevede bıraktığı kayıtlar üzerinden geri adımlarla da. Firefox ve Safari
  açık duruyor.
- **Çalışan bir oturum boşta sayılıyordu.** Kullanılmayan süre, bir oturuma yapılan son çağrının
  başlangıcından itibaren sayılıyordu. Bu süreden uzun süren bir çağrı, örneğin bir analiz, kendi
  oturumunu sona erdirirdi. Bu, bir saniyelik boşta kalma süresiyle bir test yazılırken, bir
  çalıştırma göstermeden önce bulundu. Kural: kullanılmayan süre iş bittiğinde başlar ve çalışan
  şey boşta değildir.
- **Bir test, sona eremeyen iş parçacıklarını bekledi.** İkinci sınırın bir testi, bir soket ile
  bir oturum arasındaki baytları `thread::scope` içindeki iki iş parçacığında aktarıyordu. Bir
  doğrulama başarısız olunca scope bu iş parçacıklarını bekledi, onlar da karşı ucu bekliyordu
  ve çalıştırma başarısız olmak yerine asılı kaldı. Linux makinesini, başka bir çalışma
  kolunun ölçümünden kısa süre önce on dakika boyunca meşgul etti ve elle durduruldu. Kural:
  yalnızca karşı taraf bitince biten bir iş parçacığı, doğrulamaları başarısız olabilecek bir
  scope içinde başlatılmaz ve süreç başlatan yeni bir test önce tek başına ve bir süre sınırıyla
  çalıştırılır.
- **Bir soket ile bir boru arasında `std::io::copy`.** Aynı test ikinci bir nedenle de asılı
  kalıyordu. Bir Unix soketinden bir boruya `std::io::copy`, Linux'ta `splice` kullanır ve Linux
  makinesinde (çekirdek 7.0.0-44) boruyu okuyan süreç, kopya soketten daha fazlasını beklerken
  hiçbir şey almadı: kesintiye uğratılamayan bir uykuda kaldı; 60 satırlık bir program bunu
  gösteriyor (`research/2026-12-04-playground/splice/`). `read` ve `write` döngüsüyle test
  geçiyor. Kural: bir sürecin bir soketten beslenen bir boruyu okuduğu yerde baytlar `read` ve
  `write` ile aktarılır ya da süreç soketin kendisini alır; bir konuğun ilk süreci böyle yapar.
- **Kapısının başlıklarını taşımayan bir yanıt.** Bir önizlemenin her yanıtı `sandbox` içeren
  bir `Content-Security-Policy` taşır ve playground bunu bir isteği yanıtladığı yerde koyuyordu.
  Sunucunun okuyamadığı bir istek, örneğin 64 KiB'tan büyük bir form, fazla büyük ya da bozuk bir
  başlık veya zamanında gelmeyen bir istek, daha önce, bağlantının okunduğu yerde yanıtlanır ve bu
  yanıt, her sunucunun kendi metinlerine verdiği politikayla, `sandbox` olmadan gidiyordu. Bir
  ziyaretçi 413 yerine engellenmiş bir çerçeve gördü. "Rusterpret Debugger" ajanı bunu 65,537
  baytlık bir formla, iki kapıda da ve `--one-address` ile buldu. Kural: bir kapının her yanıtı
  için söz verilen şey, kapının yanıt verdiği yerde konur; istek okunamadan önce gelen bir yanıt
  için de. Bir test, okunamayan her tür isteği her kapıya gönderir.
- **Bir bildirim, sayfanın bilmediği bir nedeni söylüyordu.** Bir kaydetme oturumunu sona ermiş
  bulduğunda sayfa, oturumun bir süredir kullanılmadığını söylüyordu. Sayfa yalnızca oturumun
  artık olmadığını öğrenir. Oturum en uzun ömrüne de ulaşmış ya da fazla uzun süren bir çağrıyla
  sona ermiş olabilir. "Rusterpret Debugger" ajanı bunu `--lifetime 20` ve her 750 ms'de bir
  okumayla gördü. Playground nedeni bilir ve günlüğüne yazar. Kural: bir sayfa bildiğini söyler.
  Bildirim artık oturumun sona ermiş olduğunu söylüyor; sunucunun yalnızca bir sıfırlamayı ve
  kullanılmayan süreyi söyleyen iki yanıtı ise ya her nedeni ya da hiçbirini söylüyor.
- **Bir bekçi, uyurken doğan bir son tarihin ötesine uyudu.** Oturumların bekçisi bildiği en
  erken son tarihe kadar uyuyordu: kullanılmayan sürenin sonu, en uzun ömür ya da süren bir
  çağrının çağrı sınırı. Bekçi uykuya daldıktan sonra başlayan bir çağrı, uyanmasından önce bir
  son tarih koyuyordu ve onu hiçbir şey uyandırmıyordu; varsayılan değerlerle takılan bir çağrı bu
  yüzden 120 saniye yerine 600 saniyeye kadar sonra fark ediliyordu. Makinenin testinde
  kullanılmayan süre çağrı sınırından kısaydı ve bu, hatayı gizledi. "Rusterpret Debugger" ajanı
  hatayı kodda ve zamanların bir modelinde buldu. Kural: bir bekçi en fazla, uyurken doğabilecek
  en erken son tarihe kadar uyur; bu bekçi için bu, çağrı sınırıdır. Bir sınırın testi, bekleme
  yerine adımlarını sıraya koyan bir olayla bir üst sınır kanıtlar.
- **Erken dönen bir test geçmiş sayıldı.** Bir makinenin arkasındaki oturumun testi, Linux
  dışındaki her sistemde ilk doğrulamasından önce dönüyordu ve "Rusterpret Debugger" ajanının
  macOS'taki çalıştırması onu geçmiş saydı. Kural: bir sistemde çalışamayan bir test orada
  nedeniyle birlikte yok sayılmış olarak işaretlenir; böylece sayılar neyin çalıştığını söyler.
- **Takım yanında çalışırken bir adımın sabit bir süreden önce bitmesine ihtiyaç duyan bir test.**
  `a_session_ends_at_its_longest_lifetime` bir oturuma 2 saniye verir ve ilk önizlemesini bu süre
  içinde bekler. Tek başına bu önizleme debug derlemesinde 0.4 ila 0.6 saniyede hazırlanır, ama
  `cargo test` makinenin iş parçacığı sayısı kadar testi aynı anda çalıştırır, burada 32, ve
  neredeyse hepsi sunucular ve analizler başlatır. Yayımlanan 0.1.13'ün yeni bir klonundaki altı
  çalıştırmanın birinde önizleme 200 yanıtını vermedi. Kural: bir adımın bir zaman sınırından önce
  bitmesine ihtiyaç duyan bir test, o adımı tüm takımın yükü altında ölçer ya da sınırı saatten
  değil bir olaydan alır.
- **Yayından sonra bir başarısızlığın tek satırını tutan bir denetim.** Yeni klonda `cargo test`
  çalıştıran betik çıktısını sonuç satırları için bir süzgeçten geçirdi ve test, playground'unun
  günlüğüyle birlikte klasörünü siler; bu yüzden test başarısız olduğunda önizlemenin ne yanıt
  verdiği kayboldu. Kural: bir denetim her çalıştırmanın tüm çıktısını bir dosyada tutar ve
  başarısız olan bir test başlattığı sunucunun günlüğünü gösterir.

## 0.1.12 (2026-12-04)

0.1.12, 0.1.11'in bir yolun denetlendiği yerde kullanılması kuralını, bir yolu denetleyen diğer her
şeye uygular: programlar için arayüzün dosyaları okuyan, yazan, taşıyan ve silen işlemlerine, bir
dosyanın teslim edilmesine, bir sayfanın kaynağına ve arayüz açıkken bir sayfanın derlendiği
dosyalara. 0.1.11'in koduyla, denetim ile kullanım arasında sembolik bir bağlantıyla değiştirilen
bir klasör, yeni bir testin 15 işleminin her birini, arayüzün üç yolunun her biri üzerinden, sunulan
klasörün dışına götürdü: 13'ü dışarıdaki dosyaları değiştirdi, 2'si dışarıdaki bir dosyayla yanıt
verdi. Teslim edilen bir dosya, bir sayfanın kaynağı, bir sayfanın dahil ettiği bir dosya, `get`
yanıtı ve `describe` işleminin verdiği boyut da böyle bir değiştirmeyi izledi. Denetlenmiş bir yolu
okuyan her yer artık bağlı olduğundan, arayüz açıkken bir sayfa yeniden sembolik bağlantılar
oluşturup taşıyabilir; 0.1.9 ila 0.1.11 bunu 501 ile reddediyordu. Uzantısı olmayan bir dosya artık
aynı adlı bir programın adresini almaz. Bu bölüm ayrıca yayımlanan 0.1.11'in MacBook'taki denetimi
geçtiğini kaydeder. 0.1.12 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Yayımlandıktan sonra bir Mac'te 0.1.11

"Rusterpret Debugger" ajanı yayımlanan 0.1.11'i, yani `29e7cb9` üzerindeki `v0.1.11` etiketini,
2026-12-04 tarihinde yaklaşık 01:33'ten itibaren `CONTRIBUTING.md` içindeki "Checking a Mac by
hand" bölümünün 1 ila 4 numaralı adımlarıyla denetledi; proje sahibine ait, modeli olarak
`Mac17,6` ve `arm64` üzerinde macOS 27.0.1 (derleme `26A434`) yazdıran Apple M5 Max'li MacBook'ta
ve sabitlenmiş toolchain ile (`rustc 1.102.0-nightly 5f4effd57`, LLVM 23.1.5).

- **crates.io'dan sıfırdan üç kurulum**, `measure.py` ve `install` aşamasıyla: rustup 0.8, 1.2 ve
  0.9 saniye, toolchain 13.1, 10.7 ve 12.9 saniye, `cargo install` 10.5, 9.4 ve 9.7 saniye sürdü.
  Boş bir önbellek klasörüyle ilk başlatma 8.22, 11.11 ve 8.08 saniye, ondan sonraki ilk istek
  156.05, 161.39 ve 156.13 ms sürdü. Çalıştırma başına 4,433 olmak üzere 13,299 yanıtın hepsi
  beklenen durum kodunu, gövdeyi, sürümü ve hazırlık durumunu taşıyordu. Mac'in yük ortalaması her
  çalıştırmada 0.9'un üzerinde kaldı: en uzun beklemelerden sonra 4.62, 5.05 ve 8.05.
- **Bir kullanıcının çalıştırdığı gibi kurucu**, etiketten alınmış ve `install.sh` ile bayt bayt
  aynı, 0.1.11'i boş bir ana dizine 27.641 saniyede kurdu. Sunucu
  `rusterpret 0.1.11 serving hello.rs` yazdırdı, sayfa `42` yanıtını verdi; `6 * 7` ifadesi
  `6 * 8` olarak değiştirildikten sonra da değişiklikten 11.3 ms sonra `48` yanıtını verdi.
- **Testler:** `cargo test -- --skip swapped --skip climbs` 86 test geçmiş olarak sona erdi, hiçbiri
  başarısız olmadı; benchmark ve `endurance` ölçümü yok sayıldı, bir çağrı çalışırken bir klasörü
  değiştiren dört test de, kararlaştırıldığı gibi, dışarıda bırakıldı, çünkü ajan onları
  çalıştırmıyor. Testler 83.61 saniye sürdü. Ajanın çalışma düzeneği (harness) sunucuların
  portlarını kendisine ayrılmış bir aralıkta tuttu; etiketin kaynağı ve testleri değişmedi.
- **Saklama örneği:** A-101 için iki `POST` isteğinin ikisi de `Location: /vorgaenge?erledigt=A-101`
  ile 303 yanıtını verdi, dosya A-101 değerini bir kez içeriyordu ve yeniden başlatmadan sonra liste
  onu tamamlanmış olarak gösterdi. `.daten` klasörü `555` iken A-102 için `POST` isteği
  `Permission denied (os error 13)` ile 500 yanıtını verdi ve dosyanın altı baytı değişmeden kaldı.

Denetim talimatlarda bir hata buldu: talimatlar `install.txt` dosyasının her tablosunda üç satır
bekliyordu; isteklerin tablosunda ise her çalıştırmada iki örnek sayfanın her biri için birer satır,
toplamda altı satır vardır. `CONTRIBUTING.md` artık bunu söylüyor. Çalıştırılmayanlar: sakin bir
Mac'te 0.1.10'a karşı benchmark, yani proje sahibinin serbest bıraktığı beşinci adım, ve bir
klasörü değiştiren dört test; bunlar proje sahibinin elle yapacağı denetime bırakıldı.

### Arayüzün işlemleri bir yolu denetledikleri yerde kullanır

Programlar için arayüz dosyaları `read`, `write`, `move` ve `remove` işlemleriyle okur, yazar,
taşır ve siler; HTTP API'si, HTTP üzerinden MCP ve standart girdi üzerinden MCP üzerinden aynı
şekilde. 0.1.11'e kadar bunların her biri yolunu, var olan kısmını çözümleyip onun sunulan klasörün
içinde durduğunu ve hiçbir parçasının nokta ile başlamadığını görerek denetliyor, ardından aynı yolu
sisteme veriyordu; sistem de onu yeniden izliyordu. Artık sunulan klasörün açık bir tanımlayıcısından
başlayarak bir sayfanın çağrılarının yürüyüşünü, yani `src/main.rs` içindeki `Walk` yapısını
kullanırlar:

- `read` ve `write` yolun tamamını yürür. Yol üzerindeki ya da sonundaki bir bağlantıyı yürüyüş
  okur; dosya da son adını tutan açık klasöre göreli olarak, `O_NOFOLLOW` ve `O_NONBLOCK` ile açılır;
  böylece o anda oraya konan adlandırılmış bir kanal (named pipe) isteği bekletmez. Yalnızca sıradan
  bir dosya okunur.
- `write` eksik klasörleri birer birer oluşturur: her biri yürünür, denetlenir ve üstündeki açık
  klasörde oluşturulur. Yol üzerinde bir klasöre giden bağlantı olan bir klasör eskisi gibi izlenir;
  bir klasörün yerindeki bir dosya ise işlemi `fs::create_dir_all` işleminin verdiği hatayla
  sonlandırır: yazılacak dosyanın klasörü için `File exists`, onun daha yukarısı için
  `Not a directory`, 0.1.11'de olduğu gibi.
- Hiçbir yere götürmeyen bir bağlantının üzerinden geçen bir yol, denetimin böyle bir bağlantıyı
  çözümleyemediği 0.1.11'de olduğu gibi, 403 ile reddedilir: `write` bir bağlantının eksik hedefini
  oluşturmaz; `read`, `move` ve `remove` de böyle bir yolu, bir dosyanın eksik olduğunu söylemeden
  önce reddeder. `move` işleminin yeni yolu, adı nokta ile başlayan bir ada ya da klasörün dışına
  giden bir bağlantı olduğunda da, kaynağa bakılmadan önce, 0.1.11'de olduğu gibi 403 ile reddedilir.
- `move` ve `remove` son adı tutan klasörü yürür ve adı ona göreli olarak kullanır. Bir yolun
  sonundaki bir bağlantıyı asla izlemezler: `remove` bir bağlantıyı siler, götürdüğü yeri silmez;
  `move` ise eskisi gibi bir bağlantıyı reddeder.
- Reddedilen, 403 ile reddedilmeye devam eder: klasörden çıkan bir yol, nokta ile başlayan bir ad,
  dışarıya ya da böyle bir ada götüren bir bağlantı ve tek bir dosya sunulduğunda sunulan dosya
  dışındaki her dosya. Bir klasörün yerinde bir dosya bulunan bir yol, `read`, `move` ve `remove`
  için eskisi gibi eksik bir dosyadır (404); `move` işleminin iki yoluna bakma sırası da 0.1.11'inkidir.

`an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`
bunu gösterir. `tor` altındaki yollar üzerinde, üç yolun her biri üzerinden 15 işlem çalıştırır: bir
dosyayı ve ona giden bir bağlantıyı okuma; var olan bir dosyayı, yeni bir dosyayı, yeni bir
klasördeki bir dosyayı ve bir klasördeki bir dosyayı yazma; bir dosyayı bir klasöre, bir klasörü,
bir dosyayı yeni bir klasöre, bir dosyayı sunulan klasöre ve sunulan klasördeki bir dosyayı `tor`
içine taşıma; bir dosyayı, bir bağlantıyı, boş bir klasörü ve bir klasördeki bir dosyayı silme.
`RUSTERPRET_GATE` ayarlıyken her işlem denetlediği her yolu duyurur ve onu kullanmadan önce bekler.
Test her işlemi önce bir kez değiştirme olmadan, ardından her duyuru için bir kez çalıştırır ve o
anda `tor` klasörünü kenara taşıyıp yerine, sitenin dışında duran ve aynı adları başka içeriklerle
tutan bir klasöre giden bir bağlantı koyar. Önce durumu denetler: dışarıdaki klasörü, tüm
girdilerinin adları, kipleri, içerikleri ve zamanlarıyla öncesinde ve sonrasında, bir de bağlantıyı.
Ardından yanıtı denetler: son denetimden sonra yanıt, değiştirme olmadan verilen yanıttır ve site,
kenara taşınan klasör `tor` yerinde sayıldığında, işlemin değiştirme olmadan bıraktığını tutar; daha
önceki bir denetimden sonra ise işlemin sonraki bir yolu bağlantıyla karşılaşır ve 403 ile
reddedilir. Reddedildiğinde sunulan klasör, işlemin değiştirmeden önce yolunda oluşturduğu boş
klasörler dışında, önceden tuttuğunu tutar. Test her çalıştırmada olayları, iki durumu ve yanıtı,
bir de değiştirmenin hedeflendiği denetimde geldiğini yazdırır. 153 değiştirmeden 99'u sonraki bir
yolda reddedildi, 54'ü denetlendiği yerde kullanıldı ve dışarıda hiçbir şey değişmedi. Değiştirme
olmadan üç yol aynı yanıtı verir ve bir `read` hiçbir şeyi değiştirmez.

Aynı test, denetiminin sonuna yalnızca duyuru eklenmiş 0.1.11 koduna karşı
(`research/2026-12-04-interface`), üç yolun her biri üzerinden şu sonucu verdi:

| İşlemler | Bir değiştirmeden sonra, 0.1.11'in koduyla |
| --- | --- |
| bir dosyanın ve ona giden bir bağlantının `read` işlemi | dışarıdaki dosyanın içeriğiyle yanıt verdi |
| var olan bir dosyanın, yeni bir dosyanın, yeni bir klasördeki bir dosyanın ve bir klasördeki bir dosyanın `write` işlemi | dışarıdaki dosyaları yazdı ve yeni klasörü orada oluşturdu |
| bir dosyanın bir klasöre, bir klasörün ve bir dosyanın yeni bir klasöre `move` işlemi | dışarıdaki klasörün girdilerini onun içinde taşıdı |
| bir dosyanın sunulan klasöre ve sunulan klasördeki bir dosyanın `tor` içine `move` işlemi | dışarıdaki dosyayı sunulan klasöre, sunulan klasördeki dosyayı da dışarı taşıdı |
| bir dosyanın, bir bağlantının, boş bir klasörün ve bir klasördeki bir dosyanın `remove` işlemi | onları dışarıda sildi |

Linux'ta, bağlı bir yolun bulunmadığı bir sistemde izlenen yol, `/proc/self/fdX` ve `/.volX` arayan
bir derlemeyle yeniden zorlandı: 150 değiştirmede dışarıda hiçbir şey değişmedi; bir bağlantı
üzerinden okuma ise 500 ve dosya sisteminin hiçbir dosyayı açık bir klasöre göreli olarak
adlandırmadığını söyleyen mesajla sona erdi, çünkü yürüyüş orada bir bağlantıyı okuyamaz.

Bu sürümün ilk iki aday sürümü, `b63f9d5` ve `e1760f1`, hiçbir değiştirme olmadan dokuz durumu
0.1.11'den farklı yanıtladı; bunu bağımsız denetim buldu (bkz. "0.1.12'nin doğrulanması").
`api_is_closed_without_its_switch_its_token_and_its_own_origin` içindeki 15 retlik bir tablo artık
bunların her birini 0.1.11'in yanıtıyla sorar ve ardından klasörün adlar, kipler, içerikler ve
zamanlarla değişmeden kaldığını denetler: bir yolun sonunda ve ortasında hiçbir yere götürmeyen
bağlantılar, gizli bir ada taşınan bir bağlantı, hiçbir yere götürmeyen bir bağlantının ve gizli bir
dosyaya giden bir bağlantının üzerine taşınan eksik bir dosya ve var olan bir dosya, ve her işlem
için bir klasörün yerindeki bir dosya. Aynı tablo 0.1.11 ile geçer, iki aday sürümle de başarısız
olur.

### Denetlenmiş bir yolun her okunuşu

Üç yer daha bir yolu denetleyip onu daha sonra kullanıyordu ve bunların hiçbirinin adı 0.1.11'in
"Open work" listesinde geçmiyordu:

- **Bir dosyanın teslim edilmesi.** Bir adres, sunulan klasörün içindeki bir dosyanın kanonik yoluna
  çözümlenir; dosya ardından o yolla açılıyordu. Artık sunulan klasörden başlayarak klasör klasör
  `O_NOFOLLOW` ile açılır ve yalnızca sıradan bir dosya teslim edilir. Yolu arada değişen bir dosya
  404 ile yanıtlanır. `describe` işleminin bir dosya için verdiği boyut da aynı şekilde, dosya
  açılmadan, onu tutan açık klasörden okunur; böylece okunmasına izin verilmeyen bir dosyanın da
  boyutu olur; artık orada olmayan bir dosya ise, 0.1.11'in 0 bayt verdiği yerde, 404 ile yanıt
  verir.
- **Bir sayfanın kaynağı** da aynı şekilde okunur; sunucu onu, değişip değişmediğini görmek için
  her istekte okur.
- **Arayüz açıkken bir sayfanın derlendiği dosyalar.** Derleyici her modülü ve dahil edilen her
  dosyayı ister; her birinin sunulan klasörün içinde durduğu denetleniyor, ardından yoluyla
  okunuyordu. Artık yol `/` konumundan başlayarak yürünür ve bir sayfanın mutlak yolunun yaptığı
  gibi, sunulan klasöre ulaştığında onun açık tanımlayıcısı üzerinden içine girer; dosya da açık
  klasöre göreli olarak okunur. Standart kütüphanenin kaynakları eskisi gibi okunur. Arayüz olmadan
  bir sayfa, eskisi gibi, adlandırdığı dosyalardan yazıldıkları hâliyle derlenir.

`a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
bunların her birini denetim ile kullanım arasındaki anda bekletir: `RUSTERPRET_GATE_READS`
ayarlıyken sunucu, teslim edilen bir dosyayı ya da bir sayfanın kaynağını okumadan önce
`read <path>` duyurur; derleyici de yürüyüşün yollarını duyurur. Her biri her duyuruda değiştirilen
beş istek: `/tor/datei.txt`, `/tor/seite` sayfası, `tor/datei.txt` dosyasını dahil eden bir sayfa
ve arayüz üzerinden `/tor/datei.txt` için `get` ve `describe`. 6 değiştirmede dışarıda duran hiçbir
şeyle yanıt verilmedi: dosya bulunamadı (404, `get` yanıtının içinde de), sayfa okunamadı (500),
dosyayı dahil eden sayfa, değiştirme derleyici onu okumadan önce geldiğinde derlenmedi, sonra
geldiğinde içerideki dosyayı gösterdi; `describe` de 404 ile yanıt verdi. Test beklediği her
duyuruyu ve her değiştirmeden sonra tam yanıtı şart koşar. 0.1.11'in koduyla ve aynı duyurularla
6 değiştirmeden 5'i dışarıda duranla yanıt verdi: dosya, çalışan dışarıdaki sayfa, dahil edilen
dosya, `get` yanıtı ve dosyanın boyutu.

Bazı yollar hâlâ adlarıyla okunur ve bunların hiçbiri kullanıcının bir dosyasını bir sayfaya ya da
bir programa vermez: hiçbir sayfanın değiştiremeyeceği yerde, sunulan klasörün dışında duran
standart kütüphanenin kaynakları; bir sayfanın hazırlandığı ve yalnızca değişip değişmediklerini
görmek için her istekte yeniden okunan kaynaklar; `pages` işleminin listelediği ve her biri
gösterilmeden önce sunulan klasöre karşı denetlenen adlar; ve her isteğin kanonik yoluyla açtığı
sunulan klasörün kendisi, çünkü onun üstünde duran şey bir sayfanın erişiminin dışındadır.

Böyle bir değiştirmeyi kim yapabilirdi? Kullanıcının başka bir programı yapabilir, ama o dosyalara
zaten ulaşır. Bir sayfa da, arayüz olmadan, yapabilirdi: 0.1.11'de bir sayfa, `x` yokken `x/../..`
hedefine giden bir `pub` bağlantısı oluşturabiliyordu; hiçbir yere götürmeyen bir bağlantının hedefi
değerlendirilemediği için buna izin veriliyordu; ardından `x` klasörünü oluşturabiliyordu ve bundan
sonra bağlantı sunulan klasörün üstündeki klasöre götürüyordu. Sayfa bunu yapmadan önce denetlenmiş
bir `/pub/geheim.txt` isteği ardından sunulan klasörün üstündeki `geheim.txt` dosyasını teslim etti.
`research/2026-12-04-interface/held.py` bu isteği kapıda bekletir: 0.1.11 dışarıdaki dosyayla,
0.1.12 404 ile yanıt verdi. Arayüz olmadan bir sayfanın kaynağı derleme zamanında her dosyayı
okuyabilir; bu yüzden bu, bir sayfaya zaten ulaşamayacağı hiçbir şey vermedi. Arayüz açıkken
sayfalar 0.1.11'de bağlantı oluşturamıyordu ve onları bundan alıkoyan da bu kuraldı.

### Arayüz açıkken bir sayfanın bağlantıları

0.1.9, arayüz açıkken `symlink` çağrısını ve bir bağlantının yeniden adlandırılmasını 501 ile
reddediyordu, çünkü bir sayfanın bağlantısı, denetlenmiş bir yolun kullanılmadan önce klasörün
dışına götürmesine yol açabilirdi. Bir yolu denetleyen her yer artık onu denetlediği yerde kullanır:
bir sayfanın çağrıları, arayüzün işlemleri, bir dosyanın teslim edilmesi, bir sayfanın kaynağı ve
derleyici. Bu yüzden 0.1.12 bu kuralı kaldırır. Bir sayfa bağlantıları native olarak olduğu gibi
oluşturur ve taşır. Adı nokta ile başlayan bir ada ya da klasörün dışına giden bir bağlantı,
oluşturulurken hâlâ reddedilir, çünkü hedefi o anda yürünür; sonraki her kullanım da onu yeniden
yürür, oluşturulduğunda hiçbir yere götürmeyen bir bağlantıyı da. Tek bir dosya sunulduğunda bir
sayfa hiç bağlantı oluşturamaz, çünkü başka hiçbir ada ulaşmaz.

`a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`,
yukarıdaki bölümün durumunu arayüz açıkken kurar: bir `/pub/geheim.txt` isteği ve arayüzün `get`
işlemi üzerinden aynısı denetimlerinden sonra bekletilir; bir sayfa `pub` klasörünü kenara taşır,
`x/../..` hedefine giden `pub` bağlantısını ve `x` klasörünü oluşturur ve native olarak olduğu gibi
`Ok(()) Ok(()) Ok(())` yanıtını verir. Test, sunulan klasörün üstündeki dosyayı bağlantı üzerinden
okur; bekletilen istekler ise 404 ile yanıt verir. Arayüzün `read` işlemi yolu 403 ile reddeder.
`a_page_reaches_no_hidden_file_while_the_interface_is_on` arayüz açıkken bağlantılar oluşturur ve
taşır, `.env` dosyasına giden bir bağlantıyı da reddeder. Denetim ile kullanım arasında bir
klasörün değiştirildiği 24 çağrılık test, bağlantı oluşturan çağrıyı artık `--api` ile de diğerleri
gibi çalıştırır ve her değiştirmede native programla karşılaştırır.

### Uzantısı olmayan bir dosya ve aynı adlı bir program

Bir dosyayı tam olarak adlandıran bir adres, aynı adlı bir programa bakılmadan önce o dosya
tarafından yanıtlanıyordu. Verilerini `doppelt.rs` dosyasının yanındaki bir `doppelt` dosyasında
tutan bir sayfa, 0.1.9'un bir testinin bulduğu gibi, `/doppelt` adresini o dosyaya kaptırdı. Artık
bir program, bir `.html` dosyası aynı ada sahip olduğunda olduğu gibi, uzantısı olmayan bir dosya
aynı ada sahip olduğunda da kendi adresinde yanıt verir. Yanıt dosyayı `X-Rusterpret-Hidden`
başlığında belirtir, günlük programın öncelikli olduğunu söyler, `pages` dosyayı adressiz ve
`hidden_by` ile listeler, `describe` de onu `hides` içinde adlandırır. Dosyanın başka bir adresi
yoktur, bu yüzden program oradayken bir tarayıcı onu almaz; arayüz onu yine okur. Adında nokta
bulunan bir dosya etkilenmez: `/about.html` ve `/notes.txt` dosyayı eskisi gibi teslim eder.

Gerekçe sayfanın adresidir: sayfa `doppelt.rs` olduğu için adresi `/doppelt` olur; sayfanın
kendisinin yazabileceği bir dosya bu adresi sessizce elinden almamalı, bir sayfanın verileri de
sayfayı isteyen bir tarayıcıya ulaşmamalıdır.

### Testler

93 test, 0.1.11'dekinden üç fazla:

- `an_operation_of_the_interface_stays_inside_when_a_folder_is_swapped_for_a_link_between_its_check_and_its_use`,
  `a_file_a_page_and_a_module_are_read_where_they_were_checked_when_a_folder_is_swapped_for_a_link`
  ve `a_link_a_page_makes_while_the_interface_is_on_leads_no_checked_read_out_of_the_served_folder`
  yukarıda anlatılmıştır.

Değişti: `api_is_closed_without_its_switch_its_token_and_its_own_origin`, yukarıda anlatılan 15
reddi ve `describe` üzerinden kipi 000 olan bir dosyanın boyutunu sorar; testler root hakları ile
çalıştığında bu sonuncusunu nedeniyle birlikte dışarıda bırakır;
`a_page_reaches_no_hidden_file_while_the_interface_is_on` bağlantıların oluşturulmasını ve
taşınmasını bekler; denetim ile kullanım arasında bir klasörün değiştirildiği 24 çağrılık test,
bağlantı oluşturan çağrıyı `--api` ile de native programla karşılaştırır;
`folder_serves_pages_files_and_programs`, `calc.rs` dosyasının yanına bir `calc` dosyası koyar ve
`pages_lists_what_answers_and_follows_no_link_to_a_folder`, `/README` adresinin `README.rs`
dosyasını çalıştırmasını bekler. Arayüzü açık bir sunucunun boş bir ortamla başlayan analiz
süreçleri, bir testin onları bekletebilmesi için `RUSTERPRET_GATE` ve `RUSTERPRET_GATE_READS`
değişkenlerini korur.

Sistemin açık bir klasörü adlandırıp adlandırmadığını soran ve üç testin aynı anda çağırdığı
yardımcı, test süreci başına bir klasör kullanıyordu. 2026-12-04'te yoğun bir makinede bir çağrı
başka birinin klasörünü sildi ve
`remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened`, iki
durumu da gerektiği gibi yanıt verdikten sonra yardımcının içinde `NotFound` ile başarısız oldu.
Yardımcı artık her çağrı için kendine ait bir klasör kullanıyor.

### Ölçülenler

Sayılar Linux test makinesinde `measure.py` ile ölçüldü; her biri üç çalıştırma, satır başına 15
başlatmalı `pause` aşaması ve sürüm başına tek çalıştırmalı `pages` aşaması dışında; 2026-12-04
tarihinde 10:07 ile 10:56 arasında, 0.1.1 ila 0.1.11 sayılarıyla makinenin aynı başlatılışından
sonra, kodu yayımlanan kod olan `3f7f65c` commit'i üzerinde. Benchmark, ilk başlatmalar ve `pause`
ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.11'e karşı dönüşümlü
çalıştı. Arayüzün dört yolu ve sıfırdan bir kurulum için 0.1.11'in sayıları, sakin bir makinede
ölçülmüş olan kendi bölümündekilerdir. `endurance` ölçümü ile `written` ve `long` aşamaları
çalıştırılmadı. Bu kez makine yoğundu: diğer iki projenin testleri, fuzzing'i ve Miri'si bütün sabah
çalıştı ve 08:00 ile 10:07 arasında sakin bir makine beklemek sonuç vermedi. Diğer süreçler
benchmark çalıştırmalarında 0.05 ila 1.33, arayüzün çalıştırmalarında 0.12 ila 2.08 işlemci kullandı
ve `measure.py` betiğinin 0.9'un altında bir yük için 19 beklemesinden 10'u ona ulaşmadı. Sayılar
yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) içindedir.

- **Linux'ta sıfırdan bir kurulum** iki çalıştırmada 44.9 ve 47.5 saniye, 4.75 yükte başlayan
  ilkinde 102.5 saniye tek seferlik kurulum sürdü; 0.1.11 için 41.8 ila 43.4'e karşılık. Ardından
  sunucunun bir başlatılmasından sonraki ilk istek `examples/calculator.rs` için 30.1 ila 31.6 ms,
  `examples/vorgaenge` sayfası ve modülü için 49.5 ila 50.7 ms, değişmemiş bir istek 0.28 ila 0.30
  ms ve 0.38 ila 0.46 ms, bir değişiklikten sonraki ilk istek ise kaydetmenin sonundan itibaren
  sayılarak 6.5 ila 7.4 ms ve 23.3 ila 24.3 ms sürer; Python ile yazılmış bir istemciyle.
- **Hazırlanmış bir sayfanın isteği birkaç mikrosaniye daha uzun sürer.** Sunucu her istekte sunulan
  klasörü, ardından sayfanın kaynağını ona göre açar: `strace` ile sayıldığında 0.1.11'den bir
  `openat`, bir `close` ve bir `lseek` fazla. 7 satırlık hazırlanmış bir sayfanın isteği medyanda
  0.144 ila 0.198 ms'ye karşılık 0.179 ila 0.206 ms sürdü ve en hızlı isteği her çalıştırma çiftinde
  0.1.11'inkinden 6 ila 16 µs yukarıdaydı.
- **Bunun dışında sayfalar, çalıştırmaların aralıkları içinde, 0.1.11'deki kadar hızlı yanıt
  verir.** 196 satırlık programın düzenlenmesinden sonraki ilk istek 37.36 ila 40.29 ms'ye karşılık
  36.69 ila 37.18 ms, `fib(27)` ise 33.89 ila 34.57 ms'ye karşılık 32.51 ila 34.19 ms sürdü. Yeni
  bir sürecin ilk isteği bir çalıştırmada, diğer yükün en az olduğu çalıştırmada daha yüksekti; bir
  modülün düzenlenmesinden sonraki ilk istek ise diğer süreçlerin 0.59 ve 0.61 işlemcisiyle
  karşılaşan iki çalıştırmada. `math.rs` aynı adımlarla 3.33 ila 3.38 ms'ye karşılık 3.43 ila 3.47
  ms sürdü; yan yana, kurulu 0.1.11 ile 0.1.11 kodu ve 0.1.12 kodu, ikisi de aynı yolla derlenmiş
  olarak, onu koda uyan bir sıra olmadan yanıtladı.
- **Arayüzün dört yolu:** ilk çalıştırmada, diğer süreçlerin 0.12 işlemcisiyle, her satır değişmemiş
  bir sayfa için 0.1.11 bölümünün aralığı içinde ya da en fazla 0.006 ms, bir değişiklikten sonra en
  fazla 0.38 ms yukarısındaydı. Diğer iki çalıştırma 1.67 ve 2.08 işlemciyle karşılaştı ve daha
  yüksekti.
- **Program yüzde 2.2 daha büyüktür:** kurulu hâliyle 0.1.11'in 1,487,272 baytına karşılık 1,520,104
  bayt. Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar 14.07 ila 14.80 s'ye
  karşılık 14.64 ila 14.78 s sürer.

### 0.1.12'nin doğrulanması

- `tests/acceptance.rs` içinde 93 test var, hepsi Linux'ta. Bunların 92'si gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- "Rusterpret Debugger" ajanının ilk aday sürüm `b63f9d5` üzerinde, Linux makinesinde, HTTP
  üzerinden ve kodu okuyarak, kodu 0.1.11'inki olan `8aa9c5d` commit'ine karşı yaptığı bağımsız
  denetim: hiçbir değiştirme olmadan iki yanlış başarı, yani kipi 000 olan bir dosya için 4 yerine 0
  bayt veren `describe` ve eksik bir dosyaya giden bir bağlantı üzerinden, 0.1.11'in 403 ile
  reddettiği yerde o dosyayı oluşturan `write`; bir de başka bir durum koduyla beş yanıt: gizli bir
  ada taşınan bir bağlantı (400, 403 oldu), hiçbir yere götürmeyen bir bağlantının üzerine taşınan
  eksik bir dosya (403, 404 oldu), onun üzerine taşınan var olan bir dosya (403, 400 oldu), hiçbir
  yere götürmeyen bir bağlantının okunması (403, 404 oldu) ve `read`, `move` ve `remove` için bir
  klasörün yerindeki bir dosya (404, 500 oldu). Yedisi de artık 0.1.11'deki gibi yanıt verir. Ajan
  kodu, bir yolu hâlâ denetleyip adıyla kullanan yerler için okudu; bunları yukarıdaki bölüm
  listeler. Ayrıca üç yeni testin bir retten sonra sunulan klasörü karşılaştırmadığını, bir
  değiştirmeden sonra tam yanıtı şart koşmadığını ve bir sayfanın oluşturduğu bir bağlantının
  testinde dışarıdaki klasörü karşılaştırmadığını buldu; üçü de artık bunu yapıyor. Ajan bir klasörü
  değiştiren testleri çalıştırmadı, çünkü kullanabileceği portlar testlerin aldığı boş portları
  içermiyor.
- Aynı ajanın ikinci aday sürüm `e1760f1` üzerinde yaptığı fark denetimi (delta): iki yanlış başarı
  ve beş durum kodu 0.1.11'deki gibi yanıt verir; ilk matrisinin 22 durumu ve örnekler de öyle.
  Değiştirme olmadan farklı olan iki `move` yanıtı daha buldu: gizli bir dosyaya giden bir bağlantının
  üzerine taşınan var olan bir dosya 400, eksik bir dosya 404 verdi; 0.1.11 ise yeni yolu 403 ile
  reddediyordu. Bunlar artık 0.1.11'deki gibi yanıt verir. Ayrıca okumaların testinin, değiştirmenin
  hedeflendiği okumada gelmesini şart koşmadığını buldu; değiştirme yapan iki test de artık bunu
  şart koşuyor.
- Her yeni durum, düzelttiği koda karşı çalıştırıldı: arayüzün işlemleri yalnızca duyuru eklenmiş
  0.1.11 koduna karşı çalıştı ve orada 15 işlemin hepsi üç yolun her biri üzerinden dışarıya ulaştı;
  okumalar aynı duyurularla 0.1.11 koduna karşı çalıştı ve orada 6 değiştirmeden 5'i dışarıda
  duranla yanıt verdi; bir teslim bekletilirken bağlantı oluşturan sayfa, arayüz olmadan 0.1.11'e
  karşı çalıştı ve orada dışarıdaki dosya teslim edildi; bağlı bir yolun bulunmadığı bir sistemde
  izlenen yol da var olmayan yolları arayan bir derlemede zorlandı.
- "Rusterpret Debugger" ajanının Apple M5 Max ve macOS 27.0.1 olan MacBook üzerindeki bağımsız
  denetimleri; bir çağrı ya da bir okuma çalışırken bir klasörü değiştiren yedi test, ajan bunları
  çalıştırmadığı için, kararlaştırıldığı gibi dışarıda bırakıldı:
  - Kodu yayımlanan kod olan üçüncü aday sürüm `3f7f65c`: 85 test geçti, belgelerin testi çeviriler
    henüz bitmediği için başarısız oldu ve 2 test yok sayıldı. Arayüzün 15 reddinin hepsi Linux'taki
    gibi yanıt verdi ve kipi 000 olan bir dosya `describe` içinde 4 bayttı. `files.rs` dosyasının 70
    yanıtı native Rust ile bayt bayt aynıydı ve sınır sayfasının 24 çağrısı `--api` ile ve onsuz
    native program gibi yanıt verdi.
  - Yayının aday sürümü `714fb6c`: `cargo test` 86 geçen, hiç başarısız olmayan ve 2
    yok sayılan testle bitti.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `714fb6c` commit'inin
  yalıtılmış bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar:
  programın ve fuzz paketinin biçimlendirmesi ve lint'i, 93 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (92 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP
  için resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33
  denetim), yeni seed 1796380184 ve 20,000 turla, incelemenin her sayfasını çalıştıran derin rastgele
  çalıştırma, dört hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve
  `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü
  betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş
  bir zamanlama yok ve çalıştırma bunu söylüyor.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun belirttiği sonucu verdi. Tek bir satır tekrarlanmadı: bir sayfayı tarayıcıda açmak,
  çünkü o makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.

### 0.1.12'nin yayını

2026-12-04 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.12` etiketli `6b6a426` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.12 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.12'yi crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 10.4 saniye, derleme 8.6 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.0 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,516,368 bayttır, checkout içindeki derlemeden 3,736 bayt az. Bu konu incelenmedi.
- Kurulan komutla, `--api` ile yeni çağrılar: `about.html` dosyasına sembolik bir bağlantı oluşturan, onu taşıyan ve dosyayı onun üzerinden okuyan bir sayfa `Ok(()) Ok(()) Ok(556)` yanıtını verdi ve `about.html` 556 bayttır. `doppelt.rs` dosyasının yanındaki `doppelt` dosyası `/doppelt` adresini programa bıraktı; program `X-Rusterpret-Hidden: doppelt` ile `7` yanıtını verdi ve günlük `note: doppelt.rs takes precedence over doppelt` yazdı.
- Bir güncelleme: `rusterpret` 0.1.11'i içeren bir dizin için çalıştırılan aynı satır, onu 9.6 saniyede 0.1.12 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 20.2 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.11'in klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.12'yi kurdu. Toplam 38.9 saniye, derleme 9.0 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 15.1 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.12` etiketli `6b6a426` commit'indeki yeni bir klonu `cargo test` ile 93 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.12'de henüz desteklenmeyenler

0.1.11 için listelenen her şey hâlâ geçerli. Ek olarak:

- **Yolu denetim ile teslim arasında değişen bir dosya**, yeni yol sunulan klasörün içindeki bir
  dosyaya götürdüğünde de 404 ile yanıtlanır.
- **`move`, denetim ile yeniden adlandırma arasında yeni yolunda beliren bir dosyanın üzerine
  yazabilir**, çünkü standart kütüphanede bir dosyanın üzerine yazmayı reddeden bir yeniden
  adlandırma yoktur. Üzerine yazılan dosya sunulan klasörün içinde durur. 0.1.11 de aynısını
  yapıyordu.
- **Bağlı bir yolu olmayan bir dosya sisteminde** arayüz, 0.1.11'in okuyup yazdığı yerde, bir
  bağlantı üzerinden okumaz ve yazmaz ve 500 ile yanıt verir.
- **Bir çağrı çalışırken bir klasörü değiştiren testler**, 0.1.11'in dördü ve üç yeni test, bir
  Mac'te çalışmadı.

### 0.1.12'deki hatalar ve öğrettikleri

- **Bir türün tek bir yeri düzeltildi, diğerleri aranmadı.** 0.1.11 bir sayfanın çağrılarını bağladı
  ve arayüzün işlemlerini açık iş olarak adlandırdı. Bir dosyanın teslim edilmesi, bir sayfanın
  kaynağı ve derleyici de bir yolu aynı şekilde denetleyip daha sonra kullanıyordu ve kimse onları
  adlandırmamıştı. Bağlantılarla ilgili karar, bir sayfanın bir bağlantısının hangi okuyucuları
  dışarı götürebileceğini sorduğunda ortaya çıktılar. Kural: bir hata türü düzeltildiğinde, aynı
  biçimdeki her yer kodda aranır, burada ardından aynı yolun kullanıldığı her yol denetimi, ve her
  biri düzeltilir ya da açık iş olarak adlandırılır.
- **Zayıf bir denetimi koruyan bir kural onu gizledi.** Arayüz açıkken bağlantılar için verilen 501,
  sayfaların bir yolu denetleyip daha sonra kullanan üç yeri istismar etmesini engelledi ve bu yerler
  olduğu gibi kaldı. Kural: zayıf bir denetimi koruyan bir kısıtlama, koruduğu denetimle birlikte, o
  denetim üzerinde açık iş olarak yazılır.
- **Henüz var olmayanı değerlendiremeyen bir denetim.** Hedefi var olmayan bir bağlantıya
  oluşturulurken izin verilir ve daha sonra oluşturulan bir klasör onu dışarı götürebilir. Yalnızca
  bir yolun kullanımı değerlendirilebilir. Kural: bir sınır her kullanımda, kullanılan nesne
  üzerinden denetlenir.
- **Saldırılara karşı denetlenen ama eski yanıtlara karşı denetlenmeyen yeni bir yöntem.** İlk iki
  aday sürüm bir klasörü değiştiren her testi geçti ve yine de dokuz sıradan durumu 0.1.11'den farklı
  yanıtladı: hiçbir yere ya da gizli bir dosyaya götüren bağlantılar, bir klasörün yerindeki bir
  dosya, okunmasına izin verilmeyen bir dosya. Yolla yapılan denetim bu yanıtları bir yan etki
  olarak vermişti ve kimse onları yazmamıştı. Kural: bir yolun çözümlenme biçimi değiştirildiğinde,
  önceki sürümün bir yolun uç durumları için verdiği yanıtlar bir tablo olarak alınır ve saldırı
  testlerinden önce karşılaştırılır; bir reddin testi de hiçbir şeyin değişmediğini denetler.
- **Kopyalanmak yerine tarif edilen bir beklenen çıktı.** Bir Mac için adımlar `install.txt`
  dosyasının her tablosunda üç satır bekliyordu. İsteklerin tablosunda çalıştırma başına iki satır
  vardır. Kural: talimatlardaki beklenen çıktı gerçek bir çalıştırmadan alınır.
- **Kendiliğinden başlaması beklenen bir ölçüm.** Bu sürümün ölçümü saat 04:12'de, makinenin diğer
  işleriyle kararlaştırılmış sakin bir zaman aralığında, yayın üzerindeki çalışmanın beklemek için
  durduğunda geride bıraktığı bir süreçle başlayacaktı. Süreç onunla birlikte sona erdi ve hiçbir
  şey ölçülmedi. Ölçüm saat 10:07'de, yoğun bir makinede çalıştı. Kural: kendi çalıştırmasını
  bekleyen, o bitene kadar onun başında kalır; sakin bir zaman aralığını bir zamanlayıcı değil,
  ölçen kullanır.

## 0.1.11 (2026-12-04)

0.1.11, bir yolun denetimi ile kullanımı arasındaki boşluğu kapatır. 0.1.10'a kadar bir sayfanın yol
alan her çağrısı sunulan klasörün sınırını o yolda denetliyor, ardından aynı yolu sisteme veriyordu;
sistem de onu yeniden izliyordu. Yoldaki bir klasör arada sembolik bir bağlantıyla değiştirildiğinde
çağrı sunulan klasörün dışına çıkıyordu: 0.1.10'un koduyla, böyle bir değiştirmeden sonra 22
çağrının 20'si dışarıdaki dosyalara ulaştı, programlar için arayüz açıkken de 21 çağrının 17'si.
Artık her yol, sunulan klasörün açık bir tanımlayıcısından başlayarak klasör klasör yürünür;
yürüyüş kendisinin okumadığı hiçbir bağlantıyı izlemez ve son ad, onu tutan açık klasöre göreli
olarak kullanılır. Yürüyüş sessiz bir hatayı da düzeltir: kendisine işaret eden bir bağlantının
`fs::symlink_metadata` sonucu `FilesystemLoop` idi; native Rust ise bağlantıyı verir. Bir sayfa artık
çalışma klasörünü değiştirebilir ve bir dosyanın zamanlarını ayarlayabilir. Bir Mac'teki bir denetim
iki fark daha buldu ve bunlar düzeltildi: macOS'te `fs::canonicalize`, ardından `/` gelen bir
dosyayı kabul eder; sondaki bir eğik çizgi de, Linux'tan farklı olarak, bir bağlantıyı izler. Bu
bölüm ayrıca yayımlanan 0.1.10'un MacBook'taki denetimi geçtiğini kaydeder. Programlar için arayüzün
işlemleri değişmedi. 0.1.11 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Yayımlandıktan sonra bir Mac'te 0.1.10

"Rusterpret Debugger" ajanı yayımlanan 0.1.10'u, yani `f6ded2a` üzerindeki `v0.1.10` etiketini,
2026-12-03 tarihinde yaklaşık 22:29'dan itibaren `CONTRIBUTING.md` içindeki "Checking a Mac by
hand" adımlarıyla denetledi; proje sahibine ait, modeli olarak `Mac17,6` ve `arm64` üzerinde macOS
27.0.1 (derleme `26A434`) yazdıran, 18 mantıksal işlemcili ve 64 GiB bellekli Apple M5 Max'li
MacBook'ta ve sabitlenmiş toolchain ile (`rustc 1.102.0-nightly 5f4effd57`).

- **crates.io'dan sıfırdan üç kurulum**, `measure.py` ve `install` aşamasıyla: rustup 1.1, 2.1 ve
  1.0 saniye, toolchain 20.2, 21.6 ve 18.3 saniye, `cargo install` 10.4, 7.7 ve 9.5 saniye, toplamda
  31.7, 31.4 ve 28.8 saniye sürdü. Boş bir önbellek klasörüyle ilk başlatma 8.07, 8.09 ve 8.04
  saniye, ondan sonraki ilk istek 158.80, 164.97 ve 159.31 ms sürdü. Çalıştırma başına 4,433 olmak
  üzere 13,299 yanıtın hepsi beklenen durum kodunu, gövdeyi, sürümü ve hazırlık durumunu taşıyordu.
  Mac'in yük ortalaması her çalıştırmada 0.9'un üzerinde kaldı: en uzun beklemelerden sonra 6.39,
  5.11 ve 5.02.
- **Bir kullanıcının çalıştırdığı gibi kurucu**, etiketten alınmış ve `install.sh` ile bayt bayt
  aynı, 0.1.10'u boş bir ana dizine 23.234 saniyede kurdu. Sunucu adresini 8.687 saniye sonra
  yazdırdı, sayfa 8.846 saniye sonra `42` yanıtını verdi; `6 * 7` ifadesi `6 * 8` olarak
  değiştirildikten sonra da değişikliğin başlamasından 12 ms sonra `48` yanıtını verdi.
- **Testler:** `cargo test` 0 çıkış koduyla sona erdi: 88'i geçti, hiçbiri başarısız olmadı,
  benchmark ve `endurance` ölçümü yok sayıldı, derlemeyle birlikte 91.788 saniyede. Ajanın çalışma
  düzeneği (harness) sunucuların portlarını kendisine ayrılmış bir aralıkta tuttu; etiketin kaynağı
  ve testleri değişmedi. Açıldıktan sonra değiştirilen bir klasörün testi, sitenin içindeki hedef
  için de dışındaki hedef için de 200 durum koduyla `bound true` ve `Err(NotADirectory)` yazdırdı;
  iki hedef de her girdisini adı, boyutu ve zamanıyla korudu, bağlantı yerinde kaldı ve kenara
  taşınan klasör boştu. Olaylar Mac'in sırasını gösterir: `zwei`, `x.txt` ve `tief` girdilerinden
  önce listelendi ve boşaltıldı.
- **Saklama örneği:** A-101 için iki `POST` isteğinin ikisi de `Location: /vorgaenge?erledigt=A-101`
  ile 303 yanıtını verdi, dosya A-101 değerini bir kez içeriyordu ve yeniden başlatmadan sonra liste
  onu tamamlanmış olarak gösterdi. `.daten` klasörü `555` iken A-102 için `POST` isteği
  `Permission denied (os error 13)` ile 500 yanıtını verdi ve dosya bayt bayt değişmeden kaldı.

Çalıştırılmayan: sakin bir Mac'te 0.1.9'a karşı benchmark, yani proje sahibinin serbest bıraktığı
beşinci adım.

### Bir yol denetlendiği yerde kullanılır

Bir sayfanın yol alan her çağrısı artık tek bir yürüyüşten (walk) geçer: `src/main.rs` içindeki
`Walk`. Yürüyüş, sunulan klasörün bir isteğin bir kez açtığı tanımlayıcısından, sayfanın çalışma
klasöründen ya da bir çağrının adlandırdığı açık klasörden (bir listeleme girdisinin `fstatat`
çağrısı) başlar. Yolu her seferinde bir ad alarak ilerler:

- Yol üzerindeki bir klasör, kendinden önceki klasöre göreli olarak, `O_NOFOLLOW` ve `O_DIRECTORY`
  ile, Linux'ta `O_PATH` ile, macOS'te `O_EXEC` ile açılır; böylece bir sayfanın arayabildiği ama
  okuyamadığı bir klasörün içinden, native olarak olduğu gibi, geçilebilir.
- Yol üzerindeki bir bağlantıyı sistem izlemez. Yürüyüş onu açık klasörüne bağlı bir yol üzerinden
  okur ve hedefiyle devam eder: o klasöre göreli olarak ya da mutlak bir hedef için kökten. 40
  bağlantıdan sonra, Linux'un yaptığı gibi, `FilesystemLoop` ile yanıt verir.
- `..` açık klasör üzerinden yukarı çıkar. Sunulan klasörün kendisinde onu terk eder; bu, klasörün
  aygıtından ve inode'undan tanınır ve dışarıda biten bir yol eskisi gibi reddedilir. Yukarı çıkan
  bir yürüyüş sonunda bir kez daha denetlenir: ulaştığı klasörden sunulan klasöre kadar yukarı
  doğru. Bir sayfa içinde çalışırken başka bir programın sunulan klasörün dışına taşıdığı bir
  klasörden yukarı doğru çıkılamaz.
- Son ad sisteme, onu tutan açık klasöre göreli olarak verilir: `std::fs::Dir` üzerinden `openat`,
  `fstatat`, `mkdirat`, `unlinkat` ve `renameat`. Standart kütüphanenin böyle bir çağrısı olmadığı
  yerde, yani izinlerin değiştirilmesi, kipi (mode) belirtilen bir klasör, sembolik ya da sabit bir
  bağlantı ve bir bağlantının okunması için, çağrı açık klasörün kendisini adlandıran bir yol alır:
  Linux'ta `/proc/self/fd/<descriptor>/<name>`, macOS'te `/.vol/<device>/<inode>/<name>`. İkisini de
  sunmayan bir dosya sisteminde bu çağrılar 501 ile sona erer; bir bağlantının üzerinden geçen bir
  yol da.
- `fs::read` ya da `fs::metadata` gibi son bağlantıyı izleyen bir çağrı, onu yürüyüşte çözümler ve
  ardından adı `O_NOFOLLOW` ya da onun karşılığıyla kullanır. Arada orada bir bağlantı belirirse
  yürüyüş yeniden başlar.
- İki yer sisteme hâlâ daha uzun bir yol verir ve ikisi de onun üzerinden bir dosya kullanmaz:
  `fs::canonicalize`, yürüyüşün ulaştığı yolun yazılışını sisteme sorar, ki bu macOS'te klasörün
  tuttuğu yazılıştır, ve onu yalnızca sunulan klasörün içinde duruyorsa ve aygıtı ve inode'u ile
  yürüyüşün bulduğu dosyayı adlandırıyorsa tutar; `remove_dir_all` ise, 0.1.9'dan beri olduğu gibi,
  bir üst düzeyin listelemesini bulmak için listelediği klasörlerin yollarını tutar.

0.1.10'un kuralları kalır: sunulan klasörün dışında biten bir yol, bir sayfanın oluşturduğu ve
dışarı götürecek bir bağlantı ve arayüz açıkken gizli bir ad, 501 ve sayfanın verdiği yolla
reddedilir. Bir listeleme girdisinin gizli olup olmadığına artık açık klasör üzerinden de karar
verilir.

`a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` bunu
gösterir. `tests/programs/border.rs` sayfası `tor` altındaki yollar üzerinde 24 çağrı içerir: okuma,
`..` içeren bir yol, mutlak bir yol, yazma, oluşturma, sona ekleme, bir dosyanın ve bir bağlantının
meta verileri, bir listeleme ve girdilerinin meta verileri, kanonik bir yol, izinler, bir bağlantıyı
okuma ve oluşturma, sabit bir bağlantı, klasör oluşturma ve silme, bir dosyayı silme, yeniden
adlandırma ve kopyalama, `remove_dir_all`, çalışma klasörünün değiştirilmesi ve bir dosyanın
zamanları. `RUSTERPRET_GATE` ayarlıyken sunucu denetlediği her yolu duyurur ve onu kullanmadan önce
bekler. Test her çağrıyı önce bir kez değiştirme olmadan, ardından böyle her duyuru için bir kez
çalıştırır ve o anda `tor` klasörünü kenara taşıyıp yerine, sitenin dışında duran ve aynı adları
başka içeriklerle tutan bir klasöre giden bir bağlantı koyar. Bunu `--api` ile ve onsuz yapar, her
yanıtı native programın değiştirilmemiş bir klasör üzerindeki aynı çağrısıyla karşılaştırır ve her
çalıştırmada olayları, dışarıdaki klasörü öncesinde ve sonrasında, kenara taşınan klasörü ve yanıtı
yazdırır. Dışarıda hiçbir şey değişmez. Bir çağrının son denetiminden sonra yanıt native yanıttır ve
kenara taşınan klasör, native çağrının orada bıraktığını tutar; sanki çağrı değiştirmeden hemen önce
gelmiş gibi. İki yollu bir çağrının daha önceki bir denetiminden sonra, sonraki yol bağlantıyla
karşılaşır ve 501 ile reddedilir.

Aynı test, denetiminin sonuna yalnızca duyuru eklenmiş 0.1.10 koduna karşı, desteklediği 22 çağrı
için şu sonucu verdi (`research/2026-12-03-border/swap-with-0.1.10.txt`):

| Arayüz olmadan | Arayüz açıkken |
| --- | --- |
| 13 çağrı dışarıdaki klasörü değiştirdi: yazma, oluşturma, sona ekleme, izinler, bir bağlantı, sabit bir bağlantı, iki tür klasör oluşturma, bir klasörü ve bir dosyayı silme, yeniden adlandırma, kopyalama ve orada girdileri silen `remove_dir_all` | 11 çağrı dışarıdaki klasörü değiştirdi: aynıları; ama arayüz açıkken reddedilen bağlantı oluşturma olmadan ve oradaki klasörü silmeye çalışan ve sistem tarafından yalnızca boş olmadığı için durdurulan `remove_dir_all` olmadan |
| 7 çağrı dışarıda duranla yanıt verdi: üç şekilde okuma, dosyanın boyutu, bir listeleme, girdilerinin boyutları ve dışarıdaki klasörü adlandıran kanonik bir yol | 5 çağrı dışarıda duranla yanıt verdi: üç şekilde okuma, dosyanın boyutu ve kanonik yol |
| bir bağlantının `symlink_metadata` ve `read_link` sonuçları iki klasörü birbirinden ayırt edemeyen yanıtlar verdi | listeleme ve girdileri gizli olarak reddedildi, çünkü bir girdinin denetimi onun yolunu yeniden okudu |

Arayüz açıkken 17 çağrı dışarıya ulaştı: orada bir şeyi değiştiren 11 çağrı, orada duranla yanıt
veren 5 çağrı ve oradaki klasörü silmeye çalışan `remove_dir_all`.

İkinci bir test, `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it`,
bir sayfanın çalışma klasörünü `tor/unter` olarak değiştirir, o anda `tor` klasörünü sitenin dışına
taşır ve sayfaya `../datei.txt` dosyasını okutur. Yanıt yolla birlikte 501'dir. Yukarı çıkan bir
yürüyüşün sonundaki denetim olmadan sayfa, dışarı taşınan klasördeki dosyayı okudu.

Linux'ta, bağlı bir yolun bulunmadığı bir sistemde izlenen yol, `/proc/self/fdX` ve `/.volX` arayan
bir derlemeyle zorlandı: dışarıda hiçbir şey değişmedi; bağlı bir yola ihtiyaç duyan beş çağrı ve
yolu bir bağlantının üzerinden geçen her çağrı 501 ile sona erdi, değiştirilen klasörle karşılaşan
bir yol da; değiştirmeden sonraki bir listeleme ise 0.1.10'un 501'iyle
(`research/2026-12-03-border/swap-without-a-bound-path.txt`).

### Kendisine işaret eden bir bağlantı

`fs::symlink_metadata` ve `fs::read_link` bir bağlantıyı tarif eder ve onu izlemez. 0.1.10'a kadar
sınırın denetimi, bir bağlantının nereye götürdüğünü görmek için onu, bu çağrılar için de, sonuna
kadar izliyordu; kendisine işaret eden bir bağlantı da bu denetimi `FilesystemLoop` ile
sonlandırıyordu ve sayfa bunu sistemin yanıtı olarak alıyordu. Native Rust bağlantının meta
verilerini verir. `tests/programs/files.rs` dosyasının yeni 32 numaralı durumu bunu
`fs::symlink_metadata` için buldu; 0.1.10'un koduyla bu, o durumun farklı olan tek yanıtıdır. Artık
denetim bağlantıyı eskisi gibi izler, ama sonuna kadar çözümlenemeyen bir bağlantı, onu izlemeyen
bir çağrının yanıtını artık değiştirmez.

### Sondaki bir eğik çizgi

Sonunda eğik çizgi bulunan bir ad artık hiçbir zaman sisteme verilmez. Linux ve macOS onu farklı
ele alır ve bunu iki sistemdeki native karşılaştırma buldu (`research/2026-12-03-border`): eğik
çizgiden önceki son ad bir bağlantı olduğunda macOS onu karşılaştırmanın her çağrısı için izler; bu
yüzden `link/` için `rmdir` bağlantının adlandırdığı klasörü siler, `link/` için `mkdir` bağlantının
eksik hedefini oluşturur ve `link/` için `rename` o klasörü yeniden adlandırır. Linux onu orada
hiçbir zaman izlemez: `rmdir` ve `rename` için `NotADirectory`, `mkdir` için `AlreadyExists` ile
yanıt verir. Eğik çizgisiyle sisteme verilen ad, macOS'in yürüyüşün okumadığı bir bağlantıyı
izlemesine yol açardı. Yürüyüş artık böyle bir bağlantıyı bir Mac'te kendisi izler, Linux'ta hiçbir
zaman izlemez; yorumlayıcı da bir dosyadan, eksik bir addan ve bir bağlantıdan sonra gelen bir eğik
çizgi için her sistemin hatalarını verir: `file/` için `mkdir` macOS'te `NotADirectory`, Linux'ta
`AlreadyExists` ile yanıt verir; `File::create` ile `new/` oluşturmak macOS'te `NotFound`, Linux'ta
`IsADirectory` ile yanıt verir. `files.rs` dosyasının yeni bir durumu böyle 36 çağrıyı iki sistemde
de çalıştırır ve her yanıtı ve ardından klasörün durumunu native programla karşılaştırır.
"Rusterpret Debugger" ajanı aynı çağrıları MacBook'ta native bir program olarak çalıştırdı; macOS'in
kurallarını Linux'ta uygulayan bir derleme 36 çağrının hepsi için klasörün aynı durumlarını, 34'ü
için de aynı yanıtları verdi; diğer ikisi, bir klasörün ve bir klasöre giden bir bağlantının
`unlink` çağrısı, yalnızca çekirdeğin verdiği hatada farklıdır: Linux'ta `IsADirectory`, macOS'te
`PermissionDenied`.

### macOS'te kanonik bir yol

Bir Mac'te `file.txt/` için `fs::canonicalize` dosyanın yolunu verir; Linux ise `NotADirectory` ile
yanıt verir. "Rusterpret Debugger" ajanı bunu, MacBook'ta 200 durum koduyla `NotADirectory`
yanıtını veren `d787ef8` aday sürümünde buldu. macOS'te `realpath`, çekirdeğin bir çağrısı değil, C
kütüphanesinin bir döngüsüdür (Apple'ın Libc'sindeki `stdlib/FreeBSD/realpath.c`): boş parçaları ve
`.` parçasını atlar; `..` da çözümlediği son parçayı, bir dosyadan sonra da, kaldırır. Bir Mac'te
`fs::canonicalize` için yürüyüş artık aynısını yapar: `file/` ve `file/.` dosyayı, `file/..` onun
klasörünü adlandırır, `file/x` ise `NotADirectory` olur. `files.rs` dosyasının on yolu daha bunu iki
sistemde de denetler.

### Çalışma klasörü ve bir dosyanın zamanları

`std::env::set_current_dir`, sayfanın çalışma klasörünü isteğin geri kalanı için değiştirir. Bu
klasör sunulan klasörün altında durmak zorundadır, açık bir klasör olarak tutulur ve göreli yollar
oradan başlar; `fs::canonicalize` ve `std::env::current_dir` için de. Bir sonraki istek, native bir
programın başlatıldığı klasörde başlaması gibi, yeniden sunulan klasörde başlar.

`File::set_times` ve `File::set_modified` zamanları açık dosya üzerinden ayarlar: Linux'ta, bir
zamanın dışarıda bırakılabildiği (`UTIME_OMIT`) ya da şimdiki ana ayarlanabildiği (`UTIME_NOW`)
`futimens` ile, macOS'te ise macOS standart kütüphanesinin değiştirilme, erişim ve oluşturulma
zamanları için kullandığı `fsetattrlist` ile. Linux'ta bir dosyanın oluşturulma zamanı ayarlanamaz;
bu yüzden Linux'ta yorumlanan bir macOS sayfası bunun için `Unsupported` alır.

`files.rs` dosyasının yeni bir durumu ikisini de native Rust ile karşılaştırır: nanosaniyeli iki
zaman, 1970'ten önceki bir zaman, yalnızca okumak için açılmış bir dosya üzerinden ayarlanan
zamanlar, boş bir zaman kümesi ve bir klasöre geçen, orada okuyup yazan, `..` ile yukarı çıkan, bir
dosyaya ve eksik bir klasöre geçemeyen ve geri dönen bir sayfa.

### Testler

90 test, 0.1.10'dakinden iki fazla:

- `a_folder_swapped_for_a_link_between_the_check_and_the_use_of_a_path_keeps_the_call_inside` ve
  `a_page_climbs_no_higher_than_the_served_folder_from_a_folder_moved_out_of_it` yukarıda
  anlatılmıştır.

`tests/programs/files.rs` üç durum daha içerir; bunlar da diğerleri gibi native Rust ile iki kez
karşılaştırılır: 32, aranabilen ama okunamayan bir klasör, bağlantı zincirleri, kendisine işaret
eden bir bağlantı, sondaki eğik çizgiler, bir bağlantı üzerinden izinler, bir bağlantının altında
kipi (mode) belirtilen bir klasör ve sunulan klasörü terk edip geri dönen mutlak bir yol ile; 33, bir
dosyanın zamanları ve çalışma klasörü; 34, sondaki bir eğik çizgiyle yapılan 36 çağrı. 25 numaralı
durum `fs::canonicalize` için on yol daha içerir.

`rust_outside_the_scope_is_reported`, desteklenmeyen bir çağrı olarak `std::env::set_current_dir`
kullanıyordu. Artık hâlâ 501 ile yanıtlanan `std::os::unix::fs::chown` kullanır.

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile, 2026-12-03 tarihinde 23:34 ile ertesi günün
00:02'si arasında, 0.1.1 ila 0.1.10'un sayılarıyla makinenin aynı başlatılışından sonra ve kodu
yayımlanan kod olan `e5d4f0e` commit'i üzerinde ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause`
aşamasında satır başına 15 başlatma, `pages` aşamasında da sürüm başına bir çalıştırma yapıldı.
Benchmark, ilk başlatmalar ve `pause` ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle
`rusterpret` 0.1.10'a karşı dönüşümlü olarak çalıştı. Arayüzün dört yolu ve sıfırdan bir kurulum
için 0.1.10'un sayıları kendi bölümündekilerdir. `endurance` ölçümü ile `written` ve `long`
aşamaları çalıştırılmadı. Diğer süreçleri sayan her çalıştırma sırasında bu süreçler 0.04 ila 0.09
işlemci kullandı. Sayılar, yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Linux'ta sıfırdan bir kurulum,** tek seferlik kurulum olarak 41.8 ila 43.4 saniye sürer, 0.1.10
  için 42.2 ila 42.6 saniyeye karşılık. Ondan sonra sunucunun bir başlatılmasından sonraki ilk istek
  `examples/calculator.rs` için 29.5 ila 30.1 ms, `examples/vorgaenge` sayfası ve modülü için 47.9
  ila 49.6 ms sürer. Değişmemiş bir istek 0.28 ila 0.29 ms ve 0.39 ila 0.51 ms, bir değişiklikten
  sonraki ilk istek ise kaydetmenin bitişinden itibaren sayıldığında 6.2 ila 6.3 ms ve 22.4 ila 22.7
  ms sürer; istemci Python ile yazılmıştır.
- **Sayfalar, iki derleme arasındaki fark içinde, 0.1.10'daki kadar hızlı ya da daha hızlı yanıt
  verir.** Hazırlanmış 7 satırlık bir sayfanın bir isteği 0.174 ila 0.194 ms'ye karşılık 0.144 ila
  0.165 ms, 59 satırlık programın bir düzenlemesinden sonraki ilk istek 8.26 ila 8.37 ms'ye karşılık
  8.09 ila 8.17 ms, zaten saklanmış bir kayıt 0.477 ila 0.507 ms'ye karşılık 0.415 ila 0.420 ms
  sürdü; başlatma, bir düzenlemeden sonraki diğer ilk istekler, adım sınırı ve yeni bir kaydın
  saklanması 0.1.10'daki kadar sürdü. `fib(27)`, 32.36 ila 33.37 ms'ye karşılık 33.47 ila 33.78 ms
  sürdü; `numbers.rs` ve `math.rs` de aynı adımlarla biraz daha yüksekti. Yan yana ölçüldüğünde, her
  biri paketlenmiş bir crate'ten derlenmiş 0.1.10 kodu ve 0.1.11 kodu `fib(27)`, `math.rs`,
  `integers.rs` ve `numbers.rs` programlarını eşit hızda ya da 0.1.11 ile daha hızlı çalıştırdı;
  çalışma kopyasından derlendiğinde `math.rs`, 0.1.11 ile yüzde 2.2 daha yüksekti. Kurulan 0.1.10,
  `fib(27)` programını bu makinede kendi kodundan yapılan her derlemeden daha hızlı çalıştırdı: fark
  kodu değil derlemeyi izler.
- **Arayüzün dört yolu**, on altı satırın hepsinde, 0.1.10 bölümündeki kadar sürer.
- **Program yüzde 3.1 daha büyük:** kurulduğu hâliyle 0.1.10'un 1,442,272 baytına karşılık
  1,487,232 bayt. Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar 14.34 ila 14.70
  s sürer; 14.40 ila 14.56 s'ye karşılık.

### 0.1.11'in doğrulanması

- `tests/acceptance.rs` içinde 90 test var, hepsi Linux'ta. Bunların 89'u gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- Her yeni durum, düzelttiği koda karşı çalıştırıldı: denetim ile kullanım arasında değiştirilen bir
  klasörün testi yalnızca duyuru eklenmiş 0.1.10 koduna karşı çalıştı ve orada arayüz olmadan 22
  çağrının 20'si, arayüzle 21 çağrının 17'si dışarıya ulaştı; sunulan klasörün dışına taşınan bir
  klasörün testi, yukarı çıkan bir yürüyüşün denetimi olmadan çalıştı ve sayfa dışarıdaki dosyayı
  okudu; `files.rs` dosyasının 32 numaralı durumu 0.1.10 koduna karşı çalıştı ve kendisine işaret
  eden bir bağlantının `fs::symlink_metadata` sonucu farklıydı; bağlı bir yolun bulunmadığı bir
  sistemde izlenen yol, var olmayan yolları arayan bir derlemede zorlandı; sondaki bir eğik çizgi
  için macOS'in kuralları da Linux'ta bir derlemede zorlandı ve bu derleme MacBook'un 36 native
  yanıtından 34'ünü verdi; diğer ikisi çekirdeğin kendi hatasıdır.
- "Rusterpret Debugger" ajanının bağımsız denetimleri, Apple M5 Max'li ve macOS 27.0.1 yüklü
  MacBook'ta:
  - İlk aday sürüm `d787ef8`: `files.rs` dosyasının 66 yanıtından 64'ü native Rust ile aynı; diğer
    ikisi macOS'te `file.txt/` için kanonik yol, aday sürümün sessiz bir hatası (bkz. "macOS'te
    kanonik bir yol"). Ajanın bir programı APFS üzerinde, `/.vol/<device>/<inode>/<name>` üzerinden
    `mkdir`, `symlink`, `link`, `fchmodat` ve `readlink` çağrılarının açılan klasöre, yeniden
    adlandırıldıktan sonra da, ulaştığını ve `O_EXEC` ile aranabilen ama okunamayan bir klasörün
    açıldığını gösterdi. Kodun okunması, bağlı bir yolun bulunmadığı yerde bir bağlantının hâlâ
    yoluyla okunduğunu, bir adın sondaki eğik çizgisini koruduğunu ve sunulan klasörün dışına
    taşınan bir klasörden `..` ile çıkışın denetlenmediğini buldu; üçü de düzeltildi.
  - Sondaki bir eğik çizgiyle yapılan 36 çağrı, native bir program olarak; bunlar macOS'in eğik
    çizgiden önceki bir bağlantıyı izlediğini gösterdi.
  - `b802c8f`: `files.rs` dosyasının 70 yanıtının hepsi, 0 ila 34 numaralı durumlar iki kez, native
    Rust ile bayt bayt aynı; aralarında 36 çağrının her birinden sonraki klasör durumuyla 25, 32, 33
    ve 34 numaralı durumlar; bir klasörün `unlink` çağrısı iki tarafta da `PermissionDenied` ile
    yanıt verdi. Ajanın dışarıda bıraktığı, değiştirilen bir klasörün üç testi dışında 86 test geçti;
    sınır sayfasının 24 çağrısı da `--api` ile ve onsuz, `bound true` ile native program gibi yanıt
    verdi.
  - Yayının aday sürümü `9e42947`: 86 test geçti, hiçbiri başarısız olmadı ve 2 test yok sayıldı;
    geçenlerin arasında belgelerin testi de var. Sınır sayfası, değiştirme olmadan, `bound true` ile
    native program gibi yanıt verdi. Ajan, bir çağrı çalışırken bir klasörü değiştiren dört testi,
    istendiğinde de dışarıda bıraktı, çünkü bir dosyaya süren bir erişim sırasında bir yolun
    değiştirilmesini yeniden üretmiyor. Bu dört test 0.1.11 için bir Mac'te çalışmadı.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `9e42947` commit'inin
  yalıtılmış bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar:
  programın ve fuzz paketinin biçimlendirmesi ve lint'i, 90 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (89 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP
  için resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33
  denetim), yeni seed 1796341570 ve 20,000 turla, incelemenin her sayfasını çalıştıran derin rastgele
  çalıştırma, dört hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve
  `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü
  betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş
  bir zamanlama yok ve çalıştırma bunu söylüyor.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile `e5d4f0e` üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun belirttiği sonucu verdi; HTTP API'si üzerinden gönderilen form ve çalışma klasörünü
  değiştiren yeni sayfa da. Tek bir satır tekrarlanmadı: bir sayfayı tarayıcıda açmak, çünkü o
  makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.

### 0.1.11'in yayını

2026-12-04 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.11` etiketli `29e7cb9` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.11 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.11'i crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 17.6 saniye, derleme 12.3 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 19.8 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,487,272 bayttır, checkout içindeki derlemeden 40 bayt fazla. Bu konu incelenmedi.
- Kurulan komutla yeni çağrılar: çalışma klasörünü `daten` olarak değiştiren, orada bir dosya okuyan ve onun değiştirilme zamanını ayarlayan bir sayfa `true eins 1000000000` yanıtını verdi; `../outside.txt` dosyasını okuyan bir sayfa 501 ve `which lies outside the served folder` ile yanıt verdi; `std::os::unix::fs::chown` fonksiyonunu çağıran bir sayfa 501 ve fonksiyonun adıyla yanıt verdi.
- Bir güncelleme: `rusterpret` 0.1.10'u içeren bir dizin için çalıştırılan aynı satır, onu 9.0 saniyede 0.1.11 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 17.5 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.10'un klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.11'i kurdu. Toplam 33.1 saniye, derleme 8.8 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 16.8 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.11` etiketli `29e7cb9` commit'indeki yeni bir klonu `cargo test` ile 90 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.11'de henüz desteklenmeyenler

0.1.10 için listelenen her şey hâlâ geçerli; 0.1.11'in yanıtladığı çalışma klasörünü ve bir
dosyanın zamanlarını değiştirmek bunun dışındadır. Ek olarak:

- **Bağlı bir yolu olmayan bir dosya sistemi.** Ne `/proc/self/fd` ne de `/.vol` bir açık klasörü
  adlandırdığında, izinlerin değiştirilmesi, kipi (mode) belirtilen bir klasör, sembolik ya da sabit
  bir bağlantı, bir bağlantının okunması ve bir bağlantının üzerinden geçen her yol 501 ile sona
  erer. Linux'ta `/proc` vardır; bir Mac'te `/.vol` MacBook'un APFS birimi üzerinde denendi, bir
  Mac'te başka bir dosya sistemine ait bir birim ise denenmedi.
- **Başka bir program tarafından sunulan klasörün dışına taşınan bir klasör**, bir sayfa onu çalışma
  klasörü ya da bir listeleme olarak açık tutarken, o istek için, native bir programda olduğu gibi,
  altındaki adlarla kullanılabilir kalır. Ondan yukarı çıkmak reddedilir.
- **Bir çağrı çalışırken bir klasörü değiştiren dört test bir Mac'te çalışmadı.** MacBook'ta
  yürüyüş, `files.rs` dosyasının 35 durumuyla, sondaki bir eğik çizgiyle yapılan 36 çağrıyla,
  değiştirme olmadan sınır sayfasıyla ve bir yeniden adlandırmadan sonra
  `/.vol/<device>/<inode>/<name>` kullanan bir programla denetlendi (bkz. "0.1.11'in doğrulanması").
- **Bir dosyanın oluşturulma zamanı** yalnızca bir Mac'te ayarlanabilir.
- **Bir bağlantı zinciri**, Linux'un sınırı olan 40 bağlantıya kadar izlenir; çekirdeği 32'den sonra
  duran bir Mac'te de (başlık dosyalarındaki `MAXSYMLINKS`). Bu okundu, çalıştırılmadı: 33 ila 40
  bağlantılık bir zincir, bir Mac'te native Rust'ın `FilesystemLoop` verdiği yerde yanıt verirdi.

### 0.1.11'deki hatalar ve öğrettikleri

- **Bir anda denetlenen, başka bir anda kullanılan bir sınır.** 0.1.6'dan beri bir sayfa yalnızca
  klasörünün altındaki dosyalara ulaşabiliyordu ve testler bunu dışarı götüren her yol için
  gösterdi. Hiçbiri denetim ile kullanım arasında bir klasörü değiştirmedi; 0.1.10'un koduyla o
  anda yapılan bir değiştirme 22 çağrının 20'sini dışarı çıkardı. Boşluk biliniyordu ve "Open work"
  altında listeleniyordu, ama yalnızca bir olasılık olarak; değiştirmeyi yapan test onun neye
  ulaştığını gösterdi. Kural: bir kaynağı koruyan bir denetim, ardından kullanılan aynı nesne
  üzerinde yapılır, burada açık klasör üzerinde; böyle bir denetimin testi de denetim ile kullanım
  arasında durumu değiştirir.
- **Bir yolu çözümleyen tek şey çekirdek değildir.** İlk aday sürüm adı sondaki eğik çizgisiyle
  sisteme verdi; orada bir bağlantıyı hiçbir zaman izlemeyen Linux'a güveniyordu; macOS ise izler.
  macOS'te `realpath` da kendine ait kuralları olan, C kütüphanesinin bir döngüsüdür. İkisi de ancak
  Mac'te bulundu. Kural: yürüyüşün sisteme verdiği şey, sistemin kendisinin çözümleyeceği hiçbir
  parça taşımaz; sistemin birden fazla çağrısını yapan bir C kütüphanesi fonksiyonu için de o
  kütüphanenin her hedefteki kaynağı, taklit edilmeden önce okunur.
- **Sonunda istenen bir platform denetimi.** Bir klasörü değiştiren testler, iş emrinin Linux'ta ve
  bir Mac'te istediği kanıttı. Mac'i denetleyen ajan onları her aday sürümde dışarıda bıraktı ve
  sonuncusunda istendiğinde, bir dosyaya süren bir erişim sırasında bir yolun değiştirilmesini
  yeniden üretmediğini söyledi. Kural: bir platformdaki bir denetimin neyi çalıştırabileceği ve neyi
  çalıştıramayacağı ilk aday sürümde kararlaştırılır; orada kimsenin çalıştıramayacağı bir denetim
  de yayın hazırlanmadan önce açık olarak belirtilir.
- **Yalnızca tarif etmesi gerekeni izleyen bir denetim.** Sınırın denetimi, bağlantıyı tarif eden
  çağrılar için de bir bağlantıyı sonuna kadar izledi ve kendisine işaret eden bir bağlantıyı
  sistemin bir hatasına dönüştürdü. Kural: bir yolu reddeden bir denetim, yolun geçmesine izin
  verdiği her yerde çağrının kendi yanıtını değiştirmeden bırakır.

## 0.1.10 (2026-12-03)

0.1.10, standart kütüphanenin `--cfg miri` ile hazırlandığı için izlediği her dalı `std`, `core`,
`alloc` ve bunların derlendiği crate'lerde okur ve her birini bir sayfanın görebildiklerine göre
değerlendirir. Bunlardan biri hata vermeden yanlış bir sonuç veriyordu ve düzeltildi: kütüphanenin
148 fonksiyonu `#[track_caller]` özniteliğini yalnızca Miri için taşır; bu yüzden geçersiz bir bellek
sıralamasıyla (ordering) yapılan bir atomic işlemin ya da sıfır boyutlu bir tip için `offset_from`
çağrısının içindeki bir panic, kütüphanenin satırı yerine sayfanın satırını adlandırıyordu. Sessiz
ikinci bir hata da düzeltildi: sunucu 0.1.0'dan beri, varsayılan panic hook'unun iki notundan biri
gibi başlayan her sayfa satırını panic olmadan da kesiyordu; artık yorumlayıcı yalnızca hook'un
yazdığını dışarıda bırakır. Üç fark kalır ve belgelenmiştir: çalışma zamanında algılanan işlemci
özellikleri, `mem::uninitialized` fonksiyonunun baytları ve x86_64 üzerinde sabit bir hasher
kullanan bir hash tablosunun sırası ve belleği ile küçük bir tablonun kapasitesi; bunlardan
yalnızca kapasite yenidir. macOS'te bir sayfanın açık tuttuğu bir klasör artık
`/.vol/<device>/<inode>` üzerinden listelenir ve bir klasör değiştirildiğinde `remove_dir_all`
orada native sonucu verir. 34 çağrı biçimi daha native Rust ile karşılaştırılır. Bu bölüm ayrıca
0.1.9'un son testlerinin, 0.1.9 yayımlandıktan sonra Apple M5 Max'li bir MacBook'ta geçtiğini
kaydeder; bu, onun değişiklik günlüğündeki iki ifadeyi düzeltir. Programlar için arayüzün işlemleri
değişmedi. 0.1.10 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Yayımlandıktan sonra bir Mac'te 0.1.9

"Rusterpret Debugger" ajanı `e036d9f` commit'inin testlerini 2026-12-03 tarihinde 14:44:32 ile
14:45:42 arasında, proje sahibine ait, modeli olarak `Mac17,6` ve macOS 27.0.1 (derleme `26A434`)
yazdıran, `arm64` üzerindeki MacBook'ta çalıştırdı. Yüzde 78 ila 79 dolu pilinde, son dakikanın yük
ortalaması 1.59 ile 1.75 arasındayken ve sabitlenmiş toolchain'in kendine ait bir kopyasıyla
(`rustc 1.102.0-nightly 5f4effd57`) çalıştı. `e036d9f`, 0.1.9'un kodunu ve testlerini içerir:
`git diff e036d9f v0.1.9 -- src tests` boştur, etiket de 19 Markdown dosyasında farklıdır. Orada
`/proc/self/fd` yoktur.

- **Testler:** `cargo test` 0 çıkış koduyla sona erdi: 84'ü geçti, hiçbiri başarısız olmadı,
  benchmark ve `endurance` ölçümü yok sayıldı, 60.12 saniyede.
- **Açıldıktan sonra değiştirilen bir klasör:** test, bütün çalıştırmada ve bir kez de tek başına
  geçti. Sitenin içindeki hedef için de dışındaki hedef için de hedefin beş girdisi adlarını,
  boyutlarını ve zamanlarını korudu, kenara taşınan klasör tam olarak bekletme noktasının silinmesini
  duyurduğu girdileri kaybetti ve `baum/a` hâlâ bir bağlantıydı. Ajanın yalnızca o testin
  klasörlerini okuyan kendine ait bir gözlemcisi, bağlantı yerindeyken yaptığı son okumada, içeride ve
  dışarıda, taşınan klasörde `tief` ve `tief/y.txt` girdilerinin kaldığını, `x.txt`, `zwei` ve
  `zwei/z.txt` girdilerinin ise gittiğini gördü. Mac bir klasörün girdilerini Linux'tan başka bir
  sırayla listeler; bu yüzden `zwei` ve `x.txt`, `tief` klasörüne ulaşılmadan önce açık klasör
  üzerinden silindi.
- **Bu çalıştırmanın göstermedikleri:** test olaylarını ve durumunu yalnızca başarısız olduğunda
  yazdırıyordu; bu yüzden çalıştırma ne yanıtın durum kodunu ne de olayların sırasını kaydetti.
  0.1.9'un kodu bir Mac'te o noktada 501 ile yanıt verir ve bu çalıştırmanın hiçbir sayısı bunu
  göstermez. 0.1.10'un ilk aday sürümü `8312749`, bir Mac'te 0.1.9 gibi hâlâ yolla listeliyordu ve
  bunları her çalıştırmada yazdıran testi iki hedef için de `baum/a/tief` klasöründe 501 gösterdi
  (bkz. "macOS'te `/.vol` üzerinden bir listeleme").

0.1.9'un değişiklik günlüğündeki iki ifade artık geçerli değil: "0.1.9'da henüz desteklenmeyenler"
altındaki "0.1.9'un son testleri bir Mac'te çalışmadı" maddesi ve "0.1.9'un doğrulanması" bölümünde
`e036d9f` commit'inin değiştirilmiş testinin bir Mac'te çalıştırılmadığını söyleyen madde. İkisi de
0.1.9 bölümünde yayımlandığı sırada yazıldıkları gibi kalır; yayımlanan 0.1.9 da değişmedi.

### Kütüphanenin Miri için izlediği dallar

Rusterpret standart kütüphaneyi, kütüphane belirli bir işlemciye özgü koddan kaçınsın diye,
`--cfg miri` ile hazırlar (0.0.3'ten beri). Hazırlamanın her crate'i bu bayrakla derlenir: `std`,
`core_arch` ve `core_simd` ile birlikte `core`, `alloc`, `std_detect`, `panic_unwind`, `unwind`,
`test`, kendi `libm` crate'iyle birlikte `compiler_builtins`, `hashbrown`, `memchr` ve backtrace'in
crate'leri.
0.1.9, `remove_dir_all` içindeki sessiz bir hatadan sonra `std/src/sys/fs` ve `std/src/sys/pal`
klasörlerini okudu. 0.1.10 geri kalanını okur: sabitlenmiş toolchain'in kaynaklarında bir yorumun
dışında `miri` adını geçiren her satırı (`std` içinde 31, `core` içinde 138, `alloc` içinde 56,
`core_arch` içinde 40, `core_simd` içinde 7, backtrace'te 8, `std_detect` içinde 1, `panic_unwind`
içinde 2, `test` içinde 3, `libm` içinde 8, `hashbrown` içinde 4 ve `memchr` içinde 2), x86_64
üzerinde Linux için ve Apple Silicon üzerinde macOS için.

Bir dala ancak bir çalıştırma bunu gösterdiğinde ulaşılmış sayılır: ya dalın yaptığı çağrının
yorumlayıcının tablosundan çıkarıldığı, böylece ona ulaşan bir sayfanın o çağrıda 501 ile sona erdiği
bir program derlemesi ya da yalnızca dalın verebileceği bir sonuç. Kodun adlandırdığı ve hiçbir
çalıştırmanın ulaşmadığı bir dal "okundu" olarak geçer. Tablo her yeri, bir sayfanın native Rust'a
göre farkı görüp göremeyeceğini ve ne yapıldığını verir.

| Nerede | Miri için dal ne yapar | Bir sayfa bunu görebilir mi | Okundu, çalıştı | Sonuç |
| --- | --- | --- | --- | --- |
| `core`, `alloc`, `std`: `#[cfg_attr(miri, track_caller)]`, 148 fonksiyonda (x86_64 üzerinde Linux için derlendiğinde; `core` içinde 115, `alloc` içinde 26, `std` içinde 7) ve `cmpxchg16b` bulunmayan macOS için 147 fonksiyonda | fonksiyona çağıranının konumunu verir; böylece onun içindeki ya da onun çağırdığı `#[track_caller]` taşıyan bir fonksiyonun içindeki bir panic o konumu adlandırır | evet: geçersiz bir bellek sıralamasıyla yapılan bir atomic işlemin ya da sıfır boyutlu bir tip için `offset_from` ve `offset_from_unsigned` çağrılarının panic'i, mesajda ve `PanicHookInfo::location` içinde sayfanın satırını adlandırıyordu | okundu, çalıştı: 24 girdiyle `places.rs`, native programla bayt bayt aynı; düzeltme olmadan 21 konumunun 20'si farklıdır | düzeltildi, aşağıya bkz. |
| `core`: `hint::spin_loop` | `miri_spin_loop` fonksiyonunu çağırır, `pause` ya da `isb` talimatını değil | hayır, yalnızca bekler | okundu, çalıştı: `miri_spin_loop` çıkarıldığında `spin_loop` 501 ile sona erer | değiştirilecek bir şey yok |
| `core`: `ptr::align_offset`, `slice::align_to`, `align_to_mut` | `miri_promise_symbolic_alignment` çağırır | hayır: sonuçlar native Rust'ınkilerdir (`pages/m19-addresses.rs`) | okundu, çalıştı: çağrı çıkarıldığında ikisi de 501 ile sona erer | değiştirilecek bir şey yok |
| `core`: tamsayılar için `slice::fill` | baytlarının hepsi eşit olan 32'den fazla eleman için `write_bytes` kullanır | hayır: aynı değerler, daha az adımda | okundu, çalıştı: `write_bytes` çıkarıldığında `0x01010101` değerinde 40 eleman 501 ile sona erer, 32 eleman ve eşit olmayan baytlar döngüyü kullanır | değiştirilecek bir şey yok |
| `core`: `ub_checks::check_language_ub` | dilin ön koşullarının denetimlerini kapatır | bu dal üzerinden değil: yorumlayıcı `ub_checks` çağrısını false ile yanıtlar; bu yüzden native bir debug derlemesinin onları denetleyip abort ettiği yerde kütüphanenin hiçbir ön koşulu da denetlenmez. Bunu yalnızca tanımsız davranış içeren bir program görür | okundu | 0.0.3'ten beri "Henüz desteklenmeyenler" altında listelendiği gibi kalıyor |
| `core`: `mem::uninitialized` | belleği `0x01` ile doldurmaz | evet, ama yalnızca tanımsız davranış üzerinden: fonksiyon kullanımdan kaldırılmıştır (deprecated) ve neredeyse her tip için tanımsız davranış olarak belgelenmiştir | okundu, çalıştı: `pages/d08-library-for-miri.rs` `0` ve `[0, 0, 0, 0]` verir, native Rust ise `1` ve `[257, 257, 257, 257]` verir | belgelendi |
| `core`: `intrinsics::va_copy` | yedek uygulamasının (fallback) Miri altında kullanılmadığını doğrular (assert) | hayır: ona yalnızca Rust ile yazılmış C-variadic bir fonksiyon ulaşır ve bunlar kararsızdır (unstable) | okundu | değiştirilecek bir şey yok |
| `core`: 23 intrinsic üzerinde `#[miri::intrinsic_fallback_is_spec]` | Miri aracı için bir öznitelik, `cfg` değil | hayır | okundu | değiştirilecek bir şey yok |
| `std`: bir panic'in ve başarısız bir bellek ayırmanın varsayılan hook'u | `MIRIFLAGS` hakkında ikinci bir not yazdırır | hayır: yorumlayıcı hook'un iki notunu da bir sayfanın çıktısının dışında bırakır; başarısız bir bellek ayırma oraya ulaşmaz, bkz. "Henüz desteklenmeyenler". 0.1.10'a kadar sunucu, notlardan biri gibi başlayan her sayfa satırını panic olmadan da kesiyordu | okundu, çalıştı: filtre olmadan `MIRIFLAGS` hakkındaki not bir panic'ten sonra log'dadır; `printing.rs` sayfanın notlar gibi okunan satırlarını karşılaştırır | düzeltildi, aşağıya bkz. |
| `std`: `sys::backtrace::_print_fmt` | çalışma klasörünü sormaz | hayır: bir backtrace'i yalnızca `RUST_BACKTRACE` ayarlıyken yazdırır; bir sayfa onu hiçbir zaman ayarlı görmez | okundu | değiştirilecek bir şey yok |
| backtrace: Miri için uygulama | çerçeveleri Miri'den ister | evet, 0.1.3'ten beri biliniyor: `Backtrace::force_capture()` durumu `Unsupported` olan bir backtrace döndürür | okundu, çalıştı: `miri_backtrace_size` çıkarıldığında `force_capture` 501 ile sona erer | kalıyor |
| `std`: `sys::fs` | taşınabilir `remove_dir_all` yolunu izler | evet, 0.1.9'a kadar sessiz bir hata | 0.1.9'da okundu ve çalıştı | 0.1.9'da açık klasörlere bağlandı |
| `std`: `sys::pal::unix::stack_overflow` | yığın taşması için işleyici kurmaz | hayır: `std::rt::init` bir sayfa için çalışmaz, thread'ler desteklenmez ve yorumlayıcı bir sayfayı kendi yığın sınırında sonlandırır | 0.1.9'da okundu | değiştirilecek bir şey yok |
| `std`: Linux'ta `sys::thread::unix` | bir cgroup'un işlemci kotasını okumaz | henüz değil: `available_parallelism`, `sched_getaffinity` çağrısında 501 ile sona erer, `/proc/self/cgroup` dosyasında değil | okundu, çalıştı | 501 kalıyor, belgelerdeki neden düzeltildi |
| `std`: `sync::mpmc::list` | bir kanalın ilk mesajından sonra bir kez sırayı bırakır (yield) | hayır: aynı sonuçlar | okundu, çalıştı: `sched_yield` çıkarıldığında ilk `send` 501 ile sona erer | değiştirilecek bir şey yok |
| `std_detect` | işlemcinin, hedefin derleme sırasında açmadığı her özelliğini eksik olarak bildirir | evet: native Rust'ın true dediği yerde `is_x86_feature_detected!("sse3")` false verir. Apple Silicon üzerinde hedef, M1'in özelliklerini derleme sırasında açar ve yalnızca sonraki bir çipin eklediği bir özellik, örneğin `i8mm`, eksik olarak bildirilirdi | okundu, çalıştı: `pages/d08-library-for-miri.rs` Linux'ta farklıdır, bir Mac'te ise `pmull` için uyuşur; derleme sırasında `aes` onu da beraberinde getirir; `i8mm` bir Mac'te yalnızca okundu | belgelendi |
| `panic_unwind` | geri sarmayı Miri üzerinden başlatırdı | hayır: Linux'ta da macOS'te de Unix dalı önce gelir | okundu, çalıştı: `miri_start_unwind` çıkarıldığında hiçbir şey değişmez, `_Unwind_RaiseException` çıkarıldığında her panic 501 ile sona erer | kullanılmayan `miri_start_unwind` yorumlayıcının tablosundan kaldırıldı |
| `test`: terminfo | test düzeneği (test harness) için renkler | hayır: `test` crate'i bir sayfa için kararsızdır (unstable) | okundu | değiştirilecek bir şey yok |
| `hashbrown`: `control/group` | 8 yerlik generic grubu kullanır, SSE2'nin 16 yerlik ya da NEON'un 8 yerlik grubunu değil | x86_64 üzerinde, 0.1.3'ten beri biliniyor: sabit bir hasher kullanan bir `HashMap` yapısının sırası ve belleği. Apple Silicon üzerinde NEON'un, generic olanlar gibi, 8 yerlik grupları vardır | okundu, çalıştı: `pages/m25-hash-order.rs` Linux'ta bir girdi için farklıdır, `pages/l17-allocator-accounting.rs` ve `found2/02-hash-table-layout.rs` 19 girdinin hepsi için; bir Mac'te üçünden hiçbiri farklı değildir; `found2/09-hash-capacity.rs` bir `HashSet<u8>` yapısının kapasitesini gösterir | kalıyor: gözlemlenebilir ve Rust'ın kurallarına göre bir hata değildir; bu kurallar ne sırayı ne de istenenin ötesindeki kapasiteyi belirler. İncelemenin beklentisi artık işlemciye göredir |
| `memchr`, `libm` (`compiler_builtins` içindeki) | test kodu, `allow(dead_code)`, `libm` içinde assembly yok | hayır: yorumlayıcı C kütüphanesinin fonksiyonlarını adlarıyla yanıtlar ve `libm` crate'ini, `compiler_builtins` içindekini, hiçbir zaman çalıştırmaz | okundu, çalıştı: `cbrt` çıkarıldığında `f64::cbrt`, `core::num::imp::libm::cbrt` noktasında 501 ile sona erer | değiştirilecek bir şey yok |
| testlerdeki `cfg_attr(miri, ignore)` ve `cfg!(miri)` ile Windows dalları | bir sayfa için derlenmez | hayır | okundu | değiştirilecek bir şey yok |
| sayfanın kendisi | sayfa `--cfg miri` olmadan derlenir | hayır: `cfg!(miri)` bir sayfada, native olarak olduğu gibi, false'tur | okundu, çalıştı: `pages/d08-library-for-miri.rs` | değiştirilecek bir şey yok |

`std::arch::x86_64::cmpxchg16b` native bir programla karşılaştırılmadı. Bellek sıralamasının
`compare_exchange` ile aynı denetimine ulaşır, ama native bir program onun için
`-C target-feature=+cmpxchg16b` ya da `libatomic` kütüphanesine ihtiyaç duyar. Yorumlandığında
`compare_exchange` gibi sona erer.

### Kütüphanenin içindeki bir panic kendi konumunu adlandırır

`#[track_caller]` bir fonksiyona çağrıldığı konumu gizli bir argüman olarak verir ve onun içindeki bir
panic o konumu adlandırır. Hazırlanan kütüphanede bu öznitelik, `#[cfg_attr(miri, track_caller)]` ve
"even without panics, this helps for Miri backtraces" yorumuyla, native kütüphanedekinden 148
fonksiyonda daha fazla bulunur. Bunların çoğu hiçbir zaman panic vermez. Panic verenler, geçersiz bir
bellek sıralamasıyla yapılan atomic işlemlerdir: `Release` ya da `AcqRel` ile `load`, `Acquire` ya da
`AcqRel` ile `store`, başarısızlık sıralaması `Release` ya da `AcqRel` olan `compare_exchange`,
`compare_exchange_weak`, `update` ve `try_update`, `Relaxed` ile `fence` ve `compiler_fence`; bir de
sıfır boyutlu bir tip için `offset_from` ve `offset_from_unsigned`. Native Rust `load(Release)` için
`library/core/src/sync/atomic.rs:4322:24` konumunu adlandırır, yorumlayıcı ise sayfanın satırını
adlandırıyordu. Sayfanın bir hook'u `PanicHookInfo::location` içinde aynı konumu görür.

Yorumlayıcı artık kütüphanenin `#[track_caller]` taşıyan her fonksiyonu için özniteliğin nereden
geldiğini sorar: derleyici onun kaynaktaki konumunu tutar (`TrackCaller(span)`), hazırlanan
kütüphanenin kaynağı toolchain'in kaynağıdır ve özniteliğin satırında `cfg_attr(miri, track_caller)`
yazıyorsa fonksiyon, çağıranının konumu olmadan, native olarak olduğu gibi ele alınır. Kaynağın
okunamadığı yerde öznitelik eskisi gibi geçerlidir. Sonuç, her fonksiyon için analiz sürecinde
saklanır. Bir çağıranın konumunu ileten ya da alan her yer aynı yanıtı alır; böylece bir çağıran ile
onun çağırdığı fonksiyon birbirinden farklı bir yanıt alamaz.

### macOS'te `/.vol` üzerinden bir listeleme

0.1.9'dan beri bir sayfanın açık tuttuğu bir klasör `/proc/self/fd/<n>` üzerinden listelenir; böylece
listeleme, yolunun şu anda götürdüğü şeyi değil, açık klasörü okur. macOS'te `/proc` yoktur ve 0.1.9
orada yolla listeliyordu; yol artık açık klasöre götürmediğinde de 501 ile. 0.1.10 için plan
`/dev/fd/<n>` idi. "Rusterpret Debugger" ajanı bu yöntemi kullanan bir aday sürümü, `8312749`,
MacBook'ta çalıştırdı: orada bir klasörün `/dev/fd/<n>` yolu `NotADirectory` ile yanıt verir; bu
yüzden listeleme yine yoldan gitti, geç değiştirme iki hedef için de 501 ile sona erdi ve iki hedef de
her girdisini adı, boyutu ve zamanıyla korudu. Ajanın küçük bir programı ardından aynı MacBook'ta,
macOS'in bir dosyaya biriminin (volume) numarası ve inode'u üzerinden ulaştığı yol olan
`/.vol/<device>/<inode>` yolunun açılan klasörü, klasör değiştirildikten ve başka bir üst klasöre
taşındıktan sonra da, açık klasörün aygıtı ve inode'u ile listelediğini ve klasör silindiğinde
`NotFound` ile yanıt verdiğini gösterdi.

0.1.10 bir klasörü önce `/proc/self/fd/<n>`, sonra `/.vol/<device>/<inode>` üzerinden, ancak ondan
sonra yoluyla listeler ve her durumda listelediği şeyin aygıtını ve inode'unu açık klasörünkilerle
karşılaştırır; farklı olduklarında 501 ile. `/.vol`, MacBook'un APFS birimi üzerinde denendi; onu
yanıtlamayan bir dosya sisteminde listeleme eskisi gibi yoluyla gider.

Açıldıktan sonra değiştirilen bir klasörün testi artık bir listelemenin açık bir klasöre bağlanıp
bağlanamayacağını kendisi bulur: bir klasör açar, onu kenara taşır, yerine yenisini oluşturur ve onu
iki yöntemle de listeler. Bunlardan biri açtığı klasörü listelediğinde native yanıtı, aksi hâlde 501
bekler ve her çalıştırmanın olaylarını, durumunu ve yanıtını yazdırır. Linux'ta yol üzerinden
listeleme, yorumlayıcının ve testin `/proc/self/fdX` aradığı bir derlemeyle zorlandı: geç değiştirme
`baum/a/zwei` klasöründe 501 ile sona erdi, hedefler her girdisini ve her zamanını korudu, kenara
taşınan klasör de tanımlayıcısı üzerinden silinen iki girdiyi kaybetti. MacBook'ta ajan testi
`8445d13` üzerinde 2026-12-03 tarihinde saat 15:53'te çalıştırdı: iki hedef için de, native olarak
olduğu gibi, `bound true` ve `Err(NotADirectory)`. İki hedef de her girdisini adı, boyutu ve
zamanıyla korudu, bağlantı yerinde kaldı ve kenara taşınan klasör boştu: Mac `zwei` klasörünü önce
listeler; bu yüzden değiştirme `baum/a` altındaki ilk silmede geldi ve beş girdinin hepsi ondan
sonra açık klasörler üzerinden silindi; son adım, `rmdir` ile `baum/a` klasörünün silinmesi,
bağlantıya rastladı.

### Kütüphaneyi her istekte okuyan hazırlanmış bir sayfa

Bir panic'in konumunun düzeltilmesi, hazırlanmış bir sayfanın her isteğini yavaşlattı ve `38ea394`
aday sürümünün 0.1.9'a karşı ölçümü bunu gösterdi: aynı adımlarla, on bir sıradan sayfanın dokuzu
medyanda 0.18 ila 0.69 ms daha uzun sürdü, `numbers.rs` de 0.47 ms'ye karşılık 0.86 ila 0.87 ms.
O ölçümün raporu `research/2026-12-03-library-sources` içindedir. Bir kütüphane fonksiyonunun `#[track_caller]`
özniteliğinin `cfg_attr(miri, track_caller)` üzerinden gelip gelmediğine karar vermek için analiz,
özniteliğin satırını toolchain'in kaynağından okur. Derleyici o dosyayı sayfanın dosya yükleyicisi
üzerinden okur ve yükleyici okuduğu her dosyayı, sayfanın derlendiği bir dosya olarak kaydediyordu.
Sunucu, düzenlenmiş bir modül fark edilsin diye, hazırlanmış bir sayfanın her isteğinden önce böyle
her dosyayı yeniden okur ve hash'ini karşılaştırır: `strace` çıktısının gösterdiği gibi
`numbers.rs` için 1,057,755 baytlık 13 `core` dosyası. Aynı şekilde derlenip dönüşümlü olarak
çalıştırıldığında `99000d0` (0.1.9'un kodu) 0.67 ila 0.70 ms'de, düzeltmenin commit'i 1.02 ila 1.09
ms'de, ondan sonraki iki commit de onun gibi yanıt verdi.

Analiz artık özniteliğin satırını kendisi okur: derleyici, dosyayı sayfanın dosya yükleyicisi
üzerinden yüklemeden, özniteliğin dosyasını ve satırını adlandırır (`lookup_char_pos`), analiz de o
tek dosyayı okur. Böylece dosya yükleyicisi yalnızca sayfanın crate'inin okuduklarını kaydeder:
modüllerini, `include_str!` ve `include_bytes!` ile okunanları, nerede dururlarsa dursunlar. Bir
kütüphane fonksiyonu için yanıt ayrıca analiz sürecinin çevrilmiş fonksiyonlarıyla birlikte saklanır;
böylece aynı sayfanın bir düzenlemesi dosyayı yeniden okumaz. İlk bir düzeltme, `fa1d51d`, bunun
yerine toolchain'in kaynaklarının altındaki her dosyayı listenin dışında bırakıyordu. "Rusterpret
Debugger" ajanı, klasörü bu kaynakların içinde duran bir sayfayı, o test için derlenmiş bir programla
sundu ve sayfanın modülü değişiklik denetimini kaybetti: bir düzenlemeden sonra sayfa, `22`
beklenirken `11`, sürüm 1, `reused` yanıtını verdi. Dönüşümlü olarak çalıştırıldığında, kökene göre
yapılan düzeltme 0.57 ila 0.79 ms'de, `99000d0` ise 0.57 ila 0.71 ms'de yanıt verdi; bu, başka
projelerin yaklaşık 11'lik bir yük ortalaması tuttuğu bir makinede oldu ve hazırlanmış sayfanın bir
isteği toolchain'in hiçbir dosyasını açmadı. Ham sonuçlar `research/2026-12-03-library-sources`
içindedir.

Bir test bunu böyle tutar: `RUSTERPRET_GATE` ayarlıyken sunucu, hazırlanmış bir sayfayı yeniden
kullanmadan önce denetlediği, sunulan klasörün dışındaki her dosyayı duyurur ve
`a_reused_page_checks_its_own_files_and_no_source_of_the_library`, bir atomic işlemi,
`Option::unwrap` fonksiyonunu ve kendine ait bir modülü çağıran bir sayfa için hiçbirini görmez.
Düzeltme çıkarıldığında `core/src/sync/atomic.rs` dosyasını görür.

### Bir sayfanın kütüphane notu gibi okunan satırları

Bir sürecin ilk panic'inin mesajından sonra, bir panic'in varsayılan hook'u `RUST_BACKTRACE` hakkında
bir not yazar; Miri için hazırlanan kütüphanede de `MIRIFLAGS` hakkında ikinci bir not. Sunucu
0.1.0'dan beri ikisini de bir sayfanın yazdırdıklarının dışında bırakıyordu: bir sayfanın
ayarlayamayacağı bir ortam değişkenini ve kullanılmayan bir aracı adlandırırlar. Bunu,
``note: run with `RUST_BACKTRACE=1` environment variable`` ya da `note: in Miri, you may have to set`
ile başlayan her satırı tüm çıktıdan, standart çıktıdan ve standart hatadan, panic olsun ya da
olmasın keserek yapıyordu. `note: in Miri, you may have to set MEIN TEXT` yazdırıp 7 döndüren bir
sayfa, yerel programın satırı yazdırdığı yerde, boş bir `printed` ile 7 yanıtını veriyordu.
"Rusterpret Debugger" ajanı bunu 2026-12-03 tarihinde `6cef8c3` kodunu okurken buldu. Yayımlanmış
0.1.9 da aynısını yapar: böyle üç satırı olan bir sayfa 200 ile ve `"printed":""` ile yanıt verdi,
yerel program ise üçünü de yazdırdı.

Yorumlayıcı artık bir yazma işlemini yalnızca standart hataya gidiyorsa, iki nottan tam olarak
birini hook'un yazdığı biçimiyle, satır sonu dahil içeriyorsa ve sayfanın yığınında
`std::panicking::default_hook` içinden bir fonksiyon bulunuyorsa dışarıda bırakır. Bir sayfanın
yazdığı diğer her şey `printed` alanına ve log'a değişmeden ulaşır; tam olarak bir not gibi okunan
bir satır da, bir not gibi başlayan bir panic mesajı da.

### Daha fazla çağrı biçimi

"Rusterpret Debugger" ajanı, 0.1.4'ün kataloğunda henüz bulunmayan çağrı biçimleri için 34 durum
yazdı, bunları native olarak derledi ve `fa1d51d` üzerinde yorumlayıcıyla karşılaştırdı: döndüren,
`?` ile erken dönen, panic veren, `Pending` sonrasında drop edilen ve hiç poll edilmeden drop edilen
bir `async fn`; `Arc<dyn Fn(i32) -> Result<…> + Send + Sync>` üzerinden ve onun bir klonu üzerinden
bir çağrı; sayfanın bir işaretçi arkasındaki, sonucu `#[repr(C)]` olan bir `extern "C"` fonksiyonu;
`Deref` ve `DerefMut` üzerinden ulaşılan bir metot; bir trait'in `&dyn` üzerinden çağrılan varsayılan
metodu; iki tip birleşimi için `where` koşulları olan generic bir metot; doğrudan ve bir fonksiyon
işaretçisinin arkasından çağrılan `#[track_caller]`; referansla ve değiştirilebilir referansla
yakalayan ve iki kez çalışan closure'lar; ve değerle döndürülen 192 baytlık bir sonuç. Her durum,
çağrılarının ve yıkıcılarının sırasını, bir hatanın ve yakalanmış bir panic'in yolunda da kaydeder.
Dönen 33 durum native programla aynı metni verdi, yıkıcılar aynı sıradaydı ve `#[track_caller]`
fonksiyonuna giden fonksiyon işaretçisi, native olarak olduğu gibi, tanımının satırını adlandırdı.

`tests/programs/forms.rs`, bu durumların dokuz sayfasını tek bir sayfanın modülleri olarak,
girdilerin 32'siyle birlikte içerir ve
`more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` her birini test
programının içine derlenmiş aynı fonksiyonla karşılaştırır. 33. ve 34. durum
`tests/programs/boundary.rs` dosyasındadır: döndüren bir `extern "C"` fonksiyonu ve panic veren
bir tanesi. C ABI'sine ait bir fonksiyondan çıkacak bir panic, native bir programı "panic in a function
that cannot unwind" mesajından sonra `SIGABRT` ile abort eder. Yorumlayıcı isteği 500,
`X-Rusterpret-Error: runtime` ve "the program aborted" ile sonlandırır, çıktı panic'in mesajını
içerir ve sunucu bir sonraki isteğe yanıt verir.
`a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` iki girdiyi
de native bir program olarak derlenmiş aynı dosyayla karşılaştırır.

### Testler

88 test, 0.1.9'dakinden dört fazla:

- `a_panic_inside_the_library_names_the_place_the_native_program_names`,
  `tests/programs/places.rs` dosyasını kendine ait bir programa derler ve 24 girdi için onun çıktısını
  ve sonunu sayfanınkilerle karşılaştırır: kütüphanenin içinde, her biri yakalanmayan 21 panic, bir
  kez de hepsi `PanicHookInfo::location` yazdıran bir hook tarafından yakalanmış olarak ve panic
  olmadan iki girdi.
- `a_reused_page_checks_its_own_files_and_no_source_of_the_library`,
  `more_forms_of_calls_answer_like_native_rust_with_their_destructors_in_order` ve
  `a_panic_that_leaves_a_function_of_the_c_abi_ends_the_page_as_it_ends_a_native_program` yukarıda
  anlatılmıştır.

`tests/programs/printing.rs` beş girdi daha içerir, 21'den 25'e: notlar gibi başlayan satırlar,
iki akışta, panic olmadan; iki notun tam metni, sayfa tarafından yazdırılmış; mesajı bir not gibi
başlayan bir panic'ten önce böyle bir satır; yakalanmış bir panic'ten sonra böyle bir satır; ve
mesajı not olan bir panic. `Process::told` artık notu iki çıktıdan da çıkarmaz. `Process::heard`
onu yalnızca yerel çıktıdan çıkarır: bir panic raporundan sonraki ilkini, hook'un onu yazdığı yerde.
Düzeltme olmadan test 21. girdide boş bir `printed` ile başarısız olur.

`remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`,
beklentisini `/proc/self/fd` yolunun var olup olmamasından değil, yukarıda anlatıldığı gibi sistemi
kendisinin denetlemesinden alır.

`a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system` ve
`the_process_number_is_the_server_and_no_output_is_a_terminal` adlı iki test, dosyalarını 0.1.4'ten
beri aynı adı taşıyan bir klasörde, `process` klasöründe tutuyordu ve biri sona erdiğinde diğerinin
klasörünü siliyordu. 0.1.10'un bir çalıştırması bu yüzden başarısız oldu. İkincisi artık
`process-number` kullanır; çalışmakta olan başka bir testin tuttuğu bir klasörün adını alan bir test
de bunu söyleyen bir mesajla hemen sona erer.

`tests/review/pages/d08-library-for-miri.rs` incelemenin yeni bir sayfasıdır. Girdilerinden üçü
Linux'ta, ikisi bir Mac'te native Rust'tan farklıdır; derin çalıştırma da sayıyı denetler. Olağan
test incelemenin her on yedinci sayfasını çalıştırır ve yeni sayfa bunların hangi sayfalar olduğunu
değiştirir. Bunlardan biri artık `pages/m25-hash-order.rs` sayfasıdır; onun farklı olan tek girdisi,
"0.1.10'daki hatalar ve öğrettikleri" altında anlatıldığı gibi, yalnızca x86_64 üzerinde farklıdır.
Test, incelemenin bir sayfası için beklenen sayıyı artık üç listeden alır: her sistemdeki farkların
sayısı (`Review::DIFFERENT`) ve native programın bir `HashMap` yapısını 16'lık gruplar hâlinde
yokladığı (`Review::WIDER_GROUPS`, x86_64 üzerinde: `m25-hash-order.rs` sayfasının bir girdisi,
`l17-allocator-accounting.rs` ve `found2/02-hash-table-layout.rs` sayfalarının hepsi, yeni
`found2/09-hash-capacity.rs` sayfasının sekiz girdisi) ya da `sse3` özelliğini çalışma zamanında
algıladığı (`Review::DETECTED`, `d08` sayfasının bir girdisi; sayfa da native program da x86_64
üzerinde çalıştığında ve işlemcide `sse3` bulunduğunda) yerde farklı olan girdiler. Bu iki listenin
girdileri için test tam olarak bunların farklı olmasını, her birinin de 200 ile yanıtlanmasını şart
koşar; böylece başka türden bir hata beklenen farkın yerini alamaz. Boş bir `RUSTERPRET_TARGET`,
sunucuda olduğu gibi, host anlamına gelir. `found2/09-hash-capacity.rs`,
`HashSet::<u8>::with_capacity` ve `HashMap::<u64, u64>::with_capacity` çağrılarına kapasitelerini
sorar: x86_64 üzerinde native Rust kümeye 1 ila 7 eleman için 14, yorumlayıcı ise 7 kapasite verir;
map için ikisi uyuşur. `pages/d07-process-identity.rs`, `is_x86_feature_detected!`
makrosunu bir `cfg` olmadan çağırıyordu ve Apple Silicon için derlenemiyordu; bunu incelemenin her
sayfasının bir Mac'te çalıştırılması gösterdi. Artık `cfg(target_arch = "x86_64")` ardında sorar ve
x86_64 üzerinde eskisi gibi yanıt verir. İncelemenin her sayfası artık `aarch64-apple-darwin` için
derlenir.

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile, 2026-12-03 tarihinde 20:33 ile 21:05 arasında,
0.1.1 ila 0.1.9'un sayılarıyla makinenin aynı başlatılışından sonra ve `58ec278` commit'i üzerinde
ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause` aşamasında satır başına 15 başlatma, `pages`
aşamasında da sürüm başına bir çalıştırma yapıldı. Benchmark, ilk başlatmalar ve `pause` ile `pages`
aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.9'a karşı dönüşümlü olarak çalıştı.
Arayüzün dört yolu ve sıfırdan bir kurulum için 0.1.9'un sayıları, aynı gün daha önce ölçülen kendi
bölümündekilerdir. `endurance` ölçümü ile `written` ve `long` aşamaları çalıştırılmadı. Diğer
süreçleri sayan her çalıştırma sırasında bu süreçler 0.04 ila 0.08 işlemci kullandı. Sayılar,
yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Linux'ta sıfırdan bir kurulum,** tek seferlik kurulum olarak 42 ila 43 saniye sürer, 0.1.9 için
  42 ila 45 saniyeye karşılık. Ondan sonra sunucunun bir başlatılmasından sonraki ilk istek
  `examples/calculator.rs` için 29.6 ila 30.3 ms, `examples/vorgaenge` sayfası ve modülü için 47.8
  ila 49.1 ms sürer. Değişmemiş bir istek 0.28 ms ve 0.38 ila 0.50 ms, bir değişiklikten sonraki ilk
  istek ise kaydetmenin bitişinden itibaren sayıldığında 6.4 ila 6.5 ms ve 22.4 ila 22.9 ms sürer;
  istemci Python ile yazılmıştır.
- **Sayfalar, iki derleme arasındaki fark içinde, 0.1.9'daki kadar hızlı yanıt verir.** Benchmark'ın
  istekleri, başlatma, bir düzenlemeden sonraki ilk istek, adım sınırı ve bir kaydın saklanması
  0.1.9'daki kadar sürer. `fib(27)`, 33.31 ila 33.48 ms'ye karşılık 33.78 ila 34.28 ms sürdü;
  `shapes.rs`, `math.rs` ve `integers.rs` de aynı adımlarla biraz daha yüksekti. Yan yana
  ölçüldüğünde, 0.1.10'un yorumlayıcının döngüsünde yaptığı her değişikliği içeren commit `fib(27)`
  programını 0.1.9'un kodu kadar hızlı çalıştırdı; ondan önceki commit ve yayının kodu ise, aynı
  şekilde derlenmiş olarak, her turda yüzde 0.2 ila 3.6 daha yavaş çalıştırdı: fark kodu değil
  derlemeyi izler.
- **`38ea394` aday sürümü daha yavaştı ve nedeni düzeltildi;** "Kütüphaneyi her istekte okuyan
  hazırlanmış bir sayfa" altında anlatıldığı gibi.
- **Arayüzün dört yolu** değişmemiş bir sayfa için, küçük sayfadaki HTTP API'si dışında, 0.1.9
  bölümündeki kadar sürer; bir değişiklikten sonra ise sekiz satırın dördünde 0.6 ms'ye kadar daha
  uzun sürer. İki sürümü dönüşümlü olarak çalıştıran benchmark, bir düzenlemeden sonra hiçbir fark
  bulmaz.
- **Program yüzde 1.4 daha büyük:** kurulduğu hâliyle 0.1.9'un 1,422,912 baytına karşılık 1,442,416
  bayt. Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar 14.51 ila 14.76 s sürer;
  14.13 ila 14.83 s'ye karşılık.

### 0.1.10'un doğrulanması

- `tests/acceptance.rs` içinde 88 test var, hepsi Linux'ta. Bunların 87'si gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- Her yeni durum, düzelttiği koda karşı çalıştırıldı: bir panic'in konumunun düzeltilmesi olmadan
  `places.rs` dosyasının 21 konumundan 20'si farklıdır; çıktının düzeltilmesi olmadan `printing.rs`
  testi 21. girdide boş bir `printed` ile başarısız olur; kütüphanenin kaynakları bir sayfanın
  dosyalarına geri alındığında bekçi `core/src/sync/atomic.rs` dosyasını görür. Açıldıktan sonra
  değiştirilen bir klasörün testi Linux'ta `/proc/self/fd` ile, var olmayan yolları arayan bir
  derlemede de yol üzerinden listelemeyle çalıştı. İncelemenin Linux'taki 171 sayfasının ve bir
  Mac'teki 172 sayfasının hepsiyle, incelemenin testi yalnızca tek bir işlemcide farklı olan
  girdileri denetledi.
- "Rusterpret Debugger" ajanının bağımsız denetimleri; Linux makinesinde gerçek HTTP üzerinden,
  kendi derlemesiyle ve her sunucu için boş bir önbellek klasörüyle, Apple M5 Max'li ve macOS 27.0.1
  yüklü MacBook'ta da:
  - Mac'te `8312749`: 84 test geçti ve biri başarısız oldu: beklenen farkı yalnızca x86_64 üzerinde
    geçerli olan `m25-hash-order.rs` inceleme sayfası. Geç değiştirmenin testi iki hedef için de
    `bound false` ve 501 yazdırdı, hedefler her girdiyi, adı, boyutu ve zamanı korudu ve bağlantı
    yerinde kaldı: macOS'te bir klasörün `/dev/fd/<n>` yolu `NotADirectory` ile yanıt verir.
    İncelemenin her sayfasının çalıştırılması, beklentisi yalnızca x86_64 üzerinde geçerli olan üç
    sayfa daha ve Apple Silicon için derlenmeyen `d07` sayfasını buldu.
  - Ajanın Mac'teki bir programı: `/.vol/<device>/<inode>`, açılmış olan klasörü bir değiştirmeden
    sonra ve başka bir üst klasöre taşınmasından sonra, aygıtı ve inode'u ile listeler.
  - Mac'te `8445d13`: iki hedef için de, native olarak olduğu gibi, `bound true` ve
    `Err(NotADirectory)`; hedefler değişmedi, bağlantı kaldı ve kenara taşınan klasör boştu.
  - `662a14a`: Mac'te incelemenin 171 sayfasının hepsi, her biri 19 girdiyle, 2,993'ü native Rust ile
    aynı ve 256'sı beklendiği gibi farklı; Linux'ta kütüphanenin içindeki altı panic'in ve sayfanın
    dört panic'inin konumları, her biri varsayılan hook ile ve sayfanın bir hook'u ile, 20
    karşılaştırmada native Rust ile bayt bayt aynı, `files.rs` dosyasının 22 ila 31 numaralı
    durumları, klasörü yeniden adlandırıldıktan sonra bir `DirEntry`, bir yeniden başlatma ve tutulan
    bir kilitle saklama örneği ve klasörün dışına götüren 25 yol.
  - Linux'ta `fa1d51d`: native ve yorumlanmış olarak karşılaştırılan 34 çağrı biçimi daha (bkz.
    "Daha fazla çağrı biçimi") ve bu aday sürümün sessiz bir hatası: klasörü toolchain'in
    kaynaklarının içinde bulunan bir sayfa eski modülüyle yanıt vermeyi sürdürdü (bkz. "Kütüphaneyi
    her istekte okuyan hazırlanmış bir sayfa").
  - Linux'ta `9a3a1d5`: toolchain'in kaynaklarının içinde ve yanında sunulan aynı sayfa, modülü
    düzenlendikten sonra `22`, sürüm 2, `fresh` ile yanıt verdi.
  - `664db9f`: Mac'te 87 test geçti ve belgelerin testi, çeviriler bitmediği için başarısız oldu;
    incelemenin 172 sayfasının hepsi uyuşması gereken yerde uyuştu, aralarında 19 girdisinin hepsiyle
    `found2/09-hash-capacity.rs`; `boundary.rs` dosyasının native programı 6 numaralı sinyalle, sayfa
    ise önce 500, ardından 200 ile sona erdi. Linux'ta yeniden kullanılan bir sayfa yalnızca kendi
    dosyasını açtı, `numbers.rs` 50 çiftte 0.1.9 için 0.639 ms'ye karşılık medyanda 0.636 ms sürdü,
    bir sayfanın not gibi okunan satırları bayt bayt geldi ve `forms.rs` dosyasının dokuz yanıtı
    native programla aynıydı.
  - Mac'te `58ec278`, yayının kodu: 87 test geçti ve belgelerin testi, İngilizce belgelerin o sırada
    hâlâ içerdiği yer tutucularda başarısız oldu; bir panic'in konumlarının testi geçti.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `cc331ff` commit'inin yalıtılmış
  bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve
  fuzz paketinin biçimlendirmesi ve lint'i, 88 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (87 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP için
  resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33 denetim), yeni seed
  1796330163 ve 20,000 turla, incelemenin her sayfasını çalıştıran derin rastgele çalıştırma, dört
  hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`.
  Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü betik `src/`
  içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama
  yok ve çalıştırma bunu söylüyor. `quick` komutunun `92770e6` üzerindeki ilk çalıştırması, 12'lik
  bir yük ortalaması altında iki kez başarısız olmuştu: bir kez iki test klasörlerinin adını
  paylaştığı için (bkz. "Testler"), bir kez de 60 saniye içinde gelmeyen bir analizin kapısında; o
  kapı tek başına üç kez ve sonraki her çalıştırmada geçti.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile `58ec278` üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun belirttiği sonucu verdi; HTTP API'si üzerinden gönderilen form da. Tek bir satır
  tekrarlanmadı: bir sayfayı tarayıcıda açmak, çünkü o makinenin tarayıcısının yerel adresleri
  açmasına izin verilmiyor.

### 0.1.10'un yayını

2026-12-03 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.10` etiketli `f6ded2a` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.10 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.10'u crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 13.4 saniye, derleme 9.8 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 16.4 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,442,272 bayttır, checkout içindeki derlemeden 144 bayt eksik. Bu konu incelenmedi.
- Kurulan komutla düzeltmeler: atomic `load` işlemine `Release` verilen bir sayfa 500 ile yanıt verdi ve native Rust'ın adlandırdığı konum olan `core/src/sync/atomic.rs:4322:24` konumunu adlandırdı, aynı sayfa `Relaxed` ile `1` yanıtını verdi; `note: in Miri, you may have to set MEIN TEXT` yazdırıp 7 döndüren bir sayfa `7` yanıtını verdi ve satır log'da yer aldı.
- Bir güncelleme: `rusterpret` 0.1.9'u içeren bir dizin için çalıştırılan aynı satır, onu 8.8 saniyede 0.1.10 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 15.4 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.9'un klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.10'u kurdu. Toplam 39.0 saniye, derleme 8.6 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 15.8 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.10` etiketli `f6ded2a` commit'indeki yeni bir klonu `cargo test` ile 88 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.10'da henüz desteklenmeyenler

0.1.9 için listelenen her şey hâlâ geçerli; yukarıdaki 0.1.9 denetiminin yanıtladığı "0.1.9'un son
testleri bir Mac'te çalışmadı" ve MacBook'un APFS birimi üzerinde `/.vol` üzerinden listelemenin
yanıtladığı "macOS'te `remove_dir_all`, açıldıktan sonra değiştirilen bir klasörü 501 ile yanıtlar"
bunun dışındadır. Ek olarak:

- **Çalışma zamanında algılanan işlemci özellikleri.** `is_x86_feature_detected!` ve
  `is_aarch64_feature_detected!` bir özelliği yalnızca hedefin onu derleme sırasında açtığı yerde
  bildirir: x86_64 üzerinde `sse2` bildirilir, `sse3` bildirilmez; Apple Silicon üzerinde M1'in
  özellikleri bildirilir, `i8mm` gibi sonraki çiplerin ekledikleri bildirilmez. Diğer her özellik,
  işlemcide bulunduğu yerde de eksik olarak bildirilir; bu yüzden bir sayfa kodunun böyle bir
  özelliğe ihtiyaç duymayan yolunu izler. Miri için hazırlanan kütüphane çalışma zamanında hiçbir şey
  algılamaz ve yorumlayıcı bu özelliklerin yalnızca birkaçının vektör işlemlerine sahiptir.
- **`mem::uninitialized`, belleğin daha önce tuttuğu baytları verir;** native bir program ise onu
  `0x01` ile doldurur. Fonksiyon kullanımdan kaldırılmıştır (deprecated) ve bir tamsayı, bir kayan
  noktalı sayı, bir `bool` ya da bunlardan oluşan bir dizi için belgelerine göre tanımsız davranıştır.
- **`std::alloc::handle_alloc_error` isteği 501 ile sonlandırır,** `__rust_alloc_error_handler`
  noktasında; native bir program ise o kadar baytlık bellek ayırmanın başarısız olduğunu yazdırır ve
  abort eder.
- **Bir `HashMap` ve bir `HashSet`, x86_64 üzerinde vektör talimatları olmayan bir tablonun gruplarına
  sahiptir:** 1 ila 7 kapasiteyle oluşturulan bir `HashSet<u8>` yapısının kapasitesi, native bir
  programda 14 iken 7'dir; bir tablo ayırıcısından 8 bayt daha az ister ve sabit bir hasher kullanan
  bir tablo başka bir sırayla dolaşılır. Rust bunların hiçbirini belirlemez; Apple Silicon üzerinde
  de uyuşurlar.
- **`std::thread::available_parallelism` isteği 501 ile sonlandırır,** `sched_getaffinity`
  çağrısında. Daha önceki belgeler onun sistemin dosyalarını okuduğunu söylüyordu: Miri için hazırlanan
  kütüphane bir cgroup'un kotasını okumaz ve yorumlayıcı `sched_getaffinity` çağrısını yanıtlasaydı,
  böyle bir kotası olan bir konteynerdeki bir sayfa native bir programdan daha fazla işlemci görürdü.

### 0.1.10'daki hatalar ve öğrettikleri

- **Hazırlamanın yalnızca bir hatanın götürdüğü yerde okunan bir bayrağı.** Kütüphane 0.0.3'ten beri
  `--cfg miri` ile hazırlanıyor ve dalları ancak 0.1.9'da, `remove_dir_all` içindeki sessiz bir
  hatadan sonra okundu. Bir atomic işlemin içindeki bir panic'in konumları o zamandan beri yanlıştı ve
  hiçbir test böyle bir konumu sormadı, çünkü karşılaştırmalar sayfanın panic'lerini ve native olarak
  `#[track_caller]` taşıyan fonksiyonların panic'lerini denetler. Kural: kütüphanenin nasıl
  derlendiğini değiştiren bir bayrak, seçtiği her dalın iki sistem için okunmuş bir listesiyle ve bir
  sayfanın görebileceği her fark için bir durumla birlikte gelir.
- **Hiçbir şeyi çıkarmayan bir denetim.** `miri_spin_loop`, `miri_promise_symbolic_alignment`,
  `miri_backtrace_size` çağrılarını ve bir geri sarmanın başlangıcını tablodan çıkaran ilk
  çalıştırmalar hiçbir değişiklik göstermedi. Program, her sayfanın ihtiyaç duyduğu fonksiyonların
  çevirisini önbellek klasöründe, programın adını taşıyan bir dosyada tutar ve bu dosya daha önce aynı
  derleme tarafından, değişiklik olmadan yazılmıştı. Her çalıştırma için boş bir önbellek klasörüyle
  dördü de etkisini gösterdi. Kural: bir çağrıyı çıkaran bir derleme kendine ait bir önbellek
  klasörüyle çalışır, hiçbir etki göstermeyen bir çalıştırma da sayılmadan önce bu şekilde
  tekrarlanır.
- **İncelemede x86_64'e ait beklentiler.** 0.1.3'ten beri `Review::DIFFERENT`,
  `pages/m25-hash-order.rs` sayfasının bir girdisinin native Rust'tan farklı olduğunu söylüyordu. Bu,
  native Rust'ın bir `HashMap` yapısını SSE2 ile 16 yerlik gruplar hâlinde yokladığı yerde geçerlidir;
  Apple Silicon üzerinde ise NEON ile 8 yerlik grupları yoklar; bu, Miri için hazırlanan kütüphanenin
  her yerde kullandığı generic grubun genişliğidir. Olağan test incelemenin her on yedinci sayfasını
  çalıştırır; yeni `d08` sayfası bu sayfayı çalıştırılanların arasına taşıdı ve bir Mac'teki ilk
  çalıştırma, sayfa orada native Rust ile uyuştuğu için başarısız oldu. İncelemenin aynı Mac'teki,
  orada ilk olan derin çalıştırması, yalnızca x86_64 üzerinde farklı olan iki sayfa daha buldu,
  `l17-allocator-accounting.rs` ve `found2/02-hash-table-layout.rs`; yeni `d08` sayfasının sorduğu
  özellik için orada uyuştuğunu ve Apple Silicon için derlenmeyen `d07-process-identity.rs`
  sayfasını da buldu. Kural: işlemciye bağlı bir beklenti bunu testte
  söyler, incelemenin yeni bir sayfasının ardından da denetlenen her sistemde incelemenin derin bir
  çalıştırması gelir.
- **Satırın başına göre bir filtre.** Kütüphanenin iki notunu log'un dışında bırakmak için sunucu,
  çıktının bunlardan biri gibi başlayan her satırını kesiyordu; testlerin karşılaştırmaları da notu
  nerede durursa dursun iki çıktıdan da çıkarıyordu, bu yüzden hiçbir test sayfanın kesilen bir
  satırını göremiyordu. Bu sürümde Miri için dalların okunması notu bir sayfa için görünmez saydı,
  çünkü filtre denendiği panic'te çalışıyordu. Kural: sunucunun bir sayfanın çıktısından dışarıda
  bıraktığı şey, yazıldığı yerde, onu kimin yazdığına göre seçilir; bir karşılaştırma da bilinen bir
  farkı yalnızca onu taşıyan çıktıdan çıkarır.
- **Çevirinin bir kararı için okunan bir dosya, sayfanın bir dosyası oldu.**
  `cfg_attr(miri, track_caller)` denetimi kütüphanenin kaynağını, okuduğunu kaydeden sayfanın dosya
  yükleyicisi üzerinden okuyordu ve bundan sonra hazırlanmış bir sayfanın her isteği 1 MB kütüphane
  kaynağının hash'ini hesapladı. Testler geçti, çünkü bir sayfanın ne yanıt verdiğini denetlerler,
  neye mal olduğunu değil; bunu önceki sürüme karşı yapılan ölçüm buldu. İlk düzeltme dışarıda
  bırakılacak dosyaları durdukları yere göre seçti ve onların arasında duran bir sayfa kendi
  modülünün denetimini kaybetti. Kural: analizin kendisi için okuduğu şey sayfanın dosya
  yükleyicisinden geçmez, bir dosya bir sayfanın listesinin dışında kökenine göre bırakılır, asla
  yerine göre değil, bir test yeniden kullanılan bir sayfanın neyi denetlediğini görür ve önceki
  sürüme karşı ölçüm, bir aday sürüm nihai sayılmadan önce çalışır.
- **Geçtiğinde sessiz kalan bir test.** Açıldıktan sonra değiştirilen bir klasörün testi olaylarını ve
  durumu yalnızca başarısız olduğunda yazdırıyordu. Mac'te geçti; bu yüzden çalıştırma ne yanıtın
  durum kodunu ne de silmelerin sırasını gösterdi ve ajanın kendine ait bir gözlemcisinin klasörleri
  okuması gerekti. Kural: sistemler arasında farklı olan bir yolun testi, her çalıştırmada olaylarını,
  durumunu ve yanıtını yazdırır.

## 0.1.9 (2026-12-03)

0.1.9, sıradan uygulama kodunun dosyalar için yaptığı çağrıların geri kalanını yanıtlar: bir sayfa
bir klasörü listeleyebilir, bir dosyayı kopyalayabilir, çalışma klasörünü ve bir yolun kanonik
biçimini sorabilir, izinleri ayarlayabilir, sembolik ve sabit bağlantılar oluşturup okuyabilir.
Bunların her biri 0.1.6'nın sınırlarını korur: sunulan klasörün dışına götüren bir yol ya da bir
bağlantı isteği 501 ile sonlandırır; programlar için arayüz açıkken de bir sayfa yalnızca arayüzün
ulaştığı şeylere ulaşır. Bir dosya kilidi için yapılan beklemenin artık kendine ait bir sınırı
vardır; bir sayfanın ikinci bir `File` üzerinden kendisinin tuttuğu bir kilit de sonsuza kadar
beklemek yerine hemen bildirilir. Bu bölüm ayrıca "Rusterpret Debugger" ajanının 0.1.8'i Apple M5
Max'li bir MacBook'ta denetlediğini kaydeder: aday sürümü ve yayımlanan sürümü, her test geçerek.
Aynı ajan 0.1.9'un ilk aday sürümünde sessiz bir hata buldu: yeniden adlandırıldıktan sonra bir
tanımlayıcı üzerinden okunan bir klasör; düzeltmesi bu sürümün bir parçasıdır. Programlar için
arayüzün işlemleri değişmedi. 0.1.9 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Listeleme, kopyalama, bağlantılar ve çalışma klasörü

0.1.8, `std::fs` kütüphanesinin okumak, yazmak, kilitlemek, yeniden adlandırmak ve silmek için C
kütüphanesine yaptığı çağrıları yanıtlıyordu. Bir klasörü listeleyen ya da bir dosyayı kopyalayan
bir sayfa, sisteme yaptığı ilk çağrıda 501 ile sona eriyordu. Yorumlayıcı artık bu çağrıları da
sunucunun kendi standart kütüphanesinin aynı işlemleriyle yanıtlar; böylece bir hata, sistemin
verdiği kodu ve metni taşır:

| Sayfanın çağırdığı | Linux | macOS |
| --- | --- | --- |
| `fs::read_dir`, `DirEntry` | `opendir`, `readdir64`, `dirfd`, `closedir`, klasöre göreli `statx` | `opendir`, `readdir`, `dirfd`, `closedir`, klasöre göreli `fstatat` |
| `fs::copy` | `fchmod`, `copy_file_range` ve bunun hiçbir şey kopyalamadığı yerde `sendfile64` | `fclonefileat` ve hedefin var olduğu yerde `fchmod`, `fcopyfile` ve `copyfile_state` ile ilgili üç fonksiyon |
| `fs::canonicalize` | `realpath` | `realpath$DARWIN_EXTSN` |
| `std::env::current_dir`, `std::path::absolute` | `getcwd` | `getcwd` |
| `fs::set_permissions`, `File::set_permissions` | `chmod`, `fchmod` | `chmod`, `fchmod` |
| `fs::read_link`, `symlink`, `fs::hard_link` | `readlink`, `symlink`, `linkat` | `readlink`, `symlink`, `linkat` |

Intel Mac'lerin adları, `opendir$INODE64`, `readdir$INODE64` ve `fstatat$INODE64`, de tabloda yer
alır. macOS satırları bir Mac'te değil, Linux'ta yorumlanan macOS standart kütüphanesiyle
denetlendi. `fstatat`, `fclonefileat` ya da `fcopyfile` tablodan çıkarıldığında aynı test, ona
ihtiyaç duyan durumda 501 ile sona erer; demek ki bu çağrılara orada ulaşılıyor. Linux'ta aynısı
`readdir64`, `copy_file_range` ve `sendfile64` için de geçerlidir.

Her birinin nasıl yanıtlandığı:

- **Bir klasör**, C kütüphanesinin yaptığı gibi, isteğin tablosunda kendine ait bir tanımlayıcıyla
  açılır; bu yüzden `dirfd` bir numara verir ve açık bir klasör 1,021 açık dosyanın sınırına dahil
  sayılır. `readdir64` girdileri tek tek verir, önce `.` ve `..`, diğerlerini sistemin listelediği
  sırayla; hedefin düzenlediği gibi düzenlenmiş bir `struct dirent` içinde: Linux'ta 280 bayt ve ad
  19 numaralı baytta, macOS'te 1,048 bayt, ad 21 numaralı baytta ve uzunluğu 18 numaralı baytta. Bir
  girdinin türü sistemin verdiği türdür; bu yüzden `DirEntry::file_type` başka bir çağrıya ihtiyaç
  duymaz. `DirEntry::metadata`, `statx` ya da `fstatat` çağrısına klasörün tanımlayıcısıyla ve adla
  sorar. 0.1.8 açık bir klasöre göreli bir yolu reddediyordu; iki çağrı da artık böyle bir yol alır.
  Açık klasöre nasıl bağlandıkları "Açıkken değişen bir klasör" bölümünde anlatılır.
- **Bir kopya** Linux'ta kütüphanenin yolundan gider: iki dosyayı da açar, kopyanın izinlerini
  `fchmod` ile ayarlar ve zayıf bir sembol (weak symbol) üzerinden bulduğu `copy_file_range` ile,
  `copy_file_range` hiçbir şey kopyalamadığı yerde de `sendfile64` ile kopyalar. Yorumlayıcı çağrı
  başına en fazla 1 MiB kopyalar, bir dosyanın konumundan diğerinin konumuna, ve sistemin yaptığı
  gibi ikisini de ilerletir. Çekirdek gibi, aralıkları örtüşen tek bir dosya içindeki bir kopyayı
  `EINVAL` ile, sona ekleme için açılmış bir hedefi de `EBADF` ile yanıtlar. macOS'te kütüphane
  dosyayı önce `fclonefileat` ile klonlar. Yorumlayıcı bunu içeriği, setuid ve setgid bitleri
  olmadan izinleri ve kaynağın zamanlarını taşıyan yeni bir dosyayla yanıtlar; bu, diskteki
  blokların paylaşılması dışında `clonefile` çağrısının vaat ettiği şeydir. Hedefin var olduğu yerde
  kütüphane `fcopyfile` çağırır ve yorumlayıcı Apple'ın `copyfile.c` dosyasının yaptığını yapar: her
  dosyanın geçerli konumundan kopyalar, hedefi kopyalanan uzunlukta keser ve `COPYFILE_STAT` ile
  kaynağın izinlerini ve zamanlarını ayarlar. Genişletilmiş öznitelikler (extended attributes) ve
  erişim denetim listeleri kopyalanmaz. Standart kütüphanenin onları okuyacak bir çağrısı yoktur.
- **Kanonik bir yol** sunucunun kendi `fs::canonicalize` fonksiyonundan gelir. Çağıran bir tampon
  vermediğinde C kütüphanesi onu `malloc` ile alınmış bellekte döndürür ve standart kütüphane onu
  `free` ile serbest bırakır; bu yüzden yorumlayıcı bu belleği isteğin C ayırıcısından alır.
- **Bir sayfanın çalışma klasörü** sunulan klasördür, sunucu tek bir dosya sunuyorsa da o dosyanın
  klasörüdür; bir sayfanın göreli yolu zaten oradan başlıyordu. `getcwd` onun kanonik yolunu verir
  ve çok küçük bir tamponu `ERANGE` ile yanıtlar; bu da kütüphanenin daha büyük bir tamponla yeniden
  denemesini sağlar. Bir test, yolu kütüphanenin ilk denediği 512 bayttan uzun olan bir klasörü
  sunar.
- **Bağlantılar:** `readlink` bir bağlantının metnini verir, `symlink` bir bağlantı oluşturur,
  `linkat` da sabit bir bağlantı oluşturur.
- **`fs::remove_dir_all`** de çalışır ve kendine ait bir çağrıya ihtiyaç duymaz. Standart kütüphane
  yorumlama için `--cfg miri` ile hazırlanır ve Miri için taşınabilir yolu izler: klasörleri
  listeler ve her girdiyi yoluyla siler. Linux'taki native bir program başka bir yol izler: açık
  klasörlere göreli `openat`, `fdopendir` ve `unlinkat` ile. Çağrı sırasında klasörler değişmediğinde
  ikisi aynı sonucu verir; bir test de ikisini, dışarı götüren bağlantılar içeren bir ağaç üzerinde
  karşılaştırır. Klasörler değişirken yorumlayıcının sonucu nasıl aynı tuttuğu bir sonraki bölümde
  anlatılır.

`tests/programs/files.rs` dosyasında on durum daha var, toplam 32; her biri native olarak ve
yorumlanarak iki kez çalışır: dosyalar, bağlantılar ve eksik bir dosyaya giden bir bağlantı içeren,
`DirEntry` yapısının her parçasıyla okunan klasörler; bütünüyle okunan ve iki girdiden sonra
durdurulan 120 dosyalık bir klasör, boş bir klasör, eksik bir klasör, bir dosya ve boş bir yol;
5,000 baytlık bir kopya, daha uzun bir dosyanın üzerine bir kopya, boş bir dosyanın kopyası, birkaç
çağrıda 1,300,000 baytlık bir kopya, eksik bir dosyadan, bir klasörün üzerine ve bir klasörden
kopyalar ve bir dosyanın kendi üzerine kopyası, ki bu, native olarak olduğu gibi, dosyayı boşaltır;
`.`, `..` ve bir bağlantı üzerinden, eksik bir dosyanın ve bir dosya üzerinden kanonik yollar; bir
dosyanın, açık bir dosya üzerinden ve bir klasörün izinleri; bağlantılar, bir klasöre giden bir
bağlantı, bir yazmanın hedefini oluşturduğu sarkan (dangling) bir bağlantı, sabit bağlantılar ve
zaten var olan bağlantılar; `fs::remove_dir_all`; klasörü yeniden adlandırıldıktan sonra ve eski
adını başka bir klasör aldıktan sonra `DirEntry` üzerinden okunan bir girdi; bir dosyaya giden bir
bağlantı, sarkan bir bağlantı ve kendi klasörüne giden bir bağlantı üzerinde `read_dir`; ve sayfa
üst klasörün, sunulan klasörün, hedefin ya da üçünün birden listelemelerini açık tutarken, üst
klasörü yeniden adlandırıp eski adla yenisini oluşturduktan sonra `fs::remove_dir_all`. Her durum
sonucu, bir hatanın türünü, kodunu ve metnini karşılaştırır. Native Rust bir klasörün girdileri
için bir sıra garanti etmez; bu yüzden bir klasörü listeleyen durum adları sıralanmış olarak
karşılaştırır ve sonucunda bunu söyler.

### Açıkken değişen bir klasör

0.1.9'un ilk aday sürümü `8d5a0c0`, hata vermeden yanlış bir sonuç verdi. "Rusterpret Debugger"
ajanı bir klasörü listeledi, bir `DirEntry` tuttu, klasörü yeniden adlandırdı ve girdiden meta
verilerini istedi. Linux'taki native Rust listelediği dosyayla, 4 baytla yanıt verir, çünkü
kütüphane `statx` çağrısına açık klasörün tanımlayıcısıyla ve adla sorar. Yorumlayıcı ise klasörün
açıldığı yolu saklamış ve o yola sormuştu: `NotFound` yanıtını verdi; başka bir klasör eski adı
aldıktan sonra da oradaki dosyanın 14 baytını. 0.1.9'un testleri klasörleri listelemişti, ama
hiçbiri iki çağrı arasında değişen bir klasörü listelememişti. Bir yol denetlenir ve sonra
kullanılır; bir tanımlayıcı ise açtığı şeye bağlı kalır. Bu yüzden native Rust'ın bir tanımlayıcı
tuttuğu her yerde yorumlayıcının da bir tanımlayıcı tutması gerekir.

Kütüphanenin iki çağrısı açık bir klasöre göreli çalışır ve ikisi de artık ona bağlıdır:

- **`DirEntry::metadata` ve `DirEntry::file_type`.** Tek bir adla `statx` ve `fstatat`, açık
  klasörün kendisine sorar: sabitlenmiş toolchain'in `std::fs::Dir` yapısı üzerinden; bu yapı `statx`
  ya da `fstatat` çağrısını sunucunun tuttuğu tanımlayıcıyla, `unsafe` olmadan yapar. Çağrının bir
  bağlantıyı izlediği ya da yolun birden fazla parçası olduğu yerde, saklanan yol yalnızca hâlâ açık
  klasörün aygıtına ve inode'una götürdüğü sürece kullanılır; aksi hâlde istek 501 ile sona erer ve
  klasörü adlandırır.
- **`fs::remove_dir_all`.** Native olarak her klasörü, bir bağlantıyı izlemeden, üst klasörüne
  göreli açar ve açık klasöre göreli siler; böylece o çalışırken bir bağlantıyla değiştirilen bir
  klasör yalnızca bağlantıyı kaybeder (Rust 1.58.1'deki CVE-2022-21658 düzeltmesi). Hazırlanan
  kütüphane `--cfg miri` ile derlenir ve taşınabilir yolunu izler; bu yol yollarla açar ve siler.
  Native yol çalıştırılamaz, çünkü hazırlanan kütüphane onu içermez; fonksiyonu devralmak da kütüphane
  kodunun yeniden yazılmayıp yorumlandığı kurala aykırı olurdu. Bu yüzden yorumlayıcı taşınabilir
  yolu açık klasörlere bağlar: `std::sys::fs::common::remove_dir_all_recursive` sayfanın yığınında
  durduğu sürece her listeleme o çağrıyı ve onun düzeyini, yani yığındaki çerçevelerinin sayısını,
  hatırlar. Çağrının başladığı klasör, yani ilk düzey, native olarak olduğu gibi yoluyla açılır ve
  sonunda yoluyla silinir. Daha derin bir düzeydeki bir klasör, aynı çağrıdaki bir üst düzeyin
  listelemesine göreli, bir bağlantıyı izlemeden açılır; klasörün yerinde bulunan bir bağlantı ya da
  dosya açık üst klasör üzerinden silinir ve listeleme boştur, ki native fonksiyon o noktada bunu
  yapar; bir girdinin her `unlink` ve `rmdir` çağrısı da aynı çağrıdaki kendi düzeyinin açık klasörü
  üzerinden gider (`unlinkat`). Sayfanın daha önce açık tuttuğu bir listeleme asla alınmaz; çağrının
  hiçbir listelemesinin uymadığı yerde istek, yola geri dönmek yerine 501 ile sona erer. Bir klasör
  tanımlayıcısı üzerinden, Linux'ta `/proc/self/fd/<n>` ile listelenir ve `ReadDir::dir`,
  listelemenin açık klasörü okuduğunu aygıtı ve inode'u ile gösterir. `/proc` bulunmadığı yerde,
  macOS'te olduğu gibi, klasör yoluyla listelenir ve bu yol artık açık klasöre götürmüyorsa istek 501
  ile sona erer.

İlk düzeltme `b4a3307` bunun yerine her adımdan önce yolu denetledi ve yolun değiştiği yerde 501 ile
yanıt verdi. Bağımsız denetim, bir yolun denetiminin ve kullanımının iki ayrı adım olduğunu, bu
yüzden aralarındaki bir değiştirmenin yakalanmadığını, aynı düzeltmenin de bir dosyaya giden bir
bağlantı ve sarkan bir bağlantı üzerindeki `read_dir` çağrısını, native Rust'ın bir sayfanın
işleyebileceği `NotADirectory` ve `NotFound` hatalarını verdiği yerde, 501 ile yanıtladığını
gösterdi. İkisi de düzeltildi: `remove_dir_all` adımları açık klasörler üzerinden çalışır ve böyle
bir bağlantı üzerindeki `read_dir` yeniden sistemin hatasını verir. Bir sonraki aday sürümün,
`0be9066`, bağlaması bir adımın üst klasörü olarak isteğin yolu uyan en yeni açık listelemesini
alıyordu; sayfanın çağrıdan önce açtığı bir listelemeyi de. `sub` klasörünün bir listelemesini
tutan, `sub` klasörünü `alt` olarak yeniden adlandıran, yeni bir `sub/x` oluşturan ve onu silen bir
sayfada, hata vermeden onun yerine `alt/x` silindi. Bağımsız denetim bunu kodda buldu, `files.rs`
dosyasının 31 numaralı durumu bunu gösterdi; artık her listelemenin düzeyi ve çağrısı karar verir.

Testler için analizleri bekleten `RUSTERPRET_GATE` artık bir sayfanın açtığı her klasörü de bekletir
ve onu `folder <path>` olarak duyurur; `remove_dir_all` çalışırken de her silmeyi `unlink <path>` ve
`rmdir <path>` olarak. İki yeni test, `baum/a` klasöründe bir dosya ile her birinde birer dosya
bulunan iki klasörün durduğu bir ağaçta `remove_dir_all("baum")` çağrısını bekletir ve `baum/a`
klasörünü bir bağlantıyla değiştirir: bir kez sitenin başka bir klasörüne, bir kez de sitenin
dışındaki bir klasöre giden bir bağlantıyla; girdileri ve zamanlarını öncesinde ve sonrasında
karşılaştırır. Her test önce klasörlerin durumunu, en son da yanıtını denetler ve bir denetim
başarısız olduğunda bekletme noktasının olaylarını ve iki durumu da yazdırır:

- **Açılmadan önce değiştirildiğinde:** çağrı `Ok(())` döndürür, bağlantı silinir, bağlantının
  hedefi ve kenara taşınan klasör her girdisini ve her zamanını korur.
- **Açıldıktan sonra değiştirildiğinde,** ilk silmesinde: Linux'ta çağrı `Err(NotADirectory)`
  döndürür, açık olan klasör tanımlayıcısı üzerinden yeni yerinde boşaltılır, bağlantının hedefi her
  girdisini ve her zamanını korur ve bağlantı kalır, çünkü son adım, `baum/a` klasörünün `baum`
  üzerinden `rmdir` çağrısı, bağlantıyla karşılaşır. macOS'te `baum/a` altındaki bir sonraki klasör
  yoluyla listelenir; bu yol artık bağlantının üzerinden geçer, bu yüzden istek orada 501 ile sona
  erer: hedef her girdisini ve her zamanını korur, açık olan klasör tam olarak daha önce
  tanımlayıcısı üzerinden silinen girdileri kaybetmiştir ve bağlantı kalır. Native Rust tanımlayıcı
  üzerinden devam ederdi. Test beklenen yanıtı, `/proc/self/fd` bulunup bulunmadığından ve
  değiştirmeden sonra `baum/a` altındaki bir klasörün açılıp açılmadığından çıkarır; gerisini iki
  sistemde de aynı şekilde denetler.

İkisi de native fonksiyonun kodunun verdiği sonuçlardır. Aynı anda bir değiştirmeyle yapılan native
bir çalıştırma testlerde yoktur, çünkü native standart kütüphane `remove_dir_all` çağrısının
ortasında bekletilemez. Bağlama çıkarıldığında ikinci test bağlantının hedefini boş buldu. Değiştirme
olmadan bekletme noktası, `baum`, `baum/a`, `baum/a/tief` ve `baum/a/zwei` klasörlerinin
taşınabilir yolda olduğu gibi yollarıyla birbiri ardına açıldığını gösterir.

**Programlar için arayüz açıkken bir sayfa artık bir bağlantı oluşturamaz ya da taşıyamaz.** Bir
sayfanın her sınırı bir yolda denetlenir ve yol ardından kullanılır. Kendi bağlantılarını oluşturan
bir sayfa iki isteği, bir klasör denetim ile kullanım arasında böyle bir bağlantıyla değiştirilecek
şekilde zamanlayabilir; arayüz üzerinden sayfa yazan bir program da o anda klasörün dışına
ulaşabilirdi. Bu yüzden `--api` ya da `rusterpret mcp` ile `symlink` ve bir bağlantının yeniden
adlandırılması 501 ile sona erer. Kişinin oluşturduğu bir bağlantı kalır ve her kullanıldığında
denetlenir. Arayüz olmadan sınır her kullanımda denetlenir, açık bir klasöre bağlı değildir:
hatalara karşı korur, kendi bağlantılarıyla yarışan bir sayfaya karşı değil.

Standart kütüphane 0.0.3'ten beri `--cfg miri` ile hazırlanır ve bu onu burada başka bir yola
götürdü. Sabitlenmiş standart kütüphanenin `std/src/sys/fs` ve `std/src/sys/pal` içindeki
`cfg(miri)` dalları bu sürüm için okundu: `sys/fs` içinde `remove_dir_all` dalı var; `sys/pal/unix`
ise yığın taşması için işleyiciyi kurmaz, ki bir sayfa bunu görmez, çünkü yorumlayıcı bir sayfayı
kendi yığın sınırında sonlandırır, ve `abort_internal` fonksiyonunu hiçbir mesajın göstermediği
`#[track_caller]` ile işaretler. Standart kütüphanenin diğer dalları ile `core` ve `alloc` dalları
açık iş olarak duruyor.

Bir çalıştırmanın neyi, yalnızca okumanın neyi gösterdiği: yukarıdaki sonuçlar, `DirEntry` durumu
ve bağlantılar üzerindeki `read_dir` hataları Linux'taki çalıştırmalardır, Linux'ta yorumlanan
macOS standart kütüphanesiyle de. `remove_dir_all` adımlarının bir denetim ile onun kullanımı
arasında boşluk bırakmadığı, yorumlayıcının yaptığı ve açık klasörü alan çağrılardan çıkar; tek bir
host çağrısının ortasında bir değiştirmeyle saldırıya uğratılmadı. `/proc` olmadan izlenen yol,
Linux'ta bu denetim için yapılmış bir derlemede çalıştı; bu derlemede yorumlayıcı ve test
`/proc/self/fdX` yolunu aradı: geç değiştirme `baum/a/zwei` klasöründe 501 ile sona erdi, hedefler
her girdisini ve her zamanını korudu, taşınan klasör de tanımlayıcısı üzerinden silinen iki girdiyi
kaybetmişti. Bir Mac'te `c83b156` commit'indeki, hâlâ Linux'un yanıtını bekleyen test 501 ile
başarısız oldu (bkz. "0.1.9'un doğrulanması").

### Yeni çağrıların yolları nerede biter

Yeni bir çağrının aldığı her yol, açık bir klasöre göreli bir yol da, 0.1.6'daki gibi çözümlenir:

- **Sunulan klasörün dışına götüren bir yol**, ister `..` ile, ister mutlak bir yol olarak, ister
  bir bağlantı üzerinden olsun, isteği 501 ile sonlandırır ve yolu belirtir. Bu, `read_dir`
  çağrısının açtığı klasör, `fs::copy` ve `fs::hard_link` çağrılarının iki yolu,
  `fs::set_permissions`, `fs::canonicalize` ve yeni bir bağlantının yolu için geçerlidir.
- **Dışarı götüren bir bağlantı**, bir sayfa onu `fs::read_link`, `fs::symlink_metadata` ya da
  `DirEntry::metadata` ile okuduğunda isteği 501 ile sonlandırır. Native Rust bağlantıyı tarif
  ederdi, ama metni klasörün dışında, sayfanın kullanamayacağı bir yoldur. Bir sayfa yalnızca
  klasörün içindeki bir yere bağlantı oluşturabilir: hedefi dışarı götüren bir bağlantı oluşturulmaz
  ve istek 501 ile sona erip hedefi belirtir. Henüz çözümlenmeyen bir hedefe, örneğin daha sonra
  yazılacak bir dosyaya, izin verilir ve sınır, bağlantı her kullanıldığında yeniden denetlenir.
  Programlar için arayüz açıkken bir sayfa hiçbir bağlantı oluşturamaz ya da taşıyamaz, bkz.
  yukarıdaki bölüm.
- **`read_dir` adları listeler.** Bir klasörün her adını, aralarında dışarı götüren bir bağlantı da
  olmak üzere verir, çünkü ad klasörün içinde durur ve native Rust da onu verir. Bağlantının
  götürdüğü şeyi okumak yukarıdaki gibi 501 ile sona erer.
- **Programlar için arayüz açıkken,** arayüzün okuyamayacağı bir ada, yani nokta ile başlayan bir
  ada ya da böyle bir ada giden bir bağlantıya ulaşan bir listeleme, o dosyayı okumanın yapacağı
  gibi, isteği 501 ile sonlandırır ve girdiyi belirtir. Girdiyi dışarıda bırakmak native Rust'ın
  vermediği bir sonuç olurdu. Sunucu tek bir dosya sunduğunda o dosyanın klasörü listelenemez ve
  `fs::canonicalize` yalnızca o dosyanın yolunu verir. `getcwd` her modda yanıt verir: sunulan
  klasör bir dosya değildir ve arayüzün `about` işlemi onu zaten adlandırır.

Sınırların testi, 501 ile sona ermesi gereken 17 yol daha sorar, ardından dışarıdaki dosyanın
kipinin (mode) değişmediğini ve hiçbir bağlantının, sabit bağlantının ya da kopyanın
oluşturulmadığını denetler ve içeride yanıt vermesi gereken on yol sorar. Arayüzün testi içinde
`.env` bulunan bir klasörü listeler ve `.env` dosyasının kanonik yolunu ister, ikisi de 501;
görünür bir klasörü listeler ve tek bir dosya sunulurken o dosyanın klasörünü listeler, bu da
501'dir.

### Bir dosya kilidi için yapılan beklemenin bir sınırı var

0.1.8, bir istek bir kilidi beklediğinde bunu log'una yazıyor ve sonra gerektiği kadar bekliyordu.
Başka bir programın sürekli tuttuğu bir kilit sunucunun bir thread'ini sürekli tutuyordu; aynı
dosyayı iki `File` üzerinden iki kez kilitleyen bir sayfa da, native programın takılıp kalacağı
gibi, sonsuza kadar bekliyordu. İki soruya karar verilmesi gerekiyordu: bir beklemenin bir isteğin
sınırlarına sayılıp sayılmadığı ve bir bekleme sona erdiğinde istemcinin ne gördüğü.

- **Bir bekleme adım saymaz.** Bir sayfanın bütçesi adımlarla, çağrılarla ve bellekle sayılır;
  beklemek ise iş değildir. Zamanı adım olarak saymak, bir sayfanın yanıtını başka bir programın
  hızına bağlı kılardı.
- **Bir beklemenin bunun yerine zamanla ölçülen bir sınırı vardır:** 30 saniye ya da 1 ile 3600
  saniye arasında `--lock-limit`. Varsayılan değer bir hazırlığın varsayılan değeridir ve yaygın
  araçların vazgeçtiği 60 saniyenin altındadır. Kilidi daha önce alan bir istek eskisi gibi devam
  eder.
- **İstemci adı konmuş bir hata görür.** Sınırda istek, adım sınırında olduğu gibi, 500 ve
  `X-Rusterpret-Error: runtime` ile sona erer. Mesaj dosyayı ve sınırı adlandırır,
  `the program waited 30 seconds for a lock of the file "…", the longest a request waits for one`,
  ardından seçeneğin adı gelir; log da `… gave up waiting for a file lock after 30 seconds` der.
  Native bir program hâlâ beklerdi. Sonu olmayan bir bekleme, bir tarayıcının gösterebileceği bir
  yanıt değildir; sınır onu bir sonuç yerine, onu adlandıran bir mesajla sonlandırır.
- **Sayfanın kendisinin tuttuğu bir kilit**, aynı dosyanın başka bir `File` yapısı üzerinden, hemen
  501 ile yanıtlanır: `a lock of the file "…", which the program holds through another descriptor, so that it waits forever in a single thread`.
  Sayfanın tuttuğu bir `Mutex` yapısının ikinci kez kilitlenmesi de aynı şekilde yanıtlanır.
  Yorumlayıcı hangi tanımlayıcıların bir kilidi paylaştığını bilir; bu yüzden `try_clone` ile
  yapılmış bir kopya üzerinden yeniden alınan bir kilit, native olarak olduğu gibi, tuttuğu kilidi
  değiştirir.

Standart kütüphanede sınırlı bir kilit beklemesi yoktur. `flock` içinde bloke olmuş bir thread bir
sinyal olmadan uyandırılamaz; program bu sinyali `unsafe` olmadan gönderemez ve geride bırakılan bir
thread, kilit serbest kalana kadar tanımlayıcıyı tutardı. Bu yüzden yorumlayıcı yeniden dener: önce
1 ms sonra, sonra her seferinde iki katı süre sonra, en fazla 16 ms'ye kadar. Bekleyen bir istek
bırakılmış bir kilidi native bir programdan 16 ms'ye kadar daha geç alabilir ve beklemesi, native
bir bekleyenin göründüğü `/proc/locks` içinde görünmez. Aynı anda yapılan iki saklamanın testi
0.1.8'den beri Linux'ta log'a ek olarak `/proc/locks` dosyasını da okuyordu; artık, bir Mac'te her
zaman yaptığı gibi, yalnızca log'u okur.

Yeni bir test `--lock-limit 1` ile başlatılmış bir sunucuyla bir kilit tutar: istek bir saniye sonra
500 ve mesajla sona erer, log iki satırı da gösterir, beklerken kilidi bırakılan bir istek 200 ile
yanıt verir, bir dosyayı iki kez kilitleyen bir sayfa bir saniyeden kısa sürede 501 ile yanıt verir
ve bir dosyayı, sonra da `try_clone` ile yapılmış kopyasını kilitleyen bir sayfa 200 ile yanıt verir.

### Bir Mac'te 0.1.8

"Rusterpret Debugger" ajanı 0.1.8'i 2026-12-03 tarihinde proje sahibine ait bir MacBook'ta
denetledi; bu MacBook modeli olarak `Mac17,6`, işlemcisi olarak `Apple M5 Max`, 18 mantıksal
işlemci, 68,719,476,736 bayt (64 GiB) bellek ve `arm64` üzerinde macOS 27.0.1 (derleme `26A434`)
yazdırdı. Yüzde 100 dolu pilinde çalıştı ve son dakikanın yük ortalaması, adımlardan önce ve sonra
yapılan dört okumada 2.94 ile 3.54 arasındaydı. Aşağıdaki her süre o makinedeki tek bir gözlemdir,
bir ölçüm değildir; bu yüzden hiçbiri [`BENCHMARKS.md`](BENCHMARKS.md) dosyasında yer almaz.

Önce, 10:31 ile 10:39 arasında, kodu 0.1.8'in kodu olan `6d79c1b` aday sürümü:
`git diff 6d79c1b v0.1.8 -- src tests` boştur; etiket sürüm numarasını ve `measure.py` betiğinin iki
satırını, yani "0.1.8'in doğrulanması" bölümünde anlatılan portun erken denetimini ekler.

- **Testler:** `cargo test` 0 çıkış koduyla sona erdi: 80'i geçti, hiçbiri başarısız olmadı,
  benchmark ve `endurance` ölçümü yok sayıldı, 110.94 saniyede. 0.1.7 ile bu MacBook'ta başarısız
  olan iki test geçti.
- **Bir adresin yazılışı:** sayfaların listesinin testinde 404 ile yanıt vermesi gereken 19 adresin
  hepsi bunu yaptı; bunların arasında `UP.RS` dosyası için `/UP` ve `/UP.RS`, `/HELLO`, `/sub/PAGE`,
  bir bağlantı üzerinden `/a/SELF/x.txt` ve `/2024/PLAIN.txt` vardı. `/Hello`, `/2024/plain.txt` ve
  `/a/self/x.txt` 200 ile yanıt verdi. Aksanı, klasörün tuttuğu gibi kendi başına bir karakter olan
  `cafe\u{301}.txt` adı `/cafe%CC%81.txt` olarak 200 ile, aksanı tek bir karakterde taşıyan
  `/caf%C3%A9.txt` olarak da 404 ile yanıt verdi. Demek ki 0.1.8'in denetimi, büyük harfi küçük
  harften ayırt etmeyen bu Mac'in dosya sisteminde geçerlidir.
- **Aynı anda yapılan iki saklama:** sunucunun log'u, A-101 ve A-103 için iki `303` yanıtından önce
  iki `/vorgaenge waits for a file lock` satırı gösterdi. Yeniden başlatmadan sonra iki kayıt da
  oradaydı; A-102 için gönderilen form, klasör salt okunurken 500 ile, yeniden yazılabilir olduğunda
  da 303 ile yanıtlandı. Mac'te `/proc/locks` yoktur; bu yüzden test beklemeyi yalnızca log'da
  gördü.
- **Kullanımda olan bir portla aday sürümün `measure.py` betiği:** ajan portu kendine ait bir
  sunucuyla tuttu. `install --runs 1` 1 çıkış koduyla ve portun dolu olduğunu söyleyen mesajla sona
  erdi, ama ancak 325 saniye sonra: 0.9'un altında bir yük için 300 saniye bekleme (yük beklemenin
  başında 3.11, sonunda 3.58 idi), ardından rustup, toolchain ve derleme. Bu, 0.1.8'in Linux'taki
  denetiminin bulgusunun yeniden ortaya çıkmasıdır; etiket bunu düzeltir.
- **Boş bir portla `measure.py`:** `install --runs 1 --load 50 --starts 1 --calls 1 --changes 1`
  beklemesini yazdırdı, 3.27'lik bir yükte 0 saniye bekledi ve 0 çıkış koduyla sona erdi. Dokuz
  yanıtın hepsi denetlendi ve hepsi 200 idi. `report` 0 çıkış koduyla sona erdi; beklemeler tablosu,
  yani eşiğe ulaşan tek bir bekleme, `waits.tsv` ile uyuşuyor.
- **Bir yan etki:** testlerden önce ajan, checkout içinde `rustup toolchain list` çalıştırdı. Bundan
  sonra sabitlenmiş toolchain, Mac'teki hesabın `~/.rustup` klasöründe, 10:32'de kurulmuş olarak
  bulunuyordu, çünkü rustup, bir `rust-toolchain.toml` dosyasının adlandırdığı toolchain'i, o
  klasörde rustup'ın bir komutu çalıştığında kurar. Testlerin kendisi toolchain'in özel bir
  kopyasıyla çalıştı.

Ardından, 10:45 ile 10:51 arasında, yayımlanan sürüm, `v0.1.8` etiketi (`b1f996b` commit'ini
gösteren `29df9ba`):

- **README'deki kurucu**, GitHub'daki etiketten indirildi ve etiketin `install.sh` dosyasıyla bayt
  bayt aynıydı; `env -i` altında `/bin/zsh -f` ile, içinde `RUSTUP_HOME` ve `CARGO_HOME` bulunan boş
  bir `HOME`, `PATH=/usr/bin:/bin:/usr/sbin:/sbin`, `SHELL=/bin/zsh` ve kendine ait bir `TMPDIR` ile
  çalıştırıldı: rustup'ı, toolchain'i ve `rusterpret` 0.1.8'i kurdu, derleme 9.53 saniye sürdü, ve
  27.74 saniye sonra 0 çıkış koduyla ve `Rusterpret 0.1.8 is installed.` ile sona erdi. rustup,
  Linux'ta olduğu gibi, `HOME` klasörünün kullanıcının ana dizini olmadığını söyledi ve devam etti.
- **İlk sayfa:** `rusterpret serve hello.rs` adresini, standart kütüphanenin hazırlanmasıyla
  birlikte, başlatmadan 7.52 saniye sonra yazdırdı ve 7.67 saniye sonra 200 ile `42` yanıtını verdi.
  `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra aynı adres, aynı portu tutan aynı süreçten
  200 ile `48` yanıtını verdi.
- **Etiketin testleri:** temiz bir klondaki `cargo test` 0 çıkış koduyla sona erdi: 80'i geçti,
  hiçbiri başarısız olmadı, ikisi yok sayıldı, 112.97 saniyede.
- **Portun erken denetimi:** port ajanın bir sunucusu tarafından tutulurken `install` aşamasıyla
  çalıştırılan `measure.py`, 1 çıkış koduyla ve portu adlandıran mesajla 0.25 saniye sonra, ikinci
  bir çalıştırmada da 0.20 saniye sonra sona erdi; iki seferinde de sakin bir makine için yapılan
  beklemeden ve herhangi bir şey kurulmadan önce. Sonuç klasöründe yalnızca bu mesajı içeren
  `log.txt` vardı. Bu adımın ilk sürücüsü ayrıca özel ana dizinin boş kalmasını bekliyordu; bu
  başarısız oldu, çünkü macOS'in Python'u oraya bir önbellek yazar. Bu sürücünün bir hatasıydı ve
  ikinci çalıştırma adımın istediğini denetledi.

Bir Mac'te hâlâ açık olanlar: proje sahibinin bunun için serbest bıraktığı sakin bir Mac'te 0.1.7'ye
karşı benchmark ve proje sahibinin `CONTRIBUTING.md` içindeki "Checking a Mac by hand" adımlarını
kendisinin tekrarlaması.

### Testler

84 test, 0.1.8'dekinden dört fazla:

- `the_working_folder_of_a_page_is_the_served_folder_also_beyond_512_bytes`, yolu 512 bayttan uzun
  olan bir klasörü sunar ve `current_dir` ile `path::absolute` sonuçlarını onun kanonik yoluyla
  karşılaştırır.
- `a_file_lock_ends_a_request_at_its_limit_and_a_lock_the_page_holds_itself_is_reported`,
  `remove_dir_all_removes_only_the_link_when_a_folder_is_swapped_for_one_before_it_is_opened` ve
  `remove_dir_all_works_on_in_the_open_folder_when_it_is_swapped_for_a_link_after_it_was_opened`
  yukarıda anlatıldı.

Beş test daha fazlasını denetler: `files_answer_like_native_rust` 22 yerine 32 durumla,
`a_page_reaches_files_only_inside_its_folder` sınırdaki yeni çağrılarla ve 501 yerine testin
kendisinin listelediğini veren bir listelemeyle,
`a_page_reaches_no_hidden_file_while_the_interface_is_on` listelemeler, kanonik yollar, bir
sayfanın oluşturamayacağı bir bağlantı, kişinin oluşturduğu, sayfanın taşıyamayacağı ama
okuyabileceği bir bağlantı ve taşıyabileceği bir dosyayla, `command_line_rejects_bad_invocations`
`--lock-limit` seçeneğinin üç yanlış kullanımıyla, `rust_outside_the_scope_is_reported` da
desteklenmeyen çağrı olarak `fs::read_dir` yerine `std::env::set_current_dir` ile. Biri daha azını
denetler: `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write` beklemeyi
`/proc/locks` olmadan, yalnızca log'da görür.

0.1.3'ün incelemesindeki bir sayfa, bir girdi daha için native program gibi yanıt verir:
`pages/d05-runtime-services.rs`, `std::env::current_dir().is_ok()` sorar; 0.1.8 bunu 501 ile
yanıtlıyordu, 0.1.9 ise native olarak olduğu gibi `true` ile yanıtlar. Sayfanın `Review::DIFFERENT`
içindeki farklı girdilerinin sayısı 9'dan 8'e indi, çünkü 0.1.9 bu girdiyi doğru yanıtlar; bir
denetim gevşetildiği için değil. Olağan test incelemenin her on yedinci sayfasını çalıştırır; değişen
sayıyı `testctl.py full` komutunun derin çalıştırması buldu.

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile, 2026-12-03 tarihinde 12:32 ile 13:01 arasında,
0.1.1 ila 0.1.8'in sayılarıyla makinenin aynı başlatılışından sonra ve `1e71aea` commit'i üzerinde
ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause` aşamasında satır başına 15 başlatma, `pages`
aşamasında da sürüm başına bir çalıştırma yapıldı. Benchmark, ilk başlatmalar ve `pause` ile `pages`
aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.8'e karşı dönüşümlü olarak çalıştı.
Arayüzün dört yolu ve sıfırdan bir kurulum için 0.1.8'in sayıları, iki gün önce ölçülen kendi
bölümündekilerdir. `endurance` ölçümü ile `written` ve `long` aşamaları çalıştırılmadı: hazırlama
ve analiz süreçleri değişmedi, `written` ve `long` da 0.1.8 için çalıştırılmamıştı. Diğer süreçleri
sayan her çalıştırma sırasında bu süreçler 0.03 ila 0.17 işlemci kullandı. Sayılar, yöntemleriyle
birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Linux'ta sıfırdan bir kurulum,** tek seferlik kurulum olarak 42 ila 45 saniye sürer, 0.1.8 için
  39 ila 43 saniyeye karşılık; bu süre ağa bağlıdır. Ondan sonra sunucunun bir başlatılmasından
  sonraki ilk istek `examples/calculator.rs` için 30.0 ila 30.4 ms, `examples/vorgaenge` sayfası ve
  modülü için 47.3 ila 48.4 ms sürer. Değişmemiş bir istek 0.28 ila 0.29 ms ve 0.50 ila 0.51 ms, bir
  değişiklikten sonraki ilk istek ise kaydetmenin bitişinden itibaren sayıldığında 6.2 ila 6.4 ms ve
  22.2 ila 22.4 ms sürer; istemci Python ile yazılmıştır.
- **Sayfalar 0.1.8'deki kadar hızlı yanıt verir.** Benchmark'ın istekleri, başlatma, `fib(27)`, adım
  sınırı ve bir kaydın saklanması 0.1.8'deki kadar sürer: saniyede 188.6 ila 192.0 milyon adıma
  karşılık 190.1 ila 191.8 milyon adım. On bir sıradan sayfanın onu örtüşür; `HashMap` yapısı
  rastgele baytlardan başlayan `system.rs` dışında hepsi aynı adımlarla. `collections.rs`
  benchmark'ın her çalıştırmasında daha yüksekti, 1.036 ila 1.051 ms'ye karşılık 1.062 ila 1.105 ms;
  yan yana ölçüldüğünde iki sürüm aynı sürede çalıştı.
- **`703bb68` aday sürümü daha yavaştı ve nedeni düzeltildi.** Onun üzerinde `fib(27)`, 0.1.8 için
  33.3 ila 34.3 ms'ye karşılık 35.0 ila 35.5 ms sürdü, adım sınırına da yüzde 2.7 ila 7.2 daha geç
  ulaşıldı. Yan yana, iki sürüm de aynı şekilde derlenmiş olarak, `fib(27)` 31.4 ila 32.3 ms'ye
  karşılık 35.2 ila 35.4 ms sürdü; sistem çağrılarını yanıtlayan fonksiyonda `#[inline(never)]` ile
  35.1 ila 35.5 ms, `Fault::Waited` iki yerine tek bir alana sahip olduğunda ise 31.4 ila 31.8 ms.
  `Fault` 32 baytını korudu, ama iki alanla derleyici hatanın türünü kendine ait bir etiket yerine 8
  baytlık bir alanın bir nişinde tuttu ve her talimat bunu denetler. `1e71aea` üzerinde `fib(27)`,
  33.28 ila 33.85 ms'ye karşılık 33.33 ila 33.60 ms sürer.
- **Arayüzün dört yolu** 0.1.8 bölümündeki kadar ya da daha kısa sürer: 16 medyanın 14'ü örtüşür,
  ikisi daha aşağıdadır.
- **Program yüzde 4.2 daha büyük:** 1,366,728 yerine 1,424,224 bayt; son kodun eklediği `Fault`
  yerleşimi denetimiyle 1,424,248 bayt. Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana
  kadar 13.98 ila 14.73 s sürer; 14.10 ila 14.60 s'ye karşılık.

### 0.1.9'un doğrulanması

- `tests/acceptance.rs` içinde 84 test var, hepsi Linux'ta. Bunların 83'ü gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar. 0.1.9 için değişen testler Linux'ta yorumlanan macOS standart kütüphanesiyle de
  çalıştı.
- Her yeni durum, düzelttiği aday sürüme karşı çalıştırıldı: `files.rs` dosyasının 29 numaralı
  durumu `8d5a0c0` üzerinde bağımsız denetimin bulgusuyla başarısız olur, 30 numaralı durum
  `b4a3307` üzerinde, 31 numaralı durum `0be9066` üzerinde; açıldıktan sonra değiştirilen bir
  klasörün testi de bağlama çıkarıldığında bağlantının hedefini boş bulur. `fstatat`, `fclonefileat`,
  `fcopyfile`, `readdir64`, `copy_file_range` ya da `sendfile64` çağrılar tablosundan çıkarıldığında
  `files.rs`, ona ihtiyaç duyan durumda 501 ile sona erer. İki alanlı bir `Fault` varyantı derlenmez.
- "Rusterpret Debugger" ajanının Linux makinesinde gerçek HTTP üzerinden, kendi derlemesiyle ve her
  sunucu için boş bir önbellek klasörüyle yaptığı bağımsız denetimler:
  - `8d5a0c0`: geçmedi. `files.rs` dosyasının 22 ila 29 numaralı durumları, 168 `stat` girdisi,
    bağlantıların 7 hedefi ve 140 hash ile, native programla bayt bayt aynıdır; klasörün dışına
    götüren 25 yolun hepsi 501 ile sona erer ve dışarıda hiçbir şeyi değiştirmez; `--api` ile gizli
    girdiler ve sunulan tek bir dosya anlatıldığı gibi davranır; bir kilidin sınırı isteği 2.001 s
    sonra 500 ile ve log'un iki satırıyla sonlandırır, daha önce bırakılan bir kilit 0.403 s sonra
    200 ile yanıt verir, iki kez tutulan kilit 1.2 ms sonra 501 ile yanıt verir ve geride hiçbir
    tanımlayıcı ve hiçbir kilit kalmaz. Geçmeyen: klasör yeniden adlandırıldıktan sonra
    `DirEntry::metadata` (bkz. "Açıkken değişen bir klasör").
  - `b4a3307`: geçmedi. `DirEntry` durumu native programla aynıdır. Bir dosyaya giden bir bağlantı ve
    sarkan bir bağlantı üzerinde `read_dir`, `8d5a0c0` sürümünün native olarak olduğu gibi yanıt
    verdiği yerde 501 ile sona erdi; `remove_dir_all` çağrısının son adımı da yalnızca denetlenmiş
    bir yol kullandı.
  - `0be9066`: 30 numaralı durum ve `--api` ile ve onsuz bağlantı kuralları geçti; klasörün dışına
    götüren 25 yol, bir kilidin sınırı, saklama örneği ve adresler de geçti. Ajan kodda,
    `remove_dir_all` çağrısının bir adımının sayfanın daha önce açtığı bir listelemeyi alabileceğini
    buldu.
  - `9ec5b14`: geçti. Dört biçiminin hepsinde 31 numaralı durum, bir listeleme açıkken art arda iki
    çağrı, `PermissionDenied` ile başarısız olan bir ilk çağrı ve doğru ağacı silen bir ikinci çağrı,
    30 numaralı durum, bağlantı kuralları ve klasörün dışına götüren 25 yol. Ajan kodda, bir çağrının
    işaretinin çağrılar arasında benzersiz olmasını istedi; `703bb68` bunu yapar.
  - `c83b156`, yayının kodu: geçti. `files.rs` dosyasının 0 ila 31 girdileriyle ve ajanın
    `DirEntry`, açık tutulan listelemeler ve `remove_dir_all` için kendi sayfalarıyla 44 yanıt,
    hepsi 200 ve native programlarla bayt bayt aynı; bir kilidin sınırı 2.001 s sonra 500 ile,
    gövdesi ve log'un o istek için yazdığı üç satır `9ec5b14` sürümündekilerle bayt bayt aynı; daha
    önce bırakılan bir kilit 0.402 s sonra 200 ile, iki kez tutulan kilit 1.2 ms sonra 501 ile
    yanıt verdi, ardından öncekiyle aynı tanımlayıcılar vardı ve geride hiçbir kilit kalmadı;
    klasörün dışına götüren 25 yol 501 ile sona erdi ve dışarıda hiçbir şey değişmedi; `--api` ile
    ve onsuz oluşturulan ve taşınan bağlantılar; gizli girdiler ve sunulan tek bir dosya; bekleyen
    iki form, bir yeniden başlatma ve başarısız bir yazmayla saklama örneği; başka bir yazılışla 19
    adres, 404 ile; ve belgelerin testi. Yalnızca kodda ve derlemede okunan: daha eski
    listelemelerden alınan bir çağrının işareti ve `Fault` yerleşimi.
- "Rusterpret Debugger" ajanı `c83b156` sürümünü 2026-12-03 tarihinde 13:28 ile 13:36 arasında,
  Apple M5 Max'li MacBook'ta, pille çalışırken denetledi. `cargo test`: 83'ü geçti, 1'i başarısız
  oldu, 2'si yok sayıldı. Başarısız olan, açıldıktan sonra değiştirilen bir klasörün testiydi ve
  Linux'un yanıtını bekliyordu; Mac, kodunun söylediği gibi `baum/a/tief` klasöründe 501 ile yanıt
  verdi ve test klasörleri denetlemeden önce durdu. Test bunun için değiştirildi (bkz. "Açıkken
  değişen bir klasör"). `files.rs` dosyasının 22 ila 31 girdileriyle HTTP üzerinden yapılan, her
  biri kendine ait bir sunucuyla on karşılaştırma, Mac'teki native programla aynı baytları ve aynı
  dosyaları, adları, türleri, kipleri, içerikleri, sabit bağlantıları ve bağlantı hedeflerini verdi.
  Başka bir sürecin tuttuğu bir kilit isteği 2.008 s sonra 500, `X-Rusterpret-Error: runtime` ve
  mesajla sonlandırdı; istek beklerken bırakılan bir kilit 200 ile yanıt verdi; iki kez tutulan
  kilit 1.1 ms sonra 501 ile yanıt verdi; paylaşımlı kilitler ve `try_clone` ile yapılmış bir kopya
  200 ile yanıt verdi. Log'un iki satırı da oradaydı.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `e036d9f` commit'inin yalıtılmış
  bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve
  fuzz paketinin biçimlendirmesi ve lint'i, 84 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (83 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP için
  resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33 denetim), yeni seed
  1796302578 ve 20,000 turla, 0.1.3'ün incelemesinin her sayfasını çalıştıran derin rastgele
  çalıştırma, dört hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve
  `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü
  betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş
  bir zamanlama yok ve çalıştırma bunu söylüyor. `full` komutunun `c83b156` üzerindeki ilk
  çalıştırması, "Testler" altında anlatılan `d05-runtime-services.rs` inceleme sayfasının değişen
  sayısını bulmuştu.
- Açıldıktan sonra değiştirilen bir klasörün `e036d9f` içindeki değiştirilmiş testi bir Mac'te
  çalıştırılmadı: 0.1.9 yayımlandığında Mac çevrimdışıydı. Oradaki denetimi, bir sonraki sürümün ilk
  maddesidir.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile `1e71aea` üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde çalıştırıldı ve
  tablonun belirttiği sonucu verdi; tablonun hiçbir betiğinin kapsamadığı ve elle çalıştırılan, HTTP
  API'si üzerinden gönderilen form da. Tek bir satır tekrarlanmadı: bir sayfayı tarayıcıda açmak,
  çünkü o makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.

### 0.1.9'un yayını

2026-12-03 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.9` etiketli `75cfd9b` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.9 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı. Mac o sırada çevrimdışıydı; bu yüzden geç değiştirmenin değiştirilmiş testi yayından önce orada çalışmadı (bkz. "0.1.9'un doğrulanması").

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.9'u crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 9.3 saniye, derleme 7.7 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 17.2 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,422,912 bayttır, checkout içindeki derlemeden 1,336 bayt eksik. Bu konu incelenmedi.
- Kurulan komutla yeni çağrılar: yeni bir klasördeki bir sayfa bir dosyayı kopyaladı, klasörünü listeledi, çalışma klasörünü sordu ve `5 ["a.txt", "b.txt"] true` yanıtını verdi. `--lock-limit 1` ile başlatıldığında, kilidini başka bir sürecin tuttuğu bir sayfa 1.04 saniye sonra 500, `X-Rusterpret-Error: runtime` ve `the program waited 1 second for a lock of the file "daten/sperre"` ile yanıt verdi; log `/warten waits for a file lock` ve `/warten gave up waiting for a file lock after 1 second` satırlarını gösterdi ve kilit bırakıldıktan sonra aynı sayfa `gesperrt` yanıtını verdi.
- Bir güncelleme: `rusterpret` 0.1.8'i içeren bir dizin için çalıştırılan aynı satır, onu 8.1 saniyede 0.1.9 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 14.9 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.8'in klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.9'u kurdu. Toplam 30.4 saniye, derleme 7.8 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 14.4 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.9` etiketli `75cfd9b` commit'indeki yeni bir klonu `cargo test` ile 84 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi.

### 0.1.9'da henüz desteklenmeyenler

0.1.8 için listelenen her şey hâlâ geçerli; yukarıdaki 0.1.8 denetiminin yanıtladığı "0.1.8 bir
Mac'te henüz denetlenmedi" bunun dışındadır. Ek olarak:

- **0.1.9'un son testleri bir Mac'te çalışmadı.** "Rusterpret Debugger" ajanı, program kodu 0.1.9'un kodu olan
  `c83b156` sürümünü Apple M5 Max'li MacBook'ta denetledi: 83 test geçti, 1'i başarısız oldu ve 2'si
  yok sayıldı; başarısız olan test yalnızca Linux'ta geçerli olan bir yanıt bekliyordu. `e036d9f`
  sürümünün değiştirilmiş testi bir Mac'te çalışmadı; Mac, 0.1.9 yayımlandığında çevrimdışıydı.
  macOS'te bir klasör geç değiştirildikten sonra dosyalara ne olduğunu bir Mac'teki bir çalıştırma
  değil, kod ve Linux'ta çalıştırılan, `/proc` olmadan izlenen yol gösterir.
- **Çalışma klasörünü ve bir dosyanın zamanlarını değiştirmek:** `std::env::set_current_dir`
  (`chdir`), `File::set_modified` ve `File::set_times` (`futimens`) 501 ile yanıtlanır.
- **Kendine ait konumlarla `copy_file_range` ve `sendfile`** 501 ile yanıtlanır. Standart kütüphane
  bunları hiçbir zaman vermez.
- **macOS'te `fs::copy` genişletilmiş öznitelikleri ve erişim denetim listelerini kopyalamaz.** Bir
  sayfa onları standart kütüphaneyle okuyamaz.
- **Bir kilit için yapılan bekleme**, bırakılmış bir kilidi native bir programdan 16 ms'ye kadar
  daha geç alabilir.
- **Sınır bir yolda denetlenir, sonra yol kullanılır.** Programlar için arayüz olmadan, kendi
  bağlantılarını oluşturan ve iki isteği birbirine karşı zamanlayan bir sayfa, denetim ile kullanım
  arasında bir klasörü böyle bir bağlantıyla değiştirebilir. Arayüz açıkken bir sayfa hiçbir
  bağlantı oluşturamaz ve taşıyamaz. `remove_dir_all` ve `DirEntry` açık klasörler üzerinden çalışır
  ve bundan etkilenmez.
- **macOS'te `remove_dir_all`, açıldıktan sonra değiştirilen bir klasörü 501 ile yanıtlar;** native
  Rust ise orada tanımlayıcı üzerinden silmeyi sürdürür. Orada bir klasör yoluyla listelenir, çünkü
  `/proc/self/fd` yoktur; yolu artık açık klasöre götürmeyen bir listeleme de 501 ile sona erer.
  Yanlış yerde hiçbir şey silinmez.
- **Uzantısı olmayan bir dosya, aynı adlı bir sayfanın adresini alır.** Bu sürümün bir testi
  verilerini `doppelt.rs` sayfasının yanındaki `doppelt` dosyasına yazdı ve o andan itibaren
  `/doppelt` sayfayı çalıştırmak yerine boş dosyayı teslim etti. İkisinden hangisinin yanıt
  vereceği henüz verilmesi gereken bir karardır.

### 0.1.9'daki hatalar ve öğrettikleri

- **İki çağrı arasında değişiklik olmayan bir karşılaştırma.** `files.rs` her yeni çağrıyı native
  Rust ile karşılaştırıyordu, ama hiçbir durum bir klasörü listelemekle bir girdiye sormak arasında
  onu yeniden adlandırmıyor ya da değiştirmiyordu; ilk aday sürüm de kütüphanenin bir tanımlayıcı
  tuttuğu yerde bir yol tutuyordu. Bunu bağımsız denetim buldu. Kural: native Rust'ın bir
  tanımlayıcı tuttuğu yerde bir durum, yolun adlandırdığı şeyi iki çağrı arasında değiştirir ve
  sonucu karşılaştırır.
- **Kütüphaneyi, hazırlandığı bayraklar olmadan okumak.** `fs::remove_dir_all` planı, kütüphanenin
  `openat` ve `unlinkat` kullanan Linux kodundan geliyordu. Kütüphane yorumlama için `--cfg miri`
  ile hazırlanır ve bununla fonksiyon, değiştirilmiş bir klasöre karşı korunmayan taşınabilir yolu
  izler. İlk aday sürüm fonksiyonu çalışıyor olarak duyurdu, çünkü değişiklik içermeyen test
  geçmişti. Kural: standart kütüphaneden geçen bir yol, `miri` dâhil, hazırlamanın `cfg` ayarlarıyla
  okunur; bir çağrıya ulaşıldığı, onu tablodan çıkarıp testin 501 ile sona erdiğini görerek
  gösterilir; yol native yoldan farklı olduğu yerde de bir test onu iki yolun ayrıldığı yerde bozar.
- **Native Rust'ın açık bir klasöre bağlandığı yerde bir yolda yapılan denetim.** `b4a3307`
  düzeltmesi, `remove_dir_all` çağrısının her adımından önce yolun hâlâ açık klasöre götürdüğünden
  emin oluyor, sonra yolu kullanıyordu. Bir denetim ve bir kullanım iki adımdır; aralarında
  değiştirilen bir klasör görülmez. Bağımsız denetim bunu kodu okuyarak buldu. Kural: native Rust'ın
  açık bir klasöre göreli çalıştığı yerde yorumlayıcı da sistemi açık bir klasöre göreli çağırır; bir
  yolun denetimi yalnızca böyle bir çağrının bulunmadığı yerde yanıttır, başarısız olduğunda da 501
  ile.
- **Yoluyla alınan bir tutamaç.** `remove_dir_all` çağrısının ilk bağlaması bir adımın açık
  klasörünü adımın yoluyla arıyordu ve sayfanın daha önce o yolla açtığı bir klasörü buldu. Kural:
  kütüphanenin bir adımının yerine geçen açık bir klasör, kütüphanenin o çağrısına aittir; çağrı ve
  düzeyiyle bulunur, asla yalnızca bir yolla bulunmaz.
- **İki sistem için bir testte Linux'a ait bir beklenti.** Açıldıktan sonra değiştirilen bir
  klasörün testi, yorumlayıcının bir klasörü `/proc` üzerinden listelediği Linux'un yanıtını
  bekliyordu. Bir Mac'te yorumlayıcı yolla listeler ve kodun söylediği gibi 501 ile yanıt verir; test
  de klasörleri denetlemeden önce yanıtın denetiminde başarısız oldu, bu yüzden Mac'teki çalıştırma
  ne yanlış yerde hiçbir şeyin silinmediğini ne de bunun tersini gösterdi. Kural: sistemler arasında
  farklı olan bir yola dokunan bir test, beklentisini gördüğünden çıkarır, durumu yanıttan önce
  denetler ve başarısız olduğunda durumu yazdırır.
- **Yalnızca kendi durumuna karşı denetlenen bir hata yolu düzeltmesi.** `b4a3307`, bir bağlantı
  üzerinde başarısız olan bir `opendir` çağrısını, yazıldığı değiştirme için ve hiç değişmemiş bir
  dosyaya giden bir bağlantı ile sarkan bir bağlantı için de, native Rust'ın bir sayfanın işlediği
  bir hata verdiği yerde, 501 ile yanıtladı. `8d5a0c0` ikisini de doğru yanıtlamıştı. Kural: bir hata
  yolunun değişikliği, yazıldığı durumdan önce, o hatanın değişiklikle ilgisi olmayan durumlarını
  çalıştırır.
- **Bir hatanın varyantındaki, her talimatı yavaşlatan bir alan.** `Fault::Waited(String, u64)` bir
  talimatın hatasının boyutunu korudu, ama derleyicinin onun türünü tuttuğu yeri değiştirdi;
  `fib(27)` yan yana yüzde 9 ila 13, benchmark'ta yüzde 2 ila 7 daha uzun sürdü. Bunu önceki sürüme karşı
  yapılan benchmark gösterdi, aynı şekilde derlenmiş programların karşılaştırması onu `Fault`
  değişikliğine kadar daralttı, `offset_of!` de yeri değişen alanı gösterdi. Kural: her talimatın
  döndürdüğü şey yerleşimini korur, `Fault::LAID_OUT` bunu program derlenirken denetler ve
  benchmark'ın daha yavaş bir satırı, yayından önce nedenine kadar izlenir.
- **Kendi sayfasının adresindeki test verileri.** Bir testin sayfası verilerini, sayfanın adını
  taşıyan uzantısız bir dosyaya yazdı ve bir sonraki istek sayfa yerine o dosyayı aldı. Kural: bir
  testteki bir sayfanın verilerinin bir uzantısı vardır ya da kendine ait bir klasörde dururlar.

## 0.1.8 (2026-12-01)

0.1.8, 0.1.7'nin bir Mac'teki denetiminin bulduklarına yönelik değişiklikler getirir. Bir adres
artık bir dosyayı yalnızca klasörünün tuttuğu yazılışla bulur; böylece büyük harfi küçük harften
ayırt etmeyen Mac dosya sisteminde `/UP` artık `UP.RS` sayfasına ulaşmamalı, sayfaların listesi ile
yanıtlar da orada, Linux'ta olduğu gibi, birbiriyle uyuşmalıdır. Bir dosya kilidini tutulmuş bulan
bir istek bunu sunucunun log'unda söyler; böylece aynı anda yapılan iki saklamanın testi beklemeyi
log'da görür ve Linux'un `/proc/locks` dosyasına artık ihtiyaç duymaz. İkisi de Linux'ta denetlendi;
bir Mac'te henüz denetlenmedi. `measure.py` neyi beklediğini ve ne kadar
beklediğini söyler, yükün eşiğini bir seçenek olarak alır, bir sunucuyu başlatmadan önce portu
denetler ve bir sunucunun neden sona erdiğini gösterir. Bu bölüm ayrıca "Rusterpret Debugger"
ajanının 0.1.7'yi Apple M5 Max'li bir MacBook'ta denetlerken bulduklarını kaydeder. Programlar için
arayüzün işlemleri değişmedi. 0.1.8 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Tam yazılışıyla bir adres

Mac'te sayfaların listesinin testi `/UP` için 404 yerine 400 aldı. Sunucu `UP.rs` dosyasını aradı,
Mac'in dosya sistemi `UP.RS` dosyasını buldu ve sunucu onu hazırladı; oysa sayfaların listesi o
dosyayı adres vermeden anar, çünkü `.RS` bir sayfanın uzantısı değildir. Aynı şekilde `/INDEX`
adresi `index.rs` dosyasını, `/sub/PAGE` adresi `sub/page.rs` sayfasını, aksanlı bir harfi iki
biçiminden diğeriyle taşıyan bir adres de o harfi ilk biçimiyle taşıyan dosyayı bulurdu. Bir
sayfanın kaynağı hiçbir zaman teslim edilmedi.

Artık bir adresin her parçası, klasörün onu tuttuğu gibi yazılmış olmak zorundadır:

- Sunucu, bulduğu dosyanın kanonik yolunu adresle karşılaştırır. İkisinin aynı olduğu yerde başka
  hiçbir şey okunmaz. macOS'te bu yeterlidir: `realpath`, bağlantı olmayan her parçayı dosya
  sisteminin tuttuğu adla değiştirir ve bu adı `getattrlist` ile sorar (Apple'ın C kütüphanesi
  kaynağında, `stdlib/FreeBSD/realpath.c` dosyasında, bunun "matters on case-insensitive
  filesystems" olduğunu belirten yorumla birlikte).
- Linux'ta `realpath` isteğin yazılışını korur; bu yüzden büyük harfi küçük harften ayırt etmeyen
  bir klasör farkı göstermezdi. Sunucu, adresin her parçası için, büyük ve küçük harfleri birbiriyle
  değiştirilmiş adın var olup olmadığını sorar. Linux'un sıradan bir dosya sisteminde bu ad yoktur
  ve başka hiçbir şey okunmaz.
- Kanonik yolun, yolda bir bağlantı bulunduğu ya da yazılış başka olduğu için farklı olduğu yerde ve
  değiştirilmiş adın var olduğu ya da adda hiç harf bulunmadığı yerde sunucu yoldaki klasörleri
  okur; adresi de yalnızca her parçası bu klasörlerin girdilerinden biriyse, bayt bayt, kabul eder.
- `/blog` adresinden `/blog/` adresine yönlendirme de klasörün tam yazılışını gerektirir.

Sayfaların listesi adreslerini aynı fonksiyon üzerinden alır; bu yüzden liste ile yanıtlar
birbirinden farklı olamaz. Bunun maliyeti Linux'ta 0.1.7 ve 0.1.8 yan yana, adres başına dönüşümlü
olarak 2,000 istekle, iki kez ölçüldü (`research/2026-12-01-spelling` ve `BENCHMARKS.md`): bir sayfa
ya da bir dosya için en fazla 10 µs fazla, bir bağlantı üzerinden bir dosya için 13 ila 14 µs fazla
ve 1,000 dosyalık bir klasöre giden bir bağlantı üzerinden ulaşılan bir sayfa için 0.32 ila 0.33 ms
fazla; o klasör yolda okunur. Her istekte bir klasörü okumak medyanda 14 girdi için 10 µs, 1,000
girdi için 240 µs tutardı (oradaki `folders.rs`); bu yüzden klasör yalnızca kanonik yolun yazılışı
gösteremediği yerde okunur.

Linux'ta bu fark gösterilemez: test 0.1.7 ile de geçer. Linux makinesinde büyük harfi küçük harften
ayırt etmeyen bir klasör oluşturulamadı; makine, runner'ına ayrıcalıksız ad alanlarını (namespace)
ve FUSE'u vermez. Bunu yalnızca bir Mac'teki bir denetim gösterebilir; "0.1.8'in doğrulanması"
bölümü de bu denetimin ne kadar ilerlediğini söyler.

### Bir dosya kilidini bekleyen bir istek

Bir sayfa bir dosyayı `File::lock` ile kilitler. Kilidi başka bir istek ya da başka bir program
tuttuğunda sunucu artık bir kez beklemeden dener, log'una (isteğin adresiyle)
`/vorgaenge waits for a file lock` yazar ve sonra eskisi gibi bekler. Sayfa hiçbir fark görmez:
beklemeyen deneme başarısız olduğunda hiçbir şeyi değiştirmez ve sayfa, kilidi tuttuğunda devam
eder. Log, bir isteğin neden yanıt vermediğini gösterir; bu daha önce görünmezdi, çünkü bir kilidin
zaman sınırı yoktur.

Aynı anda yapılan iki saklamanın testi, iki isteğin de testin tuttuğu kilidi beklediğini görmek için
eskiden `/proc/locks` dosyasını okuyordu. macOS'te `/proc` yoktur; bu yüzden test orada başarısız
oldu. Test artık her sistemde log'un böyle iki satırını bekler, sonra hiçbir yanıtın gelmediğini ve
hiçbir şeyin saklanmadığını denetler ve var olduğu yerde ek olarak `/proc/locks` dosyasını okur.
Böyle bir satır yazmayan 0.1.7'ye karşı çalıştırıldığında test 60 saniye sonra "the server never
logged `/vorgaenge waits for a file lock`" mesajıyla başarısız olur.

### `measure.py` neyi beklediğini söyler

Mac'te `install` aşaması hiçbir şey yazdırmadan ilk çalıştırmasından önce 5 dakika, sonraki her
çalıştırmadan önce de bir dakika bekledi, çünkü kullanılmakta olan bir Mac'in yük ortalaması çoğu
zaman 0.9'un üzerindedir; adresinden önce sona eren bir sunucu da hiçbir neden bildirmedi. Artık:

- Sakin bir makine için yapılan her beklemeden önce bir satır amacı, eşiği, yükü ve en uzun
  beklemeyi adlandırır; beklemeden sonra da bir satır ne kadar beklendiğini ve eşiğe ulaşılıp
  ulaşılmadığını söyler. `--load` eşiği ayarlar; varsayılan değer 0.9'dur.
- Her bekleme, sonuç klasöründeki `waits.tsv` dosyasının bir satırıdır; `report` aşaması da
  beklemelerin bir tablosunu ve eşiğe ulaşmayan her beklemeyi gösterir.
- Port, ilk aşamadan önce ve her sunucu başlamadan önce yeniden denetlenir. Kullanımda olan bir
  port, ölçümü onu adlandıran bir mesajla sonlandırır.
- Adresini yazdırmadan önce sona eren bir sunucu, çıkış koduyla ve standart çıktısının ve standart
  hatasının son 20 satırıyla bildirilir.

### Bir Mac'te 0.1.7

"Rusterpret Debugger" ajanı 0.1.7'yi 2026-12-01 tarihinde, Apple M5 Max'li, 18 mantıksal işlemcili,
64 GiB bellekli ve macOS 27.0.1 yüklü bir MacBook'ta, şebeke elektriğinde ve paylaşılan yük altında
denetledi: aday sürüm denetlenirken 17:09 ile 17:57 arasında dakikada bir yapılan 49 okumada son
dakikanın yük ortalaması 2.83 ile 7.29 arasındaydı ve hiçbir zaman `measure.py` betiğinin 0.9'luk
eşiğinin altında değildi. Proje sahibi, 0.1.7'nin bir aday sürümünün `cargo test` komutunu proje
sahibine ait Apple Silicon'lu bir Mac'te çalıştırdı; sonucu 0.1.7'nin değişiklik günlüğünde
belirtilmiştir.

- **README'deki kurucu**, GitHub'daki `v0.1.7` etiketinden, yalnızca `HOME`, `PATH` ve `SHELL`
  bulunan boş bir ev klasöründe: rustup'ı, toolchain'i ve `rusterpret` 0.1.7'yi 142.36 saniyede
  kurdu ve `Rusterpret 0.1.7 is installed.` ile sona erdi. İlk başlatma, adrese kadar 8.55 saniye
  sürdü. `hello.rs`, `42` yanıtını verdi; `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra da
  aynı süreçten, yeniden başlatma olmadan `48` yanıtını verdi.
- **`v0.1.7` etiketinin testleri:** 80'i çalıştırıldı, 78'i geçti, 2'si başarısız oldu, 2'si yok
  sayıldı. Bu iki başarısızlık, bu sürümün ele aldıklarıdır: `/proc/locks` ve `/UP`. Belgelerin
  testi geçti.
- **Saklama örneği**, kodu 0.1.7'nin kodu olan `9396fd0` aday sürümü üzerinde: A-101 için art arda
  gönderilen iki formun ikisi de `303` ve `Location: /vorgaenge?erledigt=A-101` ile yanıtlandı,
  dosya `A-101` değerini bir kez içeriyordu, SIGINT ile durdurulup yeniden başlatıldıktan sonra
  A-101 tamamlanmıştı ve klasör salt okunurken A-102 için gönderilen form 500 ve
  `Permission denied (os error 13)` ile yanıtlandı; dosya ve liste ise olduğu gibi kaldı. Aynı
  kilitteki iki istek orada denenmedi.
- **Sıfırdan üç kurulum ölçüldü,** aynı aday sürüm üzerinde `install` aşamasıyla: 13,299 yanıt,
  hepsi denetlendi ve hepsi 200. Sayılar [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.
- **0.1.6, bir Mac'te çoğu sayfayı çalıştırmaz.** Benchmark'ın 0.1.6'ya karşı yapılan dokuz
  denemesinin hepsinde bu sürümün sunucusu `system.rs` test programını 501 ile yanıtladı, çünkü
  0.1.6, macOS standart kütüphanesinin `RandomState` kullanan her `HashMap` yapısının anahtarları
  için çağırdığı `CCRandomGenerateBytes` çağrısını yanıtlamaz. 0.1.7 onu yanıtlar ve benchmark'ı
  sonuna kadar çalıştı. Bu yüzden 0.1.7'nin 0.1.6'ya karşı benchmark'ı Mac'te karşılaştırılamadı.
  Oradaki bir sonraki karşılaştırma, sakin bir Mac'te 0.1.7'ye karşı 0.1.8'dir.

### Testler

80 test, 0.1.7'deki gibi. Bunların ikisi daha fazlasını denetler:

- `pages_lists_what_answers_and_follows_no_link_to_a_folder` testinde üç dosya daha var: `Hello.rs`,
  aksanı kendi başına bir karakter olan `cafe\u{301}.txt` ve `2024/plain.txt`. Test ayrıca, bir dosyayı ya
  da klasörü klasörün tuttuğundan başka biçimde yazdıkları için 404 ile yanıtlanması gereken 17
  adres daha ister; bunların arasında `/up`, `/hello`, `/readme`, `/SUB/page`, `/sub/PAGE`, `/SUB`,
  bir bağlantı üzerinden `/a/SELF/x.txt` ve aksanı tek bir karakterde taşıyan `/caf%C3%A9.txt`
  vardır. `/Hello`, `/cafe%CC%81.txt`, `/2024/plain.txt` ve bir bağlantı üzerinden `/a/self/x.txt`
  yanıt vermek zorundadır. Linux'ta test 0.1.7 ile de geçer, çünkü oradaki dosya sistemi büyük harfi
  küçük harften ayırt eder.
- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write`, kilidi bırakmadan önce
  log'da iki `/vorgaenge waits for a file lock` satırını bekler ve `/proc/locks` dosyasını yalnızca
  var olduğu yerde okur.
- `measure.py` betiğinin yeni bölümleri Linux'ta bir denemede bir kez çalıştı: başka bir programın
  tuttuğu bir port, var olmayan bir dosya için başlatılan bir sunucu ve eşiği 100 ve 0.01 olan
  beklemeler. "Rusterpret Debugger" ajanı bunları kendi başına yeniden çalıştırdı (bkz. "0.1.8'in
  doğrulanması").

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile, 2026-12-01 tarihinde 23:01 ile 23:58 arasında ve
0.1.1 ila 0.1.7'nin sayılarıyla makinenin aynı başlatılışından sonra ölçüldü. Her ölçüm üç kez
çalıştı; yalnızca `pause` aşamasında satır başına 15 başlatma, `pages` aşamasında da sürüm başına bir
çalıştırma yapıldı. Benchmark, ilk başlatmalar ve `pause` ile `pages` aşamaları, crates.io'dan
kurulduğu hâliyle `rusterpret` 0.1.7'ye karşı dönüşümlü olarak çalıştı. Arayüzün dört yolu ve
`endurance` ölçümü için 0.1.7'nin sayıları, sekiz saat önce ölçülen kendi bölümündekilerdir. Diğer
süreçleri sayan her çalıştırma sırasında bu süreçler 0.03 ila 0.06 işlemci kullandı. Yazılış
denetiminin maliyeti sonradan kendine ait bir programla, 0.1.7 ve 0.1.8 yan yana ölçüldü. Sayılar,
yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Linux'ta sıfırdan bir kurulum,** tek seferlik kurulum olarak 39 ila 43 saniye sürer, 0.1.7 için
  41 ila 44 saniyeye karşılık; bu süre ağa bağlıdır. Ondan sonra sunucunun bir başlatılmasından
  sonraki ilk istek `examples/calculator.rs` için 29.3 ila 30.1 ms, `examples/vorgaenge` sayfası ve
  modülü için 47.1 ila 47.5 ms sürer. Değişmemiş bir istek 0.28 ila 0.29 ms ve 0.39 ila 0.51 ms, bir
  değişiklikten sonraki ilk istek ise kaydetmenin bitişinden itibaren sayıldığında 5.9 ila 6.3 ms ve
  22.2 ila 22.6 ms sürer; istemci Python ile yazılmıştır.
- **Sayfalar 0.1.7'deki kadar hızlı yanıt verir.** Benchmark'ın istekleri, başlatma, `fib(27)`, adım
  sınırı ve bir kaydın saklanması 0.1.7'deki kadar sürer; yalnızca aşağıda adı geçen bir satır bunun
  dışındadır. Sekiz saat arayla ölçülen `endurance` hazırlamaları eskisi kadar ya da yüzde 1.7'ye
  kadar daha uzun sürer, bellek de aynıdır. `math.rs` ve `integers.rs` her çalıştırmada, aynı
  adımlarla, yüzde 1.5 ila 4.5 daha hızlıydı.
- **Yazılış denetimi bir sayfa ya da bir dosya için en fazla 0.010 ms tutar,** bir bağlantı üzerinden
  bir dosya için 0.013 ila 0.014 ms, 1,000 dosyalık bir klasöre giden bir bağlantı üzerinden bir sayfa
  için de 0.32 ila 0.33 ms. Saklama örneğinin listesi benchmark'ın her çalıştırmasında 0.02 ila 0.03
  ms daha yüksekti; yan yana ölçüldüğünde ise 0.1.7'deki kadar sürdü.
- **Standart girdi üzerinden MCP,** değişmemiş küçük bir sayfa için 0.102 ila 0.107 ms sürdü; sekiz
  saat önce ölçülen 0.1.7 bölümünde bu değer 0.085 ila 0.089 ms idi. Yan yana ölçüldüğünde iki sürüm
  aynı sürede çalıştı.
- **Program yüzde 0.5 daha büyük:** 1,359,824 yerine 1,366,728 bayt. Boş bir önbellek klasörüyle ilk
  başlatma, adres yazdırılana kadar 14.60 ila 14.80 s sürer; bu, her çiftte 0.1.7'den 0.0 ila 0.4 s
  daha fazladır.

### 0.1.8'in doğrulanması

- `tests/acceptance.rs` içinde 80 test var, hepsi Linux'ta. Bunların 79'u gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- Değiştirilen iki test 0.1.7'ye karşı da çalıştı: saklamanın testi orada 60 saniye sonra başarısız
  olur, çünkü 0.1.7 bir istek bir kilidi beklediğinde hiçbir satır yazmaz; sayfaların listesinin testi
  ise orada geçer, çünkü Linux makinesinin dosya sistemi büyük harfi küçük harften ayırt eder.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `39cb19e` commit'inin yalıtılmış
  bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve
  fuzz paketinin biçimlendirmesi ve lint'i, 80 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (79 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP için
  resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33 denetim), yeni seed
  1796166105 ve 20,000 turla derin rastgele çalıştırma, dört hedefin her biri için üç dakikalık fuzzing
  (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan devralınanlar:
  yok. Atlananlar: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell`
  bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve çalıştırma bunu söylüyor.
- "Rusterpret Debugger" ajanının Linux makinesinde gerçek HTTP üzerinden, kodu yayımlanan kod olan
  `39cb19e` commit'inin kendi derlemesiyle ve her sunucu için boş bir önbellek klasörüyle yaptığı
  bağımsız bir denetim: README'deki ilk sayfa, aynı süreçten `42` ve `48`; ajan kilidi kendisi
  tutarken saklama için gönderilen, log'a iki `/vorgaenge waits for a file lock` satırı yazan, kilit
  bırakılmadan önce tek bir bayt göndermeyen, sonra `303` ile yanıt verip iki kaydı da birer kez
  saklayan iki form ve hiçbir şey eklemeyen üçüncü bir form; bir dosyanın, bir klasörün ya da bir
  bağlantının başka bir yazılışıyla sekiz adres, hepsi 404, doğru yazılışlar ve bağlantılar yanıt
  verdi, `pages` işleminin her adresi de yanıt verdi; ve `measure.py` betiğinin üç yeni bölümü: dolu
  bir port, adresinden önce sona eren bir sunucu ve raporuyla birlikte bir yük eşiği. Altı noktanın
  hepsi geçti. Bir bulgu: dolu bir port ancak beş dakika 28 saniye sonra, sakin bir makine
  için yapılan beklemeden, toolchain'den ve derlemeden sonra bildirildi, çünkü port yalnızca her
  sunucudan önce denetleniyordu. `measure.py` artık onu ilk aşamadan önce denetler ve hemen durur;
  bunun için programın hiçbir kodu değişmedi. `39cb19e` commit'inin sıfırdan bir kurulumunun boş bir
  önbellek klasörüyle ilk başlatılışı orada adrese kadar 14.90 s sürdü; bunun 14.89 s'si standart
  kütüphanenin hazırlanmasıydı.
- Bir Mac'te henüz denetlenmedi: `cargo test` ve `measure.py` betiğinin yeni bölümleri, `c524216`
  aday sürümü üzerinde (bu, portun daha erken denetimi eklenmiş `6d79c1b` sürümüdür), proje sahibi
  Mac'i serbest bıraktığında "Rusterpret Debugger" ajanı tarafından orada çalıştırılacak. Linux'ta
  sayfaların listesinin testi 0.1.7 ile de geçer; bu yüzden bir Mac'te `/UP` adresinin artık 404 ile
  yanıt verip vermediğini henüz hiçbir çalıştırma göstermiyor.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile yayımlanan kod üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı ve tablonun belirttiği sonucu verdi. Kurulan
  komutun ilk başlatılışı orada, yanında `testctl.py full` çalışırken 15.9 s sürdü. Tek bir satır
  tekrarlanmadı: bir sayfayı tarayıcıda açmak, çünkü o makinenin tarayıcısının yerel adresleri
  açmasına izin verilmiyor.
- Çalıştırılmayanlar: Windows'ta hiçbir şey, gerçek bir tarayıcı, MCP sunucusuna bağlanan bir asistan
  ürünü, `measure.py` betiğinin `written` ve `long` aşamaları, birkaç saatlik bir ölçüm, aynı anda
  dörtten fazla istemci, Linux'ta büyük harfi küçük harften ayırt etmeyen bir klasör ve sakin bir
  Mac'te benchmark.

### 0.1.8'in yayını

2026-12-02 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.8` etiketli `b1f996b` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.8 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.8'i crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 10.2 saniye, derleme 8.7 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 17.5 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,366,816 bayttır, checkout içindeki derlemeden 88 bayt fazla. Bu konu incelenmedi.
- Kurulan komutla saklama, yeni klondaki `examples/ablage/` klasörünün bir kopyası üzerinde: denetim saklamanın kilidini kendisi tutarken A-101 ve A-103 için iki form gönderildi. Sunucunun log'u iki `/vorgaenge waits for a file lock` satırı gösterdi ve kilit bırakılmadan önce hiçbir yanıt gelmedi. Ardından ikisi de `303 See Other` ve kendi `Location` başlığıyla yanıtlandı ve iki kayıt da birer kez saklandı. A-101 için gönderilen üçüncü bir form `303` ile yanıtlandı ve hiçbir şey eklemedi.
- MCP'nin resmî TypeScript istemcisi, `examples/site` klasörünün bir kopyası üzerinde kurulan komutla: on bir araç, üç prompt, MCP kaynağı olarak klasörün dosyaları ve `/double` için `x=21` ile `run` aracından `42`; bir port ile de aynısı, ayrıca istemci bağlıyken `curl` ile `42`.
- Bir güncelleme: `rusterpret` 0.1.7'yi içeren bir dizin için çalıştırılan aynı satır, onu 7.8 saniyede 0.1.8 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 14.8 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.7'nin klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.8'i kurdu. Toplam 31.0 saniye, derleme 7.7 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu; komutun ilk başlatılışı 15.0 saniye sürdü ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.8` etiketli `b1f996b` commit'indeki yeni bir klonu `cargo test` ile 80 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. 0.1.8 bir Mac'te henüz denetlenmedi; proje sahibi Mac'i serbest bıraktığında "Rusterpret Debugger" ajanı `c524216` aday sürümünü orada çalıştırır.

### 0.1.8'de henüz desteklenmeyenler

0.1.7 için listelenen her şey hâlâ geçerli; yerini aşağıdaki ilk maddenin aldığı "Bir Mac'te
yalnızca testleriyle denetlendi", "Büyük/küçük harfi ayırt etmeyen bir dosya sisteminde bir adres"
ve "Bir test Linux gerektirir" bunun dışındadır. İkinci platform için:

- **0.1.8 bir Mac'te henüz denetlenmedi.** 0.1.7 orada elle denetlendi. Bir Mac'te `/UP` adresinin
  artık 404 ile yanıt verip vermediği, iki saklamanın testinin orada geçip geçmediği ve 0.1.8'in
  sakin bir Mac'te 0.1.7'ye kıyasla ne kadar hızlı olduğu, bir Mac'teki bir çalıştırma bunu
  gösterene kadar bilinmiyor.
- **Hiçbir denetimin ulaşmadığı yerde bir adresin yazılışı.** Linux'ta büyük harfi küçük harften
  ayırt etmeyen bir klasör, klasörleri okuyan yolu izler. Bu yol Linux'ta yalnızca harf içermeyen
  adlar ve bağlantılar için çalıştı, çünkü orada böyle bir klasör oluşturulamadı. `getattrlist`
  çağrısının klasörün tuttuğu adı vermediği bir Mac dosya sistemi ve aksanlı harflerin biçimini yok
  sayan ama büyük/küçük harfi yok saymayan bir dosya sistemi denenmedi.
- **Bir bağlantı üzerinden geçen bir adres, yolundaki klasörleri okur.** Bu, 1,000 dosyalık bir
  klasöre giden bir bağlantı için Linux makinesinde istek başına 0.32 ila 0.33 ms daha uzun sürdü.

### 0.1.8'deki hatalar ve öğrettikleri

- **Yalnızca kendi dosya sisteminde geçerli olan bir test.** Sayfaların listesinin testi `/UP`
  adresini istiyordu ve Linux'ta her sürümde geçiyordu, çünkü oradaki dosya sistemleri büyük harfi
  küçük harften ayırt eder. Sunucu, bunu söylemeden buna güveniyordu ve bir Mac'teki ilk çalıştırma
  bunu gösterdi. Kural: sunucu bir adı bir dosyaya çevirdiği yerde, bulduğu adı kendisinden istenen
  adla karşılaştırır ve test, başka bir dosya sisteminin kabul edeceği yazılışları ister.
- **Kendi çıktısı olmadan adlandırılan bir makine.** 0.1.7'nin değişiklik günlüğü, proje sahibinin
  çalıştırmasındaki Mac'i Apple M5'li bir MacBook olarak adlandırdı; oysa o Mac'in hiçbir çıktısı
  bunu söylemiyordu ve daha önceki bir mesaj bir Mac Studio'dan söz etmişti. Hangi Mac olduğu
  bilinmiyor; bu yüzden artık proje sahibine ait Apple Silicon'lu bir Mac olarak anılıyor. Kural:
  bir makine, kendisinin yazdırdığına göre adlandırılır, örneğin `sysctl -n hw.model` çıktısına
  göre, bunun dışında da yalnızca bilindiği kadarıyla.
- **Satırsız bir bekleme.** `measure.py`, sakin bir makine için hiçbir şey yazdırmadan beş dakikaya
  kadar bekliyordu ve kullanılmakta olan bir Mac'te bu bir takılma gibi görünüyordu. Kural: birkaç
  saniyeden uzun sürebilecek bir bekleme, neyi beklediğini ve en fazla ne kadar bekleyeceğini,
  sonrasında da ne kadar sürdüğünü söyler.
- **Çok geç gelen bir denetim.** `measure.py` betiğinin ilk düzeltmesi portu her sunucudan önce
  denetliyordu; `install` aşaması ise ilk sunucusunu toolchain'den ve derlemeden sonra başlatır, bu
  yüzden dolu bir port ancak beş dakikadan fazla süre sonra ortaya çıktı. Bunu bağımsız denetim
  buldu. Kural: uzun işten önce denetlenebilen şey, daha sonra yeniden denetlense bile, ondan önce
  denetlenir.

## 0.1.7 (2026-12-01)

0.1.7, ikinci platformu hazırlar ve ilkini ölçer. Apple Silicon üzerindeki macOS'in standart
kütüphanesi artık Linux'ta yorumlanabilir: bir ayar, sunucunun `aarch64-apple-darwin` kütüphanesini
hazırlamasını ve her sayfayı o hedef için analiz etmesini sağlar; derin test çalıştırmaları da
testleri bu şekilde çalıştırır. Bu kütüphanenin sistemden istedikleri yanıtlanır: dosyalar için
yaptığı çağrılar, rastgele sayıları, mutex'i ve bir thread'i bekleten (park) semafor, ayrıca
`is_ascii` fonksiyonunun kullandığı NEON indirgemeleri. `Instant`, hiç geri gitmeyen, kendine ait bir
saati izler. `measure.py`, sıfırdan bir kurulumu rustup'tan bir değişiklikten sonraki ilk isteğe
kadar adım adım ölçer ve her yanıtı saklar. Linux'ta bunların hepsi bu sürüm için çalıştı. Proje
sahibi bir Mac'te bir aday sürümün testlerini elle çalıştırdı; "0.1.7'nin doğrulanması" başlığı
altında adları verilen üçü dışında hepsi geçti. Bir Mac'teki denetimin geri kalanı, `CONTRIBUTING.md`
içindeki adımlarla, açıktır ve sonucu sonraki bir sürüme girer. Programlar için arayüzün işlemleri
değişmedi. 0.1.7 Linux üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04).

### Linux'ta yorumlanan macOS standart kütüphanesi

`RUSTERPRET_TARGET=aarch64-apple-darwin` ile sunucu standart kütüphaneyi o hedef için, önbellek
klasöründe adı `-for-aarch64-apple-darwin` ile biten kendine ait bir klasörde hazırlar; analiz
süreçleri de her sayfayı o hedef için analiz eder. Yorumlayıcının o zaman çalıştırdığı MIR, macOS'in
MIR'idir: C kütüphanesinin başka fonksiyonları, başka sabitler, başka yerleşimler ve `core` içindeki
NEON yolları. Linux'ta çalışır; bu yüzden sistemin verdiği yanıt Linux'tan gelir, iki sistemin bir
şeyi farklı numaralandırdığı yerlerde çevrilerek. Bu, macOS'in bir denetimi değildir. Elde bir Mac
yokken macOS kütüphanesinin nelere ulaştığını bulur ve bulduğu her çağrı artık yanıtlanır. Bu ayar
testler içindir. O olmadan hiçbir şey değişmez.

macOS kütüphanesinin yaptığı çağrılar ve yorumlayıcının onlar için yaptıkları:

- `CCRandomGenerateBytes` ve `getentropy`: `HashMap` anahtarları için, Linux'taki `getrandom` ile
  aynı kaynaktan rastgele baytlar.
- `pthread_mutex_lock`, `pthread_mutex_trylock` ve `pthread_mutex_unlock`, hiçbir şey yapmayan
  `init`, `destroy` ve özniteliklerle birlikte: kütüphanenin macOS'teki `Mutex` yapısı. Bir istek tek
  bir thread üzerinde çalışır; bu yüzden yorumlayıcı hangi mutex'lerin tutulduğunu kaydeder. Tutulan
  bir mutex üzerinde `trylock`, `EBUSY` ile yanıt verir; tutulan bir mutex üzerinde sonsuza kadar
  bekleyecek olan ikinci bir `lock` ise isteği 501 ile sonlandırır.
- `dispatch_semaphore_create`, `dispatch_semaphore_wait`, `dispatch_semaphore_signal`,
  `dispatch_time` ve `dispatch_release`: kütüphanenin macOS'te bir thread'i nasıl beklettiği (park).
  Sayaç isteğin belleğinde tutulur. Sayaç sıfırken zaman sınırı olmadan yapılan ve başka hiçbir
  thread'in bitiremeyeceği bir bekleme isteği 501 ile sonlandırır; sınırı olan bir bekleme ise sürenin
  dolduğu yanıtını verir.
- `__error` ve `strerror_r`: `errno` değişkeninin yeri ve bir hatanın metni; Linux'taki
  `__errno_location` ve `__xpg_strerror_r` gibi. Metin host'a, host'un numarasıyla sorulur.
- `_tlv_atexit`: thread-local değerlerin yıkıcıları; Linux'taki `__cxa_thread_atexit_impl` gibi.
- `pthread_threadid_np`: thread'in numarası; Linux'ta olduğu gibi süreç numarası.
- Tamsayı şeritleri üzerindeki `simd_reduce_max` ve `simd_reduce_min` koda çevrilir, çünkü
  `is_ascii` içindeki NEON fonksiyonu `vmaxvq_u8` onları kullanır.

### macOS'te dosyalar

0.1.6'nın yanıtladığı, dosyalar için on beş çağrı Linux'unkilerdir. macOS'te standart kütüphane bir
dosyayı `open` ile açar, verilerini `statx` yerine `fstat`, `stat`, `lstat` ve `struct stat` ile
sorar, `lseek` ile konum değiştirir, `ftruncate` ile keser, `sync_all` ve `sync_data` çağrılarını da
`fcntl` ve `F_FULLFSYNC` (51) ile kalıcı kılar. Bunlar artık host tablosunun, Linux çağrılarının
yanında duran girdileridir; `struct stat` da macOS'in düzenlediği gibi, doğum zamanıyla birlikte alan
alan yazılır. Bu çağrıların taslağı platform dalının worktree'sinde yazılmış ve hiç derlenmemişti.
Bu sürüm için derlendi ve denetlendi.

İki sistem bazı şeyleri farklı numaralandırır ve yorumlayıcı sınırda çevirir:

- `open` bayrakları ve `fcntl` komutları hedefin numaralarıyla okunur ve host'unkilere çevrilir:
  `O_CREAT` macOS'te `0x200`, Linux'ta `0o100` değerindedir; `F_DUPFD_CLOEXEC` ise 67 ve 1030. Host'ta
  karşılığı olmayan bir bayrak isteği 501 ile sonlandırır ve bayrakları adlandırır.
- Host'un bir hatası sayfaya, hedefin ona verdiği numarayla bildirilir: `EWOULDBLOCK` macOS'te 35,
  Linux'ta 11; `ENOTEMPTY` 66 ve 39. On üç numara çevrilir: dosyalar için yapılan çağrıların, iki
  sistemin farklı numaralandırdığı hatalarına ait olanlar; bunlar, sabitlenmiş toolchain'in standart
  kütüphanesinin kullandığı libc 0.2.191'den alındı. `strerror_r`, host'a metni sormadan önce
  numarayı geri çevirir.
- Hedef her istekte değil, süreç başına bir kez okunur.

Bir Mac'te host ve hedef aynıdır ve hiçbir şey çevrilmez: `open` bayrakları, Linux için Linux'ta
olduğu gibi, sisteme sayfanın verdiği hâliyle gider; bu yüzden tablonun dışındaki bir bayrak, örneğin
`O_LARGEFILE`, 0.1.6'da olduğu gibi iletilir. Linux'ta macOS için yorumlandığında
`files.rs` dosyasının 22 durumu, çıktısındaki hata numaraları macOS'inkilerle değiştirildikten sonra,
Linux'taki native program gibi yanıt verir. `F_FULLFSYNC` tablodan çıkarıldığında aynı test 10
girdisinde 501 ile sona erer; demek ki çağrıya ulaşılıyor.

### Thread kütüphanesinin anahtarı

`pthread_key_t` Linux'ta dört, macOS'te sekiz bayttır ve `pthread_key_create` dört bayt yazıyordu.
Değişkeni çağrıdan önce sıfır olmayan bir anahtar, orada bulunan değerin üst dört baytını koruyordu;
bu, hata vermeyen yanlış bir değerdi. Platform dalının notları bunu kaydetmişti ve bu sürüm için
düzeltildi: anahtar hedefin genişliğinde yazılır. `process.rs` anahtarlarını en büyük değerden
başlatır ve küçük olup olmadıklarını söyler; native olarak küçüktürler. Eski genişlikle, Linux'ta
yorumlanan macOS kütüphanesi native Rust'ın `true` yanıtını verdiği yerde `false` yanıtını verir.
Linux'ta hiçbir şey değişmez.

### Kendine ait bir saatle `Instant`

`clock_gettime` her saati sistem saatiyle yanıtlıyordu; bu yüzden bir `Instant` duvar saatini izliyor
ve saat ayarlandığında geri gidebiliyordu. Artık yalnızca Linux'ta ve macOS'te 0 numaralı
`CLOCK_REALTIME` sistem saatini okur. Diğer her saat isteğin başlangıcından itibaren, bir günden
başlayarak sayar; böylece bir `Instant`, bir gündür çalışan bir makinede native olarak olduğu gibi, en
fazla bir gün geriye kaydırılabilir.

### Sıfırdan bir kurulumun ölçülmesi

Yol haritası karşılaştırılabilir sayılar ister: temiz bir ortamdan kurulum ve birbirinden ayrı olarak
sunucu başlatıldıktan sonraki ilk istek, bir düzenlemeden sonraki ilk istek ve hazırlanmış sayfanın
tekrarlanan istekleri; tek seferlik kurulum ayrıca bildirilir. `measure.py` betiğinin `install`
aşaması bunu yapar. "Rusterpret Debugger" ajanı, aşamanın ilk sürümünü ondan herhangi bir sayı
alınmadan önce inceledi ve sayılarının yeniden hesaplanmasını imkânsız kılacak beş şey buldu:

- Başlamadan önce programı derliyor ve eski sürümü başlatıyordu; bu önbellekleri ısıtıyordu ve ikinci
  bir program gerektiriyordu. Ayrıca sunucuya, içinde `RUSTERPRET_TARGET` ya da `RUSTERPRET_GATE`
  ayarlanmış olabilecek oturumun ortamını veriyordu. Aşama artık hiçbir şey derlemez; her adım ve
  sunucu temizlenmiş ortamı alır.
- Yanıtlara bakmıyordu: ilk istekler ve değişmemiş istekler gövdeyi atıyordu, "değişiklik" de bir
  yorumdu; bu yüzden eski ve yeni gövdenin ikisi de `16` idi. Artık her yanıtın durum kodu, sürümü,
  nasıl hazırlandığı ve gövdesi denetlenir, her değişiklik yeni bir değerdir ve her yanıt ham bir
  dosyanın bir satırıdır.
- İlk başlatma standart kütüphanenin hazırlanmasını içeriyordu ve bir yenilemenin süresi dosya
  yazılmadan önce başlıyordu. İkisi artık birbirinden ayrıdır.
- Medyan, ortadaki iki değerden büyük olanıydı, p95 yöntemi adlandırılmıyordu, toolchain de betikte
  sabitti ve raporda yoktu. Medyan artık `statistics.median`; rapor p95'in yöntemini, `rustc -vV`
  çıktısını, commit'i ve örneklerin kaynağını adlandırır.
- `/proc` olmayan bir sistemde, örneğin macOS'te, betik ilk başka süreçte sona ererdi: bir öznitelik
  ile bir metot aynı adı taşıyordu. Bu düzeltildi ve bir deneme çalıştırması, macOS'in izlediği yolu
  Linux'ta çalıştırdı.

### Testler

80 test, 0.1.6'dakinden iki fazla:

- `reductions_over_vector_lanes_answer_like_native_rust`, `tests/programs/lanes.rs` dosyasını
  çalıştırır; bu program altı tamsayı tipinden vektörleri `aarch64` üzerinde `vmaxvq` ve `vminvq` ile,
  başka yerlerde iterator'larla indirger ve `is_ascii` çağırır. Linux'ta `aarch64-apple-darwin` için
  yorumlandığında her örnekte x86_64 üzerindeki native çalıştırmayla uyuşur.
- `instant_follows_a_clock_of_its_own_like_native_rust`, native Rust ile karşılaştırarak bir
  `Instant` değerinin sistem saati olmadığını, birçok okumada geri gitmediğini ve bir dakika geriye
  kaydırılabildiğini denetler. Eski saatle ilk yanıt farklıdır.
- Değişti: `files_answer_like_native_rust`, ayar Apple'a ait bir hedefi belirttiğinde native
  çıktının hata numaralarını macOS'inkilerle değiştirir. `files.rs` ayrıca 17 numaralı durumunda,
  x86_64 üzerindeki Linux'ta bir dosyayı `O_LARGEFILE` ile açar. `process.rs`, thread kütüphanesinin
  anahtarlarını en büyük değerden başlatır ve küçük olup olmadıklarını söyler.
- `testctl.py` içinde `nightly` ve `full` profillerinde yeni bir alan var, `foreign-target`:
  `RUSTERPRET_TARGET=aarch64-apple-darwin` ile bütün testler. Bir test gerekçesiyle dışarıda
  bırakılır, çünkü x86_64 vektör kodunu x86_64 üzerindeki native çalıştırmayla karşılaştırır. Bir
  klasörü listeleme çağrısını adlandıran test de `open` yanıtlanır yanıtlanmaz orada çalıştı ve artık
  dışarıda bırakılmıyor.

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile ve 0.1.1 ila 0.1.6'nın sayılarıyla makinenin aynı
başlatılışından sonra ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause` aşamasında satır başına 15
başlatma, `pages` aşamasında da sürüm başına bir çalıştırma yapıldı. Benchmark, ilk başlatmalar ve
`pause` ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.6'ya karşı dönüşümlü
olarak çalıştı. Arayüzün dört yolu ve `endurance` ölçümü için 0.1.6'nın sayıları, bir gün önce
ölçülen kendi bölümündekilerdir. Diğer süreçleri sayan her çalıştırma sırasında bu süreçler 0.02 ila
0.04 işlemci kullandı. Bir karşılaştırma sonradan kendine ait bir programla ölçüldü: yeniden
kullanılan bir sürümdeki istek, yan yana. Sayılar, yöntemleriyle birlikte
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Linux'ta sıfırdan bir kurulum,** tek seferlik kurulum olarak 41 ila 44 saniye sürer: rustup
  0.7 s, 1.5 GB boyutundaki toolchain 19 ila 22 s, `cargo install` 6.6 ila 6.7 s, ilk başlatmada
  standart kütüphane de 14.2 ila 14.5 s. Ondan sonraki ilk istek 106 ila 111 ms sürer.
- **Kurulu komutla çalışmak:** sunucu hazırlanmış kütüphaneyle başlatıldıktan sonra ilk istek
  `examples/calculator.rs` için 29.3 ila 29.7 ms, `examples/vorgaenge` sayfası ve modülü için 46.9 ila
  47.2 ms sürer. Değişmemiş bir istek 0.27 ila 0.29 ms ve 0.37 ila 0.50 ms, bir değişiklikten sonraki
  ilk istek ise kaydetmenin bitişinden itibaren sayıldığında 6.0 ila 6.2 ms ve 22.0 ila 22.7 ms sürer;
  istemci Python ile yazılmıştır.
- **Sayfalar 0.1.6'daki kadar hızlı yanıt verir.** Düzenlemeden sonraki bir istek, `fib(27)`, adım
  sınırı, başlatma, saklama ve arayüzün dört yolu 0.1.6'daki kadar sürer; `endurance` hazırlamaları
  eskisi kadar ya da biraz daha kısa sürer, bellek de aynıdır. Benchmark'ın her çalıştırmasında bir
  satır daha yüksekti: 7 satırlık bir sayfanın yeniden kullanılan bir sürümünde istek, 0.142 ila 0.160
  ms'ye karşılık 0.161 ila 0.204 ms. Yan yana, 5,000 isteklik dört turda 0.1.7 iki turda daha yavaş,
  ikisinde daha hızlıydı.
- **Üç test programı her çalıştırmada daha hızlıydı,** aynı adımlarla: `math.rs` yüzde 2.2 ila 5.5,
  `integers.rs` yüzde 0.4 ila 2.0 ve `abstractions.rs` yüzde 0.2 ila 12.1. 0.1.7, onların yürüttüğü
  hiçbir şeyi değiştirmedi.
- **Program yüzde 1.6 daha büyük:** 1,338,992 yerine 1,359,824 bayt; 6.46 yerine 6.58 saniyede
  derlenir. Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar 14.57 ila 14.74 s
  sürer, eskisi gibi.

### 0.1.7'nin doğrulanması

- `tests/acceptance.rs` içinde 80 test var, hepsi Linux'ta. Bunların 79'u gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- 0.1.6'ya göre yeni ve değiştirilmiş testler: yukarıda listelenen iki yeni test ve değişiklikler.
  Hepsi native Rust ile karşılaştırır: `lanes.rs` ve `instant.rs` native olarak çağrılan aynı
  fonksiyonlarla, `files.rs` ve `process.rs` kendilerine ait native programlarla.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `4086c12` commit'inin yalıtılmış
  bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve
  fuzz paketinin biçimlendirmesi ve lint'i, 80 test, Linux'ta yorumlanan macOS standart
  kütüphanesiyle aynı testler (79 geçti, biri nedeniyle birlikte dışarıda bırakıldı), MCP için
  resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu üzerinden 33 denetim), yeni seed
  1796141905 ve 20,000 turla derin rastgele çalıştırma, dört hedefin her biri için üç dakikalık fuzzing
  (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan devralınanlar:
  yok. Atlananlar: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell`
  bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve çalıştırma bunu söylüyor.
- "Rusterpret Debugger" ajanının, kodu yayımlanan kod olan `0db80f3` üzerinde kendi derlemesiyle
  gerçek HTTP üzerinden yaptığı bağımsız bir denetim: boş `CARGO_HOME` ve `RUSTUP_HOME` ile sıfırdan
  bir kurulum, README'deki ilk sayfa, `examples/vorgaenge` modülünde tip hatası içeren bir düzenleme
  ve hatanın düzeltilmesi, yeniden kullanılan sürümler ve bir yeniden başlatma, `examples/ablage`
  saklaması (kilitte tutulan iki form, tekrarlanan bir form, bir yeniden başlatma, salt okunur bir
  klasör ve `--api`), Linux'ta yorumlanan macOS standart kütüphanesiyle aynı saklama, `WouldBlock`
  için macOS'te 35, Linux'ta 11 numarası, ve `install` aşamasının ham dosyalarından 20 satır; ajan
  bunlardan bir tablo satırının medyanını ve p95 değerini yeniden hesapladı. Yedi ölçütün hepsi
  geçti.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile yayımlanan kod üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı ve tablonun belirttiği sonucu verdi. Kurulan
  komutun ilk başlatılışı orada, yanında `testctl.py full` çalışırken 17.8 s sürdü. Tek bir satır
  tekrarlanmadı: bir sayfayı tarayıcıda açmak, çünkü o makinenin tarayıcısının yerel adresleri
  açmasına izin verilmiyor.
- Proje sahibi bir Mac'te `cargo test` komutunu, kodu yayımlanan kod olan `9396fd0` aday sürümü
  üzerinde, proje sahibine ait Apple Silicon'lu bir Mac'te çalıştırdı: 82 test; 77'si geçti, 3'ü
  başarısız oldu, 2'si yok sayıldı.
  `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write`, macOS'te bulunmayan
  `/proc/locks` dosyasını okur. `documents_and_installer_stay_in_step`, o commit bir çeviri turunun
  ortasında olduğu için başarısız oldu, tıpkı Linux'ta olduğu gibi.
  `pages_lists_what_answers_and_follows_no_link_to_a_folder` ise `/UP` için 404 yerine 400 aldı,
  çünkü Mac'in dosya sistemi büyük harfi küçük harften ayırt etmez (bkz. "Henüz desteklenmeyenler").
  Düzeltmeler 0.1.8 ile gelir.
- Çalıştırılmayanlar: bir Mac'teki denetimin geri kalanı, Windows'ta hiçbir şey, gerçek bir tarayıcı,
  MCP sunucusuna bağlanan bir asistan ürünü, `measure.py` betiğinin `written` ve `long` aşamaları,
  birkaç saatlik bir ölçüm, aynı anda dörtten fazla istemci, hareketli parçası olmayan bir diskte ya
  da bir ağ dosya sisteminde saklama.

### 0.1.7'nin yayını

2026-12-01 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.7` etiketli `5131bab` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.7 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.7'yi crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 9.2 saniye, derleme 7.4 saniye sürdü. Kurulan komutun ilk başlatılışı, standart kütüphanenin hazırlanmasıyla birlikte, adres yazdırılana kadar 15.3 saniye sürdü. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,359,928 bayttır, checkout içindeki derlemeden 104 bayt fazla. Bu konu incelenmedi.
- Kurulan komutla saklama: `examples/ablage/` klasörünün bir kopyası üzerinde A-101 için gönderilen forma `303 See Other` ve `Location: /vorgaenge?erledigt=A-101` ile yanıt verdi, `A-101` değerini `.daten/erledigt.txt` dosyasına yazdı ve SIGINT ile durdurulup yeniden başlatıldıktan sonra A-101'i tamamlanmış olarak gösterdi. `.daten` salt okunurken A-102 için gönderilen form 500 ve `Permission denied (os error 13)` ile yanıtlandı; liste ve dosya olduğu gibi kaldı. `--api` ile başlatıldığında aynı form 501 ile yanıtlandı.
- Bir güncelleme: `rusterpret` 0.1.6'yı içeren bir dizin için çalıştırılan aynı satır, onu 7.9 saniyede 0.1.7 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden hazırladı, adresini 15.4 saniye sonra yazdırdı ve `hello.rs` için `42` döndürdü. 0.1.6'nın klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.7'yi kurdu. Toplam 29.2 saniye, derleme 7.6 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.7` etiketli `5131bab` commit'indeki yeni bir klonu `cargo test` ile 80 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Programlar için arayüz 0.1.7'de değişmedi ve kurulan komutla denenmedi. Mac'te proje sahibi, denetimin bir sonraki adımı olarak kurucuyu elle çalıştırır.

### 0.1.7'de henüz desteklenmeyenler

0.1.6 için listelenen her şey, "Yalnızca Linux" dışında hâlâ geçerli: macOS'in dosyalar için
çağrıları artık yanıtlanıyor ve bu bölümün anlattığı gibi denetleniyor. İkinci platform için:

- **Bir Mac'te yalnızca testleriyle denetlendi.** macOS çağrıları, Linux'ta yorumlanan standart
  kütüphanesiyle denetlenir; proje sahibi de bir aday sürümün testlerini bir Mac'te çalıştırdı ve
  bunların üçü başarısız oldu. Bir Mac'in ne kadar hızlı olduğu ve kurulum betiğinin orada çalışıp
  çalışmadığı, proje sahibi denetimin geri kalanını bildirene kadar açıktır.
- **Büyük/küçük harfi ayırt etmeyen bir dosya sisteminde bir adres.** Dosya sistemi varsayılan
  olarak büyük harfi küçük harften ayırt etmeyen bir Mac'te `/UP` adresi, sayfaların listesinin
  adres vermeden andığı `UP.RS` sayfasını bulur; aynı şekilde `/INDEX` de `index.rs` dosyasını
  bulurdu. Bir sayfanın kaynağı yine de asla teslim edilmez.
- **On üç hata numarası çevrilir:** Linux ile macOS arasında, dosyalar için yapılan çağrıların, iki
  sistemin farklı numaralandırdığı numaraları. Başka bir numara olduğu gibi geçer; bu yalnızca macOS
  kütüphanesi Linux'ta yorumlandığında önem taşır.
- **Bir test Linux gerektirir:** aynı anda yapılan iki saklamanın testi, iki isteğin de kilidi
  beklediğini görmek için `/proc/locks` okur. macOS'te `/proc` yoktur.

### 0.1.7'deki hatalar ve öğrettikleri

- **Hiç derlenmemiş bir taslak.** macOS'in dosyalar için çağrıları 2026-11-30 tarihinde platform
  dalının worktree'sinde yazılmış ve o oturum sona erdiğinde commit edilmeden ve derlenmeden orada
  bırakılmıştı. Herhangi bir işe başlanmadan önce o oturumun notları okunduğu için bulundular; bu,
  0.1.0'ın kuralıdır. İlk kez derlendiğinde taslak derleme hatası vermedi ve macOS'in dosya
  çağrılarının Linux'taki ilk çalıştırılması ilk hatasını hemen buldu: hata numarası sayfa için
  çevriliyordu, ama metni Linux'a macOS'in numarasıyla soruluyordu; bu yüzden `ENOTEMPTY` "Object is
  remote" diye okunuyordu. Kural: bir sistemden diğerine geçen bir numara iki yönde de çevrilir ve
  karşılaştırma numarayı ve metni gösterir.
- **Yanıtlarına bakmayan bir ölçüm.** `install` aşamasının ilk sürümü istekleri ölçüyor, gövdeleri
  atıyor ve bir yorumu değiştiriyordu; bu yüzden yanlış bir gövde doğruymuş gibi ölçülürdü. Bunu,
  aşamadan herhangi bir sayı alınmadan önce "Rusterpret Debugger" ajanının incelemesi buldu. Kural:
  bir ölçüm ölçtüğü her yanıtı denetler, onu ham bir satır olarak saklar ve ölçtüğü bir değişiklik
  bir değeri değiştirir.
- **Başka bir sistem için yazılmış, hiç çalışmamış bir yol.** `measure.py` betiğinin `/proc` olmayan
  sistemler için yedek yolu, ilk başka süreçte sona ererdi, çünkü bir öznitelik ile bir metot aynı adı
  taşıyordu. Mac için yazılmış ve hiç çalıştırılmamıştı. Kural: başka bir platform için yazılmış bir
  yol, çalıştığı söylenmeden önce bir kez bu platformda, taklit edilerek çalıştırılır.
- **Aynı gün, yine aynı hata.** `install` aşamasının bir denemesini küçülten seçenekler `starts` adlı
  bir öznitelik ayarlıyordu ve `starts` aynı zamanda bir aşamadır. Deneme yalnızca `install`
  aşamasını çalıştırdı; bu yüzden `starts` aşamasını isteyen ilk çalıştırma, sürüm için yapılan
  ölçüm oldu ve bu ölçüm, sonuçlarını sakladığı `benchmarks` ile `pause` aşamalarından sonra orada
  bir `TypeError` ile sona erdi. Bu sayımların artık başka adları var, kalan aşamalar `starts` aşamasının başından itibaren
  yeniden çalıştı ve `measure.py` başlamadan önce kendisinden istenen her aşamanın bir metot olduğunu
  denetler. Kural: bir yerde az önce düzeltilmiş bir hata bütün dosyada aranır ve onu bulan bir
  denetim uzun işten önce çalışır.
- **Linux'u değiştiren bir çeviri.** Bayrak tablosunun ilk sürümü her `open` çağrısını, Linux için
  Linux'ta da çeviriyordu; bu yüzden tablonun dışında olup 0.1.6'nın ilettiği bir bayrak isteği 501
  ile sonlandırırdı. Değişiklik ölçümden önce yeniden okunurken bulundu ve `files.rs` dosyasının 17
  numaralı durumu artık böyle bir bayrakla bir dosya açar. Kural: iki sistem arasındaki bir çeviri,
  ikisi aynı sistem olduğunda hiçbir şey yapmaz.
- **Tek bir platformdan okunan bir genişlik.** Thread kütüphanesinin anahtarı Linux'un genişliğiyle
  yazılıyordu. Testler macOS kütüphanesiyle geçti, çünkü anahtarları sıfır değerinden başlıyordu.
  Kural: yorumlayıcının sistem için yazdığı bir değer hedefin genişliğine sahiptir ve bir test, bu
  değerin yazıldığı belleği sıfırdan farklı bir şeyle başlatır.

## 0.1.6 (2026-11-30)

0.1.6, bir sayfanın kendisine gönderileni tutmasını sağlar. Bir sayfa, sunucunun sunduğu klasörün
altında `std::fs` ile dosya okur ve yazar; yazdığı şey bir sonraki istekte ve sunucu yeniden
başlatıldıktan sonra da oradadır. `examples/ablage/` kayıtları bir formla tamamlandı olarak
işaretler ve onları bir dosyada tutar. Aynı anda gönderen iki istemcinin ikisi de onayını ancak
kaydı saklandıktan sonra alır, iki kez gönderilen bir form kaydını bir kez saklar, sunucu öldürülüp
yeniden başlatıldıktan sonra liste iki kaydı da gösterir, başarısız olan bir yazma ise nedeniyle
yanıtlanır ve daha önce saklanan liste okunabilir kalır. 0.1.6 ayrıca, sayfası hazırlanırken gelen
ve sayfanın bir modülü az önce kaydedilmiş olan bir isteğin ne aldığını düzeltir; bir hazırlığın
sınırındaki 503 de artık isteğin boş bir analiz sürecini ne kadar beklediğini söyler. Programlar için
arayüzün işlemleri değişmedi. 0.1.6 Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te ya da Windows'ta çalıştırılmadı.

### Saklama için eksik olan

0.1.5 bir formu işliyor ve hiçbir şey tutmuyordu. Bir kaydı saklayan en küçük sayfa neyin eksik
olduğunu gösterdi: `std::fs::write`, C kütüphanesine yaptığı ilk çağrıda, `open64` çağrısında, 501
ile sona erdi. Örnek için başka hiçbir şey eksik değildi. Klasörün oluşturulması, kilit, yeni dosya,
yeniden adlandırma ve `sync_all` standart kütüphanenin sıradan fonksiyonlarıdır ve yorumlayıcı
kütüphaneyi onun MIR'inden çalıştırır. Eksik olan, kütüphanenin dosyalar için sisteme yaptığı
çağrılardı.

Başka üç yol düşünüldü ve seçilmedi:

- **Rusterpret'ın kendine ait bir deposu,** yani bir sayfanın bir anahtar ve bir değerle çağırdığı
  bir fonksiyon. Onu kullanan bir sayfa artık native olarak derlenmez; testlerin her sayfası ise
  `rustc` ile derlenmiş aynı dosyayla karşılaştırılır.
- **SQLite gibi bir veritabanı.** C ile yazılmış bir kütüphanedir ve yorumlayıcı yabancı kod
  çalıştırmaz.
- **Sunucuda iki istek arasında tutulan bir değer.** Yeniden başlatmada kaybolur; bir `static` de
  her istekte başlangıç değeriyle başlar.

Bu yüzden 0.1.6, standart kütüphanenin dosyalar için yaptığı çağrıları yanıtlar; verilerin biçimi,
kilit ve bir kaydın ne olduğu sayfanın Rust kodunda kalır.

### Bir sayfada dosyalar

Yorumlayıcı, `std::fs` kütüphanesinin Linux'ta çağırdığı, C kütüphanesine ait 15 fonksiyonu
yanıtlar: `open64`, `read`, `write`, `close`, `fsync`, `fdatasync`, `flock`, `lseek64`,
`ftruncate64`, `statx`, `mkdir`, `rmdir`, `unlink`, `rename` ve kütüphanenin ondan istedikleri için
`fcntl`. Bunları sunucunun kendi standart kütüphanesinin aynı işlemleriyle yanıtlar; böylece bir
hata, native bir programda olduğu gibi, sistemin verdiği kodu ve metni taşır. Bir sayfanın bunlarla
kullanabildikleri:

- `fs::read`, `fs::read_to_string`, `fs::write`, `File::open`, `File::create`, `File::create_new`,
  `append`, `truncate`, `create` ve aynı anda okuma ve yazma ile `OpenOptions`, bir dosya üzerinde
  `Read`, `Write` ve `Seek`, `BufReader` ve `BufWriter`, `set_len`, `try_clone`
- `fs::metadata` ve `File::metadata`: uzunluk, tür, izinler ve zamanlar
- `fs::create_dir`, `fs::create_dir_all`, `fs::remove_file`, `fs::remove_dir`, `fs::rename`
- bir dosyanın ve bir klasörün `sync_all` ve `sync_data` çağrıları
- `File::lock`, `lock_shared`, `try_lock`, `try_lock_shared` ve `unlock`

Bir isteğin kendi açık dosyalar tablosu vardır. Numaralar, yeni bir süreçte olduğu gibi 3'ten
başlar, aynı anda en fazla 1,021 dosya açık olabilir ve hâlâ açık olan her dosya istek bittiğinde
kapatılır; bir panic'ten sonra ya da bir sınırda da. İsteğin tuttuğu bir kilit de onunla birlikte
sona erer.

**Bir sayfa klasörünün altındaki dosyalara ulaşır.** Göreli bir yol, alt klasördeki bir sayfa için
de sunucunun sunduğu klasörden başlar; sunucu tek bir dosya sunuyorsa o dosyanın klasöründen başlar.
Oradan dışarı çıkan bir yol, ister `..` ile, ister mutlak bir yol olarak, ister sembolik bir bağlantı
üzerinden olsun, yorumlayıcının çalıştırmadığı diğer her şey gibi isteği 501 ile sonlandırır ve
yanıt yolu belirtir:

```text
rusterpret: runtime error in `run`: the program reached the file "../outside.txt", which lies outside the served folder: a page reaches only files below its folder
```

Klasörün içindeki bir yol, sistemin çözümlediği gibi çözümlenir: her `..` öncesinde o ana kadar
ulaşılan klasöre bakılır; bu yüzden native bir programda olduğu gibi `missing/../file` bulunmaz ve
`file.txt/` bir klasör değildir. Klasörün içindeki sembolik bir bağlantı, hedefi klasörün içinde
olduğu sürece izlenir; hedefi henüz var olmayan bir bağlantı da. Ne sıradan bir dosya ne de bir
klasör olan bir dosya, örneğin adlandırılmış bir kanal (named pipe), sayfa onu açtığında 501 ile
bildirilir.

Sunucu, yolunun bir parçası nokta ile başlayan hiçbir dosyayı teslim etmez; bu yüzden bir sayfa
verilerini `.daten` gibi, bir tarayıcının alamayacağı bir klasörde tutar.

### Arayüz açıkken dosyalar

Programlar için arayüz açıkken, yani `--api` ile ya da `rusterpret mcp` ile, bir sayfa yalnızca
arayüzün kendisinin okuyabildiği dosyalardan derlenir: sunucu tek bir dosya sunuyorsa yalnızca
sunulan dosya, aksi hâlde klasörün altındaki, adları ve klasörleri nokta ile başlamayan dosyalar.
0.1.2'nin bu kuralı, sayfa yazan bir programın, kişinin ona hiç göstermediği `.env` ya da `.git`
gibi şeyleri okumasını önler. Dosya okuyan çalışan bir sayfa bu kuralı aşabilirdi; bu yüzden aynı
kural artık `std::fs` için de geçerlidir: arayüz açıkken, bir parçası nokta ile başlayan bir yol
isteği 501 ile sonlandırır:

```text
rusterpret: runtime error in `run`: the program reached the file ".env", which the interface for programs may not read: while that interface is on, a page reaches only the files the interface reaches, the served file alone or the files below the served folder whose names and folders do not start with a dot
```

Sunucu tek bir dosya sunduğunda arayüz yalnızca o dosyayı okur; arayüz açıkken çalışan bir sayfa da
yalnızca o dosyaya ulaşır, klasörünün diğer dosyalarına ulaşmaz. `examples/ablage` verilerini
`.daten` içinde tutar ve `rusterpret serve` ile saklar. Arayüz açıkken bir forma bu 501 ile yanıt
verir. Arayüz üzerinden de saklayacak bir sayfa verilerini adı nokta ile başlamayan bir klasörde
tutar; sunucu o zaman bu klasörün dosyalarını bir tarayıcıya da teslim eder. Arayüz olmadan bir
sayfa klasörün altındaki her dosyaya ulaşır.

### Örnek: tamamlanmış kalan kayıtlar

`examples/ablage/` iki dosyadan oluşur. `vorgaenge.rs`, `/vorgaenge` adresinde üç kaydı, açık
olanların her birini bir "Erledigt" düğmesiyle listeler ve bir kaydı `pub fn post` içinde saklar.
`speicher.rs`, tamamlanmış kayıtların numaralarını her satıra bir tane olmak üzere
`.daten/erledigt.txt` içinde tutar. Bir kaydın saklanması:

1. `create_dir_all(".daten")`, ardından `.daten/sperre` üzerinde `File::lock`. İkinci bir istek,
   birincisi bitene kadar burada bekler.
2. Listeyi oku. Kayıt listedeyse dur: iki kez gönderilen bir form ikinci kez hiçbir şey saklamaz.
3. Listenin tamamını yeni bir `.daten/erledigt.txt.neu` dosyasına yaz, ona `sync_all` uygula ve onu
   `rename` ile listenin üzerine taşı. Ardından, yeniden adlandırma diskte olsun diye klasörün
   `sync_all` çağrısı.
4. `post` ancak o zaman `Location: /vorgaenge?erledigt=A-101` ile `303 See Other` döndürür. Sunucu
   bir yanıtı fonksiyon döndüğünde gönderir; böylece tarayıcı onayı kayıt saklandıktan sonra alır.

Okumak kilit gerektirmez. Yeniden adlandırma listeyi tek adımda değiştirir; böylece bir okuyucu ya
eski listeyi ya da yenisini görür, asla bir parçasını görmez. Bir adım başarısız olursa `post`
nedeniyle birlikte 500 ile yanıt verir ve saklanmış olan liste olduğu gibi kalır, çünkü yalnızca
eksiksiz yeni bir listeyle değiştirilir.

Kilit gereklidir, çünkü sunucu her isteği, her biri kendi yorumlayıcısıyla, kendi thread'inde
çalıştırır. Aynı anda saklayan iki isteğin ikisi de eski listeyi okurdu ve ikinci yeniden adlandırma
birincinin kaydını kaybettirirdi. `flock` ile alınan bir kilit açık bir dosyaya aittir; bu yüzden
aynı sunucunun iki isteği, iki sürecin yapacağı gibi birbirini dışlar.

### Bir modül değiştikten sonra gelen istek

Bir sayfanın yeni içeriği bir kez hazırlanır. Hazırlık sırasında gelen istekler onu bekler ve
sonucunu paylaşır (`X-Rusterpret-Prepared: shared`). Bir isteğin süren bir hazırlığı bekleyip
bekleyemeyeceğine yalnızca sayfanın metni karar veriyordu. Oysa sonuç sayfanın modüllerine ve dâhil
ettiği dosyalara da bağlıdır; yeniden kullanılan bir sonuç bunlara karşı denetlenir, paylaşılan bir
sonuç ise denetlenmiyordu. 0.1.4'ün incelemesi bunu buldu: `mod shared;` içeren bir `a.rs`
sayfasının analizi durduruldu, `shared.rs` `1` yerine `2` ile kaydedildi ve kayıttan sonra
gönderilen bir istek `1`, sürüm 1, `shared` aldı. Ancak ondan sonraki istek `2` aldı. Bu hata
0.1.4'te ve 0.1.5'te vardır.

Hazırlık bittiğinde bekleyen bir istek artık sonucunun oluşturulduğu dosyaları denetler. Bunlardan
biri değiştiyse istek sonucu almaz ve sayfayı yeniden ister: bekleyen isteklerin ilki tek bir yeni
hazırlık başlatır, diğerleri onu bekler. Bir istek bunu bir kez denetler, çünkü sonra beklediği
hazırlık istek geldikten sonra başlamıştır; dolayısıyla sonucu hiçbir zaman istekten eski değildir.
İlk hazırlığı başlatan istek yine onun sonucunu alır, çünkü kayıttan önce gelmiştir. Derleyici
sürecinin bir arızası yeni bir hazırlık olmadan yine bekleyen her isteğe ulaşır, çünkü böyle bir
sonuç hiçbir dosya kaydetmez.

### Hazırlık sınırındaki mesaj

Bir hazırlığın sınırı, 30 saniye ya da `--analysis-limit`, boş bir analiz sürecini beklemeyi ve
analizi birlikte kapsar; aynı anda en fazla dört analiz çalışır. Sınıra ulaşıldığında 503, sayfanın
analizinin sınırdan uzun sürdüğünü söylüyordu; 3 saniyenin 2.6 saniyesini boş bir süreci bekleyerek
geçirmiş bir sayfa için de. Bunu da 0.1.4'ün incelemesi buldu. 503 artık iki kısmı da adlandırır,
örneğin
`p4.rs was not prepared within the limit of 3 s: 2624 ms went to waiting for a free analysis process and 381 ms to the analysis, which was stopped`.
Bir süreç boşaldığında sınır zaten geçmişse sayfa analiz edilmez, süreç durdurulmak yerine havuza
geri döner ve 503, sınır içinde hiçbir analiz sürecinin boşalmadığını söyler. Bu son mesaja henüz
hiçbir test ulaşmadı: testte bir süreç her seferinde sınırdan önce boşaldı. README iki yerde
sınırın tek bir analizin süresi olduğunu söylüyordu; artık beklemeyi de adlandırıyor.

### Testler

78 test, 0.1.5'tekinden altı fazla:

- `cases_stored_at_the_same_time_survive_a_restart_and_a_failed_write`, `examples/ablage/`
  klasörünü sunar ve onu test programının içine derler. Test deponun kilidini kendisi tutar, `A-101`
  ve `A-103` kayıtlarını aynı anda gönderir ve `/proc/locks` sunucunun iki isteğinin de o kilidi
  beklediğini gösterene kadar bekler. O anda ikisinin de yanıtı yoktur ve hiçbir şey saklanmamıştır.
  Test kilidi bıraktığında ikisi de 303 alır ve her istemci, yanıtı geldiği anda kendi kaydını
  dosyada bulur. Ardından şunlar gelir: onay sayfası, aynı form bir kez daha (303, dosya iki satırda
  kalır), sunucunun öldürülüp aynı portta aynı klasörle yeniden başlatılması, parametresiz liste
  (A-101 ve A-103 tamamlanmış, A-102 açık), veri klasörünün salt okunur yapılıp A-102'nin
  gönderilmesi (`Permission denied (os error 13)` ile ve `X-Rusterpret-Error` olmadan 500, liste
  okunabilir, dosya değişmemiş) ve klasör yazılabilir olduğunda A-102'nin yeniden gönderilip
  saklanması. Her yanıt, aynı fonksiyonların kendilerine ait bir klasör için native olarak
  döndürdükleriyle karşılaştırılır.
- `files_answer_like_native_rust`, dosyalarla ilgili 22 durum içeren `tests/programs/files.rs`
  dosyasını, kendine ait bir klasörde native bir program olarak ve bir sayfa olarak, art arda iki kez
  çalıştırır ve metni karşılaştırır: klasörler, okuma ve yazma, eksik dosyalar, `create_new`, sona
  ekleme, yeniden adlandırma, silme, meta veriler, kilitler, konum değiştirme ve `set_len`, bir
  dosyanın ve bir klasörün `sync_all` çağrısı, 200,000 bayt, tamponlu satırlar, dosya olarak okunan
  bir klasör, `try_clone`, okumak için açılmış bir dosyaya yazma, geçersiz UTF-8, `..` ve sondaki
  bir eğik çizgi. Sonuçlar, hataların türleri, kodları ve metinleri uyuşur.
- `a_page_reaches_files_only_inside_its_folder`, klasörün dışında `..`, mutlak bir yol, sembolik bir
  bağlantı ve eksik bir dosyaya giden bir bağlantı üzerinden okur ve yazar; her seferinde yolla
  birlikte 501 ve dışarıdaki dosyanın değişmemiş olmasını bekler. Klasörün içinde `..` ile, mutlak
  bir yolla ve eksik bir dosyaya giden bir bağlantı üzerinden yazar ve adlandırılmış bir kanal için
  501 bekler. Ayrıca `fs::read_dir` çağrısının desteklenmiyor olarak bildirildiğini denetler.
- `a_page_reaches_no_hidden_file_while_the_interface_is_on`, sunucuyu `--api` ile başlatır;
  `examples/ablage` sayfasına gönderilen bir form ve `.env` dosyasının okunması için nedeniyle
  birlikte 501 ve hiçbir şeyin oluşturulmamış olmasını bekler. Verilerini `daten/` içinde tutan bir
  sayfa, HTTP API'sinin `run` işlemiyle bir form üzerinden bir kayıt saklar; dosya ve liste onu
  gösterir. `--api` ile tek bir dosya için başlatılan bir sunucu, yanındaki dosyayı okuyan bir
  sayfaya 501 ile, kendisini okuyan bir sayfaya ise kendi metniyle yanıt verir.
- `request_after_a_module_change_never_gets_the_older_module`, `a.rs` analizini kapıda durdurur,
  `shared.rs` dosyasını kaydeder, üç istek gönderir ve üçünün de sürüm 2'de `2` aldığını, birinin
  `fresh`, ikisinin `shared` olduğunu ve sonraki isteğin `reused` aldığını denetler. 0.1.4'ün koduyla
  başarısız olur.
- `a_saved_waker_resumes_a_pending_future_like_native_rust`: bir future ilk `poll` çağrısına
  `Pending` ile yanıt verir ve waker'ı saklar, sayfa onu bir kez uyandırır ve yeniden poll eder.
  Sayfa native olarak da yorumlanarak da `first=Pending before=0 after=1 second=Ready(42)` döndürür.
- Değişti: `rust_outside_the_scope_is_reported`, desteklenmeyen bir çağrının örneği olarak bir
  dosyanın okunmasını kullanıyordu. Artık `fs::read_dir` kullanıyor.
  `waiting_for_an_analysis_process_counts_against_the_limit`, incelemedeki gibi beşinci sayfayı
  istemeden önce dört sayfayı kapıda durdurur ve beşincinin 503'ünün en az bir saniyelik beklemeyi
  adlandırdığını ya da hiçbir sürecin boşalmadığını söylediğini denetler.
  `analysis_that_never_ends_is_stopped_at_the_limit` yeni mesajı denetler.
  `a_form_is_posted_redirected_and_confirmed_like_native_rust`, `examples/formular` sayfasının, bu
  sürümün hiçbir şey saklamadığını artık söylemeyen yeni cümlesini bekler.
- Benchmark'ta depo için üç yeni satır var. Saklama yapamayan daha eski bir program bunları dışarıda
  bırakır.

### Ölçülenler

Sayılar Linux test makinesinde, `measure.py` ile ve 0.1.1 ila 0.1.5'in sayılarıyla makinenin aynı
başlatılışından sonra ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause` aşamasında satır başına 15
başlatma, `pages` aşamasında da sürüm başına bir çalıştırma yapıldı. Benchmark, ilk başlatmalar ve
`pause` ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.5'e karşı dönüşümlü
olarak çalıştı. Arayüzün dört yolu ve `endurance` ölçümü için 0.1.5'in sayıları, aynı gün üç saat
önce ölçülen kendi bölümündekilerdir. Her çalıştırma sırasında diğer süreçler 0.02 ila 0.07 işlemci
kullandı. İki karşılaştırma sonradan kendine ait programlarla ölçüldü: saklamanın native süresi ile
yan yana `math.rs` ve başlatma. Sayılar, yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md)
dosyasındadır.

- **Bir kaydın saklanması 66.4 ila 67.1 ms, native olarak ise 67.1 ms sürer.** Aynı `speicher.rs`,
  `rustc -C opt-level=3` ile derlenip aynı diskteki bir klasörde çağrıldığında aynı süreye ihtiyaç
  duyar, çünkü iki `sync_all` çağrısı dönen bir sabit diski bekler. Zaten saklanmış bir kayıt için
  form 0.47 ila 0.50 ms, liste ise 0.40 ila 0.43 ms sürer.
- **Sayfalar 0.1.5'teki kadar hızlı yanıt verir.** Düzenlemeden sonraki bir istek, 7 satırlık bir
  sayfa için 6.43 ila 6.54 ms'ye karşılık 6.37 ila 6.61 ms, 196 satır için 36.29 ila 36.84 ms'ye
  karşılık 36.65 ila 37.18 ms sürer; arayüzün dört yolu eskisi kadar ya da daha kısa sürer,
  `fib(27)` ve adım sınırı da eskisi kadar sürer.
- **On bir test programının üçü her çalıştırmada daha yavaş:** `math.rs` yüzde 4.1 ila 7.1 ve
  `integers.rs` yüzde 1.1 ila 3.5, ikisi de aynı adımlarla; `system.rs` ise yüzde 0.8 ila 3.2.
  Hiçbiri dosya açmaz. `math.rs` yan yana yeniden ölçüldü: bir çalışma kopyasında derlenen aynı
  0.1.5 kaynağı kurulu 0.1.5'ten zaten yüzde 2.6 ila 4.0 daha yavaştı, 0.1.6 ise o derlemenin yüzde
  1.5 ila 4.3 üzerindeydi. Dosyalarla ilgili kodu, kütüphanenin çağrılarını yanıtlayan
  fonksiyondan dışarı taşıyan bir deneme daha da yavaştı ve benimsenmedi.
- **Süreç başlangıcı benchmark'ta yaklaşık 0.46 ms daha yüksek,** 6.79 ila 6.93 ms'ye karşılık 7.24
  ila 7.39 ms. Benchmark'ın her başlatmadan önce attığı adımlar olmadan yan yana başlatıldığında
  ikisi de aynı süreyi alır: 6.34 ila 6.48 ms'ye karşılık 6.37 ila 6.52 ms. Benchmark'taki fark
  açıklanmadı.
- **Bellek `endurance` ölçümünde aynıdır:** sunucu dört istemciyle 45.2 ila 46.0 MiB kapladı; bütün
  süreçler birlikte ise 598 MiB'a karşılık 593 MiB'a ulaştı. 24 sayfayla sunucu, en fazla 0.1 MiB
  farkla aynı belleği kaplar. Benchmark'ta sunucu, 0.1.5'inkinden 1.7 ila 1.9 MiB daha az bellek
  kapladı.
- **Program yüzde 1.4 daha büyük:** 1,321,072 yerine 1,338,992 bayt; 6.37 yerine 6.46 saniyede
  derlenir. İlk başlatma standart kütüphaneyi 14.44 ila 14.74 s içinde hazırlar, eskisi gibi.

### 0.1.6'nın doğrulanması

- `tests/acceptance.rs` içinde 78 test var, hepsi Linux'ta. Bunların 77'si gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- 0.1.5'e göre yeni ve değiştirilmiş testler: yukarıda listelenen altı yeni ve dört değiştirilmiş
  test. Yeni testlerin üçü native Rust ile karşılaştırır: `examples/ablage` sayfasının saklama
  işlemlerini test sürecinde çağrılan aynı fonksiyonlarla, `files.rs` dosyasının 22 durumunu kendine
  ait native bir programla, waker'ı da native olarak çağrılan aynı fonksiyonla.
- `uv run --no-project testctl.py full`, kodu yayımlanan kod olan `00af3ca` commit'inin yalıtılmış
  bir kopyası üzerinde, `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve
  fuzz paketinin biçimlendirmesi ve lint'i, 78 test, MCP için resmî TypeScript istemcisiyle yapılan
  denetim (her aktarım yolu üzerinden 33 denetim), yeni seed 1796070099 ve 20,000 turla derin
  rastgele çalıştırma, dört hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey
  bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri
  ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar:
  yok. Kurulmuş bir zamanlama yok ve çalıştırma bunu söylüyor.
- İkinci bir oturumun, "Rusterpret Debugger" ajanının, kendi derlemesiyle gerçek HTTP üzerinden
  yaptığı bağımsız bir denetim: `c1418e0` üzerinde kabulün altı ölçütü ve üç ölçüt daha geçti.
  Düzeltmelerden sonra, kodu yayımlanan kod olan `f095aaf` sürümünü denetledi: aynı anda gönderilen
  iki form `/proc/locks` içinde bekleyen iki istekle kilitte tutuldu ve ikisi de ancak saklandıktan
  sonra onaylandı; ayrıca tekrarlanan bir form, bir öldürme ve yeniden başlatma, parametresiz liste,
  başarısız bir yazma, klasörün sınırları, arayüz açıkken gizli dosyalar ve sunulan tek dosya, ve
  isteklerden sonra geride hiçbir dosya tanımlayıcısının ya da kilidin kalmaması. Hepsi geçti.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile yayımlanan kod üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı; bunların arasında `curl` ile
  `examples/ablage` de vardı: saklama, Ctrl+C ile durdurma, yeniden başlatma, salt okunur bir klasör
  ve `--api` ile aynı klasör. Tek bir satır tekrarlanmadı: bir sayfayı tarayıcıda açmak. O makinenin
  tarayıcısının yerel adresleri açmasına izin verilmiyor; bu yüzden formlar `curl` ile ve bir
  tarayıcının gönderdiğini gönderen testlerle gönderildi, ama bir tarayıcıyla gönderilmedi.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, gerçek bir tarayıcı, MCP sunucusuna
  bağlanan bir asistan ürünü, `measure.py` betiğinin `written` ve `long` aşamaları, birkaç saatlik
  bir ölçüm, aynı anda dörtten fazla istemci, hareketli parçası olmayan bir diskte ya da bir ağ dosya
  sisteminde saklama.

### 0.1.6'nın yayını

2026-11-30 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.6` etiketli `e4a8895` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.6 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.6'yı crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 8.2 saniye, derleme 7.2 saniye sürdü. Kurulan komutun ilk başlatılışı standart kütüphaneyi 14.7 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. Yeni bir klondaki `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,343,264 bayttır, checkout içindeki derlemeden 4,272 bayt fazla. Checkout'un bir klasöründen derlenen paketlenmiş crate, checkout içindeki derlemeyle aynı boyuttadır; dolayısıyla fark, cargo'nun indirilen crate'leri tuttuğu klasörde derlemekten gelir; 0.1.5 için fark 120 bayttı. Bu konu daha fazla incelenmedi.
- Kurulan komutla saklama: `examples/ablage/` klasörünün bir kopyası üzerinde A-101 için gönderilen forma `303 See Other` ve `Location: /vorgaenge?erledigt=A-101` ile yanıt verdi, `A-101` değerini `.daten/erledigt.txt` dosyasına yazdı ve SIGINT ile durdurulup yeniden başlatıldıktan sonra A-101'i tamamlanmış olarak gösterdi. `.daten` salt okunurken A-102 için gönderilen form 500 ve `Permission denied (os error 13)` ile yanıtlandı; liste ve dosya olduğu gibi kaldı. `--api` ile başlatıldığında aynı form 501 ve nedeniyle yanıtlandı, hiçbir şey yazılmadı.
- Kurulan komutun arayüzü: `examples/site` klasörünün bir kopyası üzerinde `rusterpret mcp` olarak başlatıldığında, MCP'nin resmî TypeScript istemcisine on bir araç, üç prompt ve klasörün dosyalarıyla yanıt verdi; `run` aracı da `/double` için `x=21` ile `42` döndürdü. `--port` ile başlatıldığında `about` aracı adresi bildirdi ve istemci bağlıyken `curl` orada `42` aldı.
- Bir güncelleme: `rusterpret` 0.1.5'i içeren bir dizin için çalıştırılan aynı satır, onu 7.4 saniyede 0.1.6 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.6 saniyede hazırladı ve `hello.rs` için `42` döndürdü. 0.1.5'in klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.6'yı kurdu. Toplam 28 saniye, derleme 7.1 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun `v0.1.6` etiketli `e4a8895` commit'indeki yeni bir klonu `cargo test` ile 78 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim bir Mac'te yapılmadı: 0.1.7 için bir Mac runner'ı öngörülüyor.

### 0.1.6'da henüz desteklenmeyenler

0.1.5 için listelenen her şey, bir sayfanın artık veri tutabilmesi dışında, hâlâ geçerli. Dosyalar
için:

- **Henüz yanıtlanmayanlar,** 501 ve fonksiyonun adıyla bildirilir: bir klasörü listelemek
  (`fs::read_dir`), `fs::copy`, `fs::canonicalize`, geçerli dizin, izinlerin ayarlanması, bağlantı
  oluşturma ve standart girdi.
- **Klasörün dışında hiçbir şey,** bir bağlantı üzerinden de değil, dışarı götüren bir bağlantıya
  `fs::symlink_metadata` ile bakmak için de değil.
- **Yalnızca Linux.** macOS'te standart kütüphane dosyalar için başka fonksiyonlar çağırır (`open`,
  `fstat`, `lseek`) ve 0.1.6 yalnızca Linux'ta çağırdıklarını yanıtlar.
- **Bir kilidin zaman sınırı yok.** Bir istek, başka bir istek bir kilidi tuttuğu sürece onu bekler
  ve beklemek adım saymaz; bu yüzden adım sınırı onu sonlandırmaz. Aynı kilidi iki kez alan bir
  sayfa, native bir programın yaptığı gibi sonsuza kadar bekler ve sunucudaki thread'ini bırakmaz.
  Aynısı makinedeki başka bir programın tuttuğu bir kilit için de geçerlidir.
- **Veriler klasörün dosyalarıdır.** Sunucu onları ne yedekler ne de sayfa değiştiğinde biçimlerini
  değiştirir.

### 0.1.6'daki hatalar ve öğrettikleri

- **Yanıt gibi görünen bir ret.** İlk sürüm klasörün dışındaki bir yolu "permission denied" ile
  yanıtlıyordu. Bir program bu hatayı ele alabilir ve native Rust başka bir hata verir: incelemenin
  `/definitely/not/here` okuyan sayfası native olarak `NotFound` alır. Bu, incelemenin dosya kullanan
  sayfaları yeniden çalıştırıldığında, hiçbir şey bitmiş olarak commit edilmeden önce bulundu. Böyle
  bir yol artık isteği 501 ile sonlandırır. Kural: Rusterpret'ın bilerek native Rust'tan daha azını
  yaptığı yerde istek nedeniyle birlikte sona erer ve Rusterpret asla native Rust'ın vermeyeceği bir
  değerle yanıt vermez.
- **README'nin bir sözü, kod yazıldıktan sonra okundu.** Sayfalar için dosyalar, README'nin arayüz
  açıkken bir sayfanın neleri okuyabileceğini anlatan bölümü yeniden okunmadan önce yazıldı, test
  edildi ve bir kez commit edildi. O bölüm, arayüz üzerinden sayfa yazan bir programın nokta ile
  başlayan dosyaları okuyamayacağını vaat ediyordu; yeni çağrılar bu sözü bir sayfanın çalıştığı süre
  için bozdu. Bu, README güncellenirken, sürüm ölçülmeden ya da yayımlanmadan önce bulundu. Bir
  çevirmen bu cümleyi denetlerken ikinci bir durum buldu: tek bir dosya sunulurken arayüz yalnızca o
  dosyayı okur, ama çalışan bir sayfa dosyanın klasöründeki, adı nokta ile başlamayan her dosyaya
  ulaşıyordu; ev klasöründeki bir dosya için bu klasör ev klasörünün kendisidir. Bu, sürüm
  yayımlanmadan önce düzeltildi ve ölçüm yeniden başlatıldı. Kural: çalışan bir sayfanın yeni bir
  yeteneği, ilk commit'inden önce, belgelerin bir sayfanın nelere ulaşabileceğini anlatan her
  cümlesiyle karşılaştırılarak denetlenir.
- **Metnine göre çözümlenen bir yol.** Aynı ilk sürüm `..` ifadesini kendinden önceki parçayı
  silerek çözümlüyordu; bu yüzden native Rust'ın hiçbir şey bulmadığı yerde `missing/../file`
  yazılıyordu ve sondaki eğik çizgi atılıyordu. Bu, gerekçeler bu değişiklik günlüğü için yazılırken
  bulundu; o sürümün ikinci bir oturum tarafından incelenmesi de üçüncü bir durum buldu: klasörün
  dışındaki eksik bir dosyaya giden bir bağlantı, bildirilmek yerine `NotFound` ile yanıtlanıyordu.
  Kural: sistemin bir yol hakkında karar verdiği şey adım adım sistemin kendisine sorulur ve böyle
  her kural native Rust ile yapılan karşılaştırmada bir durum alır.
- **Tek soru, iki cevap.** Hazırlanmış bir sonucun bir isteğe hâlâ uyup uymadığına iki yerde karar
  veriliyordu: yeniden kullanılan bir sonuç için sayfanın metnine ve sonucun oluşturulduğu dosyalara
  göre, paylaşılan bir sonuç için yalnızca metne göre. İkinci yer sonradan yazıldı ve birincinin
  yalnızca yarısını aldı. Kural: bir önbellek bir içeriğin aynı olup olmadığına birden fazla yerde
  karar veriyorsa her yer aynı denetimi kullanır ve bir test, bir hazırlık sürerken sayfanın bağlı
  olduğu bir dosyayı değiştirir.
- **Bir test günlüğün bir satırını kaybetti.** Modül testinin ilk sürümü bir türden üç günlük
  satırını, ardından başka türden iki satırı bekliyordu. Günlüğü okuyan yardımcı eşleşmeyen her
  satırı atar. Tüm takımın ilk çalıştırılmasında ikinci türden bir satır birinci türden iki satırın
  arasına girdi ve atıldı; test başarısız oldu. Artık yalnızca ihtiyaç duyduğu iki satırı bekliyor. Kural: bir
  test, birden fazla iş parçacığının günlük satırlarını tek bir aramada bekler; atladığını atan bir
  yardımcıyla asla iki turda beklemez.

## 0.1.5 (2026-11-30)

0.1.5, bir sayfanın bir HTML formuna yanıt vermesini sağlar. Bir geliştirici düğmesi olan bir `.rs`
sayfası yazar, tarayıcı formu `POST` ile aynı adrese gönderir, sayfa kendi durum kodu ve bir
`Location` ile yanıt verir, tarayıcı da onu izleyerek bir onay sayfasına gider. Sayfayı değiştirip
yenilemek, diğer her sayfada olduğu gibi, çalışan sunucuda yeni kodu gösterir. Yalnızca `pub fn run`
içeren sayfalar eskisi gibi yanıt verir. Programlar için arayüz de bir form gönderir: `run` ve
`evaluate` işlemleri `form` alır, `describe` de bir sayfanın formunu bildirir. 0.1.5 Linux üzerinde
geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te ya da
Windows'ta çalıştırılmadı.

### Bir sayfa bir forma yanıt verir

Sayfaların yeni yazılış kuralları, bir geliştiricinin yazacağı sayfadan,
`examples/formular/vorgang.rs` dosyasından türetildi. Bu sayfa `GET` ile istendiğinde "Erledigt"
düğmesi olan bir kayıt gösterir, kaydın numarasını formdan alır,
`Location: /vorgang?erledigt=A-101` ile `303 See Other` yanıtını verir ve o adreste bir onay sayfası
gösterir. Bunun için üç şey gerekiyordu ve 0.1.5 tam olarak bunları ekler:

- **`pub fn post`.** Bir sayfa `run` fonksiyonunun yanında, kendi adresine gelen bir `POST` isteğine
  yanıt veren `pub fn post` bildirebilir. Bu fonksiyonun parametreleri, adresten okunan `run`
  parametreleriyle aynı tiplerle ve aynı kurallarla, adlarıyla formdan okunur. Hangi fonksiyonun
  çalıştığı sayfaya metodu söyler; böylece sayfa metodu, bunun için bir parametre olmadan bilir.
  Özel (private) bir `fn post`, sayfanın sıradan bir fonksiyonu olarak kalır.
- **Parametre olarak `Option<&str>`.** Sayfa aynı adreste, `erledigt` olmadan formu, onunla birlikte
  de onay sayfasını gösterir. Bu tipteki bir parametre, değer eksik olduğunda 400 ile yanıtlanmak
  yerine `None` olur.
- **Bir sayfa yanıtı.** Bir fonksiyon, `status: u16`, `location: Option<String>` ve `body: String`
  alanlarını herhangi bir sırada içeren ve adı serbest olan bir struct döndürebilir. Sunucu durum
  kodunu, varsa bir `Location` başlığını ve gövdeyi HTML olarak gönderir. Bunlar standart
  kütüphanenin tipleridir; böylece aynı dosya yine native olarak derlenir ve testler onu native Rust
  ile karşılaştırır.

Çeviri, bu tiplerin yerleşimini derleyiciden okur: struct'ın alanlarının nerede durduğunu ve `None`
değerinin bir `Option<&str>` ile bir `Option<String>` içinde nasıl yazıldığını. Yerleşim hakkında
hiçbir şey varsayılmaz. Başka alanları ya da başka tipleri olan bir struct ya da sunucunun bu şekilde
okuyamadığı bir yerleşim, sayfa hazırlanırken, mesajında kuralla birlikte reddedilir.

### Yalnızca kendi adresinden gelen bir form

Bir form bir şeyleri değiştirir, bir sonraki sürümden itibaren de verileri. Bu yüzden sunucu bir
formu yalnızca `Host` kendi adresini, yani `127.0.0.1:<port>` ya da `localhost:<port>` adresini
belirttiğinde, tarayıcı bir `Origin` gönderiyorsa o da aynı adresi belirttiğinde ve
`Sec-Fetch-Site` değeri `cross-site` ya da `same-site` olmadığında kabul eder. Aksi hâlde 403 ile
yanıt verir. Bu yüzden aynı tarayıcıda açık olan başka bir web sitesi bir sayfaya form gönderemez;
başka birinin DNS'i üzerinden bu makineye çözümlenen bir ad da gönderemez. Kural, programlar için
arayüzün 0.1.2'den beri kullandığı kuraldır ve ikisi artık aynı kodu kullanır.

### Bir formun sınırları

Sunucu, bir gövdeyi okumadan önce zaten şu sınırları denetliyordu: programlar için arayüz için
4 MiB, takılan bir bağlantı için 5 saniye, `Content-Length` değerine ulaşmadan biten bir gövde için
400, `Transfer-Encoding` için 400. Bir form bunların ötesinde de sınırlanır, çünkü onu göndermek için
kimsenin kim olduğunu kanıtlaması gerekmez:

- **64 KiB.** Daha büyük bir `Content-Length`, gövdenin tek bir baytı okunmadan önce 413 ile
  yanıtlanır.
- **Yalnızca `application/x-www-form-urlencoded`.** `multipart/form-data` dâhil diğer tipler 415 ile
  yanıtlanır. Gövdesi ve tipi olmayan bir `POST` boş bir formdur.
- **Kod çözme** bir adresin sorgusundaki gibidir: `+` bir boşluk, `%XX` bir bayttır ve sonuç UTF-8
  olmak zorundadır. İki kez verilen bir alan, geçerli UTF-8 olmayan bir alan ve eksik bir alan, 400
  ve alanın adıyla yanıtlanır.
- **Sayfanın yanıtı denetlenir.** Durum kodu, sunucunun adlandırmayı bildiği 17 durum kodundan biri
  olmak zorundadır; bir `Location`, bu sunucuda tek bir `/` ile başlayan ve yalnızca görünür ASCII
  karakterleri içeren bir yol olmak zorundadır; 300 ile 399 arasındaki bir durum kodu da bir
  yönlendirme adresi gerektirir. Başka türlü yanıt veren bir sayfa, bir çalışma zamanı hatasındaki
  gibi, nedeniyle birlikte 500 alır.

### MCP ve HTTP API'si üzerinden bir form

Bir insanın tarayıcıda yaptığını bir program arayüz üzerinden yapar. `run`, alanları adlarıyla
içeren bir nesne olan `form` değerini alır. Bu değerle sayfa `POST` ile istenir, `pub fn post`
yanıt verir ve sonuç, `run` işleminin her sonucu gibi, durum kodunu ve aralarında `Location` da
bulunan başlıkları taşır. `evaluate`, diskte olmayan bir kaynak metni için `form` alır; `describe`
ise `post` fonksiyonunun parametrelerini `form` altında bildirir. Bu, HTTP API'sinde, HTTP
üzerinden MCP'de ve standart girdi üzerinden MCP'de aynıdır ve bir test üçünü karşılaştırır.

- **Yanıt, sayfanın yanıtıdır.** Arayüz bir yönlendirmeyi izlemez. Bir program `Location`
  başlığını okur ve o adresi `get` ile ister.
- **Aynı sınırlar geçerlidir.** 64 KiB'tan büyük bir form 413 ile, `pub fn post` içermeyen bir
  sayfaya ya da bir dosyaya gönderilen bir form 405 ile, eksik bir alan 400 ile yanıtlanır. Form
  ikinci kez kökene göre denetlenmez: HTTP üzerinden arayüz isteği token'ıyla ve `Host` ile
  `Origin` için kendi denetimiyle zaten denetlemiştir; standart girdi üzerinden ise istek, sunucuyu
  başlatan programdan gelir.
- **`arguments` ve `form` birbirini dışlar,** çünkü `post` yalnızca formu okur.

### Var olan sayfalar

`pub fn run` ve sorgu parametreleri olan bir sayfa eskisi gibi yanıt verir; bu tür sayfaları native
Rust ile karşılaştıran testler de değişmeden çalışır. Üç yanıt bilerek değiştirildi:

- **Bir sayfaya gelen bir `POST`**, eskiden başka hiçbir şeye bakılmadan önce 405 ile yanıtlanırdı.
  Artık bir formdur. Başka bir host'tan gönderildiğinde 403 ile, form tipi olmadan gönderildiğinde
  415 ile, `pub fn post` içermeyen bir sayfaya gönderildiğinde ise eskisi gibi 405 ve `Allow: GET`
  ile yanıtlanır.
- **`GET` ve `POST` dışında bir metot** 405 ve `Allow: GET, POST` ile yanıtlanır.
- **Kapalıyken programlar için arayüze gelen bir `POST`** eskisi gibi 405 ile yanıtlanır ve gövdesi
  okunmaz.

### Testler

72 test, 0.1.4'tekinden iki fazla:

- `a_form_is_posted_redirected_and_confirmed_like_native_rust`, `examples/formular/` klasörünü sunar
  ve `vorgang.rs` dosyasını test programının içine derler. `GET /vorgang` isteğinin, `POST`
  isteğinin, yönlendirmenin götürdüğü onay sayfasının ve onun yenilenmesinin, bilinmeyen bir kaydın
  ve dört yanlış numaranın durum kodunu, `Location` başlığını, tipini ve gövdesini aynı fonksiyonların
  native olarak döndürdükleriyle karşılaştırır ve yenilemenin form göndermediğini log'da denetler.
  Ayrıca `%2D` ile yazılmış bir numara, numarasız bir form ve iki kez verilmiş bir numara gönderir,
  arayüzün `describe` ve `run` işlemlerini sorar, formu arayüzün `run` işlemiyle gönderip yanıtı
  HTTP üzerinden gelenle karşılaştırır, sorgu alan eski bir sayfayı ister ve sunucu çalışırken
  `vorgang.rs` dosyasını düzenler.
- `form_values_and_bodies_have_defined_limits` aynısını, yanıt struct'ının alanları başka bir sırada
  olan `tests/programs/form.rs` ile yapar: `+`, `%XX` ve UTF-8 kod çözümü, eksik bir `Option<&str>`,
  bir formdan bir tamsayı ve bir `bool`, her türden yanlış alan için 400, sunucunun göndermediği bir
  durum kodu, başka bir yere götüren bir `Location` ve yönlendirme adresi olmayan bir yönlendirme
  için 500. Şunları gönderir: başka bir kökenden, `null` kökeninden, `Sec-Fetch-Site: cross-site`
  ile, başka bir host'a ve `Host` olmadan formlar (her biri 403), diğer üç tipte formlar (415),
  tipsiz bir form (415), 65,537 baytlık (413) ve tam 65,536 baytlık (201) formlar, erken biten bir
  gövde (400), takılıp kalan bir gövde (408) ve parçalar hâlinde (chunked) gelen bir gövde (400),
  `pub fn post` içermeyen bir sayfaya, özel bir `fn post` içeren bir sayfaya, bir dosyaya ve var
  olmayan bir sayfaya birer form ve bir `PUT`.
- `mcp_over_http_agrees_with_stdio_and_with_the_api`, üç yoldan on çağrı daha gönderir ve bunları
  karşılaştırır: form içeren bir sayfanın `describe` sonucu, 303 ile yanıtlanan bir form, kodlanması
  gereken karakterler içeren bir form, boş bir form, `pub fn post` içermeyen bir sayfaya, bir dosyaya
  ve var olmayan bir sayfaya gönderilen formlar, `arguments` ile `form` bir arada, nesne olmayan bir
  `form` ve arayüzün kendi adreslerinden birine gönderilen bir form.
  `mcp_results_fit_the_schemas_the_tools_announce`, `describe`, `run` ve `evaluate` işlemlerinin
  bir formla elde edilen sonuçlarını şemalarına ve fonksiyonların native olarak döndürdüklerine göre
  denetler. MCP'nin resmî TypeScript istemcisiyle yapılan denetim, `pub fn post` içeren bir sayfa
  yazar, ona bir form gönderir ve `Location` ile 303 bekler: her aktarım yolu üzerinden 33 denetim.
- `http_edges_are_answered` artık yabancı bir `Host` taşıyan bir `POST` için 403, doğru `Host`
  taşıyan biri için 405 bekler;
  `api_is_closed_without_its_switch_its_token_and_its_own_origin`, bir sayfaya gönderilen, tipi
  bildirilmemiş büyük bir `POST` için 415 bekler ve bu gövde hâlâ okunmaz;
  `rust_outside_the_scope_is_reported` ise bir giriş noktasına ilişkin kuralın yeni metnini bekler.

### Ölçülenler

Tüm sayılar Linux test makinesinde, `measure.py` ile ve 0.1.1 ila 0.1.4'ün sayılarıyla makinenin aynı
başlatılışından sonra ölçüldü. Her ölçüm üç kez çalıştı; yalnızca `pause` aşamasında satır başına 15
başlatma, `pages` aşamasında da sürüm başına bir çalıştırma yapıldı. Benchmark, ilk başlatmalar ve
`pause` ile `pages` aşamaları, crates.io'dan kurulduğu hâliyle `rusterpret` 0.1.4'e karşı dönüşümlü
olarak çalıştı. Arayüzün dört yolu ve `endurance` ölçümü için 0.1.4'ün sayıları, aynı gün yaklaşık
dört saat önce ölçülen kendi bölümündekilerdir. Saat 17:00'de makinede başka bir oturumun bir denetimi yaklaşık
bir dakika çalıştı; `measure.py` bunun bozduğu iki çalıştırmayı tekrarladı. Sayılar, yöntemleriyle
birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır. Ölçülen sayfaların hiçbiri `pub fn post`
içermez: sayılar, formların var olan sayfalara neye mal olduğunu gösterir.

- **Sayfalar 0.1.4'teki kadar hızlı yanıt verir.** Düzenlemeden sonraki bir istek, 7 satırlık bir
  sayfa için 6.33 ila 6.55 ms'ye karşılık 6.34 ila 6.54 ms, 196 satır için 36.49 ila 36.69 ms'ye
  karşılık 36.35 ila 36.86 ms sürer; on bir test programı da eskisi kadar sürer.
- **0.1.5 benchmark'ının bir çalıştırması, yalnızca hesap yapan her şeyde daha yavaştı:** iki
  sürümün diğer bütün çalıştırmalarındaki saniyede 182.0 ila 184.3 milyon adıma karşılık saniyede
  174.2 milyon adım. Ardından yapılan ve iki programın dönüşümlü olarak istendiği doğrudan bir
  karşılaştırma, ikisi için de aynı `fib(27)` süresini verdi: 34.62 ve 34.40 ms'ye karşılık 34.51 ve
  34.52 ms. Yorumlayıcı değişmedi.
- **Arayüzün iki sayısı, dört saat önce ölçülen 0.1.4 sayılarına göre daha yüksek:** küçük sayfanın
  değişmemiş bir çağrısı arayüzün üç yolundan 0.002 ila 0.017 ms, büyük sayfanın bir değişikliği de
  bir tarayıcının istediği biçimde, HTTP API'si üzerinden ve HTTP üzerinden MCP ile 0.2 ila 0.5 ms.
  İki sürümü dönüşümlü olarak ölçen benchmark, bir değişiklik için hiçbir fark göstermez.
- **Bellek aynıdır:** sunucu dört istemciyle 45.1 ila 45.5 MiB yer kaplar; 24 sayfayla da eskisi
  kadar bellek kullanılır. Dört istemciyle bütün süreçler birlikte 574 MiB'a karşılık 598 MiB'a ulaştı, çünkü aynı okumada daha fazla analiz
  süreci en yüksek boyutuna yakındı; bu boyut iki sürümde de 140 MiB'tır.
- **Program yüzde 2 daha büyük:** 1,291,024 yerine 1,321,072 bayt; 6.1 yerine 6.4 saniyede derlenir.
  İlk başlatma standart kütüphaneyi 14.53 ila 14.75 s içinde hazırlar, eskisi gibi.

### 0.1.5'in doğrulanması

- `tests/acceptance.rs` içinde 72 test var, hepsi Linux'ta. Bunların 71'i gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- 0.1.4'e göre yeni ve genişletilmiş testler: yukarıda listelenen iki yeni ve beş genişletilmiş test.
  İki yeni test, form sayfalarını test programının içine derler ve her yanıtı aynı fonksiyonların
  native olarak döndürdükleriyle karşılaştırır.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada,
  `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve fuzz paketinin
  biçimlendirmesi ve lint'i, 72 test, resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu
  üzerinden 33 denetim), yeni bir seed ile derin rastgele çalıştırma, dört hedefin her biri için üç
  dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir
  çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü betik `src/` içinde `unsafe`,
  atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve çalıştırma
  bunu söylüyor.
- Ölçümler, yukarıda anlatıldığı gibi, `measure.py` ile yayımlanan kod üzerinde çalıştı.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı; bunların arasında `examples/formular/`
  formunun `curl` ile ve HTTP API'si üzerinden gönderilmesi de vardı. Tek bir satır tekrarlanmadı: bir
  sayfayı tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor; bu
  yüzden form `curl` ile ve bir tarayıcının gönderdiğini gönderen testlerle gönderildi, ama bir
  tarayıcıyla gönderilmedi.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, gerçek bir tarayıcı, MCP sunucusuna
  bağlanan bir asistan ürünü, `measure.py` betiğinin `written` ve `long` aşamaları, birkaç saatlik
  bir ölçüm, aynı anda dörtten fazla istemci.

### 0.1.5'in yayını

2026-11-30 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.5` etiketli `6e1049b` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.5 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.5'i crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 9.2 saniye, derleme 8.2 saniye sürdü. Kurulan komutun ilk başlatılışı standart kütüphaneyi 15.4 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,321,192 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur.
- Kurulan komutun formları: `examples/formular/` klasörünün bir kopyası üzerinde `/vorgang` adresine formla, forma `303 See Other` ve `Location: /vorgang?erledigt=A-101` ile, iki kez onay sayfasıyla, `id=B-7` değerine ve numarasız bir forma 400 ile, `http://example.com` adresinden gelen bir forma da 403 ile yanıt verdi. `vorgang.rs` içinde değiştirilen bir metin bir sonraki istekte göründü.
- Kurulan komutun arayüzü: `examples/site` klasörünün bir kopyası üzerinde `rusterpret mcp` olarak başlatıldığında, MCP'nin resmî TypeScript istemcisine on bir araç, üç prompt ve klasörün dosyalarıyla yanıt verdi; `run` aracı da `/double` için `x=21` ile `42` döndürdü. `--port` ile başlatıldığında `about` aracı adresi bildirdi ve istemci bağlıyken `curl` orada `42` aldı.
- Bir güncelleme: `rusterpret` 0.1.4'ü içeren bir dizin için çalıştırılan aynı satır, onu 7.1 saniyede 0.1.5 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.8 saniyede hazırladı. 0.1.4'ün klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.5'i kurdu. Toplam 29 saniye, derleme 6.8 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 72 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.5'te henüz desteklenmeyenler

0.1.4 için listelenen her şey hâlâ geçerli. Formlar için:

- **Hiçbir şey saklanmaz.** Bir sayfa iki istek arasında hiçbir şey tutmaz; bu yüzden bir form
  işlenir ve sonucu yanıttan sonra kaybolur. Bir isteğin ve sunucunun yeniden başlatılmasının
  ötesinde yaşayan bir saklama alanı bir sonraki adımdır.
- **Dosya yok, `multipart/form-data` yok,** çerez yok ve `Location` dışında başlık yok.
- **`Option` yalnızca `&str` etrafında.** İsteğe bağlı bir tamsayı ya da `bool` henüz desteklenmiyor.

### 0.1.5'teki hatalar ve öğrettikleri

- **Yeni bir ad eski bir sayfayla çakıştı.** `post` desteğinin ilk biçimi, bir sayfanın en üst
  düzeyinde bu adı taşıyan her fonksiyonu bir formun giriş noktası sayıyordu. 0.1.5'ten önceki,
  `fn post` adında bir yardımcı fonksiyon içeren bir sayfa (bu sözcük İngilizcede "a blog post",
  yani "bir blog yazısı" kadar sıradandır) bu durumda hazırlanırken reddedilirdi. Bu, değişiklik var
  olan sayfaların eskisi gibi yanıt vermesi kuralıyla karşılaştırılarak bir kez daha okunurken ve
  hiçbir şey bitmiş olarak commit edilmeden önce bulundu. Artık yalnızca `pub fn post` bir giriş
  noktasıdır ve özel bir `fn post` içeren bir sayfa bir testte yer alır. Kural: sunucunun aramaya
  başladığı bir ad, onu zaten kullanıyor olabilecek sayfalarla karşılaştırılarak denetlenir ve bir
  testte böyle bir sayfa yer alır.

## 0.1.4 (2026-11-30)

0.1.4, bir düzenlemeden sonraki ilk isteği hızlandırır ve bir sürecin sisteme sorduklarının daha
fazlasını yanıtlar. Analiz süreci bir sayfanın çevrilmiş kütüphane fonksiyonlarını sunucuya her
hazırlamayla birlikte değil, bir kez gönderir; en küçük sayfanın bir düzenlemesi artık 10.0 ila 10.2
ms yerine 6.3 ila 6.6 ms içinde yanıtlanır. `std::process::exit`, `std::process::id()`,
`is_terminal()` ve sistem hatalarının metinleri çalışıyor; thread başlatan bir sayfaya da bu durum
adıyla bildiriliyor. Yeni bir katalog 22,400 çağrıyı native Rust ile karşılaştırır; dördüncü bir fuzz
hedefi de parametrelerin değerlerini Rust'ın onları okuyuşuyla karşılaştırır. Bu hedef yazılırken
işaretsiz bir parametrenin `-0` değerini kabul ettiği ortaya çıktı. Programlar için arayüz
değişmedi. 0.1.4 Linux üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`,
Ubuntu 26.04). Bir Mac'te ya da Windows'ta çalıştırılmadı.

### Saklanan kütüphane fonksiyonları bir kez gönderilir

Bir analiz süreci çevirdiği kütüphane fonksiyonlarını saklar; böylece bir sayfanın bir sonraki
hazırlaması onları yeniden çevirmez. 0.1.3'e kadar hazırlanan her sayfa yine de hepsini sunucuya
taşıyordu: analiz süreci onları kopyalıyor, boru (pipe) üzerinden gönderiyor, sunucu da onları
yeniden okuyordu; en küçük sayfanın her hazırlamasında 973 fonksiyon. 0.1.3'ün ölçümü bunların her
biri için yaklaşık 0.004 ms vermişti.

Artık analiz süreci onları bir sayfa ilk kez hazırlandığında gönderir, sonrasında ise yalnızca
kendi eklediklerini. Sunucu her sayfa için aldığı fonksiyonları saklar ve yorumlayıcı bir fonksiyonu
ya orada ya da hazırlamanın fonksiyonları arasında bulur. İki taraf da sayar: sunucu analiz sürecine
verdiği her işle birlikte, o sayfa için o analiz sürecinden kaç fonksiyon tuttuğunu söyler; analiz
süreci de yalnızca kendi sayısı aynıysa o noktadan sonrasını gönderir. Aksi hâlde, eskisi gibi her
şeyi gönderir. Bu, sayfayı başka bir analiz süreci hazırladığında, analiz süreci sayfayı unuttuğunda
(16 sayfa saklar) ve kütüphane fonksiyonları sınırlarını aştığı için baştan başladığında olur. İlk
durum seyrek kalsın diye sunucu bir sayfayı, fonksiyonlarını tutan analiz süreci boştaysa her zaman
ona verir; başka birine ancak o meşgulken verir. Kendi global ayırıcısı olan bir sayfa hiçbir şey
saklamaz ve fonksiyonlarını her seferinde gönderir. Bir hazırlamanın log satırı kaç fonksiyonun
gönderildiğini söyler; örneğin ilk seferde
`ready, 973 library functions kept, 1 translated, 974 sent`, bir düzenlemeden sonra ise
`ready, 974 library functions kept, 0 translated, 0 sent`.

Ölçüm, 0.1.3 için bulunan nedeni doğruluyor: 7 satırlık sayfanın bir düzenlemesi 10.04 ila 10.17 ms
yerine 6.33 ila 6.57 ms sürer, yani 3.5 ila 3.8 ms daha az; saklanan 973 fonksiyonun bedelinin 3.9 ms
olması bekleniyordu. Artık bir fonksiyonu iki listede arayan yorumlayıcı eskisi kadar hızlıdır.

### Süreci sonlandıran bir sayfa

`std::process::exit` 501 ile yanıtlanıyordu, çünkü kütüphane süreci sonlandırmadan önce thread'in
`errno` değişkeninin nerede olduğunu C kütüphanesine sorar. Yorumlayıcı artık bu soruyu yanıtlıyor,
sürecin sonunu da kendisi üstleniyor: kütüphane standart çıktıyı boşaltır (flush), thread-local
değerlerin yıkıcıları C kütüphanesinin onları `exit` sırasında çalıştırdığı gibi çalışır ve istek
500 ve `the program ended the process with exit code 3` ile yanıtlanır. Sayfanın yazdırdıkları her
zamanki gibi log'dadır. Bir test beş durumu native programla karşılaştırır; bunlardan birinde bir
thread-local değerin yıkıcısı `exit` sonrasında yazdırır.

### Sistem hizmetleri

- **`errno` değişkeninin yeri.** Her isteğin bir tane var: heap'inde dört bayt, başlangıçta sıfır.
  `io::Error::last_os_error()` çalışıyor.
- **Bir sistem hatasının metni.** Sistemin bir hata numarasını tutan bir `io::Error` değerini
  göstermek, örneğin `io::Error::from_raw_os_error(2)` ile oluşturulanı, C kütüphanesine bu
  numaranın metnini sorar. Yorumlayıcı bunu, sunucunun standart kütüphanesi üzerinden sunucunun C
  kütüphanesine sorar; böylece sayfa, aynı makinedeki native bir program gibi
  `No such file or directory (os error 2)` okur. Metin yorumlayıcının içine yazılmış değildir.
- **`strlen`**; kütüphane böyle bir metni okumak için onu çağırır.
- **`std::process::id()`** sunucunun süreç numarasını yanıtlar. Sayfa o süreçte çalışır ve bir
  panic mesajı onu zaten thread'in numarası olarak gösterir. Native bir program kendi numarasını
  yanıtlar.
- **`is_terminal()`** standart girdi, standart çıktı ve standart hata için `false` yanıtını verir.
  Bir sayfanın yazdırdıkları bir terminale değil, sunucunun log'una gider.
- **Yabancı fonksiyonlar bağlandıkları adla da bulunur.** Kütüphane `errno` değişkeninin yerini
  `errno_location` olarak bildirir ve `__errno_location` olarak bağlar; bir hatanın metnini de
  `strerror_r` olarak bildirip `__xpg_strerror_r` olarak bağlar.

### Bir thread'in başlatılması adıyla bildirilir

Bir thread başlatan bir sayfa 501 ve `getenv` adıyla yanıtlanıyordu, çünkü kütüphane thread'i
başlatmadan önce `RUST_MIN_STACK` değişkenini okur. Artık `std::thread::spawn`,
`thread::Builder::spawn` ve `std::thread::scope`,
`the program reached the start of a thread, which is not supported yet` ile biter.

### İşaretsiz bir parametre eksi işaretini reddeder

`count: u8` parametresi için `?count=-0` sıfır olarak alınıyordu. Rust'ın kendisi bu metni reddeder:
`"-0".parse::<u8>()` bir hatadır, çünkü işaretsiz bir tip `+` dışında hiçbir işaret almaz. Yanıt
artık, `-1` için olduğu gibi, 400. Hata, yeni fuzz hedefinin oracle'ı yazılırken bulundu.

### Bir çağrı kataloğu

Aritmetiğin 0.1.0'da kazandığı şey artık çağrılarda da var. `tests/programs/calls.rs` 20 çağrı
türü içerir. Liste doğrudan bir çağrıyla başlar; fonksiyonlardan ve closure'lardan yapılan fonksiyon
işaretçilerini, `impl Fn`, `&dyn Fn`, `&mut dyn FnMut`, `Box<dyn FnOnce>` ve `Rc<dyn Fn>` arkasındaki
closure'ları, statik dispatch ile, `&dyn`, `Box<dyn>` ve `Rc<dyn>` üzerinden, sıfır boyutlu bir tip
üzerinde, ikinci supertrait'e dönüşümden sonra ve `self: Box<Self>` ile çağrılan trait metotlarını
kapsar; bir `#[track_caller]` fonksiyonuyla ve bir struct'ın ve bir dizinin içindeki bir fonksiyon
işaretçisiyle biter. Her biri on argüman listesiyle çağrılır: tek bir değer; iki değer; iki değerden
önce sıfır boyutlu bir değer; iki değerin arasında `()`; bir `u128`, bir `f32` ve bir `char`
arasında iki değer; iki değerin arasında 96 baytlık bir dizi; bir `&str`, bir referans ve bir değer;
iki değerin arasında bir slice; bir `Box`, bir değer ve sıfır boyutlu bir değer; ve bir `i8` ile
birlikte iki değerden oluşan bir tuple. Her liste 28 tiple doldurulur; aralarında `()`, her tamsayı
boyutu, kayan noktalı sayılar, `char`, dolgulu (padding) tuple'lar, struct'lar, veri taşıyan
enum'lar, diziler, `&str`, `String`, `Vec`, `Box`, `Rc<str>`, slice'lar, nişli bir `Option` ve
`Result` var. Her biri için dört değerle bu 22,400 durum eder ve her biri test sürecinin içine
derlenmiş aynı dosyayla karşılaştırılır. Olağan çalıştırma her 29. durumu alır, derin çalıştırma ise
hepsini; bu da 45 saniye sürer. 22,400 durumun hepsi uyuşur. 0.1.2 dosyayı hiç çalıştıramaz, çünkü
sayfa hazırlanırken `Rc<dyn Trait>` tipini reddeder. Yayımlanan 0.1.3'e rastgele seçilmiş 120 durum
soruldu ve hepsini native Rust gibi yanıtladı.

### Dördüncü bir fuzz hedefi

`inputs` hedefi bir parametrenin değerini bir sorgudan alır ve yorumlayıcının onu nasıl okuduğunu
Rust'ın okumasıyla karşılaştırır: 64 bite kadar sekiz tamsayı tipi ve `bool` için `str::parse`,
metin için ise değiştirilmemiş metin. Bir değeri yüzde kodlamasıyla kodlayıp geri okumanın o değeri
verdiğini de denetler. Diğer üç hedef bir sorgunun değerlerine yalnızca istek satırı üzerinden
ulaşır.

### Testler

70 test, 0.1.3'tekinden beş fazla:

- `kept_library_functions_are_sent_once_per_page_and_analysis_process` bir sayfayı hazırlar, onu
  düzenler, analiz süreci ilkini unutsun diye 16 sayfa daha hazırlar, ilkini yeniden düzenler ve
  sonuncusunu kendi global ayırıcısı olan bir sayfaya çevirip yeniden eski hâline getirir. Her
  hazırlamanın kaç kütüphane fonksiyonu gönderdiğini log'dan okur ve her yanıtı denetler.
- `a_page_returns_to_the_analysis_process_that_keeps_its_functions`, ikinci bir sayfa hazırlanırken
  ilk analiz sürecini kapıda bekletir; böylece iki analiz sürecinin her biri bir sayfa saklar. Sonra
  iki sayfayı sırayla altı kez düzenler. Hiçbir düzenleme kütüphane fonksiyonu göndermemelidir.
- `the_process_number_is_the_server_and_no_output_is_a_terminal`.
- `a_page_that_ends_the_process_prints_what_the_native_program_prints`,
  `tests/programs/exit.rs` dosyasını native olarak derler, beş değer için çalıştırır ve çıkış kodunu
  ve çıktıyı sayfanın yanıtıyla ve çıktısıyla karşılaştırır.
- `catalogue_of_calls_answers_like_native_rust` yukarıdaki kataloğu çalıştırır.
- `library_functions_are_translated_once_per_analysis_process` her hazırlamanın kaç fonksiyon
  gönderdiğini de denetler; `rust_outside_the_scope_is_reported`, `spawn` ile ve `scope` ile
  başlatılan bir thread için yeni mesajı bekler; `parameters_are_taken_from_the_address_by_name`
  ise `u8` olarak `-0` için 400 bekler ve `+2` değerini kabul eder.
- İncelemenin dosyalarında `pages/d03-io-errors.rs` artık 19 girdinin hepsinde native programla
  uyuşuyor; `pages/d02-environment.rs` 5 yerine 4 girdide, `pages/e02-output-more.rs` ise 3 yerine
  2 girdide farklı. 170 dosyanın 141'i her girdi için uyuşuyor.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, `measure.py` ile ve 0.1.1 ila 0.1.3'ün
sayılarıyla makinenin aynı başlatılışından sonra ölçüldü. Her ölçüm üç kez çalıştı; yalnızca
`pause` aşamasında satır başına 15 başlatma, `pages` aşamasında da sürüm başına bir çalıştırma
yapıldı. Benchmark, ilk başlatmalar ve `pause` ile `pages` aşamaları, crates.io'dan kurulduğu
hâliyle `rusterpret` 0.1.3'e karşı dönüşümlü olarak çalıştı. Arayüzün dört yolu ve `endurance`
ölçümü için 0.1.3'ün sayıları, bir önceki akşam ölçülen kendi bölümündekilerdir. Çalıştırmalar
sırasında diğer süreçler 0.02 ila 0.03 işlemci kullandı. Sayılar, yöntemleriyle birlikte
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Düzenlemeden sonraki bir istek 3.4 ila 5.2 ms daha kısa sürer:** 7 satırlık bir sayfa için 10.04
  ila 10.17 ms'ye karşılık 6.33 ila 6.57 ms, 59 satır için 11.60 ila 12.00 ms'ye karşılık 7.99 ila
  8.22 ms, 196 satırlık bir program için 40.89 ila 41.28 ms'ye karşılık 36.13 ila 36.40 ms, modüllü
  sayfa için de 28.88 ila 29.30 ms'ye karşılık 25.09 ila 25.21 ms. HTTP API'si ve MCP üzerinden de
  durum aynıdır.
- **`endurance` ölçümündeki hazırlamalar yüzde 9 ila 14 daha kısa sürer:** sakin bir makinede bir
  istemciyle 40.8 ila 41.5 ms'ye karşılık 36.2 ms, meşgul bir makinede 114 ila 116 ms'ye karşılık
  102 ila 104 ms.
- **Yorumlayıcı 0.1.3'teki kadar hızlıdır.** `fib(27)`, 34.14 ila 34.73 ms'ye karşılık 34.21 ila
  34.97 ms sürer; değişmemiş bir istek, yeni bir sürecin ilk isteği ve on bir test programı da eskisi
  kadar sürer.
- **Sunucu daha az bellek kullanır:** dört istemciyle 51 ila 57 MiB'a karşılık 45 ila 46 MiB, bütün
  süreçler birlikte 616 ila 674 MiB'a karşılık 517 ila 574 MiB. 24 sayfayla eskisi kadar, her biri
  için yaklaşık 3 MiB yer kaplar, çünkü her sayfa ilk seferde saklanan fonksiyonların kendi kopyasını
  hâlâ alır.
- **Program yüzde 3 daha büyük:** 1,254,856 yerine 1,291,024 bayt; 5.8 yerine 6.1 saniyede derlenir.
  İlk başlatma standart kütüphaneyi 14.16 ila 14.66 s içinde hazırlar, eskisi gibi.
- **Belirgin biçimde yavaşlayan hiçbir şey yok.** Yeni bir sürecin ilk isteği benchmark'ta daha yüksek
  çıktı: 34.41 ila 35.24 ms'ye karşılık 34.81 ila 36.15 ms. Bu istek doğrudan yeniden ölçüldü: her
  program dönüşümlü olarak 100'er kez başlatıldı, bu üç kez tekrarlandı ve medyanlar 0.11 ms içinde
  aynıydı. Süreç başlangıcından portun açılmasına kadar geçen sürenin 95. yüzdelik dilimi daha
  yüksek: 7.2 ila 7.5 ms'ye karşılık 7.8 ila 10.0 ms; medyanlar ise örtüşür: 6.60 ila 6.71 ms'ye
  karşılık 6.58 ila 6.93 ms. Sunucunun başlatılması 0.1.4'te değişmedi ve bu konu daha fazla
  incelenmedi. Büyük sayfanın değişmemiş bir çağrısı dört yoldan üçünde 0.002 ila 0.005 ms daha
  yüksek; karşılaştırılan 0.1.3 sayıları bir önceki akşam ölçülmüştü.

### 0.1.4'ün doğrulanması

- `tests/acceptance.rs` içinde 70 test var, hepsi Linux'ta. Bunların 69'u gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar.
- 0.1.3'e göre yeni testler: yukarıda listelenen beş test. Bunlardan biri, testin `rustc` ile
  derlediği native bir programla, biri de test programının içine derlenmiş bir dosyanın 22,400
  durumuyla karşılaştırır.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada,
  `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve fuzz paketinin
  biçimlendirmesi ve lint'i, 70 test, resmî TypeScript istemcisiyle iki aktarım yolu üzerinden yapılan
  denetim, yeni bir seed ile derin rastgele çalıştırma (aritmetik ve çağrı kataloglarının her durumu,
  derleyicinin 70 dosyasının her biri, incelemenin 170 dosyasının her biri 19 girdisiyle, diğer
  karşılaştırmalar ile rastgele istekler için de 20,000'er tur, bu bütçede hiçbir şey bulunmadı), dört
  hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`.
  Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü betik `src/`
  içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama
  yok ve çalıştırma bunu söylüyor.
- Ölçümler `measure.py` ile yayımlanan kod üzerinde çalıştı: benchmark dönüşümlü olarak üç kez kurulu
  0.1.3'e, üç kez 0.1.4'e karşı, satır başına 15 başlatmayla bir beklemeden sonraki ilk istek, sürüm
  başına üç kez ilk başlatma, `interface` aşamasının üç çalıştırması, `endurance` ölçümünün üç
  çalıştırması ve sürüm başına `pages` aşamasının bir çalıştırması. Belgelerin 0.1.4 için verdiği her
  sayı bu çalıştırmalardan gelir; bunun dışında kalan tek şey, nasıl ölçüldüğünü kendisi söyleyen,
  ilk isteğin doğrudan karşılaştırmasıdır.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, MCP sunucusuna bağlanan bir asistan
  ürünü, `measure.py` betiğinin `written` ve `long` aşamaları, birkaç saatlik bir ölçüm, aynı anda
  dörtten fazla istemci.

### 0.1.4'ün yayını

2026-11-30 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.4` etiketli `e604164` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.4 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.4'ü crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 7.4 saniye, derleme 6.6 saniye sürdü. Kurulan komutun ilk başlatılışı standart kütüphaneyi 14.7 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,291,176 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur.
- Kurulan komutun arayüzü: `examples/site` klasörünün bir kopyası üzerinde `rusterpret mcp` olarak başlatıldığında, MCP'nin resmî TypeScript istemcisine on bir araç, üç prompt ve klasörün dosyalarıyla yanıt verdi; `run` aracı da `/double` için `x=21` ile `42` döndürdü. `--port` ile başlatıldığında `about` aracı adresi bildirdi ve istemci bağlıyken `curl` orada `42` aldı.
- Bir güncelleme: `rusterpret` 0.1.3'ü içeren bir dizin için çalıştırılan aynı satır, onu 6.7 saniyede 0.1.4 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.4 saniyede hazırladı. 0.1.3'ün klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.4'ü kurdu. Toplam 29 saniye, derleme 6.7 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 70 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.4'te henüz desteklenmeyenler

0.1.3 için listelenen her şey hâlâ geçerli; `std::process::exit`, `std::process::id()`,
`is_terminal()`, bir sistem hatasının metni ve `io::Error::last_os_error()` dışında.

### 0.1.4'teki hatalar ve öğrettikleri

- **Her yabancı fonksiyonun geçtiği bir değişiklik, yapıldığı durumla denetlendi.** Yabancı
  fonksiyonları bağlandıkları adla bulmak `__errno_location` fonksiyonunu çalışır hâle getirdi ve
  onun testi geçti. Aynı değişiklik her panic'in 501 ile bitmesine de yol açtı, çünkü bir panic'i
  bildiren fonksiyon başka bir adla bağlanır. Panic içeren bir sonraki test, hiçbir şey bitmiş
  olarak commit edilmeden önce bunu gösterdi. Artık önce fonksiyonun bağlandığı ad, ardından öğenin
  adı deneniyor. Kural: bir türdeki bütün çağrıların geçtiği bir yolda yapılan değişikliğin
  ardından, sonraki adımdan önce yeni durumun testi değil, bütün test takımı çalıştırılır.
- **Başka okumalarla karşılaştırılan bir aralık ve tek bir yol için söylenip hepsine genellenen bir
  cümle.** Ölçülen sayıların ilk taslağı, 0.1.4'ün 20,004 hazırlamadan sonraki bütün süreçlerini
  0.1.3'ün 4,004 hazırlamadan itibaren her okumadaki bütün süreçleriyle karşılaştırdı ve
  tarayıcının yolundaki farkı her yolun farkı olarak verdi. Çevirmenler sayıları tablolarla
  karşılaştırırken ikisini de buldu. Kural: başka bir aralığa karşı verilen bir aralık aynı
  okumalardan gelir; bir tablonun birkaç satırı hakkındaki bir cümle her satırla denetlenir.

## 0.1.3 (2026-11-30)

0.1.3 yorumlayıcıyı düzeltir. Hatalarından birkaçı hiçbir mesaj vermeden yanlış sonuç döndürüyordu.
En kötü ikisi: fonksiyon işaretçisi olarak kullanılan bir closure argümanlarını bir konum kaymış
olarak alıyordu, ikinci supertrait'ine dönüştürülen bir trait nesnesi de yanlış metodu çağırıyordu.
İkisi de 0.0.3'ten beri her sürümde var; bu, 0.0.3, 0.1.0, 0.1.1 ve 0.1.2 çalıştırılarak denetlendi.
İlki tesadüfen, açık işler listesindeki daha küçük bir kusur düzeltilirken bulundu ve yorumlayıcının
fonksiyonları nasıl çağırdığının ve bir isteğin nasıl bittiğinin incelenmesine yol açtı. Bu inceleme
başka şeyler de buldu: yanlış satırı gösteren panic mesajları, `collect::<Result<Vec<_>, _>>()` ve
`text.contains("fox")` gibi 501 ile yanıtlanan sıradan kütüphane çağrıları, sayfanın hiç çağrılmayan
bir global ayırıcısı ve yığında hizalanmamış değerler. Programlar için arayüz değişmedi. 0.1.3 Linux
üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te ya da
Windows'ta çalıştırılmadı.

### Fonksiyon işaretçisi olarak kullanılan bir closure yanlış sonuç döndürüyordu

```rust
pub fn run(x: i32) -> i32 {
    let first: fn(i32, i32) -> i32 = |a, b| a * 10 + b;
    let second: fn(i32) -> i32 = |a| a + 1;
    first(x, 3) * 1000 + second(x)
}
```

Native Rust `x=5` için `53006`, `x=7` için `73008` yanıtını verir. Rusterpret 0.1.2 ikisi için de
200 durum koduyla `30004` yanıtını veriyordu.

- **Nedeni.** Yorumlayıcı bir çağrının argümanlarını çağrılan fonksiyona konumlarına göre veriyordu.
  Hiçbir şey yakalamayan bir closure sıfır boyutlu bir değerdir ve derleyicinin onun için ürettiği
  fonksiyon bu değeri ilk parametresi olarak alır. Fonksiyon işaretçisi üzerinden yapılan bir çağrı
  ise onu geçirmez. Böylece ilk argüman boş değerin yerine düşüyor, diğer her argüman bir konum erken
  geliyor ve son parametre hiç yazılmıyordu. Fonksiyon orada, daha önceki bir çağrının yığında
  bıraktığını ya da taze bir yığında sıfırı okuyordu.
- **Düzeltme.** Sıfır boyutlu bir değer bir çağrıda yer kaplamaz: ne çağıranın tarafında ne de
  çağrılan fonksiyonun tarafında, tıpkı Rust'ın kendi çağrı kuralında (calling convention) olduğu
  gibi. Bu her çağrı için geçerlidir: doğrudan çağrı, bir işaretçi üzerinden çağrı, bir trait nesnesi
  üzerinden çağrı ve derleyicinin bir closure'ın argümanlarını tuple olarak geçirdiği çağrı.
- **Kimler etkilendi.** Bir closure'ı fonksiyon işaretçisine dönüştüren her program: closure olarak
  yazılmış `fn` değerlerinden oluşan bir tablo, kendisine bir closure verilen `fn(...)` tipinde bir
  callback parametresi ve `thread_local!`, çünkü standart kütüphane her thread-local değerin erişim
  fonksiyonunu tam da böyle bir işaretçi olarak tutar. Hata da böyle bulundu: iki thread-local değeri
  olan bir sayfa `invalid memory access at address 0x1` ile bitiyordu ve o `1`, ilkinin değeriydi;
  ikincisi onu bir işaretçi olarak okumuştu.
- **Neden hiçbir test görmemişti.** Fonksiyon işaretçilerinin testleri fonksiyon öğelerini, yani
  `fn name` biçimini kullanıyordu, hiçbir zaman bir closure'ı değil. README, dil tablosu için her
  satırın native Rust ile karşılaştıran bir testle kapsandığını söylüyordu. Bu her satır için
  doğruydu, bir satırın sahip olduğu her biçim için değil.

### İkinci supertrait'ine dönüştürülen bir trait nesnesi yanlış metodu çağırıyordu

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

Native Rust `x` yanıtını verir. Rusterpret 0.1.2 ise 5, 7 ve 21 için 200 durum koduyla `4` yanıtını
veriyordu.

- **Nedeni.** Bir trait nesnesi, metotlarının tablosuna bir işaretçi taşır. `Figure` tablosu ilk
  supertrait'inin tablosu gibi başlar, bu yüzden `Named` tipine dönüşüm işaretçiyi koruyabilir. Diğer
  her supertrait için `Figure` tablosu, o supertrait'in kendi tablosuna bir işaretçi tutar ve
  dönüşümün onu yüklemesi gerekir. Yorumlayıcı her durumda eski işaretçiyi koruyordu; bu yüzden
  `size`, `Figure` tablosunda `name` metodunun durduğu yerde aranıyordu.
- **Düzeltme.** Dönüşüm, supertrait'in işaretçisinin tablonun hangi yerinde durduğunu derleyiciye
  sorar ve onu oradan yükler; derleyicinin kendi kod üretimi de böyle yapar. Hata, başarısız olan bir
  sayfayla değil, ilk hatadan sonra o kodun okunmasıyla bulundu.
- **Kimler etkilendi.** Bir trait nesnesini `&dyn`, `Box<dyn>` ya da başka bir işaretçiyle, ilki
  dışındaki bir supertrait'e dönüştüren her program. Bu dönüşüm 1.86'dan beri stable Rust'ın
  parçasıdır.

### `Box<dyn FnOnce>` çağrılabiliyor

`FnOnce` türünden kutulanmış bir closure, bir şey yakalasa da yakalamasa da, 500 durum kodu ve
`invalid memory access` ile bitiyordu. Onu çağırmak, boyutu bilinmeyen bir değeri kutunun dışına taşır
ve yorumlayıcı bu değeri bir boyutu varmış gibi geçiriyordu. Böyle bir değer artık derlenmiş Rust'ta
ne ise o olarak geçirilir: değere bir işaretçi ve onunla birlikte metot tablosu.

### `Rc<dyn Trait>`, `Arc<dyn Trait>` ve `Rc<[T]>`

Bir değeri tutan bir `Rc` ya da `Arc`'ı, bir trait nesnesi ya da bir slice tutan hâle çevirmek 501
ile yanıtlanıyordu. Sabitlenmiş toolchain'de bunların içindeki işaretçi bir pattern type'tır, yani
asla null olmayan bir işaretçidir ve dönüşüm onun içine bakmıyordu. Artık bakıyor. `Box<dyn Trait>`
ve referanslar etkilenmemişti.

### Panic mesajları yanlış satırı gösteriyordu

```rust
            value
                .or(None)
                .unwrap()
```

Metot olarak yazılmış bir çağrıda yorumlayıcı, çağrının konumu olarak bütün ifadenin başladığı yeri
alıyordu; derleyici ise metot adının konumunu alır. Tek satırda bu, sütunu kaydırır. Birkaç satıra
yayılan bir zincirde ise başka bir satırı gösterir: bu üç satır bir dosyanın 27 ila 29 numaralı
satırları ve `value` da `None` ise native Rust `29:18` bildirir, Rusterpret 0.1.2 ise `27:13`
bildiriyordu. Bir metot çağrısının ardından gelen her `unwrap`, `expect`, `borrow_mut` ve
`Location::caller()` etkileniyordu. Yorumlayıcı artık derleyicinin kod üretiminin aldığı konumu
alıyor.

Çağıranın konumuyla ilgili iki hata daha:

- **Bir trait nesnesi üzerinden çağrılan bir `#[track_caller]` metodu** 500 durum kodu ve
  `invalid memory access` ile bitiyordu. Bir `&dyn Index<usize, Output = u32>` değerini sınırlarının
  dışında indekslemek yeterliydi, çünkü `Index::index` bu özniteliği taşır. Çağıran, metot tablosu
  üzerinden yapılan bir çağrıda konumunu geçirmiyordu.
- **`run` fonksiyonunun kendisindeki `#[track_caller]`** `internal interpreter error` ile
  yanıtlanıyordu. Programda hiçbir şey `run` fonksiyonunu çağırmaz; bu yüzden o artık, bir işaretçi
  üzerinden çağrılan bir fonksiyon gibi, kendi tanımının konumunu alır.

### Fonksiyon olarak kütüphanenin yapıcıları

`Some`, `Ok`, `Err`, `Wrapping`, `Reverse` ve kütüphane tiplerinin diğer yapıcıları, `.map(Some)`
örneğindeki gibi bir fonksiyon değeri olarak kullanıldığında 501 ve "for which the compiler has no
MIR" metniyle yanıtlanıyordu. Kütüphane bunu sıradan kodda kendisi de yapar; bu yüzden şunlar da 501
ile yanıtlanıyordu: `collect::<Result<Vec<_>, _>>()`, `collect::<Option<Vec<_>>>()`,
`.cycle().skip(n)` ve `.chain(..).nth(n)`; son ikisi yalnızca yeterince uzağa atladıklarında.
Derleyici bir yapıcının gövdesini, derleme zamanındaki değerlendirme için kullandığı biçimde saklar
ve yorumlayıcı onu artık oradan alıyor. Sayfanın kendi tiplerinin yapıcıları zaten çalışıyordu.

### Metinde arama vektör talimatlarına ulaşıyordu

`text.contains("fox")`, desen 2 ila 32 bayt ve metin desenden en az 15 bayt daha uzun olduğunda 501
ve `simd_splat` adıyla, `is_ascii()` ise 64 bayttan itibaren 501 ve `simd_or` ile yanıtlanıyordu.
x86_64 üzerinde kütüphane böyle metinleri vektör talimatlarıyla arar; Rusterpret'ın onu hazırladığı
biçimde de öyle. Yorumlayıcı artık kütüphanenin kullandığı vektör işlemlerini, şeritleri (lane) birer
birer işleyerek yürütüyor: aritmetik işlemler ve bit düzeyindeki işlemler, karşılaştırmalar,
`simd_splat`, `simd_bitmask`, `simd_shuffle`, `simd_select`, `simd_cast`, and, or ve xor ile
indirgemeler, doyumlu toplama ve çıkarma, tek bir şeridi okuma ve yazma. Bunlarla `find`, `rfind`,
`matches`, `split` ve bir metin deseniyle `replace` uzun metinlerde çalışır; test programının
çağırdığı, `std::arch::x86_64` içinden SSE2 için 22 fonksiyon da öyle. Bunların ötesindeki vektör
işlemleri, örneğin kayan noktalı sayılar üzerindekiler, hâlâ 501 ile yanıtlanır.

### Sayfanın global ayırıcısı hiç çağrılmıyordu

`#[global_allocator]` içeren bir sayfa yorumlayıcının ayırıcısıyla çalışıyordu ve sayan bir ayırıcı
hiçbir şey saymıyordu: native Rust tek bir `Box::new` için `1` yanıtını verir, Rusterpret 0.1.2 ise
`0` yanıtını veriyordu. Yorumlayıcı artık her bellek ayırmada sayfanın ayırıcısını çağırıyor ve o
ayırıcı işi `std::alloc::System` ayırıcısına devredebilir. Böyle bir sayfa, saklanan kütüphane
fonksiyonları olmadan hazırlanır, çünkü bunlar yorumlayıcının ayırıcısı için çevrilmişti; bu yüzden
hazırlanması daha uzun sürer.

### Yığında 16 bayttan fazlasına hizalanan değerler

`#[repr(align(128))]` taşıyan bir tipin yerel bir değeri, 128'in katı olmayan bir adreste duruyordu:
native Rust kalan için `0` yanıtını verir, Rusterpret 0.1.2 ise `32` ya da `96` yanıtını veriyordu.
Heap'te ve bir `static` içinde adres doğruydu. Böyle bir değeri olan bir fonksiyon artık yığındaki
bölümünü uygun bir adreste alır; bu, 4096 bayta kadar geçerlidir. Bunun üzerinde sayfa 501 ile
yanıtlanır.

### Yıkıcısı olan thread-local değerler

Tipinin bir yıkıcısı olan bir `thread_local!`, örneğin bir `RefCell<Vec<T>>` ya da bir
`RefCell<String>`, fonksiyon işaretçisiyle ilgili hata sayfayı daha önce bitirmediğinde 501 ve
`pthread_key_create` adıyla yanıtlanıyordu. Standart kütüphane böyle bir değerin yıkıcısını
`__cxa_thread_atexit_impl` üzerinden C kütüphanesine, bu fonksiyonun bulunmadığı yerde ise thread
kütüphanesinin bir anahtarıyla kaydeder; 501'in adını verdiği de buydu. Yorumlayıcı artık ilk
çağrıyı kendisi üstleniyor: kaydedilen yıkıcıları saklar ve istek bittiğinde, son kaydedilen ilk
olmak üzere çalıştırır; bu, C kütüphanesinin ana thread'in sonunda izlediği sıradır. Yıkıcısı
olmayan thread-local değerler daha önce de çalışıyordu.

### Bir istek bir süreç gibi başlar ve biter

Her istek, onun için başlatılan bir program gibi, kendine ait bir bellekte çalışır. Standart
kütüphanenin runtime'ının `main` çevresinde yaptıkları `run` çevresinde eksikti:

- **`run` öncesinde** kütüphane hangi thread'in ana thread olduğunu not eder; bu, `std::rt::init`
  fonksiyonunun ilk deyimidir. Yorumlayıcı artık o deyimin iki fonksiyonunu, `thread::current_id` ve
  `thread::main_thread::set` fonksiyonlarını çağırıyor. Bir panic mesajı, native bir programdaki gibi
  `thread 'main'` ile başlar; daha önce `thread '<unnamed>'` diyordu.
- **`run` sonrasında** kütüphane `std::rt::cleanup` fonksiyonunu çalıştırır; o da standart çıktının
  tamponunda kalanı yazar. Yorumlayıcı onu artık `run` döndüğünde ve bir panic `run` fonksiyonundan
  çıktığında çağırıyor; native bir programın onu çağırdığı iki durum bunlardır. Ardından thread-local
  değerlerin yıkıcılarını çalıştırır. **Bir sayfanın sonunda satır sonu olmadan yazdırdığı şey artık
  kaybolmuyor**; bunu 0.1.2'nin incelemesi bulmuştu.
- **`run` fonksiyonundan çıkan bir panic'in değeri drop edilir,** yıkıcısıyla birlikte, temizlikten
  önce; runtime da `main` fonksiyonundan çıkan bir panic'e böyle yapar. Daha önce hiç drop
  edilmiyordu.
- **Bir abort'tan sonra değil,** native bir programdaki gibi; yorumlayıcı bir sayfayı bir sınırda ya
  da çalıştıramadığı bir şeyde kendisi durdurduğunda da değil. O sırada tamponda duran şey yazılmaz.
- **`std::thread::current()` çalışıyor** ve native bir programdaki gibi thread'i `ThreadId` 1 ile
  `main` olarak adlandırıyor. Daha önce 501 ile yanıtlanıyordu. Kütüphane bir thread'in tutamacını
  sistemin ayırıcısıyla ayırır ve temizliğini thread kütüphanesinin bir anahtarıyla kaydeder; ikisi
  de C kütüphanesine yapılan çağrılardır. Yorumlayıcı artık `malloc`, `calloc`, `realloc`, `free` ve
  `posix_memalign` çağrılarını kendisi üstleniyor: kendi heap'inde, bir bloğun boyutunu bloğun önünde
  saklayarak; `pthread_key_create`, `pthread_setspecific` ve `pthread_getspecific` çağrılarını da.
  Böylece `std::alloc::System` bir sayfada da kullanılabilir. Bir anahtarın yıkıcısı hiç
  çalıştırılmaz: native bir program da onu ana thread'inin sonunda çalıştırmaz; test programı bunu
  gösterir.
- **Bedeli.** Her istek sayfanın çevresinde kütüphanenin 439 adımını yürütür: 75'i sayfadan önce,
  364'ü sayfadan sonra. Benchmark'ın en küçük sayfası olan `doubled.rs` dosyasının eskiden 8 adımı
  vardı, şimdi 447 adımı var. Bunun zaman olarak neye mal olduğu "Ölçülenler" başlığının altındadır.
  Bir sayfanın çevresinde çalışan fonksiyonlar kütüphaneye özeldir (private) ve yollarıyla bulunur.
  Bir analiz süreci onları bir kez arar ve çevrilmiş kütüphane fonksiyonlarıyla birlikte saklar.

### Daha küçük düzeltmeler

- **Yakalanan bir panic artık bellek tutmuyor.** Sayfadan çıkan bir panic'e verilecek yanıt için
  yorumlayıcı her panic'in mesajını kendine ait bir metne yazar ve mesajın yaklaşık iki katı
  uzunlukta yer tutan bu metni hiç serbest bırakmıyordu. 10,000 baytlık bir mesajla yakalanan 20
  panic'ten sonra 402,040 bayt hâlâ ayrılmış duruyordu ve bunlardan 5,000 tane yakalayan bir sayfa
  heap sınırında bitiyordu; native Rust'ta ise aynı sayfa sonucunu döndürür. Metin artık yorumlayıcı
  onu okur okumaz serbest bırakılıyor.
- **`std::env::args()` ve `std::env::vars()` 501 ile yanıtlanır.** Daha önce, sayfa argümansız ve
  ortamsız bir süreçmiş gibi hiçbir şey döndürmüyorlardı; oysa native bir programın en azından kendi
  adı vardır. Tek bir değişkeni `std::env::var` ile sormak daha önce de 501 ile yanıtlanıyordu; artık
  üçü de aynı şekilde davranıyor.
- **`Backtrace::capture()`, durumu `Disabled` olan bir backtrace döndürür,** ne `RUST_LIB_BACKTRACE`
  ne de `RUST_BACKTRACE` ayarlanmışken native bir programın yaptığı gibi. Daha önce 501 ile
  yanıtlanıyordu, çünkü kütüphane bu değişkenlerin ilkini sorar, yorumlayıcı ise yalnızca ikincisi
  için yanıt veriyordu. Artık ikisi için de ayarlanmadıklarını söylüyor.
- **Atomic tiplerin `fetch_max`, `fetch_min` ve `fetch_nand` metotları,** `std::hint::spin_loop()` ve
  `std::thread::yield_now()` çalışıyor. Daha önce 501 ile yanıtlanıyorlardı.

### Bu tür hatalara karşı iki denetim

İlk hata gizli kaldı, çünkü hiçbir şey bir çağrının iki tarafını karşılaştırmıyordu ve hiç yazılmayan
parametre çoğu zaman sıfır okuyordu. Artık buna karşı iki şey duruyor:

- **Argüman sayısı denetlenir.** Bir sayfa hazırlanırken içindeki her doğrudan çağrı, çağırdığı
  fonksiyonla karşılaştırılır; bir işaretçi üzerinden yapılan bir çağrı ise gerçekleştiği anda
  karşılaştırılır. Bir fark, çalışmaya devam etmek yerine hazırlamayı ya da isteği
  `internal interpreter error` ile bitirir. Argümanları geçirmenin eski yolu deneme için geri
  konduğunda, yukarıdaki sayfa `30004` yerine
  `a call through a pointer with the wrong number of arguments` yanıtını verdi. Değişken sayıda
  argüman alan yabancı fonksiyonlar istisnadır; kütüphane bunlardan birini çağırır.
- **Testler işaretlenmiş bellekle çalışır.** `RUSTERPRET_MARK` ortam değişkeni ayarlandığında,
  yığının ve heap'in programın yazmadığı her baytı sıfır yerine `0xA5` tutar; böylece yazılmadan
  okunan bir değer tesadüfen makul görünmez. Testler onu başlattıkları her sunucu için ayarlar. O
  olmadan bellek eskisi gibi sıfırdır ve bir test ikisini de denetler.

### Testler

65 test, 0.1.2'dekinden dokuz fazla:

- `closures_as_function_pointers_and_thread_locals_answer_like_native_rust`,
  `tests/programs/pointers.rs` dosyasını `x` için 128 sabit ve 100 seed'li rastgele değerle
  çalıştırır ve her yanıtı native olarak derlenmiş aynı dosyayla karşılaştırır: fonksiyon işaretçisi
  olarak closure'lar, argümansız, farklı boyutlarda bir, iki ve üç argümanla, bir tuple ile, her
  konumda sıfır boyutlu argümanlarla; bir struct'ın, bir dizinin, bir static'in içindeki ve bir
  fonksiyonun sonucu olan fonksiyon işaretçileri; closure beklenen yere verilen bir fonksiyon
  işaretçisi ve bir fonksiyon öğesi; `Box<dyn Fn>`, yakalanan değerlerle ve onlarsız
  `Box<dyn FnOnce>`, bir `Box<dyn FnMut>` üzerinden çağrılan kutulanmış closure'lardan oluşan bir
  liste, `&dyn Fn`, `Rc<dyn Fn>`, `Arc<dyn Fn>`, `Rc<dyn Trait>`, `Rc<[T]>`; referans olarak ve box
  olarak ilk ve ikinci supertrait'ine dönüştürülen bir trait nesnesi; yığında, heap'te ve argüman
  olarak 64 ve 4096 bayta hizalanan değerler; ve ikisi yıkıcılı dört thread-local değer.
- `caller_locations_and_constructors_as_functions_answer_like_native_rust`, aynısını
  `tests/programs/callers.rs` ile yapar: tek satırdaki ve birkaç satıra yayılan bir zincirdeki metot
  çağrılarının ardında, bir fonksiyon işaretçisinin ardında ve `#[track_caller]` taşıyan ve taşımayan
  trait nesnelerinin ardında `Location::caller()` değerinin satırı ve sütunu; `&dyn Index` üzerinden
  sınır dışı bir indeks; `run` üzerinde `#[track_caller]`; fonksiyon olarak `Some`, `Ok`, `Wrapping`,
  `Reverse` ve `ControlFlow::Break` yapıcıları; `Result` ve `Option` içine `collect`;
  `cycle().skip(n)`, `chain(..).nth(n)`; ayrıca `fetch_max`, `fetch_min` ve `fetch_nand`.
- `searches_in_text_and_vectors_of_the_processor_answer_like_native_rust`, aynısını
  `tests/programs/text.rs` ile yapar: 113 baytlık bir metinde ve o metnin üç katında `contains`,
  `find`, `rfind`, `matches` ve `split` ile on desen; 64 baytın iki yanındaki altı metin ve slice
  üzerinde `is_ascii`; 16 baytlık vektörler üzerinde `std::arch::x86_64` içinden 22 fonksiyon.
- `a_page_prints_what_the_native_program_prints_until_its_end`, `tests/programs/printing.rs`
  dosyasını `run` fonksiyonunu çağıran bir `main` ile native bir programa derler, onu 21 durumun her
  biri için standart çıktısı ve standart hatası tek bir dosyaya gidecek şekilde başlatır ve çıkış
  kodunu ve o dosyayı sayfanın durum koduyla, yanıtıyla ve çıktısıyla karşılaştırır. Durumların
  arasında: satır sonu olmadan, bir satırdan sonra, tampondan uzun, standart hatayla karışık, hiç
  geri verilmeyen bir kilitle, bir `BufWriter` üzerinden, sayfanın boşalttığı (flush), yakalanan bir
  panic'in çevresinde, bir yıkıcıdan, sayfadan çıkan mesajlı ve mesajsız bir panic'ten önce,
  thread-local değerlerin yıkıcılarından her iki kayıt sırasında ve bir panic'ten sonra gelen çıktı;
  üç satıra yayılan bir zincirin sonunda bir `unwrap`; kütüphanenin generic bir fonksiyonunun içinde
  bir panic; değerinin yıkıcısı olan bir panic. Karşılaştırma, doğası gereği farklı olan iki şeyi
  dışarıda bırakır: bir panic mesajında thread adının ardından parantez içinde gelen numara ve
  yorumlayıcının yazdırmadığı `note: run with RUST_BACKTRACE=1` satırı.
- `a_page_is_the_main_thread_of_a_process_with_the_allocator_of_the_system`,
  `tests/programs/process.rs` dosyasını aynı şekilde, 7 durumda native programla karşılaştırır:
  geçerli thread'in adı ve `ThreadId` değeri; thread kütüphanesinin, yıkıcısı çalışmaması gereken iki
  anahtarı; `std::alloc::System` üzerinden altı boyut ve hizalamada ayrılan, sıfırlanan, büyütülen,
  küçültülen ve geri verilen bloklar; thread'in tutamacı oluşturulduktan sonra bir panic.
- `a_global_allocator_of_the_page_is_called_like_in_the_native_program`,
  `tests/programs/allocator.rs` dosyasını 8 durumda native programla karşılaştırır: bir `Box`, büyüyen
  bir `Vec`, sıfırlanmış bir tampon, metinler, bir metin listesi ve bir `Rc` oluşturulup drop
  edilirken sayfanın ayırıcısından kaç kez ve kaç bayt için bellek ayırmasının, sıfırlanmış bellek
  ayırmasının, yeniden boyutlandırmasının ve serbest bırakmasının istendiği; ayrıca yakalanan 20
  panic'ten sonra kaç bloğun kaldığı.
- Desteklenmeyenlerin testi olan `rust_outside_the_scope_is_reported`,
  artık `std::env::args()` ve `std::env::vars()` için de 501, `Backtrace::capture()` için de
  `Disabled` durumunu bekliyor.
- `memory_nobody_wrote_is_marked_in_the_tests_and_zero_otherwise`, `RUSTERPRET_MARK` varken ve
  yokken, yeni ayrılmış belleği okur.
- `a_value_aligned_beyond_a_page_on_the_stack_is_reported`, 8192 bayta hizalanan yerel bir değer için
  501 bekler.
- `pages_of_the_review_answer_like_native_rust_where_they_did`, aşağıda anlatılan incelemenin
  `tests/review/` içindeki 170 dosyasını çalıştırır. Her birini native bir programa derler, onu ve
  sayfayı 19 girdiyle çalıştırır ve ikisinin nasıl bittiğini, ne döndürdüğünü ve ne yazdırdığını
  karşılaştırır. 140 dosyada her girdinin uyuşması gerekir. Diğer 30 dosya için test, kaç girdinin
  farklı olduğunu tutar ve bu sayı herhangi bir yönde değiştiğinde başarısız olur. Olağan çalıştırma
  her on yedinci dosyayı alır, derin çalıştırma ise hepsini; bu da 17 dakika sürer.

### Çağrıların ve bir isteğin sonunun bağımsız bir incelemesi

İlk düzeltmelerden sonra, yorumlayıcıyı yazmamış olan bir inceleyici, 0.1.2'den önceki gibi, derlenmiş
programa saldırdı; bu kez arayüze değil, dile. İnceleyicinin elinde, bir sayfayı native bir programa
derleyen, onu çalıştıran, aynı sayfayı yorumlayıcıdan geçiren ve ikisinin nasıl bittiğini, ne
döndürdüğünü ve ne yazdırdığını karşılaştıran bir araç vardı. Bir fonksiyonu çağırmanın her yolu,
argümanların ve sonuçların biçimleri, değerlendirmenin ve yıkıcıların sırası, thread-local değerler ve
bir isteğin sonu üzerine yazılmış 94 sayfada inceleyici on bir fark buldu:

| Bulunan | Türü | 0.1.3'te |
| --- | --- | --- |
| `Location::caller()` içinde ve panic mesajlarında bir metot çağrısının konumu | yanlış sonuç | düzeltildi |
| sayfanın global ayırıcısı hiç çağrılmıyor | yanlış sonuç | düzeltildi |
| yığında 16 bayttan fazlasına hizalanan değerler | yanlış sonuç | düzeltildi |
| bir trait nesnesi üzerinden bir `#[track_caller]` metodu | geçerli Rust için 500 durum kodu | düzeltildi |
| `run` üzerinde `#[track_caller]` | geçerli Rust için 500 durum kodu | düzeltildi |
| sayfadan çıkan bir panic'in değeri drop edilmiyor | eksik çıktı | düzeltildi |
| bir panic mesajındaki kütüphane yolu | farklı metin | kalıyor, aşağıya bkz. |
| fonksiyon olarak kütüphanenin yapıcıları | 501 | düzeltildi |
| kütüphanenin içindeki vektör işlemleri | 501 | kütüphanenin metinde kullandıkları için düzeltildi |
| bir sayfanın crate'i `type_name` ve `module_path!` içinde `rusterpret_source` adını taşıyor | farklı metin | kalıyor, aşağıya bkz. |
| arayüzün bir yanıtında bir sayfanın çıktısı 1 MiB'tan sonra bitiyor | tasarım gereği | kalıyor, tam uzunluğu `printed_bytes` verir |

Geliştiricinin incelemeden önce bulduğu iki hata, yani fonksiyon işaretçisi olarak closure ve ikinci
supertrait'e dönüşüm, inceleyiciye çevrelerini sıkı test etmesi talimatıyla birlikte bildirilmişti.
Orada başka bir şey bulunmadı. İncelemenin ulaştığı ve yorumlayıcının hâlâ 501 ile reddettiği şeyler,
desteklenmeyenler listesindedir.

İkinci bir turda inceleyici çağrıları bıraktı ve bir sayfanın içereceği şeyleri yazdı: 100 ila 250
satırlık 34 program; aralarında bir kayıt tablosu, bir şablon motoru, JSON için bir okuyucu ve bir
yazıcı, Markdown'dan bir dönüştürücü, bir takvim, yuvarlamalı para hesabı, Unicode ile metin
yerleşimi, bir arama indeksi ve küçük bir düzenli ifade vardı ve her biri 12 girdiyle çalıştı. Bu
karşılaştırmaların 403'ü native Rust ile uyuştu, 5'i adım sınırında bitti. Ardından uzun girdilerle
kütüphanenin metotları geldi: 1,000 bayta kadar metinlerde arama, `0x40000` değerine kadar her
karakterin sınıflandırılması, 1,500 elemana kadar `sort` ailesi, bir modele karşı koleksiyonlar,
her biri 12 konumda yaklaşık 70 iterator, tamsayıların ve yaklaşık 4,000 kayan noktalı sayının
biçimlendirilmesi ve ayrıştırılması. İlk turun sayfalarından 78'i, uyuşan 1,705 karşılaştırmayla
yeniden çalıştı. Bu turun buldukları:

| Bulunan | Türü | 0.1.3'te |
| --- | --- | --- |
| yakalanan bir panic, mesajının belleğini tutuyor | çok sayıda panic'ten sonra 500 durum kodu | düzeltildi |
| `std::env::args()` ve `std::env::vars()` hiçbir şey döndürmüyor | yanlış sonuç | 501 olarak düzeltildi |
| `Backtrace::capture()` | 501 | düzeltildi |
| sabit bir hasher kullanan bir `HashMap` başka bir sırayla dolaşılıyor | Rust'ın sıra belirlemediği yerde farklı sonuç | kalıyor, aşağıya bkz. |
| `Backtrace::force_capture()` durumu `Unsupported` | farklı sonuç | kalıyor, aşağıya bkz. |
| sayfanın global ayırıcısı bir panic için daha fazla bellek ayırma görüyor | farklı sonuç | kalıyor, aşağıya bkz. |
| bir kütüphane tipinin `TypeId` değerinin metni | farklı metin | kalıyor, aşağıya bkz. |
| bir panic mesajındaki kütüphane yolunun native bir programda iki biçimi var | farklı metin | kalıyor, aşağıya bkz. |

İki turun sayfaları ve her fark için en küçük program depoda, `tests/review/` içindedir ve bundan
böyle bir test onları çalıştırır. İnceleyicinin aracı ve bir çalıştırmanın sonucu
`research/2026-11-29-review/` içindedir. Yayımlanan kod üzerinde, 170 dosyanın her biri için 19
girdiyle bir kez daha çalıştırıldığında 3,230 karşılaştırmanın 2,931'i uyuşur. O klasördeki
`results.md`, uyuşmayan 299 karşılaştırmayı her birinin nedeniyle listeler: 69'u 501 ile yanıtlanır,
85'i farklı kalanı gösterir (kütüphanenin yolu, crate'in adı, bir `HashMap` tablosu, zorla alınan bir
backtrace, bir `TypeId` değerinin metni), 76'sı bir panic'in ya da bir `HashMap` değerinin bellek
ayırmalarını sayar, 41'i arayüzün tek bir yanıtta geri verdiğinden fazlasını döndürür ya da yazdırır,
27'si adım sınırında biter ve biri karşılaştırılamaz.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, `measure.py` ile, dönüşümlü olarak crates.io'dan
kurulduğu hâliyle `rusterpret` 0.1.2'ye karşı, her birine karşı üç çalıştırmayla ve 0.1.1 ile
0.1.2'nin sayılarıyla makinenin aynı başlatılışından sonra ölçüldü. Çalıştırmalar sırasında diğer
süreçler 0.02 ila 0.05 işlemci kullandı. Sayılar, yöntemleriyle birlikte
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.

- **Yorumlayıcı 0.1.2'deki kadar hızlıdır.** `fib(27)`, 33.36 ila 33.44 ms'ye karşılık 33.19 ila
  33.83 ms sürer.
- **Değişmemiş bir istek 0.006 ila 0.021 ms daha uzun sürer;** tarayıcının yolundan, HTTP API'sinden
  ve MCP'den aynı şekilde: API üzerinden küçük bir sayfa için 0.370 ila 0.371 ms'ye karşılık 0.377
  ila 0.378 ms. Bu, her sayfanın çevresindeki 439 adımın bedelidir.
- **Düzenlemeden sonraki bir istek 0.1 ila 1.1 ms daha uzun sürer:** 7 satırlık bir sayfa için 9.68
  ila 9.89 ms'ye karşılık 9.98 ila 10.07 ms, 196 satırlık bir program için 40.40 ila 40.80 ms'ye
  karşılık 41.15 ila 41.21 ms. Bir neden arandı ve bulundu: hazırlanmış bir sayfa, saklanan her
  kütüphane fonksiyonunu analiz sürecinden sunucuya taşır ve 0.1.2 baştan 924 fonksiyon saklarken
  0.1.3 baştan 973 fonksiyon saklar. Doğrudan bir karşılaştırma, iki sürümde de saklanan her fonksiyon
  için yaklaşık 0.004 ms verdi; bu, fazladan 49 fonksiyon için 0.2 ms eder. Bu, küçük sayfaları
  açıklar. Büyük sayfalarda farkın bir kısmını açıklar; geri kalanı saptanmadı. Bu sürümde
  düzeltilmedi. Açık işlerin ilk maddesidir.
- **Yeni başlatılmış bir sunucunun ilk isteği, aynı nedenle, 33.5 ila 34.3 ms'ye karşılık 34.6 ila
  34.9 ms sürer.**
- **Adım sınırının durdurduğu bir istek 512 ila 516 ms'ye karşılık 520 ila 525 ms sürer.** Nedeni
  saptanmadı.
- **Bellek biraz daha yüksek.** Dört istemciyle sunucu 45 ila 56 MiB'a karşılık 51 ila 57 MiB, bütün
  süreçler birlikte ise 574 ila 653 MiB'a karşılık 616 ila 674 MiB yer kaplar.
- **Program yüzde 3 daha büyük:** 1,213,016 yerine 1,254,856 bayt; 5.6 yerine 5.8 saniyede derlenir.
  İlk başlatma standart kütüphaneyi 13.70 ila 14.55 s içinde hazırlar, eskisi gibi.
- **İlk bir seri,** yalnızca benchmark ile, öğleden sonra daha önceki bir durum üzerinde çalışmıştı.
  İki bedeli de gösterdi ve ondan sonra analiz süreci, bir sayfanın çevresindeki fonksiyonları her
  hazırlamada değil bir kez arayacak şekilde değiştirildi. Bu, ikinci bedeli ortadan kaldırmadı.

### 0.1.3'ün doğrulanması

- `tests/acceptance.rs` içinde 65 test var, hepsi Linux'ta. Bunların 64'ü gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar ve bir belgede bırakılmış bir yer tutucuyu reddeder.
- 0.1.2'ye göre yeni testler: yukarıda listelenen dokuz test. Bunların dördü, testin `rustc` ile
  derlediği native bir programla, üçü ise test programının içine derlenmiş aynı dosyayla karşılaştırır.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada,
  `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve fuzz paketinin
  biçimlendirmesi ve lint'i, 65 test, resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu
  üzerinden 32 denetim), yeni bir seed ile derin rastgele çalıştırma (aritmetik kataloğunun her
  durumu, derleyicinin 70 dosyasının her biri, incelemenin 170 dosyasının her biri 19 girdisiyle,
  diğer karşılaştırmalar ile rastgele istekler için de 20,000'er tur, bu bütçede hiçbir şey
  bulunmadı), üç hedefin her biri için üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve
  `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü
  betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş
  bir zamanlama yok ve çalıştırma bunu söylüyor.
- Yukarıda anlatılan inceleme: kodu yazmamış bir inceleyicinin, derlenmiş programla ve native Rust
  ile karşılaştıran bir araçla yaptığı iki tur. Program, inceleyicinin en son çalıştırdığı
  derlemeden beri değişmedi.
- Ölçümler `measure.py` ile yayımlanan kod üzerinde çalıştı: benchmark dönüşümlü olarak üç kez kurulu
  0.1.2'ye, üç kez 0.1.3'e karşı, satır başına 15 başlatmayla bir beklemeden sonraki ilk istek, sürüm
  başına üç kez ilk başlatma, `interface` aşamasının üç çalıştırması ve `endurance` ölçümünün üç
  çalıştırması. Belgelerin 0.1.3 için verdiği her sayı bu çalıştırmalardan gelir; bunun dışında
  kalanlar, belgelerin ilk serinin ve saklanan kütüphane fonksiyonlarının doğrudan
  karşılaştırmasının sayıları olarak andığı sayılardır.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, MCP sunucusuna bağlanan bir asistan
  ürünü, `2026-07-28` revizyonunun başkasının yazdığı bir istemcisi, `measure.py` betiğinin
  `written`, `pages` ve `long` aşamaları, birkaç saatlik bir ölçüm, aynı anda dörtten fazla istemci.

### 0.1.3'ün yayını

2026-11-30 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.3` etiketli `19c4e2f` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.3 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı. Sürüm 2026-11-29 akşamı hazırdı ve tam test çalıştırması o zaman geçti. Yayın ertesi güne kaldı, çünkü geliştirici arada çalışamadı; tam test çalıştırması yayımlanan commit üzerinde tekrarlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.3'ü crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 8.6 saniye, derleme 7.6 saniye sürdü. Kurulan komutun ilk başlatılışı, makinede başka işler çalışırken, standart kütüphaneyi 19.7 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,254,872 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur.
- Kurulan komutun arayüzü: `examples/site` klasörünün bir kopyası üzerinde `rusterpret mcp` olarak başlatıldığında, MCP'nin resmî TypeScript istemcisine on bir araç, üç prompt ve klasörün dosyalarıyla yanıt verdi; `run` aracı da `/double` için `x=21` ile `42` döndürdü. `--port` ile başlatıldığında `about` aracı adresi bildirdi ve istemci bağlıyken `curl` orada `42` aldı.
- Bir güncelleme: `rusterpret` 0.1.2'yi içeren bir dizin için çalıştırılan aynı satır, onu 6.6 saniyede 0.1.3 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.8 saniyede hazırladı. 0.1.2'nin klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.3'ü kurdu. Toplam 54 saniye, derleme 6.5 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 65 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.3'te henüz desteklenmeyenler

0.1.2 için listelenen her şey hâlâ geçerli; satır sonu olmadan yazdırılıp kaybolan çıktı ve vektör
işlemlerinden yukarıda adı geçenler dışında. Bu sürüm hazırlanırken bulunan ve bu sürümde
düzeltilmeyenler:

- **`std::process::exit` 501 ile yanıtlanır.** Çıktı, native bir programdaki gibi, önce boşaltılır
  (flush); ama bir sayfa süreci sonlandırdığında isteğin ne yanıt vermesi gerektiği kararlaştırılmadı.
- **Yorumlayıcı bir sayfayı durdurduğunda standart çıktının tamponunda duran şey yazılmaz.**
- **Bir panic mesajında `RUST_BACKTRACE` ile ilgili satır yoktur,** thread adının ardından parantez
  içinde gelen numara da sunucunun süreç numarasıdır.
- **Bir sayfanın crate'i `rusterpret_source` adını taşır.** `std::any::type_name` ve `module_path!`
  bu adı gösterir; native bir derleme ise dosyanın adını gösterir.
- **`Backtrace::force_capture()`, durumu `Unsupported` olan bir backtrace döndürür;** native bir
  program ise orada bir backtrace yakalar.
- **Sabit bir hasher kullanan bir `HashMap`, native bir programdakinden başka bir sırayla dolaşılır**
  ve farklı miktarda bellek kaplar. Kütüphane, Miri için sahip olduğu biçimde hazırlanır ve bu
  biçimde bir `HashMap` tablosu vektör talimatları olmadan yerleştirilir. Rust sırayı belirlemez;
  varsayılan hasher ile sıra zaten çalıştırmadan çalıştırmaya değişir.
- **Sayfanın global ayırıcısı bir panic için daha fazla bellek ayırma görür,** native bir programın
  üç ayırma yaptığı yerde altı: yorumlayıcı mesajı kendi yanıtı için bir metne yazar.
- **Bir kütüphane tipinin `TypeId` değerinin metnindeki sayı,** `{:?}` ile gösterildiği hâliyle,
  native bir programdakinden farklıdır, çünkü kütüphane dağıtılandan başka bir biçimde hazırlanır.
- **Kütüphanenin içindeki bir panic her zaman toolchain klasöründeki dosyayı gösterir.** Native bir
  program bunu, programla birlikte derlenen kütüphane kodu için yapar; bunlar generic ve inline
  fonksiyonlardır. Kütüphaneyle birlikte derlenmiş kod için ise
  `/rustc/5f4effd579500175af844241eb179e756190f1e7/library/…` yolunu verir. Fazla büyük bir indeksle
  `Vec::swap_remove` ikinci türden bir durumdur. Kütüphaneyi yeniden yazılmış yollarla hazırlamak
  denendi ve geri alındı, çünkü bu, farkı tersine çevirir: o zaman generic fonksiyonlar farklı olur.
- **İncelemenin ulaştığı ve 501 ile yanıtlananlar:** sistemde bekleyen `Condvar` ve `Barrier`,
  `std::thread::available_parallelism()`, `std::process::id()`, standart girdiyi okumak,
  `is_terminal()`, bir sistem hatasının metni (`from_raw_os_error` ile oluşturulmuş bir `io::Error`
  değerini göstermek ve `io::Error::last_os_error()`), `async` closure'lar ve yukarıda adı geçenler
  dışındaki vektör işlemleri.
- **İncelemenin ikinci turunun ulaştığı ve 501 ile yanıtlananlar:** sıfırdan uzun bir süre için
  `std::thread::sleep`, `env::current_dir()`, `env::temp_dir()`, `env::set_var`,
  `env::current_exe()`, `thread::park_timeout`, `Path::exists()`, `to_socket_addrs` içinde bir
  host adı ve `Command`.
- **Yığındaki bir değer en fazla 4096 bayta hizalanabilir.**

### 0.1.3'teki hatalar ve öğrettikleri

- **Bir satır, akla gelen biçimiyle test edildi.** Fonksiyon işaretçileri fonksiyon öğeleriyle,
  kutulanmış closure'lar `Fn` ile, paylaşılan işaretçiler trait nesneleri olmadan, thread-local
  değerler yıkıcı olmadan, bir supertrait'e dönüşümler tek bir supertrait ile test edilmişti. Bunların
  her birinin, dilin farklı ele aldığı ikinci bir biçimi vardır ve her ikinci biçim bozuktu. İkisi
  yanlış sonuç döndürüyordu. Kural: bir özellik, dilin onun için sahip olduğu her biçimde test edilir;
  biçimler ezberden değil, dilin referansından alınır, 0.1.0'da aritmetik için yapıldığı gibi. Sıradaki
  katalog çağrılardır.
- **Dürüst bir 501 yine de sıradan kodun ortasında bir delik olabilir.** `text.contains("fox")` ve
  `collect::<Result<Vec<_>, _>>()` doğru biçimde, eksik olanın adıyla reddediliyordu ve hiçbir sürümde
  bir test bunları istememişti, çünkü test programları kısa metinler kullanıyor ve hiçbir zaman bir
  `Result` içine toplamıyordu. Kural: test programlarını yalnızca geliştirici yazmaz. Bir sayfanın
  içereceği türden Rust yazması söylenen bir inceleyici, geliştiricinin yapmadığı çağrıları bulur.
- **İnceleyicinin programı, inceleyici çalışırken değiştirildi.** Geliştirici ikinci tur sırasında,
  tek kelime etmeden, daha yeni bir derlemeyi iki kez onun üzerine kopyaladı ve dört bulgu
  inceleyicinin işinin ortasında yeniden üretilemez oldu. İnceleyici dosyanın saatini fark etti ve
  her şeyi yeniden çalıştırdı. Kural: incelenen program ya iki tur arasında değiştirilir ya da
  inceleyiciye saati bildiren bir mesajla.
- **Tipin görünüşüne bakılarak yazılmış bir çeviri.** Bir trait nesnesinin dönüşümü tablonun
  işaretçisini koruyordu, çünkü iki tip de trait nesnesidir. Derleyicinin aynı dönüşüm için kendi
  kodu kısadır ve bunun ne zaman doğru olduğunu söyler. Kural: yorumlayıcının, derleyicinin kod
  üretiminin yaptığını yaptığı yerde önce o kod, sabitlenmiş commit'te okunur.
- **Temiz bir yığında doğru görünen yanlış bir yanıt.** Hiç yazılmayan parametre, daha önce hiçbir
  şey yığını kullanmadığı sürece sıfır okuyordu ve sıfır çoğu zaman doğru değerdi. Hata ancak daha
  önceki bir çağrı orada başka bir şey bıraktığında ortaya çıkıyordu. Kural: testler, sıfırlanmış
  değil işaretlenmiş bellekle çalışır; böylece kimsenin yazmadığını okumak makul bir değer veremez.
- **İddia kanıttan büyüktü.** README, tablosunun her satırının native Rust ile bir karşılaştırmayla
  kapsandığını söylüyordu. Tek bir biçimi test edilmiş bir satır kapsanmış değildir. Cümle artık
  neyin karşılaştırıldığını söylüyor.

## 0.1.2 (2026-11-29)

0.1.2, Rusterpret'a programlar için bir arayüz kazandırır: bir MCP sunucusu ve bir HTTP API'si. Bir
insanın Rusterpret ile elle yaptığını artık bir asistan ya da bir betik de yapabilir. Yorumlayıcı ve
dilin çalıştırdığı bölümü 0.1.1'dekilerdir. Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te ya da Windows'ta çalıştırılmadı.

### On bir işlem

| İşlem | Bir insanın bunun yerine elle yaptığı |
| --- | --- |
| `about` | sunucunun yazdırdığı ilk satırları okumak |
| `pages` | klasörün içine bakmak |
| `describe` | sayfayı açıp tanılama mesajını okumak ya da `run` fonksiyonunun imzasını okumak |
| `run` | bir sayfanın adresini sorgudaki değerlerle açmak |
| `get` | herhangi bir adresi açmak |
| `evaluate` | bir dosyayı kaydetmek, açmak ve yeniden silmek |
| `read` | bir dosyayı editörde açmak |
| `write` | bir dosyayı editörde kaydetmek ya da bir görseli klasöre kopyalamak |
| `move` | bir dosyayı yeniden adlandırmak ya da taşımak |
| `remove` | bir dosyayı ya da boş bir klasörü silmek |
| `log` | sunucunun çalıştığı terminali okumak |

- **Tek gerçekleştirim, üç giriş yolu.** HTTP API'si, standart girdi üzerinden MCP ve HTTP üzerinden
  MCP her işlem için aynı fonksiyonu çağırır; bir sayfa da bir tarayıcının isteğini yanıtlayan
  fonksiyon üzerinden çalıştırılır. Bir test aynı çağrıları üç yolun üçünden de yapar ve sonuçları
  karşılaştırır.
- **Başarısız olan bir sayfa bir sonuçtur.** `run`, `get` ve `evaluate` bir tarayıcının aldığı durum
  kodunu döndürür; gövdede tanılama mesajı ya da panic'in mesajı bulunur. Yalnızca arayüzün kendisinin
  reddettiği şey bir hatadır ve beş türden birini taşır: `invalid`, `unauthorized`, `denied`,
  `missing` ve `failed`.
- **`describe` bir sayfanın ne aldığını söyler.** Sayfayı bir isteğin yapacağı gibi hazırlar ve
  şunları döndürür: `run` fonksiyonunun parametreleri, bunların Rust tipleri ve her biri için bir
  örnek değer, `run` fonksiyonunun ne döndürdüğü, sayfanın hangi dosyalardan oluşturulduğu ve sayfa
  derlenmiyorsa derleyicinin tanılama mesajı.
- **`evaluate` diskte olmayan kaynağı çalıştırır.** Metin, bir sayfa gibi, bir analiz süreci
  tarafından analiz edilir, modülleri sunulan klasörden okunur ve ondan geriye hiçbir şey saklanmaz.
- **`read` ve `write` her dosyayı taşır.** Metin, metin olarak gider. Düz metin olmayan bir dosya
  base64 olarak gider; ikisinden hangisi olduğunu `encoding` söyler.
- **`log` terminalin gösterdiğini döndürür.** Sunucu artık log'unun son 2,000 satırını, en fazla
  512 KiB metni, belleği sunucu başlarken bir kez ayrılan bir halkada saklıyor. Gördüğü son satırın
  numarasını veren bir çağıran yalnızca ondan sonra gelenleri alır. 1,024 bayttan uzun bir satır
  kesilir ve sonuna tam uzunluğu yazılır; böylece çok yazdıran bir sayfa sunucunun belleğini
  dolduramaz.
- **Dosyalar sunulan klasörün içinde kalır.** Klasörden çıkan bir yol, nokta ile başlayan bir ad ve
  dışarıya götüren bir bağlantı reddedilir. `move` hiçbir şeyin üzerine yazmaz, `remove` ise tek bir
  dosyayı ya da tek bir boş klasörü alır; böylece tek bir çağrı birden fazla dosyayı yok edemez. Bir
  klasör yerine tek bir dosya sunuluyorsa yalnızca o dosya okunabilir ve yazılabilir.

### MCP sunucusu

- **`rusterpret mcp <folder>`** standart girdi ve standart çıktı üzerinden MCP konuşur; bir istemci
  yerel bir sunucuyu böyle başlatır. Hiçbir şey bir portta dinlemez. Log standart hataya gider.
- **`rusterpret mcp <folder> --port <port>`** siteyi bir tarayıcıya da sunar; böylece bir insan, bir
  asistanın yazdığı sayfaları izler. `about` adresi döndürür.
- **Araçlar (tools).** On bir işlem; her birinin bir girdi şeması ve bir çıktı şeması var. Bir sonuç
  `structuredContent` olarak ve aynı JSON'u taşıyan bir metin bloğu olarak gelir. Reddedilen bir
  işlem, `isError` taşıyan ve `structuredContent` taşımayan bir sonuçtur, çünkü çıktı şeması başarılı
  sonucu tanımlar ve bir istemci sonucu ona göre denetler.
- **Kaynaklar (resources).** Sunulan klasörün her dosyası kendi `file://` adresiyle, ayrıca yoluyla
  verilen bir dosya için tek bir şablon.
- **Prompt'lar.** `new-page`, `fix-page` ve `explain-page` bir asistanı araçlar boyunca yönlendirir.
  Bir test, bir prompt'un adını andığı her aracın ve her sonuç üyesinin var olduğunu denetler.
- **Protokolün iki kuşağı.** `_meta` alanı `2026-07-28` revizyonunu belirten bir istek el sıkışma
  olmadan, `resultType`, önbellekleme ipuçları ve sunucunun kimliğiyle yanıtlanır. Diğer her istek,
  `initialize` içeren revizyonların beklediği gibi yanıtlanır: `2025-11-25`, `2025-06-18`,
  `2025-03-26` ve `2024-11-05`.
- **HTTP üzerinden** aynı sunucu `/.rusterpret/mcp` adresinde yanıt verir: yanıt isteyen her `POST`
  için tek bir JSON yanıtıyla, diğerleri için gövdesiz 202 durum koduyla. Yeni revizyonun
  `MCP-Protocol-Version`, `Mcp-Method` ve `Mcp-Name` başlıkları gövdeyle uyuşmak zorundadır.
- **Olmayanlar:** bildirimler, `subscriptions/listen` ve `resources/subscribe`, örnekleme (sampling),
  bilgi isteme (elicitation), tamamlama (completion) ve görevler (tasks). Bir istemci, değişen bir
  dosyayı yeniden sorduğunda öğrenir.

### HTTP API'si

- **Onu `--api` açar.** Bu seçenek olmadan `/.rusterpret/` altındaki her adres eskisi gibi yanıt
  verir: `GET` için 404, diğer her metot için 405 ile.
- **Bir token gerekir.** Onu `RUSTERPRET_TOKEN` belirler. Değişken yoksa Rusterpret her başlatılışta
  sistemin rastgele kaynağından 16 bayt okur ve bunları token olarak yazdırır.
- **`GET` ya da `POST`.** Hiçbir şeyi değiştirmeyen bir işlem bir sorgu ya da bir JSON nesnesi kabul
  eder. Dosyaları değiştiren bir işlem yalnızca `POST` kabul eder. `GET /.rusterpret/api`, işlemleri
  şemalarıyla birlikte listeler.
- **İsteklerin artık bir gövdesi var.** Sunucu, arayüzün bir adresi için 4 MiB'a kadar bir gövde
  okur; bunu da ancak istek token, host ve köken (origin) denetimlerinden geçtikten sonra yapar.
  `--api` olmadan hiçbir gövde okunmaz ve bir sayfa hâlâ yalnızca `GET` kabul eder.
- **Bir yanıtın taşıdığı şey sınırlıdır.** Bir gövde ve bir sayfanın yazdırdığı metin 1,048,576
  baytta kesilir, daha uzun bir dosyayı `read` reddeder, `write` de `read` işleminin döndürdüğü
  kadarını kabul eder. Sunucu, log'unun bir satırını en fazla 1,024 bayt olarak saklar.

### Arayüze kim erişebilir

Sunucu, eskisi gibi, yalnızca `127.0.0.1` üzerinde dinler. Aynı bilgisayardaki bir tarayıcıda açık
olan bir web sayfası o adrese istek gönderebilir; bu yüzden HTTP üzerinden arayüz yalnızca token'ı
taşıyan, sunucunun portuyla birlikte `127.0.0.1` ya da `localhost` adresine gönderilmiş olan ve başka
bir köken belirtmeyen bir isteği yanıtlar. Token karşılaştırması, farklı olan ilk baytta durmaz.
Standart girdi üzerinden MCP bunların hiçbirine ihtiyaç duymaz: Rusterpret'ın girdisini yalnızca onu
başlatan süreç elinde tutar.

### Arayüz açıkken bir sayfa klasörün dışında hiçbir şey okumaz

Rust kaynağı derlenirken `include_str!`, `include_bytes!`, `#[path]` ve `option_env!` ile başka
dosyaları ve ortamı içine alabilir. Arayüz üzerinden sayfa yazan bir program bununla kullanıcının
herhangi bir dosyasını ve sunucunun ortam değişkenlerini, bunların arasında token'ı da okuyabilirdi.
Arayüz açıkken, yani `--api` ya da `rusterpret mcp` ile:

- **Analiz yalnızca arayüzün okuyabildiğini okur:** sunulan klasörün içindeki, adı nokta ile
  başlamayan dosyaları; tek bir dosya sunuluyorsa da yalnızca o dosyayı. Başka her dosya, klasörün
  içindeki bir bağlantının arkasında olsa bile, bir gerekçeyle reddedilir ve derleyici onu
  okuyamadığını bildirir. Bir yol önce yalın biçimine getirilir; böylece `..`, başka bir yerde bir
  klasörün var olup olmadığını sormak için kullanılamaz. Standart kütüphanenin kaynakları okunabilir
  kalır, çünkü tanılama mesajları onlardan alıntı yapar.
- **Analiz süreçleri boş bir ortamla başlar.**
- **Arayüz olmadan hiçbir şey değişmez.** `--api` olmadan `rusterpret serve` sayfaları eskisi gibi
  derler.
- **Test.** Bir test, klasörün dışındaki bir dosyayı altı yoldan, gizli bir dosyayı da beş yoldan
  ister: API üzerinden, API'nin yazdığı bir sayfa üzerinden ve MCP üzerinden, bir klasörle ve tek bir
  dosyayla. İçeriğin hiçbir zaman ortaya çıkmadığını denetler. Arayüz kapalıyken aynı sayfanın
  içerikle yanıt verdiğini de denetler.

### Elle yazılmış JSON

Rusterpret'ın hiçbir bağımlılığı yok, bu yüzden JSON'u kendisi okur ve yazar. Okuyucu katıdır: bir
nesnede iki kez geçen bir adı, yarım bir surrogate çiftini, JSON'un izin vermediği bir sayıyı ve
64'ten fazla iç içe düzeyi reddeder. Bir sayı, yazıldığı metin olarak saklanır ve asla kayan noktalı
sayıya dönüşmez; böylece bir sayfanın parametresi için verilen değer, çağıranın yazdığı gibi ulaşır.

### Testler

- **On yeni test,** toplam 56: API üzerinden işlemler, kapalı arayüz (seçenek, token, `Host`,
  `Origin`, metot, medya tipi, okunmayan bir gövde), taşıma ve silme, her iki kuşakta standart girdi
  üzerinden MCP, standart girdiye ve API'ye karşı HTTP üzerinden MCP, her sonucun aracının bildirdiği
  çıktı şemasına göre denetimi, prompt'lar, bir portla `mcp`, bir sayfanın derlenirken istediği
  dosyalar ve değişkenler, ayrıca daire çizen bağlantılar, hiçbir yerde yanıt vermeyen adlar ve
  dosyası artık olmayan sayfalarla sayfa listesi.
- **Sonuçları şemalara göre ikinci bir okuyucu denetler.** Testin kendine ait bir JSON okuyucusu ve
  kendine ait bir şema denetimi var; böylece programın çıktısı hakkında hükmü programın okuyucusu
  vermez.
- **İki fuzz hedefi daha.** `json`: JSON okuyucusunun okuduğu şey yazılır ve yeniden okunduğunda aynı
  değeri verir; base64 ve yüzde kodlaması da içine konulanı geri verir. `message`: eksiksiz MCP
  mesajları ve HTTP arayüzüne gelen eksiksiz istekler, geçici klasördeki bir siteye karşı çalışır;
  okuma, yazma, taşıma ve silme gerçekten yapılır. Her girdiden sonra sitenin dışındaki dosyalar ve
  içindeki gizli dosyalar eskisi gibi olmak, her yanıt da tek satırlık geçerli JSON olmak zorundadır.
- **Resmî istemci.** `tests/reference/check.mjs`, sunucuyu MCP'nin TypeScript SDK'sının 1.32.2
  sürümüyle, her iki aktarım yolu üzerinden kullanır: her birinde 32 denetim. Bu istemci her sonucu,
  kendine ait bir doğrulayıcıyla aracın çıktı şemasına göre denetler. SDK deponun parçası değildir;
  bu yüzden `testctl.py` bu alanı SDK'nın kurulu olduğu yerde çalıştırır, başka yerlerde atlandı
  olarak bildirir.

### Yayından önce bağımsız bir inceleme

0.1.2 yayımlanmadan önce, kodu yazmamış olan ikinci bir inceleyici kodu okudu ve derlenmiş programa
saldırdı: tarayıcıdaki bir web sayfası olarak, token'ı olmayan bir istemci olarak ve token'a sahip bir
istemci olarak. Erişim denetimleri dayandı. On dört nokta bulundu. Hepsi düzeltildi ve her birinin bir
testi var:

| Bulunan | Düzeltme |
| --- | --- |
| `evaluate` üzerinden `include_str!(".env")` klasörün gizli bir dosyasını, tek bir dosya sunulurken de çevresindeki klasörün her dosyasını döndürüyordu | analiz yalnızca `read` işleminin döndürdüğünü okur |
| Klasördeki bağlantılar bir daire çizdiğinde `pages` ve MCP kaynaklarının listesi bitmiyordu | bağlantı olan bir klasör listelenir ama içine girilmez |
| Sunucu her sayfanın hazırlanmış programını sonsuza dek tutuyordu, silinen sayfalarınkini de | dosyası artık yoksa hazırlanmış bir program bırakılır. Kaç tanesinin tutulduğunu `about` söyler |
| `@` ile başlayan bir ad, derleyicinin bir argüman dosyası okumasına yol açıyordu | böyle bir ad derleyiciye `./@…` olarak ulaşır |
| `describe` ve `pages`, dosyaları `read` işleminin reddettiği bir biçimde adlandırıyordu: mutlak yollar, komut satırındaki ad, klasörü olmayan bir ad | dosyaları `read` işleminin kabul ettiği biçimde adlandırırlar |
| İstemci gövdeyi gerçekten gönderdiğinde, fazla büyük bir gövdeye verilen yanıt ulaşmıyordu | sunucu kapatmadan önce, kullanmadığı verinin 8 MiB'a kadarını okur ve `Expect: 100-continue` başlığını yanıtlar |
| Sitenin dışındaki bir klasörün ardına eklenen `..`, o klasörün var olup olmadığını ele veriyordu | bir yol, dosya sistemine herhangi bir şey sorulmadan önce yalın biçimine getirilir |
| Klasörde gizli bir dosyaya götüren bir bağlantı, o dosyayı `read` ve `write` için açıyordu | bir bağlantının götürdüğü ad, istenen ad gibi denetlenir |
| Analiz dört ortam değişkenini koruyordu | hiçbirini korumaz |
| 1,048,576 baytta bir karakterin ortasından kesilen bir gövde base64 olarak geliyordu | kesme, bir önceki karakterde yapılır |
| `read`, bir megabaytlık sıfır baytı altı megabaytlık metin olarak döndürüyor, `write` de bunu reddediyordu | böyle kontrol karakterleri içeren metin base64 olarak gelir |
| `pages`, `UP.RS` için ve aynı adlı bir dosyanın yanındaki bir program için yanıt vermeyen adresler veriyordu | her adres, bir isteği yanıtlayan aynı koda sorulur. Adresi olmayan bir dosya için adres verilmez |
| `2025-03-26` revizyonu sunuluyordu ama mesaj dizileri reddediliyordu | diziler yanıtlanır |
| Sekme içeren bir başlık değeri sessizce atılıyordu | sekme, değerin bir parçasıdır |

Ardından `message` fuzz hedefi bir hata daha buldu; bu hata hedefin kendi denetimindeydi: bir mesaj
dizisinin bir yanıt dizisi aldığı yerde tek bir yanıt bekliyordu. Girdi bir seed olarak ve testlerin
bir durumu olarak saklanıyor.

Düzeltilmiş program inceleyiciye geri gitti; o da on dört düzeltmeyi doğruladı ve çoğu düzeltmelerin
kendisinde olan sekiz küçük nokta daha buldu:

- **Bir mesaj dizisi her boyutta bir yanıt isteyebiliyordu.** Bir dizi artık en fazla 16 mesaj taşır.
- **Reddedilen bir dosya reddedilmiş kalıyordu.** Okumasına izin verilmeyen bir dosyayı istemiş olan
  bir sayfa, dosya okunabilir hâle geldiğinde de tanılama mesajını koruyordu. Böyle bir sayfa artık
  her istekte yeniden hazırlanır.
- **Yanıltıcı bir tanılama mesajı.** Tek bir dosya sunulurken `mod helper;`, var olan bir dosyayı
  oluşturma önerisiyle yanıtlanıyordu. Tanılama mesajı artık okunmayan dosyaların listesiyle biter.
- **`pages`, tam adı yanıt veren bir dosya için adres vermiyordu:** `twin` dosyasının yanındaki
  `twin.html` için. Artık önce kısa adresi, sonra tam adresi dener.
- **Bir dizinin içindeki `2026-07-28` revizyonuna ait bir mesaj, başlıklarla karşılaştırmayı
  atlıyordu.** O revizyonda dizi yoktur, bu yüzden böyle bir mesaj orada reddedilir.
- **`move` bir bağlantıyı dışarıya götürecek şekilde çevirebiliyordu,** sonrasında da ona hiçbir şey
  dokunamıyordu. `move` artık bağlantıları taşımıyor, `remove` ise nereye götürürse götürsün
  bağlantının kendisini siliyor.
- **Analiz toolchain'in her dosyasını okuyabiliyordu,** yalnızca standart kütüphanenin kaynaklarını
  değil. Artık yalnızca o kaynakları okuyabilir.
- **Bir sayfanın sonunda satır sonu olmadan yazdırdığı şey kaybolur.** Bu, arayüzden daha eskidir ve
  0.1.2'de düzeltilmedi. Bilinen sınırlar arasında listelenmiştir.

Üçüncü bir inceleme turu bu düzeltmeleri doğruladı ve iki şey daha buldu. Derleyiciye gösterilmeyen
dosyaları sayan satır, yanlış yazılmış bir dosya adında da ortaya çıkıyordu, çünkü derleyici bir öneri
bulmak için bir üst klasöre bakar: satır artık sayfanın neden başarısız olduğunu değil, ne olduğunu
söylüyor. Ayrıca bir dizinin içindeki `2026-07-28` revizyonuna ait bir bildirim yanıtlanıyordu; oysa
bir bildirim hiçbir zaman yanıtlanmaz.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, `measure.py` ile, dönüşümlü olarak crates.io'dan
kurulduğu hâliyle `rusterpret` 0.1.1'e karşı, her birine karşı üç çalıştırmayla ve 0.1.1'in
sayılarıyla makinenin aynı başlatılışından sonra ölçüldü. Çalıştırmalar sırasında diğer süreçler
0.02 ila 0.06 işlemci kullandı. Sayılar, yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md)
dosyasındadır.

- **Bir istek 0.1.1'deki kadar sürer.** Yeni başlatılmış bir sunucunun ilk isteği 33.5 ila 34.1 ms'ye
  karşılık 33.7 ila 34.4 ms sürer; düzenlemeden sonraki bir istek ise 7 satırlık bir sayfa için
  9.4 ila 9.9 ms, 196 satırlık bir program için 40.2 ila 41.1 ms sürer.
- **`fib(27)` yüzde 1 ila 3 daha yavaş çıktı,** 32.91 ila 33.40 ms'ye karşılık 33.73 ila 33.85 ms;
  modüllü sayfa ise 0.1 ila 0.7 ms daha yavaş çıktı. Yorumlayıcı aynı kaynak koddur ve bunun nedeni
  saptanmadı. 0.1.2'nin başka bir derlemesiyle yapılan ilk bir seri, `fib(27)` için bunu
  göstermemişti.
- **Arayüz üzerinden bir çağrı, bir tarayıcının isteğinden yalnızca biraz daha fazlasına mal olur:**
  HTTP API'si üzerinden 0.02 ila 0.08 ms, HTTP üzerinden MCP ile 0.05 ila 0.11 ms daha fazla.
  Standart girdi üzerinden MCP en hızlı yoldur; küçük bir sayfa için 0.08 ila 0.10 ms sürer, çünkü
  hiçbir bağlantı açılmaz.
- **Arayüz üzerinden bir değişiklik, aşağı yukarı elle neye mal oluyorsa ona mal olur.** `write` ve
  `run` birlikte küçük bir sayfa için 9.3 ila 10.7 ms, 196 satır için 41.3 ila 42.3 ms sürer. Dosyayı
  kaydedip bir tarayıcı gibi istemek 10.2 ms ve 41.0 ila 41.2 ms sürer.
- **Bellek olduğu yerde duruyor;** ilk seri ise sunucuyu dört istemciyle 75 ila 80 MiB'ta göstermişti
  (bkz. aşağıdaki hatalar). Yayımlanan hâlinde sunucu orada, 0.1.1'deki 46 ila 54 MiB'a karşılık
  45 ila 56 MiB, bütün süreçler birlikte ise 592 ila 644 MiB'a karşılık 574 ila 653 MiB yer kaplar.
- **Program yüzde 30 daha büyük:** 934,160 yerine 1,213,016 bayt; 3.9 yerine 5.6 saniyede derlenir.
  İlk başlatma standart kütüphaneyi 14.13 ila 14.63 s içinde hazırlar, eskisi gibi.

### 0.1.2'nin doğrulanması

- `tests/acceptance.rs` içinde 56 test var, hepsi Linux'ta. Bunların 55'i gerçek programı başlatır ve
  onunla HTTP üzerinden ya da standart girdisi üzerinden konuşur, biri altı dili ve kurulum betiğini
  eşgüdümlü tutar ve bir belgede bırakılmış bir yer tutucuyu reddeder. Native Rust ile
  karşılaştırmalar 0.1.0'ınkilerdir.
- 0.1.1'e göre yeni testler: yukarıda listelenen on arayüz testi. Bir arayüz testi bir sayfayı
  çalıştırdığı yerde, sayfa testlerinin yaptığı gibi, yanıtı native olarak derlenmiş aynı dosyayla
  karşılaştırır.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada,
  `RUSTERPRET_REFERENCE` ayarlanmış olarak geçti. Çalıştırılanlar: programın ve fuzz paketinin
  biçimlendirmesi ve lint'i, 56 test, resmî TypeScript istemcisiyle yapılan denetim (her aktarım yolu
  üzerinden 32 denetim), yeni bir seed ile derin rastgele çalıştırma (aritmetik kataloğunun her
  durumu, derleyicinin 70 dosyasının her biri ve diğer karşılaştırmalar ile rastgele istekler için
  20,000'er tur, bu bütçede hiçbir şey bulunmadı), üç hedefin her biri için üç dakikalık fuzzing (bu
  bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan devralınanlar: yok.
  Atlananlar: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da `UnsafeCell` bulmadı.
  Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve çalıştırma bunu söylüyor.
- Yukarıda anlatılan inceleme: kodu yazmamış bir inceleyicinin derlenmiş programla yaptığı üç tur.
  Üçüncü turdan sonra program iki yerde değişti: bir tanılama mesajının bir satırının ifadesi ve bir
  dizinin içindeki bir bildirime verilen yanıt; ikisinin de bir testi var.
- Ölçümler `measure.py` ile yayımlanan kod üzerinde çalıştı: benchmark dönüşümlü olarak üç kez kurulu
  0.1.1'e, üç kez 0.1.2'ye karşı, `endurance` ölçümünün üç çalıştırması, sürüm başına üç kez ilk
  başlatma, satır başına 15 başlatmayla bir beklemeden sonraki ilk istek ve `interface` aşamasının üç
  çalıştırması. Belgelerin 0.1.2 için verdiği her sayı bu çalıştırmalardan gelir. Bunun dışında
  kalanlar, belgelerin ilk serinin sayıları ve sunucunun belleğini karşılaştıran, `long` aşamasının
  kısa çalıştırmasının sayıları olarak andığı sayılardır.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, MCP sunucusuna bağlanan bir asistan
  ürünü, `2026-07-28` revizyonunun başkasının yazdığı bir istemcisi, `measure.py` betiğinin `written`
  ve `pages` aşamaları ile 8,000'den fazla hazırlama boyunca `long` aşaması, birkaç saatlik bir ölçüm,
  aynı anda dörtten fazla istemci.

### 0.1.2'nin yayını

2026-11-29 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.2` etiketli `1236962` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.2 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.2'yi crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 7.4 saniye, derleme 6.0 saniye sürdü. Kurulan komutun ilk başlatılışı, makinede başka işler çalışırken, standart kütüphaneyi 15.5 saniyede hazırladı. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 1,213,952 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur.
- Kurulan komutun arayüzü: `examples/site` klasörünün bir kopyası üzerinde `rusterpret mcp` olarak başlatıldığında, MCP'nin resmî TypeScript istemcisine on bir araç, üç prompt ve klasörün dosyalarıyla yanıt verdi; `run` aracı da `/double` için `x=21` ile `42` döndürdü. `--port` ile başlatıldığında `about` aracı adresi bildirdi ve istemci bağlıyken `curl` orada `42` aldı.
- Bir güncelleme: `rusterpret` 0.1.1'i içeren bir dizin için çalıştırılan aynı satır, onu 6.3 saniyede 0.1.2 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.9 saniyede hazırladı. 0.1.1'in klasörü önbellek klasöründe yenisinin yanında kaldı; biri 101 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.2'yi kurdu. Toplam 27 saniye, derleme 6.1 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 56 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.2'de henüz desteklenmeyenler

0.1.1 için listelenen her şey hâlâ geçerli. 0.1.2 dile hiçbir şey eklemez. Arayüz için:

- **Bir sayfanın sonunda satır sonu olmadan yazdırdığı şey kaybolur;** sayfa standart çıktısını
  boşaltırsa (flush) kaybolmaz. Bunu arayüzün incelemesi buldu ve aynısı sunucunun log'u için de
  geçerlidir.
- **Hiçbir asistan bağlanmadı.** MCP sunucusu kendi testleriyle ve `2025-11-25` revizyonunu konuşan
  resmî TypeScript istemcisiyle denetlendi. Hiçbir asistan ürünü denenmedi ve `2026-07-28` konuşan,
  başkasının yazdığı bir istemci elde yoktu.
- **Bildirim yok.** Sunucu hiçbir istemciye bir dosyanın değiştiğini söylemez.
- **Bir sayfa yalnızca `GET` kabul eder,** bu yüzden arayüzün bir sayfaya gövde göndermesinin bir
  yolu yoktur.
- **Uzun listeler kesilir.** `pages` ve MCP kaynakları en fazla 5,000 dosya listeler ve daha fazlası
  varsa bunu söyler. Geri kalanını istemenin bir yolu yoktur.

### 0.1.2'deki hatalar ve öğrettikleri

- **İstek thread'lerinin belleğini elinde tutan bir log.** Log'un ilk hâli her satırı, isteği
  yanıtlayan thread'de yapılan küçük ve ayrı bir bellek ayırması olarak saklıyordu. Bu ayırmalar
  uzun yaşar ve aynı thread'in büyük ama kısa ömürlü ayırmalarının arasında duruyordu; bu yüzden
  ayırıcı o bellekten hiçbir şeyi geri veremiyordu. Dört istemciyle sunucu 46 ila 54 MiB yerine
  75 ila 80 MiB yer kapladı; bu, 21 ila 34 MiB daha fazladır. Bunu `endurance` ölçümü gösterdi,
  saklanan satırlar olmadan yapılan bir çalıştırma nedeni doğruladı ve log artık belleği bir kez
  ayrılan bir halkadır. 0.1.1'in kuralı işe yaradı: bir sürümün kötüleştirdiği şeye, sürüm
  yayımlanmadan önce bakılır. Eklenen kural: uzun yaşayacak şeyin belleği, bir isteğin yolu üzerinde
  parça parça ayrılmaz.
- **Tek bir dosyada üç çalıştırma.** `measure.py` betiğinin arayüz için olan aşaması tek bir
  çalıştırmayla denendi, sonra üçe çıkarıldı. Bir döngü değişkeni, sonuç dosyasını adlandıran
  değişkenin adını taşıyordu; bu yüzden her çalıştırma aynı dosyaya yazıldı ve üçünden ikisi kayboldu.
  Aşama yeniden çalıştı. Kural: bir ölçüm betiği, makinenin sakin olduğu zaman aralığı ona
  harcanmadan önce son hâliyle bir kez çalışır.
- **Aynı kişinin yazdığı ve test ettiği bir sınır.** Bir sayfanın klasörün dışında hiçbir şey
  okumadığı kuralı, dışarıdaki bir dosyayı altı yoldan isteyen bir testle birlikte yazılmıştı ve
  altısı da reddediliyordu. Klasörün içindeki gizli bir dosya bunların arasında değildi, oysa `read`
  işlemi tam da bunu reddeder. İnceleyici ilk olarak `.env` dosyasını istedi. Kural: bir programdan
  girdi alan koda, yayımlanmadan önce, onu yazmamış biri saldırır; bir sınır da komşu sınırın
  reddettiği her şeye karşı test edilir.
- **İstemcinin okuyamadığı bir durum kodu.** Kodun ilk hâli, HTTP üzerinden her JSON-RPC hatasını 400
  durum koduyla yanıtlıyordu. Resmî istemci bir hatayı yalnızca 200 durum kodlu bir yanıttan okur ve
  "bilinmeyen araç" yerine kopuk bir bağlantı bildirdi. Projenin kendi testleri geçmişti, çünkü
  programın yaptığını bekliyorlardı. Kural: bir protokol, yayımlanmadan önce başka birinin yazdığı
  bir gerçekleştirimle denetlenir.
- **Adların sırasını karşılaştıran bir denetim.** Yeteneklerin (capabilities) denetimi iki JSON
  nesnesini metin olarak karşılaştırıyordu ve ikisi de aynı üyeleri taşıdığı hâlde başarısız oldu.
  Kural: bir denetim protokolün tanımladığını karşılaştırır; bir nesnenin üyelerinin sırası buna dâhil
  değildir.
- **Bir çıktı şeması, bir hatanın neyi taşıyabileceğini değiştirir.** Şemalarla birlikte, reddedilen
  bir işlem nedenini artık `structuredContent` olarak döndüremezdi: istemci bu üyeyi başarılı sonucun
  şemasına göre denetler ve her reddi geri çevirirdi. Bu, başarısız olan bir testle değil, şemalar
  yazılmadan önce istemcinin kaynağı okunarak bulundu.

## 0.1.1 (2026-11-29)

0.1.1, 0.1.0'ı sağlamlaştırır ve dilin aynı bölümünü çalıştırır. 0.1.0'ın yavaşlattığı tek şeyi, yani
yeni başlatılmış bir sunucunun ilk isteğini eski hızına döndürür, ölçümlerin betiklerini depoya alır
ve kurulum betiğinin bir ipucunu düzeltir. Linux üzerinde geliştirildi ve test edildi
(`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te ya da Windows'ta çalıştırılmadı.

### İlk istek artık bir panic'in kütüphane fonksiyonlarını beklemiyor

0.1.0'dan beri her analiz süreci başlarken bir panic'in kütüphane fonksiyonlarını, yaklaşık 900
tanesini çevirir; böylece her sayfa onlardan başlayabilir. Bu yaklaşık 80 ms sürüyordu ve sunucunun
portunu açtığı anda gelen bir istek bunu bekliyordu: 0.1.0'ın ölçümünde, 0.0.3'ün 34 ila 35 ms'si
yerine 112 ila 116 ms.

Bir analiz süreci artık bu çevrilmiş fonksiyonları önbellek klasörüne, hazırlanmış standart
kütüphanenin yanına yazar; bir sonraki analiz süreci de onları çevirmek yerine okur.

- **Dosya tek bir programa ve tek bir kütüphaneye aittir.** Adı, onu yazan `rusterpret` programının
  bir hash'ini taşır ve dosya, çevrildiği kütüphanenin klasöründe durur. Programın başka bir
  derlemesi onu okumaz.
- **Bozuk bir dosya zamandan başka hiçbir şeye mal olmaz.** Dosya, içeriğinin bir hash'iyle biter.
  Hash'i uymayan bir dosya yok sayılır, fonksiyonlar eskisi gibi çevrilir ve dosya yenisiyle
  değiştirilir. Dosya önce başka bir adla yazılır, sonra yeniden adlandırılır; böylece hiçbir süreç
  yarım yazılmış bir dosyayı okumaz.
- **En yeni üç dosya saklanır;** böylece geliştirme sırasında art arda gelen derlemeler klasörü
  doldurmaz.
- **Bedeli.** Başlangıçtaki çeviri, aynı zamanda derleyicinin o süreçteki ilk işiydi. O olmadan,
  istek başlangıçtan 0.2 saniye ya da daha sonra geldiğinde bir analiz sürecinin ilk hazırlaması
  22.1 ila 24.4 ms yerine 25.9 ila 26.7 ms sürer. Yalnızca o tek hazırlama etkilenir.
- **Test.** Bir test, kendine ait bir önbellek klasörüyle bir sunucu başlatır ve şunları denetler:
  dosya ortaya çıkar, ikinci bir sunucu onu okur ve yeniden yazmaz, bozuk bir dosya ile tek baytı
  değiştirilmiş bir dosya yenisiyle değiştirilir. Testin sayfası panic'leri yakalar; yani çalışan
  fonksiyonlar, okunmuş olan fonksiyonlardır.

### Ölçümler depoda

0.1.0'ın sayıları, deponun dışında duran betiklerle ölçülmüştü. `measure.py` bunları bir araya
getirir: benchmark'ı dönüşümlü olarak daha eski bir programa karşı çalıştırır, her çalıştırmadan
önce sayfa önbelleğinin durumunu ayarlar, makinenin diğer süreçlerinin kullandığını toplar ve ilk
başlatmayı, bir beklemeden sonraki ilk isteği, çok sayfayla ve 100,000 hazırlama boyunca belleği
ölçer. Son aşaması çalıştırmaların en düşük ve en yüksek değerini yazdırır; bunlar
[`BENCHMARKS.md`](BENCHMARKS.md) dosyasındaki tabloların satırlarıdır. `CONTRIBUTING.md` her aşamayı
süresiyle birlikte anlatır. 0.1.1'in sayıları doğrudan `measure.py` ile ölçüldü.

### Kurulum betiği doğru klasörü söylüyor

`--root <folder>` ile çalıştırıldığında kurulum betiği, komut `<folder>/bin` klasörüne gittiği hâlde
`~/.cargo/bin` dizinini PATH'e ekleme ipucuyla bitiyordu. Bunu 0.1.0'ın kurulum denetimi buldu.
İpucu artık istenen klasörü söylüyor.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, `measure.py` ile, dönüşümlü olarak crates.io'dan
kurulduğu hâliyle `rusterpret` 0.1.0'a karşı, her birine karşı üç çalıştırmayla ve 0.1.0'ın
sayılarıyla makinenin aynı başlatılışından sonra ölçüldü. Çalıştırmalar sırasında diğer süreçler
0.03 ila 0.08 işlemci kullandı. Sayılar, yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md)
dosyasındadır.

- **Yeni başlatılmış bir sunucunun ilk isteği 114.5 ila 115.5 ms yerine 33.5 ila 33.8 ms sürer.**
  Bu yine 0.0.3'ün süresidir; o, 34.3 ila 35.1 ms idi.
- **Başlangıçtan 0.2 saniye ya da daha sonra gelen bir istek 22.1 ila 24.4 ms yerine 25.9 ila
  26.7 ms sürer,** çünkü artık derleyicinin analiz sürecindeki ilk işi odur.
- **Yeni bir analiz süreci, 196 satırlık bir programın ilk hazırlaması için 156 ila 158 ms yerine
  86 ila 94 ms'ye ihtiyaç duyar,** o zamana kadar da 123 ila 124 MiB yerine 30 MiB yer kaplar.
- **Düzenlemeden sonraki bir istek 0.1.0'daki kadar sürer:** 7 satırlık bir sayfa için 9.8 ila
  9.9 ms, 196 satırlık bir program için 40.8 ila 41.3 ms ve modüllü bir sayfa için 28.7 ila 29.1 ms.
- **Yorumlamanın kaynak kodu aynı ve iki program daha yavaş çıktı.** `fib(27)`, 0.1.0'daki gibi
  33.3 ila 33.5 ms sürer. En çok hesap yapan iki test programı olan `integers.rs` ve `math.rs`, üç
  çalıştırmanın ikisinde 0.1.0'ın yüzde 0.3 ila 2.7, üçüncüsünde yüzde 8.7 ila 11.8 üzerindedir.
  Kurulu 0.1.0 ile 0.1.1'in çalışma kopyasındaki derlemesi farklı derlemelerdir; 0.1.0'ın çalışma
  kopyasındaki derlemesi de kendi kurulu derlemesinin, bu iki olağan çalıştırma kadar üzerindeydi.
  Her programın tek yavaş çalıştırması açıklanmadı.
- **Meşgul bir makinede,** 32 işlemcinin her biri meşgul tutulurken, 196 satırlık programın bir
  hazırlaması 41 ila 42 ms yerine 113 ila 116 ms sürer ve 4,500 hazırlamanın en yavaşı 160 ms sürdü.
- **Dört istemciyle bellek olduğu yerde duruyor:** sunucu ve dört analiz süreci birlikte 20,004
  hazırlama boyunca 592 ila 644 MiB kullandı; 0.1.0'da bu 587 ila 658 MiB idi. Tek istemciyle analiz
  süreci, 126.3 ila 126.5 MiB yerine 121 ila 142 MiB kullandı. Büyümüyor; boyutunun artık neden
  oynadığı ise araştırılmadı.
- **İlk başlatma standart kütüphaneyi 14.15 ila 14.62 s içinde hazırlar,** eskisi gibi.
  Çalıştırılabilir dosya 902,376 yerine 934,160 bayt, önbellek klasöründeki dosya ise 716,455 bayt
  yer tutar.

### 0.1.1'in doğrulanması

- `tests/acceptance.rs` içinde 46 test var, hepsi Linux'ta. Bunların 45'i gerçek HTTP üzerinden gerçek
  sunucuya karşı çalışır, biri altı dili ve kurulum betiğini eşgüdümlü tutar ve bir belgede bırakılmış
  bir yer tutucuyu reddeder. Yeni test, önbellek klasöründeki dosyanın testidir. Native Rust ile
  karşılaştırmalar 0.1.0'ınkilerdir.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada geçti.
  Çalıştırılanlar: programın ve fuzz paketinin biçimlendirmesi ve lint'i, 46 test, yeni bir seed ile
  derin rastgele çalıştırma (aritmetik kataloğunun her durumu, derleyicinin 70 dosyasının her biri ve
  diğer karşılaştırmalar ile rastgele istekler için 20,000'er tur, bu bütçede hiçbir şey bulunmadı),
  HTTP ayrıştırıcısına üç dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha
  önceki bir çalıştırmadan devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü betik `src/` içinde
  `unsafe`, atomic ya da `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve
  çalıştırma bunu söylüyor.
- Ölçümler `measure.py` ile yayımlanan kod üzerinde çalıştı: benchmark dönüşümlü olarak üç kez kurulu
  0.1.0'a, üç kez 0.1.1'e karşı, üç çalıştırma daha yeni yazılmış bir kütüphaneyle, `endurance`
  ölçümünün üç çalıştırması, sürüm başına üç kez ilk başlatma ve satır başına 15 başlatmayla bir
  beklemeden sonraki ilk istek. Belgelerin 0.1.1 için verdiği her sayı bu çalıştırmalardan gelir. İlk
  bir seri, dosyaya içeriğinin hash'i eklenmeden önce ölçülmüştü. O serinin sayıları belgelerde yer
  almıyor.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, `measure.py` betiğinin `pages` ve
  `long` aşamaları (24 sayfayla ve 100,000 hazırlama boyunca bellek, en son 0.1.0 için ölçüldü),
  birkaç saatlik bir ölçüm, aynı anda dörtten fazla istemci ve HTTP ayrıştırıcısı dışında herhangi
  bir şeyin fuzzing'i.

### 0.1.1'in yayını

2026-11-29 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.1` etiketli `dc3f250` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.1 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.1'i crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 5.2 saniye, derleme 4.4 saniye sürdü. `--root` ile kurucu artık komutun gittiği klasörü söyleyerek biter. Kurulan komutun ilk başlatılışı, makinede başka işler çalışırken, standart kütüphaneyi 14.8 saniyede hazırladı. Yayından önce bu, ölçülen üç başlatmada 14.15 ila 14.62 saniye, paketlenmiş crate ile 14.71 saniye sürmüştü; README ikisini tek bir aralık olarak verir. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 934,376 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur. İlk başlatmadan sonra önbellek klasöründe hazırlanmış kütüphane ve çevrilmiş kütüphane fonksiyonlarının dosyası vardı.
- Bir güncelleme: `rusterpret` 0.1.0'ı içeren bir dizin için çalıştırılan aynı satır, onu 4.8 saniyede 0.1.1 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.8 saniyede hazırladı. 0.1.0'ın klasörü önbellek klasöründe yenisinin yanında kaldı; biri 100 MB, diğeri 101 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.1'i kurdu. Toplam 27 saniye, derleme 4.4 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını yine bildirdi ve devam etti. `--root` olmadan kurucu `~/.cargo/bin` dizinini PATH'e ekleme ipucuyla biter; komutun gittiği yer de orasıdır. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 46 testi geçti.

cargo'nun indirilen crate'ler için kendi saklama yeri ve bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.1'de henüz desteklenmeyenler

0.1.0 için listelenen her şey hâlâ geçerli. 0.1.1 dile hiçbir şey eklemez.

### 0.1.1'deki hatalar ve öğrettikleri

- **Başka kimsede olmayan betiklerden gelen sayılar.** 0.1.0'ın ölçümleri geçici bir klasördeki
  betiklerden geliyordu ve çalışma belgesi bunların ne yaptığını sözle anlatıyordu. Aynı belge,
  projeye ait hiçbir şeyin deponun dışında tutulmadığını da söyler. Kural: yayımlanan bir sayıyı
  üreten betik, sayı yayımlanmadan önce commit edilir.
- **Bile bile yavaşlatıldı ve yayından önce düzeltilmedi.** 0.1.0, ilk isteği 0.0.3'tekinin üç katı
  kadar yavaş olarak yayımlandı. Değişiklik günlüğü bunu söylüyordu, açık işler de çıkış yolunu
  adıyla anıyordu. Çıkış yolu, yayından birkaç saat sonra, bir saat sürdü. Kural: bir sürüm
  yayımlanmadan önce, yavaşlattığı her şeye, aynı sürüme sığan bir düzeltme var mı diye bir kez daha
  bakılır.
- **Proje sahibinin beklemediği bir sürüm numarası.** 0.1.0, 0.0.3'ün ardından geldi, çünkü
  yürürlükteki kural, yol haritasının bir kilometre taşına ulaşıldığında geliştiricinin yeni bir
  minor numarası vermesine izin veriyordu. Proje sahibi 0.0.4 bekliyordu ve bu sıçramayı yanlış
  buldu. Yayımlanmış bir numara geri alınamaz, bu yüzden 0.1.0 kalıyor. Kural: her sürüm yayını
  boşluk bırakmadan bir sonraki patch numarasını alır, yeni bir minor numarası ise proje sahibinin
  açıkça verdiği onayı gerektirir.

## 0.1.0 (2026-11-29)

0.1.0 Linux üzerinde geliştirildi ve test edildi (`x86_64-unknown-linux-gnu`, Ubuntu 26.04). Bir Mac'te
ya da Windows'ta çalıştırılmadı.

0.1.0, minor numarası olan ilk sürümdür. Yol haritası böyle bir numarayı, bir seri kanıtını
tamamladığında verir ve bu sürümle iki seri tamamladı: 0.0.x'in temeli sağlamlaştırıldı, 0.1.x'in
aritmetiği de native Rust'a karşı kanıtlandı. Sürüm üzerinde iki oturum aynı anda çalıştı, her biri
kendi dalında: biri sağlamlaştırma ve kanıt üzerinde, diğeri geri sarma ve daha hızlı bir hazırlama
üzerinde. Dallar birleştirildi ve aşağıdaki her şey birleştirilmiş kod üzerinde test edildi ve ölçüldü.

### Aritmetik kanıtlandı

Yol haritasının 0.1.x serisi, tip başına bir uç değerler kataloğu ve aynı taşma denetimlerine sahip
native bir referans ister.

- **25,456 durumluk bir katalog.** `tests/programs/arithmetic.rs` şunları içerir: 8 × 8 uç değer
  üzerinde 28 işlem grubuyla on iki tamsayı tipi, işaretli tiplerin işaret değiştirmesi ve mutlak
  değeri, her tamsayı tipinden dönüşümler, NaN, sonsuzluklar ve iki sıfır dâhil 12 × 12 uç değer
  üzerinde on grupla `f32` ve `f64`, ayrıca karakterler, boolean'lar, bileşik atamalar, başka tiplerle
  kaydırmalar, `Wrapping`, `Saturating` ve `NonZero`. Durumların 2,952'sinde native Rust on iki farklı
  mesajla panic verir (bir operatörün taşması, sıfıra bölme, `MIN / -1`, fazla geniş bir kaydırma,
  sıfırın logaritması) ve orada mesaj aynı olmak zorundadır. Hiçbir durumda fark yok.
- **Katalog gerçek hataları bulur.** Kataloğun 24,624 durumluk daha önceki bir hâli, 2026-11-28
  öğleden sonrasının çalışma kopyasına karşı da çalıştırıldı; bu, 0.0.3'ün içerdiği `f32` ve matematik
  fonksiyonları düzeltmelerinden önceydi. Orada 22 grupta 1,218 sapma bildirdi; yani o hataları da
  bulurdu.
- **Derleyicinin kendi test dosyaları.** `tests/suite/numbers-arithmetic`, derleyicinin sabitlenen
  commit'teki `tests/ui/numbers-arithmetic` klasörünün 70 Rust dosyasını değiştirilmeden içerir. Bir
  test her birini yorumlayıcının bayraklarıyla (edition 2024, taşma denetimleri ve debug
  assertion'ları açık) native olarak derler, çalıştırır ve aynı dosyayı, sonuna bir giriş noktası
  eklenmiş hâliyle Rusterpret'tan ister. İkisi aynı şekilde bitmek zorundadır: başarıyla, aynı satır
  ve sütunda aynı panic'le ya da bir tanılama mesajıyla. 70 dosyanın 66'sı uyuşuyor. Diğer dördü,
  Rusterpret'ın verdiği yanıtla birlikte testte listelenir; bu yanıt her biri için 501 durum kodudur:
  ikisi thread başlatır, biri `f16` ve `f128` kullanır, biri fast-math intrinsic'lerini kullanır.
  Hiçbiri yanlış bir sonuç değildir.
- **0.0.3'te yalnızca 59'u uyuşuyordu.** Altı dosya, `black_box` fonksiyonu için `test` crate'ine
  ihtiyaç duyar ve hazırlanmış standart kütüphane bu crate'i içermiyordu. Artık içeriyor. Bir dosya
  `catch_unwind` fonksiyonuna ihtiyaç duyar; o da bu sürümden beri çalışıyor.
- **Ne sıklıkta çalışırlar.** Normal test, kataloğun her 29. durumunu ve her yedinci dosyayı
  çalıştırır. Derin çalıştırma, yani `testctl.py` içindeki `random-deep`, hepsini çalıştırır.

Her sürüm ilk başlatılışında kendi standart kütüphanesini hazırlar; bu yüzden 0.1.0 bunu bir
güncellemeden sonra, yeni bir kurulumun yaptığı gibi, bir kez yapar. Eski bir sürümün klasörü, elle
silinene kadar önbellek klasöründe kalır.

0.1.0 numarasının söylediği: stable dilin aritmetiği, sabitlenen derleyicide, karşılaştırıldığı her
yerde, aynı taşma denetimleriyle, x86_64 üzerinde Linux'ta native Rust gibi davranır. Açık bıraktığı:
macOS'te ya da Windows'ta hiçbir şey çalıştırılmadı, `f16`, `f128` ve fast-math intrinsic'leri 501 ile
yanıtlanır ve thread'lerin içindeki aritmetik buna dâhil değildir, çünkü thread'ler de dâhil değildir.

### Hiç bitmeyen bir analiz durdurulur

Şimdiye kadar bir istek, analizi ne kadar sürerse o kadar bekliyordu. Takılıp kalan bir analiz süreci
isteklerini sonsuza dek tutuyordu.

- **Bir sınır.** Bir hazırlama 30 saniye ya da `--analysis-limit <seconds>` ne diyorsa o kadar
  sürebilir; bu değer 1 ile 3600 arasındadır. Süre, isteğin bir analiz süreci istediği andan itibaren
  sayılır, yani boş bir süreci beklemek de buna dâhildir.
- **Sınırdan sonra** analiz süreci öldürülür ve yenisiyle değiştirilir. Bekleyen istek ve onunla
  birlikte bekleyen her istek aynı yanıtı alır: `compiler` türünde 503 durum kodu, sınırla ve onu
  değiştiren seçenekle birlikte. Sonuç saklanmaz, bu yüzden sonraki istek yeni bir analiz süreciyle
  yeniden dener. Hazırlanmış sayfalar bütün bu süre boyunca yanıt vermeye devam eder.
- **`unsafe` olmadan.** Analiz süreciyle alışveriş bir scoped thread içinde yürür, isteğin thread'i de
  zaman aşımlı bir kanalda bekler. Bunu kuran oturumun bir ölçümü, bir hazırlamada bu thread'in hiçbir
  maliyetini bulmadı. Ölçüm [`BENCHMARKS.md`](BENCHMARKS.md) dosyasındadır.
- **Neden 30 saniye.** Ölçülen en yavaş hazırlama 1.04 saniye sürdü: yeni bir analiz sürecinin ilk
  hazırlaması, hazırlanmış kütüphane sayfa önbelleğinde değilken. Makinenin her işlemcisi meşgulken
  196 satırlık bir programın en yavaş hazırlaması 158 ms sürdü. 30 saniye, birincisinin 28 katından ve
  ikincisinin 180 katından fazladır ve yaygın araçların bir istekten vazgeçtiği 60 saniyeden azdır.
- **Testler.** İki test analizleri kapıda bekletir. Birincisinde istekler bir sayfanın bekletilen
  analizine katılır, bu sırada hazırlanmış bir sayfa yanıt vermeye devam eder. İkincisinde beş sayfa
  dört analiz sürecini ister, bu yüzden beşincisi önce bir süreç bekler ve beşi de sınırda biter.

### Daha küçük sağlamlaştırmalar

- **Port, standart kütüphane hazırlanmadan önce açılır.** En ilk başlatmada sunucu standart
  kütüphaneyi yaklaşık 15 saniye boyunca hazırlıyor ve portu ancak ondan sonra deniyordu; bu yüzden
  kullanımdaki bir port o 15 saniyeden sonra bildiriliyordu. Bir test sunucuyu boş bir önbellek
  klasörüyle, dolu bir portta başlatır. Test değişiklikten önce 14.7 saniye sonra başarısız oluyordu,
  şimdi 0.1 saniyede geçiyor.
- **Bir sunucu, onu başlatan testle birlikte sonlanır.** Öldürülen bir test, sunucusunu ve analiz
  süreçlerini geride bırakıyordu. `RUSTERPRET_TETHER` ayarlandığında sunucu standart girdisini bir
  thread içinde okur ve girdi kapandığında sonlanır. Testler her sunucuyu bu şekilde başlatır. Değişken
  olmadan kapalı bir girdi hiçbir şeyi değiştirmez; bunu da bir test denetler.
- **Bir ölçümün yükü, testiyle birlikte sonlanır.** `endurance` ölçümü her işlemciyi birer süreçle
  meşgul eder. Bu süreçler artık her turda üst süreçlerini arıyor. Öldürülen bir test bunların 32'sini
  çalışır hâlde bırakmıştı.

### HTTP ayrıştırıcısına fuzzing uygulanıyor ve yönlendirmenin iki hatası düzeltildi

`fuzz/` paketi, `src/main.rs` dosyasını dâhil eden bir libFuzzer hedefi içerir. Yalnızca program
fuzzing için derlendiğinde var olan `Fuzz` tipi istek satırını ayrıştırır, adresi gizli dosyaları,
klasörün dışında bir dosyası ve dışarı giden bağlantıları olan küçük bir siteye karşı çözer ve yanıtı
oluşturur. Hangi dosyaların seçilebileceğini sabit bir liste söyler; böylece denetim, denetlediği
mantığı tekrarlamaz. Bir yönlendirme sunucuda kalmak zorundadır ve başlık bölümünün hiçbir satırı
kontrol karakteri içeremez. `cargo-fuzz` gerekmez: hedef cargo ile ve derleyicinin kapsam (coverage)
bayraklarıyla derlenir. Fuzz paketi yayımlanan crate'in parçası değildir; crate'in hâlâ hiçbir
bağımlılığı yok.

İlk bulgu yaklaşık 40,000 girdiden sonra geldi. Bu, 0.0.3'ün değişiklik günlüğünün bilinen olarak
listelediği, ikisi de 0.0.1'den beri var olan iki hataydı: adresteki bir satır sonu karakteri, bir
klasör yönlendirmesinin `Location` başlığına kendi başına bir başlık satırı olarak ulaşıyordu ve
`//blog`, bir tarayıcının host adı olarak okuduğu `//blog/` adresine yönlendiriliyordu.

**Düzeltme.** Ayrıştırıcı; kontrol karakteri içeren, `HTTP/1.0` ve `HTTP/1.1` dışında bir sürüm
taşıyan ya da metodu boş olan bir istek satırını reddeder ve 400 ile yanıtlar. Bir yönlendirme tam
olarak bir eğik çizgiyle başlar. Her başlık değeri, kaynağı ne olursa olsun, kontrol karakterlerini
tek bir yerde kaybeder.

**Testler.** Fuzzer için üç seed, 400 ile yanıtlanması gereken sekiz istek satırı, iki yönlendirme ve
dosya adında satır sonu karakteri olan bir sayfa.

**İkinci bir bulgu, fuzz hedefinin kendi hatasıydı.** Bitmiş belgeler üzerindeki bir `full`
çalıştırmasında, toplam 37 milyon girdiden sonra fuzzer `/sub/page.html` adresini istedi. Hedefin
sitesinde bu dosyanın yanında bir `page.rs` programı durur. Program `/sub/page` adresinde yanıt verir,
dosya da kendi adıyla yine teslim edilir. Bu, 0.0.1'den beri böyledir ve bir test bunu şart koşar. Fuzz
hedefinin sabit listesi buna izin vermiyordu, bu yüzden fuzzer seçilmemesi gereken bir dosya bildirdi.
Liste düzeltildi, girdi iki seed olarak saklanıyor (fuzzer'ın yazdığı hâliyle ve eksiksiz bir istek
olarak), README de böyle bir dosyaya ne olduğunu ayrı bir cümleyle söylüyor.

### Bir panic yığını geri sarar

Şimdiye kadar bir panic isteği hemen sonlandırıyordu: yıkıcılar çalışmıyordu, `catch_unwind` ise
closure'ını çalıştırıyor ama yakalayamıyordu. Artık bir panic, native Rust'taki gibi yığını geri
sarar.

- **Kütüphanenin kendi panic işleme kodu çalışır.** Yorumlayıcı, hiçbir şeyin yakalamadığı bir
  panic'in yanıtı için mesajı hâlâ kütüphanenin `PanicInfo` değerinden alır. Sonra panic'i kütüphanenin
  işleyicisine verir: hook çalışır (varsayılan hook mesajı yazdırır ve bu sunucunun log'una gider),
  panic runtime'ı da geri sarmayı başlatır.
- **Geri sarmayı yorumlayıcı yürütür.** MIR'in temizlik blokları diğer her blok gibi çevrilir. Geri
  sarabilen her çağrı kendine ait bir yere döner ve bir fonksiyon, bu yerleri temizliklerine eşleyen
  bir tablo tutar. Geri sarma, birinin tabloda kaydı olana kadar çerçeveleri birer birer terk eder,
  onun temizliğini çalıştırır ve devam eder; `catch_unwind` panic'i alana ya da sayfadan çıkılana
  kadar.
- **Çalışanlar:** `catch_unwind`, `resume_unwind`, `panic_any`, `&str`, `String` ve başka herhangi bir
  tipte payload'lar, native sıradaki yıkıcılar, bir yıkıcının içinde `std::thread::panicking()`,
  `set_hook` ve `take_hook`. Geri sarma sırasında bir yıkıcıda oluşan panic, native bir programı
  sonlandırdığı gibi isteği de abort ile sonlandırır.
- **Hiçbir şeyin yakalamadığı bir panic eskisi gibi yanıtlanır,** yıkıcıları çalıştıktan sonra, 500
  durum kodu ve mesajla.
- **Yorumlayıcının ana döngüsü değişmedi.** Bir panic'i başlatmak, sürdürmek ve yakalamak yeni talimat
  türleri değil, host çağrılarıdır ve iniş yerleri tablosu talimatların dışındadır. 0.0.3, bir talimat
  türünün daha yüzde 10'a mal olduğunu göstermişti.
- **Testler.** `tests/programs/unwinding.rs`, iç içe bir çağrıyı altı yolla bitirir (bir metinle
  panic, biçimlendirilmiş bir metinle panic, payload olarak bir sayıyla panic, sınır dışı bir indeks,
  bir taşma, bir dönüş); yol üzerinde, geri sarma sırasında çalışıp çalışmadıklarını kaydeden yıkıcılar
  ve yakalanıp yeniden fırlatılan bir panic vardır. 128 sabit girdi ve 100 seed'li rastgele girdi için
  native Rust ile karşılaştırılır. Üç sayfa daha şunları denetler: hiçbir şeyin yakalamadığı bir panic
  (yıkıcı çalışır, hook satırını log'a yazar), geri sarma sırasında bir yıkıcının içindeki bir panic
  (istek abort ile sonlandırılır) ve sayfanın ayarladığı bir hook.

Yorumlayıcının bunun için kendisinin sağladıkları ve nedenleri:

| İşlem | Neden kütüphane MIR'inden gelemez | Şununla denetlenir |
| --- | --- | --- |
| Geri sarmanın başlangıcı (`_Unwind_RaiseException`) | geri sarıcı (unwinder), makine çerçevelerini dolaşan yabancı bir kütüphanedir | `unwinding.rs`, native Rust ile karşılaştırılarak |
| `syscall` üzerinden `gettid` | bir işletim sistemi çağrısı, sunucunun süreç numarasıyla yanıtlanır. Varsayılan hook onu yazdırır | hiçbir şeyin yakalamadığı bir panic'in testi, hook'un log'daki satırını okur |
| `RUST_BACKTRACE` için `getenv` | bir işletim sistemi çağrısı. Yorumlayıcı, değişkenin ayarlanmadığı yanıtını verir. Diğer her değişken isteği hâlâ 501 ile sonlandırır | aynı test ve başka bir değişkeni okuyan bir sayfa |
| Bir backtrace'in boyutu ve çerçeveleri (`miri_backtrace_size`, `miri_get_backtrace`) | kütüphane `--cfg miri` ile hazırlanır ve bu yüzden backtrace'i Miri'den ister. Onun yerine Rusterpret, boş bir backtrace ile yanıt verir | bir yıkıcının içinde panic içeren test |

Kütüphanenin yalnızca bildirdiği ve başka bir crate'inde tanımladığı bir fonksiyon, örneğin
`__rust_start_panic`, bir bağlayıcının yapacağı gibi tanımıyla bağlanır. Varsayılan hook, metnine
backtrace'lerle ilgili iki not ekler. Rusterpret'ın backtrace'i yoktur, bu yüzden notlar log'a
alınmaz.

### Kütüphane fonksiyonları bir kez çevrilir

Her hazırlama, bir sayfanın ulaştığı kütüphane fonksiyonlarını yeniden çeviriyordu; oysa bunlar bir
hazırlamadan ötekine aynıdır. 0.0.3'te, 196 satırlık bir program için bu, 581 fonksiyonun 547'si ve
55 ms'nin 24'ü demekti. Bir analiz süreci artık, örneğinde sayfanın hiçbir tipi geçmeyen her kütüphane
fonksiyonunun çevirisini, kullandığı sabitler ve static'lerle birlikte saklar ve o sayfanın bir
sonraki hazırlaması bu stoktan başlar. Bir program sunucuya hâlâ bütün olarak gönderilir. 196 satırlık
programın isteği 24 değil, 15 ila 16 ms hızlandı: saklanan fonksiyonları bulmak ve programa vermek,
kazanılanın bir kısmına mal olur.

- **Sayfa başına.** Bütün sayfalar için ortak tek bir stok, her programın saklanan her fonksiyonu
  taşımasına yol açıyordu: tek bir ad altındaki on farklı programdan sonra 3,138 fonksiyon içeriyordu
  ve en küçük sayfa 3 ms daha yavaş hazırlanıyordu. Bu yüzden her sayfanın kendi stoku var; bu, bir
  analiz sürecinin en son hazırladığı on altı sayfa için geçerlidir.
- **Bir seed.** Geri sarmayla birlikte her sayfa bir panic için yaklaşık 900 kütüphane fonksiyonuna
  ihtiyaç duyar. Bir analiz süreci başlarken küçük bir sayfa hazırlar ve sonucu her stokun başlangıcı
  olarak kullanır.
- **Log'da görünür.** Bir hazırlama, kaç kütüphane fonksiyonunun saklandığını ve kaçının çevrildiğini
  söyler; bir test de bunu okur.
- **Ölçüldü ve benimsenmedi:** derleyicinin artımlı modu (`-Cincremental`). Tip denetiminden, yani
  196 satırlık bir programın 10 ms'sinden, yalnızca düzenlemenin öncesindeki hiçbir satır
  kaymadığında tasarruf sağlar ve her hazırlamada durumunu yazmak için 4 ila 5 ms'ye mal olur.

### Derin testler yalıtılmış bir kopya üzerinde çalışır

`testctl.py`, `nightly` ve `full` çalıştırmalarını çalışma kopyasının bir anlık görüntüsü üzerinde
yapar: izlenen ve izlenmeyen dosyalar, `.teststatus/deep` içinde bir git worktree olarak checkout
edilir. Uzun bir çalıştırma sırasındaki bir düzenleme ona ulaşmaz ve bir sonuç yalnızca çalışma kopyası
temizdiyse bir commit'e ait olur. Betik her çalıştırmada `src/` içinde `unsafe`, atomic'ler ve
`UnsafeCell` arar ve Miri ile Loom'un hâlâ denetleyecek bir şeyi olmadığını bildirir, fuzz paketinin
biçimlendirmesini ve lint'ini denetler ve bir zamanlamanın etkin olup olmadığını bildirir. `nightly` ve
`full`, HTTP ayrıştırıcısına üç dakika boyunca fuzzing uygular ve girdileri saklanan bir korpusa ekler.
Etkin bir zamanlama yok: çalıştırmalar, biri onları başlattığında başlar.

### Ölçülenler

Tüm sayılar Linux test makinesinde, makine sakinken, 0.0.3'ün sayılarıyla makinenin aynı
başlatılışından sonra ölçüldü ve yöntemleriyle birlikte [`BENCHMARKS.md`](BENCHMARKS.md) dosyasında.
Benchmark dönüşümlü olarak kurulu 0.0.3'e ve yeni derlemeye karşı çalıştı, her birine karşı üç
çalıştırma. Her çalıştırmayı bir betik başlattı, öncesinde hazırlanmış kütüphaneleri sayfa
önbelleğinden attı ve çalıştırma sırasında makinenin diğer bütün süreçlerinin kullandığını topladı:
0.03 ila 0.04 işlemci.

- **Küçük bir sayfanın düzenlenmesinden sonraki ilk istek yarısı kadar sürer.** 7 satırlık bir sayfa
  için 19.1 ila 19.4 ms yerine 9.8 ila 10.0 ms. Bu isteğin 95. yüzdelik dilimi 10.5 ila 11.1 ms'dir;
  böylece yol haritasının ilk hedefi olan 15 ms, küçük sayfalar için tutturuldu. 196 satırlık bir
  program 56.6 ila 56.8 ms yerine 40.8 ila 41.7 ms, modüllü bir sayfa 33.7 ila 33.8 ms yerine 29.6 ila
  30.1 ms sürer. İkisi de hedefi hâlâ tutturamıyor.
- **En ilk istek yavaşladı.** Sunucunun portunu açtığı anda gelen bir istek 34 ila 35 ms yerine 112
  ila 116 ms sürer, çünkü bir analiz süreci artık başlarken bir panic'in kütüphane fonksiyonlarını
  çevirir. 0.2 saniye sonra gelen bir istek 22 ms sürer; 0.0.3'te bu 31 ms idi.
- **Yorumlama değişmedi.** `fib(27)` 32.7 ila 34.0 ms, hazırlanmış 7 satırlık bir sayfa 0.15 ila
  0.17 ms ve sıradan hazırlanmış bir sayfa 0.2 ila 1.0 ms sürer, 0.0.3'teki gibi. En küçüğü dışındaki
  her program yüzde 1.2 ila 1.9 daha fazla adım yürütür, çünkü temizleyecek bir şeyi olan bir çağrıyı
  bir adım daha izler.
- **Her hazırlamanın 3.7 ms'ye kadarını sayfa önbelleği belirler.** Hazırlanmış kütüphaneye ilk
  dokunan analiz süreçleri olduğunda bir hazırlama, kütüphanenin dosyaları önceden bütün olarak
  yazılmış ya da okunmuş olduğundakinden 0.5 ila 3.7 ms daha yavaştır. Karşılaştırma iki sürüm için de
  daha yavaş durumu gösterir. 0.0.3 bölümündeki sayılar ikisinin arasında yer alır.
- **Meşgul bir makinede,** 32 işlemcinin her biri meşgul tutulurken, 196 satırlık programın bir
  hazırlaması 42 ms yerine 114 ila 115 ms sürer ve 4,500 hazırlamanın en yavaşı 158 ms sürdü.
- **Bellek bir bandın içinde kalır.** 5,000 kez düzenlenen tek bir sayfa sunucuyu 34.5 MiB'ta, analiz
  sürecini 126.5 MiB'ta bırakır. Dört sayfada dört istemciyle, sunucu ve dört analiz süreci birlikte
  100,000 hazırlama boyunca 613 ile 660 MiB arasında bellek kullandı, bir eğilim göstermeden. 0.0.3,
  aynı çalıştırmanın ilk 20,000 hazırlamasında 527 ila 610 MiB kullandı; yani bu belleğin çoğu
  derleyicinindir.
- **Hazırlanmış bir sayfa eskisinden daha fazla belleğe mal olur.** Sunucu hazırlanmış her sayfa için
  1.2 MiB yerine 2.8 MiB tutar, çünkü her program artık bir panic'in kütüphane fonksiyonlarını taşır.
  Bir analiz süreci, sakladığı kütüphane fonksiyonları için 0.0.3'tekinden 25 ila 60 MiB daha fazla
  kendi belleğini tutar.
- **İlk başlatma standart kütüphaneyi 14.3 ila 14.5 s içinde hazırlar,** eskisi gibi. Kütüphane 98 MB
  yerine 100 MB, çalıştırılabilir dosya 757,920 yerine 902,376 bayt yer tutar.

### 0.1.0'ın doğrulanması

- `tests/acceptance.rs` içinde 45 test var, hepsi Linux'ta. Bunların 44'ü gerçek HTTP üzerinden gerçek
  sunucuya karşı çalışır, biri altı dili ve kurulum betiğini eşgüdümlü tutar ve bir belgede bırakılmış
  bir yer tutucuyu reddeder. On bir test programı teste native olarak derlenir ve yorumlanır, her biri
  128 sabit girdi ve 100 seed'li rastgele girdi için; native Rust'ın panic verdiği girdiler de buna
  dâhildir: yenisi `unwinding.rs` dosyasıdır. Aritmetik kataloğu ve derleyicinin 70 dosyası, native
  Rust ile iki karşılaştırma daha oluşturur; `exotic.rs` ve `hook.rs` dosyalarının ise sabit
  beklentileri vardır.
- 0.0.3'e göre yeni testler: katalog, derleyicinin dosyaları, hiç bitmeyen bir analiz, bir analiz
  sürecini bekleme, başlatanı ortadan kalkmış bir sunucu, ilk başlatmada dolu bir port, reddedilen
  istek satırları ve yönlendirmeler, düzenlemeler ve sayfalar boyunca saklanan kütüphane
  fonksiyonları, yıkıcılarıyla birlikte yakalanan panic'ler ve ortamı okuyan ya da bir thread başlatan
  bir sayfa.
- `uv run --no-project testctl.py full` son durum üzerinde, yalıtılmış bir kopyada geçti.
  Çalıştırılanlar: programın ve fuzz paketinin biçimlendirmesi ve lint'i, 45 test, yeni bir seed ile
  derin rastgele çalıştırma (kataloğun her durumu, 70 dosyanın her biri ve diğer karşılaştırmalar ile
  rastgele istekler için 20,000'er tur, bu bütçede hiçbir şey bulunmadı), HTTP ayrıştırıcısına üç
  dakikalık fuzzing (bu bütçede hiçbir şey bulunmadı) ve `cargo package`. Daha önceki bir çalıştırmadan
  devralınanlar: yok. Atlananlar: Miri ve Loom, çünkü betik `src/` içinde `unsafe`, atomic ya da
  `UnsafeCell` bulmadı. Tamamlanmayanlar: yok. Kurulmuş bir zamanlama yok ve çalıştırma bunu söylüyor.
- Daha önceki iki `full` çalıştırması başarısız oldu. Birincisi, belgeler yazılmadan önce, derin
  rastgele çalıştırmada başarısız oldu: farklı olan dosyalar listesinde geri sarmanın yanlış hâle
  getirdiği kaydı buldu (bkz. aşağıdaki hatalar). İkincisi, bitmiş belgeler üzerinde, fuzzer'da
  başarısız oldu; fuzzer, kendi hedefinin listesindeki, yukarıda anlatılan hatayı bulmuştu. Normal
  testler iki seferde de geçti. İkinci ile son çalıştırma arasında yalnızca o liste, iki seed ve
  belgeler değişti; derlenen program da ölçülen programla bayt bayt aynıdır.
- Benchmark, yayımlanan kod üzerinde dönüşümlü olarak üç kez 0.0.3'e, üç kez 0.1.0'a karşı çalıştı.
  Dokuz çalıştırma daha sayfa önbelleğinin durumlarını, üç çalıştırma `endurance` ölçümünü, iki betik
  de 100,000 hazırlama boyunca ve 24 sayfayla belleği ölçtü. Boş bir önbellek klasörüyle ilk başlatma
  sürüm başına üç kez, bir beklemeden sonraki ilk istek ise satır başına 15 başlatmayla ölçüldü.
  Belgelerin 0.1.0 için verdiği her sayı bu çalıştırmalardan gelir.
- README'deki "Gerçekte neler çalıştırıldı" tablosunun her komutu son kod üzerinde, paketlenmiş crate
  çalışma kopyasının dışına kurulmuş olarak çalıştırıldı. Tek bir satır tekrarlanmadı: bir sayfayı
  tarayıcıda açmak. O makinenin tarayıcısının yerel adresleri açmasına izin verilmiyor.
- Çalıştırılmayanlar: macOS'te hiçbir şey, Windows'ta hiçbir şey, birkaç saatlik bir ölçüm, aynı anda
  dörtten fazla istemci ve HTTP ayrıştırıcısı dışında herhangi bir şeyin fuzzing'i.

### 0.1.0'ın yayını

2026-11-29 tarihinde yayımlandı: https://github.com/LEVOGNE/rusterpret deposundaki `v0.1.0` etiketli `1b03fe3` commit'i, o etiketin sürüm yayını ve crates.io üzerindeki `rusterpret` 0.1.0 crate'i. Her şey Linux makinesinden push edildi ve yayımlandı.

Ardından kurulum, bir kullanıcının yaptığı gibi, checkout dışında, Linux'ta çalıştırıldı:

- README'deki tek satırlık kurucu GitHub'dan alındı ve `rusterpret` 0.1.0'ı crates.io'dan boş bir dizine (`--root`) kurdu. Araç zinciri makinede zaten vardı. Tüm çalıştırma 5.6 saniye, derleme 4.2 saniye sürdü. Kurulan komutun ilk başlatılışı standart kütüphaneyi 14.6 saniyede hazırladı; bu, yayından önce ölçülen 14.3 ila 14.5 saniyeden biraz fazladır. Komut sonra yeni bir `hello.rs` için `42`, `6 * 7` ifadesi `6 * 8` olarak değiştirildikten sonra `48` döndürdü. `examples/vorgaenge/` klasörünü de sundu: `/vorgaenge?status=offen` için A-101 ve A-103. Kurulan komut 902,496 bayttır; checkout içindeki derlemeden biraz daha büyüktür, çünkü içine derlenen yollar daha uzundur. `--root` ile kurucu yine de `~/.cargo/bin` dizinini PATH'e ekleme ipucuyla biter; bu ipucu o durumda yanlış klasörü gösterir.
- Bir güncelleme: `rusterpret` 0.0.3'ü içeren bir dizin için çalıştırılan aynı satır, onu 4.7 saniyede 0.1.0 ile değiştirdi. Bundan sonraki ilk başlatma standart kütüphaneyi yeniden, 14.6 saniyede hazırladı. 0.0.3'ün klasörü önbellek klasöründe yenisinin yanında kaldı; biri 98 MB, diğeri 100 MB.
- Rust olmayan bir makinede, boş bir ana dizin ve en küçük bir ortamla taklit edilerek: aynı satır önce rustup 1.29.3 sürümünü, ardından rustup'ın varsayılan yaptığı, standart kütüphanenin kaynaklarını da içeren araç zincirini (1.5 GB), sonra `rusterpret` 0.1.0'ı kurdu. Toplam 50 saniye, derleme 4.4 saniye. rustup'ın kurucusu ana dizinin kullanıcının ana dizini olmadığını bildirdi, ki taklidin yaptığı tam olarak budur, ve devam etti. O ana dizinde açılan yeni bir bash `rusterpret` komutunu buldu ve `hello.rs` önce `42`, sonra `48` yanıtını verdi.
- Deponun yeni bir klonu `cargo test` ile 45 testi geçti.

Bu denetimin dizinleri dışında makinede hiçbir şey değiştirilmedi. Aynı denetim şu anda bir Mac'te yapılamıyor: bu proje için bir Mac yok.

### 0.1.0'da henüz desteklenmeyenler

- Bir panic için backtrace.
- Dosyalar, dizinler, ortam, süreçler ve soketler. Bunlardan birine ulaşmak 501 ile yanıtlanır.
- Thread'ler. Atomic'ler, `Mutex`, `OnceLock` ve `Arc`, bir isteğin sahip olduğu tek thread üzerinde
  çalışır. Bir thread başlatan bir sayfa 501 ile ve `getenv` adıyla yanıtlanır, çünkü bu, kütüphanenin
  bir thread'e giden yolda ulaştığı ilk yabancı fonksiyondur.
- `async` closure'lar ve bir crate'ten gelen bir runtime. `async fn`, `.await` ve elle yazılmış
  future'lar, `waiting.rs` dosyasının gösterdiği gibi, sayfanın içinde yazılmış bir executor ile
  çalışır.
- İstekler arasındaki durum. Her istek taze bellekle başlar, bu yüzden bir `static` yeniden başlangıç
  değerine sahip olur. Native bir sunucu onu korurdu.
- Standart kütüphane dışındaki crate'ler. Onlarla birlikte build script'leri ve procedural makrolar
  da.
- Bu değişiklik günlüğünün tablolarındakiler dışındaki yabancı fonksiyonlar, satır içi assembly, SIMD,
  `f16`, `f128` ve fast-math intrinsic'leri.
- Tanımsız davranışın algılanması. Kütüphanenin unsafe ön koşullar için kendi denetimleri kapalıdır.
- Bir isteğin sonunda satır sonu olmadan `print!` ile yazılan metin kaybolur.
- Hiç geri gitmeyen bir saat. `Instant`, sistem saatinden yanıtlanır.
- macOS ve Windows. 0.1.0'ın hiçbir parçası ikisinde de çalıştırılmadı.

### 0.1.0'daki hatalar ve öğrettikleri

- **Önce sessizlik istendi, sonra gürültü yapıldı.** 0.0.3'ün ölçümleri için projenin diğer
  oturumundan ağır hiçbir şey başlatmaması istenmişti. Bir saat sonra, bunu isteyen aynı oturum, diğeri
  ölçüm yaparken yirmi dakika boyunca derlemeler ve testler çalıştırdı ve ancak sonradan sordu. Diğer
  oturumun bütün bir serisinin tekrarlanması gerekti. Kural: hesap yapan her şeyden önce bir ölçümün
  çalışıp çalışmadığına bak ve sor; birkaç saniyelik bir derleme ve tek thread üzerindeki bir test
  için de.
- **Bir ad, iki fonksiyon.** Çevrilmiş kütüphane fonksiyonlarının stokunda anahtar sembol adıydı.
  Kütüphanenin yalnızca bildirdiği bir fonksiyon ile onu tanımlayan fonksiyon, bilerek, aynı sembol
  adını taşır; bu yüzden panic işleyicisi kendi bildiriminin anahtarı altında bulundu ve derinlik
  sınırına kadar kendi kendini çağırdı. Kural: bir kimliğin yerine geçen bir anahtar, onu tasarım
  gereği paylaşan çiftlere karşı denetlenir.
- **Herkes için tek bir stok.** Stokun ilk hâli analiz süreci başına bir taneydi. Her sayfayla büyüdü
  ve her program onun tamamını taşıdı. Kural: saklanan şey, benchmark'ın tek sayfasıyla değil, çok
  sayıda farklı sayfayla ölçülür.
- **Nedeninden uzun yaşayan bir istisna listesi.** Derleyicinin, native programlar gibi bitmeyen
  dosyalarının listesi, `catch_unwind` fonksiyonuna ihtiyaç duyan bir dosyayı anıyordu. Geri sarma
  diğer dalda geldi ve normal test yeşil kaldı, çünkü her yedinci dosyayı çalıştırır ve o dosya
  bunlardan biri değildir. Kural: bir yetenek geldiğinde, farklı olduğu bilinenlerin listeleri, sonuç
  hakkında herhangi bir şey yazılmadan önce eksiksiz çalıştırılır.
- **Bir denetim tablosunda "elle".** Geri sarma için yazılan ilk metin, panic hook'unun log'daki
  satırının elle denetlendiğini söylüyordu; ortamı okuyan bir sayfanın ve bir thread başlatan bir
  sayfanın yanıtları da yalnızca README için çalıştırılmıştı. 0.0.3'ün kuralı, bir davranış vaat eden
  bir cümlenin bir testi olduğunu söyler. Üçü de artık birer test. Kural, daha keskin hâliyle: bir
  denetim listesindeki "elle" bir denetim değil, bir görevdir.
- **Commit edilmiş bir belgede bir yer tutucu.** Çalışma belgesi, bir sayının henüz ölçülecek olduğu
  yerde bir yer tutucuyla commit edildi ve onu yazan oturum ölçümden önce sessizleşti. Kural: henüz
  ölçülmemiş bir sayı, bunu söyleyen bir cümle olarak yazılır. Belgelerin testi artık bunlardan birinde
  bırakılmış bir yer tutucuyu reddeder.
- **İki oturum, tek sürüm.** Bir oturum 0.1.0'ı hazırlamış ve iki dosya değiştirilmiş ama commit
  edilmemiş hâldeyken durmuştu. Diğeri değişiklikleri, nereden geldiklerini söyleyen bir mesajla ayrı
  bir commit olarak devraldı ve sürümü ikisinden oluşturdu. Kural: bir oturum uzun bir ölçüme
  başlamadan önce elindekini commit eder; böylece geride bıraktığı şey bir çalışma kopyası değil, bir
  commit olur.
- **Yanlış profilde bir karşılaştırma.** İki karşılaştırma testi `--release` ile çalıştırıldı ve
  başarısız oldu: native referans, yorumlayıcının taşma yüzünden panic verdiği yerde taşan değeri sarıp
  devam etmişti, çünkü release profilinde taşma denetimleri yoktur. Yorumlayıcıda hiçbir yanlış yoktu.
  Kural: testler çalışma belgesinin adını verdiği profilde çalışır ve çalışma belgesi artık nedenini de
  söylüyor.
- **Bir testle çelişen bir oracle.** Fuzz hedefinin, hangi dosyaların teslim edilebileceğini söyleyen
  listesi, "gizli" sözünün ne anlama geldiğine dair bir fikirden yola çıkılarak yazılmıştı. 0.0.1'in
  bir testi bunun ne anlama geldiğini söyler ve başka bir şey söyler. Fuzzer'ın, ikisinin ayrıştığı
  tek dosyayı istemesi 37 milyon girdi sürdü; bu, planlanan yayından bir saat önceydi. Kural: bir fuzz
  hedefinin oracle'ı, çalışmadan önce aynı davranışın var olan testleriyle karşılaştırılır.
- **Kendini bulan bir bekleyiş.** Ölçümler, aynı makinedeki başka bir projenin fuzzing çalıştırması
  bittiğinde başlayacaktı. Bekleyen komut bir süreci komut satırının bir parçasına göre arıyordu ve o
  parça bekleyen komutun komut satırında da vardı; bu yüzden sonsuza dek bekleyecekti. On dakika
  sonra, diğer çalıştırma bitmeden önce fark edildi. Bu, projede bu türden dördüncü hatadır. Kural: bir
  komut süreçleri asla kendi komut satırının içerdiği bir metne göre bulmaz.
- **Kendi kabuğunu sonlandıran bir komut.** Geride kalmış bir ölçüm, komut satırının bir parçasıyla
  sonlandırıldı. Desen, komutu çalıştıran kabukla da eşleşiyordu. Kabuk onunla birlikte sonlandı ve
  sonraki adımlar hiç çalışmadı. Kural sunucular için vardı ve testlere uygulanmadı. Kural: bir süreç
  numarasıyla sonlandırılır ve numara, kendini bulamayan bir aramadan gelir.
- **Testinden uzun yaşayan süreçler.** Ölçüm her işlemciyi 32 küçük süreçle meşgul eder. Test
  dışarıdan sonlandırıldığında bunlar çalışmaya devam etti ve sonraki ölçüm, bunu söylemeden meşgul
  bir makinede çalışacaktı. Testi dışarıdan sonlandırılan bir sunucu da aynı şekilde kalıyordu. Artık
  yük süreçlerinin her biri üst sürecinin hâlâ var olduğunu denetliyor. Testler de başlattıkları
  sunucunun standart girdisini ellerinde tutuyor: `RUSTERPRET_TETHER` ayarlandığında sunucu bu girdi
  kapandığında sonlanır; bu da test nasıl biterse bitsin, ortadan kalktığı anda olur. Bir test ikisini
  de kapsıyor: bağlı bir sunucuyu ve girdisi kapandıktan sonra hizmet vermeye devam eden bir sunucuyu.
- **Kopyalanan bir dosya başka bir değişiklik taşıdı.** Bir değişiklik, son commit'in ayrı bir
  kopyasında denetlendi. Ortak klasörden oraya bütün bir dosya kopyalandı ve başka bir oturumun az
  önce yükselttiği bir sürüm numarasını beraberinde getirdi. Denetim yanlış nedenle başarısız oldu.
  Kural: bir değişiklik bir test kopyasına kendi satırlarının yaması olarak gider, asla bir dosyanın
  kopyası olarak değil.
- **Komşulara bağlı iki sütun.** Bellek ölçümünün tablosunda önce süreç ağacının orantılı boyutu için,
  sonra da özel boyutu için bir sütun vardı. Ölçülen süreçler aynı işi yaptığı hâlde ikisi de
  makinedeki başka süreçlerin yaptıklarıyla değişiyordu: iki okuma arasında birincisi 169'dan 120
  MiB'a düştü, ikincisi 64'ten 108 MiB'a çıktı. İkisi de derleyici kütüphanesinin sayfalarını sayar ve
  böyle bir sayfanın paylaşılan sayılıp sayılmaması, dosyayı başka kimin açtığına bağlıdır. Sütun artık
  anonim belleği içeriyor; bunu ölçülen süreçler kendileri ayırmıştır.
- **Aslında sayfa önbelleği olan bir üstünlük.** Bir hazırlamada hiçbir şeyi değiştirmeyen
  sağlamlaştırma dalının tek başına yapılan ilk karşılaştırması, onu üç çalıştırmanın üçünde de, her
  hazırlamada 0.0.3'ten iki milisaniye daha hızlı gösterdi. Neden dal değildi. Derlemelerden birinin
  kütüphanesi dakikalar önce yazılmıştı, diğerininki ise bir yeniden başlatmadan sonra diskten geri
  okunmuştu ve Linux bu ikisini farklı biçimde sunar. Kütüphanelerden herhangi birinin taze bir kopyası
  iki derlemeyi de aynı hıza getirdi; bir kütüphaneyi sayfa önbelleğinden atmak ise onun derlemesini
  yavaşlattı. Kural: iki derleme karşılaştırılmadan önce hazırlanmış kütüphaneleri aynı duruma getirilir
  ve kodda nedeni olmayan bir fark, yazıya dökülmeden önce parçalarına ayrılır.
- **İki kez yazılan belgeler.** Temeli sağlamlaştıran oturum, değişiklik günlüğünün ve benchmark'ların
  kendi bölümünü altı dilin hepsinde, deponun dışında taslak olarak yazmıştı. Dalları birleştiren
  oturum commit'leri okudu, o taslakları okumadı. Belgeleri yeniden yazdı, yeniden çevirtti ve
  taslakları yayından bir saat önce buldu. Yukarıdaki derslerin beşi, katalogla ilgili iki bilgi ve
  bir ölçüm o noktada bu taslaklardan devralındı. Kural: bir oturumun bir sürüm için hazırladığı şey,
  bitmemiş olsa da kendi dalında commit edilir ve işi devralan bir oturum önce diğerinin notlarını
  okur.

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
