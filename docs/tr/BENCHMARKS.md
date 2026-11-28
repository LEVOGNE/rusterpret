# Benchmark'lar

[English](../../BENCHMARKS.md) · [Deutsch](../de/BENCHMARKS.md) · [Español](../es/BENCHMARKS.md) · [Français](../fr/BENCHMARKS.md) · **Türkçe** · [العربية](../ar/BENCHMARKS.md)

Rusterpret'ın her ölçümü burada sürüm sürüm, yöntemi ve makinesiyle birlikte kaydedilir. Böylece sonraki
sürümler öncekilerle karşılaştırılabilir. En yeni sürüm en üstte.

Tüm sayılar, loopback arayüzü üzerinden gerçek sunucuya yapılan gerçek HTTP isteklerinden gelir.
Hiçbir şey tahmin değildir.

## Nasıl ölçülür

```console
$ cargo test --release --test acceptance benchmark -- --ignored --nocapture
```

Benchmark, `tests/acceptance.rs` içindeki yok sayılan `benchmark` testidir. Rusterpret'ı release
profiliyle derler, boş bir portta ayrı bir süreç olarak başlatır ve istemci tarafından ölçer. Tek bir
istemci istekleri art arda, her birini yeni bir bağlantıda gönderir, çünkü Rusterpret her yanıttan sonra
bağlantıyı kapatır.

Karşılaştırılabilir çalıştırmalar için kurallar:

- release profili, olağan test takımı da aynı anda çalışmıyor
- makinenin yükünü not et (`uptime`). Meşgul bir makinedeki çalıştırma, öyle olduğu belirtilerek
  kaydedilir
- birkaç kez çalıştır ve tek bir çalıştırmayı değil, çalıştırmalar arasındaki yayılımı bildir
- süreler bütün bir isteğin duvar saati süreleridir: bağlanma, gönderme, gerekiyorsa hazırlama,
  yorumlama, alma
- istemci, tarayıcıların ve `curl` komutunun yaptığı gibi bağlantıyı önce sunucunun kapatmasına izin
  verir
- bir çalıştırma içinde en küçük değeri, medyanı, 95. yüzdelik dilimi ve en büyük değeri bildir, asla
  tek başına ortalamayı değil
- bir çalıştırmayı yalnızca makinenin yükü düşükken başlat ve yükü çalıştırmadan önce ve sonra kaydet
- iki sürümü yalnızca ikisi de makinenin aynı başlatılışından sonra ölçüldüyse karşılaştır ve eski
  sürümü yeniden ölç
- native kodun süresini ancak kod bir süre çalıştıktan sonra ölç, çünkü boşta duran bir işlemci saat
  hızını düşürür

## 0.0.3

2026-11-28 tarihinde, 0.0.2 altında anlatılan Linux makinesinde, aynı toolchain ile ölçüldü. 0.0.3'ün
yeni bir yorumlayıcı çekirdeği var ve standart kütüphaneyi kendi MIR'inden yorumluyor (bkz.
[`CHANGELOG.md`](CHANGELOG.md)).

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-44, `x86_64-unknown-linux-gnu`. Makine, aşağıdaki 0.0.2 ölçümlerinden sonra saat 17:40'ta bu çekirdekle yeniden başlatıldı |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili, tabloların çalıştırmaları için 757,680 baytlık, yayımlandığı hâliyle 757,920 baytlık çalıştırılabilir dosya (bkz. "Yayımlanan çalıştırılabilir dosya") |
| Sınırlar | istek başına 100,000,000 adım, 1,000 iç içe çağrı, 4 MiB'lık bir yığın ve 64 MiB'lık bir heap |
| Yük | sakin: bir betik her çalıştırmayı yalnızca son dakikanın yük ortalaması 0.6'nın altındayken başlattı. Üç çalıştırmanın başında 0.52 ila 0.55, sonunda 0.99 ila 1.12 idi; bu son değer benchmark'ın kendisidir |
| İşlemci saat hızı | `acpi-cpufreq` ile `schedutil` governor'ı: işlemci, yapacak işi olmadığında saat hızını düşürür |

Her tablo, üç çalıştırmanın en düşük ve en yüksek değerini verir; bir sütun aksini söylemedikçe
milisaniye cinsinden. Üç çalıştırma 18:28 ile 18:36 arasında yapıldı. Onlardan sonra bir değişiklik
yapıldı ve "Yayımlanan çalıştırılabilir dosya" bölümü onu ölçer.

### Yeniden başlatma makineyi değiştirdi

Makine saat 17:40'ta yeni bir çekirdekle yeniden başlatıldı. Bu yüzden 0.0.2, yeniden başlatmadan
sonra 17:47 ile 17:49 arasında yeniden ölçüldü. Yeniden başlatmadan önce ölçülen aynı derleme,
derleyicinin yaptığı her şeyde yavaşlamıştı:

| 0.0.2 medyanı | Yeniden başlatmadan önce, Linux 7.0.0-43 | Yeniden başlatmadan sonra, Linux 7.0.0-44 |
| --- | ---: | ---: |
| Yeni bir sürecin ilk isteği | 13.155 ila 13.957 | 17.011 ila 17.190 |
| Düzenlemeden sonraki istek, 7 satırlık program | 4.682 ila 4.879 | 5.848 ila 6.068 |
| Düzenlemeden sonraki istek, 59 satırlık program | 5.921 ila 5.984 | 7.092 ila 7.118 |
| Düzenlemeden sonraki istek, tip hatası | 9.092 ila 9.320 | 11.647 ila 11.796 |
| Yeniden kullanılan bir sürümde istek | 0.126 ila 0.156 | 0.128 ila 0.171 |
| `fib(27)` isteği, yorumlanmış | 77.974 ila 81.010 | 80.462 ila 80.860 |

Bir hazırlama, yeniden başlatmadan öncekine göre yüzde 19 ila 29 daha uzun sürer. Hiçbir şey
hazırlamayan istekler değişmedi. Neden aranmadı. Aşağıdaki her şey yalnızca yeniden başlatmadan sonra
yapılan ölçümleri karşılaştırır. 0.0.2 bölümü sayılarını ölçüldükleri hâliyle korur.

### 0.0.3'te istekler

| Ölçüm | Çalıştırma başına örnek sayısı | 0.0.2 medyan | 0.0.2 p95 | 0.0.3 medyan | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 5.888 ila 5.992 | 6.083 ila 6.189 | 6.329 ila 6.458 | 9.749 ila 10.660 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 17.011 ila 17.190 | 17.862 ila 22.815 | 32.701 ila 33.520 | 43.471 ila 49.473 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.128 ila 0.171 | 0.154 ila 0.203 | 0.133 ila 0.148 | 0.169 ila 0.183 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 5.848 ila 6.068 | 6.867 ila 8.188 | 18.119 ila 18.336 | 18.952 ila 19.774 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 7.092 ila 7.118 | 7.538 ila 9.873 | 19.703 ila 20.139 | 20.534 ila 26.322 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 11.647 ila 11.796 | 12.255 ila 18.337 | 9.427 ila 9.622 | 10.066 ila 14.196 |
| Düzenlemeden sonraki istek, 196 satırlık program (`abstractions.rs`) | 300 | çalıştıramaz | çalıştıramaz | 55.143 ila 55.420 | 59.912 ila 61.209 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül (`examples/vorgaenge`) | 300 | çalıştıramaz | çalıştıramaz | 32.424 ila 32.726 | 35.773 ila 36.699 |
| `fib(27)` isteği, yorumlanmış | 30 | 80.462 ila 80.860 | 82.078 ila 82.330 | 34.144 ila 34.922 | 35.464 ila 46.583 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde, 300 ms ısınmadan sonra | 300 | bu şekilde ölçülmedi | bu şekilde ölçülmedi | 0.568 ila 0.601 | 0.575 ila 0.631 |
| Adım sınırının durdurduğu istek (0.0.3'te on kat adım) | 10 | 102.567 ila 107.540 | 112.162 ila 114.116 | 523.460 ila 525.655 | 534.268 ila 566.413 |

Düzenlemeden sonraki en yavaş tekil istek, iki küçük programda 27 ila 34 ms, modülüyle birlikte
sayfada 44 ila 52 ms ve 196 satırlık programda 68 ila 72 ms sürdü.

Sayılar ne söylüyor:

- **Yorumlama 2.3 ila 2.4 kat hızlı.** `fib(27)` 7,627,449 yerine 6,356,207 adım gerektirir ve
  saniyede 94.5 ila 94.9 yerine 182.8 ila 186.9 milyon adımla çalışır. Yayımlanan çalıştırılabilir
  dosya burada biraz daha yavaştır, bkz. "Yayımlanan çalıştırılabilir dosya".
- **Native Rust'a göre `fib(27)` 29 ila 30 kat değil, 57 ila 61 kat daha yavaş.** Yayımlanan
  çalıştırılabilir dosyada bu 62 ila 66 kattır. Bu bölümün daha önceki bir metni 29 ila 30 diyordu.
  Benchmark, native fonksiyonun süresini sunucuyu bekledikten hemen sonra, işlemci saat hızını
  düşürmüşken otuz kez ölçmüş ve 1.1 ms bulmuştu. 300 ms ısınmadan sonra aynı fonksiyon 0.568 ila
  0.601 ms sürer. 0.0.2'nin native süresi aynı şekilde alınmıştı ve üç
  çalıştırmasında 0.510 ile 1.150 ms arasında çıktı. Bu tablonun native süresiyle 0.0.2, native
  Rust'tan 65 ila 74 kat değil, 134 ila 142 kat daha yavaştır. Daha aşağıdaki 0.0.1'in 65x ila 75x
  değeri bir Mac'te aynı şekilde ölçüldü ve yeniden denetlenemez.
- **Düzenlemeden sonraki ilk istek 0.0.2'dekinden 3.0 ila 3.1 kat yavaş ve yol haritasının ilk
  hedefini tutturamıyor:** en fazla 15 ms'lik bir 95. yüzdelik dilim. Bu değer 7 satırlık sayfa için
  19.0 ila 19.8 ms, modüllü sayfa için 35.8 ila 36.7 ms ve 196 satırlık bir program için 59.9 ila
  61.2 ms. Analiz sürecinin içinde, yeniden başlatmadan önce yapılan bir ölçüm sürenin nereye gittiğini
  gösterdi: 7 satırlık sayfa için 15 ila 19 ms'nin 10 ila 12 ms'si 109 fonksiyonun çevirisiydi.
  Bunların yaklaşık yüzü standart kütüphaneye aittir ve her sayfa için aynıdır. Çevrilmiş kütüphane
  fonksiyonlarını hazırlamalar arasında saklamak, yorumlayıcı üzerindeki bir sonraki iştir.
- **Tip hatası içeren bir dosya, derlenen bir dosyadan daha hızlı yanıtlanır,** çünkü hiçbir şey
  çevrilmez. 0.0.2'dekinden de daha hızlıdır. Bunun nedeni aranmadı.
- **Hazırlanmış 7 satırlık sayfaya gelen istek eskisi kadar sürer.**
- **Başlangıçtan sonraki ilk istek 16 ms daha uzun sürer,** düzenlemeden sonraki istekle aynı nedenle.
- **Bir talimat türü daha yüzde 10'a mal oldu.** 128 bitlik bir sayının `Option` değeri için yapılan
  ilk düzeltme, yorumlayıcının ana döngüsüne bir talimat ekledi. Onunla yapılan üç çalıştırmada
  `fib(27)` 37.171 ila 37.590 ms sürdü: saniyede 169.8 ila 171.6 milyon adım. Düzeltme sonra zaten var
  olan talimatlardan kuruldu ve tablonun üç çalıştırması bunun ardından yapıldı.

### Yayımlanan çalıştırılabilir dosya

Tablonun çalıştırmalarından sonra çeviriye, `f16` ve `f128` tiplerini reddeden üç denetim eklendi
(bkz. değişiklik günlüğü). Bunlar ne yorumlayıcıya ne de hazırlanmış bir isteğin yoluna dokunur ve
çalıştırılabilir dosya 757,680 bayttan 757,920 bayta büyüdü. Benchmark sonra bu çalıştırılabilir dosya
üzerinde, 19:15 ile 19:23 arasında, çalıştırmaların başında 0.52 ila 0.54 yük ortalamasıyla üç kez
daha çalıştırıldı. Medyanlar:

| Ölçüm | Tablonun çalıştırmaları | Yayımlanan çalıştırılabilir dosya |
| --- | ---: | ---: |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 0.133 ila 0.148 | 0.135 ila 0.153 |
| Düzenlemeden sonraki istek, 7 satırlık program | 18.119 ila 18.336 | 18.047 ila 18.243 |
| Düzenlemeden sonraki istek, 196 satırlık program | 55.143 ila 55.420 | 54.881 ila 55.208 |
| Bir modülün düzenlenmesinden sonraki istek, 101 satırlık sayfa ve modül | 32.424 ila 32.726 | 32.409 ila 32.577 |
| `fib(27)` isteği, yorumlanmış | 34.144 ila 34.922 | 35.294 ila 35.854 |
| Native Rust'ta `fib(27)`, 300 ms ısınmadan sonra | 0.568 ila 0.601 | 0.542 ila 0.565 |
| `examples/vorgaenge` için istek, hazırlanmış | 0.281 ila 0.300 | 0.281 ila 0.306 |
| `collections.rs` için istek, hazırlanmış | 0.998 ila 1.033 | 1.010 ila 1.014 |

Yedi isteğin altısında iki aralık örtüşür. Yorumlanan `fib(27)` istisnadır: yayımlanan çalıştırılabilir
dosya üzerindeki çalıştırmalarda yüzde 3 daha yavaştır; bu, saniyede 178.0 ila 180.9 milyon adım, aynı
çalıştırmaların native fonksiyonundan 62 ila 66 kat daha yavaş ve 0.0.2'den 2.2 ila 2.3 kat hızlı
demektir. İki çalıştırılabilir dosyanın doğrudan bir karşılaştırması, her biri 40 istekten oluşan
dönüşümlü beş blokla, tablonun çalıştırılabilir dosyası için 33.1 ila 34.0 ms, yayımlanan için 33.9
ila 34.5 ms verdi: yüzde 1 ila 4'lük bir fark. Yorumlayıcı ikisinde de aynı kaynak koddur. Aynı
döngünün derlemeleri, makine kodlarının yerleşimine bağlı olarak birkaç yüzde farklılık gösterir ve bu
akşamın diğer serileri de aynısını gösterir: 18:05'te 33.4 ila 34.1 ms ve 18:28'de 34.1 ila 34.9 ms.

### 0.0.3'te sıradan sayfalar

`fib(27)` yalnızca çağırır ve toplar. Bu tablo projenin test programlarını ve kabul örneğini ölçer:
her birini `x=39` ile hazırlanmış bir sayfa olarak ve test sürecinin içine native olarak derlenmiş aynı
fonksiyon olarak. Her birinin süresi, 300 ms ısınmadan sonra çalıştırma başına 2,000 kez ölçülür.
Native süreler mikrosaniye cinsindendir.

| Program | Satır | İstek başına adım | İstek medyanı | İstek p95 | Native medyan, µs |
| --- | ---: | ---: | ---: | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 7 | 8 | 0.153 ila 0.178 | 0.181 ila 0.195 | 0.03 |
| `waiting.rs` | 49 | 4,456 | 0.206 ila 0.236 | 0.222 ila 0.303 | 0.33 ila 0.35 |
| `examples/vorgaenge`, sayfa ve modül | 101 | 9,354 | 0.281 ila 0.300 | 0.353 ila 0.486 | 0.50 ila 0.54 |
| `abstractions.rs` | 196 | 24,777 | 0.347 ila 0.362 | 0.439 ila 0.586 | 1.30 ila 1.34 |
| `shapes.rs` | 169 | 25,689 | 0.345 ila 0.381 | 0.443 ila 0.578 | 1.69 ila 1.74 |
| `numbers.rs` | 72 | 34,769 | 0.424 ila 0.431 | 0.484 ila 0.501 | 1.88 ila 1.91 |
| `system.rs` | 101 | 38,533 ila 38,729 | 0.458 ila 0.492 | 0.497 ila 0.542 | 1.28 ila 1.33 |
| `details.rs` | 212 | 81,428 | 0.789 ila 0.790 | 0.921 ila 0.938 | 4.22 ila 4.62 |
| `collections.rs` | 127 | 128,270 | 0.998 ila 1.033 | 1.109 ila 1.140 | 5.33 ila 5.36 |
| `math.rs` | 189 | 387,589 | 3.259 ila 3.271 | 4.090 ila 4.498 | 24.33 ila 25.57 |
| `integers.rs` | 214 | 1,128,705 | 8.602 ila 8.677 | 9.682 ila 9.921 | 83.59 ila 87.55 |

Sayılar ne söylüyor:

- **Sıradan bir sayfa 0.2 ila 1.0 ms içinde yanıt verir.** Her sayısal işlemi çağırmak için var olan
  iki program, `math.rs` ve `integers.rs`, 3.3 ve 8.6 ila 8.7 ms sürer.
- **Her isteğin yaklaşık 0.15 ms'si program değildir.** Bu, 8 adım yürüten en küçük sayfadır:
  bağlantı, onun thread'i ve HTTP alışverişi.
- **Yorumlanan kod burada native koddan yaklaşık 100 ila 250 kat daha yavaş.** Aynı çalıştırmanın en
  küçük sayfası çıkarıldığında yorumlama, programların altısı için 0.18 ila 0.86 ms, `math.rs` için
  3.1 ms ve `integers.rs` için 8.4 ila 8.5 ms tutar. Bu, yedi program için native sürenin 97 ila 160
  katı, `system.rs` için 227 ila 255 katıdır. En küçük iki programda, yani `waiting.rs` ve kabul
  örneğinde, iki isteğin farkı 0.03 ila 0.15 ms'dir ve iyi ölçülemeyecek kadar küçüktür: 80 ila 294
  kat verir. Native fonksiyonlar optimizasyonlarla ve taşma denetimleri olmadan derlenir, yorumlayıcı
  ise her hesaplamayı denetler.
- **Bir adım her zaman aynı iş değildir.** Aynı çıkarmadan sonra daha büyük sekiz program saniyede
  114 ila 152 milyon adımla, `fib(27)` ise 178 ila 187 milyon adımla çalışır. Bu programlar metin ve
  daha büyük değerler kopyalar; `fib(27)` bunu hiç yapmaz.

### İstekler belleklerini saklar

Sıradan sayfalar tablosu ilk kez 17:50 ile 17:56 arasında ölçüldü ve bir isteğin belleğinin yalnızca
hiç bellek ayırmayan sayfalar tarafından yeniden kullanıldığını gösterdi (bkz. değişiklik günlüğü).
Düzeltmeden önce ve sonra üç çalıştırmanın medyanları:

| Program | Önce | Sonra |
| --- | ---: | ---: |
| `doubled.rs`, en küçük sayfa | 0.127 ila 0.156 | 0.153 ila 0.178 |
| `waiting.rs` | 0.471 ila 0.488 | 0.206 ila 0.236 |
| `examples/vorgaenge`, sayfa ve modül | 0.583 ila 0.584 | 0.281 ila 0.300 |
| `abstractions.rs` | 0.617 ila 0.627 | 0.347 ila 0.362 |
| `shapes.rs` | 0.612 ila 0.620 | 0.345 ila 0.381 |
| `numbers.rs` | 0.699 ila 1.197 | 0.424 ila 0.431 |
| `system.rs` | 0.728 ila 0.735 | 0.458 ila 0.492 |
| `collections.rs` | 1.274 ila 1.275 | 0.998 ila 1.033 |

Heap kullanan her sayfa 0.23 ila 0.30 ms daha erken yanıt verir. En küçük sayfa heap kullanmaz ve
değişmedi: iki aralığı aynı kod yolunun altı çalıştırmasından gelir. `numbers.rs` bir çalıştırmada
0.699 ms, diğer ikisinde 1.182 ve 1.197 ms ölçmüştü. Bu açıklanmadı ve düzeltmeyle birlikte ortadan
kalktı.

### 0.0.3'te bellek, boyut ve hazırlama

| Ölçüm | 0.0.2 | 0.0.3 |
| --- | ---: | ---: |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği, yeniden başlatmadan sonra | 27.7 ila 27.8 MiB | 31.0 ila 31.1 MiB |
| Onlardan sonra sunucunun yerleşik belleği | 27.7 ila 27.8 MiB | 28.9 ila 29.0 MiB |
| Aynısı, yeniden başlatmadan önce | 82.2 ila 82.3 MiB | 82.9 ila 83.5 MiB |
| Release çalıştırılabilir dosyası | 403,256 bayt | 757,920 bayt |
| temiz bir target dizininden `cargo build --release` | 1.95 s | 3.41 s |
| Programın ve test programının derlenmesi, debug, temiz bir target dizininden | 4.32 s | 6.68 s |
| Boş bir önbellek klasörüyle ilk başlatma, adres yazdırılana kadar; standart kütüphaneyi hazırlar | gerekmiyor | dört başlatmada 14.4 ila 14.6 s |
| Önbellek klasöründeki hazırlanmış standart kütüphane | yok | 98 MB |
| standart kütüphane önceden hazırlanmışken `cargo test` | 29 test, yaklaşık 5.5 s | 38 test, yaklaşık 26 s |

Sunucunun yerleşik belleği az şey söyler. Aynı derleme yeniden başlatmadan önce 83 MiB, sonra 29 ila
31 MiB ölçtü. Kabul örneği hazırlanmışken yapılan tek bir `/proc/<pid>/smaps_rollup` okuması nedenini
gösterir: 29.0 MiB yerleşik belleğin 23.6 MiB'ı derleyici kütüphanesinin bellek sayfalarıdır; sunucu
bunları analiz süreciyle paylaşır ve çekirdek bunları uygun gördüğü gibi eşler. 5.0 MiB ise sunucunun
kendisine aittir. 1,000 istekten sonra okuma aynıydı. Analiz sürecinin 85.3 MiB yerleşik belleği vardı,
bunun 18.0 MiB'ı kendisine aitti. Sunucu 2,000 hazırlama boyunca büyümez. Analiz süreçlerinin çok
sayıda hazırlama boyunca belleği bir sonraki sürümle ölçülecek. 0.0.2'nin iki derleme süresi yeniden
başlatmadan önce ölçüldü.

### 0.0.3'ün kullanımdaki bir makinede yapılan önceki çalıştırmaları

0.0.3'ün ilk üç çalıştırması yeniden başlatmadan önce, yukarıdaki düzeltmelerden önceki kod üzerinde
ve makinede ikinci bir oturum çalışırken yapıldı (yük ortalaması 1.3 ila 3.2). Kayıt olarak
saklanıyorlar. 0.0.2 sütunları, onun yeniden başlatmadan önceki ölçümleridir.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.0.2 medyan | 0.0.2 p95 | 0.0.3 medyan | 0.0.3 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 4.975 ila 5.074 | 5.050 ila 7.459 | 5.198 ila 5.353 | 5.562 ila 8.458 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 13.155 ila 13.957 | 13.636 ila 18.183 | 27.237 ila 28.976 | 29.169 ila 31.605 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.126 ila 0.156 | 0.166 ila 0.186 | 0.151 ila 0.156 | 0.177 ila 0.179 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 4.682 ila 4.879 | 5.970 ila 6.266 | 15.897 ila 16.516 | 17.431 ila 23.098 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 5.921 ila 5.984 | 6.420 ila 6.968 | 17.785 ila 18.049 | 18.680 ila 22.970 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 9.092 ila 9.320 | 9.935 ila 10.076 | 7.829 ila 8.596 | 9.150 ila 12.465 |
| `fib(27)` isteği, yorumlanmış | 30 | 77.974 ila 81.010 | 81.983 ila 82.229 | 33.920 ila 34.428 | 35.037 ila 45.898 |
| Adım sınırının durdurduğu istek (0.0.3'te on kat adım) | 10 | 101.580 ila 106.729 | 107.247 ila 111.898 | 522.038 ila 535.775 | 546.454 ila 601.369 |

Saat 17:29'da başlatılan üç çalıştırma daha, ikinci oturum kendi ölçümü için 32 işlemcinin hepsini
yüklerken yapıldı (yük ortalaması 3.5 ila 5.8). Bunlar atıldı. Yeniden başlatmadan sonra, benchmark
genişletilirken yapılan dokuz sakin çalıştırma daha yukarıdaki tabloyla örtüşür: 7 satırlık programın
düzenlenmesi için medyanda 18.0 ila 18.4 ms ve `fib(27)` için 33.2 ila 34.2 ms.

O ilk çalıştırmalarda hazırlanmış bir sayfaya gelen istek başta 0.22 ila 0.41 ms ölçmüştü, çünkü her
istek sistemden 4 MiB'lık bir yığını olan yeni bir bellek bloğu istiyordu. Bloklar sonra saklandı ve
yeniden kullanıldı; bu, 7 satırlık sayfayı yeniden 0.151 ila 0.156 ms'ye getirdi, ama yukarıdaki
bölümün gösterdiği gibi yalnızca o tür sayfayı.

## 0.0.2

2026-11-28 tarihinde ikinci bir makinede, kule tipi bir Linux bilgisayarda ölçüldü. Aşağıdaki 0.0.1
sayıları bir Mac'ten gelir ve bunlarla karşılaştırılamaz. Bu yüzden yayımlanan 0.0.1 önce bu makinede
yeniden ölçüldü ve aşağıdaki her karşılaştırma, aynı makinede aynı öğleden sonra yapılan iki derleme
arasındadır.

| Ortam | Değer |
| --- | --- |
| Makine | AMD Ryzen 9 3950X, 16 çekirdek, 32 thread, 60 GiB bellek |
| Sistem | Ubuntu 26.04.1 LTS, Linux 7.0.0-43, `x86_64-unknown-linux-gnu` |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili |
| Sınırlar | istek başına 10,000,000 adım ve 1,000 iç içe çağrı |
| Yük | sakin: yük ortalaması 0.1 ila 1.1, başka hiçbir şey çalışmıyordu |

### Ayrı analiz süreci

Derleyici ön ucu, sunucu sürecinden uzun ömürlü bir analiz sürecine taşındı (bkz.
[`CHANGELOG.md`](CHANGELOG.md)). Soru, bunun bir düzenlemeden sonraki ilk isteğe neye mal olduğuydu.
Her derleme benchmark'ı üç kez çalıştırdı, 0.0.2 bunu son kodu üzerinde yaptı. Tablo, üç çalıştırmanın
en düşük ve en yüksek değerini milisaniye cinsinden verir.

| Ölçüm | Çalıştırma başına örnek sayısı | 0.0.1 medyan | 0.0.1 p95 | 0.0.2 medyan | 0.0.2 p95 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 4.971 ila 5.002 | 5.211 ila 5.636 | 4.975 ila 5.074 | 5.050 ila 7.459 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 8.402 ila 8.591 | 8.840 ila 9.356 | 13.155 ila 13.957 | 13.636 ila 18.183 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.129 ila 0.147 | 0.161 ila 0.163 | 0.126 ila 0.156 | 0.166 ila 0.186 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 6.100 ila 6.312 | 7.223 ila 7.629 | 4.682 ila 4.879 | 5.970 ila 6.266 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 6.999 ila 7.594 | 8.561 ila 9.293 | 5.921 ila 5.984 | 6.420 ila 6.968 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 8.706 ila 9.056 | 10.909 ila 13.462 | 9.092 ila 9.320 | 9.935 ila 10.076 |
| `fib(27)` isteği, yorumlanmış | 30 | 75.558 ila 76.202 | 77.351 ila 77.890 | 77.974 ila 81.010 | 81.983 ila 82.229 |
| Adım sınırının durdurduğu istek | 10 | 95.609 ila 101.246 | 103.001 ila 106.004 | 101.580 ila 106.729 | 107.247 ila 111.898 |

Programlar 0.0.1'dekilerle aynı: `tests/programs/doubled.rs` (7 satır), `scope.rs` (59 satır) ve
`fib.rs`.

Sayılar ne söylüyor:

- **Düzenlemeden sonraki ilk istek yavaşlamadı.** Derlenen iki programda medyanı 1.0 ila 1.7 ms düştü,
  tip hatası içeren dosyada ise 0.0 ila 0.6 ms yükseldi. Dosyayı diğer sürece göndermek ve çevrilmiş
  programı almak, kazanılandan daha azına mal olur: analiz artık kalıcı bir thread üzerinde çalışıyor,
  0.0.1 ise onu her bağlantının yeni thread'inde çalıştırıyordu. Bu açıklama sayılara uyuyor ve ayrı
  olarak ölçülmedi.
- **Başlangıçtan sonraki en ilk istek 4.6 ila 5.6 ms yavaşladı.** Analiz süreci sunucuyla birlikte
  başlatılır ve bir istek ilk milisaniyeler içinde geldiğinde hâlâ derleyici kütüphanesini yüklüyordur.
- **En yavaş tekil istekler birbirine yakın.** Düzenlemeden sonraki 300 isteğin en yavaşı 0.0.2'de
  15 ila 38 ms, 0.0.1'de 11 ila 28 ms sürdü. Daha önceki üç çalıştırmalık bir seri 147 ms'ye varan
  tekil istekler gösterdi, ancak o sırada makinede bir indirme ve bir arşiv açma işlemi çalışıyordu.
  Bu yüzden o seri atıldı ve yeniden ölçüldü.
- **`fib(27)` yüzde 2 ila 7 daha yavaş.** Yorumlayıcı döngüsü, bir değer türünün daha eklenmesi
  dışında değişmedi. Neden aranmadı, çünkü yorumlayıcı bir sonraki sürümde yenisiyle değiştiriliyor.

### Ayrı süreçle bellek

| Ölçüm | 0.0.1 | 0.0.2 |
| --- | ---: | ---: |
| 2,000 ek hazırlamadan önce sunucunun yerleşik belleği | 134.1 ila 141.4 MiB | 82.2 ila 82.3 MiB |
| 2,000 ek hazırlamadan sonra sunucunun yerleşik belleği | 136.1 ila 148.7 MiB | 82.2 ila 82.3 MiB |
| Hazırlama başına sunucudaki artış | -1.71 ila 3.75 KiB | 0.00 KiB |
| Release çalıştırılabilir dosyası | 329,696 bayt | 403,256 bayt |

Sunucu artık hazırlamalarla büyümüyor, çünkü derleyicinin belleği artık analiz sürecine ait. Analiz
sürecinin kendi belleği **henüz ölçülmedi**: bir çalıştırma sırasındaki tek bir okuma, bir analiz
süreci için 198 MiB yerleşik bellek gösterdi. Çok sayıda hazırlama boyunca büyüyüp büyümediği açık bir
soru.

### Linux'ta derleme ve boyut

| Ölçüm | Sonuç |
| --- | ---: |
| temiz bir target dizininden `cargo build --release` | 1.95 s |
| Programın ve test programının derlenmesi, debug, temiz bir target dizininden | 4.32 s |
| Release çalıştırılabilir dosyası `target/release/rusterpret` | 403,256 bayt |
| Rusterpret'ın ihtiyaç duyduğu bileşenlerle diskte `nightly-2026-11-14` toolchain'i | 1.4 GB |
| `cargo test`, 29 test | yaklaşık 5.5 s |

## 0.0.1

2026-11-28 tarihinde ölçüldü.

| Ortam | Değer |
| --- | --- |
| Makine | MacBook Pro `Mac17,6`, Apple M5 Max, 18 çekirdek, 64 GB |
| Sistem | macOS 27.0.1 (26A434) |
| Toolchain | rustc 1.102.0-nightly (5f4effd57 2026-11-13), `nightly-2026-11-14`, LLVM 23.1.5 |
| Derleme | cargo varsayılanlarıyla `release` profili |
| Sınırlar | istek başına 10,000,000 adım ve 1,000 iç içe çağrı |
| Yük | **sakin değil**: makine etkileşimli kullanımdaydı (tarayıcı, yük ortalaması 4 ila 7.5) |

Makine kullanımda olduğu için bu sayılar o günün dürüst bir kaydı ve temkinli bir başlangıç
çizgisidir. Sakin bir makinede bir çalıştırma hâlâ yapılmadı.

### İstekler, sayfalar ve sitelerden önceki tek bir çalıştırma

| Ölçüm | Örnek sayısı | Min ms | Medyan ms | p95 ms | Maks ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 15.796 | 16.533 | 17.556 | 28.724 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 5.465 | 5.942 | 6.489 | 6.880 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.133 | 0.161 | 0.185 | 2.557 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 2.178 | 2.477 | 2.966 | 8.784 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 2.896 | 3.292 | 3.709 | 4.933 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 4.047 | 4.804 | 5.992 | 7.077 |
| `fib(27)` isteği, yorumlanmış | 30 | 19.676 | 20.067 | 21.108 | 21.276 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde | 30 | 0.262 | 0.269 | 0.321 | 0.325 |
| Adım sınırının durdurduğu istek | 10 | 25.815 | 26.573 | 30.033 | 30.033 |

"Düzenlemeden sonraki istek" şu demek: dosya içeriği değişti, bu yüzden bu istek dosyayı okur,
derleyici ön ucunu çalıştırır (ayrıştırma, tip denetimi, borrow denetimi), MIR'i çevirir ve sonra
yorumlar. Programlar `tests/programs/doubled.rs` (7 satır), `scope.rs` (59 satır) ve `fib.rs`.

### Sayfalar ve sitelerle istekler

Sayfalar ve siteler eklendikten sonra yorumlayıcı metni, tuple'ları ve referansları tanıyor ve
değerleri büyüdü. Benchmark, 0.0.1'in son kodu üzerinde üç kez çalıştırıldı, yine kullanımdaki bir
makinede (yük ortalaması 3.4 ila 3.6). Bir çalıştırmanın tamamı:

| Ölçüm | Örnek sayısı | Min ms | Medyan ms | p95 ms | Maks ms |
| --- | ---: | ---: | ---: | ---: | ---: |
| Süreç başlangıcından portun açılmasına kadar | 20 | 17.806 | 18.663 | 19.298 | 260.485 |
| Yeni bir sürecin ilk isteği (ilk hazırlamayı içerir) | 20 | 6.285 | 6.600 | 6.679 | 6.788 |
| Yeniden kullanılan bir sürümde istek, 7 satırlık program, `x=7` | 5000 | 0.132 | 0.150 | 0.182 | 2.953 |
| Düzenlemeden sonraki istek, 7 satırlık program | 300 | 2.397 | 2.921 | 3.575 | 12.588 |
| Düzenlemeden sonraki istek, 59 satırlık program | 300 | 3.306 | 3.713 | 4.268 | 6.752 |
| Düzenlemeden sonraki istek, tip hatası (yanıt tanılama mesajıdır) | 300 | 4.571 | 5.190 | 5.815 | 6.338 |
| `fib(27)` isteği, yorumlanmış | 30 | 21.188 | 21.646 | 22.030 | 23.394 |
| Native Rust'ta `fib(27)`, aynı dosya, test sürecinin içinde | 30 | 0.281 | 0.284 | 0.329 | 0.336 |
| Adım sınırının durdurduğu istek | 10 | 27.896 | 28.239 | 32.016 | 32.016 |

Üç çalıştırmanın medyanları:

| Ölçüm | En düşük medyan | En yüksek medyan |
| --- | ---: | ---: |
| Yeniden kullanılan bir sürümde istek | 0.150 ms | 0.161 ms |
| Düzenlemeden sonraki istek, 7 satırlık program | 2.921 ms | 3.295 ms |
| `fib(27)` isteği, yorumlanmış | 21.345 ms | 21.646 ms |
| Adım sınırının durdurduğu istek | 28.060 ms | 28.239 ms |
| `fib(27)` için native Rust'a göre yavaşlama | 75x | 76x |
| Yorumlayıcı hızı | saniyede 355 milyon adım | saniyede 360 milyon adım |
| Hazırlama başına bellek artışı | 0.24 KiB | 1.58 KiB |

`fib(27)` hâlâ 7,627,449 adım sürer. Onu yorumlamak, sayfalar ve sitelerden önceki çalıştırmalara göre
yaklaşık yüzde 7 yavaşladı ve adım sınırına artık yaklaşık 28 ms sonra ulaşılıyor. 260 ms'lik o tek
başlangıç, yirmi başlangıç içinde tek bir aykırı değerdir. Yeniden üretilmedi ve ondan hiçbir sonuç
çıkarılmıyor.

### Sayfalar ve sitelerden önce çalıştırmalar arasındaki yayılım

O gün sekiz çalıştırma yapıldı. Her çalıştırmanın medyanları:

| Ölçüm | En düşük medyan | En yüksek medyan | Not |
| --- | ---: | ---: | --- |
| Yeniden kullanılan bir sürümde istek | 0.076 ms | 0.175 ms | yedi çalıştırma 0.159 ile 0.175 ms arasında, bir çalıştırma 0.076 ms |
| Düzenlemeden sonraki istek, 7 satırlık program | 2.079 ms | 3.732 ms | |
| `fib(27)` isteği, yorumlanmış | 18.635 ms | 21.634 ms | |
| `fib(27)` native | 0.261 ms | 0.289 ms | |
| Adım sınırının durdurduğu istek | 24.502 ms | 27.890 ms | |
| Hazırlama başına bellek artışı | 0.02 KiB | 1.43 KiB | not edildiği dört çalıştırmada yerleşik bellek 69 ila 72 MiB |

İlk üç çalıştırma, günün son iki değişikliğinden (kök adres, kullanılmayan bağlantıların sessizce
kapatılması) önceki kodu kullandı. Ölçülen istek yolu aynıdır.

Yeniden kullanılan bir istek için 0.076 ms gösteren o tek çalıştırma açıklanamadı. Kayda geçirildi ama
ondan hiçbir sonuç çıkarılmıyor. En olası neden makinenin değişen yüküdür, ancak bu doğrulanmadı.

### Türetilen değerler

| Değer | Sonuç | Neyden hesaplandı |
| --- | ---: | --- |
| Saniyedeki istek sayısı, tek istemci, yeniden kullanılan sürüm | 5,700 ila 6,300 | 1 / yeniden kullanılan bir isteğin medyanı, sekiz çalıştırmanın yedisi |
| Düzenlemeden sonra 7 satırlık programı hazırlamanın maliyeti | 2 ila 3.6 ms | düzenlemeden sonraki medyan eksi yeniden kullanım medyanı |
| `fib(27)` için yorumlayıcı adımları | 7,627,449 | `X-Rusterpret-Steps` başlığı |
| Yorumlayıcı hızı | saniyede 355 ila 411 milyon adım | adımlar / (`fib(27)` isteğinin medyanı eksi yeniden kullanılan isteğin medyanı) |
| `fib(27)` için native Rust'a göre yavaşlama | 65x ila 75x | yorumlanan süre / native medyan |
| Kontrolden çıkan bir isteğin bir thread'i meşgul edebileceği en uzun süre | 25 ila 28 ms | adım sınırı isteğinin medyanı |

### Bellek

Yerleşik bellek, aynı sunucu süreci içinde 59 satırlık programın 2,000 ek hazırlamasından önce ve
sonra `ps -o rss=` ile okunur. Yukarıda gösterilen çalıştırmada 69.0 MiB'tan 71.8 MiB'a çıktı
(hazırlama başına 1.43 KiB, günün en yüksek değeri). Sekiz çalıştırmanın tamamında artış, hazırlama
başına 0.02 ile 1.43 KiB arasındaydı. Değer, çalıştırmalar arasında bir eğilim göstermeden oynuyor.
Yani hazırlama başına bir sızıntı belirtisi yok. 2,000 hazırlamadan uzun çalıştırmalar henüz
ölçülmedi.

### Derleme ve boyut

| Ölçüm | Sonuç |
| --- | ---: |
| temiz bir target dizininden `cargo build --release` | 4.07 s |
| Programın ve test programının derlenmesi, debug, temiz bir target dizininden | 2.23 s |
| Release çalıştırılabilir dosyası `target/release/rusterpret` | 243,776 bayt |
| temiz bir target dizininden `cargo build --release`, sayfalar ve sitelerle | 1.64 s |
| Sayfalar ve sitelerle release çalıştırılabilir dosyası | 332,640 bayt |
| Tüm bileşenleriyle diskte `nightly-2026-11-14` toolchain'i | 1.0 GB |
| `cargo test`, 20 test | yaklaşık 5 s |
| Kaynak boyutu | 1 program dosyası, 1 test dosyası, crates.io'dan 0 bağımlılık |

İki derleme süresi günün son değişikliklerinden önce ölçüldü ve sonrasında tekrarlanmadı.

Çalıştırılabilir dosya küçüktür, çünkü derleyici onun içinde değildir. Rusterpret, `librustc_driver`
kütüphanesini başlangıçta kurulu toolchain'den yükler. 16 ms'lik süreç başlangıcının ve 70 MiB'lık
belleğin olası nedeni budur, ancak bu ayrıca ölçülmedi.

`cargo test` 5 saniye sürer, çünkü iki test bilerek yavaş ya da sessiz bırakılmış bir istemcinin 5
saniyelik zaman aşımını bekler. Tüm testler paralel çalışır.

### Derin rastgele çalıştırma

`testctl.py`, karşılaştırma testlerini ve rastgele istek testini yeni bir seed ile ve her birini
20,000 turla çalıştırır (`nightly` ve `full` profilleri). Bu makinede bu, debug derlemesine karşı 4
ila 7 saniyede yaklaşık 80,000 istek demektir. Hepsi yanıtlandı ve hepsi native Rust ile aynı sonucu
verdi.

### Bu sayılar nasıl okunmalı

- **Asıl mesele düzenleme döngüsü.** Bir dosyayı kaydedip yeni yanıtı görmek, derleyici ön ucunun
  tamamı dâhil, bu makinede 2 ila 4 ms tutar. İnsan bunu algılayamaz.
- **Native karşılaştırma native Rust'ı kayırır.** Native `fib`, LLVM tarafından optimizasyonlarla ve
  release profilinde taşma denetimleri olmadan derlenir. Rusterpret ise bir debug derlemesi gibi her
  toplamayı ve çıkarmayı taşmaya karşı denetler. 65x ila 75x, bugün yorumlamanın dürüst bedelidir,
  eşit koşullarda bir karşılaştırma değildir.
- **Yorumlayıcı henüz optimize edilmedi.** Temel blokları dolaşır ve değerleri kopyalar. Şimdiye kadar
  hiçbir ölçüm bir optimizasyona yol açmadı. Bu sayılar başlangıç çizgisidir.
- **Tek program, tek makine, yoğun bir öğleden sonra.** `fib(27)`, çağrı ağırlıklı bir mikro
  benchmark'tır. Başka programlar hakkında az şey, başka makineler hakkında ise hiçbir şey söylemez.
- **Henüz ölçülmeyenler:** sakin bir makine, aynı anda birkaç istemci, büyük kaynak dosyalar, uzun
  süre çalışan sunucular, başka platformlar.

### Uyarı olarak saklanan yanlış bir sonuç

Yeniden kullanılan bir istek için 0.159 ms yerine 0.076 ms gösteren üçüncü çalıştırmadan sonra bu
dosya, test istemcisi gönderme tarafını önce kapattığı için önceki sayıların fazla yüksek olduğunu öne
sürüyordu. İstemci gerçekten de o çalıştırmalar arasında düzeltilmişti. Düzeltilmiş istemciyle yapılan
beş çalıştırma daha yine 0.161 ila 0.175 ms gösterdi. Yani iddia yanlıştı ve kaldırıldı. Eski
istemcinin gerçekten yol açtığı şey başkaydı: uzun çalıştırmalarda istemcinin geçici portlarını
tüketiyordu (bkz. `CHANGELOG.md`).
