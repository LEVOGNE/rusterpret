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
